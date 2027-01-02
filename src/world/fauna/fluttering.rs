//! Butterflies among the flowers, and pale moths around the lamps of the temple.
use super::{
    Breeze, Brush, Dice, Sense,
    habitat::{Bloom, Habitat},
    joint, models,
    motion::{ease, stance, turn},
};
use crate::types::*;

#[derive(Default)]
pub struct Flutterers {
    patches: Vec<Patch>,
    list: Vec<Butterfly>,
}

/// Where some of them live.
struct Patch {
    center: Vec3,
    spots: Spots,
}
enum Spots {
    Flowers(Vec<Bloom>),
    /// Moths go round and round, and never rest.
    Lamp,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    /// On its way to a flower, straight or by some detours.
    Drift,
    Land,
    Rest,
    Flee,
}
#[derive(Clone, Debug)]
pub struct Butterfly {
    kind: usize,
    patch: usize,
    pub at: Vec3,
    vel: Vec3,
    act: Act,
    t: f32,
    span: f32,
    /// Flower it is going to, and what it passes over before.
    bloom: usize,
    via: Vec3,
    detours: u32,
    yaw: f32,
    beat: f32,
    /// Lift of the wings.
    wing: f32,
    phase: f32,
    size: f32,
}

impl Flutterers {
    pub fn new(places: &Habitat, dice: &mut Dice) -> Self {
        let flowers = places.patches.iter().map(|b| Patch { center: b[0].now(0.0, Vec3::MAX, &Breeze::default()), spots: Spots::Flowers(b.clone()) });
        let lamps = places.lamps.iter().map(|p| Patch { center: *p, spots: Spots::Lamp });
        let patches: Vec<Patch> = flowers.chain(lamps).collect();
        let mut list = vec![];
        for (k, p) in patches.iter().enumerate() {
            // Most of a patch wears one colour.
            let kind = dice.index(models::BUTTERFLIES);
            let n = match &p.spots {
                Spots::Flowers(b) => (b.len() / 6).clamp(1, 4),
                Spots::Lamp => 2 + dice.index(2),
            };
            for _ in 0..n {
                let kind = if dice.unit() < 0.7 { kind } else { dice.index(models::BUTTERFLIES) };
                list.push(Butterfly::new(kind, k, p, dice));
            }
        }
        Self { patches, list }
    }

    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = &Butterfly> {
        self.list.iter()
    }

    pub fn update(&mut self, s: &Sense, dice: &mut Dice) {
        for b in &mut self.list {
            let p = &self.patches[b.patch];
            if s.awake(p.center) {
                b.update(p, s, dice);
            }
        }
    }

    pub fn draw(&self, m: &models::Meshes, brush: &mut Brush) {
        for b in &self.list {
            if !brush.sees(b.at, 38.0) || b.at.distance(brush.eye) < 0.5 {
                continue;
            }
            let mesh = if matches!(self.patches[b.patch].spots, Spots::Lamp) { &m.moth } else { &m.butterflies[b.kind] };
            let resting = b.act == Act::Rest;
            let nose = if resting { 0.12 } else { 0.35 };
            let sway = if resting { 0.0 } else { (b.beat * 0.5).sin() * 0.15 };
            let body = joint(b.at, stance(b.yaw, nose, sway)) * Mat4::from_scale(Vec3::splat(b.size));
            brush.put(mesh.body, body);
            brush.pair(mesh.wing, body, Mat4::from_rotation_z(b.wing));
        }
    }
}

impl Butterfly {
    fn new(kind: usize, patch: usize, p: &Patch, dice: &mut Dice) -> Self {
        let mut b = Self {
            kind,
            patch,
            at: p.center,
            vel: Vec3::ZERO,
            act: Act::Drift,
            t: 0.0,
            span: 0.0,
            bloom: 0,
            via: p.center,
            detours: 0,
            yaw: dice.around(),
            beat: dice.around(),
            wing: 0.5,
            phase: dice.range(0.0, 60.0),
            size: dice.range(1.4, 1.8),
        };
        b.wander(p, Vec3::MAX, dice);
        b.at = b.via;
        b
    }

