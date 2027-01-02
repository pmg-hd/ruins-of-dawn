//! Pillars that stand in the arena of the jaguar until it runs into them. The level only says where they are.
use super::{
    forge::{Forge, Paint, Solid, at, hash, turn},
    jaguar::{CHUNK_HIGH, CHUNKS, PILLAR, PILLAR_HIGH, Pillar},
    models::jaguar::{GILT, JET, Palette},
    sculpt::{Clay, Statue, oval},
};
use crate::{gpu::Gpu, render::Renderer, types::*, world::physics::{ColId, Physics, Surface}};
use std::f32::consts::TAU;

/// Its foot, in two steps that she walks over. It stays when the shaft has fallen.
pub fn foot(at: Vec3, ph: &mut Physics) -> ColId {
    const N: u32 = 16;
    let rows = [(1.12, -0.1), (1.12, 0.20), (0.92, 0.20), (0.86, 0.40)];
    let verts: Vec<Vec3> = rows.iter().flat_map(|(r, y)| (0..N).map(move |k| at + yaw_dir(k as f32 / N as f32 * TAU) * *r + Vec3::Y * *y)).chain([at + Vec3::Y * 0.40]).collect();
    let idx: Vec<u32> = (0..N).flat_map(|k| {
        let j = (k + 1) % N;
        let side = (0..3).flat_map(move |r| [r * N + k, r * N + j, (r + 1) * N + j, r * N + k, (r + 1) * N + j, (r + 1) * N + k]);
        side.chain([3 * N + k, 3 * N + j, 4 * N])
    }).collect();
    ph.add_mesh(&verts, &idx, Surface::Stone)
}

/// Its shaft. Sixteen sides, so that nobody slides along a flat.
pub fn solid(at: Vec3, ph: &mut Physics) -> ColId {
    const N: u32 = 16;
    let ring = |y: f32| (0..N).map(move |k| at + yaw_dir(k as f32 / N as f32 * TAU) * PILLAR + Vec3::Y * y);
    let verts: Vec<Vec3> = ring(-0.5).chain(ring(PILLAR_HIGH)).chain([at + Vec3::Y * PILLAR_HIGH]).collect();
    let idx: Vec<u32> = (0..N).flat_map(|k| {
        let j = (k + 1) % N;
        [k, j, N + j, k, N + j, N + k, N + k, N + j, 2 * N]
    }).collect();
    ph.add_mesh(&verts, &idx, Surface::Stone)
}

#[derive(Default)]
pub struct Pillars {
    whole: Option<MeshId>,
    stump: MeshId,
    chunks: Vec<MeshId>,
}

const LIME: Vec3 = Vec3::new(0.86, 0.79, 0.66);
const SHADE: Vec3 = Vec3::new(0.66, 0.60, 0.52);
const TILE: Vec3 = Vec3::new(0.97, 0.97, 0.97);

