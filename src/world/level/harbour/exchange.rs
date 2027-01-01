//! The tide exchange. The tide gauge is always over the shore with
//! stairs. From the opposite bank the two blue intakes light the dive.
//! The great arch carries a suspended sail loft across the shipping cut.
use super::super::{
    craft::{fixtures::*, flora},
    shapes::Buf,
};
use super::*;
use bells::{BRASS, IVORY, TEAL};
use carver::*;
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const PATINA: Vec3 = vec3(0.123, 0.399, 0.451);
const RHUBARB: Vec3 = vec3(0.498, 0.103, 0.068);

fn lantern(b: &mut Builder, p: Vec3, s: f32) {
    let mut dome = Buf {
        tint: MINT,
        ..Default::default()
    };
    let mut veins = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut trim = Buf {
        tint: INK,
        ..Default::default()
    };
    let mut drum = Buf {
        tint: IVORY,
        ..Default::default()
    };
    let mut glass = Buf::default();
    let f = Frame3::at(p);
    let hi = p + Y * s * 2.092;
    let point = |a: f32| E * a.cos() + N * a.sin();
    drum.cylinder(f, 0.899 * s, 0.869 * s, s * 0.891, 12);
    let profile = [
        (0., 0.867),
        (1.052, 0.891),
        (1.072, 0.981),
        (0.967, 1.035),
        (0.922, 1.287),
        (0.819, 1.513),
        (0.641, 1.699),
        (0.418, 1.858),
        (0.197, 2.041),
        (0., 2.073),
    ]
    .map(|(r, h)| (r * s, h * s));
    dome.lathe(f, &profile, 24, true);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let v = point(a);
        let path: Vec<_> = profile[2..9]
            .iter()
            .map(|&(r, h)| p + v * r + Y * h)
            .collect();
        veins.tube(&path, 0.034 * s, 0.016 * s, 7);
        trim.tube(
            &[p + v * 0.89 * s, p + v * 0.885 * s + Y * 0.871 * s],
            0.072 * s,
            0.054 * s,
            7,
        );
        let c = p + point(a + PI / 12.) * 0.854 * s + Y * s * 0.47;
        let b = Frame3::yaw(c, PI * 0.5 - a - PI / 12.);
        glass.bevel_box(b, vec3(0.099, 0.222, 0.024) * s, 0.018);
    }
    ring(&mut veins, p + Y * s * 0.917, Y, s * 1.059, 0.035 * s, 24);
    trim.lathe(
        Frame3::at(hi),
        &[
            (0., -0.19),
            (0.264, -0.13),
            (0.322, 0.01),
            (0.128, 0.126),
            (0.065, 0.474),
            (0., 0.681),
        ]
        .map(|(r, y)| (r * s, y * s)),
        12,
        false,
    );
    let crown = hi + Y * s * 0.648;
    ball(&mut veins, crown, 0.116 * s);
    ring(
        &mut veins,
        crown + Y * s * 0.221,
        E,
        0.213 * s,
        0.039 * s,
        16,
    );
    for (mesh, mat) in [
        (&veins, Mat::Gold),
        (&trim, Mat::Trim),
        (&drum, Mat::Marble),
        (&dome, Mat::Trim),
        (&glass, Mat::Ember),
    ] {
        cast(b, mat, p, mesh);
    }
}

