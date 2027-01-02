//! The Colossus: a seven-metre guardian fought in three phases.
//!
//! 1. Slams and sweeps. The wrist core shows while a fist is stuck in the ground.
//! 2. Three cores are exposed and boulders roll across the arena.
//! 3. After a double slam it overloads and its chest plates come loose. The hook tears them off, one after the other and for good, and the
//!    heart behind them takes the damage.
use super::{
    Field,
    hazards::{Boulder, Hazards, Marker, Shape},
    rig::{Joint, Rig, Stepper, basis, elbow, segment, smooth},
    steer::{self, angle_diff, flat, turn_towards},
    tear::{self, Armour, Tug, WARNING},
};
use crate::types::*;

/// Piece indices, shared with `models`.
pub mod piece {
    pub const PELVIS: usize = 0;
    pub const SPINE: usize = 1;
    pub const PLATE: usize = 2; // left, right
    pub const HEART: usize = 4;
    pub const HEAD: usize = 5;
    pub const HALO: usize = 6;
    pub const PAULDRON: usize = 7;
    pub const UPPER: usize = 9;
    pub const FORE: usize = 11;
    pub const HAND: usize = 13;
    pub const THIGH: usize = 15;
    pub const FOOT: usize = 17;
    pub const CORE: usize = 19; // left shoulder, right shoulder, belly
    pub const WRIST: usize = 22;
    pub const COUNT: usize = 24;
}
/// Target parts, added to the boss id.
pub mod part {
    pub const BODY: u32 = 0;
    pub const WRIST: u32 = 1;
    pub const CORE: u32 = 3;
    pub const HEART: u32 = 6;
}
use piece::*;

/// Health points of each phase.
pub const PHASE_HP: [f32; 3] = [480.0, 420.0, 520.0];
const CORE_HP: f32 = PHASE_HP[1] / 3.0;
const HAND_SIDE: [f32; 2] = [1.0, -1.0];

pub const SLAM_WINDUP: f32 = 1.1;
pub const SWEEP_WINDUP: f32 = 0.95;
pub const BOULDER_WINDUP: f32 = 1.0;
pub const DOUBLE_WINDUP: f32 = 1.3;
const SLAM_STRIKE: f32 = 0.16;
const SLAM_STUCK: f32 = 2.0;
const SLAM_RADIUS: f32 = 2.5;
const SLAM_REACH: f32 = 9.0;
const SWEEP_TIME: f32 = 0.5;
const SWEEP_REACH: std::ops::Range<f32> = 2.4..7.6;
/// Half angle of the warned area.
pub const SWEEP_HALF: f32 = 1.75;
const SWEEP_HEIGHT: f32 = 1.0;
const THROW_GAP: f32 = 0.6;
const THROWS: u32 = 3;
const OVERLOAD: f32 = 8.0;
const EXPOSED: f32 = 5.5;
const AWAKEN: f32 = 3.4;
const SHIFT: f32 = 2.6;
const BLAST: f32 = 4.2;
const DEATH: f32 = 6.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Dormant,
    Awaken,
    Stalk,
    /// Index of the hand that attacks.
    Slam(usize),
    Sweep(usize),
    Boulders,
    Double,
    /// Kneeling with the chest plates loose: the hook can tear them off.
    Overload,
    Exposed,
    Rise,
    /// Invulnerable roar between phases.
    Shift,
    Dying,
    Gone,
}

#[derive(Clone, Debug)]
pub struct Colossus {
    pub id: u32,
    pub zone: u32,
    pub mode: Mode,
    pub t: f32,
    /// 1, 2 or 3.
    pub phase: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub cores: [f32; 3],
    pub flash: f32,
    pub rig: Rig,
    seg: f32,
    vel: Vec3,
    clock: f32,
    cooldown: f32,
    pattern: u32,
    /// Slam target, locked shortly before the blow.
    aim: Vec3,
    side: f32,
    hit_done: bool,
    thrown: u32,
    stepper: Stepper,
    /// The hook in one of its plates.
    pub(super) tug: Option<Tug>,
    /// Seconds since the plate that is next came loose.
    rattle: f32,
    /// Seconds until it cries out.
    cry: f32,
}

impl Colossus {
    pub fn new(id: u32, zone: u32, pos: Vec3, yaw: f32) -> Self {
        let mut c = Self {
            id, zone, pos, yaw, mode: Mode::Dormant, t: 0.0, phase: 1, cores: [CORE_HP; 3], flash: 0.0, rig: Rig::default(), seg: PHASE_HP[0],
            vel: Vec3::ZERO, clock: 0.0, cooldown: 0.0, pattern: 0, aim: pos, side: 1.0, hit_done: false, thrown: 0,
            stepper: Stepper::new([pos; 2], 1.0, 0.75, 0.7), tug: None, rattle: 0.0, cry: 0.0,
        };
        c.stepper.feet = c.ideal_feet();
        c.rig = Rig::new(&c.pose(pos + yaw_dir(yaw)), pos);
        c
    }
    fn go(&mut self, mode: Mode) {
        self.mode = mode;
        self.t = 0.0;
        self.hit_done = false;
        self.rattle = 0.0;
    }

    // ---------- Queries ----------

