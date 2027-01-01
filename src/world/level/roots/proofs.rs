use super::*;
use crate::world::{World, physics::Physics};
#[test]
fn every_order_keeps_the_third_service_optional() {
    let mut ph = Physics::new();
    let mut world = World::from_level(super::super::build(Chapter::Roots), &mut ph);
    let mut ev = vec![];
    for pair in [
        [WheelPath, WindPath],
        [WindPath, WheelPath],
        [GardenRoot, WindPath],
        [WindPath, GardenRoot],
        [GardenRoot, WheelPath],
        [WheelPath, GardenRoot],
    ] {
        world.restore_deeds(1, &[Mill, Fan, pair[0]], &mut ph);
        world.update(1. / 60., &mut ph, B, 0, &mut ev);
        assert!(!world.achieved(ArchivePower));
        let mut deeds = world.deeds();
        deeds.push(pair[1]);
        world.restore_deeds(10, &deeds, &mut ph);
        world.update(1. / 60., &mut ph, F, 0, &mut ev);
        assert!(world.achieved(ArchivePower) && !world.achieved(AllWards));
        let control = |w: &World, flag| {
            w.usables
                .iter()
                .find(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(flag)))
                .unwrap()
                .id
        };
        world.use_item(control(&world, Brake), &mut ev);
        assert!(world.achieved(Brake));
        let mut all = world.deeds();
        all.extend([WheelPath, WindPath, GardenRoot]);
        world.restore_deeds(10, &all, &mut ph);
        world.update(1. / 60., &mut ph, F, 0, &mut ev);
        assert!(world.achieved(AllWards) && world.achieved(Brake));
        world.use_item(control(&world, NamesLift), &mut ev);
        assert!(!world.achieved(NamesLift));
    }
}

use puzzle::*;
use std::collections::{HashSet, VecDeque};

#[test]
fn the_two_mouths_have_one_alignment_and_every_gear_can_back_out() {
    for (big, n, count) in [(false, 3, 125), (true, 4, 625)] {
        let mut states = HashSet::new();
        let mut queue = VecDeque::from([(Rack::read(&Keys::new(), big), 0)]);
        let mut solutions = vec![];
        while let Some((m, depth)) = queue.pop_front() {
            if !states.insert(m.0) {
                continue;
            }
            let mut save = Keys::new();
            m.store(&mut save, big);
            assert_eq!(Rack::read(&save, big), m);
            if m.clear(n) {
                solutions.push((m.0, depth));
            }
            for j in 0..n {
                let changed = m.shift(j, n);
                let back = (0..4).fold(changed, |r, _| r.shift(j, n));
                assert_eq!(back, m);
                queue.push_back((changed, depth + 1));
            }
        }
        assert_eq!(states.len(), count);
        assert_eq!(solutions, vec![([0; 4], if big { 8 } else { 6 })]);
    }
}

#[test]
fn each_settled_seed_survives_reload_and_has_a_return_rope() {
    for bed in BEDS {
        let mut queue = VecDeque::from([(Seed::default(), 0)]);
        let mut seen = HashSet::new();
        let mut depth = None;
        while let Some((p, n)) = queue.pop_front() {
            if !seen.insert(p) {
                continue;
            }
            let mut f = Keys::new();
            bed.save(&mut f, p);
            if p.passed == bed.goals {
                f.insert(bed.key);
                depth.get_or_insert(n);
                assert_eq!(p, bed.read(&f));
                continue;
            }
            assert_eq!(bed.read(&f), p);
            assert_eq!(bed.roll(p, 4), Seed::default());
            for j in 0..4 {
                let next = bed.roll(p, j);
                assert!(next.passed == p.passed || next.passed == p.passed + 1);
                assert!(
                    next.at % bed.size == p.at % bed.size || next.at / bed.size == p.at / bed.size
                );
                queue.push_back((next, n + 1))
            }
        }
        assert_eq!(depth, Some(if bed.goals == 1 { 7 } else { 14 }));
    }
}