fn customs(b: &mut Builder) {
    let c = vec3(-120., 0., -6.);
    // A single tide gauge supplies the end of the vista from the gate.
    let heart = c + Y * 9.726 + E * 0.46;
    let frame = |v: Vec3| Frame3 {
        at: v,
        rot: Quat::from_rotation_arc(Y, E),
    };
    let mut fine = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut wave = Buf {
        tint: PATINA,
        ..Default::default()
    };
    wave.cylinder(frame(heart + W * 0.691), 4.429, 4.213, 0.722, 32);
    ring(&mut fine, heart + E * 0.069, E, 4.177, 0.137, 36);
    ring(&mut fine, heart + E * 0.149, E, 3.517, 0.086, 34);
    for i in 0..24 {
        let t = i as f32 * PI / 12.;
        let v = N * t.cos() + Y * t.sin();
        let a = heart + v * 3.734 + E * 0.138;
        if i % 3 == 0 {
            rivet(&mut fine, a, E, 0.163)
        } else {
            fine.tube(&[a - v * 0.128, a + v * 0.217], 0.067, 0.046, 6)
        }
    }
    let mut sun = Buf {
        tint: HONEY,
        ..Default::default()
    };
    let a = heart + Y * 0.641 + E * 0.148;
    sun.cylinder(frame(a), 1.539, 1.503, 0.241, 20);
    for i in -5..=5 {
        let t = i as f32 * PI / 7.;
        let v = N * t.sin() + Y * t.cos();
        fine.tube(
            &[
                a + v * 1.703,
                a + v * (if i % 2 == 0 { 2.56 } else { 2.147 }),
            ],
            0.203,
            0.021,
            6,
        )
    }
    for j in 0..3 {
        let d = heart + E * 0.401 - Y * (0.481 + j as f32 * 0.672);
        let path = (0..=24)
            .map(|k| {
                let u = (k as f32 - 12.) / 12.;
                d + N * u * (3.197 - j as f32 * 0.241) + Y * (u * 7.57).sin() * 0.242
            })
            .collect::<Vec<_>>();
        fine.tube(&path, 0.116, 0.124, 7)
    }
    cast(b, Mat::Gold, c, &fine);
    cast(b, Mat::Trim, c, &wave);
    cast(b, Mat::Ember, c, &sun);
    lantern(b, c + Y * 16.864 + W * 4.016, 4.331);
    for i in [-1., 1.] {
        let p = c + N * i * 5.965 + E * 0.191;
        block(
            b,
            Mat::StoneDeep,
            p + Y * 8.456,
            vec3(0.824, 8.677, 0.852),
            IVORY,
        );
        for (y, r) in [
            (0.824, 1.167),
            (4.73, 1.034),
            (11.273, 1.044),
            (15.744, 1.244),
        ] {
            block(b, Mat::Marble, p + Y * y, vec3(r, 0.29, r), IVORY)
        }
        sconce(b, p + Y * 3.941 + E * 0.789, E, 1.184);
        b.banner(p + Y * 14.925 + E * 0.913, E, 1.581, 5.54);
    }
    for z in [-29., -22., -15.45, 2.873] {
        light(b, vec3(-120., 10.474, z), E, 1.351, 2.989, z < 0.)
    }
    for (x, z, h) in [
        (-120., -25.76, 10.38),
        (-120., -18.61, 6.109),
        (-120., -15., 5.953),
    ] {
        sconce(b, vec3(x, h, z), E, 1.113)
    }
    for z in [-8.924, -6., -3.076] {
        let p = c.with_z(z);
        block(
            b,
            Mat::Wood,
            p + Y * 1.87 + E * 0.051,
            vec3(0.088, 1.917, 1.277),
            INK,
        );
        arch(b, p + Y * 3.573 + E * 0.136, E, 1.217, 0.341, 0.215, IVORY);
        awning(b, p + Y * 3.633, E, 2.816, if z == -6. { 0 } else { 1 });
        for i in -3..=3 {
            let u = p + E * 0.184 + N * i as f32 * 0.317;
            rod(b, Mat::Trim, u + Y * 0.101, u + Y * 3.607, 0.051, BRASS)
        }
    }
    // A sunken salt garden at the bottom of the west stairs.
    for (x, z, k) in [
        (-116.867, -12.328, 3),
        (-117.253, -19.398, 1),
        (-104.446, -0.091, 0),
    ] {
        goods(b, "crate", vec3(x, 0., z), 0.113, 1.364);
        goods(b, "barrel", vec3(x + 1.584, 0., z - 0.412), 0.064, 0.79);
        planter(b, vec3(x, 0., z + 1.737), 1.269, k)
    }
}

