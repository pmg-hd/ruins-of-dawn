//! The leeward lip. A bank of bare pipes peels away from the steam
//! curtain. At the comb the split in the rock has a second, lower lip.
use super::*;
use thicket::{agave, bed, teeth};
use works::*;

pub(super) const STACKS: [(Vec3, f32, f32); 2] = [
    (vec3(-146.387, 42.973, 90.217), 7.262, 27.341),
    (vec3(-124.273, 43.218, 92.586), 6.374, 20.571),
];

fn condenser(b: &mut Builder, p: Vec3, r: f32, h: f32) {
    let mut side = Buf {
        tint: vec3(0.664, 0.756, 0.765),
        ..Default::default()
    };
    let body = |u: f32| r * (0.572 + 0.811 * (u - 0.682).powi(2));
    let mut profile = vec![(r * 1.311, -p.y - 18.5), (r * 1.027, 0.732)];
    for i in 0..=16 {
        let u = i as f32 / 16.;
        profile.push((body(u), 2.341 + (h - 2.341) * u));
    }
    profile.extend([
        (r * 0.679, h + 0.312),
        (r * 0.53, h + 0.373),
        (r * 0.493, h - 4.67),
        (0., h - 4.67),
    ]);
    side.lathe(Frame3::at(p), &profile, 23, false);
    cast(b, Mat::Stone, p, &side);
    let mut grill = Buf {
        tint: vec3(0.119, 0.466, 0.456),
        ..Default::default()
    };
    for j in 0..15 {
        let a = j as f32 * TAU / 15.;
        let d = vec3(a.sin(), 0., a.cos());
        let spine: Vec<_> = (0..=8)
            .map(|k| {
                let u = k as f32 / 8.;
                let n = a + 0.673 * u;
                p + vec3(n.sin(), 0., n.cos()) * body(u) + Y * (2.341 + (h - 2.341) * u)
            })
            .collect();
        grill.tube(&spine, 0.194, 0.109, 6);
        let heel = p + d * r * 0.97;
        let q = heel + Y * 4.43 - d * r * 0.1;
        grill.tube(&[heel - Y * 0.282, q], 0.491, 0.364, 6);
        if j % 2 == 1 {
            porthole(b, q, d, r * 0.116, false);
        }
    }
    cast(b, Mat::Trim, p, &grill);
    for (height, rad) in [
        (1.292, 1.059),
        (5.629, 0.853),
        (h - 0.541, 0.659),
        (h + 0.347, 0.689),
    ] {
        let q = p + Y * height;
        let mut rail = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut rail, q, Y, rad * r, 0.231, 24);
        cast(b, Mat::Trim, q, &rail);
    }
    lamp(b, p + Y * h, vec3(0.37, 2.83, 3.331), 8.9)
}
fn sluice(b: &mut Builder) {
    let p = N + vec3(-9.1, 0., 15.263);
    for s in [-1., 1.] {
        let q = p + X * s * 4.461;
        let high = q + Y * 8.43;
        pipe(
            b,
            &[
                q - Y * 42.364,
                high - Y * 0.572,
                high - X * s * 0.593,
                high - X * s * 4.461,
            ],
            0.382,
            INK,
        );
        tube(b, q - Y * 0.681, q + Y * 1.154, 0.581, Mat::Tiles, OXIDE);
        for i in 0..5 {
            let t = q + Y * (1.674 + 1.436 * i as f32);
            tube(b, t, t + Y * 0.173, 0.423, Mat::Trim, BRASS);
        }
    }
    // The bronze guides take the weight of the moving bar. The larger
    // steam risers sit outside the masonry and clear the sliding ends.
    for s in [-1., 1.] {
        let base = p + X * s * 3.216;
        tube(
            b,
            base - Y * 0.346,
            base + Y * 8.431,
            0.117,
            Mat::Gold,
            BRASS,
        );
    }
    let rail = p + Y * 0.452;
    let mut canopy = Model::new();
    box_at(
        &mut canopy,
        Mat::StoneDeep,
        Vec3::ZERO,
        vec3(3.458, 0.375, 0.623),
        FLINT,
    );
    for i in -3..=3 {
        let q = X * i as f32 * 0.932;
        box_at(
            &mut canopy,
            Mat::Trim,
            q - Z * 0.656,
            vec3(0.33, 0.316, 0.063),
            if i % 2 == 0 { BRASS } else { JADE },
        );
    }
    heights::moving(
        b,
        canopy,
        rail,
        vec3(3.41, 0.328, 0.604),
        Quat::IDENTITY,
        Y * 7.168,
        SprayShield,
    );
    let q = N + vec3(10.491, 0., 7.367);
    bed(b, q, 1.475, 28);
    awning(b, N + vec3(-1.672, 0., -9.79), X, 3.472, 5.927, 5.874, JADE);
    for j in -2..=2 {
        let a = N + vec3(j as f32 * 1.541, 0., -10.561);
        barrel(b, a, 0.729)
    }
    teeth(b, N + vec3(10.273, 11.68, 21.12), 9, 3.267, 585);
    teeth(b, N + vec3(-20.382, 9.81, 7.47), 6, 3.631, 64);
    lampstand(b, N + vec3(-11.273, 0., 7.421), true);
    lampstand(b, N + vec3(8.991, 0., -4.362), false);
}
fn comb(b: &mut Builder) {
    // Tall black flutes shelter the vent field. Leave a slit at +9
    // so the glint below can be seen while crossing the shelf.
    for (j, (x, h, z, r)) in [
        (-14.362, 12.644, 16.43, 3.108),
        (-9.516, 17.827, 15.326, 3.327),
        (-5.371, 13.212, 13.348, 2.416),
        (-2.816, 20.463, 16.63, 3.14),
        (1.771, 15.732, 16.986, 3.426),
        (3.12, 8.431, 13.917, 1.679),
        (3.841, 6.264, 20.327, 1.581),
        (15.339, 9.528, 15.034, 2.156),
        (15.618, 11.239, 20.013, 2.216),
        (13.851, 13.43, 23.756, 2.39),
        (9.687, 6.873, 25.11, 2.918),
        (6.453, 9.317, 24.29, 2.153),
        (17.174, 19.347, 7.886, 3.423),
        (16.181, 14.27, 2.412, 3.28),
        (12.637, 1.279, 9.783, 1.794),
    ]
    .into_iter()
    .enumerate()
    {
        let tip = F + vec3(x, h, z);
        shore::stone(b, tip, r, 597 + j as i32);
        if j % 3 == 0 {
            agave(b, tip, 1.129, 54 + j as i32)
        }
        let stem = tip - X * r * 0.721 - Z * r * 0.701;
        let mut shard = Buf {
            tint: vec3(0.067, 0.437, 0.569),
            ..Default::default()
        };
        shard.lathe(
            Frame3::yaw(stem - Y * h * 0.54, 0.573),
            &[
                (r * 0.181, -h - 11.73),
                (r * 0.269, -h * 0.542),
                (r * 0.42, -h * 0.23),
                (r * 0.438, 0.371),
                (r * 0.208, h * 0.26),
                (0., h * 0.398),
            ],
            5,
            false,
        );
        cast(b, Mat::Pane, stem, &shard);
    }
    let sun = F + vec3(10.48, -6.36, 18.476);
    let bowl = sun + Z * 3.387 - X * 0.893;
    let mut nacre = Buf {
        tint: SHALE,
        ..Default::default()
    };
    for i in -5..=5 {
        let a = i as f32 * 0.273;
        let d = vec3(a.sin(), a.cos(), 0.);
        let v = vec3(a.cos(), -a.sin(), 0.);
        let n = bowl + X * 0.449;
        nacre.tint = SALT.lerp(SEA, (i as f32 * 0.12).abs());
        nacre.surface(4, 4, |u, t| {
            n + d * (0.046 + 3.363 * t) + v * ((u - 0.5) * 0.976 * t)
                - Z * (0.493 * t * t + 0.151 * (u * PI).sin() + 0.462 * t)
        });
    }
    cast(b, Mat::Stone, bowl, &nacre);
    for i in -5..=5 {
        let a = i as f32 * 0.273;
        let d = vec3(a.sin(), a.cos(), 0.);
        let v = vec3(a.cos(), -a.sin(), 0.);
        let t = bowl + X * 0.449;
        let mut stripe = Buf {
            tint: BRASS,
            ..Default::default()
        };
        let points: Vec<_> = (0..=4)
            .map(|j| {
                let u = j as f32 / 4.;
                t + d * (0.046 + 3.363 * u)
                    - v * 0.438 * u
                    - Z * (0.493 * u * u + 0.073 + 0.462 * u)
            })
            .collect();
        stripe.tube(&points, 0.046, 0.076, 7);
        cast(b, Mat::Trim, bowl, &stripe);
    }
    lamp(
        b,
        bowl + Y * 1.673 - Z * 2.231,
        vec3(0.161, 4.356, 6.127),
        8.267,
    );
    for i in [-1., 1.] {
        agave(b, sun + X * 1.864 * i, 0.723, 137 + (i as i32));
    }
    barrel(b, F + vec3(10.27, 0., -5.423), 0.722);
    bed(b, F + vec3(6.2, 0., 11.71), 0.826, 24);
    bed(b, F + vec3(-9.347, 0., 7.42), 1.371, 70);
    bed(b, F + vec3(-10.617, 0., -8.521), 1.661, 71);
    lampstand(b, F + vec3(-12., 0., 4.43), false);
    lampstand(b, F + vec3(11.178, 0., 11.271), true);
    teeth(b, F + vec3(-19.357, 6.671, -22.176), 8, 3.467, 12);
    teeth(b, F + vec3(15.873, 6.136, -21.358), 6, 3.284, 415);
    teeth(b, F + vec3(-26.921, 7.326, 15.718), 6, 2.476, 94);
}

