//! The underpass follows the flooded roots of an old aqueduct.
//! The circles around both calcite mouths show the way through even
//! from the surface. The rock shelves stop short of the air pocket.
use super::*;
use terrain::{hash, rock};

pub(super) fn lilies(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    for i in 0..9 {
        let a = i as f32 * 2.39 + seed as f32;
        let rad = r * hash(i, seed, 1);
        let q = p + vec3(
            a.cos() * rad,
            0.078 + 0.079 * hash(i, seed, 5),
            a.sin() * rad,
        );
        let size = 0.47 + 0.52 * hash(i, seed, 2);
        let leaves = b.buf(Mat::Grass, q);
        leaves.tint = vec3(0.29, 0.73, 0.34).lerp(vec3(0.51, 0.92, 0.38), hash(seed, i, 3));
        let first = leaves.verts.len();
        leaves.surface(18, 3, |u, v| {
            let t = a + u * 5.86;
            let edge = vec3(t.cos(), 0.091 * (t * 3.).sin() + v * 0.11, t.sin());
            q + edge * size * v
        });
        for v in &mut leaves.verts[first..] {
            v.uv = [0.; 2];
        }
        leaves.tint = Vec3::ONE;
        if i % 4 == 1 {
            orchid(b, q, 0.72, vec3(1., 0.51, 0.81), seed + i);
        }
    }
}
fn portal(b: &mut Builder, at: Vec3, dir: Vec3, seed: i32) {
    let p = at + dir * 2.17 + Y * 0.95;
    let f = Frame3::yaw(p, dir_yaw(dir));
    let mut rockwork = Buf {
        tint: vec3(0.44, 0.86, 0.71),
        ..Default::default()
    };
    rockwork.arch(f, 6.87, 0.93, 0.72, 0., PI);
    b.mesh_hull(&rockwork, Surface::Stone);
    b.buf(Mat::PavingDeep, p).append(&rockwork, Mat4::IDENTITY);
    let shell = |r: f32| {
        (0..=19)
            .map(|i| {
                let a = PI * i as f32 / 19.;
                p + dir * 0.44 + vec3(0., a.sin(), a.cos()) * r
            })
            .collect::<Vec<_>>()
    };
    let mut rim = Buf::default();
    rim.tube(&shell(3.64), 0.081, 0.076, 6);
    rim.tube(&shell(4.16), 0.061, 0.066, 6);
    b.mesh_hull(&rim, Surface::Stone);
    b.buf(Mat::Gold, p).append(&rim, Mat4::IDENTITY);
    for i in 0..=6 {
        let a = PI * (i as f32 + 0.5) / 7.;
        let q = p + dir * 0.45 + vec3(0., a.sin(), a.cos()) * 3.91;
        let mut glass = Buf::default();
        glass.tube(&[q, q + dir * 0.086], 0.108, 0.039, 7);
        b.buf(Mat::Glow, p).append(&glass, Mat4::IDENTITY);
        b.mesh_hull(&glass, Surface::Stone);
    }
    for s in [-1., 1.] {
        let edge = p + Z * s * 5.36;
        for j in 0..5 {
            let foot = edge + Z * s * (j as f32 * 1.86);
            if !(83.7..116.3).contains(&foot.z) {
                continue;
            }
            let f = |k| hash(k, seed, j + s as i32);
            let q = foot - dir * 0.44;
            let toe = q + dir * 0.71 + Y * (0.03 + 0.64 * f(14));
            rock(
                b,
                toe,
                vec3(0.69 + f(6), 1.57 * f(4) + 0.78, 1.42),
                seed + 36 + j,
            );
            let collar = q + Y * (4.72 + f(17) * 1.14);
            rock(
                b,
                collar,
                vec3(1.04, 2.47, 1.36 + 0.65 * f(11)),
                seed + 69 + j,
            );
            let head = q + Y * (8.42 + f(4) * 3.36);
            rock(b, head - dir * 0.33, vec3(1.87, 3.41, 1.81), seed + j * 8);
            tuft(b, toe + dir * 1.26, 1.44 + f(28), seed + 17 * j);
            tuft(b, head + Y * 2.63, 2.36, seed + 121 * j);
            if j % 2 == 0 {
                let tip = collar + Y * 2.41 + dir * 0.88;
                tuft(b, tip, 1.91, seed + 76 + j);
                orchid(b, tip, 1.37, vec3(1., 0.46, 0.31), seed + 127 + j);
            }
        }
    }
    // Leave the top of the arch clear. A jumper can stand on its
    // gilded edge, even on the inside of the second flooded opening.
    let canopy = p + Y * 9.47 + dir * 0.39;
    rock(b, canopy, vec3(1.33, 2.24, 3.24), seed + 178);
    for i in -2..=2 {
        let q = p + Y * (7.06 + hash(seed, i, 7) * 0.31) + Z * i as f32 * 1.24;
        rock(b, q, vec3(0.9, 0.84, 1.25), seed + 316 + i);
        tuft(b, q + dir * 0.62, 1.28, seed + 105 + i);
    }
}

