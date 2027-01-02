//! The old boar gate is counterweighted from three places. A block
//! coming to rest on its pan physically catches that cable, turns the
//! corresponding escutcheon and survives a visit to the other wing.
use super::*;
use masonry::{ladder, plinth};
pub(super) const PAWLS: [Flag; 3] = [MewsHoist, MewsSaddle, MewsLoft];
const LOFT: f32 = 29.34;
const TRACKS: [(Vec3, Vec3); 3] = [
    (vec3(64., 24., 2.05), vec3(64., 24., 6.62)),
    (vec3(63., 24., 28.), vec3(67.51, 24., 28.)),
    (vec3(74.24, LOFT, 30.38), vec3(77.92, LOFT, 35.17)),
];

fn rail(b: &mut Builder, a: Vec3, c: Vec3) {
    let d = (c - a).normalize();
    let q = a.lerp(c, 0.5);
    let side = Y.cross(d);
    let h = a.distance(c) * 0.5;
    b.level
        .block_zones
        .push(Aabb::around(q, d.abs() * h + side.abs() * 0.047 + Y * 1.1));
    for s in [-1., 1.] {
        let p = q + side * 0.55 * s;
        b.show_at(
            Mat::Trim,
            Frame3::yaw(p + Y * 0.046, dir_yaw(d)),
            vec3(0.096, 0.077, h - 0.722),
            INK,
        );
        b.show_at(
            Mat::Gold,
            Frame3::yaw(p + Y * 0.126, dir_yaw(d)),
            vec3(0.051, 0.022, h - 0.754),
            BRASS,
        );
    }
    let n = a.distance(c).ceil() as i32;
    for i in 1..n {
        let p = a.lerp(c, i as f32 / n as f32);
        b.show_at(
            Mat::Wood,
            Frame3::yaw(p - Y * 0.018, dir_yaw(d)),
            vec3(0.79, 0.039, 0.088),
            IVORY,
        );
    }
}

fn counterweight(b: &mut Builder, i: usize, a: Vec3, p: Vec3) {
    let half = crate::world::level::temple::BLOCK_HALF;
    let home = a + Y * half.y;
    let col = b.hull(home - half, home + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home, half, col });
    b.level.plates.push(PlateDef { pos: p, half: 0.95 });
    b.level.block_pawls.push(PAWLS[i]);
    let d = if i == 1 { X } else { Z };
    let side = Y.cross(d);
    // Each tackle has the same number of studs as the housing it turns.
    // Riders can also sight along the rope from the screen to the loft.
    let tie = p + Y * (if i == 1 { 8.46 } else { 4.62 });
    let axle = tie + side * 1.626;
    girder(b, tie - side * 1.66, axle, 0.169, 0.184, Mat::Wood, IVORY);
    for s in [-1., 1.] {
        let q = tie + side * 1.37 * s;
        tube(
            b,
            q + Y * 0.27,
            q - Y * (if i == 1 { 8.67 } else { 4.84 }),
            0.127,
            Mat::Wood,
            IVORY,
        );
        let hub = q - Y * 0.313;
        ring(b.buf(Mat::Gold, q), hub, side, 0.464, 0.083, 17);
        for k in 0..4 {
            let t = k as f32 * PI / 4.;
            let spoke = (Y * t.cos() + d * t.sin()) * 0.46;
            rod(b, Mat::Trim, hub - spoke, hub + spoke, 0.05, BRASS);
        }
        let toe = p + side * 1.371 * s;
        solid(
            b,
            Mat::Trim,
            toe + Y * 0.124,
            vec3(0.241, 0.13, 0.264),
            STORM,
        );
    }
    for k in 0..=i {
        let dot = tie + side * (k as f32 - i as f32 * 0.5) * 0.329 - d * 0.192;
        ball(b.buf(Mat::Ember, dot), dot, 0.123);
    }
    let fast = M + vec3((i as f32 - 1.) * 3.66, 8.49, 10.11);
    let high = fast + Y * 0.66 + Z * (2.7 + 0.16 * i as f32);
    let guide = vec3(axle.x, high.y + 0.42 * i as f32, axle.z);
    for (u, v) in [(axle, guide), (guide, high), (high, fast)] {
        rope(b, u, v, (u.distance(v) * 0.062).min(1.07), 0.065);
    }
}

