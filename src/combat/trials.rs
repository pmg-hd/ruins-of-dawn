//! Fists and feet on the range: chains, whom they go for, and where she must not leap.
use super::{tests::*, *};
use crate::{game::STEP, world::{SpawnKind, physics::Surface}};
use std::collections::BTreeSet;
use std::f32::consts::PI;

const UP: Btn = Btn { held: false, pressed: false, released: false };
#[rustfmt::skip]
const NOTHING: Input = Input {
    mv: Vec2::ZERO, look: Vec2::ZERO, nav: Vec2::ZERO, page: 0, turn: 0.0, device: Device::KeyboardMouse,
    jump: UP, interact: UP, grapple: UP, dodge: UP, fire: UP, aim: UP, melee: UP, kick: UP, guard: UP, slide: UP, sprint: UP,
    heal: UP, walk: UP, crouch: UP, lamp: UP, first: UP, second: UP, swap: UP, pause: UP, map: UP, confirm: UP, back: UP,
};
const PUNCH: Input = Input { melee: TAP, ..NOTHING };
const KICK: Input = Input { kick: TAP, ..NOTHING };
const SENTINEL: SpawnKind = SpawnKind::Sentinel;

/// Presses a chain, each link early enough to be buffered, and returns what she did and what it hit.
fn perform(r: &mut Range, keys: &str) -> (Vec<Move>, Vec<Event>) {
    let (mut moves, mut ev) = (vec![], vec![]);
    for key in keys.chars() {
        let before = moves.len();
        ev.extend(r.play(if key == 'P' { &PUNCH } else { &KICK }));
        for _ in 0..60 {
            if let Some(m) = r.c.flow.now.map(|m| m.mv).filter(|m| moves.last() != Some(m)) { moves.push(m) }
            let ready = r.c.flow.now.is_none_or(|m| m.t + 2.0 * STEP >= m.mv.blow().chain && m.beat > 0);
            if ready && moves.len() > before { break }
            ev.extend(r.play(&NOTHING));
        }
    }
    for _ in 0..80 {
        ev.extend(r.play(&NOTHING));
        if let Some(m) = r.c.flow.now.map(|m| m.mv).filter(|m| moves.last() != Some(m)) { moves.push(m) }
    }
    (moves, ev)
}
fn kinds(ev: &[Event]) -> Vec<Strike> {
    ev.iter().filter_map(|e| if let Event::Struck(_, how) = e { Some(*how) } else { None }).collect()
}
/// One sentinel at arm's length.
fn face_to_face() -> Range {
    let mut r = Range::new(&[(SENTINEL, 0.0, 9.0)]);
    r.p.pos.z = r.e.targets()[0].pos.z - 1.5;
    r
}

#[test]
fn every_chain_lands_every_link() {
    use Strike::*;
    for (keys, end, how) in [
        ("PPPP", Move::Uppercut, Launch), ("PPPK", Move::Thrust, Shove), ("PPK", Move::Sweep, Legs), ("PKP", Move::Palms, Break), ("PKK", Move::Axe, Slam),
        ("KKK", Move::Heel, Spin), ("KKP", Move::BackFist, Spin), ("KPK", Move::Flash, Launch), ("KPPK", Move::Thrust, Shove),
    ] {
        let mut r = face_to_face();
        let (moves, ev) = perform(&mut r, keys);
        assert_eq!(moves.len(), keys.len(), "{keys}: {moves:?}");
        assert_eq!(moves.last(), Some(&end), "{keys}");
        let landed = hits(&ev);
        assert_eq!(landed.len(), keys.len(), "{keys}: {landed:?}");
        assert_eq!(kinds(&ev).last(), Some(&how), "{keys}");
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::HitStop(_))).count(), keys.len(), "{keys}");
    }
}

#[test]
fn a_pause_makes_the_next_blow_a_heavy_one() {
    for (wait, press, heavy, light) in [(14, PUNCH, Move::Hammer, Move::Cross), (14, KICK, Move::Axe, Move::Knee)] {
        for (pause, wanted) in [(0, light), (wait, heavy)] {
            let mut r = face_to_face();
            r.play(&PUNCH);
            while r.c.flow.now.is_some() { r.play(&NOTHING); }
            for _ in 0..pause { r.play(&NOTHING); }
            r.play(&press);
            assert_eq!(r.c.flow.now.map(|m| m.mv), Some(wanted), "{pause}");
        }
    }
}

