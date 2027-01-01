//! Creased, curved leaves and epiphytes. The rib follows the blade
//! itself so that the plant also holds up at hand height and in shadow.
use super::*;
use std::f32::consts::PI;
use terrain::hash;

pub(in crate::world::level) fn tuft(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    let fern = b.buf(Mat::Grass, p);
    let first = fern.verts.len();
    let n = 6 + (hash(seed, 2, 17) * 5.) as i32;
    for i in 0..n {
        let h = |k| hash(seed, i, k);
        let az = seed as f32 * 0.79 + i as f32 * 2.39996;
        let dir = vec3(az.sin(), 0., az.cos());
        let side = dir.cross(Y);
        let l = r * (0.48 + h(2) * 0.62);
        let w = l * (0.117 + 0.113 * h(3));
        let s = (i as f32 + 0.44) / n as f32;
        let lean = (1. - 0.74 * s).sqrt();
        let high = 0.84 * s + 0.41;
        let lamp = vec3(0.27, 0.79, 0.48).lerp(vec3(0.84, 0.94, 0.22), 0.73 * s * h(5));
        let shape = |u: f32, v: f32| {
            let bell = (PI * v.powf(1.17)).sin().max(0.).powf(0.63);
            let d = 2. * u - 1.;
            let fold = 0.34 * d.abs() + 0.24 * d * (9. * v + az).sin();
            let x = w * (bell * d + 0.43 * (PI * v).sin());
            let y = l * (high * v + 0.22 * (PI * v).sin() - (0.35 + h(7) * 0.31) * v * v)
                + w * fold * bell;
            p + side * x + dir * (l * lean * v) + Y * y
        };
        let base = fern.verts.len();
        fern.tint = lamp * (0.61 + 0.42 * h(4));
        fern.surface(4, 8, shape);
        for (j, v) in fern.verts[base..].iter_mut().enumerate() {
            let age = (j / 5) as f32 * 0.125;
            let shade = (0.44 + 0.67 * age) * [0.91, 1., 1.33, 0.98, 0.81][j % 5];
            for c in &mut v.color[..3] {
                *c = (*c as f32 * shade).min(255.) as u8;
            }
        }
        if l > 0.92 {
            fern.tint = vec3(0.69, 0.96, 0.43);
            let rib: Vec<_> = (0..=8)
                .map(|k| shape(0.5, k as f32 / 8.) + Y * l * 0.006)
                .collect();
            fern.tube(&rib, l * 0.016, l * 0.002, 4);
        }
    }
    // Fixed mesh, no width expansion or soil mix from the lawn shader.
    finish(&mut fern.verts[first..], p, r);
    fern.tint = Vec3::ONE;
}

pub(in crate::world::level) fn orchid(b: &mut Builder, p: Vec3, size: f32, tint: Vec3, seed: i32) {
    let g = b.buf(Mat::Grass, p);
    let first = g.verts.len();
    let turn = hash(seed, 7, 31) * 2. * PI;
    let face = vec3(turn.sin(), 0., turn.cos());
    let q = p + size * (face * 0.21 + Y * 0.86);
    g.tint = vec3(0.29, 0.63, 0.28);
    g.tube(
        &[p - Y * 0.14, p - face * size * 0.19 + Y * 0.6 * size, q],
        0.061 * size,
        0.029 * size,
        6,
    );
    for k in 0..8 {
        let a = k as f32 * 2.39996 + turn;
        let dir = vec3(a.sin(), 0., a.cos());
        let reach = if k >= 5 { 0.75 } else { 1. };
        let side = dir.cross(Y);
        let bend = if k >= 5 { 0.71 } else { 0.36 };
        let shade = 0.81 + 0.29 * hash(k, seed, 41);
        g.tint = tint * shade;
        let base = g.verts.len();
        g.surface(4, 6, |u, v| {
            let s = 2. * u - 1.;
            let bell = (PI * v).sin().max(0.).sqrt();
            let h = (v * bend + 0.174 * bell + 0.092 * bell * s * s - 0.33 * v * v * v) * reach;
            q + size * (0.61 * dir * reach * v + side * s * 0.214 * bell + Y * h)
        });
        for (i, v) in g.verts[base..].iter_mut().enumerate() {
            let c = vec3(1., 0.65, 0.19)
                .lerp(tint * shade, terrain::smooth(0., 0.61, (i / 5) as f32 / 6.))
                * (if i % 5 == 2 { 0.9 } else { 1. });
            for (value, channel) in v.color[..3].iter_mut().zip(c.to_array()) {
                *value = (channel * 255.) as u8;
            }
        }
    }
    g.tint = Vec3::ONE;
    for i in 0..5 {
        let a = i as f32 * 1.256 + turn;
        let end =
            q + size * (vec3(a.cos(), 0., a.sin()) * 0.123 + Y * (0.34 + 0.1 * hash(i, seed, 3)));
        g.tint = vec3(1., 0.58, 0.12);
        g.tube(&[q, end], 0.021 * size, 0.011 * size, 4);
        g.tint = vec3(1., 0.91, 0.36);
        g.tube(
            &[end, end + Y * 0.047 * size],
            0.033 * size,
            0.021 * size,
            5,
        );
    }
    g.tint = Vec3::ONE;
    finish(&mut g.verts[first..], p, size);
}

fn finish(verts: &mut [Vertex], p: Vec3, r: f32) {
    for v in verts {
        v.uv = [0., 0.];
        v.color[3] = ((Vec3::from(v.pos) - p).length() / r * 72.).min(114.) as u8;
    }
}
