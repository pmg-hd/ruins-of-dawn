//! What the rank and file have learned: nobody appears out of thin air, nobody stands still under fire, and no wall is safe for ever.
use super::*;

/// Kaia's pistols: a hit every 0.145 s for as long as she sees it. Returns the seconds until it falls.
fn shoot_down(b: &mut Bench, limit: f32) -> f32 {
    let (mut t, mut next) = (0.0, 0.0);
    while b.e.alive() > 0 && t < limit {
        t += STEP;
        let eye = b.player + Vec3::Y * 1.4;
        let seen = b.e.targets().into_iter().find(|k| steer::visible(&b.ph, eye, k.pos));
        let ev = match seen {
            Some(k) if t >= next => {
                next = t + 0.145;
                vec![Event::HitEnemy { id: k.id, amount: 10.0, at: k.pos, dir: (k.pos - eye).normalize() }]
            }
            _ => vec![],
        };
        b.step(ev);
    }
    t
}

fn wall(b: &mut Bench, at: Vec3, half: Vec3) {
    b.ph.add_box(at, half, Quat::IDENTITY, Surface::Stone);
    b.ph.step(STEP);
}

#[test]
fn nobody_falls_to_a_short_burst_and_they_get_out_of_the_way() {
    for (kind, least) in [(SpawnKind::Sentinel, 3.4), (SpawnKind::Archer, 2.3), (SpawnKind::Thug, 3.8), (SpawnKind::Gunner, 2.6), (SpawnKind::Stalker, 2.2), (SpawnKind::Spider, 1.6)] {
        let mut b = Bench::new(&[spawn(kind, 0.0, 9.0, 1)]);
        b.trigger(1);
        b.run(1.4);
        let from = b.e.guardians[0].pos;
        let t = shoot_down(&mut b, 30.0);
        println!("{kind:?} lasts {t:.1} s under fire");
        assert!((least..14.0).contains(&t), "{kind:?} lasts {t:.1} s");
        let dodged = b.heard(Sfx::Dodge) > 0;
        assert!(dodged || matches!(kind, SpawnKind::Spider), "{kind:?} stands there and takes it, {:.1} m from its place", flat_distance(from, b.e.guardians[0].pos));
    }
}

#[test]
fn guards_stand_there_in_one_piece_before_their_zone_is_called() {
    for kind in [SpawnKind::Sentinel, SpawnKind::Archer, SpawnKind::Warrior, SpawnKind::Stalker] {
        let mut b = Bench::new(&[]);
        b.e.watches = vec![(0, Watch::Post(vec3(0.0, 0.0, 25.0), vec3(0.0, 0.0, 25.0)))];
        b.e.populate(&[spawn(kind, 0.0, 16.0, 1)]);
        b.run(1.0);
        let g = &b.e.guardians[0];
        assert!(g.mode == Mode::Dormant && g.exposed() && b.e.alive() == 0, "{kind:?}");
        assert!(g.crown().y > 1.3, "{kind:?} lies in a heap: {}", g.crown());
        let head = g.crown();
        b.trigger(1);
        b.run(0.1);
        assert!(b.e.guardians[0].on_rounds() && b.e.guardians[0].crown().distance(head) < 0.3, "{kind:?} is put together again");
        assert!(!b.log.iter().any(|e| matches!(e, Event::Burst(Burst::Magic, _, _))));
    }
}

#[test]
fn a_zone_is_over_when_its_guards_fell_before_it_was_called() {
    let mut b = Bench::new(&[]);
    b.e.watches = vec![(0, Watch::Post(vec3(0.0, 0.0, 25.0), vec3(0.0, 0.0, 25.0)))];
    b.e.populate(&[spawn(SpawnKind::Sentinel, 0.0, 16.0, 1), spawn(SpawnKind::Sentinel, 8.0, 16.0, 2)]);
    b.step(vec![Event::Checkpoint(1)]);
    b.hit(ID_STEP, 5000.0, Vec3::Z);
    b.run(4.0);
    b.e.reset(2);
    assert_eq!(b.e.zones_for_test(), [2], "it stands up again");
}

