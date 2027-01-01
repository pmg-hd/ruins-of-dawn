//! Polychrome animal terminals. The same three pigments identify urns,
//! the pins of the weighing frame, and the eclipse dials above it.
use super::super::shapes::Buf;
use super::{carving::*, *};
const ENAMEL: [Vec3; 3] = [CLAY, LAPIS, JADE];

pub(super) fn mask(b: &mut Builder, p: Vec3) {
    let at = |x: f32, y: f32, z: f32| p - X * z + Y * y + Z * x;
    let mut enamel = Buf {
        tint: INK,
        ..Default::default()
    };
    enamel.tube(
        &[at(0., 1.04, 0.07), at(0., 0.61, 0.54), at(0., 0.14, 1.23)],
        0.761,
        0.31,
        9,
    );
    enamel.tube(&[at(0., 0.39, 0.06), at(0., -0.28, 1.1)], 0.64, 0.26, 8);
    let mut gilding = Buf::default();
    for k in [-1., 1.] {
        enamel.tint = INK;
        enamel.tube(
            &[
                at(0.52 * k, 1.19, 0.39),
                at(0.65 * k, 1.88, 0.37),
                at(0.86 * k, 2.84, 0.43),
            ],
            0.33,
            0.034,
            7,
        );
        gilding.tube(
            &[at(0.48 * k, 1.67, 0.56), at(0.83 * k, 2.72, 0.52)],
            0.069,
            0.023,
            6,
        );
        gilding.tube(
            &[
                at(0.17 * k, 0.94, 1.),
                at(0.45 * k, 1.31, 0.79),
                at(0.82 * k, 1.46, 0.39),
            ],
            0.072,
            0.042,
            6,
        );
        stud(b, at(0.384 * k, 0.97, 0.916), -X, 0.154);
        enamel.tint = JADE;
        enamel.tube(
            &[at(0.49 * k, 0.73, 0.81), at(0.79 * k, 1.13, 0.64)],
            0.065,
            0.048,
            6,
        );
        stonework(
            b,
            at(k * 0.825, 1.1, 0.32),
            -X,
            vec3(0.133, 1.72, 0.19),
            0.084,
            Mat::Cloth,
            LAPIS,
        );
    }
    b.mesh_hull(&enamel, Surface::Stone);
    b.buf(Mat::Cloth, p).append(&enamel, Mat4::IDENTITY);
    b.buf(Mat::Gold, p).append(&gilding, Mat4::IDENTITY);
    ring(b, at(0., 0., 1.24), -X, 0.193, 0.047, Mat::Gold);
    ring(b, at(0., 1.76, 0.54), -X, 0.34, 0.072, Mat::Gold);
    stud(b, at(0., 1.76, 0.53), -X, 0.23);
}

pub(super) fn jar(m: &mut Model, k: usize) {
    let cap = Frame3::at(Y * 1.417);
    let lid = buf(m, Mat::Gold);
    lid.lathe(
        cap,
        &[
            (0.28, 0.),
            (0.36, 0.063),
            (0.38, 0.12),
            (0.23, 0.24),
            (0., 0.269),
        ],
        12,
        true,
    );
    lid.lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.476, 0.62), (0.49, 0.671), (0.476, 0.68)],
        16,
        false,
    );
    for side in [-1., 1.] {
        let rim = X * side;
        lid.tube(
            &[
                rim * 0.21 + Y * 1.19,
                rim * 0.71 + Y * 1.23,
                rim * 0.74 + Y * 0.84,
                rim * 0.393 + Y * 0.61,
            ],
            0.082,
            0.046,
            8,
        );
    }
    for j in 0..12 {
        let d = yaw_dir(j as f32 * PI / 6.);
        let t = Y.cross(d);
        let toe = d * 0.36 + Y * 0.23;
        lid.tube(
            &[toe - t * 0.064, d * 0.468 + Y * 0.59, toe + t * 0.064],
            0.027,
            0.024,
            5,
        );
    }
    let g = buf(m, Mat::Cloth);
    g.tint = ENAMEL[(k + 1) % 3];
    g.lathe(
        cap,
        &[(0.13, 0.26), (0.194, 0.38), (0.124, 0.46), (0., 0.49)],
        8,
        true,
    );
    g.tint = INK;
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.53, 0.926), (0.53, 0.974), (0.454, 1.044)],
        16,
        true,
    );
}

