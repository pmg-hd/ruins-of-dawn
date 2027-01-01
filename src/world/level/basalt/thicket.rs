//! Little pools of colour grow where spray settles on basalt.
use super::*;
use terrain::hash;

pub(super) fn agave(b: &mut Builder, p: Vec3, s: f32, seed: i32) {
    let mut blades = Buf::default();
    for j in 0..18 {
        let k = hash(seed, j, 41);
        let a = j as f32 * 2.39996 + seed as f32;
        let d = vec3(a.sin(), 0., a.cos());
        let side = Y.cross(d);
        let low = 1. - j as f32 / 20.;
        let h = 0.56 + (1. - low) * 1.23 + k * 0.31;
        let l = low * 1.353 + 0.153 + 0.34 * k;
        blades.tint = vec3(0.071, 0.33, 0.254).lerp(vec3(0.41, 0.837, 0.526), k);
        blades.surface(2, 5, |u, v| {
            let arch = 0.713 * (v * PI).sin();
            p + s
                * (Y * (h * v + low * arch - 0.119 - 0.078 * (u * PI).sin())
                    + d * (l * v * v + 0.081)
                    + side * ((u - 0.5) * 0.426 * ((1. - v) * 0.54 + arch)))
        });
    }
    if seed % 3 != 0 {
        let tip = p + Y * s * 1.98 + X * 0.22;
        blades.tint = vec3(0.575, 0.692, 0.145);
        blades.tube(
            &[p, tip - X * 0.092, tip + Y * 0.616 * s],
            0.042 * s,
            0.021 * s,
            5,
        );
        for j in 0..12 {
            let f = j as f32;
            let a = f * 2.41;
            let q = tip + Y * s * f * 0.05;
            let n = vec3(a.sin(), 0.247 + f * 0.067, a.cos());
            blades.tint = OXIDE.lerp(vec3(1., 0.793, 0.18), f / 12.);
            blades.tube(
                &[q, q + n * s * 0.161, q + Y * s * 0.103 + n * s * 0.185],
                0.094 * s,
                0.041 * s,
                5,
            );
        }
    }
    leaves(b, p, blades);
}
pub(super) fn bed(b: &mut Builder, p: Vec3, s: f32, n: i32) {
    for i in 0..5 {
        let a = i as f32 * 2.36;
        let q = p + vec3(a.sin(), -0.015, a.cos()) * (s * (i as f32 * 0.271));
        agave(b, q, (1.072 - 0.142 * i as f32) * s, n + i);
    }
    for i in 0..9 {
        let r = (0.209 + hash(n, i, 3) * 0.291) * s;
        let a = i as f32 * 0.684;
        let q = p + vec3(a.cos() * 1.12, 0., a.sin() * 1.03) * s;
        let mut g = Buf {
            tint: FLINT.lerp(SALT, hash(n, i, 6)),
            ..Default::default()
        };
        g.lathe(
            Frame3::yaw(q, a),
            &[
                (r, -0.127),
                (r * 0.791, r * 0.631),
                (r * 0.422, r * 0.774),
                (0., r * 0.873),
            ],
            6,
            false,
        );
        cast(b, Mat::Rock, q, &g);
    }
}
pub(super) fn teeth(b: &mut Builder, p: Vec3, count: i32, size: f32, seed: i32) {
    for i in 0..count {
        let a = hash(seed, i, 7) * 0.393 + (i as f32) * 2.364;
        let k = 0.548 + hash(seed, i, 21) * 0.821;
        let r = size * k;
        let l = size * (i as f32).sqrt() * 1.263;
        let q = p + vec3(a.sin() * l, -l * 0.687 + r * a.cos(), a.cos() * l);
        shore::stone(b, q, r, seed * 11 + i);
        if i % 3 == 1 {
            agave(b, q + X * r * 0.31, 0.736 * k, seed + i)
        }
    }
}

// Grass vertices use UV for distance thinning, not texture projection.
// These blades use real width at every distance. Only their tips sway.
pub(super) fn leaves(b: &mut Builder, p: Vec3, mut g: Buf) {
    for v in &mut g.verts {
        v.uv = [0., 0.];
        v.color[3] = (((v.pos[1] - p.y) * 42.).clamp(0., 115.)) as u8;
    }
    b.buf(Mat::Grass, p).append(&g, Mat4::IDENTITY);
}
