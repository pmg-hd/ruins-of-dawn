//! The desert, the first land of her journey. The court that the sand has swallowed: an open yard with a hall on each side, a way over its walls and a sealed gate to the north. Nobody tells
//! the player what to do. Three suns open the gate, in any order: one beyond a floor that breaks, one behind a door that does not stay open,
//! and one on top of the walls.
use super::{
    abyss::round_pillar,
    build::{Aabb, Action, Area, BlockDef, Builder, Encounter, Flag, Gate, LeverDef, Mat, Model, Move, PROUD, PlateDef, Rules, SpikesDef, TileDef, buf},
    parts::AETHER,
    seals::{emblem, seal},
    shapes::{Buf, Frame3},
    sky,
    temple::{BLOCK_HALF, ceiling, hall_floor, pilaster, stone_gate},
};
use crate::{
    render::light::Room,
    types::*,
    world::{CameraHint, SpawnKind, UseKind, Watch, physics::Surface, terrain, terrain::Island},
};
use std::f32::consts::{PI, TAU};

pub(super) mod bloom;
pub(crate) use bloom::Bloom;
mod arbor;
mod clockwork;
pub(super) mod reliefs;
pub(super) use clockwork::seconds_left;

/// Half the width of the yard, and its length.
const W: f32 = 20.0;
const L: f32 = 44.0;
const WALL: f32 = 14.0;
/// Floor of the terrace where she arrives.
const PORCH: f32 = 3.2;
/// Middle of the doors on both sides.
const DOOR: f32 = 13.0;
const DOOR_SIZE: Vec2 = vec2(3.6, 4.4);
/// Sand at the bottom of the pits: a fall costs the climb back up to where the crossing starts.
pub const PIT: f32 = -2.5;
/// High places, in the order of the climb.
const ROOST: f32 = 5.4;
const WEST: f32 = 6.0;
const HIGH: f32 = 6.4;
const TOP: f32 = 11.9;
/// Hall of the great roots.
const ROOTS: (f32, f32) = (46.0, 84.0);
/// How far spikes come out.
pub const SPIKES: f32 = 0.95;
/// Seconds that the door of the clockwork stays open.
const CLOCK: f32 = 11.0;

// ---------- What depends on the place ----------
/// White sun and dust in the air.
fn desert() -> Environment {
    Environment {
        sun_dir: vec3(0.52, -0.62, 0.42),
        sun_color: vec3(1.0, 0.9, 0.68),
        ambient: vec3(0.7, 0.64, 0.68),
        sky_top: vec3(0.16, 0.42, 0.74),
        sky_horizon: vec3(0.99, 0.88, 0.7),
        fog_color: vec3(0.96, 0.82, 0.62),
        fog_density: 0.0034,
        chapter: crate::chapter::Chapter::Court,
        ..sky::outdoors()
    }
}
fn inside() -> Environment {
    let Environment { sky_top, sky_horizon, .. } = desert();
    Environment { sky_top, sky_horizon, sun_dir: vec3(0.3, -0.92, 0.25), chapter: crate::chapter::Chapter::Court, ..sky::temple() }
}
pub fn environment(p: Vec3) -> Environment {
    if p.z > super::wadi::START - 3.0 {
        let k = if in_cistern(p) { (p.x - 17.9) / 3.5 } else { 1.0 - (p.z - super::wadi::START + 3.0) / 5.0 }.clamp(0.0, 1.0);
        return sky::blend(&desert(), &inside(), k * k * (3.0 - 2.0 * k));
    }
    // The top of the walls is as wide as a street.
    let side = if p.y > 10.5 { 0.0 } else { (p.x.abs() - W - 0.5) / 4.0 };
    let k = side.max((p.z - L - 0.5) / 5.0).clamp(0.0, 1.0);
    sky::blend(&desert(), &inside(), k * k * (3.0 - 2.0 * k))
}
pub fn kill_height(_: Vec3) -> f32 {
    -9.0
}
/// From the hall of the roots nothing of the side halls is in sight, and the other way round.
pub fn sees_tiles(eye: Vec3) -> bool {
    eye.z < L
}
pub fn sees_clock(eye: Vec3) -> bool {
    eye.z < L
}
pub fn sees_roots(eye: Vec3) -> bool {
    (eye.x.abs() < W + 1.0 || eye.y > 10.0) && eye.z < 130.0
}
pub fn sees_wadi(eye: Vec3) -> bool {
    eye.z > L
}
/// Through its door, from the gorge beside it.
pub fn sees_cistern(eye: Vec3) -> bool {
    (86.0..125.0).contains(&eye.z)
}
fn in_cistern(p: Vec3) -> bool {
    p.x > 17.9 && p.z > super::wadi::START && p.z < 112.0 && p.y < 13.2
}
/// Whether something that is out of sight may still throw a shadow into it. The woods on top of the walls are too many for that, and no
/// shadow goes through the walls of a hall.
pub fn shades(area: Area, eye: Vec3) -> bool {
    let inside = if eye.z > super::wadi::START + 1.0 { in_cistern(eye) } else { eye.y < 10.0 && (eye.x.abs() > W + 1.0 || eye.z > L + 2.0) };
    area != Area::Vista && area.indoors() == inside
}
/// Rooms for the light. The halls at the sides come before the yard they belong to.
pub fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let (dim, dark, day) = (vec3(0.67, 0.75, 1.0), vec3(0.12, 0.16, 0.31), vec3(4.0, 4.0, 4.4));
    let hall = |lo: Vec3, hi: Vec3, ends: [Vec3; 2]| Room { sky: dark, ends, air: [dim, dark], ..room(true, lo, hi) };
    vec![
        room(false, vec3(-8.0, 0.0, -15.0), vec3(8.0, 16.0, 0.0)),
        hall(vec3(W + 1.0, -4.0, 2.0), vec3(66.0, 11.0, 24.0), [dim, dim]),
        hall(vec3(-52.0, -4.0, 2.0), vec3(-W - 1.0, 11.0, 24.0), [dim, dim]),
        Room { wings: Some(W + 1.0), ..room(false, vec3(-26.0, -2.0, 0.0), vec3(26.0, 20.0, L)) },
        hall(vec3(-15.5, -1.0, L), vec3(15.5, 16.0, ROOTS.1 + 0.6), [day * 0.3, day * 0.3]),
        hall(vec3(18.3, -7.0, 88.0), vec3(45.0, 14.0, 110.0), [dim, dim]),
        room(false, vec3(-17.0, -2.0, ROOTS.1 + 0.6), vec3(19.0, 18.0, 151.0)),
        room(false, vec3(-27.0, -2.0, 151.0), vec3(27.0, 30.0, 214.0)),
    ]
}

// ---------- The level ----------
pub fn build(b: &mut Builder) {
    b.level.rules = Rules {
        joins: vec![
            (vec![Flag::ClockSun], Flag::ClockRuns),
            (vec![Flag::TilesSun, Flag::ClockSun, Flag::HighSun], Flag::RootsOpen),
            (vec![Flag::HighFlow, Flag::DeepFlow], Flag::Flow),
        ],
        plates: Some((Flag::TilesOpen, Some(Flag::TilesOpen))),
        relic: Some(Flag::TreeWon),
        seed: Some((Flag::RootsWon, Flag::SeedTaken)),
        objective: "",
    };
    b.area = Area::Court;
    porch(b);
    yard(b);
    walls(b);
    block(b);
    climb(b);
    guards(b);
    b.area = Area::TileHall;
    tiles(b);
    b.area = Area::ClockHall;
    clock(b);
    b.area = Area::Court;
    great_gate(b);
    b.area = Area::RootHall;
    roots(b);
    super::wadi::build(b);
    surroundings(b);
}

