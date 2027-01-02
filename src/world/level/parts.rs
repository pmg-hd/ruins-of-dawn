//! Architectural set pieces shared by several areas.
use super::{
    build::{Area, Builder, Fire, Mat, PROUD},
    shapes::Frame3,
};
use crate::{
    types::*,
    world::{physics::Surface, terrain},
};
use std::f32::consts::{PI, TAU};

pub const FLAME: Vec3 = vec3(1.0, 0.7, 0.4);
pub const AETHER: Vec3 = vec3(0.32, 0.95, 0.95);

impl Builder {
    /// Paved slab on a foundation of masonry that goes `deep` metres down into the ground.
    pub fn plinth(&mut self, lo: Vec3, hi: Vec3, deep: f32) {
        self.floor(vec3(lo.x, hi.y - 0.7, lo.z), hi);
        let mat = self.stone();
        self.show(mat, vec3(lo.x + 0.16, hi.y - deep, lo.z + 0.16), vec3(hi.x - 0.16, hi.y - 0.62, hi.z - 0.16));
        self.hull(vec3(lo.x, hi.y - deep, lo.z), vec3(hi.x, hi.y - 0.62, hi.z), Surface::Stone);
    }

    /// Steps from `lo` (front, bottom) rising along +Z up to `hi`. Collision is a smooth ramp.
    pub fn stairs(&mut self, x0: f32, x1: f32, from: Vec2, to: Vec2, steps: usize) {
        // `from` and `to` are (z, y) pairs.
        let mat = self.stone();
        let n = steps as f32;
        let b = self.buf(mat, vec3((x0 + x1) * 0.5, from.y, from.x));
        for k in 0..steps {
            let (z0, y1) = (from.x + (to.x - from.x) * k as f32 / n, from.y + (to.y - from.y) * (k + 1) as f32 / n);
            let (lo, hi) = (vec3(x0, from.y - 0.4, z0), vec3(x1, y1, to.x));
            b.bevel_box(Frame3::at((lo + hi) * 0.5), (hi - lo) * 0.5, 0.06);
        }
        self.level.flights.push(super::build::Flight { x: (x0, x1), from, to, steps, along_x: false });
        let dir = (to - from).normalize();
        let half_len = (to - from).length() * 0.5;
        let tread = (to.x - from.x) / n;
        let up = vec2(-dir.y, dir.x);
        // The ramp runs halfway between the noses and the corners of the steps.
        let c = (from + to) * 0.5 - up * 0.3 - vec2(tread * 0.5, 0.0);
        let rot = Quat::from_rotation_x(-dir.y.atan2(dir.x));
        self.hull_at(Frame3 { at: vec3((x0 + x1) * 0.5, c.y, c.x), rot }, vec3((x1 - x0) * 0.5, 0.3, half_len), Surface::Stone);
        self.hull(vec3(x0, from.y - 0.4, to.x - tread * 0.5), vec3(x1, to.y, to.x), Surface::Stone);
    }

    /// Bowl with fire on a pedestal, `h` metres tall.
    pub fn brazier(&mut self, at: Vec3, h: f32) {
        self.fire_bowl(at, h, FLAME);
    }
    pub fn fire_bowl(&mut self, at: Vec3, h: f32, color: Vec3) {
        let mat = self.stone();
        let f = Frame3::at(at);
        self.show(mat, at - vec3(0.42, 0.1, 0.42), at + vec3(0.42, 0.22, 0.42));
        self.buf(mat, at).lathe(f, &[(0.3, 0.2), (0.17, 0.42), (0.14, h * 0.6), (0.26, h * 0.78)], 14, true);
        let bowl = [(0.1, h * 0.72), (0.4, h * 0.8), (0.56, h * 0.96), (0.6, h), (0.5, h), (0.42, h * 0.93), (0.0, h * 0.9)];
        self.buf(Mat::Gold, at).lathe(f, &bowl, 18, true);
        self.buf(Mat::Ember, at).lathe(f, &[(0.46, h * 0.95), (0.25, h * 1.02), (0.0, h * 1.05)], 12, true);
        let light = if color == FLAME { 1.05 } else { 0.7 };
        self.level.fires.push(Fire { pos: at + Vec3::Y * (h + 0.1), size: 1.0, color, light });
        self.hull(at - vec3(0.45, 0.0, 0.45), at + vec3(0.45, h, 0.45), Surface::Stone);
    }

