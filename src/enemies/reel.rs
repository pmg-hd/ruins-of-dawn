//! What the blows of her fists and feet do to a body: a snapped head, a fall on the back, a flight into the others. `Guardian::damage` decides
//! how much it hurts, this is how it looks and where it ends up.
use super::{
    Field, Tokens,
    drag::Drag,
    guardian::{Guardian, Mode},
    hazards::Hazards,
    raiders::person,
    rig::{Joint, smooth},
    steer::{self, flat},
};
use crate::{types::*, world::SpawnKind};
use std::f32::consts::TAU;

const GRAVITY: f32 = 16.0;
/// Seconds of getting up again.
const RISE: f32 = 0.5;
/// Whoever falls deeper than this does not come back.
const ABYSS: f32 = 7.0;
/// A body that flies this fast takes others with it, and a wall hurts.
const RAM: f32 = 3.6;
const RAM_DAMAGE: f32 = 14.0;
const WALL_DAMAGE: f32 = 14.0;

/// How a guardian was hit last.
#[derive(Clone, Debug, Default)]
pub struct Reel {
    how: Option<Strike>,
    /// Seconds of it, and the direction of the blow.
    span: f32,
    dir: Vec3,
    /// Off the ground, and how fast it goes up. `peak` is the highest point.
    air: bool,
    rise: f32,
    peak: f32,
    /// Sent flying by her: whom it has run into already.
    thrown: bool,
    met: Vec<u32>,
    /// Her hook has pulled it off its feet.
    pub(super) drag: Option<Drag>,
}

/// Small enough to be thrown about. The others only lose their balance.
pub(super) fn light(kind: SpawnKind) -> bool {
    !matches!(kind, SpawnKind::Brute | SpawnKind::Captain)
}

impl Reel {
    /// On the rope to her, `dir` being the way there.
    pub(super) fn pulled(drag: Drag, dir: Vec3, floor: f32) -> Self {
        Self { span: drag.span(), dir, peak: floor, thrown: true, drag: Some(drag), ..Default::default() }
    }
    /// Back on the floor, and nobody is knocked over by it any more.
    pub(super) fn land(&mut self) {
        (self.air, self.thrown) = (false, false);
    }
    pub(super) fn way(&self) -> Vec3 {
        self.dir
    }
    /// Nothing holds it up any more.
    pub(super) fn drop_from(&mut self, height: f32) {
        (self.air, self.rise, self.peak) = (true, 0.0, height);
    }
    pub fn span(&self) -> f32 {
        if self.flat_out() { self.span } else { 1.0 }
    }
    /// Thrown about rather than shaken.
    pub fn flat_out(&self) -> bool {
        self.how.is_some() || self.drag.is_some()
    }
    pub fn airborne(&self) -> bool {
        self.air
    }
    /// 0..1: down on the floor, `t` seconds after the blow.
    fn down(&self, t: f32, fall: f32) -> f32 {
        smooth(t / fall) * (1.0 - smooth((t - (self.span - RISE)) / RISE))
    }
    /// Turn of the whole body about its middle in world space, and how much of its height it loses.
    fn turn(&self, t: f32) -> (Quat, f32) {
        let over = |a: f32| Quat::from_axis_angle(Vec3::Y.cross(self.dir).normalize_or(Vec3::X), a);
        if let Some(d) = self.drag { return (over(d.lean(t)), 0.0) }
        let Some(how) = self.how.filter(|_| t < self.span) else { return (Quat::IDENTITY, 0.0) };
        let pulse = smooth(t / 0.08) * (1.0 - smooth((t - 0.10) / (self.span - 0.10)));
        match how {
            Strike::Head => (over(0.46 * pulse), 0.0),
            Strike::Belly => (over(-0.60 * pulse), 0.10 * pulse),
            Strike::Break => (over(0.40 * pulse), 0.0),
            // The feet go the way of the blow, the head the other one.
            Strike::Legs => (over(-1.50 * self.down(t, 0.30)), self.down(t, 0.30)),
            Strike::Slam => (over(-1.50 * self.down(t, 0.15)), self.down(t, 0.15)),
            Strike::Shove => (over(1.50 * self.down(t, 0.42)), self.down(t, 0.42)),
            Strike::Launch => (over(1.50 * self.down(t, 0.55)), self.down(t, 0.55)),
            Strike::Spin => {
                let gone = (t / 0.75).min(1.0);
                let spin = TAU * 1.5 * (1.0 - (1.0 - gone).powi(3));
                let sway = 0.26 * (1.0 - smooth((t - self.span + 0.5) / 0.5)) * smooth(t / 0.3);
                let round = vec3((t * 4.6).sin(), 0.0, (t * 4.6).cos());
                // Half a turn more brings its face back to where it was.
                let rest = TAU * 0.5 * smooth((t - 0.75) / (self.span - 0.75));
                (Quat::from_axis_angle(round, sway) * Quat::from_rotation_y(-spin - rest), 0.0)
            }
        }
    }
}

