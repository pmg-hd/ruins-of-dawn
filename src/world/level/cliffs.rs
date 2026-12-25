//! First section: from the landing meadow, up the cliffside, to the stairs of the temple clearing.
use super::{
    build::{Aabb, Action, Area, Builder, Mat, Move},
    parts::AETHER,
    shapes::Frame3,
};
use crate::{
    types::*,
    world::{CameraHint, terrain, terrain::Island},
};
use std::f32::consts::PI;

const BRIDGE: f32 = 0.5;
const BASE: f32 = 0.8;
const TERRACE: f32 = 7.8;
const NEST: f32 = 8.4;
const HIGH: f32 = 15.2;
const STAIR: f32 = 15.6;
const CLEARING: f32 = 18.0;

pub fn build(b: &mut Builder) {
    b.area = Area::Cliffs;
    meadow(b);
    bridge(b);
    first_wall(b);
    terrace(b);
    traverse(b);
    vine_wall(b);
    swing(b);
    poles(b);
    stairs(b);
    massif(b);
}

fn meadow(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(0.0, 0.0, -8.0), 11.0), (vec3(1.0, 0.1, 8.0), 12.5)],
        flats: vec![(vec2(0.0, -6.0), 2.0, 0.1), (vec2(0.0, 17.0), 3.0, 0.42), (vec2(-9.0, -13.5), 1.0, 0.3)],
        paths: vec![(vec![vec2(0.0, -8.0), vec2(1.8, 0.0), vec2(-0.6, 9.0), vec2(0.0, 18.0)], 1.1)],
        thickets: vec![(vec2(-6.0, 6.8), 2.2), (vec2(5.6, 3.6), 2.3)],
        seed: 1.0,
        ..Default::default()
    };
    b.checkpoint(vec3(0.0, 0.1, -6.0), 0.0);
    b.start_route(vec3(0.0, 0.1, -6.0));
    b.go(Move::Walk, vec3(1.6, isle.height(vec2(1.6, 0.0)), 0.0));
    b.go(Move::Walk, vec3(-0.5, isle.height(vec2(-0.5, 9.0)), 9.0));
    let p0 = vec3(0.0, 1.0, -6.0);
    b.near(p0, 4.0, Action::Say("say.start_1"));
    b.near(p0, 4.0, Action::Objective("objective.cross_cliffs"));
    b.near(p0, 4.0, Action::Hint("hint.move"));
    b.near(vec3(1.6, 0.5, 1.5), 4.0, Action::Say("say.start_2"));
    b.gems(vec3(1.7, isle.height(vec2(1.7, 1.0)), 1.0), vec3(-0.4, isle.height(vec2(-0.4, 9.0)), 9.0), 5, 0.0);

    // Remains of the road gate frame the first view of the temple.
    for (x, h) in [(-3.6, 5.2), (3.6, 5.2)] {
        let y = isle.height(vec2(x, 12.5)) - 0.15;
        b.column(vec3(x, y, 12.5), h, 0.45);
    }
    let f = Frame3::at(vec3(0.0, 5.55, 12.5));
    b.buf(Mat::Stone, f.at).arch(f, 6.3, 0.85, 1.0, 0.0, PI * 0.36);
    b.buf(Mat::Stone, f.at).arch(f, 6.3, 0.85, 1.0, PI * 0.72, PI);
    b.ruins(vec3(3.2, 0.35, 9.0), 1.6, 5, 11);

    terrain::rock(b, vec3(-8.5, 0.7, 3.0), vec3(1.9, 1.7, 1.5), 3);
    terrain::rock(b, vec3(-10.0, 0.4, 0.8), vec3(1.1, 0.9, 1.2), 4);
    terrain::rock(b, vec3(9.0, 0.8, 10.0), vec3(2.0, 2.4, 1.8), 5);
    terrain::rock(b, vec3(-5.5, 0.9, -11.5), vec3(2.4, 2.0, 1.2), 6);
    b.grove(&isle, &[(-7.5, 9.5, 1.25), (8.5, 1.0, 1.15), (-7.0, -6.0, 0.95), (6.0, -13.0, 1.2)], 0.1);
    b.crystals(vec3(7.4, isle.height(vec2(7.4, 12.6)) - 0.1, 12.6), 1.3, 2);
    // Secret behind the rocks where the journey starts.
    b.item(Pickup::Secret, vec3(-9.0, 1.1, -13.5));
    finish_island(b, &isle, 5);
}

