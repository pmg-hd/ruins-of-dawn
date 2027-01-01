//! The pass sentries wear stove enamel. A curved pair of ram horns
//! identifies the ice axe, a white facial disc the snow owl bow.
use super::*;
const VERMILION: Paint = Paint::new(0.76, 0.118, 0.078).clean();
const PETROL: Paint = Paint::new(0.082, 0.31, 0.37).clean();
const NIGHT: Paint = Paint::new(0.105, 0.145, 0.26);
const SNOW: Paint = Paint::new(0.84, 0.91, 1.).clean();

fn mask(f: &mut Forge, owl: bool) {
    f.lit(
        Solid::loft(
            10,
            &[
                (-0.206, 0.108, 0.112),
                (-0.114, 0.221, 0.193),
                (0.057, 0.261, 0.227),
                (0.217, 0.187, 0.181),
                (0.248, 0.091, 0.106),
            ],
        ),
        Mat4::IDENTITY,
        0.013,
        if owl { SNOW } else { PETROL },
    );
    for sign in [-1., 1.] {
        let d = sign;
        if owl {
            let eye = at(0.111 * d, 0.012, 0.193) * turn(0., 17.1 * d, 0.);
            f.lit(
                Solid::arc(0.106, 0.053, 0.113, 12, 0., TAU),
                eye,
                0.009,
                IVORY,
            );
            f.lit(
                Solid::gem(8, 0.082, 0.085, 0.085),
                eye * at(0., 0., 0.018),
                0.007,
                NIGHT,
            );
            f.glow(
                Solid::gem(7, 0.046, 0.053, 0.043),
                eye * at(0., 0., 0.088),
                0.004,
            );
            f.lit(
                Solid::blade(&[
                    (0., -0.048, 0.033, 0.055),
                    (0.167, -0.087, 0.061, 0.081),
                    (0.351, -0.154, -0.114, 0.014),
                ]),
                at(0.119 * d, 0.098, 0.014) * turn(-6., -12. * d, -38. * d),
                0.009,
                SNOW,
            );
            f.lit(
                Solid::block(vec3(0.171, 0.038, 0.047), Vec2::ONE),
                at(0.137 * d, 0.12, 0.206) * turn(0., 0., 19. * d),
                0.006,
                GOLD,
            );
        } else {
            let turn_in = at(d * 0.267, 0.068, -0.049) * turn(-9., -64. * d, 21. * d);
            // Five nested sections taper toward the inward curl.
            for i in 0..6 {
                let theta = -1.16 + 0.74 * i as f32;
                let r = 0.239 - 0.019 * i as f32;
                let w = 0.117 - 0.014 * i as f32;
                f.lit(
                    Solid::arc(r, w, w, 6, theta, theta + 0.801),
                    turn_in,
                    0.005,
                    if i == 1 || i == 4 { GOLD } else { IVORY },
                );
            }
            let brow = at(d * 0.114, 0.046, 0.195) * turn(0., d * 26., d * 23.);
            f.lit(
                Solid::block(vec3(0.124, 0.047, 0.061), Vec2::ONE),
                brow,
                0.009,
                VERMILION,
            );
            f.glow(
                Solid::gem(5, 0.049, 0.031, 0.024),
                brow * at(0., -0.047, 0.043),
                0.003,
            );
            f.lit(
                Solid::loft(
                    7,
                    &[
                        (-0.19, 0.071, 0.084),
                        (0., 0.095, 0.113),
                        (0.069, 0.067, 0.076),
                    ],
                ),
                at(d * 0.036, -0.097, 0.179) * turn(-28., 0., 0.),
                0.008,
                SLATE,
            );
        }
    }
    if owl {
        f.lit(
            Solid::gem(5, 0.064, 0.039, 0.142),
            at(0., -0.062, 0.271) * turn(-12., 0., 0.),
            0.006,
            GOLD,
        );
    } else {
        f.lit(
            Solid::gem(7, 0.116, 0.061, 0.072),
            at(0., -0.226, 0.284),
            0.012,
            NIGHT,
        );
        for d in [-1.0_f32, 0., 1.] {
            f.lit(
                Solid::gem(5, 0.041, 0.082, 0.177 - 0.083 * d.abs()),
                at(0.051 * d, -0.253, 0.198),
                0.004,
                IVORY,
            );
        }
    }
}
pub(super) fn sentries(k: &mut Kiln, axe: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|owl| {
        let (mut parts, head, chest, shoulder, tail) = if owl {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        } else {
            use bodies::sentinel::*;
            (axe.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        };
        parts[head] = k.piece(|f| mask(f, owl));
        parts[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    11,
                    &[
                        (-0.34, 0.166, 0.117),
                        (-0.09, 0.241, 0.19),
                        (0.18, 0.32, 0.187),
                        (0.28, 0.211, 0.136),
                    ],
                ),
                Mat4::IDENTITY,
                0.015,
                NIGHT,
            );
            for j in 0..4 {
                let h = j as f32 * 0.089;
                let w = 0.226 + h * 0.31;
                f.lit(
                    Solid::loft(9, &[(-0.181 + h, w, 0.199), (-0.09 + h, w - 0.013, 0.189)]),
                    Mat4::IDENTITY,
                    0.01,
                    if j == 1 {
                        GOLD
                    } else if owl {
                        VERMILION
                    } else {
                        PETROL
                    },
                );
            }
            f.lit(
                Solid::loft(
                    11,
                    &[
                        (0.158, 0.36, 0.217),
                        (0.236, 0.39, 0.261),
                        (0.31, 0.246, 0.186),
                    ],
                ),
                Mat4::IDENTITY,
                0.017,
                if owl { IVORY } else { VERMILION },
            );
            core(f, at(0., 0.024, 0.218), 0.093);
        });
        for (i, kx) in [-1., 1.].into_iter().enumerate() {
            parts[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::gem(9, 0.18, 0.151, 0.132),
                    Mat4::IDENTITY,
                    0.018,
                    if owl { SNOW } else { GOLD },
                );
                for j in 0..4 {
                    let angle = -22. - j as f32 * 26.;
                    let at = at(0.131 * kx, 0.09, -0.076) * turn(angle, -14. * kx, -119. * kx);
                    f.lit(
                        Solid::blade(&[
                            (-0.04, -0.029, 0.038, 0.057),
                            (0.12, -0.044, 0.071, 0.063),
                            (0.298, -0.081, -0.061, 0.014),
                        ]),
                        at,
                        0.007,
                        if owl { SNOW } else { NIGHT },
                    );
                }
            });
        }
        parts[tail] = k.piece(|f| {
            for d in [-1., 1.] {
                f.lit(
                    Solid::block(vec3(0.083, 0.291, 0.021), vec2(0.71, 1.)),
                    at(d * 0.097, -0.225, 0.) * turn(17., 0., 8. * d),
                    0.004,
                    VERMILION,
                );
            }
        });
        if !owl {
            parts[bodies::sentinel::BLADE] = k.piece(|f| {
                f.lit(
                    Solid::loft(9, &[(-0.297, 0.041, 0.042), (0.94, 0.038, 0.042)]),
                    Mat4::IDENTITY,
                    0.006,
                    NIGHT,
                );
                f.lit(
                    Solid::blade(&[
                        (0.54, 0.098, 0.27, 0.018),
                        (0.763, -0.067, 0.321, 0.057),
                        (0.924, -0.147, 0.277, 0.043),
                        (1.049, 0.189, 0.258, 0.019),
                    ]),
                    Mat4::IDENTITY,
                    0.006,
                    SLATE,
                );
                f.glow(
                    Solid::blade(&[
                        (0.55, 0.231, 0.276, 0.014),
                        (0.762, 0.28, 0.347, 0.034),
                        (0.928, 0.23, 0.303, 0.031),
                        (1.063, 0.243, 0.257, 0.01),
                    ]),
                    Mat4::IDENTITY,
                    0.004,
                );
            });
        }
        parts
    })
}
