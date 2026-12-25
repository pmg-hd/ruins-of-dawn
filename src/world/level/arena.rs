//! Open-air arena of the Colossus, the relic chamber, and the islands on the horizon.
use super::{
    abyss::TOP as Y,
    build::{Aabb, Action, Area, Builder, Encounter, Flag, Mat, Move, PROUD},
    parts::AETHER,
    shapes::{Buf, Frame3},
    temple::{plain_wall, stone_gate},
};
use crate::{
    types::*,
    world::{SpawnKind, UseKind, physics::Surface, terrain},
};
use std::f32::consts::{PI, TAU};

const CENTER: Vec3 = vec3(0.0, Y, 404.0);
const RADIUS: f32 = 20.0;

pub fn build(b: &mut Builder) {
    b.area = Area::Arena;
    corridor(b);
    arena(b);
    b.area = Area::Relic;
    relic(b);
    b.area = Area::Vista;
    horizon(b);
}

fn corridor(b: &mut Builder) {
    b.floor(vec3(-4.0, Y - 0.6, 375.0), vec3(4.0, Y, 380.2));
    // Threshold over the rim of the arena.
    b.solid(Mat::Stone, vec3(-4.0, Y - 0.6, 380.2), vec3(4.0, Y, 386.0));
    for s in [-1.0f32, 1.0] {
        b.solid(Mat::Stone, vec3((s * 4.0).min(s * 5.0), Y - 1.0, 376.2), vec3((s * 4.0).max(s * 5.0), Y + 6.0, 382.4));
        b.fire_bowl(vec3(s * 3.2, Y, 377.4), 1.1, AETHER);
        b.gold_band(vec3(s * 4.0, Y + 5.2, 376.2), vec3(s * 4.0, Y + 5.2, 382.4), vec3(-s, 0.0, 0.0), 0.5);
    }
    b.solid(Mat::Stone, vec3(-5.2, Y + 6.0, 376.0), vec3(5.2, Y + 6.8, 382.6));
    b.portal_wall((-6.5, 6.5), (Y, Y + 8.6), (382.4, 384.0), vec2(4.4, 5.6));
    stone_gate(b, vec3(0.0, Y, 383.2), vec2(4.4, 5.6), Some(Flag::BossWon), Some(Flag::ArenaSealed));
    b.checkpoint(vec3(0.0, Y, 380.6), 0.0);
    b.near(vec3(0.0, Y, 379.0), 3.0, Action::Say("say.before_boss"));
    b.near(vec3(0.0, Y, 379.0), 3.0, Action::Objective("objective.enter_arena"));
    b.item(Pickup::Medkit, vec3(-3.2, Y + 0.6, 381.4));
    b.item(Pickup::Medkit, vec3(3.2, Y + 0.6, 381.4));
    b.go(Move::Walk, vec3(0.0, Y, 379.0));
    b.go(Move::Walk, vec3(0.0, Y, 387.0));
}

/// Radius of the compass rose in the middle of the paving.
const ROSE: f32 = 4.2;

/// A dark disc with a star of eight points, each half gold and half pale stone. The four long ones show the way through the arena.
fn compass(b: &mut Builder, f: Frame3) {
    b.buf(Mat::Rune, CENTER).lathe(f, &[(ROSE, 0.0), (0.0, 0.0)], 64, false);
    let at = |a: f32, r: f32| f.p(vec3(a.sin() * r, PROUD, a.cos() * r));
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let tip = if k % 2 == 0 { 3.75 } else { 2.7 };
        for (mat, side) in [(Mat::Gold, 0.24), (Mat::Paving, -0.24)] {
            let p = [at(a, 1.1), at(a + side, 1.45), at(a, tip)];
            let v = p.map(|p| b.buf(mat, CENTER).vert(p, Vec3::Y, [p.x * 0.4, p.z * 0.4], Vec3::ONE, 0.0));
            let g = b.buf(mat, CENTER);
            if side > 0.0 { g.tri(v[0], v[2], v[1]) } else { g.tri(v[0], v[1], v[2]) }
        }
    }
    for (r, w) in [(0.98, 0.14), (0.5, 0.5)] {
        b.buf(Mat::Gold, CENTER).lathe(f, &[(r, PROUD), (r - w, PROUD)], 48, false);
    }
}

