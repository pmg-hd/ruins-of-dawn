//! Rain beetles. The thorax carries two spread wing cases, the three
//! abdominal plates swing separately and the leading edge of the sickle
//! terminates at the same point as the attack telegraph.
use super::*;
const MALACHITE: Paint = Paint::new(0.16, 0.49, 0.39).clean();
const LACQUER: Paint = Paint::new(0.12, 0.24, 0.31).clean();
const NECTAR: Paint = Paint::new(0.96, 0.44, 0.14).clean();
const MOSS: Paint = Paint::new(0.54, 0.74, 0.29).clean();

pub(super) fn beetles(k: &mut Kiln, sword: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|dart| {
        let (mut pieces, head, chest, shoulder, tail, waist) = if dart {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON, TAIL, WAIST)
        } else {
            use bodies::sentinel::*;
            (sword.to_vec(), HEAD, TORSO, PAULDRON, TAIL, WAIST)
        };
        let shell = if dart { NECTAR } else { MALACHITE };
        pieces[head] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    9,
                    &[
                        (-0.13, 0.12, 0.13),
                        (-0.05, 0.23, 0.2),
                        (0.11, 0.24, 0.19),
                        (0.2, 0.14, 0.13),
                        (0.24, 0.034, 0.038),
                    ],
                ),
                Mat4::IDENTITY,
                0.018,
                shell,
            );
            for s in [-1., 1.] {
                let eye = at(0.173 * s, 0.039, 0.151) * turn(0., s * 33., s * 15.);
                f.lit(Solid::gem(7, 0.1, 0.09, 0.11), eye, 0.011, LACQUER);
                for j in -1..=1 {
                    f.glow(
                        Solid::gem(6, 0.024, 0.023, 0.022),
                        eye * at(j as f32 * 0.047, 0., 0.092 - 0.013 * (j as f32).abs()),
                        0.004,
                    );
                }
                let feeler = at(0.112 * s, 0.147, 0.072) * turn(-8., s * 29., -s * 32.);
                f.lit(
                    Solid::blade(&[
                        (0., -0.047, 0.054, 0.03),
                        (0.28, -0.063, -0.015, 0.018),
                        (0.42, 0.024, 0.064, 0.01),
                    ]),
                    feeler,
                    0.004,
                    LACQUER,
                );
                f.lit(
                    Solid::gem(5, 0.029, 0.08, 0.04),
                    feeler * at(0., 0.43, 0.049) * turn(32., 0., 0.),
                    0.004,
                    GOLD,
                );
                let jaw = at(s * 0.114, -0.061, 0.141) * turn(11., -s * 16., -s * 14.);
                f.lit(
                    Solid::blade(&[
                        (-0.27, 0.196, 0.22, 0.009),
                        (-0.16, 0.084, 0.246, 0.05),
                        (0., -0.024, 0.088, 0.06),
                    ]),
                    jaw,
                    0.009,
                    GOLD,
                );
            }
            if !dart {
                f.lit(
                    Solid::blade(&[
                        (0., -0.083, 0.13, 0.083),
                        (0.29, 0.22, 0.32, 0.055),
                        (0.47, 0.31, 0.36, 0.01),
                    ]),
                    at(0., 0.04, 0.132),
                    0.008,
                    LACQUER,
                );
            }
        });
        pieces[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    9,
                    &[
                        (-0.32, 0.116, 0.114),
                        (-0.037, 0.34, 0.21),
                        (0.21, 0.392, 0.24),
                        (0.31, 0.191, 0.132),
                    ],
                ),
                Mat4::IDENTITY,
                0.019,
                LACQUER,
            );
            for s in [-1., 1.] {
                let xf = at(0.189 * s, 0.06, 0.14) * turn(-14., s * 22., -s * 36.);
                f.lit(
                    Solid::loft(
                        7,
                        &[
                            (-0.298, 0.036, 0.046),
                            (0.03, 0.139, 0.139),
                            (0.241, 0.071, 0.091),
                        ],
                    ),
                    xf,
                    0.009,
                    shell,
                );
                f.lit(
                    Solid::gem(6, 0.031, 0.156, 0.102),
                    xf * at(0., 0.063, 0.117),
                    0.003,
                    GOLD,
                );
                for i in 0..2 {
                    let wing = at(s * 0.211, 0.15, -0.115)
                        * turn(-37., s * 19., -s * (49. + i as f32 * 33.));
                    let h = if i == 1 { 0.72 } else { 1.13 };
                    f.lit(
                        Solid::loft(
                            7,
                            &[
                                (0., 0.066, 0.082),
                                (h * 0.45, 0.221, 0.08),
                                (h * 0.92, 0.12, 0.042),
                                (h, 0.017, 0.01),
                            ],
                        ),
                        wing,
                        0.008,
                        if i == 1 { MOSS } else { shell },
                    );
                    f.lit(
                        Solid::loft(
                            5,
                            &[
                                (0., 0.017, 0.021),
                                (h * 0.44, 0.046, 0.035),
                                (h * 0.97, 0.007, 0.011),
                            ],
                        ),
                        wing * at(0., 0., 0.064),
                        0.003,
                        GOLD,
                    );
                    f.glow(
                        Solid::gem(6, 0.043, 0.054, 0.05),
                        wing * at(s * 0.074, h * 0.7, 0.045),
                        0.005,
                    );
                }
            }
            core(f, at(0., 0.061, 0.216), 0.094);
        });
        for i in 0..2 {
            pieces[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::loft(
                        6,
                        &[
                            (-0.16, 0.07, 0.11),
                            (0.05, 0.173, 0.178),
                            (0.17, 0.098, 0.109),
                        ],
                    ),
                    Mat4::IDENTITY,
                    0.016,
                    shell,
                );
                f.lit(
                    Solid::gem(6, 0.083, 0.17, 0.046),
                    at(0., 0.13, 0.) * turn(0., 0., if i == 1 { 34. } else { -34. }),
                    0.009,
                    GOLD,
                );
            });
        }
        pieces[waist] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    9,
                    &[
                        (-0.17, 0.143, 0.159),
                        (0., 0.205, 0.192),
                        (0.14, 0.184, 0.16),
                    ],
                ),
                Mat4::IDENTITY,
                0.012,
                LACQUER,
            );
            f.lit(
                Solid::loft(9, &[(-0.09, 0.19, 0.185), (0., 0.21, 0.207)]),
                Mat4::IDENTITY,
                0.007,
                NECTAR,
            );
        });
        pieces[tail] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    9,
                    &[
                        (-0.251, 0.014, 0.018),
                        (-0.06, 0.14, 0.143),
                        (0.17, 0.11, 0.14),
                    ],
                ),
                Mat4::IDENTITY,
                0.01,
                LACQUER,
            );
            f.glow(
                Solid::loft(9, &[(-0.08, 0.142, 0.142), (-0.021, 0.153, 0.149)]),
                Mat4::IDENTITY,
                0.005,
            );
        });
        if !dart {
            use bodies::sentinel::*;
            pieces[HIP] = k.piece(|f| {
                f.lit(
                    Solid::loft(
                        8,
                        &[
                            (-0.15, 0.112, 0.117),
                            (0., 0.181, 0.192),
                            (0.106, 0.159, 0.154),
                        ],
                    ),
                    Mat4::IDENTITY,
                    0.016,
                    MALACHITE,
                );
            });
            pieces[BLADE] = k.piece(|f| {
                f.lit(
                    Solid::loft(7, &[(-0.23, 0.031, 0.032), (0.184, 0.049, 0.044)]),
                    Mat4::IDENTITY,
                    0.006,
                    LACQUER,
                );
                f.lit(
                    Solid::blade(&[
                        (0.14, -0.071, 0.071, 0.053),
                        (0.38, -0.143, 0.036, 0.048),
                        (0.85, -0.154, 0.095, 0.034),
                        (1.117, 0.231, 0.304, 0.007),
                    ]),
                    Mat4::IDENTITY,
                    0.006,
                    MOSS,
                );
                f.glow(
                    Solid::blade(&[
                        (0.36, -0.015, 0.064, 0.034),
                        (0.85, 0.042, 0.123, 0.025),
                        (1.115, 0.283, 0.316, 0.008),
                    ]),
                    Mat4::IDENTITY,
                    0.003,
                );
            });
        }
        pieces
    })
}