impl Guardian {
    /// Lies there, or is on its way down or up.
    pub fn down(&self) -> bool {
        self.mode == Mode::Stagger && matches!(self.reel.how, Some(Strike::Legs | Strike::Slam | Strike::Shove | Strike::Launch))
    }
    /// On the floor, and still there in `lead` seconds.
    pub fn floored(&self, lead: f32) -> bool {
        self.down() && (!self.reel.air || self.reel.how == Some(Strike::Legs)) && self.t + lead < self.reel.span - RISE * 0.5
    }
    pub(super) fn thrown(&self) -> bool {
        self.reel.thrown && (self.reel.air || flat(self.velocity()).length() > RAM)
    }
    /// Takes a blow that gets through to the body. What is heavy keeps its footing.
    pub(super) fn take_blow(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, how: Strike, dir: Vec3) {
        let dir = flat(dir).normalize_or(-yaw_dir(self.yaw));
        // On the floor or in the air a light one only keeps it there.
        let light = matches!(how, Strike::Head | Strike::Belly | Strike::Break | Strike::Spin);
        if self.down() && light && (self.reel.air || self.t < self.reel.span - RISE) {
            if self.reel.air { self.reel.rise = self.reel.rise.max(2.8) } else { self.t = self.t.min(0.6) }
            return self.rig.kick(dir * 3.0 + Vec3::Y * 2.0);
        }
        // Blows from above press whoever lies there down, but he gets up when he would have.
        if self.down() && matches!(how, Strike::Slam) && !self.reel.air { return self.rig.kick(Vec3::Y * -3.0) }
        self.recoil(tokens, hz, dir);
        let (span, speed, up) = match how {
            Strike::Head => (0.62, 1.9, 0.0),
            Strike::Belly => (0.78, 1.5, 0.0),
            Strike::Break => (1.45, 6.0, 0.0),
            Strike::Legs => (1.55, 2.0, 1.6),
            Strike::Slam => (1.70, 0.4, 0.0),
            Strike::Spin => (1.90, 3.2, 0.0),
            Strike::Shove => (1.55, 9.0, 2.7),
            Strike::Launch => (1.85, 2.4, 6.4),
        };
        self.push(dir * speed);
        let (rise, air) = (up, up > 0.0);
        self.reel = Reel { how: Some(how), span, dir, air, rise, peak: self.pos.y, thrown: matches!(how, Strike::Shove | Strike::Launch | Strike::Break), ..Default::default() };
        if span > 1.0 { f.burst(Burst::Dust, self.pos, Vec3::Y) }
    }
    /// It is on its feet again.
    pub(super) fn recover_from_blow(&mut self) {
        if !self.reel.air { self.reel = Reel::default() }
    }