fn arena(b: &mut Builder) {
    let f = Frame3::at(CENTER);
    let g = b.buf(Mat::Stone, CENTER);
    g.ground_shade = 0.3;
    // The stone rim lies a little lower than the paving and than the floors that come in through the gates.
    let (court, rim) = (RADIUS - 3.0, -PROUD);
    let drum = [(24.0, -34.0), (23.0, -7.0), (24.2, -5.0), (24.2, -1.0), (23.6, -1.0), (23.6, rim), (court, rim), (court, 0.0)];
    g.lathe(f, &drum, 64, false);
    g.ground_shade = 0.0;
    b.buf(Mat::Paving, CENTER).lathe(f, &[(court, 0.0), (ROSE, 0.0)], 64, false);
    b.hull(CENTER + vec3(-24.0, -2.0, -22.0), CENTER + vec3(24.0, 0.0, 24.0), Surface::Stone);
    for y in [-5.0, -2.6] {
        b.ring(CENTER + Vec3::Y * y, 24.2, 0.7);
    }
    // Sun inlay.
    for (r, w) in [(RADIUS - 3.4, 0.22), (11.5, 0.3), (4.4, 0.3)] {
        b.buf(Mat::Gold, CENTER).lathe(f, &[(r, PROUD), (r - w, PROUD)], 64, false);
    }
    for k in 0..24 {
        let a = k as f32 / 24.0 * TAU;
        let (r0, r1) = if k % 2 == 0 { (4.8, 11.0) } else { (6.4, 9.6) };
        let p = CENTER + vec3(a.sin(), 0.0, a.cos()) * (r0 + r1) * 0.5;
        b.show_at(Mat::Gold, Frame3::yaw(p, a), vec3(0.2, PROUD, (r1 - r0) * 0.5), Vec3::ONE);
    }
    compass(b, f);

    // Colonnade with a parapet that keeps everybody inside.
    const N: usize = 24;
    for k in 0..N {
        let a = (k as f32 + 0.5) / N as f32 * TAU;
        let next = (k as f32 + 1.5) / N as f32 * TAU;
        let at = |a: f32, r: f32| CENTER + vec3(a.sin(), 0.0, a.cos()) * r;
        let door = |a: f32| a.cos().abs() > 0.96;
        let p = at(a, RADIUS + 1.4);
        let tall = [8.2, 8.2, 5.0, 8.2, 8.2, 8.2, 3.4, 8.2, 8.2, 6.0, 8.2, 8.2][k % 12];
        if tall > 8.0 {
            b.column(p, tall, 0.62);
        } else {
            b.broken_column(p, tall, 0.62, k as i32);
        }
        let whole = |k: usize| [true, true, false, true, true, true, false, true, true, false, true, true][k % 12];
        if whole(k) && whole((k + 1) % N) {
            let mid = (p + at(next, RADIUS + 1.4)) * 0.5;
            let yaw = (a + next) * 0.5;
            let span = (p - at(next, RADIUS + 1.4)).length();
            b.show_at(Mat::Stone, Frame3::yaw(mid + Vec3::Y * 8.6, yaw), vec3(span * 0.53, 0.4, 0.8), Vec3::ONE);
            // Neighbours overlap: one of every two is thicker.
            let thick = 0.08 + PROUD * (k % 2) as f32;
            b.show_at(Mat::Gold, Frame3::yaw(mid + Vec3::Y * 9.06, yaw), vec3(span * 0.535, thick, 0.86), Vec3::ONE);
        }
        let mid_a = (a + next) * 0.5;
        if !door(mid_a) {
            b.parapet_until(at(a, RADIUS + 0.9), at(next, RADIUS + 0.9), door(mid_a + TAU / N as f32));
            // Taller invisible wall: a strong hit must not throw anyone over it.
            let c = at(mid_a, RADIUS + 1.6) + Vec3::Y * 3.0;
            b.hull_at(Frame3::yaw(c, mid_a), vec3(3.0, 3.0, 0.4), Surface::Stone);
        }
    }
    // From the gates to the columns where the parapet begins. Nobody slips through between them, nor is thrown over.
    for s in [-1.0f32, 1.0] {
        for (z0, z1) in [(382.6, 385.0), (423.0, 425.8)] {
            let (inner, outer) = (s * 2.4, s * 8.4);
            b.solid(Mat::Stone, vec3(inner.min(outer), Y, z0), vec3(inner.max(outer), Y + 3.0, z1));
            let c = vec3(s * 7.4, Y + 4.5, (z0 + z1) * 0.5);
            b.hull(c - vec3(1.4, 1.5, 0.6), c + vec3(1.4, 1.5, 0.6), Surface::Stone);
        }
    }
    // Stumps to hide behind.
    for (x, z) in [(-9.5, -5.5), (9.5, -5.5), (-9.5, 6.5), (9.5, 6.5)] {
        b.broken_column(CENTER + vec3(x, 0.0, z), 2.3, 0.95, (x + z) as i32);
        b.item(Pickup::Medkit, CENTER + vec3(x * 1.45, 0.6, z * 1.2));
    }
    for a in [0.8, 2.35, 3.95, 5.5f32] {
        b.brazier(CENTER + vec3(a.sin(), 0.0, a.cos()) * 18.4, 1.5);
    }
    b.level.boss = (CENTER, RADIUS - 1.0);
    b.spawn(SpawnKind::Colossus, CENTER + vec3(0.0, 0.0, 9.0), PI, 5);
    let zone = Aabb::new(CENTER + vec3(-16.0, -1.0, -15.5), CENTER + vec3(16.0, 8.0, 18.0));
    b.level.encounters.push(Encounter { zone, waves: vec![5], seals: Some(Flag::ArenaSealed), won: Flag::BossWon });
    b.trigger(zone, Action::Objective("objective.defeat_colossus"));
    b.trigger(zone, Action::Say("say.boss_wakes"));
    b.trigger(zone, Action::Hint("hint.boss"));
    let all = Aabb::new(CENTER + vec3(-24.0, -2.0, -28.0), CENTER + vec3(24.0, 12.0, 24.0));
    b.trigger_after(all, Action::Say("say.boss_falls"), Some(Flag::BossWon));
    b.trigger_after(all, Action::Objective("objective.take_heart"), Some(Flag::BossWon));
    stone_gate(b, vec3(0.0, Y, 425.2), vec2(4.4, 5.6), Some(Flag::BossWon), None);
    b.go(Move::Walk, vec3(3.0, Y, 404.0));
    b.go(Move::Walk, vec3(0.0, Y, 422.0));
}

