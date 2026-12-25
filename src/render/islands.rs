//! Floating islands far away, drawn behind the level as scenery.
use super::{noise::gradient, store::Store};
use crate::{gpu::Gpu, types::*};
use std::f32::consts::TAU;

pub struct Islands(Vec<MeshId>);

const SEGMENTS: usize = 40;
/// (height, radius) of the profile below the rim, for an island of radius 1.
const PROFILE: [(f32, f32); 7] = [(0.0, 1.0), (-0.10, 1.02), (-0.24, 0.86), (-0.46, 0.66), (-0.74, 0.42), (-1.05, 0.20), (-1.38, 0.03)];
/// Azimuth, elevation (radians), distance, radius (metres), which mesh, turn.
const PLACES: [(f32, f32, f32, f32, usize, f32); 9] = [
    (0.35, 0.12, 330.0, 42.0, 0, 0.3),
    (0.62, 0.20, 450.0, 26.0, 1, 2.0),
    (1.55, 0.10, 400.0, 60.0, 2, 4.0),
    (2.35, 0.17, 460.0, 30.0, 0, 1.0),
    (3.05, 0.09, 350.0, 38.0, 1, 5.0),
    (3.70, 0.22, 470.0, 34.0, 2, 0.0),
    (4.55, 0.13, 390.0, 52.0, 0, 3.0),
    (5.30, 0.08, 460.0, 58.0, 1, 1.5),
    (5.85, 0.24, 420.0, 20.0, 2, 2.6),
];

impl Islands {
    pub fn new(gpu: &Gpu, store: &mut Store, layouts: &super::pipelines::Layouts) -> Self {
        let mat = store.add_material(gpu, layouts, &Material { shade: vec3(0.60, 0.68, 0.90), double_sided: true, ..Default::default() });
        Self((0..3).map(|seed| store.add_mesh(gpu, &island(seed, mat))).collect())
    }

    /// They follow the camera most of the way, which makes them look much farther than they are.
    pub fn draws(&self, camera: &Camera) -> Vec<Draw> {
        // Stay inside the far plane whatever its value.
        let k = camera.far / 600.0;
        let place = |&(az, el, dist, radius, mesh, turn): &(f32, f32, f32, f32, usize, f32)| {
            let dir = Quat::from_rotation_y(az) * vec3(0.0, el.sin(), el.cos());
            let at = camera.eye * vec3(0.9, 0.8, 0.9) + dir * dist * k;
            Draw::new(self.0[mesh], Mat4::from_scale_rotation_translation(Vec3::splat(radius * k), Quat::from_rotation_y(turn), at))
        };
        PLACES.iter().map(place).collect()
    }
}

