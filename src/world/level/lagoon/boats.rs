//! Canvas, goods and the broken hull over the first refuge.
use super::*;
use stone::*;
fn sail(b: &mut Builder, p: Vec3, d: Vec3, width: f32, length: f32, rise: f32, tone: Vec3) {
    let side = Y.cross(d);
    let center = p + d * length * 0.5;
    let strips = (width * 1.86).round() as i32;
    let at = |i: i32, j: i32| {
        let x = i as f32 / strips as f32;
        let t = j as f32 * 0.125;
        let wave = (x * TAU * 3.42).sin() * 0.042;
        p + side * (2. * x - 1.) * width
            + d * (t * length)
            + Y * (t * rise - t * (1. - t) * 2.84 + wave - x * (1. - x) * 0.71)
    };
    let mut canopy = Buf::default();
    for i in 0..strips {
        let g = &mut canopy;
        g.tint = if i % 2 == 0 { tone } else { WHITE };
        for j in 0..8 {
            let pts = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            let normal = (pts[1] - pts[0]).cross(pts[3] - pts[0]).normalize();
            g.quad(
                pts,
                normal,
                pts.map(|v| [v.x * 0.33, v.z * 0.27]),
                [0.72, 0.93, 0.97, 0.75],
            );
        }
        let a = at(i, 8);
        let c = at(i + 1, 8);
        for k in 0..7 {
            let uv = |f: f32| a.lerp(c, f) - Y * (0.177 + 0.36 * (PI * f).sin());
            let u = k as f32 / 7.;
            let z = (k + 1) as f32 / 7.;
            let row = [a.lerp(c, u), a.lerp(c, z), uv(z), uv(u)];
            g.quad(
                row,
                d,
                [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                [0.59, 0.68, 1., 1.],
            );
        }
        g.tint = Vec3::ONE;
    }
    for k in [0, strips] {
        let q = at(k, 8);
        rod(b, Mat::Gold, q - Y * 0.15, q + Y * 0.26, 0.17, WHITE);
        let curve: Vec<_> = (0..=8).map(|j| at(k, j)).collect();
        canopy.tube(&curve, 0.055, 0.055, 7);
    }
    b.mesh_hull(&canopy, Surface::Wood);
    b.buf(Mat::Cloth, center).append(&canopy, Mat4::IDENTITY);
}
pub(super) fn cask(b: &mut Builder, p: Vec3, r: f32, h: f32, dye: Vec3) {
    let mut g = Buf {
        tint: dye,
        ..Default::default()
    };
    g.lathe(
        Frame3::at(p),
        &[
            (r * 0.84, -0.15),
            (r * 0.87, 0.17 * h),
            (r, h * 0.52),
            (r * 0.86, h),
            (0., h),
        ],
        13,
        false,
    );
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Wood, p).append(&g, Mat4::IDENTITY);
    for u in [0.14, 0.31, 0.74, 0.95] {
        ring(
            b.buf(Mat::Trim, p),
            p + Y * u * h,
            Y,
            (0.99 - 0.26 * (u - 0.5).abs()) * r,
            0.041,
            14,
        );
    }
    if h > 1.1 {
        for j in 0..12 {
            let a = j as f32 * PI / 6.;
            let d = vec3(a.cos(), 0., a.sin());
            let g = b.buf(Mat::Wood, p);
            g.tint = DARK;
            g.tube(
                &[
                    p + d * r * 0.88,
                    p + Y * h * 0.51 + d * r,
                    p + Y * h + d * r * 0.86,
                ],
                0.014,
                0.012,
                5,
            );
            g.tint = Vec3::ONE;
        }
    }
}
fn capstan(b: &mut Builder, p: Vec3) {
    cask(b, p, 0.81, 1.58, WHITE);
    for j in 0..5 {
        ring(
            b.buf(Mat::Cloth, p),
            p + Y * (0.41 + 0.144 * j as f32),
            Y,
            0.844,
            0.071,
            21,
        );
    }
    let head = p + Y * 1.68;
    for d in [X, Z] {
        rod(b, Mat::Gold, head - d * 1.17, head + d * 1.17, 0.099, WHITE);
    }
    ball(b.buf(Mat::Gold, head), head, 0.249);
}
fn ribs(b: &mut Builder) {
    let mut vessel = Buf::default();
    let p = vec3(10., 7.69, -30.5);
    let radius = |a: f32| 7.52 * (1. - 0.51 * (a / 10.46).powi(2));
    let hull = |t: f32, z: f32| {
        let w = radius(z);
        p + vec3(
            t.sin() * w,
            (t.cos() - 0.44) * w * 0.924 + z.abs().powi(2) * 0.007,
            z,
        )
    };
    for i in -9i32..=9 {
        if i == 3 || i == 4 {
            continue;
        }
        let a = i as f32 * 0.156;
        for j in -8..8 {
            let z = j as f32 * 1.33;
            if j < -4 && i == -3 {
                continue;
            }
            let pts = [
                hull(a, z),
                hull(a, z + 1.33),
                hull((i + 1) as f32 * 0.156, z + 1.33),
                hull((i + 1) as f32 * 0.156, z),
            ];
            let n = (pts[1] - pts[0]).cross(pts[3] - pts[0]).normalize_or_zero();
            let g = &mut vessel;
            g.tint = if i.abs() == 7 {
                SEA
            } else if i.abs() == 8 {
                RED
            } else {
                WHITE * (0.77 + 0.26 * terrain::hash(j, i, 819))
            };
            let uv = pts.map(|v| [(v.z + 6.) * 0.29, (v.x + v.y) * 0.273]);
            g.quad(pts, n, uv, [0.84, 0.86, 1., 1.]);
            g.quad(pts.map(|v| v - Y * 0.17), -n, uv, [0.54, 0.6, 0.78, 0.51]);
            g.tint = Vec3::ONE;
        }
    }
    for j in -4..=4 {
        let z = j as f32 * 2.48;
        let line: Vec<_> = (-9..=9)
            .map(|i| hull(i as f32 * 0.163, z) - Y * 0.31)
            .collect();
        vessel.tube(&line, 0.23, 0.18, 8);
        if j % 2 == 0 {
            let q = hull(0., z);
            chain(b, q, q - Y * 3.57);
            buoy(b, q - Y * 4.16, true);
        }
    }
    let keel: Vec<_> = (-8..=8).map(|j| hull(0., j as f32 * 1.43)).collect();
    vessel.tube(&keel, 0.32, 0.43, 11);
    for s in [-1., 1.] {
        let q = p + Z * s * 10.4;
        let mut g = Buf {
            tint: RED,
            ..Default::default()
        };
        g.arch(Frame3::at(q), 7.58, 0.71, 1.56, 0., PI);
        vessel.append(&g, Mat4::IDENTITY);
        for j in [-1., 1.] {
            let a = q + X * j * 3.93;
            beam(b, a + Y * 0.07, a - Y * 3.13, 0.412, WHITE);
            rod(b, Mat::Gold, a - Y * 0.76, a - Y * 0.16, 0.513, WHITE);
        }
    }
    b.mesh_hull(&vessel, Surface::Wood);
    b.buf(Mat::Wood, p).append(&vessel, Mat4::IDENTITY);
}

