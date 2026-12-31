//! Working quarters beyond the old skyline. Each opens onto an existing
//! landing, so a saved run can still start at any of the ten original stops.
use super::*;
use Flag::*;
use Side::*;
use bells::{TEAL, WINE, stripe};
use district::cloth_floor;

const Y: Vec3 = Vec3::Y;
pub(super) const MOORING: Vec3 = vec3(-113., 4.4, 36.5);

pub(super) fn inside(p: Vec3) -> bool {
    (-115.5..-96.5).contains(&p.x) && (31.5..52.5).contains(&p.z) && p.y < 10. || (73.5..82.5).contains(&p.x) && (97.5..106.5).contains(&p.z) && p.y < 23.4
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    ropewalk(b);
    details::ropewalk(b);
    warehouse(b);
    lock(b);
    details::sluice(b);
    belfry(b);
    b.area = Area::Yard;
    foundry(b);
    details::casting(b);
}

fn lamp(b: &mut Builder, at: Vec3, facing: Vec3) {
    wall_lamp(b, at, facing);
    b.level.lamps.push(PointLight {
        pos: at + facing * 1.65,
        color: LAMP,
        radius: 8.,
    });
}

// The original quays end at -2.7. Continue every face down to the
// swimming bed, even beneath the parts of the dock with a ladder.
fn basin(b: &mut Builder, (x0, x1): (f32, f32), (z0, z1): (f32, f32)) {
    for (l, r, a, c) in [(x0 - 0.4, x0, z0, z1), (x1, x1 + 0.4, z0, z1), (x0, x1, z0 - 0.4, z0), (x0, x1, z1, z1 + 0.4)] {
        b.solid(Mat::StoneDeep, vec3(l, -5., a), vec3(r, -2.63, c));
    }
    district::pool(b, (x0, x1), (z0, z1));
}

fn patrol(b: &mut Builder, zone: u32, a: Vec3, c: Vec3, kind: SpawnKind) {
    b.sentry(kind, a, zone, Watch::Round(a, c));
}

fn landing(b: &mut Builder, at: Vec3, yaw: f32, half: Vec3) {
    b.checkpoint_after(at, yaw, Aabb::new(at - half, at + half), None);
    b.start_route(at);
}