pub fn finish_island(b: &mut Builder, isle: &Island, bushes: u32) {
    let mut rng = terrain::Rng::new(isle.seed as u32 * 97 + 5);
    let mut left = bushes;
    for _ in 0..200 {
        if left == 0 {
            break;
        }
        let (c, r) = isle.discs[(rng.unit() * isle.discs.len() as f32) as usize % isle.discs.len()];
        let d = rng.dir();
        let p = vec2(c.x + d.x * r, c.z + d.z * r);
        let edge = isle.sdf(p);
        if edge > -1.0 || edge < -4.5 || isle.path(p) > 0.0 || blocked(b, p) {
            continue;
        }
        left -= 1;
        let at = vec3(p.x, isle.height(p), p.y);
        terrain::bush(b, at, rng.range(0.45, 0.85), rng.range(0.0, 0.5), left * 13 + isle.seed as u32);
    }
    isle.build(b);
    terrain::grow_thickets(b, isle);
    terrain::grow_grass(b, isle);
}
fn blocked(b: &Builder, p: Vec2) -> bool {
    b.footprints.iter().any(|f| (p - f.center).abs().cmple(f.half + Vec2::splat(1.0)).all())
}

fn bridge(b: &mut Builder) {
    b.floating_slab(vec3(-2.0, 0.0, 16.2), vec3(2.0, BRIDGE, 25.0), 21);
    b.floating_slab(vec3(-2.0, 0.0, 27.6), vec3(2.0, BRIDGE, 32.6), 22);
    b.floating_slab(vec3(-2.0, 0.0, 35.4), vec3(2.0, BASE, 42.0), 23);
    for (z0, z1, y) in [(16.8, 24.6, BRIDGE), (28.0, 31.0, BRIDGE), (37.2, 41.5, BASE)] {
        b.parapet(vec3(-1.8, y, z0), vec3(-1.8, y, z1));
    }
    for (z0, z1, y) in [(16.8, 21.5, BRIDGE), (28.6, 32.2, BRIDGE), (36.0, 41.5, BASE)] {
        b.parapet(vec3(1.8, y, z0), vec3(1.8, y, z1));
    }
    b.near(vec3(0.0, BRIDGE, 21.0), 3.0, Action::Hint("hint.jump"));
    b.near(vec3(0.0, BRIDGE, 30.0), 2.5, Action::Say("say.bridge"));
    b.go(Move::Walk, vec3(0.0, BRIDGE, 17.5));
    b.go(Move::Walk, vec3(0.0, BRIDGE, 24.7));
    b.go(Move::Jump, vec3(0.0, BRIDGE, 27.9));
    b.go(Move::Walk, vec3(0.0, BRIDGE, 32.3));
    b.go(Move::Jump, vec3(0.0, BASE, 35.7));
    b.go(Move::Walk, vec3(0.0, BASE, 43.0));
    b.gems(vec3(0.0, BRIDGE, 24.8), vec3(0.0, BRIDGE, 27.8), 3, 0.25);
    b.gems(vec3(0.0, BRIDGE, 32.4), vec3(0.0, BASE, 35.8), 3, 0.25);
}