pub(super) fn compass(b: &mut Builder, p: Vec3, r: f32) {
    let p = p + Y * 0.029;
    // Narrow bronze partitions between differently cut pieces of glazed stone.
    for i in 0..32 {
        let d = |k: f32| vec3((k * TAU / 32.).cos(), 0., (k * TAU / 32.).sin());
        let a = i as f32;
        let u = d(a + 0.06);
        let v = d(a + 0.94);
        let g = b.buf(Mat::Marble, p);
        g.tint = if i % 2 == 1 { SEA } else { BLUE };
        let row = [p + u * r * 0.87, p + v * r * 0.87, p + v * r, p + u * r];
        g.quad(row, Y, row.map(|q| [q.x, q.z]), [1.; 4]);
        g.tint = Vec3::ONE;
        if i % 2 == 0 {
            let v = d(a + 1.);
            let reach = if i % 8 == 0 {
                0.833
            } else if i % 4 == 0 {
                0.73
            } else {
                0.591
            };
            let tip = p + v * r * reach;
            for (k, s) in [(-1., BLUE), (1., if i % 8 == 0 { RED } else { SEA })] {
                let x = p + d(a + 1. + k * 0.94) * r * 0.393;
                let t = |q: Vec3, g: &mut Buf| g.vert(q, Y, [q.x, q.z], s, 0.);
                let k = t(p, g);
                let z = t(x, g);
                let end = t(tip, g);
                g.tri(k, z, end);
            }
        }
    }
    for x in [0.305, 0.856, 1.018] {
        ring(b.buf(Mat::Gold, p), p, Y, x * r, 0.034, 64);
    }
}
fn entrance(b: &mut Builder) {
    compass(b, A, 5.2);
    for s in [-1., 1.] {
        let line = A + X * (s * 6.68);
        for j in [-1., 1.] {
            let foot = line + Z * (j * 8.44);
            let top = foot + Y * 7.42;
            beam(b, foot - Y * 1.62, top, 0.286, WHITE);
            for y in [0.5, 1.82, 4.16, 5.69, 6.61] {
                rod(
                    b,
                    Mat::Gold,
                    foot + Y * y,
                    foot + Y * (y + 0.19),
                    0.344,
                    WHITE,
                );
            }
            if j > 0. {
                chain(
                    b,
                    top - X * s * 0.71 - Y * 0.64,
                    foot - X * s * 0.71 + Y * 3.26,
                );
                buoy(b, foot - X * s * 0.71 + Y * 2.71, true);
            }
        }
        sail(
            b,
            line + Y * 6.46 + X * s * 2.84 - Z * 0.51,
            -X * s,
            8.88,
            6.36,
            -1.43,
            if s > 0. { SEA } else { RED },
        );
        beam(
            b,
            line + Y * 5.02 - Z * 9.12 - X * s * 3.54,
            line + Y * 5.02 + Z * 8.42 - X * s * 3.54,
            0.141,
            WHITE,
        );
        for k in [-1., 1.] {
            let q = line + Z * k * 8.44;
            beam(b, q + Y * 3.37, q + Y * 6.12 - X * s * 2.71, 0.143, WHITE);
        }
        for j in 0..5 {
            let q = line + X * (s * (0.64 + (j % 2) as f32 * 1.14)) + Z * (j as f32 * 1.77 - 2.9);
            cask(
                b,
                q,
                0.73 + terrain::hash(j, 35, 5) * 0.19,
                1.28 + 0.49 * terrain::hash(j, 62, 54),
                if j % 2 == 0 { RED } else { WHITE },
            );
        }
        capstan(b, line + Z * 9.93 - X * s * 0.61);
        let low = line + Z * 5.73;
        for j in 0..5 {
            ring(
                b.buf(Mat::Cloth, low),
                low + Y * 0.125,
                Y,
                0.46 + j as f32 * 0.122,
                0.076,
                20,
            );
        }
        let q = A + Z * 9.31 + X * 5.17 * s;
        beam(b, q.with_y(1.), q + Y * 0.81, 0.236, WHITE);
        let v = vec3(10. + s * 5.62, 2.81, -48.97);
        beam(b, v - Y * 0.94, v, 0.28, WHITE);
        rope(b, q + Y * 0.49, v, 0.88, 0.095);
        for j in 0..7 {
            let q = q.lerp(v, j as f32 / 7.);
            let a = q + X * 0.73 * s - Y * 2.54;
            beam(b, a, a + Y * 2.05, 0.148, WHITE);
        }
    }
    let lintel = A + Z * 8.44 + Y * 6.78;
    beam(b, lintel - X * 8.69, lintel + X * 8.69, 0.29, WHITE);
    let end = lintel + Y * 0.26;
    for i in -7..=7 {
        let q = end + X * (i as f32 * 1.02);
        let size = 0.62 + 0.171 * (i as f32 * 1.09).cos();
        let g = b.buf(Mat::Cloth, q);
        g.tint = if i % 2 == 0 { WHITE } else { SEA };
        let a = g.vert(q - X * 0.47, -Z, [0., 0.], WHITE, 0.);
        let c = g.vert(q + X * 0.47, -Z, [1., 0.], WHITE, 0.);
        let u = g.vert(q - Y * (size + 0.85) + X * 0.33, -Z, [0.4, 1.], WHITE, 0.);
        g.tri(a, c, u);
        g.tint = Vec3::ONE;
    }
}
fn stalls(b: &mut Builder) {
    compass(b, B, 3.7);
    for (index, (q, d, shade)) in [
        (B + vec3(-8.11, 0., -8.13), Z, RED),
        (B + vec3(-5.68, 0., 9.13), -Z, SEA),
        (B + vec3(8.81, 0., 5.44), -X, OCHRE),
        (J + vec3(-4.42, 0., -9.22), Z, BLUE),
        (L + vec3(5.81, 0., -8.43), Z, RED),
        (M + vec3(-6.39, 0., -7.42), Z, BLUE),
    ]
    .into_iter()
    .enumerate()
    {
        let side = Y.cross(d);
        let at = q + d * 0.82;
        let half = side.abs() * 3.06 + d.abs() * 1.21 + Y * 0.61;
        solid(b, Mat::Wood, at + Y * 0.53, half, WHITE);
        let top = q + Y * 6.59;
        sail(b, top - d * 1.36, d, 3.89, 5.27, -0.85, shade);
        beam(
            b,
            top - d * 1.36 - side * 3.89,
            top - d * 1.36 + side * 3.89,
            0.124,
            WHITE,
        );
        for k in [-1., 1.] {
            let p = q + side * k * 3.59 - d * 1.36;
            beam(b, p - Y * 0.39, p + Y * 6.91, 0.154, WHITE);
            beam(b, p + Y * 6.46, p + d * 5.24 + Y * 5.74, 0.102, WHITE);
            beam(b, p + Y * 4.19, p + d * 3.16 + Y * 6.05, 0.099, WHITE);
            buoy(b, p + d * 0.84 + Y * 5.10, true);
        }
        if index == 0 || index == 2 || index == 3 {
            wares(b, at + Y * 1.136, d, index);
            continue;
        }
        for i in -3i32..4 {
            let p = at + side * (i as f32 * 0.846) + Y * 1.13;
            let mut g = Buf::default();
            g.tint = if i % 2 == 0 { SEA } else { RED };
            let h = terrain::hash(i, index as i32, 841) * 0.61;
            g.lathe(
                Frame3::at(p),
                &[
                    (0.24, -0.11),
                    (0.41, 0.32),
                    (0.31, 0.44 + h),
                    (0.19, 0.55 + h),
                    (0.32, 0.69 + h),
                    (0.24, 0.68 + h),
                    (0.11, 0.33 + h),
                ],
                11,
                true,
            );
            b.mesh_hull(&g, Surface::Stone);
            b.buf(Mat::Marble, p).append(&g, Mat4::IDENTITY);
            ring(b.buf(Mat::Trim, q), p + Y * (0.61 + h), Y, 0.272, 0.029, 11);
        }
    }
}
fn wares(b: &mut Builder, p: Vec3, d: Vec3, slot: usize) {
    let side = Y.cross(d);
    for j in -1..=1 {
        let c = p + side * (1.916 * j as f32);
        let n = if j == 0 { 8 } else { 9 };
        let mut basket = Buf {
            tint: vec3(0.848, 0.68, 0.386),
            ..Default::default()
        };
        basket.lathe(
            Frame3::at(c),
            &[
                (0.48, -0.08),
                (0.77, 0.31),
                (0.806, 0.54),
                (0.733, 0.58),
                (0.622, 0.29),
                (0., 0.31),
            ],
            n,
            false,
        );
        for k in 0..4 {
            ring(
                &mut basket,
                c + Y * (0.19 + 0.116 * k as f32),
                Y,
                0.686 + k as f32 * 0.047,
                0.056,
                n,
            );
        }
        for i in 0..n {
            let v = i as f32 * TAU / n as f32;
            let a = side * v.cos() + d * v.sin();
            basket.tube(&[c + a * 0.5, c + a * 0.827 + Y * 0.61], 0.044, 0.029, 6);
        }
        b.mesh_hull(&basket, Surface::Wood);
        b.buf(Mat::Wood, c).append(&basket, Mat4::IDENTITY);
        if slot == 2 {
            let mut fruit = Buf::default();
            for i in 0..11 {
                let t = i as f32 * 2.41;
                let r = 0.51 - 0.041 * i as f32;
                let a = c + (d * t.sin() + side * t.cos()) * r + Y * (0.544 + i as f32 * 0.046);
                fruit.tint = [OCHRE, vec3(1., 0.83, 0.08), RED][(j + 1) as usize];
                ball(&mut fruit, a, 0.235);
                fruit.tint = SEA;
                fruit.tube(&[a + Y * 0.16, a + Y * 0.318 + d * 0.161], 0.052, 0.009, 6);
            }
            b.mesh_hull(&fruit, Surface::Wood);
            b.buf(Mat::Plaster, c).append(&fruit, Mat4::IDENTITY);
        } else {
            // Pack the catch over a bed of crushed ice.
            let mut filling = Buf {
                tint: vec3(0.74, 0.91, 0.97),
                ..Default::default()
            };
            filling.lathe(
                Frame3::at(c),
                &[
                    (0.46, 0.28),
                    (0.726, 0.45),
                    (0.654, 0.68),
                    (0.471, 0.71),
                    (0., 0.74),
                ],
                11,
                false,
            );
            b.mesh_hull(&filling, Surface::Wood);
            b.buf(Mat::Plaster, c).append(&filling, Mat4::IDENTITY);
            b.hull_at(
                Frame3::yaw(c + Y * 0.673, dir_yaw(d)),
                vec3(0.58, 0.379, 0.487),
                Surface::Wood,
            );
            let glaze = [BLUE, vec3(0.988, 0.398, 0.29), SEA][(j + 1) as usize];
            let catch = market::fish(0.81, glaze, true);
            let face = Quat::from_rotation_y(dir_yaw(d));
            for k in -1..=1 {
                let at = c + Y * (0.737 - k as f32 * 0.107) + d * k as f32 * 0.34;
                let m = Mat4::from_rotation_translation(
                    face * Quat::from_rotation_x(0.62)
                        * Quat::from_rotation_z(0.13 + k as f32 * 0.217),
                    at,
                );
                for (mat, g) in &catch {
                    let mut f = Buf::default();
                    f.append(g, m);
                    if *mat == Mat::Marble {
                        b.mesh_hull(&f, Surface::Wood);
                    }
                    b.buf(*mat, c).append(&f, Mat4::IDENTITY);
                }
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    entrance(b);
    stalls(b);
    ribs(b);
}
