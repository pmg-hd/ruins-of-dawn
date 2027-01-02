//! How the captain of the smugglers fights. His blunderbuss holds a single load, so after a shot he goes behind something to ram down the next
//! one, comes out where she does not expect him, and only closes in with the sabre when it suits him. Under fire he jumps aside; after his
//! blows he jumps back. She gets her chances while he is open after a thrust, and by going around his cover.
use super::{Field, Tokens, bodies::Attack, guardian::{Guardian, Mode}, hazards::{Bolt, Hazards}, steer::{self, flat}};
use crate::types::*;

/// Seconds that he takes to load, in peace or against the wall.
const LOAD: f32 = 2.1;
const LOAD_FURIOUS: f32 = 1.5;
/// Distance at which he likes to circle her.
const GAP: f32 = 8.5;
/// She gets this close to his cover: time to leave it.
const FOUND: f32 = 4.2;
/// Damage in a short time that makes him jump aside, and what of it he forgets per second.
const PRESSURE: f32 = 48.0;
const RELIEF: f32 = 22.0;
/// Seconds between two of his dodges.
const BREATH: f32 = 2.8;
const BREATH_FURIOUS: f32 = 2.0;
/// Balls of one load, and half the angle of the outer ones.
const BALLS: usize = 7;
const SPREAD: f32 = 0.15;
/// Beyond this the load of the blunderbuss is spent.
const CARRY: f32 = 0.75;
/// Longest time that he follows one plan before he changes his mind.
const PATIENCE: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Plan {
    #[default]
    Shoot,
    Rush,
}
/// What he does, one after the other. Not at random: it can be learned.
const PLANS: [Plan; 5] = [Plan::Shoot, Plan::Rush, Plan::Shoot, Plan::Shoot, Plan::Rush];

#[derive(Clone, Debug)]
pub struct Tactics {
    turn: usize,
    /// Seconds until the blunderbuss is loaded again.
    load: f32,
    pub(super) pressure: f32,
    pub(super) breath: f32,
    /// Where he hides, and whether he is there.
    refuge: Option<Vec3>,
    /// Corner on the way there, until he has passed it.
    pub(super) corner: Option<Vec3>,
    pub ducking: bool,
    /// Place from where he can see her.
    pub(super) perch: Option<Vec3>,
    /// Way of the current jump.
    pub leap: Vec3,
    /// How long the current plan lasts.
    since: f32,
    /// Seconds until it may look for a place again, without a view of her, and with her out of reach. See `wits`.
    pub(super) think: f32,
    pub(super) blind: f32,
    pub(super) barred: f32,
    /// Has fallen back already.
    pub(super) spent: bool,
}
impl Default for Tactics {
    fn default() -> Self {
        Self { turn: 0, load: 0.0, pressure: 0.0, breath: 0.0, refuge: None, corner: None, ducking: false, perch: None, leap: Vec3::X, since: 0.0, think: 0.0, blind: 0.0, barred: 0.0, spent: false }
    }
}
impl Tactics {
    pub fn tick(&mut self, dt: f32) {
        self.load = (self.load - dt).max(0.0);
        self.breath -= dt;
        self.think -= dt;
        self.since += dt;
        self.pressure = (self.pressure - RELIEF * dt).max(0.0);
    }
    fn next(&mut self) {
        (self.turn, self.since, self.perch) = (self.turn + 1, 0.0, None);
    }
    fn plan(&self) -> Plan {
        PLANS[self.turn % PLANS.len()]
    }
    /// What he had in mind is gone.
    pub fn drop_it(&mut self) {
        (self.refuge, self.corner, self.ducking, self.perch) = (None, None, false, None);
    }
}

