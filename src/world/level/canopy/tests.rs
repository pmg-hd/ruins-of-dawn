use super::*;
use feeder::{BALANCED, NOTES, index, turn, wind};
use std::collections::VecDeque;

#[test]
fn a_saved_pickup_still_names_the_same_sun_or_supply() {
    let level = crate::world::level::build(Chapter::Canopy);
    let original = [
        (Pickup::Secret, forest::MILL_SUN + Y * 0.67),
        (Pickup::Secret, forest::VIOLET_SUN + Y * 0.67),
        (Pickup::Medkit, K - Z * 4. + Y * 0.55),
    ];
    for (id, expected) in original.into_iter().enumerate() {
        let item = &level.items[id];
        assert_eq!((item.kind, item.pos), expected, "Run::taken[{id}]");
    }
}

/// All dials and transfer handles are reversible, or have a way to
/// recover. A player should never have to reload to reset a feeder.
fn closing<const N: usize>(
    initial: [u8; N],
    complete: impl Fn([u8; N]) -> bool,
    tap: impl Fn(&mut [u8; N], usize),
) -> (usize, usize) {
    let mut seen = BTreeSet::from([initial]);
    let mut queue = VecDeque::from([(initial, 0)]);
    let mut shortest = None;
    let mut won = BTreeSet::new();
    while let Some((p, t)) = queue.pop_front() {
        if complete(p) {
            shortest.get_or_insert(t);
            won.insert(p);
            continue;
        }
        for i in 0..3 {
            let mut q = p;
            tap(&mut q, i);
            if seen.insert(q) {
                queue.push_back((q, t + 1));
            }
        }
    }
    loop {
        let n = won.len();
        for &p in &seen {
            if (0..3).any(|i| {
                let mut q = p;
                tap(&mut q, i);
                won.contains(&q)
            }) {
                won.insert(p);
            }
        }
        if won.len() == n {
            break;
        }
    }
    assert_eq!(seen, won, "unrecoverable valve positions");
    (won.len(), shortest.expect("no solution"))
}

#[test]
fn six_turns_reach_the_marks_from_every_distribution() {
    let r = Rain::default();
    assert_eq!(
        closing(
            r.loads,
            |q| q == BALANCED,
            |q, i| {
                let pulled = wind(q, i);
                assert_eq!(q.iter().sum::<u8>(), 6);
                assert!(pulled || q[i] == 0);
            }
        ),
        (28, 5)
    );
    for i in 0..3 {
        assert_eq!(index((i as f32 - 1.) * 3.32), i);
    }
}
#[test]
fn a_turn_at_the_lower_winch_moves_the_same_rope_as_the_upper_gauge() {
    let mut r = Rain::default();
    let control = Device {
        prompt: "prompt.rain_wind",
        needs: Some(Weir),
        sets: Some(Tension),
    };
    let mut flags = BTreeSet::new();
    let mut ev = Vec::new();
    assert!(!r.operate(control, tackle::WINCH, &mut flags, &mut ev));
    assert_eq!(r.loads, [5, 1, 0]);
    flags.insert(Weir);
    let other = C - X * 4.15;
    for (step, (point, expected)) in [
        (tackle::WINCH, [4, 2, 0]),
        (tackle::WINCH, [3, 3, 0]),
        (tackle::WINCH, [2, 4, 0]),
        (other, [2, 3, 1]),
        (other, [2, 2, 2]),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(r.operate(control, point, &mut flags, &mut ev), step == 4);
        assert_eq!(r.loads, expected);
        r.tick(0.861, point, &flags, &mut ev);
        assert_eq!(r.knots, expected.map(f32::from));
    }
    assert!(flags.contains(&Tension));
    assert!(!r.operate(control, tackle::WINCH, &mut flags, &mut ev));
    assert_eq!(r.loads, BALANCED);
    let mut saved = Rain::default();
    saved.restore(&flags);
    assert_eq!(saved.knots, r.knots);
}

