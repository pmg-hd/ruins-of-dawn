//! The mantis of the crown. It moves on the bones of the Colossus: the
//! forearms are folded sickles, the chest plates are wing cases, and the
//! motes that turn behind it are seeds caught in its silk.
use super::*;
use big::*;
const LEAF: Paint = Paint::new(0.3, 0.6, 0.24).clean();
const PALE: Paint = Paint::new(0.76, 0.84, 0.44).clean();
const ROSE: Paint = Paint::new(0.93, 0.42, 0.44).clean();
const CHITIN: Paint = Paint::new(0.13, 0.25, 0.2).clean();

pub(super) fn mantis(k: &mut Kiln) -> Vec<Piece> {
    let mut v = vec![Piece::default(); COUNT];
    v[PELVIS] = k.piece(|f| {
        f.lit(Solid::loft(10, &[(-0.5, 0.34, 0.4), (0., 0.66, 0.62), (0.5, 0.5, 0.48)]), Mat4::IDENTITY, 0.06, LEAF);
        // The abdomen trails behind in overlapping rings.
        for n in 0..6 {
            let t = n as f32 / 5.;
            let r = 0.84 - 0.46 * t * t + 0.16 * (t * PI).sin();
            f.lit(
                Solid::loft(12, &[(-0.4, r * 0.84, r * 0.72), (0.1, r, r * 0.86), (0.36, r * 0.9, r * 0.76)]),
                at(0., 0.12 + 0.24 * t, -0.7 - 0.62 * n as f32) * turn(-84. - 9. * t, 0., 0.),
                0.05,
                if n % 2 == 0 { LEAF } else { PALE },
            );
        }
        // Two more pairs of legs that only brush the ground.
        for s in [-1., 1.] {
            for z in [-0.9, -2.1] {
                f.lit(Solid::loft(6, &[(0., 0.13, 0.13), (1.5, 0.08, 0.08)]), at(0.5 * s, 0., z) * turn(0., 0., -62. * s), 0.02, CHITIN);
                f.lit(Solid::loft(6, &[(0., 0.08, 0.08), (2.9, 0.03, 0.03)]), at(1.86 * s, 0.7, z) * turn(8., 0., -160. * s), 0.02, LEAF);
            }
        }
    });
    v[SPINE] = k.piece(|f| {
        f.lit(Solid::loft(10, &[(-1., 0.44, 0.42), (-0.3, 0.52, 0.48), (0.5, 0.78, 0.6), (1.1, 0.5, 0.44)]), at(0., 0.1, -0.1), 0.07, LEAF);
        f.lit(Solid::blade(&[(-0.9, -0.14, 0.14, 0.1), (0.2, -0.24, 0.24, 0.12), (1.1, -0.08, 0.08, 0.05)]), at(0., 0.1, -0.62), 0.03, PALE);
        for s in [-1., 1.] {
            for n in 0..5 {
                f.lit(Solid::blade(&[(0., -0.06, 0.06, 0.05), (0.28, -0.02, 0.03, 0.01)]), at(0.52 * s, -0.5 + 0.34 * n as f32, -0.24) * turn(0., 0., -72. * s), 0.01, ROSE);
            }
        }
    });
    let plate = k.mirrored(|f, s| {
        // Folded wing case with veins. They fly apart when the hook pulls.
        f.lit(Solid::blade(&[(-1.1, -0.1, 0.16, 0.05), (-0.3, -0.4, 0.42, 0.1), (0.5, -0.42, 0.44, 0.1), (1., -0.12, 0.2, 0.04)]), at(0.04 * s, -0.1, 0.) * turn(-6., 0., 7. * s), 0.035, PALE);
        for x in [-0.2, 0., 0.2] {
            f.lit(Solid::blade(&[(-0.8, -0.02, 0.02, 0.02), (0.6, -0.02, 0.02, 0.02)]), at(0.04 * s + x, -0.1, 0.12) * turn(-6., 0., 7. * s + x * 20.), 0.008, LEAF);
        }
        f.lit(Solid::gem(9, 0.17, 0.17, 0.05), at(0.06 * s, 0.24, 0.13) * turn(90., 0., 0.), 0.02, ROSE);
        f.lit(Solid::gem(9, 0.08, 0.08, 0.06), at(0.06 * s, 0.24, 0.16) * turn(90., 0., 0.), 0.01, CHITIN);
    });
    v[HEART] = k.piece(|f| {
        f.glow(Solid::gem(8, 0.42, 0.34, 0.2), turn(90., 0., 0.), 0.05);
        f.glow(Solid::gem(4, 0.2, 0.62, 0.62), Mat4::IDENTITY, 0.03);
    });
    v[HEAD] = k.piece(|f| {
        // A wide triangle with an eye at each end.
        f.lit(Solid::loft(9, &[(-0.72, 0.1, 0.1), (-0.3, 0.3, 0.24), (0.16, 0.74, 0.32), (0.36, 0.6, 0.24), (0.46, 0.2, 0.1)]), at(0., 0.1, 0.24) * turn(14., 0., 0.), 0.05, LEAF);
        f.lit(Solid::blade(&[(-0.5, -0.05, 0.05, 0.05), (0.3, -0.16, 0.16, 0.07)]), at(0., 0.04, 0.54) * turn(8., 0., 0.), 0.02, PALE);
        for s in [-1., 1.] {
            f.lit(Solid::gem(10, 0.31, 0.42, 0.34), at(0.68 * s, 0.34, 0.3) * turn(0., 0., -24. * s), 0.03, CHITIN);
            f.glow(Solid::gem(8, 0.1, 0.16, 0.08), at(0.74 * s, 0.34, 0.58) * turn(0., 20. * s, -24. * s), 0.012);
            f.lit(Solid::blade(&[(0., -0.05, 0.05, 0.04), (0.34, -0.02, 0.05, 0.015)]), at(0.15 * s, -0.5, 0.42) * turn(160., 0., 16. * s), 0.01, ROSE);
            for n in 0..6 {
                let t = n as f32 / 5.;
                f.lit(Solid::loft(5, &[(0., 0.034, 0.034), (0.36, 0.026, 0.026)]), at(s * (0.2 + 0.5 * t + 0.3 * t * t), 0.5 + 1.1 * t - 0.3 * t * t, 0.3 + 0.35 * t) * turn(16., 0., -s * (28. + 26. * t)), 0.006, CHITIN);
            }
        }
    });
    v[HALO] = k.piece(|f| {
        for n in 0..9 {
            let a = n as f32 * TAU / 9.;
            let r = 1.3 + 0.34 * (n % 3) as f32;
            f.glow(Solid::gem(5, 0.045, 0.09, 0.045), Mat4::from_rotation_z(-a) * at(0., r, 0.), 0.008);
        }
    });
    let pauldron = k.mirrored(|f, s| {
        f.lit(Solid::loft(9, &[(-0.4, 0.28, 0.3), (0.02, 0.5, 0.5), (0.34, 0.3, 0.32)]), turn(0., 0., -20. * s), 0.05, LEAF);
        for n in 0..3 {
            f.lit(Solid::blade(&[(0., -0.14, 0.14, 0.05), (0.5, -0.1, 0.16, 0.04), (0.86, 0.02, 0.06, 0.01)]), at(0.2 * s, 0.14, 0.24 - 0.26 * n as f32) * turn(0., 0., -s * (52. + 9. * n as f32)), 0.016, if n == 1 { ROSE } else { PALE });
        }
    });
    let upper = k.mirrored(|f, _| {
        f.lit(Solid::loft(8, &[(-0.86, 0.16, 0.16), (0., 0.27, 0.3), (0.86, 0.17, 0.17)]), Mat4::IDENTITY, 0.04, LEAF);
    });
    let fore = k.mirrored(|f, _| {
        f.lit(Solid::loft(8, &[(-0.9, 0.2, 0.24), (-0.2, 0.3, 0.42), (0.86, 0.15, 0.17)]), Mat4::IDENTITY, 0.04, PALE);
        // Spines along the inside.
        for n in 0..6 {
            f.lit(Solid::blade(&[(0., -0.07, 0.07, 0.05), (0.42, 0., 0.03, 0.01)]), at(0., -0.66 + 0.25 * n as f32, 0.3) * turn(78., 0., 0.), 0.01, CHITIN);
        }
    });
    let hand = k.mirrored(|f, s| {
        // The sickle closes over the point where the blow lands.
        f.lit(Solid::gem(8, 0.3, 0.3, 0.3), Mat4::IDENTITY, 0.04, LEAF);
        for n in 0..6 {
            let t = n as f32 / 5.;
            let w = 0.34 * (1. - t) + 0.05;
            f.lit(
                Solid::blade(&[(0., -w, w * 0.5, 0.11 * (1. - t) + 0.03), (0.5, -w * 0.82, w * 0.36, 0.09 * (1. - t) + 0.02)]),
                at(0.04 * s, -0.1 - 0.36 * n as f32 + 0.05 * t, 0.2 + 1.1 * t * t) * turn(188. - 42. * t, 0., 0.),
                0.02,
                if n < 2 { LEAF } else { ROSE },
            );
        }
    });
    let thigh = k.mirrored(|f, _| {
        f.lit(Solid::loft(8, &[(-0.5, 0.17, 0.18), (0.1, 0.32, 0.34), (0.5, 0.22, 0.24)]), Mat4::IDENTITY, 0.04, LEAF);
    });
    let foot = k.mirrored(|f, s| {
        f.lit(Solid::loft(7, &[(-0.1, 0.13, 0.14), (0.9, 0.17, 0.18), (1.2, 0.2, 0.2)]), Mat4::IDENTITY, 0.03, PALE);
        for a in [-38., 0., 38.] {
            f.lit(Solid::blade(&[(0., -0.1, 0.1, 0.1), (0.62, -0.06, 0.06, 0.06), (0.95, -0.02, 0.02, 0.015)]), at(0., -0.36, 0.05) * turn(0., a + 4. * s, 0.) * turn(84., 0., 0.), 0.02, CHITIN);
        }
    });
    let weak = k.piece(|f| {
        f.glow(Solid::gem(8, 0.33, 0.24, 0.14), turn(90., 0., 0.), 0.035);
        f.lit(Solid::arc(0.36, 0.05, 0.12, 8, 0., TAU), Mat4::IDENTITY, 0.012, CHITIN);
    });
    let wrist = k.piece(|f| {
        f.glow(Solid::loft(8, &[(-0.16, 0.34, 0.34), (0., 0.44, 0.44), (0.16, 0.34, 0.34)]), Mat4::IDENTITY, 0.04);
    });
    for s in 0..2 {
        (v[PLATE + s], v[PAULDRON + s], v[UPPER + s], v[FORE + s]) = (plate[s], pauldron[s], upper[s], fore[s]);
        (v[HAND + s], v[THIGH + s], v[FOOT + s], v[WRIST + s]) = (hand[s], thigh[s], foot[s], wrist);
    }
    (v[CORE], v[CORE + 1], v[CORE + 2]) = (weak, weak, weak);
    v
}