/// C. A dyer's block separates the old ropewalk from the short lane
/// underneath the cable. The bolt lifts the door on the way home.
fn ropewalk(b: &mut Builder) {
    house(b, (-124., -57.), (5., 14.), 13., 1, &[(N, Canal)]);
    wall(b, Mat::Plaster, PAINT[1], vec3(-57., -3., 5.), vec3(-46., 13., 14.), &[(-55., -49., 0., 6.)]);
    quay(b, vec2(-55., 5.), vec2(-49., 14.));
    house(b, (-124., -116.), (14., 53.), 15., 5, &[(E, Street)]);
    house(b, (-116., -96.), (14., 31.), 12., 6, &[(E, Street)]);
    house(b, (-96., -62.), (52., 61.), 14., 2, &[(S, Street)]);
    house(b, (-46., -44.), (14., 34.), 13., 4, &[(W, Street)]);
    house(b, (-84., -56.), (26., 39.), 11., 0, &[(S, Canal), (N, Street), (W, Street), (E, Street)]);
    quay(b, vec2(-96., 14.), vec2(-67., 26.));
    quay(b, vec2(-58., 14.), vec2(-46., 26.));
    b.floor(vec3(-96., -3., 25.97), vec3(-46., 0., 52.));
    basin(b, (-67., -58.), (14., 26.));
    bridge(b, vec3(-56., 0., 20.), vec3(-69., 0., 20.), 3.1, 1.46);
    for x in [-57., -68.] {
        for z in [16.6, 23.4] {
            lamp_post(b, vec3(x, 0., z));
        }
    }
    wall(b, Mat::Plaster, PAINT[6], vec3(-59., -0.5, 39.), vec3(-58., 11., 52.), &[(42., 48., 0., 5.)]);
    wooden_gate(b, vec3(-58.5, 0., 45.), 6.08, 5.08, true, Y * 5.3, BoatDocked);
    planks(b, vec3(-50.8, 2.33, 42.6), vec3(-46., 2.7, 47.2));
    for z in [42.9, 46.9] {
        post(b, vec3(-50.45, 0., z), 2.32);
    }
    ladder(b, vec3(-50.8, 0., 45.), W, 2.7);
    lamp(b, vec3(-46., 5.1, 47.6), W);
    // The rope overhead can be followed all the way back to the canopy.
    for x in [-89., -72., -54.] {
        post(b, vec3(x, 0., 45.45), 7.);
    }
    stripe(b, vec3(-96., 6.9, 45.45), vec3(-45.9, 6.9, 45.45), 0.065);
    for (x, z) in [(-54., 30.), (-49., 16.), (-76., 23.), (-92., 29.), (-79., 48.)] {
        goods(b, "crate", vec3(x, 0., z), 0., 1.4);
        goods(b, "barrel", vec3(x + 1.6, 0., z), 0., 0.7);
    }
    for (x, z, k) in [(-77., 16., 0), (-90., 36., 1), (-68., 41., 2)] {
        stall(b, vec3(x, 0., z), 0., k);
    }
    for x in [-82., -70., -60.] {
        b.banner(vec3(x, 4.5, 26.), S, 1.5, 3.2);
    }
    lamp(b, vec3(-56., 3.5, 34.), E);
    lamp(b, vec3(-84., 3.5, 32.), W);
    patrol(b, 6, vec3(-74., 0., 20.), vec3(-85., 0., 20.), SpawnKind::Thug);
    patrol(b, 6, vec3(-88., 0., 23.), vec3(-88., 0., 32.), SpawnKind::Hound);
    b.sentry(SpawnKind::Gunner, vec3(-93., 0., 19.), 6, Watch::Post(vec3(-70., 0., 18.), vec3(-79., 0., 22.)));
    b.trigger(Aabb::new(vec3(-96., -5., 14.), vec3(-46., 5., 34.)), Action::Wake(6));
    b.near(vec3(-48., 2.7, 45.), 4., Action::Say("say.harbour_ropewalk"));
    b.start_route(vec3(-51., 0., 42.));
    for (x, z) in [(-51., 20.), (-87., 20.), (-87., 42.), (-92., 42.)] {
        b.go(Move::Walk, vec3(x, 0., z));
    }
}

