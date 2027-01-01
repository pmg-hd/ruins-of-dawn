//! The city's sentries wear the two animals carved on the well head.
//! The beak follows the shot. Rounded ears and a broad jaw identify
//! the heavier guard even when the sun is behind it.
use super::*;
const INK: Paint = Paint::new(0.071, 0.121, 0.166).clean();
const RIVER: Paint = Paint::new(0.061, 0.485, 0.574).clean();
const JADE: Paint = Paint::new(0.061, 0.293, 0.209);
const RED: Paint = Paint::new(0.931, 0.215, 0.054).clean();
const SUN: Paint = Paint::new(0.918, 0.531, 0.134);

fn eyes(f: &mut Forge, blue: bool) {
    for s in [-1., 1.] {
        let orbit = at(0.152 * s, 0.049, 0.161) * turn(-6., 27. * s, 16. * s);
        f.lit(Solid::gem(7, 0.124, 0.078, 0.064), orbit, 0.009, INK);
        f.glow(
            Solid::gem(6, 0.074, 0.036, 0.038),
            orbit * at(0., 0., 0.052),
            0.003,
        );
        f.lit(
            Solid::gem(6, 0.016, 0.042, 0.015),
            orbit * at(0., 0., 0.085),
            0.003,
            INK,
        );
        f.lit(
            Solid::block(vec3(0.149, 0.041, 0.078), vec2(0.771, 0.868)),
            orbit * at(0., 0.077, 0.),
            0.009,
            if blue { IVORY } else { GOLD },
        );
    }
}
fn kingfisher(f: &mut Forge) {
    f.lit(
        Solid::loft(
            10,
            &[
                (-0.226, 0.124, 0.117),
                (-0.103, 0.231, 0.191),
                (0.113, 0.24, 0.196),
                (0.215, 0.162, 0.137),
                (0.264, 0.056, 0.061),
            ],
        ),
        Mat4::IDENTITY,
        0.014,
        RIVER,
    );
    for (s, dye) in [(1., GOLD), (-1., RED)] {
        f.lit(
            Solid::blade(&[
                (0., 0., 0.141, 0.073),
                (0.109, -0.025, 0.114, 0.046),
                (0.389, 0.029 * s, 0.019, 0.006),
            ]),
            at(0., -0.061 + s * 0.042, 0.131) * turn(91., 0., 0.),
            0.012,
            dye,
        );
    }
    for s in [-1., 1.] {
        let cheek = at(s * 0.171, -0.117, 0.074) * turn(11., s * 24., 0.);
        f.lit(Solid::gem(7, 0.091, 0.091, 0.129), cheek, 0.011, IVORY);
        for j in 0..3 {
            let n = j as f32;
            let crest = at(s * (0.031 + n * 0.084), 0.156 - n * 0.018, -0.047)
                * turn(-38. - n * 16., 0., -s * (6. + 13. * n));
            f.lit(
                Solid::blade(&[
                    (0., 0., 0.079, 0.046),
                    (0.284, 0.082, 0.097, 0.041),
                    (0.523 - 0.046 * n, -0.117, 0.007, 0.008),
                ]),
                crest,
                0.009,
                [RIVER, RED, INK][j],
            );
        }
    }
    eyes(f, true)
}
fn jaguar(f: &mut Forge) {
    f.lit(
        Solid::loft(
            11,
            &[
                (-0.216, 0.143, 0.178),
                (-0.119, 0.243, 0.232),
                (0.062, 0.289, 0.217),
                (0.173, 0.254, 0.203),
                (0.263, 0.183, 0.137),
            ],
        ),
        Mat4::IDENTITY,
        0.012,
        SUN,
    );
    f.lit(
        Solid::gem(8, 0.155, 0.128, 0.109),
        at(0., -0.168, 0.193),
        0.008,
        INK,
    );
    for s in [-1., 1.] {
        let ear = at(s * 0.194, 0.217, -0.068) * turn(11., s * 37., -s * 33.);
        f.lit(Solid::gem(9, 0.13, 0.164, 0.104), ear, 0.015, INK);
        f.lit(
            Solid::gem(8, 0.087, 0.108, 0.029),
            ear * at(0., 0., 0.094),
            0.007,
            SUN,
        );
        let cheek = at(s * 0.119, -0.106, 0.208) * turn(0., s * 9., 0.);
        f.lit(Solid::gem(8, 0.136, 0.107, 0.109), cheek, 0.012, IVORY);
        f.lit(
            Solid::loft(
                6,
                &[
                    (-0.232, 0.01, 0.009),
                    (-0.062, 0.054, 0.057),
                    (0., 0.036, 0.042),
                ],
            ),
            cheek * at(0., -0.034, 0.027) * turn(-13., s * 11., 0.),
            0.008,
            GOLD,
        );
        for j in 0..3 {
            let v = j as f32;
            f.lit(
                Solid::gem(5, 0.018, 0.015, 0.012),
                cheek * at(0.049 * v * s, 0.004 - v * 0.023, 0.107 - 0.014 * v),
                0.003,
                INK,
            );
            f.lit(
                Solid::gem(6, 0.048, 0.032, 0.041),
                at(s * (0.238 - v * 0.014), -0.073 + v * 0.106, -0.043),
                0.004,
                INK,
            );
        }
    }
    f.lit(
        Solid::gem(6, 0.084, 0.061, 0.076),
        at(0., -0.063, 0.29),
        0.008,
        INK,
    );
    f.lit(
        Solid::gem(7, 0.064, 0.109, 0.056),
        at(0., 0.169, 0.169),
        0.006,
        JADE,
    );
    eyes(f, false)
}