// The retired horse lift now carries a short section of the loft.
// Until the first catch takes, only the lower passage gets past it.
fn loft(b: &mut Builder) {
    let start = vec3(58.85, LOFT, 22.25);
    slab(b, start, 3.07, 1.97, 0.59, Mat::Wood);
    ladder(b, vec3(57.43, LOFT, 20.26), -Z, 5.34, 1.11);
    let lift = vec3(66.08, LOFT, 22.25);
    let half = vec3(1.443, 0.347, 1.491);
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        Vec3::ZERO,
        half + vec3(0.032, 0., 0.032),
        IVORY,
    );
    for s in [-1., 1.] {
        box_at(
            &mut m,
            Mat::Trim,
            X * s * 1.16 + Y * 0.321,
            vec3(0.124, 0.047, 1.494),
            BRASS,
        );
        let p = lift + Z * s * 1.824;
        tube(b, p - Y * 5.43, p + Y * 5.33, 0.146, Mat::Trim, STORM);
        for d in [-1., 1.] {
            girder(
                b,
                p + Y * 4.344,
                p + X * d * 2.51 + Y * 4.75,
                0.164,
                0.137,
                Mat::Wood,
                IVORY,
            );
        }
    }
    heights::moving(
        b,
        m,
        lift - Y * (half.y + 4.22),
        half,
        Quat::IDENTITY,
        Y * 4.22,
        MewsHoist,
    );
    slab(b, vec3(74.95, LOFT, 22.25), 4.66, 1.87, 0.62, Mat::Wood);
    slab(
        b,
        vec3(74.31, LOFT, 25.25),
        1.36,
        1.13,
        0.67,
        Mat::PavingDeep,
    );
    slab(b, vec3(76.16, LOFT, 32.18), 4.67, 5.8, 0.641, Mat::Wood);
    ladder(b, vec3(71.47, LOFT, 36.39), -X, 5.34, 1.033);
    b.leg(Move::Jump, start + X * 2.58, lift - X * 1.13);
    b.leg(Move::Jump, lift + X * 1.19, lift + X * 4.54);
    for (x, z) in [
        (56.53, 23.67),
        (61.33, 23.67),
        (71., 21.04),
        (78.97, 21.04),
        (72.83, 27.02),
        (79.82, 27.02),
        (79.82, 36.56),
        (73.02, 36.56),
    ] {
        let p = vec3(x, 24., z);
        solid(b, Mat::Wood, p + Y * 2.29, vec3(0.203, 2.46, 0.243), IVORY);
        solid(
            b,
            Mat::StoneDeep,
            p + Y * 0.26,
            vec3(0.437, 0.349, 0.462),
            IVORY,
        );
        for s in [-1., 1.] {
            // Leave the climbing face of the rear post clear.
            if x == 73.02 && s < 0. {
                continue;
            }
            girder(
                b,
                p + Y * 3.26,
                p + Y * 4.764 + X * s * 1.823,
                0.125,
                0.141,
                Mat::Wood,
                IVORY,
            );
        }
    }
    for (x, z, w) in [
        (58.9, 23.64, 2.9),
        (75., 21.04, 4.55),
        (76.36, 27.01, 4.363),
        (76.33, 36.56, 4.262),
    ] {
        let q = vec3(x, LOFT - 0.747, z);
        solid(b, Mat::Wood, q, vec3(w, 0.187, 0.192), IVORY);
        for k in [-1., 1.] {
            livery::lantern(b, q + X * k * (w - 1.42) - Y * 0.83, true);
        }
    }
    // A sagging beam conceals the tack room from the centre of the yard.
    // Crawl beneath, or circle the open end of the stalls.
    let low = vec3(58.3, 26.91, 25.46);
    let stone = vec3(3.37, 1.697, 0.484);
    painted(b, Mat::StoneDeep, low, stone, IVORY, 0.023);
    b.hull_at(Frame3::at(low), stone - Vec3::splat(0.027), Surface::Stone);
    solid(
        b,
        Mat::Wood,
        low - Y * 1.616,
        vec3(3.32, 0.131, 0.56),
        IVORY,
    );
    b.item(Pickup::Medkit, vec3(57.56, 24.61, 29.75));
}

