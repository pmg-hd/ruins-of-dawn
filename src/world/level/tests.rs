//! Checks that the level can be finished with the moves she really has.
use super::build::{Flag, Level, Move, Shape};
use crate::{
    chapter::Chapter,
    types::*,
    world::{SpawnKind, World, physics::{Physics, Surface}, puzzles},
};
use std::collections::{HashSet, VecDeque};

const RADIUS: f32 = 0.32;
const HEIGHT: f32 = 1.65;
const JUMP: f32 = 1.25;
const RUN_JUMP: f32 = 4.2;
const REACH: f32 = 2.3;
const ROPE: f32 = 14.0;

fn world() -> (World, Physics) {
    world_of(Chapter::Prologue)
}
fn world_of(chapter: Chapter) -> (World, Physics) {
    let mut ph = Physics::new();
    let w = World::from_level(super::build(chapter), &mut ph);
    ph.step(1.0 / 60.0);
    (w, ph)
}

/// Height of the ground under `p`, looking from 1 m above it.
fn ground(ph: &Physics, p: Vec3) -> Option<f32> {
    ph.ray(p + Vec3::Y, -Vec3::Y, 3.0).map(|h| h.point.y)
}
fn flat(v: Vec3) -> f32 {
    vec2(v.x, v.z).length()
}

fn lever(w: &World, sets: Flag) -> u32 {
    w.level.levers.iter().find(|l| l.sets == sets).expect("a lever").usable
}

// A stacked plan must match the actual save indices and the boxes
// that can fire on each floor, including the short vertical extent.
fn check_survey(level: &Level, plan: &serde_json::Value) {
    use super::build::Action;
    let survey = &plan["survey"];
    if let Some(landings) = survey["landings"].as_array() {
        // One district can have several dry restarts. The port also
        // has non-centred boxes, including the entire post-battle pier.
        assert_eq!(survey["landingAxes"], "x, y, z");
        assert_eq!(level.checkpoints.len(), landings.len());
        let read = |v: &serde_json::Value| Vec3::from_array(serde_json::from_value(v.clone()).unwrap());
        for (i, (cp, saved)) in level.checkpoints.iter().zip(landings).enumerate() {
            assert_eq!(cp.id as usize, i);
            assert!(cp.pos.abs_diff_eq(read(&saved["feet"]), 0.0001), "landing {i}");
            if i == 0 {
                continue;
            }
            let zone = level.triggers.iter()
                .find(|t| matches!(t.act, Action::Checkpoint(n) if n == cp.id)).unwrap().zone;
            assert!(zone.lo.abs_diff_eq(read(&saved["lo"]), 0.0001), "lower corner of {i}");
            assert!(zone.hi.abs_diff_eq(read(&saved["hi"]), 0.0001), "upper corner of {i}");
        }
        return;
    }
    let order = survey["order"].as_array().unwrap();
    assert_eq!(order.len(), level.checkpoints.len());
    let radius = survey["radius"].as_f64().unwrap() as f32;
    let height = survey["halfHeight"].as_f64().unwrap() as f32;
    let half = vec3(radius, height, radius);
    for (id, c) in order.iter().zip(&level.checkpoints) {
        let room = &plan["rooms"][id.as_str().unwrap()];
        let [east, south, up] = ["x", "y", "z"].map(|k| room[k].as_f64().unwrap() as f32);
        assert_eq!(c.pos, vec3(east, up, -south), "checkpoint {id}");
        if c.id == 0 {
            continue;
        }
        let zone = level.triggers.iter()
            .find(|t| matches!(t.act, Action::Checkpoint(n) if n == c.id)).unwrap().zone;
        assert_eq!(zone.lo, c.pos - half, "lower bound of {id}");
        assert_eq!(zone.hi, c.pos + half, "upper bound of {id}");
    }
}

#[test]
fn checkpoints_stand_on_solid_ground() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/campaign/campaign.json");
    let sheets: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for chapter in Chapter::ALL {
        let (mut w, mut ph) = world_of(chapter);
        for plan in sheets.iter().filter(|p| p["survey"]["halfHeight"].is_number() || p["survey"]["landings"].is_array()) {
            if Chapter::from_code(plan["chapter"].as_str().unwrap()).unwrap() == chapter {
                check_survey(&w.level, plan);
            }
        }
        let list = w.checkpoints.clone();
        assert!(list.len() >= 7);
        for (k, c) in list.iter().enumerate() {
            assert_eq!(c.id, k as u32);
            w.restore(c.id, &mut ph);
            ph.step(1.0 / 60.0);
            let y = ground(&ph, c.pos).unwrap_or(f32::MIN);
            assert!((y - c.pos.y).abs() < 0.12, "checkpoint {k}: ground at {y}, expected {}", c.pos.y);
            assert!(ph.capsule_free(c.pos + Vec3::Y * 0.06, RADIUS, HEIGHT), "checkpoint {k} is blocked");
            assert!(w.kill_y(c.pos) < c.pos.y - 4.0);
        }
    }
}