/// Terrace behind the south wall. She drops down into the yard from here, and there is no way back.
fn porch(b: &mut Builder) {
    b.checkpoint(vec3(0.0, PORCH, -9.0), 0.0);
    b.start_route(vec3(0.0, PORCH, -9.0));
    b.floor(vec3(-5.0, PORCH - 1.4, -13.0), vec3(5.0, PORCH, 1.8));
    for s in [-1.0f32, 1.0] {
        b.solid(Mat::Stone, vec3(s * 5.5 - 0.5, 1.0, -13.0), vec3(s * 5.5 + 0.5, 11.0, -1.0));
        b.gold_band(vec3(s * 5.0, 7.4, -12.8), vec3(s * 5.0, 7.4, -1.1), vec3(-s, 0.0, 0.0), 0.4);
        b.fire_bowl(vec3(s * 3.6, PORCH, -2.0), 1.2, AETHER);
        b.guardian(vec3(s * 3.8, PORCH, -6.4), -s * PI * 0.5, 0.7);
    }
    // The way she came is gone.
    b.solid(Mat::Stone, vec3(-6.0, 1.0, -14.0), vec3(6.0, 11.0, -13.0));
    terrain::rock(b, vec3(-1.6, PORCH + 0.7, -12.2), vec3(2.4, 2.0, 1.4), 301);
    terrain::rock(b, vec3(1.9, PORCH + 0.4, -12.3), vec3(2.2, 1.5, 1.2), 302);
    b.near(vec3(0.0, PORCH, -9.0), 3.0, Action::Say("say.court_1"));
    b.near(vec3(0.0, PORCH, 0.6), 1.6, Action::Say("say.court_2"));
    b.go(Move::Walk, vec3(0.0, PORCH, 1.2));
    b.go(Move::Drop, vec3(0.0, 0.0, 3.4));
}

/// Paved ground with gardens that have outgrown their beds.
fn yard(b: &mut Builder) {
    let zone = Aabb::new(vec3(-W, -1.0, 2.2), vec3(W, 3.0, 35.2));
    b.checkpoint_after(vec3(0.0, 0.0, 5.0), 0.0, zone, None);
    b.floor(vec3(-W - 0.95, -1.0, -0.5), vec3(W + 0.95, 0.0, L + 0.5));
    // The gardens lie on top of it.
    b.footprints.pop();
    let bed = |discs: Vec<(Vec3, f32)>, seed: f32, thickets: Vec<(Vec2, f32)>| Island {
        discs,
        thickets,
        bumps: 0.05,
        depth: 0.7,
        sand: true,
        grass: 0.3,
        seed,
        ..Default::default()
    };
    let y = 0.14;
    let south = bed(vec![(vec3(9.5, y, 9.0), 6.4), (vec3(12.0, y, 14.0), 4.6)], 31.0, vec![(vec2(8.0, 8.4), 2.4), (vec2(11.6, 13.0), 2.1)]);
    let north = bed(vec![(vec3(-10.4, y, 35.9), 5.8), (vec3(-13.0, y, 39.0), 4.4)], 32.0, vec![(vec2(-8.8, 35.6), 2.3)]);
    let east = bed(vec![(vec3(9.6, y, 36.4), 5.4)], 33.0, vec![(vec2(8.4, 36.0), 2.2)]);
    b.grove(&south, &[(12.6, 6.6, 1.5), (14.4, 14.4, 1.0)], 0.0);
    b.grove(&north, &[(-13.4, 36.4, 1.7), (-10.2, 40.2, 1.0)], 0.0);
    b.grove(&east, &[(11.6, 38.4, 1.35)], 0.05);
    b.item(Pickup::Medkit, vec3(-13.0, y + 0.6, 40.8));
    b.gems(vec3(9.4, y, 5.4), vec3(13.4, y, 10.4), 4, 0.0);
    b.gems(vec3(-13.2, y, 32.4), vec3(-13.6, y, 34.8), 3, 0.0);
    // A round pool of light in the middle, the same sun as everywhere.
    let c = vec3(0.0, 0.0, 14.0);
    let f = Frame3::at(c);
    b.buf(Mat::Gold, c).lathe(f, &[(3.4, PROUD), (3.1, PROUD)], 40, false);
    b.buf(Mat::Gold, c).lathe(f, &[(1.2, PROUD), (0.0, PROUD)], 32, false);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        b.show_at(Mat::Gold, Frame3::yaw(c + vec3(a.sin(), 0.0, a.cos()) * 2.1, a), vec3(0.09, PROUD, 0.55), Vec3::ONE);
    }
    b.ruins(vec3(5.6, 0.0, 20.0), 1.3, 5, 311);
    b.ruins(vec3(3.6, 0.0, 33.0), 1.1, 4, 312);
    b.broken_column(vec3(6.4, 0.0, 27.6), 2.2, 0.5, 313);
    b.broken_column(vec3(-3.8, 0.0, 9.4), 3.2, 0.5, 314);
    b.broken_column(vec3(3.9, 0.0, 9.4), 1.4, 0.5, 315);
    b.crystals(vec3(17.6, 0.0, 3.2), 1.2, 316);
    for (isle, n) in [(south, 4), (north, 4), (east, 3)] {
        super::cliffs::finish_island(b, &isle, n);
    }
}

/// Wall along Z between `x`, open in the middle of `DOOR`.
fn door_wall(b: &mut Builder, x: (f32, f32), y: (f32, f32), z: (f32, f32)) {
    let (mat, half) = (b.stone(), DOOR_SIZE.x * 0.5);
    b.solid(mat, vec3(x.0, y.0, z.0), vec3(x.1, y.1, DOOR - half));
    b.solid(mat, vec3(x.0, y.0, DOOR + half), vec3(x.1, y.1, z.1));
    b.solid(mat, vec3(x.0, DOOR_SIZE.y, DOOR - half - 0.05), vec3(x.1, y.1, DOOR + half + 0.05));
    b.footprints.pop();
}
/// Slab with a sun that sinks into the floor, for a doorway in a wall along Z.
fn side_gate(b: &mut Builder, x: f32, open: Flag) {
    let half = vec3(0.24, DOOR_SIZE.y * 0.5 + 0.1, DOOR_SIZE.x * 0.5 + 0.1);
    let mut m = Model::new();
    buf(&mut m, Mat::Stone).bevel_box(Frame3::at(Vec3::ZERO), half, 0.06);
    for s in [-1.0, 1.0] {
        let g = buf(&mut m, Mat::Gold);
        for y in [-0.75, 0.72] {
            g.bevel_box(Frame3::at(vec3(s * half.x, y * half.y, 0.0)), vec3(0.05, 0.09, half.z * 0.94), 0.02);
        }
        let f = Frame3 { at: Vec3::X * s * half.x * 0.9, rot: Quat::from_rotation_z(-s * PI * 0.5) };
        g.lathe(f, &[(0.95, 0.0), (0.9, 0.12), (0.66, 0.13), (0.6, 0.05)], 28, true);
        buf(&mut m, Mat::Glow).lathe(f, &[(0.34, 0.04), (0.28, 0.13), (0.0, 0.18)], 20, true);
    }
    let model = b.model(m);
    let pos = vec3(x, half.y, DOOR);
    let col = b.hull(pos - half, pos + half, Surface::Stone);
    b.footprints.pop();
    b.level.gates.push(Gate { model, col, pos, travel: Vec3::Y * -(half.y * 2.0 + 0.15), open_when: Some(open), shut_when: None, secs: 2.0 });
}

