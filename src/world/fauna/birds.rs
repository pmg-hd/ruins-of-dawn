//! Flocks of small birds. On the ground, on ruins and in the treetops they hop, peck and look around; when something scares them they leave together and
//! settle somewhere else.
use super::{
    Brush, Dice, Sense,
    habitat::{Habitat, Site, open_air},
    joint, models,
    motion::{Path, bump, ease, stance, turn, wrap},
};
use crate::{
    types::*,
    world::{physics::Physics, terrain::smooth},
};
use std::f32::consts::TAU;

/// Height of the middle of the body over the feet.
const LEGS: f32 = 0.06;
/// Metres between the homes of two flocks.
const SPACING: f32 = 15.0;
const CRUISE: f32 = 8.0;

#[derive(Default)]
pub struct Flocks {
    sites: Vec<Site>,
    flocks: Vec<Flock>,
}

struct Flock {
    kind: usize,
    home: usize,
    /// Where it sits or where it is flying to; `None` when it left for the horizon.
    site: Option<usize>,
    birds: Vec<Bird>,
    /// Seconds without a scare.
    calm: f32,
    /// How long it stays before it moves on by itself.
    patience: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Rest,
    Peck,
    Preen,
    Hop {
        from: Vec3,
        to: Vec3,
    },
    /// Startled; takes off at the end of `span`.
    Tense,
    Fly,
    /// Far away, out of sight.
    Gone,
}

#[derive(Clone, Debug)]
pub struct Bird {
    pub at: Vec3,
    act: Act,
    /// Seconds in `act`, and how long it lasts.
    t: f32,
    span: f32,
    yaw: f32,
    pitch: f32,
    roll: f32,
    /// Turn and lift of the head, and where it wants it.
    head: Vec2,
    gaze: Vec2,
    /// 0 = folded, 1 = spread.
    wings: f32,
    beat: f32,
    speed: f32,
    trip: Trip,
    /// How often it has looked for a way.
    calls: usize,
    path: Path,
    size: f32,
    /// Stands on something flat where it can hop.
    roomy: bool,
    /// Its flight ends out of sight.
    leaving: bool,
}

impl Flocks {
    pub fn new(places: &Habitat, ph: &Physics, dice: &mut Dice) -> Self {
        let sites = places.sites.clone();
        let mut homes: Vec<usize> = vec![];
        for k in 0..sites.len() {
            if homes.iter().all(|h| sites[*h].center.distance(sites[k].center) > SPACING) {
                homes.push(k);
            }
        }
        homes.sort_by(|a, b| sites[*a].center.z.total_cmp(&sites[*b].center.z));
        let mut flock = |(k, home): (usize, usize)| {
            let kinds = if sites[home].pale { models::ON_STONE } else { models::ON_GREEN };
            Flock::new(kinds[k % 2], home, &sites[home], ph, dice)
        };
        let flocks = homes.into_iter().enumerate().map(&mut flock).collect();
        Self { sites, flocks }
    }

    pub fn birds(&self) -> impl Iterator<Item = &Bird> {
        self.flocks.iter().flat_map(|f| &f.birds)
    }
    /// Spots of the site `n` where no bird of another flock sits.
    fn free_spots(&self, n: usize, flock: usize) -> Vec<Vec3> {
        let others = || self.flocks.iter().enumerate().filter(|(k, _)| *k != flock).flat_map(|(_, f)| &f.birds);
        self.sites[n].spots.iter().copied().filter(|p| others().all(|b| b.place().distance(*p) > 0.27)).collect()
    }
    #[cfg(test)]
    pub fn perches(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.sites.iter().flat_map(|s| &s.spots).copied()
    }