// Keep the original socket indices, attack timings and contact volumes.
pub(super) fn sentries(k: &mut Kiln, claw: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|bird| {
        let (mut body, head, chest, shoulder) = if bird {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON)
        } else {
            use bodies::sentinel::*;
            (claw.to_vec(), HEAD, TORSO, PAULDRON)
        };
        body[head] = k.piece(|f| if bird { kingfisher(f) } else { jaguar(f) });
        let color = if bird { RIVER } else { JADE };
        body[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    9,
                    &[
                        (-0.314, 0.186, 0.137),
                        (-0.175, 0.24, 0.184),
                        (0.157, 0.347, 0.241),
                        (0.302, 0.217, 0.197),
                    ],
                ),
                Mat4::IDENTITY,
                0.018,
                INK,
            );
            for i in 0..5 {
                let h = i as f32 * 0.091 - 0.218;
                let r = 0.284 + i as f32 * 0.019;
                f.lit(
                    Solid::loft(
                        10,
                        &[
                            (h, 0.81 * r, 0.182),
                            (h + 0.073, r, 0.248),
                            (h + 0.112, r - 0.045, 0.198),
                        ],
                    ),
                    Mat4::IDENTITY,
                    0.009,
                    if i % 2 == 0 {
                        color
                    } else if bird {
                        IVORY
                    } else {
                        SUN
                    },
                );
            }
            core(f, at(0., 0.041, 0.257), 0.127);
        });
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            body[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::gem(8, 0.194, 0.164, 0.201),
                    at(0., 0., 0.),
                    0.017,
                    color,
                );
                for j in 0..4 {
                    let v = j as f32;
                    let root = at(s * 0.024, 0.031, 0.175 - v * 0.118)
                        * turn(-14. * v, 0., -s * (47. + 7. * v));
                    let hi = if bird { 0.392 } else { 0.295 };
                    f.lit(
                        Solid::blade(&[
                            (-0.092, 0., 0.077, 0.108),
                            (0.118, 0.033, 0.135, 0.087),
                            (hi, 0.049, 0.016, 0.024),
                        ]),
                        root,
                        0.01,
                        if j % 2 == 0 { GOLD } else { color },
                    );
                }
            })
        }
        body
    })
}