#[test]
fn whoever_is_called_comes_running_from_where_she_cannot_see() {
    for kind in [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Hound] {
        let mut b = Bench::new(&[spawn(kind, 0.0, 9.0, 1)]);
        // A house behind the place where it is called to.
        wall(&mut b, vec3(0.0, 2.0, 14.0), vec3(5.0, 2.0, 1.0));
        b.trigger(1);
        let g = &b.e.guardians[0];
        assert!(g.mode == Mode::Enter && g.dissolve() == 0.0 && b.e.alive() == 1, "{kind:?} {:?}", g.mode);
        assert!(!path::in_view(&b.ph, b.player, g.pos), "{kind:?} appears before her eyes at {}", g.pos);
        let mut last = g.pos;
        let came = (0..(9.0 / STEP) as u32).any(|_| {
            b.step(vec![]);
            let p = b.e.guardians[0].pos;
            assert!(flat_distance(p, last) < 0.4, "{kind:?} jumps from {last} to {p}");
            last = p;
            b.e.guardians[0].mode == Mode::Windup
        });
        assert!(came, "{kind:?} never gets there: {last}");
    }
}

#[test]
fn a_wall_does_not_save_whoever_stays_behind_it() {
    for (kind, moves) in [(SpawnKind::Gunner, false), (SpawnKind::Archer, false), (SpawnKind::Archer, true)] {
        let mut b = Bench::new(&[spawn(kind, 0.0, 12.0, 1)]);
        // She is down behind a parapet.
        wall(&mut b, vec3(0.0, 0.55, 0.7), vec3(4.0, 0.55, 0.25));
        b.e.tucked = true;
        b.e.crouching = true;
        b.trigger(1);
        assert!(b.run_until(14.0, |b| !b.e.hazards.pots.is_empty()), "{kind:?} never throws: {:?}", { let g = &b.e.guardians[0]; (g.pos, g.mode, g.cooldown, g.refuge, g.tactics.clone(), b.e.spot) });
        let mark = b.e.hazards.markers.iter().find(|m| m.owner % ID_STEP == POT).expect("no warning on the floor").clone();
        assert!(mark.time > 0.9 && mark.center.distance(b.player) < 0.5, "{mark:?}");
        b.log.clear();
        if moves { b.player.x += 3.0 }
        b.run(mark.time + 0.2);
        assert_eq!(b.hurts(), usize::from(!moves), "{kind:?}");
    }
}

#[test]
fn a_ledge_out_of_reach_is_no_safe_place() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 9.0, 1)]);
    wall(&mut b, vec3(0.0, 1.5, 0.0), vec3(1.5, 1.5, 1.5));
    b.player = vec3(0.0, 3.0, 0.0);
    b.trigger(1);
    assert!(b.run_until(12.0, |b| !b.e.hazards.pots.is_empty()), "it waits below");
    b.log.clear();
    b.run(1.6);
    assert_eq!(b.hurts(), 1);
}

#[test]
fn nobody_shoots_a_friend_in_the_back() {
    let mut b = Bench::new(&[spawn(SpawnKind::Archer, 0.0, 12.0, 1), spawn(SpawnKind::Brute, 0.0, 6.0, 1)]);
    b.trigger(1);
    b.run(1.3);
    for _ in 0..(14.0 / STEP) as u32 {
        let was = b.e.hazards.bolts.len();
        b.step(vec![]);
        if b.e.hazards.bolts.len() > was {
            let (bolt, brute) = (b.e.hazards.bolts.last().unwrap(), &b.e.guardians[1]);
            let (d, dir) = (steer::flat(brute.pos - bolt.pos), steer::flat(bolt.vel).normalize());
            let along = d.dot(dir);
            assert!(along < 0.0 || (d - dir * along).length() > 0.7, "right through the brute");
        }
    }
    assert!(b.heard(Sfx::EnemyShot) >= 1, "and never finds a clear line");
}

