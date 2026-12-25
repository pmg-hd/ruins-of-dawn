//! CPU particles with deterministic randomness. Every `Burst` is a list of emitters, so effects are tuned as data.
use crate::types::*;
use std::f32::consts::TAU;

const LIMIT: usize = 1100;

/// How an emitter gives direction to its particles.
#[derive(Clone, Copy, Debug)]
enum Spread {
    /// All around, plus the direction of the burst.
    Ball,
    /// Cone of that half width around the direction of the burst.
    Cone(f32),
    /// Flat ring on the ground.
    Ground,
}

#[derive(Clone, Copy, Debug)]
struct Emitter {
    sprite: Sprite,
    count: u32,
    additive: bool,
    from: Vec4,
    to: Vec4,
    size: f32,
    /// Size at the end of the life relative to the start.
    grow: f32,
    speed: f32,
    life: f32,
    /// Downwards acceleration; negative rises.
    gravity: f32,
    drag: f32,
    spread: Spread,
    /// Radius of the volume where particles are born.
    radius: f32,
    /// Seconds of travel covered by the streak; 0 = round sprite.
    streak: f32,
    /// Sideways wobble in m/s, for leaves and motes.
    sway: f32,
}
const BASE: Emitter = Emitter {
    sprite: Sprite::Soft, count: 1, additive: true, from: Vec4::ONE, to: Vec4::ONE, size: 0.1, grow: 1.0, speed: 0.0, life: 0.3, gravity: 0.0, drag: 2.0,
    spread: Spread::Ball, radius: 0.0, streak: 0.0, sway: 0.0,
};

const AETHER: Vec4 = vec4(0.45, 1.0, 0.97, 1.0);
const PALE: Vec4 = vec4(0.86, 1.0, 1.0, 1.0);
const GOLD: Vec4 = vec4(1.0, 0.86, 0.45, 1.0);
const SAND: Vec4 = vec4(0.86, 0.79, 0.66, 0.5);

const fn fade(c: Vec4, alpha: f32) -> Vec4 {
    let [r, g, b, _] = c.to_array();
    vec4(r, g, b, alpha)
}
/// One glow that fades at once: sells the instant of the hit.
const fn flash(color: Vec4, size: f32, life: f32) -> Emitter {
    Emitter { from: color, to: color, size, grow: 1.5, life, ..BASE }
}
const fn ring(color: Vec4, size: f32, grow: f32, life: f32) -> Emitter {
    Emitter { sprite: Sprite::Ring, from: color, to: fade(color, 0.0), size, grow, life, ..BASE }
}
const fn streaks(count: u32, from: Vec4, to: Vec4, speed: f32, life: f32) -> Emitter {
    Emitter { sprite: Sprite::Spark, count, from, to, size: 0.022, grow: 0.3, speed, life, gravity: 7.0, drag: 1.6, streak: 0.045, ..BASE }
}
const fn smoke(count: u32, color: Vec4, size: f32, grow: f32, speed: f32, life: f32) -> Emitter {
    Emitter { sprite: Sprite::Smoke, count, additive: false, from: color, to: fade(color, 0.0), size, grow, speed, life, gravity: -0.35, drag: 2.6, ..BASE }
}
const fn stars(count: u32, from: Vec4, to: Vec4, size: f32, speed: f32, life: f32) -> Emitter {
    Emitter { sprite: Sprite::Star, count, from, to, size, grow: 0.2, speed, life, ..BASE }
}

