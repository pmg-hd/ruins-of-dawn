//! Bells Below the Quay. Keep the merchant square, garden, arsenal and the
//! original captain's cover layout. North is +Z, screen right is -X.
mod bells;
mod district;
mod dyeworks;
mod quarters;
mod marsh;
mod convoy;
mod fairway;
mod signal;
mod swift;
mod astrolabe;
mod casting;
mod departure;
mod exchange;
mod reef;
mod carver;
mod organ;
mod windchest;
mod cradle;
mod courier;
mod details;
mod shoals;
mod stair;
mod festival;
mod life;
#[cfg(test)]
mod water_tests;
pub use bells::{Bells, Control, Rigging, objective};
use super::{
    build::{Aabb, Action, Area, BlockDef, Builder, Encounter, Flag, Gate, Mat, Model, Move, PROUD, PlateDef, Rules, buf},
    shapes::Frame3,
    sky,
    temple::BLOCK_HALF,
    town::{
        self, BED, House, IRON, LAMP, PAINT, Pane, Side, WATER, awning, beacon, bridge, crate_box, culvert, gondola, ladder, lamp_post, mooring,
        pane, planks, post, roof, round_hull, wall, wall_lamp, water, winch,
    },
};
use crate::{
    render::light::Room,
    types::*,
    world::{SpawnKind, UseKind, Watch, physics::Surface, terrain, terrain::Island},
};
use std::f32::consts::PI;

// The top rung covers the full lip, including both corners of the
// climbing volume. A swimmer can put either foot there from the quay.
fn capped_ladder(b: &mut Builder, foot: Vec3, normal: Vec3, h: f32) {
    town::ladder(b, foot, normal, h);
    let lip = foot + normal * 0.086 + Vec3::Y * (h - 0.063);
    let half = Vec3::Y.cross(normal).abs() * 0.412 + normal.abs() * 0.068 + Vec3::Y * 0.057;
    b.show_at(Mat::Wood, Frame3::at(lip), half, vec3(1.05, 0.84, 0.68));
}

/// Bottom of everything that stands in the water.
const DEEP: f32 = BED - 0.5;
/// Deck of the ship.
const DECK: f32 = 1.8;
pub(super) const SHIP: Vec3 = vec3(3.0, 0.0, 166.6);
/// Height of the wall around the garden.
const HEDGE: f32 = 4.6;
const BRICK: Vec3 = vec3(0.9, 0.56, 0.46);

// ---------- What depends on the place ----------
/// Late in the afternoon by the sea.
fn evening() -> Environment {
    Environment {
        sun_dir: vec3(0.62, -0.56, 0.36),
        sun_color: vec3(1.0, 0.82, 0.6),
        ambient: vec3(0.66, 0.62, 0.78),
        sky_top: vec3(0.26, 0.42, 0.76),
        sky_horizon: vec3(1.0, 0.8, 0.66),
        fog_color: vec3(0.96, 0.78, 0.7),
        fog_density: 0.0028,
        chapter: crate::chapter::Chapter::Harbour,
        ..sky::outdoors()
    }
}
fn indoors() -> Environment {
    let Environment { sky_top, sky_horizon, .. } = evening();
    Environment { sky_top, sky_horizon, sun_dir: vec3(0.4, -0.86, 0.2), sun_color: vec3(1.0, 0.84, 0.64), fog_color: vec3(0.34, 0.27, 0.3), chapter: crate::chapter::Chapter::Harbour, ..sky::temple() }
}
fn in_store(p: Vec3) -> bool {
    (-45.5..-26.5).contains(&p.x) && (42.5..63.5).contains(&p.z) && p.y < 11.5
}
fn in_nave(p: Vec3) -> bool {
    p.x.abs() < 12.6 && (82.0..115.5).contains(&p.z) && p.y < 14.
}
pub fn inside(p: Vec3) -> bool {
    in_store(p) || in_nave(p) || quarters::inside(p)
}
pub fn environment(p: Vec3) -> Environment {
    let k = if quarters::inside(p) {
        1.
    } else if in_store(p) {
        ((-26.5 - p.x) / 3.0).min((p.x + 45.5) / 2.)
    } else if in_nave(p) {
        ((p.z - 82.) / 4.).min((12.6 - p.x.abs()) / 3.)
    } else {
        0.0
    }
    .clamp(0., 1.);
    sky::blend(&evening(), &indoors(), k * k * (3.0 - 2.0 * k) * 0.74)
}
pub fn sees(area: Area, eye: Vec3) -> bool {
    let high = eye.y > 4.0 && !inside(eye);
    match area {
        Area::Garden => high || eye.x > -28.0 && (34.0..80.0).contains(&eye.z),
        Area::Canvas => false,
        // There is no line of sight through the two walls of the transept.
        Area::Wharf | Area::Aurora => !inside(eye) && (eye.y > 13.0 || eye.z > 113.0),
        Area::Store => eye.x < -13.0 && (12.0..96.0).contains(&eye.z),
        Area::Tower => (54.0..119.0).contains(&eye.z) && (eye.x > -12.9 || eye.z > 92.0),
        Area::Yard => eye.y > 8.0 || eye.z > 113.0 || eye.x < -9.0 && eye.z > 54.0 || in_nave(eye) && eye.z > 101.0,
        _ => true,
    }
}
/// Rooms for the light, the closed ones before the squares around them.
pub fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let (dim, dark, warm) = (vec3(0.8, 0.74, 0.86), vec3(0.2, 0.16, 0.2), vec3(1.4, 1.1, 0.84));
    let hall = |lo: Vec3, hi: Vec3, ends: [Vec3; 2]| Room { sky: dark, ends, air: [dim, dark], ..room(true, lo, hi) };
    vec![
        hall(vec3(31., 0., 90.), vec3(63., 13.583, 110.), [warm, dim]),
        hall(vec3(-84., 0., 26.), vec3(-56., 12.68, 39.), [dim, warm]),
        hall(vec3(-116., -1., 31.), vec3(-96., 10., 53.), [dim, warm]),
        hall(vec3(73., 0., 97.), vec3(83., 23.4, 107.), [warm, dim]),
        hall(vec3(-46.0, -5.0, 42.0), vec3(-26.0, 12., 64.0), [dim, dim]),
        hall(vec3(-13., -5., 82.), vec3(13., 14., 116.), [warm, dim]),
        room(false, vec3(-120., -5.1, -62.), vec3(-42., 21., 5.)),
        room(false, vec3(-97., -5., 13.), vec3(-46., 13., 53.)),
        room(false, vec3(13., -5., 82.), vec3(99., 17., 122.)),
        room(false, vec3(-117., 4., 81.), vec3(-46., 18., 117.)),
        room(false, vec3(-6.0, -3.0, -15.0), vec3(15.0, 13.0, 34.0)),
        room(false, vec3(26.5, -1.0, 39.5), vec3(48.5, 13.0, 66.5)),
        room(false, vec3(-31.0, -3.0, 34.0), vec3(31.0, 26.0, 90.0)),
        room(false, vec3(-48., -3., 64.), vec3(-13., 20., 126.)),
        room(false, vec3(-25.0, -3.0, 130.0), vec3(25.0, 20.0, 181.0)),
    ]
}

