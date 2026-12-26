//! Interior of the temple up to the abyss: nave, block puzzle and guard hall.
use super::{
    build::{Aabb, Action, Area, BlockDef, Builder, Encounter, Flag, Gate, LeverDef, Mat, Model, Move, PROUD, PlateDef, buf},
    clearing::TEMPLE_Y as Y,
    parts::AETHER,
    shapes::Frame3,
};
use crate::{
    types::*,
    world::{SpawnKind, UseKind, physics::Surface},
};
use std::f32::consts::PI;

pub fn build(b: &mut Builder) {
    b.area = Area::Nave;
    nave(b);
    b.area = Area::Puzzle;
    puzzle(b);
    b.area = Area::Guard;
    guard_hall(b);
}

/// Floor of large slabs with a darker border.
pub fn hall_floor(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.show(Mat::StoneDeep, vec3(lo.x, lo.y, lo.z), hi - Vec3::Y * 0.05);
    let inset = 0.6;
    b.show(Mat::PavingDeep, vec3(lo.x + inset, hi.y - 0.1, lo.z + PROUD), vec3(hi.x - inset, hi.y, hi.z - PROUD));
    b.hull(lo, hi, Surface::Stone);
}

/// Row of square panels under the ceiling plus the ceiling itself.
pub fn ceiling(b: &mut Builder, lo: Vec3, hi: Vec3) {
    // Everything ends inside the walls.
    let (lo, hi) = (lo + Vec3::X * 0.1, hi - Vec3::X * 0.1);
    b.show(Mat::StoneDeep, lo, hi);
    let mut z = lo.z + 1.5;
    while z < hi.z {
        b.show(Mat::StoneDeep, vec3(lo.x, lo.y - 0.6, z - 0.35), vec3(hi.x, lo.y + 0.1, z + 0.35));
        b.show(Mat::Gold, vec3(lo.x, lo.y - 0.66, z - 0.12), vec3(hi.x, lo.y - 0.58, z + 0.12));
        z += 6.0;
    }
}

pub fn plain_wall(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.solid(Mat::StoneDeep, lo, hi);
}

/// Pilaster against a wall: base, shaft and golden cap. `out` points into the room along X.
pub fn pilaster(b: &mut Builder, x: f32, out: f32, y: (f32, f32), z: f32) {
    let d = 0.38;
    let (a, c) = (x, x + out * d);
    b.solid(Mat::StoneDeep, vec3(a.min(c), y.0 + 0.3, z - 0.55), vec3(a.max(c), y.1, z + 0.55));
    let (a, c) = (x, x + out * (d + 0.14));
    b.solid(Mat::StoneDeep, vec3(a.min(c), y.0, z - 0.7), vec3(a.max(c), y.0 + 0.7, z + 0.7));
    b.show(Mat::Gold, vec3(a.min(c), y.1 - 1.1, z - 0.7), vec3(a.max(c), y.1 - 0.7, z + 0.7));
}

