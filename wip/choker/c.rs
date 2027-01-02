//! Her choker: a leather strap that lies loose around the neck and a compass that hangs from it by a link.
//! They weigh what they look like, feel every start, stop and turn of her body, and rest on her skin or on whatever
//! she wears at the throat. Everything happens in a frame that rides on her neck, in the coordinates of the bind pose,
//! so a run or a teleport cannot tear them off. The meshes come from tools/kaia_choker.py.
use super::{model::Model, skeleton::Skeleton};
use crate::types::*;
use glam::Mat3;
use std::f32::consts::TAU;

/// Joints of the strap; the first one is at her throat.
const LINKS: usize = 16;
pub(super) const PREFIX: &str = "choker_";
/// Axis of the neck in the bind pose.
const AXIS: f32 = -0.010;
/// Half the width of the strap and the air under it.
const HALF: f32 = 0.008;
const GROUND: f32 = 0.0004;
/// No neck is thinner than this.
const BARE: f32 = 0.024;
/// The strap is this much longer than the way around her neck.
const SLACK: f32 = 1.02;
/// Cloth within this distance of her neck lies under the strap. A wider collar stands around it.
const SNUG: f32 = 0.007;
/// From the loop of the compass down to its middle, and to its centre of mass.
const HUB: f32 = 0.0225;
const MASS: f32 = 0.0238;
/// Points that touch what lies below it, from the middle, and their thickness.
const TIPS: [Vec3; 9] = [
    vec3(0.0185, 0.0, 0.0), vec3(-0.0185, 0.0, 0.0), vec3(0.0, -0.027, 0.0), vec3(0.0, 0.0165, 0.0), Vec3::ZERO,
    vec3(0.0087, -0.0087, 0.0), vec3(-0.0087, -0.0087, 0.0), vec3(0.0087, 0.0087, 0.0), vec3(-0.0087, 0.0087, 0.0),
];
/// The links let it turn this far from the strap, as a cosine. It never shows its back.
const TWIST: f32 = 0.25;
const THICK: f32 = 0.0021;
/// Inverse masses of one link and of the compass, 1/kg, and its squared radii of gyration.
const LIGHT: f32 = 480.0;
const HEAVY: f32 = 120.0;
const GYRATION: Vec3 = vec3(6.5e-5, 6.5e-5, 1.25e-4);
const GRAVITY: f32 = 9.81;
/// Steps per call and passes over the constraints in each.
const STEPS: usize = 7;
const PASSES: usize = 5;
/// Changes of her speed and of her turning in one call beyond these are cuts, not movement.
const MAX_JOLT: f32 = 3.5;
const MAX_SPIN: f32 = 14.0;
const TELEPORT: f32 = 1.5;
/// Nothing around her neck gets faster than this, m/s, nor leaves her faster than that when it was pushed out of her.
const FAST: f32 = 3.0;
/// Leather grips the skin; polished silver slides.
const GRIP: f32 = 0.6;
const SLIDE: f32 = 0.02;
const ROUND: f32 = 0.12;
const HOME: f32 = 0.03;
/// Her jaw stops the strap here.
const JAW: f32 = 1.431;
/// Her chin, for when she hangs head down.
const CHIN: (Vec3, f32) = (vec3(0.0, 1.462, 0.030), 0.036);

//TUNE
macro_rules! tune { ($k:literal, $d:expr) => {{ static V: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var($k).ok().and_then(|s| s.parse().ok()).unwrap_or($d as f32)) }} }
//ENDTUNE

/// Outermost height over a plane, or radius around an axis when it wraps.
struct Relief {
    size: [usize; 2],
    from: Vec2,
    step: Vec2,
    wraps: bool,
    cells: Vec<f32>,
    /// Weights of the splines that go through the cells.
    knots: Vec<f32>,
}

impl Relief {
    fn new(size: [usize; 2], from: Vec2, to: Vec2, wraps: bool) -> Self {
        let n = vec2(if wraps { size[0] as f32 } else { size[0] as f32 - 1.0 }, size[1] as f32 - 1.0);
        Self { size, from, step: (to - from) / n, wraps, cells: vec![f32::NEG_INFINITY; size[0] * size[1]], knots: vec![f32::NEG_INFINITY; size[0] * size[1]] }
    }

    /// Angle around the neck in turns, height and radius.
    fn around(p: Vec3) -> Vec3 {
        vec3(p.x.atan2(p.z - AXIS) / TAU, p.y, p.x.hypot(p.z - AXIS))
    }

    /// Raises the cells under a triangle of (place, place, height).
    fn fill(&mut self, mut t: [Vec3; 3]) {
        if self.wraps {
            for k in 1..3 {
                t[k].x -= (t[k].x - t[0].x).round();
            }
        }
        let q = t.map(|p| (p.truncate() - self.from) / self.step);
        let (e, f) = (q[1] - q[0], q[2] - q[0]);
        let det = e.perp_dot(f);
        if det.abs() < 1e-7 {
            return;
        }
        let (lo, hi) = (q[0].min(q[1]).min(q[2]).ceil(), q[0].max(q[1]).max(q[2]).floor());
        for j in (lo.y.max(0.0) as i32)..=(hi.y.min(self.size[1] as f32 - 1.0) as i32) {
            for i in (lo.x.max(-500.0) as i32)..=(hi.x.min(500.0) as i32) {
                let Some(column) = self.column(i) else { continue };
                let d = vec2(i as f32, j as f32) - q[0];
                let (v, w) = (d.perp_dot(f) / det, e.perp_dot(d) / det);
                if v >= -1e-3 && w >= -1e-3 && v + w <= 1.001 {
                    let cell = &mut self.cells[j as usize * self.size[0] + column];
                    *cell = cell.max(t[0].z + v * (t[1].z - t[0].z) + w * (t[2].z - t[0].z));
                }
            }
        }
    }

    /// Skin that a collar hides is not in the model. Around a neck it goes on from one side to the other.
    fn close(&mut self) {
        let n = self.size[0];
        for row in self.cells.chunks_exact_mut(n) {
            row.iter_mut().filter(|h| **h < BARE).for_each(|h| *h = f32::NEG_INFINITY);
            let Some(start) = row.iter().position(|h| h.is_finite()) else { continue };
            let mut last = start;
            for i in start + 1..=start + n {
                let h = row[i % n];
                if h.is_finite() {
                    let from = row[last % n];
                    for k in last + 1..i {
                        row[k % n] = from + (h - from) * (k - last) as f32 / (i - last) as f32;
                    }
                    last = i;
                }
            }
        }
        // Rows that her skin did not reach go on from the next one towards the middle.
        for j in (self.size[1] / 2..self.size[1] - 1).chain((n..n + self.size[1] / 2).rev()) {
            let (from, to) = if j < self.size[1] { (j, j + 1) } else { (j - n + 1, j - n) };
            if !self.cells[to * n].is_finite() {
                self.cells.copy_within(from * n..(from + 1) * n, to * n);
            }
        }
    }

    /// The strap bridges whatever is narrower than itself: what its middle feels when it lies along the slope.
    fn band(&mut self) {
        let (n, m) = (self.size[0], self.size[1] as i32);
        let wide = (HALF / self.step.y).round() as i32;
        for j in 0..m {
            for i in 0..n {
                let h = |e: i32| self.cells[(j + e).clamp(0, m - 1) as usize * n + i];
                let slope = (h(wide) - h(-wide)) / (2 * wide) as f32;
                self.knots[j as usize * n + i] = (-wide..=wide).map(|e| h(e) - slope * e as f32).fold(f32::NEG_INFINITY, f32::max);
            }
        }
    }

