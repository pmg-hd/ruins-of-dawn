use super::{
    bodies::Attack,
    colossus::{self, PHASE_HP, part},
    guardian::{Mode, timing},
    *,
};
use crate::{game::STEP, world::physics::Surface};

mod buried;
mod torn;
mod wits;

fn spawn(kind: SpawnKind, x: f32, z: f32, zone: u32) -> Spawn {
    Spawn { kind, pos: vec3(x, 0.0, z), yaw: std::f32::consts::PI, zone }
}

/// Flat floor of 60 x 60 m, a set of spawns and a player that only stands where it is told.
pub(super) struct Bench {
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
    /// The hook does its work at once.
    fn yank(&mut self) {
        let mut ev = vec![];
        self.e.yank(&self.ph, &mut ev);
        self.step(ev);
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
    let hits = (0..60).take_while(|_| {
        b.hit(id, 10.0, Vec3::Z);
        b.e.alive() > 0
    });
    let hits = hits.count() + 1;
    assert!((24..=32).contains(&hits), "240 health points at 10 per shot, and some miss the mark while it jumps aside: {hits}");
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
    assert!((b.e.targets()[0].hp - 230.0 / 240.0).abs() < 1e-4);
}

#[test]
fn brute_shield_covers_the_front_and_breaks() {
    let mut b = Bench::new(&[spawn(SpawnKind::Brute, 0.0, 9.0, 1)]);
    b.trigger(1);
    b.run(1.4);
    b.player = vec3(0.0, 0.0, -20.0);
    let id = b.e.targets()[0].id;
    b.hit(id, 10.0, Vec3::Z);
    assert_eq!(b.e.targets()[0].hp, 1.0, "the shield takes frontal shots");
    b.hit(id, 10.0, Vec3::NEG_Z);
    let hp = b.e.targets()[0].hp;
    assert!(hp < 1.0 - 10.0 / 620.0, "the back core takes extra damage");
    (0..21).for_each(|_| b.hit(id, 10.0, Vec3::Z));
    assert_eq!(b.e.guardians[0].mode, Mode::Stagger, "breaking the shield staggers");
    b.hit(id, 10.0, Vec3::Z);
    assert!(b.e.targets()[0].hp < hp);
}

#[test]
fn few_attack_at_once_and_they_do_attack() {
  for (count, most) in [(5, MAX_ATTACKERS), (CROWD, MAX_ATTACKERS + 1)] {
    let ring: Vec<_> = (0..count).map(|k| spawn(SpawnKind::Sentinel, (k as f32 * 1.05).sin() * 7.0, (k as f32 * 1.05).cos() * 7.0, 1)).collect();
    let mut b = Bench::new(&ring);
    b.trigger(1);
    b.run(15.0);
    assert_eq!(b.most_attackers, most);
    assert!(b.hurts() >= 3, "a still player gets hit: {}", b.hurts());
  }
}

#[test]
fn every_telegraph_can_be_read() {
    for a in [Attack::Swipe, Attack::Backswing, Attack::Bolt, Attack::Slam, Attack::Bash] {
        assert!(timing(a).windup >= 0.45, "{a:?}");
    }
    for kind in [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Captain, SpawnKind::Hound] {
        for a in [Attack::Swipe, Attack::Backswing, Attack::Bolt, Attack::Lunge] {
            assert!(guardian::timing_of(kind, a).windup >= 0.45, "{kind:?} {a:?}");
        }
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
    for n in 1..=2 {
        assert!(b.run_until(30.0, |b| b.e.grapple_anchor().is_some()), "it must overload by itself");
        assert_eq!(b.e.armour().map(|a| (a.off(), a.count, a.loose.is_some())), Some((n - 1, 2, true)));
        b.yank();
        assert_eq!(b.e.armour().map(|a| a.off()), Some(n));
    }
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
        assert!(b.run_until(5.0, |b| b.e.guardians[0].mode == Mode::Search), "{kind:?} {:?}", b.e.guardians[0].mode);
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
    assert!((b.e.targets()[0].hp - (240.0 - 10.0 - 18.0 * 1.25) / 240.0).abs() < 1e-3);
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

// ---------- People and dogs of the harbour ----------

const RAIDERS: [SpawnKind; 4] = [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Captain, SpawnKind::Hound];
impl Bench {
    fn heard(&self, s: Sfx) -> usize {
        self.log.iter().filter(|e| matches!(e, Event::Sfx(x, _) if *x == s)).count()
    }
}

#[test]
fn raiders_are_not_there_until_their_zone_calls() {
    for kind in RAIDERS {
        let mut b = Bench::new(&[spawn(kind, 0.0, 6.0, 1)]);
        b.run(2.0);
        assert_eq!(b.e.guardians[0].mode, Mode::Dormant, "{kind:?}");
        assert_eq!((b.e.alive(), b.e.targets().len()), (0, 0), "{kind:?}");
        b.trigger(1);
        assert!(b.e.in_combat() && b.e.guardians[0].dissolve() > 0.5, "no stones to put together: {kind:?}");
        b.run(1.0);
        assert_eq!(b.e.guardians[0].dissolve(), 0.0, "{kind:?}");
    }
}

#[test]
fn every_raider_attacks_with_a_warning() {
    for kind in RAIDERS {
        let mut b = Bench::new(&[spawn(kind, 0.0, 8.0, 1)]);
        b.trigger(1);
        let mut warned = 0.0f32;
        let hit = (0..(12.0 / STEP) as u32).any(|_| {
            b.step(vec![]);
            let g = &b.e.guardians[0];
            warned = if g.mode == Mode::Windup { g.t } else if g.mode == Mode::Strike || !b.e.hazards.bolts.is_empty() { warned } else { warned.min(9.0) };
            b.hurts() > 0
        });
        assert!(hit && warned >= 0.44, "{kind:?}: hit {hit} after a warning of {warned} s");
    }
}

#[test]
fn a_leap_misses_whoever_steps_aside() {
    let mut b = Bench::new(&[spawn(SpawnKind::Hound, 0.0, 9.0, 1)]);
    b.trigger(1);
    assert!(b.run_until(6.0, |b| b.e.guardians[0].mode == Mode::Strike));
    b.player = Quat::from_rotation_y(b.e.guardians[0].yaw) * vec3(2.2, 0.0, 0.0);
    b.run(0.9);
    assert_eq!(b.hurts(), 0);
}

#[test]
fn people_fall_and_dogs_run_and_neither_breaks_into_stones() {
    for kind in RAIDERS {
        let mut b = Bench::new(&[spawn(kind, 0.0, 6.0, 1)]);
        b.trigger(1);
        b.run(0.5);
        let from = b.e.guardians[0].pos;
        b.hit(b.e.guardians[0].id, 5000.0, Vec3::Z);
        assert!(b.e.targets().is_empty() && b.e.alive() == 0, "{kind:?}");
        if kind == SpawnKind::Hound {
            b.run(0.8);
            assert!(b.e.guardians[0].pos.distance(from) < 3.5, "first it rolls over the floor");
            b.run(0.4);
        }
        b.run(1.5);
        let g = &b.e.guardians[0];
        assert_eq!(g.dissolve(), 0.0, "{kind:?} is still to be seen");
        if kind == SpawnKind::Hound {
            assert!(g.mode == Mode::Flee && g.pos.distance(from) > 6.0, "{:?} {}", g.mode, g.pos.distance(from));
        } else {
            assert!(g.mode == Mode::Dying && g.pos.distance(from) < 1.0, "{kind:?}");
        }
        b.run(5.0);
        assert_eq!(b.e.guardians[0].mode, Mode::Gone, "{kind:?}");
        assert_eq!((b.heard(Sfx::EnemyDie), b.heard(Sfx::EnemyHit), b.heard(Sfx::EnemyAlert)), (0, 0, 0));
        assert!(!b.log.iter().any(|e| matches!(e, Event::Burst(Burst::Magic | Burst::Explosion, ..))), "{kind:?}");
        assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(_))).count(), 1);
    }
}

