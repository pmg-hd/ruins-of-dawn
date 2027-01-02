//! Small animals that make the land feel alive. They only decorate: nothing here touches Kaia, the enemies or the puzzles.
mod birds;
#[cfg(test)]
mod film;
mod fluttering;
mod gliders;
mod habitat;
mod insects;
mod lizards;
mod models;
mod motion;
mod rabbits;
#[cfg(test)]
mod tests;

use super::{level::build::Level, physics::Physics, terrain::hash};
use crate::{gpu::Gpu, render::Renderer, types::*};
use habitat::Habitat;
use models::Meshes;

/// Beyond this distance from Kaia the animals rest.
const AWAKE: f32 = 60.0;

#[derive(Default)]
pub struct Fauna {
    meshes: Meshes,
    time: f32,
    dice: Dice,
    noises: Vec<Noise>,
    flocks: birds::Flocks,
    gliders: Vec<gliders::Glider>,
    flutterers: fluttering::Flutterers,
    insects: insects::Insects,
    lizards: Vec<lizards::Lizard>,
    rabbits: Vec<rabbits::Rabbit>,
}

/// Deterministic random numbers.
#[derive(Default)]
struct Dice(i32);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(1);
        hash(self.0, 911, 37)
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn index(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.max(1) - 1)
    }
    fn around(&mut self) -> f32 {
        self.range(0.0, std::f32::consts::TAU)
    }
}

/// Something loud: where, and how far it scares.
struct Noise {
    at: Vec3,
    reach: f32,
}
fn loudness(s: Sfx) -> f32 {
    match s {
        Sfx::BossRoar | Sfx::BossSlam => 60.0,
        Sfx::Shot | Sfx::EnemyDie | Sfx::DoorOpen => 26.0,
        Sfx::ShotHit | Sfx::MeleeHit | Sfx::HardLand | Sfx::EnemyAlert | Sfx::EnemyShot | Sfx::EnemyHit => 16.0,
        Sfx::MeleeSwing | Sfx::Land | Sfx::Dodge | Sfx::Grapple | Sfx::Lever => 7.0,
        _ => 0.0,
    }
}

/// The air among the flowers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Breeze {
    pub wind: Vec3,
    /// How far it has come since the level began.
    pub way: Vec2,
}

/// What the animals notice in one step.
struct Sense<'a> {
    dt: f32,
    time: f32,
    guest: Vec3,
    breeze: Breeze,
    /// How close she can get before a bird leaves: running scares far more than walking, and crouching the least.
    bother: f32,
    pace: f32,
    noises: &'a [Noise],
    ph: &'a Physics,
}
impl Sense<'_> {
    fn awake(&self, p: Vec3) -> bool {
        p.distance_squared(self.guest) < AWAKE * AWAKE
    }
    /// Where the danger is, if there is any at `p`. `shy` scales the distance to her.
    fn danger(&self, p: Vec3, shy: f32) -> Option<Vec3> {
        if p.distance(self.guest + Vec3::Y * 0.5) < self.bother * shy {
            return Some(self.guest);
        }
        self.noises.iter().find(|n| n.at.distance(p) < n.reach).map(|n| n.at)
    }
}

/// Collects the draws of what the camera may see.
struct Brush<'a> {
    f: &'a mut Frame,
    eye: Vec3,
    dir: Vec3,
}
impl Brush<'_> {
    fn sees(&self, p: Vec3, reach: f32) -> bool {
        let v = p - self.eye;
        v.length_squared() < reach * reach && v.dot(self.dir) > -1.0
    }
    fn put(&mut self, mesh: MeshId, xf: Mat4) {
        self.f.draws.push(Draw::new(mesh, xf));
    }
    /// Draws the right side as it is and the left side mirrored.
    fn pair(&mut self, mesh: MeshId, body: Mat4, right: Mat4) {
        self.put(mesh, body * right);
        self.put(mesh, body * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)) * right);
    }
}
fn joint(at: Vec3, rot: Quat) -> Mat4 {
    Mat4::from_rotation_translation(rot, at)
}

impl Fauna {
    /// Chooses who lives where.
    pub fn new(level: &Level, ph: &Physics) -> Self {
        let mut dice = Dice::default();
        let places = Habitat::find(level, ph, &mut dice);
        Self {
            flocks: birds::Flocks::new(&places, ph, &mut dice),
            gliders: places.sky.iter().map(|c| gliders::Glider::new(*c, &mut dice)).collect(),
            flutterers: fluttering::Flutterers::new(&places, &mut dice),
            insects: insects::Insects::new(&places, &mut dice),
            lizards: places.stones.iter().map(|s| lizards::Lizard::new(*s, &mut dice)).collect(),
            rabbits: places.glades.into_iter().map(|g| rabbits::Rabbit::new(g, &mut dice)).collect(),
            dice,
            ..Default::default()
        }
    }

    pub fn upload(&mut self, gpu: &Gpu, r: &mut Renderer) {
        self.meshes = models::upload(gpu, r);
    }

    /// Remembers what makes noise until the next step.
    pub fn hear(&mut self, ev: &[Event]) {
        self.noises.extend(ev.iter().filter_map(|e| match e {
            Event::Sfx(s, at) if loudness(*s) > 0.0 => Some(Noise { at: *at, reach: loudness(*s) }),
            _ => None,
        }));
    }

    /// One fixed step. `ev` tells what makes noise.
    pub fn update(&mut self, dt: f32, guest: &Presence, breeze: Breeze, ph: &Physics, ev: &mut Vec<Event>) {
        self.time += dt;
        self.hear(ev);
        let mut noises = std::mem::take(&mut self.noises);
        let pace = guest.vel.length();
        let bother = if guest.crouching { 1.1 + pace * 0.4 } else { 1.7 + pace * 0.65 };
        let s = Sense { dt, time: self.time, guest: guest.pos, breeze, bother, pace, noises: &noises, ph };
        self.flocks.update(&s, &mut self.dice, ev);
        self.flutterers.update(&s, &mut self.dice);
        self.insects.update(&s, &mut self.dice);
        self.lizards.iter_mut().filter(|l| s.awake(l.home())).for_each(|l| l.update(&s, &mut self.dice));
        self.rabbits.iter_mut().filter(|r| s.awake(r.at)).for_each(|r| r.update(&s, &mut self.dice, ev));
        noises.clear();
        self.noises = noises;
    }

    pub fn draw(&self, f: &mut Frame) {
        let c = f.camera;
        let mut b = Brush { eye: c.eye, dir: (c.target - c.eye).normalize_or(Vec3::Z), f };
        self.flocks.draw(&self.meshes, &mut b);
        if b.f.env.indoor < 0.9 {
            self.gliders.iter().for_each(|g| g.draw(self.time, &self.meshes.glider, &mut b));
        }
        self.flutterers.draw(&self.meshes, &mut b);
        self.insects.draw(self.time, &self.meshes, &mut b);
        self.lizards.iter().for_each(|l| l.draw(&self.meshes.lizard, &mut b));
        self.rabbits.iter().for_each(|r| r.draw(self.time, &self.meshes.rabbit, &mut b));
    }
}