    fn knit(&mut self) {
        let [n, m] = self.size;
        for j in 0..m {
            for i in 0..n {
                let h = self.cells[j * n + i];
                let bend = |a: f32, b: f32| if (a + b).is_finite() { a + b - 2.0 * h } else { 0.0 };
                let x = if self.wraps { bend(self.cells[j * n + (i + n - 1) % n], self.cells[j * n + (i + 1) % n]) }
                    else if (1..n - 1).contains(&i) { bend(self.cells[j * n + i - 1], self.cells[j * n + i + 1]) } else { 0.0 };
                let y = if (1..m - 1).contains(&j) { bend(self.cells[j * n + i - n], self.cells[j * n + i + n]) } else { 0.0 };
                self.knots[j * n + i] = h - if h.is_finite() { (x + y) / 8.0 } else { 0.0 };
            }
        }
    }

    fn column(&self, i: i32) -> Option<usize> {
        let n = self.size[0] as i32;
        if self.wraps { Some(i.rem_euclid(n) as usize) } else { (0..n).contains(&i).then_some(i as usize) }
    }

    /// Height at a place, if the surface covers it. Around a neck it goes on above and below.
    fn at(&self, p: Vec2) -> Option<f32> {
        let mut q = (p - self.from) / self.step;
        if self.wraps {
            q.y = q.y.clamp(0.0, self.size[1] as f32 - 1.0);
        }
        let (c, t) = (q.floor(), q - q.floor());
        let (mut sum, mut share) = (0.0, 0.0);
        for (i, j, w) in [(0, 0, (1.0 - t.x) * (1.0 - t.y)), (1, 0, t.x * (1.0 - t.y)), (0, 1, (1.0 - t.x) * t.y), (1, 1, t.x * t.y)] {
            let (Some(x), y) = (self.column(c.x as i32 + i), c.y as i32 + j) else { continue };
            if !(0..self.size[1] as i32).contains(&y) {
                continue;
            }
            let h = self.cells[y as usize * self.size[0] + x];
            if h.is_finite() && w > 0.0 {
                sum += h * w;
                share += w;
            }
        }
        (share > 0.2).then(|| sum / share)
    }

    /// Slope along both directions and height of the surface with its edges rounded. What rests on it needs both to
    /// belong together: a push along any other direction than its slope would drive things around for ever.
    fn round(&self, p: Vec2) -> Option<Vec3> {
        let mut q = (p - self.from) / self.step;
        if self.wraps {
            q.y = q.y.clamp(0.0, self.size[1] as f32 - 1.0);
        }
        let (c, t) = (q.round(), q - q.round());
        let (mut sum, mut share) = (Vec3::ZERO, Vec3::ZERO);
        // Quadratic splines, their slopes and values.
        let spline = |t: f32| [vec2(t - 0.5, 0.5 * (0.5 - t) * (0.5 - t)), vec2(-2.0 * t, 0.75 - t * t), vec2(t + 0.5, 0.5 * (0.5 + t) * (0.5 + t))];
        let (along, up) = (spline(t.x), spline(t.y));
        for (j, v) in up.into_iter().enumerate() {
            let y = c.y as i32 + j as i32 - 1;
            if !(0..self.size[1] as i32).contains(&y) {
                continue;
            }
            for (i, u) in along.into_iter().enumerate() {
                let Some(x) = self.column(c.x as i32 + i as i32 - 1) else { continue };
                let h = self.knots[y as usize * self.size[0] + x];
                if h.is_finite() {
                    let w = vec3(u.x * v.y, u.y * v.x, u.y * v.y);
                    sum += w * h;
                    share += w;
                }
            }
        }
        (share.z > 0.2).then(|| {
            let h = sum.z / share.z;
            ((sum - share * h).truncate() / share.z / self.step).extend(h)
        })
    }
}

/// Leaves only the triangles on top of the others and in `relief` their height.
fn top(mut list: Vec<[u32; 3]>, at: &impl Fn(&[u32; 3]) -> [Vec3; 3], map: impl Fn(Vec3) -> Vec3, relief: &mut Relief) -> Vec<[u32; 3]> {
    /// Layers this close may change places when she moves.
    const CLOSE: f32 = 0.003;
    list.iter().for_each(|t| relief.fill(at(t).map(&map)));
    list.retain(|t| {
        let mut p = at(t).map(&map);
        if relief.wraps {
            (1..3).for_each(|k| p[k].x -= (p[k].x - p[0].x).round());
        }
        // Counterclockwise from outside: along the angle and up, or to her left and up.
        (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate()) > 0.0
            && p.iter().any(|q| relief.at(q.truncate()).is_none_or(|h| q.z > h - CLOSE))
    });
    list
}

/// Triangles of the dressed model that she carries under the choker, with their own copy of the points.
#[derive(Default)]
struct Patch {
    points: Vec<([u16; 4], [f32; 4], Vec3)>,
    triangles: Vec<[u16; 3]>,
}

impl Patch {
    fn new(model: &Model, triangles: &[[u32; 3]]) -> Self {
        let mut place = std::collections::HashMap::new();
        let mut patch = Self::default();
        for t in triangles {
            patch.triangles.push(t.map(|i| *place.entry(i).or_insert_with(|| {
                let v = &model.verts[i as usize];
                patch.points.push((v.joints, v.weights, v.pos.into()));
                patch.points.len() as u16 - 1
            })));
        }
        patch
    }

    /// Where the points are now, seen from the frame of the choker, and as `map` measures them.
    fn lay(&self, s: &Skeleton, frame: &Frame, relief: &mut Relief, map: impl Fn(Vec3) -> Vec3) {
        let at: Vec<_> = self.points.iter().map(|(joints, weights, rest)| {
            // Blend offsets from the neck. Weight quantisation on world coordinates
            // can otherwise move the collar by millimetres after a long cut.
            let offset: Vec3 = joints.iter().zip(weights).filter(|(_, w)| **w > 0.0)
                .map(|(&j, &w)| (s.point(j as usize, *rest) - frame.at) * w).sum();
            map(frame.origin + frame.turn.inverse() * offset)
        }).collect();
        relief.cells.fill(f32::NEG_INFINITY);
        self.triangles.iter().for_each(|t| relief.fill(t.map(|i| at[i as usize])));
        if relief.wraps {
            relief.close();
            relief.band();
        } else {
            relief.knit();
        }
    }
}

/// Rides on her neck. Its coordinates are those of the bind pose.
#[derive(Clone, Copy)]
struct Frame {
    at: Vec3,
    turn: Quat,
    origin: Vec3,
}

impl Frame {
    fn local(&self, p: Vec3) -> Vec3 {
        self.origin + self.turn.inverse() * (p - self.at)
    }
    fn world(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * (p - self.origin)
    }
}

/// What a point rests on during one step: it stays on the side of `n` beyond `at`.
#[derive(Clone, Copy, Default)]
struct Plane {
    n: Vec3,
    at: f32,
}

impl Plane {
    fn depth(&self, p: Vec3) -> f32 {
        self.at - self.n.dot(p)
    }
}

/// Where a point may touch, and how hard it was pushed out and held back there during one step, in kg m.
#[derive(Clone, Copy, Default)]
struct Touch {
    plane: Plane,
    load: f32,
    rub: Vec3,
}

#[derive(Clone, Copy, Default)]
struct Bead {
    pos: Vec3,
    was: Vec3,
    speed: Vec3,
    /// Out of the leather.
    normal: Vec3,
}

/// The compass. `pos` is its centre of mass.
#[derive(Clone, Copy, Default)]
struct Compass {
    pos: Vec3,
    turn: Quat,
    speed: Vec3,
    spin: Vec3,
}