pub(super) fn build(b: &mut Builder) {
    for (i, p) in [vec3(122., 0., 96.), vec3(135., 0., 104.)]
        .into_iter()
        .enumerate()
    {
        portal(b, p, X, 958 + i as i32 * 357);
        portal(b, p, -X, 462 + i as i32 * 257);
        let u = if i == 0 { -X } else { X };
        for s in [-1., 1.] {
            let q = p + u * 2.66 + Y * 11.08 + Z * 4.74 * s;
            trunk(
                b,
                &[
                    q + Y * 4.38 - u * 4.11,
                    q,
                    q - Y * 1.78 + Z * s,
                    q - Y * 6.87 + Z * s * 1.66,
                ],
                0.58,
                0.22,
                BARK,
            );
        }
        let cover = p + Y * 13.06;
        tuft(b, cover + u, 2.1, 508 + i as i32);
        let fall = p + u * 3.61 + Y * 11.91 + Z * (if i == 0 { 8.9 } else { -8.9 });
        terrain::waterfall(b, fall, u, 1.46, 4.36, 1.64);
        let foot = fall - u * 0.41;
        rock(b, foot - Y * 0.86, vec3(1.62, 1.11, 1.65), 728 + i as i32);
        let j = if i == 0 { 1. } else { -1. };
        let signal = p + Y * 8.19 + u * 3.45;
        // Three descending diamonds over the submerged mouth.
        for k in 0..3 {
            let q = signal + Y * k as f32 * 0.51;
            let len = 0.41 + 0.37 * k as f32;
            let tri = [q - Z * len + Y * 0.47, q, q + Z * len + Y * 0.47];
            b.buf(Mat::Trim, q).tube(&tri, 0.111, 0.107, 6);
        }
        let line = signal + Y * 2.;
        b.buf(Mat::Gold, line)
            .tube(&[line - Y * 2.3, line, line - u * 2.06], 0.061, 0.057, 7);
        lilies(
            b,
            vec3(128. + j * 12.08, 7.55, 100. + j * 9.48),
            2.17,
            318 + i as i32,
        );
    }
    for s in [-1., 1.] {
        for i in 0..10 {
            if s > 0. && (4..=5).contains(&i) {
                continue;
            }
            let foot = vec3(109.33 + i as f32 * 4.13, 2.79, 100. + 15.81 * s);
            let h = hash(i, 234, s as i32);
            let r = hash(i, 1, s as i32);
            rock(b, foot, vec3(3.49, 4.13 + 2.71 * r, 2.74), 318 + i);
            let top = foot + Y * 8.11 - Z * s * 0.52;
            rock(b, top, vec3(3.46, 3.33 + 3.86 * h, 2.37), 729 + i);
            tuft(b, top - Y * 2.84 - Z * 2.2 * s, 2.17 + h * 2., 811 + i);
            let low = foot - Z * s * 2.32 - Y * 1.47;
            for j in -1..=1 {
                tuft(b, low + X * j as f32, 1.52 + 1.2 * h, 202 + i + j * 9);
            }
        }
        let detail = vec3(114., 0.75, 100. + 9.67 * s);
        for j in 0..5 {
            if s > 0. && j == 2 {
                continue;
            }
            let low = detail + X * 7.33 * j as f32;
            tuft(b, low, 2.1, 951 + j);
            rock(b, low, vec3(1.4, 0.65, 1.61), 618 + j);
            tuft(b, low + X * 1.43, 1.21, 731 + j);
        }
        let seat = grotto::INTAKE + Z * 4.69 * s;
        weave::bed(b, seat, 1.23, vec3(1., 0.37, 0.18), 921 + s as i32);
        let spout = seat + X * 3.31 + Y * 6.;
        terrain::waterfall(b, spout, -X, 0.94, 6.56, 9.43);
        let frame = seat + X * 0.74 + Y * 7.84;
        fig::pendant(b, frame, 1.42, 0.68);
        let ridge = grotto::INTAKE + X * 2.4 + Y * 7.83;
        trunk(b, &[ridge + Z * 6.6 * s, frame, ridge], 0.57, 0.48, BARK);
    }
    for (i, p) in [(113., 107.), (122.247, 109.416), (126.7, 90.), (142., 93.)]
        .into_iter()
        .enumerate()
    {
        lilies(b, vec3(p.0, 7.55, p.1), 2.63, 1021 + i as i32);
    }
    let valve = grotto::INTAKE + X * 2.02 + Y * 2.71;
    // Keep the races on the projecting branch clear of the pedals.
    // A pitched lintel bridges both bearing posts above the wheel.
    for k in [-1., 1.] {
        let front = valve + Z * k * 2.34;
        trunk(
            b,
            &[
                front - Y * 4.6,
                front,
                front + Y * 2.83,
                front + Y * 4.95 + X * 0.56,
            ],
            0.48,
            0.36,
            BARK,
        );
    }
    let hood = valve + Y * 2.31;
    slab(b, hood, 1.29, 2.86, 0.39, Mat::Wood);
    for i in 0..11 {
        let lip = hood + Z * 0.49 * (i as f32 - 5.) - X * 1.26 - Y * 0.28;
        b.buf(Mat::Trim, lip)
            .tube(&[lip + X * 0.12, lip - X * 0.079], 0.102, 0.059, 7);
    }
    trunk(b, &[valve, valve + X * 3.42], 0.27, 0.37, BARK);
    heights::wheel(b, valve, -X, 1.77, ScreenOff, false);
    b.level.lamps.push(PointLight {
        pos: valve - X * 2.6,
        color: vec3(0.21, 1.07, 0.8),
        radius: 7.92,
    });
}
