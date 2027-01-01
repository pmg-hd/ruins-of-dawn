//! Enamel inlay and a fishmonger's sign with brass rails. The direction
//! of each eye, tail and raised fin survives the loss of colour.
use super::*;
use stone::*;
pub(super) const SIGN: Vec3 = vec3(-42., 8.87, 8.64);
pub(super) fn fish(scale: f32, tint: Vec3, crest: bool) -> Model {
    let mut m = Model::new();

    let mut body = Buf {
        tint,
        ..Default::default()
    };
    body.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.51),
            (0.089, -0.47),
            (0.244, -0.21),
            (0.34, 0.04),
            (0.31, 0.26),
            (0.231, 0.424),
            (0.094, 0.54),
            (0., 0.569),
        ],
        12,
        true,
    );
    buf(&mut m, Mat::Marble).append(
        &body,
        Mat4::from_scale(vec3(1., 1., 0.55)) * Mat4::from_rotation_z(-PI / 2.),
    );
    for k in [-1., 1.] {
        let shell = buf(&mut m, Mat::Marble);
        shell.tint = tint;
        shell.tube(
            &[-X * 0.46, vec3(-0.724, k * 0.27, -0.016)],
            0.132,
            0.026,
            6,
        );
        let eye = vec3(0.293, 0.062, k * 0.154);
        let a = buf(&mut m, Mat::Trim);
        ball(a, eye, 0.091);
        let g = buf(&mut m, Mat::Wood);
        g.tint = DARK;
        ball(g, eye + Z * k * 0.07, 0.052);
        let g = buf(&mut m, Mat::Gold);
        for i in 0..3 {
            let shift = 0.148 - i as f32 * 0.144;
            let curve = [
                vec3(shift, 0.205, k * 0.14),
                vec3(shift - 0.12, 0., k * 0.201),
                vec3(shift, -0.17, k * 0.141),
            ];
            g.tube(&curve, 0.023, 0.018, 7);
        }
        if crest || k > 0. {
            let g = buf(&mut m, Mat::Marble);
            g.tint = tint;
            g.tube(&[Y * k * 0.289, vec3(-0.26, 0.38 * k, 0.)], 0.128, 0.044, 6);
        }
    }
    let mut scaled = Model::new();
    for (mat, g) in m {
        buf(&mut scaled, mat).append(&g, Mat4::from_scale(Vec3::splat(scale)));
    }
    scaled
}
pub(super) fn motif(b: &mut Builder, m: &Model, p: Vec3, roll: f32, blue: bool) {
    let turn = Quat::from_rotation_z(roll) * Quat::from_rotation_y(if blue { PI } else { 0. });
    for (mat, g) in m {
        b.buf(*mat, p)
            .append(g, Mat4::from_rotation_translation(turn, p));
    }
}
pub(super) fn plaque(b: &mut Builder, p: Vec3, x: f32, top: f32, tone: Vec3) {
    let q = p + Y * (top * 0.5);
    solid(
        b,
        Mat::Wood,
        q + Z * 0.49,
        vec3(x + 0.68, top * 0.5, 0.51),
        WHITE,
    );
    painted(
        b,
        Mat::Marble,
        q - Z * 0.18,
        vec3(x, top * 0.5, 0.218),
        tone,
        0.111,
    );
    solid(
        b,
        Mat::Stone,
        p - Z * 0.582 + Y * 0.44,
        vec3(x + 0.49, 0.61, 1.05),
        vec3(0.728, 0.803, 0.812),
    );
    // The edge is wide enough to stand on. Include the inlay and
    // the shallow rail in the collision face, even above the base.
    let front = match p.x {
        x if x == G.x => 1.27,
        x if x == E.x => 1.267,
        _ if top > 10. => 1.62,
        _ => 0.814,
    };
    b.hull_at(
        Frame3::at(q - Z * front * 0.5),
        vec3(x, top * 0.5 - 0.047, front * 0.5),
        Surface::Stone,
    );
    let ledge = p - Z * 1.631;
    for (h, r, c) in [(0.116, 0.147, SEA), (0.848, 0.071, OCHRE)] {
        painted(
            b,
            Mat::Marble,
            ledge + Y * h,
            vec3(x + 0.543, r, 0.117),
            c,
            0.042,
        );
    }
    for i in -9..=9 {
        let q = ledge + Y * 0.516 + X * x * i as f32 * 0.106;
        let g = b.buf(Mat::Marble, q);
        g.tint = if i % 2 == 0 { BLUE } else { SEA };
        g.bevel_box(
            Frame3 {
                at: q,
                rot: Quat::from_rotation_z(PI * 0.25),
            },
            vec3(0.132, 0.132, 0.039),
            0.013,
        );
        g.tint = Vec3::ONE;
    }
    for s in [-1., 1.] {
        let end = p + X * (x + 0.31) * s;
        beam(b, end - Y * 0.4, end + Y * (top + 0.73), 0.228, WHITE);
        for y in [0.68, top - 0.59] {
            rod(
                b,
                Mat::Gold,
                end + Y * (y - 0.24),
                end + Y * y,
                0.292,
                WHITE,
            );
        }
        buoy(b, end - Z * 0.34 + Y * (top + 0.5), true);
        let bar = q + Y * (top - 0.29) * 0.5 * s;
        rod(
            b,
            Mat::Gold,
            bar - X * x - Z * 0.39,
            bar + X * x - Z * 0.39,
            0.071,
            WHITE,
        );
    }
}
pub(super) fn build(b: &mut Builder) {
    plaque(b, J + Z * 9.39, 6.46, 6.89, vec3(0.076, 0.18, 0.246));
    for y in [-0.91, 0.87] {
        let p = SIGN + Y * y;
        rod(b, Mat::Trim, p - X * 5.96, p + X * 5.96, 0.089, WHITE);
    }
    let coral = fish(0.77, RED, true);
    let blue = fish(0.77, SEA, false);
    for i in -3i32..=3 {
        let at = SIGN + X * i as f32 * 1.69;
        ring(b.buf(Mat::Gold, at), at + Z * 0.174, Z, 0.75, 0.031, 22);
        if i != 0 {
            let a = at + Y * 1.95;
            // The little row above the race is the finished inscription.
            motif(b, if i < 0 { &blue } else { &coral }, a, 0., i < 0);
            let d = -X * i.signum() as f32;
            let edge = at - Y * 1.89;
            for k in [-1., 1.] {
                rod(
                    b,
                    Mat::Trim,
                    edge - d * 0.35,
                    edge + d * 0.32 + Y * 0.29 * k,
                    0.057,
                    WHITE,
                );
            }
        }
    }
    for s in [-1., 1.] {
        let p = SIGN + X * 5.96 * s;
        lamp(b, p - Z * 1.48, vec3(1.457, 0.88, 0.32), 6.);
    }
    lesson(b);
}
pub(super) const SCORE: Vec3 = vec3(59., 6.98, 82.71);
pub(super) fn note(i: usize) -> Vec3 {
    SCORE + X * (2. - i as f32) * 2.78
}
fn lesson(b: &mut Builder) {
    plaque(b, E + Z * 8.71, 7.67, 7.89, BLUE);
    let fish = fish(0.653, OCHRE, true);
    for (i, n) in tide::LESSON.into_iter().enumerate() {
        let p = note(i);
        ring(b.buf(Mat::Gold, p), p + Z * 0.22, Z, 1.24, 0.074, 20);
        if i == 2 {
            medallion(b, p + Z * 0.21, 1.);
            let a = p + Z * 0.49;
            let crack = b.buf(Mat::Wood, p);
            crack.tint = DARK;
            crack.tube(
                &[
                    a + Y * 1.17 - X * 0.08,
                    a + X * 0.2 + Y * 0.42,
                    a - X * 0.34 - Y * 0.06,
                    a + X * 0.37 - Y * 0.67,
                    a + X * 0.15 - Y * 1.22,
                ],
                0.056,
                0.128,
                8,
            );
            crack.tint = Vec3::ONE;
        } else {
            for k in 0..=n {
                let a = p + Y * (k as f32 - n as f32 * 0.5) * 0.664;
                motif(b, &fish, a, -0.071, true);
            }
        }
        let p = p - Y * 1.65;
        ring(b.buf(Mat::Trim, p), p, Z, 0.297, 0.076, 14);
    }
    // The panel is missing its centre. A repeat under the arch has
    // the two fish that fell away, identified by the same seven rays.
    for j in [-4., -2., 0., 2., 4.] {
        let at = SCORE + X * j - Z * 1.04 + Y * 2.13;
        lamp(b, at, vec3(0.126, 0.925, 1.24), 5.8);
    }
}
pub(super) fn medallion(b: &mut Builder, p: Vec3, scale: f32) {
    for j in -3..=3 {
        let a = j as f32 * 0.226;
        let d = Y * a.cos() + X * a.sin();
        rod(
            b,
            Mat::Trim,
            p + d * scale * 1.26,
            p + d * scale * (if j % 2 == 0 { 1.6 } else { 1.48 }),
            scale * 0.057,
            WHITE,
        );
    }
}
pub(super) fn relief(b: &mut Builder, calf: &Model) {
    let at = SCORE - Y * 3.32 - X * 0.3 + Z * 0.138;
    let turn =
        Quat::from_rotation_y(PI) * Quat::from_rotation_z(0.075) * Quat::from_rotation_x(0.27);
    let frame = Mat4::from_scale_rotation_translation(vec3(1.09, 0.63, 0.32), turn, at);
    for (mat, g) in calf {
        let m = if *mat == Mat::Cloth {
            Mat::Plaster
        } else {
            *mat
        };
        b.buf(m, at).append(g, frame);
    }
}