fn nave(b: &mut Builder) {
    let (w, top, z0, z1) = (9.0, 35.0, 203.0, 243.0);
    hall_floor(b, vec3(-w - 1.0, Y - 0.6, z0), vec3(w + 1.0, Y, z1));
    ceiling(b, vec3(-w - 1.0, top, z0), vec3(w + 1.0, top + 0.8, z1));
    let bays = [209.0, 215.0, 221.0, 227.0, 233.0, 239.0];
    let mids = [206.0, 212.0, 218.0, 224.0, 230.0, 236.0];
    for s in [-1.0f32, 1.0] {
        // Blind wall below, windows above.
        let (a, c) = (s * w, s * (w + 1.0));
        plain_wall(b, vec3(a.min(c), Y - 0.5, z0), vec3(a.max(c), Y + 7.4, z1));
        b.window_wall(s * w, s, (Y + 7.4, top), (z0, z1), &mids, (2.2, 1.2, 4.2));
        b.gold_band(vec3(s * w, Y + 7.2, z0), vec3(s * w, Y + 7.2, z1), vec3(-s, 0.0, 0.0), 0.5);
        for z in bays {
            b.column(vec3(s * 5.6, Y, z), 11.0, 0.62);
            pilaster(b, s * w, -s, (Y, Y + 7.2), z);
            // Ribs from the columns to the wall.
            let f = Frame3::at(vec3(s * 7.3, Y + 9.4, z));
            b.buf(Mat::StoneDeep, f.at).arch(f, 3.4, 0.5, 0.7, 0.0, PI);
        }
        b.show(Mat::StoneDeep, vec3(s * 5.6 - 0.75, Y + 11.0, z0), vec3(s * 5.6 + 0.75, Y + 12.0, z1));
        b.gold_band(vec3(s * 4.85, Y + 11.25, z0), vec3(s * 4.85, Y + 11.25, z1), vec3(-s, 0.0, 0.0), 0.45);
    }
    for z in [212.0, 224.0, 236.0] {
        b.light_shaft(vec3(8.6, 33.6, z - 3.0), vec3(-2.6, Y + 0.1, z + 5.0), 2.6);
    }
    for (z, s) in [(212.0, 1.0), (212.0, -1.0), (224.0, 1.0), (224.0, -1.0), (236.0, 1.0), (236.0, -1.0)] {
        b.brazier(vec3(s * 4.2, Y, z), 1.15);
    }
    for (i, (s, z, say)) in [(-1.0, 218.0, "say.mural_1"), (1.0, 224.0, "say.mural_2"), (-1.0, 230.0, "say.mural_3")].into_iter().enumerate() {
        b.mural(vec3(s * w, Y + 3.7, z), vec3(-s, 0.0, 0.0), vec2(2.0, 2.7), i);
        b.near(vec3(s * 6.8, Y, z), 2.6, Action::Say(say));
    }
    for (name, x, z, yaw, s) in [
        ("crate", -8.0, 205.2, 0.2, 0.9),
        ("crate", -7.0, 204.6, 0.7, 0.75),
        ("barrel", 7.9, 205.0, 0.0, 0.62),
        ("barrel_small", 6.9, 204.5, 0.4, 0.8),
        ("box", 7.9, 217.8, 0.15, 0.8),
        ("trunk", -7.9, 236.4, 1.5, 1.0),
    ] {
        b.prop(name, vec3(x, Y, z), yaw, s);
    }
    b.prop("rubble", vec3(-9.0, Y, 224.0), 0.0, 0.55);
    for (s, z) in [(-1.0, 218.0), (1.0, 224.0), (-1.0, 230.0)] {
        b.candles(vec3(s * 8.3, Y, z - 2.0), 0.4);
        b.candles(vec3(s * 8.3, Y, z + 2.0), 2.1);
    }
    // Carpet of light leading north.
    b.show(Mat::Gold, vec3(-1.6, Y - 0.05, z0 + 1.0), vec3(-1.45, Y + PROUD, z1 - 1.0));
    b.show(Mat::Gold, vec3(1.45, Y - 0.05, z0 + 1.0), vec3(1.6, Y + PROUD, z1 - 1.0));
    b.portal_wall((-w - 1.0, w + 1.0), (Y, top), (243.0, 247.0), vec2(4.4, 6.2));
    // The next room is wider than this one.
    plain_wall(b, vec3(w + 1.0, Y - 0.6, 243.0), vec3(15.0, top, 247.0));
    plain_wall(b, vec3(-15.0, Y - 0.6, 243.0), vec3(-w - 1.0, top, 247.0));
    b.floor(vec3(-3.0, Y - 0.6, 243.0), vec3(3.0, Y, 247.0));
    for s in [-1.0, 1.0] {
        b.guardian(vec3(s * 5.6, Y, 240.9), PI, 1.15);
        b.banner(vec3(s * 3.7, Y + 8.6, 243.0), -Vec3::Z, 1.5, 4.6);
        for z in [215.0, 227.0] {
            b.banner(vec3(s * 4.85, Y + 11.0, z), vec3(-s, 0.0, 0.0), 1.5, 4.8);
        }
    }
    b.item(Pickup::Medkit, vec3(7.4, Y + 0.6, 239.6));
    b.gems(vec3(-7.3, Y, 212.0), vec3(-7.3, Y, 236.0), 4, 0.0);

    b.checkpoint(vec3(0.0, Y, 207.0), 0.0);
    b.near(vec3(0.0, Y, 207.0), 4.0, Action::Objective("objective.explore_temple"));
    b.near(vec3(0.0, Y, 209.5), 3.0, Action::Say("say.nave"));
    b.go(Move::Walk, vec3(0.0, Y, 243.0));
    b.go(Move::Walk, vec3(0.0, Y, 249.0));
}