/// Nobody boxes the air over a body on the floor.
#[test]
fn whoever_lies_there_is_struck_from_above() {
    for (button, wanted) in [(PUNCH, Move::Hammer), (KICK, Move::Axe)] {
        let mut r = face_to_face();
        let Target { id, pos, .. } = r.e.targets()[0];
        let mut ev = vec![Event::Struck(id, Strike::Legs), Event::HitEnemy { id, amount: 20.0, at: pos, dir: Vec3::Z }];
        r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut ev);
        let mut low = false;
        for k in 0..70 {
            let mut ev = r.play(if k == 20 { &button } else { &NOTHING });
            if k == 20 { assert_eq!(r.c.flow.now.map(|m| m.mv), Some(wanted), "{:?}", r.e.targets()) }
            low |= ev.iter().any(|e| matches!(e, Event::HitEnemy { at, .. } if at.y - r.p.pos.y < 0.7));
            r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut ev);
        }
        assert!(low && r.e.targets().iter().all(|t| t.hp < 0.84), "{wanted:?} {:?}", r.e.targets());
    }
}

/// She reaches whoever the stick points at, from any side and up to several metres away, with a blow that fits the way.
#[test]
fn she_flows_to_the_one_she_is_pointed_at() {
    let mut ways = BTreeSet::new();
    for press in [PUNCH, KICK] {
        for n in 0..8 {
            let angle = n as f32 * PI / 4.0;
            for far in [2.2, 4.0, 5.6] {
                let at = yaw_dir(angle) * far;
                // Another one waits on the opposite side.
                let mut r = Range::new(&[(SENTINEL, at.x, at.z + 20.0), (SENTINEL, -at.x, -at.z + 20.0)]);
                let all = r.e.targets();
                let middle = (all[0].pos + all[1].pos) * 0.5;
                r.p.pos = middle.with_y(0.0);
                let dir = flat(all[0].pos - middle).normalize();
                // The camera looks to +Z: right is -X.
                let first = r.play(&Input { mv: vec2(-dir.x, dir.z), ..press.clone() });
                let way = r.c.flow.now.map(|m| m.mv);
                let mut ev = first;
                for _ in 0..60 { ev.extend(r.play(&NOTHING)); }
                let landed = hits(&ev);
                assert!(landed.first().is_some_and(|h| h.0 == all[0].id), "{angle} at {far} m: {way:?} {landed:?}");
                ways.extend(way.map(|m| format!("{m:?}")));
                let gap = flat(r.p.pos - all[0].pos).length();
                assert!(gap < 2.6, "{way:?} ends {gap} m away");
            }
        }
    }
    println!("{ways:?}");
    assert!(ways.len() >= 7, "{ways:?}");
}

/// Ten of them stand around a platform without rails, some on it and some beyond the edge, and she strikes as fast as she can.
#[test]
fn she_never_leaps_off_an_edge_nor_into_a_wall_or_spikes() {
    for seed in 0..6 {
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -1.0, 0.0), vec3(4.0, 1.0, 4.0), Quat::IDENTITY, Surface::Stone);
        // Across a gap there is more floor, with somebody on it.
        ph.add_box(vec3(9.0, -1.0, 0.0), vec3(3.2, 1.0, 4.0), Quat::IDENTITY, Surface::Stone);
        ph.add_box(vec3(0.0, 1.0, 2.6), vec3(1.6, 1.0, 0.1), Quat::IDENTITY, Surface::Stone);
        ph.step(STEP);
        let mut r = Range::new(&[]);
        r.ph = ph;
        let spot = |id, x: f32, z: f32| Target { id, pos: vec3(x, 1.25, z), radius: 0.6, hp: 1.0, boss: false };
        r.c.props = vec![spot(900, -3.6, -3.4), spot(901, 3.5, 3.2), spot(902, 7.0, 0.0), spot(903, 0.0, 3.4), spot(904, -3.4, 2.5), spot(905, 4.9, -2.0), spot(906, 1.0, -5.0)];
        r.c.perils = vec![Peril { lo: vec3(-3.0, -0.2, -0.8), hi: vec3(-1.4, 0.7, 0.8) }];
        for n in 0u32..1500 {
            let dice = (n / 9 + seed * 977).wrapping_mul(2_654_435_761) >> 16;
            let angle = (dice & 255) as f32 * PI / 128.0;
            let press = n % 9 == 0;
            let i = Input {
                mv: if press { Vec2::from_angle(angle) } else { Vec2::ZERO },
                melee: if press && dice & 256 == 0 { TAP } else { Btn::default() },
                kick: if press && dice & 256 != 0 { TAP } else { Btn::default() },
                ..NOTHING
            };
            r.c.chain = 20;
            r.c.chain_time = 1.0;
            r.play(&i);
            let p = r.p.pos;
            assert!(r.p.on_ground() && p.y.abs() < 0.05 && p.x.abs() < 4.4 && p.z.abs() < 4.4, "{seed}, step {n}: {p} {:?}", r.c.flow.now);
            // Walking is not part of this: only blows move her here.
            let inside = (-3.0..-1.4).contains(&p.x) && p.z.abs() < 0.8;
            assert!(!inside || r.c.flow.now.is_none_or(|m| !m.mv.leaps()), "{seed}, step {n}: leapt into the spikes, {p}");
        }
    }
}