fn vault(b: &mut Builder) {
    // A footbridge for the guild above the broken apron. The piers
    // remain on the banks, clear of the line of the four jumps.
    let x = -80.183;
    let span = vec3(x, 5.349, -7.396);
    let r = 10.861;
    for side in [-1., 1.] {
        let p = span + N * side * (r + 0.523);
        let base = p.with_y(-5.028);
        block(
            b,
            Mat::StoneDeep,
            p - Y * 4.993,
            vec3(1.732, 5.72, 0.824),
            IVORY,
        );
        block(
            b,
            Mat::Stone,
            base + Y * 2.673,
            vec3(1.947, 2.629, 1.124),
            HONEY,
        );
        block(
            b,
            Mat::Marble,
            p - Y * 0.118,
            vec3(1.975, 0.272, 1.096),
            IVORY,
        );
        block(
            b,
            Mat::Stone,
            p + Y * 5.618,
            vec3(1.473, 5.993, 0.621),
            IVORY,
        );
        for d in [E, W] {
            sconce(b, p + d * 1.68 - Y * 1.337, d, 1.111)
        }
        let mut strut = Buf {
            tint: IVORY,
            uv_scale: 2.514,
            ..Default::default()
        };
        for i in 0..6 {
            let t = (i as f32 + 0.56) / 6.;
            let dx = t * 9.287;
            let u = span + N * side * dx;
            let h = (r * r - dx * dx).sqrt() + 0.562;
            let a = u + Y * h;
            strut.cylinder(Frame3::at(a), 0.316, 0.226, 11.961 - h, 9)
        }
        cast(b, Mat::Stone, p, &strut);
    }
    arch(b, span, E, r, 2.614, 1.077, IVORY);
    arch(b, span + Y * 0.413, E, r + 0.625, 2.781, 0.33, RHUBARB);
    block(
        b,
        Mat::Wood,
        span + Y * 12.356,
        vec3(1.566, 0.524, 12.997),
        INK,
    );
    for side in [-1., 1.] {
        let a = span + E * side * 1.506 + Y * 13.853;
        girder(
            b,
            a + N * 12.973,
            a - N * 12.973,
            0.11,
            0.124,
            Mat::Trim,
            BRASS,
        );
        for k in -9..=9 {
            let c = a + N * k as f32 * 1.342;
            tube(b, c, c - Y * 1.168, 0.082, Mat::Trim, PATINA);
        }
    }
    let a = span + Y * 10.673;
    for d in [E, W] {
        let c = a + d * 1.438;
        b.banner(c + Y * 2.177, d, 2.097, 4.634);
        for s in [-1., 1.] {
            let p = c + N * 2.249 * s;
            sconce(b, p + Y * 0.537, d, 1.28)
        }
    }
}

// A small table on the balcony lets the crew study the grid without
// committing a single move. A dial always denotes an inspection point.
fn survey(b: &mut Builder) {
    let p = vec3(-82., 7., -29.278);
    let mut stand = Buf {
        tint: INK,
        ..Default::default()
    };
    stand.lathe(
        Frame3::at(p),
        &[
            (0., -0.131),
            (0.624, -0.084),
            (0.616, 0.197),
            (0.311, 0.278),
            (0.204, 0.848),
            (0.764, 0.964),
            (0.846, 1.083),
            (0., 1.089),
        ],
        16,
        false,
    );
    cast(b, Mat::Wood, p, &stand);
    let c = p + Y * 1.128;
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut brass, c, Y, 0.809, 0.058, 19);
    ring(&mut brass, c, Y, 0.624, 0.025, 19);
    for k in -2..=2 {
        let u = k as f32 * 0.186;
        for d in [E, N] {
            let a = c + d * u;
            let t = Y.cross(d) * 0.446;
            brass.tube(&[a - t, a + t], 0.014, 0.021, 6)
        }
    }
    ring(&mut brass, p + N * 0.383 + Y * 0.57, N, 0.346, 0.059, 16);
    brass.tube(
        &[p + N * 0.426 + Y * 0.791, p + N * 0.398 + Y * 0.391],
        0.086,
        0.087,
        8,
    );
    ball(&mut brass, p + N * 0.431 + Y * 0.833, 0.084);
    cast(b, Mat::Gold, p, &brass);
    b.usable(UseKind::Port(Control::InspectLock), p + N * 0.738, N, true);
}

