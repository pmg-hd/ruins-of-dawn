//! Flooded hall crossed by swinging, and the climbing shaft that follows it.
use super::{
    build::{Aabb, Action, Area, Builder, Mat, Model, Move, Mover, PROUD, buf},
    clearing::TEMPLE_Y,
    parts::AETHER,
    shapes::Frame3,
    temple::{ceiling, pilaster, plain_wall},
};
use crate::{
    types::*,
    world::{CameraHint, physics::Surface},
};
use std::f32::consts::TAU;

const Y: f32 = TEMPLE_Y;
/// Floor after the poles, and bottom of the shaft.
const F: f32 = 19.6;
/// Bottom of the flooded hall, and the water in it. Whoever falls gets wet and walks back up.
const DEEP: f32 = 16.4;
const LAKE: f32 = 16.95;
/// Top floor of the shaft.
pub const TOP: f32 = 44.6;

pub fn build(b: &mut Builder) {
    b.area = Area::Abyss;
    abyss(b);
    b.area = Area::Shaft;
    shaft(b);
}

fn abyss(b: &mut Builder) {
    let (w, top, z0, z1) = (17.0, 42.0, 303.0, 355.0);
    for s in [-1.0f32, 1.0] {
        let (a, c) = (s * w, s * (w + 1.0));
        plain_wall(b, vec3(a.min(c), DEEP - 0.7, z0 - 0.1), vec3(a.max(c), Y + 9.0, z1 + 0.1));
        plain_wall(b, vec3(a.min(c), Y + 9.0, z0 - 0.1), vec3(a.max(c), top, z1 + 0.1));
        for y in [Y - 0.6, Y + 9.0] {
            b.gold_band(vec3(s * w, y, z0), vec3(s * w, y, z1), vec3(-s, 0.0, 0.0), 0.6);
        }
        for z in [308.0, 316.0, 324.0, 332.0, 340.0, 348.0] {
            pilaster(b, s * w, -s, (DEEP, Y + 9.0), z);
            pilaster(b, s * w, -s, (Y + 9.6, top), z);
        }
        for z in [312.0, 328.0, 344.0] {
            b.mural(vec3(s * w, Y + 4.2, z), vec3(-s, 0.0, 0.0), vec2(2.1, 3.0), (z / 16.0) as usize % 4);
        }
    }
    ceiling(b, vec3(-w - 1.0, top, z0), vec3(w + 1.0, top + 0.8, z1));
    for (x, z) in [(6.0, 314.0), (-5.0, 331.0), (4.0, 346.0)] {
        b.light_shaft(vec3(x + 4.0, top, z - 4.0), vec3(x - 4.0, DEEP + 0.1, z + 4.0), 4.0);
    }
    b.floor(vec3(-w, DEEP - 0.8, z0), vec3(w, DEEP, z1));
    let p = [vec3(-w, LAKE, z0), vec3(-w, LAKE, z1), vec3(w, LAKE, z1), vec3(w, LAKE, z0)];
    b.buf(Mat::Water, vec3(0.0, LAKE, 330.0)).quad(p, Vec3::Y, [[LAKE - DEEP, 0.0]; 4], [1.0; 4]);
    // Steps on both sides lead from the water back to where the crossing starts.
    for s in [-1.0f32, 1.0] {
        const N: usize = 8;
        let (from, to) = (7.0, 13.4);
        for k in 0..N {
            let (x, y) = (from + (to - from) * k as f32 / N as f32, Y - (Y - DEEP) * (k + 1) as f32 / (N + 1) as f32);
            let end = from + (to - from) * (k + 1) as f32 / N as f32;
            b.solid(Mat::StoneDeep, vec3((s * x).min(s * end), DEEP, z0), vec3((s * x).max(s * end), y, 306.2));
        }
    }

    // Launch platform.
    b.floor(vec3(-7.0, Y - 1.2, z0), vec3(7.0, Y, 309.0));
    brink(b, vec3(0.0, Y, 308.7), 6.3);
    pier(b, vec3(0.0, Y - 1.2, 306.0), vec2(5.0, 2.6));
    for s in [-1.0, 1.0] {
        b.parapet(vec3(s * 6.7, Y, 306.4), vec3(s * 6.7, Y, 308.7));
        b.fire_bowl(vec3(s * 5.6, Y, 307.8), 1.2, AETHER);
    }
    b.checkpoint(vec3(0.0, Y, 305.4), 0.0);
    b.near(vec3(0.0, Y, 305.4), 3.0, Action::Say("say.abyss"));

    // Round pillar in the middle of the first gap.
    round_pillar(b, vec3(0.0, Y, 322.0), 3.2, DEEP);
    let first = vec3(0.0, Y + 7.7, 314.0);
    chandelier(b, first, top);
    b.go(Move::Walk, vec3(0.0, Y, 308.6));
    b.leg(Move::Swing, vec3(0.0, Y, 308.6), first);
    b.go(Move::Swing, vec3(0.0, Y, 319.8));
    b.gems(vec3(0.0, Y - 0.6, 311.0), vec3(0.0, Y - 0.6, 317.4), 3, -0.2);

    // Secret alcove across a second ring to the east.
    chandelier(b, vec3(8.4, Y + 7.7, 322.0), top);
    b.floor(vec3(13.2, Y - 1.0, 319.0), vec3(w, Y, 325.0));
    b.item(Pickup::Secret, vec3(15.4, Y + 0.9, 322.0));
    b.prop("coins", vec3(16.4, Y, 323.2), 1.2, 0.9);
    b.prop("chest_gold", vec3(17.0, Y, 322.0), -1.57, 0.7);
    b.candles(vec3(16.5, Y, 320.8), 0.0);
    b.crystals(vec3(16.2, Y, 324.0), 0.8, 71);

    // Poles.
    b.go(Move::Walk, vec3(0.0, Y, 324.6));
    for (z, y) in [(327.8, Y + 2.6), (331.0, Y + 2.9)] {
        for x in [-2.7, 2.7] {
            b.column(vec3(x, DEEP, z), y + 1.2 - DEEP, 0.4);
        }
        b.pole(vec3(-2.3, y, z), vec3(2.3, y, z));
        b.go(Move::Pole, vec3(0.0, y, z));
    }
    b.floor(vec3(-4.0, F - 1.0, 334.2), vec3(4.0, F, 339.0));
    brink(b, vec3(0.0, F, 334.5), 3.7);
    brink(b, vec3(0.0, F, 338.7), 3.7);
    pier(b, vec3(0.0, F - 1.0, 336.6), vec2(3.0, 1.8));
    b.go(Move::Pole, vec3(0.0, F, 335.0));
    b.near(vec3(0.0, F, 336.5), 3.0, Action::Say("say.platforms"));
    b.near(vec3(0.0, F, 337.5), 2.4, Action::Hint("hint.platforms"));

    // Two pillars to hop over.
    for z in STEPS {
        round_pillar(b, vec3(0.0, F, z), 1.4, DEEP);
    }
    b.go(Move::Walk, vec3(0.0, F, 338.7));
    for z in STEPS {
        b.go(Move::Jump, vec3(0.0, F, z - 0.9));
        b.go(Move::Walk, vec3(0.0, F, z + 1.1));
    }
    b.go(Move::Jump, vec3(0.0, F, 349.4));
    b.floor(vec3(-5.0, F - 1.2, 349.0), vec3(5.0, F, z1));
    brink(b, vec3(0.0, F, 349.3), 4.3);
    pier(b, vec3(0.0, F - 1.2, 352.0), vec2(3.6, 2.4));
    b.item(Pickup::Medkit, vec3(-3.8, F + 0.6, 353.4));
    for s in [-1.0, 1.0] {
        b.parapet(vec3(s * 4.7, F, 349.4), vec3(s * 4.7, F, 354.7));
        b.fire_bowl(vec3(s * 3.4, F, 354.0), 1.2, AETHER);
        b.banner(vec3(s * 4.4, F + 8.6, z1), -Vec3::Z, 1.7, 5.4);
    }
    // End walls with the doorways; the shaft shares the north one.
    plain_wall(b, vec3(-w - 0.5, DEEP - 0.7, z0 - 1.0), vec3(w + 0.5, Y - PROUD, z0 - PROUD));
    plain_wall(b, vec3(-w - 0.5, DEEP - 0.7, z1 + PROUD), vec3(w + 0.5, F - 0.4, z1 + 1.0));
    b.portal_wall((-w - 1.0, w + 1.0), (Y, top), (302.6, 303.0), vec2(4.4, 6.2));
    b.portal_wall((-w - 1.0, w + 1.0), (F, 56.0), (z1, 359.0), vec2(4.0, 5.4));
    b.floor(vec3(-3.0, F - 0.8, z1), vec3(3.0, F, 359.0));
    b.go(Move::Walk, vec3(0.0, F, 361.0));
}

