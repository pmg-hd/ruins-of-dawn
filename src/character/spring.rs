//! Secondary motion of hair and cloth: Verlet strands in world space, pulled towards their rest shape and kept out of the body.
use super::{
    model::{Collider, Model},
    skeleton::Skeleton,
};
use crate::types::*;

/// Share of the root motion that strands follow rigidly. At 0 a run would blow the hair flat; at 1 it would look frozen.
const CARRY: f32 = 0.72;
/// Longest root jump in one step that still counts as movement.
const TELEPORT: f32 = 1.5;
const MAX_SPEED: f32 = 12.0;
/// Restoring the length after a push can sink the point again; a few passes converge.
const CONTACT_PASSES: u32 = 4;

pub struct Springs {
    strands: Vec<Strand>,
    colliders: Vec<Collider>,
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
}

/// One joint, simulated by the point at its far end.
struct Node {
    joint: usize,
    /// Rest direction and length towards the far end.
    dir: Vec3,
    len: f32,
    pos: Vec3,
    prev: Vec3,
    /// (collider, distance to keep). Never more than the rest distance, so the modelled shape is always reachable.
    keep: Vec<(usize, f32)>,
}

impl Springs {
    pub fn new(model: &Model) -> Self {
        let strands = model.chains.iter().map(|c| {
            let ends = c.joints.iter().skip(1).map(|&j| model.joints[j].pos).chain([c.tip]);
            let nodes = c.joints.iter().zip(ends).map(|(&joint, end)| {
                let offset = end - model.joints[joint].pos;
                let keep = model.colliders.iter().enumerate()
                    .map(|(i, k)| (i, (k.radius + c.radius).min(end.distance(closest(k.a, k.b, end)))))
                    .filter(|(_, d)| *d > 0.01)
                    .collect();
                Node { joint, dir: offset.normalize_or(Vec3::NEG_Y), len: offset.length().max(1e-3), pos: end, prev: end, keep }
            }).collect();
            let anchor = model.joints[c.joints[0]].parent.unwrap_or(0);
            Strand { nodes, anchor, stiffness: c.stiffness, damping: c.damping, gravity: c.gravity, air: c.air, limit: c.limit }
        }).collect();
        Self { strands, colliders: model.colliders.clone(), root: None }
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
                Some(last) => strand.carry(last, root),
                None => strand.settle(s),
            }
            strand.step(h, s, wind, &colliders);
        }
    }
}

impl Strand {
    fn carry(&mut self, from: (Vec3, Quat), to: (Vec3, Quat)) {
        let turn = to.1 * from.1.inverse();
        for n in &mut self.nodes {
            for p in [&mut n.pos, &mut n.prev] {
                *p = p.lerp(to.0 + turn * (*p - from.0), CARRY);
            }
        }
    }

    fn settle(&mut self, s: &Skeleton) {
        for n in &mut self.nodes {
            n.pos = s.point(self.anchor, s.rest(n.joint) + n.dir * n.len);
            n.prev = n.pos;
        }
    }

    fn step(&mut self, h: f32, s: &mut Skeleton, wind: Vec3, colliders: &[(Vec3, Vec3)]) {
        // The model already hangs at rest, so gravity only acts as far as the body leans.
        let lean = (Vec3::NEG_Y - s.rot(self.anchor) * Vec3::NEG_Y) * self.gravity;
        let keep_speed = (-self.damping * h).exp();
        for n in &mut self.nodes {
            let (base, frame) = s.follow(n.joint);
            let rest = frame * n.dir;
            let speed = ((n.pos - n.prev) / h).clamp_length_max(MAX_SPEED) * keep_speed;
            let pull = (base + rest * n.len - n.pos) * self.stiffness;
            let speed = speed + (pull + lean + (wind - speed) * self.air) * h;
            let mut to = limit_angle(rest, n.pos + speed * h - base, self.limit) * n.len;
            for _ in 0..CONTACT_PASSES {
                for &(i, distance) in &n.keep {
                    let (a, b) = colliders[i];
                    let near = closest(a, b, base + to);
                    let out = base + to - near;
                    if out.length_squared() < distance * distance {
                        to = (near + out.normalize_or(rest) * distance - base).normalize_or(rest) * n.len;
                    }
                }
            }
            n.prev = n.pos;
            n.pos = base + to;
            s.set(n.joint, base, Quat::from_rotation_arc(rest, to / n.len) * frame);
        }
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
