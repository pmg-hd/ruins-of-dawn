//! A submerged processional way between the two sun discs. The
//! brightest colour on each lintel is repeated below the surface.
use super::{carving::*, *};
use crate::world::terrain::hash;
use std::f32::consts::TAU;

fn weed(b: &mut Builder, p: Vec3, h: f32, seed: i32) {
    let g = b.buf(Mat::Leaf, p);
    let first = g.verts.len();
    for j in 0..13 {
        let r = yaw_dir(TAU * hash(seed, j, 0));
        let sway = Y.cross(r);
        let foot = p + r * hash(j, seed, 79);
        let size = (0.41 + hash(j, seed, 7) * 0.61) * h;
        g.tint = vec3(0.19 + hash(j, seed, 72) * 0.54, 0.83, 0.53);
        let leaf = |u: f32, v: f32| {
            let w = (1. - v) * 0.14 + 0.061;
            foot + r * v * size * 0.22
                + Y * v * size
                + sway * ((u - 0.5) * w * 2. + 0.16 * (v * 8. + j as f32).sin())
        };
        g.surface(1, 7, leaf);
        g.surface(1, 7, |u, v| leaf(1. - u, v) + r * 0.012);
    }
    g.tint = Vec3::ONE;
    crate::world::terrain::smooth_leaf(&mut g.verts[first..]);
}

pub(super) fn swim(i: usize, t: f32, tail: bool) -> (Vec3, Quat) {
    let k = i as f32;
    let a = t * (0.31 + 0.094 * (k * 2.51).sin()) + 0.27 * k;
    let dx = 5.6 + 2.44 * (k * 3.48).cos();
    let dz = 2.4 + (k * 4.14).sin();
    let mid = vec3(
        dx * a.cos(),
        (a * 4.47).sin() * 0.43 + k * 0.29,
        dz * a.sin(),
    );
    let mut dir = Quat::from_rotation_y(dir_yaw(vec3(-dx * a.sin(), 0., dz * a.cos())))
        * Quat::from_rotation_x(-0.18 * (4.47 * a).cos());
    if tail {
        dir *= Quat::from_rotation_y(0.42 * (a * 32.).sin());
    }
    (mid, dir)
}

