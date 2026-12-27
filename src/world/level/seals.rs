//! The two sun seals of the clearing: a grapple crossing with a short climb to the east, stepping stones and vines to the west.
//! Both must be lit before the great door opens, and both routes work in the two directions.
use super::{
    build::{Action, Builder, Conduit, Flag, LeverDef, Mat, Model, Move, PROUD, Power, SUNK, buf},
    parts::AETHER,
    shapes::Frame3,
};
use crate::{
    types::*,
    world::{UseKind, terrain, terrain::Island},
};
use std::f32::consts::PI;

const Y: f32 = super::clearing::Y;
/// Line of each route.
const EAST_Z: f32 = 175.0;
const WEST_Z: f32 = 187.0;
/// Floor of the far side to the west.
const WEST_Y: f32 = Y + 0.4;

pub fn build(b: &mut Builder, isle: &Island) {
    let ground = |x: f32, z: f32| vec3(x, isle.height(vec2(x, z)), z);
    for p in [ground(4.0, 180.0), ground(10.0, 175.5), ground(18.0, 175.4), vec3(25.0, Y, EAST_Z)] {
        b.go(Move::Walk, p);
    }
    east(b);
    for p in [ground(18.0, 175.4), ground(10.0, 175.5), ground(0.0, 180.0), ground(-11.4, 180.6), ground(-18.0, 184.6), vec3(-24.0, Y, WEST_Z)] {
        b.go(Move::Walk, p);
    }
    west(b);
    for p in [ground(-18.0, 184.6), ground(-11.4, 180.6), ground(0.0, 182.0), vec3(0.0, Y, 186.0)] {
        b.go(Move::Walk, p);
    }
}

fn east(b: &mut Builder) {
    let z = EAST_Z;
    b.plinth(vec3(23.0, Y - 0.7, z - 2.0), vec3(28.0, Y, z + 2.0), 3.0);
    b.plinth(vec3(38.9, Y - 0.7, z - 2.0), vec3(43.4, Y, z + 2.0), 3.0);
    let ring = vec3(33.45, Y + 7.7, z);
    // An arch that stands in the pool holds the ring.
    let crown = ring.y + 2.2;
    for side in [-1.0, 1.0] {
        b.column(vec3(ring.x, Y - 2.6, z + side * 4.2), crown - Y + 2.6, 0.6);
    }
    b.solid(Mat::Stone, vec3(ring.x - 0.75, crown, z - 5.2), vec3(ring.x + 0.75, crown + 1.0, z + 5.2));
    for side in [-1.0, 1.0] {
        b.gold_band(vec3(ring.x + side * 0.75, crown + 0.5, z - 5.0), vec3(ring.x + side * 0.75, crown + 0.5, z + 5.0), Vec3::X * side, 0.4);
    }
    b.grapple_facing(ring, 5.5, vec3(ring.x, crown + 0.1, z), Vec3::X);
    let isle = Island {
        discs: vec![(vec3(46.5, Y, z), 8.0)],
        flats: vec![(vec2(44.0, z), 6.5, Y - SUNK)],
        thickets: vec![(vec2(42.2, z + 4.0), 1.7), (vec2(41.8, z - 3.9), 1.8)],
        bumps: 0.15,
        depth: super::cliffs::SKIRT,
        seed: 11.0,
        ..Default::default()
    };
    let (face, top) = (48.0, Y + 5.0);
    b.floor(vec3(face, Y - 3.0, z - 4.0), vec3(face + 5.0, top, z + 4.0));
    for s in [-1.0, 1.0] {
        let c = vec3(face + 0.35, 0.0, z + s * 3.75);
        b.solid(Mat::Stone, vec3(c.x - 0.75, Y - 1.0, c.z - 0.5), vec3(c.x + 0.5, top + 0.35, c.z + 0.5));
        b.gold_band(vec3(c.x - 0.75, top - 0.5, c.z + 0.5), vec3(c.x - 0.75, top - 0.5, c.z - 0.5), -Vec3::X, 0.4);
    }
    terrain::hanging_vines(b, vec3(face, top - 0.6, z - 3.1), vec3(face, top - 0.6, z - 1.7), -Vec3::X, 1.6, 78);
    let edge = face - 0.3;
    b.shelf(vec3(edge, Y + 2.4, z - 2.8), vec3(edge, Y + 2.4, z + 2.0), -Vec3::X, false);
    b.shelf(vec3(edge, Y + 3.8, z - 1.6), vec3(edge, Y + 3.8, z + 3.0), -Vec3::X, false);
    b.lip(vec3(edge, top - 0.4, z - 3.2), vec3(face + 0.1, top, z + 3.2), Vec3::ONE);
    b.ledge(vec3(edge, top, z - 3.2), vec3(edge, top, z + 3.2), -Vec3::X, true);
    // Step to come down on the side.
    b.solid(Mat::Stone, vec3(face, Y - 2.0, z + 4.0), vec3(face + 2.6, Y + 2.6, z + 6.4));
    seal(b, vec3(face + 2.6, top, z), -Vec3::X, Flag::EastSeal, None);
    b.near(vec3(46.0, Y, z), 3.0, Action::Say("say.seal_east"));
    b.guardian(vec3(face + 3.8, top, z - 2.6), -PI * 0.5, 0.55);
    b.grove(&isle, &[(43.6, z - 5.4, 0.9), (44.0, z + 5.6, 0.8)], 1.9);
    b.item(Pickup::Medkit, vec3(44.4, Y + 0.6, z - 3.6));
    b.gems(vec3(29.2, Y - 0.6, z), vec3(37.7, Y - 0.6, z), 5, -0.2);
    super::cliffs::finish_island(b, &isle, 4);

    let e = |y: f32, z: f32| vec3(edge, y, z);
    b.go(Move::Walk, vec3(27.6, Y, z));
    b.leg(Move::Swing, vec3(27.6, Y, z), ring);
    b.go(Move::Swing, vec3(39.6, Y, z));
    b.go(Move::Walk, vec3(46.7, Y, z - 1.4));
    b.go(Move::Grab, e(Y + 2.4, z - 1.4));
    b.go(Move::Shimmy, e(Y + 2.4, z));
    b.go(Move::Hop, e(Y + 3.8, z));
    b.go(Move::Hop, e(top, z));
    b.go(Move::Mantle, vec3(face + 0.45, top, z));
    b.go(Move::Walk, vec3(face + 1.4, top, z));
    b.go(Move::Walk, vec3(face + 1.3, top, z + 3.4));
    b.go(Move::Drop, vec3(face + 1.3, Y + 2.6, z + 5.2));
    b.go(Move::Drop, vec3(face - 1.4, Y, z + 5.2));
    b.go(Move::Walk, vec3(42.0, Y, z + 0.4));
    b.go(Move::Walk, vec3(39.3, Y, z));
    b.leg(Move::Swing, vec3(39.3, Y, z), ring);
    b.go(Move::Swing, vec3(27.2, Y, z));
}

