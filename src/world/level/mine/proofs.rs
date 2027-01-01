use super::*;
use codes::*;
use std::collections::{HashSet, VecDeque};
fn press(t: &mut Traffic, f: &mut Keys, h: Vec3, k: Flag, i: usize) -> bool {
    let d = Device {
        prompt: "prompt.mine_ticket",
        needs: None,
        sets: Some(k),
    };
    t.use_control(d, works::handle(h, i), f, &mut vec![])
}
#[test]
fn weighings_distinguish_every_seal_even_without_colour() {
    let marks: HashSet<_> = (0..5).map(|i| (PAIRS[1][i], PAIRS[2][i])).collect();
    assert_eq!(marks.len(), 5);
    for r in &PAIRS[1..] {
        assert_eq!(r.iter().sum::<i8>(), 0);
    }
    let (mut t, mut f) = (Traffic::default(), Keys::new());
    for _ in 0..3 {
        press(&mut t, &mut f, J, TipBridge, 1);
    }
    press(&mut t, &mut f, J, TipBridge, 0);
    assert!(!press(&mut t, &mut f, J, TipBridge, 2));
    t.restore(&mut f);
    press(&mut t, &mut f, J, TipBridge, 0);
    assert_eq!(t.works.tilt, 1.);
    t.tick(1., &mut f, &mut vec![]);
    assert_eq!(t.works.tilt, 0.);
    assert!(press(&mut t, &mut f, J, TipBridge, 2));
    assert!(f.contains(&TipBridge));
}
#[test]
fn the_lamp_has_one_key_and_no_dead_permutations() {
    let mut seen = HashSet::from([INITIAL]);
    let mut queue = VecDeque::from([(INITIAL, 0)]);
    let mut found = None;
    while let Some((row, d)) = queue.pop_front() {
        assert_eq!(unpack(rank(&row), INITIAL), row);
        if row == KEY {
            found = Some(d);
        }
        for i in 0..3 {
            let next = change(row, i);
            if seen.insert(next) {
                queue.push_back((next, d + 1));
            }
        }
    }
    assert_eq!(found, Some(6));
    assert_eq!(seen.len(), 120);
    let (mut t, mut f) = (Traffic::default(), Keys::new());
    for i in [0, 1, 2, 0, 0, 2] {
        t.restore(&mut f);
        assert!(press(&mut t, &mut f, K, LampGrate, i));
    }
    assert!(f.contains(&LampGrate));
}
#[test]
fn each_shunt_is_reversible_and_all_orders_reload() {
    let mut seen = HashSet::from([MIXED]);
    let mut q = VecDeque::from([(MIXED, 0)]);
    let mut solved = None;
    while let Some((a, n)) = q.pop_front() {
        if a == COUPLED {
            solved = Some(n);
        }
        assert_eq!(Sidings::decode(a.encode()), a);
        for from in 0..3 {
            for to in 0..3 {
                if let Some((b, id)) = a.transfer(from, to) {
                    assert_eq!(b.transfer(to, from), Some((a, id)));
                    assert_eq!(b.slot(id), (to, b.lengths[to] - 1));
                    if seen.insert(b) {
                        q.push_back((b, n + 1));
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 216);
    assert_eq!(solved, Some(11));
}
#[test]
fn shunter_never_duplicates_a_wagon_in_transit_or_after_recall() {
    let (mut t, mut f) = (Traffic::default(), Keys::new());
    assert!(!press(&mut t, &mut f, L, Ratchet, 1));
    for i in [
        0, 1, 0, 2, 1, 2, 0, 1, 0, 1, 2, 0, 1, 2, 1, 0, 2, 1, 2, 0, 1, 0,
    ]
    .chunks_exact(2)
    {
        assert!(!press(&mut t, &mut f, L, Ratchet, i[0]));
        assert!(press(&mut t, &mut f, L, Ratchet, i[1]));
        assert!(t.works.shift.is_some());
        assert!(!press(&mut t, &mut f, L, Ratchet, 0));
        let row = t.works.cut;
        t.restore(&mut f);
        assert_eq!(t.works.cut, row);
        assert_eq!(t.works.shift, None);
    }
    assert!(f.contains(&Ratchet));
}
#[test]
fn any_operating_pressure_can_reach_the_next_detent_without_a_restart() {
    for n in 0..3 {
        for start in 0..=10 {
            let mut queue = vec![(start, n)];
            let mut seen = HashSet::new();
            while let Some((p, slot)) = queue.pop() {
                if !seen.insert((p, slot)) || slot == 3 {
                    continue;
                }
                for lever in 0..3 {
                    if let Some(next) = pump(p, slot, lever) {
                        queue.push(next);
                    }
                }
            }
            assert!(seen.contains(&(9, 3)));
        }
    }
    let (mut t, mut f) = (Traffic::default(), Keys::new());
    assert!(!press(&mut t, &mut f, O, SafetyCatch, 1));
    for i in [0, 2, 0, 1, 1, 0, 0, 0] {
        assert!(press(&mut t, &mut f, O, SafetyCatch, i));
        t.restore(&mut f);
    }
    assert!(f.contains(&SafetyCatch));
}
#[test]
fn false_signal_repeats_a_possible_prefix_and_the_train_only_leaves_once() {
    let (mut t, mut f) = (Traffic::default(), Keys::new());
    for i in [1, 0, 1] {
        press(&mut t, &mut f, M, InspectMirror, i);
    }
    t.restore(&mut f);
    assert_eq!(t.works.pedal, 1);
    for i in &ORDER[1..] {
        press(&mut t, &mut f, M, InspectMirror, *i);
    }
    assert!(f.contains(&InspectMirror));
    let d = Device {
        sets: None,
        needs: Some(CopperStamp),
        prompt: "prompt.mine_depart",
    };
    assert!(!t.enabled(d, &f));
    f.insert(CopperStamp);
    let mut events = vec![];
    t.use_control(d, H, &mut f, &mut events);
    assert!(t.passage().is_some());
    assert!(!t.enabled(d, &f));
    for _ in 0..1000 {
        t.tick(1. / 60., &mut f, &mut events);
    }
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::RelicTaken))
            .count(),
        1
    );
    assert_eq!(t.passage(), None);
}
