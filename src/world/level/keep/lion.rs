//! The two sun-bronze shutters slide into separate pockets. Above the
//! trolley court is the same beast in stone, jaws around the chain.
use super::*;
use livery::*;
use towers::*;
fn head(b: &mut Builder, p: Vec3, r: f32) {
    let mut mane = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let d = X * a.sin() + Y * a.cos();
        let side = Z.cross(d);
        mane.tube(
            &[
                p + d * r * 0.67,
                p + d * r * 1.226 + side * 0.143 * r - Z * r * 0.268,
                p + d * r * if i % 2 == 0 { 1.714 } else { 1.453 } + side * 0.23 * r,
            ],
            r * 0.261,
            r * 0.063,
            7,
        );
    }
    cast(b, Mat::Gold, p, &mane);
    let mut g = Buf {
        tint: IVORY,
        ..Default::default()
    };
    ball(&mut g, p, r);
    for k in [-1., 1.] {
        let x = X * k;
        let base = p - Z * r * 0.626;
        let eye = base + x * r * 0.493 + Y * r * 0.126;
        let ear = p + x * r * 0.689 + Y * r * 0.641;
        ball(&mut g, ear, r * 0.354);
        ball(
            &mut g,
            base + x * r * 0.234 - Y * r * 0.352 - Z * r * 0.342,
            r * 0.376,
        );
        g.tube(
            &[
                eye + x * r * 0.369 + Y * r * 0.377,
                eye - Z * r * 0.361 + Y * r * 0.21,
                base - Z * r * 0.42,
            ],
            r * 0.161,
            r * 0.136,
            7,
        );
        ball(b.buf(Mat::Trim, p), eye - Z * r * 0.231, r * 0.189);
        ball(b.buf(Mat::Ember, p), eye - Z * r * 0.416, r * 0.086);
        g.tube(
            &[
                base + x * r * 0.42 - Z * r * 0.44 - Y * r * 0.379,
                base + x * r * 0.37 - Z * r * 0.526 - Y * r * 0.857,
            ],
            r * 0.131,
            r * 0.021,
            8,
        );
    }
    cast(b, Mat::Stone, p, &g);
    let tip = p - Z * r * 1.243 - Y * r * 0.201;
    let mut nose = Buf {
        tint: INK,
        ..Default::default()
    };
    nose.tube(
        &[tip - Y * r * 0.092, tip + Y * r * 0.118],
        r * 0.137,
        r * 0.311,
        8,
    );
    cast(b, Mat::Trim, p, &nose);
    let mut bit = Buf::default();
    ring(
        &mut bit,
        p - Z * r * 1.048 - Y * r * 0.933,
        Z,
        r * 0.483,
        r * 0.075,
        23,
    );
    cast(b, Mat::Gold, p, &bit);
}
fn shutters(b: &mut Builder) {
    for (s, key, mark, shade) in [(-1., WestHalf, 0, PINE), (1., EastHalf, 1, WINE)] {
        let p = B + X * s * 2.35 + Z * 8.461 + Y * 2.574;
        let mut m = Model::new();
        let h = vec3(2.318, 2.674, 0.237);
        box_at(&mut m, Mat::Trim, Vec3::ZERO, h, shade);
        for k in [-1., 1.] {
            let q = Z * k * 0.34;
            let g = part(&mut m, Mat::Gold, IVORY);
            ring(g, q, Z, 1.806, 0.127, 32);
            for x in [-1., 1.] {
                g.tube(
                    &[q + X * x * 2.06 - Y * 2.44, q + X * x * 2.06 + Y * 2.37],
                    0.059,
                    0.062,
                    7,
                );
            }
            let mut badge = Buf::default();
            heraldry::crest(&mut badge, Vec3::ZERO, mark, 1.438);
            part(&mut m, Mat::Marble, IVORY).append(
                &badge,
                Mat4::from_rotation_translation(
                    Quat::from_rotation_y(if k < 0. { 0. } else { PI }),
                    q + Z * k * 0.141,
                ),
            );
        }
        heights::moving(b, m, p, h, Quat::IDENTITY, X * s * 5.061, key);
        let jamb = B + X * s * 5.329 + Z * 8.431;
        tube(
            b,
            jamb - Y * 1.03,
            jamb + Y * 9.65,
            0.627,
            Mat::Stone,
            IVORY,
        );
        let trim = jamb - Z * 0.73;
        tube(b, trim, trim + Y * 7.83, 0.184, Mat::Gold, IVORY);
        for y in [0.42, 5.26, 7.24] {
            let a = jamb + Y * y;
            tube(b, a, a + Y * 0.299, 0.877, Mat::Marble, IVORY);
        }
    }
    head(b, B + Z * 7.824 + Y * 7.467, 1.37);
}
// The stalled wagon is just high enough to reach the lion keeper's workbench.
fn rostrum(b: &mut Builder) {
    let platform = G + vec3(-8.42, 2.91, 7.79);
    slab(b, platform, 4.16, 3.62, 0.654, Mat::PavingDeep);
    solid(
        b,
        Mat::StoneDeep,
        platform - Y * 1.731,
        vec3(4.051, 1.246, 3.499),
        IVORY,
    );
    let lip = platform + X * 4.16 - Z * 3.62 + Y * 0.027;
    b.ledge(lip + Z * 0.048, lip + Z * 3.288, X, true);
    for n in [0.434, 2.972, 5.806] {
        let q = lip + Z * n - X * 0.195;
        tube(b, q - Y * 3., q - Y * 0.61, 0.224, Mat::Stone, IVORY);
        tube(b, q - Y * 0.95, q - Y * 0.693, 0.29, Mat::Gold, IVORY);
    }
    let beacon = platform - X * 2.89 - Z * 2.42;
    brazier(b, beacon, true);
    for s in [-1., 1.] {
        let p = platform - X * 3.941 + Z * 3.16 * s;
        tube(b, p - Y * 0.05, p + Y * 1.172, 0.18, Mat::Stone, IVORY);
        ball(b.buf(Mat::Gold, p), p + Y * 1.18, 0.232);
    }
    crenels(b, platform - X * 3.944, -X, 4.967);
}
fn court(b: &mut Builder) {
    rostrum(b);
    let lintel = G + Z * 0.627 + Y * 7.5;
    head(b, lintel, 2.461);
    for s in [-1., 1.] {
        let a = G + X * s * 9.823 + Y * 8.45;
        standard(b, a, -Z, 1.776, 6.729, if s < 0. { 0 } else { 1 });
        ivy(
            b,
            a + X * s * 2.485 + Y * 0.216 - Z * 0.033,
            -Z,
            0.96,
            7.149,
        );
        let q = G + X * s * 10.38 - Z * 7.311;
        tower(b, q, 2.527, 15.56, false, 2);
        bay(
            b,
            G + X * s * 12. - Z * 6.37,
            X * s,
            13.79,
            7.13,
            14.721,
            1.21,
        );
        brazier(b, G + X * s * 6.469 - Z * 11.116, s > 0.);
        let p = G + X * s * 9.342 + Z * 4.67;
        loophole(b, p + Y * 4.716, Z, 1.17, 2.11, true);
    }
    // Bracket above the trolley. The chain is visibly anchored to the track end.
    for p in [G + vec3(-2.64, 0., -9.177), G + vec3(-2.64, 0., 11.663)] {
        for s in [-1., 1.] {
            let q = p + X * s * 0.787;
            solid(
                b,
                Mat::Wood,
                q + Y * 0.411,
                vec3(0.226, 0.514, 0.174),
                STORM,
            );
            ball(b.buf(Mat::Gold, p), q + Y * 0.717, 0.269);
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    shutters(b);
    court(b);
    for (p, c, k) in [(D, PINE, 0), (F, WINE, 1)] {
        let face = p + Z * 9.741;
        let mut m = Model::new();
        let g = part(&mut m, Mat::Trim, c);
        let a = Frame3 {
            at: Vec3::ZERO,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        };
        g.lathe(
            a,
            &[
                (0., -0.238),
                (2.428, -0.238),
                (2.47, 0.143),
                (2.26, 0.287),
                (0., 0.33),
            ],
            24,
            false,
        );
        ring(
            part(&mut m, Mat::Gold, IVORY),
            -Z * 0.288,
            Z,
            2.22,
            0.147,
            22,
        );
        heraldry::crest(part(&mut m, Mat::Marble, IVORY), -Z * 0.501, k, 1.722);
        heights::moving(
            b,
            m,
            face + Y * 3.87,
            vec3(1.974, 1.968, 0.357),
            Quat::IDENTITY,
            -Y * 7.421,
            if k == 0 { WestHalf } else { EastHalf },
        );
        solid(
            b,
            Mat::StoneDeep,
            face + Y * 4.31 + Z,
            vec3(4.32, 4.451, 0.561),
            IVORY,
        );
        for s in [-1., 1.] {
            let q = face + X * s * 3.417;
            tube(b, q - Y * 0.61, q + Y * 8.381, 0.51, Mat::Stone, IVORY);
            brazier(b, q - Z * 3.644, k != 0);
            let r = q + X * s * 3.127 + Y * 8.957;
            let post = r + Z * 1.032;
            tube(
                b,
                post - Y * 9.091,
                post + Y * 0.474,
                0.295,
                Mat::Wood,
                STORM,
            );
            girder(
                b,
                post - X * s * 3.415,
                post + X * s * 1.963,
                0.181,
                0.206,
                Mat::Wood,
                IVORY,
            );
            girder(
                b,
                post - Y * 2.23,
                post - X * s * 2.19,
                0.079,
                0.137,
                Mat::Wood,
                STORM,
            );
            standard(b, r, -Z, 1.46, 6.47, k);
        }
        masonry::arch(b, face + Y * 6.012, Z, 3.48, 4.547, 0.537, IVORY);
        tower(b, face + X * 9.14 + Z * 6.821, 6.131, 17.14, k == 0, k);
        tower(b, face - X * 10.315 + Z * 5.79, 4.54, 22.74, k == 1, k);
        for s in [-1., 1.] {
            let q = p - Z * 8.851 + X * s * 11.583;
            bed(b, q, 1.634, 717 + s as i32 + k as i32 * 13);
        }
    }
}