/// Wall of the lower rampart: the first climb.
fn first_wall(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(0.0, BASE, 47.0), 9.5)],
        flats: vec![(vec2(0.0, 45.5), 6.0, BASE - 0.02)],
        paths: vec![(vec![vec2(0.0, 40.0), vec2(0.8, 46.0), vec2(2.5, 50.0)], 1.2)],
        seed: 2.0,
        ..Default::default()
    };
    let face = 50.0;
    b.solid(Mat::Stone, vec3(-9.0, -6.0, face), vec3(9.0, TERRACE, 56.0));
    b.show(Mat::Paving, vec3(-8.8, TERRACE - 0.1, face + 0.2), vec3(8.8, TERRACE + 0.01, 55.8));
    for x in [-9.0, 6.0, 9.0] {
        b.show(Mat::Stone, vec3(x - 0.6, -2.0, face - 0.45), vec3(x + 0.6, TERRACE - 0.6, face + 0.5));
        b.gold_band(vec3(x - 0.6, TERRACE - 1.3, face - 0.45), vec3(x + 0.6, TERRACE - 1.3, face - 0.45), -Vec3::Z, 0.4);
    }
    b.gold_band(vec3(-8.4, TERRACE - 0.85, face), vec3(5.4, TERRACE - 0.85, face), -Vec3::Z, 0.34);
    terrain::rock(b, vec3(-11.5, 1.0, 52.0), vec3(4.0, 6.5, 4.5), 31);
    terrain::rock(b, vec3(11.6, 1.5, 53.0), vec3(3.8, 7.5, 5.0), 32);
    terrain::rock(b, vec3(8.6, 0.8, 47.5), vec3(1.7, 2.2, 1.6), 33);
    terrain::rock(b, vec3(-6.8, 0.9, 44.6), vec3(1.2, 1.0, 1.3), 34);

    let edge = face - 0.3;
    let e = |x: f32, y: f32| vec3(x, y, edge);
    b.shelf(e(0.2, 3.5), e(5.2, 3.5), -Vec3::Z, false);
    b.shelf(e(-3.0, 5.0), e(1.4, 5.0), -Vec3::Z, false);
    b.shelf(e(-7.6, 5.0), e(-4.6, 5.0), -Vec3::Z, false);
    b.shelf(e(-7.8, 6.4), e(-4.0, 6.4), -Vec3::Z, false);
    b.ledge(vec3(-8.3, TERRACE, edge), vec3(5.3, TERRACE, edge), -Vec3::Z, true);
    b.show(Mat::Stone, vec3(-8.3, TERRACE - 0.36, edge), vec3(5.3, TERRACE - 0.02, face + 0.3));
    b.hull(vec3(-8.3, TERRACE - 0.36, edge), vec3(5.3, TERRACE, face + 0.3), crate::world::physics::Surface::Stone);

    b.near(vec3(2.5, BASE, 47.0), 3.0, Action::Hint("hint.ledge"));
    b.trigger(Aabb::new(vec3(-8.5, 4.0, 48.0), vec3(-3.4, 8.0, 50.0)), Action::Hint("hint.ledge_jump"));
    b.go(Move::Walk, vec3(2.4, BASE, 48.6));
    b.go(Move::Grab, e(2.4, 3.5));
    b.go(Move::Shimmy, e(1.0, 3.5));
    b.go(Move::Hop, e(1.0, 5.0));
    b.go(Move::Shimmy, e(-2.9, 5.0));
    b.go(Move::Hop, e(-4.7, 5.0));
    b.go(Move::Shimmy, e(-6.0, 5.0));
    b.go(Move::Hop, e(-6.0, 6.4));
    b.go(Move::Hop, e(-6.0, TERRACE));
    b.go(Move::Mantle, vec3(-6.0, TERRACE, 50.5));
    b.item(Pickup::Gem, vec3(1.0, 6.1, 49.2));
    b.item(Pickup::Gem, vec3(-3.8, 6.0, 49.0));
    b.item(Pickup::Gem, vec3(-6.0, 7.2, 49.2));
    b.item(Pickup::Medkit, vec3(6.6, BASE + 0.6, 45.6));
    terrain::hanging_vines(b, vec3(2.0, TERRACE - 0.9, face), vec3(5.2, TERRACE - 0.9, face), -Vec3::Z, 2.6, 41);
    terrain::hanging_vines(b, vec3(-8.2, 4.4, face), vec3(-5.0, 4.4, face), -Vec3::Z, 2.4, 42);
    b.level.camera_hints.push(CameraHint {
        min: vec3(-8.5, 1.3, 48.2),
        max: vec3(6.0, 7.0, 50.2),
        dir: vec3(0.25, -0.12, 1.0).normalize(),
        dist: 6.0,
        fov: 0.95,
    });
    finish_island(b, &isle, 4);
}

