//! The first stop of the organ is its air supply. A ladder in the
//! breathing pocket gives away the reed shop. From above the canal,
//! the visitor sees the instrument reflected in the gallery beyond.
use super::super::{
    craft::{fixtures::*, slab},
    shapes::Buf,
};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, TEAL};
use carver::{HONEY, INK, MINT, arch, light, sconce};
const Y: Vec3 = Vec3::Y;
const DECK: f32 = 5.342;
const RING: Vec3 = vec3(45.52, DECK, 105.968);

fn shell(b: &mut Builder) {
    let hue = PAINT[7];
    // The soffit joins the ceiling to both walls above the west ladder.
    // This closes the old roof seam directly above the workshop arch.
    solid(
        b,
        Mat::Wood,
        vec3(46.739, 12.831, 91.874),
        vec3(15.138, 0.713, 1.313),
        HONEY,
    );
    solid(
        b,
        Mat::Wood,
        vec3(32.761, 12.812, 101.293),
        vec3(1.172, 0.683, 8.132),
        HONEY,
    );
    // The three quays meet on a brass-drained course of darker tiles.
    solid(
        b,
        Mat::PavingDeep,
        vec3(31.035, -0.162, 115.925),
        vec3(1.667, 0.231, 0.647),
        IVORY,
    );
    // The west door opens to the air pocket between the vaults. From the
    // street both doors are visible, on opposite sides of the instrument.
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(31.079, -0.174, 90.),
        vec3(31.711, 13.511, 110.),
        &[(97.62, 102.38, 0., 6.103)],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(62.316, DEEP, 90.),
        vec3(63., 13.511, 110.),
        &[(96.362, 101.752, 0., 5.187)],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(31.711, DEEP, 109.315),
        vec3(62.316, 13.511, 110.),
        &[(35.693, 40.187, 0., 5.441)],
    );
    wall(
        b,
        Mat::Plaster,
        hue,
        vec3(31.711, DEEP, 90.),
        vec3(62.316, 13.511, 90.722),
        &[],
    );
    roof(b, vec2(31., 90.), vec2(63., 110.), 13.547, 0.342, 0.419);
    b.hull(
        vec3(31.193, 13.473, 90.092),
        vec3(62.91, 13.682, 109.876),
        Surface::Wood,
    );
    for (q, d, r) in [
        (vec3(31.043, 6.018, 100.), W, 2.417),
        (vec3(37.94, 5.316, 109.976), N, 2.387),
        (vec3(62.943, 5.118, 99.057), E, 2.737),
    ] {
        arch(b, q, d, r, 0.729, 0.628, HONEY);
        for s in [-1., 1.] {
            let a = q + Y.cross(d) * (r + 0.288) * s + d * 0.168;
            tube(b, a.with_y(-0.142), a, 0.318, Mat::Marble, IVORY);
            for y in [0.313, q.y - 0.294] {
                let p = a.with_y(y);
                tube(b, p - Y * 0.237, p + Y * 0.209, 0.397, Mat::Trim, MINT);
            }
            sconce(b, a.with_y(2.777) + d * 0.309, d, 0.826);
        }
    }
    ladder(b, vec3(31., -4.79, 100.), W, 4.79);
    let wet = vec3(29.741, -2.018, 100.);
    lamp(b, wet, vec3(0.295, 0.818, 1.392), 5.489);
    b.inscription(vec3(41.756, 0., 110.217), N, "reading.breath");
    for (i, x) in [33.119, 43.383, 49.42, 55.341, 60.174]
        .into_iter()
        .enumerate()
    {
        let r = if i == 0 { 1.184 } else { 1.526 };
        for (z, d) in [(110.021, N), (89.979, S)] {
            let p = vec3(x, 6.892, z);
            light(b, p, d, r, 3.392, i % 2 == 0);
            if d == N {
                awning(b, p - Y * 0.281, N, 3.485, (i + 1) % 3);
                if i > 0 {
                    light(b, p - Y * 5.194, N, r * 0.931, 2.997, i % 2 == 1);
                }
            }
        }
    }
    for z in [93.063, 105.781] {
        light(b, vec3(63.019, 4.237, z), E, 1.334, 4.811, true);
        light(b, vec3(62.31, 3.631, z), W, 1.374, 4.816, false);
        light(b, vec3(31.729, 7.761, z), E, 1.261, 3.169, true);
    }
    // Split timber ribs, tie rods and a central chain of glass pendants.
    for (i, x) in [33.665, 40.32, 50.975, 57.527, 61.617]
        .into_iter()
        .enumerate()
    {
        let apex = vec3(x, 13.173, 100.);
        girder(
            b,
            apex - S * 9.731,
            apex + S * 9.732,
            0.242,
            0.252,
            Mat::Wood,
            IVORY,
        );
        for s in [-1., 1.] {
            let p = apex + S * s * 8.463;
            solid(
                b,
                Mat::Wood,
                p - Y * 1.939,
                vec3(0.291, 2.095, 0.233),
                IVORY,
            );
            girder(
                b,
                p - Y * 3.417,
                p - S * s * 3.127,
                0.167,
                0.221,
                Mat::Wood,
                IVORY,
            );
            let q = p - S * s * 2.76;
            let l = q - Y * 1.913;
            rod(b, Mat::Trim, q, l, 0.06, INK);
            ball(b.buf(Mat::Ember, l), l, 0.305);
            ring(b.buf(Mat::Gold, l), l, Y, 0.337, 0.058, 13);
            if i % 2 == 1 {
                lamp(b, l - Y * 1.169, vec3(1., 0.773, 0.479), 8.107);
            }
        }
    }
}
fn transfer(b: &mut Builder) {
    // The balanced catwalk starts overhead. Venting the first cylinder
    // lowers it and opens the service arch at the same time.
    let center = vec3(53.672, DECK, 100.529);
    let half = vec3(4.078, 0.332, 1.981);
    let mut g = Model::new();
    box_at(&mut g, Mat::Wood, Vec3::ZERO, half, IVORY);
    for s in [-1., 1.] {
        let a = N * s * 1.728;
        box_at(
            &mut g,
            Mat::Trim,
            a + Y * 0.233,
            vec3(4.126, 0.127, 0.141),
            TEAL,
        );
        for k in [-1., 1.] {
            let at = center + E * k * 3.697 + a;
            let end = at.with_y(13.277);
            tube(b, at - Y * 0.241, end, 0.082, Mat::Trim, BRASS);
            ring(b.buf(Mat::Gold, end), end - Y * 0.374, N, 0.587, 0.101, 14);
            let q = E * k * 3.697 + a;
            box_at(&mut g, Mat::Trim, q, vec3(0.153, 0.477, 0.169), BRASS);
        }
    }
    district::lift(
        b,
        g,
        center + Y * (5.829 - half.y),
        half,
        -Y * 5.829,
        LungOne,
        2.517,
    );
    wooden_gate(
        b,
        vec3(62.662, 0., 99.057),
        5.477,
        5.316,
        true,
        Y * 5.713,
        LungOne,
    );
    let landing = vec3(60.033, DECK, 99.539);
    slab(b, landing, 2.283, 3.06, 0.618, Mat::Wood);
    ladder(b, vec3(59.852, 0., 96.479), S, DECK);
    painted(
        b,
        Mat::Trim,
        vec3(59.852, DECK - 0.093, 96.435),
        vec3(0.722, 0.11, 0.178),
        BRASS,
        0.018,
    );
    let step = vec3(60.033, 2.498, 105.139);
    slab(b, step, 2.273, 2.54, 0.488, Mat::Wood);
    ladder(b, vec3(57.76, 0., 105.33), W, 2.498);
    painted(
        b,
        Mat::Trim,
        vec3(57.718, 2.395, 105.33),
        vec3(0.167, 0.123, 0.739),
        BRASS,
        0.018,
    );
    for (x, z, h) in [
        (58.286, 97.104, 4.873),
        (61.697, 97.311, 4.958),
        (61.647, 102.147, 4.926),
        (58.282, 102.071, 4.889),
        (61.538, 106.971, 2.252),
        (58.86, 107.097, 2.174),
    ] {
        let a = vec3(x, 0., z);
        tube(b, a - Y * 0.117, a + Y * h, 0.237, Mat::Wood, IVORY);
        tube(b, a + Y * 0.054, a + Y * 0.511, 0.291, Mat::Trim, MINT);
    }
}
fn voice(b: &mut Builder) {
    // From the ring the moving bridge is on the player's right. The
    // larger pipes taper towards the twin horns across the square.
    // The wind chest is built up to the sounding board. A deep oak
    // ceiling closes the pockets behind the pipes where a climb could
    // put a hand above the tiles without leaving the room.
    solid(
        b,
        Mat::Wood,
        vec3(46.977, 12.667, 100.064),
        vec3(15.418, 0.912, 9.336),
        INK,
    );
    let p = RING;
    let back = p + N * 0.974;
    solid(
        b,
        Mat::Wood,
        back + Y * 2.825,
        vec3(3.492, 3.082, 0.56),
        INK,
    );
    solid(
        b,
        Mat::Marble,
        back + Y * 5.872,
        vec3(3.713, 0.192, 0.911),
        HONEY,
    );
    for i in -3i32..=3 {
        let x = i as f32;
        let mut g = Buf {
            tint: MINT,
            ..Default::default()
        };
        let l = 1.931 - 0.399 * x.abs();
        let foot = back + E * x * 0.893 + Y * 5.971;
        g.lathe(
            Frame3::at(foot),
            &[
                (0., -0.13),
                (0.391, 0.),
                (0.367, l),
                (0.269, l),
                (0.269, l - 0.34),
                (0., l - 0.349),
            ],
            12,
            false,
        );
        cast(b, Mat::Trim, foot, &g);
        ring(
            b.buf(Mat::Gold, foot),
            foot + Y * (l - 0.12),
            Y,
            0.383,
            0.054,
            15,
        );
    }
    for s in [-1., 1.] {
        let q = p + E * s * 2.685 + Y * 3.739;
        let a = q + S * 0.339;
        tube(b, a - Y * 3.817, a + Y * 2.07, 0.419, Mat::Trim, TEAL);
        for h in [-3.517, -1.728, 1.445] {
            let v = a + Y * h;
            tube(b, v - Y * 0.119, v + Y * 0.139, 0.508, Mat::Gold, BRASS);
        }
        sconce(b, a + S * 0.362, S, 0.941);
    }
    organ::casework(b, p);
    organ::mouth(b, 2, p);
    // A scale pattern traces the air coming in from the intake below.
    for i in -2..=2 {
        let q = vec3(45.52 + 0.627 * i as f32, DECK - 0.294, 98.143);
        let r = 0.156 + 0.021 * (2 - i32::abs(i)) as f32;
        ring(b.buf(Mat::Gold, q), q, S, r, 0.052, 13);
    }
    for i in 0..4 {
        let foot = vec3(42.893 + i as f32 * 1.742, 0., 106.923);
        // Vertical pistons suspend the pipe gallery, with daylight
        // between them from the high windows on the street.
        tube(b, foot - Y * 0.231, foot + Y * 5.17, 0.718, Mat::Trim, TEAL);
        for h in [0.19, 2.678, 4.369] {
            let a = foot + Y * h;
            tube(b, a - Y * 0.122, a + Y * 0.211, 0.869, Mat::Trim, BRASS);
        }
    }
    // A real duct can be followed through the shop and back to the twin
    // bells. Collars on it are the same metal as those at the regulator.
    let mut copper = Buf {
        tint: MINT,
        ..Default::default()
    };
    let elbow = vec3(48.196, 9.472, 107.631);
    copper.tube(
        &[
            elbow,
            elbow + E * 4.723,
            elbow + E * 5.48 + N * 0.372,
            elbow + E * 6.483 + N * 1.028,
            elbow + E * 10.371 + N * 1.028,
        ],
        0.48,
        0.442,
        15,
    );
    cast(b, Mat::Trim, elbow, &copper);
    for i in 0..3 {
        let q = elbow + E * (i as f32 * 1.649 + 0.88);
        ring(b.buf(Mat::Gold, q), q, E, 0.49, 0.084, 18);
    }
    let q = vec3(58.567, 9.47, 108.659);
    tube(b, q, q.with_z(115.731), 0.44, Mat::Trim, MINT);
    tube(
        b,
        q.with_z(115.716) - E * 0.28,
        vec3(68.264, 9.47, 115.716),
        0.445,
        Mat::Trim,
        MINT,
    );
    for x in [59.773, 63.662, 66.543] {
        let p = vec3(x, 9.47, 115.716);
        ring(b.buf(Mat::Gold, p), p, E, 0.483, 0.075, 17);
    }
}
pub(super) fn build(b: &mut Builder) {
    shell(b);
    let landing = vec3(40.721, DECK, 92.721);
    slab(b, landing, 9.011, 2.00, 0.513, Mat::Wood);
    ladder(b, vec3(35.646, 0., 94.721), N, DECK);
    let upper = vec3(45.312, DECK, 103.694);
    slab(b, upper, 4.282, 5.509, 0.63, Mat::Wood);
    let take = vec3(45.52, DECK, 94.659);
    b.leg(Move::Jump, take, take.with_z(98.231));
    b.leg(Move::Walk, upper, upper + E * 3.29);
    let y = vec3(45.52, DECK, 94.578);
    for k in [-1., 1.] {
        let a = y + E * k * 1.842;
        for z in [a.z - 0.343, 98.517] {
            let root = a.with_z(z);
            let bot = root.with_y(-0.263);
            tube(b, bot, root + Y * 0.741, 0.221, Mat::Wood, IVORY);
            tube(
                b,
                root + Y * 0.537,
                root + Y * 0.826,
                0.287,
                Mat::Trim,
                BRASS,
            );
        }
    }
    for x in [33.064, 39.775, 48.752, 53.872, 58.716] {
        let a = vec3(x, 0., 90.757);
        light(b, a + Y * 0.697, N, 1.168, 2.365, true);
        // The relief high on the inside of the wall is a glass tile,
        // not another foothold in reach of the clerestory above it.
        let q = a + Y * 8.758;
        let mut inlay = Buf {
            tint: if x < 41. { HONEY } else { MINT },
            ..Default::default()
        };
        for k in -1..=1 {
            let p = q + E * k as f32 * 0.743;
            let h = if k == 0 { 2.123 } else { 1.567 };
            inlay.bevel_box(Frame3::at(p), vec3(0.32, h, 0.062), 0.036);
            ring(
                b.buf(Mat::Gold, p),
                p + Y * (h - 0.226) + N * 0.063,
                N,
                0.235,
                0.042,
                12,
            );
        }
        b.buf(Mat::Trim, a).append(&inlay, Mat4::IDENTITY);
    }
    for x in [36.81, 43.38, 48.92, 54.44, 60.13] {
        let p = vec3(x, 6.664, 109.213);
        light(b, p, S, 1.228, 3.826, x > 52.);
    }
    for (x, z) in [
        (32.716, 93.382),
        (38.557, 93.521),
        (48.848, 93.312),
        (41.762, 99.679),
        (48.797, 99.819),
    ] {
        let q = vec3(x, 0., z);
        tube(b, q - Y * 0.209, q + Y * 5.116, 0.302, Mat::Wood, HONEY);
        let a = q + Y * 2.983;
        for d in [-1., 1.] {
            girder(
                b,
                a,
                a + Y * 1.94 + E * d * 1.706,
                if d > 0. { 0.138 } else { 0.206 },
                0.171,
                Mat::Wood,
                IVORY,
            );
        }
    }
    for x in [51.828, 54.221, 56.586] {
        let a = vec3(x, 0., 93.643);
        goods(b, "crate", a, 0., 1.46);
        goods(b, "barrel", a + N * 2.256, 0., 1.079);
    }
    sconce(b, vec3(32.067, 3.068, 96.942), E, 1.);
    sconce(b, vec3(31.953, 3.341, 103.964), E, 0.928);
    // A double lead of ducts angles towards the belfry as you leave.
    for z in [99.154, 103.061] {
        let a = vec3(72.862, 1.028, z);
        light(b, a, W, 0.942, 2.456, true);
    }
    carver::planter(b, vec3(71.911, 0., 100.993), 0.857, 7);
    sconce(b, vec3(54.24, 3.016, 109.247), S, 1.);
    b.item(Pickup::Medkit, vec3(54.24, 0.597, 107.131));
    // Approach the first stop from the locks or the guards' market.
    b.trigger(
        Aabb::new(vec3(31.82, -0.53, 96.13), vec3(62.27, 8.84, 109.201)),
        Action::Wake(7),
    );
    transfer(b);
    voice(b);
}
