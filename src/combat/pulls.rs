//! The hook in a fight, on the range: whom it brings over, whom it does not move, how often, and what she makes of it.
use super::{tests::*, *};
use crate::{
    enemies::{Attack, drag::{Grip, HEELS}, guardian::{Guardian, Mode}},
    game::STEP,
    world::{SpawnKind, physics::Surface},
};

const THROW: Input = Input { grapple: TAP, ..NOTHING };
#[rustfmt::skip]
const NOTHING: Input = Input {
    mv: Vec2::ZERO, look: Vec2::ZERO, nav: Vec2::ZERO, page: 0, turn: 0.0, device: Device::KeyboardMouse,
    jump: UP, interact: UP, grapple: UP, dodge: UP, fire: UP, aim: UP, melee: UP, kick: UP, guard: UP, slide: UP, sprint: UP,
    heal: UP, walk: UP, crouch: UP, lamp: UP, first: UP, second: UP, swap: UP, pause: UP, map: UP, confirm: UP, back: UP,
};
const UP: Btn = Btn { held: false, pressed: false, released: false };
const PUNCH: Input = Input { melee: TAP, ..NOTHING };
const KICK: Input = Input { kick: TAP, ..NOTHING };
const LIGHT: [SpawnKind; 8] = [SpawnKind::Sentinel, SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Archer, SpawnKind::Hound, SpawnKind::Cub, SpawnKind::Stalker, SpawnKind::Spider];

/// Everybody where the table says, awake and after her, and nobody in the middle of anything.
fn facing(cast: &[(SpawnKind, f32, f32)]) -> Range {
    let mut r = Range::new(cast);
    let her = r.p.pos;
    for (g, (_, x, z)) in r.e.guardians.iter_mut().zip(cast) {
        g.stand(vec3(*x, 0.0, *z), her);
    }
    // Nor a shot in the air.
    r.e.hazards = Default::default();
    r.e.simulate(STEP, her, None, &r.ph, &mut vec![]);
    r.play(&NOTHING);
    r
}
fn bites(ev: &[Event]) -> usize {
    ev.iter().filter(|e| matches!(e, Event::Sfx(Sfx::HookBite, _))).count()
}
fn gap(r: &Range, k: usize) -> f32 {
    flat(r.e.guardians[k].pos - r.p.pos).length()
}
fn walls(boxes: &[(Vec3, Vec3)]) -> Physics {
    let mut ph = Physics::new();
    for (at, half) in boxes { ph.add_box(*at, *half, Quat::IDENTITY, Surface::Stone); }
    ph.step(STEP);
    ph
}

#[test]
fn the_light_ones_land_a_step_in_front_of_her() {
    for kind in LIGHT {
        for z in [3.4, 6.5, 10.4] {
            let mut r = facing(&[(kind, 0.0, z)]);
            r.p.hp = 1.0;
            let hp = r.e.guardians[0].hp;
            assert!(r.c.prey().is_some(), "{kind:?} at {z}");
            let mut ev = r.spar(&THROW);
            assert_eq!(r.p.state, MoveState::Haul, "it answers at once");
            let landed = (1..60).find(|_| {
                ev.extend(r.spar(&NOTHING));
                bites(&ev) == 1 && r.e.on_the_hook(r.e.guardians[0].id).is_none()
            });
            let time = landed.expect("he never lands") as f32 * STEP;
            let g = &r.e.guardians[0];
            assert!(time <= 0.56, "{kind:?} from {z} m takes {time}");
            assert!((1.2..2.1).contains(&gap(&r, 0)), "{kind:?} from {z} lands {} m away, she is {:?} {}, {:?}", gap(&r, 0), r.p.state, r.p.hp, ev.iter().filter(|e| matches!(e, Event::HurtPlayer { .. })).collect::<Vec<_>>());
            assert!(g.reeling() && g.pos.y.abs() < 0.05, "{kind:?} {:?} {}", g.mode, g.pos);
            assert!((1.0..10.0).contains(&(hp - g.hp)), "{kind:?} loses {}", hp - g.hp);
            // Open for longer than after a punch.
            let open = (0..200).take_while(|_| { r.spar(&NOTHING); r.e.guardians[0].reeling() }).count() as f32 * STEP;
            assert!((0.95..1.3).contains(&open), "{kind:?} is open for {open}");
        }
    }
}

#[test]
fn the_pull_alone_finishes_nobody() {
    let mut r = facing(&[(SpawnKind::Gunner, 0.0, 6.0)]);
    r.e.guardians[0].hp = 3.0;
    r.spar(&THROW);
    (0..40).for_each(|_| drop(r.spar(&NOTHING)));
    assert!(r.e.guardians[0].hp >= 1.0 && r.e.guardians[0].awake());
}