/// The original flooded store, displaced 70 m along the cable. A missed
/// bar lands in the shallow cellar. Only the near gallery has a ladder.
fn warehouse(b: &mut Builder) {
    let m = Mat::Plaster;
    let tint = PAINT[7];
    wall(
        b,
        m,
        tint,
        vec3(-97., DEEP, 31.),
        vec3(-96., 10., 53.),
        &[(40., 44., 4.2, 8.), (46., 50., 0., 3.8)],
    );
    wall(b, m, tint, vec3(-116., -3., 31.), vec3(-115., 10., 53.), &[]);
    for z in [31., 52.] {
        wall(b, m, tint, vec3(-115., -3., z), vec3(-97., 10., z + 1.), &[]);
    }
    roof(b, vec2(-116., 31.), vec2(-96., 53.), 10., 0.45, 0.4);
    b.hull(vec3(-115., 10., 32.), vec3(-97., 10.4, 52.), Surface::Wood);
    wooden_gate(b, vec3(-96.5, 0., 48.), 4.08, 3.9, true, Y * 4.1, BoatDocked);
    b.floor(vec3(-97., DEEP, 46.), vec3(-96., 0., 50.));
    for (x, y) in [(-98.2, -0.46), (-97.6, -0.23)] {
        b.solid(Mat::StoneDeep, vec3(x, -0.72, 46.), vec3(x + 0.6, y, 50.));
    }
    crate_box(b, vec3(-95.93, 0., 40.7), vec3(-94.3, 1.45, 43.3));
    crate_box(b, vec3(-94.27, 0., 40.7), vec3(-92.55, 0.62, 43.3));
    b.show_tinted(Mat::Wood, vec3(-96.2, 8.7, 41.85), vec3(-93., 9., 42.15), BRICK);
    stripe(b, vec3(-93.25, 8.7, 42.), vec3(-93.25, 6.2, 42.), 0.045);
    for z in [35., 38., 48.] {
        pane(b, vec3(-95.94, 5., z), E, 1.84, Pane::Blue);
    }
    lamp(b, vec3(-96., 4.9, 39.4), E);
    b.area = Area::Store;
    b.solid(Mat::StoneDeep, vec3(-115., DEEP, 32.), vec3(-97., -0.7, 52.));
    b.water_rect(vec2(-115., 32.), vec2(-97., 52.), -0.28, 0.42);
    planks(b, vec3(-101., 3.8, 32.), vec3(-97., 4.2, 52.));
    planks(b, vec3(-115., 4., 32.), vec3(-110.8, 4.4, 52.));
    for z in [33., 38.6, 45.6, 51.] {
        post(b, vec3(-100.7, -0.75, z), 3.78);
        post(b, vec3(-111.1, -0.75, z), 3.98);
        b.show_tinted(Mat::Wood, vec3(-115., 9.2, z - 0.16), vec3(-97., 9.55, z + 0.16), BRICK);
    }
    for (x, h) in [(-104.1, 6.8), (-107.3, 6.95)] {
        for z in [45.6, 50.4] {
            post(b, vec3(x, -0.78, z), 9.31);
        }
        b.pole(vec3(x, h, 45.8), vec3(x, h, 50.2));
    }
    ladder(b, vec3(-101., -0.7, 36.), W, 4.9);
    for (p, n) in [(vec3(-106., 5., 32.), N), (vec3(-107., 5., 52.), S), (vec3(-115., 6.6, 44.), E)] {
        lamp(b, p, n);
    }
    for (x, y, z) in [(-98., 4.2, 33.), (-98., 4.2, 50.8), (-114., 4.4, 50.6)] {
        goods(b, "barrel", vec3(x, y, z), 0., 0.7);
    }
    b.hull(vec3(-113.06, 4.4, 35.99), vec3(-112.94, 9.3, 36.11), Surface::Wood);
    stripe(b, vec3(-113., 9.3, 36.05), vec3(-97., 6.9, 45.45), 0.065);
    beacon(b, vec3(-114.4, 6., 36.), 0.3, BoatDocked);
    landing(b, vec3(-99., 4.2, 42.), 0., vec3(1.9, 0.8, 2.));
    b.go(Move::Walk, vec3(-99., 4.2, 48.));
    b.go(Move::Walk, vec3(-100.6, 4.2, 48.));
    b.go(Move::Pole, vec3(-104.1, 6.8, 48.));
    b.go(Move::Pole, vec3(-107.3, 6.95, 48.));
    b.go(Move::Pole, vec3(-111.6, 4.4, 48.));
    b.go(Move::Walk, vec3(-113., 4.4, 37.3));
    b.area = Area::Town;
}

