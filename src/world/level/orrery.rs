//! A fixed observatory. The relative positions of the lenses and stars
//! depend on the apparatus and the viewer, independent of sky animation.
use super::{
    build::*,
    heights::{self, Device, crossing, device, lift, span},
    shapes::{Buf, Frame3},
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{UseKind, physics::Surface, terrain},
};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(252., 11., -45.);
const B: Vec3 = vec3(232., 38., 129.);
const C: Vec3 = vec3(464., 19., 127.);
const D: Vec3 = vec3(425., 51., -35.);
const E: Vec3 = vec3(65., 62., 259.);
const F: Vec3 = vec3(245., 85., 305.);
const G: Vec3 = vec3(479., 98., 295.);
const H: Vec3 = vec3(548., 119., 417.);
const J: Vec3 = vec3(120., 22., 31.);
const K: Vec3 = vec3(401., 24., 215.);
const L: Vec3 = vec3(597., 36., 47.);
const M: Vec3 = vec3(54., 44., 127.);
const N: Vec3 = vec3(118., 76., 367.);
const O: Vec3 = vec3(368., 92., 383.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Orrery,
        sky_top: vec3(0.07, 0.14, 0.40),
        sky_horizon: vec3(0.92, 0.79, 0.88),
        ambient: vec3(0.58, 0.62, 0.84),
        sun_dir: vec3(0.6, -0.47, -0.66),
        sun_color: vec3(1., 0.85, 0.62),
        fog_color: vec3(0.61, 0.66, 0.84),
        fog_density: 0.0028,
        ..super::sky::outdoors()
    }
}
fn upper() -> Vec3 {
    E - X * 37. + Y * 3.
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.orrery";
    for (i, (p, next)) in [
        (A, J),
        (J, B),
        (B, K),
        (K, C),
        (C, L),
        (L, D),
        (D, B),
        (M, E),
        (E, N),
        (N, F),
        (F, O),
        (O, G),
        (G, H),
        (H, G),
    ]
    .into_iter()
    .enumerate()
    {
        heights::terrace(b, p, next - p, 700 + i as u32, p == J, p.y < 65.);
    }
    for (a, c, key) in [
        (D, B, Some(MoonAligned)),
        (G, C, Some(BirdAligned)),
        (G, H, Some(BirdAligned)),
        (A, J, None),
        (J, B, Some(TransitStep)),
        (B, K, None),
        (K, C, Some(CloudScreen)),
        (C, L, Some(MirrorDrain)),
        (L, D, Some(CrescentRail)),
        (B, M, Some(MoonAligned)),
        (M, E, Some(IrisLeaf)),
        (E, N, Some(BeamReady)),
        (N, F, Some(StarAperture)),
        (F, O, Some(StarDisk)),
        (O, G, Some(TrackShoe)),
        (M, F, Some(StarDisk)),
    ] {
        gallery(b, a, c, key);
    }
    heights::inlet(b, C, -1., true);
    for (a, c, key, off) in [(D, B, MoonAligned, -9.), (J, B, TransitStep, 9.)] {
        heights::shuttle(b, a, c, key, off);
    }
    // The upper mirror and mountain trail are separate from the light path.
    for (p, dir) in [(E, -X), (H, X)] {
        let m = p + dir * 24.;
        span(b, p + dir * 15.88, m - dir * 5., 6., Mat::Marble, None);
        crossing(b, m, dir);
        if p == E {
            span(b, m + dir * 5., upper(), 5.6, Mat::Stone, None);
            // Give the landing a shoulder so its sides clear the inclined slab below.
            span(b, upper(), upper() + dir * 3.1, 6., Mat::Stone, None);
            heights::deck(
                b,
                upper() + dir * 3.1,
                upper() + dir * 5.,
                6.,
                Mat::Stone,
                None,
            );
        } else {
            span(b, m + dir * 5., m + dir * 17., 6.4, Mat::Rock, None);
            heights::exit(b, m + dir * 5., Astrolabe);
        }
    }
    for (p, d, prompt, needs, sets) in [
        (J, Z, "prompt.transit", None, TransitStep),
        (K, X, "prompt.netleaf", Some(TransitStep), CloudScreen),
        (
            C - X * 29.,
            -X,
            "prompt.poolplug",
            Some(CloudScreen),
            MirrorDrain,
        ),
        (L, -X, "prompt.lightwheel", Some(MirrorDrain), CrescentRail),
        (L, X, "prompt.lightwheel", Some(MirrorDrain), CrescentRail),
        (D, -X, "prompt.moonpush", Some(CrescentRail), MoonAligned),
        (D, X, "prompt.moonlock", Some(CrescentRail), MoonAligned),
        (M, -X, "prompt.irisleaf", Some(MoonAligned), IrisLeaf),
        (E, Z, "prompt.lowdisc", Some(IrisLeaf), LowerPrism),
        (
            upper() + X * 2.,
            -X,
            "prompt.highdisc",
            Some(LowerPrism),
            BeamReady,
        ),
        (N, Z, "prompt.pinholes", Some(BeamReady), StarAperture),
        (F, -X, "prompt.rayleft", Some(StarAperture), HorizonRay),
        (F, X, "prompt.rayright", Some(StarAperture), HorizonRay),
        (F, Z, "prompt.tiltup", Some(HorizonRay), StarDisk),
        (F, -Z, "prompt.tiltdown", Some(HorizonRay), StarDisk),
        (O, Z, "prompt.shoe", Some(StarDisk), TrackShoe),
        (H, Z, "prompt.collect", Some(BirdAligned), Astrolabe),
    ] {
        device(b, p + d * 5., d, prompt, needs, sets);
    }
    for i in 0..5 {
        let q = stop(i);
        b.usable(
            UseKind::Device(Device {
                prompt: "prompt.eyepiece",
                needs: Some(TrackShoe),
                sets: Some(BirdAligned),
            }),
            q,
            Z,
            false,
        );
        let base = q - Z * 0.9;
        b.buf(Mat::Wood, base)
            .tube(&[base, base + Y * 1.45], 0.12, 0.11, 8);
        b.buf(Mat::Trim, base).tube(
            &[base + Y * 1.45 + Z * 0.36, base + Y * 1.45 - Z * 0.82],
            0.17,
            0.29,
            12,
        );
        if i > 0 {
            b.buf(Mat::StoneDeep, q).tube(
                &[stop(i - 1) - Z * 0.91 + Y * 0.22, base + Y * 0.22],
                0.19,
                0.19,
                8,
            );
        }
    }
    // Hairline fracture in the third block, visible without emissive materials.
    let tile = stop(2);
    b.buf(Mat::StoneDeep, tile).tube(
        &[
            tile + vec3(-0.91, 0.021, 0.7),
            tile + vec3(0., 0.021, 0.3),
            tile + vec3(-0.27, 0.021, -0.3),
            tile + vec3(0.56, 0.021, -0.72),
        ],
        0.027,
        0.016,
        6,
    );
    for (p, axis) in [(D, -Z), (F, X)] {
        let origin = p + if p == D { X * 9. } else { Z * 8. };
        for i in 0..8 {
            let center = origin + axis * (3.8 + i as f32);
            let width = if p == D {
                vec3(1.52, 0., 0.5)
            } else {
                vec3(0.5, 0., 1.52)
            };
            b.solid(
                Mat::Marble,
                center - width - Y,
                center + width + Y * (i + 1) as f32 * 0.27,
            );
        }
        let top = origin + axis * 10.8;
        b.item(Pickup::Secret, top + Y * 2.75);
        if p == F {
            ring(b, top + Y * 2.15, axis, Y, 2.6, 0.21, Mat::Trim);
        }
    }
    b.item(Pickup::Medkit, M + Z * 6. + Y * 0.55);
    observatory(b);
}
fn gallery(b: &mut Builder, a: Vec3, c: Vec3, key: Option<Flag>) {
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let u = a + dir * 15.88;
    let v = c - dir * 15.88;
    let mid = (u + v) * 0.5;
    let swing = a == N || a == M && c == E;
    let gap = dir * if swing { 5. } else { 7. };
    if swing {
        crossing(b, mid, dir);
    } else {
        span(b, mid - gap, mid + gap, 7., Mat::Marble, key);
    }
    for (s, e) in [(u, mid - gap), (mid + gap, v)] {
        let count = (s.distance(e) / 14.).ceil() as i32;
        for i in 0..count {
            let p = s.lerp(e, i as f32 / count as f32);
            let q = s.lerp(e, (i + 1) as f32 / count as f32);
            let center = (p + q) * 0.5;
            let k = terrain::hash(center.x as i32, center.z as i32, 97);
            let lock = if swing && s == u && i == 1 { key } else { None };
            let w = if a == M || a == N { 7.4 } else { 8. + k * 2. };
            span(
                b,
                p,
                q,
                w,
                if center.y < 36. {
                    Mat::Rock
                } else {
                    Mat::Marble
                },
                lock,
            );
            let patina = vec3(0.44, 0.57, 0.67);
            let mut stone = Buf::default();
            stone.tint = patina;
            let h = center.y;
            let foot = center - Y * (2.1 + k);
            if h < 42. {
                stone.lathe(
                    Frame3::yaw(foot, k * PI),
                    &[(13., -h - 19.), (10., -6.), (8., -1.1), (6.3, 0.), (0., 0.)],
                    9,
                    false,
                );
                b.buf(Mat::Rock, foot).append(&stone, Mat4::IDENTITY);
            } else {
                stone.column(foot.with_y(-12.), foot.y + 12., 2.86);
                b.buf(Mat::Marble, foot).append(&stone, Mat4::IDENTITY);
                for sign in [-1., 1.] {
                    let pier = foot + side * sign * 2.35;
                    b.buf(Mat::Marble, pier).tube(
                        &[pier.with_y(-15.), pier + Y * 1.48],
                        0.88,
                        0.68,
                        9,
                    );
                }
            }
            if a == C && c == L || a == M && c == E || a == N || a == G && c == H {
                let head = center + Y * 5.;
                for sign in [-1., 1.] {
                    let base = center + side * sign * 3.45;
                    b.buf(Mat::Marble, base).column(base - Y * 2., 7., 0.52);
                }
                b.buf(Mat::Marble, head).arch(
                    Frame3::yaw(head, dir_yaw(dir)),
                    6.4,
                    0.9,
                    1.45,
                    0.,
                    PI,
                );
                if a == M || a == N {
                    b.buf(Mat::Tiles, head).bevel_box(
                        Frame3::yaw(head + Y * 4., dir_yaw(dir)),
                        vec3(4.3, 0.46, (q - p).with_y(0.).length() * 0.5 - 0.022),
                        0.08,
                    );
                }
            }
        }
    }
    if a == C && c == L || a == M && c == E {
        // The outer path shares the shutter or pool lock with the inner stair.
        let bend = side * if a == C { 16. } else { -16. };
        let p = u.lerp(v, 0.28) + bend + Y * 4.;
        let q = u.lerp(v, 0.72) + bend + Y * 4.;
        let start = a + dir * 11.3 + bend * 0.69;
        let end = c - dir * 11.3 + bend * 0.69;
        span(b, start, p, 4., Mat::Rock, None);
        span(b, p, q, 4., Mat::Rock, key);
        span(b, q, end, 4., Mat::Rock, None);
        for at in [p, q] {
            b.buf(Mat::Rock, at)
                .tube(&[at.with_y(-15.), at - Y * 0.5], 5., 2., 8);
        }
    }
}