impl Compass {
    /// Moves a point `arm` away from the centre of mass by `push`, as far as its weight and inertia allow.
    fn push(&mut self, arm: Vec3, push: Vec3) {
        self.pos += push * HEAVY;
        let torque = self.turn.inverse() * arm.cross(push);
        let turn = self.turn * (torque / GYRATION) * HEAVY;
        self.turn = (Quat::from_scaled_axis(turn) * self.turn).normalize();
    }

    /// Changes the speed of a point `arm` away from the centre of mass.
    fn kick(&mut self, arm: Vec3, push: Vec3) {
        self.speed += push * HEAVY;
        self.spin += self.turn * (self.turn.inverse() * arm.cross(push) / GYRATION) * HEAVY;
    }

    fn untwist(&mut self, face: Vec3) {
        let z = self.turn * Vec3::Z;
        let over = z.dot(face).clamp(-1.0, 1.0).acos() - TWIST.acos();
        if over > 0.0 {
            let axis = z.cross(face).try_normalize().unwrap_or(self.turn * Vec3::Y);
            self.turn = (Quat::from_axis_angle(axis, over) * self.turn).normalize();
        }
    }

    /// Inverse mass that a push along `n` at `arm` feels.
    fn lightness(&self, arm: Vec3, n: Vec3) -> f32 {
        let c = self.turn.inverse() * arm.cross(n);
        HEAVY * (1.0 + (c * c / GYRATION).element_sum())
    }

    /// From the centre of mass to a point given from the middle of the star.
    fn arm(&self, p: Vec3) -> Vec3 {
        self.turn * (p + Vec3::Y * (MASS - HUB))
    }
}

pub(super) struct Choker {
    first: usize,
    neck: usize,
    chest: usize,
    head: usize,
    origin: Vec3,
    /// Bind pose of the joints and, for the strap, of its frames.
    rest: Vec<Vec3>,
    bind: [Quat; LINKS],
    /// From the first link to the eye that holds the pendant, in the frame of that link.
    eye: Vec3,
    chain: f32,
    under: Patch,
    front: Patch,
    collar: Relief,
    chest_map: Relief,
    beads: [Bead; LINKS],
    compass: Compass,
    /// Between neighbouring links.
    length: f32,
    chin: Vec3,
    last: Option<(Frame, Vec3, Vec3)>,
    beat: bool,
}

/// Axes along the strap, up and out.
fn basis(along: Vec3, normal: Vec3) -> Quat {
    let x = along.normalize_or(Vec3::X);
    let y = normal.cross(x).normalize_or(Vec3::Y);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize()
}

impl Choker {
    /// The one that `model` wears, if any.
    pub fn new(model: &Model) -> Option<Self> {
        let first = model.joint(&format!("{PREFIX}0"))?;
        let rest: Vec<Vec3> = model.joints[first..].iter().take(LINKS + 2).map(|j| j.pos).collect();
        let (neck, chest, head) = (model.joint("neck")?, model.joint("upperChest")?, model.joint("head")?);
        if rest.len() != LINKS + 2 {
            return None;
        }
        let triangles = |names: &[&str], keep: &dyn Fn(Vec3) -> bool| -> Vec<[u32; 3]> {
            let parts = model.parts.iter().filter(|p| names.contains(&p.material.as_str()));
            parts.flat_map(|p| model.indices[p.start as usize..(p.start + p.count) as usize].chunks_exact(3))
                .map(|t| [t[0], t[1], t[2]])
                .filter(|t| t.iter().all(|&i| keep(model.verts[i as usize].pos.into())))
                .collect()
        };
        let at = |t: &[u32; 3]| t.map(|i| Vec3::from(model.verts[i as usize].pos));
        // What closes around her neck. The innermost layer counts, and whatever is tight on it.
        let mut collar = Relief::new([48, 23], vec2(0.0, 1.376), vec2(1.0, 1.431), true);
        let around = triangles(&["skin", "outfit", "garment"], &|p| (1.362..1.436).contains(&p.y) && p.x.hypot(p.z - AXIS) < 0.085);
        let mut inner = Relief::new([48, 23], vec2(0.0, 1.376), vec2(1.0, 1.431), true);
        for t in &around {
            // The smallest radius is the largest of the negative ones.
            inner.fill(at(t).map(|p| Relief::around(p) * vec3(1.0, 1.0, -1.0)));
        }
        let near = |t: &[u32; 3]| {
            let p = Relief::around(at(t).into_iter().sum::<Vec3>() / 3.0);
            inner.at(p.truncate()).is_none_or(|r| p.z + r < SNUG)
        };
        let snug = top(around.into_iter().filter(near).collect(), &at, Relief::around, &mut collar);
        collar.close();
        collar.band();
        // What the compass may lie on, whichever layer is outermost.
        let mut chest_map = Relief::new([33, 37], vec2(-0.064, 1.275), vec2(0.064, 1.419), false);
        let front = triangles(&["skin", "outfit", "garment"], &|p| (1.265..1.43).contains(&p.y) && p.x.abs() < 0.075 && p.z > -0.03);
        let front = top(front, &at, |p| p, &mut chest_map);
        let mut normals = [Vec3::ZERO; LINKS];
        for p in model.parts.iter().filter(|p| p.material == "choker") {
            for &i in &model.indices[p.start as usize..(p.start + p.count) as usize] {
                let v = &model.verts[i as usize];
                for (&j, &w) in v.joints.iter().zip(&v.weights).filter(|(j, _)| (first..first + LINKS).contains(&(**j as usize))) {
                    normals[j as usize - first] += Vec3::from(v.normal) * w;
                }
            }
        }
        let bind = std::array::from_fn(|i| basis(rest[(i + 1) % LINKS] - rest[(i + LINKS - 1) % LINKS], normals[i].normalize_or(rest[i].with_y(0.0))));
        let mut choker = Self {
            first, neck, chest, head,
            origin: model.joints[neck].pos,
            bind,
            eye: bind[0].inverse() * (rest[LINKS] - rest[0]),
            chain: rest[LINKS].distance(rest[LINKS + 1]),
            under: Patch::new(model, &snug),
            front: Patch::new(model, &front),
            collar, chest_map,
            beads: Default::default(),
            compass: Default::default(),
            length: 0.0,
            chin: CHIN.0,
            last: None,
            beat: false,
            rest,
        };
        // Closed in the hole of the buckle that fits what she wears there.
        let mut path = [Vec3::ZERO; LINKS];
        for i in 0..LINKS {
            choker.beads[i] = Bead { pos: choker.rest[i], normal: bind[i] * Vec3::Z, ..Default::default() };
        }
        for (i, p) in path.iter_mut().enumerate() {
            let out = choker.under(i).map_or(Vec3::ZERO, |plane| plane.n * plane.depth(choker.rest[i]).max(0.0));
            *p = choker.rest[i] + out;
        }
        choker.length = (0..LINKS).map(|i| path[i].distance(path[(i + 1) % LINKS])).sum::<f32>() / LINKS as f32 * tune!("SLACK", SLACK);
        Some(choker)
    }

    /// The next step starts from rest.
    pub fn reset(&mut self) {
        self.last = None;
    }

    fn frame(&self, s: &Skeleton) -> Frame {
        // Leather on skin: half of it turns with her head, the rest stays over the collarbones.
        Frame { at: s.point(self.neck, self.origin), turn: s.rot(self.chest).slerp(s.rot(self.neck), 0.4), origin: self.origin }
    }

