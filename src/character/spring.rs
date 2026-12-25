//! Secondary motion of hair and cloth: Verlet strands in world space, pulled towards their rest shape and kept out of the body.
use super::{
    model::{Chain, Collider, Model},
    skeleton::Skeleton,
};
use crate::types::*;

/// Share of the root motion that strands follow rigidly. At 0 a run would blow the hair flat; at 1 it would look frozen.
const CARRY: f32 = 0.74;
/// Fastest wind that her own movement can cause, m/s. Keeps long falls from turning the cape inside out.
const MAX_DRAUGHT: f32 = 1.7;
/// Longest root jump in one step that still counts as movement.
const TELEPORT: f32 = 1.5;
const MAX_SPEED: f32 = 12.0;
/// Restoring the length after a push can sink the point again; a few passes converge.
const CONTACT_PASSES: u32 = 4;
/// Sewn strips may move apart or together this much of their rest distance.
const SEAM: (f32, f32) = (0.7, 1.12);
const SEAM_PASSES: u32 = 3;

pub struct Springs {
    strands: Vec<Strand>,
    colliders: Vec<Collider>,
    seams: Vec<Seam>,
    root: Option<(Vec3, Quat)>,
}

struct Strand {
    nodes: Vec<Node>,
    /// Body joint that holds the strand.
    anchor: usize,
    stiffness: f32,
    damping: f32,
    gravity: f32,
    air: f32,
    limit: f32,
    sheet: bool,
}

/// One joint, simulated by the point at its far end.
struct Node {
    joint: usize,
    /// Rest direction and length towards the far end.
    dir: Vec3,
    len: f32,
    /// Sideways pull of gravity that the modelled shape already accounts for.
    sag: Vec3,
    pos: Vec3,
    prev: Vec3,
    /// (collider, distance to keep). Never more than the rest distance, so the modelled shape is always reachable.
    keep: Vec<(usize, f32)>,
}

/// Keeps two points of neighbouring strips together.
struct Seam {
    a: (usize, usize),
    b: (usize, usize),
    len: f32,
}

impl Springs {
    pub fn new(model: &Model) -> Self {
        let mut strands: Vec<_> = model.chains.iter().map(|c| Strand::new(model, c)).collect();
        let mut seams = vec![];
        for (k, c) in model.chains.iter().enumerate().filter(|(_, c)| c.sewn) {
            (strands[k - 1].sheet, strands[k].sheet) = (true, true);
            let rows = c.joints.len().min(strands[k - 1].nodes.len());
            // Straight across, plus both diagonals so that the sheet does not shear.
            let pairs = (0..rows).flat_map(|i| [(i, i), (i, i + 1), (i + 1, i)]).filter(|(i, j)| i.max(j) < &rows);
            for (i, j) in pairs {
                let len = strands[k - 1].nodes[i].pos.distance(strands[k].nodes[j].pos);
                seams.push(Seam { a: (k - 1, i), b: (k, j), len });
            }
        }
        Self { strands, colliders: model.colliders.clone(), seams, root: None }
    }

    /// The next step starts from the rest shape, at rest.
    pub fn reset(&mut self) {
        self.root = None;
    }

    /// `s` holds the solved body; the joints of every strand are written back to it.
    pub fn step(&mut self, h: f32, s: &mut Skeleton, root: (Vec3, Quat), wind: Vec3) {
        let last = self.root.replace(root).filter(|last| last.0.distance(root.0) < TELEPORT);
        let colliders: Vec<_> = self.colliders.iter().map(|c| (s.point(c.joint, c.a), s.point(c.joint, c.b))).collect();
        for strand in &mut self.strands {
            match last {
                Some(last) => strand.carry(last, root, h),
                None => strand.settle(s),
            }
            strand.advance(h, s, wind, &colliders);
        }
        for _ in 0..SEAM_PASSES {
            self.pull_seams();
            for strand in self.strands.iter_mut().filter(|s| s.sheet) {
                strand.constrain(s, &colliders);
            }
        }
    }

    fn pull_seams(&mut self) {
        for Seam { a, b, len } in &self.seams {
            let (pa, pb) = (self.strands[a.0].nodes[a.1].pos, self.strands[b.0].nodes[b.1].pos);
            let d = pb - pa;
            let now = d.length().max(1e-6);
            let fix = d * (0.5 * (1.0 - now.clamp(len * SEAM.0, len * SEAM.1) / now));
            self.strands[a.0].nodes[a.1].pos += fix;
            self.strands[b.0].nodes[b.1].pos -= fix;
        }
    }
}