#[test]
fn main_route_is_within_her_reach() {
    for chapter in Chapter::ALL {
        let l = super::build(chapter);
        assert!(l.route.len() > 40);
        for (k, leg) in l.route.iter().enumerate() {
            let d = leg.to - leg.from;
            let (far, up) = (flat(d), d.y);
            let ok = match leg.how {
                Move::Walk => true,
                Move::Drop => (-3.3..=0.0).contains(&up) && far < 2.8,
                Move::Jump => far <= RUN_JUMP - 0.6 && up <= JUMP - 0.5,
                Move::Grab => far <= 2.5 && up <= JUMP + REACH - 0.6 && up >= 1.2,
                Move::Shimmy => up.abs() < 1e-3,
                // From hanging, she jumps with her hands at the height of the ledge.
                Move::Hop => far <= 2.1 && up <= if far > 0.6 { 1.1 } else { 1.9 },
                Move::Mantle => far < 1.6 && up.abs() < 0.1,
                Move::Vines => far < 1.6,
                Move::Swing => (leg.to - leg.from - Vec3::Y * 1.2).length() < ROPE,
                Move::Pole => far <= 5.0 && up <= JUMP + REACH - 0.2,
                Move::Ride => true,
            };
            assert!(ok, "leg {k} {:?} from {} to {}: {far:.2} m across, {up:.2} m up", leg.how, leg.from, leg.to);
        }
    }
}

#[test]
fn walking_legs_have_continuous_ground() {
    for chapter in Chapter::ALL {
        let (mut w, mut ph) = world_of(chapter);
        let last = w.checkpoints.len() as u32 - 1;
        w.restore(last, &mut ph);
        w.open_everything(&mut ph);
        ph.step(1.0 / 60.0);
        let legs: Vec<_> = w.level.route.iter().copied().filter(|l| l.how == Move::Walk).collect();
        for leg in legs {
            let n = (flat(leg.to - leg.from) / 0.4).ceil().max(1.0) as i32;
            let mut y = ground(&ph, leg.from).unwrap_or(f32::MIN);
            assert!((y - leg.from.y).abs() < 0.35, "{:?} starts at {y}", leg);
            for k in 1..=n {
                let p = leg.from.lerp(leg.to, k as f32 / n as f32);
                let next = ground(&ph, p.with_y(y)).unwrap_or(f32::MIN);
                assert!((next - y).abs() < 0.42, "{:?}: ground jumps from {y} to {next} at {p}", leg);
                y = next;
                assert!(ph.capsule_free(p.with_y(y + 0.36), RADIUS - 0.04, HEIGHT - 0.4), "{:?}: blocked at {p}", leg);
            }
            assert!((y - leg.to.y).abs() < 0.35, "{:?} ends at {y}", leg);
        }
    }
}

#[test]
fn ledges_have_room_to_hang_and_to_stand() {
    for chapter in Chapter::ALL {
        let (w, ph) = world_of(chapter);
        for l in &w.ledges {
            let dir = (l.b - l.a).normalize();
            assert!((l.b - l.a).length() > 1.0 && l.normal.dot(dir).abs() < 1e-3);
            for t in [0.12, 0.5, 0.88] {
                let p = l.a.lerp(l.b, t);
                let body = p + l.normal * (RADIUS + 0.06) - Vec3::Y * 1.9;
                assert!(ph.capsule_free(body, RADIUS, HEIGHT), "no room to hang from {p}");
                if l.top {
                    let feet = p - l.normal * (RADIUS + 0.12) + Vec3::Y * 0.05;
                    assert!(ph.capsule_free(feet, RADIUS, HEIGHT), "no room on top of {p}");
                    let y = ground(&ph, feet).unwrap_or(f32::MIN);
                    assert!((y - p.y).abs() < 0.15, "ledge at {p} but the floor is at {y}");
                }
            }
        }
    }
}

#[test]
fn vines_and_rings_are_reachable() {
    for chapter in Chapter::ALL {
        let (w, ph) = world_of(chapter);
        for v in &w.walls {
            let foot = v.center - Vec3::Y * v.half_h + v.normal * 0.5;
            let y = ground(&ph, foot).unwrap_or(f32::MIN);
            assert!(foot.y - y < JUMP + REACH - 1.0, "vines at {} start too high", v.center);
            let top = v.center + Vec3::Y * v.half_h - v.normal * 0.6;
            assert!(!v.top_exit || (ground(&ph, top).unwrap_or(f32::MIN) - top.y).abs() < 0.15, "no floor above {}", v.center);
        }
        for g in &w.grapples {
            let near = w.level.route.iter().any(|l| (l.from + Vec3::Y * 1.2 - g.pos).length() < ROPE);
            assert!(near && g.rope < ROPE, "ring at {} is out of reach", g.pos);
        }
    }
}

#[test]
fn blocks_can_solve_the_puzzle() {
    // Breadth-first search over a grid of block centres, using the real pushing code.
    const STEP: f32 = 0.35;
    let reach = |k: u32, goals: &[Vec3]| {
        let (mut w, mut ph) = world();
        let home = w.blocks[k as usize].pos;
        let key = |p: Vec3| ((p.x / STEP).round() as i32, (p.z / STEP).round() as i32);
        let mut seen = HashSet::from([key(home)]);
        let mut queue = VecDeque::from([home]);
        let mut left: Vec<Vec3> = goals.to_vec();
        while let Some(p) = queue.pop_front() {
            left.retain(|g| flat(*g - p) > 0.4);
            if left.is_empty() {
                return true;
            }
            for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                w.blocks[k as usize].pos = p;
                if w.push_block(k, d * STEP, &mut ph).length() < STEP * 0.9 {
                    continue;
                }
                let q = w.blocks[k as usize].pos;
                if seen.insert(key(q)) {
                    queue.push_back(q);
                }
            }
        }
        false
    };
    let l = super::build(Default::default());
    let (a, b) = (l.plates[0].pos, l.plates[1].pos);
    let step_stool = vec3(-9.6, a.y, 260.0);
    assert!(reach(0, &[step_stool, a, b]), "the first block cannot reach the balcony or the plates");
    assert!(reach(1, &[a, b]), "the second block cannot reach the plates");
}