/// Height of the balcony: out of reach from the floor, reachable from the top of a block.
const BALCONY: f32 = Y + 4.3;
pub const BLOCK_HALF: Vec3 = vec3(0.7, 0.5, 0.7);

fn puzzle(b: &mut Builder) {
    let (w, top, z0, z1) = (14.0, 33.0, 247.0, 275.0);
    hall_floor(b, vec3(-w - 1.0, Y - 0.6, z0), vec3(w + 7.0, Y, z1));
    ceiling(b, vec3(-w - 1.0, top, z0), vec3(w + 1.0, top + 0.8, z1));
    let windows = [251.5, 257.0, 262.5, 268.0];
    plain_wall(b, vec3(-w - 1.0, Y - 0.5, z0), vec3(-w, Y + 6.8, z1));
    b.window_wall(-w, -1.0, (Y + 6.8, top), (z0, z1), &windows, (2.2, 0.8, 3.4));
    // East wall, open where the alcove is.
    let (a0, a1, ah) = (253.4, 258.6, 3.4);
    plain_wall(b, vec3(w, Y - 0.5, z0), vec3(w + 1.0, Y + 6.8, a0));
    plain_wall(b, vec3(w, Y - 0.5, a1), vec3(w + 1.0, Y + 6.8, z1));
    plain_wall(b, vec3(w, Y + ah, a0), vec3(w + 1.0, Y + 6.8, a1));
    b.window_wall(w, 1.0, (Y + 6.8, top), (z0, z1), &windows, (2.2, 0.8, 3.4));
    plain_wall(b, vec3(w + 1.0, Y - 0.5, a0 - 1.0), vec3(w + 7.0, Y + ah + 1.0, a0));
    plain_wall(b, vec3(w + 1.0, Y - 0.5, a1), vec3(w + 7.0, Y + ah + 1.0, a1 + 1.0));
    plain_wall(b, vec3(w + 6.5, Y - 0.5, a0), vec3(w + 7.5, Y + ah + 1.0, a1));
    plain_wall(b, vec3(w + 0.9, Y + ah, a0), vec3(w + 7.0, Y + ah + 1.0, a1));
    for s in [-1.0, 1.0] {
        b.gold_band(vec3(s * w, Y + 6.5, z0), vec3(s * w, Y + 6.5, z1), vec3(-s, 0.0, 0.0), 0.5);
        // To the west they leave room for the balcony, and the last one carries the niche.
        for (z, h) in if s > 0.0 { [(249.2, 6.5), (264.6, 6.5), (273.6, 6.5)] } else { [(249.2, 6.5), (254.2, 6.5), (273.6, 4.0)] } {
            pilaster(b, s * w, -s, (Y, Y + h), z);
        }
    }
    b.light_shaft(vec3(13.4, 31.0, 257.0), vec3(1.0, Y + 0.1, 268.0), 2.8);
    b.light_shaft(vec3(13.4, 31.0, 251.5), vec3(1.0, Y + 0.1, 260.0), 2.4);
    b.portal_wall((-w - 1.0, w + 1.0), (Y, top), (275.0, 279.0), vec2(4.4, 6.2));
    b.floor(vec3(-3.0, Y - 0.6, 275.0), vec3(3.0, Y, 279.0));

    balcony(b);
    blocks_and_plates(b);
    for (x, z) in [(-4.6, 262.5), (4.6, 262.5), (-4.6, 252.5), (4.6, 252.5)] {
        b.column(vec3(x, Y, z), 13.8, 0.7);
        b.level.block_walls.push(Aabb::around(vec3(x, Y + 1.0, z), vec3(0.8, 1.0, 0.8)));
    }
    b.fire_bowl(vec3(-12.4, Y, 249.0), 1.2, AETHER);
    b.fire_bowl(vec3(12.4, Y, 272.0), 1.2, AETHER);
    b.brazier(vec3(-3.4, Y, 273.6), 1.3);
    b.brazier(vec3(3.4, Y, 273.6), 1.3);
    b.mural(vec3(w, Y + 3.6, 268.6), -Vec3::X, vec2(2.6, 2.4), 3);
    b.near(vec3(0.0, Y, 249.0), 3.0, Action::Objective("objective.open_gate"));
    b.near(vec3(0.0, Y, 249.5), 3.0, Action::Say("say.puzzle"));
    b.near(vec3(-3.6, Y, 256.0), 3.0, Action::Hint("hint.push"));
    let room = Aabb::new(vec3(-w, Y - 1.0, z0), vec3(w, Y + 10.0, z1));
    b.trigger_after(room, Action::Say("say.alcove"), Some(Flag::AlcoveOpen));
    b.trigger_after(room, Action::Say("say.plates_done"), Some(Flag::PlatesHeld));
    b.trigger_after(room, Action::Say("say.gate_opens"), Some(Flag::PuzzleSolved));
    b.trigger_after(room, Action::Objective("objective.pass_gate"), Some(Flag::PuzzleSolved));
    b.item(Pickup::Medkit, vec3(11.8, Y + 0.6, 262.0));
    b.go(Move::Walk, vec3(0.0, Y, 256.0));
    b.go(Move::Walk, vec3(0.0, Y, 269.6));
}