#[test]
fn what_it_did_before_comes_first() {
    // A ring that she could swing from, and a place in the world.
    let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 6.0)]);
    r.p.grapple_at = Some(vec3(0.0, 5.0, 5.0));
    let mut ev = vec![];
    r.c.update(STEP, &THROW, &mut r.p, &r.cam, &mut r.e, &r.ph, &mut ev);
    assert!(r.c.prey().is_none() && r.p.state != MoveState::Haul && !r.c.reeling());
    r.p.grapple_at = None;
    r.c.hook = Some(vec3(0.0, 1.5, 6.0));
    r.c.update(STEP, &THROW, &mut r.p, &r.cam, &mut r.e, &r.ph, &mut ev);
    assert!(r.c.rip.is_some() && !r.c.reeling());
    // The shield of a warrior goes before a sentinel who stands closer.
    let mut r = facing(&[(SpawnKind::Warrior, 0.6, 7.0), (SpawnKind::Sentinel, -0.6, 4.0)]);
    assert!(r.c.prompt == Some("combat.prompt_buckler") && r.c.prey().is_none());
    let mut ev = r.spar(&THROW);
    for _ in 0..90 { ev.extend(r.spar(&NOTHING)); }
    assert!(r.e.guardians[0].shield <= 0.0 && ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::PlateTear, _))));
    assert!(r.c.hook_recharge().is_none(), "that one costs nothing");
}

#[test]
fn a_warrior_without_a_shield_comes_like_the_others() {
    let mut r = facing(&[(SpawnKind::Warrior, 0.0, 6.0)]);
    assert!(r.c.prey().is_none());
    r.e.guardians[0].shield = 0.0;
    r.play(&NOTHING);
    assert!(r.c.prey().is_some());
    let mut ev = r.spar(&THROW);
    for _ in 0..30 { ev.extend(r.spar(&NOTHING)); }
    assert!(bites(&ev) == 1 && gap(&r, 0) < 2.2);
}

#[test]
fn it_goes_for_the_one_she_is_pointed_at_and_for_shooters() {
    let caught = |cast: &[(SpawnKind, f32, f32)], mv: Vec2| {
        let mut r = facing(cast);
        r.spar(&Input { mv, ..THROW });
        for _ in 0..16 { r.spar(&NOTHING); }
        r.e.guardians.iter().position(Guardian::reeling)
    };
    use SpawnKind::*;
    // The camera looks to +Z: right is -X.
    let pair = [(Sentinel, 4.0, 4.0), (Sentinel, -4.0, 4.0)];
    assert_eq!(caught(&pair, vec2(-0.8, 0.5)), Some(0));
    assert_eq!(caught(&pair, vec2(0.8, 0.5)), Some(1));
    assert_eq!(caught(&[(Sentinel, -0.8, 6.0), (Archer, 0.8, 8.5)], Vec2::ZERO), Some(1));
    assert_eq!(caught(&[(Brute, -0.8, 5.0), (Sentinel, 2.5, 8.0)], Vec2::ZERO), Some(1), "a brute is not taken as long as there is somebody else");
}

#[test]
fn it_glances_off_whoever_stands_firm() {
    let swinging = |r: &mut Range| {
        let g = &mut r.e.guardians[0];
        (g.mode, g.attack, g.t) = (Mode::Strike, Attack::Lunge, 0.0);
    };
    let braced = |r: &mut Range| r.e.guardians[0].heels = 5.0;
    let nothing = |_: &mut Range| {};
    let cases: [(SpawnKind, &dyn Fn(&mut Range)); 4] = [(SpawnKind::Brute, &nothing), (SpawnKind::Captain, &nothing), (SpawnKind::Sentinel, &swinging), (SpawnKind::Sentinel, &braced)];
    for (n, (kind, how)) in cases.into_iter().enumerate() {
        let mut r = facing(&[(kind, 0.0, 5.0)]);
        how(&mut r);
        r.c.update(STEP, &NOTHING, &mut r.p, &r.cam, &mut r.e, &r.ph, &mut vec![]);
        assert!(r.c.prey().is_none(), "{n}: no promise that is not kept");
        let (hp, at) = (r.e.guardians[0].hp, r.e.guardians[0].pos);
        let mut ev = r.play(&THROW);
        for _ in 0..12 { ev.extend(r.play(&NOTHING)); }
        assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::PlateClank, _))) && ev.iter().any(|e| matches!(e, Event::Burst(Burst::Sparkle, ..))), "{n}");
        // On the side that she sees, not inside of him.
        let g = &r.e.guardians[0];
        let spark = ev.iter().find_map(|e| if let Event::Burst(Burst::Sparkle, at, _) = e { Some(*at) } else { None }).unwrap();
        assert!((g.radius() - 0.05..g.radius() + 0.5).contains(&(g.pos.z - spark.z)), "{n}: {spark}");
        assert!(bites(&ev) == 0 && r.e.guardians[0].hp == hp && r.e.guardians[0].pos == at, "{n}");
        assert!(r.p.state == MoveState::Ground && (0.45..0.56).contains(&r.c.hook_recharge().unwrap()), "{n}: {:?}", r.c.hook_recharge());
    }
}

