//! An end shuttle only catches its one neighbour. The upper pattern
//! and the cloth beneath share a circle or a triangle at every station.
use super::*;
use craftwork::{circle, rod};
pub(super) fn position(i: usize) -> Vec3 {
    L + vec3((i as f32 - 2.5) * 3.12, 3.97, 8.42)
}
fn glyph(g: &mut Buf, p: Vec3, tri: bool) {
    if tri {
        let a = p + Y * 0.721;
        g.tube(
            &[a, p - X * 0.711 - Y * 0.42, p + X * 0.711 - Y * 0.42, a],
            0.127,
            0.128,
            6,
        );
    } else {
        circle(g, p, Z, 0.575, 0.129, 22);
    }
}
pub(super) fn build(b: &mut Builder) -> [usize; 2] {
    for i in 0..6 {
        let q = position(i);
        glyph(
            b.buf(Mat::Ember, q),
            q + Y * 2.86,
            choir::SILK_PATTERN >> i & 1 != 0,
        );
        rig::dot(b, q - Y * 2.91, i + 1);
        if i < 5 {
            let x = q + Y * 1.16;
            for j in [-1., 1.] {
                let q = x + X * 1.56;
                rod(
                    b,
                    q - X * 0.62 + Y * j * 0.21,
                    q + X * 0.62 - Y * j * 0.21,
                    0.066,
                    Mat::Trim,
                    Vec3::ONE,
                );
            }
        }
    }
    [0, 1].map(|parity| {
        let mut m = Model::new();
        for k in [-1., 1.] {
            let ink = if k < 0. { TEAL } else { RED };
            let cloth = buf(&mut m, Mat::Cloth);
            cloth.tint = ink;
            cloth.bevel_box(Frame3::at(Z * k * 0.071), vec3(1.09, 1.79, 0.067), 0.041);
            glyph(buf(&mut m, Mat::Trim), Z * 0.192 * k, k > 0.);
            for h in [-1., 1.] {
                let p = Z * k * 0.149 + Y * h * (1.16 + parity as f32 * 0.19);
                buf(&mut m, Mat::Gold).tube(&[p - X * 1.09, p + X * 1.09], 0.066, 0.067, 7);
            }
        }
        buf(&mut m, Mat::Wood).tube(&[-Y * 2., Y * 2.02], 0.09, 0.09, 9);
        b.model(m)
    })
}