fn balcony(b: &mut Builder) {
    let (x0, x1, z0, z1) = (-14.0, -10.5, 255.6, 264.4);
    b.floor(vec3(x0, BALCONY - 0.5, z0), vec3(x1, BALCONY, z1));
    b.gold_band(vec3(x1, BALCONY - 0.45, z0), vec3(x1, BALCONY - 0.45, z1), Vec3::X, 0.25);
    for z in [z0 + 0.6, z1 - 0.6] {
        b.column(vec3(x1 - 0.55, Y, z), 3.8, 0.34);
        b.level.block_walls.push(Aabb::around(vec3(x1 - 0.55, Y + 1.0, z), vec3(0.5, 1.0, 0.5)));
    }
    b.ledge(vec3(x1, BALCONY, z0 + 0.1), vec3(x1, BALCONY, z1 - 0.1), Vec3::X, true);
    let lever = b.usable(UseKind::Lever, vec3(-13.0, BALCONY, 260.0), Vec3::X, true);
    b.level.levers.push(LeverDef { usable: lever, sets: Flag::AlcoveOpen, needs: None, runs: None });
    b.near(vec3(-9.2, Y, 260.0), 2.4, Action::Hint("hint.block_climb"));
    // Secret niche: a ledge leads there from the balcony, and she drops off its far end.
    let e = |z: f32| vec3(-13.7, BALCONY + 2.4, z);
    let niche = BALCONY + 0.3;
    b.shelf(e(262.8), e(270.9), Vec3::X, false);
    b.floor(vec3(-14.0, niche - 0.6, 269.6), vec3(-10.8, niche, 274.4));
    b.item(Pickup::Secret, vec3(-12.4, niche + 0.8, 272.6));
    b.prop("coins", vec3(-13.2, niche, 272.2), 0.4, 0.9);
    b.candles(vec3(-11.4, niche, 273.8), 0.2);
    b.crystals(vec3(-13.2, niche, 273.6), 0.7, 61);
}