/// She presses the button as often as she can for a while, with others around her.
#[test]
fn the_hook_cannot_be_thrown_all_the_time() {
    let thrown = |with: &dyn Fn(u32) -> Option<Move>| {
        let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 6.0)]);
        let mut at = vec![];
        for n in 0..(30.0 / STEP) as u32 {
            (r.p.hp, r.p.agility.stamina) = (1.0, 1.0);
            let g = &mut r.e.guardians[0];
            (g.hp, g.heels) = (200.0, 0.0);
            if !g.dragged() && !r.c.reeling() { g.stand(r.p.pos + Vec3::Z * 6.0, r.p.pos) }
            if let Some(mv) = with(n) { r.c.grab.note(mv) }
            if bites(&r.spar(&if n % 3 == 0 { THROW } else { NOTHING })) > 0 { at.push(n as f32 * STEP) }
        }
        at.windows(2).map(|w| w[1] - w[0]).fold(f32::MAX, f32::min)
    };
    let (idle, same) = (thrown(&|_| None), thrown(&|n| (n % 30 == 0).then_some(Move::Jab)));
    let varied = thrown(&|n| (n % 30 == 0).then(|| Move::ALL[(n / 30) as usize % 12]));
    assert!((7.0..8.2).contains(&idle), "{idle}");
    assert!((same - idle).abs() < 0.6, "the same blow over and over does not help: {same}");
    assert!((3.4..5.5).contains(&varied), "different ones do: {varied}");
}

#[test]
fn nobody_is_pulled_twice_in_a_row() {
    let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 6.0)]);
    let (mut at, mut offers) = (vec![], 0);
    for n in 0..(20.0 / STEP) as u32 {
        r.p.hp = 1.0;
        // The button only when it is offered, and the hook is always ready.
        r.c.grab.rest();
        let g = &mut r.e.guardians[0];
        if !g.reeling() { g.stand(r.p.pos + Vec3::Z * 6.0, r.p.pos) }
        offers += u32::from(r.c.prey().is_some());
        let go = if r.c.prey().is_some() { THROW } else { NOTHING };
        if bites(&r.spar(&go)) > 0 { at.push(n as f32 * STEP) }
    }
    assert!(at.len() == 2 && at[1] - at[0] >= HEELS, "{at:?}");
    assert!(offers < 10, "offered for {offers} steps");
}

#[test]
fn nobody_comes_over_an_edge_through_a_wall_or_from_another_floor() {
    let floor = (vec3(0.0, -1.0, 0.0), vec3(5.0, 1.0, 20.0));
    let offered = |boxes: &[(Vec3, Vec3)], at: Vec3| {
        let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 7.0)]);
        r.ph = walls(boxes);
        r.e.guardians[0].pos = at;
        // Its body follows, and the line of sight with it.
        (0..40).for_each(|_| {
            r.e.guardians[0].pos = at;
            r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut vec![]);
        });
        r.e.guardians[0].pos = at;
        r.play(&NOTHING);
        r.c.prey().is_some()
    };
    let ahead = vec3(0.0, 0.0, 7.0);
    assert!(offered(&[floor], ahead));
    let wide = vec3(5.0, 1.0, 2.0);
    assert!(!offered(&[(vec3(0.0, -1.0, 0.0), wide), (vec3(0.0, -1.0, 7.0), wide)], ahead), "over a gap");
    assert!(!offered(&[floor, (vec3(0.0, 0.3, 4.0), vec3(3.0, 0.5, 0.2))], ahead), "through a low wall that she can look over");
    assert!(!offered(&[floor, (vec3(0.0, 2.0, 4.0), vec3(3.0, 2.0, 0.2))], ahead), "through a tall one");
    assert!(!offered(&[floor, (vec3(0.0, 1.9, 4.0), vec3(3.0, 0.4, 0.2))], ahead), "under a beam that is too low");
    let ledge = |h: f32| (vec3(0.0, h - 1.0, 9.0), vec3(5.0, 1.0, 3.0));
    assert!(offered(&[floor, ledge(2.4)], vec3(0.0, 2.4, 6.3)), "down from a ledge");
    assert!(!offered(&[floor, ledge(3.6)], vec3(0.0, 3.6, 6.3)), "from too high up");
    let pit = [(vec3(0.0, -1.0, 0.0), vec3(5.0, 1.0, 3.0)), (vec3(0.0, -3.0, 8.0), vec3(5.0, 1.0, 5.0))];
    assert!(!offered(&pit, vec3(0.0, -2.0, 7.0)), "up from a pit");
}

