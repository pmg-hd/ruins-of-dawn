//! Pieces of the port city: houses with tiled roofs, humpbacked bridges, boats, lamps and the winches of the arsenal.
use super::{
    build::{Builder, Conduit, Flag, LeverDef, Mat, Model, PROUD, Power, buf},
    shapes::{Buf, Frame3},
};
use crate::{
    types::*,
    world::{UseKind, physics::Surface, terrain::{hash, noise}},
};
use std::f32::consts::{PI, TAU};

/// Bottom of the canals, and their water: deep enough to break a fall, shallow enough to wade. Every quay can be climbed from there.
pub const BED: f32 = -2.2;
pub const WATER: f32 = -1.45;
/// Lamp oil in the evening.
pub const LAMP: Vec3 = vec3(1.0, 0.72, 0.4);
pub const IRON: Vec3 = vec3(0.24, 0.25, 0.33);
const TIMBER: Vec3 = vec3(0.86, 0.7, 0.6);

/// Colours of the plaster, from the brush of whoever painted the last boat.
pub const PAINT: [Vec3; 8] = [
    vec3(0.98, 0.72, 0.56),
    vec3(0.99, 0.86, 0.62),
    vec3(0.92, 0.58, 0.5),
    vec3(0.98, 0.93, 0.84),
    vec3(0.96, 0.78, 0.74),
    vec3(0.8, 0.86, 0.84),
    vec3(0.95, 0.68, 0.42),
    vec3(0.88, 0.76, 0.68),
];

/// Pictures of the sheet that tools/build_town.py paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Lit,
    Shut,
    Blue,
    Flowers,
    GothicLit,
    Gothic,
    Door,
    Shop,
}

/// What a side of a house looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Street,
    /// Straight out of the water, or somewhere without doors.
    Canal,
}
/// Outward direction of a wall and what is there.
pub type Face = (Vec3, Side);

/// Picture on a wall. `foot` is the middle of its lower edge, on the wall.
pub fn pane(b: &mut Builder, foot: Vec3, normal: Vec3, w: f32, p: Pane) {
    let side = Vec3::Y.cross(normal) * w * 0.5;
    let up = Vec3::Y * w * 1.5;
    let (u, v) = ((p as usize % 4) as f32 / 4.0, (p as usize / 4) as f32 / 2.0);
    let (e, f) = (0.002, 0.002);
    let uv = [[u + e, v + 0.5 - f], [u + 0.25 - e, v + 0.5 - f], [u + 0.25 - e, v + f], [u + e, v + f]];
    b.buf(Mat::Pane, foot).quad([foot - side, foot + side, foot + side + up, foot - side + up], normal, uv, [1.0; 4]);
}

/// Hipped roof over a rectangle. `over` is how far its eaves stand out.
pub fn roof(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32, over: f32, pitch: f32) {
    let (lo, hi) = (lo - over, hi + over);
    let size = hi - lo;
    let run = size.min_element() * 0.5;
    let rise = run * pitch;
    let (a, c) = if size.x > size.y { (vec2(lo.x + run, lo.y + run), vec2(hi.x - run, lo.y + run)) } else { (vec2(lo.x + run, lo.y + run), vec2(lo.x + run, hi.y - run)) };
    let low = |p: Vec2| vec3(p.x, y, p.y);
    let top = |p: Vec2| vec3(p.x, y + rise, p.y);
    let (p00, p10, p11, p01) = (low(lo), low(vec2(hi.x, lo.y)), low(hi), low(vec2(lo.x, hi.y)));
    let (a, c) = (top(a), top(c));
    // Eave from left to right, then the ridge back.
    let sides = if size.x > size.y {
        [[p10, p00, a, c], [p01, p11, c, a], [p00, p01, a, a], [p11, p10, c, c]]
    } else {
        [[p10, p00, a, a], [p01, p11, c, c], [p00, p01, c, a], [p11, p10, a, c]]
    };
    let mut g = Buf { uv_scale: 3.0, ..Default::default() };
    for q in sides {
        let along = (q[1] - q[0]).normalize();
        let n = along.cross((q[2] + q[3]) * 0.5 - q[0]).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        let slope = along.cross(n).normalize();
        let uv = q.map(|p| [(p - q[0]).dot(along) / 3.0, (p - q[0]).dot(slope).abs() / -3.0]);
        g.quad(q, n, uv, [0.94, 0.94, 1.0, 1.0]);
    }
    b.mesh_hull(&g, Surface::Stone);
    let mid = low((lo + hi) * 0.5);
    // The buffer of the level is split in cells: large roofs are few.
    b.buf(Mat::Tiles, mid).append(&g, Mat4::IDENTITY);
    b.buf(Mat::Wood, mid).quad([p00, p10, p11, p01], -Vec3::Y, [p00, p10, p11, p01].map(|p| [p.x / 4.0, p.z / 4.0]), [0.7; 4]);
    b.show_tinted(Mat::Tiles, a.min(c) - vec3(0.14, 0.1, 0.14), a.max(c) + vec3(0.14, 0.1, 0.14), vec3(0.95, 0.9, 0.88));
}

/// Chimney with the wide mouth that the city is known for.
fn chimney(b: &mut Builder, foot: Vec3, h: f32, tint: Vec3) {
    b.show_tinted(Mat::Plaster, foot - vec3(0.36, 0.0, 0.36), foot + vec3(0.36, h, 0.36), tint);
    let g = b.buf(Mat::Tiles, foot);
    g.lathe(Frame3::yaw(foot + Vec3::Y * h, PI * 0.25), &[(0.4, -0.02), (0.78, 0.7), (0.78, 0.86), (0.3, 0.9), (0.0, 0.9)], 4, false);
}