/// Cover stops a blade, and the cover hears of it once per swing.
#[test]
fn a_swing_that_cover_stops_is_told() {
    let mut b = Bench::new(&[spawn(SpawnKind::Thug, 0.0, 5.0, 1)]);
    b.trigger(1);
    let told = |b: &Bench| b.log.iter().filter(|e| matches!(e, Event::Swing { .. })).count();
    assert!(b.run_until(12.0, |b| b.e.guardians[0].mode == Mode::Strike));
    let g = &b.e.guardians[0];
    let at = (g.pos + b.player) * 0.5;
    b.ph.add_box(at.with_y(1.2), vec3(0.3, 1.2, 0.1), Quat::from_rotation_y(g.yaw), Surface::Wood);
    b.ph.step(STEP);
    let hurts = b.hurts();
    assert!(b.run_until(1.5, |b| b.e.guardians[0].mode != Mode::Strike));
    assert!(b.hurts() == hurts && (1..=2).contains(&told(&b)), "{} {}", b.hurts(), told(&b));
}

#[test]
fn a_gunner_reloads_behind_cover_and_comes_out_again() {
    let mut b = Bench::new(&[spawn(SpawnKind::Gunner, 0.0, 10.0, 1)]);
    for x in [-3.0, 3.0] {
        b.ph.add_box(vec3(x, 1.2, 8.6), vec3(1.0, 1.2, 0.4), Quat::IDENTITY, Surface::Stone);
    }
    b.ph.step(STEP);
    b.trigger(1);
    let shots = |b: &Bench| b.heard(Sfx::Gunshot);
    assert!(b.run_until(6.0, |b| shots(b) == 1));
    let hidden = |b: &Bench| !steer::visible(&b.ph, b.player + Vec3::Y * 1.4, b.e.guardians[0].pos + Vec3::Y * 1.2);
    assert!(b.run_until(3.0, hidden), "stays in the open at {}", b.e.guardians[0].pos);
    assert!(b.run_until(12.0, |b| shots(b) >= 3), "never shoots again");
}