/// Two platforms, a wall, an edge behind her: whatever she does, whoever hangs on the rope ends up on a floor.
#[test]
fn whoever_was_pulled_stands_on_a_floor_afterwards() {
    let mut pulled = 0;
    for seed in 0..40u32 {
        let dice = |n: u32| ((seed * 977 + n * 131).wrapping_mul(2_654_435_761) >> 16 & 255) as f32 / 255.0;
        let mut r = facing(&[(LIGHT[seed as usize % 8], 0.0, 6.0)]);
        r.ph = walls(&[(vec3(0.0, -1.0, 2.0), vec3(3.0, 1.0, 3.2)), (vec3(0.0, -1.3, 8.2), vec3(4.0, 1.0, 3.0)), (vec3(2.2, 1.0, 4.0), vec3(0.3, 1.0, 1.5))]);
        r.p.pos = vec3(3.0 * (dice(1) - 0.5), 0.0, -0.6 + dice(2));
        r.e.guardians[0].pos = vec3(5.0 * (dice(3) - 0.5), -0.3, 6.0 + 4.0 * dice(4));
        let quit = 5 + (dice(5) * 40.0) as u32;
        let ran = (0..120).any(|n| {
            r.p.hp = 1.0;
            let i = if n == quit { Input { dodge: TAP, mv: Vec2::X, ..NOTHING } } else if r.c.prey().is_some() { THROW } else { NOTHING };
            r.c.flow.now = None;
            let bit = bites(&r.spar(&i)) > 0;
            bit
        });
        if !ran { continue }
        pulled += 1;
        for _ in 0..80 { r.spar(&NOTHING); }
        let g = &r.e.guardians[0];
        assert!(g.awake() && (-0.5..0.1).contains(&g.pos.y), "{seed}: {:?} {:?} at {}", g.kind, g.mode, g.pos);
    }
    assert!(pulled > 12, "only {pulled} of 40 had a free way");
}

#[test]
fn a_dodge_a_guard_or_a_wound_breaks_it_off() {
    for way in 0..3 {
        for after in [3, 9, 16] {
            let mut r = facing(&[(SpawnKind::Archer, 0.0, 9.0)]);
            r.spar(&THROW);
            for _ in 0..after { r.spar(&NOTHING); }
            assert!(r.c.reeling() && r.p.state == MoveState::Haul, "{way} {after}");
            let ahead = r.p.pos + Vec3::Z;
            let wanted = match way {
                0 => { r.spar(&Input { dodge: TAP, mv: Vec2::NEG_Y, ..NOTHING }); MoveState::Dodge }
                1 => { r.spar(&Input { guard: TAP, ..NOTHING }); MoveState::Guard }
                _ => { r.c.receive(&mut r.p, &mut r.e, 0.1, ahead, None, &mut vec![]); MoveState::Hurt }
            };
            assert_eq!(r.p.state, wanted, "{after}");
            r.spar(&NOTHING);
            assert!(!r.c.reeling() && r.e.on_the_hook(r.e.guardians[0].id).is_none(), "{way} {after}");
            for _ in 0..40 { r.spar(&NOTHING); }
            let g = &r.e.guardians[0];
            assert!(g.pos.y.abs() < 0.05 && g.awake(), "{way} {after}: {}", g.pos);
            assert!(r.c.line_is_in(), "{way} {after}");
        }
    }
}

#[test]
fn a_fist_sends_him_up_and_a_foot_sends_him_off() {
    for (press, wanted, how) in [(PUNCH, Move::Uppercut, Strike::Launch), (KICK, Move::Thrust, Strike::Shove)] {
        // Asked for right at the start, while he flies, and once he is there.
        for when in [4, 15, 38] {
            let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 8.0)]);
            let mut ev = r.spar(&THROW);
            let mut moves = vec![];
            for n in 1..80 {
                ev.extend(r.spar(if n == when { &press } else { &NOTHING }));
                moves.extend(r.c.flow.now.map(|m| m.mv));
            }
            moves.dedup();
            assert_eq!(moves, [wanted], "{when}");
            let (id, amount) = (r.e.guardians[0].id, wanted.blow().damage);
            let dealt: f32 = 240.0 - r.e.guardians[0].hp;
            assert!(dealt > amount * 1.25 * 1.3, "{when}: worth more than usual, {dealt} instead of {amount}");
            assert!(ev.iter().any(|e| matches!(e, Event::EnemyDied(k) if *k == id)) || r.e.guardians[0].down() || r.e.guardians[0].mode == Mode::Stagger, "{when}: {how:?}");
            assert_eq!(r.c.chain, 2, "{when}: the pull and the blow");
        }
    }
}

