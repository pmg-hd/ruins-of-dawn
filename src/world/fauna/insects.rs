//! Bees over the flowers, dragonflies by the waterfalls and fireflies in the shade.
use super::{
    Breeze, Brush, Dice, Sense,
    habitat::{Bloom, Habitat, Shore},
    joint,
    models::{Flier, Meshes},
    motion::{bump, ease, stance, turn},
};
use crate::{types::*, world::terrain::hash};
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Insects {
    patches: Vec<Vec<Bloom>>,
    bees: Vec<Bee>,
    shores: Vec<Shore>,
    dragonflies: Vec<Dragonfly>,
    glows: Vec<Glow>,
    guest: Vec3,
}

/// Goes from flower to flower.
struct Bee {
    patch: usize,
    from: Vec3,
    to: usize,
    at: Vec3,
    yaw: f32,
    t: f32,
    /// Seconds of the flight and of the visit that follows.
    way: f32,
    stay: f32,
    phase: f32,
}
/// Hangs in the air, then darts to another point.
struct Dragonfly {
    shore: usize,
    at: Vec3,
    from: Vec3,
    to: Vec3,
    yaw: f32,
    lean: f32,
    t: f32,
    way: f32,
    stay: f32,
    phase: f32,
}
/// Swarm of fireflies; a function of time.
struct Glow {
    at: Vec3,
    count: i32,
    /// How far they stray, sideways and up.
    room: Vec2,
    color: Vec3,
    /// Size of the halo.
    halo: f32,
    strength: f32,
}

impl Insects {
    pub fn new(places: &Habitat, dice: &mut Dice) -> Self {
        let patches: Vec<Vec<Bloom>> = places.patches.iter().filter(|p| p.len() > 18).cloned().collect();
        let mut bees = vec![];
        for (k, p) in patches.iter().enumerate() {
            for _ in 0..2 + dice.index(3) {
                let to = dice.index(p.len());
                let at = p[to].now(0.0, Vec3::MAX, &Breeze::default());
                bees.push(Bee { patch: k, from: at, to, at, yaw: dice.around(), t: dice.range(0.0, 2.0), way: 0.5, stay: 2.0, phase: dice.around() });
            }
        }
        let shores = places.shores.clone();
        let mut dragonflies = vec![];
        for (k, s) in shores.iter().enumerate() {
            for _ in 0..3 {
                let at = s.point(dice);
                let way = 0.6;
                dragonflies.push(Dragonfly {
                    shore: k,
                    at,
                    from: at,
                    to: at,
                    yaw: dice.around(),
                    lean: 0.0,
                    t: 0.0,
                    way,
                    stay: dice.range(0.3, 2.0),
                    phase: dice.around(),
                });
            }
        }
        let shade = places.shades.iter().map(|p| Glow { at: *p + Vec3::Y * 1.0, count: 7, room: vec2(1.7, 0.8), color: vec3(1.0, 0.92, 0.45), halo: 0.22, strength: 0.75 });
        // Violet: everything else that shines in the temple is a gem, a rune or a fire.
        let halls = places.halls.iter().map(|p| Glow { at: *p, count: 9, room: vec2(3.4, 1.5), color: vec3(0.78, 0.6, 1.0), halo: 0.15, strength: 0.8 });
        Self { glows: shade.chain(halls).collect(), patches, bees, shores, dragonflies, guest: Vec3::ZERO }
    }

    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.bees.iter().map(|b| b.at).chain(self.dragonflies.iter().map(|d| d.at))
    }

    pub fn update(&mut self, s: &Sense, dice: &mut Dice) {
        // The fireflies make way for her a little late.
        self.guest += (s.guest - self.guest) * if self.guest.distance(s.guest) > 5.0 { 1.0 } else { 1.0 - (-3.0 * s.dt).exp() };
        for b in &mut self.bees {
            if s.awake(b.at) {
                b.update(&self.patches[b.patch], s, dice);
            }
        }
        for d in &mut self.dragonflies {
            if s.awake(d.at) {
                d.update(&self.shores[d.shore], s, dice);
            }
        }
    }

    pub fn draw(&self, time: f32, m: &Meshes, b: &mut Brush) {
        for x in &self.bees {
            // The wings are a blur: two places at once are enough.
            let buzz = if ((time * 60.0) as i32) % 2 == 0 { 0.7 } else { -0.1 };
            wings(b, &m.bee, 14.0, joint(x.at, stance(x.yaw, 0.1, 0.0)) * Mat4::from_scale(Vec3::splat(1.25)), buzz);
        }
        for d in &self.dragonflies {
            let buzz = 0.32 * (time * 170.0 + d.phase).sin();
            wings(b, &m.dragonfly, 32.0, joint(d.at, stance(d.yaw, -d.lean, 0.0)) * Mat4::from_scale(Vec3::splat(1.35)), buzz);
        }
        for (k, g) in self.glows.iter().enumerate().filter(|(_, g)| b.sees(g.at, 36.0)).collect::<Vec<_>>() {
            g.draw(k as i32, time, self.guest, b.f);
        }
    }
}

fn wings(b: &mut Brush, m: &Flier, reach: f32, body: Mat4, angle: f32) {
    if b.sees(body.w_axis.truncate(), reach) {
        b.put(m.body, body);
        b.pair(m.wing, body, Mat4::from_rotation_z(angle));
    }
}

