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