const DUST: &[Emitter] = &[Emitter { spread: Spread::Ground, radius: 0.12, ..smoke(8, SAND, 0.13, 2.9, 1.5, 0.75) }];
const MUZZLE: &[Emitter] = &[flash(AETHER, 0.22, 0.07), Emitter { spread: Spread::Cone(0.35), gravity: 0.0, ..streaks(6, PALE, AETHER, 6.0, 0.13) }];
const IMPACT: &[Emitter] = &[
    flash(PALE, 0.26, 0.09),
    ring(fade(AETHER, 0.7), 0.08, 4.5, 0.16),
    Emitter { spread: Spread::Cone(0.9), ..streaks(10, PALE, AETHER, 6.5, 0.32) },
    Emitter { spread: Spread::Cone(0.6), ..smoke(3, fade(SAND, 0.35), 0.08, 3.0, 1.2, 0.45) },
];
const SLASH: &[Emitter] = &[
    flash(PALE, 0.5, 0.1),
    ring(fade(PALE, 0.8), 0.18, 5.0, 0.2),
    Emitter { spread: Spread::Cone(0.7), gravity: 2.0, streak: 0.06, size: 0.03, ..streaks(12, PALE, AETHER, 9.0, 0.24) },
    stars(5, PALE, AETHER, 0.16, 3.0, 0.35),
];
const MAGIC: &[Emitter] = &[
    flash(fade(AETHER, 0.7), 0.8, 0.22),
    ring(fade(AETHER, 0.55), 0.25, 4.0, 0.35),
    Emitter { gravity: -2.2, radius: 0.35, sway: 0.8, ..stars(9, PALE, fade(AETHER, 0.6), 0.10, 1.6, 0.95) },
    Emitter { count: 12, from: fade(AETHER, 0.9), to: fade(AETHER, 0.0), size: 0.07, grow: 0.3, speed: 1.5, life: 1.1, gravity: -1.8, radius: 0.4, sway: 1.0, ..BASE },
];
const EXPLOSION: &[Emitter] = &[
    flash(vec4(1.0, 0.93, 0.78, 1.0), 1.5, 0.13),
    ring(vec4(1.0, 0.9, 0.7, 0.8), 0.4, 6.5, 0.32),
    Emitter { radius: 0.35, ..smoke(14, vec4(0.80, 0.74, 0.66, 0.75), 0.42, 2.7, 4.2, 1.05) },
    Emitter { spread: Spread::Ground, radius: 0.4, ..smoke(12, vec4(0.88, 0.82, 0.70, 0.55), 0.34, 3.4, 5.5, 0.9) },
    Emitter { size: 0.035, gravity: 11.0, ..streaks(16, vec4(1.0, 0.92, 0.7, 1.0), vec4(1.0, 0.55, 0.3, 1.0), 9.5, 0.6) },
];
const LEAVES: &[Emitter] = &[Emitter {
    sprite: Sprite::Leaf, count: 10, additive: false, from: vec4(0.55, 0.78, 0.32, 1.0), to: vec4(0.72, 0.74, 0.30, 0.9), size: 0.09, speed: 2.0, life: 1.8,
    gravity: 1.1, drag: 1.4, radius: 0.3, sway: 1.6, ..BASE
}];
const HEAL: &[Emitter] = &[
    flash(vec4(0.55, 1.0, 0.65, 0.6), 0.9, 0.3),
    Emitter { gravity: -2.4, radius: 0.55, sway: 0.5, ..stars(16, vec4(0.85, 1.0, 0.8, 1.0), vec4(0.4, 1.0, 0.6, 0.8), 0.12, 0.6, 1.15) },
    Emitter { count: 8, from: vec4(0.5, 1.0, 0.65, 0.8), to: vec4(0.5, 1.0, 0.65, 0.0), size: 0.06, speed: 0.4, life: 1.0, gravity: -3.0, radius: 0.5, ..BASE },
];
const SPARKLE: &[Emitter] = &[
    flash(fade(GOLD, 0.8), 0.32, 0.12),
    Emitter { gravity: 1.6, ..stars(10, vec4(1.0, 0.98, 0.85, 1.0), GOLD, 0.12, 2.6, 0.7) },
    Emitter { gravity: 4.0, ..streaks(6, vec4(1.0, 0.97, 0.8, 1.0), GOLD, 4.0, 0.3) },
];

fn emitters(b: Burst) -> &'static [Emitter] {
    match b {
        Burst::Dust => DUST,
        Burst::Muzzle => MUZZLE,
        Burst::Impact => IMPACT,
        Burst::Slash => SLASH,
        Burst::Magic => MAGIC,
        Burst::Explosion => EXPLOSION,
        Burst::Leaves => LEAVES,
        Burst::Heal => HEAL,
        Burst::Sparkle => SPARKLE,
    }
}

#[derive(Clone, Copy, Debug)]
struct Mote {
    e: &'static Emitter,
    pos: Vec3,
    vel: Vec3,
    rot: f32,
    spin: f32,
    scale: f32,
    age: f32,
    life: f32,
    phase: f32,
}
impl Mote {
    fn view(&self) -> Particle {
        let e = self.e;
        let k = (self.age / self.life).clamp(0.0, 1.0);
        let mut color = e.from.lerp(e.to, k);
        // Smoke swells quickly and thins out; light stays bright and then dies at once.
        color.w *= if e.additive { 1.0 - k * k * k } else { (k * 8.0).min(1.0) * (1.0 - k) };
        let ease = 1.0 - (1.0 - k) * (1.0 - k);
        let size = e.size * self.scale * (1.0 + (e.grow - 1.0) * ease);
        let twinkle = if e.sprite == Sprite::Star { 0.75 + 0.25 * (self.age * 26.0 + self.phase).sin() } else { 1.0 };
        let stretch = if e.streak > 0.0 { self.vel * e.streak } else { Vec3::ZERO };
        Particle { pos: self.pos, size: size * twinkle, rot: self.rot, color, sprite: e.sprite, additive: e.additive, stretch }
    }
}