impl Bee {
    fn update(&mut self, p: &[Bloom], s: &Sense, dice: &mut Dice) {
        self.t += s.dt;
        let flower = p[self.to].now(s.time, s.guest, &s.breeze) + Vec3::Y * 0.03;
        let bothered = self.at.distance(s.guest + Vec3::Y * 0.7) < 0.9;
        if self.t > self.way + self.stay || (bothered && self.t > self.way) {
            self.from = self.at;
            // Usually one of the next flowers.
            let pick = (0..4).map(|_| dice.index(p.len())).filter(|k| *k != self.to).min_by(|a, b| {
                let d = |k: usize| p[k].now(0.0, Vec3::MAX, &Breeze::default()).distance(self.at) + if p[k].now(0.0, Vec3::MAX, &Breeze::default()).distance(s.guest) < 1.4 { 9.0 } else { 0.0 };
                d(*a).total_cmp(&d(*b))
            });
            self.to = pick.unwrap_or(self.to);
            let far = p[self.to].now(s.time, s.guest, &s.breeze).distance(self.at);
            (self.t, self.way, self.stay) = (0.0, 0.35 + far * 0.55, dice.range(0.6, 2.6));
            return;
        }
        let k = (self.t / self.way).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let hum = vec3((s.time * 9.0 + self.phase).sin(), (s.time * 13.0 + self.phase * 2.0).sin(), (s.time * 11.0 + self.phase * 3.0).cos());
        let old = self.at;
        self.at = self.from.lerp(flower, k) + Vec3::Y * bump(k) * 0.22 + hum * (0.012 + 0.03 * bump(k));
        let dir = self.at - old;
        if dir.with_y(0.0).length() > 0.25 * s.dt {
            self.yaw = turn(self.yaw, dir_yaw(dir), 8.0, s.dt);
        }
    }
}

impl Shore {
    /// Somewhere over the grass, or a little out over the void where the spray drifts.
    fn point(&self, dice: &mut Dice) -> Vec3 {
        let out = (self.water - self.at).with_y(0.0).normalize_or(Vec3::X);
        let side = Vec3::Y.cross(out);
        self.at + out * dice.range(-3.0, 3.5) + side * dice.range(-3.5, 3.5) + Vec3::Y * dice.range(0.95, 1.9)
    }
}
impl Dragonfly {
    fn update(&mut self, shore: &Shore, s: &Sense, dice: &mut Dice) {
        self.t += s.dt;
        let close = self.at.distance(s.guest + Vec3::Y) < 1.0 + s.pace * 0.25;
        if self.t > self.way + self.stay || (close && self.t > self.way) {
            self.from = self.at;
            let options = [(); 3].map(|_| shore.point(dice));
            let gap = |p: &Vec3| if close { -p.distance(s.guest) } else { (p.distance(self.at) - 2.4).abs() };
            self.to = options.into_iter().min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(self.at);
            (self.t, self.way, self.stay) = (0.0, 0.22 + self.to.distance(self.at) * 0.13, dice.range(0.4, 2.8));
        }
        let k = (self.t / self.way).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let bob = vec3((s.time * 2.3 + self.phase).sin(), (s.time * 3.1 + self.phase * 2.0).sin(), (s.time * 1.9 + self.phase).cos()) * 0.035;
        let old = self.at;
        self.at = self.from.lerp(self.to, k) + bob * (self.t * 2.0).min(1.0);
        let vel = (self.at - old) / s.dt;
        self.lean = ease(self.lean, (vel.length() * 0.06).min(0.35), 12.0, s.dt);
        if self.t < self.way {
            self.yaw = turn(self.yaw, dir_yaw(self.to - self.from), 16.0, s.dt);
        } else {
            self.yaw += (s.time * 0.9 + self.phase).sin() * 0.4 * s.dt;
        }
    }
}

impl Glow {
    fn draw(&self, seed: i32, time: f32, guest: Vec3, f: &mut Frame) {
        for i in 0..self.count {
            let h = |s: i32| hash(i, seed + 400, s);
            let t = time * (0.22 + 0.2 * h(1)) + h(2) * 40.0;
            let stray = |a: f32, b: f32, k: i32| (t * a + h(k) * TAU).sin() * 0.65 + (t * b + h(k + 3) * TAU).sin() * 0.35;
            let mut p = self.at + vec3(stray(1.0, 2.3, 3) * self.room.x, stray(1.3, 2.9, 4) * self.room.y, stray(0.9, 2.1, 5) * self.room.x);
            let away = p - guest - Vec3::Y;
            p += away.normalize_or(Vec3::Y) * (1.3 - away.length()).max(0.0) * 0.6;
            let pulse = (time * (1.1 + h(9)) + h(10) * TAU).sin() * 0.5 + 0.5;
            let light = self.strength * (0.12 + 0.88 * pulse * pulse);
            for (size, alpha) in [(0.05, light), (self.halo, light * 0.24)] {
                f.particles.push(Particle {
                    pos: p,
                    size,
                    rot: 0.0,
                    color: self.color.extend(alpha),
                    sprite: Sprite::Soft,
                    additive: true,
                    stretch: Vec3::ZERO,
                });
            }
        }
    }
}