    /// `s` holds the solved body with its clothes; the joints of the choker are written back to it.
    pub fn step(&mut self, h: f32, s: &mut Skeleton) {
        let frame = self.frame(s);
        let lost = self.beads.iter().any(|b| !(b.pos.distance(self.origin) < 0.15)) || !(self.compass.pos.distance(self.origin) < 0.25);
        let last = self.last.filter(|(f, ..)| !lost && f.at.distance(frame.at) < TELEPORT);
        // Alternate the two maps during motion. After a cut, settle on the new pose on both.
        self.beat = !self.beat;
        if self.beat || last.is_none() {
            self.under.lay(s, &frame, &mut self.collar, Relief::around);
        }
        if !self.beat || last.is_none() {
            self.front.lay(s, &frame, &mut self.chest_map, |p| p);
        }
        self.chin = frame.local(s.point(self.head, CHIN.0));
        let down = frame.turn.inverse() * (Vec3::NEG_Y * GRAVITY);
        if let Some((old, speed, spin)) = last {
            let moved = (frame.at - old.at) / h;
            let turned = ((frame.turn * old.turn.inverse()).to_scaled_axis() / h).clamp_length_max(MAX_SPIN);
            let back = frame.turn.inverse();
            let jolt = back * (moved - speed).clamp_length_max(MAX_JOLT);
            let (whirl, more) = (back * turned, back * (turned - spin));
            let n = tune!("STEPS", STEPS);
            for _ in 0..n as usize {
                self.advance(h / n, down, jolt / n, whirl, more / n);
            }
            self.last = Some((frame, moved, turned));
        } else {
            // As it would hang after a while.
            for i in 0..LINKS {
                self.beads[i] = Bead { pos: self.rest[i], was: self.rest[i], speed: Vec3::ZERO, normal: self.bind[i] * Vec3::Z };
            }
            let mut pos = self.rest[LINKS + 1] - Vec3::Y * MASS + Vec3::Z * 0.006;
            pos.z = TIPS.iter().filter_map(|t| self.chest_map.at((pos + *t).truncate())).fold(pos.z, |z, h| z.max(h + THICK));
            self.compass = Compass { pos, turn: Quat::IDENTITY, ..Default::default() };
            for n in 0..240 {
                self.advance(1.0 / 200.0, down, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
                if n < 180 {
                    // She puts it on straight.
                    self.compass.pos.x *= 0.95;
                    self.beads[0].pos.x *= 0.95;
                    self.beads.iter_mut().for_each(|b| b.speed *= 0.9);
                    self.compass.speed *= 0.95;
                    self.compass.spin *= 0.95;
                }
            }
            self.last = Some((frame, Vec3::ZERO, Vec3::ZERO));
        }
        self.write(s, &frame);
    }

    /// What pushes a thing at `p` that moves with `v` in the frame of her neck.
    fn pull(&self, p: Vec3, v: Vec3, dt: f32, down: Vec3, jolt: Vec3, whirl: Vec3, more: Vec3) -> Vec3 {
        let arm = p - self.origin;
        (down - whirl.cross(whirl.cross(arm)) - whirl.cross(v) * 2.0) * dt - jolt - more.cross(arm)
    }

    fn advance(&mut self, dt: f32, down: Vec3, jolt: Vec3, whirl: Vec3, more: Vec3) {
        let eye = self.eye();
        for i in 0..LINKS {
            let b = self.beads[i];
            let v = (b.speed + self.pull(b.pos, b.speed, dt, down, jolt, whirl, more)) * (-5.0 * dt).exp();
            self.beads[i].was = b.pos;
            self.beads[i].pos += v * dt;
        }
        let was = self.compass;
        let pull = self.pull(was.pos, was.speed, dt, down, jolt, whirl, more);
        let c = &mut self.compass;
        c.speed = (c.speed + pull) * (-0.7 * dt).exp();
        c.pos += c.speed * dt;
        // The links below the strap would rather not twist, and rub where they touch.
        let face = (self.beads[0].normal.with_y(0.0).normalize_or(Vec3::Z) + Vec3::Y * 0.35).normalize();
        c.spin = (c.spin - more + (was.turn * Vec3::Z).cross(face) * (55.0 * dt)) * (-2.6 * dt).exp();
        c.turn = (Quat::from_scaled_axis(c.spin * dt) * c.turn).normalize();
        c.untwist(face);
        let touch = |plane| Touch { plane, ..Default::default() };
        let mut ground: [Option<Touch>; LINKS] = std::array::from_fn(|i| self.under(i).map(touch));
        self.flatten(&ground);
        let mut rest = TIPS.map(|tip| self.below(self.compass.pos + self.compass.arm(tip)).map(touch));
        let mut pull = 0.0;
        for _ in 0..tune!("PASSES", PASSES) as usize {
            self.hold();
            for (b, t) in self.beads.iter_mut().zip(&mut ground) {
                b.pos.y = b.pos.y.min(JAW);
                let Some(t) = t else { continue };
                let load = (t.load + t.plane.depth(b.pos) / LIGHT).max(0.0);
                b.pos += t.plane.n * ((load - t.load) * LIGHT);
                let slip = (b.pos - b.was).reject_from_normalized(t.plane.n);
                let rub = (t.rub - slip / LIGHT).clamp_length_max(load * tune!("GRIP", GRIP));
                b.pos += (rub - t.rub) * LIGHT;
                (t.load, t.rub) = (load, rub);
            }
            for _ in 0..tune!("INNER", 2) as usize {
                if tune!("ORDER", 0) == 0.0 { self.hang(&mut pull); }
                self.lean_on(&mut rest, &was);
                if tune!("ORDER", 0) == 1.0 { self.hang(&mut pull); }
            }
        }
        let arm = self.compass.arm(Vec3::Y * HUB);
        let d = self.compass.pos + arm - self.eye();
        self.compass.pos -= d - d.clamp_length_max(self.chain);
        // What pushed things out of each other leaves no speed behind.
        for (b, t) in self.beads.iter_mut().zip(&ground) {
            b.speed = ((b.pos - b.was) / dt).clamp_length_max(FAST);
            if let Some(t) = t.filter(|t| t.load > 0.0 && tune!("BV", 1) > 0.0) {
                b.speed -= t.plane.n * b.speed.dot(t.plane.n);
            }
        }
        let eye = (self.eye() - eye) / dt;
        let c = &mut self.compass;
        c.speed = ((c.pos - was.pos) / dt).clamp_length_max(FAST);
        c.spin = ((c.turn * was.turn.inverse()).to_scaled_axis() / dt).clamp_length_max(60.0);
        for _ in 0..tune!("VPASSES", 2) as usize {
            if pull > 0.0 {
                let n = d.normalize_or(Vec3::Y);
                let v = (c.speed + c.spin.cross(arm) - eye).dot(n);
                c.kick(arm, n * (-v / c.lightness(arm, n)));
            }
            for (tip, t) in TIPS.into_iter().zip(&rest) {
                let Some(t) = t.filter(|t| t.load > 0.0) else { continue };
                let arm = c.arm(tip);
                let v = (c.speed + c.spin.cross(arm)).dot(t.plane.n);
                c.kick(arm, t.plane.n * (-v / c.lightness(arm, t.plane.n)));
            }
        }
    }

    /// Leather does not stretch and wants to stay round.
    fn hold(&mut self) {
        for i in (0..LINKS).chain((0..LINKS).rev()) {
            let next = (i + 1) % LINKS;
            let d = self.beads[next].pos - self.beads[i].pos;
            let fix = d * (0.5 * (1.0 - self.length / d.length().max(1e-6)));
            self.beads[i].pos += fix;
            self.beads[next].pos -= fix;
        }
        for i in 0..LINKS {
            let (a, b) = ((i + LINKS - 1) % LINKS, (i + 1) % LINKS);
            let curl = self.rest[i] - (self.rest[a] + self.rest[b]) * 0.5;
            let p = self.beads[i].pos;
            self.beads[i].pos += ((self.beads[a].pos + self.beads[b].pos) * 0.5 + curl - p) * tune!("ROUND", ROUND) + (self.rest[i] - p) * tune!("KEEP", HOME);
        }
    }

    fn eye(&self) -> Vec3 {
        self.beads[0].pos + (if tune!("EYE", 0) > 0.0 { self.bind[0] } else { self.axes(0) }) * self.eye
    }

    fn axes(&self, i: usize) -> Quat {
        basis(self.beads[(i + 1) % LINKS].pos - self.beads[(i + LINKS - 1) % LINKS].pos, self.beads[i].normal)
    }

    /// The link lets the loop of the compass go anywhere within its length.
    fn hang(&mut self, pull: &mut f32) {
        let arm = self.compass.arm(Vec3::Y * HUB);
        let d = self.compass.pos + arm - self.eye();
        let far = d.length();
        let n = d / far.max(1e-6);
        let old = *pull;
        *pull = (old + (far - self.chain) / (LIGHT + self.compass.lightness(arm, n))).max(0.0);
        let push = n * (*pull - old);
        self.beads[0].pos += push * LIGHT;
        self.compass.push(arm, -push);
    }

    /// Surface under link `i`. Both edges and the middle of the strap touch it.
    fn under(&self, i: usize) -> Option<Plane> {
        let b = &self.beads[i];
        let p = Relief::around(b.pos);
        let Vec3 { x, y, z } = self.collar.round(p.truncate())?;
        let out = vec3(b.pos.x, 0.0, b.pos.z - AXIS).normalize_or(Vec3::Z);
        let n = (out - Vec3::Y * y - Vec3::Y.cross(out) * (x / (TAU * p.z))).normalize();
        Some(Plane { n, at: n.dot(b.pos) + (z - p.z + GROUND) * n.dot(out) })
    }

    /// The strap lies flat on the neck.
    fn flatten(&mut self, ground: &[Option<Touch>; LINKS]) {
        let normals: [Vec3; LINKS] = std::array::from_fn(|i| {
            let out = (self.beads[i].pos - Vec3::Z * AXIS).with_y(0.0).normalize_or(Vec3::Z);
            let slope = ground[i].map_or(0.0, |t| t.plane.n.y / t.plane.n.dot(out));
            (out + Vec3::Y * slope.clamp(-1.0, 1.6)).normalize()
        });
        for i in 0..LINKS {
            let around = (normals[(i + LINKS - 1) % LINKS] + normals[i] * 2.0 + normals[(i + 1) % LINKS]).normalize();
            let b = &mut self.beads[i];
            b.normal = b.normal.lerp(around, tune!("LAG", 0.03)).normalize_or(around);
        }
    }

    /// Her chest, her clothes or, upside down, her chin: whatever is behind a point of the compass.
    fn below(&self, p: Vec3) -> Option<Plane> {
        let away = p - self.chin;
        if away.length() < CHIN.1 {
            let n = away.normalize_or(Vec3::Z);
            return Some(Plane { n, at: n.dot(self.chin) + CHIN.1 });
        }
        let Vec3 { x, y, z: h } = self.chest_map.round(p.truncate())?;
        // Anything deeper went past the edge of a collar.
        if h + THICK - p.z > 0.045 {
            return None;
        }
        let n = vec3(-x, -y, 1.0).normalize();
        Some(Plane { n, at: n.dot(p.truncate().extend(h)) + THICK * n.z })
    }

    fn lean_on(&mut self, rest: &mut [Option<Touch>; TIPS.len()], was: &Compass) {
        let c = &mut self.compass;
        for (tip, t) in TIPS.into_iter().zip(rest) {
            let Some(t) = t else { continue };
            let (arm, n) = (c.arm(tip), t.plane.n);
            let deep = t.plane.depth(c.pos + arm);
            if deep <= 0.0 && t.load == 0.0 {
                continue;
            }
            let load = (t.load * tune!("SUM", 1) + deep / c.lightness(arm, n)).max(0.0);
            t.load *= tune!("SUM", 1);
            c.push(arm, n * (load - t.load));
            let arm = c.arm(tip);
            let slip = (c.pos + arm - was.pos - was.arm(tip)).reject_from_normalized(n);
            let rub = (t.rub - slip / c.lightness(arm, slip.normalize_or_zero())).clamp_length_max(load * tune!("SLIDE", SLIDE));
            c.push(arm, rub - t.rub);
            (t.load, t.rub) = (load, rub);
        }
    }

    fn write(&self, s: &mut Skeleton, frame: &Frame) {
        for i in 0..LINKS {
            s.set(self.first + i, frame.world(self.beads[i].pos), frame.turn * self.axes(i) * self.bind[i].inverse());
        }
        let (eye, ring) = (self.eye(), self.compass.pos + self.compass.arm(Vec3::Y * HUB));
        // The link points from one to the other and shares the turn between them.
        let face = (self.beads[0].normal + self.compass.turn * Vec3::Z).normalize_or(Vec3::Z);
        let hang = |from: Vec3, to: Vec3, face: Vec3| {
            let y = (from - to).normalize_or(Vec3::Y);
            let x = y.cross(face).normalize_or(Vec3::X);
            Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
        };
        let link = hang(eye, ring, face) * hang(self.rest[LINKS], self.rest[LINKS + 1], Vec3::Z).inverse();
        s.set(self.first + LINKS, frame.world(eye), (frame.turn * link).normalize());
        s.set(self.first + LINKS + 1, frame.world(ring), (frame.turn * self.compass.turn).normalize());
    }
}

#[cfg(test)]
mod tests {
    use super::super::outfit::{Clothes, Outfit};
    use super::*;
    use crate::character::spring::Springs;