/// A drum of the shaft between two heights, with what is carved on it. `hurt` leaves its ends ragged.
fn drum(s: &mut Statue, p: &Palette, n: u32, lo: f32, hi: f32, base: Vec3, hurt: bool) {
    let mid = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    const N: usize = 30;
    let seat = |k: usize| k as f32 / N as f32 * TAU;
    let mut f = Forge::default();
    let ring = |y: f32, r: f32| -> Vec<Vec3> {
        (0..N).map(|k| {
            let chip = if hurt && y.abs() > half * 0.9 { (hash(n * 97 + k as u32 * 3 + u32::from(y > 0.0)) - 0.5) * 0.30 } else { 0.0 };
            yaw_dir(seat(k)) * (r - chip.abs() * 0.3) + Vec3::Y * (mid + y + chip) - base
        }).collect()
    };
    let r = PILLAR - 0.02 * hash(n * 5);
    let lime = Paint::new(LIME.x, LIME.y, LIME.z).mossy(0.25);
    f.lit(Solid::tube(&[ring(-half, r), ring(half, r)], false), Mat4::IDENTITY, 0.035, lime);
    s.add(&f.build(p.stone, p.glow[0]));
    // Ornaments follow a smooth round body of the same size.
    let mut c = Clay::default();
    c.melt(0.02);
    let axis = vec3(0.0, mid, 0.0) - base;
    c.ball(axis, vec3(r + 0.001, 40.0, r + 0.001));
    let place = |a: f32, y: f32| axis + yaw_dir(a) * r + Vec3::Y * y;
    let ring_at = |y: f32| -> Vec<Vec3> { (0..32).map(|k| place(k as f32 / 32.0 * TAU, y)).collect() };
    match n % 3 {
        0 => {
            // Band of turquoise stones between two beads of gold.
            for y in [-0.17, 0.17] {
                s.ridge(&c, &ring_at(y), 0.050, 0.030, true, p.gold, GILT);
            }
            for k in 0..18 {
                let a = (k as f32 + 0.5) / 18.0 * TAU;
                s.stud(&c, place(a, 0.0), Vec3::Y, &[vec2(-0.110, -0.105), vec2(0.110, -0.105), vec2(0.116, 0.105), vec2(-0.104, 0.110)], 0.030, p.mosaic, TILE);
            }
        }
        1 => {
            // Glyphs: a round face in a frame with dots and bars, all around.
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU + 0.3 * n as f32;
                let h = |j: u32| hash(n * 41 + k * 7 + j);
                s.stud(&c, place(a, 0.0), Vec3::Y, &oval(0.245, 0.215, 18, 0.0, k), 0.034, p.stone, SHADE * 1.16);
                s.stud(&c, place(a, 0.015), Vec3::Y, &oval(0.170, 0.150, 16, 0.0, k + 3), 0.060, p.stone, LIME * 1.05);
                for side in [-1.0, 1.0] {
                    s.stud(&c, place(a + side * 0.085, 0.045), Vec3::Y, &oval(0.032, 0.024, 9, 0.0, k), 0.072, p.jet, JET);
                    if h(1) > 0.4 {
                        s.stud(&c, place(a + side * 0.10, -0.10), Vec3::Y, &oval(0.030, 0.030, 9, 0.0, k), 0.066, p.enamel, vec3(0.86, 0.22, 0.14));
                    }
                }
                s.stud(&c, place(a, -0.055), Vec3::Y, &oval(0.060, 0.018, 9, 0.0, k), 0.072, p.jet, JET);
            }
        }
        _ => {
            // Stepped wave.
            for k in 0..9 {
                let a = k as f32 / 9.0 * TAU;
                let stair: Vec<Vec3> = [(0.0, -0.17), (0.12, -0.17), (0.12, -0.06), (0.24, -0.06), (0.24, 0.06), (0.36, 0.06), (0.36, 0.17), (0.54, 0.17)].iter().flat_map(|(x, y)| {
                    [(a + x, *y)]
                }).map(|(a, y)| place(a, y)).collect();
                s.ridge(&c, &stair, 0.060, 0.026, false, p.stone, SHADE);
                s.stud(&c, place(a + 0.46, -0.06), Vec3::Y, &oval(0.052, 0.052, 12, 0.0, k), 0.034, p.enamel, vec3(0.08, 0.58, 0.60));
            }
        }
    }
}