/// How long the captain lasts against somebody who shoots half of the time and keeps moving.
#[test]
fn the_captain_is_a_long_fight_with_openings() {
    let mut b = Bench::new(&[spawn(SpawnKind::Captain, 0.0, 8.0, 1)]);
    b.trigger(1);
    b.run(0.2);
    let id = b.e.guardians[0].id;
    let (mut seconds, mut modes, mut attacks, mut phases) = (0.0, vec![], vec![], vec![]);
    while b.e.alive() > 0 && seconds < 200.0 {
        seconds += STEP;
        let a = seconds * 0.35;
        b.player = vec3(a.sin(), 0.0, a.cos()) * 7.0;
        let g = &b.e.guardians[0];
        if !modes.contains(&g.mode) { modes.push(g.mode) }
        if g.mode == Mode::Strike && !attacks.contains(&g.attack) { attacks.push(g.attack) }
        phases.extend(b.e.boss().map(|x| x.2).filter(|p| phases.last() != Some(p)));
        // Seven shots per second while she fires.
        let fires = seconds % 6.0 < 3.0 && (seconds / STEP) as u32 % 9 == 0;
        if fires { b.hit(id, 10.0, Vec3::Z) } else { drop(b.step(vec![])) }
    }
    let shots = b.heard(Sfx::Blunderbuss);
    println!("the captain lasts {seconds:.0} s and shoots {shots} times");
    assert!(shots as f32 > seconds / 12.0, "only {shots} shots in {seconds} s");
    assert!((50.0..110.0).contains(&seconds), "{seconds} s");
    assert!(modes.contains(&Mode::Evade) && modes.contains(&Mode::Recover), "{modes:?}");
    assert!(attacks.contains(&Attack::Bolt) && attacks.contains(&Attack::Swipe), "{attacks:?}");
    assert_eq!(phases, [1, 2]);
    assert!(b.e.boss().is_none());
    // Against somebody who stays close he goes through his whole combination, and then he is open.
    let mut b = Bench::new(&[spawn(SpawnKind::Captain, 0.0, 3.0, 1)]);
    b.trigger(1);
    assert!(b.run_until(20.0, |b| b.e.guardians[0].attack == Attack::Lunge && b.e.guardians[0].mode == Mode::Recover));
    assert!(guardian::timing_of(SpawnKind::Captain, Attack::Lunge).recover > 1.5);
}