pub(super) fn lid(m: &mut Model, k: usize, h: f32) {
    let tint = ENAMEL[k];
    let at = Frame3::at(Vec3::ZERO);
    let stone = buf(m, Mat::Marble);
    stone.lathe(
        at,
        &[
            (1.19, h + 0.17),
            (1.09, h + 0.32),
            (0.57, h + 0.46),
            (0., h + 0.51),
        ],
        18,
        true,
    );
    let g = buf(m, Mat::Cloth);
    g.tint = tint;
    g.lathe(
        at,
        &[(1.619, 0.043), (1.642, 0.128), (1.651, 0.159)],
        16,
        true,
    );
    g.tint = INK;
    g.lathe(
        at,
        &[(1.56, h - 0.022), (1.504, h + 0.086), (1.41, h + 0.189)],
        16,
        false,
    );
    for sign in [-1., 1.] {
        let p = vec3(sign, 0., 0.);
        let arc = (0..=15)
            .map(|j| {
                let t = 2. * PI * j as f32 / 15.;
                p + Y * (h + 0.49) + (X * t.cos() + Y * t.sin()) * 0.211
            })
            .collect::<Vec<_>>();
        buf(m, Mat::Gold).tube(&arc, 0.066, 0.066, 6);
    }
    for i in 0..16 {
        let d = yaw_dir(i as f32 * PI / 8.);
        let side = Y.cross(d);
        let p = d * 1.434 + Y * (h + 0.19);
        buf(m, Mat::Gold).tube(
            &[p - side * 0.09, d * 1.584 + Y * h, p + side * 0.09],
            0.046,
            0.041,
            7,
        );
    }
}

pub(super) fn sanctum(b: &mut Builder) {
    for x in [-8.91, 8.91] {
        let norm = if x < 0. { X } else { -X };
        frieze(b, vec3(x, 9.24, 61.37), norm, 6.61, 128);
        frieze(b, vec3(x, 9.47, 68.07), norm, 5.04, 539);
    }
    for i in 0..2 {
        let p = vec3(0., 9.94, 64.23 + i as f32 * 6.);
        for k in [-1., 1.] {
            let a = p + X * k * 2.83;
            art::standard(b, a, -Z, 4.96, 0.71, if i == 0 { JADE } else { CLAY });
        }
        disk(b, p, -Z, 0.83);
    }
    let first = vec3(8.91, 7.28, 57.61);
    disk(b, first, -X, 1.04);
    for k in [-1., 1.] {
        let p = vec3(72. + k * 10.17, 3., 67.);
        terraces::papyrus(b, p, 10.37, 1.11, LAPIS);
        lotus::flower(b, p + Y * 10.41, X * k, 2.21, PLUM);
        sunrise::brazier(b, p + Z * 3.44);
        let n = -Z;
        art::standard(b, vec3(72. + k * 8.53, 14., 77.81), n, 6.82, 1.41, PLUM);
        art::standard(b, vec3(36. + k * 10.11, 9.63, 45.94), n, 6.41, 1.28, LAPIS);
        caravan::drift(b, p - Z * 2.92, 3.42, 4.74, 444);
    }
    for k in 0..3 {
        let pin = scales::tread(k);
        let c = pin + Z * 3.3 + Y * 9.;
        let color = ENAMEL[k];
        ring(b, c, -Z, 1.14, 0.22, Mat::Gold);
        let axis = Frame3 {
            at: c + Z * 0.17,
            rot: Quat::from_rotation_x(-PI * 0.5),
        };
        let g = b.buf(Mat::Cloth, c);
        g.tint = color;
        g.cylinder(axis, 0.98, 0.94, 0.65, 14);
        g.tint = Vec3::ONE;
        for j in 0..=k {
            stud(
                b,
                c + X * (j as f32 - 0.5 * k as f32) * 0.44 - Z * 0.53,
                -Z,
                0.209,
            );
        }
        for k in [-1., 1.] {
            let a = pin + X * 1.21 * k + Y * 0.052;
            rod(b, a - Z * 1.46, a + Z * 1.39, 0.064, BRASS);
        }
    }
    frieze(b, vec3(72., 14.21, 77.87), -Z, 22.04, 467);
}
