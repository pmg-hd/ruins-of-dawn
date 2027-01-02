//! Sculpture and set dressing: guardian statues, banners, light channels and clutter.
use super::{
    build::{Builder, Conduit, Mat, Model, PROUD, Power, buf},
    shapes::{Buf, Frame3},
};
use crate::{
    types::*,
    world::{kit, physics::Surface},
};
use std::f32::consts::{PI, TAU};

/// Linear interpolation in a table of (position, value) pairs.
fn curve(table: &[(f32, f32)], t: f32) -> f32 {
    let k = table.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(table.len() - 2);
    let (a, b) = (table[k], table[k + 1]);
    a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// Flat blade with a ridge, growing from the origin along +Y of `f`, bent backwards by `bend`.
fn feather(g: &mut Buf, f: Frame3, len: f32, width: f32, bend: f32, closed: bool) {
    const ROWS: usize = 6;
    let outline = [(0.0, 0.5), (0.25, 0.92), (0.6, 1.0), (0.85, 0.72), (1.0, 0.08)];
    let ring = |k: usize| {
        let t = k as f32 / ROWS as f32;
        let (w, y, z) = (width * 0.5 * curve(&outline, t), len * t, -bend * t * t);
        let ridge = width * 0.16 * (1.0 - t * 0.7);
        [vec3(-w, y, z), vec3(0.0, y, z + ridge), vec3(w, y, z), vec3(0.0, y, z - ridge)].map(|p| f.p(p))
    };
    // On the dam the player can perch on the shoulders. Close both
    // ends of each feather where it meets the ridge or the next row.
    if closed {
        for (k, side) in [(0, -1.), (ROWS, 1.)] {
            g.quad(ring(k), f.rot * Vec3::Y * side, [[0.0; 2]; 4], [0.96; 4]);
        }
    }
    for k in 0..ROWS {
        let (a, b) = (ring(k), ring(k + 1));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let p = [a[i], a[j], b[j], b[i]];
            let out = (a[i] + a[j] - a[(i + 2) % 4] - a[(i + 3) % 4]).normalize_or(Vec3::Z);
            let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(out);
            g.quad(p, if n.dot(out) < 0.0 { -n } else { n }, [[0.0; 2]; 4], [0.9, 0.9, 1.0, 1.0]);
        }
    }
}

/// Elliptic tube around the Y axis with folds that fade towards the top.
fn robe(g: &mut Buf, f: Frame3, s: f32) {
    let radius = [(0.7, 0.8), (1.0, 0.68), (1.8, 0.52), (2.5, 0.4), (2.85, 0.35), (3.2, 0.42), (3.5, 0.47), (3.72, 0.36), (3.9, 0.17), (4.1, 0.14)];
    let folds = [(0.7, 0.2), (1.6, 0.13), (2.7, 0.05), (3.4, 0.02), (4.1, 0.0)];
    g.surface(66, 26, |u, v| {
        let (a, y) = (u * TAU, 0.7 + 3.4 * v);
        let wave = (a * 11.0 + (y * 1.7).sin() * 0.5).cos();
        let r = curve(&radius, y) * (1.0 + curve(&folds, y) * wave);
        let deep = curve(&[(0.7, 0.95), (2.8, 0.7), (4.1, 0.9)], y);
        f.p(vec3(a.sin() * r, y, a.cos() * r * deep) * s)
    });
}

/// Hooded head: a smooth face in the shade of a cowl.
fn hood(g: &mut Buf, f: Frame3, s: f32) {
    g.surface(18, 12, |u, v| {
        let (a, b) = (u * TAU, (v - 0.5) * PI);
        f.p((vec3(a.sin() * b.cos() * 0.19, b.sin() * 0.27, a.cos() * b.cos() * 0.21) + Vec3::Y * 4.28) * s)
    });
    for (inner, sign) in [(0.0, 1.0), (0.05, -1.0)] {
        g.surface(24, 14, |u, v| {
            // Open towards the front.
            let a = PI + (u - 0.5) * sign * TAU * 0.74;
            let dome = ((v - 0.45).max(0.0) / 0.55 * PI * 0.5).cos();
            let r = (0.34 - inner) * dome.max(0.001).powf(0.8) * (1.0 + 0.35 * (0.45 - v).max(0.0));
            f.p((vec3(a.sin() * r, 3.86 + v * 0.98, a.cos() * r * 1.06) - Vec3::Z * 0.02) * s)
        });
    }
}