fn bourse(b: &mut Builder) {
    for side in [-1., 1.] {
        let d = -E * side;
        let x = -82. + side * 16.;
        for z in [-40.19, -46.217, -52.286] {
            let a = vec3(x, 8.34, z);
            light(b, a, d, 1.552, 3.83, z < -44.);
            awning(
                b,
                a + Y * 0.426 + d * 0.296,
                d,
                4.764,
                if side > 0. { 0 } else { 1 },
            );
            block(
                b,
                Mat::StoneDeep,
                a - Y * 0.47 + d * 0.312,
                vec3(0.767, 0.122, 2.647),
                IVORY,
            )
        }
        let sill = vec3(x, 4.742, -45.99) + d * 4.119;
        block(b, Mat::Tiles, sill, vec3(0.292, 0.228, 11.976), PATINA);
        for k in 0..6 {
            let q = sill + N * (10. - 4. * k as f32);
            arch(b, q - Y * 2.498, d, 1.556, 0.501, 0.267, IVORY);
            let u = q - Y * 3.48 - d * 0.21;
            block(b, Mat::Wood, u, vec3(0.231, 1.647, 1.458), INK);
            if k % 2 == 0 {
                sconce(b, q + N * 1.976 + d * 0.224 - Y * 1.772, d, 0.962)
            }
        }
        let post = vec3(-82. + side * 16.771, 7., -30.729);
        let n = post + Y * 6.573;
        block(b, Mat::Tiles, n, vec3(1.384, 0.192, 1.947), PATINA);
        sconce(b, post + Y * 3.224, N, 1.143);
        let foundation = n + S * 1.791;
        lantern(b, foundation, 1.682);
        planter(b, post + N * 0.917, 1.047, if side > 0. { 6 } else { 1 });
    }
    let c = vec3(-82., 4.94, -62.);
    for (u, r, h) in [
        (-10.6, 1.032, 2.292),
        (-7.247, 1.085, 3.861),
        (7.247, 1.085, 3.817),
        (10.6, 1.096, 2.512),
    ] {
        light(b, c + E * u + Y * 2.64, N, r, h, u * h < 28.)
    }
    let crest = c + Y * 4.524;
    arch(b, crest, N, 4.484, 0.983, 0.693, IVORY);
    for s in [-1., 1.] {
        let at = c + E * s * 4.847;
        block(
            b,
            Mat::Stone,
            at + Y * 2.213,
            vec3(0.387, 2.418, 0.427),
            IVORY,
        );
        sconce(b, at + Y * 3.906 + N * 0.398, N, 1.066);
        b.banner(at + N * 0.586 + Y * 8.23, N, 1.528, 3.326);
    }
    block(b, Mat::Wood, c + Y * 2.208, vec3(4.423, 2.371, 0.173), INK);
    let mut emblem = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let at = crest + N * 0.263;
    ring(&mut emblem, at, N, 2.614, 0.154, 29);
    ring(&mut emblem, at, N, 2.281, 0.08, 26);
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        let d = Y * a.sin() + E * a.cos();
        emblem.tube(
            &[
                at + d * 0.812,
                at + d * 1.861,
                N.cross(d) * 0.174 + at + d * 2.119,
            ],
            0.218,
            0.062,
            8,
        );
        rivet(&mut emblem, at + d * 2.936, N, 0.156);
    }
    ring(&mut emblem, at, N, 0.896, 0.123, 18);
    cast(b, Mat::Gold, c, &emblem);
    // The line of six moorings continues straight from the lever pairs
    // across their bases. Changing colours is never the only label.
    for k in 0..6 {
        let p = fairway::peg(k * 2) + E * 0.849;
        let tint = fairway::CARGO[k];
        block(
            b,
            Mat::Cloth,
            p - Y * 0.071,
            vec3(1.661, 0.106, 0.894),
            tint,
        );
        for s in [-1., 1.] {
            let a = p + E * s * 1.672;
            rod(b, Mat::Gold, a + N * 0.907, a - N * 0.881, 0.044, BRASS);
        }
    }
    for (x, z, y) in [
        (-104.227, -34., 8.642),
        (-111.477, -34., 8.127),
        (-117.21, -34., 10.17),
        (-55., -34., 8.317),
        (-48., -34., 6.336),
    ] {
        light(b, vec3(x, y, z), N, 1.387, 3.531, z + x < -88.);
    }
    for z in [-3., -11.592, -20., -26.6] {
        light(b, vec3(-42., 5.517, z), W, 1.496, 3.639, z > -12.);
        sconce(b, vec3(-42., 3.28, z), W, 1.14)
    }
    for x in [-73., -78., -83., -88., -93., -98.] {
        block(
            b,
            Mat::StoneDeep,
            vec3(x, 2.306, -19.983),
            vec3(0.432, 4.729, 0.594),
            IVORY,
        );
        sconce(b, vec3(x, 5.171, -19.516), N, 0.908);
        arch(
            b,
            vec3(x + 2.473, 3.52, -19.971),
            N,
            2.029,
            0.563,
            0.359,
            IVORY,
        );
    }
    for i in 0..6 {
        let c = vec3(-65. - (i as f32) * 6.518, 1.471, 5.);
        arch(b, c, S, 2.415, 0.816, 0.39, IVORY);
        let u = c + Y * 3.471;
        light(b, u, S, 1.317, 2.692, i % 3 != 1);
        awning(b, u + S * 0.346, S, 4.296, i % 4);
        for s in [-1., 1.] {
            let p = c + E * 2.64 * s;
            block(
                b,
                Mat::StoneDeep,
                p - Y * 3.097,
                vec3(0.311, 3.206, 0.434),
                HONEY,
            );
            if s < 0. {
                sconce(b, p + Y * 0.206 + S * 0.412, S, 0.941)
            }
        }
    }
}

