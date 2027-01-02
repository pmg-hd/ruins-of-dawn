use super::*;
use choir::*;

#[test]
fn both_sides_survive_each_detent_and_there_is_one_ribbon_solution() {
    let mut win = Vec::new();
    for mask in 0u8..64 {
        let made = (0..6).filter(|i| mask & (1 << i) != 0).fold(0, toggle);
        if made == SILK_PATTERN {
            win.push(mask);
        }
    }
    assert_eq!(win, [23]);
    let mut flags = BTreeSet::new();
    let mut ev = vec![];
    let mut c = Choir::default();
    for (at, key, taps) in [
        (L, Cloth, &[0, 1, 2, 4][..]),
        (K, Stove, &[0, 0, 0, 1, 1, 2, 2, 2, 3, 3][..]),
    ] {
        for (j, i) in taps.iter().enumerate() {
            let at = if key == Stove && matches!(*i, 1 | 2) {
                kiln::valve(*i as usize)
            } else {
                at + Z * 4.2 + X * ((*i as f32 - if key == Cloth { 2.5 } else { 1.5 }) * 3.12)
            };
            let d = Device {
                prompt: "",
                needs: None,
                sets: Some(key),
            };
            assert!(c.operate(d, at, &mut flags, &mut ev));
            let before = (c.silk, c.elbow);
            c.restore(&flags);
            assert_eq!(before, (c.silk, c.elbow));
            assert_eq!(flags.contains(&key), j + 1 == taps.len());
        }
    }
    assert!(!flags.contains(&Thaw));
}
#[test]
fn every_clapper_order_is_restored_and_can_be_sorted() {
    let mut visited = BTreeSet::new();
    for i in 0..24 {
        let bells = unrank(i);
        assert_eq!(rank(bells), i);
        assert!(visited.insert(bells));
        let mut c = Choir::default();
        c.bells = bells;
        let mut keys = BTreeSet::from([WindDrive]);
        let mut count = 0;
        while let Some(j) = c.bells.windows(2).position(|p| p[0] > p[1]) {
            let d = Device {
                prompt: "",
                needs: Some(WindDrive),
                sets: Some(BellStop),
            };
            assert!(c.operate(d, O + X * (j as f32 - 1.) * 3.12, &mut keys, &mut vec![]));
            let expected = c.bells;
            c.restore(&keys);
            assert_eq!(expected, c.bells);
            count += 1;
            assert!(count <= 6);
        }
        assert_eq!(c.bells, [0, 1, 2, 3]);
        if i == 0 {
            assert_eq!(count, 5);
        }
    }
}
#[test]
fn both_pressure_marks_take_seven_strokes_and_each_survives_a_reload() {
    let mut states = BTreeSet::from([PLATES]);
    for i in 0..7 {
        assert!(!states.contains(&MARKS), "solved at {i}");
        let mut next = states.clone();
        for v in states {
            for action in 0..2 {
                if let Some(q) = pump(v, action) {
                    next.insert(q);
                }
            }
        }
        states = next;
    }
    assert!(states.contains(&MARKS));
    let mut c = Choir::default();
    let mut f = BTreeSet::from([Trap, Flue]);
    let mut ev = vec![];
    for d in [-1., 1., -1., 1., 1., -1., 1.] {
        let at = E + X * 3.12 * d;
        let dev = Device {
            prompt: "",
            needs: Some(Trap),
            sets: Some(if d < 0. { LowBaffle } else { HighBaffle }),
        };
        assert!(c.operate(dev, at, &mut f, &mut ev));
        let target = c.gauge;
        c.restore(&f);
        assert_eq!(target, c.gauge);
    }
    assert_eq!(c.gauge, MARKS);
    assert!(f.contains(&LowBaffle) && f.contains(&HighBaffle));
}
#[test]
fn the_bell_cannot_award_the_pass_twice() {
    let mut c = Choir::default();
    let mut f = BTreeSet::from([EngravedChime]);
    let mut ev = vec![];
    let d = Device {
        prompt: "",
        needs: Some(EngravedChime),
        sets: None,
    };
    for _ in 0..2 {
        c.operate(d, H, &mut f, &mut ev);
        for _ in 0..925 {
            c.tick(1. / 60., H, &f, &mut ev);
        }
    }
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
}

#[test]
fn two_live_feeders_are_required_and_bleeding_never_loses_one() {
    let mut c = Choir::default();
    let mut f = BTreeSet::from([Heat, Vent, Trap, Cloth, Stove]);
    let mut ev = Vec::new();
    let action = Device {
        prompt: "",
        needs: Some(Trap),
        sets: Some(LowBaffle),
    };
    let hot = E - X * 3.12;
    assert!(!c.operate(action, hot, &mut f, &mut ev));
    assert_eq!(c.gauge, PLATES);
    f.insert(Flue);
    for _ in 0..2 {
        assert!(c.operate(action, hot, &mut f, &mut ev));
    }
    let saved = f.clone();
    assert_eq!(c.gauge, [8, 1]);
    assert!(!c.operate(action, hot, &mut f, &mut ev));
    assert!(c.jammed());
    assert_eq!(f, saved);
    assert!(c.operate(action, E, &mut f, &mut ev));
    c.restore(&f);
    assert_eq!(c.gauge, PLATES);
    assert_eq!(c.elbow, HEARTH);
    assert_eq!(c.silk, SILK_PATTERN);
    assert_eq!(c.cap, 1.);
    assert!(!f.contains(&Thaw));
    c.tick(1. / 60., E, &f, &mut ev);
    assert!(c.rotor > 0.);
}

#[test]
fn a_summit_reload_recalls_the_empty_car_and_a_passenger_can_disembark() {
    let mut c = Choir::default();
    let f = BTreeSet::from([Thaw, WindDrive, BellStop, EngravedChime]);
    c.restore(&f);
    let mut ev = Vec::new();
    let mut wait = |c: &mut Choir, n, p| {
        for _ in 0..n {
            c.tick(1. / 60., p, &f, &mut ev);
        }
    };
    wait(&mut c, 555, vec3(52.29, 55., 174.));
    let high = c.drum;
    assert!(high > 9.9);
    wait(&mut c, 27, vec3(48.2, 55., 174.));
    assert_eq!(high, c.drum);
    // The returning passenger stays on the car. Leaving the actor
    // at the far station for the entire descent would clear the
    // treadle latch and simulate a second boarding from below.
    for _ in 0..556 {
        let p = c.cable.at();
        wait(&mut c, 1, p);
    }
    assert_eq!(c.drum, 0.);
    wait(&mut c, 150, vec3(16.8, 47., 174.));
    assert_eq!(c.drum, 0.);
    assert_eq!(c.bells, [0, 1, 2, 3]);
    assert_eq!(c.gauge, MARKS);
    assert_eq!(objective(&f), "objective.pass_call");
}

#[test]
fn gusts_reach_only_the_exposed_walk() {
    let p = vec3(64., 21., 28.);
    assert!(wind(p, 1.2).x > 10.);
    assert_eq!(wind(p, 4.), Vec3::ZERO);
    assert_eq!(wind(p - X * 7.24, 1.2), Vec3::ZERO);
    assert_eq!(wind(p + Z * 7., 1.2), Vec3::ZERO);
}
