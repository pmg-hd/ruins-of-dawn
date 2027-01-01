//! The arch at either lip continues all the way to the submerged
//! floor. The ray vanishes under the tide and resurfaces at the chimney.
use super::*;
use terrain::hash;
use thicket::{bed, teeth};
use works::{lampstand, pipe, porthole};
const GREEN: Vec3 = vec3(0.126, 0.639, 0.572);
fn kelp(b: &mut Builder, root: Vec3, h: f32, seed: i32) {
    let mut g = Buf::default();
    for i in 0..11 {
        let a = i as f32 * 2.43;
        let d = vec3(a.cos(), 0., a.sin());
        let n = hash(seed, i, 77);
        g.tint = vec3(0.044, 0.302, 0.219).lerp(vec3(0.47, 0.851, 0.452), n);
        let side = Y.cross(d);
        g.surface(2, 9, |u, v| {
            root + d * (0.123 + 0.472 * v + 0.139 * (a + v * 8.124).sin())
                + side
                    * ((u - 0.5) * (0.326 - 0.09 * v) * (1. - v.powi(6))
                        + 0.137 * (12.731 * v).cos())
                + Y * (h * (0.589 + n * 0.574) * v - 0.091 - 0.047 * u)
        })
    }
    thicket::leaves(b, root, g);
}
fn arch(b: &mut Builder, p: Vec3, d: Vec3) {
    let mut lintel = Buf {
        tint: SALT,
        ..Default::default()
    };
    lintel.arch(Frame3::at(p), 8.71, 0.916, 1.296, 0., PI);
    cast(b, Mat::Marble, p, &lintel);
    for s in [-1., 1.] {
        let col = p + X * s * 4.813;
        let mut spire = Buf {
            tint: vec3(0.376, 0.706, 0.783),
            ..Default::default()
        };
        spire.lathe(
            Frame3::yaw(col, 0.381 * s),
            &[
                (0.863, -6.24),
                (0.64, -4.937),
                (0.438, -4.823),
                (0.51, -0.716),
                (0.719, -0.524),
                (0.753, -0.037),
                (0., 0.),
            ],
            8,
            false,
        );
        cast(b, Mat::Stone, col, &spire);
        for y in [-4.927, -4.682, -2.671, -0.476] {
            let a = col + Y * y;
            tube(
                b,
                a,
                a + Y * 0.152,
                if y > -4.4 { 0.639 } else { 0.793 },
                Mat::Trim,
                BRASS,
            );
        }
        let q = col + d * 0.381;
        tube(b, q - Y * 4.327, q - Y * 0.703, 0.211, Mat::Glow, JADE);
        kelp(b, col.with_y(0.364) + d * 1.16, 3.442, col.z as i32);
        porthole(b, col + Y * 1.461 + d * 0.618, d, 0.57, false);
    }
    let crest = p + d * 0.873 + Y * 2.537;
    works::ray(b, crest, d, -Y, 1.491);
    for i in 0..7 {
        let u = i as f32 / 6.;
        let q = p + d * 0.547 + Y * (1.03 - 2.82 * u) + X * (u * 8.118).cos() * 0.211;
        tube(b, q - d * 0.75, q, 0.116 + u * 0.043, Mat::Trim, INK);
        ball(b.buf(Mat::Glow, q), q, 0.091 + 0.067 * u);
    }
    let peak = p + Y * 4.768;
    for j in -3..=3 {
        let a = j as f32 * 0.332;
        let n = vec3(a.sin(), a.cos(), 0.);
        let toe = p + n * 5.16;
        let mut prism = Buf {
            tint: if j % 2 == 1 { JADE } else { GREEN },
            ..Default::default()
        };
        prism.tube(&[toe, toe + n * (1.456 - 0.637 * a.abs())], 0.389, 0.051, 5);
        cast(b, Mat::Pane, toe, &prism);
    }
    lamp(
        b,
        peak + d * 1.993 - Y * 1.284,
        vec3(0.18, 3.251, 4.196),
        6.834,
    );
    lamp(b, p + d * 0.536 - Y * 1.187, vec3(0.12, 1.795, 2.461), 6.73);
}
fn grotto(b: &mut Builder) {
    for s in [-1., 1.] {
        let x = 106.7 + s * 8.764;
        for (z, d) in [(-78.862, Z), (-88.933, -Z)] {
            arch(b, vec3(x, 6.398, z), d);
        }
        for j in 0..=8 {
            let z = -61.329;
            let x = 106.7 + s * (1.187 + 1.634 * j as f32);
            let q = vec3(x, 9.377 + hash(j, 7, 91) * 4.83, z - 1.824);
            kelp(b, q, 3.734, 29 + j);
            thicket::agave(b, q, 0.653, 11 + j);
            let tip = vec3(x, q.y + 3.61, z - 0.79);
            shore::stone(b, tip, 1.627, 95 + j);
            thicket::agave(b, tip, 0.719, 50 + j);
            let a = vec3(x, 0.371, -98.121);
            kelp(b, a, 6.318, j + 2);
            let t = vec3(x - 0.31 * s, 12.616 + 2.37 * (x * 1.83).sin(), -98.763);
            let mut g = Buf {
                tint: SHALE,
                ..Default::default()
            };
            g.lathe(
                Frame3::yaw(t, x),
                &[
                    (1.147, -t.y),
                    (1.029, -4.47),
                    (1.271, -4.272),
                    (0.978, -0.383),
                    (0., 0.),
                ],
                6,
                false,
            );
            cast(b, Mat::Rock, t, &g);
            thicket::agave(b, t, 0.857, 17 + j);
        }
        for j in 0..5 {
            let z = -81. - 1.69 * j as f32;
            for side in [-1., 1.] {
                let p = vec3(x + side * 3.886, 0.351, z);
                kelp(b, p, 1.983 + j as f32 * 0.138, 7 + j);
                let n = hash(j, s as i32, 81);
                let mut r = Buf {
                    tint: JADE.lerp(SALT, n),
                    ..Default::default()
                };
                r.lathe(
                    Frame3::yaw(p, z + side),
                    &[
                        (0.911, -0.223),
                        (0.864, 0.371),
                        (0.283, 0.56 + n * 0.27),
                        (0., 0.65 + n * 0.28),
                    ],
                    7,
                    false,
                );
                cast(b, Mat::Rock, p, &r);
                for t in 0..4 {
                    let mut coral = Buf {
                        tint: OXIDE.lerp(BRASS, t as f32 / 4.),
                        ..Default::default()
                    };
                    let tip = p + X * side * 0.493 + Y * 0.529 + Z * (t as f32 - 1.5) * 0.191;
                    coral.tube(
                        &[
                            tip - Y * 0.253,
                            tip,
                            tip - X * side * 0.116 + Y * (n + 0.261),
                        ],
                        0.102,
                        0.052,
                        6,
                    );
                    cast(b, Mat::Cloth, p, &coral)
                }
            }
        }
        let out = vec3(106.7 + 16.094 * s, 8.72, -75.);
        for sign in [-1., 1.] {
            let a = out + Z * sign * 3.427;
            let mut tower = Buf {
                tint: SHALE,
                ..Default::default()
            };
            tower.lathe(
                Frame3::at(a),
                &[
                    (0.994, -8.51),
                    (0.703, -2.984),
                    (0.812, -0.317),
                    (0.762, 0.47),
                    (0., 0.472),
                ],
                8,
                false,
            );
            cast(b, Mat::StoneDeep, a, &tower);
            lampstand(b, a + Y * 0.382, true);
            kelp(b, a.with_y(0.362) - X * s * 1.184, 5.17, 99);
        }
        let gate = vec3(106.7 + 2.316 * s, 8.273, -72.426);
        porthole(b, gate + X * s * 0.31, s * X, 1.257, false);
        lamp(b, gate + X * s * 2.498, vec3(0.333, 3.223, 4.322), 8.642);
    }
}