#[test]
fn puzzle_opens_the_gate() {
    let (mut w, mut ph) = world();
    let mut ev = vec![];
    let away = vec3(0.0, 0.0, -6.0);
    w.restore(Flag::PuzzleSolved.done_by() - 1, &mut ph);
    let (alcove, last) = (lever(&w, Flag::AlcoveOpen), lever(&w, Flag::PuzzleSolved));
    w.use_item(alcove, &mut ev);
    assert!(w.state.has(Flag::AlcoveOpen));
    assert!(!w.usables[last as usize].enabled, "the final lever must wait for the plates");
    for k in 0..2 {
        w.blocks[k].pos = w.level.plates[k].pos + vec3(0.3, 0.5, 0.0);
    }
    (0..60).for_each(|_| w.update(1.0 / 60.0, &mut ph, away, 0, &mut ev));
    assert!(w.usables[last as usize].enabled);
    w.use_item(last, &mut ev);
    assert!(w.state.has(Flag::PuzzleSolved));
    (0..200).for_each(|_| w.update(1.0 / 60.0, &mut ph, away, 0, &mut ev));
    let gate = w.level.gates.iter().position(|g| g.open_when == Some(Flag::PuzzleSolved)).expect("gate");
    assert_eq!(w.state.gates[gate], 1.0);
    w.restore(Flag::PuzzleSolved.done_by(), &mut ph);
    assert_eq!(w.objective, "objective.pass_gate", "a solved puzzle must not stay as the objective");
}

#[test]
fn both_seals_open_the_great_door() {
    let (mut w, mut ph) = world();
    let mut ev = vec![];
    let court = vec3(0.0, 18.0, 174.0);
    w.restore(Flag::ClearingWon.done_by() - 1, &mut ph);
    let levers = [Flag::WestSeal, Flag::EastSeal].map(|f| lever(&w, f));
    w.update(1.0 / 60.0, &mut ph, court, 0, &mut ev);
    assert!(levers.iter().all(|l| w.usables[*l as usize].enabled), "a lever that does nothing seems broken");
    // Two waves, each one alive for a while and then gone.
    for alive in [2, 0, 2, 0] {
        (0..150).for_each(|_| w.update(1.0 / 60.0, &mut ph, court, alive, &mut ev));
    }
    assert!(w.state.has(Flag::ClearingWon));
    for (k, l) in levers.into_iter().enumerate() {
        assert!(!w.state.has(Flag::DoorOpen), "opens after {k} seals");
        w.use_item(l, &mut ev);
        w.update(1.0 / 60.0, &mut ph, court, 0, &mut ev);
        // A fall on the way to the other seal costs neither this one nor the fight.
        let camp = Flag::ClearingWon.done_by();
        assert!(ev.iter().any(|e| matches!(e, Event::Checkpoint(id) if *id == camp)));
        w.restore(camp, &mut ph);
        assert!(w.state.has(Flag::ClearingWon) && w.state.levers.iter().filter(|a| **a == 1.0).count() == k + 1);
    }
    assert!(w.state.has(Flag::DoorOpen));
    w.restore(Flag::ClearingWon.done_by() - 1, &mut ph);
    assert!(!w.state.has(Flag::WestSeal), "an earlier checkpoint starts the clearing over");
}

#[test]
fn restore_works_for_every_checkpoint() {
    for chapter in Chapter::ALL {
        let (mut w, mut ph) = world_of(chapter);
        let n = w.checkpoints.len() as u32;
        for id in (0..n).chain((0..n).rev()) {
            w.restore(id, &mut ph);
            for f in Flag::of(chapter).filter(|_| !chapter.open()) {
                assert_eq!(w.state.has(f), f.done_by() <= id, "{f:?} at checkpoint {id}");
            }
            for (g, open) in w.level.gates.iter().zip(&w.state.gates) {
                assert_eq!(*open == 1.0, puzzles::gate_open(g, &w.state.flags));
            }
            assert!(chapter.open() || crate::i18n::t(w.objective) != w.objective, "{} has no text", w.objective);
            let mut ev = vec![];
            let at = w.checkpoints[id as usize].pos;
            w.update(1.0 / 60.0, &mut ph, at, 0, &mut ev);
            assert!(!ev.iter().any(|e| matches!(e, Event::Checkpoint(_))), "checkpoint {id} fires again");
        }
    }
}

