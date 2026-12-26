//! Temple clearing (first fight) and everything of the temple that is only seen from outside.
use super::{
    build::{Aabb, Action, Area, Builder, Encounter, Flag, Footprint, Gate, Mat, Model, Move, PROUD, SUNK, buf},
    parts::AETHER,
    shapes::{Buf, Frame3},
};
use crate::{
    types::*,
    world::{SpawnKind, Watch, physics::Surface, terrain, terrain::Island},
};
use std::f32::consts::{PI, TAU};

pub const Y: f32 = 18.0;
pub const TEMPLE_Y: f32 = 19.2;
const CENTER: Vec3 = vec3(0.0, Y, 174.0);

pub fn build(b: &mut Builder) {
    b.area = Area::Clearing;
    let isle = meadow();
    plaza(b, &isle);
    fight(b);
    patrols(b, &isle);
    super::seals::build(b, &isle);
    b.area = Area::Exterior;
    facade(b);
    b.area = Area::Shell;
    massing(b);
    mountain(b);
}

/// Terrain of the clearing.
fn meadow() -> Island {
    Island {
        discs: vec![(vec3(0.0, Y, 166.5), 12.0), (vec3(0.0, Y, 177.0), 25.0)],
        flats: vec![
            (vec2(0.0, 153.0), 5.0, Y - SUNK),
            (vec2(0.0, 174.0), 12.5, Y - SUNK),
            (vec2(0.0, 194.0), 12.0, Y - SUNK),
            (vec2(-15.0, 194.0), 7.0, Y - SUNK),
            (vec2(15.0, 194.0), 7.0, Y - SUNK),
            (vec2(24.0, 175.0), 4.0, Y - SUNK),
            (vec2(-23.0, 187.0), 4.0, Y - SUNK),
        ],
        paths: vec![
            (vec![vec2(0.0, 156.0), vec2(0.0, 166.0)], 1.9),
            (vec![vec2(0.0, 182.0), vec2(0.0, 198.0)], 2.2),
            (vec![vec2(-11.0, 176.0), vec2(-18.0, 184.0), vec2(-24.0, 187.0)], 1.0),
            (vec![vec2(11.0, 175.5), vec2(24.0, 175.0)], 1.0),
        ],
        thickets: vec![
            (vec2(15.0, 180.6), 2.2),
            (vec2(17.2, 178.3), 2.3),
            (vec2(-18.4, 179.4), 2.5),
            (vec2(-15.6, 186.4), 2.2),
            (vec2(-15.2, 174.2), 2.0),
        ],
        depth: 34.0,
        seed: 5.0,
        ..Default::default()
    }
}