impl Guardian {
    /// He knows where she is, always: this is his wharf.
    pub(super) fn command(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        (self.senses.place, self.senses.quiet) = (f.player, 0.0);
        let to = flat(f.player - self.pos);
        let dist = to.length();
        let dir = to.normalize_or(yaw_dir(self.yaw));
        if let Some(place) = self.tactics.refuge {
            return self.hide(f, place, dist, dir);
        }
        self.face(f, dir_yaw(dir), 7.0);
        let around = Vec3::Y.cross(dir) * self.strafe;
        let sees = self.sure(f);
        let speed = self.speed();
        let level = (f.player.y - self.pos.y).abs() < 1.9;
        let plan = if level { self.tactics.plan() } else { Plan::Shoot };
        let want = if plan == Plan::Shoot && self.tactics.load <= 0.0 && !sees {
            // Out into the open, by the shortest way.
            self.tactics.perch = self.tactics.perch.filter(|p| flat(*p - self.pos).length() > 0.4).or_else(|| self.spot(f, true).map(|(p, _)| p));
            self.tactics.perch.map_or(dir * speed, |p| flat(p - self.pos).normalize_or(dir) * speed)
        } else {
            dir * (dist - GAP).clamp(-3.2, speed) + around * 2.4
        };
        self.walk(f, want + crowd);
        if self.t > 1.7 {
            self.t = 0.0;
            self.strafe *= if self.roll() > 0.5 { -1.0 } else { 1.0 };
        }
        if self.cooldown > 0.0 {
            return;
        }
        match plan {
            Plan::Shoot if self.tactics.load <= 0.0 && sees && dist < 24.0 => {
                tokens.insist(self.id);
                self.aim = f.player + Vec3::Y * 1.1;
                self.begin(Attack::Bolt, f, hz);
            }
            Plan::Rush if dist < 14.0 => {
                tokens.insist(self.id);
                self.go(Mode::Engage);
            }
            _ if self.tactics.since > PATIENCE => self.tactics.next(),
            _ => {}
        }
    }

    /// Runs to his cover and stays down there until he has loaded.
    fn hide(&mut self, f: &mut Field, place: Vec3, dist: f32, dir: Vec3) {
        self.tactics.corner = self.tactics.corner.filter(|c| flat(*c - self.pos).length() > 0.75);
        let way = flat(self.tactics.corner.unwrap_or(place) - self.pos);
        let there = self.tactics.corner.is_none() && way.length() < 0.35;
        self.tactics.ducking = there;
        self.walk(f, if there { Vec3::ZERO } else { way.normalize() * 6.2 });
        self.face(f, if there { dir_yaw(dir) } else { dir_yaw(way) }, 9.0);
        let seen = there && steer::visible(f.ph, f.player + Vec3::Y * 1.4, self.pos + Vec3::Y * 0.8);
        // She only sees him from aside: he moves around his cover, still loading.
        if seen && dist > FOUND && self.tactics.load > 0.4 && self.t < PATIENCE && let Some((place, corner)) = self.spot(f, false) {
            (self.tactics.refuge, self.tactics.corner) = (Some(place), corner);
            return;
        }
        // She came around the corner.
        let found = dist < FOUND || seen;
        if found || self.tactics.load <= 0.0 && there || self.t > PATIENCE {
            self.tactics.drop_it();
            self.tactics.since = 0.0;
            self.cooldown = if found { 0.0 } else { 0.15 };
            if found && self.tactics.breath <= 0.0 {
                return self.leap(f, -dir);
            }
            self.go(Mode::Hunt);
        }
    }

    /// Closest place around him from where she cannot be seen, or can. To hide he also runs around one corner, which comes with it.
    pub(super) fn spot(&self, f: &Field, sees: bool) -> Option<(Vec3, Option<Vec3>)> {
        let eye = f.player + Vec3::Y * 1.4;
        let rings: &[f32] = if sees { &[1.2, 2.2, 3.4, 5.0] } else { &[0.6, 1.2, 2.0, 3.5, 5.0, 6.5, 8.0, 9.5] };
        let spots = rings.iter().flat_map(|&r| (0..16).map(move |k| self.pos + yaw_dir(k as f32 * 0.3927 + self.yaw + r) * r));
        let open = |a: Vec3, b: Vec3| steer::visible(f.ph, a + Vec3::Y * 0.6, b + Vec3::Y * 0.6) && steer::clear(f.ph, a, flat(b - a).normalize_or(Vec3::Z), self.radius());
        let floor = |p: Vec3| steer::ground(f.ph, p, 1.0).is_some_and(|y| (y - self.pos.y).abs() < 0.8);
        spots.into_iter().find_map(|p| {
            let away = flat(p - f.player).length();
            let height = if sees { 1.5 } else { 0.95 };
            if away < 5.5 || away > 20.0 || steer::visible(f.ph, eye, p + Vec3::Y * height) != sees || !floor(p) {
                return None;
            }
            if open(self.pos, p) {
                return Some((p, None));
            }
            let way = flat(p - self.pos);
            let across = Vec3::Y.cross(way.normalize_or(Vec3::Z));
            let corners = [1.6, -1.6, 2.6, -2.6].map(|s| self.pos + way * 0.6 + across * s);
            let corner = corners.into_iter().find(|c| !sees && floor(*c) && open(self.pos, *c) && open(*c, p))?;
            Some((p, Some(corner)))
        })
    }