fn blocks_and_plates(b: &mut Builder) {
    for home in [vec3(-1.6, Y, 256.6), vec3(16.6, Y, 256.0)] {
        let half = BLOCK_HALF;
        let c = home + Vec3::Y * half.y;
        let col = b.hull(c - half, c + half, Surface::Stone);
        b.footprints.pop();
        b.level.blocks.push(BlockDef { home: c, half, col });
    }
    // Room left between blocks and walls so she can always reach every side.
    b.level.block_zones.push(Aabb::new(vec3(-12.35, 0.0, 248.7), vec3(12.4, 0.0, 273.0)));
    b.level.block_zones.push(Aabb::new(vec3(12.0, 0.0, 255.0), vec3(17.2, 0.0, 257.0)));
    b.level.block_walls.push(Aabb::around(vec3(0.0, Y + 1.0, 271.4), vec3(0.6, 1.0, 0.6)));
    for (x, z) in [(-8.2, 268.8), (8.2, 268.8)] {
        b.level.plates.push(PlateDef { pos: vec3(x, Y, z), half: 0.95 });
    }
    for (k, s) in [(0, -1.0), (1, 1.0)] {
        let path = [vec3(s * 7.25, Y, 268.8), vec3(s * 2.4, Y, 268.8), vec3(s * 0.6, Y, 270.6)];
        b.conduit(&path, k);
    }
    // The alcove gate drops into the floor.
    let mut m = Model::new();
    let half = vec3(0.14, 1.72, 2.62);
    let g = buf(&mut m, Mat::Gold);
    for k in 0..9 {
        let z = (k as f32 / 8.0 - 0.5) * 2.0 * (half.z - 0.1);
        g.tube(&[vec3(0.0, -half.y, z), vec3(0.0, half.y, z)], 0.06, 0.06, 8);
    }
    for y in [-1.4, 0.0, 1.4] {
        g.bevel_box(Frame3::at(vec3(0.0, y, 0.0)), vec3(0.09, 0.09, half.z), 0.02);
    }
    let model = b.model(m);
    let pos = vec3(14.5, Y + 1.7, 256.0);
    let col = b.hull(pos - half, pos + half, Surface::Metal);
    b.footprints.pop();
    let travel = Vec3::Y * -3.6;
    b.level.gates.push(Gate { model, col, pos, travel, open_when: Some(Flag::AlcoveOpen), shut_when: None, secs: 1.6 });
    // Final lever, and the gate of the puzzle.
    let lever = b.usable(UseKind::Lever, vec3(0.0, Y, 271.4), -Vec3::Z, false);
    b.level.levers.push(LeverDef { usable: lever, sets: Flag::PuzzleSolved, needs: Some(Flag::PlatesHeld), runs: None });
    b.usable(UseKind::Shrine, vec3(9.4, Y, 249.4), Vec3::Z, true);
    b.near(vec3(9.4, Y, 250.2), 2.0, Action::Hint("hint.reset"));
    stone_gate(b, vec3(0.0, Y, 277.0), vec2(4.4, 6.2), Some(Flag::PuzzleSolved), None);
}

/// Slab with a sun disc that sinks into the floor. With `shut` it starts open and closes on that flag.
pub fn stone_gate(b: &mut Builder, foot: Vec3, size: Vec2, open: Option<Flag>, shut: Option<Flag>) {
    let half = vec3(size.x * 0.5 + 0.1, size.y * 0.5 + 0.1, 0.28);
    let mut m = Model::new();
    let stone = b.stone();
    buf(&mut m, stone).bevel_box(Frame3::at(Vec3::ZERO), half, 0.06);
    for s in [-1.0, 1.0] {
        let g = buf(&mut m, Mat::Gold);
        for y in [-0.72, 0.62] {
            g.bevel_box(Frame3::at(vec3(0.0, y * half.y, s * half.z)), vec3(half.x * 0.94, 0.1, 0.05), 0.02);
        }
        let f = Frame3 { at: vec3(0.0, 0.0, s * half.z * 0.9), rot: Quat::from_rotation_x(s * PI * 0.5) };
        g.lathe(f, &[(1.05, 0.0), (1.0, 0.12), (0.74, 0.13), (0.68, 0.05)], 28, true);
        buf(&mut m, Mat::Glow).lathe(f, &[(0.4, 0.04), (0.32, 0.14), (0.0, 0.2)], 20, true);
    }
    let model = b.model(m);
    let pos = foot + Vec3::Y * half.y;
    let col = b.hull(pos - half, pos + half, Surface::Stone);
    b.footprints.pop();
    let travel = Vec3::Y * -(half.y * 2.0 + 0.1);
    b.level.gates.push(Gate { model, col, pos, travel, open_when: open, shut_when: shut, secs: 2.2 });
}

