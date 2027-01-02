use super::*;

#[test]
fn both_light_boards_are_reversible_from_every_configuration() {
    for (ring, n, goal, solution) in [(false, 3, 5, 0b101), (true, 5, WING, 0b01110)] {
        let mut seen = BTreeSet::new();
        for levers in 0..1u8 << n {
            let bits = (0..n)
                .filter(|i| levers & (1 << i) != 0)
                .fold(0, |bits, i| bits ^ switch(i, ring));
            assert!(seen.insert(bits), "duplicate state {levers:05b}");
            assert_eq!(bits == goal, levers == solution);
        }
        assert_eq!(seen.len(), 1 << n);
    }
}

#[test]
fn the_iris_has_one_solution_modulo_four_turns_per_handle() {
    let mut positions = BTreeSet::new();
    for k in 0..64 {
        let mut state = [0; 3];
        let sequence = [k % 4, k / 4 % 4, k / 16];
        for (i, count) in sequence.into_iter().enumerate() {
            for _ in 0..count {
                turn_iris(&mut state, i);
            }
        }
        assert_eq!(state == IRIS, sequence == [2, 3, 1]);
        assert!(positions.insert(state));
    }
}

#[test]
fn only_the_intended_reflection_can_latch_and_both_can_be_retried() {
    let mut optics = Optics::default();
    let mut keys = Keys::from([IrisLeaf]);
    let mut events = Vec::new();
    for (i, (p, prompt, needs, flag)) in [
        (E, "prompt.lowdisc", IrisLeaf, LowerPrism),
        (UPPER, "prompt.highdisc", LowerPrism, BeamReady),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = Device {
            prompt,
            needs: Some(needs),
            sets: Some(flag),
        };
        let lock = Device {
            prompt: "prompt.prismlock",
            ..turn
        };
        for step in 0..5 {
            let n = rotation(i, step) * -Z;
            assert!((outgoing(i, step).dot(n) + incident(i).dot(n)).abs() < 1e-5);
            assert_eq!(aligned(i, step), step == STOPS[i]);
            if step != STOPS[i] {
                assert!(!optics.operate(lock, p, &mut keys, &mut events));
                assert!(!keys.contains(&flag));
            }
            assert!(!optics.operate(turn, p, &mut keys, &mut events));
        }
        assert_eq!(optics.stops[i], 0);
        for _ in 0..STOPS[i] {
            optics.operate(turn, p, &mut keys, &mut events);
        }
        assert!(optics.operate(lock, p, &mut keys, &mut events));
        assert!(!optics.operate(turn, p, &mut keys, &mut events));
        assert_eq!(optics.stops[i], STOPS[i]);
    }
}

#[test]
fn restore_rebuilds_the_solved_machines_and_clears_transient_views() {
    let mut optics = Optics::default();
    let keys = Keys::from([
        TransitStep,
        CloudScreen,
        MirrorDrain,
        CrescentRail,
        MoonAligned,
        IrisLeaf,
        LowerPrism,
        BeamReady,
        StarAperture,
        HorizonRay,
        StarDisk,
        TrackShoe,
        BirdAligned,
        Astrolabe,
        SimurghFallen,
        SkyOpen,
    ]);
    optics.restore(&keys);
    assert_eq!(optics.shutters ^ 2, 7);
    assert_eq!(optics.pins, WING);
    assert_eq!(optics.iris, IRIS);
    assert_eq!(optics.notch, MOON);
    assert_eq!(optics.axle, AXLE);
    assert_eq!(optics.stops, STOPS);
    assert_eq!((optics.arm, optics.pitch), (ARM, PITCH));
    assert_eq!(objective(&keys), "objective.orrery_leave");
    optics.watch(H, G, 1., 3.);
    optics.restore(&Keys::new());
    assert!(!optics.looking());
    assert_eq!(optics.levers, [0; 2]);
    assert_eq!(optics.stops, [0; 2]);
}

#[test]
fn a_flight_requires_the_relic_survives_input_and_finishes_exactly_once() {
    let mut optics = Optics::default();
    let mut keys = Keys::new();
    let mut events = Vec::new();
    let takeoff = Device {
        prompt: "prompt.sky_depart",
        needs: Some(SkyOpen),
        sets: None,
    };
    optics.operate(takeoff, H, &mut keys, &mut events);
    keys.extend([SimurghFallen, Astrolabe]);
    optics.operate(takeoff, H, &mut keys, &mut events);
    assert!(optics.passage().is_none() && events.is_empty());
    keys.insert(SkyOpen);
    optics.operate(takeoff, H, &mut keys, &mut events);
    for i in 0..600 {
        optics.tick(1. / 60., &mut events);
        assert!(optics.passage().unwrap().is_finite());
        let mut c = Camera::default();
        optics.view(&mut c, i % 2 == 0);
        assert!(c.eye.distance(c.target) > 1.);
        optics.release(&Input {
            mv: Vec2::Y,
            ..Default::default()
        });
        if i == 100 {
            optics.operate(takeoff, H, &mut keys, &mut events);
        }
    }
    let ended = |ev: &Vec<Event>| ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count();
    assert_eq!(ended(&events), 0);
    optics.tick(1., &mut events);
    optics.tick(1., &mut events);
    assert_eq!(ended(&events), 1);
    assert!(optics.passage().is_none());
}