// Long, narrow horse stalls and a slatted feed rack. Guards patrol the
// lit seams; the saddle maker's side of the partition stays in shadow.
fn stalls(b: &mut Builder) {
    for (x, z, len) in [
        (61.66, 28.12, 2.73),
        (63.92, 32.56, 2.06),
        (70.19, 24.52, 2.66),
        (77.19, 16.51, 1.573),
    ] {
        let p = vec3(x, 24., z);
        solid(b, Mat::Wood, p + Y * 1.02, vec3(0.276, 1.085, len), IVORY);
        for s in [-1., 1.] {
            let q = p + Z * s * (len - 0.152);
            solid(
                b,
                Mat::StoneDeep,
                q + Y * 1.272,
                vec3(0.304, 1.342, 0.299),
                IVORY,
            );
            solid(
                b,
                Mat::Trim,
                q + Y * 2.536,
                vec3(0.376, 0.163, 0.321),
                BRASS,
            );
            for j in 0..3 {
                let y = 0.32 + 0.701 * j as f32;
                painted(
                    b,
                    Mat::Trim,
                    p + X * 0.272 * s + Y * y,
                    vec3(0.058, 0.088, len - 0.27),
                    INK,
                    0.016,
                );
            }
        }
        girder(
            b,
            p + Z * len + Y * 2.04,
            p - Z * len + Y * 2.04,
            0.343,
            0.087,
            Mat::Wood,
            STORM,
        );
    }
    for (i, x) in [58.93, 67.54, 76.15].into_iter().enumerate() {
        let rear = vec3(x, 24., 38.1);
        towers::bay(b, rear, -Z, 8.61, 5.14, 11.83, 6.08);
        let q = rear + Y * 10.84 - Z * 0.986;
        if i != 2 {
            // A stout pair of shutters backs the banner at the sill.
            let face = q + Z * 0.177;
            solid(
                b,
                Mat::Wood,
                face - Y * 3.846,
                vec3(2.633, 4.037, 0.306),
                STORM,
            );
            livery::standard(b, q - Z * 0.228, -Z, 2.327, 7.603, 1);
        }
        livery::ivy(b, rear + Z * 0.788 + Y * 10.83, Z, 6.57, 6.31);
    }
    // A real guard rail between the loft and the cut arch stones.
    solid(
        b,
        Mat::Wood,
        vec3(80.076, LOFT + 0.418, 32.091),
        vec3(0.214, 0.487, 5.541),
        IVORY,
    );
    // Small square openings let light through the weather screen.
    // The mesh sits inside the cut arch stones so they cannot snag a
    // jump from the rail. Leave the view across the yard clear.
    let slats = vec3(80.034, LOFT + 2.905, 32.092);
    b.hull_at(Frame3::at(slats), vec3(0.099, 2.152, 5.484), Surface::Wood);
    for k in -10..=10 {
        let p = slats + Z * k as f32 * 0.541;
        painted(b, Mat::Wood, p, vec3(0.118, 2.183, 0.063), IVORY, 0.021);
    }
    for j in -3..=3 {
        let p = slats + Y * j as f32 * 0.631 - X * 0.095;
        painted(b, Mat::Trim, p, vec3(0.06, 0.056, 5.567), BRASS, 0.017);
    }
    let left = vec3(54.59, 24., 26.11);
    solid(
        b,
        Mat::StoneDeep,
        left + Y * 4.54,
        vec3(0.541, 4.831, 12.09),
        IVORY,
    );
    for s in [-1., 1.] {
        let q = vec3(68. + 13.03 * s, 24., 26.);
        for k in [-1., 1.] {
            let p = q + Z * k * 6.01;
            if s > 0. {
                towers::bay(b, p, -X, 12.02, 7.81, 10.44, 1.843);
            } else {
                towers::loophole(b, p + Y * 6.95 + X * 0.187, X, 1.942, 3.46, true);
                livery::ivy(b, p + Y * 9.17 - X * 1.07, -X, 7.3, 8.3);
            }
        }
    }
    courts::roof(b, vec3(68., 35.724, 30.63), X, 8.17, 14.29, 5.02);
    for x in [55.52, 62.42, 70.34, 79.94] {
        let p = vec3(x, 34.72, 24.27);
        tube(b, p + Y * 1.365, p - Y * 4.167, 0.281, Mat::Wood, IVORY);
        livery::lantern(b, p - Y * 3.78, false);
    }
    // The L-shaped saddle racks cut the two sightlines across the
    // second track. A low feeder leaves room beside the west wall.
    for (p, d, w) in [
        (vec3(69.94, 24., 31.16), X, 3.61),
        (vec3(65.86, 24., 25.48), Z, 2.12),
    ] {
        let side = Y.cross(d);
        let q = p + Y * 1.286;
        solid(
            b,
            Mat::Wood,
            q,
            side.abs() * w + d.abs() * 0.219 + Y * 1.356,
            IVORY,
        );
        for h in [0.372, 2.284] {
            let p = p + Y * h;
            girder(
                b,
                p - side * (w + 0.093),
                p + side * (w + 0.093),
                0.314,
                0.097,
                Mat::Trim,
                BRASS,
            );
        }
        let n = w.ceil() as i32;
        for k in 0..n {
            let pin =
                q + Y * 0.508 + side * w * ((k as f32 + 0.5) * 2. / n as f32 - 1.) + d * 0.264;
            girder(
                b,
                pin - d * 0.166,
                pin + d * 0.367,
                0.173,
                0.112,
                Mat::Wood,
                STORM,
            );
            let mut g = Buf {
                tint: WINE,
                ..Default::default()
            };
            g.arch(Frame3::yaw(pin, dir_yaw(d)), 0.589, 0.089, 0.719, 0., PI);
            cast(b, Mat::Cloth, pin, &g);
            for s in [-1., 1.] {
                let u = pin + side * 0.351 * s + d * 0.163;
                rod(b, Mat::Wood, u, u - Y * 0.677, 0.045, INK);
                ring(b.buf(Mat::Gold, u), u - Y * 0.792, d, 0.093, 0.038, 9);
            }
        }
    }
    b.inscription(vec3(71.66, 24., 5.89), -Z, "reading.mews");
    // A closed tack cupboard screens the ladder. The valance over the
    // public entrance blocks a low sightline, but not a shot from above.
    let screen = vec3(60.91, 24., 18.63);
    solid(
        b,
        Mat::Wood,
        screen + Y * 2.87,
        vec3(0.507, 3.141, 1.782),
        IVORY,
    );
    for d in [-1., 1.] {
        let p = screen + X * d * 0.533;
        livery::standard(b, p + Y * 5.64, X * d, 1.65, 3.21, 1);
    }
    let lip = vec3(70.98, 29.06, 20.07);
    solid(b, Mat::Wood, lip, vec3(8.426, 0.246, 0.156), IVORY);
    solid(
        b,
        Mat::Cloth,
        lip - Y * 0.86,
        vec3(8.376, 0.89, 0.101),
        WINE,
    );
    for i in -3..=3 {
        let p = lip + X * i as f32 * 2.31;
        painted(
            b,
            Mat::Gold,
            p - Y * 1.648 - Z * 0.126,
            vec3(1.125, 0.046, 0.049),
            BRASS,
            0.012,
        );
        livery::standard(b, p - Z * 0.218 + Y * 0.049, -Z, 0.829, 2.17, 1);
    }
    let a = vec3(69., 24., 18.16);
    let c = vec3(73.74, 24., 32.68);
    b.sentry(SpawnKind::Sentinel, a, 210, Watch::Round(a, a - X * 6.02));
    b.sentry(SpawnKind::Archer, c, 210, Watch::Round(c, c + X * 5.539));
    b.trigger(
        Aabb::around(vec3(68., 26.76, 26.44), vec3(14.41, 4.07, 11.83)),
        Action::Wake(210),
    );
}