/// F. The low bell's grille and the short return through the arcade share
/// the bell tower's drum. Two flooded vaults break up the long canal.
fn lock(b: &mut Builder) {
    house(b, (64., 108.), (74., 82.), 15., 5, &[(N, Canal)]);
    house(b, (98., 108.), (82., 122.), 16., 3, &[(W, Street)]);
    house(b, (64., 108.), (122., 130.), 12., 1, &[(S, Street)]);
    house(b, (13., 21.), (90., 116.), 13., 2, &[(E, Canal), (S, Canal)]);
    house(b, (13., 30.), (116., 122.), 15., 4, &[(W, Street), (S, Canal)]);
    house(b, (31., 63.), (90., 110.), 12., 7, &[(W, Canal), (N, Street), (S, Canal), (E, Street)]);
    house(b, (85., 98.), (82., 100.), 11., 6, &[(W, Street), (N, Street)]);
    // Retain the original north bank of the Grand Canal. There is no
    // way in from the garden or out to the arsenal behind the tower.
    wall(b, Mat::Plaster, PAINT[5], vec3(13., -5., 82.), vec3(46., 14., 83.), &[]);
    for x in [16., 20., 24., 28., 32., 36., 40., 44.] {
        pane(b, vec3(x, 3.4, 81.94), S, 2.15, Pane::GothicLit);
    }
    quay(b, vec2(12.09, 83.), vec2(46., 90.));
    quay(b, vec2(46., 82.), vec2(85., 90.));
    quay(b, vec2(31., 90.), vec2(98., 116.));
    quay(b, vec2(21., 110.), vec2(31., 116.));
    let pier = vec3(31., -0.47, 110.);
    let half = vec3(0.38, 0.53, 0.38);
    b.buf(Mat::Trim, pier).bevel_box(Frame3::at(pier), half, 0.);
    b.hull(pier - half, pier + half, Surface::Stone);
    quay(b, vec2(30., 116.), vec2(98., 122.));
    wall(b, Mat::Plaster, PAINT[6], vec3(34., -1., 83.), vec3(35., 12., 90.), &[(84., 89., 0., 5.)]);
    wooden_gate(b, vec3(34.5, 0., 86.5), 5.1, 5.1, true, Y * 5.3, SluiceOpen);
    basin(b, (21., 31.), (90., 110.));
    for z in [94., 104.] {
        wall(b, Mat::Marble, PAINT[3], vec3(21., -5., z), vec3(31., 7.23, z + 2.), &[(23., 29., 0., -1.65)]);
        for (n, d) in [(S, -0.06), (N, 2.06)] {
            pane(b, vec3(26., 1., z + d), n, 2.7, Pane::GothicLit);
        }
        roof(b, vec2(21., z), vec2(31., z + 2.), 7.23, 0.2, 0.62);
        b.level.lamps.push(PointLight {
            pos: vec3(26., -3., z + 1.),
            color: vec3(0.4, 1., 1.6),
            radius: 7.,
        });
    }
    ladder(b, vec3(23., -4.8, 110.), S, 4.8);
    ladder(b, vec3(29., -4.8, 90.), N, 4.8);
    stripe(b, vec3(27.7, -2.9, 90.), vec3(27.7, -2.9, 110.), 0.068);
    stripe(b, vec3(27.7, -2.9, 90.), vec3(27.7, 1.6, 90.), 0.068);
    post(b, vec3(27.7, 0., 89.8), 1.7);
    for x in [38., 49., 60.] {
        b.column(vec3(x, 0., 83.8), 6., 0.4);
        b.banner(vec3(x, 5.4, 84.25), N, 1.42, 3.2);
        lamp(b, vec3(x, 3., 90.), S);
    }
    planks(b, vec3(35., 6., 83.), vec3(63., 6.4, 90.));
    for (x, z) in [(30., 113.), (47., 111.), (65., 118.), (71., 91.), (95., 112.)] {
        lamp_post(b, vec3(x, 0., z));
    }
    for (x, z) in [(38., 118.), (54., 112.7), (69., 106.), (89., 106.)] {
        goods(b, "crate", vec3(x, 0., z), 0., 1.45);
        goods(b, "barrel", vec3(x + 1.5, 0., z), 0., 0.68);
    }
    for x in [44., 52., 60.] {
        stall(b, vec3(x, 0., 119.), PI, 2);
    }
    patrol(b, 7, vec3(46., 0., 114.), vec3(56., 0., 114.), SpawnKind::Thug);
    patrol(b, 7, vec3(63., 0., 116.), vec3(54., 0., 116.), SpawnKind::Hound);
    b.sentry(SpawnKind::Gunner, vec3(66., 0., 112.), 7, Watch::Post(vec3(44., 0., 113.), vec3(59., 0., 117.)));
    b.trigger(Aabb::new(vec3(20., -1., 110.3), vec3(76., 4., 122.)), Action::Wake(7));
    b.near(vec3(4., 0., 86.), 4.5, Action::Say("say.harbour_lock"));
    b.start_route(vec3(0., 0., 86.));
    b.go(Move::Walk, vec3(26., 0., 86.));
    b.start_route(vec3(26., 0., 114.));
    for (x, z) in [(66., 114.), (66., 94.), (78., 94.)] {
        b.go(Move::Walk, vec3(x, 0., z));
    }
}