// A stop is counted from the near end of the rail. Each image has a
// different depth, so parallax separates the wings away from stop three.
fn stop(n: usize) -> Vec3 {
    let u = n as f32 - 2.;
    G + vec3(u * 3.5, 0., -8. + 0.37 * u * u)
}
fn bird() -> [Vec3; 5] {
    [
        vec3(-4.2, 1.65, 0.),
        vec3(-2., 1.07, 0.),
        Vec3::ZERO,
        vec3(2., 1.07, 0.),
        vec3(4.2, 1.65, 0.),
    ]
}
fn viewpoint(at: Vec3) -> Vec3 {
    at + Y * 1.45 - Z * 2.1
}
const DEPTH: [f32; 5] = [1.33, 0.78, 1., 1.24, 0.68];
fn projection() -> [Vec3; 5] {
    let eye = viewpoint(stop(2));
    let shape = bird();
    std::array::from_fn(|i| eye + (shape[i] - Z * 15. + Y * 1.55) * DEPTH[i])
}
#[derive(Default, Clone, Debug)]
pub struct Optics {
    notch: usize,
    lower: u8,
    upper: u8,
    viewing: f32,
    at: Vec3,
}
type Keys = BTreeSet<Flag>;
impl Optics {
    pub(crate) fn restore(&mut self, keys: &Keys) {
        *self = Self {
            notch: usize::from(keys.contains(&MoonAligned)),
            lower: u8::from(keys.contains(&LowerPrism)),
            upper: 2 * u8::from(keys.contains(&BeamReady)),
            ..Self::default()
        };
    }
    pub(crate) fn tick(&mut self, dt: f32) {
        self.viewing = (self.viewing - dt).max(0.);
    }
    pub(crate) fn looking(&self) -> bool {
        self.viewing > 0.
    }
    pub(crate) fn view(&self, camera: &mut Camera) {
        if self.looking() {
            camera.eye = viewpoint(self.at);
            camera.target = camera.eye - Z * 15. + Y * 2.4;
            camera.fov_y = 0.59;
        }
    }
    pub(crate) fn release(&mut self, input: &Input) {
        if input.mv.length_squared() > 0.03
            || input.jump.pressed
            || input.look.length_squared() > 0.0001
        {
            self.viewing = 0.;
        }
    }
    pub(crate) fn operate(
        &mut self,
        d: Device,
        pos: Vec3,
        keys: &mut Keys,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !d.ready(keys) {
            return false;
        }
        match d.prompt {
            "prompt.moonpush" => {
                self.notch = (self.notch + 1) % 4;
                ev.push(Event::Sfx(Sfx::Lever, pos));
                return false;
            }
            "prompt.moonlock" if self.notch != 1 => {}
            "prompt.lowdisc" => {
                self.lower = (self.lower + 1) % 3;
                if self.lower == 1 {
                    return d.activate(keys, pos, ev);
                }
                return false;
            }
            "prompt.highdisc" => {
                self.upper = (self.upper + 1) % 3;
                if self.upper != 2 {
                    ev.push(Event::Sfx(Sfx::Lever, pos));
                }
                if self.upper == 2 {
                    return d.activate(keys, pos, ev);
                }
                return false;
            }
            "prompt.eyepiece" => {
                self.at = pos;
                self.viewing = 3.5;
                if pos.distance(stop(2)) < 0.1 {
                    return d.activate(keys, pos, ev);
                }
            }
            "prompt.rayleft" | "prompt.tiltup" => {}
            "prompt.lightwheel" if pos.x < L.x => {}
            _ => return d.activate(keys, pos, ev),
        }
        ev.push(Event::Sfx(Sfx::BlockPush, pos));
        false
    }
}
pub struct Instruments {
    stars: [usize; 5],
    lens: usize,
    mirror: usize,
    pub glass: [usize; 2],
    disk: usize,
    shadow: usize,
    ray: usize,
}
impl Instruments {
    pub(crate) fn mirrors(&self, state: &Optics) -> [(Vec3, Quat); 2] {
        [
            (E + Z * 10. + Y * 3., state.lower),
            (upper() + Z * 5. + Y * 3., state.upper),
        ]
        .map(|(p, n)| (p, Quat::from_rotation_y(n as f32 * PI / 3.)))
    }
    pub(crate) fn pose(&self, state: &Optics, keys: &Keys, mut put: impl FnMut(usize, Vec3, Quat)) {
        let lens = D + vec3((state.notch as f32 - 1.) * 3.2, 3.3, -9.);
        put(self.lens, lens, Quat::IDENTITY);
        if keys.contains(&MirrorDrain) {
            put(
                self.lens,
                D + vec3(0., 3.3, -9.6),
                Quat::from_rotation_z(PI),
            );
        }
        for (p, rot) in self.mirrors(state) {
            put(self.mirror, p, rot);
        }
        let center = F + Y * 6.;
        put(
            self.disk,
            center,
            Quat::from_rotation_x(if keys.contains(&StarDisk) { -0.58 } else { 0. }),
        );
        put(
            self.ray,
            center,
            Quat::from_rotation_z(if keys.contains(&HorizonRay) {
                0.
            } else {
                PI * 0.38
            }),
        );
        if keys.contains(&StarDisk) {
            for (i, p) in projection().into_iter().enumerate() {
                put(self.stars[i], p, Quat::IDENTITY);
                if state.looking() && state.at.distance(stop(2)) > 0.1 && i < 2 {
                    put(self.stars[i], p - Y * 0.63, Quat::IDENTITY);
                }
            }
        }
        if keys.contains(&BirdAligned) {
            for p in bird() {
                put(
                    self.shadow,
                    H + Y * 0.04 + X * p.x + Z * (p.y + 3.),
                    Quat::IDENTITY,
                );
            }
        }
    }
}

