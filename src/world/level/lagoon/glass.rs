//! The customs house collects air in a bell. Each pipe climbs to a
//! different outline, so the failed branch is visible from the dry floor.
use super::*;
use stone::*;
pub(super) fn vent(i: usize) -> Vec3 {
    F + vec3((i as f32 - 1.) * 4.21, 2.03, 8.32)
}
fn valves(b: &mut Builder) {
    let q = F + Z * 9.04;
    solid(
        b,
        Mat::Stone,
        F + Z * 7.73 + Y * 0.51,
        vec3(5.59, 0.89, 1.84),
        vec3(0.764, 0.84, 0.82),
    );
    for (i, flag) in [VentClosed, MarketClosed, ArchFeed].into_iter().enumerate() {
        let v = vent(i);
        let top = v + Y * 5.37;
        for d in [-1., 1.] {
            let a = v + X * d * 0.4 + Z * 0.38;
            rod(b, Mat::Trim, a - Y, a + Y * 4.88, 0.113, WHITE);
        }
        let at = q + X * (i as f32 - 1.) * 4.21;
        solid(b, Mat::Marble, at + Y * 3.85, vec3(0.93, 3.91, 0.3), BLUE);
        for j in 0..6 {
            let a = v + Y * (j as f32 * 0.951);
            ring(b.buf(Mat::Gold, a), a, Y, 0.53, 0.059, 16);
        }
        let feed = if i == 1 {
            tide::here(F, i, 3) + Z * 1.27
        } else {
            v - Y * 1.08 + Z * 0.243
        };
        b.buf(Mat::Gold, v)
            .tube(&[feed + Y * 0.91, v - Y * 1.12, v], 0.19, 0.24, 14);
        heights::lift(
            b,
            v + X * 0.81 + Y * 0.3,
            vec3(0.244, 0.24, 0.31),
            Mat::Gold,
            Y * 3.87,
            flag,
        );
        let t = top - Z * 0.23;
        match i {
            0 => {
                // Broken feeder, with a visible gap between the two jaws.
                let a = t + X * 0.23;
                rod(b, Mat::Gold, a - X * 1.67, a - X * 0.31, 0.178, WHITE);
                rod(
                    b,
                    Mat::Gold,
                    a + X * 0.41 + Y * 0.38,
                    a + X * 1.47 + Y * 0.38,
                    0.16,
                    WHITE,
                );
                for j in 0..3 {
                    let p = a - X * 0.27 + Y * (0.16 - j as f32 * 0.16);
                    rod(b, Mat::Trim, p, p + X * 0.26 + Y * 0.09, 0.061, WHITE);
                }
            }
            1 => {
                for s in [-1., 1.] {
                    rod(b, Mat::Gold, t + X * s * 1.58, t + Y * 1.29, 0.109, WHITE);
                    rod(
                        b,
                        Mat::Gold,
                        t + X * s * 1.35,
                        t + X * s * 1.35 - Y * 0.63,
                        0.091,
                        WHITE,
                    );
                }
                for j in -2..=2 {
                    let p = t + X * (j as f32 * 0.45);
                    rod(
                        b,
                        if j % 2 == 0 { Mat::Cloth } else { Mat::Marble },
                        p,
                        p - Y * 0.39,
                        0.22,
                        if j % 2 == 0 { OCHRE } else { WHITE },
                    );
                }
            }
            _ => {
                b.buf(Mat::Gold, t)
                    .arch(Frame3::at(t), 2.49, 0.259, 0.34, 0., PI);
                for s in [-1., 1.] {
                    rod(
                        b,
                        Mat::Gold,
                        t + X * s * 1.245,
                        t + X * s * 1.245 - Y * 0.82,
                        0.153,
                        WHITE,
                    );
                }
            }
        }
        lamp(b, t - Z * 2.27, vec3(1.81, 1.27, 0.66), 5.43);
    }
    let p = F + vec3(0., 1.43, 8.83);
    rod(b, Mat::Gold, p - X * 5.14, p + X * 5.14, 0.29, WHITE);
}
// Petalled copper roof. Its lower opening is visible from both returns.
fn bell(b: &mut Builder) {
    let crown = F + Y * 11.65;
    let profile = [
        (15.74, 0.),
        (15.92, 0.32),
        (14.16, 1.65),
        (12.41, 4.45),
        (9.13, 6.91),
        (5., 7.91),
        (2.34, 7.21),
        (1.72, 6.76),
    ];
    for i in 0..20 {
        let a = i as f32 * PI / 10.;
        let end = a + PI / 10.;
        let e = |x: f32| vec3(x.cos(), 0., x.sin());
        let d = e(a);
        if ![1, 2, 8, 13, 14].contains(&i) {
            let mut tile = Buf {
                tint: if i % 2 == 0 { SEA } else { BLUE },
                ..Default::default()
            };
            tile.lathe_arc(Frame3::at(crown), &profile, 6, true, a, end);
            let mut inner: Vec<_> = profile
                .iter()
                .rev()
                .map(|(r, h)| (*r - 0.29, *h - 0.35))
                .collect();
            inner[7] = (15.61, -0.23);
            tile.lathe_arc(Frame3::at(crown), &inner, 6, true, a, end);
            b.buf(Mat::Marble, crown).append(&tile, Mat4::IDENTITY);
        }
        let line = profile.map(|(r, h)| crown + d * r + Y * h);
        b.buf(Mat::Gold, crown).tube(&line, 0.21, 0.117, 10);
        if [2, 7, 12, 17].contains(&i) {
            let q = F + d * 14.9;
            // Beside the hoist the capital is above the gallery.
            // A low fork used to turn the rib into a ramp to the
            // glass roof, the pressure lines and the next lock.
            let shaft = if i == 17 { 9.41 } else { 7.21 };
            let bend = F + d * 15.68 + Y * shaft;
            beam(b, q - Y * 18., bend, 0.81, WHITE);
            for sign in [-1., 1.] {
                let head = crown + e(a + sign * 0.44) * 14.93;
                beam(b, bend, head, 0.571, WHITE);
                let p = head - Y * 4.31;
                chain(b, head, p);
                buoy(b, p - Y * 0.44, true);
            }
        }
    }
    ring(b.buf(Mat::Gold, crown), crown, Y, 15.68, 0.392, 48);
    ring(
        b.buf(Mat::Trim, crown),
        crown + Y * 6.76,
        Y,
        1.79,
        0.289,
        30,
    );
    let mut horn = Buf {
        tint: SEA,
        ..Default::default()
    };
    horn.lathe(
        Frame3::at(crown),
        &[
            (0.96, -4.04),
            (1.37, -3.54),
            (2.74, -2.41),
            (3.27, 0.48),
            (2.81, 2.96),
            (1.66, 5.77),
            (1.5, 6.97),
        ],
        24,
        true,
    );
    b.buf(Mat::Marble, crown).append(&horn, Mat4::IDENTITY);
    for i in 0..10 {
        let t = i as f32 * TAU / 10.;
        let d = vec3(t.cos(), 0., t.sin());
        let q = crown + d * 0.9 - Y * 3.94;
        rod(b, Mat::Gold, q, q - d * 0.71 - Y * 1.94, 0.071, WHITE);
    }
    ball(b.buf(Mat::Glow, crown), crown - Y * 5.05, 0.72);
    lamp(b, crown - Y * 5.22, vec3(0.41, 1.74, 2.19), 10.);
    b.level
        .shafts
        .push((crown + vec3(6., 5., 0.), F + X * 2., 4.7));
}
pub(super) fn build(b: &mut Builder) {
    bell(b);
    valves(b);
    for (p, r) in [
        (M + vec3(7.6, 0., 6.84), 3.12),
        (M + vec3(-6.61, 0., 6.13), 2.46),
        (M + vec3(4.11, 0., -7.47), 2.73),
    ] {
        let mut body = Buf {
            tint: SEA,
            ..Default::default()
        };
        body.lathe(
            Frame3::at(p),
            &[
                (r * 0.73, -0.22),
                (r * 0.88, 0.43),
                (r, 3.41),
                (r * 0.96, 4.77),
                (r * 0.72, 5.89),
                (r * 0.47, 6.48),
                (r * 0.47, 7.4),
                (0., 7.36),
            ],
            18,
            true,
        );
        b.mesh_hull(&body, Surface::Stone);
        b.buf(Mat::Marble, p).append(&body, Mat4::IDENTITY);
        for (h, n) in [
            (0.64, 0.91),
            (3.39, 1.),
            (4.69, 0.97),
            (6.5, 0.48),
            (7.37, 0.49),
        ] {
            ring(b.buf(Mat::Gold, p), p + Y * h, Y, r * n, 0.102, 19);
        }
        let hub = p + Y * 7.36;
        let bend = M + Y * 9.24 + Z * 7.67;
        b.buf(Mat::Gold, p)
            .tube(&[hub, hub + Y * 1.88, bend], 0.29, 0.29, 12);
    }
    beam(b, M + Z * 7.67, M + Y * 9.24 + Z * 7.67, 0.37, WHITE);
}
