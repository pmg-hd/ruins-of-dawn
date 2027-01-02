//! Moves what hangs or lies about: see `level::trinkets`. Everything is a small weight on a cord or a sheet in the air, and all of it
//! takes its motion from the one wind, `weather::breeze`, at its own place.
use super::{
    level::{
        build::Level,
        scene::Scene,
        trinkets::{CLAP, CLAPPER, CORD, CROWN, Curtain, HALF_STRAND, Hung, RING, STRAND, STRANDS, Scrap, TUBE, TUBES, tube_long},
    },
    physics::Physics,
    terrain::{hash, smooth},
    weather::{Air, breeze, drift},
};
use crate::{chapter::Chapter, types::*};
use std::f32::consts::TAU;

const G: f32 = 9.81;
/// What is farther from her than this keeps still.
const AWAKE: f32 = 32.0;
const CURTAIN_AWAKE: f32 = 15.0;
/// Kaia, as something to run into.
const BODY: f32 = 0.34;
const TALL: f32 = 1.72;

/// Weight at the end of a cord.
#[derive(Clone, Copy, Debug)]
struct Link {
    /// From where the cord is held.
    at: Vec3,
    vel: Vec3,
}
impl Link {
    fn still(long: f32) -> Self {
        Self { at: Vec3::NEG_Y * long, vel: Vec3::ZERO }
    }
    fn swing(&mut self, dt: f32, long: f32, wind: Vec3, catch: f32, held: Vec3) {
        // Friction in the knot, besides the air.
        self.vel += (Vec3::NEG_Y * G + (wind - self.vel) * catch - (self.vel - held) * 0.22) * dt;
        let next = (self.at + (self.vel - held) * dt).normalize_or(Vec3::NEG_Y) * long;
        self.vel = (next - self.at) / dt + held;
        self.at = next;
    }
    fn tilt(&self) -> Quat {
        Quat::from_rotation_arc(Vec3::NEG_Y, self.at.normalize_or(Vec3::NEG_Y))
    }
}

/// What the wind does at a place in a moment, with the small turbulence that its two metres of air have of their own.
pub(super) fn wind_at(chapter: Chapter, air: &Air, p: Vec3, free: f32) -> Vec3 {
    let w = breeze(chapter, p, air.time, air.sky.storm);
    let along = (p.x * w.x + p.z * w.z) / w.length().max(0.1);
    let salt = ((p.x * 1.7).floor() as i32).wrapping_mul(31) ^ (p.z * 1.7).floor() as i32;
    let t = air.time * (0.8 + 0.25 * w.length()) - along * 0.6;
    let (a, b) = (drift(t, salt), drift(t * 1.7 + 9.0, salt ^ 77));
    (w * (0.85 + 0.5 * a) + vec3(-w.z, 0.0, w.x) * (0.45 * b)) * free
}

/// How she pushes something at `p`, if she touches it.
fn shove(p: Vec3, guest: &Presence, reach: f32) -> Option<Vec3> {
    let d = (p - guest.pos).with_y(0.0);
    let height = p.y - guest.pos.y;
    (d.length() < reach && (0.0..TALL).contains(&height)).then(|| (guest.pos + d.normalize_or(Vec3::X) * reach).with_y(p.y))
}

#[derive(Clone, Debug)]
struct Chime {
    clapper: Link,
    tubes: [Link; TUBES],
    /// Seconds until it may be heard again.
    rest: f32,
}

/// Loose sheet in the air or on the ground.
#[derive(Clone, Copy, Debug)]
struct Loose {
    pos: Vec3,
    vel: Vec3,
    /// Heading, and how far it has tumbled about its long side.
    yaw: f32,
    roll: f32,
    flying: bool,
    /// 0..1: fading after having been carried away, or in again at home.
    gone: f32,
    seen: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Dangle {
    bobs: Vec<Link>,
    /// One for each bob that is a chime.
    chimes: Vec<Chime>,
    strands: Vec<Vec<[Link; 2]>>,
    loose: Vec<Loose>,
    rustle: f32,
}

impl Dangle {
    pub fn new(level: &Level) -> Self {
        let t = &level.trinkets;
        Self {
            bobs: t.bobs.iter().map(|b| Link::still(b.long)).collect(),
            chimes: t.bobs.iter().filter(|b| b.what == Hung::Chime).map(|_| Chime {
                clapper: Link::still(CLAP),
                tubes: std::array::from_fn(|k| Link::still(tube_long(k) * 0.55)),
                rest: 0.0,
            }).collect(),
            strands: t.curtains.iter().map(|c| vec![[Link::still(c.long * 0.5); 2]; c.strands]).collect(),
            loose: t.scraps.iter().map(|s| Loose { pos: s.home + Vec3::Y * 0.012, vel: Vec3::ZERO, yaw: hash((s.home.x * 97.0) as i32, (s.home.z * 97.0) as i32, 5) * TAU, roll: 0.0, flying: false, gone: 0.0, seen: false }).collect(),
            rustle: 0.0,
        }
    }