fn plaza(b: &mut Builder, isle: &Island) {
    b.checkpoint(vec3(0.0, Y, 155.0), 0.0);
    // Round paved court with a sun in the middle.
    let f = Frame3::at(CENTER);
    b.buf(Mat::Paving, CENTER).lathe(f, &[(9.6, 0.06), (0.0, 0.06)], 48, false);
    b.buf(Mat::Stone, CENTER).lathe(f, &[(10.6, -0.3), (10.6, 0.09), (9.6, 0.09)], 48, false);
    b.buf(Mat::Gold, CENTER).lathe(f, &[(6.6, 0.06 + PROUD), (6.2, 0.06 + PROUD)], 48, false);
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        let len = if k % 2 == 0 { 2.6 } else { 1.6 };
        let f = Frame3::yaw(CENTER + vec3(a.sin(), 0.0, a.cos()) * (2.0 + len * 0.5) + Vec3::Y * 0.055, a);
        b.show_at(Mat::Gold, f, vec3(0.16, 0.03, len * 0.5), Vec3::ONE);
    }
    b.buf(Mat::Gold, CENTER).lathe(f, &[(1.7, 0.09), (0.0, 0.13)], 32, true);
    let mut g = Buf::default();
    g.lathe(f, &[(10.6, -0.3), (10.6, 0.09), (9.6, 0.09), (9.6, 0.06), (0.0, 0.06)], 32, false);
    b.mesh_hull(&g, Surface::Stone);
    // Eight turned squares: grass grows up to the round rim, but not through it.
    for k in 0..8 {
        b.footprints.push(Footprint { center: vec2(CENTER.x, CENTER.z), half: Vec2::splat(8.0), yaw: k as f32 / 32.0 * TAU, y: Y + 0.06 });
    }

    // Ring of columns, whole and broken: cover for the fight.
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * TAU;
        let p = CENTER + vec3(a.sin(), 0.0, a.cos()) * 13.2 - Vec3::Y * 0.1;
        match k {
            0 | 11 | 5 | 6 => b.column(p, 6.2, 0.5),
            2 | 9 => b.broken_column(p, 1.5, 0.55, k),
            _ => b.broken_column(p, 2.4 + terrain::hash(k, 1, 1) * 2.0, 0.52, k),
        }
    }
    for (x, z, s) in [(-8.0, 164.5, 1.5), (8.6, 183.0, 1.4), (17.5, 171.0, 1.5)] {
        b.ruins(vec3(x, isle.height(vec2(x, z)) - 0.05, z), s, 5, (x * 7.0 + z) as u32);
    }
    b.grove(isle, &[(-10.5, 158.0, 1.3), (10.8, 160.0, 1.45), (-20.5, 171.0, 1.5), (20.6, 180.0, 1.55), (-15.4, 189.4, 1.2), (18.5, 163.6, 1.0)], 0.7);
    b.crystals(vec3(-16.0, isle.height(vec2(-16.0, 163.0)) - 0.1, 163.0), 1.5, 21);
    b.crystals(vec3(21.5, isle.height(vec2(21.5, 172.0)) - 0.1, 172.0), 1.2, 22);
    b.near(vec3(0.0, Y, 156.0), 4.0, Action::Say("say.clearing"));
    b.near(vec3(0.0, Y, 156.0), 4.0, Action::Objective("objective.reach_temple"));
    // Secret: between the left colossus and the facade.
    b.item(Pickup::Secret, vec3(-17.0, TEMPLE_Y + 0.8, 198.4));
    b.item(Pickup::Medkit, vec3(9.4, Y + 0.6, 161.0));
    b.item(Pickup::Medkit, vec3(-13.0, isle.height(vec2(-13.0, 182.0)) + 0.6, 182.0));
    b.gems(vec3(-12.0, Y, 177.0), vec3(-19.0, isle.height(vec2(-19.0, 186.0)), 186.0), 4, 0.0);
    b.go(Move::Walk, vec3(0.0, Y, 164.0));
    b.go(Move::Walk, vec3(0.0, Y, 186.0));
    super::cliffs::finish_island(b, isle, 12);
}

fn fight(b: &mut Builder) {
    let s = SpawnKind::Sentinel;
    b.spawn(s, vec3(-4.0, Y + 0.06, 180.0), PI, 1);
    b.spawn(s, vec3(4.0, Y + 0.06, 180.0), PI, 1);
    b.spawn(s, vec3(-7.5, Y + 0.06, 172.0), 1.6, 2);
    b.spawn(s, vec3(7.5, Y + 0.06, 172.0), -1.6, 2);
    b.spawn(SpawnKind::Archer, vec3(-7.0, TEMPLE_Y, 197.0), PI, 2);
    b.spawn(SpawnKind::Archer, vec3(7.0, TEMPLE_Y, 197.0), PI, 2);
    let zone = Aabb::new(vec3(-12.0, Y - 2.0, 166.0), vec3(12.0, Y + 5.0, 190.0));
    b.level.encounters.push(Encounter { zone, waves: vec![1, 2], seals: None, won: Flag::ClearingWon });
    b.trigger(zone, Action::Say("say.guardians"));
    b.trigger(zone, Action::Hint("hint.shoot"));
    b.trigger(zone, Action::Objective("objective.defeat_guardians"));
    let after = Aabb::new(vec3(-30.0, Y - 2.0, 150.0), vec3(30.0, Y + 8.0, 202.0));
    b.checkpoint_after(vec3(0.0, Y + 0.06, 168.0), 0.0, after, Some(Flag::ClearingWon));
    b.trigger_after(after, Action::Say("say.seals"), Some(Flag::ClearingWon));
    b.trigger_after(after, Action::Objective("objective.light_seals"), Some(Flag::ClearingWon));
    let sky = Aabb::new(vec3(-80.0, Y - 4.0, 150.0), vec3(80.0, Y + 14.0, 202.0));
    b.trigger_after(sky, Action::Say("say.door_opens"), Some(Flag::DoorOpen));
    b.trigger_after(sky, Action::Objective("objective.enter_temple"), Some(Flag::DoorOpen));
}

