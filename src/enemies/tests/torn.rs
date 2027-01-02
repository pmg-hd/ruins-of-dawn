//! Plates, collars and shields that the hook tears off: what is asked for, when, and what stays.
use super::*;
use crate::enemies::{simurgh, tear::From};

/// A boss on the floor with its armour loose, 7 m in front of the player.
fn loose(kind: SpawnKind) -> Bench {
    let mut b = Bench::new(&[spawn(kind, 0.0, 9.0, 1)]);
    b.trigger(1);
    b.run(6.0);
    open(&mut b);
    b
}
/// Brings about the moment in which it can be done.
fn open(b: &mut Bench) {
    if let Some(c) = &mut b.e.boss {
        (c.phase, c.mode, c.t) = (3, colossus::Mode::Overload, 0.0);
    }
    if let Some(c) = &mut b.e.bird {
        (c.mode, c.t, c.pos) = (simurgh::Mode::Grounded, 0.0, vec3(0.0, 0.9, 8.0));
    }
    if let Some(c) = &mut b.e.jaguar {
        (c.phase, c.mode, c.t) = (2, jaguar::Mode::Brace, 0.0);
    }
    let at = [b.e.boss.as_ref().map(|c| c.pos), b.e.bird.as_ref().map(|c| c.pos), b.e.jaguar.as_ref().map(|c| c.pos)].into_iter().flatten().next().unwrap();
    b.player = at.with_y(0.0) - Vec3::Z * 7.0;
}
fn off(b: &Bench) -> u32 {
    b.e.armour().map_or(0, |a| a.off())
}
const GIANTS: [(SpawnKind, u32); 3] = [(SpawnKind::Colossus, 2), (SpawnKind::Simurgh, 4), (SpawnKind::Jaguar, 3)];

#[test]
fn every_plate_rattles_first_comes_off_once_and_is_never_asked_for_again() {
    for (kind, count) in GIANTS {
        let mut b = loose(kind);
        for n in 1..=count {
            open(&mut b);
            assert!(b.run_until(3.0, |b| b.e.grapple_anchor().is_some()), "{kind:?}: no hold on plate {n}");
            assert!(b.e.armour().is_some_and(|a| a.loose.is_some()), "{kind:?}: the bar shows which one is loose");
            let (before, at) = (b.e.scraps().len(), b.e.grapple_anchor().unwrap());
            b.yank();
            assert_eq!((off(&b), b.e.scraps().len()), (n, before + 1), "{kind:?}");
            assert!(b.e.scraps()[before].joint.pos.distance(at) < 1.6, "{kind:?}: it starts where it was");
            assert!(b.e.grapple_anchor().is_none_or(|a| a.distance(at) > 0.1), "{kind:?}: still asks for the same one");
            // A second pull at once takes nothing.
            b.yank();
            assert_eq!(off(&b), n, "{kind:?}");
        }
        let held = b.log.iter().filter(|e| matches!(e, Event::Sfx(Sfx::PlateTear, _))).count();
        assert_eq!(held, count as usize, "{kind:?}");
        // With nothing left there is neither a grip nor a tip, whatever it does.
        for _ in 0..4 {
            open(&mut b);
            for _ in 0..240 {
                b.step(vec![]);
                assert!(b.e.grapple_anchor().is_none(), "{kind:?}");
            }
        }
        assert_eq!((off(&b), b.e.scraps().len()), (count, count as usize), "{kind:?}: they stay where they fell");
        assert!(!b.log.iter().any(|e| matches!(e, Event::Hint(TIP))), "{kind:?}: who does it needs no tip");
        // Another try: everything is back in its place.
        b.e.reset(0);
        b.log.clear();
        b.trigger(1);
        b.run(4.0);
        assert!(off(&b) == 0 && b.e.scraps().is_empty() && b.e.grapple_anchor().is_none(), "{kind:?}");
        open(&mut b);
        assert!(b.run_until(3.0, |b| b.e.grapple_anchor().is_some()), "{kind:?}: after a defeat");
    }
}

#[test]
fn the_tip_waits_for_a_long_time_and_is_taken_back_by_the_first_plate() {
    for (kind, _) in GIANTS {
        let mut b = loose(kind);
        let mut waited = 0.0;
        while !b.log.iter().any(|e| matches!(e, Event::Hint(TIP))) {
            open(&mut b);
            for _ in 0..120 {
                waited += f32::from(b.e.grapple_anchor().is_some()) * STEP;
                b.step(vec![]);
            }
            assert!(waited < 30.0, "{kind:?}: never told");
        }
        assert!(waited > 4.0, "{kind:?}: told after {waited} s");
        open(&mut b);
        assert!(b.run_until(3.0, |b| b.e.grapple_anchor().is_some()));
        b.yank();
        assert!(b.log.iter().any(|e| matches!(e, Event::Unhint(TIP))), "{kind:?}");
        // Once is enough, also for the next try.
        b.log.clear();
        b.e.reset(1);
        b.trigger(1);
        (0..20).for_each(|_| {
            open(&mut b);
            b.run(2.0);
        });
        assert!(!b.log.iter().any(|e| matches!(e, Event::Hint(TIP))), "{kind:?}: told again");
    }
}

#[test]
fn shields_fly_off_and_stay_on_the_floor() {
    for kind in [SpawnKind::Warrior, SpawnKind::Brute] {
        let mut b = Bench::new(&[spawn(kind, 0.0, 6.0, 1)]);
        b.trigger(1);
        b.run(1.5);
        b.player = b.e.guardians[0].pos - Vec3::Z * 5.0;
        b.run(0.2);
        let id = b.e.targets()[0].id;
        if kind == SpawnKind::Warrior {
            assert_eq!((b.e.yank_prompt(), b.e.pulls()), ("combat.prompt_buckler", 1));
            assert!(b.e.grapple_anchor().is_some());
            b.yank();
        } else {
            (0..24).for_each(|_| b.hit(id, 10.0, Vec3::Z));
        }
        assert!(b.e.grapple_anchor().is_none(), "{kind:?}");
        let from = b.e.scraps().first().map(|s| s.from);
        assert!(matches!((kind, from), (SpawnKind::Warrior, Some(From::Warrior(_))) | (SpawnKind::Brute, Some(From::Brute))), "{kind:?}: {from:?}");
        b.player = vec3(0.0, 0.0, -18.0);
        b.run(4.0);
        assert!(b.e.scraps().len() == 1 && b.e.scraps()[0].resting(), "{kind:?}");
        assert!(b.e.grapple_anchor().is_none(), "{kind:?}: it has no shield to take any more");
        // It outlives whoever wore it.
        (0..40).for_each(|_| b.hit(id, 60.0, Vec3::NEG_Z));
        b.run(3.0);
        assert!(b.e.alive() == 0 && b.e.scraps().len() == 1, "{kind:?}");
    }
}
