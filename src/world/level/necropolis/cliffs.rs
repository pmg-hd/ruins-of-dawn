//! The wadi was cut through softer bands of sandstone. Beds continue
//! around the corners but the harder ribs project into the channel.
use super::super::shapes::{Buf, box_uv};
use super::{carving::*, *};
use crate::world::terrain::hash;

pub(super) fn strata(
    b: &mut Builder,
    a: Vec3,
    n: Vec3,
    length: f32,
    h: f32,
    relief: f32,
    seed: i32,
) {
    // a is the centre of the toe. The backing wall closes both ends.
    let cols = (length / 1.47).ceil() as i32;
    let side = Y.cross(n);
    let profile = [
        (0., 0.61),
        (0.064, 0.46),
        (0.174, 0.27),
        (0.208, 0.51),
        (0.298, 0.47),
        (0.313, 0.24),
        (0.55, 0.23),
        (0.585, 0.47),
        (0.698, 0.38),
        (0.73, 0.07),
        (0.97, 0.32),
        (1., -0.36),
    ];
    let point = |i: i32, j: usize| {
        let (t, rel) = profile[j];
        let u = i as f32 / cols as f32 - 0.5;
        let f = |k| hash(i, seed, k) - 0.5;
        let edge = i == 0 || i == cols;
        let offset = if edge {
            0.
        } else {
            f(52) * 0.71 + 0.34 * f(j as i32) + 0.39 * (t * 7. + i as f32).sin()
        };
        let x = length * u + offset;
        let dy = (x * 0.26 + seed as f32).sin() * 0.39 + f(48) * 0.27 + 0.094 * f(j as i32 + 9);
        let mark = if j > 9 { f(41) * h * 0.163 + 1.94 } else { 0. };
        let depth = if edge {
            -0.21
        } else {
            rel + 0.373 + f(55) * 0.58 + f(j as i32 + 71) * 0.19
        };
        a + side * x + Y * (h * t + dy + mark) + n * (relief * depth)
    };
    let mut face = Buf::default();
    for i in 0..cols {
        for j in 0..profile.len() - 1 {
            let p = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let tone = match j {
                0 | 2 | 4 | 6 | 9 => vec3(0.75, 0.62, 0.54),
                1 | 5 => vec3(0.94, 0.85, 0.88),
                _ => vec3(1., 1.14, 1.23),
            };
            let shade = 0.9 + hash(i, j as i32, seed) * 0.14;
            for tri in [[0, 1, 2], [0, 2, 3]] {
                let [u, v, w] = tri.map(|k| p[k]);
                let norm = (v - u).cross(w - u).normalize_or(n);
                let ids = tri.map(|k| {
                    face.vert(
                        p[k],
                        norm,
                        box_uv(p[k], norm, 4.32),
                        tone * shade * if k < 2 { 0.77 } else { 1. },
                        0.,
                    )
                });
                face.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
    b.mesh_hull(&face, Surface::Stone);
    b.buf(Mat::Rock, a).append(&face, Mat4::IDENTITY);
}
pub(super) fn wadi(b: &mut Builder) {
    for (i, (a, n, l, h, r)) in [
        (vec3(-26.4, -4.41, 26.), Z, 21., 11.42, 1.16),
        (vec3(-31.5, -4.82, 41.), -Z, 34., 10.61, 1.36),
        (vec3(-49., -8.26, 17.3), X, 47.3, 12.12, 0.63),
        (vec3(-37., -8.48, 9.38), -X, 32.6, 16.23, 1.21),
        (vec3(-37., -4.71, -20.23), -X, 28.32, 15.43, 1.79),
        (vec3(-63.5, -4.02, -34.), Z, 53.6, 17.41, 2.38),
        (vec3(-90., -4.17, -20.87), X, 27.85, 19.24, 2.13),
        (vec3(-60.58, -4.17, -7.), -Z, 23.77, 13.65, 2.02),
        (vec3(-84., -4.5, 18.24), X, 47.5, 23.11, 1.81),
        (vec3(-72., -4.32, 18.1), -X, 47.4, 18.54, 0.58),
    ]
    .into_iter()
    .enumerate()
    {
        strata(b, a, n, l, h, r, 700 + i as i32);
    }

    // Projecting stacks of rock provide a skyline from the foot of the ravine.
    for (i, (p, r)) in [
        (vec3(-47.12, 1.2, 32.4), vec3(3.28, 12.4, 4.26)),
        (vec3(-38.55, 3.1, 39.1), vec3(6.12, 8.8, 3.3)),
        (vec3(-34., 4.1, 3.8), vec3(3.54, 9.68, 7.3)),
        (vec3(-53.33, 3.4, 14.9), vec3(4.01, 9.04, 5.51)),
        (vec3(-86., 5.87, 28.8), vec3(4.16, 16.68, 7.83)),
        (vec3(-70., 3.6, 8.8), vec3(3.45, 12.41, 6.42)),
        (vec3(-55.41, 4.81, -36.54), vec3(7.91, 15.34, 4.77)),
        (vec3(-87.86, 2.3, -32.53), vec3(5.14, 15.57, 6.13)),
        (vec3(-45.46, -3.1, -30.81), vec3(4.17, 3.8, 3.18)),
        (vec3(-39.31, -2.97, -11.73), vec3(2.57, 2.31, 2.37)),
        (vec3(-69.28, -3.2, -9.84), vec3(2.95, 2.29, 2.24)),
    ]
    .into_iter()
    .enumerate()
    {
        reef(b, p, r, 420 + i as i32);
    }
    for (i, p) in [
        vec3(-46., -3., -29.14),
        vec3(-52.51, -3., -9.57),
        vec3(-67.68, -3., -10.23),
        vec3(-22.6, 0., 29.3),
        vec3(-80.86, 6., 38.94),
    ]
    .into_iter()
    .enumerate()
    {
        palm_tree(
            b,
            p,
            10.71 + hash(i as i32, 124, 41) * 5.1,
            4.96,
            455 + i as i32,
        );
        rim(b, p, 1.17, 828 + i as i32);
    }
    // Two surviving archways span the waterway. The front pier of the
    // broken middle span still has its iron tie and a fragment of cloth.
    arch(b, vec3(-43., -3., 12.94), Z, 8.62, 1., 73);
    arch(b, vec3(-43., -3., -5.93), Z, 7.33, 0.79, 37);
    arch(b, vec3(-78., 6., 25.), -Z, 9.61, 1.14, 87);
    for (i, (x, z)) in [
        (-38.81, 17.16),
        (-47.14, 6.22),
        (-38.39, 0.9),
        (-74.12, 39.1),
        (-81.82, 14.42),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, if z > 30. || x < -70. { 5.54 } else { -6.41 }, z);
        reef(b, p, vec3(1.15, 1.56, 1.76), 190 + i as i32);
        rim(b, p + Y * 0.47, 1., 601 + i as i32);
    }
    // The original sun dial still hangs between the quarry and its pulley.
    let seal = vec3(-69., 3.32, -30.82);
    let mut screen = Buf::default();
    screen.bevel_box(Frame3::at(seal), vec3(7.7, 4.86, 0.27), 0.27);
    b.mesh_hull(&screen, Surface::Stone);
    b.buf(Mat::StoneDeep, seal).append(&screen, Mat4::IDENTITY);
    for (k, r) in [2.02, 2.46, 3.81, 4.28].into_iter().enumerate() {
        ring(
            b,
            seal + Z * 0.37,
            Z,
            r,
            0.096,
            if k % 2 == 0 { Mat::Trim } else { Mat::Gold },
        );
    }
    for i in 0..18 {
        let a = PI * i as f32 / 9.;
        let d = X * a.sin() + Y * a.cos();
        let hub = seal + Z * 0.41;
        rod(
            b,
            hub + d * 2.53,
            hub + d * 3.72,
            0.103,
            if i % 2 == 0 { TURQUOISE } else { UMBER },
        );
    }
    disk(b, seal + Z * 0.39, Z, 0.84);
    for k in [-1., 1.] {
        art::standard(
            b,
            seal + X * 5.92 * k + Y * 3.79 + Z * 0.42,
            Z,
            7.32,
            0.82,
            if k < 0. { JADE } else { PLUM },
        );
    }
}

pub(super) fn rim(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    for i in 0..7 {
        let at = p + yaw_dir(hash(seed, i, 1) * 2. * PI) * (0.47 + hash(seed, i, 2) * 1.42) * r;
        super::super::craft::flora::tuft(
            b,
            at - Y * 0.11,
            r * (0.57 + hash(i, seed, 3)),
            seed + i + 21,
        );
        if i == 1 || i == 4 {
            super::super::craft::flora::orchid(b, at, r * 0.86, vec3(1., 0.46, 0.16), seed + i);
        }
    }
}

/// Segmental arch, with an independent soffit, recessed joints, and
/// a projecting keystone. The centre line stays free for a grapple.
pub(super) fn arch(b: &mut Builder, p: Vec3, n: Vec3, h: f32, w: f32, seed: i32) {
    let s = Y.cross(n);
    let spring = h - 3.34;
    for k in [-1., 1.] {
        let a = p + s * 5.97 * k;
        batter(
            b,
            a - Y * 4.18,
            n,
            vec2(0.81 * w, 1.34 * w),
            vec2(0.75 * w, 0.91 * w),
            spring + 4.31,
            Mat::StoneDeep,
            Vec3::ONE,
        );
        let f = a + Y * (spring - 0.24);
        stonework(
            b,
            f,
            n,
            vec3(1.11, 0.44, 1.16) * w,
            0.11,
            Mat::Marble,
            Vec3::ONE,
        );
        stonework(
            b,
            f + Y * 0.29,
            n,
            vec3(1.24, 0.094, 1.27) * w,
            0.051,
            Mat::Cloth,
            TURQUOISE,
        );
        art::standard(
            b,
            f + n * (w * 1.21),
            n,
            3.78,
            0.64,
            if k > 0. { UMBER } else { LAPIS },
        );
    }
    let mut m = Buf::default();
    let c = p + Y * spring;
    let half = w * 0.86;
    for i in 0..13 {
        let v = i as f32 / 13.;
        let key = i == 6;
        let depth = half + if key { 0.28 } else { 0.073 * hash(36, i, seed) };
        let step = if key { 0.16 } else { 0. };
        let curve = |a: f32, t: f32| {
            let d = (a * PI).sin();
            c + s * ((4.54 + 1.17 * t) * (a * PI).cos()) + Y * d * (2.33 + 1.09 * t + step)
        };
        let start = v + 0.0013;
        let end = v + 1. / 13. - 0.0013;
        let q = [
            curve(start, 0.),
            curve(start, 1.),
            curve(end, 1.),
            curve(end, 0.),
        ];
        m.tint = if key {
            BRASS
        } else {
            Vec3::splat(0.87 + 0.19 * hash(i, seed, 45))
        };
        let plane = |m: &mut Buf, pts: [Vec3; 4], axis: Vec3| {
            m.quad(
                pts,
                axis,
                pts.map(|p| box_uv(p, axis, 3.1)),
                [0.74, 1., 1., 0.79],
            );
        };
        for k in [-1., 1.] {
            plane(&mut m, q.map(|p| p + n * depth * k), n * k);
        }
        for j in 0..4 {
            let (a, d) = (q[j], q[(j + 1) % 4]);
            let norm = (d - a).cross(n).normalize_or(Y);
            plane(
                &mut m,
                [a + n * depth, d + n * depth, d - n * depth, a - n * depth],
                norm,
            );
        }
    }
    b.mesh_hull(&m, Surface::Stone);
    b.buf(Mat::Marble, c).append(&m, Mat4::IDENTITY);
    let seal = c + Y * 2.93 + n * (half + 0.36);
    ring(b, seal, n, 0.51, 0.09, Mat::Gold);
    stud(b, seal, n, 0.34);
}
