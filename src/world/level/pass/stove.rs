//! Four elbows connect a firebox to its matching chimney. Heat beads
//! follow the assembled path and stop at the first disconnected pair.
use super::*;
use craftwork::{circle, gold, rod};
pub(super) const SOCKET: [Vec3; 4] = [
    vec3(-66.07, 21.96, 8.86),
    vec3(-66.07, 26.10, 8.86),
    vec3(-61.93, 26.10, 8.86),
    vec3(-61.93, 21.96, 8.86),
];
pub(super) fn build(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Trim);
    g.tube(
        &[X * 2.02, X * 0.69, vec3(0.2, 0.2, 0.), Y * 0.69, Y * 2.02],
        0.364,
        0.364,
        12,
    );
    for d in [X, Y] {
        buf(&mut m, Mat::Gold).tube(&[d * 1.45, d * 1.83], 0.514, 0.49, 12);
        let m = buf(&mut m, Mat::Ember);
        m.tube(&[d * 1.87, d * 1.97], 0.415, 0.41, 12);
    }
    buf(&mut m, Mat::Wood).tube(&[Z * 0.76, -Z * 0.58], 0.41, 0.48, 12);
    for (i, q) in SOCKET.into_iter().enumerate() {
        circle(b.buf(Mat::Gold, q), q + Z * 0.66, Z, 1.89, 0.08, 28);
        rig::dot(b, q + X * if i < 2 { -2.8 } else { 2.8 } - Z * 0.42, i + 1);
    }
    for k in [-1., 1.] {
        let elbow = SOCKET[if k < 0. { 0 } else { 3 }];
        let tip = elbow + X * 4.19 * k;
        let to = if k < 0. {
            tip - Y * 1.86
        } else {
            tip + Y * 12.08
        };
        gold(b, tip, elbow + X * 2.08 * k, 0.45);
        gold(b, tip, to, 0.441);
        for i in 0..3 {
            let c = tip - X * k * (0.56 + i as f32 * 0.46);
            for h in [-1., 1.] {
                rod(
                    b,
                    c + Y * h * 0.22 - Z * 0.48,
                    c + X * 0.24 - Z * 0.48,
                    0.062,
                    Mat::Ember,
                    Vec3::ONE,
                );
            }
        }
        if k < 0. {
            b.level.fires.push(Fire {
                pos: to,
                size: 1.26,
                color: vec3(1., 0.43, 0.061),
                light: 2.93,
            });
        } else {
            for h in [1., 3., 6.17, 10.36] {
                let q = tip + Y * h;
                gold(b, q, q + Y * 0.27, 0.57);
            }
        }
    }
    b.model(m)
}