/// What is left of her mother's camp: a table, a trunk and the candles she never came back to light.
fn camp(b: &mut Builder) {
    let at = |x: f32, z: f32| vec3(x, TERRACE, z);
    b.prop("table", at(-5.9, 57.2), 0.3, 0.85);
    b.prop("stool", at(-5.0, 56.7), 1.1, 0.8);
    b.prop("trunk", at(-7.1, 56.0), 1.9, 0.95);
    b.prop("crate", at(-7.2, 57.5), 0.5, 0.8);
    b.prop("barrel_small", at(-7.3, 54.9), 0.0, 0.85);
    b.candles(at(-5.95, 57.25) + Vec3::Y * 0.85, 0.7);
}

fn terrace(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(-1.0, TERRACE, 62.5), 9.5), (vec3(8.5, TERRACE, 67.0), 9.0)],
        flats: vec![(vec2(0.0, 56.0), 6.5, TERRACE - 0.03), (vec2(9.0, 74.0), 3.5, TERRACE - 0.03), (vec2(-6.5, 66.0), 2.5, TERRACE + 0.1)],
        paths: vec![(vec![vec2(-5.5, 55.0), vec2(-1.0, 60.0), vec2(4.0, 65.5), vec2(9.0, 73.0)], 1.1)],
        thickets: vec![(vec2(9.4, 64.4), 2.2), (vec2(-4.6, 62.4), 1.9)],
        depth: 22.0,
        seed: 3.0,
        ..Default::default()
    };
    b.checkpoint(vec3(-2.0, TERRACE, 54.2), 0.45);
    b.near(vec3(-2.0, TERRACE, 54.2), 5.0, Action::Say("say.terrace"));
    camp(b);
    // Small shrine with a view of the void.
    b.guardian(vec3(-6.5, TERRACE, 66.0), 2.3, 0.75);
    b.fire_bowl(vec3(-4.6, isle.height(vec2(-4.6, 67.4)), 67.4), 1.0, AETHER);
    b.near(vec3(-5.0, TERRACE, 64.5), 2.6, Action::Say("say.statue"));
    b.ruins(vec3(3.0, isle.height(vec2(3.0, 71.0)) - 0.1, 71.0), 1.6, 5, 17);
    b.broken_column(vec3(12.6, isle.height(vec2(12.6, 62.6)) - 0.2, 62.6), 3.0, 0.5, 4);
    b.broken_column(vec3(15.0, isle.height(vec2(15.0, 66.6)) - 0.2, 66.6), 2.0, 0.5, 5);
    terrain::rock(b, vec3(14.5, 8.0, 71.5), vec3(2.0, 2.2, 1.7), 36);
    b.grove(&isle, &[(-8.3, 59.6, 1.25), (4.6, 59.5, 1.05), (11.6, 68.4, 1.3), (-2.6, 69.6, 1.05)], 0.95);
    let y = |x: f32, z: f32| isle.height(vec2(x, z));
    b.go(Move::Walk, vec3(-3.5, TERRACE, 55.5));
    b.go(Move::Walk, vec3(-0.8, y(-0.8, 60.0), 60.0));
    b.go(Move::Walk, vec3(4.0, y(4.0, 65.5), 65.5));
    b.go(Move::Walk, vec3(8.0, TERRACE, 74.6));
    b.gems(vec3(-0.6, y(-0.6, 60.5), 60.5), vec3(7.6, y(7.6, 71.0), 71.0), 6, 0.0);
    // Secret: a floating slab east of the terrace.
    b.floating_slab(vec3(20.2, 6.8, 62.0), vec3(23.4, 7.5, 65.4), 24);
    b.crystals(vec3(22.7, 7.5, 64.7), 0.9, 8);
    b.item(Pickup::Secret, vec3(21.8, 8.3, 63.6));
    finish_island(b, &isle, 7);
}