    /// Chooses the next flower, or a turn around the lamp.
    fn wander(&mut self, p: &Patch, guest: Vec3, dice: &mut Dice) {
        (self.act, self.t, self.span) = (Act::Drift, 0.0, dice.range(1.0, 2.6));
        match &p.spots {
            Spots::Flowers(list) => {
                // Prefers those far from Kaia.
                let (a, b) = (dice.index(list.len()), dice.index(list.len()));
                let far = |k: usize| list[k].now(0.0, Vec3::MAX, &Breeze::default()).distance(guest).min(4.0);
                self.bloom = if far(a) >= far(b) { a } else { b };
                self.via = list[self.bloom].now(0.0, Vec3::MAX, &Breeze::default()) + vec3(dice.range(-0.6, 0.6), dice.range(0.2, 1.0), dice.range(-0.6, 0.6));
            }
            Spots::Lamp => {
                let (a, r) = (dice.around(), dice.range(0.35, 1.3));
                self.via = p.center + vec3(a.sin() * r, dice.range(-0.1, 1.1), a.cos() * r);
            }
        }
    }

    fn update(&mut self, p: &Patch, s: &Sense, dice: &mut Dice) {
        self.t += s.dt;
        let near = self.at.distance(s.guest + Vec3::Y * 0.8);
        if s.pace > 0.6 && near < 0.7 + s.pace * 0.28 && self.act != Act::Flee {
            let away = (self.at - s.guest).with_y(0.0).normalize_or(Vec3::X);
            self.vel += away * dice.range(1.6, 2.6) + Vec3::Y * dice.range(1.0, 1.8) + Vec3::Y.cross(away) * dice.range(-1.2, 1.2);
            (self.act, self.t, self.span) = (Act::Flee, 0.0, dice.range(0.9, 1.7));
        }
        let flower = match &p.spots {
            Spots::Flowers(list) => Some(list[self.bloom].now(s.time, s.guest, &s.breeze) + Vec3::Y * 0.018),
            Spots::Lamp => None,
        };
        match self.act {
            Act::Drift => {
                let there = self.at.distance(self.via) < 0.3;
                if there || self.t > 5.0 {
                    if let (0, true, Some(_)) = (self.detours, there, flower) {
                        (self.act, self.t) = (Act::Land, 0.0);
                    } else {
                        self.detours = self.detours.saturating_sub(1);
                        self.wander(p, s.guest, dice);
                    }
                }
                self.flap(s, self.via, 1.25);
            }
            Act::Land => {
                let goal = flower.unwrap_or(self.via);
                self.flap(s, goal, 0.7);
                // The last bit leads exactly to the flower.
                self.at = self.at.lerp(goal, 1.0 - (-(1.0 + self.t * 5.0) * s.dt).exp());
                if self.at.distance(goal) < 0.012 {
                    (self.act, self.t, self.span) = (Act::Rest, 0.0, dice.range(3.5, 10.0));
                }
            }
            Act::Rest => {
                self.at = flower.unwrap_or(self.via);
                self.vel = Vec3::ZERO;
                // Opens and closes slowly, mostly closed at first.
                let slow = 0.5 - 0.5 * ((self.t * 1.5 + self.phase).sin() + 0.25 * (self.t * 3.7).sin()) / 1.25;
                self.wing = ease(self.wing, 0.12 + 1.2 * slow, 7.0, s.dt);
                if self.t > self.span {
                    self.detours = 1 + dice.index(4) as u32;
                    self.vel = Vec3::Y * 0.7;
                    self.wander(p, s.guest, dice);
                }
            }
            Act::Flee => {
                self.flap(s, self.at + self.vel, 2.0);
                if self.t > self.span {
                    self.detours = 1 + dice.index(3) as u32;
                    self.wander(p, s.guest, dice);
                }
            }
        }
    }

    /// Erratic flight: every beat throws it up and somewhere to the side.
    fn flap(&mut self, s: &Sense, goal: Vec3, pace: f32) {
        let t = s.time + self.phase;
        let to = goal - self.at;
        let calm = (to.length() / 0.6).min(1.0);
        let stray = vec3((t * 5.3).sin() + (t * 3.1 + 1.0).sin(), 1.25 * (t * 6.7).sin() + (t * 2.9).sin(), (t * 4.7 + 2.0).sin() + (t * 2.3).cos())
            * 0.55
            * (0.25 + 0.75 * calm);
        let want = to.normalize_or_zero() * pace * calm.max(0.35) + stray;
        self.vel += (want - self.vel) * (1.0 - (-5.0 * s.dt).exp());
        self.at += self.vel * s.dt;
        if self.vel.with_y(0.0).length() > 0.15 {
            self.yaw = turn(self.yaw, dir_yaw(self.vel), 7.0, s.dt);
        }
        // Climbing takes faster beats.
        self.beat += s.dt * (46.0 + 14.0 * self.vel.y.clamp(-1.0, 1.0));
        self.wing = 0.45 + 0.95 * self.beat.sin();
    }
}