    /// Cluster of glowing aether crystals.
    pub fn crystals(&mut self, at: Vec3, size: f32, seed: u32) {
        let mut rng = terrain::Rng::new(seed);
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU + rng.range(-0.4, 0.4);
            let tilt = if k == 0 { 0.08 } else { rng.range(0.3, 0.65) };
            let axis = vec3(a.sin(), 0.0, -a.cos());
            let rot = Quat::from_axis_angle(axis, tilt);
            let h = size * if k == 0 { 1.0 } else { rng.range(0.45, 0.75) };
            let r = h * 0.16;
            self.buf(Mat::Glow, at).lathe(Frame3 { at, rot }, &[(r * 0.7, -0.1), (r, h * 0.62), (0.0, h)], 6, false);
        }
        self.hull(at - vec3(0.25, 0.1, 0.25) * size, at + vec3(0.25, 0.8, 0.25) * size, Surface::Stone);
        self.level.lamps.push(PointLight { pos: at + Vec3::Y * size * 0.8, color: AETHER * 1.6, radius: 4.0 + size * 3.0 });
    }

    /// Low parapet with posts, solid.
    pub fn parapet(&mut self, a: Vec3, b: Vec3) {
        self.parapet_until(a, b, true);
    }
    /// Without `last` it leaves out the post at `b`, for another parapet to put it there.
    pub fn parapet_until(&mut self, a: Vec3, b: Vec3, last: bool) {
        let mat = self.stone();
        let d = b - a;
        let (len, yaw) = (d.length(), dir_yaw(d));
        let mid = (a + b) * 0.5;
        self.show_at(mat, Frame3::yaw(mid + Vec3::Y * 0.1, yaw), vec3(0.2, 0.14, len * 0.5), Vec3::ONE);
        self.show_at(mat, Frame3::yaw(mid + Vec3::Y * 0.86, yaw), vec3(0.19, 0.1, len * 0.5), Vec3::ONE);
        let n = (len / 0.62).round().max(2.0) as usize;
        for k in 0..=n {
            let p = a + d * (k as f32 / n as f32);
            if k == n && !last {
                break;
            }
            if k == 0 || k == n || k % 6 == 0 {
                self.show_at(mat, Frame3::yaw(p + Vec3::Y * 0.53, yaw), vec3(0.24, 0.59, 0.24), Vec3::ONE);
                let cap = [(0.0, 1.38), (0.12, 1.3), (0.16, 1.2), (0.1, 1.12)];
                self.buf(Mat::Gold, p).lathe(Frame3::at(p), &reversed(&cap), 10, true);
            } else {
                let baluster = [(0.07, 0.24), (0.12, 0.42), (0.07, 0.62), (0.1, 0.76)];
                self.buf(mat, p).lathe(Frame3::at(p), &baluster, 8, true);
            }
        }
        self.hull_at(Frame3::yaw(mid + Vec3::Y * 0.55, yaw), vec3(0.22, 0.55, len * 0.5), Surface::Stone);
    }

    /// Column snapped at `h`, with a jagged top.
    pub fn broken_column(&mut self, base: Vec3, h: f32, r: f32, seed: i32) {
        let mat = self.stone();
        let b = self.buf(mat, base);
        b.ground_shade = 0.25;
        let f = Frame3::at(base);
        b.lathe(f, &[(r * 1.4, 0.0), (r * 1.4, 0.3), (r * 1.05, 0.5), (r, h * 0.9)], 16, false);
        b.ground_shade = 0.0;
        for k in 0..5 {
            let a = k as f32 * 1.26 + seed as f32;
            let p = base + vec3(a.sin() * r * 0.5, h * 0.9, a.cos() * r * 0.5);
            let tall = 0.2 + terrain::hash(seed, k, 1) * h * 0.22;
            let f = Frame3 { at: p, rot: Quat::from_rotation_y(a) * Quat::from_rotation_x(0.12) };
            self.show_at(mat, f, vec3(r * 0.42, tall, r * 0.42), Vec3::ONE);
        }
        if self.area == Area::Wadi {
            // A square capital catches her feet between the broken teeth.
            let at = base + Vec3::Y * (h - 0.126);
            self.show_at(mat, Frame3::at(at), vec3(r + 0.047, 0.126, r + 0.047), vec3(1., 0.93, 0.86));
        }
        self.hull(base - vec3(r, 0.2, r), base + vec3(r, h, r), Surface::Stone);
    }

    /// Fallen drums and blocks.
    pub fn ruins(&mut self, at: Vec3, spread: f32, n: usize, seed: u32) {
        let mut rng = terrain::Rng::new(seed);
        let mat = self.stone();
        for _ in 0..n {
            let p = at + vec3(rng.range(-spread, spread), 0.0, rng.range(-spread, spread));
            let half = vec3(rng.range(0.25, 0.7), rng.range(0.18, 0.38), rng.range(0.25, 0.6));
            let rot = Quat::from_euler(glam::EulerRot::YXZ, rng.range(0.0, TAU), rng.range(-0.18, 0.18), rng.range(-0.15, 0.15));
            self.solid_at(mat, Frame3 { at: p + Vec3::Y * half.y * 0.7, rot }, half);
        }
    }

    /// Dome with ribs on a drum, resting on `at`.
    pub fn dome(&mut self, at: Vec3, r: f32, drum: f32) {
        let mat = self.stone();
        let f = Frame3::at(at);
        let b = self.buf(mat, at);
        b.lathe(f, &[(r * 1.12, 0.0), (r * 1.12, 0.6), (r, 0.6), (r, drum), (r * 1.08, drum), (r * 1.08, drum + 0.5)], 32, false);
        let curve: Vec<(f32, f32)> = (0..=9)
            .map(|k| {
                let a = k as f32 / 9.0 * PI * 0.5;
                (r * a.cos(), drum + 0.5 + r * 0.92 * a.sin())
            })
            .collect();
        let gold = self.buf(Mat::Gold, at);
        gold.lathe(f, &curve, 32, true);
        let top = drum + 0.5 + r * 0.92;
        let spire = [(0.32 * r.sqrt(), top - 0.2), (0.12 * r.sqrt(), top + r * 0.12), (0.2 * r.sqrt(), top + r * 0.2), (0.0, top + r * 0.75)];
        gold.lathe(f, &spire, 12, true);
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let d = vec3(a.sin(), 0.0, a.cos());
            let pts: Vec<Vec3> = curve.iter().map(|(x, y)| at + d * (x + 0.04) + Vec3::Y * *y).collect();
            self.buf(mat, at).tube(&pts, r * 0.035, r * 0.02, 6);
        }
    }

    /// Ornamental golden band along a wall. `a`-`b` is its lower edge.
    pub fn gold_band(&mut self, a: Vec3, b: Vec3, normal: Vec3, h: f32) {
        let along = (b - a).normalize();
        let len = (b - a).length();
        let rot = Quat::from_mat3(&glam::Mat3::from_cols(along, Vec3::Y, along.cross(Vec3::Y)));
        let f = Frame3 { at: (a + b) * 0.5 + Vec3::Y * h * 0.5 + normal * 0.02, rot };
        self.buf(Mat::Gold, f.at).bevel_box(f, vec3(len * 0.5, h * 0.5, 0.05), 0.02);
        let u = (len / (h * 4.0)).max(0.25);
        let p = [a, b, b + Vec3::Y * h, a + Vec3::Y * h].map(|p| p + normal * (0.07 + PROUD));
        self.buf(Mat::Frieze, f.at).quad(p, normal, [[0.0, 1.0], [u, 1.0], [u, 0.0], [0.0, 0.0]], [1.0; 4]);
    }

    /// Volume of light falling from `top` to `floor`.
    pub fn light_shaft(&mut self, top: Vec3, floor: Vec3, w: f32) {
        self.level.shafts.push((top, floor, w));
        let axis = floor - top;
        let len = axis.length();
        for k in 0..3 {
            let a = k as f32 / 3.0 * PI;
            let x = axis.normalize().any_orthonormal_vector();
            let side = Quat::from_axis_angle(axis / len, a) * x;
            let n = side.cross(axis).normalize();
            let p = [top - side * w * 0.5, top + side * w * 0.5, floor + side * w * 0.85, floor - side * w * 0.85];
            let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            self.buf(Mat::Shaft, top).quad(p, n, uv, [1.0; 4]);
        }
    }

    /// Glowing mural framed in stone and gold. `center` lies on the wall.
    pub fn mural(&mut self, center: Vec3, normal: Vec3, half: Vec2, index: usize) {
        let side = Vec3::Y.cross(normal);
        let p = |x: f32, y: f32| center + normal * 0.06 + side * x * half.x + Vec3::Y * y * half.y;
        let (u0, u1) = (index as f32 / 4.0, (index + 1) as f32 / 4.0);
        let uv = [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]];
        self.buf(Mat::Mural, center).quad([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)], normal, uv, [1.0; 4]);
        let mat = self.stone();
        let w = 0.22;
        for s in [-1.0, 1.0] {
            let v = center + side * s * (half.x + w * 0.5);
            let e = (side.abs() * w * 0.5 + normal.abs() * 0.16 + Vec3::Y * (half.y + w)).abs();
            self.show(mat, v - e, v + e);
            let h = center + Vec3::Y * s * (half.y + w * 0.5);
            let e = (side.abs() * half.x + normal.abs() * 0.18 + Vec3::Y * w * 0.5).abs();
            self.show(Mat::Gold, h - e, h + e);
        }
        self.level.lamps.push(PointLight { pos: center + normal * 1.4, color: AETHER * 0.9, radius: 6.5 });
    }

    /// Wall with a round-topped doorway in it, solid except for the opening. The wall runs along X at depth `z`. It is drawn from a little
    /// below the floor to a little above the ceiling: the edges of both are bevelled, and light would come in along them.
    pub fn portal_wall(&mut self, x: (f32, f32), y: (f32, f32), z: (f32, f32), open: Vec2) {
        let mat = self.stone();
        let (cx, w) = ((x.0 + x.1) * 0.5, x.1 - x.0);
        let spring = open.y - open.x * 0.5;
        let (below, above) = (0.5, 0.15);
        let f = Frame3::at(vec3(cx, y.0 - below, (z.0 + z.1) * 0.5));
        let b = self.buf(mat, f.at);
        b.ground_shade = 0.22;
        b.arched_wall(f, w, y.1 - y.0 + below + above, z.1 - z.0, open.x, 0.0, spring + below);
        b.ground_shade = 0.0;
        for side in [-1.0f32, 1.0] {
            let face = if side < 0.0 { z.0 } else { z.1 };
            let ring = Frame3::at(vec3(cx, y.0 + spring, face + side * 0.06));
            // The frame hangs over the edge of the opening.
            let (w, half) = (open.x - PROUD * 2.0, 0.17 + PROUD * 0.5);
            self.buf(Mat::Gold, ring.at).arch(ring, w, half * 2.0, 0.2, 0.0, PI);
            for s in [-1.0, 1.0] {
                let c = vec3(cx + s * (w * 0.5 + half), y.0 + spring * 0.5, face + side * 0.06);
                self.show(Mat::Gold, c - vec3(half, spring * 0.5, 0.1), c + vec3(half, spring * 0.5, 0.1));
            }
        }
        let r = open.x * 0.5;
        self.hull(vec3(x.0, y.0, z.0), vec3(cx - r, y.1, z.1), Surface::Stone);
        self.hull(vec3(cx + r, y.0, z.0), vec3(x.1, y.1, z.1), Surface::Stone);
        self.hull(vec3(cx - r, y.0 + spring + r, z.0), vec3(cx + r, y.1, z.1), Surface::Stone);
        // The round of the arch, or the camera would slip into its shoulders.
        const PARTS: usize = 8;
        let part = PI / PARTS as f32;
        for k in 0..PARTS {
            let rot = Quat::from_rotation_z(part * (k as f32 + 0.5));
            let half = vec3(0.4, r * (part * 0.5).tan() + 0.1, (z.1 - z.0) * 0.5);
            let at = vec3(cx, y.0 + spring, (z.0 + z.1) * 0.5) + rot * Vec3::X * (r * (part * 0.5).cos() - PROUD + half.x);
            self.hull_at(Frame3 { at, rot }, half, Surface::Stone);
        }
    }

    /// Wall along Z at `x`, with tall round-topped windows. `out` is the outer face direction (-1 or 1 along X).
    pub fn window_wall(&mut self, x: f32, out: f32, y: (f32, f32), z: (f32, f32), windows: &[f32], win: (f32, f32, f32)) {
        let mat = self.stone();
        let thick = 1.0;
        let c = vec3(x + out * thick * 0.5, 0.0, 0.0);
        let mut edges = vec![z.0];
        edges.extend(windows.windows(2).map(|w| (w[0] + w[1]) * 0.5));
        edges.push(z.1);
        let (width, sill, spring) = win;
        for (k, wz) in windows.iter().enumerate() {
            // Panels are built centred on their window, then plain stone fills up to the shared edge.
            let half = (wz - edges[k]).min(edges[k + 1] - wz);
            let f = Frame3::yaw(vec3(c.x, y.0, *wz), PI * 0.5);
            let b = self.buf(mat, f.at);
            b.ground_shade = 0.3;
            // A little taller than asked: no light may leak under the ceiling.
            b.arched_wall(f, half * 2.0, y.1 - y.0 + 0.3, thick, width, sill, spring);
            b.ground_shade = 0.0;
            for (a, e) in [(edges[k], wz - half), (wz + half, edges[k + 1])] {
                if e - a > 0.02 {
                    self.show(mat, vec3(c.x - thick * 0.5, y.0, a), vec3(c.x + thick * 0.5, y.1, e));
                }
            }
            let ring = Frame3::yaw(vec3(x - out * 0.05, y.0 + spring, *wz), PI * 0.5);
            self.buf(Mat::Gold, ring.at).arch(ring, width - PROUD * 2.0, 0.22 + PROUD, 0.16, 0.0, PI);
        }
        self.hull(vec3(c.x - 0.5, y.0, z.0), vec3(c.x + 0.5, y.1, z.1), Surface::Stone);
    }

    /// Vegetation growing at a list of (x, z, scale) spots over an island.
    pub fn grove(&mut self, isle: &terrain::Island, spots: &[(f32, f32, f32)], hue: f32) {
        for (k, (x, z, s)) in spots.iter().enumerate() {
            let p = vec3(*x, isle.height(vec2(*x, *z)), *z);
            let seed = ((x * 31.0 + z * 17.0) as i32 as u32).wrapping_add(k as u32);
            let h = hue + terrain::hash(seed as i32, 0, 0) * 0.35;
            if isle.sand {
                terrain::palm(self, p, 4.6 * s.sqrt(), seed);
            } else {
                terrain::tree(self, p, 2.6 * s, 1.75 * s, h, seed);
            }
        }
    }

    pub fn in_area<R>(&mut self, area: Area, f: impl FnOnce(&mut Self) -> R) -> R {
        let old = std::mem::replace(&mut self.area, area);
        let r = f(self);
        self.area = old;
        r
    }
}

fn reversed(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    p.iter().rev().copied().collect()
}