/// Guardians on watch beside the tall grass, on the way to both side islands. They get up with their backs to Kaia as soon as the fight
/// is over, unless she stands next to them.
fn patrols(b: &mut Builder, isle: &Island) {
    let on = |x: f32, z: f32| vec3(x, isle.height(vec2(x, z)), z);
    let (east, west) = (6, 7);
    b.sentry(SpawnKind::Sentinel, on(19.0, 175.2), east, Watch::Round(on(21.6, 175.1), on(14.2, 175.4)));
    b.sentry(SpawnKind::Sentinel, on(-19.2, 184.1), west, Watch::Round(on(-21.4, 185.9), on(-14.6, 180.2)));
    b.sentry(SpawnKind::Archer, on(-21.4, 176.8), west, Watch::Post(on(-19.5, 185.0), on(-10.0, 174.0)));
    // The whole clearing except the surroundings of the places where they rest, which lie outside the ring of columns.
    let (lo, hi) = (vec3(-32.0, Y - 4.0, 150.0), vec3(32.0, Y + 8.0, 202.0));
    for (zone, a, c) in [(east, vec2(12.0, 168.5), vec2(26.0, 182.0)), (west, vec2(-28.0, 170.0), vec2(-12.5, 191.0))] {
        for around in [(lo, hi.with_x(a.x)), (lo.with_x(c.x), hi), (lo, hi.with_z(a.y)), (lo.with_z(c.y), hi)] {
            b.trigger_after(Aabb::new(around.0, around.1), Action::Wake(zone), Some(Flag::ClearingWon));
        }
    }
}

