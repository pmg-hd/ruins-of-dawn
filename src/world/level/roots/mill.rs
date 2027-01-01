//! A public granary over a vertical mill, fed from the water stair.
//! The flume turns at the grain bin and crosses the tailrace on corbels.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, WATER, lantern, urn};
use sculpture::{blade, oval};

fn sack(b: &mut Builder, p: Vec3, rot: f32, large: bool) {
    let mut g = Buf {
        tint: if large {
            vec3(0.857, 0.723, 0.488)
        } else {
            LIME
        },
        ..Default::default()
    };
    let mut tie = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let size = if large { 1. } else { 0.742 };
    let at = |t: f32| p + Y * (size * t);
    let f = Frame3::yaw(p, rot);
    g.lathe(
        f,
        &[
            (0., -0.1),
            (0.54, -0.067),
            (0.623, 0.261),
            (0.617, 0.991),
            (0.491, 1.341),
            (0.248, 1.542),
            (0.163, 1.67),
            (0.412, 1.893),
            (0., 1.737),
        ]
        .map(|(r, h)| (r * size, h * size)),
        11,
        true,
    );
    for h in [1.556, 1.649] {
        ring(&mut tie, at(h), Y, (1.799 - h) * size, 0.043 * size, 10)
    }
    let mut indigo = Buf {
        tint: DEEP,
        ..Default::default()
    };
    for j in 0..4 {
        let d = Quat::from_rotation_y(rot + FRAC_PI_2 * j as f32) * Z;
        let offset = |v: f32, t: f32| at(t) + d * v * size;
        indigo.tube(
            &[
                offset(0.526, 0.026),
                offset(0.616, 0.331),
                offset(0.597, 0.891),
                offset(0.491, 1.297),
                offset(0.13, 1.639),
            ],
            0.059 * size,
            0.035 * size,
            6,
        )
    }
    let hi = at(1.616);
    tie.tube(
        &[hi, hi - X * 0.279 - Y * 0.071, hi - X * 0.662 - Y * 0.472],
        0.067,
        0.029,
        7,
    );
    cast(b, Mat::Cloth, p, &g);
    cast(b, Mat::Trim, p, &tie);
    cast(b, Mat::Cloth, p, &indigo)
}

fn bin(b: &mut Builder, p: Vec3, h: f32, r: f32, rot: f32) {
    let neck = p + Y * h;
    let mut g = Buf {
        tint: vec3(0.739, 0.484, 0.254),
        ..Default::default()
    };
    let f = Frame3::yaw(p, rot);
    let base = -32.317 - p.y;
    g.lathe(
        f,
        &[
            (r * 1.294, base),
            (r * 1.058, -0.443),
            (r * 1.174, 1.639),
            (r * 0.764, 3.237),
            (r * 0.892, 5.38),
            (r, 5.383),
            (r, h - 1.489),
            (r * 1.172, h - 1.19),
            (r * 1.187, h),
            (0., h + 0.044),
        ],
        18,
        false,
    );
    let mut copper = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut bloom = Buf {
        tint: WATER,
        ..Default::default()
    };
    for (y, w) in [
        (1.617, 1.174),
        (5.43, 1.011),
        (h - 4.419, 1.005),
        (h - 1.183, 1.187),
        (h, 1.211),
    ] {
        ring(&mut copper, p + Y * y, Y, r * w, 0.197, 18)
    }
    let mut tile = Buf {
        tint: DEEP,
        ..Default::default()
    };
    tile.lathe(
        Frame3::yaw(neck, rot),
        &[
            (0., 0.),
            (r * 1.285, 0.063),
            (r * 1.401, 0.389),
            (r * 1.128, 0.864),
            (r * 0.67, 1.716),
            (r * 0.227, 2.417),
            (0., 2.6),
        ],
        18,
        false,
    );
    for j in 0..18 {
        let d = Quat::from_rotation_y(rot + j as f32 * TAU / 18.) * Z;
        let foot = p + d * r;
        let a = foot + Y * 5.337;
        g.tube(&[a, foot + Y * (h - 1.168)], 0.127, 0.144, 6);
        copper.tube(
            &[
                neck + d * r * 1.391 + Y * 0.386,
                neck + d * r * 0.675 + Y * 1.746,
                neck + Y * 2.561,
            ],
            0.094,
            0.041,
            6,
        );
        if j % 2 == 1 {
            let edge = a + Y * 3.061 + d * 0.091;
            let tip = edge + Y * (h - 13.315);
            blade(&mut bloom, edge, tip, d, r * 0.297, 0.13);
            let seed = tip + Y * 0.681;
            oval(&mut copper, seed, Vec3::splat(0.323), Quat::IDENTITY, 8)
        } else if j % 4 == 0 {
            fallvine(
                b,
                neck + d * r * 1.329 + Y * 0.173,
                r * (0.837 + terrain::hash(j, h as i32, 53) * 1.863),
                d,
                j * 37 + 42,
            );
        }
    }
    cast(b, Mat::Stone, p, &g);
    cast(b, Mat::Tiles, neck, &tile);
    cast(b, Mat::Gold, p, &copper);
    cast(b, Mat::Cloth, p, &bloom)
}

