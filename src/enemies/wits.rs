//! How the rank and file fight. Whoever is shot at does not stand there: they jump aside or run for cover, shoot from behind it and come
//! out somewhere else. Who stays behind a wall gets a pot of embers over it, and who climbs out of reach does too. Nobody shoots through
//! a friend, and whoever has lost sight of her looks for the way round.
use super::{
    Field, Tokens, bodies::Attack, guardian::{Guardian, Mode}, hazards::{self, Hazards, Pot}, path,
    steer::{self, flat},
};
use crate::{types::*, world::SpawnKind};

/// Seconds behind something, or out of reach, after which somebody throws.
const DUG_IN: f32 = 2.6;
/// Distances from which a pot can be thrown.
const THROW: std::ops::Range<f32> = 5.0..21.0;
/// Seconds without a view of her after which the way round is looked for, and between two searches.
const BLIND: f32 = 0.8;
const THINK: f32 = 1.5;
/// She gets this close to somebody behind cover: time to leave it.
const FOUND: f32 = 4.5;

/// Damage in a short time that makes each kind get out of the way, and seconds until it can do so again.
const fn nerves(kind: SpawnKind) -> Option<(f32, f32)> {
    match kind {
        SpawnKind::Sentinel => Some((50.0, 3.6)),
        SpawnKind::Thug => Some((55.0, 4.0)),
        SpawnKind::Archer => Some((36.0, 3.8)),
        SpawnKind::Gunner => Some((30.0, 3.4)),
        SpawnKind::Stalker => Some((20.0, 1.9)),
        _ => None,
    }
}
pub fn shooter(kind: SpawnKind) -> bool {
    matches!(kind, SpawnKind::Archer | SpawnKind::Gunner)
}

/// Marks whoever would hit a friend instead of her.
pub fn lines_of_fire(all: &mut [Guardian], her: Vec3) {
    for k in 0..all.len() {
        if !shooter(all[k].kind) || !all[k].hunting() {
            continue;
        }
        let from = all[k].pos;
        let way = flat(her - from);
        let (long, dir) = (way.length(), way.normalize_or(Vec3::Z));
        let between = |g: &Guardian| {
            let d = flat(g.pos - from);
            let along = d.dot(dir);
            along > 0.8 && along < long - 0.6 && (d - dir * along).length() < g.radius() + 0.25 && (g.pos.y - from.y).abs() < 1.6
        };
        all[k].crossed = all.iter().enumerate().any(|(n, g)| n != k && g.awake() && between(g));
    }
}

impl Guardian {
    /// Takes note of a hit, and gets out of the way when they come one after the other: to cover if there is any, or else aside.
    pub(super) fn flinch_from(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, dealt: f32) {
        let Some((limit, rest)) = nerves(self.kind) else { return };
        self.tactics.pressure += dealt;
        if !matches!(self.mode, Mode::Hunt | Mode::Engage) {
            return;
        }
        // Once in its life it falls back to get its breath, if there is somewhere to go.
        if !shooter(self.kind) && self.kind != SpawnKind::Stalker && !self.tactics.spent && self.health() < 0.35 {
            self.tactics.spent = true;
            if self.take_refuge(f) {
                tokens.release(self.id);
                hz.cancel(self.id);
                self.cooldown = self.cooldown.max(3.2);
                return self.go(Mode::Hunt);
            }
        }
        if self.tactics.pressure < limit || self.tactics.breath > 0.0 {
            return;
        }
        tokens.release(self.id);
        hz.cancel(self.id);
        if shooter(self.kind) && self.take_refuge(f) {
            self.cooldown = self.cooldown.max(1.6);
            (self.tactics.pressure, self.tactics.breath) = (0.0, rest);
            return self.go(Mode::Hunt);
        }
        let side = if self.roll() > 0.5 { 1.0 } else { -1.0 };
        self.strafe = side;
        self.leap(f, Vec3::Y.cross(flat(f.player - self.pos)) * side);
        (self.tactics.pressure, self.tactics.breath) = (0.0, rest);
    }

    /// Looks for a place that she does not see. False if there is none near.
    pub(super) fn take_refuge(&mut self, f: &Field) -> bool {
        let found = self.spot(f, false);
        (self.refuge, self.tactics.corner) = found.map_or((None, None), |(p, c)| (Some(p), c));
        self.refuge.is_some()
    }

    /// Way of somebody hurt who fell back, until it has its breath again.
    pub(super) fn recover_breath(&mut self, place: Vec3) -> Vec3 {
        if self.cooldown <= 0.2 {
            (self.refuge, self.tactics.corner) = (None, None);
        }
        self.tactics.corner = self.tactics.corner.filter(|c| flat(*c - self.pos).length() > 0.6);
        let d = flat(self.tactics.corner.unwrap_or(place) - self.pos);
        if d.length() > 0.35 { d.normalize() * self.speed() * 1.25 } else { Vec3::ZERO }
    }

