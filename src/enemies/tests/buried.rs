//! The jaguar and its company on a flat floor: what is announced, what answers it, and that it never cheats.
use super::*;
use crate::enemies::{
    cat,
    jaguar::{self, Jaguar, Mode as Act, part},
    models::jaguar::extra,
};

const COLUMNS: [Vec3; 3] = [vec3(7.0, 0.0, 4.0), vec3(-7.0, 0.0, 4.0), vec3(0.0, 0.0, -9.0)];

fn den() -> Bench {
    let mut b = Bench::new(&[]);
    b.e.pillars = COLUMNS.to_vec();
    b.e.populate(&[spawn(SpawnKind::Jaguar, 0.0, 8.0, 7)]);
    b.trigger(7);
    b.run(4.0);
    assert_eq!(cat(&b).mode, Act::Prowl);
    b
}
fn cat(b: &Bench) -> &Jaguar {
    b.e.jaguar.as_ref().expect("no jaguar")
}
/// Puts it in front of her, about to do something.
fn stage(b: &mut Bench, at: Vec3, phase: u8, act: Act) {
    let player = b.player;
    let j = b.e.jaguar.as_mut().unwrap();
    (j.pos, j.yaw, j.phase, j.mode, j.t) = (at, dir_yaw(player - at), phase, act, 0.0);
}
fn hurt_by_hand(b: &Bench) -> usize {
    b.log.iter().filter(|e| matches!(e, Event::HurtPlayer { melee: Some(_), .. })).count()
}

#[test]
fn every_blow_is_announced_for_half_a_second() {
    let mut b = den();
    // It never hurts anybody earlier than that after an attack begins, and it does hurt whoever ignores it.
    let (mut mode, mut t, mut told) = (Act::Prowl, 0.0f32, 0.0f32);
    let mut seen = vec![];
    for n in 0..(150.0 / STEP) as u32 {
        if n == (50.0 / STEP) as u32 { b.e.jaguar.as_mut().unwrap().phase = 2 }
        let before = b.hurts();
        b.step(vec![]);
        let j = cat(&b);
        // A new act, unless it is the charge that it has braced itself for.
        told = if j.t < t && (mode, j.mode) != (Act::Brace, Act::Charge) { 0.0 } else { told + STEP };
        (mode, t) = (j.mode, j.t);
        if b.hurts() > before {
            let wet = j.jets.iter().any(|x| x.t > jaguar::JET_WARNING);
            assert!(told >= 0.5 || wet, "{:?} hurt after {:.2} s", j.mode, told);
            if !seen.contains(&j.mode) { seen.push(j.mode) }
        }
    }
    assert!(seen.contains(&Act::Pounce) && seen.contains(&Act::Claws), "{seen:?}");
    assert!(jaguar::JET_WARNING >= 0.5);
}

#[test]
fn two_parries_break_a_plate_and_bring_it_to_its_knees() {
    let mut b = den();
    b.player = Vec3::ZERO;
    let mut parries = 0;
    for _ in 0..(60.0 / STEP) as u32 {
        let before = hurt_by_hand(&b);
        b.step(vec![]);
        if hurt_by_hand(&b) > before {
            let id = cat(&b).id;
            b.e.parried(id, Vec3::Z);
            parries += 1;
        }
        if cat(&b).mode == Act::Down { break }
    }
    let j = cat(&b);
    assert_eq!(j.mode, Act::Down, "{parries} parries, cracks {:?}", j.cracks);
    assert!((2..=3).contains(&parries), "{parries}");
    b.run(0.6);
    // Now its head can be reached from the floor, and is what the guns look for.
    let targets = b.e.targets();
    let head = targets.iter().find(|t| t.id % ID_STEP == part::HEAD).expect("its head");
    assert!(head.pos.y < 1.5, "the head is at {}", head.pos.y);
    assert!(b.e.is_weak_point(head.id));
    let hp = cat(&b).health();
    b.hit(head.id, 40.0, Vec3::Z);
    assert!(cat(&b).health() < hp - 0.01);
}