fn runner(b: &mut Builder, p: Vec3, s: f32) {
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let end = p + Z * 2.487;
    // Bearings on the pair of pier stones, with wedges under the axle.
    tube(b, p + Y * 1.385, p + Y * 1.687, 1.027, Mat::Tiles, MINT);
    for y in [-0.971, 0., 4.847] {
        ring(
            &mut rim,
            p + Y * y,
            Y,
            if y > 0. { 0.931 } else { 1.247 },
            0.142,
            14,
        )
    }
    girder(
        b,
        end - X * s * 3.982,
        p + Y * 4.429,
        0.237,
        0.223,
        Mat::Wood,
        MOSS,
    );
    girder(
        b,
        p + Y * 5.187,
        end + Y * 7.619,
        0.221,
        0.423,
        Mat::Wood,
        LIME,
    );
    let q = p - Z * 1.789 + Y * 2.819;
    girder(
        b,
        p + Y * 4.927,
        q + Y * 2.126 - Z * 0.581,
        0.143,
        0.17,
        Mat::Wood,
        LIME,
    );
    lantern(b, q, 2.108, true);
    let a = p - Z * 0.871;
    let mut paint = Buf {
        tint: WATER,
        ..Default::default()
    };
    for i in 0..4 {
        let v = a - X * s * 0.327 + Y * (2.09 + i as f32 * 0.569);
        blade(
            &mut paint,
            v,
            v + Y * 1.231 + X * s * 0.694,
            -Z,
            0.271,
            0.197,
        )
    }
    cast(b, Mat::Cloth, p, &paint);
    cast(b, Mat::Gold, p, &rim)
}

fn bearing(b: &mut Builder, from: Vec3, to: Vec3, r: f32, mat: Mat, tone: Vec3) {
    // The round end grain and the collar are collision surfaces too.
    let axis = to - from;
    let len = axis.length();
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.lathe(
        Frame3 {
            at: from,
            rot: Quat::from_rotation_arc(Y, axis / len),
        },
        &[
            (0., 0.),
            (r - 0.07, 0.),
            (r, 0.07),
            (r, len - 0.07),
            (r - 0.07, len),
            (0., len),
        ],
        20,
        false,
    );
    cast(b, mat, from, &g);
}