pub struct House {
    pub lo: Vec2,
    pub hi: Vec2,
    /// Where its walls start: the bed of a canal or the ground.
    pub base: f32,
    pub h: f32,
    pub paint: usize,
}
impl House {
    /// Solid house. Its windows are painted on: nothing on its walls can be held.
    pub fn build(&self, b: &mut Builder, faces: &[Face]) {
        let (lo, hi, h) = (self.lo, self.hi, self.h);
        let tint = PAINT[self.paint % PAINT.len()];
        b.show_tinted(Mat::Plaster, vec3(lo.x, self.base, lo.y), vec3(hi.x, h, hi.y), tint);
        b.hull(vec3(lo.x, self.base, lo.y), vec3(hi.x, h, hi.y), Surface::Stone);
        roof(b, lo, hi, h, 0.4, 0.42);
        let seed = (lo.x * 3.0 + lo.y * 7.0) as i32;
        for k in 0..2 {
            let p = lo + (hi - lo) * vec2(0.25 + 0.5 * k as f32, 0.3 + 0.4 * hash(seed, k, 1));
            chimney(b, vec3(p.x, h + 0.3, p.y), 1.6 + hash(seed, k, 2) * 0.8, tint);
        }
        for (k, (n, side)) in faces.iter().enumerate() {
            self.face(b, *n, *side, seed + k as i32 * 11);
        }
    }
    /// Both ends of a wall at ground level, from left to right as seen from outside.
    fn wall(&self, n: Vec3) -> (Vec3, Vec3) {
        let c = (self.lo + self.hi) * 0.5;
        let half = (self.hi - self.lo) * 0.5;
        let along = Vec3::Y.cross(n);
        let mid = vec3(c.x + n.x * half.x, 0.0, c.y + n.z * half.y);
        let d = along * (along.x.abs() * half.x + along.z.abs() * half.y);
        (mid - d, mid + d)
    }
    fn face(&self, b: &mut Builder, n: Vec3, side: Side, seed: i32) {
        let (a, c) = self.wall(n);
        let (len, along) = (a.distance(c), (c - a).normalize());
        // Stone foot and cornice.
        let strip = |b: &mut Builder, y0: f32, y1: f32, out: f32| {
            let (p, q) = (a - n * 0.1 + Vec3::Y * y0, c + n * out + Vec3::Y * y1);
            b.show(Mat::Stone, p.min(q), p.max(q));
        };
        strip(b, self.base, if side == Side::Canal { 0.3 } else { 0.7 }, 0.05);
        strip(b, self.h - 0.42, self.h - 0.08, 0.16);
        let cols = ((len - 0.8) / 2.9).floor().max(1.0) as i32;
        let at = |k: i32| a + along * (len * (k as f32 + 0.5) / cols as f32);
        let grand = hash(seed, 1, 1) < 0.4;
        let floors = ((self.h - 4.4) / 3.0).floor() as i32;
        for k in 0..cols {
            let r = hash(seed, k, 3);
            if side == Side::Street {
                let (p, w) = if r < 0.45 { (Pane::Door, 1.9) } else if r < 0.75 { (Pane::Shop, 2.5) } else { continue };
                pane(b, at(k) + n * (0.05 + PROUD), n, w, p);
                if p == Pane::Shop {
                    awning(b, at(k) + n * 0.02 + Vec3::Y * 3.5, n, 2.7, (seed + k) as usize);
                }
            }
        }
        for f in 0..floors.max(1) {
            strip(b, 4.0 + f as f32 * 3.0, 4.14 + f as f32 * 3.0, 0.05);
            for k in 0..cols {
                let r = hash(seed + f * 5, k, 7);
                let (p, w) = match f {
                    0 if grand => (if r < 0.55 { Pane::GothicLit } else { Pane::Gothic }, 1.75),
                    _ if r < 0.28 => (Pane::Lit, 1.9),
                    _ if r < 0.5 => (Pane::Shut, 1.9),
                    _ if r < 0.74 => (if self.paint % 2 == 0 { Pane::Flowers } else { Pane::Blue }, 1.9),
                    _ => (Pane::Blue, 1.9),
                };
                pane(b, at(k) + n * PROUD * 1.6 + Vec3::Y * (4.16 + f as f32 * 3.0), n, w, p);
            }
        }
    }
}

const STRIPES: [Vec3; 4] = [vec3(0.86, 0.3, 0.28), vec3(0.24, 0.52, 0.62), vec3(0.94, 0.66, 0.26), vec3(0.36, 0.56, 0.4)];
/// Striped cloth over a shop, above her head. `top` is the middle of its upper edge.
pub fn awning(b: &mut Builder, top: Vec3, normal: Vec3, w: f32, colour: usize) {
    let side = Vec3::Y.cross(normal);
    let n = (w / 0.42).round() as i32;
    let drop = |v: f32| normal * v * 1.25 - Vec3::Y * (v * 0.62 + 0.12 * (v * PI).sin());
    for k in 0..n {
        let g = b.buf(Mat::Cloth, top);
        g.tint = if k % 2 == 0 { STRIPES[colour % 4] } else { vec3(0.98, 0.94, 0.86) };
        let x = |u: f32| side * ((k as f32 + u) / n as f32 - 0.5) * w;
        g.surface(1, 4, |u, v| top + x(u) + drop(1.0 - v));
        // Scalloped edge.
        g.surface(3, 1, |u, v| top + x(u) + drop(1.0) - Vec3::Y * (1.0 - v) * (0.12 + 0.12 * (u * PI).sin()));
        g.tint = Vec3::ONE;
    }
}