/// Gold inlay in a floor, along an edge that is there to jump from.
fn brink(b: &mut Builder, at: Vec3, half: f32) {
    b.show(Mat::Gold, at - vec3(half, 0.05, 0.09), at + vec3(half, PROUD, 0.09));
}

/// Pillars at the end of the flooded hall.
const STEPS: [f32; 2] = [342.3, 346.5];

/// Tapering support that goes down into the water.
fn pier(b: &mut Builder, top: Vec3, half: Vec2) {
    let h = top.y - DEEP;
    for (k, s) in [(0.0, 1.0), (0.12, 0.82), (0.3, 0.68)] {
        let y1 = top.y - h * k;
        let y0 = if k < 0.3 { top.y - h * (k + 0.2) } else { DEEP };
        b.solid(Mat::StoneDeep, vec3(top.x - half.x * s, y0, top.z - half.y * s), vec3(top.x + half.x * s, y1, top.z + half.y * s));
    }
}

pub fn round_pillar(b: &mut Builder, top: Vec3, r: f32, deep: f32) {
    let f = Frame3::at(vec3(top.x, 0.0, top.z));
    let y = top.y;
    let side = [(r * 0.7, deep), (r * 0.72, y - 1.9), (r * 0.98, y - 1.2), (r, y - 1.0), (r, y)];
    let g = b.buf(Mat::StoneDeep, top);
    g.ground_shade = 0.4;
    g.lathe(f, &side, 32, false);
    g.ground_shade = 0.0;
    b.buf(Mat::PavingDeep, top).lathe(f, &[(r, y), (0.0, y)], 32, false);
    b.buf(Mat::Gold, top).lathe(f, &[(r * 0.72, y + PROUD), (r * 0.64, y + PROUD)], 32, false);
    b.ring(vec3(top.x, y - 0.75, top.z), r, 0.4);
    let mut g = super::shapes::Buf::default();
    g.lathe(f, &side, 32, false);
    g.lathe(f, &[(r, y), (0.0, y)], 32, false);
    b.mesh_hull(&g, Surface::Stone);
}

