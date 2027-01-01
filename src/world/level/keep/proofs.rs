use super::*;
use clock::operate;
use signals::*;
use std::collections::{BTreeMap, VecDeque};

#[test]
fn recalls_are_exclusive_and_a_partial_turn_reloads_docked() {
    let mut f = Keys::new();
    let mut ev = vec![];
    let start = bearing(&f);
    for k in [DeckEast, DeckWest, DeckNorth, DeckEast] {
        let d = Device {
            prompt: "",
            needs: (k == DeckNorth).then_some(BothWings),
            sets: Some(k),
        };
        if k == DeckNorth {
            assert!(!operate(d, B, &mut f, &mut ev));
            f.insert(BothWings);
        }
        assert!(operate(d, B, &mut f, &mut ev));
        let goal = bearing(&f);
        let halfway = turn(start, &f, 0.2);
        assert!(deck(turn(halfway, &f, 6.)).at.distance(deck(goal).at) < 0.001);
        assert_eq!(
            [DeckEast, DeckWest, DeckNorth]
                .iter()
                .filter(|k| f.contains(k))
                .count(),
            1
        );
    }
}

#[test]
fn a_tower_can_always_come_home_even_after_stopping_on_the_wrong_crown() {
    for (g, minimum) in GAMES.into_iter().zip([6, 14]) {
        let mut seen = BTreeMap::from([(g.start(), 0)]);
        let mut todo = VecDeque::from([g.start()]);
        while let Some(t) = todo.pop_front() {
            let n = seen[&t];
            let mut f = Keys::new();
            g.store(&mut f, t);
            assert_eq!(g.read(&f), t);
            for i in 0..4 {
                let next = g.slide(t, i);
                if let std::collections::btree_map::Entry::Vacant(e) = seen.entry(next) {
                    e.insert(n + 1);
                    todo.push_back(next);
                }
            }
        }
        assert_eq!(seen[&g.complete()], minimum);
        let mut good = BTreeSet::from([g.complete()]);
        loop {
            let before = good.len();
            for &t in seen.keys() {
                if (0..4).any(|i| good.contains(&g.slide(t, i))) {
                    good.insert(t);
                }
            }
            if before == good.len() {
                break;
            }
        }
        assert_eq!(good.len(), seen.len());
    }
}
#[test]
fn the_three_escutcheons_and_the_rose_can_be_rebuilt_from_every_detent() {
    for train in TRAINS {
        let mut good = BTreeSet::from([train.end]);
        let mut todo = VecDeque::from([train.end]);
        while let Some(v) = todo.pop_front() {
            let mut f = Keys::new();
            train.store(&mut f, v);
            assert_eq!(train.read(&f), v);
            for i in 0..train.count {
                let mut prev = v;
                for _ in 1..train.base {
                    prev = train.advance(prev, i);
                }
                assert_eq!(train.advance(prev, i), v);
                if good.insert(prev) {
                    todo.push_back(prev);
                }
            }
        }
        assert_eq!(good.len(), usize::from(train.base).pow(train.count as u32));
        let f = Keys::from([train.key]);
        assert_eq!(train.read(&f), train.end);
    }
}
#[test]
fn staccato_restarts_on_the_first_live_pin_and_the_hawk_never_jams() {
    for n in 0..SCORE.len() {
        for i in 0..3 {
            let p = strike(n, i);
            if p < SCORE.len() {
                let mut f = Keys::new();
                record(&mut f, p);
                assert_eq!(sequence(&f), p);
                assert_eq!(SCORE[p..].iter().fold(p, |v, &j| strike(v, j)), SCORE.len());
            }
        }
    }
    // Two interlocking eight-stop gears. Every position must have a
    // recovery, and lining up only the inner dial never opens the gate.
    for a in 0..8 {
        for b in 0..8 {
            let mut f = Keys::new();
            for _ in 0..a {
                wind(&mut f, 0);
            }
            for _ in 0..b {
                wind(&mut f, 1);
            }
            let mut restored = Clock::default();
            restored.restore(&f);
            assert_eq!(restored.swing, bird(&f) as f32);
            assert_eq!(restored.tide, moon(&f) as f32);
            let mut solved = false;
            for _ in a..a + (12 - a) % 8 {
                solved = wind(&mut f, 0);
            }
            for _ in b..b + (11 - b) % 8 {
                solved = wind(&mut f, 1);
            }
            if (a, b) != (4, 3) {
                assert!(solved);
            }
            assert_eq!((bird(&f), moon(&f)), (SIGHT, TIDE));
        }
    }
    let mut f = Keys::new();
    for _ in 0..5 {
        assert!(!wind(&mut f, 0));
    }
    assert_eq!(bird(&f), SIGHT);
    assert_ne!(moon(&f), TIDE);
}
#[test]
fn the_crown_requires_an_explicit_order_and_pays_out_once() {
    let mut clock = Clock::default();
    let mut f = Keys::from([IvoryRook]);
    let mut ev = vec![];
    let d = Device {
        prompt: "prompt.keep_crown",
        needs: Some(RookCrown),
        sets: None,
    };
    clock.control(d, H, 0., &mut f, &mut ev);
    assert!(!clock.looking());
    f.insert(RookCrown);
    clock.control(d, H, 0., &mut f, &mut ev);
    assert!(clock.looking());
    assert!(!clock.ready(d, &f, 0.));
    for _ in 0..1200 {
        clock.tick(1. / 60., H, &mut f, &mut ev);
    }
    assert!(!clock.looking());
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
}