fn walls(b: &mut Builder) {
    // South, with the arch she came through.
    b.solid(Mat::Stone, vec3(-W - 1.0, -1.0, -1.0), vec3(W + 1.0, PORCH - 0.1, -0.03));
    b.portal_wall((-W - 1.0, W + 1.0), (PORCH, WALL), (-1.0, 0.0), vec2(4.4, 5.6));
    door_wall(b, (-W - 1.0, -W), (-1.0, WALL), (0.0, L));
    // The east wall is lower where one can walk on it.
    door_wall(b, (W, W + 1.0), (-1.0, TOP - 0.6), (0.0, L));
    b.solid(Mat::Stone, vec3(W, TOP - 0.7, 0.0), vec3(W + 1.0, WALL, 4.9));
    b.solid(Mat::Stone, vec3(W, TOP - 0.7, 31.1), vec3(W + 1.0, 19.375, L));
    side_gate(b, -W - 0.95, Flag::TilesOpen);
    side_gate(b, W + 0.95, Flag::ClockOpen);
    for s in [-1.0f32, 1.0] {
        let n = vec3(-s, 0.0, 0.0);
        for z in [9.6, 16.4] {
            b.solid(Mat::Stone, vec3(s * W - 0.35, 0.0, z - 0.6), vec3(s * W + 0.35, 5.6, z + 0.6));
        }
        b.solid(Mat::Stone, vec3(s * W - 0.42, 5.2, 8.7), vec3(s * W + 0.42, 5.9, 17.3));
        b.gold_band(vec3(s * (W - 0.42), 5.35, 8.9), vec3(s * (W - 0.42), 5.35, 17.1), n, 0.4);
        b.brazier(vec3(s * 18.4, 0.0, 9.6), 1.2);
        b.brazier(vec3(s * 18.4, 0.0, 16.4), 1.2);
        for z in [34.0, 40.0] {
            b.banner(vec3(s * W, 11.6, z), n, 1.7, 5.4);
        }
        for x in [6.4, 17.4] {
            b.banner(vec3(s * x, 11.6, 0.0), Vec3::Z, 1.7, 5.4);
        }
    }
    for (top, out, r) in [
        (vec3(-W, WALL, 33.4), Vec3::X, 0.42),
        (vec3(-9.6, WALL, 0.0), Vec3::Z, 0.4),
        (vec3(13.6, WALL, 0.0), Vec3::Z, 0.5),
        (vec3(W, WALL, 42.0), -Vec3::X, 0.4),
        (vec3(9.6, WALL, L), -Vec3::Z, 0.36),
    ] {
        creeper(b, top, out, r, (top.x * 3.0 + top.z) as i32 as u32);
    }
    b.gold_band(vec3(-W, 12.8, 0.1), vec3(-W, 12.8, L - 0.1), Vec3::X, 0.6);
    b.gold_band(vec3(W, 10.6, 0.1), vec3(W, 10.6, 20.5), -Vec3::X, 0.4);
}

/// One plate beside the western door, and the block that belongs on it.
fn block(b: &mut Builder) {
    let half = BLOCK_HALF;
    let c = vec3(-7.4, half.y, 18.8);
    let col = b.hull(c - half, c + half, Surface::Stone);
    b.footprints.pop();
    b.level.blocks.push(BlockDef { home: c, half, col });
    b.level.block_zones.push(Aabb::new(vec3(-16.4, 0.0, 9.6), vec3(-4.6, 0.0, 20.2)));
    let plate = vec3(-14.4, 0.0, 12.4);
    b.level.plates.push(PlateDef { pos: plate, half: 0.95 });
    b.conduit(&[plate - Vec3::X * 0.95, vec3(-W + 0.2, 0.0, plate.z)], 0);
    let all = Aabb::new(vec3(-W, -1.0, 0.0), vec3(W, WALL, 35.0));
    b.trigger_after(all, Action::Say("say.court_door"), Some(Flag::TilesOpen));
}

/// Brass shoes keep the outside corners of worn landing stones square.
/// The slab underneath is bevelled, including the underside of each lip.
pub(super) fn landing(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.floor(lo, hi);
    for (x, sx) in [(lo.x, 1.), (hi.x, -1.)] {
        for (z, sz) in [(lo.z, 1.), (hi.z, -1.)] {
            let p = vec3(x + sx * 0.095, hi.y - 0.048, z + sz * 0.095);
            b.show_at(Mat::Trim, Frame3::at(p), vec3(0.107, 0.051, 0.107), vec3(0.84, 0.69, 0.53));
        }
    }
}

/// The way over the walls, from the vines in the south-west to the sun above the eastern hall.
fn climb(b: &mut Builder) {
    // Stump of a tower with the first lever.
    let face = -16.6;
    landing(b, vec3(-W, -0.5, 0.0), vec3(face, ROOST, 8.0));
    b.vines(vec3(face, ROOST * 0.5, 4.0), Vec3::X, 1.5, ROOST * 0.5 - 0.05, true);
    b.ledge(vec3(face, ROOST, 2.2), vec3(face, ROOST, 5.8), Vec3::X, true);
    let lever = b.usable(UseKind::Lever, vec3(-18.5, ROOST, 1.5), Vec3::Z, true);
    b.level.levers.push(LeverDef { usable: lever, sets: Flag::ClockOpen, needs: None, runs: None });
    b.candles(vec3(-19.3, ROOST, 1.0), 0.6);
    let all = Aabb::new(vec3(-W, -1.0, 0.0), vec3(W, WALL, 35.0));
    b.trigger_after(all, Action::Say("say.court_clock_door"), Some(Flag::ClockOpen));
    b.go(Move::Walk, vec3(-15.8, 0.0, 4.0));
    b.go(Move::Vines, vec3(face, ROOST, 4.0));
    b.go(Move::Mantle, vec3(face - 0.45, ROOST, 4.0));
    b.go(Move::Walk, vec3(-18.5, ROOST, 3.0));

    // North along the wall, over the door.
    let edge = -W + 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    b.shelf(e(5.4, 8.0), e(10.6, 8.0), Vec3::X, false);
    b.shelf(e(12.2, 8.0), e(16.6, 8.0), Vec3::X, true);
    b.shelf(e(18.2, 8.5), e(23.4, 8.5), Vec3::X, false);
    b.go(Move::Walk, vec3(-18.9, ROOST, 6.4));
    b.go(Move::Grab, e(6.4, 8.0));
    b.go(Move::Shimmy, e(10.4, 8.0));
    b.go(Move::Hop, e(12.4, 8.0));
    b.go(Move::Shimmy, e(16.4, 8.0));
    b.go(Move::Hop, e(18.4, 8.5));
    b.go(Move::Shimmy, e(22.8, 8.5));
    b.gems(vec3(-19.0, WEST, 24.6), vec3(-17.6, WEST, 27.0), 3, 0.0);
    b.go(Move::Drop, vec3(-19.0, WEST, 22.8));
    b.level.camera_hints.push(CameraHint {
        min: vec3(-W, 5.6, 7.8),
        max: vec3(-W + 1.6, 9.0, 20.6),
        dir: vec3(-0.9, -0.12, 0.4).normalize(),
        dist: 6.5,
        fov: 1.0,
    });

    // Gallery, poles and the bridge that has lost its other half.
    let line = 25.0;
    b.floor(vec3(-W, WEST - 0.6, 21.2), vec3(-16.4, WEST, 28.6));
    for z in [21.9, 27.9] {
        b.column(vec3(-17.1, 0.0, z), WEST - 0.6, 0.42);
    }
    b.go(Move::Walk, vec3(-16.8, WEST, line));
    for (x, y) in [(-13.3, WEST + 2.6), (-10.1, WEST + 2.8)] {
        for s in [-2.6, 2.6] {
            b.broken_column(vec3(x, -0.1, line + s), y + 1.2, 0.4, 340 + x as i32 + s as i32);
        }
        b.pole(vec3(x, y, line - 2.2), vec3(x, y, line + 2.2));
        b.go(Move::Pole, vec3(x, y, line));
    }
    let (a, c) = (-6.6, -0.4);
    landing(b, vec3(a, HIGH - 1.0, line - 2.6), vec3(c, HIGH, line + 2.6));
    for x in [a + 1.0, c - 1.0] {
        b.solid(Mat::Stone, vec3(x - 0.9, -0.5, line - 2.2), vec3(x + 0.9, HIGH - 0.95, line + 2.2));
        b.gold_band(vec3(x - 0.9, 4.4, line - 2.2), vec3(x + 0.9, 4.4, line - 2.2), -Vec3::Z, 0.4);
    }
    b.gold_band(vec3(a, HIGH - 0.7, line - 2.6), vec3(c, HIGH - 0.7, line - 2.6), -Vec3::Z, 0.4);
    b.item(Pickup::Medkit, vec3(-3.5, HIGH + 0.6, line + 1.8));
    b.go(Move::Pole, vec3(-5.8, HIGH, line));
    b.go(Move::Walk, vec3(c - 0.4, HIGH, line));

    // Across the yard on the grapple, to the eastern gallery.
    let far = 10.5;
    let ring = vec3((c + far) * 0.5, HIGH + 7.7, line);
    let roof = ring + Vec3::Y * 6.4;
    arch(b, roof);
    b.grapple_facing(ring, 5.5, roof, Vec3::X);
    b.gems(vec3(1.6, HIGH + 0.8, line), vec3(8.6, HIGH + 0.8, line), 4, -0.35);
    b.leg(Move::Swing, vec3(c - 0.4, HIGH, line), ring);
    b.go(Move::Swing, vec3(far + 0.8, HIGH, line));
    b.floor(vec3(far, HIGH - 0.6, 21.4), vec3(W, HIGH, 28.8));
    for (x, z) in [(far + 0.7, 22.1), (far + 0.7, 28.1), (15.4, 22.1), (15.4, 28.1)] {
        b.column(vec3(x, 0.0, z), HIGH - 0.6, 0.42);
    }
    let zone = Aabb::new(vec3(far, HIGH - 0.5, 21.4), vec3(W, HIGH + 1.5, 28.8));
    b.checkpoint_after(vec3(14.4, HIGH, line), PI * 0.5, zone, None);
    let edge = W - 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    b.shelf(e(22.0, HIGH + 2.4), e(26.0, HIGH + 2.4), -Vec3::X, false);
    b.shelf(e(24.4, HIGH + 3.85), e(29.0, HIGH + 3.85), -Vec3::X, false);
    b.lip(vec3(edge, TOP - 0.4, 25.6), vec3(W + 0.1, TOP, 30.4), Vec3::ONE);
    b.ledge(e(25.6, TOP), e(30.4, TOP), -Vec3::X, true);
    b.go(Move::Walk, vec3(18.7, HIGH, 23.6));
    b.go(Move::Grab, e(23.6, HIGH + 2.4));
    b.go(Move::Shimmy, e(25.2, HIGH + 2.4));
    b.go(Move::Hop, e(25.2, HIGH + 3.85));
    b.go(Move::Shimmy, e(27.4, HIGH + 3.85));
    b.go(Move::Hop, e(27.4, TOP));
    b.go(Move::Mantle, vec3(W + 0.45, TOP, 27.4));

    // Top of the wall. Whoever also looks south finds what somebody hid there.
    let back = W + 5.0;
    b.floor(vec3(W, TOP - 0.6, 5.0), vec3(back, TOP, 31.0));
    arbor::parapet(b, back);
    b.gold_band(vec3(back, 16.4, 5.1), vec3(back, 16.4, 30.9), -Vec3::X, 0.5);
    for z in [9.5, 15.0] {
        b.broken_column(vec3(W + 0.8, TOP, z), 0.8 + (z * 0.7).fract() * 0.6, 0.36, z as i32 + 360);
    }
    reliefs::wings(b, vec3(back, TOP, 27.4));
    seal(b, vec3(W + 3.0, TOP, 27.4), -Vec3::X, Flag::HighSun, None);
    b.gems(vec3(W + 3.4, TOP, 12.0), vec3(W + 3.4, TOP, 18.0), 3, 0.0);
    arbor::kites(b);
    b.prop("coins", vec3(W + 3.8, TOP, 6.4), 0.5, 0.9);
    b.go(Move::Walk, vec3(W + 1.8, TOP, 27.4));

    // The last step sinks into the court as the seal turns.
    let tread = arbor::tread(b);
    for (z0, z1, y) in [(29.5, 33.4, 9.2), (33.4, 36.6, 6.2)] {
        b.floor(vec3(W - 3.0, -0.5, z0), vec3(W, y, z1));
    }
    b.go(Move::Walk, vec3(W + 0.9, TOP, 30.4));
    b.go(Move::Drop, vec3(18.6, 9.2, 31.6));
    b.go(Move::Walk, vec3(18.5, 9.2, 32.8));
    b.go(Move::Drop, vec3(18.4, 6.2, 34.6));
    b.go(Move::Walk, vec3(18.4, 6.2, 36.0));
    b.go(Move::Drop, vec3(18.4, tread, 37.8));
    b.go(Move::Walk, vec3(17.6, tread, 38.4));
    b.go(Move::Drop, vec3(15.6, 0.0, 38.4));
}