impl Strand {
    fn new(model: &Model, c: &Chain) -> Self {
        let ends = c.joints.iter().skip(1).map(|&j| model.joints[j].pos).chain([c.tip]);
        let node = |(&joint, end): (&usize, Vec3)| {
            let offset = end - model.joints[joint].pos;
            let dir = offset.normalize_or(Vec3::NEG_Y);
            let reach = |k: &Collider| (k.radius + c.radius).min(end.distance(closest(k.a, k.b, end)));
            let keep = model.colliders.iter().map(reach).enumerate().filter(|(_, d)| *d > 0.01).collect();
            Node { joint, dir, len: offset.length().max(1e-3), sag: Vec3::NEG_Y.reject_from_normalized(dir), pos: end, prev: end, keep }
        };
        Self {
            nodes: c.joints.iter().zip(ends).map(node).collect(),
            anchor: model.joints[c.joints[0]].parent.unwrap_or(0),
            stiffness: c.stiffness,
            damping: c.damping,
            gravity: c.gravity,
            air: c.air,
            limit: c.limit,
            sheet: false,
        }
    }

    fn carry(&mut self, from: (Vec3, Quat), to: (Vec3, Quat), h: f32) {
        let travel = to.0.distance(from.0);
        let share = CARRY.max(1.0 - MAX_DRAUGHT * h / travel.max(1e-6));
        let (shift, turn) = ((to.0 - from.0) * share, Quat::IDENTITY.slerp(to.1 * from.1.inverse(), CARRY));
        for n in &mut self.nodes {
            for p in [&mut n.pos, &mut n.prev] {
                *p = from.0 + turn * (*p - from.0) + shift;
            }
        }
    }

    fn settle(&mut self, s: &Skeleton) {
        for n in &mut self.nodes {
            n.pos = s.point(self.anchor, s.rest(n.joint) + n.dir * n.len);
            n.prev = n.pos;
        }
    }

    /// Integrates one step and leaves the strand in a valid shape.
    fn advance(&mut self, h: f32, s: &mut Skeleton, wind: Vec3, colliders: &[(Vec3, Vec3)]) {
        let keep_speed = (-self.damping * h).exp();
        let body = s.rot(self.anchor);
        for i in 0..self.nodes.len() {
            let n = &mut self.nodes[i];
            let (base, frame) = s.follow(n.joint);
            let speed = ((n.pos - n.prev) / h).clamp_length_max(MAX_SPEED) * keep_speed;
            let pull = (base + frame * n.dir * n.len - n.pos) * self.stiffness;
            let weight = (Vec3::NEG_Y - body * n.sag) * self.gravity;
            n.prev = n.pos;
            n.pos += (speed + (pull + weight + (wind - speed) * self.air) * h) * h;
            self.constrain_node(i, s, colliders);
        }
    }

    fn constrain(&mut self, s: &mut Skeleton, colliders: &[(Vec3, Vec3)]) {
        for i in 0..self.nodes.len() {
            self.constrain_node(i, s, colliders);
        }
    }

    /// Length, bend and contacts of one node; then its joint follows.
    fn constrain_node(&mut self, i: usize, s: &mut Skeleton, colliders: &[(Vec3, Vec3)]) {
        let n = &mut self.nodes[i];
        let (base, frame) = s.follow(n.joint);
        let rest = frame * n.dir;
        let mut to = limit_angle(rest, n.pos - base, self.limit) * n.len;
        for _ in 0..CONTACT_PASSES {
            for &(k, distance) in &n.keep {
                let (a, b) = colliders[k];
                let near = closest(a, b, base + to);
                let out = base + to - near;
                if out.length_squared() < distance * distance {
                    to = (near + out.normalize_or(rest) * distance - base).normalize_or(rest) * n.len;
                }
            }
        }
        n.pos = base + to;
        s.set(n.joint, base, Quat::from_rotation_arc(rest, to / n.len) * frame);
    }
}

/// Unit vector along `v`, at most `limit` radians away from `rest`.
fn limit_angle(rest: Vec3, v: Vec3, limit: f32) -> Vec3 {
    let v = v.normalize_or(rest);
    let angle = rest.angle_between(v);
    if angle <= limit {
        return v;
    }
    let axis = rest.cross(v).normalize_or(rest.any_orthonormal_vector());
    Quat::from_axis_angle(axis, limit) * rest
}

