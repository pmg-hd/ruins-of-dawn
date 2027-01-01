//! Brass, tile and plaited rope recur in each district.
use super::*;

pub(super) fn lamp(b: &mut Builder, p: Vec3, color: Vec3, radius: f32) {
    b.level.lamps.push(PointLight {
        pos: p,
        color,
        radius,
    });
}
pub(super) fn painted(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, c: Vec3, r: f32) {
    let g = b.buf(m, p);
    g.tint = c;
    g.bevel_box(Frame3::at(p), h, r);
    g.tint = Vec3::ONE;
}
pub(super) fn solid(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, c: Vec3) {
    b.show_at(m, Frame3::at(p), h, c);
    b.hull_at(
        Frame3::at(p),
        h - Vec3::splat(0.024),
        if m == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}
pub(super) fn rod(b: &mut Builder, m: Mat, a: Vec3, c: Vec3, r: f32, tone: Vec3) {
    let g = b.buf(m, a);
    g.tint = tone;
    g.tube(&[a, c], r, r, 8);
    g.tint = Vec3::ONE;
}
pub(super) fn beam(b: &mut Builder, a: Vec3, c: Vec3, r: f32, tone: Vec3) {
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.tube(&[a, c], r, r, 8);
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Wood, a).append(&g, Mat4::IDENTITY);
}
pub(super) fn ring(g: &mut Buf, center: Vec3, n: Vec3, r: f32, w: f32, count: usize) {
    let side = if n.y.abs() > 0.97 {
        X
    } else {
        Y.cross(n).normalize()
    };
    let up = n.cross(side);
    let path: Vec<_> = (0..=count)
        .map(|i| {
            let a = i as f32 * TAU / count as f32;
            center + (side * a.cos() + up * a.sin()) * r
        })
        .collect();
    g.tube(&path, w, w, 7);
}

pub(super) fn ball(g: &mut Buf, p: Vec3, r: f32) {
    let form: Vec<_> = (0..=8)
        .map(|i| {
            let a = (i as f32 * 0.125 - 0.5) * PI;
            (a.cos().max(0.) * r, a.sin() * r)
        })
        .collect();
    g.lathe(Frame3::at(p), &form, 12, true);
}

pub(super) fn rope(b: &mut Builder, a: Vec3, c: Vec3, sag: f32, r: f32) {
    let path: Vec<_> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.;
            a.lerp(c, t) - Y * 4. * t * (1. - t) * sag
        })
        .collect();
    let mut g = Buf {
        tint: vec3(0.62, 0.39, 0.22),
        ..Default::default()
    };
    g.tube(&path, r, r, 7);
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Cloth, a).append(&g, Mat4::IDENTITY);
}

pub(super) fn buoy(b: &mut Builder, p: Vec3, gold: bool) {
    let top = p + Y * 0.47;
    let mat = if gold { Mat::Ember } else { Mat::Glow };
    b.buf(mat, p).lathe(
        Frame3::at(p),
        &[
            (0., -0.29),
            (0.28, -0.23),
            (0.38, 0.),
            (0.22, 0.32),
            (0., 0.36),
        ],
        10,
        true,
    );
    for side in [X, Z, -X, -Z] {
        b.buf(Mat::Gold, p).tube(
            &[p - Y * 0.39, p + side * 0.44, p + Y * 0.39],
            0.047,
            0.04,
            7,
        );
    }
    for h in [-0.31, 0.34] {
        let q = p + Y * h;
        rod(b, Mat::Gold, q - Y * 0.077, q + Y * 0.06, 0.257, WHITE);
    }
    ring(b.buf(Mat::Gold, p), top, Z, 0.15, 0.038, 10);
    lamp(
        b,
        p,
        if gold {
            vec3(1.87, 0.72, 0.21)
        } else {
            vec3(0.19, 1.45, 1.83)
        },
        5.59,
    );
}
pub(super) fn chain(b: &mut Builder, a: Vec3, c: Vec3) {
    let mut spine = Buf::default();
    spine.tube(&[a, c], 0.141, 0.141, 8);
    b.mesh_hull(&spine, Surface::Stone);
    let n = (a.distance(c) / 0.59).round().max(1.) as i32;
    let d = (c - a).normalize();
    let s = if d.y.abs() > 0.9 {
        X
    } else {
        Y.cross(d).normalize()
    };
    for i in 0..n {
        let h = a.lerp(c, (i as f32 + 0.5) / n as f32);
        let side = if i % 2 == 0 { s } else { d.cross(s) };
        let pts: Vec<_> = (0..=12)
            .map(|j| {
                let t = TAU * j as f32 / 12.;
                h + d * t.sin() * 0.396 + side * t.cos() * 0.193
            })
            .collect();
        b.buf(Mat::Trim, h).tube(&pts, 0.05, 0.05, 6);
    }
}