    const H: f32 = 1.0 / 60.0;

    fn dressed(outfit: Outfit, hat: bool) -> Model {
        let mut m = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
        Clothes { outfit, hat, choker: true }.apply(&mut m).unwrap();
        m
    }

    struct Worn {
        s: Skeleton,
        springs: Springs,
        /// Most that a piece of the strap, the strap and the chain stretched.
        worst: Vec3,
    }

    impl Worn {
        fn new(model: &Model) -> Self {
            Self { s: Skeleton::new(model), springs: Springs::new(model), worst: Vec3::ZERO }
        }
        fn step(&mut self, pos: Vec3, rot: Quat, pose: &Pose) {
            self.s.pose(pos, rot, pose);
            self.springs.step(H, &mut self.s, (pos, rot), Vec3::ZERO, [0.0; 4]);
        }
        fn choker(&self) -> &Choker {
            self.springs.choker().unwrap()
        }
        /// Everything is where a choker can be.
        fn check(&mut self, what: &str) {
            let c = self.springs.choker().unwrap();
            let mut long = (0.0f32, 0.0);
            for (i, b) in c.beads.iter().enumerate() {
                let p = Relief::around(b.pos);
                assert!(b.pos.is_finite() && (1.36..1.45).contains(&p.y) && (0.024..0.09).contains(&p.z), "{what}: link {i} at {}", b.pos);
                let gap = b.pos.distance(c.beads[(i + 1) % LINKS].pos) / c.length;
                long = (long.0.max((gap - 1.0).abs()), long.1 + gap / LINKS as f32);
            }
            let chain = c.eye().distance(c.compass.pos + c.compass.arm(Vec3::Y * HUB)) / c.chain;
            self.worst = self.worst.max(vec3(long.0, long.1 - 1.0, chain - 1.0));
            assert!(self.worst.x < 0.5 && self.worst.y < 0.12 && self.worst.z < 0.001, "{what}: stretched {}", self.worst);
            assert!((c.compass.turn.length() - 1.0).abs() < 1e-3);
        }
        /// How deep the strap and the compass are inside her or her clothes.
        fn buried(&self) -> (f32, f32) {
            let c = self.choker();
            let strap = (0..LINKS).filter_map(|i| Some(c.under(i)?.depth(c.beads[i].pos))).fold(0.0, f32::max);
            let star = TIPS.iter().filter_map(|&t| {
                let p = c.compass.pos + c.compass.arm(t);
                Some(c.chest_map.at(p.truncate())? + THICK - p.z)
            }).fold(0.0, f32::max);
            (strap, star)
        }
    }