fn plinth(s: &mut Statue, p: &Palette) {
    let mut f = Forge::default();
    let stone = Paint::new(SHADE.x, SHADE.y, SHADE.z).mossy(0.5);
    f.lit(Solid::loft(30, &[(-0.10, 1.12, 1.12), (0.20, 1.12, 1.12)]), Mat4::IDENTITY, 0.045, stone);
    f.lit(Solid::loft(30, &[(0.18, 0.96, 0.96), (0.40, 0.84, 0.84)]), Mat4::IDENTITY, 0.035, stone);
    s.add(&f.build(p.stone, p.glow[0]));
}
fn capital(s: &mut Statue, p: &Palette) {
    let mut f = Forge::default();
    let stone = Paint::new(LIME.x, LIME.y, LIME.z).mossy(0.6);
    f.lit(Solid::loft(30, &[(0.0, 0.74, 0.74), (0.26, 1.02, 1.02)]), at(0.0, PILLAR_HIGH - 0.52, 0.0), 0.035, stone);
    f.lit(Solid::loft(30, &[(0.0, 1.12, 1.12), (0.26, 1.12, 1.12)]), at(0.0, PILLAR_HIGH - 0.28, 0.0), 0.045, stone);
    s.add(&f.build(p.stone, p.glow[0]));
    let mut c = Clay::default();
    c.ball(Vec3::Y * (PILLAR_HIGH - 0.15), vec3(1.122, 40.0, 1.122));
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        s.stud(&c, yaw_dir(a) * 1.12 + Vec3::Y * (PILLAR_HIGH - 0.15), Vec3::Y, &oval(0.082, 0.066, 12, 0.0, k), 0.035, if k % 2 == 0 { p.gold } else { p.enamel }, if k % 2 == 0 { GILT } else { vec3(0.08, 0.58, 0.60) });
    }
}
/// Moss at the foot and a vine that climbs around the shaft.
fn green(s: &mut Statue, p: &Palette, high: f32) {
    let mut c = Clay::default();
    c.ball(Vec3::Y * 2.0, vec3(PILLAR, 60.0, PILLAR));
    let path: Vec<(Vec3, f32)> = (0..44).map(|k| {
        let u = k as f32 / 43.0;
        let a = 1.3 + u * 5.2 + 0.25 * (u * 17.0).sin();
        (yaw_dir(a) * (PILLAR + 0.055 + 0.02 * (u * 31.0).sin()) + Vec3::Y * (0.30 + u * high), 0.046 * (1.0 - 0.7 * u))
    }).collect();
    s.tube(&path, 7, p.plant, |_, up| vec3(0.46, 0.34, 0.22) * (1.0 + 0.2 * up));
    for (k, (q, _)) in path.iter().enumerate().skip(4).step_by(2) {
        for n in 0..2u32 {
            let h = |j: u32| hash(k as u32 * 13 + n * 5 + j);
            let out = q.with_y(0.0).normalize();
            let dir = (out * (0.5 + 0.5 * h(1)) + Vec3::Y * (h(2) - 0.75) + Vec3::Y.cross(out) * (h(3) - 0.5) * 2.0).normalize();
            let leaf = vec3(0.24, 0.55, 0.20).lerp(vec3(0.50, 0.76, 0.28), h(4));
            s.petal(super::rig::Joint::new(*q, super::rig::basis(out, dir)), 0.17 + 0.10 * h(5), 0.060, -0.6, 0.3, p.plant, |u, v| leaf * (0.82 + 0.25 * u - 0.12 * v.abs()));
        }
    }
}

/// The same column for phones: no more than its outline and its bands.
fn plain(p: &Palette) -> Statue {
    let mut s = Statue::default();
    plinth(&mut s, p);
    let (from, to) = (0.38, PILLAR_HIGH - 0.50);
    let high = (to - from) / 7.0;
    // One shaft; the joints between its drums are only drawn.
    let rows: Vec<(Vec3, f32)> = (0..7).flat_map(|n| [0.03, 0.06, 0.94, 0.97].map(|u| (Vec3::Y * (from + high * (n as f32 + u)), if (0.05..0.95).contains(&u) { PILLAR } else { PILLAR - 0.03 }))).collect();
    let last = rows.len() - 1;
    s.tube(&rows, 16, p.stone, |u, _| match (u * last as f32).round() as usize {
        k if matches!(k % 4, 0 | 3) => LIME * 0.55,
        k => LIME * if k / 4 % 3 == 1 { 0.92 } else { 1.0 },
    });
    for n in [0.0f32, 3.0, 6.0] {
        let y = from + high * (n + 0.5);
        let round = |y: f32, r: f32| -> Vec<(Vec3, f32)> { (0..=18).map(|k| (yaw_dir(k as f32 / 18.0 * TAU) * (PILLAR - 0.02) + Vec3::Y * y, r)).collect() };
        for side in [-0.17, 0.17] {
            s.tube(&round(y + side, 0.045), 5, p.gold, |_, _| GILT);
        }
        let band: Vec<(Vec3, f32)> = [(-0.11, PILLAR + 0.02), (0.11, PILLAR + 0.02)].iter().map(|(h, r)| (Vec3::Y * (y + h), *r)).collect();
        s.tube(&band, 18, p.enamel, |_, _| vec3(0.10, 0.52, 0.55));
    }
    capital(&mut s, p);
    green(&mut s, p, 3.9);
    s
}

