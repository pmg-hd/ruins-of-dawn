//! The four reeds carry a rank on the enamel and a matching number
//! of gold bands. Both engravings stay still during a swap.
use super::*;
use craftwork::{circle, gold, rod};
pub(super) fn centre(i: f32) -> Vec3 {
    O + vec3((i - 1.5) * 3.12, 4.57, 7.83)
}
pub(super) fn bronze(g: &mut Buf, at: Vec3, r: f32) {
    let scale = [
        (0.84, -1.23),
        (1.13, -1.23),
        (1.17, -1.06),
        (1.01, -0.91),
        (0.83, -0.46),
        (0.66, 0.57),
        (0.43, 0.96),
        (0.27, 1.06),
        (0.21, 1.22),
        (0., 1.22),
        (0., 0.91),
        (0.39, 0.71),
        (0.62, -0.42),
        (0.84, -1.23),
    ];
    g.lathe(
        Frame3::at(at),
        &scale.map(|(x, y)| (x * r, y * r)),
        24,
        true,
    );
}
pub(super) fn tongue(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tube(&[Y * 0.08, -Y * 2.18], 0.16, 0.136, 9);
    buf(&mut m, Mat::Trim).lathe(
        Frame3::at(-Y * 2.26),
        &[(0., -0.6), (0.46, -0.09), (0.38, 0.28), (0., 0.57)],
        10,
        true,
    );
    b.model(m)
}
pub(super) fn build(b: &mut Builder) -> [usize; 4] {
    let p = J + vec3(-5.64, 5.96, 0.);
    bronze(b.buf(Mat::Gold, p), p, 1.51);
    for i in [-1., 1.] {
        let q = p + Z * i * 2.82;
        craftwork::beam(b, q - Y * 6.23, q + Y * 2.68, 0.41, RED);
        let r = p + Y * (i * 1.38);
        circle(
            b.buf(Mat::Trim, r),
            r,
            Y,
            if i < 0. { 1.48 } else { 0.73 },
            0.096,
            23,
        );
    }
    craftwork::beam(
        b,
        p + Y * 2.196 - Z * 3.72,
        p + Y * 2.196 + Z * 3.72,
        0.45,
        TEAL,
    );
    craftwork::roof(b, p + Y * 2.94, 3.71, 4.17, 1.61, BLUE);
    craftwork::beam(b, p - Y * 2.18, p - Y * 4.91, 0.073, CEDAR);
    [0, 1, 2, 3].map(|i| {
        let q = centre(i as f32);
        rig::dot(b, q + Y * 2.74, i + 1);
        let top = q + Y * 2.22;
        gold(b, top - X * 0.89, top + X * 0.89, 0.094);
        rod(b, top, top - Y * 0.91, 0.076, Mat::Wood, CEDAR);
        if i < 3 {
            let fork = q + X * 1.56 - Y * 3.24;
            for k in [-1., 1.] {
                let r = fork + Y * 0.54 + X * k * 1.21;
                gold(b, fork, r, 0.096);
            }
        }
        let mut m = Model::new();
        let size = 0.78 + 0.062 * i as f32;
        bronze(buf(&mut m, Mat::Gold), Vec3::ZERO, size);
        let g = buf(&mut m, Mat::Cloth);
        g.tint = [RED, TEAL, BLUE, vec3(0.96, 0.67, 0.16)][i];
        g.tube(
            &[-Y * 0.87 * size, Y * 0.46 * size],
            1.02 * size,
            0.703 * size,
            24,
        );
        for j in 0..=i {
            let y = (j as f32 - 0.5 * i as f32) * 0.231 - 0.23;
            circle(
                buf(&mut m, Mat::Trim),
                Y * y * size,
                Y,
                (0.86 - 0.219 * y) * size,
                0.064,
                22,
            );
            let at = X * ((j as f32 - i as f32 * 0.5) * 0.31) - Y * 1.062 * size - Z * 1.13 * size;
            buf(&mut m, Mat::Ember).tube(&[at + Z * 0.23, at - Z * 0.08], 0.099, 0.096, 7);
        }
        buf(&mut m, Mat::Wood).tube(&[Y * 1.6, -Y * 1.71], 0.082, 0.12, 8);
        buf(&mut m, Mat::Trim).tube(&[-Y * 1.54, -Y * 1.91], 0.178, 0.29, 9);
        b.model(m)
    })
}
