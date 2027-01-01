//! Nested copper dial on the exposed spur. A separate return strand
//! drives the carriage down the seaward side of the stair.
use super::*;

pub(super) fn dial(b: &mut Builder, h: Vec3) -> usize {
    let q = h - Y * 1.7;
    let mut g = Buf {
        tint: STORM,
        ..Default::default()
    };
    g.lathe(
        Frame3::yaw(q, PI / 16.),
        &[
            (7.737, -q.y - 16.174),
            (6.19, -19.61),
            (5.682, -3.731),
            (6.64, -2.763),
            (6.738, -0.77),
            (7.13, -0.642),
            (7.164, -0.212),
            (6.457, -0.038),
            (6.188, 0.177),
            (5.924, 0.264),
            (4.515, 0.332),
            (4.176, 0.627),
            (4.131, 1.186),
            (3.83, 1.277),
            (0., 1.287),
        ],
        24,
        false,
    );
    cast(b, Mat::StoneDeep, q, &g);
    for (r, y) in [
        (6.014, 0.263),
        (5.787, 0.294),
        (4.788, 0.329),
        (3.826, 1.294),
    ] {
        ring(b.buf(Mat::Gold, q), q + Y * y, Y, r, 0.068, 48);
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let d = vec3(a.sin(), 0., a.cos());
        let p = q + d * 5.398;
        let goal = i == signals::TIDE;
        let mat = if goal { Mat::Glow } else { Mat::Trim };
        for t in [-1., 1.] {
            let a = p + Y * 0.305 + Y.cross(d) * t * 0.37;
            rod(
                b,
                mat,
                a - d * 0.547,
                a + d * 0.507,
                0.081,
                if goal { IVORY } else { BRASS },
            );
        }
        if goal {
            let anchor = p + d * 1.196;
            tube(
                b,
                anchor - Y * 1.349,
                anchor + Y * 1.25,
                0.432,
                Mat::Marble,
                IVORY,
            );
            let top = anchor + Y * 1.246;
            tube(b, top - Y * 0.096, top + Y * 0.014, 0.736, Mat::Trim, INK);
            let arc: Vec<_> = (0..=16)
                .map(|j| {
                    let a = (j as f32 / 16. - 0.5) * 4.464;
                    top + (d * a.cos() + Y.cross(d) * a.sin()) * 0.522 + Y * 0.11
                })
                .collect();
            b.buf(Mat::Glow, top).tube(&arc, 0.119, 0.112, 8);
            lamp(b, top + Y * 0.811, vec3(0.16, 1.31, 3.46), 4.491);
        }
    }
    let mut m = Model::new();
    let hub = Vec3::ZERO;
    let base = Z * 5.347;
    ring(part(&mut m, Mat::Trim, LAKE), hub, Y, 5.331, 0.131, 48);
    for k in [-1., 1.] {
        let tip = base + Z * 0.561;
        let q = base - Z * 0.381 + X * k * 0.412;
        part(&mut m, Mat::Glow, IVORY).tube(&[q, tip], 0.126, 0.102, 7);
        part(&mut m, Mat::Gold, IVORY).tube(&[q, base - Z * 0.241], 0.081, 0.053, 7);
    }
    ball(part(&mut m, Mat::Glow, IVORY), base, 0.179);
    b.model(m)
}