#[test]
fn the_tail_passes_over_who_ducks_and_under_who_jumps() {
    // Jump, duck, stand.
    for (answer, hit) in [(1.0, false), (0.0, false), (-1.0, true)] {
        let mut b = den();
        b.player = vec3(0.0, 0.0, -2.6);
        stage(&mut b, vec3(0.0, 0.0, 1.0), 1, Act::Tail);
        b.e.jaguar.as_mut().unwrap().yaw = 0.0;
        b.log.clear();
        for _ in 0..(1.3 / STEP) as u32 {
            let sweeping = cat(&b).sweeping().is_some();
            b.player.y = if answer == 1.0 && sweeping { 0.9 } else { 0.0 };
            b.e.crouching = answer == 0.0;
            b.step(vec![]);
        }
        assert_eq!(b.hurts() > 0, hit, "answer {answer}");
    }
}

#[test]
fn it_runs_into_the_pillar_that_she_hides_behind() {
    let mut b = den();
    b.player = vec3(0.0, 0.0, -11.5);
    stage(&mut b, vec3(0.0, 0.0, 6.0), 2, Act::Brace);
    b.log.clear();
    assert!(b.run_until(4.0, |b| cat(b).mode == Act::Down), "{:?}", cat(&b).mode);
    assert_eq!((b.e.rubble(), b.hurts()), (0b100, 0));
    let drums = |b: &Bench| (0..jaguar::CHUNKS).map(|k| cat(b).pillars[2].rubble.joint(k)).collect::<Vec<_>>();
    assert!(drums(&b).iter().any(|j| j.pos.y > 3.0), "it stands for a moment");
    b.run(2.5);
    // Every drum lies on the floor, on a face or on its side, and the heap has spread.
    for j in drums(&b) {
        let up = (j.rot * Vec3::Y).y.abs();
        assert!((0.25..1.0).contains(&j.pos.y) && (up > 0.95 || up < 0.15), "{j:?}");
    }
    assert!(drums(&b).iter().map(|j| flat_distance(j.pos, COLUMNS[2])).fold(0.0, f32::max) > 1.5);
    // Nothing stays in the way, and a new attempt finds it whole.
    b.e.respawn();
    assert_eq!(b.e.rubble(), 0);
}

#[test]
fn in_the_open_the_charge_hits_and_the_hook_stops_it() {
    for hook in [false, true] {
        let mut b = den();
        b.player = vec3(0.0, 0.0, -3.0);
        stage(&mut b, vec3(0.0, 0.0, 8.0), 2, Act::Brace);
        b.log.clear();
        b.run(0.4);
        assert!(b.e.grapple_anchor().is_some() && b.e.yank_prompt() == "combat.prompt_collar");
        if hook {
            let mut ev = vec![];
            b.e.yank(&b.ph, &mut ev);
            b.run(1.5);
            assert_eq!((cat(&b).mode, b.hurts()), (Act::Down, 0));
        } else {
            b.run(2.5);
            assert_eq!(b.hurts(), 1);
        }
    }
}

#[test]
fn in_the_dark_only_her_lamp_finds_it() {
    let mut b = den();
    b.player = vec3(0.0, 0.0, -6.0);
    stage(&mut b, vec3(0.0, 0.0, 10.0), 3, Act::Hide);
    b.run(3.0);
    assert!(b.e.gloom() > 0.8);
    assert!(!b.e.targets().iter().any(|t| t.boss), "nobody aims at what cannot be seen");
    assert_eq!(b.e.guardians.len(), 3, "it calls its cubs");
    let chest = b.player + Vec3::Y * 1.4;
    for _ in 0..90 {
        let eyes = cat(&b).rig.joint(cat::piece::HEAD).pos + Vec3::Y * 0.1;
        b.e.torch = Some(Torch { pos: chest, dir: (eyes - chest).normalize() });
        b.step(vec![]);
    }
    assert_eq!(cat(&b).mode, Act::Reared);
    b.run(0.5);
    let heart = b.e.targets().into_iter().find(|t| t.id % ID_STEP == part::HEART).expect("its heart");
    assert!(heart.pos.y > 2.0, "the heart is at {}", heart.pos.y);
    let hp = cat(&b).health();
    b.hit(heart.id, 80.0, Vec3::Z);
    assert!(cat(&b).health() < hp);
}