fn facade(b: &mut Builder) {
    let (x, top) = (21.0, 41.0);
    // Podium with a flight of steps in the middle.
    b.stairs(-7.0, 7.0, vec2(191.4, Y), vec2(194.2, TEMPLE_Y), 6);
    for s in [-1.0, 1.0] {
        let (a, c) = (vec3(s * 7.0, Y - 2.0, 191.4), vec3(s * x, TEMPLE_Y, 200.5));
        b.solid(Mat::Stone, a.min(c), a.max(c));
        let (left, right) = ((s * 7.0f32).min(s * x), (s * 7.0f32).max(s * x));
        b.gold_band(vec3(left, TEMPLE_Y - 0.45, 191.4), vec3(right, TEMPLE_Y - 0.45, 191.4), -Vec3::Z, 0.3);
        b.guardian(vec3(s * 17.0, TEMPLE_Y, 195.6), PI, 2.3);
        b.brazier(vec3(s * 5.9, TEMPLE_Y, 195.0), 1.5);
    }
    b.floor(vec3(-7.05, Y - 2.0, 194.1), vec3(7.05, TEMPLE_Y, 203.0));
    // Portico.
    for px in [-12.6, -8.6, -4.6, 4.6, 8.6, 12.6] {
        b.column(vec3(px, TEMPLE_Y, 196.6), 12.6, 0.85);
    }
    let y = TEMPLE_Y + 12.6;
    b.show(Mat::Stone, vec3(-14.4, y, 195.2), vec3(14.4, y + 1.3, 201.0));
    b.gold_band(vec3(-14.2, y + 0.3, 195.2), vec3(14.2, y + 0.3, 195.2), -Vec3::Z, 0.7);
    b.show(Mat::Stone, vec3(-14.9, y + 1.3, 194.8), vec3(14.9, y + 1.7, 201.0));
    pediment(b, vec3(0.0, y + 1.7, 195.4), 14.6, 5.2, 5.4);
    // Main wall with the great door.
    b.portal_wall((-x, x), (TEMPLE_Y, top), (200.0, 203.0), vec2(6.4, 9.6));
    b.show(Mat::Stone, vec3(-x, Y - 14.0, 200.0), vec3(x, TEMPLE_Y - 0.2, 203.0));
    for s in [-1.0, 1.0] {
        b.solid(Mat::Stone, vec3(s * 16.8 - 4.8, Y - 12.0, 199.2), vec3(s * 16.8 + 4.8, TEMPLE_Y + 0.3, 208.0));
        tower(b, vec3(s * 17.2, TEMPLE_Y, 203.8), 4.0, 27.0);
        b.banner(vec3(s * 10.6, TEMPLE_Y + 10.4, 200.0), -Vec3::Z, 2.3, 7.0);
    }
    b.gold_band(vec3(-x + 0.1, top - 1.6, 200.0), vec3(x - 0.1, top - 1.6, 200.0), -Vec3::Z, 0.9);
    b.show(Mat::Stone, vec3(-x - 0.5, top, 199.4), vec3(x + 0.5, top + 0.8, 204.0));
    door(b);
    super::seals::door_emblems(b, vec3(0.0, TEMPLE_Y + 11.1, 199.98), 1.5);
    b.near(vec3(0.0, TEMPLE_Y, 197.0), 4.0, Action::Say("say.threshold"));
    b.go(Move::Walk, vec3(0.0, Y, 190.6));
    b.go(Move::Walk, vec3(0.0, TEMPLE_Y, 196.0));
    b.go(Move::Walk, vec3(0.0, TEMPLE_Y, 206.0));
}

/// Triangular gable with the emblem of the rising sun.
fn pediment(b: &mut Builder, at: Vec3, half: f32, h: f32, depth: f32) {
    let (l, r, t) = (at - Vec3::X * half, at + Vec3::X * half, at + Vec3::Y * h);
    let back = Vec3::Z * depth;
    let g = b.buf(Mat::Stone, at);
    let uv = |p: Vec3| [p.x / 4.0, -p.y / 4.0];
    g.quad([l, r, t, t], -Vec3::Z, [uv(l), uv(r), uv(t), uv(t)], [0.9, 0.9, 1.0, 1.0]);
    for (p, s) in [(l, -1.0), (r, 1.0)] {
        let n = vec3(s * h, half, 0.0).normalize();
        b.buf(Mat::Stone, at).quad([p, t, t + back, p + back], n, [[0.0, 0.0], [4.0, 0.0], [4.0, 1.5], [0.0, 1.5]], [1.0; 4]);
        let mid = (p + t) * 0.5 - Vec3::Z * 0.15;
        let d = t - p;
        let rot = Quat::from_rotation_z(d.y.atan2(d.x));
        b.show_at(Mat::Gold, Frame3 { at: mid, rot }, vec3(d.length() * 0.5, 0.24, 0.3), Vec3::ONE);
    }
    let sun = at + Vec3::Y * h * 0.36 - Vec3::Z * 0.12;
    let f = Frame3 { at: sun, rot: Quat::from_rotation_x(-PI * 0.5) };
    b.buf(Mat::Gold, at).lathe(f, &[(1.0, 0.0), (0.92, 0.2), (0.0, 0.34)], 28, true);
    b.buf(Mat::Glow, at).lathe(f, &[(0.5, 0.33), (0.0, 0.42)], 20, true);
    for k in 0..9 {
        let a = (k as f32 - 4.0) * 0.36;
        let d = vec3(a.sin(), a.cos(), 0.0);
        let f = Frame3 { at: sun + d * 1.7, rot: Quat::from_rotation_z(-a) };
        b.show_at(Mat::Gold, f, vec3(0.09, if k % 2 == 0 { 0.5 } else { 0.34 }, 0.08), Vec3::ONE);
    }
}