fn wing(g: &mut Buf, f: Frame3, side: f32, s: f32, closed: bool) {
    // Arch of the wing, from the shoulder up and out.
    let arch = |t: f32| vec3(side * (0.22 + 1.15 * t), 3.35 + 1.75 * (t * PI * 0.62).sin(), -0.34 - 0.22 * t);
    let pts: Vec<Vec3> = (0..=10).map(|k| f.p(arch(k as f32 / 10.0) * s)).collect();
    g.tube(&pts, 0.12 * s, 0.06 * s, 8);
    for (count, from, long, width, lift) in [(9, 0.12, 1.95, 0.34, 0.0), (8, 0.08, 1.0, 0.3, 0.09)] {
        for k in 0..count {
            let t = from + (1.0 - from) * k as f32 / (count - 1) as f32;
            let turn = PI - side * (0.02 + 0.5 * t * t);
            let len = long * (0.72 + 0.5 * t - 0.35 * t.powi(4));
            let root = arch(t) + Vec3::Z * lift - Vec3::Z * 0.012 * k as f32;
            let rot = f.rot * Quat::from_rotation_z(turn);
            feather(g, Frame3 { at: f.p(root * s), rot }, len * s, width * s, -0.12 * s, closed);
        }
    }
}

impl Builder {
    /// Winged guardian leaning on a sword, about 5 m tall for `s` = 1. Faces +Z turned by `yaw`.
    pub fn guardian(&mut self, at: Vec3, yaw: f32, s: f32) {
        let stone = self.stone();
        let f = Frame3::yaw(at, yaw);
        self.show_at(stone, Frame3::yaw(f.p(Vec3::Y * 0.3 * s), yaw), vec3(1.0, 0.3, 1.0) * s, Vec3::ONE);
        self.show_at(stone, Frame3::yaw(f.p(Vec3::Y * 0.65 * s), yaw), vec3(0.88, 0.07, 0.88) * s, Vec3::ONE);
        let tint = if self.area.indoors() { vec3(0.66, 0.77, 0.88) } else { Vec3::ONE };
        // At the dam she can drop onto the wings from the aqueduct.
        // Keep the plinth solid and use the carving itself above that.
        let reachable = self.area == super::build::Area::Wadi;
        let mut carving = Buf::default();
        let g = if reachable { &mut carving } else { self.buf(Mat::Marble, at) };
        g.tint = tint;
        robe(g, f, s);
        hood(g, f, s);
        for side in [-1.0f32, 1.0] {
            wing(g, f, side, s, reachable);
            let arm = [vec3(side * 0.4, 3.55, 0.0), vec3(side * 0.56, 3.2, 0.1), vec3(side * 0.5, 2.92, 0.3), vec3(side * 0.07, 3.02, 0.56)];
            g.tube(&arm.map(|v| f.p(v * s)), 0.13 * s, 0.15 * s, 10);
        }
        g.tint = Vec3::ONE;
        self.guardian_regalia(f, s);
        if reachable {
            self.mesh_hull(&carving, Surface::Stone);
            self.buf(Mat::Marble, at).append(&carving, Mat4::IDENTITY);
            self.hull(at - vec3(0.95, 0.0, 0.95) * s, at + vec3(0.95, 0.67, 0.95) * s, Surface::Stone);
        } else {
            self.hull(at - vec3(0.95, 0.0, 0.95) * s, at + vec3(0.95, 4.6, 0.95) * s, Surface::Stone);
        }
    }

    /// Golden halo, belt and sword.
    fn guardian_regalia(&mut self, f: Frame3, s: f32) {
        let ring = |r: f32, y: f32, z: f32, flat: bool| -> Vec<Vec3> {
            (0..=32)
                .map(|k| (k as f32 / 32.0 * TAU).sin_cos())
                .map(|(a, c)| if flat { vec3(a * r, y, c * r * 0.72) } else { vec3(a * r, y + c * r, z) })
                .map(|v| f.p(v * s))
                .collect()
        };
        let g = self.buf(Mat::Gold, f.at);
        g.tube(&ring(0.62, 4.4, -0.2, false), 0.045 * s, 0.045 * s, 6);
        g.tube(&ring(0.375, 2.86, 0.0, true), 0.04 * s, 0.04 * s, 6);
        for k in 0..12 {
            let (a, c) = (k as f32 / 12.0 * TAU).sin_cos();
            let long = if k % 3 == 0 { 0.3 } else { 0.16 };
            let ray = [0.64, 0.64 + long].map(|r| f.p(vec3(a * r, 4.4 + c * r, -0.2) * s));
            g.tube(&ray, 0.035 * s, 0.008 * s, 5);
        }
        let hilt = Frame3 { at: f.p(vec3(0.0, 2.82, 0.62) * s), rot: f.rot * Quat::from_rotation_z(PI) };
        feather(g, hilt, 2.1 * s, 0.24 * s, 0.0, false);
        g.tube(&[-0.4, -0.2, 0.2, 0.4].map(|x: f32| f.p(vec3(x, 2.82 + x.abs() * 0.16, 0.62) * s)), 0.045 * s, 0.045 * s, 6);
        g.tube(&[2.82, 3.14].map(|y| f.p(vec3(0.0, y, 0.62) * s)), 0.04 * s, 0.04 * s, 6);
        self.buf(Mat::Glow, f.at).lathe(
            Frame3 { at: f.p(vec3(0.0, 3.14, 0.62) * s), rot: f.rot },
            &[(0.0, 0.0), (0.07 * s, 0.08 * s), (0.0, 0.2 * s)],
            6,
            false,
        );
    }