/// Hanging traverse along the old aqueduct, over the void.
fn traverse(b: &mut Builder) {
    b.floating_slab(vec3(5.6, 7.0, 72.6), vec3(12.4, TERRACE, 76.4), 25);
    let face = 6.0;
    b.solid(Mat::Stone, vec3(1.5, -4.0, 75.2), vec3(face, 13.2, 94.0));
    b.show(Mat::Stone, vec3(1.2, 13.0, 75.0), vec3(face + 0.35, 13.5, 94.2));
    b.gold_band(vec3(face, 12.4, 75.4), vec3(face, 12.4, 93.8), Vec3::X, 0.45);
    for z in [76.0, 81.3, 87.0, 92.6] {
        b.show(Mat::Stone, vec3(face - 0.3, -3.0, z - 0.45), vec3(face + 0.22, 12.4, z + 0.45));
    }
    terrain::rock(b, vec3(2.5, -5.0, 84.0), vec3(5.5, 8.5, 10.0), 37);
    let edge = face + 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    b.shelf(e(74.8, 10.0), e(80.6, 10.0), Vec3::X, false);
    b.shelf(e(82.3, 10.0), e(86.0, 10.0), Vec3::X, true);
    b.shelf(e(87.7, 10.5), e(92.0, 10.5), Vec3::X, false);
    terrain::hanging_vines(b, vec3(face, 9.5, 75.5), vec3(face, 9.5, 80.0), Vec3::X, 3.0, 43);
    terrain::hanging_vines(b, vec3(face, 12.3, 82.0), vec3(face, 12.3, 86.0), Vec3::X, 1.6, 44);
    b.near(vec3(8.0, TERRACE, 74.6), 2.6, Action::Hint("hint.shimmy"));
    b.trigger(Aabb::new(vec3(6.0, 7.0, 81.8), vec3(7.4, 11.0, 84.0)), Action::Hint("hint.slippery"));
    b.go(Move::Walk, vec3(6.75, TERRACE, 75.5));
    b.go(Move::Grab, e(75.5, 10.0));
    b.go(Move::Shimmy, e(80.5, 10.0));
    b.go(Move::Hop, e(82.4, 10.0));
    b.go(Move::Shimmy, e(85.9, 10.0));
    b.go(Move::Hop, e(87.8, 10.5));
    b.go(Move::Shimmy, e(91.6, 10.5));
    b.go(Move::Drop, vec3(6.9, NEST, 91.6));
    for z in [78.0, 84.0, 89.5] {
        b.item(Pickup::Gem, vec3(6.9, 9.4, z));
    }
    b.level.camera_hints.push(CameraHint {
        min: vec3(5.5, 7.2, 76.6),
        max: vec3(7.6, 10.4, 90.0),
        dir: vec3(-0.85, -0.12, 0.5).normalize(),
        dist: 6.5,
        fov: 1.0,
    });
}

fn vine_wall(b: &mut Builder) {
    b.floating_slab(vec3(6.0, 7.6, 90.0), vec3(13.0, NEST, 100.0), 26);
    b.parapet(vec3(12.7, NEST, 91.0), vec3(12.7, NEST, 98.6));
    let face = 99.0;
    b.solid(Mat::Stone, vec3(5.0, 2.0, face), vec3(14.0, HIGH, 104.5));
    b.show(Mat::Paving, vec3(5.3, HIGH - 0.1, face + 0.3), vec3(13.7, HIGH + 0.01, 104.3));
    for x in [5.4, 13.6] {
        b.show(Mat::Stone, vec3(x - 0.5, 2.0, face - 0.4), vec3(x + 0.5, HIGH - 0.4, face + 0.4));
        b.gold_band(vec3(x - 0.5, HIGH - 1.1, face - 0.4), vec3(x + 0.5, HIGH - 1.1, face - 0.4), -Vec3::Z, 0.4);
    }
    b.vines(vec3(9.4, 11.95, face), -Vec3::Z, 1.7, 3.25, true);
    b.ledge(vec3(7.6, HIGH, face), vec3(11.2, HIGH, face), -Vec3::Z, true);
    b.near(vec3(9.4, NEST, 97.0), 2.6, Action::Hint("hint.vines"));
    b.near(vec3(9.4, NEST, 93.5), 2.0, Action::Say("say.vines"));
    b.item(Pickup::Medkit, vec3(11.6, NEST + 0.6, 92.4));
    b.gems(vec3(9.4, NEST + 2.0, 98.4), vec3(9.4, HIGH - 2.0, 98.4), 3, 0.0);
    b.go(Move::Walk, vec3(9.4, NEST, 98.2));
    b.go(Move::Vines, vec3(9.4, HIGH, 99.0));
    b.go(Move::Mantle, vec3(9.4, HIGH, 99.6));
}