// ---------- The level ----------
pub fn build(b: &mut Builder) {
    b.level.rules = Rules {
        joins: vec![
            (vec![Flag::StoreChain, Flag::TowerChain, Flag::ClockStopped], Flag::ArsenalOpen),
            (vec![Flag::CraneWest, Flag::CraneEast], Flag::FoundryOpen),
            // Earlier expeditions may already be on the far side of these gates.
            (vec![Flag::BoatDocked], Flag::TowEye),
            (vec![Flag::TowEye], Flag::QuayBird),
            (vec![Flag::TowerChain], Flag::SailRaised),
            (vec![Flag::TowerChain], Flag::VaneFree),
            (vec![Flag::SluiceOpen], Flag::ChoirOpen),
            (vec![Flag::ChoirOpen], Flag::LungOne),
            (vec![Flag::WharfWon], Flag::ChainLowered),
            (vec![Flag::StoreChain], Flag::SluiceOpen),
            (vec![Flag::PinTaken], Flag::FoundryOpen),
        ],
        plates: Some((Flag::GardenOpen, Some(Flag::GardenOpen))),
        relic: Some(Flag::ShipReady),
        seed: None,
        objective: "",
    };
    b.area = Area::Town;
    ground(b);
    houses(b);
    street(b);
    bells::board(b);
    signal::build(b);
    square(b);
    district::shed(b);
    district::roofs(b);
    district::loft(b);
    district::nave(b);
    details::customs(b);
    b.area = Area::Tower;
    details::nave(b);
    b.area = Area::Store;
    details::shed(b);
    b.area = Area::Garden;
    garden(b);
    b.area = Area::Yard;
    district::yard(b);
    details::clock(b);
    b.area = Area::Town;
    arsenal(b);
    b.area = Area::Wharf;
    wharf(b);
    // Append dry restarts and sentries after the original save manifest.
    quarters::build(b);
    marsh::build(b);
    shoals::build(b);
    festival::build(b);
    life::build(b);
    surroundings(b);
}

const N: Vec3 = Vec3::Z;
const S: Vec3 = Vec3::NEG_Z;
const E: Vec3 = Vec3::X;
const W: Vec3 = Vec3::NEG_X;

/// Quay down to the bed of the canals, with iron rings for the boats.
fn quay(b: &mut Builder, lo: Vec2, hi: Vec2) {
    b.floor(vec3(lo.x, DEEP, lo.y), vec3(hi.x, 0.0, hi.y));
}
fn ground(b: &mut Builder) {
    b.hull(vec3(-130.0, -6.0, -60.0), vec3(110.0, -5., 420.0), Surface::Water);
    // The gardens and the grass lie on the quays, not on this.
    b.footprints.pop();
    for (lo, hi) in [
        (vec2(-5.0, -14.0), vec2(2.0, 14.0)),
        (vec2(8.0, -14.0), vec2(14.0, 20.0)),
        (vec2(7.98, 22.8), vec2(14.0, 34.0)),
        (vec2(-26., 34.), vec2(-19., 50.)),
        (vec2(-26., 56.), vec2(-19., 74.)),
        (vec2(-19., 34.), vec2(26., 74.)),
        (vec2(-30., 122.), vec2(30., 130.)),
        (vec2(-24., 130.), vec2(24., 148.)),
        (vec2(26.0, 40.0), vec2(48.0, 66.0)),
    ] {
        quay(b, lo, hi);
        if lo.x == 26.0 {
            b.footprints.pop();
        }
    }
    b.show(Mat::Trim, vec3(-19.38, -0.05, 73.64), vec3(-18.62, 0.027, 74.36));
    for (lo, hi) in [
        (vec2(2.0, -14.0), vec2(8.0, 34.0)),
        (vec2(8.0, 20.0), vec2(14.0, 22.8)),
        (vec2(8., 74.), vec2(46., 82.)),
        (vec2(-24.1, 148.), vec2(24.1, 178.)),
        (vec2(6., 178.), vec2(20., 181.)),
    ] {
        b.show_tinted(Mat::Rock, vec3(lo.x, DEEP, lo.y), vec3(hi.x, BED, hi.y), vec3(0.62, 0.72, 0.6));
        b.hull(vec3(lo.x, -5.1, lo.y), vec3(hi.x, BED, hi.y), Surface::Water);
        water(b, lo, hi, 1.5);
    }
}

fn house(b: &mut Builder, x: (f32, f32), z: (f32, f32), h: f32, paint: usize, faces: &[(Vec3, Side)]) {
    House { lo: vec2(x.0, z.0), hi: vec2(x.1, z.1), base: DEEP, h, paint }.build(b, faces);
}
/// Everything that keeps her in the city. No wall is lower than twice what she reaches, and behind the first row stands a higher one.
fn houses(b: &mut Builder) {
    use Side::*;
    // Along the first canal.
    house(b, (-9.0, 18.0), (-24.0, -14.0), 10.4, 3, &[(N, Canal)]);
    house(b, (-16.0, -5.0), (-14.0, 0.0), 9.0, 0, &[(E, Street)]);
    house(b, (-16.0, -5.0), (0.0, 14.0), 10.6, 1, &[(E, Street)]);
    house(b, (-12.0, 2.0), (14.0, 34.0), 11.2, 2, &[(E, Canal), (S, Street), (N, Street)]);
    house(b, (-26.0, -12.0), (14.0, 34.0), 9.2, 4, &[(N, Street)]);
    house(b, (14.0, 26.0), (-14.0, 4.0), 9.4, 6, &[(W, Street)]);
    house(b, (14.0, 26.0), (4.0, 18.0), 11.6, 5, &[(W, Street)]);
    house(b, (14.0, 26.0), (18.0, 34.0), 10.3, 0, &[(W, Canal), (N, Street)]);
    // Around the square and the garden.
    house(b, (-46.0, -26.0), (34.0, 42.0), 9.2, 7, &[(E, Street)]);
    house(b, (26.0, 48.0), (34.0, 40.0), 9.0, 3, &[(W, Street), (N, Canal)]);
    house(b, (26.0, 48.0), (66.0, 74.0), 10.4, 2, &[(W, Street), (S, Canal), (N, Canal)]);
    // Beyond the Grand Canal.
    house(b, (-48., -30.), (122., 130.), 14., 6, &[(E, Street), (S, Canal)]);
    house(b, (30., 64.), (122., 130.), 15., 1, &[(W, Canal), (S, Canal)]);
    // Higher ones behind them, whose windows start above the roofs.
    for (x, z, paint, faces) in [
        ((-30.2, -9.0), (-40.0, -24.0), 1, vec![N]),
        ((-9.0, 12.0), (-40.0, -24.0), 7, vec![N]),
        ((12.0, 40.0), (-40.0, -24.0), 4, vec![N]),
        ((-30.0, -16.0), (-24.0, 14.0), 5, vec![E]),
        ((-44.0, -26.0), (14.0, 34.0), 3, vec![E, N]),
        ((26.0, 42.0), (-24.0, 34.0), 1, vec![W]),
        ((42.0, 62.0), (14.0, 33.8), 2, vec![W, N]),
        ((-62.0, -46.0), (52.0, 82.0), 5, vec![E, S]),
        ((-62.0, -46.0), (116.0, 122.0), 7, vec![]),
        ((48.0, 64.0), (34.0, 54.0), 6, vec![W]),
        ((48.0, 64.0), (54.0, 74.0), 0, vec![W]),
        ((46.0, 64.0), (74.0, 82.0), 3, vec![W]),
    ] {
        let h = 16.5 + terrain::hash(paint, x.0 as i32, 8) * 2.0;
        let faces: Vec<_> = faces.into_iter().map(|n| (n, Canal)).collect();
        house(b, x, z, h, paint as usize, &faces);
    }
    for (x, z, n, w) in [(5.0, -14.0, N, 5.0), (5.0, 34.0, S, 5.0), (46.0, 78.0, W, 6.0)] {
        culvert(b, vec3(x, BED, z), n, w);
    }
}