#[derive(Default)]
pub struct Particles {
    v: Vec<Mote>,
    seed: u32,
    time: f32,
}

impl Particles {
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }
    fn dir(&mut self) -> Vec3 {
        let y = self.rnd() * 2.0 - 1.0;
        let (a, r) = (self.rnd() * TAU, (1.0 - y * y).sqrt());
        vec3(a.sin() * r, y, a.cos() * r)
    }

    pub fn burst(&mut self, b: Burst, at: Vec3, d: Vec3) {
        for e in emitters(b) {
            for _ in 0..e.count {
                if self.v.len() >= LIMIT {
                    return;
                }
                let m = self.born(e, at, d);
                self.v.push(m);
            }
        }
    }

    fn born(&mut self, e: &'static Emitter, at: Vec3, d: Vec3) -> Mote {
        let k = 0.45 + 0.55 * self.rnd();
        let ball = self.dir();
        let push = match e.spread {
            Spread::Ball => ball + d * 0.9,
            Spread::Cone(w) if d.length() > 0.05 => (d.normalize() + ball * w).normalize_or(d) * d.length().max(0.6),
            Spread::Cone(_) => ball,
            Spread::Ground => vec3(ball.x, 0.12 + 0.2 * ball.y.abs(), ball.z).normalize_or(Vec3::Y) + vec3(d.x, d.y * 0.25, d.z) * 0.6,
        };
        let single = e.count == 1;
        Mote {
            e, pos: at + self.dir() * e.radius * self.rnd(), vel: push * e.speed * k, rot: if single { 0.0 } else { self.rnd() * TAU },
            spin: (self.rnd() - 0.5) * 5.0, scale: if single { 1.0 } else { 0.6 + 0.6 * self.rnd() }, age: 0.0,
            life: if single { e.life } else { e.life * (0.6 + 0.5 * self.rnd()) }, phase: self.rnd() * TAU,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        let time = self.time;
        for m in &mut self.v {
            m.age += dt;
            m.vel.y -= m.e.gravity * dt;
            m.vel *= (-m.e.drag * dt).exp();
            let wobble = vec3((time * 3.1 + m.phase).sin(), 0.0, (time * 2.7 + m.phase * 1.7).cos()) * m.e.sway;
            m.pos += (m.vel + wobble * (m.age * 2.0).min(1.0)) * dt;
            m.rot += m.spin * dt;
        }
        self.v.retain(|m| m.age < m.life);
    }

    pub fn draw(&self, f: &mut Frame) {
        f.particles.extend(self.v.iter().map(Mote::view));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Burst; 9] = [Burst::Dust, Burst::Muzzle, Burst::Impact, Burst::Slash, Burst::Magic, Burst::Explosion, Burst::Leaves, Burst::Heal, Burst::Sparkle];

    #[test]
    fn bursts_are_finite_repeatable_and_die_out() {
        let run = || {
            let mut p = Particles::default();
            for (k, b) in ALL.into_iter().enumerate() {
                p.burst(b, Vec3::ONE, if k % 2 == 0 { Vec3::Y } else { Vec3::ZERO });
            }
            let mut f = Frame::default();
            for _ in 0..30 {
                p.update(1.0 / 60.0);
                p.draw(&mut f);
            }
            assert!(f.particles.iter().all(|q| q.pos.is_finite() && q.size >= 0.0 && q.color.is_finite() && q.stretch.is_finite()));
            let sum = f.particles.iter().fold(Vec3::ZERO, |a, q| a + q.pos);
            (0..200).for_each(|_| p.update(1.0 / 60.0));
            assert!(p.v.is_empty());
            (f.particles.len(), sum)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn never_exceeds_the_limit() {
        let mut p = Particles::default();
        (0..100).for_each(|_| p.burst(Burst::Explosion, Vec3::ZERO, Vec3::Y));
        assert_eq!(p.v.len(), LIMIT);
    }
}