#[test]
fn it_is_a_link_of_the_chain() {
    let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 1.6), (SpawnKind::Archer, 0.8, 8.0)]);
    r.spar(&PUNCH);
    let chained = Move::Jab.blow().chain;
    // Asked for in the middle of the blow, it comes as soon as that one may be followed, and the blow lands first.
    for _ in 0..5 { r.spar(&NOTHING); }
    let first = r.c.flow.now.expect("no blow").mv;
    r.spar(&THROW);
    assert!(r.p.state == MoveState::Melee && !r.c.reeling());
    let waited = (0..60).take_while(|_| { r.spar(&NOTHING); !r.c.reeling() }).count();
    assert!(waited > 2 && r.c.chain == 1, "{waited} {first:?} {chained} {}", r.c.chain);
    for _ in 0..40 { r.spar(&NOTHING); }
    assert_eq!(r.c.chain, 2, "the hook counts as one");
    r.spar(&PUNCH);
    for _ in 0..30 { r.spar(&NOTHING); }
    assert!(r.c.chain >= 3, "{}", r.c.chain);
    // And it is not ready for another one.
    r.spar(&THROW);
    assert!(!r.c.reeling() && r.c.hook_recharge().is_some());
}

#[test]
fn he_forgets_what_he_was_about_to_do_and_bowls_the_others_over() {
    let mut r = facing(&[(SpawnKind::Archer, 0.0, 9.0), (SpawnKind::Sentinel, 0.35, 5.0)]);
    let g = &mut r.e.guardians[0];
    (g.attack, g.mode, g.t) = (Attack::Bolt, Mode::Windup, 0.95);
    let hp = r.e.guardians[1].hp;
    r.play(&NOTHING);
    assert_eq!(r.c.prey().map(|at| at.z > 7.0), Some(true));
    let mut ev = r.spar(&THROW);
    for _ in 0..50 { ev.extend(r.spar(&NOTHING)); }
    assert!(!ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::EnemyShot, _))) && r.e.hazards.bolts.is_empty(), "the arrow stays on the string");
    assert!(r.e.guardians[1].hp < hp && r.e.guardians[1].down(), "{:?}", r.e.guardians[1].mode);
}

#[test]
fn outside_a_fight_nothing_has_changed() {
    let mut r = Range::new(&[]);
    for _ in 0..20 {
        r.spar(&THROW);
        assert!(r.p.state == MoveState::Ground && r.c.prey().is_none() && r.c.hook_recharge().is_none());
    }
}

#[test]
fn the_same_fight_with_the_hook_goes_the_same_way() {
    let fight = || {
        use SpawnKind::*;
        let ring: Vec<_> = (0..9).map(|n| ([Sentinel, Gunner, Thug][n % 3], 6.5 * (n as f32 * 0.698).sin(), 6.5 * (n as f32 * 0.698).cos())).collect();
        let mut r = facing(&ring);
        let (mut trace, mut pulled) = (vec![], 0);
        for n in 0u32..1500 {
            let dice = (n / 11).wrapping_mul(2_654_435_761) >> 16;
            let tap = |on: bool| if on { TAP } else { UP };
            let i = Input {
                mv: Vec2::from_angle((dice & 7) as f32 * 0.785) * f32::from(u8::from(dice & 8 != 0)),
                melee: tap(n % 11 == 0 && dice & 16 == 0),
                kick: tap(n % 11 == 0 && dice & 16 != 0),
                grapple: tap(n % 11 == 5 && r.c.prey().is_some()),
                ..NOTHING
            };
            r.p.hp = 1.0;
            pulled += bites(&r.spar(&i));
            trace.push((r.p.pos.to_array().map(f32::to_bits), r.c.chain, r.e.guardians.iter().fold(0u32, |a, g| a.rotate_left(3) ^ g.hp.to_bits() ^ g.pos.x.to_bits())));
        }
        (trace, pulled)
    };
    let (one, two) = (fight(), fight());
    assert!(one == two);
    println!("{} pulls in 25 s", one.1);
    assert!((2..=6).contains(&one.1), "{}", one.1);
}