#[test]
fn fights_open_their_gates_and_the_relic_ends_the_game() {
    let (mut w, mut ph) = world();
    let mut ev = vec![];
    w.restore(Flag::BossWon.done_by() - 1, &mut ph);
    let center = w.boss_center;
    let mut run = |w: &mut World, n: usize, alive: usize| {
        let mut ev = vec![];
        (0..n).for_each(|_| w.update(1.0 / 60.0, &mut ph, center, alive, &mut ev));
        ev
    };
    assert!(run(&mut w, 5, 0).iter().any(|e| matches!(e, Event::Trigger(5))));
    run(&mut w, 200, 1);
    assert!(w.state.has(Flag::ArenaSealed) && !w.state.has(Flag::BossWon));
    let relic = w.usables.iter().find(|u| u.kind == crate::world::UseKind::Relic).expect("relic").id;
    w.use_item(relic, &mut ev);
    assert!(ev.is_empty(), "the relic must wait for the boss");
    run(&mut w, 200, 0);
    assert!(w.state.has(Flag::BossWon));
    w.use_item(relic, &mut ev);
    assert!(ev.iter().any(|e| matches!(e, Event::RelicTaken)));
}

#[test]
fn tall_grass_keeps_out_of_the_way() {
    for chapter in Chapter::ALL {
        let (w, ph) = world_of(chapter);
        assert!(w.level.thickets.len() >= match chapter {
            Chapter::Prologue => 10,
            Chapter::Court => 4,
            Chapter::Harbour => 3,
            Chapter::Home | Chapter::Canopy => 2,
            Chapter::Pass => 2,
            Chapter::Roots => 2,
            Chapter::Mine => 2,
            Chapter::Keep => 2,
            Chapter::Lagoon => 2,
            Chapter::Orrery => 2,
            Chapter::Basalt => 2,
            Chapter::Necropolis => 2,
        });
        for (_, t) in &w.level.thickets {
            assert!(t.density(t.center) > 0.8, "the patch at {} hides nobody", t.center);
            for p in t.reeds.iter().map(|r| r.foot()) {
                let hit = ph.ray(p + Vec3::Y, -Vec3::Y, 3.0).expect("ground");
                assert!((hit.point.y - p.y).abs() < 0.2 && hit.surface == Surface::Grass, "{p} grows on {:?}", hit.surface);
                let far = |q: Vec3, d: f32| flat(q - p) > d || (q.y - p.y).abs() > 3.0;
                assert!(w.level.items.iter().all(|i| far(i.pos, 1.2)), "{p} hides a pickup");
                assert!(w.checkpoints.iter().all(|c| far(c.pos, 2.0)) && w.usables.iter().all(|u| far(u.pos, 1.5)));
                assert!(w.ledges.iter().all(|l| far(p.clamp(l.a.min(l.b), l.a.max(l.b)), 1.0)), "{p} hides a ledge");
                for a in (0..8).map(|k| k as f32 / 8.0 * std::f32::consts::TAU) {
                    assert!(ground(&ph, p + vec3(a.sin(), 0.0, a.cos())).is_some(), "{p} hides the rim");
                }
            }
        }
    }
}

#[test]
fn crouching_in_tall_grass_hides_her() {
    let (mut w, mut ph) = world();
    let t = &w.level.thickets[0].1;
    let (center, edge, outside) = (t.center, t.center + Vec3::X * t.radius, t.center + Vec3::X * (t.radius + 2.0));
    let mut cover = |pos: Vec3, speed: f32, crouching: bool, seconds: f32| {
        w.guest = Presence { pos, vel: Vec3::X * speed, crouching };
        let mut most = 0.0f32;
        for _ in 0..(seconds * 60.0) as u32 {
            let before = w.cover();
            w.update(1.0 / 60.0, &mut ph, pos, 0, &mut vec![]);
            most = most.max((w.cover() - before).abs());
        }
        assert!(most < 0.1, "jumps by {most}");
        w.cover()
    };
    assert_eq!(cover(center, 0.0, false, 1.0), 0.0, "standing");
    assert!(cover(center, 0.0, true, 0.1) < 0.5, "takes a moment");
    assert_eq!(cover(center, 0.0, true, 1.0), 1.0);
    assert!(cover(center, 1.6, true, 1.0) > 0.7, "crawling");
    assert!(cover(center, 4.0, true, 1.0) < 0.1, "rushing");
    let e = cover(edge, 0.0, true, 1.0);
    assert!(e < 0.2, "{e} at the edge");
    assert_eq!(cover(outside, 0.0, true, 1.0), 0.0);
}

#[test]
fn guardians_on_watch_have_a_clear_round_and_get_up_after_the_ambush() {
    let (mut w, mut ph) = world();
    let clear = |p: Vec3| {
        let y = ground(&ph, p).unwrap_or(f32::MIN);
        assert!((y - p.y).abs() < 0.3, "no ground at {p}");
        assert!(ph.capsule_free(p.with_y(y + 0.5), 0.5, 1.5), "blocked at {p}");
    };
    for (k, watch) in &w.watches {
        clear(w.spawns[*k].pos);
        if let crate::world::Watch::Round(a, b) = watch {
            assert!((0..=20).map(|k| a.lerp(*b, k as f32 / 20.0)).all(|p| flat(p - *a) < 14.0));
            (0..=20).for_each(|k| clear(a.lerp(*b, k as f32 / 20.0)));
        }
    }
    let guards: Vec<(u32, Vec3)> = w.watches.iter().map(|(k, _)| (w.spawns[*k].zone, w.spawns[*k].pos)).collect();
    let camp = Flag::ClearingWon.done_by();
    let mut woken = |id: u32, at: Vec3| -> HashSet<u32> {
        w.restore(id, &mut ph);
        let mut ev = vec![];
        (0..3).for_each(|_| w.update(1.0 / 60.0, &mut ph, at, 1, &mut ev));
        ev.iter().filter_map(|e| if let Event::Trigger(zone) = e { Some(*zone) } else { None }).collect()
    };
    for (id, up) in [(camp - 1, false), (camp, true), (camp, true), (camp + 1, false)] {
        let zones = woken(id, vec3(0.0, 18.06, 168.0));
        assert!(guards.iter().all(|(z, _)| zones.contains(z) == up), "checkpoint {id}");
    }
    // Wherever the ambush ends, both sides get up at once, and nobody does next to her.
    for (x, z) in (-14..=14).flat_map(|i| (0..13).map(move |j| (i as f32 * 2.0, 152.0 + j as f32 * 4.0))) {
        let at = vec3(x, 18.0, z);
        let zones = woken(camp, at);
        let fight = x.abs() <= 12.0 && (166.0..=190.0).contains(&z);
        for (zone, home) in &guards {
            assert!(!fight || zones.contains(zone), "zone {zone} sleeps on while she is at {at}");
            assert!(!zones.contains(zone) || flat(*home - at) > 6.0, "gets up next to her at {at}");
        }
    }
}

