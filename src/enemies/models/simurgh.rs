//! The Simurgh: enamelled feathers in brass sockets around a glass heart.
use super::*;
use crate::enemies::simurgh::{GUARD_RING, RING_AT, WING_PARTS, piece::*};

const LAPIS: Paint = Paint::new(0.15, 0.36, 0.60).clean();
const TEAL: Paint = Paint::new(0.16, 0.56, 0.60).clean();
const COPPER: Paint = Paint::new(0.78, 0.43, 0.22).clean();

/// Feather that lies flat and points to -Z: length, half of its width, thickness.
fn feather(long: f32, wide: f32, thick: f32) -> Solid {
    let mut s = Solid::blade(&[(0.0, -wide * 0.5, wide * 0.5, thick), (long * 0.35, -wide, wide * 0.9, thick), (long * 0.8, -wide * 0.8, wide * 0.5, thick * 0.7), (long, -wide * 0.2, wide * 0.02, thick * 0.35)]);
    let lie = turn(-90.0, 0.0, 0.0) * turn(0.0, 90.0, 0.0);
    s.pts.iter_mut().for_each(|p| *p = lie.transform_point3(*p));
    s
}

/// Ring that a hook can bite into, standing on a plate.
fn handle(f: &mut Forge, place: Vec3, lean: Mat4) {
    let xf = Mat4::from_translation(place) * lean;
    f.lit(Solid::arc(0.085, 0.030, 0.034, 12, 0.0, TAU), xf, 0.008, IVORY.clean());
    f.lit(Solid::block(vec3(0.045, 0.035, 0.045), vec2(0.8, 0.8)), xf * at(0.0, -0.085, 0.0), 0.010, COPPER);
}

/// What is left where its plates were, in the space of the body: sockets with broken glass and down.
pub(super) fn raw(k: &mut Kiln) -> Vec<Piece> {
    const SOOT: Paint = Paint::new(0.14, 0.15, 0.22);
    let breast = k.mirrored(|f, s| {
        let xf = at(0.26 * s, -0.36, 0.72) * turn(24.0, 30.0 * s, 0.0);
        f.lit(Solid::loft(8, &[(-0.06, 0.22, 0.30), (0.02, 0.25, 0.33), (0.05, 0.20, 0.28)]).rough(321, 0.02), xf * turn(90.0, 0.0, 0.0), 0.012, SOOT);
        torn_rim(f, xf * at(0.0, 0.0, 0.02), vec2(0.23, 0.31), 11, 0.17, 41, |n| if n % 3 == 0 { COPPER } else { GOLD });
        for (n, a) in [(0u32, 62.0), (1, 92.0), (2, 122.0)] {
            let root = xf * at(-0.20 * s, 0.0, 0.055) * turn(0.0, 0.0, -a * s);
            f.glow(Solid::block(vec3(0.020, 0.15 - 0.02 * n as f32, 0.018), vec2(0.35, 1.0)), root * at(0.0, 0.16, 0.0), 0.006);
        }
    });
    let shoulder = k.mirrored(|f, s| {
        let xf = at(0.44 * s, 0.40, 0.40) * turn(0.0, 0.0, -36.0 * s);
        f.lit(Solid::loft(9, &[(-0.05, 0.16, 0.34), (0.03, 0.19, 0.38), (0.06, 0.15, 0.33)]).rough(331, 0.02), xf, 0.012, SOOT);
        torn_rim(f, xf * at(0.0, 0.03, 0.0) * turn(-90.0, 0.0, 0.0), vec2(0.18, 0.36), 10, 0.17, 43, |n| if n % 3 == 1 { COPPER } else { GOLD });
        for (z, a) in [(-0.16, 24.0), (0.04, -30.0), (0.20, 16.0)] {
            f.glow(Solid::block(vec3(0.15, 0.018, 0.018), Vec2::ONE), xf * at(0.0, 0.065, z) * turn(0.0, a, 0.0), 0.006);
        }
        // Down that stands up around the wound.
        for n in 0..5 {
            let a = -60.0 + 30.0 * n as f32;
            f.lit(feather(0.22, 0.05, 0.012), xf * at(-0.14 * s, 0.03, 0.06 * (n as f32 - 2.0)) * turn(34.0, a, 0.0), 0.004, IVORY);
        }
    });
    vec![breast[0], breast[1], shoulder[0], shoulder[1]]
}