/// Grapple ring under a hanging lamp.
fn chandelier(b: &mut Builder, ring: Vec3, ceiling: f32) {
    b.grapple(ring, 5.5, vec3(ring.x, ceiling, ring.z));
    let f = Frame3::at(ring + Vec3::Y * 1.5);
    b.buf(Mat::Gold, ring).lathe(f, &[(0.1, -0.5), (0.9, 0.0), (1.0, 0.14), (0.86, 0.2), (0.1, 0.5)], 20, true);
    b.buf(Mat::Glow, ring).lathe(f, &[(0.0, -0.75), (0.24, -0.45), (0.1, -0.2)], 12, true);
    b.level.lamps.push(PointLight { pos: ring + Vec3::Y * 0.6, color: AETHER * 1.5, radius: 11.0 });
}

/// `a` and `b` are the centres of the top face at both ends.
pub fn sliding_slab(b: &mut Builder, from: Vec3, to: Vec3, period: f32, phase: f32) {
    let half = vec3(1.6, 0.22, 1.6);
    let (stone, paving) = (b.stone(), b.paving());
    let mut m = Model::new();
    buf(&mut m, stone).bevel_box(Frame3::at(Vec3::Y * -0.02), half - Vec3::Y * 0.02, 0.06);
    buf(&mut m, paving).bevel_box(Frame3::at(Vec3::Y * 0.12), vec3(1.35, 0.1, 1.35), 0.02);
    let g = buf(&mut m, Mat::Gold);
    for (p, h) in [
        (vec3(0.0, 0.0, 1.6), vec3(1.5, 0.08, 0.05)),
        (vec3(0.0, 0.0, -1.6), vec3(1.5, 0.08, 0.05)),
        (vec3(1.6, 0.0, 0.0), vec3(0.05, 0.08, 1.5)),
        (vec3(-1.6, 0.0, 0.0), vec3(0.05, 0.08, 1.5)),
    ] {
        g.bevel_box(Frame3::at(p), h, 0.02);
    }
    let under = [(0.0, -1.1), (0.5, -0.6), (0.95, -0.22)];
    buf(&mut m, Mat::Glow).lathe(Frame3::at(Vec3::ZERO), &under, 6, false);
    let model = b.model(m);
    let down = Vec3::Y * -half.y;
    let (pa, pb) = (from + down, to + down);
    let col = b.hull(pa - half, pa + half, Surface::Stone);
    b.footprints.pop();
    b.level.movers.push(Mover { requires: None, model, col, a: pa, b: pb, period, phase });
}

