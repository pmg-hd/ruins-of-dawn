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
const LEAVE: f32 = 0.12;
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
    knots: Vec<f32>,
}

impl Relief {
    fn new(size: [usize; 2], from: Vec2, to: Vec2, wraps: bool) -> Self {
        let n = vec2(if wraps { size[0] as f32 } else { size[0] as f32 - 1.0 }, size[1] as f32 - 1.0);
        Self { size, from, step: (to - from) / n, wraps, cells: vec![f32::NEG_INFINITY; size[0] * size[1]], knots: vec![] }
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
    }

    fn sharpen(&mut self) {
        let (w, n) = (self.size[0], self.cells.len());
        self.knots.clear();
        self.knots.extend_from_slice(&self.cells);
        if kn(17) == 0.0 || (kn(17) >= 3.0 && self.wraps) { return; }
        for pass in 0..kn(18).max(1.0) as i32 { let old = self.knots.clone(); let _ = pass;
        for k in 0..n {
            let h = old[k];
            if !h.is_finite() { continue; }
            let (x, y) = (k % w, k / w);
            let get = |i: i32, j: i32| -> f32 {
                let (Some(c), r) = (self.column(x as i32 + i), y as i32 + j) else { return h };
                if r < 0 || r >= self.size[1] as i32 { return h; }
                let v = old[r as usize * w + c]; if v.is_finite() { v } else { h } };
            let (e, o) = if kn(24) > 0.0 { (kn(24), 1.0 - 2.0 * kn(24)) } else { (0.125, 0.75) };
            let m = |j: i32| get(-1, j) * e + get(0, j) * o + get(1, j) * e;
            let blur = m(-1) * e + m(0) * o + m(1) * e;
            if kn(17) >= 4.0 { if kn(17) == 5.0 { self.knots[k] = blur; } else { self.knots[k] = self.cells[k] + (self.cells[k] - blur).abs(); } continue; }
            self.knots[k] += (self.cells[k] - blur).max(if kn(17) == 2.0 { f32::MIN } else { 0.0 });
        } }
    }

    fn column(&self, i: i32) -> Option<usize> {
        let n = self.size[0] as i32;
        if self.wraps { Some(i.rem_euclid(n) as usize) } else { (0..n).contains(&i).then_some(i as usize) }
    }

    /// Height and slope of the same surface, smoothed over three cells each way.
    fn lie(&self, p: Vec2) -> Option<(f32, Vec2)> {
        let mut q = (p - self.from) / self.step;
        if self.wraps {
            q.y = q.y.clamp(0.0, self.size[1] as f32 - 1.0);
        }
        let flat = kn(if self.wraps { 13 } else { 12 }) == 1.0;
        let c = if flat { q.floor() + 1.0 } else { q.round() };
        let t = q - c;
        let weigh = |t: f32| if flat { [-t, 1.0 + t, 0.0] } else { [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)] };
        let lean = |t: f32| if flat { [-1.0, 1.0, 0.0] } else { [t - 0.5, -2.0 * t, t + 0.5] };
        let (x, y, dx, dy) = (weigh(t.x), weigh(t.y), lean(t.x), lean(t.y));
        // Height, its slope, and how much of the place is covered.
        let (mut sum, mut share) = (Vec3::ZERO, Vec3::ZERO);
        for j in 0..3 {
            let row = c.y as i32 + j as i32 - 1;
            if !(0..self.size[1] as i32).contains(&row) {
                continue;
            }
            for i in 0..3 {
                let Some(column) = self.column(c.x as i32 + i as i32 - 1) else { continue };
                let h = self.knots[row as usize * self.size[0] + column];
                if h.is_finite() {
                    let w = vec3(dx[i] * y[j], x[i] * dy[j], x[i] * y[j]);
                    sum += w * h;
                    share += w;
                }
            }
        }
        (share.z > 0.2).then(|| {
            let h = sum.z / share.z;
            (h, (sum.truncate() - share.truncate() * h) / share.z / self.step)
        })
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
        }
        relief.sharpen();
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