fn head(b: &mut Builder) {
    let tank = C + X * 16.91;
    let mut drum = Buf {
        tint: GREEN,
        ..Default::default()
    };
    drum.lathe(
        Frame3::yaw(tank, 0.226),
        &[
            (6.297, -27.3),
            (5.87, -0.03),
            (5.23, 0.86),
            (5.176, 4.17),
            (6.032, 5.676),
            (6.491, 9.471),
            (5.799, 10.067),
            (5.094, 10.38),
            (5.066, 8.006),
            (0., 8.006),
        ],
        18,
        false,
    );
    cast(b, Mat::Tiles, tank, &drum);
    for (y, r) in [
        (0.41, 5.532),
        (3.598, 5.199),
        (5.58, 5.977),
        (8.01, 6.357),
        (9.563, 6.49),
        (10.36, 5.403),
    ] {
        let mut rim = Buf {
            tint: if y > 4.21 { BRASS } else { INK },
            ..Default::default()
        };
        ring(&mut rim, tank + Y * y, Y, r, 0.237, 23);
        cast(b, Mat::Trim, tank, &rim);
    }
    for j in 0..8 {
        let a = j as f32 * TAU / 8.;
        let d = vec3(a.cos(), 0., a.sin());
        porthole(b, tank + d * 6.354 + Y * 6.719, d, 0.864, false);
        let q = tank + Y * 10.352 + d * 5.791;
        tube(b, q, q + Y * 1.263, 0.087, Mat::Trim, BRASS);
    }
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut rim, tank + Y * 11.616, Y, 5.791, 0.096, 23);
    cast(b, Mat::Trim, tank, &rim);
    let s = tank + vec3(0., 7.204, -13.709);
    pipe(
        b,
        &[tank + Y * 7.204, s, s - X * 9.243, s - X * 9.243 - Y * 3.14],
        0.613,
        GREEN,
    );
    porthole(b, tank - X * 5.041 + Y * 2.407, -X, 1.253, false);
    let alcove = C + vec3(7.636, 2.921, -18.783);
    for r in [1.732, 2.083] {
        let mut g = Buf {
            tint: SALT,
            ..Default::default()
        };
        ring(&mut g, alcove, Z, r, 0.094, 29);
        cast(b, Mat::Gold, alcove, &g);
    }
    for k in 0..12 {
        let a = k as f32 * PI / 6.;
        let d = vec3(a.cos(), a.sin(), 0.);
        let mut tooth = Buf {
            tint: if k % 2 == 0 { BRASS } else { JADE },
            ..Default::default()
        };
        tooth.tube(
            &[alcove + d * 1.821, alcove + d * 0.461 + Z * 0.681],
            0.367,
            0.046,
            6,
        );
        cast(
            b,
            if k % 2 == 0 { Mat::Marble } else { Mat::Pane },
            alcove,
            &tooth,
        );
    }
    porthole(b, alcove - Z * 0.154, Z, 0.487, false);
    for sign in [-1., 1.] {
        let ledge = C + vec3(7.664 + sign * 2.263, 0., -15.713);
        thicket::agave(b, ledge, 0.987, 21);
        let p = C + vec3(7.713 + sign * 3.315, 7.292, -14.46);
        thicket::agave(b, p, 1.377, 10);
    }
    bed(b, C + vec3(-9.167, 0., -7.639), 1.287, 132);
    bed(b, C + vec3(8.326, 0., 10.582), 1.237, 397);
    for j in 0..5 {
        let a = C + vec3(-12.14 + j as f32 * 1.426, 0., 11.711);
        works::barrel(b, a, if j % 2 == 0 { 0.69 } else { 0.557 })
    }
    teeth(b, vec3(157.724, 22.371, -53.497), 9, 4.232, 19);
    teeth(b, vec3(121.269, 24.391, -54.527), 6, 3.241, 38);
}
fn pans(b: &mut Builder) {
    let bedrock = vec3(69.842, 10.263, -56.631);
    teeth(b, bedrock + Y * 4.639, 8, 3.22, 58);
    let pool = K + vec3(3.412, 0., -9.87);
    for i in 0..3 {
        let q = pool + X * 2.598 * i as f32;
        let mut pan = Buf {
            tint: SHALE,
            ..Default::default()
        };
        pan.lathe(
            Frame3::at(q),
            &[
                (1.127, -0.237),
                (1.264, 0.373),
                (1.299, 0.521),
                (1.094, 0.47),
                (1.027, 0.123),
                (0., 0.123),
            ],
            13,
            false,
        );
        cast(b, Mat::Marble, q, &pan);
        let mut grains = Buf {
            tint: vec3(0.963, 0.81, 0.741),
            ..Default::default()
        };
        for j in 0..=6 {
            let a = j as f32 * 2.821;
            let mid = q + Y * 0.126 + vec3(a.sin(), 0., a.cos()) * (j as f32 * 0.134);
            let h = hash(j, i, 271) * 0.873;
            grains.lathe(
                Frame3::yaw(mid, a),
                &[(0.34, -0.026), (0.216, 0.316 + h * 0.716), (0., 0.421 + h)],
                5,
                false,
            );
        }
        cast(b, Mat::Stone, q, &grains);
    }
    bed(b, K + vec3(9.743, 0., -7.589), 1.382, 102);
    lampstand(b, K + vec3(9.312, 0., 2.886), true);
    lampstand(b, K - vec3(8.937, 0., -4.637), true);
    for s in [-1., 1.] {
        let a = K + vec3(s * 9.102, 9.677, 7.26);
        let c = a - Z * 9.472;
        pipe(
            b,
            &[
                a.with_y(6.416),
                a,
                a + Z * 4.761,
                a + Z * 4.761 - Y * 5.127 - X * 2.646 * s,
                a + Z * 4.761 - Y * 10.273 - X * 2.646 * s,
            ],
            0.498,
            GREEN,
        );
        let q = a - X * 4.421 * s;
        pipe(
            b,
            &[
                a - Y * 2.362,
                a - Y * 1.038 - Z * 0.768,
                q + Y * 1.496,
                a - X * 9.102 * s + Y * 1.496,
            ],
            0.232,
            BRASS,
        );
        let anchor = c.with_y(9.);
        bed(b, anchor, 0.847, 17);
    }
    let a = vec3(43.741, 9., -70.732);
    for t in [0., 9.127] {
        let q = a + X * t;
        let p = q + Y * (if t == 0. { 4.971 } else { 6.321 });
        pipe(
            b,
            &[
                q - Y * 26.239,
                p,
                p - Z * 2.473,
                p - Z * 4.568 + Y * 0.271,
                p - Z * 9.484,
                p - Z * 9.484 - Y * 26.67,
            ],
            0.361,
            JADE,
        );
        let k = p - Z * 5.233 + X * if t == 0. { 1.231 } else { -1.231 };
        pipe(
            b,
            &[
                p - Z * 5.233,
                k,
                k + X * (if t == 0. { 3.194 } else { -2.438 }),
            ],
            0.454,
            BRASS,
        );
    }
    teeth(b, vec3(34.977, 11.528, -95.829), 9, 2.279, 132);
}
pub(super) fn build(b: &mut Builder) {
    pans(b);
    grotto(b);
    head(b);
}
