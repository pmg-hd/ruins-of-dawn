//! Each swing tray has two mouths. One feeds a return gutter. The other
//! has a fixed sloping runner to the centre of the next tray.
use super::*;
use stone::*;
pub(super) fn pivot(i: usize) -> Vec3 {
    G + vec3(0., 9.45 - i as f32 * 2.41, 9.27)
}
fn side(mask: u8, i: usize) -> f32 {
    if mask & (1 << i) != 0 { 1. } else { -1. }
}
fn slope(b: &mut Builder, a: Vec3, c: Vec3, r: f32, blue: bool) {
    rod(
        b,
        if blue { Mat::Marble } else { Mat::Gold },
        a,
        c,
        r,
        if blue { SEA } else { WHITE },
    );
}
pub(super) fn build(b: &mut Builder) {
    market::plaque(b, G + Z * 10.32, 6.94, 11.7, vec3(0.11, 0.18, 0.281));
    for i in 0..4 {
        let d = side(tide::CHANNEL, i);
        let start = pivot(i);
        let at = start + X * d * 2.55 - Y * 0.63 + Z * 0.16;
        let end = start - Y * 1.782 + Z * 0.16;
        slope(b, at, end, 0.129, false);
        slope(b, at + Y * 0.14, at + Y * 0.72, 0.109, false);
        let wrong = start - X * d * 2.66 - Y * 0.68 + Z * 0.25;
        slope(b, wrong, wrong - X * d * 2.68 - Y * 0.86, 0.136, true);
        for s in [1., -1.] {
            let p = start + X * (s * 3.05) + Z * 0.37;
            ring(b.buf(Mat::Trim, p), p, Z, 0.421, 0.081, 14);
        }
        for j in 0..=i {
            let p = start + X * (4.53 + 0.352 * (j as f32 - i as f32 * 0.5)) + Z * 0.11;
            ball(b.buf(Mat::Ember, p), p, 0.118);
        }
        ring(
            b.buf(Mat::Gold, start),
            start + Z * 0.12,
            Z,
            0.531,
            0.071,
            22,
        );
    }
    for s in [1., -1.] {
        let q = G + vec3(5.72 * s, 1.12, 9.64);
        slope(b, q, q + Y * 9.09, 0.171, true);
        let p = G + vec3(5.4 * s, 7., 8.);
        lamp(b, p, vec3(0.76, 1.28, 1.71), 8.6);
    }
    let cup = G + vec3(0., 0.36, 9.23);
    b.buf(Mat::Gold, cup).lathe(
        Frame3::at(cup),
        &[
            (0., 0.43),
            (0.34, 0.49),
            (1.26, 0.74),
            (1.22, 0.92),
            (0.84, 0.92),
            (0.43, 0.41),
            (0., 0.34),
        ],
        18,
        true,
    );
    ring(b.buf(Mat::Trim, cup), cup + Y * 0.85, Y, 1.27, 0.078, 20);
    rod(b, Mat::Gold, cup - Y * 0.46, cup + Y * 0.42, 0.31, WHITE);
}
pub(super) fn tray(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Marble);
    g.tint = OCHRE;
    g.bevel_box(Frame3::at(Vec3::ZERO), vec3(2.29, 0.139, 0.241), 0.061);
    let g = buf(&mut m, Mat::Gold);
    g.tube(&[-X * 2.3 - Z * 0.23, X * 2.3 - Z * 0.23], 0.067, 0.067, 8);
    g.tube(&[Z * 0.1, -Z * 0.37], 0.28, 0.24, 12);
    ball(buf(&mut m, Mat::Glow), -Z * 0.363, 0.106);
    b.model(m)
}
pub(super) fn pearl(s: &Tide, f: &Keys) -> Vec3 {
    let cradle = pivot(0) + Y * 1.42;
    let cup = G + vec3(0., 1.48, 9.2);
    if f.contains(&PearlWeight) {
        return cup;
    }
    let Some(t) = s.drop else {
        return cradle;
    };
    let span = tide::BALL / 4.;
    for i in 0..4 {
        let u = (t - i as f32 * span) / span;
        let p = pivot(i);
        let start = if i == 0 { cradle } else { p + Y * 0.98 };
        let side = side(s.mask, i);
        let mouth = p + X * (2.41 * side) - Y * 0.2;
        let next = if i == 3 { cup } else { pivot(i + 1) + Y * 0.98 };
        let wrong = (s.mask ^ tide::CHANNEL) & (1 << i) != 0;
        if u < 0.18 {
            return start.lerp(p + Y * 0.424, (u / 0.18).powi(2));
        }
        if u < 0.58 {
            return (p + Y * 0.424).lerp(mouth, ((u - 0.18) / 0.4).powf(1.5));
        }
        if wrong {
            let gutter = mouth + X * (side * 3.23) - Y * 0.97;
            if u < 0.92 {
                return mouth.lerp(gutter, (u - 0.58) / 0.34);
            }
            let bottom = gutter.with_y(G.y + 0.78);
            return gutter.lerp(
                bottom,
                ((u - 0.92) / (3.97 - i as f32 - 0.92)).min(1.).powi(2),
            );
        }
        if u < 1. {
            return mouth.lerp(next, ((u - 0.58) / 0.42).powf(1.31));
        }
    }
    cup
}
