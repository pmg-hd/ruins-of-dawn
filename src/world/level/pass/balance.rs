//! Subtracting from the other cylinder is what makes the two colours
//! inseparable. Tick marks, double collars and signed lengths repeat
//! the same information on the pair of bellows beside the lever.
use super::*;
use craftwork::{circle, gold, rod};
pub(super) const STEP: f32 = 0.706;
pub(super) fn port(i: usize) -> Vec3 {
    E + vec3(if i == 0 { -3.68 } else { 3.68 }, 3.49, 8.38)
}
pub(super) fn build(b: &mut Builder) -> [usize; 2] {
    [0, 1].map(|i| {
        let base = port(i);
        let target = base + Y * STEP * choir::MARKS[i] as f32;
        let dye = if i == 0 { RED } else { TEAL };
        let k = if i == 0 { -1. } else { 1. };
        for d in [-1., 1.] {
            let q = base + X * d * 1.11;
            rod(b, q - Y * 0.58, q + Y * 7.22, 0.135, Mat::Gold, Vec3::ONE);
            for j in 0..=9 {
                let tick = q + Y * STEP * j as f32;
                let arm = if j % 3 == 0 { 0.75 } else { 0.36 };
                gold(b, tick, tick + X * d * arm, 0.057);
            }
            let cut = target + Y * d * 0.272;
            gold(
                b,
                cut - X * 1.28 - Z * 1.06,
                cut + X * 1.28 - Z * 1.06,
                0.062,
            );
        }
        for h in [-0.56, 7.] {
            let cap = base + Y * h;
            gold(b, cap - Y * 0.121, cap + Y * 0.137, 1.278);
        }
        let g = b.buf(Mat::Cloth, base);
        g.tint = dye;
        g.tube(&[base - Y * 0.48, base + Y * 6.87], 0.49, 0.49, 12);
        g.tint = Vec3::ONE;
        // Two different engraved bellows. The number of rising brass Vs
        // indicates the stroke length. One dark tooth points back down.
        for j in 0..(3 - i) {
            let q = base + X * 3.08 * k + Y * (1.61 + j as f32 * 0.84);
            for d in [-1., 1.] {
                gold(b, q + X * 0.46 * d, q + Y * 0.38, 0.106);
            }
        }
        let tip = base - X * 2.29 * k + Y * 2.17;
        for s in [-1., 1.] {
            rod(
                b,
                tip + X * 0.4 * s,
                tip - Y * 0.56,
                0.116,
                Mat::Ember,
                Vec3::ONE,
            );
        }
        circle(
            b.buf(Mat::Trim, base),
            base - X * 2.29 * k + Y * 1.96,
            Z,
            0.74,
            0.061,
            18,
        );
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Gold);
        g.lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0.48, -0.23),
                (0.92, -0.24),
                (0.96, -0.11),
                (0.67, 0.),
                (0.96, 0.11),
                (0.92, 0.24),
                (0.48, 0.23),
            ],
            19,
            false,
        );
        let g = buf(&mut m, if i == 0 { Mat::Ember } else { Mat::Glow });
        g.tube(&[-Y * 0.084, Y * 0.084], 0.982, 0.98, 21);
        let g = buf(&mut m, Mat::Cloth);
        g.tint = dye;
        g.tube(&[-Z * 1.29, -Z * 0.78], 0.14, 0.16, 8);
        b.model(m)
    })
}