/// Sentinels that make their rounds while nobody has called them yet, and more of them once the first sun shines.
fn guards(b: &mut Builder) {
    b.stage = 1;
    let near = Aabb::new(vec3(-W, -1.0, 2.0), vec3(W, 3.0, 35.0));
    b.sentry(SpawnKind::Sentinel, vec3(3.0, 0.0, 17.0), 1, Watch::Round(vec3(5.0, 0.0, 17.4), vec3(-3.4, 0.0, 18.0)));
    b.trigger(near, Action::Wake(1));
    let north = Aabb::new(vec3(-W, -1.0, 2.0), vec3(W, 3.0, 40.0));
    for (flag, zone, spots) in [
        (Flag::TilesSun, 2, [(SpawnKind::Sentinel, -9.0, 9.0), (SpawnKind::Archer, 2.0, 21.0)]),
        (Flag::ClockSun, 3, [(SpawnKind::Sentinel, 8.0, 18.4), (SpawnKind::Archer, 1.0, 31.0)]),
    ] {
        for (kind, x, z) in spots {
            b.spawn(kind, vec3(x, 0.0, z), if x < 0.0 { -PI * 0.5 } else { PI * 0.5 }, zone);
        }
        b.trigger_after(north, Action::Wake(zone), Some(flag));
        b.trigger_after(north, Action::Say(if zone == 2 { "say.court_sun_1" } else { "say.court_sun_2" }), Some(flag));
    }
}

/// Sand that has gathered at the bottom of a pit.
pub fn sand(b: &mut Builder, lo: Vec2, hi: Vec2) {
    sand_at(b, lo, hi, PIT);
}

pub(super) fn sand_at(b: &mut Builder, lo: Vec2, hi: Vec2, bed: f32) {
    const N: usize = 14;
    let mut g = Buf { uv_scale: 9.0, ..Default::default() };
    let at = |i: usize, j: usize| {
        let p = lo + (hi - lo) * vec2(i as f32, j as f32) / N as f32;
        vec3(p.x, bed + terrain::fbm(vec3(p.x, 7.0, p.y) * 0.3) * 0.16, p.y)
    };
    for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
        let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
        g.quad(q, Vec3::Y, q.map(|p| [p.x / 9.0, p.z / 9.0]), [1.0; 4]);
    }
    g.verts.iter_mut().for_each(|v| v.color = [214, 178, 128, 255]);
    b.mesh_hull(&g, Surface::Grass);
    b.buf(Mat::Ground, vec3(lo.x, bed, lo.y).midpoint(vec3(hi.x, bed, hi.y))).append(&g, Mat4::IDENTITY);
}