/// Domed sanctuary where the Heart of Dawn floats.
fn relic(b: &mut Builder) {
    b.portal_wall((-10.5, 10.5), (Y, Y + 8.6), (424.6, 426.0), vec2(4.4, 5.6));
    b.solid(Mat::Stone, vec3(-4.0, Y - 0.6, 422.4), vec3(4.0, Y, 427.8));
    b.floor(vec3(-3.0, Y - 1.0, 427.8), vec3(3.0, Y, 432.0));
    for s in [-1.0f32, 1.0] {
        plain_wall(b, vec3((s * 2.6).min(s * 3.6), Y - 1.0, 426.0), vec3((s * 2.6).max(s * 3.6), Y + 5.6, 432.0));
    }
    plain_wall(b, vec3(-3.6, Y + 5.6, 426.0), vec3(3.6, Y + 6.4, 432.4));
    // Sill over the seam between both floors.
    b.show(Mat::StoneDeep, vec3(-2.9, Y - 0.2, 430.8), vec3(2.9, Y + PROUD, 432.0));
    let c = vec3(0.0, Y, 440.0);
    let f = Frame3::at(c);
    let r = 9.0;
    b.buf(Mat::PavingDeep, c).lathe(f, &[(r + 0.1, 0.0), (0.0, 0.0)], 40, false);
    b.hull(c - vec3(r, 1.0, r), c + vec3(r, 0.0, r), Surface::Stone);
    for (ro, w) in [(7.4, 0.16), (3.4, 0.16)] {
        b.buf(Mat::Gold, c).lathe(f, &[(ro, PROUD), (ro - w, PROUD)], 48, false);
    }
    // Wall and dome seen from inside, open towards the corridor.
    const SIDES: usize = 40;
    let gap = 0.36;
    let wall = b.buf(Mat::StoneDeep, c);
    wall.lathe_arc(f, &[(r, 6.0), (r, 0.0)], SIDES, false, -PI + gap, PI - gap);
    let curve: Vec<(f32, f32)> = (0..=8)
        .map(|k| {
            let a = k as f32 / 8.0 * 1.36;
            (r * a.cos(), 6.0 + r * 0.85 * a.sin())
        })
        .rev()
        .collect();
    wall.lathe(f, &curve, SIDES, true);
    let mut g = Buf::default();
    g.lathe(f, &curve, SIDES, false);
    b.mesh_hull(&g, Surface::Stone);
    b.show(Mat::StoneDeep, c + vec3(-3.6, 5.5, -r - 0.4), c + vec3(3.6, 7.6, -r + 0.5));
    for k in (0..16).step_by(2) {
        let a = k as f32 / 16.0 * TAU;
        if a.cos() > -0.88 {
            b.column(c + vec3(a.sin(), 0.0, a.cos()) * (r - 0.9), 6.0, 0.36);
        }
    }
    // One hull for each side of the wall, a hand in front of it: the camera must not get behind what is drawn.
    let side = (PI - gap) / SIDES as f32;
    for k in 0..SIDES {
        let a = -PI + gap + side * (2 * k + 1) as f32;
        let d = vec3(a.sin(), 0.0, a.cos());
        let half = vec3(r * side.tan() + 0.05, 3.0, 0.4);
        b.hull_at(Frame3::yaw(c + d * (r * side.cos() - 0.08 + half.z) + Vec3::Y * half.y, a), half, Surface::Stone);
    }
    // Cornice, seen from below.
    b.buf(Mat::Gold, c).lathe(f, &[(r, 6.1), (r - 0.25, 6.0), (r - 0.25, 5.8), (r, 5.7)], 40, true);
    outer_dome(b, c, r + 0.9);
    // Altar.
    let steps = [(2.2, 0.0), (2.2, 0.2), (1.7, 0.2), (1.7, 0.4), (0.0, 0.4)];
    b.buf(Mat::StoneDeep, c).lathe(f, &steps, 32, false);
    let mut g = Buf::default();
    g.lathe(f, &steps, 20, false);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Gold, c).lathe(f, &[(0.7, 0.4), (0.3, 0.6), (0.24, 0.95), (0.55, 1.25), (0.62, 1.32), (0.0, 1.22)], 20, true);
    b.hull(c - vec3(0.4, 0.0, 0.4), c + vec3(0.4, 1.3, 0.4), Surface::Stone);
    b.usable(UseKind::Relic, c - Vec3::Z * 1.0, -Vec3::Z, false);
    b.light_shaft(c + Vec3::Y * 13.4, c + Vec3::Y * 0.4, 2.6);
    b.level.lamps.push(PointLight { pos: c + Vec3::Y * 2.4, color: vec3(1.0, 0.8, 0.45) * 2.4, radius: 13.0 });
    for s in [-1.0, 1.0] {
        b.crystals(c + vec3(s * 5.4, 0.0, 3.6), 1.4, if s < 0.0 { 80 } else { 81 });
    }
    b.checkpoint(vec3(0.0, Y, 428.6), 0.0);
    b.near(vec3(0.0, Y, 429.0), 3.0, Action::Say("say.relic_1"));
    b.near(c - Vec3::Z * 3.4, 2.6, Action::Say("say.relic_2"));
    b.go(Move::Walk, vec3(0.0, Y, 428.6));
    b.go(Move::Walk, c - Vec3::Z * 1.9);
}