#[test]
fn there_are_five_secrets_and_plenty_of_gems() {
    let l = super::build(Default::default());
    let count = |k: Pickup| l.items.iter().filter(|i| i.kind == k).count();
    assert_eq!(count(Pickup::Secret), 5);
    assert!(count(Pickup::Gem) >= 40, "{}", count(Pickup::Gem));
    assert!(count(Pickup::Medkit) >= 8);
}

#[test]
fn geometry_is_sane() {
    for chapter in Chapter::ALL.into_iter().chain([Chapter::Home]) {
        let l: Level = super::build(chapter);
        let (mut tris, mut verts) = (0, 0);
        for c in &l.chunks {
            for (mat, g) in &c.model {
                assert!(g.idx.iter().all(|i| (*i as usize) < g.verts.len()), "{mat:?}");
                assert!(g.verts.iter().all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.normal).is_finite()), "{mat:?}");
                tris += g.idx.len() / 3;
                verts += g.verts.len();
            }
        }
        let boxes = l.colliders.iter().filter(|c| matches!(c.shape, Shape::Box { .. })).count();
        println!("{} chunks, {tris} triangles, {verts} vertices, {boxes} boxes, {} colliders", l.chunks.len(), l.colliders.len());
        assert!(tris < 3_000_000);
    }
}

#[test]
fn every_guardian_has_room_to_stand() {
    for chapter in Chapter::ALL {
        let (mut w, mut ph) = world_of(chapter);
        w.restore(w.checkpoints.len() as u32 - 1, &mut ph);
        w.open_everything(&mut ph);
        ph.step(1.0 / 60.0);
        // The bird comes from its perch in the air.
        for s in w.spawns.iter().filter(|s| s.kind != SpawnKind::Simurgh) {
            let y = ground(&ph, s.pos).unwrap_or(f32::MIN);
            assert!((y - s.pos.y).abs() < 0.3, "{:?} at {}: ground at {y}", s.kind, s.pos);
            assert!(ph.capsule_free(s.pos.with_y(y + 0.5), 0.5, 1.5), "{:?} is stuck at {}", s.kind, s.pos);
        }
        for (k, watch) in &w.watches {
            let crate::world::Watch::Round(a, b) = watch else { continue };
            for p in (0..=20).map(|k| a.lerp(*b, k as f32 / 20.0)) {
                assert!(ph.capsule_free(p.with_y(p.y + 0.5), 0.5, 1.5), "the round of {k} is blocked at {p}");
            }
        }
    }
}

/// The garden is optional. Neither owning a weapon nor taking the page is a clear.
#[test]
fn the_port_opens_step_by_step() {
    let mut ph = Physics::new();
    let mut w = World::from_level(super::build(Chapter::Harbour), &mut ph);
    let relic = |w: &World| w.usables.iter().any(|u| u.kind == crate::world::UseKind::Relic && u.enabled);
    let mut run = |w: &mut World, at: Vec3, alive: usize| (0..150).for_each(|_| w.update(1.0 / 60.0, &mut ph, at, alive, &mut vec![]));
    let square = vec3(0.0, 0.0, 56.0);
    for flag in [Flag::TowerChain, Flag::StoreChain, Flag::ClockStopped] {
        assert!(!w.state.has(Flag::ArsenalOpen));
        w.state.flags.insert(flag);
        run(&mut w, square, 0);
    }
    assert!(w.state.has(Flag::ArsenalOpen) && !relic(&w));
    let wharf = vec3(0.0, 0.0, 142.0);
    run(&mut w, wharf, 3);
    assert!(!w.state.has(Flag::WharfWon) && !relic(&w));
    run(&mut w, wharf, 0);
    assert!(w.state.has(Flag::WharfWon) && !relic(&w));
    w.aboard(true, &mut vec![]);
    run(&mut w, wharf, 0);
    assert!(relic(&w));
    let page = w.usables.iter().find(|u| u.kind == crate::world::UseKind::Relic).unwrap().id;
    let mut ev = vec![];
    w.use_item(page, &mut ev);
    assert!(w.state.has(Flag::ThirdPage) && !relic(&w));
    assert!(!ev.iter().any(|e| matches!(e, Event::RelicTaken)));
}

