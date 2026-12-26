use super::{
    bodies::Attack,
    colossus::{self, PHASE_HP, part},
    guardian::{Mode, timing},
    *,
};
use crate::{game::STEP, world::physics::Surface};

fn spawn(kind: SpawnKind, x: f32, z: f32, zone: u32) -> Spawn {
    Spawn { kind, pos: vec3(x, 0.0, z), yaw: std::f32::consts::PI, zone }
}

/// Flat floor of 60 x 60 m, a set of spawns and a player that only stands where it is told.
struct Bench {
    e: Enemies,
    ph: Physics,
    player: Vec3,
    /// Everything emitted since the start.
    log: Vec<Event>,
    most_attackers: usize,
}
impl Bench {
    fn new(spawns: &[Spawn]) -> Self {
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -1.0, 0.0), vec3(30.0, 1.0, 30.0), Quat::IDENTITY, Surface::Stone);
        ph.step(STEP);
        let mut e = Enemies::default();
        e.populate(spawns);
        Self { e, ph, player: Vec3::ZERO, log: vec![], most_attackers: 0 }
    }
    fn step(&mut self, mut ev: Vec<Event>) -> Vec<Event> {
        self.e.simulate(STEP, self.player, Some((Vec3::ZERO, 20.0)), &self.ph, &mut ev);
        self.most_attackers = self.most_attackers.max(self.e.tokens.count());
        self.log.extend(ev.iter().cloned());
        ev
    }
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / STEP) as u32 {
            self.step(vec![]);
        }
    }
    fn trigger(&mut self, zone: u32) {
        self.step(vec![Event::Trigger(zone)]);
    }
    fn hit(&mut self, id: u32, amount: f32, dir: Vec3) {
        self.step(vec![Event::HitEnemy { id, amount, at: Vec3::Y, dir }]);
    }
    fn boss(&mut self) -> &mut Colossus {
        self.e.boss.as_mut().expect("no boss")
    }
    fn run_until(&mut self, limit: f32, done: impl Fn(&Self) -> bool) -> bool {
        (0..(limit / STEP) as u32).any(|_| {
            self.step(vec![]);
            done(self)
        })
    }
    fn hurts(&self) -> usize {
        self.log.iter().filter(|e| matches!(e, Event::HurtPlayer { .. })).count()
    }
}

#[test]
fn guardians_wake_with_their_zone_only() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 6.0, 1), spawn(SpawnKind::Archer, 5.0, 9.0, 2)]);
    b.run(1.0);
    assert_eq!((b.e.alive(), b.e.targets().len()), (0, 0));
    b.trigger(1);
    b.run(1.5);
    assert_eq!((b.e.alive(), b.e.targets().len()), (1, 1));
    assert!(b.e.in_combat());
}

#[test]
fn damage_kills_once_and_leaves_a_reward() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 6.0, 1)]);
    b.trigger(1);
    b.run(1.4);
    let id = b.e.targets()[0].id;
    let hits = (0..40).take_while(|_| {
        b.hit(id, 10.0, Vec3::Z);
        b.e.alive() > 0
    });
    assert_eq!(hits.count() + 1, 11, "110 health points at 10 per shot");
    b.run(3.0);
    assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(_))).count(), 1);
    assert_eq!(b.log.iter().filter(|e| matches!(e, Event::Pickup(_))).count(), 1);
    assert!(b.e.targets().is_empty() && !b.e.in_combat());
}

#[test]
fn hits_are_consumed_so_a_long_frame_does_not_repeat_them() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 6.0, 1)]);
    b.trigger(1);
    b.run(1.4);
    let id = b.e.targets()[0].id;
    let ev = b.step(vec![Event::HitEnemy { id, amount: 10.0, at: Vec3::Y, dir: Vec3::Z }]);
    b.step(ev);
    assert!((b.e.targets()[0].hp - 100.0 / 110.0).abs() < 1e-4);
}