    pub fn update(&mut self, s: &Sense, dice: &mut Dice, ev: &mut Vec<Event>) {
        for k in 0..self.flocks.len() {
            let f = &self.flocks[k];
            let here = self.sites[f.site.unwrap_or(f.home)].center;
            // On its way it must arrive, however far the destination is.
            if !s.awake(here) && !f.birds.iter().any(|b| matches!(b.act, Act::Tense | Act::Fly)) {
                continue;
            }
            let scare = f.scare(s, here);
            let bored = f.settled() && f.calm > f.patience;
            let back = f.site.is_none() && f.calm > 14.0 && f.birds.iter().all(|b| b.act == Act::Gone);
            if scare.is_some_and(|_| f.settled()) || bored || back {
                let next = self.next_site(k, s, scare.is_some(), dice).map(|n| (n, self.free_spots(n, k)));
                // A bored flock with nowhere to go stays.
                if scare.is_some() || next.is_some() {
                    self.flocks[k].leave(here, scare, next, s, dice, ev);
                } else {
                    self.flocks[k].calm = 0.0;
                }
            }
            let f = &mut self.flocks[k];
            f.calm = if scare.is_some() { 0.0 } else { f.calm + s.dt };
            for i in 0..f.birds.len() {
                let b = &self.flocks[k].birds[i];
                let alone = |p: &Vec3| self.birds().all(|o| std::ptr::eq(o, b) || o.place().distance(*p) > 0.27);
                let hop = b.wants_to_hop(s.dt).then(|| b.landing(here, s, dice)).flatten().filter(alone);
                self.flocks[k].birds[i].update(s, hop, dice);
            }
        }
    }

    /// A free place at a pleasant distance from here and from Kaia. Without a scare, home comes first.
    fn next_site(&self, k: usize, s: &Sense, scared: bool, dice: &mut Dice) -> Option<usize> {
        let f = &self.flocks[k];
        let here = self.sites[f.site.unwrap_or(f.home)].center;
        let taken = |n: usize| self.flocks.iter().enumerate().any(|(j, o)| j != k && (o.site == Some(n) || o.home == n));
        let quiet = |n: usize| {
            let (c, room) = (self.sites[n].center, if scared { 13.0 } else { 9.0 });
            c.distance(s.guest) > room && s.noises.iter().all(|o| o.at.distance(c) > o.reach)
        };
        let room = |n: usize| self.free_spots(n, k).len() >= f.birds.len();
        if f.site != Some(f.home) && quiet(f.home) && room(f.home) && (!scared || dice.unit() < 0.5) {
            return Some(f.home);
        }
        let fits = |n: &usize| Some(*n) != f.site && (8.0..42.0).contains(&self.sites[*n].center.distance(here)) && !taken(*n) && quiet(*n);
        let mut list: Vec<usize> = (0..self.sites.len()).filter(fits).collect();
        while !list.is_empty() {
            let n = list.swap_remove(dice.index(list.len()));
            if room(n) {
                return Some(n);
            }
        }
        None
    }

    pub fn draw(&self, m: &models::Meshes, b: &mut Brush) {
        for f in &self.flocks {
            for bird in &f.birds {
                if bird.act != Act::Gone && b.sees(bird.at, 75.0) {
                    bird.draw(&m.birds[f.kind], m.legs, b);
                }
            }
        }
    }
}

impl Flock {
    fn new(kind: usize, home: usize, site: &Site, ph: &Physics, dice: &mut Dice) -> Self {
        let n = (4 + dice.index(4)).min(site.spots.len());
        let birds = site.spots[..n].iter().map(|p| Bird::new(*p, ph, dice)).collect();
        Self { kind, home, site: Some(home), birds, calm: 0.0, patience: dice.range(25.0, 70.0) }
    }

    fn settled(&self) -> bool {
        self.birds.iter().all(|b| !matches!(b.act, Act::Tense | Act::Fly | Act::Gone))
    }

    fn scare(&self, s: &Sense, here: Vec3) -> Option<Vec3> {
        if here.distance(s.guest) > s.bother + 8.0 && s.noises.is_empty() {
            return None;
        }
        if self.site.is_none() {
            return s.noises.iter().find(|n| n.at.distance(here) < n.reach).map(|n| n.at).or((here.distance(s.guest) < 9.0).then_some(s.guest));
        }
        self.birds.iter().find_map(|b| s.danger(b.at, 1.0))
    }