#[test]
fn feeder_progress_survives_a_reload_without_opening_the_other_wing() {
    use Flag::*;
    use crate::world::UseKind;
    for (chapter, mut feeders, join, award) in [
        (Chapter::Canopy, vec![Weir, Tension, Cable, ForkSet, Sluice, ScreenOff, Reed], Filled, BronzeSeed),
        (Chapter::Pass, vec![BellRope, Cloth, Vent, Flue, HighBaffle, Stove, Heat, Trap, LowBaffle], Thaw, EngravedChime),
    ] {
        let (mut world, mut ph) = world_of(chapter);
        let mut events = vec![];
        let remaining = feeders.pop().unwrap();
        world.restore_deeds(2, &feeders, &mut ph);
        let pos = world.checkpoints[2].pos;
        world.update(1. / 60., &mut ph, pos, 0, &mut events);
        assert!(feeders.iter().all(|f| world.achieved(*f)));
        assert!(!world.achieved(join));
        let control = |w: &World, sets| w.usables.iter().find(|u| matches!(u.kind, UseKind::Device(d) if d.sets == sets)).unwrap().id;
        world.use_item(control(&world, Some(award)), &mut events);
        world.use_item(control(&world, None), &mut events);
        assert!(!world.achieved(award));
        assert!(!events.iter().any(|e| matches!(e, Event::RelicTaken)));
        if chapter == Chapter::Canopy {
            for flag in [Weir, Sluice, ScreenOff, Tension, Cable] {
                assert_eq!(world.level.rotors.iter().filter(|r| r.drive == flag).count(), 1);
            }
            let taps: Vec<_> = world.usables.iter()
                .filter(|u| matches!(u.kind, UseKind::Device(d) if d.sets == Some(remaining))).map(|u| u.id).collect();
            assert_eq!(taps.len(), 3);
            // Empty, fill, transfer. Even five full measures leave the branch shut.
            for i in [2, 0, 1, 2, 1, 0] {
                world.use_item(taps[i], &mut events);
                world.update(1. / 60., &mut ph, pos, 0, &mut events);
                assert!(!world.achieved(remaining) && !world.achieved(join));
            }
            world.use_item(taps[1], &mut events);
        } else {
            // A legacy save can have just one of the two baffles. The
            // coupled controls must remain usable in either case.
            let heat = control(&world, Some(LowBaffle));
            let draft = control(&world, Some(HighBaffle));
            for id in [heat, draft, heat, draft, draft, heat] {
                world.use_item(id, &mut events);
                world.update(1. / 60., &mut ph, pos, 0, &mut events);
                assert!(!world.achieved(remaining) && !world.achieved(join));
            }
            world.use_item(draft, &mut events);
        }
        world.update(1. / 60., &mut ph, pos, 0, &mut events);
        assert!(world.achieved(join));
        let deeds = world.deeds();
        world.restore_deeds(2, &deeds, &mut ph);
        assert!(world.achieved(join));
        assert!(!world.achieved(award));
    }
}

#[test]
fn the_rotating_bridge_restores_the_selected_stop_and_carries_a_passenger() {
    let (mut w, mut ph) = world_of(Chapter::Keep);
    let dt = 1. / 60.;
    let mut flags = vec![Flag::GuardSeat];
    let target = |flags: &[Flag]| super::keep::deck(super::keep::bearing(&flags.iter().copied().collect())).at;
    let start = target(&flags);
    flags.push(Flag::DeckEast);
    w.state.flags.insert(Flag::DeckEast);
    let mut pos = start + Vec3::Y * 0.36;
    for _ in 0..32 {
        w.update(dt, &mut ph, pos, 0, &mut vec![]);
        ph.step(dt);
        let m = ph.move_capsule(pos, RADIUS, HEIGHT, Vec3::ZERO, true);
        assert!(m.grounded);
        pos = m.pos;
    }
    assert!(flat(pos - start) > 3.);
    w.restore_deeds(2, &flags, &mut ph);
    let end = target(&flags);
    let hit = ph.ray(end + Vec3::Y, -Vec3::Y, 2.).unwrap();
    assert_eq!(hit.surface, Surface::Wood);
    assert!(ph.ray(start + Vec3::Y, -Vec3::Y, 2.).is_none());
}

#[test]
fn the_orrery_wheel_has_a_rim_and_open_spokes() {
    let (w, ph) = world_of(Chapter::Orrery);
    let rotor = &w.level.rotors[0];
    let probe = |x, y| ph.ray(rotor.hub + vec3(x,y,0.85), -Vec3::Z, 1.52);
    assert_eq!(probe(2.,0.).unwrap().col, w.cols[rotor.col]);
    assert_eq!(probe(1.1,0.).unwrap().col, w.cols[rotor.col]);
    assert!(probe(1.1,0.34).is_none());
}