/// Iron post with three lanterns.
pub fn lamp_post(b: &mut Builder, foot: Vec3) {
    let f = Frame3::at(foot);
    let g = b.buf(Mat::Cloth, foot);
    g.tint = IRON;
    g.lathe(f, &[(0.3, 0.0), (0.3, 0.14), (0.16, 0.3), (0.1, 0.7), (0.07, 0.8), (0.06, 3.0), (0.12, 3.06), (0.05, 3.15)], 10, true);
    let heads = [vec3(0.0, 3.2, 0.0), vec3(-0.5, 2.8, 0.0), vec3(0.5, 2.8, 0.0)];
    for p in &heads[1..] {
        g.tube(&[foot + vec3(0.0, 2.6, 0.0), foot + vec3(p.x * 0.7, 2.55, 0.0), foot + *p], 0.03, 0.03, 6);
    }
    for p in heads {
        g.lathe(Frame3::at(foot + p), &[(0.06, 0.0), (0.12, 0.04), (0.13, 0.06)], 6, false);
        g.lathe(Frame3::at(foot + p), &[(0.19, 0.4), (0.06, 0.52), (0.0, 0.6)], 6, false);
    }
    g.tint = Vec3::ONE;
    for p in heads {
        b.buf(Mat::Ember, foot).lathe(Frame3::at(foot + p), &[(0.1, 0.06), (0.16, 0.4)], 6, false);
    }
    b.level.lamps.push(PointLight { pos: foot + Vec3::Y * 3.2, color: LAMP * 1.1, radius: 8.0 });
    b.hull(foot - vec3(0.14, 0.0, 0.14), foot + vec3(0.14, 3.2, 0.14), Surface::Metal);
}

/// Lantern on a wall.
pub fn wall_lamp(b: &mut Builder, at: Vec3, normal: Vec3) {
    let p = at + normal * 0.45;
    let g = b.buf(Mat::Cloth, at);
    g.tint = IRON;
    g.tube(&[at - normal * 0.05, at + Vec3::Y * 0.5 + normal * 0.1, p + Vec3::Y * 0.6], 0.03, 0.03, 6);
    g.lathe(Frame3::at(p), &[(0.18, 0.36), (0.06, 0.46), (0.0, 0.6)], 6, false);
    g.tint = Vec3::ONE;
    b.buf(Mat::Ember, at).lathe(Frame3::at(p), &[(0.0, 0.0), (0.1, 0.02), (0.15, 0.36)], 6, false);
    b.level.lamps.push(PointLight { pos: p, color: LAMP, radius: 7.0 });
}

/// Beam of one piece along a line: `half` as wide to each side of it, from `lo` to `hi` above it.
fn railing(b: &mut Builder, mat: Mat, tint: Vec3, line: &[Vec3], half: f32, lo: f32, hi: f32) {
    let side = |k: usize| {
        let d = line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)];
        Vec3::Y.cross(d).normalize()
    };
    let g = b.buf(mat, line[line.len() / 2]);
    g.tint = tint;
    let mut far = 0.0;
    for (k, l) in line.windows(2).enumerate() {
        let (p, q, m, n) = (l[0], l[1], side(k) * half, side(k + 1) * half);
        let (a, c) = (far / 2.0, (far + p.distance(q)) / 2.0);
        far += p.distance(q);
        let (dn, up) = (Vec3::Y * lo, Vec3::Y * hi);
        let across = Vec3::Y.cross(q - p).normalize();
        let top = (q - p).cross(across).normalize();
        let (e, h) = (half, (hi - lo) * 0.5);
        g.quad([p - m + up, p + m + up, q + n + up, q - n + up], top, [[a, 0.0], [a, e], [c, e], [c, 0.0]], [1.0; 4]);
        g.quad([p - m + dn, p + m + dn, q + n + dn, q - n + dn], -top, [[a, 0.0], [a, e], [c, e], [c, 0.0]], [0.8; 4]);
        g.quad([p + m + dn, q + n + dn, q + n + up, p + m + up], across, [[a, h], [c, h], [c, 0.0], [a, 0.0]], [1.0; 4]);
        g.quad([p - m + dn, q - n + dn, q - n + up, p - m + up], -across, [[a, h], [c, h], [c, 0.0], [a, 0.0]], [1.0; 4]);
    }
    for (k, out) in [(0, -1.0), (line.len() - 1, 1.0f32)] {
        let (p, m) = (line[k], side(k) * half);
        let n = m.normalize().cross(Vec3::Y) * out;
        g.quad([p - m + Vec3::Y * lo, p + m + Vec3::Y * lo, p + m + Vec3::Y * hi, p - m + Vec3::Y * hi], n, [[0.0; 2]; 4], [1.0; 4]);
    }
    g.tint = Vec3::ONE;
}

