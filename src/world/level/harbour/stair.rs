//! Back of the clock. A drum lets out the two ropes as the stair comes
//! down. The gold hull points to the salt shed on the low side. On the way
//! back the paired weights and the axle lead up to the clock.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use carver::{HONEY, INK, MINT, arch, block, light, sconce};
const Y: Vec3 = Vec3::Y;
const TOP: Vec3 = vec3(-44., 11.482, 93.239);
const R: f32 = 0.729;
pub(super) fn spool(stair: f32) -> Quat {
    let paid = 4.8 * stair * stair * (3. - 2. * stair);
    Quat::from_rotation_x(paid / R)
}
pub(super) fn leads(m: &mut Model, center: Vec3) {
    for side in [-1., 1.] {
        let drum = TOP + E * side * 1.803;
        let foot = drum.with_y(4.208) + N * R;
        let mount = foot - E * side * 0.337;
        let p = foot - center;
        let rope = part(m, Mat::Cloth, HONEY);
        rope.tube(&[p - Y * 0.144, p + Y * 6.956], 0.066, 0.061, 8);
        for i in 0..12 {
            let low = p + Y * (i as f32 * 0.583);
            let g = part(m, Mat::Trim, TEAL);
            g.tube(&[low, low + Y * 0.149], 0.077, 0.076, 7)
        }
        let cheek = part(m, Mat::Gold, BRASS);
        cheek.tube(
            &[mount - center - Y * 0.197, p - Y * 0.197, p + Y * 0.192],
            0.121,
            0.079,
            10,
        )
    }
}
fn winch(b: &mut Builder) {
    let mut m = Model::new();
    for s in [-1., 1.] {
        let p = E * s * 1.803;
        let d = E * s;
        let wheel = part(&mut m, Mat::Wood, HONEY);
        wheel.tube(&[p - d * 0.279, p + d * 0.279], R, R, 20);
        let g = part(&mut m, Mat::Trim, TEAL);
        for side in [-1., 1.] {
            let q = p + d * side * 0.286;
            ring(g, q, E, 0.864, 0.127, 24);
            for i in 0..8 {
                let angle = i as f32 * PI * 0.25;
                let n = vec3(0., angle.cos(), angle.sin());
                g.tube(&[q, q + n * 0.879], 0.101, 0.087, 7);
            }
        }
        let g = part(&mut m, Mat::Gold, BRASS);
        for i in 0..12 {
            let a = i as f32 * PI / 6.;
            g.bevel_box(
                Frame3 {
                    at: p + vec3(0., a.cos(), a.sin()) * 0.967 - d * 0.287,
                    rot: Quat::from_rotation_x(a),
                },
                vec3(0.154, 0.164, 0.11),
                0.047,
            )
        }
        let root = TOP + d * 2.369;
        block(
            b,
            Mat::Stone,
            root - Y * 0.974,
            vec3(0.246, 1.087, 1.052),
            IVORY,
        );
        girder(
            b,
            root + Y * 0.219,
            root.with_x(if s > 0. { -39.94 } else { -45.86 }) - Y * 3.16,
            0.192,
            0.204,
            Mat::Wood,
            INK,
        )
    }
    let g = part(&mut m, Mat::Wood, INK);
    g.tube(&[W * 2.736, E * 2.769], 0.303, 0.299, 12);
    ring(
        part(&mut m, Mat::Gold, BRASS),
        Vec3::ZERO,
        E,
        0.391,
        0.132,
        17,
    );
    moving(b, TOP, Motion::StairDrum, m);
}
fn undercroft(b: &mut Builder) {
    for (j, z) in [65.338, 72.479, 79.773].into_iter().enumerate() {
        let p = vec3(-44., 3.637, z);
        arch(b, p, N, 1.677, 0.443, 0.328, IVORY);
        for d in [W, E] {
            let a = p + d * 1.843;
            block(b, Mat::Tiles, a - Y * 1.795, vec3(0.162, 1.86, 0.207), TEAL);
            block(
                b,
                Mat::Stone,
                a - Y * 3.293,
                vec3(0.197, 0.374, 0.293),
                HONEY,
            );
            block(b, Mat::Stone, a, vec3(0.226, 0.108, 0.291), IVORY);
        }
        if j != 1 {
            let q = p + Y * 0.667;
            let mut seal = Buf {
                tint: INK,
                ..Default::default()
            };
            seal.tube(&[q + S * 0.102, q + N * 0.102], 0.779, 0.822, 19);
            b.buf(Mat::Trim, p).append(&seal, Mat4::IDENTITY);
            let a = q + S * 0.145;
            bells::emblem(b, a, 3, 0.911);
            let mut dial = Buf {
                tint: BRASS,
                ..Default::default()
            };
            let at = q + N * 0.152;
            ring(&mut dial, at, N, 0.612, 0.072, 18);
            dial.tube(&[at + W * 0.387, at, at + Y * 0.458], 0.054, 0.063, 6);
            b.buf(Mat::Gold, q).append(&dial, Mat4::IDENTITY);
        }
    }
    for (j, z) in [68.293, 76.166].into_iter().enumerate() {
        light(b, vec3(-45.874, 1.184, z), E, 1.176, 2.146, true);
        sconce(b, vec3(-45.873, 2.817, z + 1.918), E, 0.827);
        let p = vec3(-42.106, 1.388, z);
        let mut coil = Buf {
            tint: if j == 0 { WINE } else { MINT },
            ..Default::default()
        };
        for i in 0..5 {
            ring(&mut coil, p, W, 0.551 + 0.129 * i as f32, 0.072, 19)
        }
        cast(b, Mat::Cloth, p, &coil)
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Yard;
    undercroft(b);
    winch(b);
    // The ropes are taken up in the upper part of the guide housing.
    // Its brass lips sit just behind the drum on the stair side.
    for sign in [-1., 1.] {
        let d = E * sign;
        let a = TOP + d * 1.803 + N * R;
        block(b, Mat::Wood, a + Y * 3.165, vec3(0.264, 2.565, 0.216), INK);
        block(
            b,
            Mat::Trim,
            a + Y * 0.696,
            vec3(0.362, 0.121, 0.327),
            BRASS,
        );
    }
    block(
        b,
        Mat::Wood,
        TOP + Y * 5.85,
        vec3(2.397, 0.211, 1.047),
        IVORY,
    );
    block(
        b,
        Mat::Tiles,
        TOP + Y * 6.111,
        vec3(2.515, 0.174, 1.26),
        TEAL,
    );
    let p = vec3(-44., 3.293, 82.123);
    arch(b, p, N, 1.726, 0.445, 0.353, IVORY);
    for (j, z) in [86.307, 91.463].into_iter().enumerate() {
        let h = if j == 0 { 2.702 } else { 5.41 };
        let left = vec3(-45.971, h, z);
        let right = vec3(-40.031, h, z);
        light(b, left, E, 1.278, 2.671, true);
        light(b, right, W, 1.31, 2.381, j == 0);
        sconce(b, right - Y * 0.385 + N * 1.784, W, 0.833);
        sconce(b, left + Y * 0.143 + S * 1.817, E, 0.691)
    }
    sconce(b, vec3(-41.632, 3.552, 82.106), N, 1.036);
    lamp(
        b,
        vec3(-43.752, 7.897, 92.64),
        vec3(2.947, 1.539, 0.47),
        7.447,
    );
}