#[test]
fn all_sixty_four_channel_positions_drain() {
    assert_eq!(
        closing(Rain::default().turns, |q| q == [0; 3], turn),
        (64, 7)
    );
}
#[test]
fn the_float_requires_six_valve_operations() {
    let (_, n) = closing(
        [0, 0],
        |q| q[0] == 4,
        |q, i| {
            measures::valve(q, i);
            assert!(q[0] <= 5 && q[1] <= 3);
        },
    );
    assert_eq!(n, 6);
}
#[test]
fn a_missed_beat_replays_the_pattern_but_does_not_advance() {
    let mut r = Rain::default();
    let mut f = BTreeSet::from([Perch]);
    let drum = Device {
        prompt: "prompt.rain_strike",
        needs: Some(Perch),
        sets: Some(Beat),
    };
    let tap = |r: &mut Rain, f: &mut BTreeSet<Flag>, i: usize| {
        r.operate(drum, O + X * (i as f32 - 1.) * 3.32, f, &mut Vec::new())
    };
    assert!(!tap(&mut r, &mut f, NOTES[0]));
    assert!(!tap(&mut r, &mut f, NOTES[2]));
    assert!(r.demo.is_some() && r.struck == 0);
    assert!(!f.contains(&Beat));
    for (j, note) in NOTES.into_iter().enumerate() {
        assert_eq!(tap(&mut r, &mut f, note), j + 1 == NOTES.len());
    }
    assert!(f.contains(&Beat));
    assert!(!tap(&mut r, &mut f, 0));
}
#[test]
fn checkpoints_restore_only_latched_repairs() {
    let mut r = Rain::default();
    for n in 0..16 {
        let f: BTreeSet<_> = [Tension, ForkSet, Reed, Beat]
            .into_iter()
            .enumerate()
            .filter_map(|(i, k)| (n & (1 << i) != 0).then_some(k))
            .collect();
        r.restore(&f);
        r.tick(1. / 60., B, &f, &mut Vec::new());
        assert_eq!(r.knots == [2.; 3], f.contains(&Tension));
        assert_eq!(r.angles == [0.; 3], f.contains(&ForkSet));
        assert_eq!(r.depth == [4., 3.], f.contains(&Reed));
        assert_eq!(r.struck == NOTES.len(), f.contains(&Beat));
    }
}
#[test]
fn the_seed_needs_to_be_planted_and_the_crown_only_fires_once() {
    let mut r = Rain::default();
    let mut ev = Vec::new();
    let mut f = BTreeSet::new();
    let plant = Device {
        prompt: "prompt.rain_bloom",
        needs: Some(BronzeSeed),
        sets: None,
    };
    r.operate(plant, FLOWER, &mut f, &mut ev);
    assert!(!r.looking());
    f.insert(BronzeSeed);
    r.operate(plant, FLOWER, &mut f, &mut ev);
    r.tick(2., FLOWER, &f, &mut ev);
    r.operate(plant, FLOWER, &mut f, &mut ev);
    assert!(r.passage().unwrap().transform_point3(Vec3::ZERO).y > 0.);
    r.tick(6., FLOWER, &f, &mut ev);
    assert!(r.looking());
    assert!(!ev.iter().any(|e| matches!(e, Event::RelicTaken)));
    for _ in 0..3 {
        r.tick(3., FLOWER, &f, &mut ev);
    }
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
    assert!(r.passage().is_none());
}

#[test]
fn a_full_turn_restores_the_flow_direction() {
    let mut r = Rain::default();
    let f = BTreeSet::new();
    for first in 0..4 {
        for i in 0..3 {
            r.angles = [first as f32; 3];
            r.turns = [first; 3];
            // One real pull exercises the same interpolation in both directions.
            let at = E + X * (i as f32 - 1.) * 3.32;
            let mut keys = f.clone();
            let mut ev = vec![];
            r.operate(
                Device {
                    prompt: "prompt.rain_channel",
                    needs: None,
                    sets: Some(ForkSet),
                },
                at,
                &mut keys,
                &mut ev,
            );
            for _ in 0..37 {
                r.tick(1. / 60., at, &keys, &mut ev);
            }
            assert_eq!(r.angles, r.turns.map(f32::from));
        }
    }
}