    /// Jumps that way, or whichever is free next to it.
    pub(super) fn leap(&mut self, f: &mut Field, want: Vec3) {
        let free = |d: &Vec3| {
            let far = self.pos + *d * 2.6;
            steer::clear(f.ph, self.pos, *d, self.radius()) && steer::visible(f.ph, self.pos + Vec3::Y * 0.6, far + Vec3::Y * 0.6) && steer::ground(f.ph, far, 1.0).is_some()
        };
        let ways = [0.0, 0.7, -0.7, 1.5, -1.5].map(|a| Quat::from_rotation_y(a) * want.normalize_or(Vec3::X));
        let Some(way) = ways.into_iter().find(free) else { return self.go(Mode::Hunt) };
        self.tactics.leap = way;
        self.tactics.breath = if self.desperate() { BREATH_FURIOUS } else { BREATH };
        self.tactics.pressure = 0.0;
        self.go(Mode::Evade);
        f.sfx(Sfx::Dodge, self.center());
    }

    /// Takes note of a hit, and gets out of the way when they come one after the other.
    pub(super) fn flinch(&mut self, f: &mut Field, tokens: &mut Tokens, dealt: f32) {
        self.tactics.pressure += dealt;
        let free = matches!(self.mode, Mode::Hunt | Mode::Engage) || self.mode == Mode::Recover && self.attack == Attack::Bolt;
        if !free || self.tactics.pressure < PRESSURE || self.tactics.breath > 0.0 {
            return;
        }
        tokens.release(self.id);
        let side = if self.roll() > 0.5 { 1.0 } else { -1.0 };
        self.strafe = side;
        self.leap(f, Vec3::Y.cross(flat(f.player - self.pos)) * side);
    }

    /// The load leaves as a fan of balls: aside or far away, not back.
    pub(super) fn blast(&mut self, f: &mut Field, hz: &mut Hazards, from: Vec3, dir: Vec3, speed: f32, damage: f32) {
        let (right, up) = (dir.cross(Vec3::Y).normalize_or(Vec3::X), Vec3::Y);
        for k in 0..BALLS {
            let across = (k as f32 / (BALLS - 1) as f32 * 2.0 - 1.0) * SPREAD;
            let high = if k % 2 == 0 { 0.02 } else { -0.03 };
            let way = (dir + right * across + up * high).normalize();
            hz.bolts.push(Bolt { pos: from, vel: way * speed * (0.94 + 0.03 * (k % 3) as f32), life: CARRY, damage, lead: true });
        }
        f.sfx(Sfx::Blunderbuss, from);
        for _ in 0..2 {
            f.burst(Burst::Dust, from, dir);
        }
        f.ev.push(Event::Shake(0.12));
        self.tactics.load = if self.desperate() { LOAD_FURIOUS } else { LOAD };
    }

    /// After an attack: behind something with an empty weapon, or out of her reach.
    pub(super) fn withdraw(&mut self, f: &mut Field) {
        self.tactics.next();
        self.cooldown = if self.desperate() { 0.25 } else { 0.6 };
        if self.attack != Attack::Bolt {
            return self.leap(f, flat(self.pos - f.player));
        }
        (self.tactics.refuge, self.tactics.corner) = self.spot(f, false).map_or((None, None), |(p, c)| (Some(p), c));
        if self.tactics.refuge.is_some() {
            // The ramrod comes out when he is safe.
            self.tactics.load = if self.desperate() { LOAD_FURIOUS } else { LOAD } + 0.5;
        }
        // Furious, he now and then comes with the sabre instead, right behind the smoke.
        if self.desperate() && self.tactics.plan() == Plan::Rush {
            (self.tactics.refuge, self.cooldown) = (None, 0.0);
        }
        self.go(Mode::Hunt);
    }

    /// The charge is over, or was cut short: something else now.
    pub(super) fn call_off(&mut self) {
        self.tactics.next();
        self.cooldown = 0.2;
        self.go(Mode::Hunt);
    }
}