/// Slabs on the way to the west, from the clearing outwards.
const STONES: [(f32, f32); 4] = [(-33.4, -29.8), (-39.2, -35.2), (-44.8, -41.0), (-50.2, -46.6)];

fn west(b: &mut Builder) {
    let z = WEST_Z;
    b.plinth(vec3(-28.0, Y - 0.7, z - 2.0), vec3(-22.0, Y, z + 2.0), 3.0);
    // One easy hop after the other: this is where jumping is learnt.
    for (x0, x1) in STONES {
        b.plinth(vec3(x0, WEST_Y - 0.7, z - 2.0), vec3(x1, WEST_Y, z + 2.0), 3.0);
    }
    let isle = Island {
        discs: vec![(vec3(-59.0, WEST_Y, z), 7.3)],
        flats: vec![(vec2(-56.0, z), 6.5, WEST_Y - SUNK)],
        thickets: vec![(vec2(-56.2, z + 4.0), 2.1)],
        bumps: 0.15,
        depth: super::cliffs::SKIRT,
        seed: 12.0,
        ..Default::default()
    };
    b.plinth(vec3(-56.0, WEST_Y - 0.7, z - 2.0), vec3(-52.0, WEST_Y, z + 2.0), 3.0);
    let (face, top) = (-60.0, WEST_Y + 5.4);
    b.floor(vec3(face - 5.4, Y - 3.0, z - 3.6), vec3(face, top, z + 3.6));
    b.vines(vec3(face, WEST_Y + 2.75, z), Vec3::X, 1.7, 2.65, true);
    b.ledge(vec3(face, top, z - 2.0), vec3(face, top, z + 1.9), Vec3::X, true);
    b.solid(Mat::Stone, vec3(face, Y - 2.0, z + 2.0), vec3(face + 2.4, WEST_Y + 2.7, z + 4.6));
    seal(b, vec3(face - 3.0, top, z), Vec3::X, Flag::WestSeal, None);
    b.near(vec3(face - 2.0, top, z), 2.4, Action::Say("say.seal_west"));
    b.guardian(vec3(face - 4.4, top, z - 2.4), PI * 0.5, 0.55);
    b.candles(vec3(face - 3.6, top, z + 1.6), 0.6);
    b.grove(&isle, &[(-55.4, z - 4.8, 0.85), (-57.4, z + 6.0, 0.7)], 1.9);
    b.item(Pickup::Medkit, vec3(-57.4, WEST_Y + 0.6, z - 4.0));
    b.gems(vec3(-59.4, WEST_Y + 1.0, z), vec3(-59.4, WEST_Y + 4.0, z), 3, 0.0);
    super::cliffs::finish_island(b, &isle, 4);

    b.go(Move::Walk, vec3(-27.6, Y, z));
    for (x0, x1) in STONES {
        b.go(Move::Jump, vec3(x1 - 0.8, WEST_Y, z));
        b.go(Move::Walk, vec3(x0 + 0.4, WEST_Y, z));
    }
    b.go(Move::Jump, vec3(-52.8, WEST_Y, z));
    b.go(Move::Walk, vec3(-59.2, WEST_Y, z));
    b.go(Move::Vines, vec3(face, top, z));
    b.go(Move::Mantle, vec3(face - 0.45, top, z));
    b.go(Move::Walk, vec3(face - 1.8, top, z));
    b.go(Move::Walk, vec3(face - 0.6, top, z + 3.0));
    b.go(Move::Drop, vec3(face + 1.2, WEST_Y + 2.7, z + 3.2));
    b.go(Move::Drop, vec3(face + 3.8, WEST_Y, z + 3.0));
    b.go(Move::Walk, vec3(-52.4, WEST_Y, z));
    for (x0, x1) in STONES.into_iter().rev() {
        b.go(Move::Jump, vec3(x0 + 0.8, WEST_Y, z));
        b.go(Move::Walk, vec3(x1 - 0.4, WEST_Y, z));
    }
    b.go(Move::Jump, vec3(-27.2, Y, z));
}