#[test]
fn they_find_the_way_round_a_building() {
    // A yard that only opens on the far side.
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 9.0, 1)]);
    wall(&mut b, vec3(0.0, 2.0, 5.0), vec3(6.0, 2.0, 0.4));
    wall(&mut b, vec3(-6.0, 2.0, 8.0), vec3(0.4, 2.0, 3.4));
    b.trigger(1);
    assert!(b.run_until(16.0, |b| b.hurts() > 0), "still at {} {:?}", b.e.guardians[0].pos, b.e.guardians[0].route);
}

#[test]
fn a_spider_can_be_seen_and_shot_before_it_comes_down() {
    for shot in [false, true] {
        let mut b = Bench::new(&[spawn(SpawnKind::Spider, 0.0, 8.0, 1)]);
        wall(&mut b, vec3(0.0, 6.5, 8.0), vec3(4.0, 0.5, 4.0));
        b.run(1.0);
        let t = b.e.targets();
        assert!(t.len() == 1 && t[0].pos.y > 4.0 && b.e.alive() == 0, "{t:?}");
        if shot { b.hit(t[0].id, 10.0, Vec3::Z) } else { b.trigger(1) }
        let mut last = b.e.targets()[0].pos;
        for _ in 0..(3.5 / STEP) as u32 {
            b.step(vec![]);
            let p = b.e.targets()[0].pos;
            assert!((p.y - last.y).abs() < 0.2, "it drops like a stone");
            last = p;
        }
        assert!(last.y < 1.2 && b.e.in_combat());
        assert!(b.run_until(8.0, |b| b.hurts() > 0));
    }
}

#[test]
fn the_new_ones_warn_before_they_strike() {
    for kind in [SpawnKind::Stalker, SpawnKind::Spider] {
        let mut b = Bench::new(&[spawn(kind, 0.0, 8.0, 1)]);
        b.trigger(1);
        let mut told = 0.0f32;
        assert!((0..(12.0 / STEP) as u32).any(|_| {
            b.step(vec![]);
            let g = &b.e.guardians[0];
            told = if g.mode == Mode::Windup { g.t } else { told };
            b.hurts() > 0
        }), "{kind:?} never hits");
        assert!(told >= 0.45, "{kind:?} after {told} s");
    }
}

#[test]
fn a_mixed_crowd_keeps_moving_and_comes_from_all_sides() {
    use SpawnKind::*;
    let cast = [(Sentinel, -4.0), (Sentinel, -2.0), (Thug, 0.0), (Thug, 2.0), (Stalker, 4.0), (Stalker, 6.0), (Archer, -7.0), (Gunner, 8.0), (Brute, 1.0), (Hound, 3.0)];
    let mut b = Bench::new(&cast.map(|(k, x)| spawn(k, x, 11.0, 1)));
    b.trigger(1);
    b.run(5.0);
    let mut widest = 7.0f32;
    for _ in 0..(12.0 / STEP) as u32 {
        b.step(vec![]);
        let mut a: Vec<f32> = b.e.guardians.iter().map(|g| dir_yaw(g.pos - b.player)).collect();
        a.sort_by(f32::total_cmp);
        widest = widest.min((0..a.len()).map(|k| (a[(k + 1) % a.len()] - a[k]).rem_euclid(std::f32::consts::TAU)).fold(0.0, f32::max));
    }
    assert!(widest < 2.3, "all on one side: {widest:.1}");
    assert!(b.most_attackers <= MAX_ATTACKERS + 1 && b.hurts() >= 4, "{} at once, {} blows", b.most_attackers, b.hurts());
}

#[test]
fn whoever_was_called_goes_to_the_fight_the_others_are_in() {
    // The second one starts too far away to see her.
    let mut b = Bench::new(&[spawn(SpawnKind::Brute, 0.0, 12.0, 1), spawn(SpawnKind::Archer, 3.0, 24.0, 1)]);
    b.trigger(1);
    b.run(3.5);
    assert!(b.e.guardians.iter().all(Guardian::hunting), "one of them walks up and down meanwhile");
}