    /// Flies until it hits something. She may send it over an edge: then it falls, and that is the end of it.
    pub(super) fn fly(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        let v = flat(self.velocity());
        let (speed, dir) = (v.length(), v.normalize_or_zero());
        let chest = self.pos + Vec3::Y * 0.8;
        if speed > 0.1 && f.ph.ray(chest, dir, self.radius() * 0.8 + speed * f.dt).is_some() {
            self.push(v * -0.18);
            if speed > RAM { self.crash(f, tokens, hz, chest + dir * self.radius(), -dir) }
        } else {
            self.pos += v * f.dt;
        }
        self.reel.rise -= GRAVITY * f.dt;
        self.pos.y += self.reel.rise * f.dt;
        self.reel.peak = self.reel.peak.max(self.pos.y);
        if self.reel.rise <= 0.0 && let Some(y) = steer::ground(f.ph, self.pos, 0.02).filter(|y| *y >= self.pos.y - 0.02) {
            self.pos.y = y;
            self.reel.air = false;
            let fell = self.reel.peak - y;
            self.push(flat(self.velocity()) * 0.5);
            f.burst(Burst::Dust, self.pos, Vec3::Y);
            f.sfx(Sfx::Land, self.pos);
            if fell > 2.6 && self.awake() { self.bruise(f, tokens, hz, (fell - 2.0) * 22.0) }
        } else if self.reel.peak - self.pos.y > ABYSS && self.awake() {
            self.hp = 0.0;
            self.die(f, tokens, hz, Vec3::ZERO);
        }
    }
    /// Against a wall.
    fn crash(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, at: Vec3, back: Vec3) {
        f.burst(Burst::Dust, at, back);
        f.sfx(Sfx::HardLand, at);
        f.ev.push(Event::Shake(0.08));
        if self.awake() { self.bruise(f, tokens, hz, WALL_DAMAGE) }
    }
    fn bruise(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, amount: f32) {
        self.hp -= amount;
        self.flash = 1.0;
        if self.hp <= 0.0 { self.die(f, tokens, hz, Vec3::ZERO) }
    }

    /// A joint of its body, as the blow leaves it.
    pub(super) fn bowl(&self, j: Joint) -> Joint {
        let (turn, low) = self.posture();
        if turn == Quat::IDENTITY && low == 0.0 { return j }
        let middle = self.pos + Vec3::Y * self.middle();
        let lower = Vec3::Y * low * (self.middle() - self.thick()).max(0.0);
        Joint { pos: middle + turn * (j.pos - middle) - lower, rot: turn * j.rot, ..j }
    }
    fn posture(&self) -> (Quat, f32) {
        if self.mode == Mode::Stagger { self.reel.turn(self.t) } else { (Quat::IDENTITY, 0.0) }
    }
    fn middle(&self) -> f32 {
        if person(self.kind) { 1.0 } else { self.stature() * 0.8 }
    }
    /// How far its middle is below where it would be if it stood.
    pub(super) fn lowered(&self) -> f32 {
        self.posture().1 * (self.middle() - self.thick()).max(0.0)
    }
    /// Height of its middle when it lies on its back.
    fn thick(&self) -> f32 {
        if person(self.kind) { 0.17 } else { 0.32 }
    }
}

/// Bodies in flight knock others over. Each of them takes every other one along only once.
pub(super) fn ram(all: &mut [Guardian]) -> Vec<(u32, Vec3, Vec3)> {
    let mut hits = vec![];
    for a in 0..all.len() {
        if !all[a].thrown() { continue }
        for b in 0..all.len() {
            let (one, other) = (&all[a], &all[b]);
            let d = other.pos - one.pos;
            let near = flat(d).length() < one.radius() + other.radius() + 0.25 && d.y.abs() < 1.5;
            if a == b || !near || !other.awake() || other.reel.thrown && other.mode == Mode::Stagger || one.reel.met.contains(&other.id) { continue }
            let (id, at) = (other.id, other.center());
            hits.push((id, at, flat(one.velocity()).normalize_or(flat(d).normalize_or(Vec3::Z))));
            all[a].reel.met.push(id);
            let slower = flat(all[a].velocity()) * 0.55;
            all[a].push(slower);
        }
    }
    hits
}
pub(super) const fn ram_damage() -> f32 {
    RAM_DAMAGE
}
