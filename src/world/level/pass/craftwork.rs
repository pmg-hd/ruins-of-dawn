//! Joinery of the pass. The eaves roll up at the corners. Snow settles
//! between copper seams and projects over the two ends of the ridge.
use super::*;

pub(super) fn rod(b: &mut Builder, a: Vec3, c: Vec3, r: f32, m: Mat, color: Vec3) {
    let g = b.buf(m, a);
    g.tint = color;
    g.tube(&[a, c], r, r, 8);
    g.tint = Vec3::ONE;
}
pub(super) fn beam(b: &mut Builder, a: Vec3, c: Vec3, r: f32, color: Vec3) {
    let mut part = Buf {
        tint: color,
        ..Default::default()
    };
    part.tube(&[a, c], r, r, 8);
    b.mesh_hull(&part, Surface::Wood);
    b.buf(Mat::Wood, a).append(&part, Mat4::IDENTITY);
}
pub(super) fn gold(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
    rod(b, a, c, r, Mat::Trim, Vec3::ONE);
}
pub(super) fn circle(g: &mut Buf, p: Vec3, n: Vec3, r: f32, thick: f32, steps: usize) {
    let u = if n.y.abs() > 0.99 {
        X
    } else {
        Y.cross(n).normalize()
    };
    let v = n.cross(u);
    let points: Vec<_> = (0..=steps)
        .map(|i| {
            let a = TAU * i as f32 / steps as f32;
            p + (u * a.cos() + v * a.sin()) * r
        })
        .collect();
    g.tube(&points, thick, thick, 7);
}
pub(super) fn icicle(b: &mut Builder, p: Vec3, h: f32, r: f32) {
    let g = b.buf(Mat::Marble, p);
    g.tint = vec3(0.61, 0.93, 1.17);
    g.tube(
        &[p, p - Y * h * 0.42, p - Y * h + X * h * 0.047],
        r,
        0.009,
        6,
    );
    g.tint = Vec3::ONE;
}
pub(super) fn lamp(b: &mut Builder, p: Vec3, color: Vec3, r: f32) {
    b.level.lamps.push(PointLight {
        pos: p,
        color,
        radius: r,
    });
}

pub(super) fn lantern(b: &mut Builder, p: Vec3, h: f32, bright: bool) {
    let c = Frame3::at(p);
    let g = b.buf(Mat::Ember, p);
    g.tint = if bright {
        vec3(1., 0.59, 0.19)
    } else {
        vec3(0.97, 0.28, 0.15)
    };
    let profile = [
        (0., -0.7),
        (0.48, -0.57),
        (0.62, -0.24),
        (0.62, 0.24),
        (0.48, 0.57),
        (0., 0.7),
    ];
    g.lathe(c, &profile.map(|(x, y)| (x * h, y * h)), 12, true);
    g.tint = Vec3::ONE;
    for s in [-1., 1.] {
        let q = p + Y * h * 0.64 * s;
        gold(b, q - Y * h * 0.127, q + Y * h * 0.127, 0.54 * h);
    }
    for i in 0..6 {
        let u = yaw_dir(i as f32 * TAU / 6.) * h;
        let line = profile.map(|(x, y)| p + u * x + Y * y * h);
        b.buf(Mat::Wood, p).tube(&line, 0.043 * h, 0.041 * h, 5);
    }
    rod(
        b,
        p - Y * h * 0.75,
        p - Y * h * 1.39,
        h * 0.082,
        Mat::Cloth,
        RED,
    );
    if bright {
        lamp(b, p - Y * h * 0.71, vec3(2.22, 0.79, 0.19), h * 7.21);
    }
}