fn flume(b: &mut Builder) {
    let hub = channels::HUB;
    let a = hub + Y * 7.608 + Z * 7.937;
    let ledge = vec3(126., 22.486, 59.316);
    let mut g = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut edge = Buf {
        tint: BRASS,
        ..Default::default()
    };
    g.tube(&[a, ledge], 1.227, 1.739, 12);
    for i in 0..=4 {
        let q = a.lerp(ledge, i as f32 * 0.229 + 0.012);
        let r = 1.264 + 0.122 * i as f32;
        ring(&mut edge, q, (ledge - a).normalize(), r, 0.174, 14);
        let v = q - Y * 1.783;
        girder(
            b,
            v - X * 3.676,
            v + X * 3.676,
            0.664,
            0.313,
            Mat::Stone,
            LIME,
        );
        for s in [-1., 1.] {
            let e = v + X * 2.487 * s;
            let toe = e.with_y(-32.41);
            tube(b, toe, e, 0.693, Mat::StoneDeep, MOSS);
            tube(b, e - Y * 1.624, e - Y * 0.929, 0.851, Mat::Tiles, DEEP);
            let ladder = q + X * s * 1.824;
            girder(b, e - Y * 4.911, ladder, 0.172, 0.298, Mat::Wood, LIME);
            if i % 2 == 0 && (i != 0 || s < 0.) {
                fallvine(b, e + X * s * 0.86, 6.325 + s * 1.432, X * s, 765 + i)
            }
        }
    }
    cast(b, Mat::Trim, a, &g);
    cast(b, Mat::Gold, a, &edge);
    let shaft = hub + Z * 3.612;
    bearing(b, hub + Z * 1.156, shaft, 0.976, Mat::Wood, LIME);
    bearing(
        b,
        shaft - Z * 0.313,
        shaft + Z * 0.681,
        1.316,
        Mat::Trim,
        BRASS,
    );
    for s in [-1., 1.] {
        runner(b, hub + X * 7.372 * s, s);
        let q = shaft + X * s * 1.107;
        girder(
            b,
            q + Z * 1.936 - Y * 7.168,
            q,
            0.396,
            0.302,
            Mat::Wood,
            MOSS,
        );
        girder(
            b,
            q - Z * 1.884 - Y * 7.751,
            q,
            0.282,
            0.266,
            Mat::Wood,
            LIME,
        );
        // A narrow side spill runs continuously, beside the axle.
        let lip = hub + X * s * 5.137 + Y * 7.583;
        let intake = a + X * s * 0.879;
        let mut pipe = Buf {
            tint: DEEP,
            ..Default::default()
        };
        pipe.strut(
            &[
                intake,
                intake + X * s * 3.934,
                lip + Z * 2.288,
                lip + Z * 0.286,
                lip - Y * 0.327,
            ],
            0.491,
            0.384,
            11,
        );
        ring(&mut pipe, lip - Y * 0.311, Y, 0.398, 0.119, 15);
        cast(b, Mat::Trim, lip, &pipe);
        let basin = lip.with_y(5.376) + X * s * 0.441;
        let mut bowl = Buf {
            tint: vec3(0.467, 0.771, 0.737),
            ..Default::default()
        };
        bowl.lathe(
            Frame3::at(basin),
            &[
                (0., -0.617),
                (1.327, -0.488),
                (1.668, 0.349),
                (1.63, 0.66),
                (1.588, 0.762),
                (1.399, 0.691),
                (1.044, -0.146),
                (0., -0.158),
            ],
            17,
            true,
        );
        cast(b, Mat::Marble, basin, &bowl);
        terrain::waterfall(
            b,
            lip - Y * 0.366,
            -Z,
            0.491,
            lip.y - basin.y - 0.589,
            0.377,
        );
    }
    // Keep the tips of the revolving buckets clear of the sumps.
    let p = hub + Y * 10.34;
    houses::roof(b, p, Z, 8.639, 2.82, HEAT);
}