/// Point of the segment `a`-`b` closest to `p`.
fn closest(a: Vec3, b: Vec3, p: Vec3) -> Vec3 {
    let ab = b - a;
    a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f32 = 1.0 / 60.0;

    struct Rig {
        s: Skeleton,
        springs: Springs,
    }

    impl Rig {
        fn new() -> Self {
            let model = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
            Self { s: Skeleton::new(&model), springs: Springs::new(&model) }
        }
        fn step(&mut self, pos: Vec3, rot: Quat, pose: &Pose, wind: Vec3) {
            self.s.pose(pos, rot, pose);
            self.springs.step(H, &mut self.s, (pos, rot), wind);
        }
        fn ends(&self) -> Vec<Vec3> {
            self.springs.strands.iter().flat_map(|s| s.nodes.iter().map(|n| n.pos)).collect()
        }
        /// Largest distance between a simulated point and where the unbent model would put it.
        fn stretch(&self) -> f32 {
            let rest = self.springs.strands.iter().flat_map(|s| s.nodes.iter().map(|n| self.s.point(s.anchor, self.s.rest(n.joint) + n.dir * n.len)));
            self.ends().iter().zip(rest).map(|(a, b)| a.distance(b)).fold(0.0, f32::max)
        }
        /// Deepest penetration into the body, beyond what the rest shape already has.
        fn depth(&self) -> f32 {
            let mut deepest = 0.0f32;
            for n in self.springs.strands.iter().flat_map(|s| &s.nodes) {
                for &(i, distance) in &n.keep {
                    let c = &self.springs.colliders[i];
                    let near = closest(self.s.point(c.joint, c.a), self.s.point(c.joint, c.b), n.pos);
                    deepest = deepest.max(distance - near.distance(n.pos));
                }
            }
            deepest
        }
    }

    #[test]
    fn stays_in_shape_when_standing_still() {
        let mut r = Rig::new();
        for _ in 0..300 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        assert!(r.stretch() < 0.01, "drifted {}", r.stretch());
    }

    #[test]
    fn survives_violent_motion_and_comes_back() {
        let mut r = Rig::new();
        for n in 0..600u32 {
            let t = n as f32 * H;
            let mut pose = Pose::default();
            pose.rot[5] = Quat::from_rotation_x((t * 9.0).sin() * 0.8) * Quat::from_rotation_y((t * 13.0).sin());
            pose.rot[1] = Quat::from_rotation_x((t * 7.0).sin() * 0.7);
            let pos = vec3((t * 5.0).sin() * 3.0, (t * 11.0).cos().abs() * 2.0, t * 8.0);
            r.step(pos, Quat::from_rotation_y((n / 20) as f32 * 2.6), &pose, vec3(9.0, 0.0, -9.0));
            for p in r.ends() {
                assert!(p.is_finite() && p.distance(pos) < 3.0, "strand escaped to {p} at step {n}");
            }
        }
        let end = vec3(0.0, 0.0, 80.0);
        for _ in 0..300 {
            r.step(end, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        assert!(r.stretch() < 0.02, "did not settle: {}", r.stretch());
    }

    #[test]
    fn stays_out_of_the_body() {
        let mut r = Rig::new();
        let mut worst = 0.0f32;
        for n in 0..600u32 {
            let t = n as f32 * H;
            let mut pose = Pose::default();
            pose.rot[1] = Quat::from_rotation_x((t * 2.0).sin() * 0.5);
            pose.rot[5] = Quat::from_rotation_x((t * 3.0).sin() * 0.4);
            pose.rot[14] = Quat::from_rotation_x(-(t * 6.0).sin());
            pose.rot[18] = Quat::from_rotation_x((t * 6.0).sin());
            r.step(vec3(0.0, 0.0, t * 5.0), Quat::IDENTITY, &pose, vec3(2.0, 0.0, 1.0));
            worst = worst.max(r.depth());
        }
        assert!(worst < 0.02, "penetrated {worst}");
    }

    #[test]
    fn sewn_strips_stay_together() {
        let mut r = Rig::new();
        assert!(!r.springs.seams.is_empty());
        for n in 0..600u32 {
            let t = n as f32 * H;
            let turn = Quat::from_rotation_y((t * 2.0).sin() * 2.0);
            let gust = vec3((t * 3.0).sin(), 0.4, (t * 1.7).cos()) * 5.0;
            r.step(vec3(0.0, (t * 4.0).sin().abs(), t * 5.0), turn, &Pose::default(), gust);
            for s in &r.springs.seams {
                let (a, b) = (r.springs.strands[s.a.0].nodes[s.a.1].pos, r.springs.strands[s.b.0].nodes[s.b.1].pos);
                assert!(a.distance(b) < s.len * 1.4 + 0.02, "torn at step {n}: {} instead of {}", a.distance(b), s.len);
            }
        }
    }

    #[test]
    fn teleport_and_reset_have_no_whiplash() {
        let mut r = Rig::new();
        for _ in 0..60 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        for k in 0..2 {
            let to = Vec3::splat(100.0 * (k + 1) as f32);
            if k == 1 {
                r.springs.reset();
            }
            for _ in 0..10 {
                r.step(to, Quat::from_rotation_y(2.0), &Pose::default(), Vec3::ZERO);
                assert!(r.stretch() < 0.02, "whiplash of {}", r.stretch());
            }
        }
    }
}