/// Humpbacked bridge from `a` to `c`, both at the height of the quays. She can wade through below it.
pub fn bridge(b: &mut Builder, a: Vec3, c: Vec3, width: f32, rise: f32) {
    const N: usize = 18;
    let along = (c - a).normalize();
    let side = Vec3::Y.cross(along) * width * 0.5;
    let up = |t: f32| Vec3::Y * 4.0 * rise * t * (1.0 - t);
    let at = |t: f32| a.lerp(c, t) + up(t);
    let mut g = Buf { uv_scale: 5.0, ..Default::default() };
    let mut under = Buf { uv_scale: 4.0, ..Default::default() };
    let deep = |t: f32| at(t) - Vec3::Y * 0.42;
    for k in 0..N {
        let (s, t) = (k as f32 / N as f32, (k + 1) as f32 / N as f32);
        let uv = |p: Vec3| [p.x / 5.0, p.z / 5.0];
        let quad = |g: &mut Buf, p: [Vec3; 4], n: Vec3, up: bool| {
            let uv = if up { p.map(uv) } else { p.map(|p| [p.dot(along) / 4.0, p.y / 4.0]) };
            g.quad(p, n, uv, [1.0; 4]);
        };
        let n = side.normalize().cross(at(t) - at(s)).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        quad(&mut g, [at(s) - side, at(s) + side, at(t) + side, at(t) - side], n, true);
        quad(&mut under, [deep(s) - side, deep(s) + side, deep(t) + side, deep(t) - side], -n, true);
        for d in [-1.0, 1.0] {
            quad(&mut under, [deep(s) + side * d, deep(t) + side * d, at(t) + side * d, at(s) + side * d], side.normalize() * d, false);
        }
    }
    let mid = (a + c) * 0.5;
    b.buf(Mat::Paving, mid).append(&g, Mat4::IDENTITY);
    b.buf(Mat::Stone, mid).append(&under, Mat4::IDENTITY);
    let mut all = g;
    all.append(&under, Mat4::IDENTITY);
    b.mesh_hull(&all, Surface::Stone);
    // Parapets follow the curve in pieces.
    const M: usize = 8;
    let yaw = dir_yaw(along);
    for d in [-1.0f32, 1.0] {
        let line: Vec<Vec3> = (0..=M).map(|k| at(0.06 + 0.88 * k as f32 / M as f32) + side * d * 0.93).collect();
        railing(b, Mat::Stone, Vec3::splat(0.96), &line, 0.13, -0.05, 0.84);
        railing(b, Mat::Stone, Vec3::ONE, &line, 0.19, 0.8, 0.93);
        for l in line.windows(2) {
            let (p, q) = (l[0], l[1]);
            let tilt = ((q.y - p.y) / (q - p).with_y(0.0).length()).atan();
            let f = Frame3 { at: (p + q) * 0.5 + Vec3::Y * 0.45, rot: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-tilt) };
            b.hull_at(f, vec3(0.16, 0.48, p.distance(q) * 0.5 + 0.02), Surface::Stone);
        }
        for t in [0.06, 0.94] {
            let p = at(t) + side * d * 0.93;
            b.solid(Mat::Stone, p - vec3(0.24, 0.3, 0.24), p + vec3(0.24, 1.12, 0.24));
        }
    }
}

/// Striped post for the boats.
pub fn mooring(b: &mut Builder, x: f32, z: f32, colour: usize) {
    let foot = vec3(x, BED, z);
    let lean = vec3(hash(x as i32, z as i32, 3) - 0.5, 0.0, hash(x as i32, z as i32, 4) - 0.5) * 0.3;
    const N: usize = 12;
    for k in 0..N {
        let p = |k: usize| foot + (lean + Vec3::Y * 3.7) * (k as f32 / N as f32);
        let g = b.buf(Mat::Cloth, foot);
        g.tint = if k % 2 == 0 { STRIPES[colour % 4] } else { vec3(0.96, 0.92, 0.86) };
        g.tube(&[p(k), p(k + 1)], 0.11, 0.11, 8);
        g.tint = Vec3::ONE;
    }
    b.buf(Mat::Gold, foot).lathe(Frame3::at(foot + lean + Vec3::Y * 3.68), &[(0.12, 0.0), (0.15, 0.08), (0.0, 0.26)], 8, true);
    let up = Quat::from_rotation_arc(Vec3::Y, (lean + Vec3::Y * 3.7).normalize());
    b.hull_at(Frame3 { at: foot + (lean + Vec3::Y * 3.7) * 0.5, rot: up }, vec3(0.09, 1.8, 0.09), Surface::Wood);
}

/// Boat seen from above as a leaf: `len` long, `wide` in the middle, its sides `high` over the water and higher at both ends.
fn shell(len: f32, wide: f32, high: f32, sheer: f32, keel: f32) -> impl Fn(f32, f32) -> Vec3 + Copy {
    // t runs from stern to bow, s from the keel (0) up to the rim (1).
    move |t: f32, s: f32| {
        let k = t * 2.0 - 1.0;
        let w = wide * 0.5 * (1.0 - k.abs().powf(2.6)).max(0.0) * s.powf(0.45);
        let rim = high + sheer * k.abs().powi(4);
        vec3(w, keel + (rim - keel) * s, k * len * 0.5)
    }
}
/// Narrow black boat with its iron at the bow.
pub fn gondola(b: &mut Builder, x: f32, z: f32, yaw: f32, colour: usize) {
    let f = Frame3::yaw(vec3(x, WATER, z), yaw);
    let hull = shell(8.4, 1.35, 0.42, 1.0, -0.4);
    let mut g = Buf { tint: vec3(0.26, 0.24, 0.32), ..Default::default() };
    g.surface(16, 4, |u, v| f.p(hull(1.0 - u, v)));
    g.surface(16, 4, |u, v| f.p(hull(u, v) * vec3(-1.0, 1.0, 1.0)));
    let mut inner = Buf { tint: vec3(0.72, 0.42, 0.34), ..Default::default() };
    inner.surface(16, 2, |u, v| f.p(hull(0.08 + u * 0.84, 1.0) * vec3((v * 2.0 - 1.0) * 0.94, 1.0, 1.0) - Vec3::Y * 0.2));
    let mut solid = g.clone();
    solid.append(&inner, Mat4::IDENTITY);
    b.mesh_hull(&solid, Surface::Wood);
    b.buf(Mat::Wood, f.at).append(&g, Mat4::IDENTITY);
    b.buf(Mat::Wood, f.at).append(&inner, Mat4::IDENTITY);
    let rim = |d: f32| (0..=16).map(|k| f.p(hull(k as f32 / 16.0, 1.0) * vec3(d, 1.0, 1.0))).collect::<Vec<_>>();
    for d in [-1.0, 1.0] {
        b.buf(Mat::Gold, f.at).tube(&rim(d), 0.035, 0.035, 5);
    }
    let bow = hull(1.0, 1.0);
    let iron: Vec<Vec3> = [(0.0, 0.0), (0.12, 0.45), (0.02, 0.85), (0.3, 1.0)].map(|(z, y)| f.p(bow + vec3(0.0, y, z))).into();
    b.buf(Mat::Trim, f.at).tube(&iron, 0.05, 0.03, 6);
    let seat = Frame3 { at: f.p(vec3(0.0, 0.36, -0.7)), rot: f.rot };
    b.show_at(Mat::Cloth, seat, vec3(0.4, 0.12, 0.5), STRIPES[colour % 4]);
}

