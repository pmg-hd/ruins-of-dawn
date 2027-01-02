//! The Simurgh: the clockwork bird that guards the sky of the observatory, fought in three phases.
//!
//! It is never out of reach for long. While it prepares a dive or blows a gale, the lens on its breast is open: enough hits there bring
//! it down. On the ground its armour comes loose, one plate each time: the two halves of the breastplate, then the guards on its
//! shoulders. What the hook tears off stays off. Behind the breast is the heart that takes the real damage, and without its guards it
//! throws fewer feathers and blows less. Shots alone do as well, only more slowly.
//!
//! 1. Volleys of feathers, dives, and a gale that pushes her about unless she stands behind a pillar.
//! 2. It calls a thunderstorm: each stroke shows where it will land.
//! 3. It fights from the dark of its own cloud. Her flashlight in its eyes brings it down too.
use super::{
    Field,
    hazards::{Bolt, Hazards},
    rig::{Joint, Rig, smooth},
    steer::{self, angle_diff, flat, turn_towards},
    tear::{self, Armour, Tug, WARNING},
};
use crate::types::*;
use std::f32::consts::{PI, TAU};

pub mod piece {
    pub const BODY: usize = 0;
    pub const PLATE: usize = 1; // left, right
    pub const HEART: usize = 3;
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
    pub const TAIL: usize = 6;
    pub const TAILS: usize = 5;
    pub const WING: usize = 11; // three per side: left first
    pub const TALON: usize = 17;
    /// Over the roots of the wings: left, right.
    pub const GUARD: usize = 19;
    pub const COUNT: usize = 21;
    /// In the order in which they come loose.
    pub const ARMOUR: [usize; 4] = [PLATE, PLATE + 1, GUARD, GUARD + 1];
}
pub mod part {
    pub const BODY: u32 = 0;
    pub const LENS: u32 = 1;
    pub const HEART: u32 = 2;
}
use piece::*;

pub const PHASE_HP: [f32; 3] = [640.0, 760.0, 880.0];
/// Damage to the lens that brings it down.
const BALANCE: [f32; 3] = [85.0, 105.0, 105.0];
/// Lengths of the three parts of a wing.
pub const WING_PARTS: [f32; 3] = [1.75, 1.9, 2.1];
const SIDES: [f32; 2] = [1.0, -1.0];
const ORBIT: f32 = 0.84;
const HEIGHT: f32 = 6.4;
const DIVE_WINDUP: f32 = 1.5;
const DIVE_TIME: f32 = 0.95;
const DIVE_RADIUS: f32 = 2.1;
const VOLLEY_WINDUP: f32 = 0.75;
const FEATHERS: u32 = 5;
const GALE_WINDUP: f32 = 1.0;
const GALE_TIME: f32 = 3.6;
const GALE: f32 = 13.0;
const STROKES: [u32; 3] = [0, 4, 5];
const STROKE_GAP: f32 = 0.72;
const STROKE_TIME: f32 = 1.15;
const STROKE_RADIUS: f32 = 1.9;
const TUMBLE: f32 = 0.9;
const GROUNDED: f32 = 6.5;
const EXPOSED: f32 = 5.5;
const AWAKEN: f32 = 3.6;
const SHIFT: f32 = 2.6;
const BLAST: f32 = 3.0;
const DEATH: f32 = 4.8;
/// Seconds of light in its eyes until it loses its way.
const DAZZLE: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Dormant,
    Awaken,
    Circle,
    Volley,
    /// Hovers with the lens open, then swoops.
    Dive,
    Gale,
    Storm,
    /// Falling out of the sky.
    Tumble,
    Grounded,
    Exposed,
    Rise,
    Shift,
    Dying,
    Gone,
}

#[derive(Clone, Debug)]
pub struct Simurgh {
    pub id: u32,
    pub zone: u32,
    pub mode: Mode,
    pub t: f32,
    pub phase: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub flash: f32,
    pub rig: Rig,
    /// Strokes of lightning on their way: where, and for how long they have been announced.
    pub strokes: Vec<(Vec3, f32)>,
    /// 0..1: how blinded it is by the flashlight.
    pub dazzled: f32,
    seg: f32,
    balance: f32,
    vel: Vec3,
    bank: f32,
    pitch: f32,
    beat: f32,
    clock: f32,
    orbit: f32,
    turn: f32,
    pattern: u32,
    count: u32,
    from: Vec3,
    aim: Vec3,
    hit_done: bool,
    center: Vec3,
    radius: f32,
    /// The hook in one of its plates.
    pub(super) tug: Option<Tug>,
    /// Seconds until it cries out.
    cry: f32,
}