fn waterway(b: &mut Builder) {
    // Gold spines lead the swimmer to the air between the intakes.
    for j in 0..8 {
        let p = vec3(-64.567 - j as f32 * 5., -4.756, -15.);
        for v in [-1., 1.] {
            rod(
                b,
                Mat::Gold,
                p + W * 0.762,
                p + E * 0.621 + N * v * 1.116,
                0.073,
                BRASS,
            )
        }
        for d in [N, S] {
            flora::tuft(b, p + d * 2.684, 1.344, j * 6 + 21);
        }
    }
    for (i, x) in [-71.69, -87.676].into_iter().enumerate() {
        let z = vec3(x, 1.314, -14.956);
        for s in [-1., 1.] {
            let v = z + N * s * 3.697;
            block(b, Mat::Stone, v, vec3(1.933, 0.393, 1.007), IVORY);
            block(
                b,
                Mat::StoneDeep,
                v + Y * 0.608,
                vec3(1.768, 0.287, 0.924),
                IVORY,
            );
            block(b, Mat::Wood, v + Y * 1.557, vec3(0.343, 0.837, 0.344), INK);
            let mut eye = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(&mut eye, v + Y * 2.726, N, 0.491, 0.126, 14);
            cast(b, Mat::Gold, v, &eye)
        }
        for side in [-1., 1.] {
            let c = z + E * side * 1.731;
            block(b, Mat::Marble, c, vec3(0.244, 0.197, 3.469), TEAL);
            let mut g = Buf {
                tint: MINT,
                ..Default::default()
            };
            for j in -4..=4 {
                let a = c + N * j as f32 * 0.583;
                let v = a + E * side * 0.109;
                g.tube(&[v - Y * 0.232, v - Y * 2.282], 0.063, 0.075, 7)
            }
            cast(b, Mat::Trim, c, &g);
        }
        for k in 0..3 {
            let a = z + Y * 0.043 + E * (k as f32 - 1.) * 0.846;
            let mut g = Buf {
                tint: if k == 1 {
                    IVORY
                } else if i == 1 {
                    MINT
                } else {
                    PINK
                },
                ..Default::default()
            };
            // Bolts of sailcloth drying above the culverts.
            g.cylinder(
                Frame3 {
                    at: a + N * 2.702,
                    rot: Quat::from_rotation_arc(Y, S),
                },
                0.331,
                0.336,
                5.414,
                10,
            );
            cast(b, Mat::Cloth, a, &g);
        }
    }
}
fn bank(b: &mut Builder, x: f32, z: f32, seed: f32) {
    let bed = Island {
        discs: vec![(vec3(x, 0.16, z), 4.)],
        thickets: vec![(vec2(x, z), 2.45)],
        depth: 0.8,
        bumps: 0.06,
        grass: 0.85,
        seed,
        ..Default::default()
    };
    super::super::cliffs::finish_island(b, &bed, 0);
    // The salt beds grow through the apron. Bed them in an actual
    // stone curb, including the low rim on the swimming side.
    let p = vec3(x, 0., z);
    let mut curb = Buf {
        tint: IVORY,
        ..Default::default()
    };
    curb.lathe(
        Frame3::at(p),
        &[
            (4.257, -0.163),
            (4.227, 0.133),
            (4.121, 0.266),
            (3.634, 0.267),
            (3.523, 0.174),
            (3.489, -0.187),
        ],
        25,
        false,
    );
    cast(b, Mat::Stone, p, &curb);
    let mut lip = Buf {
        tint: TEAL,
        ..Default::default()
    };
    ring(&mut lip, p + Y * 0.159, Y, 4.214, 0.043, 25);
    cast(b, Mat::Trim, p, &lip);
}

pub(super) fn build(b: &mut Builder) {
    customs(b);
    vault(b);
    survey(b);
    bourse(b);
    waterway(b);
    bank(b, -57.132, -10.947, 47.);
    bank(b, -106.663, -11.024, 32.);
    for (x, z) in [
        (-48.8, 3.503),
        (-56.267, 3.907),
        (-55.98, -18.048),
        (-95.882, -22.163),
        (-66.76, -21.659),
    ] {
        planter(
            b,
            vec3(x, if z < -20. { 7. } else { 0. }, z),
            1.231,
            (x * z) as i32,
        )
    }
}