/// Water over a rectangle. `deep` is how deep it looks: it hides the bottom of the open sea.
pub fn water(b: &mut Builder, lo: Vec2, hi: Vec2, deep: f32) {
    let n = ((hi - lo) / 24.0).ceil().max(Vec2::ONE);
    for (i, j) in (0..n.x as i32).flat_map(|i| (0..n.y as i32).map(move |j| (i, j))) {
        let p = |i: i32, j: i32| lo + (hi - lo) * vec2(i as f32, j as f32) / n;
        let (a, c) = (p(i, j), p(i + 1, j + 1));
        let q = [vec3(a.x, WATER, c.y), vec3(c.x, WATER, c.y), vec3(c.x, WATER, a.y), vec3(a.x, WATER, a.y)];
        b.buf(Mat::Water, vec3((a.x + c.x) * 0.5, WATER, (a.y + c.y) * 0.5)).quad(q, Vec3::Y, [[deep, 0.0]; 4], [1.0; 4]);
    }
}

/// Mouth of a canal under a building, behind an iron grate. `foot` lies on the wall at the bed.
pub fn culvert(b: &mut Builder, foot: Vec3, normal: Vec3, w: f32) {
    let yaw = dir_yaw(normal);
    let f = Frame3::yaw(foot + normal * 0.04, yaw);
    let h = -BED - 0.35;
    b.show_at(Mat::Rune, Frame3 { at: f.p(Vec3::Y * h * 0.5), ..f }, vec3(w * 0.5, h * 0.5, 0.03), vec3(0.2, 0.2, 0.3));
    let n = (w / 0.34) as i32;
    let g = b.buf(Mat::Cloth, foot);
    g.tint = IRON;
    for k in 0..=n {
        let x = (k as f32 / n as f32 - 0.5) * w;
        g.tube(&[f.p(vec3(x, 0.0, 0.14)), f.p(vec3(x, h, 0.14))], 0.035, 0.035, 6);
    }
    g.tube(&[f.p(vec3(-w * 0.5, h * 0.62, 0.16)), f.p(vec3(w * 0.5, h * 0.62, 0.16))], 0.045, 0.045, 6);
    g.tint = Vec3::ONE;
}

/// Wall between two corners with openings in it: (from, to, sill, head), along whichever of X and Z is longer. The camera stays inside of it too.
pub fn wall(b: &mut Builder, mat: Mat, tint: Vec3, lo: Vec3, hi: Vec3, holes: &[(f32, f32, f32, f32)]) {
    let across = hi.x - lo.x > hi.z - lo.z;
    let mut put = |a: f32, c: f32, y0: f32, y1: f32| {
        if c - a > 0.01 && y1 - y0 > 0.01 {
            let (p, q) = if across { (vec3(a, y0, lo.z), vec3(c, y1, hi.z)) } else { (vec3(lo.x, y0, a), vec3(hi.x, y1, c)) };
            // Bevelled edges must not show where two pieces meet.
            let f = Frame3::at((p + q) * 0.5);
            let g = b.buf(mat, f.at);
            g.tint = tint;
            g.bevel_box(f, (q - p) * 0.5, 0.0008);
            g.tint = Vec3::ONE;
            b.hull(p, q, Surface::Stone);
        }
    };
    let (mut from, to) = if across { (lo.x, hi.x) } else { (lo.z, hi.z) };
    for (a, c, sill, head) in holes {
        put(from, *a, lo.y, hi.y);
        // The floor covers a wall under a door.
        if *sill > 0.01 {
            put(*a, *c, lo.y, *sill);
        }
        put(*a, *c, *head, hi.y);
        from = *c;
    }
    put(from, to, lo.y, hi.y);
}