/// First grapple: a ring under a giant broken arch, next to a waterfall.
fn swing(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(8.0, HIGH, 107.4), 6.3), (vec3(2.5, HIGH, 107.0), 5.5)],
        flats: vec![(vec2(9.0, 101.0), 6.0, HIGH - 0.03), (vec2(2.0, 111.0), 4.5, HIGH - 0.03)],
        paths: vec![(vec![vec2(9.0, 102.0), vec2(6.5, 106.0), vec2(2.0, 111.0)], 1.1)],
        bumps: 0.2,
        depth: 17.0,
        seed: 4.0,
        ..Default::default()
    };
    b.checkpoint(vec3(8.6, HIGH, 102.0), -0.6);
    b.floating_slab(vec3(-1.0, HIGH - 0.7, 108.8), vec3(5.0, HIGH, 113.0), 27);
    b.floating_slab(vec3(-3.0, HIGH - 0.7, 123.0), vec3(7.0, HIGH, 131.0), 28);
    for z in [110.0, 126.0] {
        for x in [-2.6, 6.6] {
            b.column(vec3(x, HIGH - 3.0, z), 7.5, 0.6);
        }
    }
    for x in [-2.6, 6.6] {
        let f = Frame3::yaw(vec3(x, HIGH + 4.5, 118.0), PI * 0.5);
        b.buf(Mat::Stone, f.at).arch(f, 16.0, 1.0, 1.0, 0.0, PI);
    }
    let crown = HIGH + 4.5 + 8.0;
    b.show(Mat::Stone, vec3(-3.0, crown - 0.4, 117.2), vec3(7.0, crown + 0.5, 118.8));
    b.gold_band(vec3(-2.8, crown - 0.2, 117.2), vec3(6.8, crown - 0.2, 117.2), -Vec3::Z, 0.4);
    let ring = vec3(2.0, HIGH + 7.7, 118.0);
    b.grapple(ring, 5.5, vec3(2.0, crown - 0.3, 118.0));
    b.near(vec3(2.0, HIGH, 110.8), 2.6, Action::Hint("hint.grapple"));
    b.near(vec3(5.0, HIGH, 107.0), 3.0, Action::Say("say.swing"));
    b.go(Move::Walk, vec3(6.2, isle.height(vec2(6.2, 106.4)), 106.4));
    b.go(Move::Walk, vec3(2.0, HIGH, 112.6));
    b.leg(Move::Swing, vec3(2.0, HIGH, 112.6), ring);
    b.go(Move::Swing, vec3(2.0, HIGH, 123.8));
    b.gems(vec3(2.0, HIGH - 0.6, 114.5), vec3(2.0, HIGH - 0.6, 121.5), 4, -0.2);
    b.grove(&isle, &[(12.4, 107.4, 1.1), (4.0, 103.6, 0.8)], 1.9);
    b.item(Pickup::Medkit, vec3(-0.4, HIGH + 0.6, 109.6));
    finish_island(b, &isle, 5);
}