pub(super) fn roof(b: &mut Builder, p: Vec3, w: f32, d: f32, rise: f32, tone: Vec3) {
    let large = w.max(d);
    let width = w.min(d);
    let axis = if w >= d { X } else { Z };
    let side = axis.cross(Y);
    let length = large - width * 0.56;
    let curve = |v: f32| 0.08 * v + 0.92 * v * v;
    let at = |u: f32, v: f32, k: f32| {
        let x = large + (length - large) * v;
        let end = u.abs().powi(6) * (1. - v * 0.5);
        p + axis * u * x
            + side * (k * width * (1. - v))
            + Y * (rise * curve(v) + end * width * 0.265 + u * u * 0.21)
    };
    for k in [-1., 1.] {
        let a = |u: f32, v: f32| at((u * 2. - 1.) * k, v, k);
        let skin = b.buf(Mat::Tiles, p);
        skin.tint = tone;
        skin.surface(24, 7, a);
        skin.tint = Vec3::ONE;
        let shadow = b.buf(Mat::Wood, p);
        shadow.tint = CEDAR;
        shadow.surface(18, 5, |u, v| a(1. - u, v) - Y * 0.38);
        shadow.tint = Vec3::ONE;
        for h in [0., -0.36] {
            let rim: Vec<_> = (0..=18).map(|i| a(i as f32 / 18., 0.) + Y * h).collect();
            b.buf(if h == 0. { Mat::Trim } else { Mat::Wood }, p)
                .tube(&rim, 0.23, 0.23, 8);
        }
        let n = (large * 1.91).round() as i32;
        for j in 0..=n {
            let s = j as f32 / n as f32;
            let pts = [0., 0.17, 0.39, 0.62, 0.86, 1.].map(|v| a(s, v) + Y * 0.061);
            let g = b.buf(if j % 5 == 0 { Mat::Gold } else { Mat::Wood }, p);
            g.tube(&pts, 0.111, 0.075, 6);
            if j % 3 == 1 {
                let h = terrain::hash(j, p.y as i32, p.x as i32);
                icicle(b, pts[0] - Y * 0.19, 0.47 + h * 1.65, 0.17);
            }
        }
        // The snow line recedes on the sunnier slope.
        let drift = if k < 0. { 0.33 } else { 0.67 };
        b.buf(Mat::Marble, p).surface(29, 6, |u, v| {
            let border = drift + 0.041 * (u * 33.).sin() + 0.047 * (u * 16.).cos();
            let r = v * border;
            a(u, r) + Y * (0.137 + 0.237 * (1. - v * v) + 0.054 * (u * 24.).sin())
        });
        // Close the hips and insert a brace beneath the high end.
        let hip = |u: f32, v: f32| at(k, v, (1. - 2. * u) * k);
        let g = b.buf(Mat::Wood, p);
        g.tint = RED;
        g.surface(9, 7, |u, v| hip(u, v * 0.993));
        g.tint = Vec3::ONE;
        for s in [-1., 1.] {
            let ridge = [0., 0.25, 0.5, 0.75, 1.].map(|v| at(k, v, s) + Y * 0.1);
            b.buf(Mat::Gold, p).tube(&ridge, 0.22, 0.19, 7);
            let high = ridge[0];
            let bud = high + axis * k * 0.76 + Y * 0.91;
            b.buf(Mat::Trim, p).tube(
                &[high, high + axis * k * 0.63 + Y * 0.31, bud],
                0.32,
                0.056,
                8,
            );
        }
    }
    let ridge = p + Y * (rise + 0.31);
    rod(
        b,
        ridge - axis * length,
        ridge + axis * length,
        0.32,
        Mat::Gold,
        Vec3::ONE,
    );
    for k in [-1., 1.] {
        let q = ridge + axis * k * (length - 0.2);
        b.buf(Mat::Trim, q).lathe(
            Frame3::at(q),
            &[
                (0.29, -0.34),
                (0.37, 0.3),
                (0.25, 0.57),
                (0.48, 0.72),
                (0.34, 1.03),
                (0., 1.63),
            ],
            9,
            true,
        );
    }
}

pub(super) fn grip(b: &mut Builder, p: Vec3, d: Vec3, button: Device, i: usize) {
    b.usable(UseKind::Device(button), p, -d, button.needs.is_none());
    let a = p + d * 0.82;
    let side = Y.cross(d);
    let mut cup = Buf {
        tint: if i == 0 { RED } else { TEAL },
        ..Default::default()
    };
    cup.lathe(
        Frame3::at(a),
        &[
            (0.54, -0.22),
            (0.62, 0.16),
            (0.41, 0.31),
            (0.28, 0.73),
            (0.57, 0.88),
            (0.63, 0.98),
            (0., 0.98),
        ],
        10,
        false,
    );
    b.mesh_hull(&cup, Surface::Stone);
    b.buf(Mat::Wood, a).append(&cup, Mat4::IDENTITY);
    gold(b, a + Y * 0.84, a + Y * 0.94, 0.64);
    for j in 0..i {
        let bead = a + Y * 0.96 + side * (j as f32 - (i - 1) as f32 * 0.5) * 0.167 - d * 0.32;
        b.buf(Mat::Ember, a)
            .tube(&[bead, bead + Y * 0.085], 0.064, 0.05, 7);
    }
    let mut m = Model::new();
    if button.sets == Some(EngravedChime) {
        chimes::bronze(buf(&mut m, Mat::Gold), Vec3::ZERO, 0.363);
        circle(buf(&mut m, Mat::Trim), Y * 0.51, Z, 0.173, 0.052, 12);
        circle(buf(&mut m, Mat::Glow), -Y * 0.19, Y, 0.326, 0.042, 17);
        circle(buf(&mut m, Mat::Wood), Y * 0.17, Y, 0.264, 0.046, 17);
        heights::moving(
            b,
            m,
            a + Y * 1.54,
            vec3(0.32, 0.43, 0.32),
            Quat::IDENTITY,
            -Y * 2.42,
            EngravedChime,
        );
        return;
    }
    let stem = buf(&mut m, Mat::Trim);
    stem.tube(&[-Y * 0.29, Y * 0.06], 0.129, 0.149, 9);
    stem.tube(&[-side * 0.5, side * 0.5], 0.114, 0.11, 9);
    let bead = buf(&mut m, Mat::Glow);
    bead.lathe(
        Frame3::at(Vec3::ZERO),
        &[(0., -0.17), (0.21, 0.), (0., 0.26)],
        6,
        false,
    );
    if let Some(key) = button.sets {
        heights::moving(
            b,
            m,
            a + Y * 1.24,
            vec3(0.46, 0.17, 0.13),
            Quat::from_rotation_y(dir_yaw(d)),
            -Y * 0.49,
            key,
        );
    } else {
        for (mat, g) in m {
            b.buf(mat, a)
                .append(&g, Mat4::from_translation(a + Y * 1.24));
        }
    }
}