pub(super) fn build(b: &mut Builder) {
    plinth(b, vec3(68., 24., 26.15), 13.86, 12.15, Mat::PavingDeep);
    b.level.rules.plates = Some((BoarScreen, Some(BoarScreen)));
    for (i, (start, end)) in TRACKS.into_iter().enumerate() {
        if i == 2 {
            let elbow = vec3(end.x, start.y, start.z);
            rail(b, start, elbow);
            rail(b, elbow, end);
            ring(
                b.buf(Mat::Gold, elbow),
                elbow + Y * 0.083,
                Y,
                0.83,
                0.048,
                17,
            );
        } else {
            rail(b, start, end);
        }
        counterweight(b, i, start, end);
    }
    loft(b);
    stalls(b);
}

#[test]
fn every_partial_hoist_survives_both_wing_orders_and_old_gates_remain_open() {
    use crate::world::{World, physics::Physics};
    let mut ph = Physics::new();
    let mut w = World::from_level(crate::world::level::build(Chapter::Keep), &mut ph);
    ph.step(1. / 60.);
    for mask in 0..=7 {
        let mut flags = vec![GuardSeat];
        for (i, key) in PAWLS.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                flags.push(key);
            }
        }
        w.restore_deeds(7, &flags, &mut ph);
        for (i, (a, c)) in TRACKS.into_iter().enumerate() {
            let seated = mask & (1 << i) != 0;
            let b = w.blocks[i];
            assert_eq!(w.block_latched(b.id), seated);
            assert!(b.pos.distance((if seated { c } else { a }) + Y * b.half.y) < 0.001);
            if seated {
                assert_eq!(w.slide_block(b.id, -X * 0.11, &mut ph), Vec3::ZERO);
            }
        }
        // The player's weight alone never finishes the hoist.
        for (_, p) in TRACKS {
            w.update(1. / 60., &mut ph, p, 0, &mut vec![]);
            assert_eq!(w.achieved(BoarScreen), mask == 7);
        }
        let saved = w.deeds();
        w.restore_deeds(3, &saved, &mut ph);
        assert_eq!(saved, w.deeds());
    }
    w.restore_deeds(8, &[GuardSeat, BoarScreen], &mut ph);
    for i in 0..3 {
        assert!(w.block_latched(i));
    }
    let saved = w.deeds();
    w.update(1. / 60., &mut ph, M, 0, &mut vec![]);
    assert!(w.achieved(BoarScreen));
    assert_eq!(saved, w.deeds());
}