/// Hall whose floor breaks under her. The way over it has a bend, a gap and a detour that pays.
fn tiles(b: &mut Builder) {
    let (x0, x1, z0, z1, top) = (-50.0, -W - 2.0, 3.0, 23.0, 9.5);
    let stone = Mat::StoneDeep;
    b.checkpoint_after(vec3(-24.6, 0.0, DOOR), -PI * 0.5, Aabb::new(vec3(-27.0, -1.0, z0), vec3(-22.4, 3.0, z1)), None);
    door_wall(b, (x1, x1 + 1.05), (PIT - 0.6, top + 0.2), (z0 - 1.0, z1 + 1.0));
    // The sill of the door.
    b.solid(stone, vec3(x1 - 0.05, PIT - 0.6, DOOR - 1.9), vec3(x1 + 1.0, -0.04, DOOR + 1.9));
    b.solid(stone, vec3(x0 - 1.0, PIT - 0.6, z0 - 1.0), vec3(x0, top + 0.2, z1 + 1.0));
    b.solid(stone, vec3(x0 - 1.0, PIT - 0.6, z0 - 1.0), vec3(x1 + 1.0, top + 0.2, z0));
    b.solid(stone, vec3(x0 - 1.0, PIT - 0.6, z1), vec3(x1 + 1.0, top + 0.2, z1 + 1.0));
    arbor::vault(b, vec3(x0 - 1.0, top, z0 - 0.5), vec3(x1 + 1.0, top + 0.8, z1 + 0.5));
    sand(b, vec2(x0, z0), vec2(x1, z1));
    for (z, n) in [(z0, Vec3::Z), (z1, -Vec3::Z)] {
        b.gold_band(vec3(x0, 6.6, z), vec3(x1, 6.6, z), n, 0.5);
        for (k, x) in [-46.0, -35.0, -24.6].into_iter().enumerate() {
            b.mural(vec3(x, 3.4, z), n, vec2(1.7, 2.3), (k + (z > z0 as f32) as usize) % 4);
        }
    }
    // Both banks.
    b.floor(vec3(-27.0, PIT - 0.5, z0), vec3(x1 + 1.05, 0.0, z1));
    b.floor(vec3(x0, PIT - 0.5, z0), vec3(-42.5, 0.0, z1));
    // Out of the pit again, on the side where she came in.
    for (from, to) in [(z0 + 0.6, 11.6), (14.4, z1 - 0.6)] {
        b.ledge(vec3(-27.0, 0.0, from), vec3(-27.0, 0.0, to), -Vec3::X, true);
    }
    for z in [6.0, 20.0] {
        b.fire_bowl(vec3(-25.6, 0.0, z), 1.2, AETHER);
        b.fire_bowl(vec3(-43.8, 0.0, z), 1.2, AETHER);
    }
    b.near(vec3(-24.6, 0.0, DOOR), 2.0, Action::Say("say.court_tiles"));
    // The dead end is not for nothing.
    b.gems(tile_at(1, 3), tile_at(3, 4), 3, 0.0);
    for (k, row) in TILES {
        tile(b, tile_at(k, row));
    }
    // Something shines apart from the way.
    round_pillar(b, vec3(tile_at(3, 1).x, 0.0, 6.4), 1.5, PIT - 0.3);
    b.item(Pickup::Gem, vec3(tile_at(3, 1).x, 0.8, 6.2));
    arbor::archive(b);
    b.light_shaft(vec3(-35.0, top, 5.4), vec3(-34.7, 0.0, 6.4), 1.8);
    b.level.lamps.push(PointLight { pos: vec3(-35.0, 5.0, DOOR), color: AETHER * 1.2, radius: 14.0 });
    seal(b, vec3(-47.4, 0.0, DOOR), Vec3::X, Flag::TilesSun, None);
    for s in [-1.0, 1.0] {
        b.guardian(vec3(-48.6, 0.0, DOOR + s * 3.4), PI * 0.5, 0.9);
    }
    b.item(Pickup::Medkit, vec3(-48.4, 0.6, 5.0));

    for p in [vec3(15.6, 0.0, 33.0), vec3(6.0, 0.0, 31.0), vec3(0.0, 0.0, 20.0), vec3(-10.0, 0.0, 14.6), vec3(-17.0, 0.0, DOOR), vec3(-24.4, 0.0, DOOR)] {
        b.go(Move::Walk, p);
    }
}
/// Column from the door inwards, and row.
const TILES: [(i32, i32); 11] = [(0, 2), (1, 2), (2, 2), (2, 1), (3, 1), (4, 1), (4, 2), (6, 2), (1, 3), (2, 4), (3, 4)];
pub fn tile_at(k: i32, row: i32) -> Vec3 {
    vec3(-28.1 - 2.2 * k as f32, 0.0, DOOR + 2.2 * (row - 2) as f32)
}
fn tile(b: &mut Builder, pos: Vec3) {
    let half = 0.98;
    let mut m = Model::new();
    let g = buf(&mut m, Mat::StoneDeep);
    g.bevel_box(Frame3::at(Vec3::Y * -0.24), vec3(half, 0.2, half), 0.06);
    // Four loose pieces with the cracks between them.
    let g = buf(&mut m, Mat::PavingDeep);
    g.tint = vec3(1.0, 0.86, 0.74);
    for (x, z, hx, hz) in [(-0.52, -0.4, 0.4, 0.52), (0.42, -0.52, 0.5, 0.4), (-0.4, 0.56, 0.52, 0.36), (0.55, 0.42, 0.37, 0.5)] {
        g.bevel_box(Frame3::at(vec3(x, -0.05, z)), vec3(hx, 0.05, hz), 0.02);
    }
    let model = b.model(m);
    let col = b.hull(pos - vec3(half, 0.44, half), pos + vec3(half, 0.0, half), Surface::Stone);
    b.footprints.pop();
    b.level.tiles.push(TileDef { model, col, pos, half });
}

