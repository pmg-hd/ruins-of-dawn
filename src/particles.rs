//! CPU particles with deterministic randomness. Every `Burst` is a list of emitters, so effects are tuned as data.
use crate::types::*;
use std::f32::consts::TAU;

const LIMIT: usize = 600;
/// Half height of a round sprite on the screen, where 1 reaches from the bottom to the top. Smoke fades out between these two, so that
/// it never hides the fight, and glows stop growing. Every layer that covers the screen costs as much as drawing the sky again.
const SMOKE_VIEW: std::ops::Range<f32> = 0.3..0.65;
const GLOW_VIEW: f32 = 0.5;
/// Metres from the camera in which the segments of a circle fade: up close it would be a wall of light with corners.
const HOOP_VIEW: std::ops::Range<f32> = 0.8..2.2;

/// How an emitter gives direction to its particles.
#[derive(Clone, Copy, Debug)]
enum Spread {
    /// All around, plus the direction of the burst.
    Ball,
    /// Cone of that half width around the direction of the burst.
    Cone(f32),
    /// Flat ring on the ground.
    Ground,
    /// The particles are the segments of one thin circle around the direction of the burst, or level with the ground.
    Hoop,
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
/// Thin circle that widens from `radius` at `speed` and settles.
const fn hoop(count: u32, color: Vec4, width: f32, radius: f32, speed: f32, life: f32) -> Emitter {
    Emitter { sprite: Sprite::Beam, count, from: color, to: fade(color, 0.0), size: width, speed, life, drag: 5.0, spread: Spread::Hoop, radius, ..BASE }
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
const SPLASH: &[Emitter] = &[
    Emitter { additive: false, ..hoop(14, fade(PALE, 0.62), 0.014, 0.067, 1.82, 0.48) },
    Emitter { spread: Spread::Cone(0.92), additive: false, radius: 0.052, gravity: 9.81, streak: 0.021,
        ..streaks(9, fade(PALE, 0.85), fade(PALE, 0.0), 2.2, 0.38) },
];
const DRIP: &[Emitter] = &[Emitter {
    spread: Spread::Cone(0.25), additive: false, gravity: 9.81, drag: 0.45, streak: 0.013, size: 0.016,
    ..streaks(1, fade(PALE, 0.92), fade(AETHER, 0.18), 1.0, 0.46)
}];
const MUZZLE: &[Emitter] = &[flash(AETHER, 0.22, 0.07), Emitter { spread: Spread::Cone(0.35), gravity: 0.0, ..streaks(6, PALE, AETHER, 6.0, 0.13) }];
const IMPACT: &[Emitter] = &[
    flash(PALE, 0.26, 0.09),
    ring(fade(AETHER, 0.7), 0.08, 4.5, 0.16),
    Emitter { spread: Spread::Cone(0.9), ..streaks(10, PALE, AETHER, 6.5, 0.32) },
    Emitter { spread: Spread::Cone(0.6), ..smoke(3, fade(SAND, 0.35), 0.08, 3.0, 1.2, 0.45) },
];
// Sharp and small: what the blow does to the body has to be seen behind it.
const SLASH: &[Emitter] = &[
    stars(1, PALE, fade(PALE, 0.0), 0.46, 0.0, 0.11),
    flash(fade(PALE, 0.7), 0.12, 0.05),
    ring(fade(PALE, 0.55), 0.10, 4.0, 0.16),
    Emitter { spread: Spread::Cone(0.7), gravity: 2.0, streak: 0.06, size: 0.03, ..streaks(12, PALE, AETHER, 9.0, 0.24) },
    stars(4, PALE, AETHER, 0.11, 3.0, 0.32),
];
const MAGIC: &[Emitter] = &[
    flash(fade(AETHER, 0.35), 0.18, 0.08),
    hoop(20, fade(PALE, 0.95), 0.03, 0.2, 4.5, 0.28),
    Emitter { gravity: -1.2, radius: 0.7, ..stars(6, PALE, fade(AETHER, 0.6), 0.07, 2.6, 0.5) },
];
const EXPLOSION: &[Emitter] = &[
    flash(vec4(1.0, 0.93, 0.78, 1.0), 1.1, 0.11),
    hoop(40, vec4(1.0, 0.9, 0.7, 0.9), 0.06, 0.5, 12.0, 0.36),
    Emitter { radius: 0.45, ..smoke(8, vec4(0.80, 0.74, 0.66, 0.8), 0.40, 2.3, 4.6, 0.95) },
    Emitter { spread: Spread::Ground, radius: 0.5, ..smoke(8, vec4(0.88, 0.82, 0.70, 0.6), 0.32, 2.6, 6.0, 0.85) },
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

const STRAW: &[Emitter] = &[
    Emitter { sprite: Sprite::Leaf, count: 16, additive: false, from: vec4(0.95, 0.78, 0.40, 1.0), to: vec4(0.86, 0.66, 0.32, 0.9), size: 0.05, speed: 2.6, life: 1.5,
        gravity: 3.2, drag: 1.6, radius: 0.2, sway: 1.1, ..BASE },
];
const GLINT: &[Emitter] = &[Emitter { gravity: 0.15, ..stars(1, vec4(1.0, 0.97, 0.82, 0.9), fade(GOLD, 0.5), 0.075, 0.12, 1.3) }];
/// What clay leaves in the air, and a few crumbs.
const SHARDS: &[Emitter] = &[
    Emitter { radius: 0.16, ..smoke(7, vec4(0.84, 0.66, 0.52, 0.55), 0.15, 2.7, 1.3, 0.8) },
    Emitter { count: 12, additive: false, from: vec4(0.80, 0.50, 0.34, 1.0), to: vec4(0.72, 0.46, 0.33, 0.9), size: 0.022, speed: 3.1, life: 0.7, gravity: 9.0, drag: 0.7, radius: 0.16, ..BASE },
];
const CHIPS: &[Emitter] = &[
    Emitter { radius: 0.2, ..smoke(5, vec4(0.82, 0.74, 0.60, 0.42), 0.16, 2.6, 1.2, 0.7) },
    Emitter { sprite: Sprite::Leaf, count: 14, additive: false, from: vec4(0.78, 0.58, 0.36, 1.0), to: vec4(0.66, 0.48, 0.30, 0.9), size: 0.035, speed: 3.0, life: 0.9,
        gravity: 6.5, drag: 1.1, radius: 0.2, sway: 0.5, ..BASE },
];
/// Bolts that pop out of their holes, and the sparks of the metal around them.
const RIVETS: &[Emitter] = &[
    // Short: what flies off has to be seen, and time nearly stands still.
    flash(vec4(1.0, 0.95, 0.80, 0.9), 0.7, 0.04),
    hoop(40, vec4(1.0, 0.9, 0.7, 0.9), 0.05, 0.4, 11.0, 0.30),
    Emitter { radius: 0.35, ..smoke(6, vec4(0.80, 0.74, 0.66, 0.55), 0.28, 2.0, 3.4, 0.8) },
    Emitter { spread: Spread::Cone(0.9), count: 11, additive: false, from: vec4(0.96, 0.76, 0.38, 1.0), to: vec4(0.62, 0.44, 0.24, 1.0), size: 0.042, speed: 7.5, life: 1.05, gravity: 13.0,
        drag: 0.4, radius: 0.35, ..BASE },
    Emitter { spread: Spread::Cone(0.75), size: 0.034, gravity: 9.0, streak: 0.06, radius: 0.25, ..streaks(20, vec4(1.0, 0.97, 0.82, 1.0), vec4(1.0, 0.60, 0.25, 1.0), 11.0, 0.55) },
];
const STEAM: &[Emitter] = &[Emitter { spread: Spread::Cone(0.28), radius: 0.06, ..smoke(3, vec4(0.96, 0.97, 1.0, 0.42), 0.11, 3.4, 2.8, 0.65) }];
const fn paint(r: f32, g: f32, b: f32) -> Emitter {
    Emitter { count: 14, additive: false, from: vec4(r, g, b, 1.0), to: vec4(r, g, b, 0.9), size: 0.035, speed: 3.0, life: 0.65, gravity: 9.0, drag: 0.8, radius: 0.06, ..BASE }
}
/// In the order of `PAINTS`.
const DROPS: [&[Emitter]; 5] =
    [&[paint(0.95, 0.30, 0.24)], &[paint(1.0, 0.72, 0.16)], &[paint(0.10, 0.62, 0.56)], &[paint(0.50, 0.28, 0.86)], &[paint(0.16, 0.42, 0.90)]];

fn emitters(b: Burst) -> &'static [Emitter] {
    match b {
        Burst::Dust => DUST,
        Burst::Splash => SPLASH,
        Burst::Drip => DRIP,
        Burst::Muzzle => MUZZLE,
        Burst::Impact => IMPACT,
        Burst::Slash => SLASH,
        Burst::Magic => MAGIC,
        Burst::Explosion => EXPLOSION,
        Burst::Leaves => LEAVES,
        Burst::Heal => HEAL,
        Burst::Sparkle => SPARKLE,
        Burst::Straw => STRAW,
        Burst::Paint(k) => DROPS[k as usize % DROPS.len()],
        Burst::Glint => GLINT,
        Burst::Shards => SHARDS,
        Burst::Chips => CHIPS,
        Burst::Rivets => RIVETS,
        Burst::Steam => STEAM,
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
    /// Direction along the circle for the segments of a hoop.
    arc: Vec3,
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
        let stretch = if self.arc != Vec3::ZERO {
            let radius = e.radius + e.speed * (1.0 - (-e.drag * self.age).exp()) / e.drag;
            self.arc * (radius * TAU / e.count as f32 * 1.1)
        } else {
            self.vel * e.streak
        };
        let pos = if self.arc != Vec3::ZERO { self.pos - stretch * 0.5 } else { self.pos };
        Particle { pos, size: size * twinkle, rot: self.rot, color, sprite: e.sprite, additive: e.additive, stretch }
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
            for k in 0..e.count {
                if self.v.len() >= LIMIT {
                    return;
                }
                let m = if matches!(e.spread, Spread::Hoop) { segment(e, k, at, d) } else { self.born(e, at, d) };
                self.v.push(m);
            }
        }
    }

    fn born(&mut self, e: &'static Emitter, at: Vec3, d: Vec3) -> Mote {
        let k = 0.45 + 0.55 * self.rnd();
        let ball = self.dir();
        let push = match e.spread {
            Spread::Ball | Spread::Hoop => ball + d * 0.9,
            Spread::Cone(w) if d.length() > 0.05 => (d.normalize() + ball * w).normalize_or(d) * d.length().max(0.6),
            Spread::Cone(_) => ball,
            Spread::Ground => vec3(ball.x, 0.12 + 0.2 * ball.y.abs(), ball.z).normalize_or(Vec3::Y) + vec3(d.x, d.y * 0.25, d.z) * 0.6,
        };
        let single = e.count == 1;
        Mote {
            e, pos: at + self.dir() * e.radius * self.rnd(), vel: push * e.speed * k, rot: if single { 0.0 } else { self.rnd() * TAU },
            spin: (self.rnd() - 0.5) * 5.0, scale: if single { 1.0 } else { 0.6 + 0.6 * self.rnd() }, age: 0.0,
            life: if single { e.life } else { e.life * (0.6 + 0.5 * self.rnd()) }, phase: self.rnd() * TAU, arc: Vec3::ZERO,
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

    /// Call it last: it also keeps what other systems drew out of the face of the camera.
    pub fn draw(&self, f: &mut Frame) {
        let eye = f.camera.eye;
        f.particles.extend(self.v.iter().map(|m| {
            let mut p = m.view();
            if m.arc != Vec3::ZERO {
                p.color.w *= rise(HOOP_VIEW, m.pos.distance(eye));
            }
            p
        }));
        clear_the_view(f);
    }
}

/// Segment `k` of a hoop.
fn segment(e: &'static Emitter, k: u32, at: Vec3, d: Vec3) -> Mote {
    let axis = d.normalize_or(Vec3::Y);
    let side = axis.any_orthonormal_vector();
    let (sin, cos) = (k as f32 * TAU / e.count as f32).sin_cos();
    let out = side * cos + axis.cross(side) * sin;
    Mote { e, pos: at + out * e.radius, vel: out * e.speed, rot: 0.0, spin: 0.0, scale: 1.0, age: 0.0, life: e.life, phase: 0.0, arc: axis.cross(out) }
}

/// 0 at the start of the range to 1 at its end.
fn rise(range: std::ops::Range<f32>, x: f32) -> f32 {
    ((x - range.start) / (range.end - range.start)).clamp(0.0, 1.0)
}

fn clear_the_view(f: &mut Frame) {
    let (eye, lens) = (f.camera.eye, (f.camera.fov_y * 0.5).tan());
    f.particles.retain_mut(|p| {
        let height = p.size / (p.pos.distance(eye) * lens).max(1e-3);
        if p.sprite == Sprite::Smoke {
            // Smaller too: a pale layer costs as much as a dense one.
            let left = 1.0 - rise(SMOKE_VIEW, height);
            p.color.w *= left;
            p.size *= left;
        } else if p.stretch == Vec3::ZERO {
            p.size *= (GLOW_VIEW / height.max(1e-3)).min(1.0);
        }
        p.color.w > 0.004
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Burst; 15] = [Burst::Dust, Burst::Splash, Burst::Drip, Burst::Muzzle, Burst::Impact, Burst::Slash, Burst::Magic, Burst::Explosion, Burst::Leaves, Burst::Heal, Burst::Sparkle, Burst::Shards, Burst::Chips, Burst::Rivets, Burst::Steam];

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

    /// Round sprites on top of each other, right in front of the camera, are what makes a frame expensive.
    #[test]
    fn no_burst_covers_the_view() {
        for (b, away) in ALL.into_iter().flat_map(|b| [0.6, 2.0, 5.0].map(|away| (b, away))) {
            let mut p = Particles::default();
            p.burst(b, Vec3::ZERO, Vec3::Y);
            for _ in 0..90 {
                p.update(1.0 / 60.0);
                let mut f = Frame { camera: Camera { eye: Vec3::Z * away, target: Vec3::ZERO, ..Default::default() }, ..Default::default() };
                p.draw(&mut f);
                let height = |q: &Particle| q.size / (q.pos.distance(f.camera.eye) * (f.camera.fov_y * 0.5).tan());
                let tall: Vec<f32> = f.particles.iter().filter(|q| q.stretch == Vec3::ZERO).map(height).collect();
                let screens = tall.iter().map(|h| h * h).sum::<f32>() * 9.0 / 16.0;
                assert!(tall.iter().all(|h| *h <= GLOW_VIEW + 1e-3) && screens < 2.5, "{b:?} at {away} m: {screens:.1} screens");
            }
        }
    }
}