impl Pillars {
    pub fn load(&mut self, gpu: &Gpu, r: &mut Renderer) {
        if self.whole.is_some() {
            return;
        }
        let p = Palette::new(gpu, r);
        let (from, to) = (0.38, PILLAR_HIGH - 0.50);
        let drums = 7;
        let high = (to - from) / drums as f32;
        let mut s = Statue::default();
        plinth(&mut s, &p);
        for n in 0..drums {
            drum(&mut s, &p, n, from + high * n as f32, from + high * (n + 1) as f32, Vec3::ZERO, false);
        }
        capital(&mut s, &p);
        green(&mut s, &p, 3.9);
        let whole = r.add_mesh(gpu, &s.build());
        let plain = r.add_mesh(gpu, &plain(&p).thrifty(&p.plain()).build());
        r.set_coarse(whole, plain, 0.0);
        self.whole = Some(whole);
        // What is left of it: the foot with a broken edge.
        let mut s = Statue::default();
        plinth(&mut s, &p);
        let mut f = Forge::default();
        f.lit(Solid::loft(30, &[(0.34, 0.74, 0.74), (0.46, 0.66, 0.66)]).rough(4, 0.06), Mat4::IDENTITY, 0.03, Paint::new(LIME.x, LIME.y, LIME.z));
        s.add(&f.build(p.stone, p.glow[0]));
        self.stump = r.add_mesh(gpu, &s.build());
        self.chunks = (0..3).map(|n| {
            let mut s = Statue::default();
            drum(&mut s, &p, n, -CHUNK_HIGH * 0.5, CHUNK_HIGH * 0.5, Vec3::ZERO, true);
            r.add_mesh(gpu, &s.build())
        }).collect();
        let mut s = Statue::default();
        let mut f = Forge::default();
        f.lit(Solid::loft(30, &[(-0.14, 1.12, 1.12), (0.14, 1.12, 1.12)]).rough(4, 0.05), turn(0.0, 0.0, 4.0), 0.05, Paint::new(LIME.x, LIME.y, LIME.z).mossy(0.6));
        s.add(&f.build(p.stone, p.glow[0]));
        self.chunks.push(r.add_mesh(gpu, &s.build()));
    }
    fn whole(&self, at: Vec3, f: &mut Frame) {
        if let Some(m) = self.whole {
            // Each one turned another way.
            let yaw = hash((at.x * 7.0) as i32 as u32 ^ (at.z * 13.0) as i32 as u32) * TAU;
            f.draws.push(Draw::new(m, Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at)));
        }
    }
    pub fn draw(&self, places: &[Vec3], fight: Option<&[Pillar]>, f: &mut Frame) {
        let Some(fight) = fight else { return places.iter().for_each(|at| self.whole(*at, f)) };
        for p in fight {
            if !p.broken {
                self.whole(p.at, f);
                continue;
            }
            if self.chunks.is_empty() {
                continue;
            }
            f.draws.push(Draw::new(self.stump, Mat4::from_translation(p.at)));
            // The pieces lie there for a while and crumble to dust: nothing is left that looks solid and is not.
            let dissolve = ((p.since - 3.0) / 2.5).clamp(0.0, 1.0);
            if dissolve >= 1.0 {
                continue;
            }
            for k in 0..p.rubble.len() {
                let m = if k + 1 == CHUNKS { self.chunks[3] } else { self.chunks[k % 3] };
                let size = if k + 1 == CHUNKS { 0.8 } else { 0.94 };
                f.draws.push(Draw { dissolve, ..Draw::new(m, p.rubble.joint(k).mat() * Mat4::from_scale(Vec3::splat(size))) });
            }
        }
    }
}