#[test]
fn the_button_is_named_once() {
    let mut r = facing(&[(SpawnKind::Archer, 0.0, 9.0)]);
    let mut hints = 0;
    for _ in 0..200 { hints += r.spar(&NOTHING).iter().filter(|e| matches!(e, Event::Hint("combat.hint_pull"))).count(); }
    assert_eq!(hints, 0, "`facing` has seen it already");
    let mut r = Range::new(&[(SpawnKind::Archer, 0.0, 9.0)]);
    for _ in 0..200 { hints += r.spar(&NOTHING).iter().filter(|e| matches!(e, Event::Hint("combat.hint_pull"))).count(); }
    assert_eq!(hints, 1);
    assert_eq!(r.e.grip(r.e.guardians[0].id, r.p.pos), Some(Grip::Holds));
}

/// A throw that is broken off before the hook bites costs nothing, and so it must not be worth anything either.
#[test]
fn a_broken_throw_does_not_keep_the_counter_alive() {
    let count = |throws: bool| {
        let mut r = facing(&[(SpawnKind::Archer, 0.0, 8.0)]);
        (r.c.chain, r.c.chain_time) = (9, blows::CHAIN_TIME);
        (1..(6.0 / STEP) as u32).take_while(|n| {
            r.e.guardians[0].stand(vec3(0.0, 0.0, 8.0), r.p.pos);
            let i = match n % 12 { 0 if throws => THROW, 4 if throws => Input { guard: TAP, ..NOTHING }, _ => NOTHING };
            r.spar(&i);
            assert!(r.c.hook_recharge().is_none(), "it never bites");
            r.c.chain > 0
        }).count() as f32 * STEP
    };
    let (without, with) = (count(false), count(true));
    assert!(with < without * 1.8, "{without} s without and {with} s with the hook");
}

#[test]
fn it_says_that_it_is_ready_whatever_has_done_the_last_bit() {
    for blow in [false, true] {
        let mut r = facing(&[(SpawnKind::Brute, 0.0, 12.0)]);
        r.spar(&NOTHING);
        r.c.grab.glance_off();
        let mut clicks = 0;
        for _ in 0..(5.0 / STEP) as usize {
            r.p.hp = 1.0;
            // The last third of a second of it is worth less than a new blow.
            if blow && r.c.hook_recharge().is_some_and(|k| k > 0.95) { r.c.grab.note(Move::Palms) }
            clicks += r.spar(&NOTHING).iter().filter(|e| matches!(e, Event::Sfx(Sfx::Tick, _))).count();
        }
        assert_eq!(clicks, 1, "{blow}");
    }
}

/// Two archers as far away as each other, who do not stand quite still.
#[test]
fn the_ring_does_not_jump_between_two_of_them() {
    let mut r = facing(&[(SpawnKind::Archer, -1.5, 8.0), (SpawnKind::Archer, 1.5, 8.0)]);
    let (mut last, mut jumps) = (None, 0);
    for n in 0..240 {
        let sway = 0.25 * (n as f32 * 0.35).sin();
        for (k, x) in [-1.5f32, 1.5].into_iter().enumerate() {
            r.e.guardians[k].stand(vec3(x, 0.0, 8.0 + sway * x.signum()), r.p.pos);
        }
        r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut vec![]);
        r.play(&NOTHING);
        let now = r.c.prey().map(|at| at.x > 0.0);
        assert!(now.is_some(), "{n}");
        jumps += u32::from(last.is_some() && last != now);
        last = now;
    }
    assert!(jumps <= 1, "{jumps} times in 4 s");
    // The stick still has the say: a push towards the other one changes it at once.
    for x in [1.0, -1.0, 1.0] {
        r.play(&Input { mv: vec2(-0.5 * x, 0.85), ..NOTHING });
        assert_eq!(r.c.prey().map(|at| at.x * x > 0.0), Some(true), "{x}");
    }
}

/// The button does not swallow a blow if there is nobody to throw the hook at.
#[test]
fn a_press_into_nothing_leaves_the_chain_alone() {
    let mut r = facing(&[(SpawnKind::Sentinel, 0.0, 1.6)]);
    r.spar(&PUNCH);
    for _ in 0..4 { r.spar(&NOTHING); }
    r.spar(&PUNCH);
    r.spar(&THROW);
    let mut moves = vec![];
    for _ in 0..50 {
        r.spar(&NOTHING);
        moves.extend(r.c.flow.now.map(|m| m.mv));
    }
    moves.dedup();
    assert!(moves.len() >= 2, "{moves:?}");
}

