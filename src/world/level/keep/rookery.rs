//! The last stair and the king's table. The paving climbs with the
//! actual treads. The two west towers have rook crowns. An open lantern
//! framed by eight ribs leaves the board and the eagle in daylight.
use super::*;
use livery::*;
use towers::*;

fn runner(b: &mut Builder, from: Vec3, to: Vec3, color: Vec3) {
    let a = (to - from).with_y(0.).normalize();
    let side = Y.cross(a);
    let count = ((to.y - from.y) / 0.206).ceil();
    let delta = (to - from) / count;
    let run = a * delta.dot(a);
    let uv = [[0., 0.], [0., 1.], [1., 1.], [1., 0.]];
    let mut mat = Buf::default();
    for i in 0..count as i32 {
        let toe = from + delta * i as f32 + Y * (delta.y * 0.5 + 0.026) - a * 0.03;
        for (x, w, c) in [
            (0., 0.997, color),
            (-1.132, 0.072, BRASS),
            (1.132, 0.072, BRASS),
        ] {
            mat.tint = c;
            let p = toe + side * (x - w);
            let q = toe + side * (x + w);
            mat.quad([p, q, q + run, p + run], Y, uv, [0.813, 0.813, 1., 1.]);
            let y = Y * delta.y;
            mat.quad([p, q, q - y, p - y], -a, uv, [0.881, 0.881, 0.551, 0.551]);
        }
        if i % 7 == 3 {
            let p = toe + run * 0.41 + Y * 0.017;
            for s in [-1., 1.] {
                let q = p + side * 0.665 * s;
                mat.tint = BRASS;
                mat.quad(
                    [
                        p + run * 0.41,
                        q + run * 0.019,
                        q - run * 0.209,
                        p + run * 0.093,
                    ],
                    Y,
                    uv,
                    [1., 0.851, 0.831, 0.971],
                );
            }
        }
    }
    b.buf(Mat::Cloth, from).append(&mat, Mat4::IDENTITY);
}

fn ascent(b: &mut Builder) {
    let a = vec3(-6., 24., 85.5);
    let turn = vec3(-6., 32.5, 99.5);
    let bend = turn + vec3(6., 0., 3.6);
    runner(b, a, turn, LAKE);
    runner(b, bend, O - Z * 12., LAKE);
    runner(b, O - X * 23., H + X * 19., WINE);
    for (p, q) in [(a, turn), (bend, O - Z * 12.)] {
        for s in [-1., 1.] {
            for j in 0..3 {
                let r = p.lerp(q, 0.173 + 0.37 * j as f32) + X * s * 3.731;
                let lip = r + Y * 1.426;
                tube(b, r.with_y(-15.32), lip, 0.588, Mat::StoneDeep, IVORY);
                tube(b, lip - Y * 0.73, lip, 0.722, Mat::Marble, IVORY);
                if j == 1 || s < 0. {
                    lantern(b, lip + Y * 0.234, j == 1);
                } else {
                    let mut finial = Buf::default();
                    ball(&mut finial, lip + Y * 0.33, 0.461);
                    cast(b, Mat::Gold, lip, &finial);
                }
            }
        }
    }
    let p = turn - X * 5.76 + Z * 8.93;
    tower(b, p, 5.371, 19.179, true, 2);
    let q = p - Z * 5.369;
    standard(b, q + Y * 12.462, -Z, 1.847, 9.113, 2);
    ivy(b, q + Y * 9.729 + X * 1.825, -Z, 1.83, 8.542);
    let face = turn + vec3(1.129, 0., 4.238);
    crenels(b, face - X * 3.164, Z, 6.731);
    let back = turn + vec3(5.943, 0., -0.443);
    crenels(b, back, -Z, 6.481);
    tube(
        b,
        turn + vec3(-4.421, -1.279, 1.),
        turn + vec3(-4.421, 7.915, 1.),
        0.317,
        Mat::Wood,
        STORM,
    );
    pennon(b, turn + vec3(-4.421, 7.86, 1.), 6.284, LAKE);

    // Leave the upper and lower station mouths entirely open.
    let p = O + X * 12.671;
    bay(b, p, X, 17.041, 9.473, 11.382, 1.74);
    ivy(b, p + Y * 11.714 - X * 0.711 - Z * 5.926, -X, 1.873, 8.211);
    tower(b, O + vec3(12.712, 0., 12.53), 4.659, 15.673, false, 2);
    for k in [-1., 1.] {
        let foot = O + vec3(k * 7.719, 0., 8.277);
        let clan = if k > 0. { 2 } else { 1 };
        bed(b, foot, 1.943, 81 + k as i32);
        let a = O + vec3(k * 10.613, 0., 12.539);
        tube(b, a.with_y(-16.145), a + Y * 13.13, 0.351, Mat::Wood, STORM);
        girder(
            b,
            a + Y * 8.466,
            a - X * k * 2.34 + Y * 10.933,
            0.172,
            0.144,
            Mat::Wood,
            IVORY,
        );
        girder(
            b,
            a + Y * 10.89 + X * k * 0.312,
            a + Y * 10.89 - X * k * 4.409,
            0.146,
            0.151,
            Mat::Wood,
            STORM,
        );
        standard(
            b,
            a - X * k * 2.079 + Y * 10.699 - Z * 0.696,
            -Z,
            1.627,
            6.513,
            clan,
        );
        pennon(b, a + Y * 12.934, 4.862, if k > 0. { LAKE } else { WINE });
        brazier(b, O + vec3(k * 4.913, 0., -7.613), false);
    }
    let post = O - X * 12.164 - Z * 10.074;
    tower(b, post, 3.851, 12.403, false, 2);
    // Window cut through the wall above the first bend in the stair.
    let q = O - Z * 11.636;
    bay(b, q, -Z, 10.747, 7.198, 12.865, 0.);
    let lintel = q + Y * 12.938;
    courts::roof(b, lintel + Y * 0.612, X, 3.147, 5.643, 3.274);
    let mut cap = Buf {
        tint: BRASS,
        ..Default::default()
    };
    heraldry::crest(&mut cap, Vec3::ZERO, 2, 1.865);
    b.buf(Mat::Gold, q)
        .append(&cap, Mat4::from_translation(lintel - Y * 1.74 - Z * 0.742));
}