#[test]
fn brute_shield_covers_the_front_and_breaks() {
    let mut b = Bench::new(&[spawn(SpawnKind::Brute, 0.0, 9.0, 1)]);
    b.trigger(1);
    b.run(1.4);
    b.player = vec3(0.0, 0.0, 22.0);
    let id = b.e.targets()[0].id;
    b.hit(id, 10.0, Vec3::Z);
    assert_eq!(b.e.targets()[0].hp, 1.0, "the shield takes frontal shots");
    b.hit(id, 10.0, Vec3::NEG_Z);
    let hp = b.e.targets()[0].hp;
    assert!(hp < 1.0 - 10.0 / 300.0, "the back core takes extra damage");
    (0..11).for_each(|_| b.hit(id, 10.0, Vec3::Z));
    assert_eq!(b.e.guardians[0].mode, Mode::Stagger, "breaking the shield staggers");
    b.hit(id, 10.0, Vec3::Z);
    assert!(b.e.targets()[0].hp < hp);
}

#[test]
fn at_most_two_attack_at_once_and_they_do_attack() {
    let ring: Vec<_> = (0..6).map(|k| spawn(SpawnKind::Sentinel, (k as f32 * 1.05).sin() * 7.0, (k as f32 * 1.05).cos() * 7.0, 1)).collect();
    let mut b = Bench::new(&ring);
    b.trigger(1);
    b.run(15.0);
    assert_eq!(b.most_attackers, MAX_ATTACKERS);
    assert!(b.hurts() >= 3, "a still player gets hit: {}", b.hurts());
}

#[test]
fn every_telegraph_can_be_read() {
    for a in [Attack::Swipe, Attack::Backswing, Attack::Bolt, Attack::Slam, Attack::Bash] {
        assert!(timing(a).windup >= 0.45, "{a:?}");
    }
    for w in [colossus::SLAM_WINDUP, colossus::SWEEP_WINDUP, colossus::BOULDER_WINDUP, colossus::DOUBLE_WINDUP] {
        assert!(w * 0.85 >= 0.45);
    }
    // The first blow never lands sooner than its telegraph.
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 5.0, 1)]);
    b.trigger(1);
    let mut warned = 0.0;
    for _ in 0..600 {
        b.step(vec![]);
        if b.hurts() > 0 {
            break;
        }
        warned = if b.e.guardians[0].charge() > 0.0 { warned + STEP } else { 0.0 };
    }
    assert!(b.hurts() == 1 && warned >= 0.45, "warned for {warned}");
}

#[test]
fn archer_bolt_misses_whoever_moves_after_the_aim_locks() {
    let shoot = |sidestep: bool| {
        let mut b = Bench::new(&[spawn(SpawnKind::Archer, 0.0, 11.0, 1)]);
        b.trigger(1);
        assert!(b.run_until(8.0, |b| b.e.guardians[0].drawing().is_some_and(|t| t < 0.25)));
        for _ in 0..70 {
            if sidestep {
                b.player.x += 5.0 * STEP;
            }
            b.step(vec![]);
        }
        b.hurts()
    };
    assert_eq!((shoot(false), shoot(true)), (1, 0));
}

#[test]
fn waves_pass_under_a_jump() {
    let cross = |height: f32| {
        let mut b = Bench::new(&[]);
        b.player = vec3(0.0, height, 5.0);
        b.e.hazards.wave(Vec3::ZERO, 9.0, 0.2);
        b.run(1.5);
        b.hurts()
    };
    assert_eq!((cross(0.0), cross(0.6)), (1, 0));
}

#[test]
fn guardians_stay_on_the_platform() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 25.0, 25.0, 1), spawn(SpawnKind::Brute, 24.0, -26.0, 1)]);
    b.player = vec3(33.0, 0.0, 33.0);
    b.trigger(1);
    for _ in 0..900 {
        b.step(vec![]);
        for g in &b.e.guardians {
            assert!(g.pos.x.abs() < 30.0 && g.pos.z.abs() < 30.0 && g.pos.y > -0.1, "{:?} walked off to {}", g.kind, g.pos);
        }
    }
}

fn boss_fight() -> Bench {
    let mut b = Bench::new(&[spawn(SpawnKind::Colossus, 0.0, 9.0, 7)]);
    b.trigger(7);
    assert!(b.run_until(6.0, |b| b.e.boss.as_ref().is_some_and(|c| c.mode == colossus::Mode::Stalk)));
    b
}