/// A new start, her death and a hand on other buttons, at every moment of it.
#[test]
fn nothing_is_left_over_when_it_is_interrupted() {
    for way in 0..5 {
        for after in (0..44).step_by(3) {
            let mut r = facing(&[(SpawnKind::Gunner, 0.0, 9.0)]);
            r.p.arms = Arsenal::won(Arsenal::FIRST);
            r.p.medkits = 2;
            r.spar(&THROW);
            for _ in 0..after { r.spar(&NOTHING); }
            match way {
                0 => {
                    r.p.respawn(Vec3::ZERO, 0.0);
                    r.c.reset_actions();
                    assert!(!r.c.reeling() && r.c.line_is_in() && r.c.hook_recharge().is_none() && r.c.prey().is_none());
                }
                1 => r.p.hp = 0.0,
                2 => drop(r.spar(&Input { swap: TAP, second: TAP, ..NOTHING })),
                3 => { r.p.hp = 0.4; r.spar(&Input { heal: TAP, ..NOTHING }); }
                _ => drop(r.spar(&Input { interact: TAP, crouch: TAP, slide: TAP, fire: TAP, aim: TAP, ..NOTHING })),
            }
            for n in 0..100 {
                r.spar(&NOTHING);
                let g = &r.e.guardians[0];
                assert!(g.pos.is_finite() && (-0.05..1.5).contains(&g.pos.y), "{way} {after} {n}: {}", g.pos);
            }
            let g = &r.e.guardians[0];
            assert!(!g.dragged() && g.pos.y.abs() < 0.05 && !r.c.reeling() && r.c.line_is_in(), "{way} {after}: {:?} {}", g.mode, g.pos);
            assert!(r.p.state != MoveState::Haul, "{way} {after}");
        }
    }
}

/// Whoever is on the rope and is hit, by her or by whomever, does not fly on, nor does he hang in the air.
#[test]
fn a_blow_takes_him_off_the_rope() {
    use Strike::*;
    for how in [None, Some(Head), Some(Shove), Some(Launch), Some(Slam), Some(Legs)] {
        for kind in [SpawnKind::Sentinel, SpawnKind::Gunner, SpawnKind::Hound] {
            for (after, amount) in [(16, 5.0), (24, 5.0), (20, 900.0)] {
                let mut r = facing(&[(kind, 0.0, 9.0)]);
                r.spar(&THROW);
                for _ in 0..after { r.spar(&NOTHING); }
                let (id, at) = (r.e.guardians[0].id, r.e.guardians[0].center());
                assert!(r.e.guardians[0].dragged(), "{kind:?}");
                let mut ev: Vec<Event> = how.map(|how| Event::Struck(id, how)).into_iter().collect();
                ev.push(Event::HitEnemy { id, amount, at, dir: Vec3::X });
                r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut ev);
                for _ in 0..200 {
                    r.p.hp = 1.0;
                    r.spar(&NOTHING);
                }
                let g = &r.e.guardians[0];
                assert!(!g.dragged() && g.pos.y.abs() < 0.05, "{how:?} {kind:?} {after}: {:?} {}", g.mode, g.pos);
                assert!(g.awake() == (amount < 100.0) && !r.c.reeling(), "{how:?} {kind:?} {after}: {:?}", g.mode);
            }
        }
    }
}

/// The rope goes past somebody, not through him.
#[test]
fn whoever_stands_squarely_in_front_covers_the_one_behind() {
    use SpawnKind::*;
    let offered = |cast: &[(SpawnKind, f32, f32)]| facing(cast).c.prey().map(|at| at.z > 6.0);
    for near in [1.0, 1.8, 2.6] {
        assert_eq!(offered(&[(Archer, 0.0, 9.0), (Thug, 0.0, near)]), None, "{near}");
        assert_eq!(offered(&[(Archer, 0.0, 9.0), (Thug, 0.9, near)]), Some(true), "{near}");
    }
    assert_eq!(offered(&[(Archer, 0.0, 9.0), (Thug, 0.0, 4.0)]), Some(false), "the first one on the line");
    // Over somebody on the floor it goes freely.
    let mut r = facing(&[(Archer, 0.0, 9.0), (Thug, 0.0, 1.8)]);
    let (id, at) = (r.e.guardians[1].id, r.e.guardians[1].center());
    r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut vec![Event::Struck(id, Strike::Slam), Event::HitEnemy { id, amount: 5.0, at, dir: Vec3::X }]);
    for _ in 0..12 { r.e.simulate(STEP, r.p.pos, None, &r.ph, &mut vec![]); }
    r.play(&NOTHING);
    assert!(r.e.guardians[1].down() && r.c.prey().is_some());
}

#[test]
fn nobody_flies_through_a_boss() {
    use crate::enemies::{colossus::Colossus, jaguar::Jaguar};
    let offered = |at: f32, boss: &dyn Fn(&mut Range, Vec3)| {
        let mut r = facing(&[(SpawnKind::Cub, 0.0, 9.0)]);
        boss(&mut r, vec3(at, 0.0, 5.0));
        r.play(&NOTHING);
        r.c.prey().is_some()
    };
    let giant = |r: &mut Range, at: Vec3| r.e.boss = Some(Colossus::new(9000, 9, at, 0.0));
    let cat = |r: &mut Range, at: Vec3| r.e.jaguar = Some(Jaguar::new(9000, 9, at, 0.0, &[]));
    for boss in [&giant as &dyn Fn(&mut Range, Vec3), &cat] {
        assert!(!offered(0.0, boss), "through its body");
        assert!(offered(7.0, boss), "past it");
    }
}