fn shaft(b: &mut Builder) {
    let (z0, z1, w) = (359.0, 375.0, 8.0);
    let roof = 56.0;
    super::temple::hall_floor(b, vec3(-w - 1.0, F - 0.8, z0), vec3(w + 1.0, F, z1));
    shaft_walls(b, w, z0, z1, roof);
    armillary(b, vec3(0.0, 33.5, 367.0));
    oculus(b, vec3(0.0, roof, 367.0));
    b.light_shaft(vec3(0.0, roof, 366.2), vec3(-1.0, F + 0.1, 368.0), 5.5);
    b.checkpoint(vec3(0.0, F, 361.4), 0.0);
    b.near(vec3(0.0, F, 361.4), 3.0, Action::Say("say.shaft"));
    b.near(vec3(0.0, F, 361.4), 3.0, Action::Objective("objective.climb_shaft"));
    b.brazier(vec3(-6.6, F, 360.6), 1.2);
    b.brazier(vec3(6.6, F, 373.4), 1.2);
    b.item(Pickup::Medkit, vec3(-6.4, F + 0.6, 373.0));
    lower_climb(b, w);
    upper_climb(b, w);
}

fn shaft_walls(b: &mut Builder, w: f32, z0: f32, z1: f32, roof: f32) {
    // West wall is plain; the east and north ones have loggias.
    plain_wall(b, vec3(-w - 1.0, F - 0.6, z0), vec3(-w, roof, z1));
    let e = |b: &mut Builder, y0: f32, y1: f32, a: f32, c: f32| plain_wall(b, vec3(w, y0, a), vec3(w + 1.0, y1, c));
    e(b, F - 0.6, 25.2 - 0.5, z0, z1);
    e(b, 25.2 - 0.5, 29.4, z0, 363.6);
    e(b, 29.4, TOP - 0.5, z0, z1);
    e(b, TOP - 0.5, 49.0, z0, 366.4);
    e(b, 49.0, roof, z0, z1);
    plain_wall(b, vec3(w + 3.4, 24.0, 363.0), vec3(w + 4.1, 30.4, z1 + 0.6));
    plain_wall(b, vec3(w + 3.4, 43.0, 366.0), vec3(w + 4.1, 50.0, z1 + 0.6));
    for (y, z) in [(25.2, 363.6), (TOP, 366.4)] {
        plain_wall(b, vec3(w + 0.95, y - 0.5, z - 0.6), vec3(w + 3.45, y + 4.6, z));
        plain_wall(b, vec3(w + 0.95, y + 4.2, z), vec3(w + 3.45, y + 5.0, z1 + 0.05));
        b.floor(vec3(w - 0.0, y - 0.5, z), vec3(w + 3.4, y, z1));
        b.column(vec3(w + 0.5, y, z + 0.25), 4.2, 0.26);
        b.column(vec3(w + 0.5, y, 371.9), 4.2, 0.26);
    }
    // North wall, with the loggia above the vines and the way out at the top.
    plain_wall(b, vec3(-w - 1.0, F - 0.6, z1), vec3(w + 4.2, 31.9, z1 + 4.4));
    plain_wall(b, vec3(2.2, 31.9, z1), vec3(w + 4.2, TOP - 0.4, z1 + 4.4));
    plain_wall(b, vec3(-w - 1.0, 36.8, z1), vec3(2.2, TOP - 0.4, z1 + 4.4));
    plain_wall(b, vec3(-w - 1.0, 31.9, z1 + 3.6), vec3(2.2, 36.8, z1 + 4.4));
    b.floor(vec3(-w - 0.9, 31.9, z1), vec3(2.2, 32.4, z1 + 3.6));
    plain_wall(b, vec3(-w - 0.95, 31.8, z1), vec3(-w, 36.9, z1 + 3.7));
    b.portal_wall((-w - 1.05, w + 4.25), (TOP, roof), (z1, z1 + 1.2), vec2(4.0, 5.2));
    for s in [-1.0, 1.0] {
        // Clear of the murals to the west and of the climb to the east.
        for z in [z0 + 0.7, if s > 0.0 { 373.9 } else { 370.3 }] {
            pilaster(b, s * w, -s, (F, if s > 0.0 { 24.7 } else { roof }), z);
        }
    }
    for y in [24.4, 34.0, 44.0, 52.0] {
        b.gold_band(vec3(-w, y, z0), vec3(-w, y, z1), Vec3::X, 0.5);
        b.gold_band(vec3(-w, y, z0), vec3(w, y, z0), Vec3::Z, 0.5);
    }
    for (y, z) in [(28.0, 366.6), (40.0, 363.6)] {
        b.mural(vec3(-w, y, z), Vec3::X, vec2(1.9, 2.6), (y as usize / 4) % 4);
    }
}