    /// Cloth hanging from a golden rod. `top` is the middle of the rod, `normal` points away from the wall.
    pub fn banner(&mut self, top: Vec3, normal: Vec3, w: f32, h: f32) {
        let side = Vec3::Y.cross(normal);
        let hang = top + normal * 0.16;
        let g = self.buf(Mat::Gold, top);
        g.tube(&[hang - side * (w * 0.5 + 0.12), hang + side * (w * 0.5 + 0.12)], 0.045, 0.045, 8);
        for s in [-1.0, 1.0] {
            let end = hang + side * s * (w * 0.5 + 0.12);
            g.lathe(Frame3::at(end - Vec3::Y * 0.09), &[(0.0, 0.0), (0.09, 0.09), (0.0, 0.18)], 8, true);
            g.tube(&[end - side * s * 0.2, end - side * s * 0.2 - normal * 0.16], 0.03, 0.03, 5);
        }
        const COLS: u32 = 6;
        const ROWS: u32 = 12;
        let g = self.buf(Mat::Banner, top);
        let base = g.verts.len() as u32;
        for r in 0..=ROWS {
            for c in 0..=COLS {
                let (u, v) = (c as f32 / COLS as f32, r as f32 / ROWS as f32);
                let wave = (u * 9.0 + v * 2.0).sin() * 0.05 * (0.4 + v);
                let p = hang + side * (u - 0.5) * w - Vec3::Y * v * h + normal * wave;
                let n = (normal - side * (u * 9.0 + v * 2.0).cos() * 0.4 * (0.4 + v)).normalize();
                g.vert(p, n, [u, v], Vec3::ONE, 0.7 * v * v);
            }
        }
        for r in 0..ROWS {
            for c in 0..COLS {
                let i = base + r * (COLS + 1) + c;
                g.idx.extend([i, i + COLS + 1, i + 1, i + 1, i + COLS + 1, i + COLS + 2]);
            }
        }
    }

    /// Channel in the floor that carries light along `path` while plate `plate` is held down.
    pub fn conduit(&mut self, path: &[Vec3], plate: usize) {
        let strip = |mat: Mat, half: f32, lift: f32| {
            let mut m = Model::new();
            for p in path.windows(2) {
                let (c, d) = ((p[0] + p[1]) * 0.5, p[1] - p[0]);
                buf(&mut m, mat).bevel_box(Frame3::yaw(c + Vec3::Y * (lift - 0.05), dir_yaw(d)), vec3(half, 0.05, d.length() * 0.5), 0.004);
            }
            m
        };
        let mut bed = strip(Mat::Gold, 0.17, PROUD);
        // Studs cover the bends, where the strips would overlap.
        for p in &path[1..path.len() - 1] {
            let stud = [(0.27, 0.0), (0.24, PROUD * 3.0), (0.0, PROUD * 3.0)];
            buf(&mut bed, Mat::Gold).lathe(Frame3::at(*p), &stud, 16, false);
        }
        for (mat, g) in &bed {
            self.buf(*mat, path[0]).append(g, Mat4::IDENTITY);
        }
        let models = [Mat::Rune, Mat::Glow].map(|mat| self.model(strip(mat, 0.09, PROUD * 2.0)));
        self.level.conduits.push(Conduit { models, at: path[0], path: path.to_vec(), power: Power::Plate(plate) });
    }

    /// Prop of the dungeon kit standing on the floor. Anything taller than a step is solid.
    pub fn prop(&mut self, name: &str, foot: Vec3, yaw: f32, scale: f32) {
        kit::place(self, name, Frame3::yaw(foot, yaw), scale);
        let Some((lo, hi)) = kit::bounds(name) else { return };
        if (hi.y - lo.y) * scale < 0.3 {
            return;
        }
        let half = (hi - lo) * 0.5 * scale;
        let c = Frame3::yaw(foot, yaw).p((lo + hi) * 0.5 * scale).with_y(foot.y + half.y);
        self.hull_at(Frame3::yaw(c, yaw), vec3(half.x * 0.8, half.y, half.z * 0.8), Surface::Stone);
    }

    /// Lit candles with their glow.
    pub fn candles(&mut self, foot: Vec3, yaw: f32) {
        kit::place(self, "candles", Frame3::yaw(foot, yaw), 1.0);
        self.level.lamps.push(PointLight { pos: foot + Vec3::Y * 0.7, color: vec3(1.0, 0.72, 0.42) * 0.7, radius: 4.0 });
    }
}