fn lantern_roof(b: &mut Builder) {
    // Radial trusses, two rows of nesting holes and a ring open to the sky.
    let center = H + Y * 19.84;
    for (h, r, w) in [
        (0., 4.089, 0.219),
        (1.96, 3.511, 0.251),
        (-7.123, 12.366, 0.251),
    ] {
        ring(b.buf(Mat::Gold, center), center + Y * h, Y, r, w, 48);
    }
    for i in 0..8 {
        let angle = (i as f32 + 0.5) * PI / 4.;
        let d = vec3(angle.sin(), 0., angle.cos());
        let side = Y.cross(d);
        let base = H + d * 12.336;
        let spring = base + Y * 12.674;
        let mut g = Buf::default();
        g.lathe(
            Frame3::yaw(base, angle),
            &[
                (1.139, -0.314),
                (1.153, 0.616),
                (0.83, 1.18),
                (0.576, 2.056),
                (0.489, 10.787),
                (0.856, 11.621),
                (1.049, 12.372),
                (0.947, 12.891),
                (0., 13.201),
            ],
            10,
            false,
        );
        cast(b, Mat::Marble, base, &g);
        for s in [-1., 1.] {
            let a = base + side * s * 0.551;
            tube(b, a + Y * 0.327, a + Y * 12.854, 0.187, Mat::Trim, BRASS);
            let mut beam = Buf {
                tint: IVORY,
                ..Default::default()
            };
            let curve: Vec<_> = (0..=16)
                .map(|j| {
                    let t = j as f32 / 16.0;
                    spring + side * s * (0.501 - 0.382 * t) - d * 8.276 * t * t
                        + Y * 7.17 * (1.603 * t - 0.603 * t * t)
                })
                .collect();
            beam.tube(&curve, 0.362, 0.203, 9);
            cast(b, Mat::StoneDeep, spring, &beam);
        }
        // Between ribs, a fan of leaded panels shades every second bay.
        if i % 2 == 0 {
            let mut roof = Buf {
                tint: STORM,
                ..Default::default()
            };
            roof.surface(14, 10, |u, t| {
                let a = angle + u * PI / 4.;
                let radius = 12.377 - 8.274 * t * t;
                let h = 7.18 * (1.603 * t - 0.603 * t * t);
                H + vec3(a.sin() * radius, 12.734 + h, a.cos() * radius)
            });
            b.buf(Mat::Tiles, spring).append(&roof, Mat4::IDENTITY);
        }
        let top = center + d * 3.922;
        tube(
            b,
            top - Y * 0.378,
            top + Y * 2.47 - d * 0.53,
            0.294,
            Mat::Stone,
            IVORY,
        );
        ball(b.buf(Mat::Gold, top), top + Y * 2.36 - d * 0.528, 0.389);
        if i % 2 == 0 {
            let anchor = spring - d * 0.77;
            tube(b, anchor, anchor - Y * 4.453, 0.071, Mat::Trim, IVORY);
            lantern(b, anchor - Y * 5.985, i % 4 == 0);
        }
    }
    for k in 0..16 {
        let a = TAU * k as f32 / 16.;
        let d = vec3(a.sin(), 0., a.cos());
        let n = center + d * 3.693 + Y * 0.951;
        b.show_at(
            Mat::Plaster,
            Frame3::yaw(n, a),
            vec3(0.685, 0.852, 0.327),
            IVORY,
        );
        for j in [-1., 1.] {
            let q = n + Y * 0.381 * j;
            rod(b, Mat::Trim, q + d * 0.308, q + d * 0.394, 0.259, INK);
            rod(
                b,
                Mat::Wood,
                q - Y * 0.217 + d * 0.316,
                q - Y * 0.217 + d * 0.777,
                0.061,
                BRASS,
            );
        }
    }
    for s in [-1., 1.] {
        let q = H + vec3(0., 21.643, 3.001 * s);
        b.level
            .shafts
            .push((q, H + vec3(3.95, 0., 6.994 * s), 1.811));
    }
}

