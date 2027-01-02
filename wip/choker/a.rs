//! Her choker: a leather strap that lies loose around the neck and a compass that hangs from it by a link.
//! They weigh what they look like, feel every start, stop and turn of her body, and rest on her skin or on whatever
//! she wears at the throat. Everything happens in a frame that rides on her neck, in the coordinates of the bind pose,
//! so a run or a teleport cannot tear them off. The meshes come from tools/kaia_choker.py.
use super::{model::Model, skeleton::Skeleton};
use crate::types::*;
use glam::Mat3;
use std::f32::consts::TAU;

fn mode() -> &'static str { static V: std::sync::OnceLock<String> = std::sync::OnceLock::new(); V.get_or_init(|| std::env::var("MODE").unwrap_or_default()) }
fn knob(k: &'static str, d: f32) -> f32 {
    static V: std::sync::OnceLock<std::collections::HashMap<String, f32>> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::vars().filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect()).get(k).unwrap_or(&d)
}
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
const LEAVE: f32 = 0.12;
/// What the compass lies on rises and sinks no faster than this, m/s. The edge of a collar that creeps over a cell of the
/// map changes its height at once, and would kick away whatever rests there.
const SHIFT: f32 = 0.06;
/// Leather grips the skin; polished silver slides.
const GRIP: f32 = 0.6;
const SLIDE: f32 = 0.012;
/// Her jaw stops the strap here.
const JAW: f32 = 1.431;
/// Her chin, for when she hangs head down.
const CHIN: (Vec3, f32) = (vec3(0.0, 1.462, 0.030), 0.036);

/// Outermost height over a plane, or radius around an axis when it wraps.
struct Relief {
    size: [usize; 2],
    from: Vec2,
    step: Vec2,
    wraps: bool,
    cells: Vec<f32>,
    /// What `round` blends, so that it keeps the height of the cells.
    knots: Vec<f32>,
}