#[test]
fn customs_tide_and_school_survive_a_return_to_the_market() {
    use Flag::*;
    use crate::world::UseKind;
    let valve = |w: &World, k| w.usables.iter()
        .find(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(k))).unwrap().id;
    let (mut w,mut ph)=world_of(Chapter::Lagoon);
    let pocket=vec3(-78.5,6.,137.);
    let full=[JarVent,BathShutter,Towline,Diversion,FerryRudder,SchoolBell,ReserveFeed];
    let mut deeds=full.to_vec();
    w.restore_deeds(9,&deeds,&mut ph);
    assert!((w.swim_surface(pocket).unwrap()-7.51).abs()<0.01);
    let mut events=vec![];
    for flag in [VentClosed,ArchFeed] {
        w.use_item(valve(&w,flag),&mut events);
        w.update(1./60.,&mut ph,vec3(-42.,8.,137.),0,&mut events);
    }
    assert!(w.achieved(AirLock));
    for _ in 0..280 {
        w.update(1./60.,&mut ph,vec3(-42.,8.,137.),0,&mut events);
    }
    assert!(w.swim_surface(pocket).is_none());
    deeds.extend([VentClosed,ArchFeed,AirLock]);
    for cp in [1,9,10]{
        w.restore_deeds(cp,&deeds,&mut ph);
        assert!(w.achieved(SchoolBell) && !w.achieved(PearlWeight));
        assert!(w.swim_surface(pocket).is_none());
        assert!((w.swim_surface(pocket.with_y(2.)).unwrap()-4.81).abs()<0.01);
        assert!((w.swim_surface(vec3(59.,-4.,31.)).unwrap()-1.51).abs()<0.01);
    }
}

#[test]
fn return_to_the_pump_restores_the_air_pocket_and_the_shunting_state() {
    use Flag::*;
    use crate::world::UseKind;
    let (mut w,mut ph)=world_of(Chapter::Mine);
    let control=|w:&World, flag, index| w.usables.iter()
        .filter(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(flag))).nth(index).unwrap().id;
    let mut ev=vec![];
    let under=vec3(-34.,11.3,62.);
    w.restore_deeds(4,&[TipBridge,LampGrate],&mut ph);
    assert!((w.swim_surface(under).unwrap()-13.48).abs()<0.01);
    w.use_item(control(&w,PumpDrain,0), &mut ev);
    for _ in 0..260 { w.update(1./60.,&mut ph,vec3(-68.,14.,62.),0,&mut ev); }
    assert!(w.swim_surface(under).is_none());
    assert!((w.swim_surface(under.with_y(6.)).unwrap()-10.78).abs()<0.01);
    let start=w.deeds();
    for i in [0,1] { w.use_item(control(&w,Ratchet,i),&mut ev); }
    let saved=w.deeds();
    assert_ne!(start,saved);
    for cp in [2,4,5] {
        w.restore_deeds(cp,&saved,&mut ph);
        assert_eq!(w.deeds(),saved);
        assert!(w.swim_surface(under).is_none() && !w.achieved(Ratchet));
    }
    // Reverse that transfer after loading a save made in motion.
    for i in [1,0] { w.use_item(control(&w,Ratchet,i),&mut ev); }
    assert_eq!(w.deeds(),start);
    // Old saves with only the original latches still have the dry way back.
    w.restore_deeds(9,&[TipBridge,LampGrate,PumpDrain,Ratchet,RailUp,InspectMirror,ShortRail,BellTest,Dispatch],&mut ph);
    assert!(w.achieved(LoadAshore) && !w.achieved(JawLift));
    assert_eq!(w.objective,"objective.mine_jaw");
}

#[test]
fn return_to_the_pump_on_foot_requires_ducking_under_the_crossbeam() {
    let (mut w,mut ph)=world_of(Chapter::Mine);
    w.open_everything(&mut ph);
    ph.step(1./60.);
    let at=vec3(88.168,20.56,-72.16);
    assert!(!ph.capsule_free(at+Vec3::Y*0.05, RADIUS,HEIGHT));
    for d in [Vec3::X,-Vec3::X] {
        let mut p=at-d*1.72;
        for _ in 0..35 {
            let m=ph.move_capsule(p,RADIUS,crate::player::CROUCH_HEIGHT,d*0.1,true);
            assert!(m.grounded);
            p=m.pos;
        }
        assert!((p-at).dot(d)>1.6);
    }
}

#[test]
fn keep_reloads_the_grille_in_the_submerged_passage() {
    use Flag::*;
    let (mut w,mut ph)=world_of(Chapter::Keep);
    let entry=vec3(-96.28,7.673,65.16);
    let mut flags=vec![GuardSeat,StagPanel,ChoirStep];
    for open in [false,true] {
        if open {flags.push(ShieldCrypt);}
        w.restore_deeds(5,&flags,&mut ph);
        assert!((w.swim_surface(entry).unwrap()-13.716).abs()<0.01);
        for s in -3..=3 {
            for h in [5.83,7.56,9.37] {
                let probe=entry.with_y(h)+Vec3::Z*s as f32*1.306;
                assert_eq!(ph.ray(probe,Vec3::X,4.).is_none(),open,"{probe}");
            }
        }
    }
}

