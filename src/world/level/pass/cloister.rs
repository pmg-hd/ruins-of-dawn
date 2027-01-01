//! The white crane in the entrance pavement appears again at the summit.
//! At the first turn two unbroken lines lead to a fire basket and a
//! shuttle rack. They use the same silhouettes as their larger machines.
use super::*;
use craftwork::{beam, circle, gold, rod};

fn inlay(b: &mut Builder, p: Vec3, r: f32, dye: Vec3) {
    let base = p + Y * 0.021;
    let row = b.buf(Mat::Tiles, p);
    row.tint = dye;
    row.lathe(
        Frame3::at(base),
        &[
            (r, -0.029),
            (r, 0.),
            (r * 0.92, 0.008),
            (r * 0.71, 0.009),
            (r * 0.66, -0.03),
        ],
        48,
        true,
    );
    row.tint = Vec3::ONE;
    for radius in [0.682, 0.969] {
        circle(b.buf(Mat::Gold, p), base, Y, r * radius, 0.038, 48);
    }
    for i in 0..24 {
        let u = yaw_dir(TAU * i as f32 / 24.);
        let t = Y.cross(u);
        let a = base + u * (0.752 * r) + Y * 0.047;
        let to = base + u * (0.918 * r) + Y * 0.047;
        let mid = a.lerp(to, 0.54);
        let wing = t * (0.043 * r);
        let mat = if i % 3 == 0 { Mat::Gold } else { Mat::Marble };
        let g = b.buf(mat, p);
        g.quad(
            [a, mid + wing, to, mid - wing],
            Y,
            [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            [1., 0.7, 1., 0.8],
        );
    }
}

fn feathers(b: &mut Builder, origin: Vec3, dir: Vec3, right: Vec3, scale: f32) {
    // Separate tapered fingers with a raised golden rachis and a
    // shadow under the leading edge. Each side is mirror-cut.
    let p = origin + Y * 0.063;
    for k in [-1., 1.] {
        for i in 0..8 {
            let f = i as f32 / 7.;
            let a = p + (right * k * (0.3 + f * 1.1) + dir * (0.8 - f * 1.24)) * scale;
            let c = p + (right * k * (4.08 - 2.07 * f.powf(1.6)) + dir * (2.27 - 4.66 * f)) * scale;
            let arc = |t: f32| a.lerp(c, t) + right * k * scale * 0.31 * (t * PI).sin();
            let end = (c - a).normalize().cross(Y) * scale;
            let g = b.buf(Mat::Marble, p);
            g.tint = vec3(0.91, 0.96, 1.08) * (1. - 0.048 * i as f32);
            g.surface(9, 4, |u, v| {
                let cross = (v - 0.5) * (0.15 + 0.64 * (PI * u).sin()).max(0.);
                arc(u) + end * cross + Y * (0.027 * (v * PI).sin() + i as f32 * 0.002)
            });
            g.tint = Vec3::ONE;
            let line = [0., 0.33, 0.67, 1.].map(|t| arc(t) + Y * 0.041);
            b.buf(Mat::Gold, p).tube(&line, 0.041, 0.009, 6);
        }
    }
    let g = b.buf(Mat::Marble, p);
    g.tube(
        &[
            p - dir * scale * 2.,
            p - dir * scale * 0.47,
            p + dir * scale,
        ],
        0.159 * scale,
        0.223 * scale,
        9,
    );
    let neck = [
        (0., 0.52),
        (-0.316, 1.3),
        (-0.21, 1.9),
        (0.16, 2.11),
        (0.46, 2.1),
    ]
    .map(|(x, z)| p + (dir * z + right * x) * scale);
    b.buf(Mat::Gold, p)
        .tube(&neck, 0.167 * scale, 0.1 * scale, 8);
    let head = neck[4];
    b.buf(Mat::Ember, p).tube(
        &[head - Y * 0.11, head + Y * 0.085],
        0.207 * scale,
        0.14 * scale,
        11,
    );
    b.buf(Mat::Gold, p)
        .tube(&[head, head + right * (0.86 * scale)], 0.08, 0.012, 6);
}
fn brazier(b: &mut Builder, p: Vec3, r: f32) {
    let mut basket = Buf {
        tint: BLUE,
        ..Default::default()
    };
    basket.lathe(
        Frame3::at(p),
        &[
            (1.08, -0.48),
            (1.13, 0.23),
            (0.83, 0.43),
            (0.71, 0.64),
            (0.55, 1.07),
            (1.04, 1.62),
            (1.14, 1.79),
            (0.94, 1.81),
            (0., 1.63),
        ]
        .map(|(x, y)| (x * r, y * r)),
        12,
        true,
    );
    b.mesh_hull(&basket, Surface::Stone);
    b.buf(Mat::StoneDeep, p).append(&basket, Mat4::IDENTITY);
    for (h, w) in [(0.35, 0.94), (1.04, 0.67), (1.83, 1.12)] {
        circle(b.buf(Mat::Gold, p), p + Y * h * r, Y, w * r, 0.091 * r, 18);
    }
    for i in 0..10 {
        let d = yaw_dir(i as f32 * TAU / 10.);
        let q = p + d * r * 1.07;
        b.buf(Mat::Trim, p).tube(
            &[q + Y * 1.74 * r, q + (Y * 2.12 + d * 0.226) * r],
            0.089 * r,
            0.012,
            7,
        );
    }
    b.level.fires.push(Fire {
        pos: p + Y * 1.84 * r,
        size: 1.59 * r,
        color: vec3(1., 0.362, 0.072),
        light: 3.81 * r,
    });
}
fn spur_line(b: &mut Builder, d: Vec3, hue: Vec3) {
    let edge = B + Z * 0.32 + Y * 0.017;
    for k in [-1., 1.] {
        let off = Z * 1.56 * k;
        rod(
            b,
            edge + d * 5.09 + off,
            edge + d * 14.79 + off,
            0.124,
            Mat::Tiles,
            hue,
        );
        gold(
            b,
            edge + d * 5.1 + off + Z * k * 0.17,
            edge + d * 14.83 + off + Z * k * 0.17,
            0.043,
        );
    }
    for j in 0..4 {
        let a = edge + d * (7.23 + j as f32 * 1.92);
        for k in [-1., 1.] {
            rod(
                b,
                a - Z * k * 0.69 - d * 0.36,
                a + d * 0.27,
                0.066,
                Mat::Gold,
                Vec3::ONE,
            );
        }
    }
}
fn dispatch(b: &mut Builder) {
    inlay(b, B, 5.29, BLUE);
    for k in [-1., 1.] {
        let dye = if k < 0. { RED } else { TEAL };
        let d = X * k;
        spur_line(b, d, dye);
        let q = B + d * 6.82 + Z * 6.31;
        let high = q + Y * 6.41;
        let cap = high + d * 1.32;
        beam(b, q - Y * 0.87, high + Y * 0.42, 0.32, dye);
        beam(b, high - d * 0.44, high + d * 3.11, 0.22, CEDAR);
        beam(b, high - Y * 1.64, high + d * 1.65, 0.159, RED);
        for y in [0.7, 1.12, 5.86, 6.71] {
            gold(b, q + Y * y, q + Y * (y + 0.12), 0.374);
        }
        let pennant = cap - Z * 0.31;
        let g = b.buf(Mat::Cloth, q);
        g.tint = dye;
        let silk = |u: f32, v: f32| {
            pennant + d * (u * 2.19 - 0.29) - Y * v * (4.01 + 0.37 * (PI * u).sin())
                + Z * (0.184 * (u * 8.54 + v * 1.61).sin() - v * 0.69)
        };
        g.surface(16, 13, silk);
        g.tint = Vec3::ONE;
        for u in [0.061, 0.926] {
            let line: Vec<_> = (0..9).map(|i| silk(u, i as f32 / 8.) - Z * 0.058).collect();
            b.buf(Mat::Gold, q).tube(&line, 0.054, 0.037, 5);
        }
        let seal = silk(0.51, 0.45) - Z * 0.369;
        circle(b.buf(Mat::Gold, q), seal, Z, 0.76, 0.059, 23);
        if k < 0. {
            let g = b.buf(Mat::Ember, q);
            g.tint = vec3(1., 0.44, 0.086);
            g.tube(
                &[
                    seal - Y * 0.39,
                    seal + X * 0.12 - Y * 0.16,
                    seal - X * 0.12 + Y * 0.16,
                    seal + Y * 0.56,
                ],
                0.274,
                0.036,
                7,
            );
            g.tint = Vec3::ONE;
            brazier(b, q + d * 1.92 - Z * 0.44, 1.04);
        } else {
            for side in [-1., 1.] {
                gold(b, seal - X * 0.46, seal + Y * 0.52 * side, 0.063);
                gold(b, seal + X * 0.46, seal + Y * 0.52 * side, 0.063);
            }
            for j in 0..3 {
                let p = q + d * (1.01 + j as f32 * 0.77) - Z * (0.76 + 0.42 * (j % 2) as f32);
                let top = p + Y * (1.26 + (j % 2) as f32 * 0.64);
                beam(b, p - Y * 0.27, top + Y * 0.14, 0.35, CEDAR);
                let shade = [TEAL, BLUE, RED][j];
                rod(b, p + Y * 0.27, top - Y * 0.16, 0.38, Mat::Cloth, shade);
                for v in [0.12, 0.33, 0.78, 0.92] {
                    circle(b.buf(Mat::Gold, p), p.lerp(top, v), Y, 0.364, 0.039, 14);
                }
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    let p = A + Z * 5.21;
    inlay(b, p, 5.08, BLUE);
    feathers(b, p, Z, X, 0.728);
    for sign in [-1., 1.] {
        let base = A + X * sign * 3.94 + Z * 9.76;
        brazier(b, base, 0.86);
        let a = A + X * sign * 5.68 + Z * 2.93;
        let c = A + X * sign * 5.68 + Z * 7.79;
        beam(b, a - Y * 1.27, a + Y * 3.21, 0.34, CEDAR);
        for y in [0.43, 1.43] {
            beam(b, a + Y * y, c + Y * y, 0.149, RED);
        }
        for j in 1..5 {
            let at = a.lerp(c, j as f32 / 5.);
            beam(b, at, at + Y * 1.46, 0.092, RED);
        }
        craftwork::lantern(b, a + Y * 3.34, 0.54, true);
    }
    dispatch(b);
    refuges(b);
    inlay(b, H, 4.36, BLUE);
    feathers(b, H, Z, X, 0.63);
}

// A prayer wall at the weavers' end of the line. Each wheel turns
// on its own axle beneath the roof that shelters the service rope.
fn eyrie(b: &mut Builder) {
    let foot = G + Z * 7.19 - X * 0.78;
    for i in 0..7 {
        let x = i as f32 - 3.;
        let q = foot + X * 1.71 * x;
        let mut drum = Buf {
            tint: if i % 2 == 0 { TEAL } else { RED },
            ..Default::default()
        };
        drum.lathe(
            Frame3::at(q),
            &[
                (0.42, 0.61),
                (0.78, 0.96),
                (0.79, 2.26),
                (0.52, 2.49),
                (0., 2.51),
            ],
            14,
            true,
        );
        b.mesh_hull(&drum, Surface::Wood);
        b.buf(Mat::Tiles, q).append(&drum, Mat4::IDENTITY);
        for h in [1.04, 1.22, 2.07, 2.24] {
            circle(b.buf(Mat::Gold, q), q + Y * h, Y, 0.78, 0.048, 15);
        }
        let face = q + Y * 1.64 - Z * 0.81;
        for k in [-1., 1.] {
            gold(b, face + X * k * 0.31, face - Y * 0.36, 0.048);
            gold(b, face + X * k * 0.31, face + Y * 0.36, 0.048);
        }
        beam(b, q + Y * 2.3, q + Y * 4.14, 0.096, CEDAR);
    }
    for sign in [-1., 1.] {
        let end = foot + X * sign * 6.33;
        beam(b, end - Y * 2.47, end + Y * 5., 0.32, RED);
        beam(
            b,
            end + Y * 3.05,
            end + Y * 4.89 - X * sign * 1.75,
            0.212,
            TEAL,
        );
        craftwork::lantern(b, end + Y * 3.41 - Z * 0.41, 0.53, true);
    }
    for h in [0.53, 3.21, 4.91] {
        beam(
            b,
            foot + Y * h - X * 6.74,
            foot + Y * h + X * 6.74,
            0.234,
            RED,
        );
    }
    craftwork::roof(b, foot + Y * 5.07, 7.61, 2.23, 2.13, TEAL);
}

fn cairn(b: &mut Builder, p: Vec3, h: f32, seed: i32) {
    let mut shelf = Buf::default();
    shelf.lathe(
        Frame3::at(p),
        &[(1.89, -1.02), (1.81, 0.21), (1.42, 0.67), (0., 1.01)],
        9,
        false,
    );
    b.mesh_hull(&shelf, Surface::Stone);
    b.buf(Mat::Rock, p).append(&shelf, Mat4::IDENTITY);
    for i in 0..6 {
        let k = i as f32;
        let root = p + yaw_dir(k * 1.91) * 0.19 + Y * (0.47 + 0.63 * k) * h;
        let r = (1.39 - 0.17 * k) * h;
        let mut part = Buf {
            tint: vec3(0.49, 0.68, 0.79) * (1. + 0.41 * terrain::hash(i, 8, seed)),
            ..Default::default()
        };
        part.lathe(
            Frame3::yaw(root, k * 1.666),
            &[
                (0.54 * r, -0.22),
                (r, 0.136 * h),
                (0.91 * r, 0.41 * h),
                (0.71 * r, 0.68 * h),
                (0., 0.67 * h),
            ],
            7,
            false,
        );
        b.mesh_hull(&part, Surface::Stone);
        b.buf(if i % 3 == 2 { Mat::Marble } else { Mat::Rock }, root)
            .append(&part, Mat4::IDENTITY);
    }
    for i in 0..9 {
        let a = yaw_dir(i as f32 * TAU / 9.);
        let base = p + a * 1.09;
        let top = p
            + a * (1.47 + terrain::hash(i, 2, seed) * 0.33)
            + Y * (terrain::hash(i, 12, seed) * 0.41 + 0.34);
        let g = b.buf(Mat::Marble, base);
        g.tint = vec3(0.83, 1., 1.);
        g.tube(&[base + Y * 0.36, top], 0.289, 0.036, 7);
        g.tint = Vec3::ONE;
    }
}
fn refuges(b: &mut Builder) {
    eyrie(b);
    for (i, (p, h)) in [
        (D + vec3(-8.77, 0., 6.98), 1.31),
        (D + vec3(-7.46, 0., 9.73), 0.69),
        (D + vec3(-8.72, 0., -6.08), 0.87),
        (O + vec3(9.76, 0., -6.68), 1.13),
        (O + vec3(12.76, 0., -3.77), 0.72),
        (F + vec3(-8.61, 0., 7.03), 0.92),
        (F + vec3(-9.41, 0., 9.63), 1.22),
    ]
    .into_iter()
    .enumerate()
    {
        cairn(b, p, h, i as i32 + 43);
    }
    for u in [
        O + X * 11.91 + Z * 1.35,
        D + X * 6.37 - Z * 6.18,
        D + X * 7.32 + Z * 6.83,
    ] {
        brazier(b, u, 0.78);
    }
}