#[test]
fn the_mirror_and_ray_share_the_same_motion_even_if_the_player_clicks_twice() {
    let mut optic = Optics::default();
    let mut keys = Keys::from([IrisLeaf]);
    let d = Device {
        prompt: "prompt.lowdisc",
        needs: Some(IrisLeaf),
        sets: Some(LowerPrism),
    };
    let mut events = Vec::new();
    optic.operate(d, E, &mut keys, &mut events);
    optic.tick(TRAVEL * 0.5, &mut events);
    let p = optic.pose();
    assert!((p.stops[0] - 0.5).abs() < 1e-5);
    let n = rotation(0, p.stops[0]) * -Z;
    let ray = reflect(0, n);
    for stop in [0, 1] {
        assert!(ray.dot(outgoing(0, stop)) < 0.999);
    }
    optic.operate(d, E, &mut keys, &mut events);
    assert_eq!(optic.pose().stops[0], p.stops[0]);
    optic.tick(TRAVEL, &mut events);
    assert_eq!(optic.pose().stops[0], 2.);
    assert_eq!(turn(7., 0, 8., 0.5), 7.5);
}

#[test]
fn the_outer_cords_can_be_pulled_in_either_order_then_reloaded() {
    for order in [[0, 2], [2, 0]] {
        let mut state = Optics::default();
        let mut flags = Keys::from([TransitStep]);
        let mut ev = Vec::new();
        let winch = Device {
            prompt: "prompt.netleaf",
            needs: Some(TransitStep),
            sets: Some(CloudScreen),
        };
        for i in [1, 1, order[0]] {
            assert!(!state.operate(winch, ridge::HANDS[i], &mut flags, &mut ev));
        }
        assert!(!flags.contains(&CloudScreen));
        assert!(state.operate(winch, ridge::HANDS[order[1]], &mut flags, &mut ev));
        let mut back = Optics::default();
        back.restore(&flags);
        assert_eq!((back.shutters, back.levers), (state.shutters, state.levers));
        assert!(!back.operate(winch, ridge::HANDS[1], &mut flags, &mut ev));
        assert_eq!(back.shutters, 5);
        assert_eq!(objective(&flags), "objective.orrery");
    }
}

#[test]
fn inscriptions_are_optional_and_the_sundial_has_two_independent_exits() {
    use crate::world::{World, physics::Physics};
    let mut ph = Physics::new();
    let mut w = World::from_level(crate::world::level::build(Chapter::Orrery), &mut ph);
    assert!(
        !w.level
            .triggers
            .iter()
            .any(|t| matches!(t.act, Action::Hint(_)))
    );
    let mut events = Vec::new();
    let notes: Vec<_> = w
        .usables
        .iter()
        .filter_map(|u| match u.kind {
            UseKind::Inscription(key) => Some((u.id, key)),
            _ => None,
        })
        .collect();
    assert_eq!(notes.len(), 3);
    for (id, key) in notes {
        for _ in 0..2 {
            events.clear();
            w.use_item(id, &mut events);
            assert!(events.iter().any(|e| matches!(e,Event::Hint(k) if *k==key)));
        }
    }
    assert!(w.deeds().is_empty());
    let mut flags = vec![
        TransitStep,
        CloudScreen,
        MirrorDrain,
        CrescentRail,
        MoonAligned,
        IrisLeaf,
        LowerPrism,
    ];
    let deck = |ph: &Physics, p: Vec3| ph.ray(p + Y, -Y, 1.5).is_some();
    for open in [false, true] {
        if open {
            flags.push(BeamReady);
        }
        w.restore_deeds(8, &flags, &mut ph);
        ph.step(1. / 60.);
        for at in [vec3(-52., 41., 78.), vec3(-70., 41., 84.)] {
            assert_eq!(deck(&ph, at), open, "bridge {at}");
        }
        let lock = w
            .usables
            .iter()
            .find(|u| u.pos.distance(ridge::CATCH) < 0.1)
            .unwrap();
        assert_eq!(lock.enabled, !open);
    }
}

#[test]
fn saves_from_before_the_treasury_can_finish() {
    for (had, has) in [
        (vec![BirdAligned], vec![BirdAligned]),
        // Took the relic from its mount and has not beaten the bird: it lies in the treasury again.
        (vec![BirdAligned, Astrolabe], vec![BirdAligned, DawnLens]),
        // Beat it: everything is open and the relic is hers.
        (vec![Astrolabe, SimurghFallen], vec![Astrolabe, SimurghFallen, DawnLens, VaultOpen]),
        // Left while the bird was still bowing.
        (vec![DawnLens, SimurghFallen], vec![SimurghFallen, DawnLens, VaultOpen]),
    ] {
        let mut flags: Keys = had.into_iter().collect();
        settle(&mut flags);
        assert_eq!(flags, has.into_iter().collect());
        let before = flags.clone();
        settle(&mut flags);
        assert_eq!(flags, before);
    }
}

