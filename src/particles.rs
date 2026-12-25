//! CPU particles with deterministic randomness.
use crate::types::*;
struct P { p: Particle, vel: Vec3, life: f32, max: f32, grav: f32, drag: f32, grow: f32, spin: f32 }
#[derive(Default)] pub struct Particles { v: Vec<P>, seed: u32 }
impl Particles {
    fn rnd(&mut self) -> f32 { self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223); (self.seed >> 8) as f32 / 16777216.0 }
    fn dir(&mut self) -> Vec3 { vec3(self.rnd() - 0.5, self.rnd() - 0.5, self.rnd() - 0.5).normalize_or(Vec3::Y) }
    pub fn burst(&mut self, b: Burst, at: Vec3, d: Vec3) {
        use Burst::*;
        // count, sprite, additive, colour, size, speed, life, gravity, growth
        let (n, s, add, c, size, speed, life, grav, grow) = match b {
            Dust => (8, Sprite::Smoke, false, vec4(0.86, 0.8, 0.68, 0.4), 0.16, 1.1, 0.6, -0.3, 0.6),
            Muzzle => (6, Sprite::Spark, true, vec4(0.5, 1.0, 1.0, 1.0), 0.12, 4.0, 0.12, 0.0, 0.0),
            Impact => (12, Sprite::Spark, true, vec4(0.55, 1.0, 0.95, 1.0), 0.09, 5.0, 0.35, 6.0, -0.1),
            Slash => (10, Sprite::Star, true, vec4(0.7, 1.0, 1.0, 1.0), 0.14, 4.0, 0.3, 0.0, -0.2),
            Magic => (16, Sprite::Soft, true, vec4(0.4, 0.95, 1.0, 0.8), 0.14, 1.6, 0.9, -1.2, -0.08),
            Explosion => (34, Sprite::Smoke, false, vec4(0.72, 0.66, 0.6, 0.7), 0.4, 5.0, 0.9, 2.0, 1.1),
            Leaves => (10, Sprite::Leaf, false, vec4(0.5, 0.75, 0.3, 1.0), 0.1, 1.8, 1.4, 1.6, 0.0),
            Heal => (18, Sprite::Star, true, vec4(0.5, 1.0, 0.6, 1.0), 0.12, 1.0, 1.0, -1.8, -0.06),
            Sparkle => (14, Sprite::Star, true, vec4(1.0, 0.9, 0.5, 1.0), 0.13, 2.0, 0.8, 0.8, -0.1),
        };
        for _ in 0..n {
            if self.v.len() >= 900 { return }
            let k = 0.4 + 0.6 * self.rnd();
            let vel = (self.dir() + d * 0.9) * speed * k;
            let (rot, l, spin) = (self.rnd() * 6.28, life * (0.6 + 0.5 * self.rnd()), (self.rnd() - 0.5) * 5.0);
            self.v.push(P { p: Particle { pos: at, size: size * k, rot, color: c, sprite: s, additive: add, stretch: Vec3::ZERO }, vel, life: l, max: l, grav, drag: 2.0, grow, spin });
        }
        if matches!(b, Explosion | Magic | Slash) {
            self.v.push(P { p: Particle { pos: at, size: 0.3, rot: 0.0, color: vec4(0.6, 1.0, 1.0, 0.8), sprite: Sprite::Ring, additive: true, stretch: Vec3::ZERO },
                vel: Vec3::ZERO, life: 0.35, max: 0.35, grav: 0.0, drag: 0.0, grow: 7.0, spin: 0.0 });
        }
    }
    pub fn update(&mut self, dt: f32) {
        for q in &mut self.v {
            q.life -= dt; q.vel.y -= q.grav * dt; q.vel *= (-q.drag * dt).exp();
            q.p.pos += q.vel * dt; q.p.size = (q.p.size + q.grow * dt).max(0.0); q.p.rot += q.spin * dt;
        }
        self.v.retain(|q| q.life > 0.0);
    }
    pub fn draw(&self, f: &mut Frame) { f.particles.extend(self.v.iter().map(|q| { let mut p = q.p; p.color.w *= (q.life / q.max).min(1.0); p })) }
}