/// On a wharf with crates he does not run after her all the time: he hides to load, shoots all along the fight, and gets away from her.
#[test]
fn the_captain_uses_his_cover_and_his_weapon_until_the_end() {
    let mut b = Bench::new(&[spawn(SpawnKind::Captain, 0.0, 9.0, 1)]);
    for (x, z) in [(-6.0, 4.0), (6.0, 5.0), (-5.0, -5.0), (6.0, -6.0), (0.0, 11.0), (0.0, -11.0)] {
        b.ph.add_box(vec3(x, 0.7, z), vec3(0.8, 0.7, 0.7), Quat::IDENTITY, Surface::Wood);
    }
    b.ph.step(STEP);
    b.trigger(1);
    let (mut close, mut hidden, mut leaps, mut last, mut stretches, mut since) = (0, 0, 0, Mode::Hunt, vec![], 0.0);
    let steps = (60.0 / STEP) as u32;
    let mut a = 0.0f32;
    for n in 0..steps {
        a += STEP * 0.45;
        b.player = vec3(a.sin(), 0.0, a.cos()) * 3.0;
        let id = b.e.guardians[0].id;
        let seen = steer::visible(&b.ph, b.player + Vec3::Y * 1.4, b.e.guardians[0].center());
        let before = b.heard(Sfx::Blunderbuss);
        if n % 9 == 0 && seen && n % 360 < 200 { b.hit(id, 3.0, Vec3::Z) } else { drop(b.step(vec![])) }
        since += STEP;
        if b.heard(Sfx::Blunderbuss) > before { stretches.push(std::mem::take(&mut since)) }
        let g = &b.e.guardians[0];
        assert!(g.hunting() && g.pos.is_finite(), "he never gives up");
        close += u32::from(flat_distance(g.pos, b.player) < 3.5);
        hidden += u32::from(g.ducking());
        leaps += u32::from(g.mode == Mode::Evade && last != Mode::Evade);
        last = g.mode;
    }
    let share = |n: u32| n as f32 / steps as f32;
    println!("close {:.2}, hidden {:.2}, {leaps} leaps, {} shots, longest wait {:.1} s", share(close), share(hidden), stretches.len(), stretches.iter().fold(since, |m, s| m.max(*s)));
    assert!(share(close) < 0.45, "always at her heels: {}", share(close));
    assert!((0.04..0.45).contains(&share(hidden)), "hides {} of the time", share(hidden));
    assert!(leaps >= 5 && stretches.len() >= 6 && stretches.iter().all(|s| *s < 18.0) && since < 18.0, "{leaps} leaps, shots after {stretches:?}");
}
fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    steer::flat(a - b).length()
}

/// She runs away, hides, and comes back: he still counts, so the wharf is not won without beating him.
#[test]
fn the_captain_counts_until_he_is_beaten() {
    let mut b = Bench::new(&[spawn(SpawnKind::Captain, 0.0, 8.0, 1)]);
    b.ph.add_box(vec3(0.0, 2.0, -12.0), vec3(6.0, 2.0, 0.3), Quat::IDENTITY, Surface::Stone);
    b.ph.step(STEP);
    b.trigger(1);
    for (at, cover) in [(vec3(0.0, 0.0, -14.0), 1.0), (vec3(0.0, 0.0, -80.0), 0.0), (vec3(0.0, 9.0, 0.0), 0.0), (vec3(25.0, 0.0, 25.0), 1.0)] {
        (b.player, b.e.cover) = (at, cover);
        for _ in 0..12 {
            b.run(1.0);
            assert_eq!(b.e.alive(), 1, "{at}");
            assert!(b.e.guardians[0].hunting());
        }
    }
    let id = b.e.guardians[0].id;
    b.player = Vec3::ZERO;
    b.hit(id, 9000.0, Vec3::Z);
    assert_eq!(b.e.alive(), 0);
    assert!(b.e.drops.iter().any(|d| d.kind == Pickup::Blunderbuss), "he leaves his weapon to her");
    b.run(4.0);
    assert!(b.log.iter().any(|e| matches!(e, Event::Pickup(Pickup::Blunderbuss))));
}

#[test]
fn whoever_falls_leaves_loads_once_she_can_use_them() {
    for has in [false, true] {
        let mut b = Bench::new(&[spawn(SpawnKind::Gunner, 0.0, 6.0, 1), spawn(SpawnKind::Captain, 9.0, 6.0, 1)]);
        b.e.loads = has;
        b.trigger(1);
        let ids = [0, 1].map(|k| b.e.guardians[k].id);
        for id in ids {
            b.hit(id, 9000.0, Vec3::Z);
        }
        let count = |k: Pickup| b.e.drops.iter().filter(|d| d.kind == k).count();
        assert_eq!((count(Pickup::Loads) > 0, count(Pickup::Blunderbuss)), (has, usize::from(!has)));
    }
}

#[test]
fn raiders_on_watch_walk_their_rounds_and_can_be_taken_from_behind() {
    for kind in [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Hound] {
        let mut b = on_watch(&[(kind, 0.0)]);
        b.e.watches = vec![(0, Watch::Round(vec3(-6.0, 0.0, 6.0), vec3(6.0, 0.0, 6.0)))];
        b.e.populate(&[spawn(kind, 0.0, 6.0, 1)]);
        b.trigger(1);
        hide(&mut b, vec3(25.0, 0.0, 25.0), true, 1.0);
        let from = b.e.guardians[0].pos;
        assert!(b.run_until(8.0, |b| b.e.guardians[0].pos.distance(from) > 3.0), "{kind:?} does not move");
        assert!(b.heard(Sfx::StepStone) > 1);
        let g = &b.e.guardians[0];
        assert!(g.on_rounds() && !b.e.in_combat());
        let id = g.id;
        b.step(vec![Event::Sfx(Sfx::MeleeHit, Vec3::ZERO), Event::HitEnemy { id, amount: 18.0, at: Vec3::Y, dir: Vec3::Z }]);
        assert_eq!(b.e.alive(), 0, "{kind:?} gets up again");
    }
}

