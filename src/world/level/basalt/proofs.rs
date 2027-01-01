use super::*;
use design::*;
#[test]
fn one_setting_locks_the_trip_hammer() {
    let solved: Vec<_> = (0u8..64).filter(|&v| moment(v) == [0, 0]).collect();
    assert_eq!(solved, [yoke(&Keys::from([HammerLock]))]);
}

// A short solution from the start alone would miss an irreversible
// pour and a locked hand return. Explore every move in both directions.
fn visit<T: Copy + Eq + std::hash::Hash>(
    start: T,
    step: impl Fn(T) -> Vec<T>,
) -> std::collections::HashMap<T, usize> {
    let mut seen = std::collections::HashMap::from([(start, 0)]);
    let mut work = std::collections::VecDeque::from([start]);
    while let Some(v) = work.pop_front() {
        let next = seen[&v] + 1;
        for w in step(v) {
            if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(w) {
                e.insert(next);
                work.push_back(w);
            }
        }
    }
    seen
}
#[test]
fn no_hose_can_waste_brine_or_strand_a_save() {
    for (i, [a, _, _]) in CAPACITY.into_iter().enumerate() {
        let moves = |p: Pans| -> Vec<Pans> {
            (0..3)
                .flat_map(|src| (0..3).map(move |dst| p.transfer(i, src, dst)))
                .collect()
        };
        let all = visit(Pans([a, 0, 0]), moves);
        let goal = Pans([a / 2, a / 2, 0]);
        assert_eq!(all[&goal], [7, 9][i]);
        for &p in all.keys() {
            assert_eq!(p.0.iter().sum::<u8>(), a);
            let mut saved = Keys::new();
            p.store(i, &mut saved);
            assert_eq!(Pans::read(i, &saved), p);
            assert!(visit(p, moves).contains_key(&goal));
        }
    }
}
#[test]
fn both_stencils_and_every_angle_of_the_guide_have_a_way_home() {
    for i in 0..2 {
        let variants = 1u8 << MASKS[i].len();
        let mut seen = BTreeSet::new();
        for mask in 0..variants {
            let mut saved = Keys::new();
            save(&mut saved, MASKS[i], mask);
            let v = shutters(i, &saved);
            assert_eq!(v, mask);
            assert!(seen.insert(screen(i, v)));
            assert_eq!(screen(i, v) == TARGET[i], mask == ANSWER[i]);
            for j in 0..MASKS[i].len() {
                assert_eq!(screen(i, v ^ (1 << j)) ^ screen(i, v), CUTS[i][j]);
            }
        }
    }
    for v in 0..=255 {
        let mut n = v;
        for j in 0..4 {
            for _ in 0..3 {
                if notch(n, j) != BENDS[j] {
                    n = click(n, j);
                }
            }
        }
        assert_eq!(connected(n), 4);
        assert_eq!(n, crooks(&Keys::from([RibSocket])));
    }
}
#[test]
fn the_brake_needs_seven_transfers_and_releases_from_every_position() {
    let moves = |s: Governor| -> Vec<Governor> {
        (0..3)
            .flat_map(|a| (0..3).filter_map(move |b| s.shift(a, b)))
            .collect()
    };
    let rates = visit(Governor(26), moves);
    assert_eq!(rates.len(), 27);
    assert_eq!(rates[&Governor(0)], 7);
    for &state in rates.keys() {
        let mut f = Keys::new();
        save(&mut f, &DISCS, state.0);
        assert_eq!(Governor::read(&f), state);
        for q in moves(state) {
            assert!(moves(q).contains(&state));
        }
    }
}

fn control(prompt: &'static str) -> Device {
    Device {
        prompt,
        needs: Some(RibSocket),
        sets: Some(if prompt == "prompt.spout" {
            MiddleSpout
        } else {
            GlassCast
        }),
    }
}
#[test]
fn the_six_pouring_orders_survive_a_bad_quench_and_a_partial_reload() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 1, 0],
        [2, 0, 1],
    ] {
        let mut k = Kiln::default();
        let mut f = Keys::from([RibSocket, HeaderTank]);
        let mut ev = vec![];
        let (start, stop, grind, select) = (
            control("prompt.pourglass"),
            control("prompt.quench"),
            control("prompt.recycle"),
            control("prompt.spout"),
        );
        for (n, die) in order.into_iter().enumerate() {
            for _ in 0..3 {
                if bed(&f) != die {
                    assert!(k.operate(select, E, &mut f, &mut ev))
                }
            }
            assert_eq!(bed(&f), die);
            k.operate(start, E, &mut f, &mut ev);
            k.tick(0.83, 0.83, E, &f, &mut ev);
            assert!(!k.operate(stop, E, &mut f, &mut ev));
            assert!(k.ready(grind, &f) && !k.ready(start, &f) && !k.ready(select, &f));
            k.operate(grind, E, &mut f, &mut ev);
            k.operate(start, E, &mut f, &mut ev);
            k.reset(&f);
            assert!(!k.ready(stop, &f));
            assert_eq!(stage(&f), n);
            k.operate(start, E, &mut f, &mut ev);
            ev.clear();
            k.tick(18., PERIOD * BELLS[die] as f32 + 0.56, E, &f, &mut ev);
            assert_eq!(
                ev.iter()
                    .filter(|e| matches!(e, Event::Sfx(Sfx::Bell, _)))
                    .count(),
                BELLS[die]
            );
            assert!(k.operate(stop, E, &mut f, &mut ev));
            k.reset(&f);
            assert_eq!(stage(&f), n + 1);
            assert!(!k.ready(start, &f));
            assert_eq!(f.contains(&GlassCast), n == 2);
        }
    }
}
#[test]
fn skipping_the_flight_returns_to_the_logbook_exactly_once() {
    let d = Device {
        prompt: "prompt.ashboat",
        needs: Some(BlackLens),
        sets: None,
    };
    let mut k = Kiln::default();
    let mut f = Keys::from([BlackLens]);
    let mut ev = vec![];
    k.operate(d, H, &mut f, &mut ev);
    assert!(k.passage().is_some() && !k.ready(d, &f));
    k.tick(1.5, 1.5, H, &f, &mut ev);
    let mut input = Input::default();
    input.interact.pressed = true;
    assert!(k.steer(&input));
    for _ in 0..4 {
        k.tick(1.7, 0.016, H, &f, &mut ev);
    }
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
    assert!(k.passage().is_none());
}

#[test]
fn the_lava_damages_only_at_the_molten_surface() {
    let mut kiln = Kiln::default();
    let mut ev = vec![];
    let p = landscape::BOWL + vec3(2.67, 0., -8.47);
    let f = Keys::new();
    for q in [
        B,
        E,
        K,
        C,
        PLATES[1],
        p + Y * 0.71,
        landscape::BOWL + Z * 41.,
    ] {
        kiln.tick(0.1, 0.1, q, &f, &mut ev);
        assert!(
            !ev.iter()
                .any(|item| matches!(item, Event::HurtPlayer { .. }))
        );
    }
    kiln.tick(0.1, 0.1, p, &f, &mut ev);
    assert!(
        ev.iter()
            .any(|item| matches!(item,Event::HurtPlayer{amount,..} if *amount>=1.))
    );
}
