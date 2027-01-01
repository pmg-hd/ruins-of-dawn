//! The regatta is drawing to a close. Dyers still have bolts of sailcloth
//! drying above the canal. The roof of the glass market is visible from the
//! basket, and the captain's battery marks the last gate out of the city.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use bells::{BRASS, IVORY, TEAL, WINE};
use carver::{HONEY, INK, MINT, PINK, arch, block, light, planter, sconce};
const Y: Vec3 = Vec3::Y;
const INDIGO: Vec3 = vec3(0.227, 0.239, 0.579);

fn bolt(b: &mut Builder, top: Vec3, len: f32, w: f32, hue: Vec3, seed: f32) {
    let mut cloth = Buf::default();
    // A woven selvage follows the same curved surface as the folds.
    // Two faces share a hem, with a little thickness at the fold over the rope.
    let pos = |s: f32, h: f32| {
        let wave = (s * 11. + h * 3. + seed).sin() * 0.079;
        let luff = 0.051 + h * (h * 4.827 + seed).cos() * 0.264 + wave;
        top + N * (s - 0.5) * w + E * luff - Y * h * (len + 0.106 * (2. * PI * s).sin())
    };
    for (a, c, tint) in [
        (0., 0.718, hue),
        (0.718, 0.751, IVORY),
        (0.751, 0.829, hue * 0.724),
        (0.829, 0.884, BRASS),
        (0.884, 1., hue),
    ] {
        cloth.tint = tint;
        for side in [-1., 1.] {
            cloth.surface(12, if a == 0. { 6 } else { 2 }, |u, v| {
                pos(if side > 0. { u } else { 1. - u }, a + v * (c - a)) + E * side * 0.019
            });
        }
    }
    b.buf(Mat::Cloth, top).append(&cloth, Mat4::IDENTITY);
    for s in [-1., 1.] {
        let p = top + N * w * 0.391 * s;
        rod(
            b,
            Mat::Gold,
            p - Y * 0.112 + E * 0.08,
            p + Y * 0.161 + E * 0.042,
            0.043,
            BRASS,
        )
    }
}