    pub fn awake(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Gone)
    }
    pub fn fighting(&self) -> bool {
        self.awake() && !(self.mode == Mode::Dying && self.t > BLAST)
    }
    pub fn health(&self) -> f32 {
        if self.mode == Mode::Dying || self.mode == Mode::Gone {
            return 0.0;
        }
        let k = self.phase as usize - 1;
        ((2 - k) as f32 + (self.seg / PHASE_HP[k]).clamp(0.0, 1.0)) / 3.0
    }
    fn vulnerable(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Awaken | Mode::Shift | Mode::Dying | Mode::Gone)
    }
    /// Fist stuck in the ground after a slam.
    pub fn stuck_hand(&self) -> Option<usize> {
        match self.mode {
            Mode::Slam(h) if (0.0..SLAM_STUCK - 0.2).contains(&(self.t - self.windup() - SLAM_STRIKE)) => Some(h),
            _ => None,
        }
    }
    /// The chest plate that is loose now: the left one goes first.
    pub fn loose_plate(&self) -> Option<usize> {
        (self.mode == Mode::Overload && self.phase == 3).then(|| (PLATE..HEART).find(|k| !self.rig.is_gone(*k))).flatten()
    }
    /// The ring on it, once it has rattled long enough to be seen.
    pub fn anchor(&self) -> Option<Vec3> {
        self.loose_plate().filter(|_| self.rattle > WARNING).map(|k| self.ring(k))
    }
    pub fn ring(&self, plate: usize) -> Vec3 {
        self.rig.joint(plate).point(RING_AT * vec3(HAND_SIDE[plate - PLATE], 1.0, 1.0))
    }
    /// How far the plates stand off, for the light behind them.
    pub fn leak(&self) -> f32 {
        smooth(self.rattle / 0.45)
    }
    /// Chest plates that are off.
    pub fn bared(&self) -> usize {
        (PLATE..HEART).filter(|k| self.rig.is_gone(*k)).count()
    }
    pub fn armour(&self) -> Option<Armour> {
        (self.phase == 3).then(|| Armour::of(&self.rig, &[PLATE, PLATE + 1], self.loose_plate().filter(|_| self.rattle > 0.0)))
    }
    pub fn heart_open(&self) -> bool {
        self.mode == Mode::Exposed && self.t > 0.25
    }
    /// What a shot at the heart is worth: nothing behind the plates, a little through the hole, and most while it kneels with its chest open.
    fn heart_worth(&self) -> f32 {
        match (self.phase, self.bared()) {
            (3, _) if self.heart_open() => 1.6,
            (3, 1) if self.mode == Mode::Overload => 0.8,
            (3, 2) => 0.45,
            _ => 0.0,
        }
    }
    pub fn core_alive(&self, k: usize) -> bool {
        self.phase == 2 && self.cores[k] > 0.0
    }
    pub fn dissolve(&self) -> f32 {
        if self.mode == Mode::Dying { smooth((self.t - BLAST - 0.5) / 1.4) } else { 0.0 }
    }
    /// 0..1 progress of the telegraph; fades once the blow is spent.
    pub fn charge(&self) -> f32 {
        let (w, spent) = match self.mode {
            Mode::Slam(_) => (self.windup(), SLAM_STRIKE),
            Mode::Double => (self.windup(), SLAM_STRIKE + 0.75),
            Mode::Sweep(_) => (self.windup(), SWEEP_TIME),
            Mode::Boulders => (self.windup(), THROW_GAP * THROWS as f32),
            _ => return 0.0,
        };
        (self.t / w).min(1.0) * (1.0 - smooth((self.t - w - spent) / 0.4))
    }
    /// Side (1 = from right to left) and progress of a sweep in the air, for its trail.
    pub fn sweeping(&self) -> Option<(f32, f32)> {
        let Mode::Sweep(h) = self.mode else { return None };
        let k = (self.t - self.windup()) / (SWEEP_TIME + 0.15);
        (0.0..1.0).contains(&k).then_some((-HAND_SIDE[h], k))
    }
    pub fn windup(&self) -> f32 {
        let base = match self.mode {
            Mode::Slam(_) => SLAM_WINDUP,
            Mode::Sweep(_) => SWEEP_WINDUP,
            Mode::Boulders => BOULDER_WINDUP,
            Mode::Double => DOUBLE_WINDUP,
            _ => return 0.0,
        };
        base * if self.phase == 3 { 0.85 } else { 1.0 }
    }

    pub fn targets(&self, out: &mut Vec<Target>) {
        if !self.vulnerable() {
            return;
        }
        let mut add = |part: u32, joint: usize, radius: f32, hp: f32| {
            out.push(Target { id: self.id + part, pos: self.rig.joint(joint).pos, radius, hp, boss: true });
        };
        match self.phase {
            1 => {
                add(part::BODY, HEART, 1.5, self.health());
                if let Some(h) = self.stuck_hand() {
                    add(part::WRIST + h as u32, WRIST + h, 0.75, self.health());
                }
            }
            2 => (0..3).filter(|&k| self.core_alive(k)).for_each(|k| add(part::CORE + k as u32, CORE + k, 0.7, self.cores[k] / CORE_HP)),
            _ if self.heart_worth() > 0.0 => add(part::HEART, HEART, if self.heart_open() { 0.95 } else { 0.75 }, self.health()),
            _ => add(part::BODY, HEART, 1.5, self.health()),
        }
    }

    /// Solid columns the player cannot walk through: centre and radius.
    pub fn columns(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let solid = !matches!(self.mode, Mode::Dying | Mode::Gone);
        let feet = [0, 1].map(|k| (self.rig.joint(FOOT + k).pos, 0.95));
        let stuck = self.stuck_hand().map(|h| (self.rig.joint(HAND + h).pos, 1.05));
        let kneel = matches!(self.mode, Mode::Dormant | Mode::Overload | Mode::Exposed).then_some((self.pos, 1.7));
        feet.into_iter().chain(stuck).chain(kneel).filter(move |_| solid)
    }

    // ---------- Damage ----------

    /// Returns the damage dealt.
    pub fn damage(&mut self, f: &mut Field, hz: &mut Hazards, part: u32, amount: f32, at: Vec3, dir: Vec3) -> f32 {
        if !self.vulnerable() {
            return 0.0;
        }
        let dealt = match (self.phase, part) {
            (1, part::BODY) => amount * 0.3,
            (1, p) if self.stuck_hand().is_some_and(|h| p == part::WRIST + h as u32) => amount * 1.5,
            (2, 3..=5) if self.core_alive((part - part::CORE) as usize) => amount,
            (3, part::HEART) if self.heart_worth() > 0.0 => amount * self.heart_worth(),
            _ => {
                f.burst(Burst::Sparkle, at, -dir);
                return 0.0;
            }
        };
        f.sfx(Sfx::EnemyHit, at);
        f.burst(if dealt >= amount { Burst::Magic } else { Burst::Impact }, at, -dir);
        self.flash = 1.0;
        if self.phase == 2 {
            self.hit_core((part - part::CORE) as usize, dealt, f);
        } else {
            self.seg -= dealt;
        }
        if self.seg <= 0.0 {
            hz.cancel(self.id);
            if self.phase == 3 { self.start_dying(f, hz) } else { self.next_phase(f) }
        }
        dealt
    }
    fn hit_core(&mut self, k: usize, dealt: f32, f: &mut Field) {
        self.cores[k] = (self.cores[k] - dealt).max(0.0);
        self.seg = self.cores.iter().sum();
        if self.cores[k] > 0.0 {
            return;
        }
        let at = self.rig.joint(CORE + k).pos;
        self.rig.release(CORE + k, Vec3::Y * 4.0 + flat(at - self.pos) * 1.5);
        if k < 2 {
            self.rig.release(PAULDRON + k, Vec3::Y * 3.0 + flat(at - self.pos) * 1.2);
        }
        self.rig.kick(flat(self.pos - at).normalize_or_zero() * 5.0);
        f.burst(Burst::Explosion, at, Vec3::Y * 0.3);
        f.burst(Burst::Magic, at, Vec3::Y);
        f.sfx(Sfx::EnemyDie, at);
        f.ev.push(Event::Shake(0.35));
    }
    fn next_phase(&mut self, f: &mut Field) {
        self.phase += 1;
        self.seg = PHASE_HP[self.phase as usize - 1];
        self.pattern = 0;
        self.go(Mode::Shift);
        f.ev.push(Event::SlowMo(0.6));
    }
    fn start_dying(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.go(Mode::Dying);
        self.thrown = 0;
        hz.clear();
        f.ev.push(Event::SlowMo(1.6));
        f.ev.push(Event::Rumble(1.0, 1.0));
        f.sfx(Sfx::BossRoar, self.rig.joint(HEAD).pos);
    }

    /// The hook tears the loose plate off. With both of them gone it cannot get up for a while.
    pub fn yank(&mut self, f: &mut Field) {
        let Some(k) = self.anchor().and(self.loose_plate()) else { return };
        let way = flat(f.player - self.pos).normalize_or(yaw_dir(self.yaw));
        let at = self.ring(k);
        f.scraps.tear(&mut self.rig, tear::From::Colossus, k, f.player, 1.0);
        tear::rupture(f, at, way, 1.0);
        f.burst(Burst::Magic, self.rig.joint(HEART).pos, way);
        self.rig.kick(way * 5.0 - Vec3::Y * 1.5);
        self.flash = 1.0;
        // First this one has to be down, and only then the other one begins to rattle.
        (self.tug, self.rattle, self.cry) = (None, -0.45, 0.22);
        if self.bared() == 2 {
            self.go(Mode::Exposed);
            f.quake(self.pos + way * 1.2, 0.5);
            f.hint("combat.hint_heart");
        }
    }

    pub fn wake(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant {
            self.go(Mode::Awaken);
            f.sfx(Sfx::EnemyAlert, self.pos);
            f.burst(Burst::Dust, self.pos, Vec3::Y);
        }
    }

    // ---------- Decisions ----------

    pub fn update(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.t += f.dt;
        self.clock += f.dt;
        self.cooldown -= f.dt;
        self.flash = (self.flash - f.dt * 7.0).max(0.0);
        self.vel *= (-f.dt * 4.0).exp();
        if self.tug.is_some() {
            // It has other things to think about.
            self.t -= f.dt;
        }
        if self.cry > 0.0 {
            self.cry -= f.dt;
            if self.cry <= 0.0 {
                f.sfx(Sfx::BossRoar, self.rig.joint(HEAD).pos);
            }
        }
        match self.mode {
            Mode::Dormant | Mode::Gone => {}
            Mode::Awaken => self.roar_at(f, 2.1, AWAKEN, Some("combat.hint_wave")),
            Mode::Shift => self.roar_at(f, 1.2, SHIFT, (self.phase == 2).then_some("combat.hint_cores")),
            Mode::Rise => {
                if self.t > 1.3 {
                    self.cooldown = 0.5;
                    self.go(Mode::Stalk);
                }
            }
            Mode::Stalk => self.stalk(f, hz),
            Mode::Slam(_) => self.slam(f, hz),
            Mode::Sweep(h) => self.sweep(f, h),
            Mode::Boulders => self.throw_boulders(f, hz),
            Mode::Double => self.double_slam(f, hz),
            Mode::Overload => self.overload(f),
            Mode::Exposed => {
                if self.t > EXPOSED {
                    self.go(Mode::Rise);
                }
            }
            Mode::Dying => self.fall_apart(f),
        }
        self.advance(f);
        if self.mode != Mode::Gone {
            let pose = self.pose(f.player);
            let (stiff, strike) = (self.stiffness(), self.strike_progress());
            self.rig.follow(f.dt, &pose, self.pos, self.pos.y, |k| if strike > 0.0 && (UPPER..THIGH).contains(&k) { 26.0 } else { stiff });
            if strike > 0.0 && self.t < self.windup() + SLAM_STRIKE + SLAM_STUCK {
                (UPPER..THIGH).for_each(|k| self.rig.pull(k, pose[k], strike));
            }
            self.carry_loose_parts();
        }
    }
    fn stiffness(&self) -> f32 {
        match self.mode {
            Mode::Awaken => 2.0 + 5.0 * smooth(self.t / 2.0),
            Mode::Overload | Mode::Dying => 5.0,
            _ => 8.5,
        }
    }
    /// Cores and hearts must stick to their mounts: a lagging weak point would be unfair to shoot at.
    fn carry_loose_parts(&mut self) {
        for (child, parent, local) in [(HEART, SPINE, HEART_AT), (WRIST, HAND, WRIST_AT), (WRIST + 1, HAND + 1, WRIST_AT)] {
            if !self.rig.is_loose(child) {
                let j = self.rig.joint(parent);
                self.rig.place(child, j.child(local, Quat::IDENTITY));
            }
        }
    }

    fn roar_at(&mut self, f: &mut Field, when: f32, end: f32, hint: Option<&'static str>) {
        self.face(f, 0.8);
        if self.t >= when && !self.hit_done {
            self.hit_done = true;
            let head = self.rig.joint(HEAD).pos;
            f.sfx(Sfx::BossRoar, head);
            f.ev.push(Event::Shake(0.8));
            f.ev.push(Event::Rumble(0.8, 0.9));
            f.burst(Burst::Magic, head, Vec3::Y);
            f.burst(Burst::Explosion, self.pos, Vec3::Y * 0.2);
        }
        if self.t > end {
            if let Some(h) = hint {
                f.hint(h);
            }
            self.cooldown = 0.4;
            self.go(Mode::Stalk);
        }
    }

    fn stalk(&mut self, f: &mut Field, hz: &mut Hazards) {
        let to = flat(f.player - self.pos);
        let dist = to.length();
        let dir = to.normalize_or(yaw_dir(self.yaw));
        self.face(f, 1.25);
        // Holds a distance where every blow can be read: comes closer, or gives ground when she is under its feet.
        let speed = if self.phase == 3 { 2.1 } else { 1.6 };
        let wish = if dist > 6.0 {
            steer::steer(f.ph, self.pos, dir, 1.6, &mut self.side) * speed
        } else if dist < 4.6 && steer::clear(f.ph, self.pos, -dir, 2.0) {
            dir * -1.2
        } else {
            Vec3::ZERO
        };
        self.vel += (wish - self.vel) * (1.0 - (-f.dt * 5.0).exp());
        let facing = angle_diff(self.yaw, dir_yaw(dir)).abs() < 0.8;
        let patience = self.t > 3.0;
        if self.cooldown > 0.0 || !(facing || patience) || (dist > SLAM_REACH + 1.0 && !patience && self.phase != 2) {
            return;
        }
        let hand = if (Quat::from_rotation_y(-self.yaw) * to).x > 0.0 { 0 } else { 1 };
        let near = dist < SWEEP_REACH.end + 0.5;
        let choice = match (self.phase, self.pattern % 4) {
            (1, 1 | 3) | (2, 2) | (3, 1) if near => Mode::Sweep(hand),
            (2, 0 | 3) => Mode::Boulders,
            (3, 2 | 3) => Mode::Double,
            _ => Mode::Slam(hand),
        };
        self.pattern += 1;
        self.begin(choice, f, hz);
    }

    fn begin(&mut self, mode: Mode, f: &mut Field, hz: &mut Hazards) {
        self.go(mode);
        self.thrown = 0;
        let w = self.windup();
        let fwd = yaw_dir(self.yaw);
        match mode {
            Mode::Slam(_) => {
                self.aim = self.reachable(f.player);
                hz.marker(self.id, self.aim, SLAM_RADIUS, w + SLAM_STRIKE);
            }
            Mode::Sweep(_) => hz.markers.push(Marker {
                owner: self.id, center: self.pos, yaw: self.yaw, radius: SWEEP_REACH.end, shape: Shape::Sector, t: 0.0, time: w + SWEEP_TIME,
            }),
            Mode::Double => {
                self.aim = self.pos + fwd * 4.0;
                hz.marker(self.id, self.aim, 4.2, w + SLAM_STRIKE);
            }
            _ => {}
        }
        f.sfx(Sfx::EnemyAlert, self.rig.joint(HEAD).pos);
    }
    fn reachable(&self, p: Vec3) -> Vec3 {
        let d = flat(p - self.pos);
        self.pos + d.normalize_or(yaw_dir(self.yaw)) * d.length().clamp(3.2, SLAM_REACH)
    }

    fn slam(&mut self, f: &mut Field, hz: &mut Hazards) {
        let w = self.windup();
        if self.t < w - 0.38 {
            // Slow tracking first, then the marker freezes and there is time to leave it.
            self.face(f, 1.4);
            self.aim = self.aim.lerp(self.reachable(f.player), 1.0 - (-f.dt * 5.0).exp());
            for m in hz.markers.iter_mut().filter(|m| m.owner == self.id) {
                m.center = self.aim;
            }
        }
        if self.t >= w + SLAM_STRIKE && !self.hit_done {
            self.hit_done = true;
            self.pound(f, hz, self.aim, SLAM_RADIUS, 0.28, 11.0);
            f.hint("combat.hint_wrist");
        }
        if self.t > w + SLAM_STRIKE + SLAM_STUCK {
            self.cooldown = if self.phase == 1 { 0.9 } else { 0.5 };
            self.go(Mode::Stalk);
        }
    }

    /// Blow on the ground: direct hit plus a wave to jump over.
    fn pound(&self, f: &mut Field, hz: &mut Hazards, at: Vec3, radius: f32, damage: f32, reach: f32) {
        let to = f.player - at;
        let dist = flat(to).length();
        let level = to.y.abs() < 2.0;
        *f.near_miss |= level && dist < radius + 1.3;
        hz.wave(at, reach, 0.17);
        if level && dist < radius {
            f.hurt(damage, at);
            hz.waves.iter_mut().last().into_iter().for_each(|w| w.hit = true);
        }
        f.quake(at, 0.9);
    }

    /// Angle of the sweeping hand relative to the front, positive to the left.
    fn sweep_angle(&self, hand: usize) -> f32 {
        let s = HAND_SIDE[hand];
        let k = smooth((self.t - self.windup()) / SWEEP_TIME);
        s * (1.95 - 3.7 * k)
    }
    fn sweep(&mut self, f: &mut Field, hand: usize) {
        let (w, was) = (self.windup(), self.t - f.dt);
        if self.t < w * 0.4 {
            self.face(f, 0.9);
        }
        if was < w && self.t >= w {
            f.sfx(Sfx::MeleeSwing, self.rig.joint(HAND + hand).pos);
        }
        if (w..w + SWEEP_TIME).contains(&self.t) && !self.hit_done {
            let to = f.player - self.pos;
            let dist = flat(to).length();
            let gap = angle_diff(self.yaw + self.sweep_angle(hand), dir_yaw(to)).abs();
            let low = to.y < SWEEP_HEIGHT && to.y > -1.5;
            if low && gap < 0.45 && dist < SWEEP_REACH.end + 1.0 {
                *f.near_miss = true;
            }
            if low && gap < 0.22 && SWEEP_REACH.contains(&dist) {
                self.hit_done = true;
                f.hurt(0.2, self.rig.joint(HAND + hand).pos);
            }
        }
        if self.t > w + SWEEP_TIME + 0.8 {
            self.cooldown = 0.7;
            self.go(Mode::Stalk);
        }
    }

    fn throw_boulders(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.face(f, 1.1);
        let next = self.windup() + self.thrown as f32 * THROW_GAP;
        if self.thrown < THROWS && self.t >= next {
            let hand = self.thrown as usize % 2;
            let from = self.rig.joint(HAND + hand).pos.max(self.pos + Vec3::Y * 1.2);
            // The middle one leads the player so running in a straight line is punished; the others aim at where she stands.
            let lead = if self.thrown == 1 { f.player_vel * 0.8 } else { Vec3::ZERO };
            let dir = flat(f.player + flat(lead).clamp_length_max(4.0) - from).normalize_or(yaw_dir(self.yaw));
            hz.boulders.push(Boulder { pos: from, vel: dir * 9.5 + Vec3::Y * 1.5, radius: 0.85, rot: Quat::IDENTITY, life: 5.0, damage: 0.2, hit: false });
            f.sfx(Sfx::BossSlam, from);
            f.burst(Burst::Dust, from, dir);
            f.ev.push(Event::Shake(0.25));
            self.thrown += 1;
        }
        if self.t > self.windup() + THROWS as f32 * THROW_GAP + 0.7 {
            self.cooldown = 1.0;
            self.go(Mode::Stalk);
        }
    }

    fn double_slam(&mut self, f: &mut Field, hz: &mut Hazards) {
        let hit = self.windup() + SLAM_STRIKE;
        if self.t >= hit && self.thrown == 0 {
            self.thrown = 1;
            self.pound(f, hz, self.aim, 4.2, 0.3, 15.0);
        }
        if self.t >= hit + 0.75 && self.thrown == 1 {
            self.thrown = 2;
            self.pound(f, hz, self.aim, 0.0, 0.0, 15.0);
        }
        if self.t > hit + 1.5 {
            self.go(if self.bared() == 2 { Mode::Exposed } else { Mode::Overload });
        }
    }

    fn overload(&mut self, f: &mut Field) {
        let before = self.rattle;
        if self.tug.is_none() && self.t > 0.35 {
            self.rattle += f.dt;
        }
        if let Some(k) = self.loose_plate() && self.tug.is_none() {
            // It claps on its rivets and blows steam.
            let beat = |t: f32, every: f32| (t / every).floor();
            if beat(self.rattle, 0.62) > beat(before, 0.62) || before <= 0.0 && self.rattle > 0.0 {
                let at = self.rig.joint(k).pos;
                f.sfx(Sfx::PlateRattle, at);
                f.burst(Burst::Steam, at + Vec3::Y * 0.3, yaw_dir(self.yaw) * 0.5 + Vec3::Y);
            }
        }
        if self.t > OVERLOAD {
            self.go(Mode::Rise);
        }
    }

    /// Chain of explosions that peels the body, then one big blast.
    fn fall_apart(&mut self, f: &mut Field) {
        const ORDER: [usize; 12] = [PAULDRON, HAND + 1, PLATE, FORE, PAULDRON + 1, HALO, HAND, PLATE + 1, FORE + 1, UPPER, UPPER + 1, PELVIS];
        let step = (self.t / 0.32) as u32;
        if step > self.thrown && self.t < BLAST {
            self.thrown = step;
            let k = ORDER[(step as usize - 1) % ORDER.len()];
            let at = self.rig.joint(k).pos;
            self.rig.release(k, flat(at - self.pos).normalize_or_zero() * 3.0 + Vec3::Y * 3.5);
            f.burst(Burst::Explosion, at, Vec3::Y * 0.3);
            f.burst(Burst::Magic, at, Vec3::Y);
            f.sfx(if step.is_multiple_of(3) { Sfx::BossSlam } else { Sfx::EnemyHit }, at);
            f.ev.push(Event::Shake(0.25));
        }
        if self.t >= BLAST && !self.hit_done {
            self.hit_done = true;
            let heart = self.rig.joint(HEART).pos;
            self.rig.shatter(heart, Vec3::ZERO, 8.0);
            let side = yaw_dir(self.yaw).cross(Vec3::Y);
            for d in [Vec3::Y, side, -side] {
                f.burst(Burst::Explosion, heart + d * 0.8, d);
                f.burst(Burst::Magic, heart, d);
                f.burst(Burst::Sparkle, heart, d * 2.0);
            }
            f.sfx(Sfx::EnemyDie, heart);
            f.quake(self.pos, 1.0);
            f.ev.push(Event::SlowMo(1.2));
            f.ev.push(Event::EnemyDied(self.id));
        }
        if self.t > DEATH {
            self.go(Mode::Gone);
        }
    }

    // ---------- Movement ----------

    fn face(&mut self, f: &Field, rate: f32) {
        self.yaw = turn_towards(self.yaw, dir_yaw(f.player - self.pos), rate * f.dt);
    }
    fn ideal_feet(&self) -> [Vec3; 2] {
        HAND_SIDE.map(|s| self.pos + Quat::from_rotation_y(self.yaw) * vec3(1.15 * s, 0.0, 0.1))
    }
    fn advance(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant || self.mode == Mode::Dying {
            return;
        }
        self.pos += self.vel * f.dt;
        if let Some((c, r)) = f.arena {
            let out = flat(self.pos - c);
            self.pos -= out - out.clamp_length_max((r - 4.0).max(1.0));
        }
        if let Some(y) = steer::ground(f.ph, self.pos, 4.0) {
            self.pos.y += (y - self.pos.y).clamp(-2.0 * f.dt, 2.0 * f.dt);
        }
        if let Some(k) = self.stepper.update(f.dt, self.ideal_feet()) {
            let at = self.stepper.feet[k];
            let near = (1.0 - flat(f.player - at).length() / 25.0).clamp(0.0, 1.0);
            f.sfx(Sfx::EnemyStep, at);
            f.burst(Burst::Dust, at, Vec3::Y * 0.4);
            f.ev.push(Event::Shake(0.22 * near));
        }
    }

    // ---------- Pose ----------

    /// 0 before the blow, 1 from the impact on.
    fn strike_progress(&self) -> f32 {
        match self.mode {
            Mode::Slam(_) | Mode::Double => ((self.t - self.windup()) / SLAM_STRIKE).clamp(0.0, 1.0),
            Mode::Sweep(_) => ((self.t - self.windup()) / SWEEP_TIME).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    fn posture(&self) -> Posture {
        let breath = (self.clock * 1.1).sin();
        let mut p = Posture { breath, ..Default::default() };
        let (w, hit) = (self.windup(), self.strike_progress());
        let up = smooth(self.t / w.max(0.1) * 1.4);
        match self.mode {
            Mode::Dormant | Mode::Gone => p.kneel = 1.0,
            Mode::Awaken => {
                p.kneel = 1.0 - smooth((self.t - 0.4) / 1.6);
                p.roar = smooth((self.t - 1.7) / 0.4) * (1.0 - smooth((self.t - 3.0) / 0.4));
            }
            Mode::Shift => p.roar = smooth(self.t / 0.9) * (1.0 - smooth((self.t - 2.1) / 0.5)),
            Mode::Overload => p.kneel = 0.8 * smooth(self.t / 0.6),
            Mode::Exposed => p.kneel = 0.8,
            Mode::Rise => p.kneel = 0.8 * (1.0 - smooth(self.t / 1.0)),
            Mode::Dying => (p.kneel, p.open) = (smooth(self.t / 3.0), 1.0),
            Mode::Slam(h) => {
                let free = 1.0 - smooth((self.t - w - SLAM_STRIKE - SLAM_STUCK + 0.5) / 0.5);
                p.hands[h] = Some(self.slam_hand(h, up, hit, self.aim, free));
                p.pitch = (-0.16 * up * (1.0 - hit) + 0.34 * hit) * free;
                p.twist = -0.3 * HAND_SIDE[h] * (1.0 - 2.0 * hit) * up * free;
            }
            Mode::Double => {
                let s = Quat::from_rotation_y(self.yaw) * Vec3::X * 1.3;
                p.hands = [self.slam_hand(0, up, hit, self.aim + s, 1.0), self.slam_hand(1, up, hit, self.aim - s, 1.0)].map(Some);
                p.pitch = -0.22 * up * (1.0 - hit) + 0.42 * hit;
            }
            Mode::Sweep(h) => {
                let a = self.sweep_angle(h);
                let back = 1.0 - smooth((self.t - w - SWEEP_TIME - 0.2) / 0.6);
                let reach = 3.0 + 2.8 * smooth(self.t / w * 1.2) * back;
                let at = self.pos + yaw_dir(self.yaw + a * up * back) * reach + Vec3::Y * (1.9 - 0.95 * smooth(hit * 5.0) * back);
                p.hands[h] = Some(at);
                p.twist = a * 0.3 * up * back;
                p.pitch = 0.18 * up * back;
            }
            Mode::Boulders => {
                let beat = ((self.t - w) / THROW_GAP).max(0.0);
                let ends = smooth((self.t - w - THROWS as f32 * THROW_GAP) / 0.5);
                for (h, s) in HAND_SIDE.into_iter().enumerate() {
                    let scoop = vec3(1.7 * s, 0.75, 2.6);
                    let turn = if beat > 0.0 && beat as usize % 2 == h { (beat.fract() * std::f32::consts::PI).sin() } else { 0.0 };
                    let local = scoop + vec3(-0.4 * s, 0.5, 1.7) * turn;
                    let rest = vec3(2.7 * s, 2.0, 0.6);
                    p.hands[h] = Some(self.pos + Quat::from_rotation_y(self.yaw) * rest.lerp(local, up * (1.0 - ends)));
                }
                p.pitch = 0.4 * up * (1.0 - ends);
            }
            Mode::Stalk => {}
        }
        if let Some(tug) = &self.tug {
            // Drawn towards her, and it throws its weight back.
            let side = angle_diff(self.yaw, dir_yaw(tug.from - self.pos)).clamp(-0.6, 0.6);
            p.pitch += 0.30 * tug.strain - 0.10 * (1.0 - tug.strain);
            p.twist += side * 0.5 + (self.loose_plate().map_or(0.0, |k| -HAND_SIDE[k - PLATE])) * 0.28 * tug.strain;
            p.roar = 0.35 * (1.0 - tug.strain);
        }
        p
    }
    /// Raised high, then straight down on `at`, and finally back to the side as `hold` fades.
    fn slam_hand(&self, h: usize, up: f32, hit: f32, at: Vec3, hold: f32) -> Vec3 {
        let rot = Quat::from_rotation_y(self.yaw);
        let rest = self.pos + rot * vec3(2.7 * HAND_SIDE[h], 2.0, 0.6);
        let top = self.pos + rot * vec3(1.7 * HAND_SIDE[h], 8.0, 0.4) + flat(at - self.pos) * 0.25;
        let down = at + Vec3::Y * 0.8;
        let raised = rest.lerp(top, up);
        let strike = raised.lerp(down, hit * hit) + flat(at - self.pos).normalize_or_zero() * 1.5 * (hit * (1.0 - hit));
        rest.lerp(strike, hold)
    }

    fn pose(&self, player: Vec3) -> Vec<Joint> {
        let p = self.posture();
        let rot = Quat::from_rotation_y(self.yaw);
        let root = Joint::new(self.pos, rot);
        let sway = self.stepper.sway();
        let mut j = vec![Joint::default(); COUNT];

        let hips = root.child(vec3(0.22 * sway, 2.55 - 1.25 * p.kneel + 0.04 * p.breath, -0.1), Quat::from_rotation_z(0.04 * sway));
        let lean = Quat::from_rotation_y(p.twist) * Quat::from_rotation_x(p.pitch + 0.42 * p.kneel - 0.2 * p.roar + 0.05);
        let chest = hips.child(vec3(0.1 * sway, 1.75 + 0.05 * p.breath, 0.1 + 0.5 * p.kneel), lean);
        j[PELVIS] = hips;
        j[SPINE] = chest;
        j[HEART] = chest.child(HEART_AT, Quat::IDENTITY);
        j[HALO] = chest.child(vec3(0.0, 1.5, -0.75), Quat::from_rotation_z(self.clock * (0.18 + 0.9 * p.roar)));
        j[HEAD] = self.head(chest, &p, player);
        j[CORE + 2] = Joint::new(hips.pos.lerp(chest.pos, 0.46) + chest.rot * vec3(0.0, 0.0, 0.62), chest.rot);

        let next = self.loose_plate();
        for (k, s) in HAND_SIDE.into_iter().enumerate() {
            let tug = self.tug.as_ref().filter(|_| next == Some(PLATE + k));
            let l = if next.is_some() { tear::loose(if next == Some(PLATE + k) { self.rattle } else { self.rattle * 0.3 }, self.clock + k as f32, tug) } else { Default::default() };
            // It hangs from its outer edge: the seam opens, and it sags.
            let hinge = Quat::from_rotation_y((1.5 * p.open + 0.75 * l.gap) * s) * Quat::from_rotation_z((-0.3 * p.open - 0.32 * l.gap) * s);
            let pulled = tug.map_or(Vec3::ZERO, |t| chest.rot.inverse() * (t.from - chest.pos).normalize_or(Vec3::Z) * 0.34 * t.strain);
            j[PLATE + k] = chest.child(vec3((0.56 + 0.85 * p.open + 0.30 * l.gap) * s, 0.25 + 0.2 * p.open - 0.10 * l.gap, 0.78 + 0.35 * p.open + 0.62 * l.gap) + l.shake + pulled, hinge);
            j[PAULDRON + k] = chest.child(vec3(1.95 * s, 1.05 + 0.05 * p.breath, 0.0), Quat::from_rotation_z((-0.12 - 0.2 * p.roar) * s));
            j[CORE + k] = j[PAULDRON + k].child(vec3(0.1 * s, 0.02, 0.86), Quat::IDENTITY);

            let shoulder = chest.point(vec3(1.95 * s, 0.7, 0.05));
            let hand = p.hands[k].unwrap_or_else(|| self.resting_hand(&p, root, s, sway));
            let mid = elbow(shoulder, hand, 1.55, 1.7, rot * vec3(1.4 * s, 0.1, -0.9));
            j[UPPER + k] = segment(shoulder, mid, rot * Vec3::Z);
            j[FORE + k] = segment(mid, hand, rot * Vec3::Z);
            j[HAND + k] = Joint::new(hand, basis(mid - hand, rot * Vec3::Z));
            j[WRIST + k] = j[HAND + k].child(WRIST_AT, Quat::IDENTITY);

            let foot = self.stepper.feet[k];
            let hip = hips.point(vec3(0.85 * s, -0.25, 0.0));
            let knee = elbow(hip, foot + Vec3::Y * 0.9, 0.8, 0.9, rot * Vec3::Z);
            j[THIGH + k] = segment(hip, knee.lerp(foot + Vec3::Y * 0.9, 0.35), rot * Vec3::Z);
            j[FOOT + k] = Joint::new(foot + Vec3::Y * 0.5, rot * Quat::from_rotation_y(0.15 * s));
        }
        j
    }
    fn head(&self, chest: Joint, p: &Posture, player: Vec3) -> Joint {
        let at = chest.child(vec3(0.0, 1.55 - 0.15 * p.kneel, 0.4 + 0.2 * p.kneel), Quat::IDENTITY);
        let local = chest.rot.inverse() * (player + Vec3::Y * 1.2 - at.pos).normalize_or(Vec3::Z);
        let awake = 1.0 - p.kneel.min(1.0);
        let yaw = local.x.atan2(local.z).clamp(-0.8, 0.8) * awake;
        let pitch = (-local.y.atan2(vec2(local.x, local.z).length())).clamp(-0.3, 0.7) * awake * (1.0 - p.roar) + 0.35 * p.kneel - 0.6 * p.roar;
        Joint::new(at.pos, chest.rot * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch))
    }
    fn resting_hand(&self, p: &Posture, root: Joint, s: f32, sway: f32) -> Vec3 {
        let hang = vec3(2.7 * s, 1.95 + 0.1 * p.breath, 0.5 - 0.7 * sway * s);
        let ground = vec3(2.2 * s, 0.75, 2.3);
        let roar = vec3(3.5 * s, 3.9, 0.9);
        root.point(hang.lerp(ground, p.kneel.min(1.0)).lerp(roar, p.roar))
    }
}

const HEART_AT: Vec3 = Vec3::new(0.0, 0.22, 0.42);
/// The ring that hangs on a chest plate, for the left one.
pub const RING_AT: Vec3 = Vec3::new(0.30, -0.16, 0.36);
const WRIST_AT: Vec3 = Vec3::new(0.0, 0.95, 0.0);

/// Blend weights of the whole-body pose.
#[derive(Clone, Copy, Debug, Default)]
struct Posture {
    kneel: f32,
    pitch: f32,
    twist: f32,
    roar: f32,
    /// Chest plates swung open.
    open: f32,
    breath: f32,
    /// World position of each hand; `None` = hanging.
    hands: [Option<Vec3>; 2],
}