#[test]
fn in_the_end_a_living_one_steps_out_and_nobody_has_to_wait_for_it() {
    let mut b = den();
    b.player = vec3(0.0, 0.0, -5.0);
    stage(&mut b, vec3(0.0, 0.0, 2.0), 3, Act::Reared);
    b.e.jaguar.as_mut().unwrap().calls = 0;
    b.run(1.0);
    for _ in 0..200 {
        let Some(t) = b.e.targets().into_iter().find(|t| t.boss) else { break };
        b.hit(t.id, 30.0, Vec3::Z);
        let j = b.e.jaguar.as_mut().unwrap();
        if j.mode == Act::Reared { j.t = 1.0 }
    }
    assert_eq!(cat(&b).mode, Act::Dying);
    b.run(3.9);
    assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(_))).count(), 1);
    let s = cat(&b).spirit.as_ref().expect("the living one");
    let from = s.pos;
    assert!((0..extra::COUNT).all(|k| cat(&b).rig.is_loose(k)));
    b.run(3.0);
    assert!(!b.e.in_combat() && b.e.alive() == 0 && b.e.gloom() < 0.05);
    b.run(3.5);
    let s = cat(&b).spirit.as_ref().unwrap();
    assert!(flat_distance(s.pos, from) > 1.0 && flat_distance(s.pos, b.player) > 2.0, "it walks away from her: {}", s.pos);
    b.run(8.0);
    assert_eq!(cat(&b).mode, Act::Gone);
}

#[test]
fn it_stays_on_its_floor_and_out_of_its_pillars() {
    for phase in [1, 2, 3] {
        let mut b = den();
        b.e.jaguar.as_mut().unwrap().phase = phase;
        for n in 0..(60.0 / STEP) as u32 {
            let t = n as f32 * STEP;
            b.player = yaw_dir(t * 0.35) * (6.0 + 5.0 * (t * 0.21).sin());
            b.step(vec![]);
            let j = cat(&b);
            assert!(j.pos.is_finite() && flat_distance(j.pos, Vec3::ZERO) < 18.0 && j.pos.y.abs() < 0.2, "{}", j.pos);
            for q in j.pillars.iter().filter(|q| !q.broken) {
                assert!(flat_distance(j.pos, q.at) > jaguar::PILLAR + 0.3, "{:?} inside a pillar after {t:.1} s", j.mode);
            }
            // Its feet stay under it.
            for k in 0..4 {
                let paw = j.rig.joint(if k < 2 { cat::piece::PAW + k } else { cat::piece::FOOT + k - 2 }).pos;
                assert!(paw.distance(j.pos) < 4.2, "{:?} leaves a paw {:.1} m behind", j.mode, paw.distance(j.pos));
            }
        }
    }
}

#[test]
fn the_same_hunt_twice() {
    let run = || {
        let mut b = den();
        for n in 0..(40.0 / STEP) as u32 {
            b.player = yaw_dir(n as f32 * 0.01) * 6.0;
            let ev = b.e.targets().first().filter(|_| n % 11 == 0).map(|t| Event::HitEnemy { id: t.id, amount: 12.0, at: t.pos, dir: Vec3::Z });
            b.step(ev.into_iter().collect());
        }
        (cat(&b).pos, cat(&b).health(), b.hurts())
    };
    assert_eq!(run(), run());
}

// ---------- Company ----------

fn company(cast: &[(SpawnKind, f32, f32)]) -> Bench {
    let spawns: Vec<Spawn> = cast.iter().map(|(k, x, z)| spawn(*k, *x, *z, 1)).collect();
    let mut b = Bench::new(&spawns);
    b.trigger(1);
    b.run(1.4);
    b
}

#[test]
fn a_cub_falls_to_three_kicks_and_one_sends_it_flying_out_of_its_leap() {
    let mut b = company(&[(SpawnKind::Cub, 0.0, 6.0)]);
    let id = b.e.targets()[0].id;
    (0..2).for_each(|_| b.hit(id, 18.0, Vec3::Z));
    assert_eq!(b.e.alive(), 1);
    b.hit(id, 18.0, Vec3::Z);
    assert_eq!(b.e.alive(), 0);

    let mut b = company(&[(SpawnKind::Cub, 0.0, 6.0)]);
    assert!(b.run_until(12.0, |b| b.e.guardians[0].leaping().is_some()));
    b.player = b.e.guardians[0].pos - Vec3::Z;
    b.log.clear();
    b.step(vec![Event::HitEnemy { id, amount: 12.0, at: Vec3::Y, dir: Vec3::Z }, Event::Sfx(Sfx::MeleeHit, Vec3::Y)]);
    let from = b.e.guardians[0].pos;
    assert!(b.e.guardians[0].reeling());
    b.run(0.4);
    assert!(flat_distance(b.e.guardians[0].pos, from) > 1.0 && b.hurts() == 0);
}