fn poles(b: &mut Builder) {
    b.go(Move::Walk, vec3(2.0, HIGH, 130.6));
    for (z, y) in [(133.6, HIGH + 3.0), (136.8, HIGH + 3.3)] {
        for x in [-0.9, 4.9] {
            b.broken_column(vec3(x, HIGH - 6.0, z), 10.4, 0.42, z as i32);
        }
        b.pole(vec3(-0.5, y, z), vec3(4.5, y, z));
        b.go(Move::Pole, vec3(2.0, y, z));
    }
    b.go(Move::Pole, vec3(2.0, STAIR, 141.0));
    b.near(vec3(2.0, HIGH, 129.0), 2.2, Action::Hint("hint.pole"));
    b.item(Pickup::Gem, vec3(2.0, HIGH + 1.9, 135.2));
    b.item(Pickup::Gem, vec3(2.0, HIGH + 1.9, 138.4));
    b.ruins(vec3(-1.6, HIGH, 126.0), 0.9, 3, 19);
}

fn stairs(b: &mut Builder) {
    b.floating_slab(vec3(-5.0, STAIR - 0.8, 140.0), vec3(7.0, STAIR, 147.0), 29);
    b.stairs(-3.6, 3.6, vec2(146.4, STAIR), vec2(152.0, CLEARING), 12);
    b.floating_slab(vec3(-4.8, CLEARING - 0.7, 152.0), vec3(4.8, CLEARING, 158.5), 30);
    for x in [-4.4, 4.4] {
        b.solid(Mat::Stone, vec3(x - 0.7, STAIR - 0.6, 146.0), vec3(x + 0.7, CLEARING + 0.5, 153.0));
        b.fire_bowl(vec3(x, CLEARING + 0.5, 152.2), 1.1, AETHER);
        b.guardian(vec3(x * 0.98, STAIR, 144.4), PI, 0.62);
    }
    b.go(Move::Walk, vec3(0.4, STAIR, 144.5));
    b.go(Move::Walk, vec3(0.0, CLEARING, 153.2));
    b.near(vec3(0.6, STAIR, 143.0), 3.0, Action::Say("say.stairs"));
    b.gems(vec3(0.0, STAIR + 0.6, 147.5), vec3(0.0, CLEARING, 152.4), 4, 0.0);
}

/// High ground to the west: it closes the horizon and feeds the waterfalls.
fn massif(b: &mut Builder) {
    let isle = Island {
        discs: vec![
            (vec3(-34.0, 11.0, 44.0), 12.0),
            (vec3(-36.0, 19.0, 72.0), 15.0),
            (vec3(-32.0, 27.0, 104.0), 15.5),
            (vec3(-36.0, 33.0, 136.0), 15.0),
            (vec3(-46.0, 38.0, 172.0), 16.0),
        ],
        bumps: 1.6,
        depth: 58.0,
        seed: 6.0,
        step: 1.6,
        solid: false,
        grass: 0.4,
        ..Default::default()
    };
    let spots: Vec<(f32, f32, f32)> = (0..34)
        .map(|k| {
            let (u, v) = (terrain::hash(k, 5, 1), terrain::hash(k, 6, 2));
            let z = 40.0 + u * 134.0;
            (-24.0 - v * 20.0 - (z - 40.0) * 0.06, z, 1.5 + terrain::hash(k, 7, 3) * 1.1)
        })
        .filter(|(x, z, _)| isle.sdf(vec2(*x, *z)) < -1.5)
        .collect();
    b.grove(&isle, &spots, 0.15);
    isle.build(b);
    terrain::grow_grass(b, &isle);
    for (z, w, drop) in [(58.0, 4.5, 46.0), (97.0, 7.0, 60.0), (121.0, 4.0, 60.0), (150.0, 6.0, 60.0)] {
        // Walk east until the rim.
        let mut x = -34.0;
        while isle.sdf(vec2(x, z)) < -0.6 && x < 0.0 {
            x += 0.25;
        }
        let at = vec3(x, isle.height(vec2(x, z)) + 0.15, z);
        terrain::waterfall(b, at, Vec3::X, w, drop);
    }
}
