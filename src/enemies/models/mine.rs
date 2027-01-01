//! Copper armadillos follow the headframes. The echoes in the pumphouse
//! belong to horseshoe bats with a lamp suspended between the ears.
use super::*;
const OXIDE: Paint = Paint::new(0.043, 0.377, 0.316).clean();
const HIDE: Paint = Paint::new(0.26, 0.14, 0.172);
const BRASS: Paint = Paint::new(0.987, 0.599, 0.193).clean();
const RUSSET: Paint = Paint::new(0.74, 0.266, 0.084).clean();
const BASALT: Paint = Paint::new(0.094, 0.101, 0.18);
fn mask(f: &mut Forge, bat: bool) {
    let enamel = if bat { OXIDE } else { RUSSET };
    f.lit(
        Solid::loft(
            11,
            &[
                (-0.218, 0.086, 0.114),
                (-0.067, 0.202, 0.202),
                (0.084, 0.259, 0.216),
                (0.195, 0.181, 0.169),
                (0.232, 0.092, 0.073),
            ],
        ),
        Mat4::IDENTITY,
        0.014,
        if bat { HIDE } else { BASALT },
    );
    for s in [-1., 1.] {
        let ear = at(s * 0.141, 0.142, -0.013) * turn(-18., 0., -s * 26.);
        let length = if bat { 0.448 } else { 0.207 };
        let outer = if bat { 0.134 } else { 0.082 };
        for (k, c) in [(1., enamel), (0.76, HIDE)] {
            f.lit(
                Solid::blade(&[
                    (0., -0.082, 0.026, 0.023),
                    (length * 0.412, -0.036, outer * k, 0.066 * k),
                    (length * k + 0.021, 0.059, 0.011, 0.009),
                ]),
                ear * at(0., 0., 0.169 * (1. - k)),
                0.004,
                c,
            );
        }
        let eye = at(s * 0.121, 0.024, 0.159) * turn(0., s * 17., s * 12.);
        f.lit(Solid::gem(9, 0.115, 0.098, 0.082), eye, 0.009, BRASS);
        f.lit(
            Solid::gem(9, 0.101, 0.088, 0.067),
            eye * at(0., 0., 0.04),
            0.006,
            BASALT,
        );
        f.glow(
            Solid::gem(8, 0.081, 0.043, 0.058),
            eye * at(0., 0., 0.071),
            0.007,
        );
        if bat {
            f.lit(
                Solid::gem(5, 0.031, 0.089, 0.032),
                at(0.069 * s, -0.15, 0.228),
                0.004,
                IVORY,
            );
            f.lit(
                Solid::gem(7, 0.062, 0.083, 0.048),
                at(0.04 * s, -0.044, 0.216) * turn(0., 0., -s * 36.),
                0.005,
                RUSSET,
            );
        } else {
            let p = at(0., -0.079, 0.158) * turn(107., 0., 0.);
            if s > 0. {
                f.lit(
                    Solid::loft(
                        8,
                        &[
                            (0., 0.107, 0.113),
                            (0.143, 0.079, 0.058),
                            (0.214, 0.042, 0.044),
                        ],
                    ),
                    p,
                    0.008,
                    RUSSET,
                );
                f.lit(
                    Solid::gem(7, 0.059, 0.034, 0.042),
                    p * at(0., 0.217, 0.),
                    0.006,
                    BASALT,
                );
            }
        }
    }
    f.lit(
        Solid::loft(
            12,
            &[
                (0.081, 0.311, 0.261),
                (0.122, 0.321, 0.284),
                (0.139, 0.26, 0.203),
                (0.262, 0.149, 0.176),
                (0.294, 0.084, 0.077),
            ],
        ),
        Mat4::IDENTITY,
        0.009,
        enamel,
    );
    let lamp = at(0., 0.195, 0.224) * turn(89., 0., 0.);
    f.lit(
        Solid::loft(
            10,
            &[
                (-0.052, 0.101, 0.098),
                (0.063, 0.087, 0.087),
                (0.087, 0.094, 0.094),
            ],
        ),
        lamp,
        0.005,
        BRASS,
    );
    f.glow(
        Solid::gem(10, 0.072, 0.051, 0.072),
        lamp * at(0., 0.089, 0.),
        0.006,
    );
}
fn wing(f: &mut Forge, p: Mat4, s: f32) {
    let spine = p * turn(-12., 0., -58. * s);
    for j in 0..4 {
        let t = j as f32;
        let rib = spine * turn(-22. - t * 14., 0., -12. * t * s);
        let h = 0.628 - 0.081 * t;
        f.lit(
            Solid::blade(&[
                (0., 0., 0.05, 0.04),
                (h * 0.56, -0.056, 0.139, 0.027),
                (h * 0.83, -0.096, 0.079, 0.018),
                (h, -0.012, 0.011, 0.008),
            ]),
            rib,
            0.004,
            if j == 0 { OXIDE } else { HIDE },
        );
        f.lit(
            Solid::loft(
                6,
                &[
                    (-0.04, 0.033, 0.034),
                    (h * 0.67, 0.019, 0.019),
                    (h, 0.009, 0.008),
                ],
            ),
            rib * at(0., 0., 0.038),
            0.005,
            BRASS,
        );
    }
}
pub(super) fn sentries(k: &mut Kiln, axe: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|bat| {
        let (mut body, head, chest, shoulder) = if bat {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON)
        } else {
            use bodies::sentinel::*;
            (axe.to_vec(), HEAD, TORSO, PAULDRON)
        };
        body[head] = k.piece(|f| mask(f, bat));
        body[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    12,
                    &[
                        (-0.337, 0.154, 0.144),
                        (-0.133, 0.241, 0.172),
                        (0.136, 0.361, 0.217),
                        (0.284, 0.232, 0.178),
                    ],
                ),
                Mat4::IDENTITY,
                0.013,
                BASALT,
            );
            for i in 0..6 {
                let t = i as f32;
                let scale = 1. - 0.048 * (t - 3.5) * (t - 3.5);
                f.lit(
                    Solid::loft(
                        12,
                        &[
                            (-0.052, 0.349 * scale, 0.254 * scale),
                            (0.016, 0.392 * scale, 0.264 * scale),
                            (0.061, 0.352 * scale, 0.223 * scale),
                        ],
                    ),
                    at(0., -0.232 + 0.092 * t, -0.081) * turn(-4., 0., 0.),
                    0.01,
                    if bat {
                        OXIDE
                    } else if i % 2 == 0 {
                        RUSSET
                    } else {
                        BRASS
                    },
                );
                for s in [-1., 1.] {
                    f.lit(
                        Solid::gem(6, 0.024, 0.021, 0.023),
                        at(0.327 * scale * s, -0.219 + 0.092 * t, 0.061 * scale),
                        0.004,
                        IVORY,
                    );
                }
            }
            core(f, at(0., 0.061, 0.226), 0.122);
        });
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            body[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::gem(10, 0.207, 0.162, 0.221),
                    Mat4::IDENTITY,
                    0.014,
                    if bat { BASALT } else { OXIDE },
                );
                if bat {
                    wing(f, at(s * 0.063, 0.016, -0.11), s);
                } else {
                    for j in 0..3 {
                        let t = j as f32;
                        let w = 0.209 - 0.023 * t;
                        f.lit(
                            Solid::loft(
                                9,
                                &[
                                    (0., w, w),
                                    (0.114, w + 0.014, w + 0.016),
                                    (0.14, w - 0.021, w - 0.04),
                                ],
                            ),
                            at(s * 0.056 * t, -0.064 * t, 0.) * turn(0., 0., s * 23.),
                            0.008,
                            if j == 1 { BRASS } else { RUSSET },
                        );
                    }
                }
            });
        }
        body
    })
}
