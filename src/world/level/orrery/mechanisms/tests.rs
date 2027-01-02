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
fn a_flight_requires_bird_and_relic_survives_input_and_finishes_exactly_once() {
    let mut optics = Optics::default();
    let mut keys = Keys::new();
    let mut events = Vec::new();
    let takeoff = Device {
        prompt: "prompt.sky_depart",
        needs: Some(Astrolabe),
        sets: None,
    };
    for held in [vec![], vec![Astrolabe], vec![SimurghFallen]] {
        keys = held.into_iter().collect();
        optics.operate(takeoff, H, &mut keys, &mut events);
        assert!(optics.passage().is_none() && events.is_empty());
    }
    keys.insert(Astrolabe);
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

/// The relic waits behind the bird. Runs saved while it still came first keep it, and only have the fight left to do.
#[test]
fn the_bird_falls_before_the_relic_and_old_runs_keep_theirs() {
    use crate::world::{World, physics::Physics};
    let mut ph = Physics::new();
    let mut w = World::from_level(crate::world::level::build(Chapter::Orrery), &mut ph);
    let solved: Vec<_> = Flag::of(Chapter::Orrery).filter(|f| *f >= TransitStep && *f <= BirdAligned).collect();
    let usable = |w: &World, prompt: &str| {
        let mut found = w.usables.iter().filter(|u| matches!(u.kind, UseKind::Device(d) if d.prompt == prompt));
        let u = found.next().unwrap();
        assert!(found.next().is_none());
        (u.id, u.enabled)
    };
    let away = vec3(104., 66., 50.);
    let mut ev = vec![];
    for (extra, goal, relic, flight) in [
        (vec![], "objective.orrery_dawn", false, false),
        (vec![Astrolabe], "objective.orrery_simurgh", false, false),
        (vec![SimurghFallen], "objective.orrery_dawn", true, false),
        (vec![SimurghFallen, Astrolabe], "objective.orrery_leave", false, true),
    ] {
        for checkpoint in [13, 18] {
            w.restore_deeds(checkpoint, &[solved.clone(), extra.clone()].concat(), &mut ph);
            w.update(1. / 60., &mut ph, away, 0, &mut ev);
            assert_eq!((w.objective, usable(&w, "prompt.collect").1, usable(&w, "prompt.sky_depart").1), (goal, relic, flight), "{extra:?}");
            assert_eq!(w.fights(true).contains(&243), extra.contains(&SimurghFallen));
            // Either way up to the nest is open: nobody is left without the fight.
            ph.step(1. / 60.);
            assert!(ph.ray(H + Z * 9. + Y, Z, 4.).is_none());
        }
    }
    // Fresh: it comes down after the fall, not before, and is saved when it is taken.
    w.restore_deeds(18, &[solved, vec![SimurghFallen]].concat(), &mut ph);
    w.state.optics.lowered = 0.;
    let (id, mut secs) = (usable(&w, "prompt.collect").0, 0.);
    loop {
        w.update(1. / 60., &mut ph, arena::NEST, 0, &mut ev);
        if usable(&w, "prompt.collect").1 {
            break;
        }
        secs += 1. / 60.;
        assert!(secs < 5.);
    }
    assert!(secs > 3.);
    ev.clear();
    w.use_item(id, &mut ev);
    assert!(w.deeds().contains(&Astrolabe) && ev.iter().any(|e| matches!(e, Event::Progress(18))));
    w.update(1. / 60., &mut ph, away, 0, &mut ev);
    assert!(!usable(&w, "prompt.collect").1 && usable(&w, "prompt.sky_depart").1);
}
