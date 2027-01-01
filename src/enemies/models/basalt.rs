//! The kiln guards. The bowman has a pierced furnace mask and a fan
//! of hot vanes. The hammer guard carries the split jaw of the ladle.
use super::*;
const BLACK: Paint = Paint::new(0.061, 0.091, 0.158).clean();
const BRICK: Paint = Paint::new(0.772, 0.188, 0.057);
const BLUE: Paint = Paint::new(0.028, 0.43, 0.462).clean();
const BAND: Paint = Paint::new(0.975, 0.611, 0.159).clean();
const GREY: Paint = Paint::new(0.237, 0.313, 0.391);
fn plate(f: &mut Forge, hot: bool) {
    let kiln = if hot { BRICK } else { BLUE };
    f.lit(
        Solid::loft(
            8,
            &[
                (-0.28, 0.113, 0.121),
                (-0.18, 0.201, 0.18),
                (0.04, 0.252, 0.226),
                (0.162, 0.176, 0.172),
                (0.227, 0.112, 0.116),
            ],
        ),
        Mat4::IDENTITY,
        0.013,
        BLACK,
    );
    f.lit(
        Solid::loft(
            9,
            &[
                (0.101, 0.257, 0.24),
                (0.16, 0.293, 0.262),
                (0.247, 0.164, 0.185),
                (0.32, 0.077, 0.076),
            ],
        ),
        at(0., 0., -0.027),
        0.012,
        kiln,
    );
    for s in [-1., 1.] {
        let brow = at(s * 0.103, 0.029, 0.194) * turn(0., s * 21., s * 13.);
        f.lit(
            Solid::block(vec3(0.142, 0.039, 0.056), vec2(1., 0.93)),
            brow,
            0.009,
            BAND,
        );
        f.glow(
            Solid::gem(6, 0.084, 0.036, 0.021),
            brow * at(0., -0.066, 0.026),
            0.004,
        );
        let hinge = at(s * 0.215, -0.061, 0.011) * turn(0., 0., s * 90.);
        f.lit(Solid::gem(7, 0.114, 0.061, 0.051), hinge, 0.012, GREY);
        f.glow(
            Solid::gem(7, 0.036, 0.052, 0.046),
            hinge * at(0., -0.042, 0.),
            0.004,
        );
        if hot {
            for j in 0..3 {
                let n = j as f32;
                let jet = at(s * 0.147, 0.209, 0.076 - 0.121 * n)
                    * turn(-31. * n, 0., -s * (11. + 19. * n));
                f.lit(
                    Solid::blade(&[
                        (0., 0., 0.049, 0.046),
                        (0.121, 0.043, 0.073, 0.041),
                        (0.413 - 0.047 * n, -0.123, 0.012, 0.011),
                    ]),
                    jet,
                    0.008,
                    if j == 1 { BAND } else { BRICK },
                );
            }
        } else {
            f.lit(
                Solid::blade(&[
                    (0., 0., 0.077, 0.064),
                    (0.196, 0.187, 0.086, 0.063),
                    (0.322, 0.314, 0.029, 0.037),
                    (0.397, 0.339, 0.006, 0.009),
                ]),
                at(s * 0.132, -0.146, 0.044) * turn(30., 0., -s * 72.),
                0.009,
                BLUE,
            );
        }
    }
    for i in -1..=1 {
        let n = i as f32;
        let t = at(n * 0.069, -0.156, 0.177 - n.abs() * 0.009) * turn(-14., 0., 0.);
        f.lit(
            Solid::block(vec3(0.026, 0.079, 0.034), vec2(0.78, 0.93)),
            t,
            0.009,
            GREY,
        );
        f.glow(
            Solid::block(vec3(0.009, 0.042, 0.009), vec2(1., 1.)),
            t * at(0., 0., 0.038),
            0.003,
        );
    }
}
pub(super) fn sentries(k: &mut Kiln, axe: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|hot| {
        let (mut body, head, chest, shoulder) = if hot {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, TORSO, PAULDRON)
        } else {
            use bodies::sentinel::*;
            (axe.to_vec(), HEAD, TORSO, PAULDRON)
        };
        let dye = if hot { BRICK } else { BLUE };
        body[head] = k.piece(|f| plate(f, hot));
        body[chest] = k.piece(|f| {
            f.lit(
                Solid::loft(
                    8,
                    &[
                        (-0.331, 0.201, 0.139),
                        (-0.18, 0.264, 0.198),
                        (0.081, 0.341, 0.229),
                        (0.322, 0.228, 0.178),
                    ],
                ),
                Mat4::IDENTITY,
                0.018,
                BLACK,
            );
            for j in 0..4 {
                let h = -0.228 + j as f32 * 0.126;
                f.lit(
                    Solid::loft(
                        10,
                        &[
                            (h, 0.282, 0.184),
                            (h + 0.057, 0.344, 0.249),
                            (h + 0.098, 0.302, 0.205),
                        ],
                    ),
                    Mat4::IDENTITY,
                    0.008,
                    if j == 0 { BAND } else { dye },
                );
            }
            core(f, at(0., 0.031, 0.257), 0.117);
        });
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            body[shoulder + i] = k.piece(|f| {
                for j in 0..3 {
                    let q = j as f32;
                    let t = at(q * s * 0.033, 0.051, -0.141 + q * 0.132)
                        * turn(0., 7. * s, -s * (32. + q * 11.));
                    f.lit(
                        Solid::blade(&[
                            (-0.124, 0., 0.129, 0.113),
                            (0.019, 0., 0.167, 0.125),
                            (0.17, 0.021, 0.131, 0.061),
                            (0.227, 0., 0.047, 0.028),
                        ]),
                        t,
                        0.014,
                        if j == 1 { BAND } else { dye },
                    );
                }
            });
        }
        body
    })
}