#[test]
fn blows_send_them_into_each_other_and_over_the_edge() {
    let run = |edge: bool| {
        let mut r = Range::new(&[(SENTINEL, 0.0, 9.0), (SENTINEL, 0.0, 11.3)]);
        let z = r.e.targets()[0].pos.z;
        r.p.pos.z = z - 1.4;
        if edge {
            r.ph = Physics::new();
            r.ph.add_box(vec3(0.0, -1.0, z - 9.2), vec3(8.0, 1.0, 10.0), Quat::IDENTITY, Surface::Stone);
            r.ph.step(STEP);
            r.e.guardians.truncate(1);
        }
        let before: Vec<f32> = r.e.targets().iter().map(|t| t.hp).collect();
        let mut fell = false;
        let strike = Event::HitEnemy { id: r.e.targets()[0].id, amount: 30.0, at: vec3(0.0, 1.2, z), dir: Vec3::Z };
        let mut ev = vec![Event::Struck(r.e.targets()[0].id, Strike::Shove), Event::Sfx(Sfx::MeleeHit, Vec3::ZERO), strike];
        for _ in 0..120 {
            r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut ev);
            fell |= ev.iter().any(|e| matches!(e, Event::EnemyDied(_)));
            ev.clear();
        }
        (before, r.e.targets().iter().map(|t| t.hp).collect::<Vec<_>>(), fell)
    };
    let (before, after, fell) = run(false);
    assert!(after.len() == 2 && after[1] < before[1] - 0.05 && !fell, "the second one was hit by the first: {after:?}");
    let (_, after, fell) = run(true);
    assert!(fell && after.is_empty(), "over the edge and gone: {after:?}");
}

#[test]
fn a_guard_meets_a_weapon_from_any_side() {
    for side in [0.0f32, 1.5, PI, -1.5] {
        let mut r = Range::new(&[(SENTINEL, 0.0, 6.0)]);
        let mut parried = false;
        for _ in 0..500 {
            if !matches!(r.p.state, MoveState::Guard | MoveState::Melee) { r.p.yaw = side }
            let due = r.e.incoming(&r.ph).is_some_and(|(_, left)| left < 0.10);
            r.spar(&Input { guard: if due && r.p.state != MoveState::Guard { TAP } else { Btn::default() }, ..NOTHING });
            parried |= r.c.counter > 0.0;
            if parried { break }
        }
        assert!(parried && r.p.hp == 1.0, "from {side}: {} {}", r.p.hp, r.c.counter);
        let id = r.e.targets()[0].id;
        let mut ev = r.spar(&PUNCH);
        for _ in 0..40 { ev.extend(r.play(&NOTHING)); }
        assert!(hits(&ev).iter().any(|h| h.0 == id), "the answer from {side} goes to the right one");
    }
}

#[test]
fn ten_hits_earn_the_finisher_and_a_wound_loses_it() {
    let ring: Vec<_> = (0..5).map(|n| (SENTINEL, 2.0 * (n as f32 * 1.2566).sin(), 12.0 + 2.0 * (n as f32 * 1.2566).cos())).collect();
    let mut r = Range::new(&ring);
    r.p.pos.z = 12.0;
    let both = Input { melee: TAP, kick: TAP, ..NOTHING };
    r.play(&both);
    assert_ne!(r.c.flow.now.map(|m| m.mv), Some(Move::Tempest), "not for free");
    let mut n = 0;
    while !r.c.finisher() {
        r.play(if n % 14 == 0 { &PUNCH } else { &NOTHING });
        n += 1;
        assert!(n < 1500, "{}", r.c.chain);
    }
    assert!(r.c.chain >= EARNED);
    while r.c.flow.now.is_some_and(|m| m.beat == 0) { r.play(&NOTHING); }
    let mut ev = r.play(&both);
    assert_eq!(r.c.flow.now.map(|m| m.mv), Some(Move::Tempest));
    assert!(!r.c.finisher());
    for _ in 0..90 { ev.extend(r.play(&NOTHING)); }
    let struck: BTreeSet<u32> = hits(&ev).iter().map(|h| h.0).collect();
    assert!(struck.len() >= 4, "{struck:?}");
    r.c.chain = 30;
    let mut ev = vec![];
    r.p.invulnerable = 0.0;
    r.c.receive(&mut r.p, &mut r.e, 0.1, Vec3::ZERO, None, &mut ev);
    assert!(r.c.chain == 0 && !r.c.finisher());
}