fn governor(b: &mut Builder) {
    let a = G + vec3(1.431, 0., -10.114);
    let mut trunk = Buf {
        tint: FLINT,
        ..Default::default()
    };
    trunk.lathe(
        Frame3::yaw(a, 0.41),
        &[
            (2.243, -0.373),
            (2.064, 0.221),
            (1.954, 0.618),
            (1.807, 3.425),
            (1.269, 3.872),
            (0., 3.914),
        ],
        12,
        false,
    );
    cast(b, Mat::StoneDeep, a, &trunk);
    for s in [-1., 1.] {
        let cap = G + vec3(s * 11.131, 0., 4.611);
        let q = cap + Y * 2.267;
        let drain = cap - Z * 14.769;
        let start = if s < 0. { drain - Y * 8.271 } else { a };
        if s > 0. {
            // The rising elbow turns immediately above the walkway.
            // Seat the bend in a bolted stone collar on the intake.
            solid(b, Mat::StoneDeep, drain + Y * 0.422, vec3(0.854, 1.197, 0.86), SHALE);
            solid(b, Mat::Trim, drain + Y * 1.617, vec3(0.873, 0.119, 0.887), OXIDE);
            for side in [-1., 1.] {
                let bolt = drain + X * (side * 0.584) + Y * 1.239;
                rod(b, Mat::Gold, bolt - Z * 0.939, bolt + Z * 0.931, 0.098, BRASS);
            }
        }
        pipe(
            b,
            &[
                start,
                drain + Y * 0.124,
                drain + Y * 6.793,
                q + Y * 4.736,
                q + Y * 6.914,
                q + Y * 6.914 + Z * 14.691,
            ],
            0.523,
            if s < 0. { OXIDE } else { JADE },
        );
        let body = cap + Y * 1.817;
        let mut pump = Buf {
            tint: SHALE,
            ..Default::default()
        };
        pump.lathe(
            Frame3::at(body),
            &[
                (1.58, -2.261),
                (1.67, -1.237),
                (1.248, -0.413),
                (1.397, 2.051),
                (1.171, 2.697),
                (0.581, 3.27),
            ],
            13,
            false,
        );
        cast(b, Mat::Tiles, body, &pump);
        porthole(b, body - X * 1.426 * s, -X * s, 0.862, s < 0.);
        for v in [0.324, 1.327, 3.551] {
            let q = cap + Y * v;
            tube(
                b,
                q,
                q + Y * 0.173,
                if v < 1. { 1.716 } else { 1.484 },
                Mat::Trim,
                BRASS,
            );
        }
        let q = G + vec3(s * 8.541, 0., 9.772);
        bed(b, q, 1.37, 8);
        lampstand(b, q + X * s * 2.37, false);
    }
    pipe(
        b,
        &[
            a + Y * 3.881,
            a + Y * 6.092,
            a + Y * 6.739 - X * 0.771,
            G + vec3(-5.29, 6.739, -10.114),
            G + vec3(-5.29, -3.423, -10.114),
        ],
        0.647,
        GREEN,
    );
    bed(b, G + vec3(8.271, 0., -11.367), 1.324, 251);
    // The sea intake cuts a clear channel under the piston. Keep the
    // fan of basalt below the quay and south of its moving span.
    teeth(b, G + vec3(-23.664, -8.571, -22.731), 8, 3.139, 41);
    teeth(b, G + vec3(14.023, 4.13, -22.976), 8, 4.747, 71);
    let header = G + vec3(0., 13.231, 18.477);
    pipe(
        b,
        &[
            header - X * 11.73 - Y * 3.871,
            header - X * 7.861,
            header + X * 8.92,
            header + X * 12.101 - Y * 4.992,
        ],
        0.912,
        JADE,
    );
}
const GREEN: Vec3 = vec3(0.117, 0.471, 0.468);

pub(super) fn build(b: &mut Builder) {
    sluice(b);
    comb(b);
    for (p, r, h) in STACKS {
        condenser(b, p, r, h)
    }
    governor(b);
}