/// Hall of the clockwork: the lever is at one end and the door it opens at the other.
fn clock(b: &mut Builder) {
    let (x0, x1, z0, z1, top) = (W + 2.0, 64.0, 3.0, 23.0, 9.0);
    let stone = Mat::StoneDeep;
    b.checkpoint_after(vec3(24.4, 0.0, DOOR), PI * 0.5, Aabb::new(vec3(22.4, -1.0, z0), vec3(30.0, 2.0, z1)), None);
    door_wall(b, (x0 - 1.05, x0), (-1.0, top + 0.2), (z0 - 1.0, z1 + 1.0));
    b.solid(stone, vec3(x1, -1.0, z0 - 1.0), vec3(x1 + 1.0, top + 0.2, z1 + 1.0));
    b.solid(stone, vec3(x0 - 1.0, -1.0, z0 - 1.0), vec3(x1 + 1.0, top + 0.2, z0));
    b.solid(stone, vec3(x0 - 1.0, -1.0, z1), vec3(x1 + 1.0, top + 0.2, z1 + 1.0));
    ceiling(b, vec3(x0 - 1.0, top, z0 - 0.5), vec3(x1 + 1.0, top + 0.8, z1 + 0.5));
    // Passage between the two rooms.
    let (a, c, n, s) = (31.0, 50.0, 9.0, 17.0);
    b.solid(stone, vec3(a, PIT - 0.6, z0 - 0.5), vec3(c + 1.2, top + 0.1, n));
    b.solid(stone, vec3(a, PIT - 0.6, s), vec3(c + 1.2, top + 0.1, z1 + 0.5));
    let (pit0, pit1) = (44.0, 46.8);
    b.floor(vec3(x0 - 1.05, -1.0, z0), vec3(a + 0.3, 0.0, z1));
    b.floor(vec3(a + 0.2, -2.0, n), vec3(pit0, 0.0, s));
    b.floor(vec3(pit1, -2.0, n), vec3(c + 1.2, 0.0, s));
    b.floor(vec3(c + 1.0, -1.0, z0), vec3(x1, 0.0, z1));
    for (x, turn) in [(pit0 - 0.3, 1.0), (pit1 + 0.3, -1.0)] {
        b.show(Mat::Gold, vec3(x - 0.09, -0.05, n + 0.4), vec3(x + 0.09, PROUD, s - 0.4));
        let x = x + turn * 0.25;
        b.solid(stone, vec3(x - 0.05, PIT - 0.6, n), vec3(x + 0.05, -1.9, s));
    }
    sand(b, vec2(pit0 - 0.2, n), vec2(pit1 + 0.2, s));
    b.ledge(vec3(pit0, 0.0, n + 0.8), vec3(pit0, 0.0, s - 0.8), Vec3::X, true);
    b.ledge(vec3(pit1, 0.0, n + 0.8), vec3(pit1, 0.0, s - 0.8), -Vec3::X, true);
    for (x, phase) in [(34.5, 0.0), (40.0, 0.45)] {
        spikes(b, vec3(x, 0.0, DOOR), vec2(1.5, (s - n) * 0.5 - 0.3), 2.8, phase);
    }
    for (z, out) in [(n, Vec3::Z), (s, -Vec3::Z)] {
        b.gold_band(vec3(a, 5.4, z), vec3(c, 5.4, z), out, 0.45);
        for x in [37.2, 48.6] {
            let at = vec3(x, 3.6, z) + out * 0.35;
            b.level.lamps.push(PointLight { pos: at, color: vec3(1.0, 0.66, 0.32), radius: 7.5 });
            b.candles(vec3(x, 0.0, z) + out * 0.5, x);
        }
    }
    // The door that does not wait.
    let wall = c + 0.6;
    let half = DOOR_SIZE.x * 0.5;
    b.solid(stone, vec3(c + 0.1, -0.5, n - 0.1), vec3(c + 1.1, top, DOOR - half));
    b.solid(stone, vec3(c + 0.1, -0.5, DOOR + half), vec3(c + 1.1, top, s + 0.1));
    b.solid(stone, vec3(c + 0.1, DOOR_SIZE.y, DOOR - half - 0.05), vec3(c + 1.1, top, DOOR + half + 0.05));
    side_gate(b, wall, Flag::ClockRuns);
    let lever = b.usable(UseKind::Lever, vec3(27.0, 0.0, 19.8), -Vec3::Z, true);
    b.level.levers.push(LeverDef { usable: lever, sets: Flag::ClockRuns, needs: None, runs: Some((CLOCK, Flag::ClockSun)) });
    clockwork::hall(b);
    b.near(vec3(24.4, 0.0, DOOR), 2.0, Action::Say("say.court_clock"));
    b.fire_bowl(vec3(23.4, 0.0, 20.8), 1.2, AETHER);
    b.fire_bowl(vec3(29.6, 0.0, 20.8), 1.2, AETHER);
    // High niche in the dark corner behind her as she comes in.
    landing(b, vec3(x0, -0.5, z0), vec3(27.6, 2.7, 5.4));
    b.ledge(vec3(x0 + 0.4, 2.7, 5.4), vec3(27.4, 2.7, 5.4), Vec3::Z, true);
    b.item(Pickup::Secret, vec3(23.4, 3.5, 4.2));
    b.prop("crate", vec3(26.6, 2.7, 3.9), 0.3, 0.8);
    b.prop("barrel", vec3(30.0, 0.0, 4.0), 0.0, 0.62);
    b.prop("box", vec3(28.9, 0.0, 3.8), 0.2, 0.8);

    // Guard room.
    reliefs::watch(b, vec3(x1, 0.0, DOOR), z0, z1);
    let mid = 57.5;
    for (x, z) in [(54.6, 7.6), (54.6, 18.4), (60.4, 7.6), (60.4, 18.4)] {
        b.column(vec3(x, 0.0, z), top + 0.1, 0.5);
    }
    b.brazier(vec3(52.4, 0.0, 4.6), 1.3);
    b.brazier(vec3(52.4, 0.0, 21.4), 1.3);
    b.brazier(vec3(62.6, 0.0, 4.6), 1.3);
    b.brazier(vec3(62.6, 0.0, 21.4), 1.3);
    let west = -PI * 0.5;
    b.spawn(SpawnKind::Sentinel, vec3(mid + 1.0, 0.0, 10.0), west, 10);
    b.spawn(SpawnKind::Sentinel, vec3(mid + 1.0, 0.0, 16.0), west, 10);
    b.spawn(SpawnKind::Archer, vec3(61.8, 0.0, 6.0), west, 11);
    b.spawn(SpawnKind::Sentinel, vec3(61.0, 0.0, 15.0), west, 11);
    let zone = Aabb::new(vec3(52.4, -1.0, z0), vec3(x1, 4.0, z1));
    b.level.encounters.push(Encounter { zone, waves: vec![10, 11], seals: None, won: Flag::ClockWon });
    b.item(Pickup::Medkit, vec3(53.2, 0.6, 12.0));
    b.gems(vec3(62.4, 0.0, 8.6), vec3(62.4, 0.0, 17.4), 4, 0.0);
    seal(b, vec3(61.6, 0.0, DOOR), -Vec3::X, Flag::ClockSun, Some(Flag::ClockWon));
    for p in [vec3(-17.0, 0.0, DOOR), vec3(-10.0, 0.0, 14.6), vec3(0.0, 0.0, 16.0), vec3(17.0, 0.0, 17.6), vec3(18.6, 0.0, DOOR), vec3(27.0, 0.0, DOOR), vec3(43.6, 0.0, DOOR)] {
        b.go(Move::Walk, p);
    }
    b.go(Move::Jump, vec3(47.1, 0.0, DOOR));
    b.go(Move::Walk, vec3(59.6, 0.0, DOOR));
}

/// Dial over the lever that starts the clockwork: it says that time counts.
fn spikes(b: &mut Builder, pos: Vec3, half: Vec2, period: f32, phase: f32) {
    let (nx, nz) = ((half.x * 2.0 / 0.72) as i32, (half.y * 2.0 / 0.72) as i32);
    let spot = |i: i32, j: i32| vec3((i as f32 + 0.5) / nx as f32 * 2.0 - 1.0, 0.0, (j as f32 + 0.5) / nz as f32 * 2.0 - 1.0) * vec3(half.x, 1.0, half.y);
    let mut m = Model::new();
    for (i, j) in (0..nx).flat_map(|i| (0..nz).map(move |j| (i, j))) {
        let g = buf(&mut m, Mat::Trim);
        g.lathe(Frame3::at(spot(i, j)), &[(0.085, 0.0), (0.06, SPIKES * 0.6), (0.0, SPIKES)], 6, false);
        // Holes in the plate that covers them.
        let f = Frame3::at(pos + spot(i, j));
        b.buf(Mat::Rune, pos).lathe(f, &[(0.13, PROUD * 2.0), (0.0, PROUD * 2.0)], 8, false);
    }
    let edge = vec3(half.x, 0.0, half.y);
    b.show(Mat::Gold, pos - edge - Vec3::Y * 0.05, pos + edge + Vec3::Y * PROUD);
    let model = b.model(m);
    b.level.spikes.push(SpikesDef { model, pos, half, period, phase });
}

fn great_gate(b: &mut Builder) {
    let open = vec2(6.0, 7.4);
    b.portal_wall((-W - 1.0, W + 1.0), (0.0, WALL), (L, ROOTS.0), open);
    b.floor(vec3(-3.6, -1.0, L - 0.2), vec3(3.6, 0.0, ROOTS.0 + 0.2));
    stone_gate(b, vec3(0.0, 0.0, L + 0.9), open, Some(Flag::RootsOpen), Some(Flag::RootsSealed));
    // Like every gate that shuts for a fight, this one would start open: it has a flag of its own for that.
    if let Some(g) = b.level.gates.last_mut() {
        g.shut_when = None;
    }
    for (x, flag) in [(-2.7, Flag::TilesSun), (0.0, Flag::HighSun), (2.7, Flag::ClockSun)] {
        emblem(b, vec3(x, 10.9, L - 2.32), flag);
    }
    for s in [-1.0, 1.0] {
        b.column(vec3(s * 4.6, 0.0, L - 1.6), 9.6, 0.6);
        b.guardian(vec3(s * 6.6, 0.0, L - 1.8), PI, 1.3);
        b.fire_bowl(vec3(s * 3.4, 0.0, L - 3.6), 1.3, AETHER);
        terrain::rock(b, vec3(s * 14.6, 0.1, L - 1.9), vec3(2.3, 0.7, 1.3), 370 + s as i32);
    }
    b.show(Mat::Stone, vec3(-5.6, 9.2, L - 2.5), vec3(5.6, 9.62, L + 0.1));
    b.show(Mat::Stone, vec3(-4.6, 9.6, L - 2.3), vec3(4.6, 12.2, L + 0.1));
    b.show(Mat::Stone, vec3(-5.0, 12.1, L - 2.6), vec3(5.0, 12.5, L + 0.1));
    b.gold_band(vec3(-W, 12.8, L), vec3(W, 12.8, L), -Vec3::Z, 0.6);
    let zone = Aabb::new(vec3(-7.0, -1.0, 35.4), vec3(7.0, 3.0, L - 0.4));
    b.near(vec3(0.0, 0.0, 38.0), 4.0, Action::Say("say.court_gate"));
    b.checkpoint_after(vec3(0.0, 0.0, 38.2), 0.0, zone, Some(Flag::RootsOpen));
    let all = Aabb::new(vec3(-W, -1.0, 0.0), vec3(W + 5.0, WALL, L));
    b.trigger_after(all, Action::Say("say.court_open"), Some(Flag::RootsOpen));
    b.go(Move::Walk, vec3(47.1, 0.0, DOOR));
    b.go(Move::Jump, vec3(43.6, 0.0, DOOR));
    for p in [vec3(27.0, 0.0, DOOR), vec3(18.6, 0.0, DOOR), vec3(17.0, 0.0, 17.6), vec3(8.8, 0.0, 19.6), vec3(8.6, 0.0, 24.0), vec3(2.0, 0.0, 24.0), vec3(0.6, 0.0, 34.0), vec3(0.0, 0.0, 39.0), vec3(0.0, 0.0, 49.0)] {
        b.go(Move::Walk, p);
    }
}