/// Floor of planks on beams.
pub fn planks(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.show_tinted(Mat::Wood, lo, hi - Vec3::Y * 0.05, vec3(0.7, 0.56, 0.5));
    let n = ((hi.x - lo.x) / 0.5).round().max(1.0);
    let w = (hi.x - lo.x) / n;
    for k in 0..n as i32 {
        let x = lo.x + k as f32 * w;
        let tone = 0.94 + hash(k, lo.z as i32, 5) * 0.2;
        b.show_tinted(Mat::Wood, vec3(x + 0.012, hi.y - 0.07, lo.z + 0.02), vec3(x + w - 0.012, hi.y, hi.z - 0.02), vec3(1.0, 0.86, 0.74) * tone);
    }
    b.hull(lo, hi, Surface::Wood);
}
/// Eight-sided hull for something round.
pub fn round_hull(b: &mut Builder, foot: Vec3, r: f32, h: f32) {
    let half = vec3(r * 0.76, h * 0.5, r * 0.76);
    b.hull(foot - half * vec3(1.0, 0.0, 1.0), foot + vec3(half.x, h, half.z), Surface::Stone);
    b.hull_at(Frame3::yaw(foot + Vec3::Y * h * 0.5, PI * 0.25), half, Surface::Stone);
}
/// Upright timber.
pub fn post(b: &mut Builder, foot: Vec3, top: f32) {
    let (lo, hi) = (foot - vec3(0.2, 0.0, 0.2), vec3(foot.x + 0.2, top, foot.z + 0.2));
    b.show_tinted(Mat::Wood, lo, hi, TIMBER);
    b.hull(lo, hi, Surface::Wood);
}
/// Beam she can hang from. `a`-`c` is its upper front edge.
pub fn beam(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3) {
    let back = c - normal * 0.4 - Vec3::Y * 0.4;
    let (lo, hi) = (a.min(back), a.max(back).max(c));
    b.show_tinted(Mat::Wood, lo, hi - Vec3::Y * PROUD, TIMBER);
    b.hull(lo, hi, Surface::Wood);
    b.level.ledges.push(crate::world::Ledge { a, b: c, normal, top: false, slippery: false, col: None });
}
/// Ladder on the edge of a floor. `foot` is at its lower end, in the plane of the edge.
pub fn ladder(b: &mut Builder, foot: Vec3, normal: Vec3, h: f32) {
    let side = Vec3::Y.cross(normal) * 0.42;
    b.level.walls.push(crate::world::ClimbWall { center: foot + normal * 0.12 + Vec3::Y * h * 0.5, normal, half_w: 0.5, half_h: h * 0.5, top_exit: true });
    let g = b.buf(Mat::Wood, foot);
    g.tint = vec3(1.05, 0.84, 0.68);
    let at = foot + normal * 0.08;
    for s in [-1.0, 1.0] {
        g.tube(&[at + side * s, at + side * s + Vec3::Y * (h + 0.02)], 0.05, 0.05, 6);
    }
    for k in 1..(h / 0.31) as i32 {
        let y = Vec3::Y * k as f32 * 0.31;
        g.tube(&[at - side + y, at + side + y], 0.035, 0.035, 5);
    }
    g.tint = Vec3::ONE;
    let e = side.abs() * 0.92 + normal.abs() * 0.04 + Vec3::Y * h * 0.5;
    let c = foot + normal * 0.08 + Vec3::Y * h * 0.5;
    b.hull(c - e, c + e, Surface::Wood);
}
/// Crate that is part of the way: its edges are exactly where they look.
pub fn crate_box(b: &mut Builder, lo: Vec3, hi: Vec3) {
    let (c, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    b.show_tinted(Mat::Wood, lo + 0.05, hi - vec3(0.05, 0.03, 0.05), vec3(1.0, 0.82, 0.66));
    let bar = 0.09;
    for s in [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, 1.0)] {
        let p = c + vec3(s.x * (half.x - bar), 0.0, s.y * (half.z - bar));
        b.show_tinted(Mat::Wood, p - vec3(bar, half.y, bar), p + vec3(bar, half.y, bar), TIMBER);
    }
    for y in [lo.y + bar, hi.y - bar - 0.012] {
        for s in [-1.0, 1.0] {
            let p = vec3(c.x, y, c.z + s * (half.z - bar + 0.01));
            b.show_tinted(Mat::Wood, p - vec3(half.x - bar * 2.0, bar, bar), p + vec3(half.x - bar * 2.0, bar, bar), TIMBER);
            let p = vec3(c.x + s * (half.x - bar + 0.01), y, c.z);
            b.show_tinted(Mat::Wood, p - vec3(bar, bar, half.z - bar * 2.0), p + vec3(bar, bar, half.z - bar * 2.0), TIMBER);
        }
    }
    b.hull(lo, hi, Surface::Wood);
}

/// Winch with a chain on its drum, and the lantern that burns once the chain is off.
pub fn winch(b: &mut Builder, foot: Vec3, facing: Vec3, flag: Flag, needs: Option<Flag>) {
    let lever = b.usable(UseKind::Lever, foot, facing, needs.is_none());
    b.level.levers.push(LeverDef { usable: lever, sets: flag, needs, runs: None });
    let f = Frame3::yaw(foot - facing * 1.25, dir_yaw(facing));
    for s in [-1.0, 1.0] {
        b.show_at(Mat::Wood, Frame3 { at: f.p(vec3(s * 0.85, 0.65, 0.0)), ..f }, vec3(0.09, 0.65, 0.34), TIMBER);
    }
    let rot = f.rot * Quat::from_rotation_z(PI * 0.5);
    let drum = [(0.0, -0.76), (0.46, -0.76), (0.46, -0.66), (0.3, -0.64), (0.3, 0.64), (0.46, 0.66), (0.46, 0.76), (0.0, 0.76)];
    b.buf(Mat::Wood, foot).lathe(Frame3 { at: f.p(Vec3::Y * 0.9), rot }, &drum, 14, false);
    let g = b.buf(Mat::Cloth, foot);
    g.tint = IRON;
    let turns: Vec<Vec3> = (0..=72).map(|k| k as f32 / 72.0).map(|t| f.p(vec3(t * 1.1 - 0.55, 0.9 + (t * TAU * 6.0).cos() * 0.35, (t * TAU * 6.0).sin() * 0.35))).collect();
    g.tube(&turns, 0.05, 0.05, 5);
    g.tint = Vec3::ONE;
    b.hull_at(Frame3 { at: f.p(Vec3::Y * 0.65), ..f }, vec3(0.94, 0.65, 0.42), Surface::Wood);
    beacon(b, f.p(vec3(1.35, 1.5, 0.0)), 0.26, flag);
    b.buf(Mat::Wood, foot).tube(&[f.p(vec3(1.35, 0.0, 0.0)), f.p(vec3(1.35, 1.25, 0.0))], 0.06, 0.06, 6);
    b.hull_at(Frame3 { at: f.p(vec3(1.35, 0.85, 0.0)), ..f }, vec3(0.12, 0.85, 0.12), Surface::Wood);
}
/// Lantern that burns once `flag` holds.
pub fn beacon(b: &mut Builder, at: Vec3, r: f32, flag: Flag) {
    let f = Frame3::at(at);
    let g = b.buf(Mat::Cloth, at);
    g.tint = IRON;
    g.lathe(f, &[(0.0, -r * 1.2), (r * 0.9, -r * 1.05), (r, -r * 0.95)], 8, false);
    g.lathe(f, &[(r * 1.25, r * 0.95), (r * 0.4, r * 1.6), (0.0, r * 2.0)], 8, false);
    g.tint = Vec3::ONE;
    let mut glass = |mat: Mat| {
        let mut m = Model::new();
        buf(&mut m, mat).lathe(f, &[(r * 0.8, -r), (r, r)], 8, false);
        b.model(m)
    };
    let models = [glass(Mat::Rune), glass(Mat::Ember)];
    b.level.conduits.push(Conduit { models, at, path: vec![], power: Power::Flag(flag) });
}