// ---------- Simurgh ----------

fn bird_fight() -> Bench {
    let mut b = Bench::new(&[Spawn { pos: vec3(0.0, 7.0, 9.0), ..spawn(SpawnKind::Simurgh, 0.0, 9.0, 7) }]);
    b.trigger(7);
    b.run(4.0);
    b
}
/// Shoots whatever is open as the guns would, and circles so that it gets hit now and then at most.
fn shoot_bird(b: &mut Bench, grapple: bool, lamp: bool) -> f32 {
    let mut spent = 0.0;
    for n in 0..(300.0 / STEP) as u32 {
        let t = n as f32 * STEP;
        b.player = yaw_dir(t * 0.5) * 7.0;
        let chest = b.player + Vec3::Y * 1.4;
        let eyes = b.e.bird.as_ref().map(|x| x.rig.joint(simurgh::piece::HEAD).pos);
        b.e.torch = eyes.filter(|_| lamp).map(|e| Torch { pos: chest, dir: (e - chest).normalize() });
        let ev = match b.e.targets().first() {
            Some(t) if n % 14 == 0 => vec![Event::HitEnemy { id: t.id, amount: 11.0, at: t.pos, dir: (t.pos - chest).normalize() }],
            _ => vec![],
        };
        b.step(ev);
        if grapple && b.e.grapple_anchor().is_some() {
            let mut ev = vec![];
            b.e.yank(&b.ph, &mut ev);
            b.log.extend(ev);
        }
        spent = t;
        if b.e.bird.as_ref().unwrap().mode == simurgh::Mode::Gone {
            break;
        }
    }
    spent
}

#[test]
fn simurgh_falls_to_shots_alone_and_sooner_with_the_grapple_and_the_lamp() {
    let times = [(false, false), (true, false), (true, true)].map(|(grapple, lamp)| {
        let mut b = bird_fight();
        let t = shoot_bird(&mut b, grapple, lamp);
        assert_eq!(b.e.bird.as_ref().unwrap().mode, simurgh::Mode::Gone, "it still flies after {t} s");
        assert_eq!(b.log.iter().filter(|e| matches!(e, Event::EnemyDied(_))).count(), 1);
        assert!(b.e.targets().is_empty() && !b.e.in_combat() && b.e.gloom() == 0.0);
        t
    });
    println!("simurgh: shots {:.0} s, grapple {:.0} s, lamp {:.0} s", times[0], times[1], times[2]);
    assert!(times[1] < times[0] && times[2] < times[0], "{times:?}");
    assert!((70.0..280.0).contains(&times[0]) && times[2] > 55.0, "{times:?}");
}

#[test]
fn simurgh_attacks_only_who_stays_and_never_leaves_its_sky() {
    let mut b = bird_fight();
    b.e.bird.as_mut().unwrap().phase = 2;
    for _ in 0..(50.0 / STEP) as u32 {
        b.step(vec![]);
        let p = b.e.bird.as_ref().unwrap().pos;
        assert!(p.is_finite() && p.with_y(0.0).length() < 24.0 && (0.8..14.0).contains(&p.y), "{p}");
    }
    assert!(b.hurts() >= 4, "hit only {} times", b.hurts());
}

#[test]
fn a_pillar_shelters_from_its_gale() {
    let mut b = bird_fight();
    let bird = b.e.bird.as_mut().unwrap();
    (bird.mode, bird.t, bird.pos) = (simurgh::Mode::Gale, 2.5, vec3(0.0, 4.0, 12.0));
    let open = bird.gale(Vec3::ZERO, &b.ph);
    assert!(open.length() > 8.0 && open.z < 0.0, "{open}");
    b.ph.add_box(vec3(0.0, 2.0, 2.0), vec3(0.8, 2.0, 0.8), Quat::IDENTITY, Surface::Stone);
    b.ph.step(STEP);
    assert_eq!(b.e.bird.as_ref().unwrap().gale(Vec3::ZERO, &b.ph), Vec3::ZERO);
}