fn dyers(b: &mut Builder) {
    // Span the water with a clear central view of the bridge and its patrol.
    for (k, (x, y)) in [
        (-59.324, 7.097),
        (-62.267, 8.247),
        (-65.727, 7.619),
        (-81.759, 8.432),
    ]
    .into_iter()
    .enumerate()
    {
        let a = vec3(x, y, 14.);
        let c = a + N * 12.;
        rope(b, a, c, 0.711, 0.056);
        for sign in [-1., 1.] {
            let u = 0.5 + sign * 0.486;
            let p = a.lerp(c, u);
            sconce(b, p - Y * 1.77, -N * sign, 0.936);
            block(b, Mat::Trim, p, vec3(0.188, 0.232, 0.316), HONEY);
            for j in 0..2 {
                let u = 0.5 + sign * (0.415 - 0.118 * j as f32);
                let q = a.lerp(c, u) - Y * (0.711 * 4. * u * (1. - u));
                let dye =
                    [PINK, INDIGO, MINT, WINE, TEAL][(j * 2 + k + usize::from(sign > 0.)) % 5];
                bolt(
                    b,
                    q,
                    if k < 2 {
                        1.893
                    } else if j == 0 {
                        4.019
                    } else {
                        2.943
                    },
                    1.283,
                    dye,
                    (k * 5 + j) as f32,
                )
            }
        }
    }
    // Slatted bases and vats with rims of stained copper. Nothing to
    // walk through on the way to the high mooring at the next corner.
    for (i, (x, z)) in [
        (-53.12, 24.554),
        (-55.817, 15.372),
        (-70.426, 15.821),
        (-82.162, 24.61),
        (-84.548, 24.034),
        (-90.11, 15.944),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 0., z);
        let mut tub = Buf {
            tint: HONEY,
            ..Default::default()
        };
        tub.lathe(
            Frame3::yaw(p, i as f32),
            &[
                (0.703, -0.071),
                (0.863, 0.818),
                (0.829, 1.12),
                (0.762, 1.177),
                (0.671, 1.14),
                (0.644, 0.861),
            ],
            14,
            false,
        );
        b.buf(Mat::Wood, p).append(&tub, Mat4::IDENTITY);
        round_hull(b, p, 0.785, 1.12);
        let mut hoop = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for (h, r) in [(0.183, 0.753), (0.854, 0.876), (1.119, 0.799)] {
            ring(&mut hoop, p + Y * h, Y, r, 0.051, 14)
        }
        b.buf(Mat::Gold, p).append(&hoop, Mat4::IDENTITY);
        let hue = [WINE, INDIGO, TEAL][i % 3];
        let mut dye = Buf {
            tint: hue,
            ..Default::default()
        };
        dye.lathe(
            Frame3::at(p),
            &[(0.732, 0.953), (0.473, 0.929), (0.139, 0.967), (0., 0.96)],
            14,
            false,
        );
        dye.tube(
            &[
                p + Y * 0.938 + N * 0.487,
                p + Y * 1.144 + N * 0.764,
                p + Y * 0.288 + N * 0.93,
            ],
            0.156,
            0.217,
            9,
        );
        b.buf(Mat::Cloth, p).append(&dye, Mat4::IDENTITY);
        rod(
            b,
            Mat::Wood,
            p + Y * 0.904,
            p + Y * 1.806 + E * 0.891,
            0.053,
            INK,
        )
    }
    for (x, z, n) in [
        (-46., 22.971, W),
        (-46., 30.379, W),
        (-55.996, 29.394, E),
        (-56., 36.362, E),
        (-84., 35.352, W),
        (-96., 19.721, E),
    ] {
        light(b, vec3(x, 0.832, z) + n * 0.098, n, 1.088, 1.506, true)
    }
}