/// Lever with its emblem and the beam that shows from everywhere that it is lit.
pub fn seal(b: &mut Builder, foot: Vec3, facing: Vec3, flag: Flag, needs: Option<Flag>) {
    let lever = b.usable(UseKind::Lever, foot, facing, needs.is_none());
    b.level.levers.push(LeverDef { usable: lever, sets: flag, needs, runs: None });
    b.level.lamps.push(PointLight { pos: foot + Vec3::Y * 1.6, color: AETHER * 0.6, radius: 6.0 });
    let back = foot - facing * 1.1;
    b.buf(Mat::Gold, back).lathe(Frame3::at(back), &[(1.15, PROUD), (0.95, PROUD)], 32, false);
    let disc = |mat: Mat| {
        let mut m = Model::new();
        buf(&mut m, mat).lathe(Frame3::at(back), &[(0.86, PROUD), (0.3, PROUD)], 32, false);
        m
    };
    let mut lit = disc(Mat::Glow);
    let g = buf(&mut lit, Mat::Shaft);
    g.tint = vec3(0.6, 1.0, 1.0);
    for k in 0..3 {
        let side = Quat::from_rotation_y(k as f32 / 3.0 * PI) * Vec3::X * 1.1;
        let up = Vec3::Y * 46.0;
        let p = [back - side, back + side, back + side + up, back - side + up];
        g.quad(p, side.cross(up).normalize(), [[0.0, 0.02], [1.0, 0.02], [1.0, 1.0], [0.0, 1.0]], [1.0; 4]);
    }
    let models = [b.model(disc(Mat::Rune)), b.model(lit)];
    b.level.conduits.push(Conduit { models, at: back, path: vec![], power: Power::Flag(flag) });
}

/// Emblems over the great door that repeat the state of the seals.
pub fn door_emblems(b: &mut Builder, at: Vec3, spread: f32) {
    for (side, flag) in [(-1.0, Flag::WestSeal), (1.0, Flag::EastSeal)] {
        emblem(b, at + Vec3::X * side * spread, flag);
    }
}
/// Sun on a wall that faces -Z. It shines once the flag is set.
pub fn emblem(b: &mut Builder, at: Vec3, flag: Flag) {
    let f = Frame3 { at, rot: Quat::from_rotation_x(-PI * 0.5) };
    b.buf(Mat::Gold, f.at).lathe(f, &[(1.0, 0.0), (0.94, 0.14), (0.72, 0.16), (0.68, 0.06)], 28, true);
    let mut disc = |mat: Mat| {
        let mut m = Model::new();
        buf(&mut m, mat).lathe(f, &[(0.66, 0.05), (0.4, 0.12), (0.0, 0.16)], 24, true);
        b.model(m)
    };
    let models = [disc(Mat::Rune), disc(Mat::Glow)];
    b.level.conduits.push(Conduit { models, at: f.at, path: vec![], power: Power::Flag(flag) });
}