pub(super) fn simurgh(k: &mut Kiln) -> Vec<Piece> {
    let mut v = vec![Piece::default(); COUNT];
    let along = turn(90.0, 0.0, 0.0);
    v[BODY] = k.piece(|f| {
        // Y of a loft is the length of the bird here, from the tail to the breast.
        f.lit(Solid::loft(10, &[(-1.15, 0.16, 0.13), (-0.7, 0.40, 0.34), (0.1, 0.62, 0.56), (0.75, 0.56, 0.52), (1.1, 0.30, 0.28)]), along, 0.03, LAPIS);
        for (z, r) in [(-0.72, 0.43), (-0.12, 0.62), (0.98, 0.43)] {
            f.lit(Solid::loft(10, &[(z - 0.05, r, r * 0.9), (z + 0.05, r + 0.02, r * 0.93)]), along, 0.014, GOLD);
        }
        // Scales on the back, each row over the next.
        for row in 0..4 {
            for n in -2..=2i32 {
                if (n + row) % 2 == 0 {
                    let z = 0.72 - row as f32 * 0.36;
                    let a = n as f32 * 0.42;
                    let skin = Mat4::from_rotation_z(-a) * at(0.0, 0.50 - 0.025 * (row - 1).pow(2) as f32, z) * turn(7.0, 0.0, 0.0);
                    f.lit(feather(0.56, 0.17, 0.035), skin, 0.01, if row % 2 == 0 { TEAL } else { COPPER });
                }
            }
        }
        for s in [-1.0, 1.0] {
            f.lit(Solid::gem(8, 0.24, 0.16, 0.16), at(0.42 * s, 0.3, 0.4) * turn(0.0, 0.0, 90.0), 0.02, GOLD);
        }
    });
    let plate = k.mirrored(|f, s| {
        f.lit(Solid::loft(6, &[(-0.07, 0.24, 0.34), (0.0, 0.28, 0.40), (0.09, 0.17, 0.27)]), at(0.0, 0.0, 0.12) * turn(112.0, 0.0, 0.0), 0.02, GOLD);
        f.lit(feather(0.5, 0.15, 0.03), at(0.05 * s, -0.12, 0.28) * turn(28.0, 18.0 * s, 0.0), 0.01, IVORY);
        handle(f, RING_AT * vec3(s, 1.0, 1.0), turn(20.0, 0.0, 0.0));
    });
    (v[PLATE], v[PLATE + 1]) = (plate[0], plate[1]);
    // Guards over the roots of the wings: three scales of brass that lie on each other like the shoulder of a knight.
    let guard = k.mirrored(|f, s| {
        for n in 0..3 {
            let u = n as f32;
            let xf = at((0.02 + 0.13 * u) * s, 0.06 - 0.055 * u, 0.0) * turn(0.0, 0.0, -20.0 * u * s);
            f.lit(Solid::loft(9, &[(-0.05, 0.19, 0.40 - 0.03 * u), (0.0, 0.21, 0.43 - 0.03 * u), (0.055, 0.12, 0.31 - 0.03 * u)]), xf, 0.016, if n == 1 { COPPER } else { GOLD });
        }
        f.lit(feather(0.74, 0.13, 0.03), at(0.05 * s, 0.13, 0.10) * turn(14.0, 10.0 * s, 0.0), 0.01, IVORY);
        f.glow(Solid::gem(8, 0.06, 0.05, 0.03), at(0.05 * s, 0.12, 0.27) * turn(30.0, 0.0, 0.0), 0.008);
        handle(f, GUARD_RING * vec3(s, 1.0, 1.0), Mat4::IDENTITY);
    });
    (v[GUARD], v[GUARD + 1]) = (guard[0], guard[1]);
    v[HEART] = k.piece(|f| {
        let face = turn(25.0, 0.0, 0.0);
        f.glow(Solid::gem(10, 0.30, 0.20, 0.12), face * turn(90.0, 0.0, 0.0), 0.02);
        f.lit(Solid::arc(0.36, 0.11, 0.14, 16, 0.0, TAU), face, 0.016, COPPER);
    });
    v[NECK] = k.piece(|f| {
        f.lit(Solid::loft(8, &[(-0.12, 0.27, 0.27), (0.35, 0.19, 0.20), (0.75, 0.16, 0.17)]), along, 0.016, LAPIS);
        for n in 0..3 {
            let z = 0.08 + n as f32 * 0.24;
            f.lit(Solid::loft(8, &[(z, 0.255 - n as f32 * 0.03, 0.255 - n as f32 * 0.03), (z + 0.055, 0.25 - n as f32 * 0.03, 0.25 - n as f32 * 0.03)]), along, 0.01, GOLD);
        }
    });
    v[HEAD] = k.piece(|f| {
        f.lit(Solid::loft(8, &[(-0.26, 0.12, 0.13), (0.0, 0.25, 0.24), (0.22, 0.21, 0.18), (0.36, 0.11, 0.10)]), along, 0.016, LAPIS);
        // Hooked beak.
        f.lit(Solid::blade(&[(-0.28, 0.48, 0.50, 0.012), (-0.14, 0.30, 0.64, 0.07), (0.02, 0.26, 0.60, 0.11), (0.10, 0.24, 0.40, 0.09)]), Mat4::IDENTITY, 0.01, GOLD);
        for s in [-1.0, 1.0] {
            let eye = at(0.19 * s, 0.07, 0.17) * turn(0.0, 54.0 * s, 0.0);
            f.lit(Solid::arc(0.095, 0.04, 0.07, 12, 0.0, TAU), eye, 0.006, GOLD);
            f.glow(Solid::gem(8, 0.082, 0.08, 0.05), eye * turn(90.0, 0.0, 0.0), 0.006);
        }
        for (n, long) in [(-1.0f32, 0.66), (0.0, 0.92), (1.0, 0.66)] {
            f.lit(feather(long, 0.07, 0.016), at(0.07 * n, 0.2, -0.02) * turn(34.0, -16.0 * n, 0.0), 0.005, if n == 0.0 { COPPER } else { TEAL });
            f.glow(Solid::gem(6, 0.035, 0.05, 0.05), at(0.07 * n, 0.2, -0.02) * turn(34.0, -16.0 * n, 0.0) * at(0.0, 0.02, -long * 0.9), 0.004);
        }
    });
    for n in 0..TAILS {
        let middle = 1.0 - (n as f32 - 2.0).abs() * 0.5;
        v[TAIL + n] = k.piece(|f| {
            let long = 1.9 + 0.9 * middle;
            f.lit(feather(long, 0.19, 0.03), Mat4::IDENTITY, 0.01, if n % 2 == 0 { LAPIS } else { TEAL });
            f.lit(feather(long * 0.92, 0.035, 0.045), Mat4::IDENTITY, 0.006, GOLD);
            // The eye of a peacock.
            f.lit(Solid::gem(8, 0.15, 0.045, 0.045), at(0.0, 0.0, -long * 0.78), 0.012, COPPER);
            f.glow(Solid::gem(8, 0.075, 0.065, 0.065), at(0.0, 0.0, -long * 0.78), 0.006);
        });
    }
    for (w, s) in [1.0f32, -1.0].into_iter().enumerate() {
        for n in 0..3 {
            let long = WING_PARTS[n];
            v[WING + w * 3 + n] = k.piece(|f| {
                let r = 0.13 - 0.03 * n as f32;
                // The arm, and a joint at its root.
                f.lit(Solid::loft(7, &[(0.0, r, r), (long * 0.6, r * 0.85, r * 0.8), (long, r * 0.5, r * 0.5)]), turn(0.0, 0.0, -90.0 * s), 0.014, GOLD);
                f.lit(Solid::gem(8, r * 1.7, r * 1.1, r * 1.1), turn(90.0, 0.0, 0.0), 0.014, COPPER);
                let count = [4, 5, 6][n];
                for i in 0..count {
                    let u = (i as f32 + 0.5) / count as f32;
                    // The fingers at the tip spread like those of an eagle.
                    let fan = if n == 2 { -s * (8.0 + 62.0 * u * u) } else { -s * 6.0 * u };
                    let reach = [1.15 + 0.25 * u, 1.5 + 0.2 * u, 1.75 - 0.35 * u][n];
                    let place = at(long * u * s, -0.03 - 0.012 * (i % 2) as f32, 0.0) * turn(4.0, fan, 0.0);
                    f.lit(feather(reach, 0.24 - 0.02 * n as f32, 0.022), place, 0.008, if i % 2 == 0 { LAPIS } else { TEAL });
                    f.lit(feather(reach * 0.5, 0.20, 0.022), place * at(0.0, 0.05, 0.02), 0.008, if (i + n) % 2 == 0 { COPPER } else { IVORY.clean() });
                }
            });
        }
    }
    let talon = k.mirrored(|f, _| {
        f.lit(Solid::loft(6, &[(-0.5, 0.05, 0.05), (0.0, 0.10, 0.10)]), Mat4::IDENTITY, 0.01, GOLD);
        for a in [-28.0, 0.0, 28.0, 180.0] {
            f.lit(Solid::blade(&[(0.0, -0.05, 0.05, 0.04), (0.2, -0.06, 0.03, 0.03), (0.38, -0.14, -0.11, 0.008)]), at(0.0, -0.5, 0.0) * turn(0.0, a, 0.0) * turn(104.0, 0.0, 0.0), 0.006, DARK);
        }
    });
    (v[TALON], v[TALON + 1]) = (talon[0], talon[1]);
    v
}
