//! The guardians borrow the two masks carved at the pylons. A straight
//! pair of ears and a sickle distinguish the jackal in silhouette. The
//! archer wears the white mantle, plumes and recurved bill of the ibis.
use super::*;
const BASALT: Paint = Paint::new(0.12, 0.14, 0.23).clean();
const DELTA: Paint = Paint::new(0.08, 0.51, 0.58).clean();
const LINEN: Paint = Paint::new(0.93, 0.79, 0.57);
const MADDER: Paint = Paint::new(0.71, 0.17, 0.1).clean();

fn mask(f: &mut Forge, bird: bool) {
    let stone = if bird { LINEN } else { BASALT };
    f.lit(
        Solid::loft(
            10,
            &[
                (-0.136, 0.129, 0.103),
                (-0.016, 0.213, 0.183),
                (0.109, 0.201, 0.179),
                (0.198, 0.115, 0.125),
            ],
        ),
        Mat4::IDENTITY,
        0.013,
        stone,
    );
    for k in [-1., 1.] {
        let eye = at(k * 0.132, 0.056, 0.161) * turn(0., k * 43., k * 17.);
        f.lit(
            Solid::block(vec3(0.093, 0.041, 0.038), vec2(1.4, 0.86)),
            eye,
            0.012,
            GOLD,
        );
        f.glow(
            Solid::gem(6, 0.033, 0.026, 0.026),
            eye * at(0., 0., 0.045),
            0.003,
        );
        if !bird {
            let ear = at(0.116 * k, 0.11, -0.052) * turn(-16., k * 8., -k * 13.);
            f.lit(
                Solid::loft(
                    6,
                    &[
                        (0., 0.069, 0.091),
                        (0.18, 0.094, 0.061),
                        (0.416, 0.013, 0.021),
                    ],
                ),
                ear,
                0.007,
                BASALT,
            );
            f.lit(
                Solid::loft(
                    6,
                    &[
                        (0.068, 0.032, 0.031),
                        (0.155, 0.06, 0.029),
                        (0.356, 0.012, 0.015),
                    ],
                ),
                ear * at(0., 0., 0.044),
                0.006,
                GOLD,
            );
        }
        for j in 0..4 {
            let y = j as f32;
            let xf = at(k * (0.168 + 0.011 * y), 0.003 - y * 0.075, -0.068)
                * turn(-16., k * 8., k * 12.);
            f.lit(
                Solid::loft(6, &[(-0.066, 0.069, 0.111), (0.024, 0.055, 0.102)]),
                xf,
                0.007,
                if j % 2 == 0 { GOLD } else { DELTA },
            );
        }
    }
    if bird {
        f.lit(
            Solid::blade(&[
                (0., -0.113, 0.093, 0.117),
                (0.212, -0.045, 0.055, 0.063),
                (0.365, 0.031, 0.093, 0.032),
                (0.501, 0.146, 0.164, 0.009),
            ]),
            at(0., 0., 0.112) * turn(90., 0., -90.),
            0.006,
            BASALT,
        );
        for i in -1..=1 {
            let k = i as f32;
            let q = at(0.074 * k, 0.151, -0.042) * turn(-44., k * 15., -k * 28.);
            f.lit(
                Solid::loft(
                    6,
                    &[
                        (0., 0.038, 0.046),
                        (0.19, 0.081, 0.038),
                        (0.46 - 0.096 * k.abs(), 0.017, 0.017),
                    ],
                ),
                q,
                0.008,
                if i == 0 { MADDER } else { DELTA },
            );
        }
    } else {
        let snout = at(0., -0.033, 0.093) * turn(106., 0., 0.);
        f.lit(
            Solid::loft(
                8,
                &[
                    (-0.04, 0.146, 0.104),
                    (0.113, 0.121, 0.095),
                    (0.313, 0.073, 0.065),
                ],
            ),
            snout,
            0.009,
            BASALT,
        );
        f.lit(
            Solid::loft(8, &[(0.239, 0.096, 0.082), (0.279, 0.086, 0.074)]),
            snout,
            0.006,
            GOLD,
        );
        f.pair(
            Solid::gem(5, 0.019, 0.014, 0.094),
            at(0.081, -0.166, 0.328),
            0.004,
            LINEN,
        );
    }
}
pub(super) fn guardians(k: &mut Kiln, sword: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|bird| {
        let (mut parts, head, chest, shoulder, tail) = if bird {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        } else {
            use bodies::sentinel::*;
            (sword.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        };
        let color = if bird { LINEN } else { BASALT };
        parts[head] = k.piece(|f| mask(f, bird));
        parts[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    10,
                    &[
                        (-0.32, 0.152, 0.133),
                        (-0.04, 0.243, 0.178),
                        (0.16, 0.326, 0.206),
                        (0.279, 0.215, 0.14),
                    ],
                ),
                Mat4::IDENTITY,
                0.014,
                color,
            );
            for j in 0..5 {
                let r = 0.305 - j as f32 * 0.032;
                f.lit(
                    Solid::arc(r, 0.036, 0.038, 12, PI * 0.56, PI * 1.44),
                    at(0., 0.253, 0.186 - j as f32 * 0.008),
                    0.004,
                    [GOLD, DELTA, MADDER, DELTA, GOLD][j],
                );
            }
            core(f, at(0., 0.017, 0.225), 0.09);
        });
        for (i, d) in [-1., 1.].into_iter().enumerate() {
            parts[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::gem(7, 0.151, 0.145, 0.135),
                    Mat4::IDENTITY,
                    0.01,
                    GOLD,
                );
                for j in 0..4 {
                    let wing =
                        at(d * 0.063, 0.046, -0.059) * turn(-23. - j as f32 * 14., 0., -d * 68.);
                    f.lit(
                        Solid::loft(
                            6,
                            &[
                                (0., 0.047, 0.058),
                                (0.16, 0.081, 0.039),
                                (0.28 + if bird { 0.19 } else { 0. }, 0.02, 0.02),
                            ],
                        ),
                        wing,
                        0.008,
                        [DELTA, GOLD, DELTA, BASALT][j],
                    );
                }
            });
        }
        parts[tail] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    8,
                    &[
                        (-0.42, 0.073, 0.04),
                        (-0.18, 0.144, 0.091),
                        (0.12, 0.115, 0.12),
                    ],
                ),
                Mat4::IDENTITY,
                0.012,
                if bird { MADDER } else { DELTA },
            );
            f.lit(
                Solid::gem(6, 0.055, 0.075, 0.14),
                at(0., -0.4, 0.),
                0.006,
                GOLD,
            );
        });
        if !bird {
            parts[bodies::sentinel::BLADE] = k.piece(|f| {
                f.lit(
                    Solid::loft(8, &[(-0.24, 0.038, 0.038), (0.471, 0.049, 0.049)]),
                    Mat4::IDENTITY,
                    0.005,
                    GOLD,
                );
                f.lit(
                    Solid::blade(&[
                        (0.31, -0.021, 0.052, 0.046),
                        (0.57, -0.256, -0.099, 0.04),
                        (0.872, -0.212, -0.034, 0.04),
                        (1.121, 0.052, 0.105, 0.014),
                    ]),
                    Mat4::IDENTITY,
                    0.009,
                    DELTA,
                );
                f.glow(
                    Solid::blade(&[
                        (0.4, -0.086, -0.054, 0.021),
                        (0.57, -0.273, -0.221, 0.031),
                        (0.872, -0.232, -0.186, 0.034),
                        (1.127, 0.061, 0.083, 0.012),
                    ]),
                    Mat4::IDENTITY,
                    0.004,
                );
            });
        }
        parts
    })
}