/// The ship to the north: hull, deck, two masts with furled sails and the cabin aft. Its bow points along +X.
pub fn ship(b: &mut Builder, at: Vec3, deck: f32) {
    let (len, wide) = (30.0, 7.6);
    let f = Frame3::yaw(at.with_y(0.0), PI * 0.5);
    let hull = shell(len, wide, deck + 0.75, 1.5, BED - 0.4);
    let (t0, t1) = (0.0, 1.0);
    let part = |lo: f32, hi: f32, tint: Vec3| {
        let mut g = Buf { tint, ..Default::default() };
        g.surface(26, 4, |u, v| f.p(hull(t1 + (t0 - t1) * u, lo + (hi - lo) * v)));
        g.surface(26, 4, |u, v| f.p(hull(t0 + (t1 - t0) * u, lo + (hi - lo) * v) * vec3(-1.0, 1.0, 1.0)));
        g
    };
    // Up to the deck; the rail above is open where the gangway comes in.
    let line = (deck - BED + 0.4) / (deck + 0.75 - BED + 0.4);
    let mut solid = Buf::default();
    for (lo, hi, tint) in [(0.0, line * 0.8, vec3(0.42, 0.52, 0.66)), (line * 0.8, line, vec3(0.98, 0.9, 0.78))] {
        let g = part(lo, hi, tint);
        b.buf(Mat::Wood, at).append(&g, Mat4::IDENTITY);
        solid.append(&g, Mat4::IDENTITY);
    }
    let mut floor = Buf { tint: vec3(1.12, 0.96, 0.8), ..Default::default() };
    floor.surface(26, 4, |u, v| f.p((hull(0.004 + u * 0.992, line) * vec3(v * 2.0 - 1.0, 1.0, 1.0)).with_y(deck)));
    b.buf(Mat::Wood, at).append(&floor, Mat4::IDENTITY);
    solid.append(&floor, Mat4::IDENTITY);
    b.mesh_hull(&solid, Surface::Wood);
    // Rail.
    const N: i32 = 22;
    for d in [-1.0f32, 1.0] {
        let p = |k: i32| {
            let q = hull(0.02 + 0.96 * k as f32 / N as f32, line);
            f.p(vec3(q.x * d, deck, q.z))
        };
        let mut runs: Vec<Vec<Vec3>> = vec![vec![]];
        for k in 0..=N {
            let q = p(k);
            if q.z < at.z && (q.x - GANGWAY).abs() < 1.5 {
                runs.push(vec![]);
            } else {
                runs.last_mut().unwrap().push(q);
            }
        }
        for run in runs.iter().filter(|r| r.len() > 1) {
            railing(b, Mat::Wood, vec3(0.98, 0.9, 0.78), run, 0.08, -0.05, 0.82);
            railing(b, Mat::Wood, vec3(0.62, 0.4, 0.34), run, 0.14, 0.82, 0.92);
            for l in run.windows(2) {
                // A little shorter than what is drawn: nobody is stopped by the air at its end.
                let mid = (l[0] + l[1]) * 0.5 + Vec3::Y * 0.42;
                b.hull_at(Frame3::yaw(mid, dir_yaw(l[1] - l[0])), vec3(0.08, 0.5, l[0].distance(l[1]) * 0.5 - 0.1), Surface::Wood);
            }
        }
    }
    // Cabin aft, with lit windows.
    let (x0, x1, top) = (at.x - 9.6, at.x - 5.2, deck + 2.5);
    let (z0, z1) = (at.z - 2.2, at.z + 2.2);
    b.show_tinted(Mat::Wood, vec3(x0, deck - 0.1, z0), vec3(x1, top, z1), vec3(0.98, 0.9, 0.78));
    b.hull(vec3(x0, deck - 0.1, z0), vec3(x1, top, z1), Surface::Wood);
    b.show_tinted(Mat::Wood, vec3(x0 - 0.25, top, z0 - 0.25), vec3(x1 + 0.25, top + 0.16, z1 + 0.25), vec3(0.62, 0.4, 0.34));
    pane(b, vec3(x1 + PROUD, deck, at.z), Vec3::X, 1.4, Pane::Door);
    for z in [-1.0, 1.0] {
        pane(b, vec3((x0 + x1) * 0.5 - 1.1, deck + 0.35, at.z + z * (2.2 + PROUD)), Vec3::Z * z, 1.1, Pane::GothicLit);
        pane(b, vec3((x0 + x1) * 0.5 + 1.1, deck + 0.35, at.z + z * (2.2 + PROUD)), Vec3::Z * z, 1.1, Pane::GothicLit);
    }
    // Masts, yards with their sails tied up, and stays.
    for (x, h) in [(at.x - 3.4, 15.0), (at.x + 6.6, 13.0)] {
        let foot = vec3(x, deck - 0.1, at.z);
        b.buf(Mat::Wood, foot).tube(&[foot, foot + Vec3::Y * h], 0.24, 0.12, 10);
        b.hull(foot - vec3(0.2, 0.0, 0.2), foot + vec3(0.2, h, 0.2), Surface::Wood);
        for (y, w) in [(h * 0.5, 4.6), (h * 0.8, 3.4)] {
            let mid = foot + Vec3::Y * y + Vec3::X * 0.26;
            b.buf(Mat::Wood, foot).tube(&[mid - Vec3::Z * w, mid + Vec3::Z * w], 0.09, 0.09, 6);
            let g = b.buf(Mat::Cloth, foot);
            g.tint = vec3(0.98, 0.94, 0.86);
            let roll: Vec<Vec3> = (0..=14).map(|k| k as f32 / 7.0 - 1.0).map(|t| mid + vec3(0.12, -0.2 - 0.12 * (t * 9.0).cos().abs(), t * w * 0.94)).collect();
            g.tube(&roll, 0.24, 0.24, 7);
            g.tint = Vec3::ONE;
        }
        for (dx, s) in [(-2.6, 1.0), (3.9, 1.0), (-2.6, -1.0), (3.9, -1.0)] {
            let dz = s * (hull((x + dx - at.x) / len + 0.5, line).x + 0.05);
            let g = b.buf(Mat::Cloth, foot);
            g.tint = vec3(0.42, 0.34, 0.32);
            g.tube(&[foot + Vec3::Y * h * 0.94, foot + vec3(dx, 0.9, dz)], 0.025, 0.025, 4);
            g.tint = Vec3::ONE;
        }
        // Pennant in the wind.
        let g = b.buf(Mat::Cloth, foot);
        g.tint = STRIPES[1];
        g.surface(8, 1, |u, v| foot + vec3(u * 2.4, h - 0.1 - (1.0 - v) * 0.7 * (1.0 - u) - u * 0.35, (u * 7.0).sin() * 0.22 * u));
        g.tint = Vec3::ONE;
    }
    let bow = f.p(hull(1.0, 1.0));
    b.buf(Mat::Wood, bow).tube(&[bow - vec3(0.7, 0.3, 0.0), bow + vec3(4.4, 1.3, 0.0)], 0.2, 0.09, 8);
    wall_lamp(b, vec3(x1, deck + 2.1, at.z + 1.5), Vec3::X);
}
/// Where the gangway meets the rail of the ship.
pub const GANGWAY: f32 = 1.0;