#[test]
fn colossus_goes_through_its_three_phases() {
    let mut b = boss_fight();
    let id = b.boss().id;
    assert_eq!(b.e.boss(), Some(("enemy.colossus", 1.0, 1)));

    b.hit(id + part::WRIST, 50.0, Vec3::Z);
    assert_eq!(b.e.boss().map(|x| x.1), Some(1.0), "the wrist is covered unless the fist is stuck");
    b.hit(id, PHASE_HP[0] / 0.3 + 1.0, Vec3::Z);
    assert_eq!(b.boss().phase, 2);
    b.hit(id + part::CORE, 1000.0, Vec3::Z);
    assert_eq!(b.boss().cores[0], PHASE_HP[1] / 3.0, "invulnerable while it roars");

    b.run(3.0);
    assert_eq!(b.e.targets().len(), 3);
    for k in 0..3 {
        assert_eq!(b.boss().phase, 2);
        b.hit(id + part::CORE + k, 1000.0, Vec3::Z);
    }
    assert_eq!(b.boss().phase, 3);
    let hp = b.e.boss().map(|x| x.1);
    assert!(hp.is_some_and(|h| (h - 1.0 / 3.0).abs() < 1e-3));

    b.run(3.0);
    b.hit(id, 1000.0, Vec3::Z);
    assert_eq!(b.e.boss().map(|x| x.1), hp, "only the heart can be hurt now");
    assert!(b.run_until(30.0, |b| b.e.grapple_anchor().is_some()), "it must overload by itself");
    let mut ev = vec![];
    b.e.yank(&b.ph, &mut ev);
    b.run(0.4);
    assert!(b.e.grapple_anchor().is_none() && b.boss().heart_open());
    b.hit(id + part::HEART, 1000.0, Vec3::Z);
    assert_eq!(b.boss().mode, colossus::Mode::Dying);
    assert_eq!(b.e.alive(), 1, "doors stay closed until the collapse ends");
    b.run(7.0);
    assert_eq!((b.e.alive(), b.e.boss()), (0, None));
    assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(i) if *i == id)).count(), 1);
}

#[test]
fn stuck_fist_exposes_its_wrist() {
    let mut b = boss_fight();
    let id = b.boss().id;
    assert!(b.run_until(12.0, |b| b.e.boss.as_ref().is_some_and(|c| c.stuck_hand().is_some())));
    let wrist = b.e.targets().into_iter().find(|t| b.e.is_weak_point(t.id)).expect("no weak point");
    assert!(wrist.pos.y < 2.6 && wrist.id > id, "within reach: {}", wrist.pos);
    b.hit(wrist.id, 40.0, Vec3::Z);
    let hp = b.e.boss().map_or(0.0, |x| x.1);
    assert!((hp - (1.0 - 60.0 / PHASE_HP[0] / 3.0)).abs() < 1e-3);
}

#[test]
fn colossus_attacks_a_player_that_ignores_the_warnings() {
    let mut b = boss_fight();
    b.run(14.0);
    assert!(b.hurts() >= 2);
}

#[test]
fn reset_restores_only_later_encounters() {
    let kill = |b: &mut Bench, zone: u32| {
        b.trigger(zone);
        b.run(1.4);
        for t in b.e.targets() {
            b.hit(t.id, 1000.0, Vec3::NEG_Z);
        }
        b.run(2.5);
        assert_eq!(b.e.alive(), 0);
    };
    let spawns = [spawn(SpawnKind::Sentinel, 0.0, 6.0, 1), spawn(SpawnKind::Archer, 5.0, 9.0, 2), spawn(SpawnKind::Sentinel, 0.0, 9.0, 3)];
    let mut b = Bench::new(&spawns);
    b.step(vec![Event::Checkpoint(1)]);
    kill(&mut b, 1);
    b.step(vec![Event::Checkpoint(2)]);
    kill(&mut b, 2);
    b.trigger(3);
    b.run(2.0);

    b.e.reset(2);
    assert_eq!(b.e.guardians.iter().map(|g| (g.zone, g.mode)).collect::<Vec<_>>(), [(2, Mode::Dormant), (3, Mode::Dormant)]);
    assert_eq!((b.e.alive(), b.e.tokens.count(), b.e.hazards.waves.len()), (0, 0, 0));
    kill(&mut b, 2);
    kill(&mut b, 3);
    b.trigger(1);
    b.run(0.5);
    assert_eq!(b.e.alive(), 0, "zone 1 was cleared before checkpoint 2");

    b.e.reset(0);
    assert_eq!(b.e.guardians.len(), 3, "a new game restores everything");
}

