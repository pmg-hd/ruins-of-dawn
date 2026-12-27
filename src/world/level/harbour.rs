//! The port city between the desert and the ice: people instead of statues, and a ship to catch. A street along a canal leads to the square.
//! Three winches hold the gate of the arsenal, in any order: one in a flooded warehouse, one at the top of the bell tower and one in a walled
//! garden. Behind the gate wait the wharf, whoever wants the same page of the map, and the ship to the north.
use super::{
    build::{Aabb, Action, Area, BlockDef, Builder, Encounter, Flag, Gate, Mat, Model, Move, PROUD, PlateDef, Rules, buf},
    shapes::Frame3,
    sky,
    temple::BLOCK_HALF,
    town::{self, BED, House, IRON, LAMP, PAINT, Pane, Side, WATER, awning, beacon, beam, bridge, crate_box, culvert, gondola, ladder, lamp_post, mooring, pane, planks, post, roof, round_hull, wall, wall_lamp, water, winch},
};
use crate::{
    render::light::Room,
    types::*,
    world::{SpawnKind, UseKind, Watch, physics::Surface, terrain, terrain::Island},
};
use std::f32::consts::PI;

/// Bottom of everything that stands in the water.
const DEEP: f32 = BED - 0.5;
/// Belfry, and the floors on the way up.
const TOP: f32 = 17.6;
const FLOORS: [f32; 3] = [4.4, 8.8, 13.2];
/// Galleries of the warehouse, and its floor under water.
const EAST: f32 = 4.2;
const WEST: f32 = 4.4;
const CELLAR: f32 = -0.7;
/// Deck of the ship.
const DECK: f32 = 1.8;
const SHIP: Vec3 = vec3(3.0, 0.0, 114.6);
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
    (-45.5..-26.5).contains(&p.x) && (42.5..63.5).contains(&p.z) && p.y < 10.0
}
fn in_tower(p: Vec3) -> bool {
    (10.5..19.5).contains(&p.x) && (54.5..63.5).contains(&p.z) && p.y < TOP - 0.2
}
pub fn inside(p: Vec3) -> bool {
    in_store(p) || in_tower(p)
}
pub fn environment(p: Vec3) -> Environment {
    let k = if in_store(p) {
        (-26.5 - p.x) / 3.0
    } else if in_tower(p) {
        ((p.z - 54.5) / 2.5).min((TOP - 0.2 - p.y) / 2.0)
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    sky::blend(&evening(), &indoors(), k * k * (3.0 - 2.0 * k))
}
/// Walls hide the rest: the garden from the street, the wharf from the square until one is near its gate or high above.
pub fn sees(area: Area, eye: Vec3) -> bool {
    let high = eye.y > 4.0 && !inside(eye);
    match area {
        Area::Garden => high || eye.x > -28.0 && (34.0..80.0).contains(&eye.z),
        Area::Wharf => high || eye.z > 34.0,
        Area::Store => eye.x < 27.0 && (30.0..90.0).contains(&eye.z),
        Area::Tower => high || (30.0..90.0).contains(&eye.z) && (eye.z < 66.0 || eye.y > 4.0),
        _ => true,
    }
}
/// Rooms for the light, the closed ones before the squares around them.
pub fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let (dim, dark, warm) = (vec3(0.8, 0.74, 0.86), vec3(0.2, 0.16, 0.2), vec3(1.4, 1.1, 0.84));
    let hall = |lo: Vec3, hi: Vec3, ends: [Vec3; 2]| Room { sky: dark, ends, air: [dim, dark], ..room(true, lo, hi) };
    vec![
        hall(vec3(-46.0, -2.0, 42.0), vec3(-26.0, 10.6, 64.0), [dim, dim]),
        hall(vec3(10.0, -0.6, 54.0), vec3(20.0, TOP, 64.0), [warm, dim]),
        room(false, vec3(-6.0, -3.0, -15.0), vec3(15.0, 13.0, 34.0)),
        room(false, vec3(26.5, -1.0, 39.5), vec3(48.5, 13.0, 66.5)),
        room(false, vec3(-31.0, -3.0, 34.0), vec3(31.0, 26.0, 90.0)),
        room(false, vec3(-25.0, -3.0, 90.0), vec3(25.0, 20.0, 128.0)),
    ]
}