#[test]
fn every_pipe_permutation_and_globe_latitude_is_reversible() {
    let mut orders = HashSet::new();
    let mut solved = vec![];
    for i in 0..120 {
        let mut f = Keys::new();
        save(&mut f, PIPES, i);
        let p = pipes(&f);
        orders.insert(p);
        if p == REEDS {
            solved.push(i)
        }
        for j in 0..4 {
            swap(&mut f, j);
            assert_ne!(pipes(&f), p);
            swap(&mut f, j);
            assert_eq!(bits(&f, PIPES), i);
        }
    }
    assert_eq!(orders.len(), 120);
    assert_eq!(solved.len(), 1);
    let mut shapes = HashSet::new();
    let mut queue = VecDeque::from([(GlobePose::read(&Keys::new()), 0)]);
    let mut depth = None;
    while let Some((spin, n)) = queue.pop_front() {
        if !shapes.insert(spin.0) {
            continue;
        }
        if spin.0 == 0 {
            depth.get_or_insert(n);
        }
        let mut f = Keys::new();
        spin.store(&mut f);
        assert_eq!(GlobePose::read(&f), spin);
        for i in 0..2 {
            let back = (0..4).fold(spin, |s, _| s.turn(i));
            assert_eq!(back, spin);
            queue.push_back((spin.turn(i), n + 1))
        }
    }
    assert_eq!(shapes.len(), 24);
    assert_eq!(depth, Some(4));
}

#[test]
fn a_local_machine_is_not_a_delivery_and_the_archive_springs_back() {
    let mut ph = Physics::new();
    let mut w = World::from_level(super::super::build(Chapter::Roots), &mut ph);
    let mut ev = vec![];
    for local in [
        &[Mill, Fan][..],
        &[Mill, Fan, WheelPath],
        &[GardenRoot, Mill, Fan],
    ] {
        w.restore_deeds(10, local, &mut ph);
        w.update(1. / 60., &mut ph, F, 0, &mut ev);
        let id = w
            .usables
            .iter()
            .find(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(Brake)))
            .unwrap()
            .id;
        assert!(w.achieved(Service) && !w.achieved(ArchivePower));
        w.use_item(id, &mut ev);
        assert!(!w.achieved(Brake));
    }
}

#[test]
fn every_car_reaches_both_ends_then_recalls_for_the_next_rider() {
    for line in cable::LINES {
        let mut s = City::default();
        let f = Keys::from([line.key]);
        let mut ev = vec![];
        let mut b = Builder::default();
        b.level.chapter = Chapter::Roots;
        cable::build(&mut b);
        let car = b
            .level
            .movers
            .iter()
            .find(|m| m.requires == Some(line.key))
            .unwrap();
        assert_eq!(s.position(car), Some(line.c));
        for (from, to, d) in [(line.c, line.a, line.d), (line.a, line.c, -line.d)] {
            for _ in 0..5 {
                s.lifts(from + d * 5., 1. / 60., &f, &mut ev)
            }
            for _ in 0..1400 {
                let p = s.position(car).unwrap();
                s.lifts(p, 1. / 60., &f, &mut ev);
                let next = s.position(car).unwrap();
                assert!(p.distance(next) < 0.36);
            }
            assert!(s.position(car).unwrap().distance(to) < 0.002);
        }
        // Step off, then call from the opposite dock after a miss.
        for _ in 0..1400 {
            s.lifts(line.a - line.d * 5., 1. / 60., &f, &mut ev)
        }
        assert!(s.position(car).unwrap().distance(line.a) < 0.002);
    }
}

#[test]
fn the_lift_and_the_camera_share_the_riders_height_even_after_skipping() {
    for skip in [false, true] {
        let mut c = City::default();
        let mut f = Keys::from([WellCap, CitySeal]);
        let mut ev = Vec::new();
        let ride = Device {
            prompt: "prompt.lotusride",
            needs: Some(CitySeal),
            sets: None,
        };
        c.operate(ride, DAIS, &mut f, &mut ev);
        let mut pos = DAIS;
        for i in 0..970 {
            let mut input = Input::default();
            input.interact.pressed = skip && i == 399;
            assert!(c.steer(&input));
            c.tick(i as f32 / 60., 1. / 60., pos, &f, &mut ev);
            let p = DAIS + well::offset(c.departed.unwrap());
            assert!(p.y >= pos.y && p.y - pos.y < 0.16);
            assert_eq!(c.passage().unwrap().transform_point3(p), p);
            pos = p;
            for reduced in [true, false] {
                let mut view = Camera::default();
                c.view(&mut view, reduced);
                assert!((view.target - pos).length() < 8.);
                assert!((view.eye - pos).length() > 8.);
            }
        }
        assert_eq!(
            ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
            1
        );
        assert_eq!(skip, pos.y < DAIS.y + 50.);
        c.reset(&f);
        assert!(c.passage().is_none());
    }
}