    /// Where a hanging ware is now: its anchor side, turned with the cord.
    pub fn pose(&self, level: &Level, ware: usize) -> Option<(Vec3, Quat, Vec3)> {
        let k = level.trinkets.bobs.iter().position(|b| b.what == Hung::Ware(ware))?;
        let link = self.bobs.get(k)?;
        Some((level.trinkets.bobs[k].anchor, link.tilt(), link.vel))
    }

    pub fn update(&mut self, dt: f32, level: &Level, guest: &Presence, air: &Air, ph: &Physics, ev: &mut Vec<Event>) {
        let t = &level.trinkets;
        if t.bobs.is_empty() && t.curtains.is_empty() && t.scraps.is_empty() {
            return;
        }
        let near = |p: Vec3, reach: f32| p.distance_squared(guest.pos) < reach * reach;
        let wind = |p: Vec3, free: f32| wind_at(level.chapter, air, p, free);
        let mut chimes = self.chimes.iter_mut();
        for (b, link) in t.bobs.iter().zip(&mut self.bobs) {
            let chime = if b.what == Hung::Chime { chimes.next() } else { None };
            if !near(b.anchor, AWAKE) {
                continue;
            }
            let w = wind(b.anchor, b.free);
            link.swing(dt, b.long, w, b.catch, Vec3::ZERO);
            if let Some(p) = shove(b.anchor + link.at, guest, BODY + 0.12) {
                link.vel += (p - b.anchor - link.at) / dt * 0.3;
            }
            if let Some(c) = chime {
                c.ring(dt, b.anchor + link.at, link.vel, w, ev);
            }
        }
        self.rustle -= dt;
        for (c, strands) in t.curtains.iter().zip(&mut self.strands) {
            if near(c.top - Vec3::Y * c.long * 0.5, CURTAIN_AWAKE) {
                let moved = sway(c, strands, dt, guest, wind(c.top, c.free));
                if moved && self.rustle <= 0.0 && guest.vel.length() > 0.6 {
                    self.rustle = 0.42;
                    ev.push(Event::Sfx(Sfx::Rustle, c.top - Vec3::Y));
                }
            }
        }
        for (k, (s, l)) in t.scraps.iter().zip(&mut self.loose).enumerate() {
            if near(l.pos, AWAKE) || l.flying {
                l.drift(dt, k as i32, s, guest, wind(l.pos, s.free), air.time, ph);
            }
        }
    }