/// Mountain of ice on the horizon: ridges that run down from the top, blue where they are steep.
pub fn ice_peak(b: &mut Builder, at: Vec3, r: f32, h: f32, seed: i32) {
    let height = |a: f32, t: f32| {
        let p = vec3(a.cos(), seed as f32, a.sin());
        let ridge = 1.0 - noise(p * 2.6).abs() * 1.6;
        h * (1.0 - t).powf(1.25) * (0.72 + 0.28 * ridge) + noise((p * t * 5.0).with_y(seed as f32 + 3.0)) * h * 0.09 * t * (1.0 - t) * 4.0
    };
    let mut g = Buf { uv_scale: 40.0, ..Default::default() };
    g.surface(44, 9, |u, v| {
        let (a, t) = (-u * TAU, 1.0 - v);
        at + vec3(a.cos() * r * t, height(a, t), a.sin() * r * t)
    });
    for v in &mut g.verts {
        let steep = crate::world::terrain::smooth(0.72, 0.4, v.normal[1]);
        v.color = super::shapes::rgba(vec3(1.0, 1.0, 1.0).lerp(vec3(0.56, 0.7, 0.92), steep), 0.0);
    }
    b.buf(Mat::Cloth, at).append(&g, Mat4::IDENTITY);
}

/// Roofs far away: a box and its tiles.
pub fn far_house(b: &mut Builder, c: Vec2, half: Vec2, h: f32, paint: usize) {
    let (lo, hi) = (c - half, c + half);
    b.buf(Mat::Plaster, vec3(c.x, 0.0, c.y)).tint = PAINT[paint % PAINT.len()];
    let g = b.buf(Mat::Plaster, vec3(c.x, 0.0, c.y));
    let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
    for (a, d, n) in [
        (p(lo.x, 0.0, lo.y), p(hi.x, 0.0, lo.y), -Vec3::Z),
        (p(lo.x, 0.0, hi.y), p(hi.x, 0.0, hi.y), Vec3::Z),
        (p(lo.x, 0.0, lo.y), p(lo.x, 0.0, hi.y), -Vec3::X),
        (p(hi.x, 0.0, lo.y), p(hi.x, 0.0, hi.y), Vec3::X),
    ] {
        let up = Vec3::Y * h;
        g.quad([a, d, d + up, a + up], n, [[0.0, 0.0], [2.0, 0.0], [2.0, h / 6.0], [0.0, h / 6.0]], [0.8, 0.8, 1.0, 1.0]);
    }
    g.tint = Vec3::ONE;
    let run = (half + 0.4).min_element();
    let (a, d) = if half.x > half.y { (vec2(lo.x + run, c.y), vec2(hi.x - run, c.y)) } else { (vec2(c.x, lo.y + run), vec2(c.x, hi.y - run)) };
    let top = |q: Vec2| vec3(q.x, h + run * 0.42, q.y);
    let (lo, hi) = (lo - 0.4, hi + 0.4);
    let q = [p(lo.x, h, lo.y), p(hi.x, h, lo.y), p(hi.x, h, hi.y), p(lo.x, h, hi.y)];
    let (a, d) = (top(a), top(d));
    let sides = if half.x > half.y { [[q[1], q[0], a, d], [q[3], q[2], d, a], [q[0], q[3], a, a], [q[2], q[1], d, d]] } else { [[q[1], q[0], a, a], [q[3], q[2], d, d], [q[0], q[3], d, a], [q[2], q[1], a, d]] };
    let g = b.buf(Mat::Tiles, vec3(c.x, 0.0, c.y));
    for s in sides {
        let along = (s[1] - s[0]).normalize();
        let n = along.cross((s[2] + s[3]) * 0.5 - s[0]).normalize();
        let n = if n.y < 0.0 { -n } else { n };
        g.quad(s, n, s.map(|p| [(p - s[0]).dot(along) / 3.0, (p.y - h) / -1.2]), [1.0; 4]);
    }
}