    /// Everybody up: those next to the danger first.
    fn leave(&mut self, here: Vec3, scare: Option<Vec3>, next: Option<(usize, Vec<Vec3>)>, s: &Sense, dice: &mut Dice, ev: &mut Vec<Event>) {
        let hidden = self.site.is_none();
        let from = match &next {
            // Comes back from a side where the sky is open.
            Some((_, spots)) if hidden => {
                let far = |k: usize| yaw_dir(k as f32 * 0.8) * 75.0 + Vec3::Y * 28.0;
                let open = |v: &Vec3| s.ph.ray(spots[0] + v.normalize() * 2.0, *v, v.length()).is_none();
                spots[0] + (0..8).map(far).find(open).unwrap_or(far(0))
            }
            _ => self.birds.iter().map(|b| b.at).sum::<Vec3>() / self.birds.len() as f32,
        };
        let danger = scare.unwrap_or(from - yaw_dir(dice.around()));
        let away = (from - danger).with_y(0.0).normalize_or(Vec3::X);
        if !hidden && from.distance(s.guest) < 35.0 {
            ev.push(Event::Sfx(Sfx::Flutter, from));
        }
        let goal = next.as_ref().map_or(here + away * 85.0 + Vec3::Y * 26.0, |(_, spots)| spots[0]);
        let bend = Vec3::Y.cross(away) * dice.range(-4.0, 4.0);
        let near = |b: &Bird| b.at.distance(danger);
        let first = self.birds.iter().map(near).fold(f32::MAX, f32::min);
        let turn = dice.index(16);
        for (k, b) in self.birds.iter_mut().enumerate() {
            let spread = vec3(dice.range(-1.0, 1.0), dice.range(-0.6, 0.6), dice.range(-1.0, 1.0));
            let land = next.as_ref().map_or(goal + spread * 6.0, |(_, spots)| spots[(k + turn) % spots.len()]);
            b.trip = Trip { away, bend, spread, land };
            b.at = if hidden { from + spread * 3.0 } else { b.at };
            b.span = if hidden { 0.0 } else { 0.05 + ((near(b) - first) * 0.06).min(0.4) + dice.range(0.0, 0.16) };
            (b.act, b.t, b.calls, b.leaving) = (Act::Tense, 0.0, 0, next.is_none());
        }
        self.site = next.map(|n| n.0);
        self.calm = 0.0;
        self.patience = dice.range(25.0, 70.0);
    }
}

/// The flight a startled bird has in mind: up and away from the danger, around, and down to `land`.
#[derive(Clone, Copy, Debug, Default)]
struct Trip {
    away: Vec3,
    bend: Vec3,
    spread: Vec3,
    land: Vec3,
}
impl Trip {
    /// A way with nothing in between. Every call looks at one height only, first the low ones and then up, so that no single step has much to do.
    fn path(&self, start: Vec3, call: usize, ph: &Physics) -> Option<Path> {
        const HEIGHTS: [(f32, f32); 5] = [(3.0, 1.0), (6.0, 1.0), (3.0, 0.4), (10.0, 0.7), (10.0, 0.2)];
        const TURNS: [f32; 7] = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4];
        const PIECES: usize = 12;
        // Perches may lie a little inside of the collider that they belong to: the first and the last bit do not count.
        const BIT: f32 = 0.5;
        let clear = |a: Vec3, b: Vec3| ph.ray(a, b - a, a.distance(b)).is_none();
        let open = |perch: Vec3, p: Vec3| clear(p, perch + (p - perch).normalize_or_zero() * BIT);
        let join = |a: (Vec3, Vec3), b: (Vec3, Vec3)| Path::new([start, a.0, b.0, self.land], a.1, b.1);