    pub(super) fn draw(&self, f: &mut Frame, level: &Level, scene: &Scene, near: &impl Fn(Vec3, f32) -> bool) {
        let (t, mesh) = (&level.trinkets, &scene.trinkets);
        let mut put = |model: usize, at: Vec3, rot: Quat, size: Vec3| f.draws.push(Draw::new(mesh[model], Mat4::from_scale_rotation_translation(size, rot, at)));
        let mut chimes = self.chimes.iter();
        for (b, link) in t.bobs.iter().zip(&self.bobs) {
            let Hung::Chime = b.what else { continue };
            let c = chimes.next();
            if !near(b.anchor, 38.0) {
                continue;
            }
            let (rot, disc) = (link.tilt(), b.anchor + link.at);
            put(CORD, b.anchor, rot, vec3(1.0, (b.long - 0.13).max(0.01), 1.0));
            put(CROWN, disc, rot, Vec3::ONE);
            let Some(c) = c.filter(|_| near(b.anchor, 26.0)) else { continue };
            for (k, tube) in c.tubes.iter().enumerate() {
                put(TUBE, disc + rot * hook(k), tube.tilt(), vec3(1.0, tube_long(k), 1.0));
            }
            put(CLAPPER, disc, c.clapper.tilt() * Quat::from_rotation_y(c.clapper.at.x * 9.0 + 0.6), Vec3::ONE);
        }
        for (c, strands) in t.curtains.iter().zip(&self.strands) {
            if !near(c.top, 34.0) {
                continue;
            }
            let size = vec3(1.0, c.long * 0.5 / HALF_STRAND, 1.0);
            for (k, [a, b]) in strands.iter().enumerate() {
                let model = STRAND + (hash(k as i32, c.seed, 71) * STRANDS as f32) as usize % STRANDS;
                let turn = Quat::from_rotation_y(hash(k as i32, c.seed, 72) * TAU);
                let top = c.anchor(k);
                put(model, top, a.tilt() * turn, size);
                put(model, top + a.at, b.tilt() * turn, size);
            }
        }
        for (s, l) in t.scraps.iter().zip(&self.loose) {
            if l.gone < 1.0 && near(l.pos, 24.0) {
                let xf = Mat4::from_scale_rotation_translation(Vec3::splat(s.size), l.rot(), l.pos);
                f.draws.push(Draw { dissolve: l.gone, ..Draw::new(mesh[s.model], xf) });
            }
        }
    }
}

/// Where tube `k` is tied to the disc.
fn hook(k: usize) -> Vec3 {
    yaw_dir(k as f32 / TUBES as f32 * TAU) * RING - Vec3::Y * 0.02
}

impl Chime {
    fn ring(&mut self, dt: f32, disc: Vec3, held: Vec3, wind: Vec3, ev: &mut Vec<Event>) {
        /// The clapper touches a tube.
        const TOUCH: f32 = 0.055;
        self.rest -= dt;
        self.clapper.swing(dt, CLAP, wind, 1.5, held);
        for (k, tube) in self.tubes.iter_mut().enumerate() {
            let long = tube_long(k) * 0.55;
            tube.swing(dt, long, wind, 0.3, held);
            let there = hook(k) + tube.at * (CLAP / long);
            let gap = (there - self.clapper.at).with_y(0.0);
            let n = gap.normalize_or(Vec3::X);
            let speed = (self.clapper.vel - tube.vel).dot(n);
            if gap.length() < TOUCH && speed > 0.0 {
                // The tube is a little heavier than the clapper.
                self.clapper.vel -= n * speed * 0.95;
                tube.vel += n * speed * 0.65;
                if speed > 0.11 && self.rest <= 0.0 {
                    self.rest = 0.45 + 0.5 * hash(k as i32, (speed * 1000.0) as i32, 9);
                    ev.push(Event::Sfx(Sfx::Chime, disc));
                }
            }
        }
    }
}

/// Moves a curtain. Returns whether she is brushing against it.
fn sway(c: &Curtain, strands: &mut [[Link; 2]], dt: f32, guest: &Presence, wind: Vec3) -> bool {
    let half = c.long * 0.5;
    let mut touched = false;
    for (k, [a, b]) in strands.iter_mut().enumerate() {
        let top = c.anchor(k);
        // Neighbours do not get quite the same air.
        let own = wind * (0.75 + 0.5 * hash(k as i32, c.seed, 73));
        a.swing(dt, half, own, 0.35, Vec3::ZERO);
        b.swing(dt, half, own, 0.35, a.vel);
        // She touches it anywhere along its length. The upper half is only moved near its end.
        for part in [0.35, 0.7, 1.0] {
            let p = top + a.at + b.at * part;
            if let Some(q) = shove(p, guest, BODY) {
                b.at = (q - top - a.at) / part;
                b.at = b.at.normalize_or(Vec3::NEG_Y) * half;
                b.vel = b.vel.lerp(guest.vel.with_y(0.0) * 0.8, 0.5);
                a.vel += (q - p) / dt * 0.12;
                touched = true;
            }
            let p = top + a.at * part;
            if let Some(q) = shove(p, guest, BODY) {
                a.at = ((q - top) / part).normalize_or(Vec3::NEG_Y) * half;
                a.vel = a.vel.lerp(guest.vel.with_y(0.0) * 0.8, 0.5);
                touched = true;
            }
        }
    }
    touched
}

impl Loose {
    fn rot(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_z(self.roll)
    }