#[test]
fn a_shot_fits_into_a_chain() {
    let mut r = face_to_face();
    r.play(&PUNCH);
    for _ in 0..8 { r.play(&NOTHING); }
    let mut ev = vec![];
    for n in 0..40 { ev.extend(r.play(&Input { fire: if n < 8 { TAP } else { Btn::default() }, ..NOTHING })); }
    let shots = ev.iter().filter(|e| matches!(e, Event::Sfx(Sfx::Shot, _))).count();
    assert_eq!(shots, 2);
    assert_eq!(hits(&ev).len(), 2, "both at point blank");
    // And the chain goes on from there.
    r.play(&KICK);
    assert!(r.c.chain >= 3);
}

#[test]
fn a_blow_can_be_broken_off_to_dodge_or_guard() {
    for press in [Input { dodge: TAP, mv: vec2(0.0, -1.0), ..NOTHING }, Input { guard: TAP, ..NOTHING }] {
        for opening in [PUNCH, KICK] {
            let mut r = face_to_face();
            r.play(&opening);
            for _ in 0..9 { r.play(&NOTHING); }
            r.play(&press);
            for _ in 0..3 { r.play(&NOTHING); }
            assert!(matches!(r.p.state, MoveState::Dodge | MoveState::Guard), "{:?}", r.p.state);
        }
    }
}

#[test]
fn the_same_fight_goes_the_same_way() {
    let fight = || {
        let ring: Vec<_> = (0..8).map(|n| (if n % 3 == 0 { SpawnKind::Warrior } else { SENTINEL }, 4.5 * (n as f32 * 0.785).sin(), 12.0 + 4.5 * (n as f32 * 0.785).cos())).collect();
        let mut r = Range::new(&ring);
        r.p.pos.z = 12.0;
        let mut trace = vec![];
        for n in 0u32..1200 {
            let dice = (n / 11).wrapping_mul(2_654_435_761) >> 16;
            let i = Input {
                mv: Vec2::from_angle((dice & 7) as f32 * 0.785) * f32::from(u8::from(dice & 8 != 0)),
                melee: if n % 11 == 0 && dice & 16 == 0 { TAP } else { Btn::default() },
                kick: if n % 11 == 0 && dice & 16 != 0 { TAP } else { Btn::default() },
                guard: if r.e.incoming(&r.ph).is_some_and(|(_, left)| left < 0.1) { TAP } else { Btn::default() },
                ..NOTHING
            };
            r.p.hp = 1.0;
            r.spar(&i);
            trace.push((r.p.pos.to_array().map(f32::to_bits), r.c.chain, r.e.targets().iter().fold(0u32, |k, t| k.wrapping_add(t.hp.to_bits())) ^ r.e.targets().len() as u32));
        }
        (trace, r.e.targets().len())
    };
    let (one, two) = (fight(), fight());
    assert!(one == two);
    println!("{} of 8 left after 20 s", one.1);
}

/// Several surround her, but they come in turns, and each of them can be seen coming.
#[test]
fn a_crowd_of_ten_attacks_in_turns() {
    let ring: Vec<_> = (0..10).map(|n| (SENTINEL, 6.0 * (n as f32 * 0.628).sin(), 12.0 + 6.0 * (n as f32 * 0.628).cos())).collect();
    let mut r = Range::new(&ring);
    r.p.pos.z = 12.0;
    let (mut blows, mut last) = (0, 0u32);
    for n in 0..1800u32 {
        r.p.hp = 1.0;
        let ev = r.spar(&NOTHING);
        // A pot of embers has a mark on the floor and is answered with a step aside.
        for _ in ev.iter().filter(|e| matches!(e, Event::HurtPlayer { melee: Some(_), .. })) {
            assert!(blows == 0 || n - last >= 6, "two blows within {} steps", n - last);
            (blows, last) = (blows + 1, n);
        }
    }
    println!("{blows} blows in 30 s");
    assert!((8..60).contains(&blows), "{blows}");
    // They are spread around her, not in a heap.
    let mut around: Vec<f32> = r.e.targets().iter().map(|t| dir_yaw(t.pos - r.p.pos)).collect();
    around.sort_by(f32::total_cmp);
    let gap = around.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    assert!(gap < 1.7, "{around:?}");
}
