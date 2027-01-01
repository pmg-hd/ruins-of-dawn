//! Avian clockwork for the observatory. Keep the original joints, attack
//! silhouettes and warning colours, including while an automaton breaks up.
use super::*;

const LAPIS: Paint = Paint::new(0.19, 0.42, 0.59).clean();
const COPPER: Paint = Paint::new(0.72, 0.42, 0.23).clean();

pub(super) fn wardens(k: &mut Kiln, base: &[Piece], bow: &[Piece]) -> [Vec<Piece>; 2] {
    [false, true].map(|hawk| {
        let (mut pieces, head, shoulder, torso) = if hawk {
            use bodies::archer::*;
            (bow.to_vec(), HEAD, PAULDRON, TORSO)
        } else {
            use bodies::sentinel::*;
            (base.to_vec(), HEAD, PAULDRON, TORSO)
        };
        pieces[head] = k.piece(|f| {
            let enamel = if hawk { LAPIS } else { COPPER };
            let crest = if hawk { 0.38 } else { 0.23 };
            f.lit(
                Solid::loft(
                    8,
                    &[
                        (-0.16, 0.083, 0.12),
                        (0.04, 0.18, 0.16),
                        (0.17, 0.16, 0.14),
                        (0.24, 0.065, 0.08),
                    ],
                ),
                Mat4::IDENTITY,
                0.018,
                enamel,
            );
            // A hooked beak below a visor. Glowing eyes on the flanks
            // remain readable as the body pivots to aim.
            f.lit(
                Solid::blade(&[
                    (-0.2, 0.27, 0.29, 0.009),
                    (-0.07, 0.09, 0.34, 0.081),
                    (0.09, 0.08, 0.21, 0.105),
                ]),
                Mat4::IDENTITY,
                0.008,
                GOLD,
            );
            for s in [-1., 1.] {
                let eye = at(0.113 * s, 0.068, 0.13) * turn(0., 36. * s, 0.);
                f.lit(Solid::arc(0.064, 0.03, 0.05, 10, 0., TAU), eye, 0.005, GOLD);
                f.glow(Solid::gem(8, 0.056, 0.064, 0.046), eye, 0.004);
                f.lit(
                    Solid::blade(&[
                        (-0.06, -0.055, 0.07, 0.042),
                        (0.09, -0.17, 0.014, 0.056),
                        (crest, -0.36, -0.32, 0.009),
                    ]),
                    at(s * 0.116, 0.129, 0.113) * turn(0., 0., -s * 21.),
                    0.006,
                    IVORY,
                );
            }
            if !hawk {
                f.lit(
                    Solid::arc(0.35, 0.046, 0.059, 20, -1.95, 1.95),
                    at(0., 0.035, -0.19),
                    0.008,
                    GOLD,
                );
                for i in -3..=3 {
                    let xf =
                        at(0., 0.035, -0.19) * turn(0., 0., i as f32 * 32.) * at(0., 0.368, 0.);
                    f.lit(Solid::gem(4, 0.038, 0.072, 0.035), xf, 0.005, COPPER);
                }
            }
        });
        pieces[torso] = k.piece(|f| {
            let r = if hawk { 0.26 } else { 0.34 };
            f.lit(
                Solid::loft(
                    8,
                    &[
                        (-0.33, 0.09, 0.1),
                        (-0.11, r * 0.69, 0.16),
                        (0.12, r, 0.21),
                        (0.24, r * 0.87, 0.17),
                        (0.3, 0.153, 0.12),
                    ],
                ),
                Mat4::IDENTITY,
                0.018,
                LAPIS,
            );
            let plate = at(0., 0.032, 0.205) * turn(-8., 0., 0.);
            core(f, plate, 0.103);
            for i in 0..10 {
                let xf = plate * turn(0., 0., i as f32 * 36.) * at(0., 0.171, -0.036);
                f.lit(Solid::gem(4, 0.025, 0.057, 0.026), xf, 0.005, GOLD);
            }
        });
        let wings = k.mirrored(|f, s| {
            f.lit(
                Solid::loft(
                    6,
                    &[
                        (-0.127, 0.11, 0.1),
                        (0.061, 0.16, 0.171),
                        (0.134, 0.085, 0.13),
                    ],
                ),
                Mat4::IDENTITY,
                0.014,
                GOLD,
            );
            for i in 0..4 {
                let x = i as f32;
                let length = if hawk {
                    0.68 - x * 0.072
                } else {
                    0.42 - x * 0.046
                };
                let tilt = at(
                    s * (0.061 + 0.019 * x),
                    0.061 - x * 0.047,
                    -0.084 + x * 0.048,
                ) * turn(-24., 16. * s, -s * (51. + 17. * x));
                f.lit(
                    Solid::blade(&[
                        (-0.071, -0.04, 0.062, 0.026),
                        (0.17, -0.125, 0.068, 0.035),
                        (length, -0.26, -0.222, 0.008),
                    ]),
                    tilt,
                    0.006,
                    if i % 2 == 0 { IVORY } else { LAPIS },
                );
            }
        });
        pieces[shoulder..shoulder + 2].copy_from_slice(&wings);
        pieces
    })
}