/// Gilded shell seen from the arena, with a lantern over the oculus.
fn outer_dome(b: &mut Builder, c: Vec3, r: f32) {
    let f = Frame3::at(c);
    b.area = Area::Arena;
    let drum = [(r - 2.0, -9.0), (r, -3.0), (r, 5.4), (r + 0.35, 5.4), (r + 0.35, 6.2), (r, 6.2)];
    // Open where the corridor comes in.
    let gap = 0.4;
    b.buf(Mat::Stone, c).lathe_arc(f, &drum, 48, false, -PI + gap, PI - gap);
    let curve: Vec<(f32, f32)> = (0..=10)
        .map(|k| {
            let a = k as f32 / 10.0 * 1.34;
            (r * a.cos(), 6.2 + r * 0.86 * a.sin())
        })
        .collect();
    b.buf(Mat::Gold, c).lathe(f, &curve, 48, true);
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * TAU;
        let d = vec3(a.sin(), 0.0, a.cos());
        let rib: Vec<Vec3> = curve.iter().map(|(x, y)| c + d * (x + 0.05) + Vec3::Y * *y).collect();
        b.buf(Mat::Stone, c).tube(&rib, 0.24, 0.16, 6);
    }
    let (eye, top) = (r * 1.34f32.cos(), 6.2 + r * 0.86 * 1.34f32.sin());
    b.buf(Mat::Stone, c).lathe(f, &[(eye + 0.25, top - 0.2), (eye + 0.25, top + 0.35), (eye - 0.15, top + 0.35), (eye - 0.15, top - 0.2)], 24, false);
    b.area = Area::Relic;
}

