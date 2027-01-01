use super::*;
use tide::*;
fn dev(flag: Flag) -> Device {
    Device {
        prompt: "prompt.roofpipe",
        needs: None,
        sets: Some(flag),
    }
}
fn press(t: &mut Tide, keys: &mut Keys, flag: Flag, at: Vec3) -> bool {
    t.operate(dev(flag), at, keys, &mut vec![])
}
#[test]
fn closing_all_valves_does_not_drain_the_reserve() {
    let mut f = Keys::from([ReserveFeed, SchoolBell]);
    let mut t = Tide::default();
    for k in [MarketClosed, VentClosed] {
        assert!(press(&mut t, &mut f, k, F));
    }
    let mut saved = f.clone();
    t.restore(&saved);
    assert!(press(&mut t, &mut saved, ArchFeed, F));
    assert!(!saved.contains(&AirLock) && saved.contains(&ReserveFeed));
    assert!(press(&mut t, &mut saved, MarketClosed, F));
    assert!(saved.contains(&AirLock));
    assert!(!press(&mut t, &mut saved, ArchFeed, F));
}
#[test]
fn both_shoals_can_lead_and_every_legal_step_can_be_rewound() {
    let mut queue = vec![(1u16, Keys::new())];
    let mut finish = vec![];
    let mut visited = BTreeSet::new();
    while let Some((n, f)) = queue.pop() {
        let row = school(n).unwrap();
        visited.insert(row);
        if row == EXCHANGED {
            finish.push(n.ilog2());
            continue;
        }
        for i in [0, 2] {
            let mut t = Tide::default();
            t.restore(&f);
            assert_eq!(t.fish, row);
            let mut trial = f.clone();
            let ok = press(&mut t, &mut trial, JarVent, here(J, i, 3));
            assert_eq!(ok, advance(row, i == 2).is_some());
            if !ok {
                continue;
            }
            queue.push((n * 2 + u16::from(i == 2), trial.clone()));
            let mut again = Tide::default();
            again.restore(&trial);
            assert_eq!(again.fish, t.fish);
            if again.fish != EXCHANGED {
                assert!(press(&mut again, &mut trial, JarVent, here(J, 1, 3)));
                assert_eq!(again.fish, row);
            }
        }
    }
    assert_eq!(finish, [15, 15]);
    assert_eq!(visited.len(), 72);
}
#[test]
fn the_shells_echo_the_mural_and_accept_a_restart_on_the_first_note() {
    let mut f = Keys::new();
    let mut t = Tide::default();
    for i in [2, 0, 2, 0, 1] {
        assert!(press(&mut t, &mut f, SchoolBell, here(E, i, 3)));
        t.restore(&f);
    }
    assert_eq!(t.lesson, 3);
    for i in [0, 2] {
        assert!(press(&mut t, &mut f, SchoolBell, here(E, i, 3)));
    }
    assert!(f.contains(&SchoolBell));
}
#[test]
fn the_bell_cannot_move_until_the_pearl_has_reached_the_cup() {
    for mask in 0..16 {
        let mut f = Keys::new();
        let mut t = Tide::default();
        for (i, n) in [0, 1, 3, 4].into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                assert!(press(&mut t, &mut f, PearlWeight, here(G, n, 5)));
            }
        }
        t.restore(&f);
        assert!(press(&mut t, &mut f, PearlWeight, here(G, 2, 5)));
        assert!(!press(&mut t, &mut f, PearlWeight, here(G, 4, 5)));
        t.tick(BALL - 0.1, &mut f, 11, &mut vec![]);
        assert!(!f.contains(&PearlWeight));
        t.tick(0.2, &mut f, 11, &mut vec![]);
        assert_eq!(f.contains(&PearlWeight), mask == CHANNEL);
    }
}
#[test]
fn every_position_of_the_iris_has_a_solution() {
    let mut states = BTreeSet::from([SLOTS]);
    for _ in 0..9 {
        for s in states.clone() {
            for i in 0..3 {
                states.insert(shutter(s, i));
            }
        }
    }
    assert_eq!(states.len(), 64);
    let mut t = Tide::default();
    let mut f = Keys::new();
    for i in [2, 2, 2, 1, 1, 0, 0, 0] {
        assert!(press(&mut t, &mut f, BeaconLatch, here(O, i, 3)));
        t.restore(&f);
    }
    assert!(f.contains(&BeaconLatch));
}
#[test]
fn the_compass_calls_the_whale_once_and_the_crossing_can_be_skipped() {
    let mut t = Tide::default();
    let mut f = Keys::new();
    let d = Device {
        prompt: "prompt.sea_sing",
        needs: Some(Compass),
        sets: None,
    };
    assert!(!t.ready(d, &f));
    f.insert(Compass);
    let mut ev = vec![];
    t.operate(d, H, &mut f, &mut ev);
    assert!(t.looking() && !t.ready(d, &f));
    t.tick(1.5, &mut f, 13, &mut ev);
    let mut input = Input::default();
    input.interact.pressed = true;
    assert!(t.steer(&input));
    for _ in 0..4 {
        t.tick(0.1, &mut f, 13, &mut ev);
    }
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
}

#[test]
fn the_outer_sea_has_no_surface_inside_any_swimming_volume() {
    let level = super::super::build(Chapter::Lagoon);
    let sheets = skyline::sea(&level.pools);
    for (k, (a, z)) in sheets.iter().copied().enumerate() {
        let overlaps = |from: Vec2, to: Vec2| a.max(from).cmplt(z.min(to)).all();
        for &(lo, hi) in &sheets[..k] {
            if (z.x == lo.x || a.x == hi.x) && a.y.max(lo.y) < z.y.min(hi.y) {
                assert_eq!((a.y, z.y), (lo.y, hi.y));
            }
            if (z.y == lo.y || a.y == hi.y) && a.x.max(lo.x) < z.x.min(hi.x) {
                assert_eq!((a.x, z.x), (lo.x, hi.x));
            }
        }
        for lane in &level.pools {
            assert!(!overlaps(
                vec2(lane.lo.x, lane.lo.z),
                vec2(lane.hi.x, lane.hi.z)
            ));
        }
        assert!(sheets[..k].iter().all(|&(lo, hi)| !overlaps(lo, hi)));
    }
    assert!(
        sheets
            .iter()
            .any(|&(a, z)| a.cmple(vec2(45., 256.)).all() && z.cmpge(vec2(45., 256.)).all())
    );
}
