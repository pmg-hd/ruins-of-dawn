//! The lobster watch carries a crushing claw. The lionfish lookout has
//! radial spines that still read above a parapet while it draws the bow.
use super::*;
const RUST: Paint = Paint::new(0.81, 0.117, 0.046).clean();
const SHELL: Paint = Paint::new(0.974, 0.462, 0.165).clean();
const INK: Paint = Paint::new(0.072, 0.126, 0.198);
const SEA: Paint = Paint::new(0.046, 0.482, 0.51).clean();
fn spine(f: &mut Forge, root: Mat4, h: f32, c: Paint) {
    f.lit(
        Solid::loft(
            6,
            &[
                (0., 0.052, 0.036),
                (h * 0.64, 0.029, 0.025),
                (h, 0.009, 0.006),
            ],
        ),
        root,
        0.004,
        c,
    );
    f.lit(
        Solid::loft(6, &[(0., 0.034, 0.029), (h * 0.21, 0.028, 0.027)]),
        root * at(0., h * 0.58, 0.),
        0.004,
        IVORY,
    );
}
fn shell(f: &mut Forge, fish: bool) {
    f.lit(
        Solid::loft(
            11,
            &[
                (-0.231, 0.093, 0.091),
                (-0.136, 0.226, 0.216),
                (0.03, 0.294, 0.216),
                (0.196, 0.248, 0.169),
                (0.26, 0.102, 0.084),
            ],
        ),
        Mat4::IDENTITY,
        0.017,
        if fish { SEA } else { RUST },
    );
    for s in [-1., 1.] {
        let eye = if fish {
            at(0.126 * s, 0.04, 0.204)
        } else {
            at(0.216 * s, 0.239, 0.136)
        };
        if fish {
            for i in 0..4 {
                let pose =
                    at(s * 0.126, 0.113, -0.053) * turn(-14., 0., -(16. + i as f32 * 32.) * s);
                f.lit(
                    Solid::blade(&[
                        (0., -0.033, 0.022, 0.014),
                        (0.16, -0.076, 0.078, 0.031),
                        (0.31, -0.054, 0.036, 0.011),
                    ]),
                    pose,
                    0.004,
                    if i % 2 == 0 { SHELL } else { RUST },
                );
                spine(f, pose, 0.49 - i as f32 * 0.034, INK);
            }
        } else {
            f.lit(
                Solid::loft(8, &[(-0.187, 0.042, 0.052), (0., 0.05, 0.049)]),
                eye * turn(0., 0., -s * 21.),
                0.007,
                SHELL,
            );
            spine(
                f,
                at(0.057 * s, 0.06, 0.18) * turn(36., 0., -s * 32.),
                0.344,
                GOLD,
            );
            for i in 0..3 {
                let p = at(0.148 * s, -0.062 - i as f32 * 0.048, 0.156) * turn(0., 0., s * 31.);
                f.lit(
                    Solid::gem(7, 0.106, 0.037, 0.081),
                    p,
                    0.006,
                    if i == 2 { IVORY } else { SHELL },
                );
            }
        }
        f.lit(Solid::gem(9, 0.091, 0.097, 0.084), eye, 0.012, INK);
        f.glow(
            Solid::gem(8, 0.046, 0.054, 0.052),
            eye * at(0., 0., 0.065),
            0.008,
        );
    }
    for i in 0..3 {
        f.lit(
            Solid::gem(8, 0.126 - i as f32 * 0.013, 0.034, 0.077),
            at(0., -0.076 - i as f32 * 0.046, 0.19),
            0.006,
            if i == 1 { INK } else { GOLD },
        );
    }
}
pub(super) fn sentries(k: &mut Kiln, axe: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|fish| {
        let (mut parts, head, chest, shoulder, tail) = if fish {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        } else {
            use bodies::sentinel::*;
            (axe.to_vec(), HEAD, TORSO, PAULDRON, TAIL)
        };
        parts[head] = k.piece(|f| shell(f, fish));
        parts[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    11,
                    &[
                        (-0.33, 0.139, 0.13),
                        (0.07, 0.314, 0.193),
                        (0.21, 0.366, 0.234),
                        (0.31, 0.218, 0.166),
                    ],
                ),
                Mat4::IDENTITY,
                0.014,
                INK,
            );
            for i in 0..5 {
                let t = i as f32;
                let w = 0.217 + 0.033 * t;
                f.lit(
                    Solid::loft(
                        10,
                        &[
                            (-0.241, w - 0.023, 0.182),
                            (-0.173, w, 0.222),
                            (-0.134, w - 0.021, 0.201),
                        ],
                    ),
                    at(0., 0.107 * t, 0.),
                    0.009,
                    if i % 2 == 1 {
                        if fish { IVORY } else { SHELL }
                    } else if fish {
                        SEA
                    } else {
                        RUST
                    },
                );
            }
            core(f, at(0., 0.059, 0.235), 0.098);
        });
        for (i, d) in [-1., 1.].into_iter().enumerate() {
            parts[shoulder + i] = k.piece(|f| {
                f.lit(
                    Solid::gem(10, 0.204, 0.138, 0.212),
                    Mat4::IDENTITY,
                    0.019,
                    if fish { IVORY } else { SHELL },
                );
                for j in 0..4 {
                    let s = j as f32;
                    let base = at(0.082 * d, 0.02, 0.136 - 0.086 * s)
                        * turn(-15. * s, 0., -d * (46. + s * 8.));
                    if fish {
                        spine(f, base, 0.31 + 0.058 * s, RUST);
                    } else {
                        f.lit(
                            Solid::gem(7, 0.092, 0.168, 0.091),
                            base * at(0., 0.083, 0.),
                            0.009,
                            if j == 0 { GOLD } else { RUST },
                        );
                    }
                }
            });
        }
        parts[tail] = k.piece(|f| {
            for i in 0..4 {
                let t = i as f32;
                f.lit(
                    Solid::gem(7, 0.211 - t * 0.018, 0.089, 0.127),
                    at(0., -0.046 - 0.081 * t, -0.089 - 0.043 * t),
                    0.009,
                    if fish { SEA } else { RUST },
                );
            }
        });
        if !fish {
            parts[bodies::sentinel::BLADE] = k.piece(|f| {
                f.lit(
                    Solid::loft(8, &[(-0.32, 0.043, 0.044), (0.66, 0.067, 0.063)]),
                    Mat4::IDENTITY,
                    0.005,
                    GOLD,
                );
                f.lit(
                    Solid::gem(10, 0.177, 0.225, 0.156),
                    at(0., 0.61, 0.),
                    0.012,
                    RUST,
                );
                for d in [-1., 1.] {
                    let base = turn(0., if d < 0. { 180. } else { 0. }, 0.);
                    f.lit(
                        Solid::blade(&[
                            (0.59, 0.024, 0.137, 0.097),
                            (0.81, 0.132, 0.268, 0.139),
                            (1.014, 0.127, 0.207, 0.088),
                            (1.15, 0.028, 0.059, 0.024),
                        ]),
                        base,
                        0.01,
                        RUST,
                    );
                    f.glow(
                        Solid::blade(&[
                            (0.81, 0.076, 0.142, 0.047),
                            (0.96, 0.081, 0.146, 0.056),
                            (1.15, 0.032, 0.056, 0.022),
                        ]),
                        base,
                        0.004,
                    );
                }
            });
        }
        parts
    })
}