#[test]
fn same_input_same_fight() {
    let fight = || {
        let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 3.0, 6.0, 1), spawn(SpawnKind::Archer, -4.0, 9.0, 1), spawn(SpawnKind::Brute, 0.0, 8.0, 1),
            spawn(SpawnKind::Colossus, 0.0, -9.0, 1)]);
        b.trigger(1);
        for n in 0..900 {
            b.player = vec3((n as f32 * 0.02).sin() * 4.0, 0.0, (n as f32 * 0.013).cos() * 4.0);
            b.step(vec![]);
        }
        let mut sum: Vec<u32> = b.e.guardians.iter().flat_map(|g| [g.pos, g.rig.joint(3).pos]).flat_map(|v| v.to_array()).map(f32::to_bits).collect();
        sum.extend(b.boss().rig.joint(colossus::piece::HAND).pos.to_array().map(f32::to_bits));
        (sum, b.log.len())
    };
    assert_eq!(fight(), fight());
}

// ---------- On watch ----------

/// A post at (0, 0, 10) with its eyes on the origin, awake and at ease.
fn on_watch(kinds: &[(SpawnKind, f32)]) -> Bench {
    let spawns: Vec<_> = kinds.iter().map(|&(kind, x)| spawn(kind, x, 10.0, 1)).collect();
    let mut b = Bench::new(&[]);
    b.e.watches = kinds.iter().enumerate().map(|(k, &(_, x))| (k, Watch::Post(vec3(x, 0.0, 0.0), vec3(x, 0.0, 0.0)))).collect();
    b.e.populate(&spawns);
    b.player = vec3(0.0, 0.0, -25.0);
    b.trigger(1);
    b.run(1.5);
    assert_eq!((b.e.targets().len(), b.e.alive(), b.e.in_combat()), (kinds.len(), 0, false));
    b
}
fn hide(b: &mut Bench, at: Vec3, crouching: bool, cover: f32) {
    (b.player, b.e.crouching, b.e.cover) = (at, crouching, cover);
}
/// Seconds until a sentinel on watch finds whoever stays there.
fn noticed(at: Vec3, crouching: bool, cover: f32) -> Option<f32> {
    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    hide(&mut b, at, crouching, cover);
    let start = b.e.time;
    b.run_until(12.0, |b| b.e.in_combat()).then(|| b.e.time - start)
}

#[test]
fn eyes_need_time_distance_and_a_clear_view() {
    let front = |d: f32| vec3(0.0, 0.0, 10.0 - d);
    let (near, far) = (noticed(front(4.0), false, 0.0).unwrap(), noticed(front(11.0), false, 0.0).unwrap());
    assert!(near > 0.4 && near < 1.5 && far > near * 1.5, "{near} {far}");
    assert!(noticed(front(4.0), true, 0.0).unwrap() > near, "crouching buys time");
    assert_eq!(noticed(front(15.0), false, 0.0), None, "too far");
    assert_eq!(noticed(front(10.0), true, 0.0), None, "too far for somebody that crouches");
    assert_eq!(noticed(front(3.0), true, 1.0), None, "in the grass");
    assert!(noticed(front(1.2), true, 1.0).is_some(), "at arm's length no grass helps");
    assert_eq!(noticed(front(-3.0), false, 0.0), None, "behind its back");

    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    b.ph.add_box(vec3(0.0, 1.0, 7.0), vec3(6.0, 2.0, 0.2), Quat::IDENTITY, Surface::Stone);
    b.ph.step(STEP);
    b.player = front(5.0);
    assert!(!b.run_until(8.0, |b| b.e.in_combat()), "behind a wall");
}

