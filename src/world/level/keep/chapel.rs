//! The rose closes a circle of light. Bands with the same geometry run
//! back along the nave to a narrow opening under the western choir stall.
use super::super::craft::flora::tuft;
use super::*;
use livery::*;
use towers::*;
fn rib(b: &mut Builder, a: Vec3, boss: Vec3) {
    let path = [
        a,
        a.lerp(boss, 0.126) + Y * 2.776,
        a.lerp(boss, 0.316) + Y * 3.423,
        a.lerp(boss, 0.592) + Y * 2.396,
        boss,
    ];
    let mut g = Buf::default();
    g.tube(&path, 0.593, 0.278, 8);
    cast(b, Mat::StoneDeep, boss, &g);
}
fn gem_window(b: &mut Builder, q: Vec3, d: Vec3, r: f32) {
    let side = Y.cross(d);
    let mut g = Buf::default();
    for i in 0..14 {
        let a = TAU * i as f32 / 14.;
        let u = side * a.cos() + Y * a.sin();
        g.tint = [PINE, LAKE, WINE, BRASS, LAKE, WINE, LAKE][i % 7];
        g.tube(
            &[q + u * r * 0.19, q + u * r * 0.914],
            r * 0.061,
            r * 0.198,
            5,
        );
        let edge = side * (a + 0.215).cos() + Y * (a + 0.215).sin();
        rod(
            b,
            Mat::Trim,
            q + d * 0.369,
            q + edge * r + d * 0.231,
            0.058,
            INK,
        );
    }
    b.buf(Mat::Cloth, q).append(&g, Mat4::IDENTITY);
    ring(b.buf(Mat::Gold, q), q, d, r, 0.194, 25);
    ball(b.buf(Mat::Ember, q), q + d * 0.274, r * 0.219);
}
pub(super) fn build(b: &mut Builder) {
    for k in [-1., 1.] {
        for z in [-10., 0., 10.] {
            let foot = C + vec3(k * 12.096, 0., z);
            if k < 0. && z < 0. {
                continue;
            }
            bay(
                b,
                foot,
                k * X,
                9.983,
                6.86,
                15.044,
                if k > 0. && z == 0. { 0. } else { 1.251 },
            );
            if z != 0. || k < 0. {
                gem_window(b, foot + Y * 8.81, -X * k, 2.793);
                for j in [-1., 1.] {
                    let q = foot - X * k * 0.169 + Z * 1.34 * j;
                    tube(b, q + Y * 1.31, q + Y * 6.64, 0.177, Mat::Gold, IVORY);
                }
            }
        }
        for z in [-13.014, -5.659, 5.471, 13.32] {
            let toe = C + vec3(k * 10.386, 0., z);
            if z >= 12. && k < 0. {
                continue;
            }
            tube(
                b,
                toe - Y * 0.623,
                toe + Y * 9.398,
                0.621,
                Mat::Marble,
                IVORY,
            );
            for j in [-1., 1.] {
                let p = toe + X * k * 0.327 + Z * j * 0.621;
                tube(b, p, p + Y * 10.115, 0.229, Mat::StoneDeep, IVORY);
            }
            for h in [0.61, 1.026, 7.3, 8.252] {
                let u = toe + Y * h;
                let mut collar = Buf::default();
                collar.lathe(
                    Frame3::at(u),
                    &[
                        (0.519, -0.032),
                        (0.803, 0.),
                        (0.862, 0.079),
                        (0.847, 0.214),
                        (0.804, 0.273),
                        (0.537, 0.307),
                    ],
                    16,
                    false,
                );
                cast(b, Mat::StoneDeep, u, &collar);
            }
            rib(
                b,
                toe + Y * 8.34,
                C + vec3(0., 16.614, if z < 0. { -8.62 } else { 7.27 }),
            );
            if z.abs() < 10. {
                sconce(b, toe - X * k * 1.032 + Y * 2.74, -X * k, false);
            }
        }
        let edge = C + X * k * 14.612 + Y * 14.528;
        let peak = C + Y * 22.892;
        for z in [-9.88, 9.88] {
            let a = edge + Z * z;
            let c = peak + Z * z;
            let mut g = Buf::default();
            let f = Frame3 {
                at: a.lerp(c, 0.5),
                rot: Quat::from_rotation_arc(X, (c - a).normalize()),
            };
            g.bevel_box(f, vec3(a.distance(c) * 0.5, 0.313, 5.331), 0.069);
            cast(b, Mat::Tiles, a, &g);
            for j in [-1., 1.] {
                let d = Z * j * 5.279;
                tube(b, a + d, c + d, 0.33, Mat::Gold, IVORY);
            }
        }
        tower(b, C + vec3(k * 13.864, 0., -15.48), 3.883, 18.41, true, 2);
        let q = C + vec3(6.21 * k, 0., -10.63);
        for i in 0..4 {
            let p = q + Z * i as f32 * 1.62;
            solid(
                b,
                Mat::Wood,
                p + Y * 0.469,
                vec3(1.436, 0.109, 0.404),
                IVORY,
            );
            solid(
                b,
                Mat::Wood,
                p + Y * 0.64 - Z * 0.341,
                vec3(1.417, 0.721, 0.095),
                IVORY,
            );
        }
        standard(b, C + vec3(k * 6.84, 15.71, 10.098), -Z, 1.109, 8.44, 2);
    }
    let q = C - Z * 14.;
    bay(b, q, -Z, 25.76, 14.98, 21.88, 3.64);
    gem_window(b, q + Y * 12.73, Z, 5.14);
    solid(
        b,
        Mat::StoneDeep,
        C + vec3(5.87, 9.821, 13.63),
        vec3(7.38, 10.373, 0.893),
        STORM,
    );
    tower(b, C + vec3(4.64, 0., 19.49), 6.59, 24.29, true, 2);
    let arc = C + vec3(-3.371, 12.53, 13.748);
    tube(b, arc, arc + Y * 7.16, 1.84, Mat::Stone, IVORY);
    for s in [-1., 1.] {
        let boss = C + vec3(0., 16.614, if s > 0. { 7.27 } else { -8.62 });
        ball(b.buf(Mat::Gold, boss), boss, 0.842);
        tube(b, boss, boss + Y * 6.69, 0.366, Mat::Wood, IVORY);
        let start = C + vec3(s * 3.91, 17.34, 2.34);
        let finish = C + vec3(s * 3.711, 0., -2.65);
        b.level.shafts.push((start, finish, 2.917));
        lamp(
            b,
            finish + Y * 2.92,
            if s > 0. { LAKE * 5.2 } else { WINE * 4.8 },
            9.6,
        );
    }
    // An incised half sun on each side of the crawl space.
    let grate = C + vec3(-12.016, 0., -7.42);
    solid(
        b,
        Mat::StoneDeep,
        grate + Y * 7.991,
        vec3(0.964, 6.763, 3.516),
        IVORY,
    );
    for k in [-1., 1.] {
        let q = grate + Z * k * 2.587;
        solid(
            b,
            Mat::Marble,
            q + Y * 1.106,
            vec3(1.181, 1.323, 0.781),
            IVORY,
        );
        let h = q + X * 1.294 + Y * 1.33;
        ring(b.buf(Mat::Gold, h), h, X, 0.426, 0.064, 17);
        for j in 0..9 {
            let a = TAU * j as f32 / 9.;
            let d = Y * a.cos() + Z * a.sin();
            rod(b, Mat::Gold, h + d * 0.437, h + d * 0.63, 0.044, IVORY);
        }
    }
    heights::lift(
        b,
        grate + Y * 0.58,
        vec3(0.266, 0.699, 1.91),
        Mat::Wood,
        Y * 2.33,
        ChoirStep,
    );
    crenels(b, C + vec3(-17.39, 0., -7.411), X, 7.);
    for k in [-1., 1.] {
        let p = C + vec3(-15.641, 0., -7.42 + 3.192 * k);
        brazier(b, p, true);
        tuft(b, p + Z * 0.63, 0.746, 920 + k as i32);
    }
    // Procession down into an open cemetery, then under half the moat.
    for i in 0..5 {
        for k in [-1., 1.] {
            let p = L + vec3(
                -9.836 + 4.006 * i as f32,
                0.,
                k * (9.321 + terrain::hash(i, 28, 81) * 1.931),
            );
            let mut g = Buf {
                tint: IVORY,
                ..Default::default()
            };
            g.lathe(
                Frame3::at(p),
                &[
                    (1.17, -0.42),
                    (1.16, 0.274),
                    (0.87, 0.46),
                    (0.67, 0.97),
                    (0.49, 1.157),
                    (0., 1.158),
                ],
                7,
                false,
            );
            cast(b, Mat::Stone, p, &g);
            let q = p + Y * 1.79;
            solid(b, Mat::StoneDeep, q, vec3(0.331, 0.96, 0.126), IVORY);
            let mut loop_edge = Buf::default();
            ring(&mut loop_edge, q + Y * 0.287, Z, 0.714, 0.081, 17);
            cast(b, Mat::Gold, q, &loop_edge);
            tuft(b, p - X * 0.931, 1.31, i * 76 + k as i32);
        }
    }
}