/// Hall where the roots of the lost oasis come together, and what they wait for.
fn roots(b: &mut Builder) {
    let (w, top, (z0, z1)) = (14.0, 14.0, ROOTS);
    let stone = Mat::StoneDeep;
    hall_floor(b, vec3(-w - 0.9, -0.6, z0), vec3(w + 0.9, 0.0, z1));
    arbor::vault(b, vec3(-w - 1.0, top, z0), vec3(w + 1.0, top + 0.8, z1));
    let open = vec2(4.4, 5.6);
    b.portal_wall((-w - 0.95, w + 0.95), (0.0, top), (z1, super::wadi::START), open);
    stone_gate(b, vec3(0.0, 0.0, z1 + 0.5), open, Some(Flag::SeedTaken), None);
    for s in [-1.0f32, 1.0] {
        let (a, c) = (s * w, s * (w + 1.0));
        b.solid(stone, vec3(a.min(c), -0.5, z0), vec3(a.max(c), top + 0.15, z1 + 0.5));
        b.gold_band(vec3(a, 7.2, z0), vec3(a, 7.2, z1), vec3(-s, 0.0, 0.0), 0.5);
        for z in [50.0, 58.0, 66.0, 74.0] {
            pilaster(b, a, -s, (0.0, 7.0), z);
        }
        for z in [54.0, 62.0, 70.0] {
            b.mural(vec3(a, 3.6, z), vec3(-s, 0.0, 0.0), vec2(2.0, 2.6), (z as usize / 8) % 4);
        }
        b.brazier(vec3(s * 4.6, 0.0, 48.6), 1.3);
        b.fire_bowl(vec3(s * 8.878, 0.0, 80.6), 1.3, AETHER);
    }
    arbor::build(b);
    // Every root hangs from the ceiling and runs into the floor.
    for k in 0..12u32 {
        let h = |s: i32| terrain::hash(k as i32, 61, s);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let z = 52.0 + (k / 2) as f32 * 5.4 + h(1) * 2.0;
        let foot = vec3(side * (11.787 + h(2) * 1.077), -0.3, z);
        let head = vec3(side * (11.562 + h(3) * 0.817), top + 0.4, z + (h(4) - 0.5) * 5.0);
        let r = 0.42 + h(5) * 0.3;
        root(b, foot, head, r, k, 1.0);
    }
    let heart = vec3(0.0, arbor::SEAT, 78.4);
    for k in 0..7u32 {
        let a = PI * (0.12 + 0.76 * k as f32 / 6.0);
        // The shorter roots twist tightly around the pod. They rise
        // nearly vertically to keep the ribs of the vault clear.
        let foot = heart + vec3(a.cos() * 2.52, -0.2, a.sin() * 1.4 + 0.126);
        let head = vec3(a.cos() * 3.641, top + 0.4, 78.831 + a.sin() * 2.311);
        root(b, foot, head, 0.34, 40 + k, 0.39);
    }
    let f = Frame3::at(heart);
    b.buf(stone, heart).lathe(f, &[(1.3, 0.0), (1.3, 0.16), (0.7, 0.3), (0.42, 0.9), (0.62, 1.06), (0.5, 1.12), (0.0, 1.08)], 24, false);
    b.buf(Mat::Gold, heart).lathe(f, &[(0.64, 1.02), (0.68, 1.08), (0.6, 1.14)], 24, true);
    b.hull(heart - vec3(0.7, 0.0, 0.7), heart + vec3(0.7, 1.1, 0.7), Surface::Stone);
    b.level.lamps.push(PointLight { pos: heart + Vec3::Y * 2.0, color: AETHER * 2.0, radius: 13.0 });
    b.light_shaft(vec3(0.6, top, 77.6), heart, 3.2);
    b.usable(UseKind::Seed, heart - Vec3::Z, -Vec3::Z, false);
    b.near(vec3(0.0, 0.0, 50.0), 3.0, Action::Say("say.court_roots"));

    // The last watch.
    let back = PI;
    for (kind, x, z, zone) in [
        (SpawnKind::Sentinel, -4.0, 64.0, 20),
        (SpawnKind::Sentinel, 4.0, 64.0, 20),
        (SpawnKind::Archer, 0.0, 71.0, 20),
        (SpawnKind::Brute, 0.0, 70.0, 21),
        (SpawnKind::Archer, -6.4, 73.0, 21),
        (SpawnKind::Archer, 6.4, 73.0, 21),
    ] {
        b.spawn(kind, vec3(x, 0.0, z), back, zone);
    }
    // A player can catch the sling from the entry arch. The watch
    // and the checkpoint cover both the arena and the cradles above.
    let zone = Aabb::new(vec3(-w, -1.0, 54.0), vec3(w, top, z1));
    b.level.encounters.push(Encounter { zone, waves: vec![20, 21], seals: Some(Flag::RootsSealed), won: Flag::RootsWon });
    let hall = Aabb::new(vec3(-w, -1.0, 53.0), vec3(w, top, z1));
    b.checkpoint_after(vec3(0.0, 0.0, 66.0), 0.0, hall, Some(Flag::RootsWon));
    b.trigger_after(hall, Action::Say("say.court_won"), Some(Flag::RootsWon));
    let altar = Aabb::new(heart - vec3(2.72, 0.25, 3.89), heart + vec3(2.67, 2.4, 1.69));
    b.trigger_after(altar, Action::Say("say.court_seed"), Some(Flag::RootsWon));
    b.item(Pickup::Medkit, vec3(-11.8, 0.6, 50.4));
    b.item(Pickup::Medkit, vec3(11.8, 0.6, 50.4));
    b.go(Move::Walk, vec3(0.0, 0.0, 66.0));
    arbor::route(b);
    arbor::down(b);
    for p in [vec3(0.0, 0.0, 82.9), vec3(0.0, 0.0, 88.0)] {
        b.go(Move::Walk, p);
    }
    b.trigger_after(hall, Action::Say("say.court_exit"), Some(Flag::SeedTaken));
}
/// Colour of old roots.
const BARK: Vec3 = vec3(0.8, 0.74, 0.72);

/// Root as thick as a tower that spans the whole yard. The ring hangs from its highest point.
fn arch(b: &mut Builder, top: Vec3) {
    let line = |turn: f32, wide: f32| -> Vec<Vec3> {
        (0..=28)
            .map(|i| i as f32 / 14.0 - 1.0)
            .map(|t| {
                let bow = top + vec3(t * 5.0 + (t * 3.0).sin() * 1.4, -11.0 * t.abs().powf(2.2), t * 36.0);
                bow + Vec3::Y * 1.0 + vec3((t * 6.0 + turn).cos(), (t * 6.0 + turn).sin(), 0.0) * wide
            })
            .collect()
    };
    let g = b.buf(Mat::Wood, top);
    g.tint = BARK;
    g.tube(&line(0.0, 0.0), 1.25, 1.0, 11);
    g.tube(&line(0.6, 1.1), 0.5, 0.36, 7);
    g.tube(&line(2.7, 1.15), 0.42, 0.3, 7);
    g.tube(&line(4.6, 1.1), 0.36, 0.26, 6);
    g.tint = Vec3::ONE;
}
/// Root that has crept over a wall and down to the ground. `out` points away from the wall.
pub fn creeper(b: &mut Builder, top: Vec3, out: Vec3, r: f32, seed: u32) {
    let along = Vec3::Y.cross(out);
    let h = |s: i32| terrain::hash(seed as i32, 63, s);
    let mut g = Buf { tint: BARK, ..Default::default() };
    for k in 0..3 {
        let (shift, turn) = ((k as f32 - 1.0) * r * 2.2, h(k) * TAU);
        let pts: Vec<Vec3> = (0..=16)
            .map(|i| i as f32 / 16.0)
            .map(|t| {
                // Over the edge, down the wall and out into the ground.
                let foot = ((t - 0.86) / 0.14).max(0.0);
                let head = ((0.06 - t) / 0.06).max(0.0);
                let y = top.y + 0.2 - (top.y + 0.5) * t.powf(0.9);
                let side = shift * (0.4 + t * 1.6) + (t * 7.0 + turn).sin() * 0.55;
                (top + along * side + out * (r * 0.5 + foot * 1.5 - head * 2.5)).with_y(y)
            })
            .collect();
        g.tube(&pts, r * (1.0 - 0.25 * k as f32), r * (0.8 - 0.2 * k as f32), 8);
    }
    b.buf(Mat::Wood, top).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Wood);
}