impl Relief {
    fn new(size: [usize; 2], from: Vec2, to: Vec2, wraps: bool) -> Self {
        let n = vec2(if wraps { size[0] as f32 } else { size[0] as f32 - 1.0 }, size[1] as f32 - 1.0);
        let cells = vec![f32::NEG_INFINITY; size[0] * size[1]];
        Self { size, from, step: (to - from) / n, wraps, knots: cells.clone(), cells }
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

    /// Lets the surface fall off beyond its edge from `a` to `b` instead of ending there.
    fn skirt(&mut self, a: Vec3, b: Vec3) {
        let (reach, fall) = (knob("REACH", 1.0), knob("FALL", 3.0) * self.step.x);
        let place = |p: Vec3| (p.truncate() - self.from) / self.step;
        let (from, along) = (place(a), place(b) - place(a));
        let (lo, hi) = (from.min(from + along) - reach, from.max(from + along) + reach);
        for j in (lo.y.ceil().max(0.0) as usize)..=(hi.y.floor().min(self.size[1] as f32 - 1.0).max(-1.0) as i32).max(0) as usize {
            for i in (lo.x.ceil().max(0.0) as usize)..=(hi.x.floor().min(self.size[0] as f32 - 1.0).max(-1.0) as i32).max(0) as usize {
                let c = vec2(i as f32, j as f32) - from;
                let u = (c.dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let d = c.distance(along * u);
                if d < reach {
                    let cell = &mut self.cells[j * self.size[0] + i];
                    *cell = cell.max(a.z + (b.z - a.z) * u - d * fall);
                }
            }
        }
    }
    fn spread(&mut self) {
        let [n, m] = self.size;
        let fall = knob("FALL", 3.0) * self.step.x;
        for k in (0..n * m).chain((0..n * m).rev()) {
            let (x, y) = ((k % n) as i32, (k / n) as i32);
            for (dx, dy, l) in [(-1, 0, 1.0), (1, 0, 1.0), (0, -1, 1.0), (0, 1, 1.0), (-1, -1, 1.4142f32), (1, -1, 1.4142), (-1, 1, 1.4142), (1, 1, 1.4142)] {
                let (a, b) = (x + dx, y + dy);
                if (0..n as i32).contains(&a) && (0..m as i32).contains(&b) && self.cells[k].is_finite() {
                    self.cells[k] = self.cells[k].max(self.cells[b as usize * n + a as usize] - fall * l);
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

    /// Blending alone would lower the ridges, and the compass would sink into them.
    fn sharpen(&mut self) {
        let [n, rows] = self.size;
        for (i, &h) in self.cells.iter().enumerate() {
            // Cells at the edge of the map or of what it covers stay as they are.
            let bend = |inside: bool, by: usize| {
                let sum = if inside { self.cells[i - by] + self.cells[i + by] } else { f32::INFINITY };
                if sum.is_finite() { sum - 2.0 * h } else { 0.0 }
            };
            let sum = bend((1..n - 1).contains(&(i % n)), 1) + bend((1..rows - 1).contains(&(i / n)), n);
            self.knots[i] = if h.is_finite() { h - sum / 8.0 } else { h };
        }
    }

    /// Slope along both directions and height of the surface with its edges rounded. They belong together: pushed along
    /// anything but the slope of what carries it, a thing would climb a little each time and never come to rest.
    fn round(&self, p: Vec2) -> Option<Vec3> {
        let q = (p - self.from) / self.step;
        let (c, t) = (q.round(), q - q.round());
        // Slopes and values of the quadratic splines around the nearest cell.
        let spline = |t: f32| [vec2(t - 0.5, 0.5 * (0.5 - t).powi(2)), vec2(-2.0 * t, 0.75 - t * t), vec2(t + 0.5, 0.5 * (0.5 + t).powi(2))];
        let (mut sum, mut share) = (Vec3::ZERO, Vec3::ZERO);
        for (v, y) in spline(t.y).into_iter().zip(c.y as i32 - 1..) {
            for (u, x) in spline(t.x).into_iter().zip(c.x as i32 - 1..) {
                let Some(x) = self.column(x).filter(|_| (0..self.size[1] as i32).contains(&y)) else { continue };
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
    edges: Vec<[u16; 2]>,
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
        let mut sides = std::collections::HashMap::new();
        for t in &patch.triangles {
            (0..3).map(|k| [t[k], t[(k + 1) % 3]]).for_each(|[a, b]| *sides.entry([a.min(b), a.max(b)]).or_insert(0) += 1);
        }
        patch.edges = sides.into_iter().filter(|(_, n)| *n == 1).map(|(e, _)| e).collect();
        patch.edges.sort();
        patch
    }

    /// Where the points are now, seen from the frame of the choker, and as `map` measures them. Heights change by `shift` at most.
    fn lay(&self, s: &Skeleton, frame: &Frame, relief: &mut Relief, shift: f32, map: impl Fn(Vec3) -> Vec3) {
        let at: Vec<_> = self.points.iter().map(|(joints, weights, rest)| {
            // Blend offsets from the neck. Weight quantisation on world coordinates
            // can otherwise move the collar by millimetres after a long cut.
            let offset: Vec3 = joints.iter().zip(weights).filter(|(_, w)| **w > 0.0)
                .map(|(&j, &w)| (s.point(j as usize, *rest) - frame.at) * w).sum();
            map(frame.origin + frame.turn.inverse() * offset)
        }).collect();
        let old = relief.cells.clone();
        relief.cells.fill(f32::NEG_INFINITY);
        self.triangles.iter().for_each(|t| relief.fill(t.map(|i| at[i as usize])));
        if relief.wraps {
            relief.close();
        } else if mode() == "skirt" {
            self.edges.iter().for_each(|e| relief.skirt(at[e[0] as usize], at[e[1] as usize]));
            relief.spread();
        }
        for (h, old) in relief.cells.iter_mut().zip(old).filter(|(h, old)| h.is_finite() && old.is_finite()) {
            *h = h.clamp(old - shift, old + shift);
        }
        if !relief.wraps {
            relief.sharpen();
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
    marks: Vec<Vec3>,
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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
            beat: false, marks: vec![],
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
        choker.length = (0..LINKS).map(|i| path[i].distance(path[(i + 1) % LINKS])).sum::<f32>() / LINKS as f32 * SLACK;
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
            self.under.lay(s, &frame, &mut self.collar, f32::INFINITY, Relief::around);
        }
        if !self.beat || last.is_none() {
            // Every second step.
            let marks = [vec3(-0.05, 1.30, 0.08), vec3(0.05, 1.30, 0.08), vec3(-0.05, 1.41, 0.04), vec3(0.05, 1.41, 0.04)];
            let now: Vec<Vec3> = [self.chest, self.neck].iter().flat_map(|&j| marks.map(|m| frame.local(s.point(j, m)))).collect();
            let moved = now.iter().zip(&self.marks).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
            self.marks = now;
            let shift = match (last.is_some(), mode()) { (false, _) | (_, "skirt" | "none") => f32::INFINITY, (_, "grow") => SHIFT * 2.0 * h + 2.0 * moved, _ => SHIFT * 2.0 * h };
            self.front.lay(s, &frame, &mut self.chest_map, shift, |p| p);
        }
        self.chin = frame.local(s.point(self.head, CHIN.0));
        let down = frame.turn.inverse() * (Vec3::NEG_Y * GRAVITY);
        if let Some((old, speed, spin)) = last {
            let moved = (frame.at - old.at) / h;
            let turned = ((frame.turn * old.turn.inverse()).to_scaled_axis() / h).clamp_length_max(MAX_SPIN);
            let back = frame.turn.inverse();
            let jolt = back * (moved - speed).clamp_length_max(MAX_JOLT);
            let (whirl, more) = (back * turned, back * (turned - spin));
            for _ in 0..STEPS {
                self.advance(h / STEPS as f32, down, jolt / STEPS as f32, whirl, more / STEPS as f32);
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
                    // She puts it on straight. The strap turns as a whole: pulled by one link it would twist and spring back.
                    self.compass.pos.x *= 0.95;
                    let (axis, throat) = (Vec3::Z * AXIS, self.beads[0].pos);
                    let turn = Quat::from_rotation_y(-0.05 * throat.x.atan2(throat.z - AXIS));
                    for b in &mut self.beads {
                        b.pos = axis + turn * (b.pos - axis);
                        b.speed = turn * b.speed;
                        b.normal = turn * b.normal;
                    }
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
        let (mut ground, mut rest) = ([None; LINKS], [None; TIPS.len()]);
        for _ in 0..PASSES {
            self.hang();
            self.hold();
            // A plane only holds near the place where it was taken, and a hard jolt carries a link several
            // millimetres, past the edge of a collar. Every pass looks again at what lies below.
            ground = std::array::from_fn(|i| self.under(i));
            for (b, plane) in self.beads.iter_mut().zip(&ground) {
                let Some(plane) = plane else { continue };
                let deep = plane.depth(b.pos);
                if deep > 0.0 {
                    b.pos += plane.n * deep;
                    b.pos -= (b.pos - b.was).reject_from_normalized(plane.n).clamp_length_max(deep * GRIP);
                }
                b.pos.y = b.pos.y.min(JAW);
            }
            rest = TIPS.map(|tip| self.below(self.compass.pos + self.compass.arm(tip)));
            self.lean_on(&rest, &was);
        }
        // Flattening the strap moves the eye. Limit the chain against its final position.
        self.flatten();
        let (arm, eye) = (self.compass.arm(Vec3::Y * HUB), self.eye());
        let d = self.compass.pos + arm - eye;
        self.compass.pos -= d - d.clamp_length_max(self.chain);
        let leave = |v: Vec3, n: Vec3| v - n * (v.dot(n) - LEAVE).max(0.0);
        for (b, plane) in self.beads.iter_mut().zip(&ground) {
            b.speed = ((b.pos - b.was) / dt).clamp_length_max(FAST);
            if let Some(plane) = plane.filter(|p| p.depth(b.pos) > -GROUND) {
                b.speed = leave(b.speed, plane.n);
            }
        }
        let c = &mut self.compass;
        c.speed = ((c.pos - was.pos) / dt).clamp_length_max(FAST);
        c.spin = ((c.turn * was.turn.inverse()).to_scaled_axis() / dt).clamp_length_max(60.0);
        for (tip, plane) in TIPS.into_iter().zip(&rest) {
            if let Some(plane) = plane.filter(|p| p.depth(c.pos + c.arm(tip)) > -GROUND) {
                // What pushed it out of her leaves no speed behind, above all no spin: it would rock from one tip to the next for ever.
                let arm = c.arm(tip);
                let away = (c.speed + c.spin.cross(arm)).dot(plane.n).max(0.0);
                c.kick(arm, plane.n * (-away / c.lightness(arm, plane.n)));
                // Whatever it touches stops it from rattling, above all a ledge that carries it.
                let carried = smoothstep(0.86, 0.93, -plane.n.dot(down) / GRAVITY);
                c.speed *= (-90.0 * carried * dt).exp();
                c.spin *= (-(9.0 + 200.0 * carried) * dt).exp();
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
            let (a, b) = (self.beads[(i + LINKS - 1) % LINKS].pos, self.beads[(i + 1) % LINKS].pos);
            let out = self.beads[i].normal;
            let bulge = out * (self.length * (TAU / LINKS as f32 / 2.0).sin() * 0.98);
            self.beads[i].pos += ((a + b) * 0.5 + bulge - self.beads[i].pos) * 0.12;
        }
    }

    fn eye(&self) -> Vec3 {
        self.beads[0].pos + self.axes(0) * self.eye
    }

    fn axes(&self, i: usize) -> Quat {
        basis(self.beads[(i + 1) % LINKS].pos - self.beads[(i + LINKS - 1) % LINKS].pos, self.beads[i].normal)
    }

    /// The link lets the loop of the compass go anywhere within its length.
    fn hang(&mut self) {
        let arm = self.compass.arm(Vec3::Y * HUB);
        let d = self.compass.pos + arm - self.eye();
        let far = d.length();
        if far > self.chain {
            let n = d / far;
            // The eye sits between the first link and both of its neighbours.
            let (own, other) = (LIGHT * 0.5, self.compass.lightness(arm, n));
            let push = n * ((far - self.chain) / (own + other));
            self.beads[0].pos += push * own;
            self.compass.push(arm, -push);
        }
    }

    /// Surface under link `i`. Both edges and the middle of the strap touch it.
    fn under(&self, i: usize) -> Option<Plane> {
        let b = &self.beads[i];
        let up = self.axes(i) * Vec3::Y * HALF;
        let p = [b.pos - up, b.pos, b.pos + up].map(Relief::around);
        let mut r = [0.0; 3];
        for k in 0..3 {
            r[k] = self.collar.at(p[k].truncate())?;
        }
        let deep = (0..3).map(|k| r[k] - p[k].z).fold(f32::MIN, f32::max) + GROUND;
        let out = vec3(b.pos.x, 0.0, b.pos.z - AXIS).normalize_or(Vec3::Z);
        let slope = (r[2] - r[0]) / (2.0 * up.y.max(0.3 * HALF));
        let n = (out - Vec3::Y * slope.clamp(-2.5, 2.5)).normalize();
        Some(Plane { n, at: n.dot(b.pos) + deep * n.dot(out) })
    }

    /// The strap lies flat on the neck. At once: `hold` pushes along these normals, and if they lagged behind
    /// it would swing the part that stands off her nape for ever.
    fn flatten(&mut self) {
        let normals: [Vec3; LINKS] = std::array::from_fn(|i| {
            let b = &self.beads[i];
            let p = Relief::around(b.pos);
            let out = vec3(b.pos.x, 0.0, b.pos.z - AXIS).normalize_or(Vec3::Z);
            let side = |e: f32| self.collar.at(vec2(p.x, p.y + e));
            match (side(-HALF), side(HALF)) {
                (Some(a), Some(b)) => (out - Vec3::Y * ((b - a) / (2.0 * HALF)).clamp(-1.6, 1.0)).normalize(),
                _ => out,
            }
        });
        for i in 0..LINKS {
            self.beads[i].normal = (normals[(i + LINKS - 1) % LINKS] + normals[i] * 2.0 + normals[(i + 1) % LINKS]).normalize();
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
        let n = (-vec2(x, y).clamp_length_max(3.0)).extend(1.0).normalize();
        Some(Plane { n, at: n.dot(p.truncate().extend(h)) + THICK * n.z })
    }

    fn lean_on(&mut self, rest: &[Option<Plane>; TIPS.len()], was: &Compass) {
        for (tip, plane) in TIPS.into_iter().zip(rest) {
            let Some(plane) = plane else { continue };
            let arm = self.compass.arm(tip);
            let deep = plane.depth(self.compass.pos + arm);
            if deep <= 0.0 {
                continue;
            }
            self.compass.push(arm, plane.n * (deep / self.compass.lightness(arm, plane.n)));
            let arm = self.compass.arm(tip);
            let slip = (self.compass.pos + arm - was.pos - was.arm(tip)).reject_from_normalized(plane.n).clamp_length_max(deep * SLIDE);
            if let Some(along) = slip.try_normalize() {
                self.compass.push(arm, -slip / self.compass.lightness(arm, along));
            }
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
                let pos = c.compass.pos;
                println!("{outfit:?}: length {:.1} mm, throat {:.4}, compass {:.4} {:?}, buried {:.2} {:.2} mm, {} points",
                    c.length * 16e3, c.beads[0].pos, c.compass.pos, c.compass.turn.to_euler(glam::EulerRot::YXZ), strap * 1e3, star * 1e3, c.under.points.len() + c.front.points.len());
                assert!(strap < 0.0012 && star < 0.0015, "{outfit:?}: {strap} m of the strap and {star} m of the compass inside her");
                assert!(c.compass.pos.x.abs() < 0.009 && c.compass.pos.y < c.beads[0].pos.y - 0.003, "{outfit:?}: it hangs at {}", c.compass.pos);
                // A single moment says little about a thing that trembles.
                let (mut v, mut spin) = (0.0f32, 0.0f32);
                for _ in 0..240 {
                    w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default());
                    let c = &w.choker().compass;
                    (v, spin) = (v.max(c.speed.length()), spin.max(c.spin.length()));
                }
                println!("{outfit:?}: up to {v:.4} m/s and {spin:.3} rad/s, moved {}", w.choker().compass.pos - pos);
                assert!(v < 0.02 && spin < 0.5, "{outfit:?}: restless, {v} m/s and {spin} rad/s");
            }
        }
    }

    /// Turned and bent every way, with the compass on her chest, on a collar or off both.
    #[test]
    fn comes_to_rest_in_any_pose() {
        std::thread::scope(|scope| {
            for outfit in Outfit::ALL {
                scope.spawn(move || {
                    let model = dressed(outfit, false);
                    let mut worst = (0.0f32, 0);
                    for k in 0..16 {
                        // Spread evenly over what she can do.
                        let part = |n: f32, most: f32| ((k as f32 + 0.5) * n).fract() * 2.0 * most - most;
                        let over = bend(&[
                            ("neck", vec3(part(0.618, 0.25), part(0.414, 0.4), part(0.732, 0.1))),
                            ("head", vec3(part(0.236, 0.25), part(0.646, 0.5), 0.0)),
                            ("spine", vec3(part(0.303, 0.35), part(0.873, 0.2), part(0.123, 0.2))),
                            ("chest", vec3(part(0.541, 0.2), 0.0, part(0.358, 0.1))),
                        ]);
                        let (mut w, mut shake) = (Worn::new(&model), 0.0);
                        let mut rim = [[Vec3::ZERO; 4]; 3];
                        for n in 0..600 {
                            let t = (n as f32 / 40.0).min(1.0);
                            let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
                            w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
                            // How far its rim jumps back and forth between steps. Creeping along or turning evenly is no trembling.
                            let c = &w.choker().compass;
                            rim = [rim[1], rim[2], std::array::from_fn(|i| c.pos + c.arm(TIPS[i]))];
                            if n >= 300 {
                                shake += (0..4).map(|i| (rim[0][i] + rim[2][i]).distance(rim[1][i] * 2.0)).fold(0.0, f32::max) / 300.0;
                            }
                        }
                        if shake > worst.0 {
                            worst = (shake, k);
                        }
                    }
                    println!("{outfit:?}: trembles by {:.4} mm in pose {}", worst.0 * 1e3, worst.1);
                    assert!(worst.0 < 2e-4, "{outfit:?}: it never rests in pose {}, {} m", worst.1, worst.0);
                });
            }
        });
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
    fn a_rounded_surface_knows_its_slope() {
        let mut r = Relief::new([9, 9], Vec2::ZERO, Vec2::ONE, false);
        // A roof.
        for (i, h) in r.cells.iter_mut().enumerate() {
            *h = -((i % 9) as f32 / 8.0 - 0.5).abs() + (i / 9) as f32 * 0.05;
        }
        r.sharpen();
        for k in 0..200 {
            let p = vec2(0.1 + k as f32 * 0.004, 0.2 + (k as f32 * 0.37).fract() * 0.6);
            let (Vec3 { x, y, z }, e) = (r.round(p).unwrap(), 1e-3);
            let side = |d: Vec2| (r.round(p + d).unwrap().z - r.round(p - d).unwrap().z) / (2.0 * e);
            assert!((x - side(Vec2::X * e)).abs() < 0.02 && (y - side(Vec2::Y * e)).abs() < 0.02, "at {p}: {x} {y}");
            assert!((z - r.at(p).unwrap()).abs() < 0.04, "{z} at {p}, {:?} before", r.at(p));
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

    /// The real idle after runs of different lengths and speeds.
    #[test]
    fn zz_idle() {
        std::thread::scope(|scope| for outfit in Outfit::ALL { scope.spawn(move || {
            let model = dressed(outfit, false);
            let (mut peaks, mut rms, mut events, mut run, mut log) = (vec![], 0.0, 0, 0.0, String::new());
            for k in 0..16 {
                let (mut w, mut a) = (Worn::new(&model), crate::anim::Animator::new());
                let (mut s, mut r, mut pos) = (Shake::default(), Shake::default(), Vec3::ZERO);
                let (len, v) = (90 + k * 11, 3.0 + (k % 5) as f32 * 0.8);
                let mut hot = 0;
                for n in 0..len + 1020 {
                    let speed = if n < len { v } else { 0.0 };
                    pos.z += speed * H;
                    a.update(H, pos, Quat::IDENTITY, &AnimInput { t: n as f32 * H, speed, ..Default::default() });
                    w.step(pos, Quat::IDENTITY, &a.pose);
                    if n > 45 && n < len { r.add(w.choker()) }
                    if n >= len + 180 {
                        s.add(w.choker());
                        if w.choker().compass.spin.length() > 3.0 { hot += 1; if hot == 1 { log += &format!(" {k}@{}", n - len); } }
                    }
                }
                peaks.push(s.peak); rms += s.sum.0 / s.n / 16.0; events += (hot > 0) as i32;
                run += (r.square / r.n - (r.at / r.n).length_squared()).max(0.0).sqrt() * 1e3 / 16.0;
            }
            peaks.sort_by(f32::total_cmp);
            println!("{outfit:?}: idle shake {:.3}, median peak {:.2}, worst {:.1}, fast moments in {events} of 16{log}; run sway {run:.1}", rms.sqrt().to_degrees(), peaks[8], peaks[15]);
        }); });
    }

    /// Depth below the clothes as they are, when she looks about, and how calm it is after swimming.
    #[test]
    fn zz_depth() {
        use crate::anim::Animator;
        std::thread::scope(|scope| for outfit in [Outfit::Dive, Outfit::Winter, Outfit::Rain, Outfit::Field, Outfit::Expedition, Outfit::Casual] { scope.spawn(move || {
            let model = dressed(outfit, false);
            let mut out = format!("{outfit:?}:");
            for case in ["look", "nod", "run"] {
                let mut all = vec![];
                for k in 0..6 {
                    let (mut w, mut a) = (Worn::new(&model), Animator::new());
                    let mut fresh = Relief::new([33, 37], vec2(-0.064, 1.275), vec2(0.064, 1.419), false);
                    let mut pos = Vec3::ZERO;
                    for n in 0..600 {
                        let t = n as f32 * H;
                        let mut i = AnimInput { t, ..Default::default() };
                        let mut pose = Pose::default();
                        match case {
                            "look" => { let q = (n / (30 + k * 5)) as f32; i.look_at = Some(pos + vec3((q * 2.4 + k as f32).sin() * 2.0, 1.4 + (q * 1.7).sin() * 0.7, 1.5)); a.update(H, pos, Quat::IDENTITY, &i); pose = a.pose.clone() }
                            "run" => { i.speed = 5.5; pos.z += 5.5 * H; a.update(H, pos, Quat::IDENTITY, &i); pose = a.pose.clone() }
                            _ => { let f = 3.0 + k as f32 * 0.5; let b = bend(&[("neck", vec3((t * f).sin() * 0.25, (t * f * 0.6).sin() * 0.4, 0.0))]); pose.rot = b.rot }
                        }
                        w.step(pos, Quat::IDENTITY, &pose);
                        if n < 60 { continue }
                        let c = w.choker();
                        fresh.cells.fill(f32::NEG_INFINITY);
                        let frame = c.last.unwrap().0;
                        let at: Vec<Vec3> = c.front.points.iter().map(|(j, we, rest)| frame.local(j.iter().zip(we).filter(|(_, w)| **w > 0.0).map(|(&j, &x)| w.s.point(j as usize, *rest) * x).sum())).collect();
                        c.front.triangles.iter().for_each(|t| fresh.fill(t.map(|i| at[i as usize])));
                        all.push(TIPS.iter().filter_map(|t| { let p = c.compass.pos + c.compass.arm(*t); Some(fresh.at(p.truncate())? + THICK - p.z) }).fold(0.0, f32::max) * 1e3);
                    }
                }
                all.sort_by(f32::total_cmp);
                out += &format!(" {case} {:.1}/{:.1}/{:.1}", all[all.len() / 2], all[all.len() * 95 / 100], all[all.len() - 1]);
            }
            let (mut hot, mut shake) = (0, 0.0);
            for k in 0..8 {
                let (mut w, mut a, mut pos, mut s) = (Worn::new(&model), Animator::new(), Vec3::ZERO, Shake::default());
                for n in 0..180 + 420 {
                    let v = if n < 180 { 1.2 + k as f32 * 0.18 } else { 0.0 };
                    pos.z += v * H;
                    a.update(H, pos, Quat::IDENTITY, &AnimInput { t: (if n < 180 { n } else { n - 180 }) as f32 * H, speed: v, local_vel: vec2(0.0, v), state: if n < 180 { MoveState::Swim } else { MoveState::Ground }, ..Default::default() });
                    w.step(pos, Quat::IDENTITY, &a.pose);
                    if n >= 420 { s.add(w.choker()) }
                }
                hot += (s.peak > 0.5) as i32; shake += (s.sum.0 / s.n).sqrt().to_degrees() / 8.0;
            }
            println!("{out} | after swim {hot}/8 {shake:.3}");
        }); });
    }

    #[test]
    fn zz_bad() {
        let g = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (seed, k) = (g("SEED", 1.0), g("POSE", 12.0));
        let r = |n: f32| { let x = ((seed * 7.13 + k * 12.9898 + n * 78.233).sin() * 43758.547).fract(); x * 2.0 - x.signum() };
        let over = bend(&[("neck", vec3(r(1.0) * 0.25, r(2.0) * 0.4, r(3.0) * 0.1)), ("head", vec3(r(4.0) * 0.25, r(5.0) * 0.5, 0.0)), ("spine", vec3(r(6.0) * 0.35, r(7.0) * 0.2, r(8.0) * 0.2)), ("chest", vec3(r(9.0) * 0.2, 0.0, r(10.0) * 0.1))]);
        let mut w = Worn::new(&dressed(Outfit::Winter, false));
        println!("edges {} triangles {}", w.choker().front.edges.len(), w.choker().front.triangles.len());
        for n in 0..614 {
            let t = (n as f32 / 40.0).min(1.0);
            let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
            w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
            if n < 600 { continue }
            let c = w.choker();
            let e = c.compass.turn.to_euler(glam::EulerRot::YXZ);
            let touch: Vec<String> = TIPS.iter().enumerate().filter_map(|(i, t)| {
                let p = c.compass.pos + c.compass.arm(*t);
                let Some(q) = c.below(p) else { return Some(format!("{i}:NONE{:.0}", (c.chest_map.at(p.truncate()).unwrap_or(-1.0) - p.z) * 1e3)) };
                let d = q.depth(p);
                (d > -0.002).then(|| format!("{i}:{:.1}({:.2} {:.2} {:.2})", d * 1e3, q.n.x, q.n.y, q.n.z))
            }).collect();
            let face = (c.beads[0].normal.with_y(0.0).normalize_or(Vec3::Z) + Vec3::Y * 0.35).normalize();
            println!("{n} pos {:.1} {:.1} {:.1} ypr {:.0} {:.0} {:.0} spin {:.1} twist {:.0} chain {:.2} chin {:.1} eye {:.1} {:.1} {:.1} | {}", c.compass.pos.x*1e3, c.compass.pos.y*1e3, c.compass.pos.z*1e3, e.0.to_degrees(), e.1.to_degrees(), e.2.to_degrees(), c.compass.spin.length(), (c.compass.turn * Vec3::Z).dot(face).acos().to_degrees(),
                c.eye().distance(c.compass.pos + c.compass.arm(Vec3::Y * HUB)) / c.chain, c.compass.pos.distance(c.chin) * 1e3, c.eye().x*1e3, c.eye().y*1e3, c.eye().z*1e3, touch.join(" "));
        }
    }
}