#[test]
fn noise_turns_heads_but_does_not_give_her_away() {
    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    let doubt = |b: &Bench| b.e.guardians[0].senses.suspicion;
    // Behind it: crouching is silent, running is not.
    let mut lap = |crouching: bool, speed: f32| {
        hide(&mut b, vec3(-3.0, 0.0, 14.0), crouching, 0.0);
        b.run(4.0);
        for _ in 0..40 {
            b.player.x += speed * STEP;
            b.step(vec![]);
        }
        doubt(&b)
    };
    assert_eq!(lap(true, 1.6), 0.0);
    assert!(lap(false, 5.0) > senses::CURIOUS);

    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    b.player = vec3(0.0, 0.0, -25.0);
    b.step(vec![Event::Sfx(Sfx::Shot, vec3(9.0, 1.0, 14.0))]);
    assert!(b.run_until(3.0, |b| b.e.guardians[0].mode == Mode::Search), "goes to look");
    assert!(b.run_until(6.0, |b| b.e.guardians[0].pos.distance(vec3(9.0, 0.0, 14.0)) < 3.0));
    assert!(b.run_until(12.0, |b| b.e.guardians[0].mode == Mode::Patrol) && !b.e.in_combat(), "and forgets");
    assert!(b.run_until(12.0, |b| b.e.guardians[0].pos.distance(vec3(0.0, 0.0, 10.0)) < 0.6), "back to its post");
}

#[test]
fn hiding_ends_the_chase_after_a_search() {
    for watch in [true, false] {
        let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0), (SpawnKind::Archer, 5.0)]);
        if !watch {
            b.e.watches.clear();
            b.e.populate(&b.e.spawns.clone());
            b.trigger(1);
        }
        hide(&mut b, vec3(0.0, 0.0, 4.0), false, 0.0);
        assert!(b.run_until(6.0, |b| b.e.guardians.iter().all(|g| g.mode != Mode::Assemble && g.hunting())), "one calls the other");
        assert_eq!((b.e.alive(), b.e.in_combat()), (2, true));
        hide(&mut b, vec3(-9.0, 0.0, -4.0), true, 1.0);
        assert!(b.run_until(6.0, |b| b.e.guardians.iter().all(|g| g.mode == Mode::Search)));
        assert!(b.e.in_combat() && b.e.tokens.count() == 0, "still after her");
        let blows = b.hurts();
        assert!(b.run_until(16.0, |b| !b.e.in_combat()), "gives up");
        assert_eq!((b.e.alive(), b.hurts()), (if watch { 0 } else { 2 }, blows));
        hide(&mut b, vec3(0.0, 0.0, 4.0), false, 0.0);
        assert!(b.run_until(14.0, |b| b.e.in_combat()), "finds her again in the open");
    }
}

/// Alerts whoever is on watch and leads it from its post to that place, without shaking it off.
fn lead_away(b: &mut Bench, to: Vec3) {
    hide(b, vec3(0.0, 0.0, 4.0), false, 0.0);
    assert!(b.run_until(6.0, |b| b.e.in_combat()));
    while b.player.distance(to) > 0.1 {
        b.player += (to - b.player).clamp_length_max(3.5 * STEP);
        b.step(vec![]);
    }
}

#[test]
fn far_from_its_post_it_fights_on_as_long_as_it_sees_her() {
    for (kind, blow) in [(SpawnKind::Sentinel, Sfx::MeleeSwing), (SpawnKind::Archer, Sfx::EnemyShot)] {
        let mut b = on_watch(&[(kind, 0.0)]);
        lead_away(&mut b, vec3(0.0, 0.0, -14.0));
        b.log.retain(|e| matches!(e, Event::Sfx(Sfx::EnemyAlert, _)));
        assert!(!b.run_until(12.0, |b| b.e.guardians[0].mode == Mode::Search), "{kind:?} loses her in plain sight");
        let count = |s: Sfx| b.log.iter().filter(|e| matches!(e, Event::Sfx(x, _) if *x == s)).count();
        assert_eq!(count(Sfx::EnemyAlert), 1, "one alarm is enough");
        assert!(count(blow) >= 2, "{kind:?} forgets to attack");

        // Out of its reach it lets her go and walks back.
        b.player = vec3(25.0, 0.0, 10.0);
        assert!(b.run_until(3.0, |b| b.e.guardians[0].mode == Mode::Search));
        assert!(b.run_until(12.0, |b| !b.e.in_combat()));
        assert!(b.run_until(30.0, |b| b.e.guardians[0].pos.distance(vec3(0.0, 0.0, 10.0)) < 0.6), "back to its post");
    }
}