impl Simurgh {
    pub fn new(id: u32, zone: u32, pos: Vec3, yaw: f32) -> Self {
        let mut s = Self {
            id, zone, pos, yaw, mode: Mode::Dormant, t: 0.0, phase: 1, flash: 0.0, rig: Rig::default(), strokes: vec![], dazzled: 0.0,
            seg: PHASE_HP[0], balance: 0.0, vel: Vec3::ZERO, bank: 0.0, pitch: 0.0, beat: 0.0, clock: 0.0, orbit: 0.0, turn: 1.0, pattern: 0, count: 0,
            from: pos, aim: pos, hit_done: false, center: pos - Vec3::Y * 4.0, radius: 14.0, tug: None, cry: 0.0,
        };
        s.rig = Rig::new(&s.pose(pos + yaw_dir(yaw) * 9.0), pos);
        s
    }
    fn go(&mut self, mode: Mode) {
        (self.mode, self.t, self.hit_done, self.count) = (mode, 0.0, false, 0);
    }
    fn k(&self) -> usize {
        self.phase as usize - 1
    }

    // ---------- Queries ----------

    pub fn awake(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Gone)
    }
    pub fn fighting(&self) -> bool {
        self.awake() && !(self.mode == Mode::Dying && self.t > BLAST)
    }
    pub fn health(&self) -> f32 {
        if matches!(self.mode, Mode::Dying | Mode::Gone) {
            return 0.0;
        }
        ((2 - self.k()) as f32 + (self.seg / PHASE_HP[self.k()]).clamp(0.0, 1.0)) / 3.0
    }
    fn vulnerable(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Awaken | Mode::Shift | Mode::Dying | Mode::Gone)
    }
    fn down(&self) -> bool {
        matches!(self.mode, Mode::Grounded | Mode::Exposed)
    }
    pub fn lens_open(&self) -> bool {
        matches!(self.mode, Mode::Dive | Mode::Gale)
    }
    /// Nothing covers its breast any more.
    pub fn bare(&self) -> bool {
        self.rig.is_gone(PLATE) && self.rig.is_gone(PLATE + 1)
    }
    pub fn heart_open(&self) -> bool {
        self.t > 0.2 && (self.mode == Mode::Exposed || self.mode == Mode::Grounded && self.bare())
    }
    /// The plate that is loose now.
    pub fn loose_plate(&self) -> Option<usize> {
        (self.mode == Mode::Grounded).then(|| ARMOUR.into_iter().find(|k| !self.rig.is_gone(*k))).flatten()
    }
    /// The ring on it, once it has rattled long enough to be seen.
    pub fn anchor(&self) -> Option<Vec3> {
        self.loose_plate().filter(|_| self.t > WARNING).map(|k| self.ring(k))
    }
    pub fn ring(&self, plate: usize) -> Vec3 {
        let (at, s) = if plate >= GUARD { (GUARD_RING, SIDES[plate - GUARD]) } else { (RING_AT, SIDES[plate - PLATE]) };
        self.rig.joint(plate).point(at * vec3(s, 1.0, 1.0))
    }
    pub fn armour(&self) -> Armour {
        Armour::of(&self.rig, &ARMOUR, self.loose_plate())
    }
    /// Guards that its wings have lost.
    fn lamed(&self) -> u32 {
        (GUARD..COUNT).filter(|k| self.rig.is_gone(*k)).count() as u32
    }
    pub fn dissolve(&self) -> f32 {
        if self.mode == Mode::Dying { smooth((self.t - BLAST - 0.3) / 1.2) } else { 0.0 }
    }
    /// 0..1: an attack is on its way.
    pub fn charge(&self) -> f32 {
        let (w, spent) = match self.mode {
            Mode::Volley => (VOLLEY_WINDUP, 0.6),
            Mode::Dive => (DIVE_WINDUP, DIVE_TIME),
            Mode::Gale => (GALE_WINDUP, GALE_TIME),
            Mode::Storm => (0.8, STROKES[self.k()] as f32 * STROKE_GAP),
            _ => return 0.0,
        };
        (self.t / w).min(1.0) * (1.0 - smooth((self.t - w - spent) / 0.4))
    }
    /// How dark its cloud makes the place.
    pub fn gloom(&self) -> f32 {
        match (self.phase, self.mode) {
            (_, Mode::Dormant | Mode::Dying | Mode::Gone) => 0.0,
            (3, _) => 0.8,
            (2, _) => 0.25,
            _ => 0.0,
        }
    }
    /// The air it pushes at a place, metres per second. Whatever stands between gives shelter.
    pub fn gale(&self, p: Vec3, ph: &crate::world::physics::Physics) -> Vec3 {
        let k = self.blowing();
        if k <= 0.0 {
            return Vec3::ZERO;
        }
        let chest = p + Vec3::Y * 0.9;
        let d = chest - self.pos;
        // From the foot of the wind: a pillar shelters, the railing does not.
        let low = self.pos.with_y(chest.y.max(self.pos.y - 2.5));
        if ph.ray(low, (chest - low).normalize_or(Vec3::Z), (chest.distance(low) - 0.35).max(0.1)).is_some() {
            return Vec3::ZERO;
        }
        flat(d).normalize_or_zero() * GALE * k * (1.0 - 0.13 * self.lamed() as f32)
    }
    fn blowing(&self) -> f32 {
        if self.mode != Mode::Gale {
            return 0.0;
        }
        let t = self.t - GALE_WINDUP;
        smooth(t / 0.5) * (1.0 - smooth((t - GALE_TIME) / 0.4)) * (0.82 + 0.18 * (self.t * 6.5).sin())
    }

    pub fn targets(&self, out: &mut Vec<Target>) {
        if !self.vulnerable() {
            return;
        }
        let mut add = |part: u32, joint: usize, radius: f32| {
            out.push(Target { id: self.id + part, pos: self.rig.joint(joint).pos, radius, hp: self.health(), boss: true });
        };
        if self.heart_open() {
            add(part::HEART, HEART, 0.9);
        } else if self.lens_open() {
            add(part::LENS, HEART, 0.85);
        } else {
            add(part::BODY, BODY, 1.25);
        }
    }
    pub fn columns(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.down().then_some((self.pos - Vec3::Y * 1.0, 1.35)).into_iter()
    }

    // ---------- Damage ----------

    pub fn damage(&mut self, f: &mut Field, hz: &mut Hazards, part: u32, amount: f32, at: Vec3, dir: Vec3) {
        if !self.vulnerable() {
            return;
        }
        let dealt = match part {
            part::HEART if self.heart_open() => amount * 1.7,
            part::LENS if self.lens_open() => amount,
            _ if self.down() => amount * 0.75,
            _ => amount * if self.bare() { 0.5 } else { 0.4 },
        };
        f.sfx(Sfx::EnemyHit, at);
        f.burst(if dealt >= amount { Burst::Magic } else { Burst::Impact }, at, -dir);
        self.flash = 1.0;
        self.seg -= dealt;
        if self.seg <= 0.0 {
            hz.cancel(self.id);
            self.strokes.clear();
            if self.phase == 3 { self.start_dying(f, hz) } else { self.next_phase(f) }
        } else if part == part::LENS && self.lens_open() {
            self.balance += amount;
            if self.balance >= BALANCE[self.k()] {
                self.tumble(f, hz);
            }
        }
    }
    fn tumble(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.balance = 0.0;
        self.dazzled = 0.0;
        self.from = self.pos;
        self.aim = self.landing(f, self.pos.lerp(f.player, 0.3));
        self.go(Mode::Tumble);
        hz.cancel(self.id);
        hz.markers.retain(|m| m.t + 0.01 < m.time && m.owner != self.id);
        f.sfx(Sfx::BossRoar, self.pos);
        f.burst(Burst::Explosion, self.rig.joint(HEART).pos, Vec3::Y * 0.3);
        f.ev.push(Event::SlowMo(0.45));
        f.ev.push(Event::Shake(0.4));
    }
    /// A place on the floor of the arena for it to lie, off the walls and not on top of her.
    fn landing(&self, f: &Field, p: Vec3) -> Vec3 {
        let mut d = flat(p - self.center).clamp_length_max(self.radius * 0.5);
        let gap = flat(self.center + d - f.player);
        if gap.length() < 3.4 {
            d += gap.normalize_or(-flat(f.player - self.center).normalize_or(Vec3::Z)) * (3.4 - gap.length());
        }
        let at = self.center + d;
        let y = steer::ground(f.ph, at.with_y(self.center.y + 1.0), 6.0).unwrap_or(self.center.y);
        at.with_y(y + 1.15)
    }
    fn next_phase(&mut self, f: &mut Field) {
        self.phase += 1;
        self.seg = PHASE_HP[self.k()];
        (self.pattern, self.balance) = (0, 0.0);
        self.go(Mode::Shift);
        f.ev.push(Event::SlowMo(0.6));
    }
    fn start_dying(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.from = self.pos;
        self.aim = self.landing(f, self.pos);
        self.go(Mode::Dying);
        hz.clear();
        f.ev.push(Event::SlowMo(1.6));
        f.ev.push(Event::Rumble(1.0, 1.0));
        f.sfx(Sfx::BossRoar, self.pos);
    }
    /// The hook tears the loose plate off, and the pain keeps it on the ground.
    pub fn yank(&mut self, f: &mut Field) {
        let Some(k) = self.anchor().and(self.loose_plate()) else { return };
        let way = flat(f.player - self.pos).normalize_or(yaw_dir(self.yaw));
        let at = self.ring(k);
        f.scraps.tear(&mut self.rig, tear::From::Simurgh, k, f.player, 0.6);
        tear::rupture(f, at, way, 0.8);
        f.burst(Burst::Leaves, at, Vec3::Y);
        f.burst(Burst::Magic, at, way);
        self.go(Mode::Exposed);
        self.rig.kick(way * 3.5 + Vec3::Y * 1.0);
        (self.tug, self.cry, self.flash) = (None, 0.20, 1.0);
    }
    pub fn wake(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant {
            if let Some((c, r)) = f.arena {
                (self.center, self.radius) = (c, r);
            }
            self.go(Mode::Awaken);
            f.sfx(Sfx::EnemyAlert, self.pos);
        }
    }

    // ---------- Decisions ----------

    pub fn update(&mut self, f: &mut Field, hz: &mut Hazards, torch: Option<&Torch>) {
        self.t += f.dt;
        self.clock += f.dt;
        self.flash = (self.flash - f.dt * 7.0).max(0.0);
        if self.tug.is_some() {
            self.t -= f.dt;
        }
        if self.cry > 0.0 {
            self.cry -= f.dt;
            if self.cry <= 0.0 {
                f.sfx(Sfx::BossRoar, self.rig.joint(HEAD).pos);
            }
        }
        self.strike(f);
        match self.mode {
            Mode::Dormant | Mode::Gone => {}
            Mode::Awaken => {
                let up = self.center + yaw_dir(self.yaw) * -self.radius * 0.45 + Vec3::Y * (HEIGHT + 0.6);
                if self.t > 1.0 {
                    self.fly(f, up, 6.0);
                }
                self.roar(f, 1.9, AWAKEN);
            }
            Mode::Shift => {
                self.fly(f, self.center + Vec3::Y * (HEIGHT + 1.6), 9.0);
                self.roar(f, 1.2, SHIFT);
            }
            Mode::Circle => self.circle(f, hz),
            Mode::Volley => self.volley(f, hz),
            Mode::Dive => self.dive(f, hz),
            Mode::Gale => self.blow(f, hz),
            Mode::Storm => self.storm(f, hz),
            Mode::Tumble => {
                self.drop_to(TUMBLE);
                if self.t >= TUMBLE {
                    f.quake(self.pos - Vec3::Y, 0.8);
                    self.go(Mode::Grounded);
                }
            }
            Mode::Grounded => {
                if let Some(k) = self.loose_plate() && self.tug.is_none() && self.t > 0.3 && ((self.t - 0.3) / 0.62).fract() < f.dt / 0.62 {
                    let at = self.rig.joint(k).pos;
                    f.sfx(Sfx::PlateRattle, at);
                    f.burst(Burst::Steam, at + Vec3::Y * 0.1, Vec3::Y + yaw_dir(self.yaw) * 0.3);
                }
                if self.t > GROUNDED {
                    self.go(Mode::Rise);
                }
            }
            Mode::Exposed => {
                if self.t > EXPOSED {
                    self.go(Mode::Rise);
                }
            }
            Mode::Rise => {
                self.fly(f, self.pos.with_y(self.center.y + HEIGHT), 7.0);
                if self.t > 1.2 {
                    self.go(Mode::Circle);
                }
            }
            Mode::Dying => self.fall_apart(f),
        }
        self.shy_from(torch, f, hz);
        if self.mode != Mode::Gone {
            let hurry = if matches!(self.mode, Mode::Dive) && self.t > DIVE_WINDUP { 17.0 } else { 12.0 };
            self.beat += f.dt * self.flapping().0;
            let pose = self.pose(f.player);
            self.rig.follow(f.dt, &pose, self.pos, self.center.y, |k| if k >= WING { hurry + 2.0 } else { hurry });
            // A weak point that lags behind its mount would be unfair to shoot at.
            if !self.rig.is_loose(HEART) {
                let body = self.rig.joint(BODY);
                self.rig.place(HEART, body.child(HEART_AT, Quat::IDENTITY));
            }
        }
    }

    fn roar(&mut self, f: &mut Field, when: f32, end: f32) {
        self.face(f, 2.0);
        if self.t >= when && !self.hit_done {
            self.hit_done = true;
            let head = self.rig.joint(HEAD).pos;
            f.sfx(Sfx::BossRoar, head);
            f.sfx(Sfx::Flutter, self.pos);
            f.ev.push(Event::Shake(0.7));
            f.ev.push(Event::Rumble(0.8, 0.9));
            f.burst(Burst::Magic, head, Vec3::Y);
        }
        if self.t > end {
            self.orbit = dir_yaw(self.pos - self.center);
            self.go(Mode::Circle);
        }
    }

    fn circle(&mut self, f: &mut Field, hz: &mut Hazards) {
        let pace = [0.62, 0.78, 0.72][self.k()];
        self.orbit += self.turn * pace * f.dt;
        let swing = (self.clock * 0.9).sin();
        let goal = self.center + yaw_dir(self.orbit) * self.radius * ORBIT + Vec3::Y * (HEIGHT + swing * 0.7);
        self.fly(f, goal, 11.0);
        self.face_way(f, 2.6);
        let wait = [2.4, 1.9, 1.7][self.k()];
        if self.t < wait {
            return;
        }
        use Mode::*;
        let order: &[Mode] = match self.phase {
            1 => &[Dive, Volley, Gale, Dive],
            2 => &[Storm, Dive, Gale, Dive, Volley],
            _ => &[Dive, Storm, Gale, Dive, Volley],
        };
        let next = order[self.pattern as usize % order.len()];
        self.pattern += 1;
        if self.pattern.is_multiple_of(3) {
            self.turn = -self.turn;
        }
        self.go(next);
        self.from = self.pos;
        f.sfx(Sfx::EnemyAlert, self.pos);
        match next {
            Dive => {
                self.aim = self.floor(f, f.player);
                hz.marker(self.id, self.aim, DIVE_RADIUS, DIVE_WINDUP + DIVE_TIME * 0.5);
            }
            _ => {}
        }
    }
    fn floor(&self, f: &Field, p: Vec3) -> Vec3 {
        let at = self.center + flat(p - self.center).clamp_length_max(self.radius - 0.6);
        at.with_y(steer::ground(f.ph, at.with_y(p.y.max(self.center.y) + 0.8), 5.0).unwrap_or(self.center.y))
    }

    fn volley(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.fly(f, self.from, 4.0);
        self.face(f, 3.4);
        let feathers = FEATHERS - self.lamed();
        while self.count < feathers && self.t >= VOLLEY_WINDUP + self.count as f32 * 0.1 {
            let n = self.count as f32 - (feathers - 1) as f32 * 0.5;
            self.feather(f, hz, n * 0.13, 0.35);
            self.count += 1;
        }
        if self.t > VOLLEY_WINDUP + 1.1 {
            self.go(Mode::Circle);
        }
    }
    /// One of its feathers, thrown from the tip of a wing.
    fn feather(&self, f: &mut Field, hz: &mut Hazards, spread: f32, lead: f32) {
        let tip = self.rig.joint(WING + 2 + 3 * (self.count as usize % 2)).pos;
        let goal = f.player + Vec3::Y * 1.0 + flat(f.player_vel).clamp_length_max(5.0) * lead;
        let dir = Quat::from_rotation_y(spread) * (goal - tip).normalize_or(Vec3::NEG_Y);
        hz.bolts.push(Bolt { pos: tip, vel: dir * 15.0, life: 3.0, damage: 0.1, lead: false });
        f.sfx(Sfx::EnemyShot, tip);
        f.burst(Burst::Leaves, tip, dir);
    }

    fn dive(&mut self, f: &mut Field, hz: &mut Hazards) {
        let away = flat(self.from - self.aim).normalize_or(yaw_dir(self.orbit));
        if self.t < DIVE_WINDUP {
            // Hangs in the air in front of her: this is the time to shoot.
            let hang = self.center + (flat(self.aim + away * 11.0 - self.center)).clamp_length_max(self.radius * 0.95) + Vec3::Y * (HEIGHT - 0.9);
            self.fly(f, hang, 8.0);
            self.face(f, 4.0);
            if self.t < DIVE_WINDUP - 0.45 {
                self.aim = self.aim.lerp(self.floor(f, f.player), 1.0 - (-f.dt * 6.0).exp());
                hz.markers.iter_mut().filter(|m| m.owner == self.id).for_each(|m| m.center = self.aim);
            }
            return;
        }
        if self.count == 0 {
            self.count = 1;
            self.from = self.pos;
            f.sfx(Sfx::MeleeSwing, self.pos);
            f.sfx(Sfx::Flutter, self.pos);
        }
        let k = (self.t - DIVE_WINDUP) / DIVE_TIME;
        if k < 1.0 {
            let low = self.aim + Vec3::Y * 1.25;
            let way = flat(low - self.from).normalize_or(-away);
            let end = self.center + flat(self.aim + way * 10.0 - self.center).clamp_length_max(self.radius * 1.05) + Vec3::Y * HEIGHT;
            // Reaches the ground halfway, and the speed never jumps.
            let (a, b) = if k < 0.5 { (self.from, low) } else { (low, end) };
            let u = (k * 2.0).fract();
            let (along, drop) = (u, if k < 0.5 { (u * PI * 0.5).sin() } else { 1.0 - (u * PI * 0.5).cos() });
            let p = a.lerp(b, along).with_y(a.y + (b.y - a.y) * drop);
            self.vel = (p - self.pos) / f.dt.max(1e-4);
            self.pos = p;
            self.face_way(f, 9.0);
            let gap = flat(f.player - self.pos).length();
            let level = (f.player.y + 0.9 - self.pos.y).abs();
            *f.near_miss |= gap < 3.0 && level < 2.2;
            if gap < 1.7 && level < 1.6 && !self.hit_done {
                self.hit_done = true;
                f.hurt(0.24, self.pos);
            }
            if k > 0.47 && self.count == 1 {
                self.count = 2;
                f.burst(Burst::Dust, self.aim, Vec3::Y);
                f.ev.push(Event::Shake(0.25));
            }
            return;
        }
        self.vel = self.vel.clamp_length_max(8.0);
        self.orbit = dir_yaw(self.pos - self.center);
        self.go(Mode::Circle);
    }

    fn blow(&mut self, f: &mut Field, hz: &mut Hazards) {
        if self.t < GALE_WINDUP * 0.6 {
            self.aim = self.center + -flat(f.player - self.center).normalize_or(yaw_dir(self.orbit)) * self.radius * 0.72 + Vec3::Y * 3.9;
        }
        self.fly(f, self.aim, 9.0);
        self.face(f, 3.0);
        let blown = self.t - GALE_WINDUP;
        if blown > 0.0 && blown < GALE_TIME {
            if (self.t * 1.9).fract() < 1.9 * f.dt {
                f.sfx(Sfx::Flutter, self.pos);
                f.ev.push(Event::Shake(0.12));
            }
            if blown > 0.7 + self.count as f32 * 0.62 {
                self.feather(f, hz, 0.0, 0.0);
                self.count += 1;
            }
        }
        if self.t > GALE_WINDUP + GALE_TIME + 0.4 {
            self.orbit = dir_yaw(self.pos - self.center);
            self.go(Mode::Circle);
        }
    }

    fn storm(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.fly(f, self.center + Vec3::Y * (HEIGHT + 2.0) + yaw_dir(self.orbit) * 4.0, 7.0);
        self.face(f, 2.0);
        let most = STROKES[self.k()];
        if self.count < most && self.t > 0.5 + self.count as f32 * STROKE_GAP {
            // Every other one cuts off her way.
            let lead = if self.count % 2 == 1 { flat(f.player_vel).clamp_length_max(6.0) * 0.8 } else { Vec3::ZERO };
            let at = self.floor(f, f.player + lead);
            hz.marker(self.id, at, STROKE_RADIUS, STROKE_TIME);
            self.strokes.push((at, 0.0));
            f.sfx(Sfx::Tick, at);
            self.count += 1;
        }
        if self.t > 0.5 + most as f32 * STROKE_GAP + 0.5 {
            self.orbit = dir_yaw(self.pos - self.center);
            self.go(Mode::Circle);
        }
    }
    fn strike(&mut self, f: &mut Field) {
        for (at, t) in &mut self.strokes {
            let before = *t;
            *t += f.dt;
            if before < STROKE_TIME && *t >= STROKE_TIME {
                let gap = flat(f.player - *at).length();
                let level = (f.player.y - at.y).abs() < 2.5;
                *f.near_miss |= gap < STROKE_RADIUS + 1.0 && level;
                if gap < STROKE_RADIUS && level {
                    f.hurt(0.2, *at);
                }
                f.sfx(Sfx::BossSlam, *at);
                f.burst(Burst::Magic, *at, Vec3::Y);
                f.burst(Burst::Explosion, *at, Vec3::Y * 0.2);
                f.ev.push(Event::Shake(0.35 * (1.0 - gap / 25.0).clamp(0.0, 1.0)));
            }
        }
        self.strokes.retain(|s| s.1 < STROKE_TIME + STROKE_GLOW);
    }

    /// In the dark its eyes are wide open.
    fn shy_from(&mut self, torch: Option<&Torch>, f: &mut Field, hz: &mut Hazards) {
        let head = self.rig.joint(HEAD).pos;
        let flying = matches!(self.mode, Mode::Circle | Mode::Volley | Mode::Gale | Mode::Storm) || self.mode == Mode::Dive && self.t < DIVE_WINDUP;
        let seen = flying && torch.is_some_and(|t| t.lights(head, 1.5) && steer::visible(f.ph, t.pos, head));
        // By day the light only bothers it: it cries and turns its head away.
        let most = if self.phase == 3 { 1.0 } else { 0.6 };
        let before = self.dazzled;
        self.dazzled = (self.dazzled + f.dt * if seen { 1.0 / DAZZLE } else { -0.6 }).clamp(0.0, most);
        if before < 0.3 && self.dazzled >= 0.3 {
            f.sfx(Sfx::Flutter, head);
            self.rig.kick(flat(head - f.player).normalize_or_zero() * 2.0 + Vec3::Y);
        }
        if self.dazzled >= 1.0 {
            f.burst(Burst::Sparkle, head, Vec3::Y);
            self.tumble(f, hz);
        }
    }

    fn fall_apart(&mut self, f: &mut Field) {
        if self.t < TUMBLE {
            self.drop_to(TUMBLE);
        }
        const ORDER: [usize; 9] = [WING + 2, WING + 5, TAIL, TAIL + 3, WING + 1, PLATE, WING + 4, TALON, PLATE + 1];
        let step = ((self.t - TUMBLE).max(0.0) / 0.24) as u32;
        if step > self.count && self.t < BLAST {
            self.count = step;
            let k = ORDER[(step as usize - 1) % ORDER.len()];
            let at = self.rig.joint(k).pos;
            self.rig.release(k, flat(at - self.pos).normalize_or_zero() * 3.0 + Vec3::Y * 3.5);
            f.burst(Burst::Explosion, at, Vec3::Y * 0.3);
            f.burst(Burst::Leaves, at, Vec3::Y);
            f.sfx(if step.is_multiple_of(3) { Sfx::BossSlam } else { Sfx::EnemyHit }, at);
            f.ev.push(Event::Shake(0.25));
        }
        if self.t >= BLAST && !self.hit_done {
            self.hit_done = true;
            let heart = self.rig.joint(HEART).pos;
            self.rig.shatter(heart, Vec3::ZERO, 7.0);
            for d in [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z] {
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

    fn fly(&mut self, f: &Field, goal: Vec3, speed: f32) {
        let d = goal - self.pos;
        let want = d.normalize_or_zero() * speed * (d.length() / 2.6).min(1.0);
        self.vel += (want - self.vel) * (1.0 - (-f.dt * 2.6).exp());
        self.pos += self.vel * f.dt;
        let side = self.vel.dot(yaw_dir(self.yaw + PI * 0.5));
        let ease = 1.0 - (-f.dt * 3.0).exp();
        self.bank += ((-side * 0.07).clamp(-0.7, 0.7) - self.bank) * ease;
        self.pitch += ((self.vel.y * -0.06).clamp(-0.5, 0.5) - self.pitch) * ease;
    }
    fn drop_to(&mut self, time: f32) {
        let k = (self.t / time).clamp(0.0, 1.0);
        self.pos = self.from.lerp(self.aim, k).with_y(self.from.y + (self.aim.y - self.from.y) * k * k);
        self.vel = Vec3::ZERO;
        self.bank = (k * PI).sin() * 0.9;
    }
    fn face(&mut self, f: &Field, rate: f32) {
        self.yaw = turn_towards(self.yaw, dir_yaw(f.player - self.pos), rate * f.dt);
    }
    fn face_way(&mut self, f: &Field, rate: f32) {
        if flat(self.vel).length() > 1.0 {
            self.yaw = turn_towards(self.yaw, dir_yaw(self.vel), rate * f.dt);
        }
    }

    // ---------- Pose ----------

    /// Beats per second in radians, and how wide they are.
    fn flapping(&self) -> (f32, f32) {
        match self.mode {
            Mode::Gale if self.t > GALE_WINDUP => (11.0, 0.85),
            Mode::Gale => (3.0, 0.3),
            Mode::Dive if self.t > DIVE_WINDUP => (0.0, 0.0),
            Mode::Dive | Mode::Volley | Mode::Awaken | Mode::Rise | Mode::Shift => (8.0, 0.6),
            Mode::Circle | Mode::Storm => (4.6, 0.42),
            _ => (0.0, 0.0),
        }
    }

    fn pose(&self, player: Vec3) -> Vec<Joint> {
        let mut j = vec![Joint::default(); COUNT];
        let swoop = if self.mode == Mode::Dive { smooth((self.t - DIVE_WINDUP) / 0.15) } else { 0.0 };
        let folded = match self.mode {
            Mode::Dormant => 1.0,
            Mode::Awaken => 1.0 - smooth((self.t - 0.5) / 0.9),
            _ => 0.0,
        };
        let limp = match self.mode {
            Mode::Tumble => smooth(self.t / 0.3),
            Mode::Grounded | Mode::Exposed | Mode::Dying => 1.0,
            Mode::Rise => 1.0 - smooth(self.t / 0.7),
            _ => 0.0,
        };
        let raised = match self.mode {
            Mode::Gale => 1.0 - smooth(self.t / GALE_WINDUP),
            Mode::Shift | Mode::Awaken => 0.4,
            _ => 0.0,
        };
        // Upright when it hovers and shows its breast, level when it travels.
        let upright = match self.mode {
            Mode::Dormant | Mode::Awaken | Mode::Gale | Mode::Shift | Mode::Volley => 0.85,
            Mode::Dive => 0.85 * (1.0 - swoop),
            Mode::Storm => 0.6,
            _ => 0.12,
        } * (1.0 - limp);
        let breath = (self.clock * 1.6).sin();
        // It beats its wings against the rope and is dragged along all the same.
        let (drag, strain) = self.tug.as_ref().map_or((Vec3::ZERO, 0.0), |t| (flat(t.from - self.pos).normalize_or_zero() * (0.28 * t.strain + 0.12 * t.given), t.strain));
        let tilt = Quat::from_rotation_z(self.bank) * Quat::from_rotation_x(self.pitch * (1.0 - upright) - 0.95 * upright - 0.5 * limp);
        let haul = Quat::from_rotation_z((self.clock * 9.0).sin() * 0.05 * f32::from(self.tug.is_some())) * Quat::from_rotation_x(-0.20 * strain);
        let body = Joint::new(self.pos + Vec3::Y * (0.05 * breath + 0.10 * strain) + drag, Quat::from_rotation_y(self.yaw) * tilt * haul);
        j[BODY] = body;
        let open = match self.mode {
            Mode::Dying => 1.0,
            _ if self.lens_open() => 0.3,
            _ => 0.0,
        };
        let next = self.loose_plate();
        let loose = |k: usize| if next == Some(k) { tear::loose(self.t - 0.3, self.clock, self.tug.as_ref()) } else { Default::default() };
        let pulled = |k: usize| self.tug.as_ref().filter(|_| next == Some(k)).map_or(Vec3::ZERO, |t| body.rot.inverse() * (t.from - body.pos).normalize_or(Vec3::Z) * 0.24 * t.strain);
        for (k, s) in SIDES.into_iter().enumerate() {
            let (a, b) = (loose(PLATE + k), loose(GUARD + k));
            j[PLATE + k] = body.child(vec3((0.24 + 0.55 * open + 0.42 * a.gap) * s, -0.34 - 0.1 * open - 0.12 * a.gap, 0.62 + 0.1 * open + 0.34 * a.gap) + a.shake + pulled(PLATE + k), Quat::from_rotation_y((1.2 * open + 1.0 * a.gap) * s));
            j[GUARD + k] = body.child(vec3((0.50 + 0.22 * b.gap) * s, 0.42 + 0.38 * b.gap, 0.40) + b.shake + pulled(GUARD + k), Quat::from_rotation_z((-0.62 + 0.8 * b.gap) * s));
            j[TALON + k] = body.child(vec3(0.34 * s, -0.72, -0.35), Quat::from_rotation_x(0.9 * (1.0 - upright) - 1.3 * swoop));
        }
        j[HEART] = body.child(HEART_AT, Quat::IDENTITY);
        let neck = body.child(vec3(0.0, 0.34, 1.02), Quat::from_rotation_x(-0.5 + 0.9 * upright + 0.5 * limp));
        j[NECK] = neck;
        let at = neck.point(vec3(0.0, 0.16, 0.72));
        let look = (player + Vec3::Y * 1.2 - at).normalize_or(Vec3::Z);
        let turn = angle_diff(self.yaw, dir_yaw(look)).clamp(-1.3, 1.3) * (1.0 - limp) + 1.1 * smooth(self.dazzled / 0.45);
        let down = (-look.y).clamp(-0.6, 1.1) * (1.0 - limp) + 0.5 * limp;
        j[HEAD] = Joint::new(at, Quat::from_rotation_y(self.yaw + turn) * Quat::from_rotation_x(down));
        for k in 0..TAILS {
            let n = k as f32 - 2.0;
            let wave = (self.clock * 2.1 - n.abs() * 0.6).sin() * 0.1;
            let rot = Quat::from_rotation_y(-n * 0.24 * (1.0 - 0.5 * folded)) * Quat::from_rotation_x(wave - 0.25 * upright + 0.1);
            j[TAIL + k] = body.child(vec3(0.13 * n, 0.02, -0.95), rot);
        }
        let (_, wide) = self.flapping();
        for (w, s) in SIDES.into_iter().enumerate() {
            let mut joint = body.child(vec3(0.42 * s, 0.3, 0.4), Quat::IDENTITY);
            for n in 0..3 {
                let lag = n as f32 * 0.55;
                let fight = if self.tug.is_some() { (self.clock * 13.0 - lag + w as f32 * 0.9).sin() * [0.20, 0.22, 0.25][n] } else { 0.0 };
                let flap = (self.beat - lag).sin() * wide * [1.0, 0.75, 0.6][n] + fight;
                // Up, back and along the wing, for each joint from the shoulder outwards.
                let lift = flap + 0.16 + 0.7 * raised * [1.0, 0.5, 0.3][n] - swoop * [0.1, -0.1, 0.0][n] - limp * [0.5, 0.12, 0.05][n] - folded * [0.9, 0.1, 0.0][n];
                let sweep = swoop * [0.75, 0.35, 0.3][n] + folded * [1.25, 0.25, 0.1][n] + limp * [0.25, -0.2, 0.2][n] - 0.12;
                // A wing folds like a fan: the middle part turns back against the first.
                let fold = if n == 1 { -folded * 0.3 } else { 0.0 };
                let rot = Quat::from_rotation_y((sweep + fold) * s) * Quat::from_rotation_z(lift * s) * Quat::from_rotation_x(flap * 0.35);
                joint = Joint::new(joint.pos, joint.rot * rot);
                j[WING + w * 3 + n] = joint;
                joint = joint.child(vec3(WING_PARTS[n] * s, 0.0, 0.0), Quat::IDENTITY);
            }
        }
        j
    }
}

/// How long a stroke of lightning can be seen.
pub const STROKE_GLOW: f32 = 0.28;
pub const STROKE_AT: f32 = STROKE_TIME;
const HEART_AT: Vec3 = Vec3::new(0.0, -0.3, 0.66);
/// The ring that hangs on its left breastplate, and the one on its left guard.
pub const RING_AT: Vec3 = Vec3::new(0.06, -0.02, 0.30);
pub const GUARD_RING: Vec3 = Vec3::new(0.06, 0.17, 0.10);

/// Phase of the glowing ring around what can be shot now, for the view.
pub fn pulse(time: f32) -> f32 {
    0.5 + 0.5 * (time * TAU * 1.1).sin()
}