/// Marenza's old four alternating floors. The outer slats keep a missed
/// jump inside the shaft. The same two ladders lead back to the arcade.
fn belfry(b: &mut Builder) {
    let c = vec3(78., 0., 102.);
    let top = 17.6;
    for n in [N, S, E, W] {
        let along = Y.cross(n);
        let foot = c + n * 4.5;
        let e = along.abs() * (4. + n.z.abs()) + n.abs() * 0.5;
        let a = if n.x == 0. { c.x } else { c.z };
        let door = [(a - 1.65, a + 1.65, 0., 4.)];
        wall(b, Mat::Plaster, BRICK, foot - e - Y * 0.5, foot + e + Y * top, if n == S { &door } else { &[] });
        let windows = [(a - 2.95, a - 0.4, 18.9, 22.2), (a + 0.4, a + 2.95, 18.9, 22.2)];
        wall(b, Mat::Plaster, PAINT[3], foot - e + Y * top, foot + e + Y * 23.4, &windows);
        for i in -6..=6 {
            let p = foot + along * (i as f32 * 0.47);
            if i != 0 {
                b.solid(Mat::Wood, p + vec3(-0.054, 18.9, -0.054), p + vec3(0.054, 22.2, 0.054));
            }
        }
        for y in [6., 12.4] {
            pane(b, foot + n * 0.56 + Y * y, n, 1.64, Pane::GothicLit);
        }
        for y in [9., 17.4, 23.] {
            let p = foot + n * 0.5 + Y * y;
            let half = along.abs() * 4.98 + n.abs() * 0.24;
            b.show(Mat::Stone, p - half, p + half + Y * 0.35);
        }
    }
    roof(b, vec2(73., 97.), vec2(83., 107.), 23.4, 0.35, 1.75);
    let tip = c + Y * 32.6;
    b.buf(Mat::Gold, tip)
        .lathe(Frame3::at(tip), &[(0.24, -0.4), (0.22, 0.6), (0.48, 1.), (0.1, 1.4), (0., 3.)], 12, true);
    for x in [75., 81.] {
        lamp(b, vec3(x, 2.9, 97.), S);
    }
    b.area = Area::Tower;
    for (y, z) in [(4.4, 101.5), (13.2, 101.5)] {
        planks(b, vec3(74., y - 0.4, z), vec3(82., y, 106.));
        let a = vec3(74., y - 1.85, z);
        b.show_tinted(Mat::Wood, a - Y * 0.4, a + vec3(8., 0., 0.4), BRICK);
        b.hull(a - Y * 0.4, a + vec3(8., 0., 0.4), Surface::Wood);
        for x in [74.3, 81.7] {
            post(b, vec3(x, y - 1.84, z + 0.21), y - 0.4);
        }
        for (h, top) in [(y - 1.85, false), (y, true)] {
            b.level.ledges.push(crate::world::Ledge {
                a: vec3(74., h, z),
                b: vec3(82., h, z),
                normal: S,
                top,
                slippery: false,
                col: None,
            });
        }
    }
    for (y, z) in [(8.8, 102.5), (top, 104.)] {
        planks(b, vec3(74., y - 0.4, 98.), vec3(82., y, z));
        ladder(b, vec3(76., y - 4.4, z), N, 4.4);
    }
    for (p, n) in [
        (vec3(82., 2.4, 100.), W),
        (vec3(74., 6.6, 104.4), E),
        (vec3(82., 11., 100.), W),
        (vec3(74., 15.4, 102.8), E),
    ] {
        lamp(b, p, n);
    }
    b.solid(Mat::Wood, vec3(74., 21.6, 101.), vec3(82., 21.88, 101.4));
    bells::bell(b, vec3(78., 21.6, 101.2), 2, 1.78);
    winch(b, vec3(79.5, top, 100.), W, SluiceOpen, Some(ChoirOpen));
    landing(b, vec3(78., 0., 95.), 0., vec3(3.5, 1., 1.7));
    b.go(Move::Walk, vec3(78., 0., 100.2));
    for (y, z) in [(4.4, 102.5), (13.2, 104.)] {
        b.go(Move::Grab, vec3(78., y - 1.85, 101.5));
        b.go(Move::Hop, vec3(78., y, 101.5));
        b.go(Move::Mantle, vec3(78., y, 102.));
        b.go(Move::Walk, vec3(78., y, z + 0.9));
        b.go(Move::Walk, vec3(76., y, z + 0.9));
        b.go(Move::Vines, vec3(76., y + 4.4, z));
        b.go(Move::Mantle, vec3(76., y + 4.4, z - 0.48));
        b.go(Move::Walk, vec3(78., y + 4.4, 100.2));
    }
    b.area = Area::Town;
}

