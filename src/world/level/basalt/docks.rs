//! A shallow-draft clinker boat lies on its skids for a new coat of
//! pitch. The winch cable runs to the old slip behind the staging.
use super::*;
use thicket::{bed, teeth};
use works::*;

fn skiff(b: &mut Builder, p: Vec3, d: Vec3) {
    let x = Y.cross(d);
    let keel = |u: f32| p + d * (10.71 * (u - 0.5)) + Y * (0.638 * (2. * u - 1.).powi(4) + 0.39);
    let point = |u: f32, v: f32, s: f32| {
        let full = 0.093 + 1.507 * (PI * u).sin().max(0.).powf(0.729);
        keel(u)
            + Y * (1.391 * v + 0.326 * (2. * u - 1.).powi(6) * v)
            + x * (s * full * (0.136 + v * 1.672 - v * v * 0.792))
    };
    let rib = |v: f32, s: f32| {
        (0..=18)
            .map(|i| point(i as f32 / 18., v, s))
            .collect::<Vec<_>>()
    };
    let mut g = Buf {
        tint: SALT,
        ..Default::default()
    };
    for s in [-1., 1.] {
        for j in 0..5 {
            g.tint = if j % 2 == 0 { SALT } else { BRASS };
            g.surface(18, 2, |u, v| {
                point(if s > 0. { 1. - u } else { u }, (j as f32 + v) / 5., s)
            });
        }
        let mut lining = Buf {
            tint: OXIDE,
            ..Default::default()
        };
        lining.tube(&rib(0.863, s), 0.074, 0.066, 7);
        lining.tint = INK;
        lining.tube(&rib(1., s), 0.147, 0.125, 8);
        cast(b, Mat::Trim, p, &lining);
    }
    g.tint = FLINT;
    // Bowward tangent crossed with starboard points up. This is
    // also the landing surface between the gunwales and the mast.
    g.surface(18, 2, |u, v| point(u, 0.851, 2. * v - 1.));
    for j in 0..7 {
        let u = (j as f32 + 1.) / 8.;
        let height = if j % 2 == 0 { 0.87 } else { 0.351 };
        let a = point(u, height, -1.);
        let c = point(u, height, 1.);
        g.tube(&[a, c], 0.141, 0.141, 9);
    }
    for u in [0., 1.] {
        let a = keel(u);
        let c = point(u, 1., 0.) + Y * 0.61 + d * (u - 0.5) * 0.753;
        g.tube(&[a, c], 0.27, 0.156, 8);
        // A turned cap under the painter ring closes each stem.
        g.tint = BRASS;
        g.lathe(
            Frame3::at(c),
            &[(0.151, -0.401), (0.293, -0.305), (0.316, -0.197), (0., -0.174)],
            12,
            false,
        );
        g.tint = FLINT;
        ring(&mut g, c, d, 0.227, 0.058, 11);
    }
    cast(b, Mat::Wood, p, &g);
    for s in [-1., 1.] {
        let q = p + d * s * 2.691;
        girder(
            b,
            q - x * 2.014 + Y * 0.156,
            q + x * 2.014 + Y * 0.156,
            0.211,
            0.227,
            Mat::Wood,
            BRASS,
        );
        for side in [-1., 1.] {
            let a = q + x * side * 1.033;
            beam(
                b,
                a - Y * 0.133,
                a + Y * 0.957 + x * side * 0.212,
                0.157,
                SHALE,
            );
        }
    }
    let mast = p + Y * 6.913 + d * 0.747;
    tube(b, p + d * 0.747, mast, 0.147, Mat::Wood, SALT);
    let tip = mast + d * 2.408 - Y * 0.893;
    beam(b, mast - Y * 0.751 - d * 2.16, tip, 0.104, BRASS);
    for s in [-1., 1.] {
        rope(
            b,
            mast,
            point(if s > 0. { 0.942 } else { 0.033 }, 1., 0.),
            0.463,
            0.052,
        )
    }
    let mut canvas = Buf {
        tint: vec3(0.137, 0.569, 0.618),
        ..Default::default()
    };
    canvas.surface(9, 7, |u, v| {
        tip - d * (4.438 * u * (1. - v * 0.199)) + x * (0.521 * (v * PI).sin())
            - Y * (v * (2.783 + 0.108 * (u * 21.76).sin()) - u * 0.139)
    });
    cast(b, Mat::Cloth, p, &canvas);
}
fn capstan(b: &mut Builder, p: Vec3) {
    let mut head = Buf {
        tint: INK,
        ..Default::default()
    };
    head.lathe(
        Frame3::at(p),
        &[
            (0.716, -0.201),
            (0.703, 0.192),
            (0.434, 0.341),
            (0.415, 0.947),
            (0.703, 1.148),
            (0.699, 1.312),
            (0., 1.312),
        ],
        10,
        false,
    );
    cast(b, Mat::Trim, p, &head);
    let mut coil = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let turns: Vec<_> = (0..=54)
        .map(|i| {
            let u = i as f32 / 54.;
            p + vec3(
                (TAU * 3. * u).sin() * 0.47,
                0.373 + 0.61 * u,
                (TAU * 3. * u).cos() * 0.47,
            )
        })
        .collect();
    coil.tube(&turns, 0.094, 0.092, 7);
    cast(b, Mat::Cloth, p, &coil);
}
fn slip(b: &mut Builder) {
    awning(
        b,
        A + vec3(9.374, 0., 4.648),
        -X,
        6.437,
        3.423,
        6.234,
        OXIDE,
    );
    skiff(b, A + vec3(-10.333, 0., 4.163), vec3(-0.281, 0., 0.9597));
    for (x, z, r) in [
        (6.438, 2.79, 0.723),
        (7.574, 3.796, 0.667),
        (8.341, 2.28, 0.831),
        (11.82, 8.57, 0.782),
        (10.31, 8.628, 0.504),
        (-5.352, 4.759, 0.612),
        (-6.518, 4.261, 0.551),
        (-6.477, 6.35, 0.683),
    ] {
        barrel(b, A + X * x + Z * z, r);
    }
    for s in [-1., 1.] {
        let q = A + X * s * 4.831;
        let dock = q + Z * 12.239;
        for m in [q + Z * 7.84, dock] {
            capstan(b, m)
        }
        rope(b, q + Z * 7.84 + Y * 0.893, dock + Y * 0.812, 0.331, 0.078);
        lampstand(b, q + Z * 10.345 - X * s * 1.139, false);
        let a = A + X * s * 3.51 + Z * 2.152;
        for j in 0..5 {
            let low = a + Z * (1.217 * j as f32);
            painted(b, Mat::Trim, low, vec3(0.262, 0.033, 0.462), BRASS, 0.031);
        }
        let q = A + X * s * 13.348 + Z * 10.887;
        bed(b, q - X * s * 0.512, 1.102, if s < 0. { 46 } else { 88 });
        teeth(
            b,
            A + vec3(if s < 0. { -36.527 } else { 20.813 }, 3.542, 18.574),
            7,
            3.517,
            if s < 0. { 518 } else { 894 },
        );
    }
    bed(b, A + vec3(-7.35, 0., 1.112), 0.896, 297);
    bed(b, A + vec3(6.578, 0., -0.749), 1.213, 114);
    bed(b, A + vec3(-5.936, 0., 10.574), 0.743, 3);
    let yard = A + X * 9.78 + Z * 6.672;
    for s in [-1., 1.] {
        let a = yard + Z * s * 1.349;
        beam(b, a, a + Y * 2.91, 0.171, FLINT);
    }
    for t in 0..7 {
        let a = yard + Y * (0.47 + t as f32 * 0.324);
        rope(b, a - Z * 1.354, a + Z * 1.354, 0.316, 0.042);
        let x = a.with_y(yard.y) + Z * (t as f32 - 3.) * 0.384;
        rod(b, Mat::Cloth, x + Y * 0.349, x + Y * 2.246, 0.041, SALT);
    }
}