        let from_perch = |p: Vec3| p.distance(start).min(p.distance(self.land));
        let side = Vec3::Y.cross(self.land - start).normalize_or(Vec3::X);
        // A little below and along both wings, closer to the body near a perch.
        let free = |path: &Path| {
            [Vec3::Y * -0.15, side * 0.2, side * -0.2].into_iter().all(|gap| {
                let points = || path.points(PIECES).map(|p| p + Vec3::Y * 0.08 + gap * smooth(BIT, 2.5, from_perch(p)));
                points().zip(points().skip(1)).all(|(a, b)| match (from_perch(a) < BIT, from_perch(b) < BIT) {
                    (true, true) => true,
                    (false, true) => open(self.land, a),
                    _ => clear(a, b),
                })
            })
        };
        let Some(&(up, wide)) = HEIGHTS.get(call) else {
            return Some(join(self.out(start, 0.0, 10.0, 0.2), self.back(start, 0.0, 10.0, 0.2)));
        };
        let outs = || TURNS.map(|t| self.out(start, t, up, wide)).into_iter().filter(|a| open(start, a.0)).take(3);
        let backs = TURNS.map(|t| self.back(start, t, up, wide)).into_iter().filter(|b| open(self.land, b.0)).take(3);
        backs.flat_map(|b| outs().map(move |a| join(a, b))).find(free)
    }

    /// First place to pass by and the direction of the take-off. `turn` leads it to a side, `up` is how far it climbs, and `wide` scales its sweep: the narrow ones go straight up.
    fn out(&self, start: Vec3, turn: f32, up: f32, wide: f32) -> (Vec3, Vec3) {
        let far = (self.land - start).with_y(0.0);
        let dir = Quat::from_rotation_y(turn) * (self.away * 0.7 + far.normalize_or(self.away) * 0.5).normalize_or(self.away);
        let at = start + (dir * (far.length() * 0.28).clamp(3.5, 9.0) + self.bend + self.spread) * wide;
        (at.with_y(start.y.max(self.land.y) + up + self.spread.y), (dir * wide + Vec3::Y * 1.3).normalize())
    }
    /// Last place to pass by and the direction of the landing.
    fn back(&self, start: Vec3, turn: f32, up: f32, wide: f32) -> (Vec3, Vec3) {
        let far = (self.land - start).with_y(0.0);
        let home = far.normalize_or(self.away);
        let dir = Quat::from_rotation_y(turn) * (home + self.bend.normalize_or_zero() * 0.4).normalize_or(home);
        let at = self.land - (dir * (far.length() * 0.2).clamp(2.5, 6.0) - self.spread) * wide;
        (at.with_y(self.land.y + up * 0.8 + self.spread.y), (dir * wide - Vec3::Y * 0.35).normalize())
    }
}

#[cfg(test)]
impl Bird {
    pub fn aloft(&self) -> bool {
        self.act == Act::Fly && self.path.left().min(self.path.gone()) > 0.6
    }
    pub fn seated(&self) -> bool {
        !matches!(self.act, Act::Fly | Act::Gone)
    }
    /// Out of sight: it comes back from somewhere else.
    #[cfg(test)]
    pub fn gone(&self) -> bool {
        self.act == Act::Gone
    }
    pub fn startled(&self) -> bool {
        self.act == Act::Tense
    }
}
impl Bird {
    fn new(at: Vec3, ph: &Physics, dice: &mut Dice) -> Self {
        let mut b = Self {
            at,
            act: Act::Rest,
            t: 0.0,
            span: dice.range(0.0, 3.0),
            yaw: dice.around(),
            pitch: 0.3,
            roll: 0.0,
            head: Vec2::ZERO,
            gaze: Vec2::ZERO,
            wings: 0.0,
            beat: dice.around(),
            speed: 0.0,
            trip: Trip::default(),
            calls: 0,
            path: Path::default(),
            size: dice.range(1.45, 1.7),
            roomy: false,
            leaving: false,
        };
        b.look_down(ph);
        b
    }

    fn look_down(&mut self, ph: &Physics) {
        self.roomy = ph.ray(self.at + Vec3::Y * 0.3, Vec3::NEG_Y, 0.5).is_some_and(|h| (h.point.y - self.at.y).abs() < 0.03);
    }

    fn wants_to_hop(&self, dt: f32) -> bool {
        self.act == Act::Rest && self.roomy && self.t + dt >= self.span && (self.beat * 7.0).sin() > 0.2
    }
    /// Where it stays, or will stay when it lands.
    fn place(&self) -> Vec3 {
        if matches!(self.act, Act::Tense | Act::Fly) { self.trip.land } else { self.at }
    }
    /// Firm ground a hop away under the open sky, without going far from `home`.
    fn landing(&self, home: Vec3, s: &Sense, dice: &mut Dice) -> Option<Vec3> {
        let to_home = (home - self.at).with_y(0.0);
        let yaw = if to_home.length() > 3.0 { dir_yaw(to_home) } else { self.yaw };
        let to = self.at + yaw_dir(yaw + dice.range(-0.9, 0.9)) * dice.range(0.12, 0.3);
        let h = s.ph.ray(to + Vec3::Y * 0.3, Vec3::NEG_Y, 0.6)?;
        (h.normal.y > 0.85 && (h.point.y - self.at.y).abs() < 0.12 && open_air(s.ph, h.point)).then_some(h.point)
    }