fn table(b: &mut Builder) {
    // A pair of half-open windows backs the ivory piece. The coronation
    // control is on the darker side under its own sunburst.
    let front = H - Z * 13.107;
    let west = H - X * 12.911;
    bay(b, front, Z, 20.684, 13.076, 12.638, 1.156);
    bay(b, west, X, 17.433, 10.106, 14.649, 1.694);
    let head = west + Y * 6.157 + X * 0.657;
    for (r, w) in [(1.798, 0.179), (2.612, 0.083), (4.096, 0.139)] {
        let mut rim = Buf::default();
        ring(&mut rim, head, X, r, w, 35);
        cast(b, Mat::Gold, head, &rim);
    }
    tube(b, head - X * 0.079, head + X * 0.071, 1.787, Mat::Trim, INK);
    for j in 0..22 {
        let a = j as f32 * TAU / 22.;
        let d = Y * a.cos() + Z * a.sin();
        let tip = head + d * if j % 2 == 0 { 4.28 } else { 4.116 };
        tube(b, head + d * 1.706, tip, 0.118, Mat::Trim, BRASS);
        if j % 2 == 0 {
            let mut star = Buf::default();
            ball(&mut star, tip, 0.187);
            cast(b, Mat::Ember, tip, &star);
        }
    }
    for d in [Z, -Z, -Y, Y] {
        tube(
            b,
            head + d * 3.942,
            head + d * 5.578,
            0.189,
            Mat::Gold,
            IVORY,
        );
    }
    let crown = H - X * 8.419;
    for s in [-1., 1.] {
        let post = crown + X * s * 0.919 + Z * s * 2.754;
        brazier(b, post, s > 0.);
        let a = H + vec3(2.283 * s, 0., -8.367);
        brazier(b, a, false);
        bed(b, H + vec3(8.466 * s, 0., -7.094), 1.995, 687 + s as i32);
        let foot = H + vec3(8.62 * s, 0., 8.137);
        bed(b, foot, 1.713, 362 + s as i32);
        let p = H + vec3(-13.919, 0., 11.497 * s);
        tower(
            b,
            p,
            4.608,
            if s > 0. { 18.892 } else { 14.238 },
            false,
            if s > 0. { 0 } else { 1 },
        );
        let u = p + X * 4.779 + Y * 11.294;
        standard(b, u, X, 1.782, 7.914, if s > 0. { 0 } else { 1 });
        // Crossbars for the three households. Each end of the entrance
        // has a low wall overlooking the open stair.
        let p = H + vec3(13.482, 0., 8.914 * s);
        crenels(b, p, X, 8.716);
        let a = p + Y * 8.376;
        tube(b, p - Y * 0.493, a, 0.421, Mat::Wood, STORM);
        girder(
            b,
            a - Z * 2.591,
            a + Z * 2.864,
            0.147,
            0.173,
            Mat::Trim,
            BRASS,
        );
        standard(b, a + X * 0.809 - Y * 0.153, X, 1.581, 5.421, 2);
        lantern(b, a + Y * 0.184, true);
    }
    let w = H + Z * 12.912;
    solid(
        b,
        Mat::Stone,
        w + Y * 7.341,
        vec3(10.327, 7.641, 1.541),
        IVORY,
    );
    for s in [-1., 1.] {
        standard(
            b,
            w + vec3(7.515 * s, 12.234, -2.164),
            -Z,
            1.342,
            9.327,
            if s < 0. { 0 } else { 1 },
        );
        ivy(b, w + vec3(9.647 * s, 14.806, -1.586), -Z, 0.773, 6.64);
    }
    let center = H + Y * 0.015;
    for r in [4.778, 5.040, 5.563] {
        ring(b.buf(Mat::Gold, H), center - Y * 0.047, Y, r, 0.061, 54);
    }
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let d = vec3(a.sin(), 0., a.cos());
        let q = H + d * 5.291;
        b.show_at(
            Mat::Trim,
            Frame3::yaw(q - Y * 0.044, a + PI / 4.),
            vec3(0.129, 0.082, 0.135),
            if i % 2 == 0 { LAKE } else { WINE },
        );
    }
    lamp(
        b,
        head + X * 3.284 - Y * 1.816,
        vec3(6.312, 3.401, 0.789),
        9.,
    );
    let base = front + Y * 1.651 + Z * 0.781;
    for j in -6..=6 {
        let t = j as f32;
        let h = 5.16 - (t * 0.36).powi(2);
        let p = base + X * t * 0.804;
        tube(b, p - Y * 0.719, p + Y * h, 0.096, Mat::Gold, BRASS);
        ball(b.buf(Mat::Glow, p), p + Y * h, 0.127);
    }
    lamp(
        b,
        base + Y * 1.836 + Z * 3.127,
        vec3(0.512, 2.142, 4.118),
        8.173,
    );
}
pub(super) fn build(b: &mut Builder) {
    ascent(b);
    table(b);
    lantern_roof(b);
}
