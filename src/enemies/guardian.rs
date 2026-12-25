//! Sentinel, Archer and Brute: decisions, movement and damage.
use super::{
    Field, Tokens,
    bodies::{self, Act, Attack, Stance},
    forge::hash,
    hazards::{Bolt, Hazards},
    rig::{Joint, Rig, Stepper, heap, smooth},
    steer::{self, angle_diff, flat, turn_towards},
};
use crate::{types::*, world::SpawnKind};

const ASSEMBLE: f32 = 1.25;
const DYING: f32 = 1.9;
const SIGHT: f32 = 17.0;
const LEASH: f32 = 42.0;
/// Extra reach that still counts as a close call for the perfect dodge.
const NEAR: f32 = 1.3;
pub const BOLT_SPEED: f32 = 23.0;
/// The archer stops tracking this long before shooting, so sidestepping works.
const AIM_LOCK: f32 = 0.3;

/// Phases of an attack, in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub windup: f32,
    pub active: f32,
    pub recover: f32,
    pub damage: f32,
}
pub const fn timing(a: Attack) -> Timing {
    match a {
        Attack::Swipe => Timing { windup: 0.62, active: 0.2, recover: 0.95, damage: 0.14 },
        Attack::Backswing => Timing { windup: 0.48, active: 0.2, recover: 1.1, damage: 0.14 },
        Attack::Bolt => Timing { windup: 1.15, active: 0.12, recover: 0.6, damage: 0.12 },
        Attack::Slam => Timing { windup: 1.0, active: 0.2, recover: 1.7, damage: 0.26 },
        Attack::Bash => Timing { windup: 0.6, active: 0.2, recover: 0.8, damage: 0.14 },
    }
}
const SLAM_WAVE: f32 = 0.16;
const SLAM_RADIUS: f32 = 2.3;