fn pulley(b: &mut Builder, p: Vec3) {
    let mut green = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let high = p + Y * 4.217;
    let x = Z;
    let hub = high + X * 0.647;
    bearing(
        b,
        hub - X * 0.241,
        hub + X * 1.461,
        2.123,
        Mat::Stone,
        LIGHT,
    );
    for n in 0..15 {
        let a = n as f32 * TAU / 15.;
        let v = x * a.cos() + Y * a.sin();
        gold.tube(
            &[hub - X * 0.329 + v * 0.744, hub - X * 0.323 + v * 1.924],
            0.067,
            0.117,
            7,
        )
    }
    let pivot = hub - X * 0.431;
    ring(&mut gold, pivot, X, 1.829, 0.116, 19);
    ring(&mut green, pivot + X * 0.032, X, 2.252, 0.252, 26);
    bearing(
        b,
        pivot - X * 0.297,
        pivot + X * 0.414,
        0.744,
        Mat::Trim,
        INK,
    );
    let top = high + Y * 3.373;
    for s in [-1., 1.] {
        let toe = p + x * s * 2.837;
        tube(b, toe - Y * 0.19, toe + Y * 8.317, 0.366, Mat::Wood, LIME);
        let end = top + x * s * 2.869;
        girder(
            b,
            end - Y * 1.414,
            end - x * s * 1.414,
            0.184,
            0.164,
            Mat::Wood,
            LIME,
        );
        ring(&mut gold, end + Y * 0.616, Y, 0.419, 0.068, 13);
        lantern(b, end - X * 0.37 - Y * 2.647, 2.66, false);
    }
    girder(
        b,
        top - x * 3.383,
        top + x * 3.383,
        0.496,
        0.298,
        Mat::Wood,
        LIME,
    );
    let feed = pivot + X * 0.847 + Y * 2.431;
    let end = channels::HUB + X * 6.997 + Y * 6.346;
    let pipe = [
        feed,
        feed + Y * 1.687,
        feed + Y * 3.216,
        feed + Y * 3.931 + Z * 1.116,
        feed + Y * 3.931 + Z * 8.973,
        end + X * 1.23,
        end,
    ];
    green.tube(&pipe, 0.382, 0.341, 11);
    for y in [0.7, 2.19] {
        ring(&mut gold, feed + Y * y, Y, 0.443, 0.076, 13)
    }
    for v in [0.822, 4.29, 7.61] {
        ring(&mut gold, feed + Y * 3.931 + Z * v, Z, 0.431, 0.076, 12)
    }
    // Two guide chains run down to the handwheel at the flour gate.
    gold.tube(
        &[
            pivot - Z * 0.464,
            pivot - Z * 0.441 - Y * 2.316,
            PORT + X * 1.19 + Y * 1.388,
        ],
        0.047,
        0.053,
        7,
    );
    gold.tube(
        &[
            pivot + Z * 0.486,
            pivot + Z * 0.448 - Y * 2.278,
            PORT + X * 1.233 + Y * 1.402,
        ],
        0.046,
        0.053,
        7,
    );
    cast(b, Mat::Trim, p, &green);
    cast(b, Mat::Gold, p, &gold);
    lamp(
        b,
        high - X * 1.87 + Y * 0.496,
        vec3(3.197, 1.761, 0.534),
        7.217,
    )
}

pub(super) fn build(b: &mut Builder) {
    bin(b, vec3(117.831, 4.887, 27.613), 27.681, 3.882, 0.137);
    bin(b, vec3(110.141, 4.772, 22.174), 22.39, 3.117, 0.643);
    bin(b, vec3(141.176, 25.381, 86.934), 21.071, 4.147, 0.391);
    bin(b, vec3(114.692, 25.418, 88.963), 17.722, 4.142, 0.881);
    pulley(b, PORT + X * 3.647);
    flume(b);
    for (i, p) in [
        C - X * 8.459 - Z * 9.434,
        C + X * 12.297 - Z * 8.539,
        M - X * 11.13 + Z * 8.691,
        M + X * 9.838 + Z * 6.531,
        vec3(142.967, 26., 28.367),
        vec3(157.187, 26., 57.143),
    ]
    .into_iter()
    .enumerate()
    {
        sack(b, p, 0.226 + i as f32, true);
        sack(b, p + X * 1.368 + Z * 0.471, 3.58, false);
        sack(b, p + X * 0.719 - Z * 1.282, 2.813, true);
    }
    let q = C - X * 9.641 + Z * 6.347;
    urn(b, q, 1.517, HEAT, 74);
    spray(b, q - X * 0.337, 1.112, 179)
}