pub(super) fn winch(b: &mut Builder, p: Vec3, d: Vec3, button: Device, count: usize) {
    b.usable(UseKind::Device(button), p, -d, button.needs.is_none());
    let side = Y.cross(d);
    let q = p + d * 0.91;
    let mut foot = Buf {
        tint: if button.prompt == "prompt.sea_coral" {
            RED
        } else {
            SEA
        },
        ..Default::default()
    };
    foot.lathe(
        Frame3::at(q),
        &[
            (0.73, -0.17),
            (0.67, 0.18),
            (0.45, 0.29),
            (0.36, 0.67),
            (0.59, 0.87),
            (0.54, 1.04),
            (0., 1.04),
        ],
        12,
        false,
    );
    b.mesh_hull(&foot, Surface::Stone);
    b.buf(Mat::Marble, q).append(&foot, Mat4::IDENTITY);
    for (h, r) in [(0.21, 0.59), (0.9, 0.57), (1.02, 0.545)] {
        ring(b.buf(Mat::Gold, q), q + Y * h, Y, r, 0.046, 14);
    }
    for i in 0..count {
        let dot = q - d * 0.564 + Y * 0.989 + side * (i as f32 - (count - 1) as f32 * 0.5) * 0.213;
        ball(b.buf(Mat::Ember, q), dot, 0.075);
    }
    let mut m = Model::new();
    let center = q + Y * 1.52;
    if button.sets == Some(Compass) {
        let g = buf(&mut m, Mat::Gold);
        ring(g, Vec3::ZERO, d, 0.447, 0.069, 28);
        ring(g, Y * 0.596, d, 0.14, 0.05, 12);
        g.tube(&[-d * 0.036, d * 0.11], 0.43, 0.447, 24);
        let glass = buf(&mut m, Mat::Marble);
        glass.tint = BLUE;
        glass.tube(&[-d * 0.07, d * 0.01], 0.376, 0.38, 24);
        for i in 0..8 {
            let a = i as f32 * PI / 4. + 0.27;
            let v = side * a.sin() + Y * a.cos();
            buf(&mut m, if i == 0 { Mat::Ember } else { Mat::Trim }).tube(
                &[
                    -d * 0.112,
                    -d * 0.112 + v * if i % 2 == 0 { 0.35 } else { 0.21 },
                ],
                0.078,
                0.004,
                5,
            );
        }
        ball(buf(&mut m, Mat::Glow), -d * 0.135, 0.071);
    } else if button.sets == Some(SchoolBell) {
        // One real scallop for each note. A fan of raised ribs makes
        // the count readable when the emissive pass is off.
        let s = if count == 1 { 0.439 } else { 0.327 };
        for i in 0..count {
            let q = match (count, i) {
                (2, _) => side * (i as f32 - 0.5) * 0.61 - Y * 0.23,
                (3, 0) => Y * 0.046,
                (3, _) => side * (i as f32 - 1.5) * 0.616 - Y * 0.45,
                _ => -Y * 0.37,
            };
            let start = q - d * 0.043;
            let v = |j: i32| {
                let a = j as f32 * 0.176;
                let w = (1.76 - 0.021 * (j * j) as f32) * s;
                (Y * a.cos() + side * a.sin()) * w
            };
            for j in -5..=5 {
                let end = start + v(j);
                let rib = buf(&mut m, Mat::Marble);
                rib.tint = if j % 2 == 0 {
                    WHITE
                } else {
                    vec3(1., 0.68, 0.49)
                };
                rib.tube(
                    &[start, start + v(j) * 0.56 - d * 0.092, end],
                    0.023,
                    0.197 * s,
                    8,
                );
                buf(&mut m, Mat::Gold).tube(
                    &[
                        start - d * 0.023,
                        start + v(j) * 0.56 - d * 0.147,
                        end - d * 0.051,
                    ],
                    0.009,
                    0.015,
                    6,
                );
            }
            ball(buf(&mut m, Mat::Ember), start - d * 0.069, 0.092);
        }
        rod(
            b,
            Mat::Gold,
            q + Y * 0.89 + d * 0.116,
            center + d * 0.115,
            0.078,
            WHITE,
        );
        buf(&mut m, Mat::Gold).tube(&[-d * 0.05, d * 0.16], 0.129, 0.119, 8);
    } else if button.sets.is_none() {
        let horn = buf(&mut m, Mat::Gold);
        for i in 0..12 {
            let a = i as f32 / 12.;
            let p = |k: f32| d * (k * 2. - 0.52) + Y * (0.82 * k * k - 0.11);
            horn.tube(
                &[p(a), p(a + 1. / 12.)],
                0.071 + 0.58 * a * a,
                0.074 + 0.58 * (a + 1. / 12.).powi(2),
                12,
            );
        }
        ring(
            buf(&mut m, Mat::Trim),
            d * 1.48 + Y * 0.71,
            (d + Y * 0.78).normalize(),
            0.68,
            0.057,
            20,
        );
        horn_foot(b, q);
    } else {
        let g = buf(&mut m, Mat::Gold);
        ring(g, Vec3::ZERO, d, 0.451, 0.052, 22);
        for i in 0..6 {
            let a = i as f32 * PI / 3.;
            let v = side * a.sin() + Y * a.cos();
            g.tube(&[Vec3::ZERO, v * 0.53], 0.062, 0.041, 6);
            g.tube(&[v * 0.52, v * 0.52 - d * 0.137], 0.059, 0.049, 6);
        }
        ball(
            buf(&mut m, if count == 0 { Mat::Glow } else { Mat::Ember }),
            -d * 0.052,
            0.112,
        );
        rod(
            b,
            Mat::Gold,
            q + Y * 0.95 + d * 0.245,
            center + d * 0.25,
            0.117,
            WHITE,
        );
        rod(b, Mat::Gold, center, center + d * 0.26, 0.109, WHITE);
    }
    if let Some(k) = button.sets {
        heights::moving(
            b,
            m,
            center,
            vec3(0.411, 0.41, 0.081),
            Quat::from_rotation_y(dir_yaw(d)),
            if k == Compass { -Y * 2.45 } else { -Y * 0.36 },
            k,
        );
    } else {
        for (mat, mesh) in m {
            b.buf(mat, q).append(&mesh, Mat4::from_translation(center));
        }
    }
}
fn horn_foot(b: &mut Builder, q: Vec3) {
    rod(b, Mat::Gold, q + Y * 0.98, q + Y * 1.38, 0.187, WHITE);
    b.hull_at(
        Frame3::at(q + Y * 1.45 + Z * 0.36),
        vec3(0.25, 0.39, 0.68),
        Surface::Stone,
    );
}