/// The trading square is identified from above by its three orange trees
/// and the coloured louvres above the well. Leave the soldiers' firing lanes,
/// the side-garden puzzle and the route to the striped cable clear.
fn orange(b: &mut Builder, foot: Vec3, j: i32) {
    let mut clay = Buf {
        tint: PINK * 0.862,
        ..Default::default()
    };
    clay.lathe(
        Frame3::yaw(foot, 0.225),
        &[
            (0.991, -0.089),
            (1.041, 0.147),
            (0.911, 0.191),
            (1.23, 0.623),
            (1.34, 0.657),
            (1.34, 0.784),
            (1.031, 0.797),
            (0., 0.637),
        ],
        12,
        false,
    );
    cast(b, Mat::Tiles, foot, &clay);
    let mut wood = Buf {
        tint: vec3(0.514, 0.296, 0.136),
        ..Default::default()
    };
    let mut canopy = Buf::default();
    let mut harvest = Buf {
        tint: vec3(1.165, 0.461, 0.062),
        ..Default::default()
    };
    let heart = foot + Y * 3.935;
    wood.tube(
        &[foot + Y * 0.423, heart - E * 0.233 - Y * 0.597, heart],
        0.229,
        0.129,
        9,
    );
    ring(&mut harvest, foot + Y * 0.447, Y, 1.151, 0.042, 12);
    for i in 0..7 {
        let f = (i + 9 * j) as f32;
        let d = vec3((f * 2.331).sin(), 0., (f * 2.331).cos());
        let a = heart + Y * (0.571 + 0.352 * (f * 1.981).cos());
        let p = if i == 0 {
            a + Y * 1.357
        } else {
            a + d * (1.067 + 0.315 * (f * 3.273).sin())
        };
        wood.tube(
            &[heart - Y * 0.358, heart.lerp(p, 0.51) - Y * 0.232, p],
            0.125,
            0.047,
            7,
        );
        for k in 0..6 {
            let q = if k == 0 {
                p
            } else {
                let u = f * 4. + k as f32 * 1.275;
                p + vec3(u.cos(), (u * 1.17).sin() * 0.569, u.sin()) * 0.646
            };
            let v = 0.914 + 0.172 * (f + k as f32).cos();
            canopy.tint = vec3(0.131, 0.461, 0.171) * (v + 0.213 * (q.y - 3.249));
            canopy.lathe(
                Frame3::yaw(q, v * 8.),
                &[
                    (0., -0.391 * v),
                    (0.517 * v, -0.284),
                    (0.694 * v, 0.014),
                    (0.539 * v, 0.409),
                    (0.203, 0.545),
                    (0., 0.601),
                ],
                7,
                false,
            );
            if k != 0 {
                ball(&mut harvest, q + d * 0.413 - Y * 0.326, 0.095 + 0.021 * v);
            }
        }
    }
    // A single climb-free trunk. Small branches bend within the canopy.
    b.buf(Mat::Wood, heart).append(&wood, Mat4::IDENTITY);
    b.hull(
        foot - vec3(0.23, 0., 0.206),
        heart + vec3(0.153, 1.008, 0.206),
        Surface::Wood,
    );
    b.buf(Mat::Cloth, heart).append(&canopy, Mat4::IDENTITY);
    b.buf(Mat::Cloth, heart).append(&harvest, Mat4::IDENTITY);
}
fn square(b: &mut Builder) {
    for (i, (x, z)) in [(-7.461, 39.238), (18.581, 63.43), (-9.253, 65.15)]
        .into_iter()
        .enumerate()
    {
        orange(b, vec3(x, 0., z), i as i32)
    }
    for (j, (x, z)) in [
        (-9.636, 39.131),
        (17.457, 65.651),
        (-12.649, 42.387),
        (17.263, 37.498),
        (-22.699, 61.374),
    ]
    .into_iter()
    .enumerate()
    {
        planter(
            b,
            vec3(x, 0., z),
            0.836 + (j as f32 * 2.).cos() * 0.112,
            j as i32 * 13,
        )
    }
    let well = vec3(-6., 0., 54.);
    for (s, dy) in [(-1., 0.07), (1., 0.)] {
        let p = well + E * s * 1.234;
        block(b, Mat::Wood, p + Y * 1.933, vec3(0.116, 1.59, 0.12), IVORY);
        let mut roof = Buf::default();
        for j in 0..9 {
            let x = (j as f32 - 4.) * 0.346;
            roof.tint = if j % 3 == 1 { IVORY } else { TEAL };
            roof.surface(3, 5, |u, v| {
                let u = if s > 0. { u } else { 1. - u };
                well + Y * (4.113 - 0.836 * v * v + dy)
                    + N * s * 1.693 * v
                    + E * (x + 0.346 * (u - 0.5))
            });
        }
        cast(b, Mat::Cloth, well, &roof);
        rod(
            b,
            Mat::Gold,
            well + vec3(-1.641, 3.272 + dy, s * 1.681),
            well + vec3(1.624, 3.272 + dy, s * 1.681),
            0.097,
            BRASS,
        );
        rod(
            b,
            Mat::Wood,
            p + Y * 3.207 - S * 1.511,
            p + Y * 3.207 + S * 1.511,
            0.099,
            HONEY,
        );
    }
    let q = well + Y * 4.141;
    rod(b, Mat::Gold, q - E * 1.65, q + E * 1.65, 0.089, BRASS);
    let drum = well + Y * 3.076;
    rod(
        b,
        Mat::Wood,
        drum - W * 1.478,
        drum + W * 1.478,
        0.136,
        HONEY,
    );
    tube(b, drum, well + Y * 0.934, 0.052, Mat::Cloth, IVORY);
    lamp(b, well + Y * 2.284, vec3(0.293, 1.839, 1.412), 5.469)
}