fn guard_hall(b: &mut Builder) {
    let (w, top, z0, z1) = (10.0, 31.0, 279.0, 299.0);
    hall_floor(b, vec3(-w - 1.0, Y - 0.6, z0), vec3(w + 1.0, Y, z1));
    ceiling(b, vec3(-w - 1.0, top, z0), vec3(w + 1.0, top + 0.8, z1));
    for s in [-1.0f32, 1.0] {
        let (a, c) = (s * w, s * (w + 1.0));
        plain_wall(b, vec3(a.min(c), Y - 0.5, z0), vec3(a.max(c), top, z1));
        b.gold_band(vec3(s * w, Y + 6.4, z0), vec3(s * w, Y + 6.4, z1), vec3(-s, 0.0, 0.0), 0.5);
        for z in [283.5, 289.0, 294.5] {
            pilaster(b, s * w, -s, (Y, Y + 6.4), z);
            b.column(vec3(s * 6.4, Y, z), 11.8, 0.6);
        }
        b.guardian(vec3(s * 8.4, Y, 297.0), PI, 1.2);
        b.brazier(vec3(s * 3.6, Y, 280.4), 1.3);
        b.brazier(vec3(s * 3.6, Y, 297.6), 1.3);
        b.ruins(vec3(s * 8.2, Y - 0.05, 286.2), 0.9, 3, (s * 3.0 + 90.0) as u32);
        for z in [286.2, 291.8] {
            b.banner(vec3(s * w, Y + 6.2, z), vec3(-s, 0.0, 0.0), 1.7, 4.4);
        }
    }
    for (name, x, z, yaw, s) in
        [("barrel", 9.0, 280.6, 0.0, 0.62), ("crate", 9.1, 282.0, 0.3, 0.8), ("box", -9.0, 288.9, 0.1, 0.75), ("coins", 9.2, 288.9, 0.0, 0.7)]
    {
        b.prop(name, vec3(x, Y, z), yaw, s);
    }
    // Ends inside the wall of the abyss.
    b.portal_wall((-w - 1.0, w + 1.0), (Y, top), (299.0, 302.6), vec2(4.4, 6.2));
    b.floor(vec3(-3.0, Y - 0.6, 299.0), vec3(3.0, Y, 303.0));
    b.checkpoint(vec3(0.0, Y, 281.4), 0.0);
    b.near(vec3(0.0, Y, 281.4), 3.0, Action::Say("say.guard_hall"));
    let zone = Aabb::new(vec3(-w, Y - 1.0, 285.5), vec3(w, Y + 6.0, 299.0));
    b.level.encounters.push(Encounter { zone, waves: vec![3, 4], seals: Some(Flag::GuardSealed), won: Flag::GuardWon });
    b.spawn(SpawnKind::Brute, vec3(0.0, Y, 294.0), PI, 3);
    b.spawn(SpawnKind::Archer, vec3(-8.2, Y, 292.0), PI, 3);
    b.spawn(SpawnKind::Archer, vec3(8.2, Y, 292.0), PI, 3);
    b.spawn(SpawnKind::Sentinel, vec3(-4.0, Y, 283.0), 0.6, 4);
    b.spawn(SpawnKind::Sentinel, vec3(4.0, Y, 283.0), -0.6, 4);
    b.trigger(zone, Action::Objective("objective.defeat_guardians"));
    b.trigger(zone, Action::Hint("hint.dodge"));
    let hall = Aabb::new(vec3(-w, Y - 1.0, z0), vec3(w, Y + 8.0, 303.0));
    b.trigger_after(hall, Action::Objective("objective.reach_heart"), Some(Flag::GuardWon));
    b.trigger_after(hall, Action::Say("say.guard_won"), Some(Flag::GuardWon));
    stone_gate(b, vec3(0.0, Y, 301.0), vec2(4.4, 6.2), Some(Flag::GuardWon), None);
    b.item(Pickup::Medkit, vec3(-8.4, Y + 0.6, 281.4));
    b.go(Move::Walk, vec3(-1.2, Y, 273.0));
    b.go(Move::Walk, vec3(0.0, Y, 275.0));
    b.go(Move::Walk, vec3(0.0, Y, 282.0));
    b.go(Move::Walk, vec3(0.0, Y, 299.0));
    b.go(Move::Walk, vec3(0.0, Y, 305.5));
}