#[test]
fn a_group_comes_from_all_sides_and_in_turns() {
    let mut b = company(&[(SpawnKind::Cub, 0.0, 8.0), (SpawnKind::Cub, 1.5, 8.0), (SpawnKind::Cub, 3.0, 8.0), (SpawnKind::Cub, 4.5, 8.0), (SpawnKind::Warrior, -1.5, 9.0), (SpawnKind::Warrior, -3.0, 9.0)]);
    b.run(6.0);
    let mut widest = 7.0f32;
    for _ in 0..(10.0 / STEP) as u32 {
        b.step(vec![]);
        let mut a: Vec<f32> = b.e.guardians.iter().map(|g| dir_yaw(g.pos - b.player)).collect();
        a.sort_by(f32::total_cmp);
        let gap = (0..a.len()).map(|k| (a[(k + 1) % a.len()] - a[k]).rem_euclid(std::f32::consts::TAU)).fold(0.0, f32::max);
        widest = widest.min(gap);
    }
    assert!(widest < 2.3, "nobody gets around her: a gap of {widest:.1} radians stays open");
    assert!(b.most_attackers == MAX_ATTACKERS + 1 && b.hurts() >= 3, "{} at once, {} blows", b.most_attackers, b.hurts());
}

#[test]
fn a_round_shield_stops_shots_but_not_a_slide_a_parry_or_the_hook() {
    let fresh = || {
        let mut b = company(&[(SpawnKind::Warrior, 0.0, 6.0)]);
        b.run(0.5);
        let id = b.e.targets()[0].id;
        (b, id)
    };
    let (mut b, id) = fresh();
    (0..8).for_each(|_| b.hit(id, 10.0, Vec3::Z));
    assert_eq!(b.e.targets()[0].hp, 1.0, "shots from the front");
    b.hit(id, 10.0, Vec3::NEG_Z);
    assert!(b.e.targets()[0].hp < 1.0, "a shot in the back");

    let (mut b, id) = fresh();
    b.e.crouching = true;
    b.step(vec![Event::HitEnemy { id, amount: 22.0, at: Vec3::Y * 0.4, dir: Vec3::Z }, Event::Sfx(Sfx::MeleeHit, Vec3::Y)]);
    b.step(vec![]);
    let (mut slid, _) = (b.e.guardians[0].reeling(), b.e.crouching = false);
    slid &= b.e.targets()[0].hp < 1.0;
    assert!(slid, "a slide goes in under it");

    let (mut b, _) = fresh();
    b.player = b.e.guardians[0].pos - Vec3::Z * 5.0;
    b.run(0.1);
    assert!(b.e.grapple_anchor().is_some() && b.e.yank_prompt() == "combat.prompt_buckler");
    let mut ev = vec![];
    b.e.yank(&b.ph, &mut ev);
    assert!(b.e.guardians[0].reeling() && b.e.guardians[0].buckle().is_none());
    b.run(1.5);
    let hp = b.e.targets()[0].hp;
    b.hit(id, 10.0, Vec3::Z);
    assert!(b.e.targets()[0].hp < hp, "without its shield it bleeds");
}

#[test]
fn the_company_announces_its_blows() {
    for (kind, kinds) in [(SpawnKind::Cub, &[Attack::Lunge][..]), (SpawnKind::Warrior, &[Attack::Swipe, Attack::Backswing, Attack::Bash][..])] {
        for a in kinds {
            let t = crate::enemies::guardian::timing_of(kind, *a);
            assert!(t.windup >= 0.5 && t.recover >= 0.5 && t.damage <= 0.15, "{kind:?} {a:?}");
        }
    }
}