static KN: std::sync::OnceLock<[f32; 32]> = std::sync::OnceLock::new();
/// Knobs: KNOB="0=1,3=0.5"
fn kn(i: usize) -> f32 {
    KN.get_or_init(|| { let mut k = [0.0; 32];
        if let Ok(s) = std::env::var("KNOB") { for p in s.split(',') { if let Some((a, b)) = p.split_once('=') { k[a.parse::<usize>().unwrap()] = b.parse().unwrap(); } } }
        k })[i]
}
thread_local! { static LOG: std::cell::RefCell<(bool, Vec<[f64; 3]>, Vec<String>)> = const { std::cell::RefCell::new((false, vec![], vec![])) }; }
impl Choker {
    fn energy(&self, dt: f32, was: &Compass, down: Vec3, old: bool) -> [f64; 3] {
        let (mut a, mut b, mut c) = (0.0f64, 0.0f64, 0.0f64);
        for q in &self.beads {
            let v = if old { q.speed } else { (q.pos - q.was) / dt };
            a += (0.5 * v.length_squared() - down.dot(q.pos - self.origin)) as f64 / LIGHT as f64;
        }
        let k = &self.compass;
        let (v, w) = if old { (k.speed, k.spin) } else { ((k.pos - was.pos) / dt, (k.turn * was.turn.inverse()).to_scaled_axis() / dt) };
        let l = k.turn.inverse() * w;
        b += (0.5 * v.length_squared() - down.dot(k.pos - self.origin)) as f64 / HEAVY as f64;
        c += 0.5 * (l * l * GYRATION).element_sum() as f64 / HEAVY as f64;
        [a * 1e6, b * 1e6, c * 1e6]
    }
    fn stage(&self, last: &mut [f64; 3], k: usize, dt: f32, was: &Compass, down: Vec3, old: bool) {
        LOG.with(|l| { let mut l = l.borrow_mut(); if l.0 {
            let e = self.energy(dt, was, down, old);
            if l.1.len() <= k { l.1.resize(k + 1, [0.0; 3]); }
            for i in 0..3 { l.1[k][i] += e[i] - last[i]; }
            *last = e;
        } });
    }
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
        collar.sharpen();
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
            pos.z = TIPS.iter().filter_map(|t| if kn(19) == 1.0 { self.chest_map.lie((pos + *t).truncate()).map(|l| l.0) } else { self.chest_map.at((pos + *t).truncate()) }).fold(pos.z, |z, h| z.max(h + THICK));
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
        let mut en = self.energy(dt, &self.compass.clone(), down, true);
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
        c.spin = (c.spin - more + (was.turn * Vec3::Z).cross(face) * (if kn(23) > 0.0 { kn(23) } else { 55.0 } * dt)) * (-2.6 * dt).exp();
        c.turn = (Quat::from_scaled_axis(c.spin * dt) * c.turn).normalize();
        self.stage(&mut en, 0, dt, &was, down, false);
        self.compass.untwist(face);
        self.stage(&mut en, 1, dt, &was, down, false);
        let ground: [Option<Plane>; LINKS] = std::array::from_fn(|i| self.under(i));
        let rest = TIPS.map(|tip| self.below(self.compass.pos + self.compass.arm(tip)));
        if kn(2) == 1.0 { self.flatten(); }
        let (mut load, mut held) = ([0.0f32; TIPS.len()], [0.0f32; TIPS.len()]);
        let (mut bload, mut bheld) = ([0.0f32; LINKS], [0.0f32; LINKS]);
        for _ in 0..if kn(22) > 0.0 { kn(22) as usize } else { PASSES } {
            self.hang();
            self.stage(&mut en, 2, dt, &was, down, false);
            self.hold();
            self.stage(&mut en, 3, dt, &was, down, false);
            for (i, (b, plane)) in self.beads.iter_mut().zip(&ground).enumerate() {
                b.pos.y = b.pos.y.min(JAW);
                let Some(plane) = plane else { continue };
                let deep = plane.depth(b.pos);
                if deep > 0.0 {
                    b.pos += plane.n * deep;
                    bload[i] += deep;
                    if kn(6) == 0.0 {
                    b.pos -= (b.pos - b.was).reject_from_normalized(plane.n).clamp_length_max(deep * (GRIP - kn(25)));
                    }
                }
                if kn(6) > 0.0 && bload[i] > 0.0 {
                    let back = (b.pos - b.was).reject_from_normalized(plane.n).clamp_length_max((bload[i] * kn(6) - bheld[i]).max(0.0));
                    bheld[i] += back.length();
                    b.pos -= back;
                }
                b.pos.y = b.pos.y.min(JAW);
            }
            self.stage(&mut en, 4, dt, &was, down, false);
            self.lean_on(&rest, &was, &mut load, &mut held);
            self.stage(&mut en, 5, dt, &was, down, false);
        }
        // Flattening the strap moves the eye. Limit the chain against its final position.
        if kn(2) == 0.0 { self.flatten(); }
        if kn(3) == 1.0 { self.hang(); }
        let (arm, eye) = (self.compass.arm(Vec3::Y * HUB), self.eye());
        let d = self.compass.pos + arm - eye;
        self.compass.pos -= d - d.clamp_length_max(self.chain);
        self.stage(&mut en, 6, dt, &was, down, false);
        let leave = |v: Vec3, n: Vec3| v - n * (v.dot(n) - LEAVE).max(0.0);
        for (i, (b, plane)) in self.beads.iter_mut().zip(&ground).enumerate() {
            b.speed = ((b.pos - b.was) / dt).clamp_length_max(FAST);
            if kn(5) == 1.0 {
                if let Some(plane) = plane { b.speed -= plane.n * b.speed.dot(plane.n).clamp(0.0, bload[i] / dt); }
            } else if let Some(plane) = plane.filter(|p| p.depth(b.pos) > -GROUND) {
                b.speed = leave(b.speed, plane.n);
            }
        }
        let c = &mut self.compass;
        c.speed = ((c.pos - was.pos) / dt).clamp_length_max(FAST);
        c.spin = ((c.turn * was.turn.inverse()).to_scaled_axis() / dt).clamp_length_max(60.0);
        if kn(1) >= 1.0 {
            for _ in 0..kn(1) as i32 {
                for (i, (tip, plane)) in TIPS.into_iter().zip(&rest).enumerate() {
                    let Some(plane) = plane.filter(|_| load[i] > 0.0) else { continue };
                    let arm = c.arm(tip);
                    let out = (c.speed + c.spin.cross(arm)).dot(plane.n);
                    let back = (out / c.lightness(arm, plane.n)).clamp(0.0, load[i] / dt);
                    load[i] -= back * dt;
                    let back = plane.n * -back;
                    c.speed += back * HEAVY;
                    c.spin += c.turn * ((c.turn.inverse() * arm.cross(back)) / GYRATION) * HEAVY;
                }
            }
        }
        for (tip, plane) in TIPS.into_iter().zip(&rest) {
            if kn(8) == 1.0 { if plane.is_some_and(|p| p.depth(c.pos + c.arm(tip)) > -GROUND) { c.spin *= (-kn(20) * dt).exp(); } continue; }
            if let Some(plane) = plane.filter(|p| p.depth(c.pos + c.arm(tip)) > -GROUND) {
                c.speed = leave(c.speed, plane.n);
                // Whatever it touches stops it from rattling, above all a ledge that carries it.
                let carried = smoothstep(0.86, 0.93, -plane.n.dot(down) / GRAVITY);
                c.speed *= (-90.0 * carried * dt).exp();
                c.spin *= (-(9.0 + 200.0 * carried) * dt).exp();
            }
        }
        self.stage(&mut en, 7, dt, &was, down, true);
        LOG.with(|l| { let mut l = l.borrow_mut(); if l.0 {
            let fast = (0..LINKS).max_by(|&a, &b| self.beads[a].speed.length().total_cmp(&self.beads[b].speed.length())).unwrap();
            let (b, c) = (&self.beads[fast], &self.compass);
            let touch: String = TIPS.into_iter().zip(&rest).map(|(t, p)| match p { Some(p) if p.depth(c.pos + c.arm(t)) > -GROUND => '#', Some(_) => '.', None => '-' }).collect();
            let land: String = self.beads.iter().zip(&ground).map(|(b, p)| match p { Some(p) if p.depth(b.pos) > -GROUND => '#', Some(_) => '.', None => '-' }).collect();
            let z = c.turn * Vec3::Z;
            let n = |i: usize| rest[i].map_or(String::new(), |p| format!("{i}:{:.2?}", p.n.to_array()));
            let t = format!("v {:5.1?} spin {:5.2?} pos {:.2?} z {:.3?} x {:.3?} eye {:.2?} {touch} {land} {fast}:{:.0} {}", (c.speed * 1e3).to_array(), c.spin.to_array(), (c.pos * 1e3).to_array(), z.to_array(), (c.turn * Vec3::X).to_array(), (self.eye() * 1e3).to_array(), b.speed.length() * 1e3, (0..9).filter(|&i| touch.as_bytes()[i] == b'#').map(n).collect::<String>());
            let t = if std::env::var("BEADS").is_ok() { let g = ground[fast];
                let u = self.beads.iter().enumerate().map(|(i, b)| format!("{:.0}", 1e5 * (b.pos.distance(self.beads[(i + 1) % LINKS].pos) - self.length))).collect::<Vec<_>>().join(" ");
                format!("{fast:2} v {:5.0?} at {:.2?} n {:.2?} deep {:.3?} load {:.3} {land} stretch/10um {u}", (b.speed * 1e3).to_array(), (b.pos * 1e3).to_array(), g.map(|g| g.n.to_array()), g.map(|g| g.depth(b.pos) * 1e3), bload[fast] * 1e3) } else { t };
            l.2.push(t);
        } });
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
            let l = (i + LINKS - 1) % LINKS; let n = (i + 1) % LINKS;
            match kn(0) as i32 {
                0 => self.beads[i].pos += ((a + b) * 0.5 + bulge - self.beads[i].pos) * 0.12,
                1 | 2 | 4 | 5 => {
                    let p = self.beads[i].pos;
                    let bulge = if kn(0) >= 4.0 { let b = self.rest[i] - (self.rest[l] + self.rest[n]) * 0.5; if kn(0) == 5.0 { b.with_y(0.0) } else { b } } else { bulge };
                    let bulge = if kn(0) == 2.0 { vec3(p.x, 0.0, p.z - AXIS).normalize_or(Vec3::Z) * bulge.length() } else { bulge };
                    let fix = ((a + b) * 0.5 + bulge - p) * (if kn(14) > 0.0 { kn(14) } else { 0.12 } / 1.5);
                    self.beads[i].pos += fix;
                    self.beads[l].pos -= fix * 0.5;
                    self.beads[n].pos -= fix * 0.5;
                }
                _ => {
                    let chord = 2.0 * self.length * (TAU / LINKS as f32 / 2.0).cos();
                    let d = b - a;
                    let fix = d * (0.5 * 0.12 * (1.0 - chord / d.length().max(1e-6)));
                    self.beads[l].pos += fix;
                    self.beads[n].pos -= fix;
                }
            }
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
            if kn(7) == 1.0 {
                let d = self.beads[1].pos - self.beads[LINKS - 1].pos;
                let side = (self.axes(0) * self.eye).cross(n).cross(d) / d.length_squared();
                let push = (far - self.chain) / (LIGHT * (1.0 + 2.0 * side.length_squared()) + other);
                self.beads[0].pos += n * (push * LIGHT);
                self.beads[1].pos += side * (push * LIGHT);
                self.beads[LINKS - 1].pos -= side * (push * LIGHT);
                self.compass.push(arm, n * -push);
                return;
            }
            let push = n * ((far - self.chain) / (own + other));
            self.beads[0].pos += push * own;
            self.compass.push(arm, -push);
        }
    }

    /// Surface under link `i`. Both edges and the middle of the strap touch it.
    fn under(&self, i: usize) -> Option<Plane> {
        let b = &self.beads[i];
        let up = self.axes(i) * Vec3::Y * HALF;
        if kn(11) > 0.0 {
            let mut best: Option<(f32, Vec3)> = None;
            let (mut wide, mut most) = (Vec3::ZERO, f32::MIN);
            for p in [b.pos - up, b.pos, b.pos + up] {
                let q = Relief::around(p);
                let Some((r, g)) = self.collar.lie(q.truncate()) else { continue };
                let out = vec3(p.x, 0.0, p.z - AXIS) / q.z.max(1e-4);
                let n = (out - Vec3::Y * g.y - vec3(out.z, 0.0, -out.x) * (g.x / (TAU * q.z.max(1e-4)))).normalize();
                let deep = (r + GROUND - q.z) * n.dot(out);
                wide += n;
                most = most.max(deep);
                if best.is_none_or(|(d, _)| deep > d) { best = Some((deep, n)); }
            }
            let (deep, n) = if kn(11) == 2.0 { best?; (most, wide.normalize()) } else { best? };
            return Some(Plane { n, at: n.dot(b.pos) + deep });
        }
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

    /// The strap lies flat on the neck.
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
            let around = (normals[(i + LINKS - 1) % LINKS] + normals[i] * 2.0 + normals[(i + 1) % LINKS]).normalize();
            let b = &mut self.beads[i];
            b.normal = b.normal.lerp(around, if kn(15) > 0.0 { kn(15) } else { 0.15 }).normalize_or(around);
        }
    }

    /// Her chest, her clothes or, upside down, her chin: whatever is behind a point of the compass.
    fn below(&self, p: Vec3) -> Option<Plane> {
        let away = p - self.chin;
        if away.length() < CHIN.1 {
            let n = away.normalize_or(Vec3::Z);
            return Some(Plane { n, at: n.dot(self.chin) + CHIN.1 });
        }
        if kn(9) > 0.0 {
            let (mut h, slope) = self.chest_map.lie(p.truncate())?;
            if kn(12) == 2.0 { h = self.chest_map.at(p.truncate())?; }
            if kn(12) == 3.0 { h = h.max(self.chest_map.at(p.truncate())?); }
            if h + THICK - p.z > 0.045 {
                return None;
            }
            let n = (-slope.clamp_length_max(kn(9))).extend(1.0).normalize();
            let fade = if kn(16) > 0.0 { smoothstep(0.045, kn(16), h + THICK - p.z) } else { 1.0 };
            if kn(10) == 2.0 { return Some(Plane { n, at: n.dot(p) + (fade * (h + THICK - p.z) / (n.z - slope.dot(n.truncate()))).min(if kn(21) > 0.0 { kn(21) } else { 1.0 }) }); }
            return Some(Plane { n, at: n.dot(p.truncate().extend(h)) + THICK * if kn(10) == 1.0 { 1.0 } else { n.z } });
        }
        let h = self.chest_map.at(p.truncate())?;
        // Anything deeper went past the edge of a collar.
        if h + THICK - p.z > 0.045 {
            return None;
        }
        const E: f32 = 0.004;
        let side = |d: Vec2| self.chest_map.at(p.truncate() + d).unwrap_or(h);
        let slope = vec2(side(Vec2::X * E) - side(Vec2::X * -E), side(Vec2::Y * E) - side(Vec2::Y * -E)) / (2.0 * E);
        let n = (-slope.clamp_length_max(3.0)).extend(1.0).normalize();
        Some(Plane { n, at: n.dot(p.truncate().extend(h)) + THICK * n.z })
    }

    fn lean_on(&mut self, rest: &[Option<Plane>; TIPS.len()], was: &Compass, load: &mut [f32; TIPS.len()], held: &mut [f32; TIPS.len()]) {
        for (i, (tip, plane)) in TIPS.into_iter().zip(rest).enumerate() {
            let Some(plane) = plane else { continue };
            let arm = self.compass.arm(tip);
            let deep = plane.depth(self.compass.pos + arm);
            if deep > 0.0 {
                let push = deep / self.compass.lightness(arm, plane.n);
                load[i] += push;
                self.compass.push(arm, plane.n * push);
            }
            if kn(4) > 0.0 {
                let arm = self.compass.arm(tip);
                let slip = (self.compass.pos + arm - was.pos - was.arm(tip)).reject_from_normalized(plane.n);
                if load[i] > 0.0 && let Some(along) = slip.try_normalize() {
                    let push = (slip.length() / self.compass.lightness(arm, along)).min((load[i] * kn(4) - held[i]).max(0.0));
                    held[i] += push;
                    self.compass.push(arm, -along * push);
                }
                continue;
            }
            if deep <= 0.0 { continue; }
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
        LOG.with(|l| l.borrow_mut().0 = true);
        let mut swing = (0.0f32, 0.0f32);
        for _ in 0..60 {
            w.step(pos, Quat::IDENTITY, &Pose::default());
            w.check("stop");
            let x = w.choker().compass.pos.x - hung;
            swing = (swing.0.max(x), swing.1.min(x));
            print!("{:.0}/{:.0} ", x * 1e3, w.choker().beads[0].pos.x * 1e3);
        }
        println!("swings {swing:?}, {}", w.worst);
        if std::env::var("TRACE").is_ok() { LOG.with(|l| l.borrow().2.iter().step_by(7).for_each(|t| println!("{t}"))); }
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

    /// Runs and stops in eight directions: throw, throw back, offset 2 s and 4 s later; start pose; failures of the checks.
    #[test]
    fn zz_swing() {
        std::thread::scope(|scope| for outfit in Outfit::ALL { scope.spawn(move || {
            let model = dressed(outfit, false);
            let mut w = Worn::new(&model);
            (0..180).for_each(|_| w.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default()));
            let rest = w.choker().compass.pos;
            let low = w.choker().beads[0].pos.y - rest.y;
            let (mut sum, mut off, mut far, mut list) = ([0.0f32; 3], 0.0f32, 0.0f32, String::new());
            for k in 0..8 {
                let way = Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X;
                let mut w = Worn::new(&model);
                let mut pos = Vec3::ZERO;
                for _ in 0..90 { pos += way * 5.0 * H; w.step(pos, Quat::IDENTITY, &Pose::default()); }
                let hung = w.choker().compass.pos;
                let (mut a, mut b, mut last) = (0.0f32, 0.0f32, Vec3::ZERO);
                for n in 0..240 {
                    w.step(pos, Quat::IDENTITY, &Pose::default());
                    last = w.choker().compass.pos;
                    let d = last - hung;
                    a = a.max(d.length());
                    if n > 10 { b = b.max(-d.x * way.x.signum()); }
                }
                sum[0] += a / 8.0; sum[1] += b / 8.0; sum[2] += last.x.abs() / 8.0; off = off.max(last.x.abs()); far = far.max((last.y - rest.y).abs());
                list += &format!("{:.0}/{:.0}/{:.0} ", last.x * 1e3, w.choker().eye().x * 1e3, w.choker().beads[0].pos.x * 1e3);
            }
            println!("{outfit:?}: starts x {:.1} low {:.1}; throw {:.0} back {:.0}; ends off centre {:.1}, at most {:.1}, height {:.1}: {list}", rest.x * 1e3, low * 1e3, sum[0] * 1e3, sum[1] * 1e3, sum[2] * 1e3, off * 1e3, far * 1e3);
        }); });
    }

    #[test]
    fn zz_audit() {
        let pick = |v: &str, d: f32| std::env::var(v).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
        let outfit = Outfit::ALL[pick("O", 4.0) as usize];
        let (seed, k) = (pick("SEED", 1.0), pick("K", -1.0));
        let model = dressed(outfit, false);
        let r = |n: f32| { let x = ((seed * 7.13 + k * 12.9898 + n * 78.233).sin() * 43758.547).fract(); x * 2.0 - x.signum() };
        let over = if k < -0.5 { if k < -1.5 { bend(&[("spine", Vec3::X * 0.25), ("chest", Vec3::X * 0.2)]) } else { Pose::default() } } else { bend(&[("neck", vec3(r(1.0) * 0.25, r(2.0) * 0.4, r(3.0) * 0.1)), ("head", vec3(r(4.0) * 0.25, r(5.0) * 0.5, 0.0)), ("spine", vec3(r(6.0) * 0.35, r(7.0) * 0.2, r(8.0) * 0.2)), ("chest", vec3(r(9.0) * 0.2, 0.0, r(10.0) * 0.1))]) };
        let mut w = Worn::new(&model);
        for n in 0..720 {
            let t = (n as f32 / 40.0).min(1.0);
            let pose = Pose { rot: std::array::from_fn(|i| Quat::IDENTITY.slerp(over.rot[i], t)), ..over };
            if n == 600 { LOG.with(|l| l.borrow_mut().0 = true); }
            w.step(Vec3::ZERO, Quat::IDENTITY, &pose);
        }
        LOG.with(|l| { let l = l.borrow();
            println!("{outfit:?} pose {k}: uJ per substep  strap / compass / spin");
            for (n, e) in ["integrate", "untwist", "hang", "hold", "ground", "lean_on", "last fix", "speeds"].iter().zip(&l.1) {
                println!("  {n:10} {:9.3} {:9.3} {:9.3}", e[0] / 840.0, e[1] / 840.0, e[2] / 840.0);
            }
            l.2.iter().take(pick("LINES", 40.0) as usize).for_each(|t| println!("{t}"));
        });
    }

    /// Many poses held still, reached by moving into them. `SEED` picks others.
    #[test]
    fn zz_poses() {
        let seed: f32 = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
        std::thread::scope(|scope| for outfit in Outfit::ALL.into_iter().filter(|o| std::env::var("ONLY").map_or(true, |l| l.split(',').any(|n| format!("{o:?}").starts_with(n)))) { scope.spawn(move || {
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