/// Hook and blows together must not hold anybody for good: whatever she presses, each of them gets his turn.
#[test]
fn nobody_hangs_on_the_hook_for_good() {
    let mut r = facing(&[(SpawnKind::Gunner, 0.0, 7.0)]);
    let (mut pulls, mut free) = (0, 0);
    for n in 0..(40.0 / STEP) as u32 {
        r.p.hp = 1.0;
        let g = &mut r.e.guardians[0];
        g.hp = 200.0;
        // At his best for her: within reach and in front of her again at once.
        if !g.reeling() { g.stand(r.p.pos + Vec3::Z * 7.0, r.p.pos) }
        let ready = r.c.prey().is_some();
        let i = if ready { THROW } else if r.c.reeling() && n % 7 == 0 { if n % 2 == 0 { KICK } else { PUNCH } } else { NOTHING };
        pulls += bites(&r.spar(&i));
        free += u32::from(!r.e.guardians[0].reeling());
    }
    assert!((2..=4).contains(&pulls), "{pulls}");
    assert!(free as f32 * STEP > 25.0, "on his feet for {} of 40 s", free as f32 * STEP);
}

/// Anything at all pressed in a place with walls, steps, a beam and edges.
#[test]
fn no_mess_of_buttons_gets_anybody_stuck() {
    let (mut pulls, mut most) = (0, 0.0f32);
    for seed in 0..24u32 {
        let cast: Vec<_> = (0..6).map(|k| (LIGHT[((seed + k) % 8) as usize], 7.0 * (k as f32 * 1.05).sin(), 7.0 * (k as f32 * 1.05).cos())).collect();
        let mut r = facing(&cast);
        r.ph = walls(&[
            (vec3(0.0, -1.0, 0.0), vec3(12.0, 1.0, 9.0)), (vec3(3.0, 1.0, 3.5), vec3(0.3, 1.0, 1.6)), (vec3(-4.0, 0.2, 4.0), vec3(2.0, 0.2, 2.0)),
            (vec3(0.0, 2.0, -4.0), vec3(3.0, 0.3, 0.3)), (vec3(-5.0, 1.2, -6.0), vec3(3.0, 1.2, 2.0)),
        ]);
        let mut dice = seed.wrapping_mul(2_654_435_761) | 1;
        let (mut haul, mut before) = (0.0f32, vec![false; cast.len()]);
        for n in 0..1500 {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            let tap = |k: u32, one_in: u32| if (dice >> k) % one_in == 0 { TAP } else { UP };
            let i = Input {
                mv: if dice & 3 == 0 { Vec2::ZERO } else { Vec2::from_angle((n / 30 + seed) as f32) },
                grapple: if r.c.prey().is_some() && dice & 3 == 0 { TAP } else { tap(3, 40) },
                melee: tap(5, 25), kick: tap(7, 25), guard: tap(9, 60), dodge: tap(11, 90), jump: tap(13, 150), slide: tap(15, 150), crouch: tap(17, 200), heal: tap(19, 200),
                ..NOTHING
            };
            (r.p.hp, r.p.agility.stamina) = (1.0, 1.0);
            r.e.guardians.iter_mut().filter(|g| g.awake()).for_each(|g| g.hp = g.hp.max(60.0));
            pulls += bites(&r.spar(&i));
            haul = if r.p.state == MoveState::Haul { haul + STEP } else { 0.0 };
            most = most.max(haul);
            assert!(haul < 0.8, "{seed} {n}: she stands there with the rope");
            assert!(r.c.reeling() || r.e.guardians.iter().filter(|g| g.dragged()).count() <= 1, "{seed} {n}");
            for (g, was) in r.e.guardians.iter().zip(&mut before) {
                assert!(g.pos.is_finite());
                // Nobody is inside of a wall while he flies to her.
                if g.dragged() && *was {
                    let c = g.center();
                    assert!(r.ph.sphere_cast(c, Vec3::Y, 0.05, 0.02).is_none(), "{seed} {n}: {:?} in a wall at {c}", g.kind);
                }
                *was = g.dragged();
            }
            if r.p.pos.y < -2.0 { r.p.respawn(Vec3::Y * 0.05, 0.0) }
        }
    }
    println!("{pulls} pulls, {most} s at the rope at most");
    assert!(pulls >= 24, "{pulls}");
}