/// Square tower crowned by a golden dome.
fn tower(b: &mut Builder, base: Vec3, half: f32, h: f32) {
    let mut y = base.y;
    for (k, (w, seg)) in [(half, 0.5), (half * 0.88, 0.32), (half * 0.76, 0.18)].into_iter().enumerate() {
        let top = y + h * seg;
        let (lo, hi) = (vec3(base.x - w, y, base.z - w), vec3(base.x + w, top, base.z + w));
        b.show(Mat::Stone, lo, hi);
        if k == 0 {
            b.hull(lo, hi, Surface::Stone);
        }
        b.show(Mat::Stone, vec3(base.x - w - 0.3, top - 0.5, base.z - w - 0.3), vec3(base.x + w + 0.3, top, base.z + w + 0.3));
        // The frieze reaches the cornice: a strip of wall between them would be thinner than a pixel from afar.
        let y0 = top - 1.05;
        b.gold_band(vec3(base.x - w, y0, base.z - w), vec3(base.x + w, y0, base.z - w), -Vec3::Z, 0.6);
        for s in [-1.0, 1.0] {
            let n = vec3(s, 0.0, 0.0);
            b.gold_band(vec3(base.x + s * w, y0, base.z - w), vec3(base.x + s * w, y0, base.z + w), n, 0.6);
        }
        if k < 2 {
            let f = Frame3::at(vec3(base.x, y + (top - y) * 0.45, base.z - w - 0.02));
            b.show(Mat::Glow, f.at + vec3(-0.35, -(top - y) * 0.16, -0.02), f.at + vec3(0.35, (top - y) * 0.16, 0.05));
            b.buf(Mat::Gold, f.at).arch(Frame3::at(f.at + Vec3::Y * (top - y) * 0.16), 0.9, 0.2, 0.2, 0.0, PI);
        }
        y = top;
    }
    b.dome(vec3(base.x, y, base.z), half * 0.62, 1.6);
}

/// Body of the temple behind the facade, seen from the cliffs and from the arena.
fn massing(b: &mut Builder) {
    let s = Mat::Stone;
    for side in [-1.0f32, 1.0] {
        let (a, c) = (side * 10.05, side * 19.0);
        b.show(s, vec3(a.min(c), 0.0, 203.0), vec3(a.max(c), 37.4, 245.0));
    }
    b.show(s, vec3(-19.1, 35.9, 203.0), vec3(19.1, 37.5, 245.1));
    b.show(s, vec3(-23.0, -4.0, 245.0), vec3(23.0, 35.3, 300.0));
    b.show(s, vec3(-21.0, -6.0, 300.0), vec3(21.0, 42.3, 357.0));
    b.dome(vec3(0.0, 37.5, 226.0), 11.0, 5.0);
    b.dome(vec3(-13.0, 35.0, 262.0), 6.0, 2.5);
    b.dome(vec3(13.0, 35.0, 262.0), 6.0, 2.5);
    b.dome(vec3(0.0, 35.0, 284.0), 7.0, 3.0);
    for z in [212.0, 226.0, 240.0, 256.0, 272.0, 288.0, 308.0, 324.0, 340.0] {
        let w = if z < 245.0 {
            19.0
        } else if z < 300.0 {
            23.0
        } else {
            21.0
        };
        for side in [-1.0, 1.0] {
            let c = vec3(side * (w + 0.8), 0.0, z);
            b.show(s, vec3(c.x - 1.1, -8.0, z - 1.3), vec3(c.x + 1.1, 30.0, z + 1.3));
            b.show(Mat::Gold, vec3(c.x - 0.9, 30.0, z - 1.0), vec3(c.x + 0.9, 30.6, z + 1.0));
        }
    }
    // Great tower that holds the climbing shaft, and the drum of the arena on top of the mountain.
    let f = Frame3::at(vec3(0.0, 0.0, 367.0));
    let g = b.buf(s, f.at);
    g.ground_shade = 0.25;
    g.lathe(f, &[(14.5, 0.0), (14.5, 30.0), (13.2, 31.0), (13.2, 41.0), (14.2, 41.5), (14.2, 43.0), (12.8, 43.0)], 40, false);
    g.ground_shade = 0.0;
    for y in [30.2, 40.2] {
        b.ring(vec3(0.0, y, 367.0), if y < 35.0 { 14.5 } else { 13.2 }, 0.8);
    }
}