    fn start(&mut self, act: Act, span: f32) {
        (self.act, self.t, self.span) = (act, 0.0, span);
    }

    fn update(&mut self, s: &Sense, hop: Option<Vec3>, dice: &mut Dice) {
        self.t += s.dt;
        let done = self.t >= self.span;
        match self.act {
            Act::Rest => {
                self.pitch = ease(self.pitch, 0.3, 14.0, s.dt);
                self.watch(s);
                if done {
                    self.choose(hop, dice);
                }
            }
            Act::Peck => {
                // Down, two or three taps, up again.
                let down = bump(self.t / self.span).powf(0.35);
                self.pitch = 0.3 - down - 0.14 * (self.t * 24.0).sin().max(0.0) * down;
                self.gaze = vec2(0.0, -1.05 * down);
                if done {
                    self.start(Act::Rest, dice.range(0.2, 1.4));
                }
            }
            Act::Preen => {
                let k = bump(self.t / self.span).powf(0.4);
                self.gaze = vec2(self.gaze.x.signum() * (0.3 + 2.0 * k), -0.35 * k + 0.12 * (self.t * 17.0).sin() * k);
                if done {
                    self.start(Act::Rest, dice.range(0.4, 1.6));
                }
            }
            Act::Hop { from, to } => {
                let k = (self.t / self.span).min(1.0);
                self.at = from.lerp(to, k) + Vec3::Y * bump(k) * 0.055;
                self.yaw = turn(self.yaw, dir_yaw(to - from), 22.0, s.dt);
                self.pitch = 0.3 - 0.25 * bump(k);
                if done {
                    self.at = to;
                    self.beat = dice.around();
                    self.start(Act::Rest, dice.range(0.08, 0.9));
                }
            }
            Act::Tense => {
                self.gaze.y = 0.25;
                self.pitch = ease(self.pitch, 0.55, 20.0, s.dt);
                self.wings = ease(self.wings, 0.3, 12.0, s.dt);
                if done {
                    let path = self.trip.path(self.at, self.calls, s.ph);
                    self.calls += 1;
                    if let Some(path) = path {
                        (self.path, self.speed) = (path, 2.2);
                        self.start(Act::Fly, f32::MAX);
                    }
                }
            }
            Act::Fly => self.fly(s, dice),
            Act::Gone => {}
        }
        if self.act != Act::Fly && self.act != Act::Tense {
            self.wings = ease(self.wings, 0.0, 9.0, s.dt);
            self.roll = ease(self.roll, 0.0, 12.0, s.dt);
        }
        // Birds turn their heads in quick jerks.
        self.head += (self.gaze - self.head) * (1.0 - (-26.0 * s.dt).exp());
    }

    /// Keeps an eye on whoever comes close.
    fn watch(&mut self, s: &Sense) {
        let to = s.guest + Vec3::Y * 1.4 - self.at;
        if to.length() < s.bother * 1.7 + 0.8 {
            let side = wrap(dir_yaw(to) - self.yaw);
            self.gaze = vec2(side.clamp(-1.9, 1.9), 0.2);
            if side.abs() > 1.9 {
                self.yaw = turn(self.yaw, dir_yaw(to), 9.0, s.dt);
            }
        }
    }

    fn choose(&mut self, hop: Option<Vec3>, dice: &mut Dice) {
        self.beat = dice.around();
        if let Some(to) = hop {
            return self.start(Act::Hop { from: self.at, to }, 0.17);
        }
        let k = dice.unit();
        if k < 0.34 && self.roomy {
            self.start(Act::Peck, dice.range(0.6, 1.3));
        } else if k < 0.44 {
            self.gaze.x = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
            self.start(Act::Preen, dice.range(1.2, 2.4));
        } else {
            self.gaze = vec2(dice.range(-1.3, 1.3), dice.range(-0.25, 0.35));
            self.start(Act::Rest, dice.range(0.35, 1.9));
        }
    }