#[test]
fn keep_reloads_both_gears_and_the_intermediate_crown() {
    use Flag::*;
    use crate::world::UseKind;
    let (mut w,mut ph)=world_of(Chapter::Keep);
    // Restore the old latches including both deeds. No detent bits were
    // present in the first version of the keep.
    let old=[GuardSeat,StagPanel,ChoirStep,ShieldCrypt,WestHalf,
        BoarScreen,SpearRack,Belfry,EastHalf,BothWings,LinkWings,
        DeckNorth,BenchOne,RatchetDoor,BenchTwo];
    w.restore_deeds(12,&old,&mut ph);
    assert_eq!(w.objective,"objective.keep_hawk");
    let mut events=vec![];
    let mut press=|w:&mut World,ph:&mut Physics,flag:Flag,slots:&[usize]|{
        for &slot in slots {
            let u=w.usables.iter().filter(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(flag)))
                .nth(slot).unwrap();
            assert!(u.enabled);
            let (id,p)=(u.id,u.pos);
            events.clear();
            w.use_item(id,&mut events);
            assert!(events.iter().any(|e|matches!(e,Event::Progress(_))));
            for _ in 0..55 { w.update(1./60.,ph,p,0,&mut events); }
        }
    };
    press(&mut w,&mut ph,FalconPerch,&[0,1,0]);
    assert!(!w.achieved(FalconPerch));
    let gears=w.deeds();
    w.restore_deeds(12,&gears,&mut ph);
    assert_eq!(w.deeds(),gears);
    press(&mut w,&mut ph,FalconPerch,&[0,1,1,0]);
    assert!(w.achieved(FalconPerch));
    press(&mut w,&mut ph,IvoryRook,&[0]);
    press(&mut w,&mut ph,RookCrown,&[2,0,1,0,1,3,2]);
    assert!(w.achieved(RookBit6) && !w.achieved(RookCrown));
    let middle=w.deeds();
    w.restore_deeds(13,&middle,&mut ph);
    assert_eq!(w.deeds(),middle);
    assert_eq!(w.objective,"objective.keep_rook");
    press(&mut w,&mut ph,RookCrown,&[0,2,3,2,3,2,0]);
    assert!(w.achieved(RookCrown));
    assert_eq!(w.objective,"objective.keep_crown");
}

#[test]
fn basalt_reloads_three_glass_beds_from_both_generations_of_the_save(){
    use Flag::*;
    let (mut w,mut ph)=world_of(Chapter::Basalt);
    let legacy=[Pumice,SaltFlap,HeaderTank,HammerLock,RibCart,RibReady,RibSocket,MiddleSpout];
    let mut saved=legacy.to_vec();
    w.restore_deeds(8,&saved,&mut ph);
    assert_eq!(w.objective,"objective.basalt_plates");
    for (key,z) in [(SecondPour,36.),(FirstPour,52.),(ThirdPour,20.)]{
        saved.push(key);
        if key==ThirdPour{saved.push(GlassCast);}
        w.restore_deeds(8,&saved,&mut ph);
        ph.step(1./60.);
        for (flag,depth) in [(FirstPour,52.),(SecondPour,36.),(ThirdPour,20.)]{
            let roof=ground(&ph,vec3(0.,24.,depth));
            assert_eq!(roof.is_some_and(|v|(v-24.).abs()<0.074),saved.contains(&flag),"{flag:?} after {z}");
        }
    }
    w.restore_deeds(9,&[legacy.as_slice(),&[GlassCast]].concat(),&mut ph);
    assert!(w.achieved(FirstPour)&&w.achieved(SecondPour)&&w.achieved(ThirdPour));
    assert_eq!(w.objective,"objective.basalt_baffle");
    w.restore_deeds(3,&[Pumice],&mut ph);
    let probe=vec3(99.33,2.1,-85.);
    assert!((w.swim_surface(probe).unwrap()-8.851).abs()<0.02);
    w.restore_deeds(4,&[Pumice,SaltFlap],&mut ph);
    assert!((w.swim_surface(probe).unwrap()-7.501).abs()<0.02);
}

#[test]
fn roots_reloads_the_ward_sluices_and_only_fills_the_surface_well(){
    use Flag::*;
    let (mut w,mut ph)=world_of(Chapter::Roots);
    let seen=[DyeLath0,DyeLath4];
    let raised=[CanalPaddle,FlourGate,Mill,WheelPath,Slack0,Slack1,Duct,Inlet,Outlet,Fan,WindPath,Service,ArchivePower,Brake,Wave,LeafStone,NamesLift,Sleeve,WellCap];
    let bakery=vec3(126.,-1.,-25.);
    let well=vec3(-91.,72.,270.);
    let shut=vec3(88.,12.24,-43.);
    for (i,cp,flags,open,top) in [
        (0,0,vec![],false,75.512),
        (1,2,seen.to_vec(),false,75.512),
        (2,13,raised.to_vec(),true,75.512),
        (3,13,[&raised[..],&[CitySeal]].concat(),true,79.562),
        (4,2,seen.to_vec(),false,75.512)
    ]{
        w.restore_deeds(cp,&flags,&mut ph);
        let base=w.checkpoints[cp as usize].pos;
        for _ in 0..200{w.update(1./60.,&mut ph,base,0,&mut vec![])}
        ph.step(1./60.);
        for key in &flags{assert!(w.achieved(*key));}
        assert!((w.swim_surface(well).unwrap()-top).abs()<0.02);
        assert!((w.swim_surface(bakery).unwrap()-4.628).abs()<0.02);
        assert!(w.swim_surface(well.with_y(top+0.06)).is_none());
        let ray=ph.ray(shut-Vec3::X*1.6,Vec3::X,3.2);
        assert_eq!(ray.is_none(),open,"visit {i}, {:?}",w.deeds());
        let attempt=ph.move_capsule(shut-Vec3::X*2.-Vec3::Y*1.24,RADIUS,HEIGHT,Vec3::X*4.,true);
        assert_eq!(attempt.pos.x>shut.x+0.87,open,"visit {i}, {}",attempt.pos);
    }
}