fn mountain(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(0.0, 14.0, 222.0), 34.0), (vec3(0.0, 15.0, 300.0), 37.0), (vec3(0.0, 21.0, 360.0), 38.0), (vec3(0.0, 24.0, 404.0), 36.0)],
        bumps: 2.4,
        depth: 90.0,
        seed: 7.0,
        step: 2.0,
        solid: false,
        grass: 0.0,
        ..Default::default()
    };
    let spots: Vec<(f32, f32, f32)> = (0..70)
        .map(|k| {
            let (u, v) = (terrain::hash(k, 15, 1), terrain::hash(k, 16, 2));
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            (side * (24.5 + v * 10.0), 208.0 + u * 210.0, 1.7 + terrain::hash(k, 17, 3) * 1.4)
        })
        .filter(|(x, z, _)| isle.sdf(vec2(*x, *z)) < -1.5)
        .collect();
    b.grove(&isle, &spots, 0.2);
    isle.build(b);
    for (z, side) in [(214.0, -1.0), (236.0, 1.0), (276.0, -1.0), (330.0, 1.0), (396.0, -1.0)] {
        let mut x = 20.0;
        while isle.sdf(vec2(x * side, z)) < -0.6 && x < 60.0 {
            x += 0.3;
        }
        let at = vec3(x * side, isle.height(vec2(x * side, z)) + 0.3, z);
        terrain::waterfall(b, at, vec3(side, 0.0, 0.0), 6.5, 80.0);
    }
}

/// The great door sinks into the floor once the guardians fall.
fn door(b: &mut Builder) {
    let mut m = Model::new();
    let half = vec3(3.2, 4.85, 0.3);
    buf(&mut m, Mat::Stone).bevel_box(Frame3::at(Vec3::ZERO), half, 0.06);
    let g = buf(&mut m, Mat::Gold);
    for s in [-1.0, 1.0] {
        for (x, w) in [(0.12, 0.08), (3.0, 0.12)] {
            g.bevel_box(Frame3::at(vec3(s * x, 0.0, -0.3)), vec3(w, 4.8, 0.07), 0.03);
        }
        for y in [-4.4, -1.6, 1.2] {
            g.bevel_box(Frame3::at(vec3(s * 1.55, y, -0.3)), vec3(1.45, 0.1, 0.06), 0.03);
        }
    }
    let f = Frame3 { at: vec3(0.0, 1.9, -0.28), rot: Quat::from_rotation_x(-PI * 0.5) };
    g.lathe(f, &[(1.5, 0.0), (1.42, 0.14), (1.1, 0.16), (1.02, 0.08)], 32, true);
    buf(&mut m, Mat::Glow).lathe(f, &[(0.62, 0.05), (0.5, 0.2), (0.0, 0.28)], 24, true);
    let model = b.model(m);
    // Close behind the frame: a deep reveal is a slit thinner than a pixel from the other end of the clearing.
    let pos = vec3(0.0, TEMPLE_Y + 4.85, 200.62);
    let col = b.hull(pos - half, pos + half, Surface::Stone);
    b.level.gates.push(Gate { model, col, pos, travel: Vec3::Y * -9.9, open_when: Some(Flag::DoorOpen), shut_when: None, secs: 4.0 });
    b.level.lamps.push(PointLight { pos: pos + vec3(0.0, 1.9, -1.5), color: AETHER, radius: 7.0 });
}