/// Gnarled root from the floor to the ceiling.
fn root(b: &mut Builder, foot: Vec3, head: Vec3, r: f32, seed: u32, curl: f32) {
    let h = |s: i32| terrain::hash(seed as i32, 62, s) * TAU;
    let line = |lag: f32, wild: f32| -> Vec<Vec3> {
        (0..=14)
            .map(|i| i as f32 / 14.0)
            .map(|t| {
                let bow = (t * PI).sin();
                // Straight up at first, then over to where it comes from.
                let base = foot.lerp(head, t * t * (3.0 - 2.0 * t)).with_y(foot.y + (head.y - foot.y) * t);
                base + vec3((t * 7.0 + h(1) + lag).sin(), 0.0, (t * 6.0 + h(2) + lag).cos()) * wild * bow * curl
            })
            .collect()
    };
    let mut g = Buf { tint: BARK, ..Default::default() };
    g.tube(&line(0.0, 0.5), r * 1.25, r * 0.7, 9);
    g.tube(&line(2.4, 0.95), r * 0.5, r * 0.3, 7);
    g.tube(&line(4.4, 1.1), r * 0.36, r * 0.22, 6);
    b.buf(Mat::Wood, foot).append(&g, Mat4::IDENTITY);
    b.buf(Mat::Glow, foot).tube(&line(3.4, 1.0), r * 0.09, r * 0.05, 5);
    // The one that shines is thinner than it feels.
    g.tube(&line(3.4, 1.0), r * 0.12, r * 0.08, 5);
    b.mesh_hull(&g, Surface::Wood);
}

/// What can be seen over the walls.
fn surroundings(b: &mut Builder) {
    b.area = Area::Vista;
    for (k, (discs, spots)) in [
        (vec![(vec3(-34.0, 15.0, 2.0), 12.0), (vec3(-33.0, 16.0, 40.0), 12.0)], (0..12).map(|k| (-26.5 - terrain::hash(k, 71, 1) * 9.0, 1.0 + k as f32 * 3.6)).collect::<Vec<_>>()),
        (vec![(vec3(38.0, 17.0, 2.0), 11.0), (vec3(36.0, 17.0, 40.0), 11.0)], (0..12).map(|k| (30.5 + terrain::hash(k, 72, 1) * 8.0, 1.0 + k as f32 * 3.6)).collect()),
        (vec![(vec3(-20.0, 17.0, 58.0), 11.0), (vec3(20.0, 18.0, 58.0), 11.0)], (0..12).map(|k| (-22.0 + k as f32 * 4.0, 51.0 + terrain::hash(k, 73, 1) * 9.0)).collect()),
        (vec![(vec3(-17.0, 11.0, -13.0), 9.0), (vec3(-14.0, 11.0, -20.0), 8.0)], vec![(-10.5, -9.0), (-9.6, -14.5), (-12.0, -18.6)]),
        (vec![(vec3(17.0, 11.0, -13.0), 9.0), (vec3(14.0, 11.0, -20.0), 8.0)], vec![(10.4, -8.0), (9.8, -13.6), (12.0, -18.4)]),
    ]
    .into_iter()
    .enumerate()
    {
        let isle = Island { discs, bumps: 0.6, depth: 3.0, seed: 40.0 + k as f32, step: 1.6, solid: false, grass: 0.0, sand: true, ..Default::default() };
        let trees: Vec<(f32, f32, f32)> = spots
            .into_iter()
            .filter(|(x, z)| isle.sdf(vec2(*x, *z)) < -1.0 && terrain::hash(*x as i32, *z as i32, 75) < 0.45)
            .map(|(x, z)| (x, z, 1.3 + terrain::hash(x as i32, z as i32, 74) * 0.9))
            .collect();
        b.grove(&isle, &trees, 0.02 * k as f32);
        isle.build(b);
    }
    // Table mountains, one behind the other in the haze.
    for (k, (x, z, r, h)) in [
        (-78.0, 60.0, 15.0, 66.0),
        (-104.0, 108.0, 20.0, 92.0),
        (-62.0, 136.0, 13.0, 78.0),
        (-10.0, 300.0, 24.0, 104.0),
        (92.0, 128.0, 13.0, 70.0),
        (116.0, 82.0, 18.0, 84.0),
        (84.0, 30.0, 13.0, 58.0),
        (118.0, -6.0, 20.0, 78.0),
        (-92.0, 6.0, 17.0, 72.0),
        (-74.0, -48.0, 14.0, 54.0),
        (10.0, -92.0, 18.0, 70.0),
        (66.0, -66.0, 15.0, 60.0),
    ]
    .into_iter()
    .enumerate()
    {
        terrain::mesa(b, vec3(x, 0.0, z), r * 1.25, h * 0.72, 400 + k as i32);
    }
    dunes(b);
}

/// The desert that has swallowed the city up to its roofs.
fn dunes(b: &mut Builder) {
    const STEP: f32 = 6.0;
    let height = dunes_at;
    let mut g = Buf { uv_scale: 9.0, ..Default::default() };
    let at = |i: i32, j: i32| vec2(i as f32, j as f32) * STEP;
    for (i, j) in (-44..46).flat_map(|i| (-40..56).map(move |j| (i, j))) {
        let c = at(i, j) + STEP * 0.5;
        let (lo, hi) = super::wadi::LAND;
        let wadi = c.cmpgt(lo).all() && c.cmplt(hi).all();
        if wadi || (-50.0..64.0).contains(&c.x) && (-22.0..84.0).contains(&c.y) {
            continue;
        }
        let ids = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| {
            let p = at(i, j);
            let h = |x: f32, z: f32| height(p + vec2(x, z));
            let n = vec3(h(-2.0, 0.0) - h(2.0, 0.0), 4.0, h(0.0, -2.0) - h(0.0, 2.0)).normalize();
            g.vert(vec3(p.x, height(p), p.y), n, [p.x / 9.0, p.y / 9.0], terrain::dune(p), 0.0)
        });
        g.tri(ids[0], ids[1], ids[2]);
        g.tri(ids[0], ids[2], ids[3]);
    }
    terrain::split_into_cells(b, Mat::Ground, &g);
}
/// Height of the dunes at a place. They leave the city and the gorge alone.
pub fn dunes_at(p: Vec2) -> f32 {
    let q = p.clamp(vec2(-54.0, -26.0), vec2(68.0, 88.0));
    let far = p.distance(q);
    let bend = terrain::noise(vec3(p.x, 0.0, p.y) * 0.012) * 9.0;
    // Long crests, gentle on the side of the wind and steep on the other.
    let t = ((p.x * 0.8 + p.y * 0.45) * 0.026 + bend * 0.35).rem_euclid(1.0);
    let crest = if t < 0.72 { t / 0.72 } else { (1.0 - t) / 0.28 };
    terrain::smooth(0.0, 34.0, far) * (8.0 + crest * crest * (3.0 - 2.0 * crest) * 9.0) - 1.0
}