fn lower_climb(b: &mut Builder, w: f32) {
    let edge = w - 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    b.shelf(e(362.0, 22.2), e(367.0, 22.2), -Vec3::X, false);
    b.shelf(e(365.2, 23.7), e(371.0, 23.7), -Vec3::X, false);
    let g1 = 25.2;
    b.ledge(e(364.0, g1), e(371.4, g1), -Vec3::X, true);
    b.lip(vec3(edge, g1 - 0.4, 363.8), vec3(w, g1, 371.6), Vec3::ONE);
    b.go(Move::Walk, vec3(6.6, F, 363.5));
    b.go(Move::Grab, e(363.5, 22.2));
    b.go(Move::Shimmy, e(366.0, 22.2));
    b.go(Move::Hop, e(366.0, 23.7));
    b.go(Move::Shimmy, e(369.6, 23.7));
    b.go(Move::Hop, e(369.6, g1));
    b.go(Move::Mantle, vec3(8.9, g1, 369.6));
    // Balconies over the shaft.
    b.floor(vec3(2.8, g1 - 0.5, 371.6), vec3(w + 0.1, g1, 375.0));
    b.floor(vec3(-5.45, g1 - 0.5, 371.6), vec3(0.2, g1, 375.0));
    b.go(Move::Walk, vec3(9.6, g1, 372.6));
    b.go(Move::Walk, vec3(7.6, g1, 373.6));
    b.go(Move::Walk, vec3(3.1, g1, 373.2));
    b.go(Move::Jump, vec3(-0.1, g1, 373.2));
    b.vines(vec3(-2.8, 28.95, 375.0), -Vec3::Z, 1.5, 3.45, true);
    b.ledge(vec3(-4.3, 32.4, 375.0), vec3(-1.3, 32.4, 375.0), -Vec3::Z, true);
    b.go(Move::Walk, vec3(-2.8, g1, 374.2));
    b.go(Move::Vines, vec3(-2.8, 32.4, 375.0));
    b.go(Move::Mantle, vec3(-2.8, 32.4, 375.7));
    b.gems(vec3(-2.8, g1 + 1.0, 374.3), vec3(-2.8, 31.0, 374.3), 3, 0.0);
    b.item(Pickup::Medkit, vec3(1.2, 33.0, 377.4));
    b.level.camera_hints.push(CameraHint {
        min: vec3(5.8, 20.0, 361.8),
        max: vec3(7.8, 25.0, 371.4),
        dir: vec3(1.0, -0.1, 0.25).normalize(),
        dist: 5.5,
        fov: 1.0,
    });
}