/// The lens, the bird, the relic, the way home: each waits for the one before, and the walls say so too.
#[test]
fn the_end_has_one_order_and_nobody_gets_around_it() {
    use crate::world::{World, physics::Physics};
    let mut ph = Physics::new();
    let mut w = World::from_level(crate::world::level::build(Chapter::Orrery), &mut ph);
    const DT: f32 = 1. / 60.;
    let find = |w: &World, what: fn(&UseKind) -> bool| w.usables.iter().find(|u| what(&u.kind)).map(|u| (u.id, u.pos, u.enabled)).unwrap();
    let lens = |w: &World| find(w, |k| matches!(k, UseKind::Device(d) if d.prompt == "prompt.dawnlens"));
    let chest = |w: &World| find(w, |k| *k == UseKind::Chest);
    let bird = |w: &World| find(w, |k| matches!(k, UseKind::Device(d) if d.prompt == "prompt.sky_depart"));
    // Walls across the gate, the grate and the gap in the bridge.
    let shut = |ph: &Physics| {
        let g = dawn::gate();
        let gate = (-3..=3).all(|k| ph.ray(g + vec3(-1.5, 1., k as f32 * 0.5), X, 3.).is_some());
        let south = treasury::HALL - Z * 5.;
        let grate = (-5..=5).all(|k| ph.ray(south + vec3(k as f32 * 0.48, 1., 0.), -Z, 3.).is_some());
        let gap = ph.ray(vec3(treasury::HALL.x, H.y + 1., 67.3), -Y, 2.).is_none();
        [gate, grate, gap]
    };
    let here = treasury::HALL;
    let run = |w: &mut World, ph: &mut Physics, seconds: f32| {
        let mut ev = vec![];
        for _ in 0..(seconds / DT) as u32 {
            w.update(DT, ph, here, 0, &mut ev);
            ph.step(DT);
        }
        ev
    };
    let all: Vec<_> = Flag::ALL.into_iter().filter(|f| (TransitStep..=BirdAligned).contains(f) || (PilgrimGate..=GaleVane).contains(f)).collect();
    w.restore_deeds(13, &all, &mut ph);
    run(&mut w, &mut ph, 0.1);
    assert_eq!((lens(&w).2, chest(&w).2, bird(&w).2), (true, false, false));
    assert_eq!(shut(&ph), [true; 3]);
    // Wrong ends do nothing.
    w.use_item(chest(&w).0, &mut vec![]);
    w.use_item(bird(&w).0, &mut vec![]);
    assert!(!w.achieved(Astrolabe) && !w.cutaway());

    w.use_item(lens(&w).0, &mut vec![]);
    assert!(w.achieved(DawnLens));
    run(&mut w, &mut ph, 0.2);
    assert!(w.cutaway(), "she looks where the light goes");
    run(&mut w, &mut ph, 9.);
    assert!(!w.cutaway() && !w.achieved(VaultOpen) && !chest(&w).2 && shut(&ph) == [true; 3], "the storm keeps it shut");
    assert_eq!(objective(&w.state.flags), "objective.orrery_simurgh");

    w.state.flags.insert(SimurghFallen);
    run(&mut w, &mut ph, 12.);
    assert!(w.achieved(VaultOpen) && chest(&w).2 && !bird(&w).2 && !w.cutaway());
    assert_eq!(shut(&ph), [false, true, true]);
    assert_eq!(objective(&w.state.flags), "objective.orrery_dawn");

    w.use_item(chest(&w).0, &mut vec![]);
    assert!(w.achieved(Astrolabe) && !chest(&w).2);
    run(&mut w, &mut ph, 1.);
    assert!(w.cutaway() && !w.achieved(SkyOpen));
    run(&mut w, &mut ph, 4.5);
    assert!(w.cutaway() && w.achieved(SkyOpen), "she sees the way home open");
    run(&mut w, &mut ph, 3.);
    assert!(w.achieved(SkyOpen) && bird(&w).2 && !w.cutaway());
    assert_eq!(shut(&ph), [false; 3]);
    assert_eq!(objective(&w.state.flags), "objective.orrery_leave");

    // Whoever leaves in the middle of a moment finds it done.
    let mut left: Vec<_> = all.clone();
    left.extend([DawnLens, SimurghFallen, VaultOpen, Astrolabe]);
    w.restore_deeds(18, &left, &mut ph);
    assert!(w.achieved(SkyOpen));
    run(&mut w, &mut ph, 2.);
    assert!(bird(&w).2 && !w.cutaway() && shut(&ph) == [false; 3]);
}