// ---------- The level ----------
pub fn build(b: &mut Builder) {
    b.level.rules = Rules {
        joins: vec![(vec![Flag::StoreChain, Flag::TowerChain, Flag::GardenChain], Flag::ArsenalOpen)],
        plates: Some((Flag::GardenOpen, Some(Flag::GardenOpen))),
        relic: Some(Flag::WharfWon),
        seed: None,
        objective: "",
    };
    b.area = Area::Town;
    ground(b);
    houses(b);
    street(b);
    square(b);
    store(b);
    tower(b);
    b.area = Area::Garden;
    garden(b);
    b.area = Area::Town;
    arsenal(b);
    b.area = Area::Wharf;
    wharf(b);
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
    b.hull(vec3(-90.0, DEEP - 1.0, -60.0), vec3(90.0, BED, 420.0), Surface::Water);
    // The gardens and the grass lie on the quays, not on this.
    b.footprints.pop();
    for (lo, hi) in [
        (vec2(-5.0, -14.0), vec2(2.0, 14.0)),
        (vec2(8.0, -14.0), vec2(14.0, 20.0)),
        (vec2(7.98, 22.8), vec2(14.0, 34.0)),
        (vec2(-26.0, 34.0), vec2(26.0, 74.0)),
        (vec2(-30.0, 82.0), vec2(30.0, 90.0)),
        (vec2(-24.0, 90.0), vec2(24.0, 108.0)),
        (vec2(26.0, 40.0), vec2(48.0, 66.0)),
    ] {
        quay(b, lo, hi);
        if lo.x == 26.0 {
            b.footprints.pop();
        }
    }
    for (lo, hi) in [(vec2(2.0, -14.0), vec2(8.0, 34.0)), (vec2(8.0, 20.0), vec2(14.0, 22.8)), (vec2(-46.0, 74.0), vec2(46.0, 82.0)), (vec2(-24.1, 108.0), vec2(24.1, 126.0)), (vec2(6.0, 126.0), vec2(20.0, 129.0))] {
        b.show_tinted(Mat::Rock, vec3(lo.x, DEEP, lo.y), vec3(hi.x, BED, hi.y), vec3(0.62, 0.72, 0.6));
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
    house(b, (-46.0, -26.0), (64.0, 74.0), 11.8, 1, &[(E, Street), (N, Canal)]);
    house(b, (26.0, 48.0), (34.0, 40.0), 9.0, 3, &[(W, Street), (N, Canal)]);
    house(b, (26.0, 48.0), (66.0, 74.0), 10.4, 2, &[(W, Street), (S, Canal), (N, Canal)]);
    // Beyond the Grand Canal.
    house(b, (-46.0, -30.0), (82.0, 96.0), 10.8, 6, &[(E, Street), (S, Canal)]);
    house(b, (30.0, 46.0), (82.0, 96.0), 9.8, 4, &[(W, Street), (S, Canal)]);
    // Higher ones behind them, whose windows start above the roofs.
    for (x, z, paint, faces) in [
        ((-30.0, -9.0), (-40.0, -24.0), 1, vec![N]),
        ((-9.0, 12.0), (-40.0, -24.0), 7, vec![N]),
        ((12.0, 40.0), (-40.0, -24.0), 4, vec![N]),
        ((-30.0, -16.0), (-24.0, 14.0), 5, vec![E]),
        ((-44.0, -26.0), (14.0, 34.0), 3, vec![E, N]),
        ((26.0, 42.0), (-24.0, 34.0), 1, vec![W]),
        ((42.0, 62.0), (14.0, 33.8), 2, vec![W, N]),
        ((-62.0, -46.0), (34.0, 54.0), 0, vec![E]),
        ((-62.0, -46.0), (54.0, 74.0), 5, vec![E]),
        ((-62.0, -46.0), (74.0, 96.0), 7, vec![E]),
        ((48.0, 64.0), (34.0, 54.0), 6, vec![W]),
        ((48.0, 64.0), (54.0, 74.0), 0, vec![W]),
        ((46.0, 64.0), (74.0, 96.0), 3, vec![W]),
    ] {
        let h = 16.5 + terrain::hash(paint, x.0 as i32, 8) * 2.0;
        let faces: Vec<_> = faces.into_iter().map(|n| (n, Canal)).collect();
        house(b, x, z, h, paint as usize, &faces);
    }
    for (x, z, n, w) in [(5.0, -14.0, N, 5.0), (5.0, 34.0, S, 5.0), (-46.0, 78.0, E, 6.0), (46.0, 78.0, W, 6.0)] {
        culvert(b, vec3(x, BED, z), n, w);
    }
}

/// Where she arrives: two quays along a canal, one of them washed away in the middle.
fn street(b: &mut Builder) {
    b.checkpoint(vec3(-1.5, 0.0, -10.0), 0.0);
    b.start_route(vec3(-1.5, 0.0, -10.0));
    b.near(vec3(-1.5, 0.0, -10.0), 2.4, Action::Say("say.harbour_1"));
    bridge(b, vec3(0.0, 0.0, 7.5), vec3(10.0, 0.0, 7.5), 3.2, 1.15);
    for (x, z) in [(-4.0, -6.0), (-4.0, 12.6), (13.0, 2.0), (13.0, 14.0), (13.0, 30.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (x, z, c) in [(2.6, -3.4, 0), (2.6, 2.6, 0), (7.4, 12.4, 1), (7.4, 17.4, 1), (2.6, 21.0, 2), (2.6, 28.0, 2)] {
        mooring(b, x, z, c);
    }
    gondola(b, 3.7, -0.6, 0.06, 0);
    gondola(b, 6.6, 14.8, PI - 0.05, 1);
    gondola(b, 3.6, 24.6, 0.04, 2);
    for (z, n) in [(20.0, N), (22.8, S)] {
        b.level.ledges.push(crate::world::Ledge { a: vec3(8.4, 0.0, z), b: vec3(13.6, 0.0, z), normal: n, top: true, slippery: false, col: None });
    }
    // What the canal has taken.
    for (x, y, z, r, seed) in [(8.9, BED, 21.0, 0.5, 701), (12.9, BED, 21.8, 0.6, 702)] {
        terrain::rock(b, vec3(x, y + 0.1, z), vec3(r * 1.2, r * 0.8, r), seed);
    }
    for (name, x, z, yaw, s) in [("barrel", -4.2, -12.8, 0.0, 0.6), ("crate", -4.0, -11.2, 0.2, 0.9), ("box", 13.1, -11.4, 0.1, 0.8), ("barrel", 13.2, 26.0, 0.0, 0.62), ("crate", 9.0, -12.8, 0.4, 1.0)] {
        goods(b, name, vec3(x, 0.0, z), yaw, s);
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
        band(b, vec2(x - 0.3, 35.0), vec2(x + 0.3, 73.0));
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
    for s in [-1.0, 1.0] {
        b.buf(Mat::Cloth, well).tube(&[well + vec3(s * 0.95, 1.2, 0.0), well + vec3(s * 0.9, 2.5, 0.0), well + vec3(0.0, 2.95, 0.0)], 0.045, 0.045, 6);
    }
    // Stalls of the market: cover for whoever needs it.
    for (k, (x, z)) in [(-15.0, 45.0), (-15.0, 61.6), (3.6, 62.0), (-2.0, 43.4)].into_iter().enumerate() {
        stall(b, vec3(x, 0.0, z), if k < 2 { PI * 0.5 } else { 0.0 }, k);
    }
    for (x, z) in [(-18.0, 38.0), (-18.0, 70.4), (4.6, 71.0), (-4.6, 71.0), (22.6, 47.0), (22.6, 70.6), (-10.0, 48.6), (5.0, 48.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (name, x, z, yaw, s) in [("barrel", -24.8, 36.0, 0.0, 0.62), ("barrel", -23.4, 35.6, 0.6, 0.62), ("crate", -24.4, 66.6, 0.2, 1.0), ("box", 24.6, 44.6, 0.1, 0.9), ("crate", 24.4, 60.0, 0.5, 1.0), ("barrel", 23.2, 60.6, 0.0, 0.6), ("crate", 16.6, 71.8, 0.3, 1.0), ("box", 21.0, 36.0, 0.3, 0.8)] {
        goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    for (x, z, c) in [(-12.0, 74.6, 3), (-20.0, 74.6, 3), (12.0, 74.6, 0), (21.0, 74.6, 0), (-24.0, 81.4, 2), (24.0, 81.4, 1)] {
        mooring(b, x, z, c);
    }
    gondola(b, -16.0, 75.7, PI * 0.5 + 0.05, 3);
    gondola(b, 16.6, 75.7, -PI * 0.5 + 0.04, 0);
    gondola(b, 32.0, 80.6, PI * 0.5, 1);
    gondola(b, -38.4, 76.4, 1.4, 2);
    // Whoever looks under the last arch of the Grand Canal.
    b.item(Pickup::Secret, vec3(-44.8, BED + 0.8, 79.6));
    b.item(Pickup::Medkit, vec3(24.4, 0.6, 72.4));
    b.gems(vec3(-22.0, 0.0, 69.6), vec3(-14.0, 0.0, 69.6), 4, 0.0);
    b.gems(vec3(14.0, 0.0, 44.0), vec3(20.0, 0.0, 44.0), 4, 0.0);

    b.sentry(SpawnKind::Thug, vec3(-8.0, 0.0, 47.0), 2, Watch::Round(vec3(-11.6, 0.0, 47.0), vec3(1.0, 0.0, 46.6)));
    b.sentry(SpawnKind::Gunner, vec3(12.0, 0.0, 51.4), 2, Watch::Post(vec3(8.0, 0.0, 42.0), vec3(20.0, 0.0, 44.0)));
    b.sentry(SpawnKind::Hound, vec3(1.0, 0.0, 57.6), 2, Watch::Round(vec3(1.0, 0.0, 58.0), vec3(-10.6, 0.0, 58.4)));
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
    let town = Aabb::new(vec3(-60.0, -4.0, -20.0), vec3(60.0, 30.0, 90.0));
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
        b.buf(Mat::Wood, at).tube(&[f.p(vec3(x, 0.0, z)), f.p(vec3(x, 2.5, z))], 0.06, 0.06, 6);
    }
    b.show_at(Mat::Wood, Frame3 { at: f.p(Vec3::Y * 0.5), ..f }, vec3(1.45, 0.5, 0.6), vec3(1.0, 0.82, 0.68));
    b.hull_at(Frame3 { at: f.p(Vec3::Y * 0.5), ..f }, vec3(1.5, 0.52, 0.66), Surface::Wood);
    let out = f.rot * Vec3::Z;
    awning(b, f.p(vec3(0.0, 2.75, 0.0)), out, 3.4, colour);
    awning(b, f.p(vec3(0.0, 2.75, 0.0)), -out, 3.4, colour);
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

/// Warehouse with the canal in its cellar. In through the loading hatch, over the water on two bars.
fn store(b: &mut Builder) {
    let (x0, x1, z0, z1, top) = (-45.0, -27.0, 43.0, 63.0, 10.0);
    let tint = PAINT[7];
    let (a, c) = (51.4, 54.6);
    let m = Mat::Plaster;
    wall(b, m, tint, vec3(x1, DEEP, z0 - 1.0), vec3(x1 + 1.0, top, z1 + 1.0), &[(a, c, EAST - 0.05, 7.2)]);
    wall(b, m, tint, vec3(x0 - 1.0, DEEP, z0 - 1.0), vec3(x0, top, z1 + 1.0), &[]);
    wall(b, m, tint, vec3(x0, DEEP, z0 - 1.0), vec3(x1, top, z0), &[]);
    wall(b, m, tint, vec3(x0, DEEP, z1), vec3(x1, top, z1 + 1.0), &[]);
    roof(b, vec2(x0 - 1.0, z0 - 1.0), vec2(x1 + 1.0, z1 + 1.0), top, 0.45, 0.4);
    b.hull(vec3(x0, top, z0), vec3(x1, top + 0.4, z1), Surface::Wood);
    // The hatch, its hoist, and what has been left under it.
    let face = x1 + 1.0;
    b.show(Mat::Stone, vec3(face - 0.1, DEEP, z0 - 0.98), vec3(face + 0.05, 0.7, z1 + 0.98));
    for (z, w) in [(a - 0.2, 0.2), (c + 0.2, 0.2)] {
        b.show(Mat::Stone, vec3(face - 0.1, EAST - 0.1, z - w - 0.03), vec3(face + 0.09, 7.5, z + w + 0.03));
    }
    b.show(Mat::Stone, vec3(face - 0.1, 7.17, a - 0.38), vec3(face + 0.11, 7.62, c + 0.38));
    b.show_tinted(Mat::Wood, vec3(face - 0.2, 8.1, 52.85), vec3(face + 2.0, 8.4, 53.15), vec3(0.7, 0.54, 0.46));
    b.buf(Mat::Cloth, vec3(face, 7.0, 53.0)).tube(&[vec3(face + 1.8, 8.1, 53.0), vec3(face + 1.8, 5.6, 53.0)], 0.03, 0.03, 5);
    let sill = face + 0.12;
    b.solid(Mat::Stone, vec3(x1 - 0.02, EAST - 0.26, a), vec3(sill, EAST, c));
    b.level.ledges.push(crate::world::Ledge { a: vec3(sill, EAST, 54.1), b: vec3(sill, EAST, 51.9), normal: E, top: true, slippery: false, col: None });
    pane(b, vec3(face + 0.05 + PROUD, 0.0, 47.0), E, 3.0, Pane::Door);
    pane(b, vec3(face + 0.05 + PROUD, 0.0, 59.6), E, 2.4, Pane::Door);
    for z in [44.8, 48.4, 57.4, 61.0] {
        pane(b, vec3(face + PROUD * 1.6, 5.4, z), E, 1.8, Pane::Shut);
    }
    wall_lamp(b, vec3(face, 5.0, 50.6), E);
    crate_box(b, vec3(face + 0.07, 0.0, 52.1), vec3(face + 1.5, 1.25, 53.9));
    crate_box(b, vec3(face + 1.52, 0.0, 52.2), vec3(face + 3.9, 0.55, 53.8));
    let half = 0.5 * (face + 0.07 + face + 1.5);
    b.go(Move::Walk, vec3(-9.0, 0.0, 41.4));
    b.go(Move::Walk, vec3(-11.6, 0.0, 50.0));
    b.go(Move::Walk, vec3(-21.2, 0.0, 53.0));
    b.go(Move::Jump, vec3(face + 2.6, 0.55, 53.0));
    b.go(Move::Jump, vec3(half, 1.25, 53.0));
    b.go(Move::Grab, vec3(sill, EAST, 53.0));
    b.go(Move::Mantle, vec3(face - 0.35, EAST, 53.0));

    b.area = Area::Store;
    let stone = Mat::StoneDeep;
    b.solid(stone, vec3(x0, DEEP, z0), vec3(x1, CELLAR, z1));
    let y = CELLAR + 0.42;
    let q = [vec3(x0, y, z1), vec3(x1, y, z1), vec3(x1, y, z0), vec3(x0, y, z0)];
    b.buf(Mat::Water, vec3(-36.0, y, 53.0)).quad(q, Vec3::Y, [[0.9, 0.0]; 4], [1.0; 4]);
    let (ea, wa) = (-31.0, -40.8);
    planks(b, vec3(ea, EAST - 0.4, z0), vec3(x1, EAST, z1));
    planks(b, vec3(x0, WEST - 0.4, z0), vec3(wa, WEST, z1));
    for z in [44.0, 49.6, 56.4, 62.0] {
        post(b, vec3(ea + 0.3, CELLAR - 0.1, z), EAST - 0.38);
        post(b, vec3(wa - 0.3, CELLAR - 0.1, z), WEST - 0.38);
        // Trusses of the roof.
        b.show_tinted(Mat::Wood, vec3(x0, 9.2, z - 0.16), vec3(x1, 9.55, z + 0.16), vec3(0.66, 0.52, 0.46));
    }
    let line = 59.0;
    for (x, h) in [(-34.1, EAST + 2.6), (-37.3, EAST + 2.75)] {
        for s in [-2.4, 2.4] {
            post(b, vec3(x, CELLAR - 0.1, line + s), 9.3);
        }
        b.pole(vec3(x, h, line - 2.2), vec3(x, h, line + 2.2));
    }
    // Out of the water again.
    ladder(b, vec3(ea, CELLAR, 46.0), W, EAST - CELLAR);
    let zone = Aabb::new(vec3(-31.0, EAST - 1.0, 49.0), vec3(-27.2, EAST + 3.0, 56.0));
    b.checkpoint_after(vec3(-29.0, EAST, 53.0), 0.0, zone, None);
    b.near(vec3(-29.0, EAST, 53.0), 2.4, Action::Say("say.harbour_store"));
    winch(b, vec3(-43.0, WEST, 50.0), N, Flag::StoreChain, None);
    for (x, y, z) in [(-29.0, EAST, 48.0), (-28.0, EAST, 61.8), (-44.2, WEST, 60.6), (-44.2, WEST, 46.2)] {
        b.candles(vec3(x, y, z), x);
    }
    for (p, n) in [(vec3(-36.0, 5.0, z0), N), (vec3(-39.0, 5.0, z1), S), (vec3(-33.0, 5.0, z1), S), (vec3(x0, 6.6, 55.0), E)] {
        wall_lamp(b, p, n);
        b.level.lamps.push(PointLight { pos: p + n * 1.6, color: LAMP * 0.7, radius: 10.0 });
    }
    for (name, x, y, z, yaw, s) in [("crate", -28.0, EAST, 44.4, 0.2, 1.0), ("barrel", -28.2, EAST, 46.2, 0.0, 0.62), ("trunk", -28.0, EAST, 57.4, 1.6, 1.0), ("crate", -44.0, WEST, 44.4, 0.3, 1.0), ("barrel", -42.6, WEST, 62.0, 0.0, 0.62), ("barrel", -39.0, CELLAR, 61.6, 0.0, 0.62), ("box", -42.0, CELLAR, 47.6, 0.2, 1.0), ("crate", -36.4, CELLAR, 44.8, 0.5, 1.0)] {
        goods(b, name, vec3(x, y, z), yaw, s);
    }
    b.item(Pickup::Secret, vec3(-43.8, CELLAR + 0.8, 44.6));
    b.item(Pickup::Medkit, vec3(-44.0, WEST + 0.6, 57.0));
    b.gems(vec3(-29.0, EAST, 55.0), vec3(-29.0, EAST, 58.2), 3, 0.0);
    b.gems(vec3(-43.0, WEST, 55.6), vec3(-43.0, WEST, 52.8), 3, 0.0);
    for p in [vec3(-29.0, EAST, 53.0), vec3(-29.2, EAST, line), vec3(-31.0 + 0.4, EAST, line)] {
        b.go(Move::Walk, p);
    }
    b.go(Move::Pole, vec3(-34.1, EAST + 2.6, line));
    b.go(Move::Pole, vec3(-37.3, EAST + 2.75, line));
    b.go(Move::Pole, vec3(-41.6, WEST, line));
    b.go(Move::Walk, vec3(-43.0, WEST, 56.0));
    b.go(Move::Walk, vec3(-43.0, WEST, 51.2));
    b.area = Area::Town;
}

/// The bell tower, seen from everywhere. Its floors are open on alternate sides: whoever falls lands one floor lower.
fn tower(b: &mut Builder) {
    let (x0, x1, z0, z1) = (11.0, 19.0, 55.0, 63.0);
    let m = Mat::Plaster;
    b.start_route(vec3(0.0, 0.0, 50.0));
    let zone = Aabb::new(vec3(11.6, -1.0, 49.0), vec3(18.4, 3.0, 53.8));
    b.checkpoint_after(vec3(15.0, 0.0, 51.0), 0.0, zone, None);
    let open = [(12.2, 14.6, TOP + 1.3, 22.2), (15.4, 17.8, TOP + 1.3, 22.2)];
    let side = open.map(|(a, c, l, h)| (a + 44.0, c + 44.0, l, h));
    // The door is below the arches: two walls, one on top of the other.
    let split = TOP;
    for (lo, hi, holes) in [
        (vec3(x0 - 1.0, -0.5, z0 - 1.0), vec3(x1 + 1.0, split, z0), &[(13.7, 16.3, 0.0, 3.3)][..]),
        (vec3(x0 - 1.0, -0.5, z1), vec3(x1 + 1.0, split, z1 + 1.0), &[]),
        (vec3(x0 - 1.0, -0.5, z0), vec3(x0, split, z1), &[]),
        (vec3(x1, -0.5, z0), vec3(x1 + 1.0, split, z1), &[]),
    ] {
        wall(b, m, BRICK, lo, hi, holes);
    }
    let pale = vec3(0.98, 0.93, 0.86);
    wall(b, m, pale, vec3(x0 - 1.0, split, z0 - 1.0), vec3(x1 + 1.0, 23.4, z0), &open);
    wall(b, m, pale, vec3(x0 - 1.0, split, z1), vec3(x1 + 1.0, 23.4, z1 + 1.0), &open);
    wall(b, m, pale, vec3(x0 - 1.0, split, z0), vec3(x0, 23.4, z1), &side);
    wall(b, m, pale, vec3(x1, split, z0), vec3(x1 + 1.0, 23.4, z1), &side);
    roof(b, vec2(x0 - 1.0, z0 - 1.0), vec2(x1 + 1.0, z1 + 1.0), 23.4, 0.35, 1.75);
    b.hull(vec3(x0, 23.4, z0), vec3(x1, 23.8, z1), Surface::Wood);
    let tip = vec3(15.0, 23.4 + 5.35 * 1.75, 59.0);
    b.buf(Mat::Gold, tip).lathe(Frame3::at(tip), &[(0.2, -0.2), (0.12, 0.5), (0.4, 0.9), (0.4, 1.1), (0.08, 1.5), (0.0, 3.0)], 12, true);
    // Pilasters, belts and the clock over the door.
    let c = vec3(15.0, 0.0, 59.0);
    for n in [N, S, E, W] {
        let along = Vec3::Y.cross(n);
        for s in [-4.4, 4.4] {
            let p = c + n * 5.0 + along * s;
            let e = (along.abs() * 0.5 + n.abs() * 0.12).with_y(0.0);
            b.show_tinted(m, p - e - Vec3::Y * 0.1, p + e + Vec3::Y * (split - 0.2), BRICK * 1.06);
        }
        for (y, h, out) in [(split - 0.25, 0.5, 0.3), (23.0, 0.42, 0.26), (9.0, 0.3, 0.18)] {
            let p = c + n * 5.0;
            let e = (along.abs() * (5.0 - 0.01) + n.abs() * out).with_y(0.0);
            b.show(Mat::Stone, p - e + Vec3::Y * y, p + e + Vec3::Y * (y + h));
        }
        for y in [6.0, 12.4] {
            pane(b, c + n * (5.0 + PROUD * 1.6) + Vec3::Y * (y - 0.4), n, 1.3, Pane::Gothic);
        }
    }
    for x in [13.43, 16.57] {
        b.show(Mat::Stone, vec3(x - 0.3, -0.05, z0 - 1.14), vec3(x + 0.3, 3.4, z0 - 0.9));
    }
    b.show(Mat::Stone, vec3(12.9, 3.27, z0 - 1.2), vec3(17.1, 3.85, z0 - 0.9));
    wall_lamp(b, vec3(12.2, 2.6, z0 - 1.0), S);
    wall_lamp(b, vec3(17.8, 2.6, z0 - 1.0), S);

    b.area = Area::Tower;
    let [f1, f2, f3] = FLOORS;
    b.show(Mat::PavingDeep, vec3(x0, -0.1, z0 - 0.9), vec3(x1, PROUD, z1));
    planks(b, vec3(x0, f1 - 0.4, 58.5), vec3(x1, f1, z1));
    planks(b, vec3(x0, f2 - 0.4, z0), vec3(x1, f2, 59.5));
    planks(b, vec3(x0, f3 - 0.4, 58.5), vec3(x1, f3, z1));
    planks(b, vec3(x0, TOP - 0.4, z0), vec3(x1, TOP, 61.0));
    for (y, from) in [(2.55, 0.0), (f2 + 2.55, f2)] {
        beam(b, vec3(x0, y, 58.5), vec3(x1, y, 58.5), S);
        let top = if from == 0.0 { f1 } else { f3 };
        b.level.ledges.push(crate::world::Ledge { a: vec3(x0, top, 58.5), b: vec3(x1, top, 58.5), normal: S, top: true, slippery: false, col: None });
    }
    ladder(b, vec3(13.0, f1, 59.5), N, f2 - f1);
    ladder(b, vec3(13.0, f3, 61.0), N, TOP - f3);
    for (p, n) in [(vec3(x1, 2.4, 57.0), W), (vec3(x0, f1 + 2.2, 61.4), E), (vec3(x1, f2 + 2.2, 57.0), W), (vec3(x0, f3 + 2.2, 59.8), E)] {
        wall_lamp(b, p, n);
        b.level.lamps.push(PointLight { pos: p + n * 1.8, color: LAMP * 0.7, radius: 8.0 });
    }
    for (name, x, y, z, yaw, s) in [("barrel", 18.2, 0.0, 62.0, 0.0, 0.62), ("crate", 12.0, 0.0, 62.0, 0.2, 1.0), ("table", 17.2, f1, 62.2, 0.0, 0.8), ("stool", 15.8, f1, 62.0, 0.0, 0.9), ("trunk", 18.0, f2, 55.8, 0.0, 0.9), ("crate", 18.2, f3, 62.2, 0.1, 0.9)] {
        goods(b, name, vec3(x, y, z), yaw, s);
    }
    b.item(Pickup::Medkit, vec3(12.0, f2 + 0.6, 56.0));
    b.gems(vec3(17.6, f1, 60.2), vec3(15.0, f1, 60.2), 3, 0.0);
    b.gems(vec3(12.4, f3, 59.8), vec3(15.0, f3, 59.8), 3, 0.0);

    b.area = Area::Town;
    // The bell hangs from two beams.
    let bell = vec3(15.0, 20.0, 58.4);
    b.buf(Mat::Gold, bell).lathe(Frame3::at(bell), &[(0.74, 0.02), (0.88, 0.0), (0.84, 0.14), (0.6, 0.5), (0.48, 1.0), (0.36, 1.28), (0.0, 1.36)], 24, true);
    b.buf(Mat::Rune, bell).lathe(Frame3::at(bell + Vec3::Y * 0.03), &[(0.0, 0.0), (0.76, 0.0)], 24, true);
    b.show_tinted(Mat::Wood, vec3(x0, 21.3, 58.2), vec3(x1, 21.6, 58.6), vec3(0.7, 0.55, 0.48));
    b.hull(bell - vec3(0.7, 0.0, 0.7), bell + vec3(0.7, 1.4, 0.7), Surface::Metal);
    winch(b, vec3(16.5, TOP, 57.0), W, Flag::TowerChain, None);
    let zone = Aabb::new(vec3(x0, TOP - 0.5, z0), vec3(x1, TOP + 2.0, 61.0));
    b.checkpoint_after(vec3(12.6, TOP, 57.0), PI * 0.5, zone, None);
    b.trigger(zone, Action::Say("say.harbour_tower"));
    for p in [vec3(10.0, 0.0, 50.6), vec3(15.0, 0.0, 51.0), vec3(15.0, 0.0, 57.2)] {
        b.go(Move::Walk, p);
    }
    b.go(Move::Grab, vec3(15.0, 2.55, 58.5));
    b.go(Move::Hop, vec3(15.0, f1, 58.5));
    b.go(Move::Mantle, vec3(15.0, f1, 58.95));
    b.go(Move::Walk, vec3(14.6, f1, 60.4));
    b.go(Move::Walk, vec3(13.0, f1, 60.4));
    b.go(Move::Vines, vec3(13.0, f2, 59.5));
    b.go(Move::Mantle, vec3(13.0, f2, 59.0));
    b.go(Move::Walk, vec3(15.4, f2, 57.2));
    b.go(Move::Grab, vec3(15.4, f2 + 2.55, 58.5));
    b.go(Move::Hop, vec3(15.4, f3, 58.5));
    b.go(Move::Mantle, vec3(15.4, f3, 58.95));
    b.go(Move::Walk, vec3(15.0, f3, 61.9));
    b.go(Move::Walk, vec3(13.0, f3, 61.9));
    b.go(Move::Vines, vec3(13.0, TOP, 61.0));
    b.go(Move::Mantle, vec3(13.0, TOP, 60.5));
    b.go(Move::Walk, vec3(12.8, TOP, 57.4));
    b.go(Move::Walk, vec3(15.3, TOP, 57.0));
}

/// Garden of whoever founded the city, with two blocks for two plates, as in the temples.
fn garden(b: &mut Builder) {
    let zone = Aabb::new(vec3(27.4, -1.0, 49.4), vec3(29.6, 3.0, 56.6));
    b.checkpoint_after(vec3(28.6, 0.0, 53.0), PI * 0.5, zone, None);
    b.near(vec3(29.4, 0.0, 53.0), 2.0, Action::Say("say.harbour_garden"));
    b.area = Area::Town;
    wall(b, Mat::Plaster, vec3(0.94, 0.72, 0.6), vec3(26.08, -0.5, 40.0), vec3(27.0, HEDGE - 0.05, 66.0), &[(51.3, 54.7, 0.0, 3.4)]);
    b.solid(Mat::Stone, vec3(25.95, HEDGE - 0.2, 40.02), vec3(27.12, HEDGE, 65.98));
    for z in [51.0, 55.0] {
        b.solid(Mat::Stone, vec3(25.75, -0.1, z - 0.35), vec3(27.25, 3.9, z + 0.35));
    }
    b.show(Mat::Stone, vec3(25.7, 3.37, 50.5), vec3(27.3, 3.94, 55.5));
    terrain::hanging_vines(b, vec3(25.95, HEDGE, 42.0), vec3(25.95, HEDGE, 49.0), W, 1.6, 720);
    terrain::hanging_vines(b, vec3(25.95, HEDGE, 57.0), vec3(25.95, HEDGE, 64.0), W, 1.4, 721);
    wall_lamp(b, vec3(26.0, 2.6, 50.0), W);
    wall_lamp(b, vec3(26.0, 2.6, 56.0), W);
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
    g.bevel_box(f, half - vec3(0.0, 0.01, 0.1), 0.01);
    let g = buf(&mut m, Mat::Cloth);
    g.tint = IRON;
    for y in [-0.78, 0.0, 0.78] {
        g.bevel_box(Frame3 { at: f.p(vec3(0.0, y * half.y, 0.0)), ..f }, vec3(half.x, 0.12, 0.14), 0.02);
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
    bridge(b, vec3(0.0, 0.0, 71.0), vec3(0.0, 0.0, 85.0), 5.0, 1.6);
    let tint = BRICK * 1.04;
    let (z0, z1, top) = (88.0, 90.0, 9.4);
    wall(b, Mat::Plaster, tint, vec3(-30.0, -0.5, z0), vec3(30.0, top, z1), &[(-2.6, 2.6, 0.0, 5.8)]);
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
        let c = vec2(s * 5.6, 89.0);
        b.show_tinted(Mat::Plaster, vec3(c.x - 2.2, -0.5, c.y - 2.2), vec3(c.x + 2.2, 14.0, c.y + 2.2), tint);
        b.hull(vec3(c.x - 2.2, -0.5, c.y - 2.2), vec3(c.x + 2.2, 14.0, c.y + 2.2), Surface::Stone);
        b.show(Mat::Stone, vec3(c.x - 2.3, -0.4, c.y - 2.3), vec3(c.x + 2.3, 1.0, c.y + 2.3));
        b.show(Mat::Stone, vec3(c.x - 2.4, 13.4, c.y - 2.4), vec3(c.x + 2.4, 13.9, c.y + 2.4));
        roof(b, c - 2.2, c + 2.2, 14.0, 0.45, 1.1);
        for y in [6.2, 9.8] {
            pane(b, vec3(c.x, y, c.y - 2.2 - PROUD * 1.6), S, 1.3, Pane::GothicLit);
        }
        wall_lamp(b, vec3(s * 3.7, 2.8, 86.8), S);
        lamp_post(b, vec3(s * 12.0, 0.0, 83.0));
        lamp_post(b, vec3(s * 24.0, 0.0, 83.0));
        b.banner(vec3(s * 5.6, 5.9, 86.8), S, 1.5, 3.4);
    }
    b.show_tinted(Mat::Plaster, vec3(-3.5, 5.74, 87.4), vec3(3.5, 12.4, 90.6), tint);
    b.hull(vec3(-3.5, 5.8, 87.4), vec3(3.5, 12.4, 90.6), Surface::Stone);
    roof(b, vec2(-3.5, 87.4), vec2(3.5, 90.6), 12.4, 0.3, 0.8);
    b.show(Mat::Stone, vec3(-3.45, 5.7, 87.25), vec3(3.45, 6.3, 87.5));
    b.show(Mat::Stone, vec3(-3.45, 8.7, 87.25), vec3(3.45, 9.0, 87.5));
    for (x, flag) in [(-2.0, Flag::StoreChain), (0.0, Flag::TowerChain), (2.0, Flag::GardenChain)] {
        let at = vec3(x, 7.5, 86.9);
        b.buf(Mat::Wood, at).tube(&[at + Vec3::Y * 0.7, at + vec3(0.0, 0.95, 0.5)], 0.05, 0.05, 6);
        beacon(b, at, 0.42, flag);
    }
    // It goes up into the house over it.
    wooden_gate(b, vec3(0.0, 0.0, 89.0), 5.4, 5.9, false, Vec3::Y * 5.85, Flag::ArsenalOpen);
    b.near(vec3(0.0, 0.0, 85.0), 2.6, Action::Say("say.harbour_gate"));
    for (name, x, z, yaw, s) in [("crate", 17.0, 83.4, 0.2, 1.0), ("barrel", -18.4, 83.2, 0.0, 0.6), ("barrel", -19.8, 83.6, 0.7, 0.6)] {
        goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    b.item(Pickup::Medkit, vec3(-28.6, 0.6, 84.6));
    b.gems(vec3(-27.0, 0.0, 85.0), vec3(-22.0, 0.0, 85.0), 3, 0.0);
    b.start_route(vec3(15.0, 0.0, 48.0));
    for p in [vec3(2.0, 0.0, 50.0), vec3(0.0, 0.0, 56.0), vec3(0.0, 0.0, 70.4), vec3(0.0, 0.0, 85.4), vec3(0.0, 0.0, 87.0)] {
        b.go(Move::Walk, p);
    }
    let zone = Aabb::new(vec3(-14.0, -1.0, 83.0), vec3(14.0, 4.0, 87.9));
    b.checkpoint_after(vec3(3.4, 0.0, 85.0), 0.0, zone, Some(Flag::ArsenalOpen));
}

/// Behind the gate: the wharf, the ship, and who else is waiting for it.
fn wharf(b: &mut Builder) {
    b.checkpoint_after(vec3(0.0, 0.0, 92.0), 0.0, Aabb::new(vec3(-3.0, -1.0, 90.4), vec3(3.0, 4.0, 93.4)), None);
    b.near(vec3(0.0, 0.0, 92.0), 2.4, Action::Say("say.harbour_wharf"));
    use Side::*;
    for (s, paint) in [(-1.0f32, 5), (1.0, 7)] {
        for (z0, z1, h) in [(90.0, 108.0, 9.4), (108.0, 129.0, 10.6)] {
            let (a, c) = (s * if z0 > 100.0 { 24.1 } else { 24.0 }, s * 40.0);
            let front = if z1 > 110.0 { Canal } else { Street };
            house(b, (a.min(c), a.max(c)), (z0, z1), h, paint + (z0 > 100.0) as usize, &[(-E * s, front), (N, Canal)]);
        }
        house(b, (if s < 0.0 { -64.0 } else { 40.0 }, if s < 0.0 { -40.0 } else { 64.0 }), (96.0, 129.0), 17.0, paint + 2, &[(-E * s, Canal), (N, Canal)]);
    }
    // Breakwater with the lock, and its two lights.
    let (z0, z1, top) = (126.0, 129.0, 2.0);
    for (x0, x1) in [(-24.1, 7.0), (19.0, 24.1)] {
        b.solid(Mat::Stone, vec3(x0, DEEP, z0), vec3(x1, top, z1));
    }
    for (x, flip) in [(7.0, 1.0), (19.0, -1.0f32)] {
        let c = vec3(x, 0.0, 127.5);
        let f = Frame3::at(c);
        b.buf(Mat::Stone, c).lathe(f, &[(1.7, DEEP), (1.7, 2.6), (1.9, 2.7), (1.9, 3.0), (1.0, 3.0), (0.8, 6.4), (1.2, 6.5), (1.2, 6.8), (0.0, 6.8)], 16, false);
        b.buf(Mat::Ember, c).lathe(f, &[(0.62, 6.8), (0.62, 8.0)], 10, true);
        b.buf(Mat::Tiles, c).lathe(f, &[(1.1, 8.0), (0.5, 8.7), (0.0, 9.4)], 12, true);
        b.level.lamps.push(PointLight { pos: c + Vec3::Y * 7.4, color: LAMP * 2.0, radius: 14.0 });
        round_hull(b, c + Vec3::Y * DEEP, 1.72, 6.8 - DEEP);
        // Leaf of the lock.
        let leaf = Frame3::yaw(vec3(x + flip * 3.4, -0.3, 127.3), PI * 0.5);
        b.show_at(Mat::Wood, leaf, vec3(0.24, 2.3, 2.62), vec3(0.72, 0.58, 0.5));
        b.hull_at(leaf, vec3(0.24, 2.3, 2.66), Surface::Wood);
        for y in [-1.0, 0.4, 1.7] {
            b.show_at(Mat::Wood, Frame3 { at: leaf.at + Vec3::Y * y, ..leaf }, vec3(0.32, 0.12, 2.6), vec3(0.6, 0.48, 0.42));
        }
    }
    town::ship(b, SHIP, DECK);
    // Gangway.
    let (from, to) = (vec3(town::GANGWAY, 0.0, 105.8), vec3(town::GANGWAY, DECK, 111.35));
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
    for (x, z, w, h) in [(-7.0, 98.0, 1.4, 1.4), (-7.0, 99.45, 1.4, 1.1), (8.0, 101.6, 1.6, 1.4), (-13.6, 94.6, 1.5, 1.5), (15.0, 95.0, 1.6, 1.3), (-2.4, 103.2, 1.4, 1.2)] {
        crate_box(b, vec3(x - w * 0.5, 0.0, z - 0.7), vec3(x + w * 0.5, h, z + 0.7));
    }
    for (name, x, z, yaw, s) in [("barrel", 9.8, 101.4, 0.0, 0.62), ("barrel", -15.4, 94.4, 0.0, 0.62), ("barrel", 16.8, 95.2, 0.4, 0.62), ("trunk", 13.4, 105.6, 0.4, 1.0), ("box", -20.6, 105.0, 0.3, 1.0)] {
        goods(b, name, vec3(x, 0.0, z), yaw, s);
    }
    for (x, z) in [(-12.0, 106.4), (12.0, 106.4), (-21.0, 97.0), (21.0, 97.0)] {
        lamp_post(b, vec3(x, 0.0, z));
    }
    for (x, z, c) in [(-8.6, 108.6, 1), (17.0, 108.6, 1), (-20.0, 108.6, 0)] {
        mooring(b, x, z, c);
    }
    gondola(b, -16.0, 110.4, PI * 0.5, 2);
    crane(b, vec3(-17.6, 0.0, 103.0));

    // Who guards the wharf can be taken one by one. Their captain comes when she gets near the ship.
    b.sentry(SpawnKind::Thug, vec3(-10.0, 0.0, 101.4), 30, Watch::Round(vec3(-10.4, 0.0, 101.8), vec3(4.6, 0.0, 99.0)));
    b.sentry(SpawnKind::Thug, vec3(17.0, 0.0, 98.0), 30, Watch::Round(vec3(18.0, 0.0, 98.0), vec3(12.0, 0.0, 104.4)));
    b.sentry(SpawnKind::Gunner, vec3(2.8, 0.0, 104.6), 30, Watch::Post(vec3(-6.0, 0.0, 94.0), vec3(12.0, 0.0, 94.0)));
    b.trigger(Aabb::new(vec3(-24.0, -3.0, 87.0), vec3(24.0, 8.0, 126.0)), Action::Wake(30));
    let fight = Aabb::new(vec3(-24.0, -3.0, 99.6), vec3(24.0, 8.0, 126.0));
    b.level.encounters.push(Encounter { zone: fight, waves: vec![31], seals: None, won: Flag::WharfWon });
    for (kind, x, z) in [(SpawnKind::Captain, 22.6, 100.0), (SpawnKind::Hound, 21.6, 102.0), (SpawnKind::Gunner, -22.6, 100.0)] {
        b.spawn(kind, vec3(x, 0.0, z), PI, 31);
    }
    b.level.boss = (vec3(0.0, 0.0, 101.0), 12.0);
    b.trigger_after(fight, Action::Say("say.harbour_captain"), None);
    let all = Aabb::new(vec3(-24.0, -3.0, 90.0), vec3(24.0, 8.0, 126.0));
    b.item(Pickup::Medkit, vec3(-22.6, 0.6, 92.0));
    b.item(Pickup::Medkit, vec3(22.6, 0.6, 92.0));
    b.gems(vec3(18.0, 0.0, 99.0), vec3(18.0, 0.0, 104.0), 4, 0.0);
    for p in [vec3(0.0, 0.0, 92.0), vec3(1.0, 0.0, 99.0), vec3(town::GANGWAY, 0.0, 105.0), vec3(town::GANGWAY, DECK, 112.0), vec3(1.6, DECK, 114.6), vec3(3.4, DECK, 114.6)] {
        b.go(Move::Walk, p);
    }
    b.checkpoint_after(vec3(0.0, 0.0, 97.4), 0.0, Aabb::new(vec3(-24.0, -3.0, 95.0), vec3(24.0, 8.0, 126.0)), Some(Flag::WharfWon));
    b.trigger_after(all, Action::Say("say.harbour_won"), Some(Flag::WharfWon));
    b.trigger_after(Aabb::new(vec3(-8.0, DECK - 0.4, 111.0), vec3(12.0, 6.0, 118.4)), Action::Say("say.harbour_deck"), Some(Flag::WharfWon));
    // Chart table between the masts.
    let table = vec3(5.6, DECK, 114.6);
    b.prop("table", table, PI * 0.5, 0.9);
    b.level.lamps.push(PointLight { pos: table + Vec3::Y * 2.0, color: LAMP * 0.8, radius: 6.0 });
    b.usable(UseKind::Relic, table - Vec3::X, W, false);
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
    ground(b, vec2(-240.0, -200.0), vec2(240.0, -40.0));
    ground(b, vec2(-240.0, -40.0), vec2(-62.0, 129.0));
    ground(b, vec2(64.0, -40.0), vec2(240.0, 129.0));
    ground(b, vec2(-62.0, -40.0), vec2(-30.0, 14.0));
    ground(b, vec2(-62.0, 14.0), vec2(-44.0, 34.0));
    ground(b, vec2(42.0, -40.0), vec2(64.0, 14.0));
    ground(b, vec2(40.0, -40.0), vec2(42.0, -24.0));
    ground(b, vec2(62.0, 14.0), vec2(64.0, 34.0));
    water(b, vec2(-240.0, 129.0), vec2(240.0, 249.0), 3.0);
    // Farther out it takes fewer pieces.
    for (i, j) in (-3..3).flat_map(|i| (0..4).map(move |j| (i, j))) {
        let (x, z) = (i as f32 * 160.0, 249.0 + j as f32 * 120.0);
        let q = [vec3(x, WATER, z + 120.0), vec3(x + 160.0, WATER, z + 120.0), vec3(x + 160.0, WATER, z), vec3(x, WATER, z)];
        b.buf(Mat::Water, vec3(x + 80.0, WATER, z + 60.0)).quad(q, Vec3::Y, [[3.0, 0.0]; 4], [1.0; 4]);
    }
    for (i, j) in (-13..13).flat_map(|i| (-12..8).map(move |j| (i, j))) {
        let h = |s: i32| terrain::hash(i, j, s);
        let c = vec2(i as f32 + 0.5, j as f32 + 0.5) * 16.0 + vec2(h(1) - 0.5, h(2) - 0.5) * 4.0;
        // Not where the city itself stands, and fewer of them far away.
        if (-74.0..74.0).contains(&c.x) && c.y > -50.0 || c.y > 118.0 || h(3) < 0.12 {
            continue;
        }
        town::far_house(b, c, vec2(5.6 + h(4) * 1.8, 5.6 + h(5) * 1.8), 8.0 + h(6) * 7.0, (h(7) * 8.0) as usize);
    }
    for (x, z, r) in [(-92.0, 52.0, 8.0), (96.0, 6.0, 7.0), (-40.0, -84.0, 9.0)] {
        town::far_house(b, vec2(x, z), Vec2::splat(r * 1.3), 19.0, 3);
        b.dome(vec3(x, 21.0, z), r, 4.0);
    }
    for (x, z, h) in [(86.0, 88.0, 30.0), (-84.0, 104.0, 26.0), (44.0, -78.0, 34.0)] {
        let c = vec2(x, z);
        b.show_tinted(Mat::Plaster, vec3(x - 2.6, 0.0, z - 2.6), vec3(x + 2.6, h, z + 2.6), BRICK);
        roof(b, c - 2.6, c + 2.6, h, 0.3, 2.2);
    }
    for (k, (x, z, r, h)) in [(-190.0, 560.0, 110.0, 96.0), (-50.0, 610.0, 130.0, 134.0), (80.0, 570.0, 90.0, 84.0), (190.0, 620.0, 130.0, 118.0)].into_iter().enumerate() {
        town::ice_peak(b, vec3(x, -6.0, z), r, h, 760 + k as i32);
    }
}