    fn bend(list: &[(&str, Vec3)]) -> Pose {
        let mut pose = Pose::default();
        for (name, r) in list {
            pose.rot[BONE_NAMES.iter().position(|b| b == name).unwrap()] = Quat::from_scaled_axis(*r);
        }
        pose
    }

    #[test]
    fn lies_on_her_with_any_outfit() {
        for outfit in Outfit::ALL {
            for hat in [false, outfit == Outfit::Winter] {
                let mut w = Worn::new(&dressed(outfit, hat));
                for n in 0..180 {
                    w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default());
                    w.check(&format!("{outfit:?} {n}"));
                }
                let c = w.choker();
                let (strap, star) = w.buried();
                let (v, spin) = (c.compass.speed.length(), c.compass.spin.length());
                println!("{outfit:?}: {v:.4} m/s, {spin:.3} rad/s, length {:.1} mm, throat {:.4}, compass {:.4} {:?}, buried {:.2} {:.2} mm, {} points",
                    c.length * 16e3, c.beads[0].pos, c.compass.pos, c.compass.turn.to_euler(glam::EulerRot::YXZ), strap * 1e3, star * 1e3, c.under.points.len() + c.front.points.len());
                assert!(strap < 0.0012 && star < 0.0015, "{outfit:?}: {strap} m of the strap and {star} m of the compass inside her");
                assert!(c.compass.pos.x.abs() < 0.009 && c.compass.pos.y < c.beads[0].pos.y - 0.003, "{outfit:?}: it hangs at {}", c.compass.pos);
                assert!(v < 0.02 && spin < 1.0, "{outfit:?}: restless, {v} m/s and {spin} rad/s");
            }
        }
    }

    #[test]
    fn swings_when_she_stops_and_then_calms_down() {
        let mut w = Worn::new(&dressed(Outfit::Dive, false));
        let mut pos = Vec3::ZERO;
        for _ in 0..90 {
            pos.x += 5.0 * H;
            w.step(pos, Quat::IDENTITY, &Pose::default());
        }
        let hung = w.choker().compass.pos.x;
        let mut swing = (0.0f32, 0.0f32);
        for _ in 0..60 {
            w.step(pos, Quat::IDENTITY, &Pose::default());
            w.check("stop");
            let x = w.choker().compass.pos.x - hung;
            swing = (swing.0.max(x), swing.1.min(x));
            print!("{:.0} ", x * 1e3);
        }
        println!("swings {swing:?}, {}", w.worst);
        assert!(swing.0 > 0.008, "{swing:?}");
        let back = w.choker().compass.pos.x - hung;
        assert!(back < swing.0 * 0.4, "{back} of {swing:?}");
        for _ in 0..180 {
            w.step(pos, Quat::IDENTITY, &Pose::default());
        }
        let c = w.choker();
        assert!(c.compass.speed.length() < 0.02, "still at {} m/s", c.compass.speed.length());
    }

    #[test]
    fn follows_gravity_when_she_leans_over() {
        let mut w = Worn::new(&dressed(Outfit::Reef, false));
        let over = bend(&[("spine", Vec3::X * 0.8), ("chest", Vec3::X * 0.5)]);
        for n in 0..240 {
            let t = (n as f32 / 60.0).min(1.0);
            let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
            w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
            w.check("leaning");
        }
        // Off her chest, straight down from the strap.
        let c = w.choker();
        let hang = w.s.rot(c.neck) * (c.compass.pos - c.beads[0].pos);
        println!("hangs {hang}, {}", w.worst);
        assert!(-hang.y > 0.8 * hang.length(), "{hang}");
        // On her head it falls towards her chin.
        for n in 0..240 {
            let turn = Quat::from_rotation_x((n as f32 / 90.0).min(1.0) * std::f32::consts::PI);
            w.step(Vec3::Y * 2.0, turn, &Pose::default());
            w.check("head down");
        }
        println!("head down {}, {}", w.choker().compass.pos, w.worst);
        let c = w.choker();
        assert!(c.compass.pos.y > c.beads[0].pos.y, "{} under {}", c.compass.pos, c.beads[0].pos);
    }

    #[test]
    fn survives_anything_she_does() {
        for outfit in [Outfit::Expedition, Outfit::Winter, Outfit::Rain, Outfit::Sport, Outfit::Field, Outfit::Reef] {
            let mut w = Worn::new(&dressed(outfit, false));
            let (mut pos, mut deep) = (Vec3::ZERO, (0.0f32, 0.0f32));
            for n in 0..900u32 {
                let t = n as f32 * H;
                let beat = |k: f32, a: f32| (t * k + a).sin();
                pos += vec3(beat(3.1, 0.0) * 9.0, beat(5.3, 1.0) * 12.0, if n / 45 % 2 == 0 { 8.0 } else { -6.0 }) * H;
                if n % 200 == 199 {
                    pos += Vec3::splat(40.0);
                }
                let rot = Quat::from_rotation_y(beat(2.0, 0.4) * 4.0) * Quat::from_rotation_x(if n > 500 { beat(1.3, 0.0) * 3.0 } else { 0.0 });
                let pose = bend(&[("neck", vec3(beat(4.1, 0.0) * 0.35, beat(3.3, 2.0) * 0.5, 0.0)), ("head", vec3(beat(6.1, 1.0) * 0.3, beat(2.3, 2.0) * 0.6, 0.0)), ("spine", vec3(beat(2.9, 0.0) * 0.5, 0.0, beat(1.9, 0.0) * 0.4))]);
                w.step(pos, rot, &pose);
                w.check(&format!("{outfit:?} {n}"));
                let (a, b) = w.buried();
                deep = (deep.0.max(a), deep.1.max(b.min(0.045)));
            }
            println!("{outfit:?}: at most {:.1} and {:.1} mm inside, {}", deep.0 * 1e3, deep.1 * 1e3, w.worst);
            assert!(deep.0 < 0.004, "{outfit:?}: the strap sinks {} m", deep.0);
        }
    }