fn island(seed: i32, mat: MatId) -> MeshData {
    let mut m = MeshData::default();
    let offset = seed as f32 * 17.0;
    let bump = |a: f32, y: f32, scale: f32| gradient(vec2(a / TAU * 6.0 * scale + offset, y * 3.0 * scale + offset), 1 << 12);
    let rim = |a: f32| 1.0 + 0.35 * (a + offset).sin().powi(2) * ((a * 2.0 + offset).cos()) * 0.5 + 0.12 * (a * 3.0 + offset).sin();
    let ground = |r: f32, a: f32| {
        let hill = gradient(vec2(r * a.cos() * 1.6 + offset, r * a.sin() * 1.6), 1 << 12);
        (1.0 - r * r) * (0.10 + 0.32 * hill.max(0.0))
    };
    let grass = |light: f32| [(118.0 * light) as u8, (178.0 * light) as u8, (92.0 * light) as u8, 0];
    let rock = |y: f32, n: f32| {
        let c = vec3(0.72, 0.64, 0.58).lerp(vec3(0.46, 0.47, 0.62), (-y).clamp(0.0, 1.0)) * (0.95 + 0.4 * n);
        (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).extend(0.0).to_array().map(|v| v as u8)
    };
    let angle = |j: usize| (j % SEGMENTS) as f32 / SEGMENTS as f32 * TAU;
    // Top: concentric rings of grass, then the rocky underside.
    let mut rings: Vec<Vec<(Vec3, [u8; 4])>> = vec![];
    for r in [0.0, 0.35, 0.7, 0.92, 1.0] {
        rings.push((0..SEGMENTS).map(|j| angle(j)).map(|a| (vec3(a.cos() * r * rim(a), ground(r, a), a.sin() * r * rim(a)), grass(0.92 + 0.12 * r))).collect());
    }
    strips(&mut m, &rings);
    let under: Vec<Vec<(Vec3, [u8; 4])>> = PROFILE
        .iter()
        .map(|&(y, r)| {
            let point = |a: f32| {
                let n = bump(a, y, 1.0) + 0.5 * bump(a, y, 2.7);
                let r = r * rim(a) * (1.0 + 0.45 * n * (-y * 4.0).clamp(0.0, 1.0));
                (vec3(a.cos() * r, y * (1.0 + 0.5 * bump(a, 9.0, 1.5)), a.sin() * r), if y > -0.05 { grass(0.85) } else { rock(y, n) })
            };
            (0..SEGMENTS).map(angle).map(point).collect()
        })
        .collect();
    strips(&mut m, &under);
    for k in 0..16 {
        let h = super::noise::hash2(glam::IVec2::new(k, seed + 40));
        let (a, r) = (h.x * TAU, h.y.sqrt() * 0.85);
        let at = vec3(a.cos() * r * rim(a), ground(r, a), a.sin() * r * rim(a));
        blob(&mut m, at + Vec3::Y * 0.07, 0.06 + 0.06 * h.y, if k % 5 == 0 { [214, 150, 170, 0] } else { [84, 140, 86, 0] });
    }
    if seed != 1 {
        tower(&mut m, vec3(0.1, ground(0.1, 0.0) - 0.02, 0.05), 0.09, 0.62);
        tower(&mut m, vec3(-0.18, ground(0.2, 3.0) - 0.02, 0.16), 0.06, 0.34);
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    m
}

/// Joins consecutive rings and gives them smooth normals.
fn strips(m: &mut MeshData, rings: &[Vec<(Vec3, [u8; 4])>]) {
    let base = m.verts.len() as u32;
    let n = SEGMENTS as u32;
    let points: Vec<Vec3> = rings.iter().flatten().map(|p| p.0).collect();
    let mut normals = vec![Vec3::ZERO; points.len()];
    for i in 0..rings.len() as u32 - 1 {
        for j in 0..n {
            let (a, b, c, d) = (i * n + j, i * n + (j + 1) % n, (i + 1) * n + j, (i + 1) * n + (j + 1) % n);
            for t in [[a, b, c], [b, d, c]] {
                let [p, q, r] = t.map(|k| points[k as usize]);
                let normal = (q - p).cross(r - p);
                t.iter().for_each(|&k| normals[k as usize] += normal);
                m.indices.extend(t.map(|k| base + k));
            }
        }
    }
    for (((pos, color), normal), _) in rings.iter().flatten().zip(normals).zip(0..) {
        m.verts.push(Vertex { pos: pos.to_array(), normal: normal.normalize_or(Vec3::Y).to_array(), uv: [0.0; 2], color: *color });
    }
}

/// Rounded treetop.
fn blob(m: &mut MeshData, at: Vec3, r: f32, color: [u8; 4]) {
    let ring = |(y, k): (f32, f32)| (0..SEGMENTS).map(|j| j as f32 / SEGMENTS as f32 * TAU).map(|a| (at + vec3(a.cos() * k, y, a.sin() * k) * r, color)).collect();
    strips(m, &[(1.0, 0.0), (0.8, 0.6), (0.3, 0.98), (-0.3, 0.9), (-0.8, 0.4)].map(ring));
}

fn tower(m: &mut MeshData, at: Vec3, r: f32, h: f32) {
    let ring = |(y, k): (f32, f32)| (0..SEGMENTS).map(|j| j as f32 / SEGMENTS as f32 * TAU).map(|a| (at + vec3(a.cos() * k * r, y * h, a.sin() * k * r), [232, 220, 200, 0])).collect();
    strips(m, &[(1.0, 0.0), (1.0, 1.15), (0.92, 1.2), (0.9, 0.8), (0.1, 0.9), (0.05, 1.3), (0.0, 1.3)].map(ring));
}