fn horizon(b: &mut Builder) {
    for (k, (x, y, z, r, t)) in [
        (64.0, 4.0, 38.0, 13.0, 7),
        (108.0, 26.0, 96.0, 19.0, 9),
        (52.0, -12.0, 112.0, 10.0, 5),
        (86.0, 14.0, 172.0, 16.0, 8),
        (-88.0, -8.0, 14.0, 16.0, 7),
        (150.0, 44.0, 190.0, 26.0, 9),
        (-120.0, 40.0, 210.0, 24.0, 8),
        (78.0, 30.0, 262.0, 13.0, 5),
        (110.0, 34.0, 350.0, 20.0, 8),
        (-92.0, 30.0, 330.0, 18.0, 7),
        (64.0, 52.0, 452.0, 15.0, 6),
        (-70.0, 40.0, 470.0, 20.0, 8),
        (0.0, 24.0, 540.0, 26.0, 9),
        (-44.0, -26.0, -30.0, 15.0, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec3(x, y, z);
        terrain::far_island(b, at, r, t, 100 + k as u32);
        if k % 3 == 1 {
            // Ruined watchtower: a landmark to dream about.
            let base = at + vec3(r * 0.2, 1.0, 0.0);
            b.show(Mat::Stone, base - vec3(2.2, 3.0, 2.2), base + vec3(2.2, 9.0, 2.2));
            b.show(Mat::Stone, base + vec3(-2.6, 9.0, -2.6), base + vec3(2.6, 9.8, 2.6));
            b.dome(base + Vec3::Y * 9.8, 2.0, 0.8);
        }
    }
}