    #[test]
    fn a_cut_leaves_it_hanging() {
        let mut w = Worn::new(&dressed(Outfit::Casual, false));
        (0..60).for_each(|_| w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default()));
        let calm = w.choker().compass.pos;
        for k in 1..4 {
            if k == 2 {
                w.springs.reset();
            }
            for _ in 0..30 {
                w.step(Vec3::splat(70.0 * k as f32), Quat::from_rotation_y(k as f32), &Pose::default());
                let now = w.choker().compass.pos;
                assert!(now.distance(calm) < 0.009, "{now} after the cut, {calm} before");
            }
        }
    }

    /// `cargo test --release choker::tests::cost -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn cost() {
        for outfit in Outfit::ALL {
            let mut m = dressed(outfit, false);
            let mut w = Worn::new(&m);
            let t = std::time::Instant::now();
            (0..600).for_each(|n| w.step(Vec3::Z * n as f32 * 0.08, Quat::IDENTITY, &Pose::default()));
            let with = t.elapsed();
            m = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
            Clothes { outfit, hat: false, choker: false }.apply(&mut m).unwrap();
            let mut w = Worn::new(&m);
            let t = std::time::Instant::now();
            (0..600).for_each(|n| w.step(Vec3::Z * n as f32 * 0.08, Quat::IDENTITY, &Pose::default()));
            println!("{outfit:?}: {:.0} us a step, {:.0} without", with.as_micros() as f32 / 600.0, t.elapsed().as_micros() as f32 / 600.0);
        }
    }

    //TRACE
    #[test]
    fn yy_trace() {
        let e = |k: &str| std::env::var(k).unwrap_or_default();
        let num = |k: &str, d: f32| e(k).parse().unwrap_or(d);
        let outfit = Outfit::ALL.into_iter().find(|o| format!("{o:?}") == e("OUT")).unwrap();
        let (seed, k) = (num("SEED", 1.0), num("K", 0.0) as i32);
        let r = |n: f32| { let x = ((seed * 7.13 + k as f32 * 12.9898 + n * 78.233).sin() * 43758.547).fract(); x * 2.0 - x.signum() };
        let over = match e("POSE").as_str() {
            "still" => bend(&[]),
            "head" => bend(&[("neck", vec3(0.1, 0.4, 0.0)), ("head", vec3(0.1, 0.5, 0.0))]),
            "bow" => bend(&[("spine", Vec3::X * 0.25), ("chest", Vec3::X * 0.2)]),
            "back" => bend(&[("spine", Vec3::X * -0.25)]),
            "side" => bend(&[("spine", Vec3::Z * 0.3)]),
            _ => bend(&[("neck", vec3(r(1.0) * 0.25, r(2.0) * 0.4, r(3.0) * 0.1)), ("head", vec3(r(4.0) * 0.25, r(5.0) * 0.5, 0.0)), ("spine", vec3(r(6.0) * 0.35, r(7.0) * 0.2, r(8.0) * 0.2)), ("chest", vec3(r(9.0) * 0.2, 0.0, r(10.0) * 0.1))]),
        };
        let mut w = Worn::new(&dressed(outfit, false));
        let (from, to, every) = (num("FROM", 0.0) as i32, num("TO", 720.0) as i32, num("EVERY", 60.0) as i32);
        for n in 0..to {
            let t = (n as f32 / 40.0).min(1.0);
            let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
            w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
            if n >= from && (n - from) % every == 0 {
                let c = w.choker();
                let tips: String = TIPS.iter().enumerate().map(|(i, t)| {
                    let p = c.compass.pos + c.compass.arm(*t);
                    c.below(p).map_or(format!("{i}:-- "), |q| format!("{i}:{:.1}({:.1},{:.1},{:.1}) ", q.depth(p) * 1e3, q.n.x, q.n.y, q.n.z))
                }).collect();
                let b = c.beads[0];
                let fast = (0..LINKS).max_by(|a, b| c.beads[*a].speed.length().total_cmp(&c.beads[*b].speed.length())).unwrap();
                let g = c.under(0).unwrap();
                println!("{n} pos {:.2} z {:.2} v {:.1} w {:.2} | b0 {:.2} n {:.2} d {:.2}({:.2}) v {:.1} eye {:.2} ch {:.3} | fast {fast} {:.1} d {:.2} | {}", c.compass.pos * 1e3, c.compass.turn * Vec3::Z, c.compass.speed.length() * 1e3, c.compass.spin, b.pos * 1e3, b.normal, g.depth(b.pos) * 1e3, g.n, b.speed.length() * 1e3, c.eye() * 1e3,
                    c.eye().distance(c.compass.pos + c.compass.arm(Vec3::Y * HUB)) / c.chain, c.beads[fast].speed * 1e3, c.under(fast).map_or(9.0, |g| g.depth(c.beads[fast].pos) * 1e3), if e("TIPS").is_empty() { String::new() } else { tips });
            }
        }
        let c = w.choker();
        println!("chain {:.4} eye {:.4} length {:.4}", c.chain, c.eye, c.length);
    }
    #[test]
    fn yy_poses() {
        let outs = std::env::var("OUTS").unwrap_or("Rain Winter Dive Field".into());
        let seeds = std::env::var("SEEDS").unwrap_or("1 2".into());
        std::thread::scope(|scope| for outfit in Outfit::ALL { if !outs.contains(&format!("{outfit:?}")) { continue } let seeds = &seeds; scope.spawn(move || {
            let model = dressed(outfit, false);
            let (mut list, mut bad, mut out, mut strap) = (vec![], 0, String::new(), 0.0f32);
            for seed in seeds.split(' ').map(|s| s.parse::<f32>().unwrap()) { for k in 0..24 {
                let r = |n: f32| { let x = ((seed * 7.13 + k as f32 * 12.9898 + n * 78.233).sin() * 43758.547).fract(); x * 2.0 - x.signum() };
                let over = bend(&[("neck", vec3(r(1.0) * 0.25, r(2.0) * 0.4, r(3.0) * 0.1)), ("head", vec3(r(4.0) * 0.25, r(5.0) * 0.5, 0.0)), ("spine", vec3(r(6.0) * 0.35, r(7.0) * 0.2, r(8.0) * 0.2)), ("chest", vec3(r(9.0) * 0.2, 0.0, r(10.0) * 0.1))]);
                let mut w = Worn::new(&model);
                let mut s = Shake::default();
                for n in 0..540 {
                    let t = (n as f32 / 40.0).min(1.0);
                    let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
                    w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
                    if n >= 360 { s.add(w.choker()); }
                }
                strap = strap.max(s.strap);
                if s.peak > 0.1 { bad += 1; out += &format!("{seed}/{k}:{:.2} ", s.peak); }
                list.push(s.peak);
            } }
            list.sort_by(f32::total_cmp);
            println!("Q {outfit:?} {bad} med {:.3} worst {:.2} strap {:.0} {out}", list[list.len() / 2], list[list.len() - 1], strap * 1e3);
        }); });
    }
    #[test]
    fn yy_swing() {
        for outfit in Outfit::ALL {
            let mut w = Worn::new(&dressed(outfit, false));
            let (mut pos, mut out) = (Vec3::ZERO, String::new());
            let at = |w: &Worn| (w.choker().compass.pos * 1e3, w.choker().beads[0].pos * 1e3);
            for n in 0..90 { pos.x += 5.0 * H; w.step(pos, Quat::IDENTITY, &Pose::default()); if n == 0 { out += &format!("start {:.0} b0 {:.0} ", at(&w).0, at(&w).1) } }
            let hung = at(&w).0.x;
            if std::env::var("TIPS").is_ok() {
                let c = w.choker();
                let tips: String = TIPS.iter().enumerate().map(|(i, t)| {
                    let p = c.compass.pos + c.compass.arm(*t);
                    c.below(p).map_or(format!("{i}:-- "), |q| format!("{i}:{:.0} {:.1}({:.1},{:.1},{:.1}) ", p * 1e3, q.depth(p) * 1e3, q.n.x, q.n.y, q.n.z))
                }).collect();
                println!("T {outfit:?} {tips} ring {:.0} y {:.2} ch {:.3}", (c.compass.pos + c.compass.arm(Vec3::Y * HUB)) * 1e3, c.compass.turn * Vec3::Y, c.eye().distance(c.compass.pos + c.compass.arm(Vec3::Y * HUB)) / c.chain);
            }
            out += &format!("hung {hung:.0} b0 {:.0} | ", at(&w).1);
            for n in 0..180 {
                w.step(pos, Quat::IDENTITY, &Pose::default());
                if n < 60 && n % 2 == 0 || n == 179 { out += &format!("{:.0} ", at(&w).0.x - hung) }
            }
            println!("Q {outfit:?} {out} | end {:.0} b0 {:.0}", at(&w).0, at(&w).1);
        }
    }
    #[test]
    fn yy_shape() {
        for outfit in [Outfit::Reef, Outfit::Dive, Outfit::Rain, Outfit::Winter] {
            let mut w = Worn::new(&dressed(outfit, false));
            for _ in 0..180 { w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default()); }
            let c = w.choker();
            let show = |f: &dyn Fn(usize) -> f32| (0..LINKS).map(|i| format!("{:.1} ", f(i) * 1e3)).collect::<String>();
            println!("Q {outfit:?} len {:.1}
rest y {}
now  y {}
rest r {}
now  r {}
gap    {}
n.y    {}", c.length * 16e3, show(&|i| c.rest[i].y - 1.4), show(&|i| c.beads[i].pos.y - 1.4),
                show(&|i| Relief::around(c.rest[i]).z), show(&|i| Relief::around(c.beads[i].pos).z), show(&|i| c.under(i).map_or(9.0, |p| -p.depth(c.beads[i].pos))), show(&|i| c.under(i).map_or(9.0, |p| p.n.y)));
        }
    }
    #[test]
    fn yy_map() {
        for outfit in Outfit::ALL.into_iter().filter(|o| std::env::var("OUTS").unwrap().contains(&format!("{o:?}"))) {
            let mut w = Worn::new(&dressed(outfit, false));
            for _ in 0..10 { w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default()); }
            let c = w.choker();
            println!("Q {outfit:?}");
            for j in (0..23).rev() { println!("M {:.1} {}", c.collar.from.y * 1e3 + c.collar.step.y * 1e3 * j as f32 - 1400.0, (0..48).step_by(2).map(|i| format!("{:4.0}", c.collar.cells[j * 48 + i] * 1e3)).collect::<String>()); }
            if std::env::var("CHEST").is_ok() { for j in (0..37).rev() { println!("M {:.0} {}", 1275.0 + 4.0 * j as f32, (0..33).map(|i| format!("{:4.0}", c.chest_map.cells[j * 33 + i].max(-0.1) * 1e3)).collect::<String>()); } }
        }
    }
    //ENDTRACE
    /// Shake (rms change of the turn and of the move between steps, deg and mm per step), peak spin in rad/s and sway in mm.
    #[derive(Default)]
    struct Shake { last: Option<(Vec3, Quat)>, before: Option<(Vec3, Vec3)>, sum: (f32, f32), n: f32, peak: f32, at: Vec3, square: f32, jump: f32, strap: f32 }
    impl Shake {
        fn add(&mut self, c: &Choker) {
            let (p, q) = (c.compass.pos, c.compass.turn);
            self.strap = c.beads.iter().map(|b| b.speed.length()).fold(self.strap, f32::max);
            if let Some((a, b)) = self.last {
                let now = (p - a, (q * b.inverse()).to_scaled_axis());
                self.peak = self.peak.max(now.1.length() / H);
                if let Some(old) = self.before {
                    self.sum.0 += (now.1 - old.1).length_squared();
                    self.sum.1 += (now.0 - old.0).length_squared();
                    self.jump = self.jump.max((now.1 - old.1).length().to_degrees());
                    self.n += 1.0;
                    self.at += p; self.square += p.length_squared();
                }
                self.before = Some(now);
            }
            self.last = Some((p, q));
        }
        fn show(&self) -> String {
            let sway = (self.square / self.n - (self.at / self.n).length_squared()).max(0.0).sqrt();
            format!("{:.3}/{:.3} max {:.2} peak {:.2} sway {:.2} strap {:.1}", (self.sum.0 / self.n).sqrt().to_degrees(), (self.sum.1 / self.n).sqrt() * 1e3, self.jump, self.peak, sway * 1e3, self.strap * 1e3)
        }
    }

    #[test]
    fn zz_measure() {
        use crate::anim::Animator;
        std::thread::scope(|scope| for outfit in Outfit::ALL { scope.spawn(move || {
            let model = dressed(outfit, false);
            let mut out = format!("{outfit:?}\n");
            let poses = [("still", vec![]), ("head", vec![("neck", vec3(0.1, 0.4, 0.0)), ("head", vec3(0.1, 0.5, 0.0))]), ("bow", vec![("spine", Vec3::X * 0.25), ("chest", Vec3::X * 0.2)]), ("back", vec![("spine", Vec3::X * -0.25)]), ("side", vec![("spine", Vec3::Z * 0.3)])];
            for (name, list) in &poses {
                let mut w = Worn::new(&model);
                let mut k = Shake::default();
                let pose = bend(list);
                for n in 0..720 {
                    w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
                    if n >= 120 { k.add(w.choker()); }
                }
                let (a, b) = w.buried();
                out += &format!("  {name:6} {}  buried {:.2} {:.2}\n", k.show(), a * 1e3, b * 1e3);
            }
            let mut w = Worn::new(&model);
            let mut a = Animator::new();
            let (mut run, mut stop, mut idle) = (Shake::default(), Shake::default(), Shake::default());
            let mut pos = Vec3::ZERO;
            for n in 0..900 {
                let going = n < 240;
                if going { pos.z += 5.5 * H; }
                let i = AnimInput { t: n as f32 * H, speed: if going { 5.5 } else { 0.0 }, ..Default::default() };
                a.update(H, pos, Quat::IDENTITY, &i);
                w.step(pos, Quat::IDENTITY, &a.pose);
                if (60..240).contains(&n) { run.add(w.choker()) }
                if (240..330).contains(&n) { stop.add(w.choker()) }
                if n >= 420 { idle.add(w.choker()) }
            }
            out += &format!("  run    {}\n  stop   {}\n  idle   {}\n", run.show(), stop.show(), idle.show());
            print!("{out}");
        }); });
    }

    /// Many poses held still, reached by moving into them. `SEED` picks others.
    #[test]
    fn zz_poses() {
        let seed: f32 = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
        std::thread::scope(|scope| for outfit in Outfit::ALL { scope.spawn(move || {
            let model = dressed(outfit, false);
            let (mut list, mut bad, mut out) = (vec![], 0, String::new());
            for k in 0..24 {
                let r = |n: f32| { let x = ((seed * 7.13 + k as f32 * 12.9898 + n * 78.233).sin() * 43758.547).fract(); x * 2.0 - x.signum() };
                let over = bend(&[("neck", vec3(r(1.0) * 0.25, r(2.0) * 0.4, r(3.0) * 0.1)), ("head", vec3(r(4.0) * 0.25, r(5.0) * 0.5, 0.0)), ("spine", vec3(r(6.0) * 0.35, r(7.0) * 0.2, r(8.0) * 0.2)), ("chest", vec3(r(9.0) * 0.2, 0.0, r(10.0) * 0.1))]);
                let mut w = Worn::new(&model);
                let mut s = Shake::default();
                for n in 0..720 {
                    let t = (n as f32 / 40.0).min(1.0);
                    let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
                    w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
                    if n >= 360 { s.add(w.choker()); }
                }
                if s.peak > 0.3 { bad += 1; out += &format!("    pose {k}: {}\n", s.show()); }
                list.push(s.peak);
            }
            list.sort_by(f32::total_cmp);
            print!("{outfit:?}: {bad} of 24 poses restless, median peak {:.3}, worst {:.2} rad/s\n{}", list[12], list[23], if std::env::var("VERBOSE").is_ok() { out } else { String::new() });
        }); });
    }
}