    fn drift(&mut self, dt: f32, k: i32, s: &Scrap, guest: &Presence, wind: Vec3, time: f32, ph: &Physics) {
        /// How far the wind takes one from its home before another one comes along.
        const LEASH: f32 = 7.0;
        let own = |salt: i32| hash(k, salt, 503);
        if !self.seen {
            // The floor may be a little off the height it was placed at.
            self.seen = true;
            if let Some(h) = ph.ray(s.home + Vec3::Y * 0.5, Vec3::NEG_Y, 1.5) {
                self.pos.y = h.point.y + 0.012;
            }
        }
        // The one that is lost makes room for the next, which comes down where the first one was.
        if self.gone > 0.0 || self.pos.distance(s.home) > LEASH {
            self.gone += dt * if self.pos.distance(s.home) > 2.0 { 1.0 } else { -1.0 };
            if self.gone >= 1.0 {
                self.pos = s.home + Vec3::Y * (1.1 + 0.8 * own(1)) - wind.with_y(0.0).clamp_length_max(1.0) * 0.8;
                (self.vel, self.flying, self.gone) = (wind * 0.5, true, 0.999);
            }
            self.gone = self.gone.max(0.0);
        }
        let gap = (self.pos - guest.pos).with_y(0.0);
        let speed = guest.vel.with_y(0.0).length();
        let passes = smooth(1.5, 0.4, gap.length()) * smooth(2.2, 5.0, speed) * smooth(1.6, 0.6, (self.pos.y - guest.pos.y).abs());
        let blow = wind.length();
        if !self.flying {
            let lifts = blow > 2.1 + 1.5 * own(2) + 0.6 * drift(time * 0.9, k);
            if !(lifts || passes > 0.25) {
                // A corner lifts now and then before it goes.
                let fuss = smooth(1.1, 2.6, blow) * (0.5 + 0.5 * drift(time * 5.0, k ^ 91));
                self.roll += (0.22 * fuss - self.roll) * (1.0 - (-dt * 14.0).exp());
                return;
            }
            self.flying = true;
            self.vel = vec3(0.0, if lifts { 0.55 + 0.3 * own(3) } else { 0.9 + 1.2 * passes }, 0.0);
        }
        // Her wake drags it after her and throws it up.
        let way = guest.vel.with_y(0.0).normalize_or_zero();
        let air = wind * (0.45 + 0.35 * smooth(0.0, 1.2, self.pos.y - s.home.y))
            + (way * 2.4 + gap.normalize_or(Vec3::X) * 1.2 + Vec3::Y * 3.0) * passes
            + Vec3::Y * (smooth(2.0, 4.5, blow) * (0.9 + 0.9 * drift(time * 1.4, k ^ 17)));
        // It slides to and fro on the air and falls faster when it is on edge.
        let swing = time * (4.3 + 1.6 * own(4)) + own(5) * TAU;
        let edge = (self.roll).sin().abs();
        let slide = Quat::from_rotation_y(self.yaw) * Vec3::X * (1.1 * swing.sin());
        let sink = Vec3::NEG_Y * (0.75 + 0.9 * edge);
        self.vel += (air + slide + sink - self.vel) * (1.0 - (-dt * 3.6).exp());
        let step = self.vel * dt;
        let ahead = ph.ray(self.pos + Vec3::Y * 0.05, step.with_y(0.0).normalize_or(Vec3::X), step.length() + 0.12);
        self.pos += if ahead.is_some() { step * Vec3::Y } else { step };
        self.yaw += dt * (1.3 * swing.cos() + 0.8 * (own(6) - 0.5) * blow);
        self.roll += (0.75 * swing.sin() * (0.6 + 0.2 * blow) - self.roll) * (1.0 - (-dt * 7.0).exp());
        match ph.ray(self.pos + Vec3::Y * 0.4, Vec3::NEG_Y, 3.5) {
            Some(h) if self.pos.y < h.point.y + 0.014 => {
                self.pos.y = h.point.y + 0.012;
                if self.vel.y <= 0.0 {
                    (self.flying, self.vel) = (false, Vec3::ZERO);
                }
            }
            // Over an edge: whoever falls out of sight is replaced.
            None if self.pos.y < s.home.y - 3.0 => self.gone = self.gone.max(0.01),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{level::build::Builder, physics::Surface};
    const DT: f32 = crate::game::STEP;

    fn scene(f: impl FnOnce(&mut Builder)) -> (Level, Physics, Dangle) {
        let mut b = Builder::default();
        b.hull(vec3(-20.0, -1.0, -20.0), vec3(20.0, 0.0, 20.0), Surface::Stone);
        f(&mut b);
        let level = b.finish();
        let mut ph = Physics::new();
        for c in &level.colliders {
            if let super::super::level::build::Shape::Box { center, half, rot } = c.shape {
                ph.add_box(center, half, rot, c.surface);
            }
        }
        let d = Dangle::new(&level);
        (level, ph, d)
    }
    fn run(level: &Level, ph: &Physics, d: &mut Dangle, steps: usize, guest: impl Fn(f32) -> Presence) -> Vec<Event> {
        let mut ev = vec![];
        for k in 0..steps {
            let t = k as f32 * DT;
            d.update(DT, level, &guest(t), &Air { time: t, ..Default::default() }, ph, &mut ev);
        }
        ev
    }
    fn away(_: f32) -> Presence {
        Presence { pos: vec3(0.0, 0.0, 9.0), ..Default::default() }
    }

    #[test]
    fn a_weight_on_a_cord_keeps_the_time_of_a_pendulum() {
        let mut l = Link { at: Quat::from_rotation_z(0.15) * Vec3::NEG_Y, vel: Vec3::ZERO };
        let mut crossings = vec![];
        for k in 0..1200 {
            let before = l.at.x;
            l.swing(DT, 1.0, Vec3::ZERO, 0.0, Vec3::ZERO);
            assert!((l.at.length() - 1.0).abs() < 1e-4);
            if before.signum() != l.at.x.signum() {
                crossings.push(k as f32 * DT);
            }
        }
        let period = (crossings[4] - crossings[0]) * 0.5;
        assert!((period - TAU / G.sqrt()).abs() < 0.05, "{period}");
        assert!(l.at.x.abs() < 0.08, "it comes to rest");
    }

    #[test]
    fn chimes_ring_in_the_open_and_keep_still_in_shelter() {
        let chimes = |shelter: f32| {
            let (l, ph, mut d) = scene(|b| {
                b.shelter = shelter;
                b.chimes(vec3(0.0, 3.0, 0.0), 0.3);
            });
            run(&l, &ph, &mut d, 60 * 60, away).iter().filter(|e| matches!(e, Event::Sfx(Sfx::Chime, _))).count()
        };
        let (open, shut) = (chimes(0.0), chimes(0.95));
        assert!((6..70).contains(&open), "{open} times in a minute");
        assert_eq!(shut, 0);
    }

    #[test]
    fn a_curtain_parts_for_her_and_closes_again() {
        let (l, ph, mut d) = scene(|b| b.bead_curtain(vec3(0.0, 2.3, 0.0), Vec3::Z, 1.5, 2.1, 1));
        let walk = |t: f32| Presence { pos: vec3(0.0, 0.0, -2.0 + 1.6 * t), vel: Vec3::Z * 1.6, crouching: false };
        let ev = run(&l, &ph, &mut d, 75, walk);
        // She is in the doorway: nothing is left inside of her.
        let her = walk(74.0 * DT).pos;
        for (k, [a, b]) in d.strands[0].iter().enumerate() {
            let low = l.trinkets.curtains[0].anchor(k) + a.at + b.at;
            assert!((low - her).with_y(0.0).length() > BODY - 0.05, "strand {k}");
        }
        assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Rustle, _))));
        run(&l, &ph, &mut d, 600, |_| Presence { pos: Vec3::Z * 6.0, ..Default::default() });
        let out = d.strands[0].iter().map(|[a, b]| (a.at + b.at).with_y(0.0).length()).fold(0.0, f32::max);
        assert!(out < 0.75, "{out}");
    }

    #[test]
    fn sheets_lie_until_she_runs_past_and_never_sink() {
        let (l, ph, mut d) = scene(|b| {
            b.shelter = 0.9;
            b.litter(Vec3::ZERO, 0.6, 4, 4, 2);
        });
        run(&l, &ph, &mut d, 300, away);
        assert!(d.loose.iter().all(|s| !s.flying && s.pos.y < 0.03), "nothing stirs in shelter");
        let mut top = 0.0f32;
        for k in 0..240 {
            let t = k as f32 * DT;
            let g = Presence { pos: vec3(-4.0 + 5.0 * t, 0.0, 0.3), vel: Vec3::X * 5.0, crouching: false };
            d.update(DT, &l, &g, &Air { time: 5.0 + t, ..Default::default() }, &ph, &mut vec![]);
            top = d.loose.iter().map(|s| s.pos.y).fold(top, f32::max);
            assert!(d.loose.iter().all(|s| s.pos.y > 0.0 && s.pos.is_finite()));
        }
        assert!((0.15..2.5).contains(&top), "{top}");
        run(&l, &ph, &mut d, 900, away);
        assert!(d.loose.iter().all(|s| !s.flying), "they settle again");
    }
}