fn sea_gate(b: &mut Builder) {
    let p = vec3(-30., 14., -99.826);
    let mid = p + Y * 3.036;
    for s in [-1., 1.] {
        let t = p + X * 5.374 * s;
        let base = t.with_y(-16.212);
        let mut leg = Buf {
            tint: SHALE,
            ..Default::default()
        };
        leg.lathe(
            Frame3::yaw(t, s * 0.416),
            &[
                (2.017, base.y - t.y),
                (1.767, -0.145),
                (1.178, 0.875),
                (1.227, 2.41),
                (1.404, 2.979),
                (0., 3.296),
            ],
            7,
            false,
        );
        cast(b, Mat::StoneDeep, t, &leg);
        tube(b, t + Y * 0.394, t + Y * 0.593, 1.626, Mat::Gold, BRASS);
        tube(b, t + Y * 3., t + Y * 3.291, 1.542, Mat::Tiles, OXIDE);
        let seat = t - Z * 1.695 - Y * 1.867;
        solid(
            b,
            Mat::StoneDeep,
            seat - Y * 0.766,
            vec3(0.733, 0.761, 1.16),
            SHALE,
        );
        lampstand(b, seat, false);
        let q = t + Y * 4.763;
        pipe(
            b,
            &[
                t - Z * 1.461 - Y * 15.083,
                q - Z * 1.461,
                q - Z * 0.733 + Y * 0.892,
                q + Z * 7.495 + Y * 0.892,
                t.with_y(18.591) + Z * 10.387,
                t + Z * 10.387 - Y * 5.536,
            ],
            0.333,
            OXIDE,
        );
        let j = p + X * s * 4.539;
        pipe(
            b,
            &[
                j.with_y(3.417) - Z * 20.113,
                j - Z * 20.113 - Y * 5.323,
                j - Z * 17.731 - Y * 4.611,
                j - Z * 3.484 + Y * 2.339,
                j - Z * 1.1 + Y * 2.792,
            ],
            0.21,
            JADE,
        );
        // Masonry saddles carry the feed pipe up to the last flange.
        // On this side the road meets the cave and the joints can be
        // reached from above as well as from the steps.
        if s < 0. {
            for (z, rise, depth) in [
                (-118.423, 9.212, 7.58),
                (-106.148, 14.987, 6.12),
                (-101.842, 16.264, 2.873),
            ] {
                let top = vec3(j.x, rise, z);
                solid(b, Mat::StoneDeep, top - Y * depth, vec3(0.467, depth, 0.662), SHALE);
                for (cut, mat) in [(0.409, Mat::Trim), (0.676, Mat::Gold)] {
                    let a = top - Y * cut;
                    solid(b, mat, a, vec3(0.52, 0.063, 0.707), BRASS);
                }
            }
        }
        let foot = p + Z * 16.238;
        lampstand(b, foot + X * s * 5.216, s > 0.);
    }
    let mut top = Buf {
        tint: OXIDE,
        ..Default::default()
    };
    top.arch(Frame3::at(mid), 8.84, 1.492, 2.468, 0., PI);
    cast(b, Mat::Tiles, p, &top);
    let mut rib = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for r in [4.418, 5.785] {
        let curve: Vec<_> = (0..=25)
            .map(|i| {
                let a = i as f32 * PI / 25.;
                mid - Z * 1.318 + vec3(a.cos(), a.sin(), 0.) * r
            })
            .collect();
        rib.tube(&curve, 0.129, 0.129, 8);
    }
    cast(b, Mat::Gold, p, &rib);
    let crest = mid + Y * 5.343 - Z * 1.313;
    porthole(b, crest, -Z, 1.204, true);
    for j in -3..=3 {
        let a = j as f32 * 0.481;
        let n = vec3(a.sin(), a.cos(), 0.);
        let mut cresting = Buf {
            tint: if j % 2 == 0 { BRASS } else { JADE },
            ..Default::default()
        };
        cresting.tube(
            &[
                crest + n * 1.161,
                crest + n * if j % 2 == 0 { 2.691 } else { 1.973 },
            ],
            0.301,
            0.076,
            6,
        );
        cast(b, Mat::Gold, crest, &cresting);
    }
    for (at, sz, id) in [
        // Leave the ladder and the full width of its landing clear.
        // A tooth can spread more than three radii from the seed.
        (vec3(-67.846, 18.981, -93.622), 3.083, 37),
        // Keep the low southern tooth off the coping of the dyke.
        // Its sloping crown used to lead inside the lower stone band.
        (vec3(-37.538, 22.191, -61.633), 3.661, 17),
        (vec3(-16.527, 15.26, -105.627), 3.246, 63),
    ] {
        teeth(b, at, 8, sz, id);
    }
    let p = vec3(-30., 14., -90.);
    for (x, z, s) in [
        (-4.68, 5.38, 0.738),
        (-4.32, -5.917, 0.62),
        (4.553, -5.472, 0.574),
    ] {
        barrel(b, p + X * x + Z * z, s);
    }
    bed(b, p + vec3(-4.312, 0., 6.392), 1.456, 73);
    bed(b, p + vec3(5.43, 0., -3.041), 0.931, 19);
    for x in [-16.49, -8.442] {
        let q = vec3(x, 14., -88.);
        for s in [-1., 1.] {
            let end = q + Z * 2.949 * s;
            capstan(b, end);
        }
    }
    for s in [-1., 1.] {
        let a = J + vec3(3.47 * s, 0., -14.153);
        let q = J + vec3(8.63 * s, 0., -6.761);
        bed(b, q, 1.237, if s > 0. { 62 } else { 17 });
        barrel(b, a, 0.673);
        barrel(b, a + X * 1.54, 0.719);
        lampstand(b, J + vec3(7.84 * s, 0., -1.841), false);
    }
    pipe(
        b,
        &[
            vec3(-13.242, 16.739, -67.521),
            vec3(-10.143, 16.739, -71.552),
            vec3(-9.269, 16.739, -71.552),
            vec3(-8.534, 16.739, -70.847),
            vec3(-8.534, 16.739, -65.213),
            vec3(-8.604, 18.272, -64.281),
            vec3(-5.734, 18.272, -64.281),
        ],
        0.5,
        OXIDE,
    );
    awning(b, J + vec3(9.054, 0., -7.87), Z, 3.727, 4.364, 6.463, JADE);
    lampstand(b, J + vec3(12.121, 0., -0.352), true);
}
pub(super) fn build(b: &mut Builder) {
    slip(b);
    sea_gate(b);
}