    /// Way of somebody who shoots: behind something while the weapon is not ready, out of it for the shot, and never close.
    pub(super) fn shoot_and_hide(&mut self, f: &Field, dir: Vec3, dist: f32, tangent: Vec3) -> Vec3 {
        self.tactics.ducking = false;
        if self.cooldown <= 0.2 || dist < FOUND {
            (self.refuge, self.tactics.corner) = (None, None);
        }
        if let Some(place) = self.refuge {
            self.tactics.corner = self.tactics.corner.filter(|c| flat(*c - self.pos).length() > 0.6);
            let d = flat(self.tactics.corner.unwrap_or(place) - self.pos);
            if d.length() > 0.35 {
                return d.normalize() * self.speed() * 1.3;
            }
            self.tactics.ducking = true;
            // She has come around: somewhere else.
            if self.tactics.think <= 0.0 && steer::visible(f.ph, f.player + Vec3::Y * 1.4, self.pos + Vec3::Y * 0.8) {
                self.tactics.think = 0.5;
                self.take_refuge(f);
            }
            return Vec3::ZERO;
        }
        let blind = self.cooldown <= 0.2 && !steer::visible(f.ph, self.crown(), f.player + Vec3::Y * 1.2);
        if blind {
            // The closest place with a clear shot; not always the one it came from.
            let near = |p: &Vec3| flat(*p - self.pos).length() > 0.4;
            self.tactics.perch = self.tactics.perch.filter(near);
            if self.tactics.perch.is_none() && self.tactics.think <= 0.0 {
                self.tactics.think = 0.5;
                self.tactics.perch = self.spot(f, true).map(|(p, _)| p);
            }
            if let Some(p) = self.tactics.perch {
                return flat(p - self.pos).normalize_or(dir) * self.speed();
            }
        } else {
            self.tactics.perch = None;
        }
        let (near, far, drift) = if self.kind == SpawnKind::Archer { (8.0, 14.0, 1.2) } else { (7.5, 14.0, 1.8) };
        let gap = if blind { 1.0 } else if dist < near { -1.0 } else if dist > far { 1.0 } else { 0.0 };
        dir * gap * self.speed() + tangent * if blind { 0.6 } else if self.crossed { self.speed() } else { drift }
    }

    /// Without a view of her it finds out the way round. Returns where to go now.
    pub(super) fn way_round(&mut self, f: &mut Field) -> Option<Vec3> {
        let sees = steer::visible(f.ph, self.crown(), f.player + Vec3::Y * if f.crouching && !shooter(self.kind) { 0.8 } else { 1.3 });
        self.tactics.blind = if sees { 0.0 } else { self.tactics.blind + f.dt };
        if sees || self.refuge.is_some() || shooter(self.kind) && self.tactics.perch.is_some() {
            self.route.clear();
            return None;
        }
        if self.tactics.blind > BLIND && self.tactics.think <= 0.0 && f.paths > 0 {
            f.paths -= 1;
            self.tactics.think = THINK;
            self.route = path::pursue(f.ph, self.pos, self.senses.place, self.radius()).unwrap_or_default();
        }
        self.follow_route()
    }
    /// The next place of its way, if there is one.
    pub(super) fn follow_route(&mut self) -> Option<Vec3> {
        while self.route.last().is_some_and(|p| flat(*p - self.pos).length() < 0.55) {
            self.route.pop();
        }
        self.route.last().copied()
    }

    /// Somebody who was called comes running from where she could not see it.
    pub(super) fn come_in(&mut self, f: &mut Field, crowd: Vec3) {
        let close = flat(f.player - self.pos).length() < 6.0 && steer::visible(f.ph, self.crown(), f.player + Vec3::Y * 1.3);
        let next = self.follow_route();
        let Some(next) = next.filter(|_| !close && self.t < 9.0) else {
            self.route.clear();
            self.cooldown = self.cooldown.max(0.3);
            return self.go(Mode::Hunt);
        };
        let way = flat(next - self.pos).normalize_or_zero();
        self.face(f, dir_yaw(way), 9.0);
        self.walk(f, way * self.speed() * 1.15 + crowd * 0.3);
    }

    /// How long she has been where its own weapon does not get at her.
    pub(super) fn count_barred(&mut self, f: &Field) {
        let level = (f.player.y - self.pos.y).abs() < 1.9;
        let barred = if shooter(self.kind) { self.tactics.blind > 0.0 || f.tucked } else { !level };
        self.tactics.barred = if barred { self.tactics.barred + f.dt } else { 0.0 };
    }
    /// Throws a pot of embers at whoever stays where nothing else reaches her. True once it has begun.
    pub(super) fn smoke_out(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) -> bool {
        let throws = shooter(self.kind) || matches!(self.kind, SpawnKind::Sentinel | SpawnKind::Thug);
        let dist = flat(f.player - self.pos).length();
        if !throws || self.tactics.barred < DUG_IN || f.dug_in < DUG_IN || !THROW.contains(&dist) || !tokens.may_throw() {
            return false;
        }
        // Over water or a drop there is nothing for it to land on.
        let Some(y) = steer::ground(f.ph, f.player, 1.6) else { return false };
        let goal = f.player.with_y(y);
        let Some(time) = hazards::arc(f.ph, self.hand(), goal) else { return false };
        if !tokens.take(self.id) {
            return false;
        }
        tokens.thrown();
        self.aim = self.hand() + hazards::throw(self.hand(), goal, time);
        (self.goal, self.loft) = (goal, time);
        self.begin(Attack::Lob, f, hz);
        true
    }
    fn hand(&self) -> Vec3 {
        self.pos + Vec3::Y * 2.0
    }
    pub(super) fn let_fly(&mut self, f: &mut Field, hz: &mut Hazards, damage: f32) {
        let from = self.hand();
        let time = self.loft;
        let vel = hazards::throw(from, self.goal, time);
        hz.marker(self.id.wrapping_add(super::POT), self.goal, hazards::POT_RADIUS, time);
        hz.pots.push(Pot { pos: from, vel, t: 0.0, time, damage });
        f.sfx(Sfx::MeleeSwing, from);
    }
}