    fn fly(&mut self, s: &Sense, dice: &mut Dice) {
        let left = self.path.left();
        let goal = if self.t < 1.0 { CRUISE } else { CRUISE.min(1.3 + left * 2.4) };
        self.speed = ease(self.speed, goal, 4.0, s.dt);
        let landed = self.path.advance(self.speed * s.dt);
        self.at = self.path.at();
        let dir = self.path.slope().normalize_or(yaw_dir(self.yaw));
        let old = self.yaw;
        self.yaw = turn(self.yaw, dir_yaw(dir), 9.0, s.dt);
        let lean = -wrap(self.yaw - old) / s.dt * 0.28;
        self.roll = ease(self.roll, lean.clamp(-0.9, 0.9), 7.0, s.dt);
        // Brakes with the body upright and the wings wide open.
        let brake = (1.0 - left / 1.3).clamp(0.0, 1.0);
        self.pitch = ease(self.pitch, dir.y.asin() * 0.7 + brake * 0.9, 12.0, s.dt);
        self.gaze = vec2(0.0, 0.0);
        // Little birds beat their wings in bursts and shoot through the air in between.
        let burst = self.t < 0.9 || brake > 0.0 || dir.y > 0.12 || (self.t * 5.2 + self.size * 40.0).sin() > -0.3;
        self.wings = ease(self.wings, if burst { 1.0 } else { 0.3 }, 16.0, s.dt);
        let rate = if self.t < 0.8 { 12.0 } else { 9.5 };
        self.beat = (self.beat + s.dt * TAU * rate).rem_euclid(TAU);
        if landed {
            self.speed = 0.0;
            if self.leaving {
                return self.start(Act::Gone, f32::MAX);
            }
            self.look_down(s.ph);
            self.start(Act::Rest, dice.range(0.3, 1.2));
        }
    }

    fn draw(&self, m: &models::Bird, legs: MeshId, b: &mut Brush) {
        let grown = Mat4::from_scale(Vec3::splat(self.size));
        let body = joint(self.at, Quat::from_rotation_y(self.yaw)) * grown;
        let flying = self.act == Act::Fly;
        if !flying && b.sees(self.at, 25.0) {
            b.put(legs, body);
        }
        // Leaning down it lifts the hips, so that the breast stays off the ground and the feet show.
        let bow = if flying { 0.0 } else { (-self.pitch).max(0.0) };
        let trunk = body * joint(vec3(0.0, LEGS + 0.016 * bow, -0.012 * bow), stance(0.0, self.pitch, self.roll));
        let perched = self.wings < 0.15;
        b.put(if perched { m.perched } else { m.body }, trunk);
        // The head stays level whatever the body does.
        let neck = trunk.transform_point3(vec3(0.0, 0.028, 0.062));
        let tilt = if flying { self.pitch * 0.4 } else { 0.0 };
        b.put(m.head, joint(neck, stance(self.yaw + self.head.x, self.head.y + tilt, 0.12 * self.head.x)) * grown);
        if perched {
            return;
        }
        // Folded, the wing lies along the body with its tip to the tail.
        let folded = Quat::from_rotation_y(0.32) * Quat::from_rotation_z(0.5) * Quat::from_mat3(&glam::Mat3::from_cols(Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y));
        let open = Quat::from_rotation_z(0.12 + 1.05 * self.beat.sin() * if flying { 1.0 } else { 0.3 }) * Quat::from_rotation_y(0.25 * self.beat.cos());
        let k = self.wings * self.wings * (3.0 - 2.0 * self.wings);
        let root = vec3(0.054, 0.004, 0.034).lerp(vec3(0.022, 0.024, 0.022), k);
        let size = Vec3::splat(1.0).lerp(vec3(1.18, 1.0, 1.1), k) * vec3(0.82 + 0.18 * k, 1.0, 0.66 + 0.34 * k);
        b.pair(m.wing, trunk, Mat4::from_scale_rotation_translation(size, folded.slerp(open, k), root));
    }
}
