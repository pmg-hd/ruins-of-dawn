//! The antler guard answers the hunt master's horn. The bowmen wear
//! the hood and wing feathers of the castle falcon.
use super::*;
const WINE: Paint = Paint::new(0.637, 0.047, 0.101).clean();
const PINE: Paint = Paint::new(0.031, 0.339, 0.318).clean();
const TRIM: Paint = Paint::new(1., 0.652, 0.199).clean();
const MAIL: Paint = Paint::new(0.193, 0.239, 0.351);
const HOOD: Paint = Paint::new(0.09, 0.116, 0.202);
fn visor(f: &mut Forge, hawk: bool) {
    f.lit(
        Solid::loft(
            13,
            &[
                (-0.243, 0.124, 0.111),
                (-0.153, 0.18, 0.196),
                (0.096, 0.245, 0.229),
                (0.211, 0.192, 0.184),
                (0.323, 0.033, 0.05),
            ],
        ),
        Mat4::IDENTITY,
        0.014,
        if hawk { WINE } else { MAIL },
    );
    for k in [-1., 1.] {
        let eye = at(k * 0.111, 0.037, 0.184) * turn(0., k * 29., k * 13.);
        f.lit(Solid::gem(7, 0.136, 0.056, 0.042), eye, 0.006, HOOD);
        f.glow(
            Solid::gem(7, 0.087, 0.022, 0.028),
            eye * at(0., 0., 0.032),
            0.003,
        );
        let ear = at(k * 0.149, 0.132, 0.) * turn(-19., 0., -k * 37.);
        if hawk {
            for j in 0..4 {
                let t = j as f32;
                f.lit(
                    Solid::blade(&[
                        (0., 0., 0.042, 0.022),
                        (0.207, -0.076, 0.093, 0.033),
                        (0.39, -0.219, 0.007, 0.008),
                    ]),
                    ear * turn(-23. * t, 0., k * 4.),
                    0.006,
                    if j % 2 == 0 { TRIM } else { IVORY },
                );
            }
        } else {
            f.lit(
                Solid::blade(&[
                    (0., 0., 0.071, 0.069),
                    (0.293, 0.089, 0.059, 0.054),
                    (0.61, 0.176, 0.011, 0.01),
                ]),
                ear,
                0.006,
                IVORY,
            );
            for j in 0..3 {
                let n = j as f32;
                f.lit(
                    Solid::blade(&[
                        (0., 0., 0.047, 0.046),
                        (0.124, 0.034, 0.029, 0.03),
                        (0.319 - 0.064 * n, 0.078, 0.006, 0.006),
                    ]),
                    ear * at(0., 0.139 + 0.133 * n, 0.031 + 0.046 * n) * turn(0., 0., k * 53.),
                    0.004,
                    IVORY,
                );
            }
        }
        f.lit(
            Solid::blade(&[
                (0., 0., 0.047, 0.069),
                (0.139, 0.031, 0.106, 0.074),
                (0.241, 0.003, 0.061, 0.062),
            ]),
            at(k * 0.131, -0.244, 0.126) * turn(3., k * 17., 0.),
            0.006,
            if hawk { MAIL } else { PINE },
        );
    }
    f.lit(
        Solid::blade(&[
            (-0.177, 0.127, 0.022, 0.012),
            (-0.026, 0.078, 0.081, 0.051),
            (0.181, -0.021, 0.032, 0.046),
        ]),
        at(0., -0.008, 0.202),
        0.006,
        TRIM,
    );
}
pub(super) fn sentries(k: &mut Kiln, axe: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|hawk| {
        let (mut body, head, chest, shoulder) = if hawk {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON)
        } else {
            use bodies::sentinel::*;
            (axe.to_vec(), HEAD, TORSO, PAULDRON)
        };
        let cloth = if hawk { WINE } else { PINE };
        body[head] = k.piece(|f| visor(f, hawk));
        body[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    11,
                    &[
                        (-0.321, 0.161, 0.151),
                        (-0.173, 0.24, 0.196),
                        (0.101, 0.361, 0.24),
                        (0.286, 0.237, 0.169),
                    ],
                ),
                Mat4::IDENTITY,
                0.016,
                MAIL,
            );
            for i in 0..3 {
                let p = at(0., 0.093 - i as f32 * 0.123, 0.031);
                f.lit(
                    Solid::loft(
                        12,
                        &[
                            (0., 0.343, 0.241),
                            (0.033, 0.338, 0.237),
                            (0.153, 0.233, 0.193),
                        ],
                    ),
                    p,
                    0.007,
                    if i == 1 { TRIM } else { cloth },
                );
            }
            core(f, at(0., 0.056, 0.276), 0.109);
        });
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            body[shoulder + i] = k.piece(|f| {
                for j in 0..3 {
                    let r = 0.199 - j as f32 * 0.019;
                    let p = at(s * j as f32 * 0.053, 0.028 - j as f32 * 0.066, 0.)
                        * turn(0., 0., -s * 16.);
                    f.lit(
                        Solid::loft(
                            10,
                            &[
                                (0., r, r * 1.18),
                                (0.046, r * 1.1, r * 1.21),
                                (0.163, r * 0.69, r * 0.897),
                            ],
                        ),
                        p,
                        0.011,
                        if j == 1 { TRIM } else { cloth },
                    );
                }
            });
        }
        body
    })
}