/// Where she arrives: two quays along a canal, one of them washed away in the middle.
fn street(b: &mut Builder) {
    b.checkpoint(vec3(-1.5, 0.0, -10.0), 0.0);
    b.start_route(vec3(-1.5, 0.0, -10.0));
    b.near(vec3(-1.5, 0.0, -10.0), 2.4, Action::Say("say.harbour_1"));
    bridge(b, vec3(0.0, 0.0, 7.5), vec3(10.0, 0.0, 7.5), 3.2, 1.15);
    for (x, z) in [(-4.0, -6.0), (-4.0, 12.6), (13.0, 2.0), (13.0, 9.0), (13.0, 30.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (x, z, c) in [(2.6, -3.4, 0), (2.6, 2.6, 0), (7.4, 12.4, 1), (7.4, 17.4, 1), (2.6, 21.0, 2), (2.6, 30.12, 2)] {
        mooring(b, x, z, c);
    }
    gondola(b, 3.7, -0.6, 0.06, 0);
    gondola(b, 6.6, 14.8, PI - 0.05, 1);
    gondola(b, 3.6, 24.6, 0.04, 2);
    for (z, n) in [(20.0, N), (22.8, S)] {
        b.level.ledges.push(crate::world::Ledge { a: vec3(8.4, 0.0, z), b: vec3(13.6, 0.0, z), normal: n, top: true, slippery: false, col: None });
    }
    // Close the mitred corner where the canal meets the landing.
    b.show(Mat::Trim, vec3(7.955, -0.23, 22.779), vec3(8.437, 0.028, 23.419));
    // What the canal has taken.
    for (x, y, z, r, seed) in [(8.9, BED, 21.0, 0.5, 701), (12.9, BED, 21.8, 0.6, 702)] {
        terrain::rock(b, vec3(x, y + 0.1, z), vec3(r * 1.2, r * 0.8, r), seed);
    }
    for (name, x, z, yaw, s) in [("barrel", -4.2, -12.8, 0.0, 0.6), ("crate", -4.0, -11.2, 0.2, 0.9), ("box", 13.1, -11.4, 0.1, 0.8), ("barrel", 13.2, 26.0, 0.0, 0.62), ("crate", 9.0, -12.8, 0.4, 1.0)] {
        life::goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    b.item(Pickup::Medkit, vec3(11.4, 0.6, -12.6));
    b.gems(vec3(11.0, 0.0, -9.0), vec3(11.0, 0.0, -2.0), 4, 0.0);
    b.gems(vec3(11.0, 0.0, 19.8), vec3(11.0, 0.0, 23.0), 3, 0.25);
    let zone = Aabb::new(vec3(8.6, -1.0, 9.6), vec3(14.0, 3.0, 14.0));
    b.checkpoint_after(vec3(11.0, 0.0, 11.6), 0.0, zone, None);
    b.near(vec3(11.0, 0.0, 13.0), 2.0, Action::Say("say.harbour_2"));
    b.sentry(SpawnKind::Thug, vec3(10.4, 0.0, 26.0), 1, Watch::Round(vec3(10.4, 0.0, 24.6), vec3(10.4, 0.0, 33.0)));
    b.trigger(Aabb::new(vec3(-5.0, -3.0, 2.0), vec3(14.0, 5.0, 34.0)), Action::Wake(1));
    for p in [vec3(-1.5, 0.0, 0.0), vec3(-1.5, 0.0, 7.5), vec3(0.0, 0.0, 7.5), vec3(10.4, 0.0, 7.5), vec3(11.0, 0.0, 11.6), vec3(11.0, 0.0, 19.65)] {
        b.go(Move::Walk, p);
    }
    b.go(Move::Jump, vec3(11.0, 0.0, 23.1));
    b.go(Move::Walk, vec3(11.0, 0.0, 36.0));
}

fn square(b: &mut Builder) {
    let zone = Aabb::new(vec3(-4.0, -1.0, 35.0), vec3(25.0, 3.0, 40.0));
    b.checkpoint_after(vec3(9.0, 0.0, 38.0), 0.0, zone, None);
    b.near(vec3(8.0, 0.0, 42.0), 5.0, Action::Say("say.harbour_square"));
    // Pale bands in the paving that meet at the well.
    let band = |b: &mut Builder, lo: Vec2, hi: Vec2| b.show(Mat::Trim, vec3(lo.x, -0.05, lo.y), vec3(hi.x, PROUD, hi.y));
    for x in [-20.0, 8.0] {
        band(b, vec2(x - 0.3, 35.0), vec2(x + 0.3, if x < 0. { 49.9 } else { 73. }));
        if x < 0. {
            band(b, vec2(x - 0.3, 56.1), vec2(x + 0.3, 73.));
        }
    }
    for z in [40.0, 68.0] {
        for (from, to) in [(-25.0, -20.3), (-19.7, 7.7), (8.3, 25.0)] {
            band(b, vec2(from, z - 0.3), vec2(to, z + 0.3));
        }
    }
    let well = vec3(-6.0, 0.0, 54.0);
    let f = Frame3::at(well);
    b.buf(Mat::Stone, well).lathe(f, &[(2.1, 0.0), (2.1, 0.18), (1.6, 0.18), (1.6, 0.36), (0.95, 0.36), (0.85, 0.6), (1.05, 1.2), (1.05, 1.3), (0.8, 1.3), (0.8, 0.9)], 8, false);
    b.buf(Mat::Rune, well).lathe(f, &[(0.8, 0.95), (0.0, 0.95)], 8, false);
    b.hull(well - vec3(1.9, 0.2, 1.9), well + vec3(1.9, 0.18, 1.9), Surface::Stone);
    b.hull(well - vec3(1.4, 0.2, 1.4), well + vec3(1.4, 0.36, 1.4), Surface::Stone);
    b.hull(well - vec3(0.95, 0.2, 0.95), well + vec3(0.95, 1.3, 0.95), Surface::Stone);
    // The crank and its upright cheeks are fitted by festival::square.
    // Stalls of the market: cover for whoever needs it.
    for (k, (x, z)) in [(-15.0, 45.0), (-15.0, 61.6), (12.6, 62.0), (-2.0, 43.4)].into_iter().enumerate() {
        stall(b, vec3(x, 0.0, z), if k < 2 { PI * 0.5 } else { 0.0 }, k);
    }
    for (x, z) in [(-18.0, 38.0), (-18.0, 70.4), (22.6, 47.0), (22.6, 70.6), (-10.0, 41.7), (5.0, 48.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (name, x, z, yaw, s) in [
        ("barrel", -24.8, 36.0, 0.0, 0.62),
        ("barrel", -23.4, 35.6, 0.6, 0.62),
        ("crate", -20.3, 37.3, 0.2, 1.0),
        ("box", 24.6, 44.6, 0.1, 0.9),
        ("crate", 24.4, 60.0, 0.5, 1.0),
        ("barrel", 23.2, 60.6, 0.0, 0.6),
        ("crate", 16.6, 71.8, 0.3, 1.0),
        ("box", 21.0, 36.0, 0.3, 0.8),
    ] {
        life::goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    for (x, z, c) in [(12.0, 74.6, 0), (21.0, 74.6, 0), (24.0, 81.4, 1)] {
        mooring(b, x, z, c);
    }
    gondola(b, 16.6, 75.7, -PI * 0.5 + 0.04, 0);
    gondola(b, 32.0, 80.6, PI * 0.5, 1);
    // Original Grand Canal pickup, now behind the blue attic shutter.
    b.item(Pickup::Secret, vec3(-18., 8.15, 66.));
    b.item(Pickup::Medkit, vec3(24.4, 0.6, 72.4));
    b.gems(vec3(-22.0, 0.0, 69.6), vec3(-14.0, 0.0, 69.6), 4, 0.0);
    b.gems(vec3(14.0, 0.0, 44.0), vec3(20.0, 0.0, 44.0), 4, 0.0);

    b.sentry(SpawnKind::Thug, vec3(-8.0, 0.0, 47.0), 2, Watch::Round(vec3(-11.6, 0.0, 47.0), vec3(1.0, 0.0, 46.6)));
    b.sentry(SpawnKind::Gunner, vec3(12.0, 0.0, 51.4), 2, Watch::Post(vec3(8.0, 0.0, 42.0), vec3(20.0, 0.0, 44.0)));
    b.sentry(SpawnKind::Hound, vec3(-1.0, 0.0, 57.6), 2, Watch::Round(vec3(-1.0, 0.0, 58.0), vec3(-7.2, 0.0, 58.4)));
    let all = Aabb::new(vec3(-26.0, -3.0, 34.4), vec3(26.0, 6.0, 74.0));
    b.trigger(all, Action::Wake(2));
    for (flag, zone, spots) in [
        (Flag::StoreChain, 4, [(SpawnKind::Thug, -24.8, 69.4), (SpawnKind::Gunner, 24.8, 69.6)]),
        (Flag::TowerChain, 5, [(SpawnKind::Thug, -24.8, 38.4), (SpawnKind::Hound, -23.4, 39.8)]),
    ] {
        for (kind, x, z) in spots {
            b.spawn(kind, vec3(x, 0.0, z), PI, zone);
        }
        b.trigger_after(all, Action::Wake(zone), Some(flag));
    }
    let town = Aabb::new(vec3(-60.0, -6.0, -20.0), vec3(60.0, 30.0, 130.0));
    for (flag, line) in [(Flag::StoreChain, "say.harbour_store_done"), (Flag::TowerChain, "say.harbour_tower_done"), (Flag::GardenChain, "say.harbour_garden_done"), (Flag::ArsenalOpen, "say.harbour_open")] {
        b.trigger_after(town, Action::Say(line), Some(flag));
    }
}
/// Barrel, furniture, or a crate as they make them here.
fn goods(b: &mut Builder, name: &'static str, foot: Vec3, yaw: f32, s: f32) {
    match name {
        "crate" | "box" => {
            let half = if name == "box" { 0.62 } else { 0.5 } * s;
            crate_box(b, foot - vec3(half, 0.0, half), foot + vec3(half, half * 1.8, half));
        }
        _ => b.prop(name, foot, yaw, s),
    }
}
/// Table under a striped roof. `yaw` turns its front.
fn stall(b: &mut Builder, at: Vec3, yaw: f32, colour: usize) {
    let f = Frame3::yaw(at, yaw);
    for (x, z) in [(-1.5, -0.7), (1.5, -0.7), (-1.5, 0.7), (1.5, 0.7)] {
        b.buf(Mat::Wood, at).tube(&[f.p(vec3(x, 0.0, z)), f.p(vec3(x, 2.26, z))], 0.06, 0.06, 6);
    }
    b.show_at(Mat::Wood, Frame3 { at: f.p(Vec3::Y * 0.5), ..f }, vec3(1.45, 0.5, 0.6), vec3(1.0, 0.82, 0.68));
    b.hull_at(Frame3 { at: f.p(Vec3::Y * 0.5), ..f }, vec3(1.5, 0.52, 0.66), Surface::Wood);
    let out = f.rot * Vec3::Z;
    awning(b, f.p(vec3(0.0, 2.75, 0.0)), out, 3.4, colour);
    awning(b, f.p(vec3(0.0, 2.75, 0.0)), -out, 3.4, colour);
    // The table is climbable. Keep the striped roof solid from either side.
    for s in [-1., 1.] {
        let rot = f.rot * Quat::from_rotation_x(s * 0.46);
        b.hull_at(Frame3 { at: f.p(vec3(0., 2.35, s * 0.62)), rot }, vec3(1.68, 0.105, 0.69), Surface::Wood);
    }
    // Fruit in boxes.
    for k in 0..4 {
        let c = f.p(vec3(-1.05 + 0.7 * k as f32, 1.0, 0.05));
        let g = b.buf(Mat::Cloth, at);
        g.tint = [vec3(0.96, 0.62, 0.2), vec3(0.86, 0.26, 0.24), vec3(0.62, 0.76, 0.32), vec3(0.98, 0.84, 0.36)][(k + colour) % 4];
        for i in 0..5 {
            let p = c + f.rot * vec3((i % 2) as f32 * 0.24 - 0.12, 0.1 + (i / 4) as f32 * 0.14, (i / 2) as f32 * 0.24 - 0.24);
            g.lathe(Frame3::at(p - Vec3::Y * 0.12), &[(0.0, 0.0), (0.11, 0.05), (0.13, 0.12), (0.1, 0.2), (0.0, 0.24)], 7, true);
        }
        g.tint = Vec3::ONE;
    }
}

/// Garden of whoever founded the city, with two blocks for two plates, as in the temples.
fn garden(b: &mut Builder) {
    let zone = Aabb::new(vec3(27.4, -1.0, 49.4), vec3(29.6, 3.0, 56.6));
    b.checkpoint_after(vec3(28.6, 0.0, 53.0), PI * 0.5, zone, None);
    b.near(vec3(29.4, 0.0, 53.0), 2.0, Action::Say("say.harbour_garden"));
    b.area = Area::Town;
    // The first lateral aim at a guard turns the camera through the
    // entrance. Keep the opening inside the checkpoint and the piers clear of that turn.
    wall(b, Mat::Plaster, vec3(0.94, 0.72, 0.6), vec3(26.08, -0.5, 40.0), vec3(27.0, HEDGE - 0.05, 66.0), &[(49.4, 56.6, 0.0, 3.65)]);
    b.solid(Mat::Stone, vec3(25.95, HEDGE - 0.2, 40.02), vec3(27.12, HEDGE, 65.98));
    for z in [49.1, 56.9] {
        b.solid(Mat::Stone, vec3(25.75, -0.1, z - 0.35), vec3(27.25, 3.9, z + 0.35));
    }
    b.show(Mat::Stone, vec3(25.7, 3.62, 48.6), vec3(27.3, 3.94, 57.4));
    terrain::hanging_vines(b, vec3(25.95, HEDGE, 42.0), vec3(25.95, HEDGE, 47.5), W, 1.6, 720);
    terrain::hanging_vines(b, vec3(25.95, HEDGE, 58.5), vec3(25.95, HEDGE, 64.0), W, 1.4, 721);
    wall_lamp(b, vec3(26.0, 2.6, 48.0), W);
    wall_lamp(b, vec3(26.0, 2.6, 58.0), W);
    b.area = Area::Garden;

    let y = 0.14;
    let bed = |discs: Vec<(Vec3, f32)>, seed: f32, thickets: Vec<(Vec2, f32)>| Island { discs, thickets, bumps: 0.05, depth: 0.7, grass: 0.55, seed, ..Default::default() };
    let south = bed(vec![(vec3(31.4, y, 42.2), 3.5), (vec3(45.0, y, 42.6), 3.7)], 71.0, vec![(vec2(35.0, 42.9), 1.9), (vec2(42.6, 43.2), 2.0)]);
    let north = bed(vec![(vec3(31.0, y, 63.6), 3.4), (vec3(45.0, y, 63.4), 3.6)], 72.0, vec![(vec2(33.4, 62.9), 1.9), (vec2(41.0, 63.0), 1.9)]);
    b.grove(&south, &[(38.8, 41.8, 1.3), (45.6, 41.8, 1.2)], 0.05);
    b.grove(&north, &[(29.6, 64.2, 1.3), (37.2, 64.4, 1.5), (45.6, 64.0, 1.2)], 0.0);

    for isle in [south, north] {
        super::cliffs::finish_island(b, &isle, 3);
    }

    // Fountain.
    let c = vec3(35.0, 0.0, 53.0);
    let f = Frame3::at(c);
    b.buf(Mat::Marble, c).lathe(f, &[(1.55, 0.0), (1.55, 0.55), (1.62, 0.6), (1.62, 0.7), (1.35, 0.7), (1.35, 0.3), (0.0, 0.3)], 24, false);
    b.buf(Mat::Marble, c).lathe(f, &[(0.3, 0.3), (0.16, 0.6), (0.14, 1.3), (0.72, 1.62), (0.76, 1.7), (0.0, 1.62)], 18, true);
    let q = |k: i32| vec3((k as f32 * PI / 8.0).cos() * 1.36, 0.58, (k as f32 * PI / 8.0).sin() * 1.36) + c;
    let g = b.buf(Mat::Water, c);
    for k in 0..8 {
        let p = [c + Vec3::Y * 0.58, q(k * 2 + 2), q(k * 2 + 1), q(k * 2)];
        g.quad(p, Vec3::Y, [[0.5, 0.0]; 4], [1.0; 4]);
    }
    round_hull(b, c, 1.58, 0.7);
    b.hull(c - vec3(0.5, 0.0, 0.5), c + vec3(0.5, 1.65, 0.5), Surface::Stone);
    b.level.block_walls.push(Aabb::new(c - vec3(1.6, 1.0, 1.6), c + vec3(1.6, 2.0, 1.6)));

    let half = BLOCK_HALF;
    b.level.block_zones.push(Aabb::new(vec3(30.4, 0.0, 47.8), vec3(40.0, 0.0, 58.2)));
    for home in [vec3(32.4, half.y, 50.0), vec3(31.6, half.y, 53.0)] {
        let col = b.hull(home - half, home + half, Surface::Stone);
        b.footprints.pop();
        b.level.blocks.push(BlockDef { home, half, col });
    }
    for z in [50.0, 56.0] {
        b.level.plates.push(PlateDef { pos: vec3(39.2, 0.0, z), half: 0.95 });
    }

    // Pavilion with the winch.
    let (x0, x1, z0, z1, top) = (42.4, 48.0, 49.4, 56.6, 5.0);
    let pale = PAINT[3];
    wall(b, Mat::Plaster, pale, vec3(x0, -0.5, z0), vec3(x0 + 0.8, top, z1), &[(51.6, 54.4, 0.0, 3.4)]);
    wall(b, Mat::Plaster, pale, vec3(x0 + 0.8, -0.5, z0), vec3(x1, top, z0 + 0.8), &[]);
    wall(b, Mat::Plaster, pale, vec3(x0 + 0.8, -0.5, z1 - 0.8), vec3(x1, top, z1), &[]);
    roof(b, vec2(x0, z0), vec2(x1 + 0.6, z1), top, 0.4, 0.7);
    for z in [51.35, 54.65] {
        b.column(vec3(x0 - 0.5, 0.0, z), 4.4, 0.26);
    }
    b.show(Mat::Stone, vec3(x0 - 0.9, 4.4, 50.8), vec3(x0 + 0.1, 4.85, 55.2));
    wooden_gate(b, vec3(x0 + 0.4, 0.0, 53.0), 3.0, 3.5, true, Vec3::Y * -3.75, Flag::GardenOpen);
    winch(b, vec3(45.4, 0.0, 53.0), W, Flag::GardenChain, None);
    wall_lamp(b, vec3(47.95, 2.7, 53.0), W);
    b.trigger_after(Aabb::new(vec3(26.0, -1.0, 40.0), vec3(48.0, 8.0, 66.0)), Action::Say("say.harbour_pavilion"), Some(Flag::GardenOpen));
    for z in [48.4, 57.6] {
        lamp_post(b, vec3(41.4, 0.0, z));
    }
    // A corner of the wall where nobody looks.
    crate_box(b, vec3(27.05, 0.0, 47.0), vec3(28.45, 1.3, 48.4));
    b.item(Pickup::Secret, vec3(26.5, HEDGE + 0.8, 42.0));
    b.item(Pickup::Medkit, vec3(46.8, 0.6, 58.4));
    b.gems(vec3(37.0, 0.0, 47.0), vec3(33.0, 0.0, 47.0), 3, 0.0);
    b.sentry(SpawnKind::Hound, vec3(37.6, 0.0, 53.0), 3, Watch::Round(vec3(37.6, 0.0, 58.6), vec3(37.6, 0.0, 47.4)));
    b.sentry(SpawnKind::Thug, vec3(41.0, 0.0, 47.0), 3, Watch::Post(vec3(30.0, 0.0, 47.0), vec3(38.0, 0.0, 53.0)));
    b.sentry(SpawnKind::Thug, vec3(34.0, 0.0, 59.0), 3, Watch::Round(vec3(30.4, 0.0, 59.0), vec3(39.6, 0.0, 59.0)));
    b.trigger(Aabb::new(vec3(27.0, -1.0, 40.0), vec3(48.0, 4.0, 66.0)), Action::Wake(3));
    b.start_route(vec3(15.0, 0.0, 48.0));
    for p in [vec3(24.0, 0.0, 53.0), vec3(28.8, 0.0, 53.0), vec3(29.2, 0.0, 58.6), vec3(35.0, 0.0, 58.8), vec3(37.4, 0.0, 53.2), vec3(41.0, 0.0, 53.0), vec3(44.2, 0.0, 53.0)] {
        b.go(Move::Walk, p);
    }
}

/// Gate of beams and iron. It hangs across X, or across Z with `side`.
fn wooden_gate(b: &mut Builder, foot: Vec3, w: f32, h: f32, side: bool, travel: Vec3, open: Flag) {
    let half = vec3(w * 0.5, h * 0.5, 0.16);
    let f = Frame3::yaw(Vec3::ZERO, if side { PI * 0.5 } else { 0.0 });
    let mut m = Model::new();
    let n = (w / 0.42).round() as i32;
    for k in 0..n {
        let x = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * half.x;
        let g = buf(&mut m, Mat::Wood);
        g.tint = vec3(0.92, 0.7, 0.56) * (0.92 + terrain::hash(k, n, 9) * 0.16);
        g.bevel_box(Frame3 { at: f.p(vec3(x, 0.0, 0.0)), ..f }, vec3(half.x / n as f32 - 0.01, half.y, 0.1), 0.02);
    }
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.5, 0.4, 0.36);
    g.bevel_box(f, half - vec3(0.07, 0.08, 0.1), 0.01);
    let g = buf(&mut m, Mat::Cloth);
    g.tint = IRON;
    for y in [-0.78, 0.0, 0.78] {
        g.bevel_box(Frame3 { at: f.p(vec3(0.0, y * half.y, 0.0)), ..f }, vec3(half.x - 0.075, 0.12, 0.14), 0.02);
        for k in 0..n {
            let x = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * half.x;
            for s in [-1.0, 1.0] {
                g.lathe(Frame3 { at: f.p(vec3(x, y * half.y, s * 0.13)), rot: f.rot * Quat::from_rotation_x(s * PI * 0.5) }, &[(0.06, 0.0), (0.04, 0.05), (0.0, 0.07)], 6, true);
            }
        }
    }
    let model = b.model(m);
    let pos = foot + Vec3::Y * half.y;
    let e = if side { vec3(half.z, half.y, half.x) } else { half };
    let col = b.hull(pos - e, pos + e, Surface::Wood);
    b.footprints.pop();
    b.level.gates.push(Gate { model, col, pos, travel, open_when: Some(open), shut_when: None, secs: 3.0 });
}

/// Quay beyond the Grand Canal, under the wall of the arsenal.
fn arsenal(b: &mut Builder) {
    let tint = BRICK * 1.04;
    // Aiming from the dry checkpoint swings the camera back through the arch.
    // Keep the opening almost as wide as the gap between the two towers.
    let (z0, z1, top) = (128.0, 130.0, 9.4);
    wall(b, Mat::Plaster, tint, vec3(-30.0, -0.5, z0), vec3(30.0, top, z1), &[(-3.35, 3.35, 0.0, 5.8)]);
    b.show(Mat::Stone, vec3(-30.0, top, z0 - 0.15), vec3(30.0, top + 0.4, z1 + 0.15));
    b.hull(vec3(-30.0, top, z0 - 0.15), vec3(30.0, top + 0.4, z1 + 0.15), Surface::Stone);
    for k in 0..28 {
        let x = -29.0 + k as f32 * 2.15;
        if x.abs() > 8.6 {
            b.solid(Mat::Stone, vec3(x - 0.55, top + 0.35, z0), vec3(x + 0.55, top + 1.4, z0 + 0.6));
        }
    }
    // Two towers and the house of the gate between them.
    for s in [-1.0f32, 1.0] {
        let c = vec2(s * 5.6, 129.0);
        b.show_tinted(Mat::Plaster, vec3(c.x - 2.2, -0.5, c.y - 2.2), vec3(c.x + 2.2, 14.0, c.y + 2.2), tint);
        b.hull(vec3(c.x - 2.2, -0.5, c.y - 2.2), vec3(c.x + 2.2, 14.0, c.y + 2.2), Surface::Stone);
        b.show(Mat::Stone, vec3(c.x - 2.3, -0.4, c.y - 2.3), vec3(c.x + 2.3, 1.0, c.y + 2.3));
        b.show(Mat::Stone, vec3(c.x - 2.4, 13.4, c.y - 2.4), vec3(c.x + 2.4, 13.9, c.y + 2.4));
        roof(b, c - 2.2, c + 2.2, 14.0, 0.45, 1.1);
        for y in [6.2, 9.8] {
            pane(b, vec3(c.x, y, c.y - 2.2 - PROUD * 1.6), S, 1.3, Pane::GothicLit);
        }
        wall_lamp(b, vec3(s * 3.7, 2.8, 126.8), S);
        if s<0.{
            lamp_post(b, vec3(s * 12.0, 0.0, 123.0));
            lamp_post(b, vec3(s * 23.5, 0.0, 124.0));
        }
        b.banner(vec3(s * 5.6, 5.9, 126.8), S, 1.5, 3.4);
    }
    b.show_tinted(Mat::Plaster, vec3(-3.5, 5.74, 127.4), vec3(3.5, 12.4, 130.6), tint);
    b.hull(vec3(-3.5, 5.8, 127.4), vec3(3.5, 12.4, 130.6), Surface::Stone);
    roof(b, vec2(-3.5, 127.4), vec2(3.5, 130.6), 12.4, 0.3, 0.8);
    b.show(Mat::Stone, vec3(-3.45, 5.7, 127.25), vec3(3.45, 6.3, 127.5));
    b.show(Mat::Stone, vec3(-3.45, 8.7, 127.25), vec3(3.45, 9.0, 127.5));
    for (x, flag) in [(-2.0, Flag::StoreChain), (0.0, Flag::TowerChain), (2.0, Flag::ClockStopped)] {
        let at = vec3(x, 7.5, 126.9);
        b.buf(Mat::Wood, at).tube(&[at + Vec3::Y * 0.7, at + vec3(0.0, 0.95, 0.5)], 0.05, 0.05, 6);
        beacon(b, at, 0.42, flag);
    }
    // It goes up into the house over it.
    wooden_gate(b, vec3(0.0, 0.0, 129.0), 6.84, 5.9, false, Vec3::Y * 5.85, Flag::ArsenalOpen);

    for (name, x, z, yaw, s) in [("barrel", -18.4, 123.2, 0.0, 0.6), ("barrel", -19.8, 123.6, 0.7, 0.6)] {
        life::goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    b.item(Pickup::Medkit, vec3(-28.6, 0.6, 124.6));
    b.gems(vec3(-27.0, 0.0, 125.0), vec3(-22.0, 0.0, 125.0), 3, 0.0);
    b.start_route(vec3(-23., 0., 125.));
    b.go(Move::Walk, vec3(0., 0., 125.));
    b.go(Move::Walk, vec3(0., 0., 127.));
    let zone = Aabb::new(vec3(-14.0, -1.0, 123.0), vec3(14.0, 4.0, 127.9));
    b.checkpoint_after(vec3(3.4, 0.0, 125.0), 0.0, zone, Some(Flag::ArsenalOpen));
}

/// Behind the gate: the wharf, the ship, and who else is waiting for it.
fn wharf(b: &mut Builder) {
    b.checkpoint_after(vec3(0.0, 0.0, 132.0), 0.0, Aabb::new(vec3(-3.0, -1.0, 130.4), vec3(3.0, 4.0, 133.4)), None);
    b.near(vec3(0.0, 0.0, 132.0), 2.4, Action::Say("say.harbour_wharf"));
    use Side::*;
    for (s, paint) in [(-1.0f32, 5), (1.0, 7)] {
        for (z0, z1, h) in [(130.0, 148.0, 9.4), (148.0, 181.0, 10.6)] {
            let (a, c) = (s * if z0 > 140.0 { 24.1 } else { 24.0 }, s * 40.0);
            let front = if z1 > 150.0 { Canal } else { Street };
            house(b, (a.min(c), a.max(c)), (z0, z1), h, paint + (z0 > 140.0) as usize, &[(-E * s, front), (N, Canal)]);
        }
        house(
            b,
            (if s < 0.0 { -64.0 } else { 40.0 }, if s < 0.0 { -40.0 } else { 64.0 }),
            (136.0, 181.0),
            17.0,
            paint + 2,
            &[(-E * s, Canal), (N, Canal)],
        );
    }
    // Breakwater with the lock, and its two lights.
    let (z0, z1, top) = (178.0, 181.0, 2.0);
    for (x0, x1) in [(-24.1, 7.0), (19.0, 24.1)] {
        b.solid(Mat::Stone, vec3(x0, DEEP, z0), vec3(x1, top, z1));
    }
    for (x, flip) in [(7.0, 1.0), (19.0, -1.0f32)] {
        let c = vec3(x, 0.0, 179.5);
        let f = Frame3::at(c);
        b.buf(Mat::Stone, c).lathe(f, &[(1.7, DEEP), (1.7, 2.6), (1.9, 2.7), (1.9, 3.0), (1.0, 3.0), (0.8, 6.4), (1.2, 6.5), (1.2, 6.8), (0.0, 6.8)], 16, false);
        b.buf(Mat::Ember, c).lathe(f, &[(0.62, 6.8), (0.62, 8.0)], 10, true);
        b.buf(Mat::Tiles, c).lathe(f, &[(1.1, 8.0), (0.5, 8.7), (0.0, 9.4)], 12, true);
        b.level.lamps.push(PointLight { pos: c + Vec3::Y * 7.4, color: LAMP * 2.0, radius: 14.0 });
        round_hull(b, c + Vec3::Y * DEEP, 1.72, 6.8 - DEEP);
        // Leaf of the lock.
        let leaf = Frame3::yaw(vec3(x + flip * 3.4, -0.3, 179.3), PI * 0.5);
        b.show_at(Mat::Wood, leaf, vec3(0.24, 2.3, 2.62), vec3(0.72, 0.58, 0.5));
        b.hull_at(leaf, vec3(0.24, 2.3, 2.66), Surface::Wood);
        for y in [-1.0, 0.4, 1.7] {
            b.show_at(Mat::Wood, Frame3 { at: leaf.at + Vec3::Y * y, ..leaf }, vec3(0.32, 0.12, 2.6), vec3(0.6, 0.48, 0.42));
        }
    }
    district::pier(b);
    b.area = Area::Aurora;
    town::ship(b, SHIP, DECK);
    departure::build(b);
    b.area = Area::Wharf;
    // Gangway.
    let (from, to) = (vec3(town::GANGWAY, 0.0, 157.8), vec3(town::GANGWAY, DECK, 163.35));
    let d = to - from;
    let tilt = (d.y / d.z).atan();
    let f = Frame3 { at: (from + to) * 0.5 - Vec3::Y * 0.06, rot: Quat::from_rotation_x(-tilt) };
    b.show_at(Mat::Wood, f, vec3(0.85, 0.06, d.length() * 0.5), vec3(1.1, 0.9, 0.74));
    b.hull_at(f, vec3(0.85, 0.06, d.length() * 0.5), Surface::Wood);
    for k in 1..12 {
        let at = from.lerp(to, k as f32 / 12.0) + Vec3::Y * 0.02;
        b.show_at(Mat::Wood, Frame3 { at, ..f }, vec3(0.8, 0.03, 0.05), vec3(0.6, 0.48, 0.42));
    }

    // Goods between which to take cover.
    for (x, z, w, h) in [
        (-7.0, 138.0, 1.4, 1.4),
        (-7.0, 139.45, 1.4, 1.1),
        (8.0, 141.6, 1.6, 1.4),
        (-13.6, 134.6, 1.5, 1.5),
        (15.0, 135.0, 1.6, 1.3),
        (-2.4, 143.2, 1.4, 1.2),
    ] {
        crate_box(b, vec3(x - w * 0.5, 0.0, z - 0.7), vec3(x + w * 0.5, h, z + 0.7));
    }
    for (name, x, z, yaw, s) in [
        ("barrel", 9.8, 141.4, 0.0, 0.62),
        ("barrel", -15.4, 134.4, 0.0, 0.62),
        ("barrel", 16.8, 135.2, 0.4, 0.62),
        ("trunk", 13.4, 145.6, 0.4, 1.0),
        ("box", -20.6, 145.0, 0.3, 1.0),
    ] {
        life::goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    for (x, z) in [(-12.0, 146.4), (12.0, 146.4), (-21.0, 137.0), (21.0, 137.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (x, z, c) in [(-8.6, 148.6, 1), (17.0, 148.6, 1), (-20.0, 148.6, 0)] {
        mooring(b, x, z, c);
    }
    gondola(b, -16.0, 150.4, PI * 0.5, 2);
    crane(b, vec3(-17.6, 0.0, 143.0));

    // Who guards the wharf can be taken one by one. Their captain comes when she gets near the ship.
    b.sentry(SpawnKind::Thug, vec3(-10.0, 0.0, 141.4), 30, Watch::Round(vec3(-10.4, 0.0, 141.8), vec3(4.6, 0.0, 139.0)));
    b.sentry(SpawnKind::Thug, vec3(17.0, 0.0, 138.0), 30, Watch::Round(vec3(18.0, 0.0, 138.0), vec3(12.0, 0.0, 144.4)));
    b.sentry(SpawnKind::Gunner, vec3(2.8, 0.0, 144.6), 30, Watch::Post(vec3(-6.0, 0.0, 134.0), vec3(12.0, 0.0, 134.0)));
    b.trigger(Aabb::new(vec3(-24.0, -3.0, 130.4), vec3(24.0, 8.0, 178.0)), Action::Wake(30));
    let fight = Aabb::new(vec3(-24.0, -3.0, 139.6), vec3(24.0, 8.0, 178.0));
    b.level.encounters.push(Encounter { zone: fight, waves: vec![31], seals: None, won: Flag::WharfWon });
    for (kind, x, z) in [(SpawnKind::Captain, 22.6, 140.0), (SpawnKind::Hound, 21.6, 142.0), (SpawnKind::Gunner, -22.6, 140.0)] {
        let yaw = if kind == SpawnKind::Captain { dir_yaw(vec3(-1., 0., 0.58)) } else { PI };
        b.spawn(kind, vec3(x, 0.0, z), yaw, 31);
    }
    b.level.boss = (vec3(0.0, 0.0, 141.0), 12.0);
    b.trigger_after(fight, Action::Say("say.harbour_captain"), None);
    let all = Aabb::new(vec3(-24.0, -3.0, 130.0), vec3(24.0, 8.0, 178.0));
    b.item(Pickup::Medkit, vec3(-22.6, 0.6, 132.0));
    b.item(Pickup::Medkit, vec3(22.6, 0.6, 132.0));
    b.gems(vec3(18.0, 0.0, 139.0), vec3(18.0, 0.0, 144.0), 4, 0.0);
    for p in [
        vec3(0.0, 0.0, 132.0),
        vec3(1.0, 0.0, 139.0),
        vec3(town::GANGWAY, 0.0, 157.0),
        vec3(town::GANGWAY, DECK, 164.0),
        vec3(1.6, DECK, 166.6),
        vec3(3.4, DECK, 166.6),
    ] {
        b.go(Move::Walk, p);
    }
    b.checkpoint_after(vec3(0.0, 0.0, 137.4), 0.0, Aabb::new(vec3(-24.0, -3.0, 135.0), vec3(24.0, 8.0, 178.0)), Some(Flag::WharfWon));
    b.trigger_after(all, Action::Say("say.harbour_won"), Some(Flag::WharfWon));
    b.trigger_after(Aabb::new(vec3(-8.0, DECK - 0.4, 163.0), vec3(12.0, 6.0, 170.4)), Action::Say("say.harbour_deck"), Some(Flag::WharfWon));
    // Chart table between the masts.
    b.area = Area::Aurora;
    let table = vec3(5.6, DECK, 166.6);
    b.prop("table", table, PI * 0.5, 0.9);
    b.level.lamps.push(PointLight { pos: table + Vec3::Y * 2.0, color: LAMP * 0.8, radius: 6.0 });
    b.usable(UseKind::Relic, table - Vec3::X, W, false);
    departure::wheel(b);
}

/// Wooden crane of the shipyard.
fn crane(b: &mut Builder, foot: Vec3) {
    let tint = vec3(0.9, 0.72, 0.6);
    b.solid(Mat::Stone, foot - vec3(1.3, 0.1, 1.3), foot + vec3(1.3, 0.5, 1.3));
    b.show_tinted(Mat::Wood, foot + vec3(-0.3, 0.4, -0.3), foot + vec3(0.3, 8.0, 0.3), tint);
    b.hull(foot + vec3(-0.3, 0.4, -0.3), foot + vec3(0.3, 8.0, 0.3), Surface::Wood);
    let head = foot + vec3(1.4, 9.6, 5.6);
    let g = b.buf(Mat::Wood, foot);
    g.tint = tint;
    let root = foot + Vec3::Y * 5.4;
    g.tube(&[root - vec3(0.5, 0.0, 2.0), root, head], 0.2, 0.13, 7);
    g.tube(&[foot + Vec3::Y * 2.2, root.lerp(head, 0.4)], 0.12, 0.12, 6);
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Cloth, foot);
    g.tint = vec3(0.4, 0.34, 0.32);
    g.tube(&[foot + Vec3::Y * 8.0, head, head - Vec3::Y * 6.4], 0.035, 0.035, 5);
    g.tint = Vec3::ONE;
    let load = head - Vec3::Y * 7.0;
    b.show_at(Mat::Wood, Frame3::yaw(load, 0.5), vec3(0.6, 0.5, 0.6), vec3(1.0, 0.82, 0.66));
}

/// Roofs up to the horizon, the open sea, and beyond it the ice.
fn surroundings(b: &mut Builder) {
    b.area = Area::Vista;
    let y = -0.06;
    let ground = |b: &mut Builder, lo: Vec2, hi: Vec2| {
        let q = [vec3(lo.x, y, hi.y), vec3(hi.x, y, hi.y), vec3(hi.x, y, lo.y), vec3(lo.x, y, lo.y)];
        b.buf(Mat::Paving, vec3((lo.x + hi.x) * 0.5, y, (lo.y + hi.y) * 0.5)).quad(q, Vec3::Y, q.map(|p| [p.x / 5.0, p.z / 5.0]), [0.8; 4]);
        b.hull(vec3(lo.x, DEEP, lo.y), vec3(hi.x, y, hi.y), Surface::Stone);
        b.footprints.pop();
    };
    ground(b, vec2(-38.0, -200.0), vec2(240.0, -40.0));
    ground(b, vec2(-240.0, 5.0), vec2(-124.0, 181.0));
    ground(b, vec2(108.0, -40.0), vec2(240.0, 181.0));
    ground(b, vec2(-42., -40.), vec2(-30., 14.));
    ground(b, vec2(-124., 5.), vec2(-42., 14.));
    ground(b, vec2(-124., 52.), vec2(-62., 82.));
    ground(b, vec2(-124., 116.), vec2(-62., 181.));
    ground(b, vec2(64., -40.), vec2(108., 82.));
    ground(b, vec2(64., 122.), vec2(108., 181.));
    ground(b, vec2(-46.0, 14.0), vec2(-44.0, 34.0));
    ground(b, vec2(42.0, -40.0), vec2(64.0, 14.0));
    ground(b, vec2(40.0, -40.0), vec2(42.0, -24.0));
    ground(b, vec2(62.0, 14.0), vec2(64.0, 34.0));
    // Match every edge vertex along the horizon. A T-junction between
    // the near and far grids opens a thin crack as the water rises.
    for (i, j) in (-3..3).flat_map(|i| (-1..4).map(move |j| (i, j))) {
        let x = i as f32 * 160.0;
        let z = 249.0 + j as f32 * 120.0;
        b.water_rect(vec2(x, z.max(181.0)), vec2(x + 160.0, z + 120.0), WATER, 3.0);
    }
    for (i, j) in (-13..13).flat_map(|i| (-12..8).map(move |j| (i, j))) {
        let h = |s: i32| terrain::hash(i, j, s);
        let c = vec2(i as f32 + 0.5, j as f32 + 0.5) * 16.0 + vec2(h(1) - 0.5, h(2) - 0.5) * 4.0;
        // Not where the city itself stands, and fewer of them far away.
        if c.x < -38. && c.y < 8. || (-74.0..74.0).contains(&c.x) && c.y > -50.0
            || (-132.0..-46.0).contains(&c.x) && (0.0..128.0).contains(&c.y)
            || (46.0..118.0).contains(&c.x) && (70.0..136.0).contains(&c.y)
            || c.y > 170.0 || h(3) < 0.12 {
            continue;
        }
        town::far_house(b, c, vec2(5.6 + h(4) * 1.8, 5.6 + h(5) * 1.8), 8.0 + h(6) * 7.0, (h(7) * 8.0) as usize);
    }
    for (x, z, r) in [(-92.0, 67.0, 8.0), (96.0, 6.0, 7.0), (4.0, -84.0, 9.0)] {
        town::far_house(b, vec2(x, z), Vec2::splat(r * 1.3), 19.0, 3);
        b.dome(vec3(x, 21.0, z), r, 4.0);
    }
    for (x, z, h) in [(111.0, 88.0, 30.0), (-129.0, 104.0, 26.0), (44.0, -78.0, 34.0)] {
        let c = vec2(x, z);
        b.show_tinted(Mat::Plaster, vec3(x - 2.6, 0.0, z - 2.6), vec3(x + 2.6, h, z + 2.6), BRICK);
        roof(b, c - 2.6, c + 2.6, h, 0.3, 2.2);
    }
    for (k, (x, z, r, h)) in [(-190.0, 560.0, 110.0, 96.0), (-50.0, 610.0, 130.0, 134.0), (80.0, 570.0, 90.0, 84.0), (190.0, 620.0, 130.0, 118.0)].into_iter().enumerate() {
        town::ice_peak(b, vec3(x, -6.0, z), r, h, 760 + k as i32);
    }
}