#[derive(Clone, Copy, Debug)]
struct Stats {
    hp: f32,
    poise: f32,
    shield: f32,
    radius: f32,
    center: f32,
    speed: f32,
    stiff: f32,
}
const fn stats(kind: SpawnKind) -> Stats {
    match kind {
        SpawnKind::Archer => Stats { hp: 75.0, poise: 32.0, shield: 0.0, radius: 0.5, center: 1.45, speed: 3.0, stiff: 13.0 },
        SpawnKind::Brute => Stats { hp: 300.0, poise: 130.0, shield: 120.0, radius: 1.0, center: 1.6, speed: 1.9, stiff: 15.0 },
        _ => Stats { hp: 110.0, poise: 45.0, shield: 0.0, radius: 0.55, center: 1.25, speed: 4.1, stiff: 17.0 },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// A heap of stones waiting for its zone to be triggered.
    #[default]
    Dormant,
    Assemble,
    Patrol,
    Hunt,
    /// Owns an attack token and closes in.
    Engage,
    Windup,
    Strike,
    Recover,
    Stagger,
    Dying,
    Gone,
}

#[derive(Clone, Debug)]
pub struct Guardian {
    pub id: u32,
    pub kind: SpawnKind,
    pub zone: u32,
    pub mode: Mode,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub shield: f32,
    pub attack: Attack,
    /// Seconds in the current mode.
    pub t: f32,
    pub flash: f32,
    /// Point the archer shoots at.
    pub aim: Vec3,
    pub rig: Rig,
    home: Vec3,
    vel: Vec3,
    poise: f32,
    guard: f32,
    cooldown: f32,
    clock: f32,
    side: f32,
    strafe: f32,
    rolls: u32,
    hit_done: bool,
    stepper: Stepper,
}

impl Guardian {
    pub fn new(id: u32, kind: SpawnKind, zone: u32, home: Vec3, yaw: f32) -> Self {
        let s = stats(kind);
        let count = match kind {
            SpawnKind::Archer => bodies::archer::COUNT,
            SpawnKind::Brute => bodies::brute::COUNT,
            _ => bodies::sentinel::COUNT,
        };
        let spread = if kind == SpawnKind::Brute { 1.3 } else { 0.75 };
        let mut g = Self {
            id, kind, zone, home, yaw, pos: home, mode: Mode::Dormant, hp: s.hp, shield: s.shield, attack: Attack::Swipe, t: 0.0, flash: 0.0,
            aim: home, rig: Rig::new(&heap(count, home, spread, id), home), vel: Vec3::ZERO, poise: s.poise, guard: 0.0, cooldown: 0.0,
            clock: id as f32 * 1.7, side: 1.0, strafe: 1.0, rolls: id, hit_done: false,
            stepper: Stepper::new([home; 2], 0.32, 0.3, 0.42),
        };
        g.stepper.feet = g.ideal_feet();
        g.strafe = if g.roll() > 0.5 { 1.0 } else { -1.0 };
        g
    }

    /// Next deterministic random value of this guardian.
    fn roll(&mut self) -> f32 {
        self.rolls = self.rolls.wrapping_add(0x9E37);
        hash(self.rolls)
    }
    fn go(&mut self, mode: Mode) {
        self.mode = mode;
        self.t = 0.0;
    }

    pub fn awake(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Dying | Mode::Gone)
    }
    pub fn hunting(&self) -> bool {
        self.awake() && self.mode != Mode::Patrol
    }
    pub fn center(&self) -> Vec3 {
        if self.awake() && self.mode != Mode::Assemble { self.rig.joint(0).pos } else { self.pos + Vec3::Y * stats(self.kind).center }
    }
    pub fn radius(&self) -> f32 {
        stats(self.kind).radius
    }
    pub fn health(&self) -> f32 {
        (self.hp / stats(self.kind).hp).max(0.0)
    }
    pub fn target(&self) -> Target {
        Target { id: self.id, pos: self.center(), radius: self.radius() + 0.1, hp: self.health(), boss: false }
    }
    /// 0..1 dissolve amount for the renderer.
    pub fn dissolve(&self) -> f32 {
        if self.mode == Mode::Dying { smooth((self.t - 0.75) / (DYING - 0.8)) } else { 0.0 }
    }
    /// Charge shown by the core: 0 at rest, 1 at the instant of the blow.
    pub fn charge(&self) -> f32 {
        match self.mode {
            Mode::Windup => (self.t / self.timing().windup).min(1.0),
            Mode::Strike => 1.0,
            _ => 0.0,
        }
    }
    /// Side (1 = from right to left) and progress of a cut in the air, for its trail.
    pub fn cutting(&self) -> Option<(f32, f32)> {
        let dir = match self.attack {
            Attack::Swipe => 1.0,
            Attack::Backswing => -1.0,
            _ => return None,
        };
        let t = match self.mode {
            Mode::Strike => self.t,
            Mode::Recover => self.t + self.timing().active,
            // A chained cut keeps the trail of the first one out of the way.
            _ => return None,
        };
        let k = t / (self.timing().active + 0.16);
        (k < 1.0).then_some((dir, k))
    }
    pub fn timing(&self) -> Timing {
        timing(self.attack)
    }
    /// Seconds until an archer that is charging lets go; `None` otherwise.
    pub fn drawing(&self) -> Option<f32> {
        (self.mode == Mode::Windup && self.attack == Attack::Bolt).then(|| self.timing().windup - self.t)
    }
    pub fn muzzle(&self) -> Vec3 {
        bodies::bow_grip(self.rig.joint(bodies::archer::LIMB), self.rig.joint(bodies::archer::LIMB + 1))
    }
    pub fn blade_tip(&self) -> Vec3 {
        self.rig.joint(bodies::sentinel::BLADE).point(Vec3::Y * 1.05)
    }

    pub fn wake(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant {
            self.go(Mode::Assemble);
            f.sfx(Sfx::EnemyAlert, self.pos);
            f.burst(Burst::Magic, self.pos + Vec3::Y * 0.8, Vec3::Y);
            f.burst(Burst::Dust, self.pos, Vec3::Y);
        }
    }

    pub fn update(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        self.t += f.dt;
        self.clock += f.dt;
        self.cooldown -= f.dt;
        self.guard -= f.dt;
        self.flash = (self.flash - f.dt * 11.0).max(0.0);
        self.poise = (self.poise + f.dt * 9.0).min(stats(self.kind).poise);
        match self.mode {
            Mode::Dormant | Mode::Gone => {}
            Mode::Assemble if self.t > ASSEMBLE => {
                self.cooldown = 0.3 + 0.7 * self.roll();
                let far = flat(f.player - self.pos).length() > SIGHT;
                self.go(if far { Mode::Patrol } else { Mode::Hunt });
            }
            Mode::Assemble => {}
            Mode::Patrol => self.patrol(f, crowd),
            Mode::Hunt => self.hunt(f, crowd, tokens, hz),
            Mode::Engage => self.engage(f, crowd, tokens, hz),
            Mode::Windup => self.windup(f, tokens),
            Mode::Strike => self.strike(f, tokens, hz),
            Mode::Recover => {
                self.brake(f);
                let wait = self.timing().recover;
                if self.t > wait {
                    self.cooldown = 0.7 + 1.1 * self.roll();
                    self.go(Mode::Hunt);
                }
            }
            Mode::Stagger => {
                self.brake(f);
                if self.t > 1.0 {
                    self.cooldown = 0.4;
                    self.go(Mode::Hunt);
                }
            }
            Mode::Dying => {
                if self.t > DYING {
                    self.go(Mode::Gone);
                }
            }
        }
        self.settle(f);
        self.animate(f);
    }

    // ---------- Decisions ----------

    fn patrol(&mut self, f: &mut Field, crowd: Vec3) {
        let to = f.player - self.pos;
        if flat(to).length() < SIGHT && to.y.abs() < 5.0 && steer::visible(f.ph, self.center(), f.player + Vec3::Y * 1.4) {
            f.sfx(Sfx::EnemyAlert, self.center());
            self.rig.kick(Vec3::Y * 1.6);
            return self.go(Mode::Hunt);
        }
        // Slow rounds between two points, with a pause to look around at each end.
        let leg = (self.clock * 0.22).fract();
        let end = if (self.clock * 0.22) as u32 % 2 == 0 { 1.0 } else { -1.0 };
        let goal = self.home + yaw_dir(self.id as f32 * 1.9) * 2.8 * end;
        let d = flat(goal - self.pos);
        let speed = if leg > 0.75 || d.length() < 0.3 { 0.0 } else { 1.2 };
        self.walk(f, d.normalize_or_zero() * speed + crowd);
        if speed > 0.0 {
            self.face(f, dir_yaw(d), 2.0);
        }
    }

    fn hunt(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        let to = flat(f.player - self.pos);
        let dist = to.length();
        if dist > LEASH {
            return self.go(Mode::Patrol);
        }
        let dir = to.normalize_or(yaw_dir(self.yaw));
        self.face(f, dir_yaw(dir), 5.0);
        let tangent = Vec3::Y.cross(dir) * self.strafe;
        let speed = self.speed();
        let level = (f.player.y - self.pos.y).abs() < 1.9;
        let want = match self.kind {
            SpawnKind::Archer => {
                let gap = if dist < 8.0 { -1.0 } else if dist > 14.0 { 1.0 } else { 0.0 };
                dir * gap * speed + tangent * 0.9
            }
            SpawnKind::Brute => dir * if dist > 2.6 { speed } else { 0.0 },
            _ => dir * (dist - 4.8).clamp(-2.0, speed) + tangent * 1.3,
        };
        self.walk(f, want + crowd);
        if self.t > 2.2 {
            self.t = 0.0;
            self.strafe *= if self.roll() > 0.45 { -1.0 } else { 1.0 };
        }
        if self.cooldown > 0.0 {
            return;
        }
        match self.kind {
            SpawnKind::Archer => {
                let sees = dist < 28.0 && steer::visible(f.ph, self.muzzle(), f.player + Vec3::Y * 1.2);
                if sees && tokens.take(self.id) {
                    self.aim = f.player + Vec3::Y * 1.1;
                    self.begin(Attack::Bolt, f, hz);
                }
            }
            SpawnKind::Brute if level && dist < 4.8 && tokens.take(self.id) => {
                let bash = self.shield > 0.0 && dist < 3.0 && self.roll() < 0.4;
                self.begin(if bash { Attack::Bash } else { Attack::Slam }, f, hz);
            }
            SpawnKind::Sentinel if level && dist < 13.0 && tokens.take(self.id) => self.go(Mode::Engage),
            _ => {}
        }
    }

    /// Sentinel charge towards the player.
    fn engage(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        let to = flat(f.player - self.pos);
        let dir = to.normalize_or(yaw_dir(self.yaw));
        self.face(f, dir_yaw(dir), 7.0);
        self.walk(f, dir * self.speed() * 1.15 + crowd * 0.4);
        if to.length() < 2.3 {
            self.begin(Attack::Swipe, f, hz);
        } else if self.t > 3.2 || (f.player.y - self.pos.y).abs() > 2.2 {
            tokens.release(self.id);
            self.cooldown = 1.0;
            self.go(Mode::Hunt);
        }
    }

    fn begin(&mut self, attack: Attack, f: &mut Field, hz: &mut Hazards) {
        self.attack = attack;
        self.hit_done = false;
        self.go(Mode::Windup);
        if attack == Attack::Slam {
            hz.marker(self.id, self.slam_point(), SLAM_RADIUS, timing(attack).windup + 0.08);
            f.sfx(Sfx::EnemyAlert, self.center());
        }
    }

    fn windup(&mut self, f: &mut Field, tokens: &mut Tokens) {
        let w = self.timing().windup;
        let left = w - self.t;
        self.brake(f);
        match self.attack {
            Attack::Bolt => {
                let chest = f.player + Vec3::Y * 1.1;
                if left > AIM_LOCK {
                    let lead = f.player_vel * (chest.distance(self.pos) / BOLT_SPEED) * 0.55;
                    self.aim = self.aim.lerp(chest + flat(lead).clamp_length_max(2.5), 1.0 - (-f.dt * 9.0).exp());
                }
                self.face(f, dir_yaw(self.aim - self.pos), 6.0);
            }
            // The slam is committed from the start: its marker does not move.
            Attack::Slam => {}
            _ if left > 0.15 => self.face(f, dir_yaw(f.player - self.pos), 3.2),
            _ => {}
        }
        let was = left + f.dt;
        if self.kind == SpawnKind::Sentinel && left <= 0.24 && was > 0.24 {
            f.burst(Burst::Sparkle, self.blade_tip(), Vec3::ZERO);
        }
        if left <= 0.0 {
            self.go(Mode::Strike);
        }
        debug_assert!(tokens.holds(self.id));
    }

    fn strike(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        let time = self.timing();
        let fwd = yaw_dir(self.yaw);
        match self.attack {
            Attack::Bolt if !self.hit_done => {
                self.hit_done = true;
                let from = self.muzzle();
                let dir = (self.aim - from).normalize_or(fwd);
                hz.bolts.push(Bolt { pos: from, vel: dir * BOLT_SPEED, life: 3.0, damage: time.damage });
                f.sfx(Sfx::EnemyShot, from);
                f.burst(Burst::Magic, from, dir);
            }
            Attack::Swipe | Attack::Backswing | Attack::Bash => {
                if self.t <= f.dt * 1.5 {
                    f.sfx(Sfx::MeleeSwing, self.center());
                }
                // Short lunge that never runs through the player.
                if flat(f.player - self.pos).length() > 1.25 {
                    self.shift(f, fwd * 6.0 * f.dt);
                }
                let reach = if self.attack == Attack::Bash { 2.7 } else { 2.5 };
                self.cut(f, reach, time.damage);
            }
            Attack::Slam if !self.hit_done && self.t > 0.1 => {
                self.hit_done = true;
                self.slam(f, hz, time.damage);
            }
            _ => {}
        }
        if self.t < time.active {
            return;
        }
        let close = flat(f.player - self.pos).length() < 4.0;
        if self.attack == Attack::Swipe && close && self.roll() < 0.5 {
            return self.begin(Attack::Backswing, f, hz);
        }
        tokens.release(self.id);
        self.go(Mode::Recover);
    }

    /// Frontal cut: one hit per swing.
    fn cut(&mut self, f: &mut Field, reach: f32, damage: f32) {
        let to = f.player - self.pos;
        let dist = flat(to).length();
        let front = angle_diff(self.yaw, dir_yaw(to)).abs() < 1.25;
        if to.y.abs() > 1.5 || self.hit_done {
            return;
        }
        if dist < reach + NEAR {
            *f.near_miss = true;
        }
        if dist < reach && front {
            self.hit_done = true;
            f.hurt(damage, self.pos);
            f.burst(Burst::Impact, f.player + Vec3::Y * 1.1, yaw_dir(self.yaw));
        }
    }

    fn slam_point(&self) -> Vec3 {
        self.pos + yaw_dir(self.yaw) * 1.9
    }
    fn slam(&mut self, f: &mut Field, hz: &mut Hazards, damage: f32) {
        let at = self.slam_point();
        hz.wave(at, 9.0, SLAM_WAVE);
        f.quake(at, 0.55);
        let to = f.player - at;
        if flat(to).length() < SLAM_RADIUS + NEAR && to.y.abs() < 1.8 {
            *f.near_miss = true;
            if flat(to).length() < SLAM_RADIUS {
                f.hurt(damage, at);
                // The blow already landed: its own wave must not hit again.
                if let Some(w) = hz.waves.last_mut() {
                    w.hit = true;
                }
            }
        }
    }

    // ---------- Damage ----------

    /// Applies a hit and returns the damage dealt. `dir` is the direction of travel.
    pub fn damage(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, amount: f32, at: Vec3, dir: Vec3) -> f32 {
        if matches!(self.mode, Mode::Dormant | Mode::Assemble | Mode::Dying | Mode::Gone) {
            return 0.0;
        }
        if self.mode == Mode::Patrol {
            f.sfx(Sfx::EnemyAlert, self.center());
            self.go(Mode::Hunt);
        }
        if self.blocks(dir) {
            return self.hit_shield(f, tokens, hz, amount, at, dir);
        }
        let from_behind = self.kind == SpawnKind::Brute && flat(dir).normalize_or_zero().dot(yaw_dir(self.yaw)) > 0.3;
        let dealt = amount * if from_behind { 1.7 } else { 1.0 };
        self.hp -= dealt;
        self.flash = 1.0;
        self.rig.kick(dir * (1.2 + amount * 0.05));
        f.sfx(Sfx::EnemyHit, at);
        f.burst(if from_behind { Burst::Magic } else { Burst::Impact }, at, -dir);
        if self.hp <= 0.0 {
            self.die(f, tokens, hz, dir);
            return dealt;
        }
        if self.guard <= 0.0 {
            self.poise -= dealt * if amount >= 30.0 { 1.6 } else { 1.0 };
            if self.poise <= 0.0 {
                self.stagger(f, tokens, hz, dir);
            }
        }
        dealt
    }

    /// The shield covers the front unless the brute is recovering from a blow.
    fn blocks(&self, dir: Vec3) -> bool {
        let open = matches!(self.mode, Mode::Recover | Mode::Stagger) || (self.mode == Mode::Strike && self.attack == Attack::Slam);
        self.shield > 0.0 && !open && flat(dir).normalize_or_zero().dot(yaw_dir(self.yaw)) < -0.3
    }
    fn hit_shield(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, amount: f32, at: Vec3, dir: Vec3) -> f32 {
        self.shield -= amount;
        f.burst(Burst::Sparkle, at, -dir);
        f.sfx(Sfx::EnemyHit, at);
        f.hint("combat.hint_shield");
        if self.shield <= 0.0 {
            self.rig.release(bodies::brute::SHIELD, dir * 4.0 + Vec3::Y * 3.0);
            f.burst(Burst::Explosion, at, -dir);
            self.stagger(f, tokens, hz, dir);
        }
        0.0
    }
    fn stagger(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, dir: Vec3) {
        tokens.release(self.id);
        hz.cancel(self.id);
        self.poise = stats(self.kind).poise;
        self.guard = 2.6;
        self.vel = flat(dir) * if self.kind == SpawnKind::Brute { 1.5 } else { 5.0 };
        self.rig.kick(dir * 4.0 + Vec3::Y * 1.5);
        self.go(Mode::Stagger);
        f.burst(Burst::Dust, self.pos, Vec3::Y);
    }
    fn die(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, dir: Vec3) {
        tokens.release(self.id);
        hz.cancel(self.id);
        let c = self.center();
        self.go(Mode::Dying);
        self.rig.shatter(c, flat(dir) * 1.8, if self.kind == SpawnKind::Brute { 3.6 } else { 2.8 });
        f.ev.push(Event::EnemyDied(self.id));
        f.sfx(Sfx::EnemyDie, c);
        f.burst(Burst::Explosion, c, Vec3::Y * 0.3);
        f.burst(Burst::Magic, c, Vec3::Y);
        f.ev.push(Event::Shake(0.2));
    }

    // ---------- Movement ----------

    fn speed(&self) -> f32 {
        let rage = if self.kind == SpawnKind::Brute && self.shield <= 0.0 { 1.5 } else { 1.0 };
        stats(self.kind).speed * rage
    }
    fn face(&mut self, f: &Field, yaw: f32, rate: f32) {
        self.yaw = turn_towards(self.yaw, yaw, rate * f.dt);
    }
    fn walk(&mut self, f: &mut Field, want: Vec3) {
        let speed = want.length();
        let goal = if speed > 0.05 { steer::steer(f.ph, self.pos, want / speed, self.radius(), &mut self.side) * speed } else { Vec3::ZERO };
        if speed > 0.05 && goal == Vec3::ZERO {
            self.strafe = -self.strafe;
        }
        self.vel += (goal - self.vel) * (1.0 - (-f.dt * 6.0).exp());
        self.shift(f, self.vel * f.dt);
    }
    fn brake(&mut self, f: &mut Field) {
        self.vel *= (-f.dt * 7.0).exp();
        self.shift(f, self.vel * f.dt);
    }
    /// Moves by `delta` only if the way is clear: inertia and lunges must respect edges too.
    fn shift(&mut self, f: &mut Field, delta: Vec3) {
        let len = delta.length();
        if len < 1e-5 {
            return;
        }
        if !steer::clear(f.ph, self.pos, delta / len, self.radius() * 0.7) {
            self.vel = Vec3::ZERO;
            return;
        }
        self.pos += delta;
        let apart = flat(self.pos - f.player);
        let min = self.radius() + 0.35;
        if apart.length() < min && (f.player.y - self.pos.y).abs() < 1.8 {
            self.pos -= delta;
        }
    }
    /// Follows the height of the floor softly.
    fn settle(&mut self, f: &Field) {
        if let Some(y) = steer::ground(f.ph, self.pos, 3.0) {
            self.pos.y += (y - self.pos.y).clamp(-6.0 * f.dt, 6.0 * f.dt);
        }
    }

    // ---------- Animation ----------

    fn ideal_feet(&self) -> [Vec3; 2] {
        [0.46, -0.46].map(|x| self.pos + Quat::from_rotation_y(self.yaw) * vec3(x, 0.0, 0.05))
    }

    fn animate(&mut self, f: &mut Field) {
        if self.kind == SpawnKind::Brute && self.awake() {
            self.stepper.time = if self.shield > 0.0 { 0.42 } else { 0.3 };
            if let Some(k) = self.stepper.update(f.dt, self.ideal_feet()) {
                f.sfx(Sfx::EnemyStep, self.stepper.feet[k]);
                f.burst(Burst::Dust, self.stepper.feet[k], Vec3::Y * 0.3);
            }
        }
        let gone = matches!(self.mode, Mode::Dormant | Mode::Gone);
        if gone {
            return;
        }
        let pose = self.pose(f.player);
        let base = stats(self.kind).stiff;
        // Assembling starts lazy and snaps into place, one piece after another.
        let (mode, t) = (self.mode, self.t);
        let stiff = |k: usize| match mode {
            Mode::Assemble => base * smooth((t - k as f32 * 0.05) / 0.7) * 0.8,
            Mode::Strike => base * 2.6,
            Mode::Windup => base * 1.3,
            Mode::Stagger => base * 0.55,
            _ => base,
        };
        self.rig.follow(f.dt, &pose, self.pos, self.pos.y, stiff);
    }

    fn pose(&self, player: Vec3) -> Vec<Joint> {
        let time = self.timing();
        let (act, span) = match self.mode {
            Mode::Windup => (Act::Windup, time.windup),
            Mode::Strike => (Act::Strike, time.active),
            Mode::Recover => (Act::Recover, time.recover),
            Mode::Stagger => (Act::Reel, 1.0),
            _ => (Act::Idle, 1.0),
        };
        let rot = Quat::from_rotation_y(self.yaw);
        let v = rot.inverse() * self.vel;
        let calm = self.mode == Mode::Patrol;
        let ahead = self.pos + yaw_dir(self.yaw + (self.clock * 0.7).sin() * 0.7) * 6.0 + Vec3::Y * 1.3;
        let look = if self.attack == Attack::Bolt && act != Act::Idle { self.aim } else if calm { ahead } else { player + Vec3::Y * 1.3 };
        let s = Stance {
            root: Joint::new(self.pos, rot), clock: self.clock, vel: vec2(v.x, v.z), act, attack: self.attack, k: (self.t / span).min(1.0), look,
            feet: self.stepper.feet, sway: self.stepper.sway(), shield: self.shield > 0.0,
        };
        match self.kind {
            SpawnKind::Archer => bodies::archer(&s),
            SpawnKind::Brute => bodies::brute(&s),
            _ => bodies::sentinel(&s),
        }
    }
}