/// The old glass market above the arcade. A copper cap, lantern and
/// stained clerestory make the ride legible from across the canal.
fn lantern(b: &mut Builder, p: Vec3, r: f32) {
    let mut roof = Buf {
        tint: TEAL * 0.917,
        uv_scale: 2.217,
        ..Default::default()
    };
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let f = Frame3::at(p);
    let profile = [
        (1.02, 0.),
        (1.079, 0.096),
        (1.075, 0.147),
        (0.976, 0.172),
        (0.941, 0.358),
        (0.742, 0.639),
        (0.492, 0.822),
        (0.244, 0.904),
        (0.193, 1.009),
        (0.239, 1.188),
        (0.137, 1.351),
        (0., 1.438),
    ]
    .map(|(x, y)| (x * r, y * r));
    roof.lathe(f, &profile, 24, false);
    for j in 0..12 {
        let d = vec3((j as f32 * PI / 6.).sin(), 0., (j as f32 * PI / 6.).cos());
        let bead: Vec<_> = profile[2..9]
            .iter()
            .map(|&(w, h)| p + d * w + Y * (h + 0.018))
            .collect();
        rim.tube(&bead, 0.061, 0.047, 7)
    }
    for i in [2, 8, 9] {
        ring(&mut rim, p + Y * profile[i].1, Y, profile[i].0, 0.087, 24)
    }
    let peak = p + Y * r * 1.439;
    ball(&mut rim, peak, 0.214);
    rim.tube(&[peak - Y * 0.34, peak + Y * 1.118], 0.071, 0.032, 9);
    cast(b, Mat::Tiles, p, &roof);
    b.buf(Mat::Gold, p).append(&rim, Mat4::IDENTITY);
}
fn market(b: &mut Builder) {
    let base = vec3(46.936, 15.362, 99.996);
    block(
        b,
        Mat::Plaster,
        base,
        vec3(11.388, 3.523, 5.471),
        PINK * 0.782,
    );
    block(
        b,
        Mat::Stone,
        base + Y * 3.49,
        vec3(11.573, 0.23, 5.672),
        IVORY,
    );
    for s in [-1., 1.] {
        let n = N * s;
        let p = base + n * 5.476;
        block(
            b,
            Mat::Stone,
            p + Y * 0.309,
            vec3(11.476, 0.142, 0.253),
            HONEY,
        );
        for j in -4..=4 {
            let c = p + E * (j as f32 * 2.505) + Y * 0.616;
            light(b, c, n, 0.928, 1.186, j % 2 == 0)
        }
        let n = E * s;
        let p = base + n * 11.387;
        block(
            b,
            Mat::Stone,
            p + Y * 0.31,
            vec3(0.249, 0.146, 5.447),
            HONEY,
        );
        for j in -1..=1 {
            let c = p + N * j as f32 * 2.963 + Y * 0.606;
            light(b, c, n, 1.07, 1.088, j != 1);
        }
        lantern(b, base + Y * 3.686 + n * 7.582, 2.967);
    }
    lantern(b, base + Y * 3.681, 4.731);
    // The side opposite the domes used to have a bare fire wall facing
    // the basket, a whole block without a single door or casement.
    for (i, x) in [18.369, 24.726, 31.183, 38.257, 42.875]
        .into_iter()
        .enumerate()
    {
        let p = vec3(x, 7.564, 83.);
        light(b, p, N, 1.665, 2.932, i != 1);
    }
    // The water side is the first view from the square. The choir is
    // an acoustic gallery, with paired bells between the arched lights.
    for (i, x) in [16.02, 20.775, 28.473, 32.486, 40.309, 44.167]
        .into_iter()
        .enumerate()
    {
        light(b, vec3(x, 7.318, 81.984), S, 1.425, 2.825, i % 3 != 1)
    }
    for x in [24.497, 36.231] {
        let p = vec3(x, 8.852, 81.631);
        arch(b, p, S, 1.612, 0.624, 0.351, HONEY);
        for s in [-1., 1.] {
            block(
                b,
                Mat::Stone,
                p + E * s * 1.773 - Y * 0.962,
                vec3(0.191, 0.992, 0.351),
                IVORY,
            )
        }
        let yoke = p + Y * 0.263 + S * 0.27;
        rod(
            b,
            Mat::Wood,
            yoke - E * 1.867,
            yoke + E * 1.867,
            0.16,
            HONEY,
        );
        let mut bell = Buf {
            tint: BRASS,
            ..Default::default()
        };
        bell.lathe(
            Frame3::at(yoke),
            &[
                (0.126, 0.),
                (0.154, -0.18),
                (0.494, -0.223),
                (0.721, -0.471),
                (0.776, -1.023),
                (1.137, -1.542),
                (1.169, -1.739),
                (1.036, -1.812),
                (0.893, -1.626),
                (0.139, -0.441),
            ],
            20,
            false,
        );
        ball(&mut bell, yoke - Y * 1.874, 0.235);
        cast(b, Mat::Gold, yoke, &bell)
    }
    block(
        b,
        Mat::Stone,
        vec3(29.51, 6.695, 81.834),
        vec3(16.331, 0.199, 0.399),
        IVORY,
    );
    block(
        b,
        Mat::Tiles,
        vec3(29.536, 12.54, 81.781),
        vec3(16.378, 0.127, 0.445),
        TEAL,
    );
    for x in [20.66, 28.374] {
        let p = vec3(x, 3.465, 83.);
        sconce(b, p, N, 1.135)
    }
}

