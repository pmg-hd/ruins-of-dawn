//! Both chimneys feed the same engine. A brass sun behind the choir
//! stays legible from the cloister before either feeder is primed.
use super::*;
use craftwork::{beam, circle, gold, rod};
pub(super) const HUB: Vec3 = vec3(6.4, 53.14, 138.13);
pub(super) const RADIUS: f32 = 14.07;
pub(super) fn build(b: &mut Builder) {
    heights::wheel(b, HUB, Z, RADIUS, Thaw, false);
    for s in [-1., 1.] {
        let centre = HUB + Z * s * 2.21;
        let post = centre - Y * 36.;
        beam(b, post, centre + Y * 1.26, 1.94, RED);
        let head = centre + Z * s * 0.76;
        gold(b, head - Z * 1.11, head + Z * 1.21, 2.47);
        for y in [2.5, 3.6, 6.2, 12.16, 20.63] {
            let foot = centre - Y * y;
            gold(b, foot, foot - Y * 0.38, 2.01);
        }
        let q = HUB + Z * s * 1.84;
        circle(b.buf(Mat::Gold, q), q, Z, 14.81, 0.282, 62);
        for i in 0..18 {
            let a = (i as f32 + 0.5) * TAU / 18.;
            let dir = X * a.sin() + Y * a.cos();
            let rim = q + dir * 14.81;
            let tip = rim + dir * (if i % 3 == 0 { 2.8 } else { 1.18 });
            b.buf(Mat::Trim, tip).tube(&[rim, tip], 0.49, 0.068, 7);
        }
    }
    for (source, sign, hue) in [(M, -1., RED), (N, 1., TEAL)] {
        let a = source - Z * 4.51;
        let joint = E + X * sign * 13.12 - Z * 4.51;
        let p = joint + Z * 16.41;
        let c = vec3(p.x, 27.83, HUB.z + 5.6);
        let elbow = vec3(6.41 + sign * 1.17, 27.83, c.z);
        let line = [
            a - Y * 1.71,
            joint - Y * 1.71,
            p - Y * 1.71,
            c,
            elbow,
            HUB + X * 1.17 * sign + Z * 5.6,
        ];
        let g = b.buf(Mat::Gold, p);
        g.tube(&line, 0.77, 0.74, 12);
        for pair in line.windows(2) {
            let d = pair[1] - pair[0];
            let u = d.normalize();
            for i in 0..=(d.length() / 3.16) as i32 {
                let at = pair[0] + u * 3.16 * i as f32;
                rod(b, at, at + u * 0.47, 0.91, Mat::Wood, hue);
                gold(b, at + u * 0.13, at + u * 0.21, 0.941);
            }
        }
    }
}