fn ring(b: &mut Builder, origin: Vec3, u: Vec3, v: Vec3, r: f32, width: f32, mat: Mat) {
    let pts: Vec<_> = (0..=56)
        .map(|i| {
            let t = TAU * i as f32 / 56.;
            origin + (u * t.cos() + v * t.sin()) * r
        })
        .collect();
    b.buf(mat, origin).tube(&pts, width, width, 8);
}

// Five independent pieces of the projected image. The stencil is drawn
// on a common plane, then cut and sent to five different focal depths.
// Looking through a different eyepiece breaks the silhouette at the joints.
fn stencil(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let scale = DEPTH[i];
    let sign = if i < 2 { -1. } else { 1. };
    let mut cut = |corners: [(f32, f32); 4], layer: f32| {
        let g = buf(&mut m, Mat::StoneDeep);
        g.tint = vec3(0.11, 0.19, 0.31);
        let pts = corners.map(|(x, y)| (vec3(sign * x, y, 0.) - bird()[i]) * scale + Z * layer);
        g.quad(pts, Z, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    };
    match i {
        2 => {
            cut([(-1.01, 0.94), (0., 0.41), (1.01, 0.94), (0., -0.43)], 0.);
            cut([(-0.3, 0.44), (0., 0.86), (0.39, 0.51), (0., -0.51)], 0.012);
            for s in [-1., 1.] {
                cut(
                    [(0., 0.12), (s * 0.21, -0.1), (s * 0.72, -1.17), (0., -0.67)],
                    0.024,
                );
            }
        }
        1 | 3 => {
            cut([(0.41, 0.19), (1.6, 1.48), (3.12, 1.76), (1.46, 0.45)], 0.);
            cut(
                [(0.88, 0.42), (2.94, 1.58), (2.36, 0.66), (1.52, 0.22)],
                0.014,
            );
            cut(
                [(1.15, 0.36), (1.75, 0.52), (2.15, 0.15), (1.58, 0.08)],
                0.028,
            );
        }
        _ => {
            cut([(2.64, 1.24), (3.06, 1.77), (5.54, 2.22), (4.14, 1.37)], 0.);
            cut(
                [(2.6, 1.24), (3.68, 1.51), (4.68, 1.06), (3.17, 0.92)],
                0.014,
            );
            cut(
                [(2.26, 0.68), (2.97, 1.4), (3.94, 0.67), (2.94, 0.65)],
                0.028,
            );
        }
    }
    let g = buf(&mut m, Mat::Marble);
    for (u, v) in [(X, Y), (Y, -X)] {
        let points = [u * 0.21, v * 0.059, -u * 0.21, -v * 0.059]
            .map(|p| p * scale + Z * if u == X { 0.047 } else { 0.058 });
        g.quad(points, Z, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    }
    b.model(m)
}

fn instruments(b: &mut Builder) {
    let mut lens = Model::new();
    buf(&mut lens, Mat::Trim).arch(Frame3::at(Vec3::ZERO), 4., 0.55, 0.29, 0., PI);
    let mut mirror = Model::new();
    buf(&mut mirror, Mat::Pane).bevel_box(Frame3::at(Vec3::ZERO), vec3(1.95, 2.38, 0.16), 0.08);
    for s in [-1., 1.] {
        buf(&mut mirror, Mat::Wood).tube(
            &[X * 2. * s - Y * 2.5, X * 2. * s + Y * 2.5],
            0.16,
            0.16,
            8,
        );
    }
    let mut disk = Model::new();
    let points: Vec<_> = (0..=48)
        .map(|i| {
            let a = i as f32 * TAU / 48.;
            (X * a.sin() + Z * a.cos()) * 4.8
        })
        .collect();
    buf(&mut disk, Mat::Trim).tube(&points, 0.34, 0.34, 10);
    for i in 0..5 {
        let a = TAU * i as f32 / 5.;
        let axis = Z * a.sin() + X * a.cos();
        buf(&mut disk, Mat::Wood).tube(&[Vec3::ZERO, axis * 4.75], 0.09, 0.18, 8);
        let points: Vec<_> = (0..=14)
            .map(|i| {
                let t = i as f32 * TAU / 14.;
                axis * 4. + (axis * t.cos() + Y * t.sin()) * 0.51
            })
            .collect();
        buf(&mut disk, Mat::Trim).tube(&points, 0.12, 0.12, 8);
    }
    let mut ray = Model::new();
    buf(&mut ray, Mat::Trim).tube(&[-X * 5., X * 6.6], 0.33, 0.13, 10);
    let stars = std::array::from_fn(|i| stencil(b, i));
    let mut shadow = Model::new();
    buf(&mut shadow, Mat::Pane).cylinder(Frame3::at(Vec3::ZERO), 0.37, 0.37, 0.04, 12);
    b.level.instruments = Some(Instruments {
        stars,
        lens: b.model(lens),
        mirror: b.model(mirror),
        glass: [E + Z * 10. + Y * 3., upper() + Z * 5. + Y * 3.]
            .map(|at| b.hull_at(Frame3::at(at), vec3(2.14, 2.44, 0.16), Surface::Stone)),
        disk: b.model(disk),
        shadow: b.model(shadow),
        ray: b.model(ray),
    });
}

fn dome(b: &mut Builder, p: Vec3, scale: f32, split: bool) {
    // Tile gores and bronze ribs share one centre, with an open meridian.
    let center = p + Y * scale * 0.48;
    let mut roof = Buf::default();
    roof.tint = vec3(0.17, 0.3, 0.69);
    for i in 0..24 {
        if split && matches!(i % 12, 2 | 3 | 4) {
            continue;
        }
        let a = i as f32 * TAU / 24.;
        let dir = vec3(a.cos(), 0., a.sin());
        let profile: Vec<_> = (0..=14)
            .map(|j| {
                let angle = j as f32 * PI / 29.;
                (angle.cos() * scale, angle.sin() * scale)
            })
            .collect();
        roof.lathe_arc(Frame3::at(center), &profile, 4, true, a, a + TAU / 24.);
        let arch: Vec<_> = profile
            .iter()
            .map(|&(r, h)| center + dir * r + Y * h)
            .collect();
        b.buf(Mat::Trim, center).tube(&arch, 0.19, 0.09, 8);
        if i % 3 == 0 {
            let foot = p + dir * scale;
            b.buf(Mat::Marble, foot)
                .column(foot - Y * 5., 5. + scale * 0.48, scale * 0.058);
        }
    }
    b.buf(Mat::Tiles, center).append(&roof, Mat4::IDENTITY);
    ring(b, center, X, Z, scale, 0.41, Mat::Trim);
}

fn observatory(b: &mut Builder) {
    instruments(b);
    dome(b, B, 22., true);
    dome(b, H, 13., true);
    let sun = B + Y * 16.;
    for i in 0..5 {
        let a = i as f32 * PI / 5.;
        ring(b, sun, X * a.cos() + Z * a.sin(), Y, 7., 0.12, Mat::Trim);
    }
    for (r, a) in [(8.5, 0.1_f32), (10., 0.85), (13., -0.59)] {
        ring(b, sun, X, Y * a.sin() + Z * a.cos(), r, 0.21, Mat::Trim);
        b.buf(Mat::Trim, sun).lathe(
            Frame3::at(sun + X * r),
            &[
                (0., -1.2),
                (0.96, -0.62),
                (1.1, 0.),
                (0.96, 0.62),
                (0., 1.2),
            ],
            16,
            true,
        );
    }
    for p in [F + Y * 6., G + Y * 8.] {
        ring(b, p, X, Y, 6.7, 0.34, Mat::Trim);
        ring(b, p, Y, Z, 6.7, 0.28, Mat::Trim);
        for s in [-1., 1.] {
            let start = p + X * 7. * s;
            b.buf(Mat::Marble, start).column(start - Y * 10., 10., 0.78);
        }
    }
    // The approach to the hanging screen and the slit tower.
    for i in -3..=3 {
        let post = K + vec3(i as f32 * 3., 0., 8.);
        b.buf(Mat::Wood, post)
            .tube(&[post - Y, post + Y * 8.], 0.24, 0.19, 8);
        if i < 3 {
            for j in 0..10 {
                let start = post + Y * (1. + 0.65 * j as f32);
                b.buf(Mat::Cloth, start).tube(
                    &[start, start + X * 1.5 - Y * 0.45, start + X * 3.],
                    0.07,
                    0.07,
                    6,
                );
            }
        }
    }
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let foot = M + vec3(a.sin(), 0., a.cos()) * 11.;
        b.buf(Mat::Marble, foot)
            .column(foot - Y * 4., 20. + i as f32 * 0.61, 1.28);
    }
    ring(b, M + Y * 15., X, Z, 11., 1.18, Mat::Tiles);
    lift(
        b,
        M - X * 9. + Y * 7.,
        vec3(0.42, 3., 2.3),
        Mat::Wood,
        Y * 6.,
        IrisLeaf,
    );
    // Square and round ceramic receivers sit clear of the hook lane.
    let square = E + vec3(-8., 8., 7.);
    for s in [-1., 1.] {
        b.show(
            Mat::Marble,
            square + X * 2. * s - vec3(0.18, 2., 0.1),
            square + X * 2. * s + vec3(0.18, 2., 0.1),
        );
        b.show(
            Mat::Marble,
            square + Y * 2. * s - vec3(2., 0.18, 0.1),
            square + Y * 2. * s + vec3(2., 0.18, 0.1),
        );
    }
    ring(b, upper() + Y * 7. + Z * 7., X, Y, 2.2, 0.33, Mat::Marble);
    for i in -1..=1 {
        ring(
            b,
            N + vec3(i as f32 * 2., 5., 8.),
            X,
            Y,
            0.71,
            0.21,
            Mat::Marble,
        );
    }
    for (p, flag) in [
        (L, CrescentRail),
        (J, TransitStep),
        (N, StarAperture),
        (O, TrackShoe),
    ] {
        let q = p + Z * 9. + Y * 3.;
        // A stationary axle carries the wheel after its shutter drops.
        let back = q - Z * 1.86;
        b.solid_at(
            Mat::Wood,
            Frame3::at(back - Y * 1.45),
            vec3(0.31, 1.71, 0.27),
        );
        b.buf(Mat::StoneDeep, back)
            .tube(&[back, q - Z * 0.32], 0.26, 0.22, 12);
        b.hull_at(
            Frame3::at(back + Z * 0.77),
            vec3(0.23, 0.23, 0.77),
            Surface::Stone,
        );
        for sign in [-1., 1.] {
            let foot = back - Y * 2.92 + X * sign * 1.78;
            b.buf(Mat::Wood, back).tube(&[foot, back], 0.19, 0.16, 8);
            let rot = Quat::from_rotation_arc(Y, (back - foot).normalize());
            b.hull_at(
                Frame3 {
                    at: foot.lerp(back, 0.5),
                    rot,
                },
                vec3(0.17, back.distance(foot) * 0.5, 0.17),
                Surface::Wood,
            );
        }
        heights::wheel(b, q, Z, 2.2, flag, false);
        lift(
            b,
            q - Z - Y * 1.8,
            vec3(3., 1.1, 0.37),
            Mat::Stone,
            -Y * 3.,
            flag,
        );
    }
    for i in 0..4 {
        let q = D + vec3((i as f32 - 1.) * 3.2, 0., -9.);
        b.show(
            Mat::Wood,
            q - vec3(0.46, 0., 0.53),
            q + vec3(0.46, 1., 0.53),
        );
    }
    b.show(Mat::Wood, D + vec3(-5., 1., -9.4), D + vec3(8., 1.33, -8.6));
    // The ridges below the dome give way to bare stone and cloud cover.
    for i in 0..78 {
        let a = TAU * terrain::hash(i, 4, 26);
        let r = terrain::hash(i, 0, 55);
        let q = vec3(
            310. + a.cos() * (394. + r * 60.),
            9. + 100. * terrain::hash(i, 3, 22),
            185. + a.sin() * (327. + r * 55.),
        );
        let mut ridge = Buf::default();
        ridge.tint = vec3(0.46, 0.57, 0.73);
        ridge.lathe(
            Frame3::yaw(q, a),
            &[
                (82., -q.y - 25.),
                (51., -39.),
                (23., -12.),
                (11., -2.),
                (0., 0.),
            ],
            8,
            true,
        );
        b.buf(Mat::Rock, q).append(&ridge, Mat4::IDENTITY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chamber_optics_survive_a_reload_without_the_viewer() {
        let mut optics = Optics::default();
        let mut keys = Keys::from([CrescentRail, IrisLeaf, TrackShoe]);
        let mut ev = vec![];
        let control = |prompt, sets| Device {
            prompt,
            needs: None,
            sets: Some(sets),
        };
        let lock = control("prompt.moonlock", MoonAligned);
        let push = control("prompt.moonpush", MoonAligned);
        for step in 0..5 {
            assert!(!optics.operate(push, D, &mut keys, &mut ev));
            assert_eq!(optics.notch, (step + 1) % 4);
            if optics.notch != 1 {
                assert!(!optics.operate(lock, D, &mut keys, &mut ev));
            }
        }
        assert!(optics.operate(lock, D, &mut keys, &mut ev));
        assert!(optics.operate(control("prompt.lowdisc", LowerPrism), E, &mut keys, &mut ev));
        let high = control("prompt.highdisc", BeamReady);
        assert!(!optics.operate(high, upper(), &mut keys, &mut ev));
        assert!(optics.operate(high, upper(), &mut keys, &mut ev));
        let eyepiece = control("prompt.eyepiece", BirdAligned);
        for stop_id in [0, 1, 3, 4] {
            assert!(!optics.operate(eyepiece, stop(stop_id), &mut keys, &mut ev));
        }
        optics.restore(&keys);
        assert!(!optics.looking());
        assert_eq!((optics.notch, optics.lower, optics.upper), (1, 1, 2));
        assert!(optics.operate(eyepiece, stop(2), &mut keys, &mut ev));
        assert!(optics.looking());
        optics.tick(4.);
        assert!(!optics.looking());
    }
    #[test]
    fn only_one_station_superimposes_the_five_points() {
        for i in 0..5 {
            let eye = viewpoint(stop(i));
            let error: f32 = projection()
                .into_iter()
                .zip(bird())
                .map(|(p, q)| {
                    let projected = (p - eye) * (15. / (eye.z - p.z));
                    (projected + Z * 15. - Y * 1.55 - q).length()
                })
                .sum();
            if i == 2 {
                assert!(error < 0.001);
            } else {
                assert!(error > 1.);
            }
        }
    }
}