fn battery(b: &mut Builder) {
    b.area = Area::Wharf;
    // Ship's guns mounted *above* the arena. The ground-level cover
    // remains the captain's, and all approaches to him are kept clear.
    for s in [-1., 1.] {
        let tower = vec3(s * 5.6, 0., 131.213);
        light(b, tower + Y * 8.237, N, 1.176, 2.417, true);
        sconce(b, tower + Y * 3.782, N, 1.236);
        for x in [11.06, 17.266, 22.497] {
            let p = vec3(s * x, 5.103, 130.02);
            arch(b, p, N, 1.529, 0.597, 0.376, HONEY);
            let mut stone = Buf {
                tint: INK,
                ..Default::default()
            };
            let f = Frame3 {
                at: p,
                rot: Quat::from_rotation_arc(Y, N),
            };
            stone.cylinder(f, 1.464, 1.475, 0.194, 18);
            stone.bevel_box(Frame3::at(p - Y * 0.734), vec3(1.493, 0.781, 0.122), 0.023);
            for d in [-1., 1.] {
                block(
                    b,
                    Mat::Stone,
                    p + E * d * 1.732 - Y * 0.806,
                    vec3(0.202, 0.885, 0.431),
                    IVORY,
                )
            }
            let mouth = p + Y * 0.249;
            stone.lathe(
                Frame3 {
                    at: mouth,
                    rot: f.rot,
                },
                &[
                    (0.516, 0.024),
                    (0.532, 0.374),
                    (0.362, 1.753),
                    (0.48, 1.981),
                    (0.494, 2.216),
                    (0.325, 2.291),
                    (0.303, 1.616),
                    (0., 1.587),
                ],
                14,
                false,
            );
            cast(b, Mat::Trim, p, &stone);
            block(
                b,
                Mat::Stone,
                p + N * 0.177 - Y * 1.592,
                vec3(2.097, 0.205, 0.664),
                IVORY,
            );
            let mut rim = Buf {
                tint: BRASS,
                ..Default::default()
            };
            for (a, r) in [(0.457, 0.526), (1.531, 0.412), (2.169, 0.499)] {
                ring(&mut rim, mouth + N * a, N, r, 0.067, 14)
            }
            b.buf(Mat::Gold, p).append(&rim, Mat4::IDENTITY);
        }
    }
    let c = vec3(0., 6.897, 130.652);
    light(b, c, N, 1.778, 2.024, true);
    for s in [-1., 1.] {
        b.banner(vec3(s * 8.247, 8.57, 130.163), N, 1.271, 5.572)
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    dyers(b);
    square(b);
    market(b);
    battery(b)
}