#[test]
fn it_searches_the_place_where_she_hid_however_far_that_is() {
    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    let last = vec3(-12.0, 0.0, -12.0);
    lead_away(&mut b, last);
    hide(&mut b, last + vec3(-6.0, 0.0, 0.0), true, 1.0);
    assert!(b.run_until(8.0, |b| b.e.guardians[0].mode == Mode::Search));
    assert!(b.run_until(6.0, |b| b.e.guardians[0].pos.distance(last) < 1.0), "goes to look");
    while b.e.in_combat() {
        b.step(vec![]);
        assert!(b.e.guardians[0].pos.distance(last) < 3.5, "leaves too early");
    }
    assert!(b.run_until(30.0, |b| b.e.guardians[0].pos.distance(vec3(0.0, 0.0, 10.0)) < 0.6), "back to its post");
}

#[test]
fn an_ambush_never_loses_her_in_the_open() {
    let mut b = Bench::new(&[spawn(SpawnKind::Sentinel, 0.0, 6.0, 1), spawn(SpawnKind::Archer, 5.0, 9.0, 1)]);
    b.ph.add_box(vec3(0.0, 1.0, 3.0), vec3(4.0, 2.0, 0.2), Quat::IDENTITY, Surface::Stone);
    b.ph.step(STEP);
    b.e.crouching = true;
    b.trigger(1);
    assert!(!b.run_until(20.0, |b| b.e.guardians.iter().any(|g| g.mode == Mode::Search)));
}

#[test]
fn an_unseen_kick_fells_a_regular_guardian_in_silence() {
    let kick = |id: u32| vec![Event::HitEnemy { id, amount: 18.0, at: Vec3::Y, dir: Vec3::Z }, Event::Sfx(Sfx::MeleeHit, vec3(0.0, 1.0, 10.0))];
    let alerts = |b: &Bench| b.log.iter().filter(|e| matches!(e, Event::Sfx(Sfx::EnemyAlert, _))).count();
    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0), (SpawnKind::Archer, 5.0), (SpawnKind::Sentinel, -5.0)]);
    for id in b.e.targets().iter().map(|t| t.id).collect::<Vec<_>>() {
        b.step(kick(id));
        b.run(1.0);
        assert!(!b.e.targets().iter().any(|t| t.id == id));
        assert_eq!((alerts(&b), b.e.alive(), b.e.in_combat()), (0, 0, false));
    }
    assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(_))).count(), 3);

    // A shot does not get that far, and neither does a kick once it knows about her.
    let mut b = on_watch(&[(SpawnKind::Sentinel, 0.0)]);
    b.player = vec3(0.0, 0.0, 22.0);
    let id = b.e.targets()[0].id;
    b.hit(id, 10.0, Vec3::Z);
    assert!(b.e.in_combat() && alerts(&b) == 1);
    b.step(kick(id));
    assert!((b.e.targets()[0].hp - 82.0 / 110.0).abs() < 1e-3);
}

#[test]
fn a_guardian_is_heard_in_tall_grass() {
    let mut ph = Physics::new();
    let w = World::from_level(crate::world::level::build(Default::default()), &mut ph);
    ph.step(STEP);
    let mut b = Enemies::default();
    let her = vec3(0.0, 18.0, 152.0);
    let mut wade = |at: Vec3| {
        let mut ev = vec![Event::Trigger(w.spawns[w.watches[0].0].zone)];
        (0..180).for_each(|_| {
            b.guardians.iter_mut().filter(|g| g.watch.is_some()).for_each(|g| g.pos = at);
            b.update(STEP, her, &w, &ph, &mut ev);
        });
        ev.iter().filter(|e| matches!(e, Event::Sfx(Sfx::Rustle, p) if p.distance(at) < 1.0)).count()
    };
    assert_eq!(wade(vec3(13.2, 18.0, 175.4)), 0, "on the path");
    assert!(wade(vec3(15.0, 17.9, 180.6)) >= 3);
}