fn fish(b: &mut Builder, i: usize) {
    let mut body = Model::new();
    let mut fin = Model::new();
    let r = 0.54 + 0.17 * (i as f32 * 1.37).cos();
    let hue = [BRASS, TURQUOISE, CLAY, Vec3::ONE][i % 4];
    let g = buf(&mut body, Mat::Cloth);
    for (j, (a, d)) in [
        (0., 0.36),
        (0.36, 0.47),
        (0.47, 0.67),
        (0.67, 0.79),
        (0.79, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        g.tint = if j % 2 == 0 { hue } else { INK };
        g.surface(9, 4, |u, v| {
            let f = a + (d - a) * v;
            let s = (PI * f).sin().max(0.).powf(0.82);
            vec3(
                0.166 * s * (TAU * u).cos(),
                0.34 * s * (TAU * u).sin(),
                f * 1.23,
            ) * r
        });
    }
    for k in [-1., 1.] {
        let p = vec3(k * 0.095, 0.08, 0.959) * r;
        buf(&mut body, Mat::Gold).tube(&[p, p + X * k * 0.048], 0.036, 0.032, 7);
        let g = buf(&mut fin, Mat::Cloth);
        g.tint = hue;
        g.tube(
            &[Z * r * 0.12, -Z * r * 0.11, vec3(0., k * 0.21, -0.41) * r],
            0.081,
            0.021,
            6,
        );
    }
    let p = vec3(79.43, -5.1, 0.21);
    figure(b, body, p, Motion::Fish(i, false));
    figure(b, fin, p, Motion::Fish(i, true));
}

pub(super) fn build(b: &mut Builder) {
    for i in 0..9 {
        fish(b, i);
    }
    for (j, (x, z)) in [(77., 8.), (82., -8.)].into_iter().enumerate() {
        let door = vec3(x, -7.61, z);
        let n = if j == 0 { Z } else { -Z };
        for k in [-1., 1.] {
            let base = door + X * 5.36 * k;
            let pier = base + n * 2.51;
            terraces::papyrus(b, pier, 15.53, 0.91, if k > 0. { LAPIS } else { PLUM });
            let stone = base - n * 2.23;
            batter(
                b,
                stone - Y * 0.13,
                -n,
                vec2(1.26, 1.81),
                vec2(0.73, 0.86),
                13.71,
                Mat::Marble,
                Vec3::ONE,
            );
            let jewel = stone + Y * 2.11 - n * 1.82;
            ring(b, jewel, -n, 0.78, 0.092, Mat::Gold);
            stud(b, jewel, -n, 0.36);
            rod(
                b,
                jewel - X * 0.42 * k + Y * 1.17,
                jewel - X * 0.93 * k,
                0.092,
                TURQUOISE,
            );
            rod(
                b,
                jewel - X * 0.42 * k - Y * 1.17,
                jewel - X * 0.93 * k,
                0.092,
                TURQUOISE,
            );
            for d in [-1., 1.] {
                let edge = door + X * 4.59 * k + Z * d * 2.4;
                weed(b, edge, 2.07, 709 + j as i32);
                let c = vec3(x + k * 3.41, -0.33, z + d * 4.06);
                lotus::flower(b, c, -X * k, 1.08 + 0.25 * d, vec3(0.95, 0.35, 0.45));
            }
            let at = door + X * k * 6.89;
            let foot = at - n * 2.42;
            let g = b.buf(Mat::Gold, pier);
            g.tube(
                &[foot + Y * 3.96, foot + Y * 5.27, foot + Y * 6.31],
                0.26,
                0.124,
                9,
            );
            let ledge = door + X * k * 4.34;
            let mark = ledge + Y * 4.21 + Z * 1.85;
            rod(b, mark, mark - X * k * 4.19, 0.144, BRASS);
            for j in 0..4 {
                stud(
                    b,
                    mark - X * k * (j as f32 * 0.94 + 0.6) + Y * 0.31,
                    Z,
                    0.086,
                );
            }
            let crest = door + X * k * 8.1 + Y * 12.74;
            art::standard(
                b,
                crest + Z * 1.81,
                Z,
                6.31,
                1.26,
                if j == 0 { LAPIS } else { PLUM },
            );
            art::standard(b, crest - Z * 1.84, -Z, 6.51, 1.21, JADE);
        }
        for k in [-1., 1.] {
            frieze(b, door + Z * 1.83 * k + Y * 12.66, Z * k, 10.24, 355);
            for x in [-4.89, 4.89] {
                let c = door + X * x + Z * 1.87 * k + Y * 3.71;
                let mut spur = super::super::shapes::Buf::default();
                spur.tube(&[c, c - X * x * 0.1 - Y * 2.71], 0.121, 0.039, 6);
                b.mesh_hull(&spur, Surface::Stone);
                b.buf(Mat::Gold, c).append(&spur, Mat4::IDENTITY);
            }
        }
        let portal = door + Y * 15.48;
        stonework(
            b,
            portal,
            Z,
            vec3(5.67, 0.96, 2.77),
            0.17,
            Mat::Marble,
            Vec3::ONE,
        );
        let rib = door + Y * 4.39;
        for i in 0..11 {
            stonework(
                b,
                rib + X * (i as f32 - 5.) * 0.913 + Z * 1.78,
                Z,
                vec3(0.411, 0.22, 0.23),
                0.07,
                Mat::Cloth,
                if i % 2 == 0 { TURQUOISE } else { BRASS },
            );
        }
    }
    for side in [-1., 1.] {
        let x = if side < 0. { 65.41 } else { 93.23 };
        let center = vec3(x, -7.61, 0.);
        idol::jackal(b, center + X * 2.33 * side, -X * side, 0.87);
        lamp(
            b,
            center - X * 2.36 * side + Y * 4.62,
            vec3(0.94, 1.52, 1.38),
            8.62,
        );
        for i in 0..9 {
            let k = i + 554 + (side * 17.) as i32;
            let a = vec3(
                x + (hash(3, i, k) - 0.5) * 6.75,
                -7.64,
                hash(k, i, 5) * 31. - 15.5,
            );
            let h = 1.16 + hash(k, 3, i) * 3.74;
            reef(b, a, vec3(2.04, h, 1.57), k);
            weed(b, a - X * side * 1.69, 2.74, k);
            let tall = 7.41 + 1.69 * hash(k, i, 7);
            if a.z.abs() > 9.8 {
                lotus::reeds(b, a, tall, k + 379);
            }
        }
        let point = vec3(79.51 + side * 4.41, 0., 19.44);
        obelisk(b, point, 9.72, 0.81, -Z);
        cliffs::rim(b, point, 0.83, 403);
    }
    let p = vec3(81.1, -7.51, -1.73);
    for r in [3.96, 4.49, 5.27] {
        ring(b, p, Y, r, 0.074, Mat::Gold);
    }
    for i in 0..12 {
        let dir = yaw_dir(TAU * i as f32 / 12.);
        let a = p + dir * 4.02;
        rod(b, a, a + dir * 1.21, 0.078, TURQUOISE);
    }
    well(b);
}

fn well(b: &mut Builder) {
    for (i, x) in [61.5, 70.5].into_iter().enumerate() {
        for k in [-1., 1.] {
            let p = vec3(x - 0.33, -6.71, 36. + 3.32 * k);
            terraces::papyrus(b, p, 14.62, 0.62, if i == 0 { JADE } else { PLUM });
            let base = p + X * 2.43;
            weed(b, base, 1.89, 948 + i as i32);
            reef(
                b,
                base + Z * k * 0.83,
                vec3(1.38, 1.38, 1.07),
                441 + i as i32,
            );
            let top = base.with_y(7.01) - Z * k * 0.56;
            art::standard(b, top, X, 4.73, 0.73, JADE);
            let wall = vec3(x - 0.42, -6.67, 36. + k * 6.57);
            let seed = 729 + 2 * i as i32 + (k * 7.) as i32;
            lotus::reeds(b, wall - X, 6.94, seed);
            lotus::flower(
                b,
                (wall - X * 0.49).with_y(-0.317),
                -Z * k,
                1.16,
                vec3(0.42, 0.41, 0.88),
            );
        }
        frieze(b, vec3(x - 0.27, 4.19, 36.), -X, 12.09, 891);
        let a = vec3(x - 0.14, -2.64, 36.);
        for j in -2..=2 {
            stud(b, a + Z * j as f32, -X, 0.179);
        }
    }
    for (i, x) in [59.41, 66., 73.71].into_iter().enumerate() {
        let base = vec3(x, -6.74, 29.73);
        let seed = i as i32 * 8 + 127;
        reef(b, base, vec3(1.37, 2.74, 1.79), seed);
        weed(b, base + Z * 1.93, 2.96, seed);
        lotus::reeds(b, base - Z * 0.27, 8.08, seed + 5);
    }
    let d = vec3(66., 1.21, 40.);
    for k in [-1., 1.] {
        b.buf(Mat::Gold, d).tube(
            &[d + X * k * 0.84 - Y * 0.31, d + X * k * 1.08 - Y * 1.57],
            0.22,
            0.13,
            8,
        );
    }
    ring(b, d - Y * 1.28, Y, 1.04, 0.071, Mat::Gold);
    ring(b, d - Y * 1.49, Y, 1.13, 0.078, Mat::Trim);
    frieze(b, vec3(82.9, 7.41, 35.93), -X, 12.26, 561);
    // Chain winding around a windlass, visible from the dry landing.
    let chain = vec3(79., 2.04, 39.79);
    for i in 0..15 {
        ring(
            b,
            chain + Y * i as f32 * 0.424,
            if i % 2 == 0 { X } else { Z },
            0.247,
            0.047,
            Mat::Gold,
        );
    }
    let top = chain.with_y(8.57);
    b.buf(Mat::Wood, top)
        .tube(&[top - X * 0.79, top + X * 1.34], 0.62, 0.65, 10);
    for i in [-1., 1.] {
        ring(b, top + X * i * 0.72, X, 0.94, 0.124, Mat::Gold);
    }
    lotus::flower(b, top + Y * 0.67, -X, 1.16, vec3(0.99, 0.29, 0.44));
}