fn upper_climb(b: &mut Builder, w: f32) {
    let (g2, g3) = (32.4, 32.8);
    // Out of the loggia and back south on the poles.
    b.floor(vec3(-w, g2 - 0.5, 371.8), vec3(-4.4, g2, 375.0));
    b.go(Move::Walk, vec3(-5.8, g2, 376.0));
    b.go(Move::Walk, vec3(-6.1, g2, 372.2));
    for (z, y) in [(369.2, g2 + 2.6), (366.0, g2 + 2.8)] {
        b.pole(vec3(-w, y, z), vec3(-4.2, y, z));
        b.buf(Mat::Gold, vec3(-4.2, y, z)).tube(&[vec3(-4.2, y, z), vec3(-4.2, y + 4.0, z), vec3(-7.9, y + 6.0, z)], 0.05, 0.05, 6);
        b.go(Move::Pole, vec3(-6.1, y, z));
    }
    b.floor(vec3(-w, g3 - 0.5, 359.0), vec3(-3.8, g3, 363.0));
    b.go(Move::Pole, vec3(-6.1, g3, 362.2));
    b.near(vec3(-6.0, g3, 361.0), 2.0, Action::Say("say.lift"));
    // Lift.
    let lift = vec3(-2.0, g3, 361.0);
    sliding_slab(b, lift, lift.with_y(39.4), 11.0, 0.0);
    // It runs between two posts.
    for s in [-1.0, 1.0] {
        let p = vec3(lift.x, F, lift.z + s * 1.78);
        b.buf(Mat::Gold, p).cylinder(Frame3::at(p), 0.13, 0.13, 41.5 - F, 12);
        b.hull(p - vec3(0.09, 0.0, 0.09), p + vec3(0.09, 41.5 - F, 0.09), Surface::Stone);
        b.footprints.pop();
    }
    b.go(Move::Walk, vec3(-4.2, g3, 361.0));
    b.go(Move::Ride, vec3(-1.0, 39.4, 361.0));
    let g4 = 39.4;
    b.floor(vec3(0.0, g4 - 0.5, 359.0), vec3(w, g4, 363.4));
    b.go(Move::Jump, vec3(0.8, g4, 361.0));
    let edge = w - 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    b.shelf(e(361.0, 42.0), e(365.8, 42.0), -Vec3::X, false);
    b.shelf(e(367.4, 42.95), e(371.2, 42.95), -Vec3::X, true);
    b.ledge(e(366.8, TOP), e(371.4, TOP), -Vec3::X, true);
    b.lip(vec3(edge, TOP - 0.4, 366.6), vec3(w, TOP, 371.6), Vec3::ONE);
    b.go(Move::Walk, vec3(6.6, g4, 362.0));
    b.go(Move::Grab, e(362.0, 42.0));
    b.go(Move::Shimmy, e(365.6, 42.0));
    b.go(Move::Hop, e(367.6, 42.95));
    b.go(Move::Shimmy, e(369.6, 42.95));
    b.go(Move::Hop, e(369.6, TOP));
    b.go(Move::Mantle, vec3(8.9, TOP, 369.6));
    b.floor(vec3(-w, TOP - 0.6, 371.6), vec3(w + 0.1, TOP, 375.0));
    b.go(Move::Walk, vec3(9.6, TOP, 372.6));
    b.go(Move::Walk, vec3(7.6, TOP, 373.6));
    b.go(Move::Walk, vec3(0.0, TOP, 373.6));
    b.parapet(vec3(-7.6, TOP, 371.9), vec3(7.0, TOP, 371.9));
    b.item(Pickup::Medkit, vec3(-6.6, TOP + 0.6, 373.4));
    b.gems(vec3(6.8, 41.4, 363.0), vec3(6.8, 42.6, 370.0), 3, 0.0);
    b.trigger(Aabb::new(vec3(-8.0, TOP - 0.5, 371.6), vec3(11.0, TOP + 3.0, 376.0)), Action::Say("say.top"));
}

/// Broken armillary sphere hanging in the middle of the shaft.
fn armillary(b: &mut Builder, c: Vec3) {
    for (r, tilt, turn, thick) in [(2.6, 0.4, 0.2, 0.09), (2.2, 1.2, 1.1, 0.075), (1.75, 1.9, 2.4, 0.06)] {
        let rot = Quat::from_euler(glam::EulerRot::YXZ, turn, tilt, 0.0);
        let pts: Vec<Vec3> = (0..=36)
            .map(|k| {
                let a = k as f32 / 36.0 * TAU;
                c + rot * vec3(a.cos() * r, 0.0, a.sin() * r)
            })
            .collect();
        b.buf(Mat::Gold, c).tube(&pts, thick, thick, 8);
    }
    b.buf(Mat::Glow, c).lathe(Frame3::at(c), &[(0.0, -0.7), (0.5, -0.35), (0.7, 0.0), (0.5, 0.35), (0.0, 0.7)], 8, false);
    b.buf(Mat::Gold, c).tube(&[c + Vec3::Y * 2.6, vec3(c.x, 56.0, c.z)], 0.06, 0.06, 6);
    b.level.lamps.push(PointLight { pos: c, color: vec3(1.0, 0.82, 0.55) * 1.5, radius: 14.0 });
}

/// Round opening in the roof.
fn oculus(b: &mut Builder, c: Vec3) {
    let f = Frame3::at(c);
    let ring = [(4.0, 0.0), (13.5, 0.0)];
    let g = b.buf(Mat::StoneDeep, c);
    // Seen from below: the profile runs outwards so that the face points down.
    g.lathe(f, &ring, 32, false);
    let r = 4.0;
    b.buf(Mat::Gold, c).lathe(f, &[(r, 0.5), (r, -0.25), (r + 0.5, -0.25), (r + 0.5, 0.05)], 32, false);
}