/// G. Two independently counterweighted slipways flank the casting shed.
/// The two striped lines start above the locked door and end at the drums.
fn foundry(b: &mut Builder) {
    b.floor(vec3(-116., -5., 82.), vec3(-46., 4.7, 116.));
    house(b, (-124., -116.), (82., 116.), 18., 7, &[]);
    house(b, (-124., -62.), (74., 82.), 17., 6, &[(N, Canal)]);
    house(b, (-124., -62.), (116., 124.), 18., 2, &[(S, Canal)]);
    wall(
        b,
        Mat::Plaster,
        PAINT[5],
        vec3(-47., -5., 82.),
        vec3(-46., 17., 116.),
        &[(111.8, 115.7, 4.62, 10.)],
    );
    // The foundry vault is a cul-de-sac. A single winch never suffices.
    wall(b, Mat::Plaster, BRICK, vec3(-101., 4.7, 82.), vec3(-100., 17., 116.), &[(96., 103., 4.7, 10.)]);
    wooden_gate(b, vec3(-100.5, 4.7, 99.5), 7.12, 5.4, true, Y * 5.55, FoundryOpen);
    roof(b, vec2(-116., 82.), vec2(-100., 116.), 17., 0.35, 0.55);
    for z in [88., 94., 105., 111.] {
        pane(b, vec3(-99.94, 11., z), E, 2.47, Pane::GothicLit);
        lamp(b, vec3(-116., 8., z), E);
        b.column(vec3(-114.8, 4.7, z), 12.3, 0.48);
        b.solid(Mat::Wood, vec3(-116., 16.73, z - 0.22), vec3(-101., 17., z + 0.22));
        bells::bell(b, vec3(-112., 16.9, z), 1, 2.6);
    }
    lamp(b, vec3(-116., 8., 100.), E);
    for (z, flag) in [(96., CraneEast), (103., CraneWest)] {
        beacon(b, vec3(-99.35, 10.8, z), 0.49, flag);
        post(b, vec3(-99.35, 4.7, z), 10.37);
    }
    // Brass-shod frames carry the upper galleries. Falls cost at most
    // 4.5 m. The two lower loading platforms face different ends.
    for (z, start, dir, flag, cloth) in [(87., -57., -1., CraneEast, TEAL), (110., -92., 1., CraneWest, WINE)] {
        for (d, length, y) in [(0., 6., 6.9), (6., 7., 9.2), (16., 6., 9.2), (25., 10., 9.2)] {
            let x = start + dir * (d + length * 0.5);
            let half = length * 0.5;
            let lo = vec3(x - half, y - 0.44, z - 2.3);
            let hi = vec3(x + half, y, z + 2.3);
            if d == 16. {
                cloth_floor(b, lo, hi, cloth);
            } else {
                planks(b, lo, hi);
                // Square timber sill under the chamfered plank corners.
                let at = (lo + hi) * 0.5 - Y * 0.1;
                b.buf(Mat::Wood, at).bevel_box(Frame3::at(at), (hi - lo) * 0.5 + vec3(0.028, -0.15, 0.028), 0.);
            }
            for dx in [-half + 0.4, half - 0.4] {
                for dz in [-1.95, 1.95] {
                    post(b, vec3(x + dx, 4.7, z + dz), y - 0.43);
                }
            }
        }
        let end = start + dir * 32.;
        winch(b, vec3(end, 9.2, z), -E * dir, flag, Some(StoreChain));
        let guide = vec3(end + dir * 1.25, 13.6, z);
        post(b, vec3(guide.x, 9.2, z - 1.9), 13.78);
        post(b, vec3(guide.x, 9.2, z + 1.9), 13.78);
        b.solid(Mat::Wood, guide - vec3(0.13, 0.12, 1.8), guide + vec3(0.13, 0.12, 1.8));
        stripe(b, guide, guide.with_y(10.1), 0.062);
        b.hull(guide.with_y(10.44) - vec3(0.07, 0., 0.07), guide + vec3(0.07, 0., 0.07), Surface::Wood);
        let pulley = vec3(-99.35, 13.6, if z < 99. { 96. } else { 103. });
        stripe(b, guide, pulley, 0.071);
        stripe(b, pulley, pulley.with_y(11.2), 0.071);
        for (d, y) in [(2., 6.9), (8., 9.2), (18., 9.2), (28., 9.2)] {
            b.start_route(vec3(start + dir * d, y, z));
            b.go(Move::Walk, vec3(start + dir * (d + 2.), y, z));
        }
    }
    for (x, z) in [(-63., 96.), (-72., 103.), (-82., 96.), (-94., 104.)] {
        goods(b, "crate", vec3(x, 4.7, z), 0., 1.6);
        goods(b, "barrel", vec3(x + 1.7, 4.7, z), 0.3, 0.72);
    }
    for x in [-96., -74., -52.] {
        lamp(b, vec3(x, 9., 116.), S);
        lamp(b, vec3(x, 9., 82.), N);
    }
    for z in [90., 99., 108.] {
        pane(b, vec3(-47.06, 9., z), W, 2.8, Pane::GothicLit);
    }
    b.sentry(
        SpawnKind::Gunner,
        vec3(-86., 4.7, 101.),
        8,
        Watch::Post(vec3(-66., 4.7, 97.), vec3(-70., 4.7, 102.)),
    );
    patrol(b, 8, vec3(-68., 4.7, 99.), vec3(-78., 4.7, 99.), SpawnKind::Thug);
    patrol(b, 8, vec3(-65., 4.7, 103.), vec3(-55., 4.7, 103.), SpawnKind::Hound);
    b.trigger(Aabb::new(vec3(-100., 4., 82.), vec3(-45., 10., 116.)), Action::Wake(8));
    b.near(vec3(-43., 4.7, 113.7), 3., Action::Say("say.harbour_cast"));
    landing(b, vec3(-41., 4.7, 113.7), -PI * 0.5, vec3(2., 1., 2.));
    for (x, z) in [(-52., 113.7), (-52., 99.), (-108., 99.)] {
        b.go(Move::Walk, vec3(x, 4.7, z));
    }
}
