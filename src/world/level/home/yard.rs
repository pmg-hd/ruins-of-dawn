//! The painters' yard: dummies on springs throw paint at her, and there is plenty to hide behind. Nobody gets hurt.
use super::*;
use glam::Vec3Swizzles;
use crate::{player::Player, world::physics::Physics};

/// Where she starts a round, and as far as it goes.
pub(crate) const EASEL: Vec3 = vec3(-21.7, 0., -27.6);
const YARD: [Vec2; 2] = [vec2(-44.5, -35.8), vec2(-18.6, -19.2)];
const SEATS: [Vec3; 6] = [
    vec3(-36.3, 0., -32.4),
    vec3(-36.9, 0., -27.5),
    vec3(-36.2, 0., -22.8),
    vec3(-40.3, 0., -30.1),
    vec3(-40.5, 0., -25.1),
    vec3(-39.4, 0., -21.4),
];
/// Who comes up in each wave.
const WAVES: [&[usize]; 4] = [&[0, 2, 1], &[1, 3, 5, 2], &[0, 2, 4, 1, 3], &[3, 0, 4, 2, 5, 1]];
/// Seconds between two throws.
const PACE: [f32; 4] = [1.25, 1., 0.8, 0.66];
/// How often one ducks after its throw.
const SHY: [f32; 4] = [0.45, 0.65, 0.75, 0.8];
pub(crate) const DUMMIES: usize = 18;
/// Every splash on her costs this many ticks.
pub(crate) const FINE: u32 = 180;
const FIRST_ID: u32 = 9_000_000;
/// Pistol shots that knock one over, as damage.
const TOUGH: f32 = 44.;
/// Seconds before one that has just come up lets fly.
const AWAKE: f32 = 0.3;
const SHOULDER: Vec3 = vec3(-0.2, 1.21, 0.);
const WINDUP: f32 = 0.62;
const SPEED: f32 = 13.5;
const FALL: f32 = 9.8;
pub(crate) const PAINTS: [Vec3; 5] = [
    vec3(0.95, 0.30, 0.24),
    vec3(1.0, 0.72, 0.16),
    vec3(0.10, 0.62, 0.56),
    vec3(0.50, 0.28, 0.86),
    vec3(0.16, 0.42, 0.90),
];

#[derive(Clone, Copy, Default, PartialEq)]
enum Act {
    /// Folded back behind its bales.
    #[default]
    Down,
    /// Comes up after so many seconds.
    Soon(f32),
    Ready,
    /// Winds up to throw.
    Aim(f32),
    /// Ducks for a moment.
    Duck(f32),
}
#[derive(Clone, Copy, Default)]
struct Dummy {
    act: Act,
    health: f32,
    /// 0 lies on its back, 1 stands. It is on a spring.
    lift: f32,
    rise: f32,
    /// Knocks sideways and backwards.
    sway: Vec2,
    shake: Vec2,
    arm: f32,
    yaw: f32,
    flash: f32,
}
struct Ball {
    pos: Vec3,
    vel: Vec3,
    from: Vec3,
    paint: usize,
}
struct Splat {
    at: Mat4,
    paint: usize,
    kind: usize,
    age: f32,
}
/// Paint on the lens: a place on the screen from -1 to 1, its size, colour and age.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stain {
    pub at: Vec2,
    pub size: f32,
    pub paint: usize,
    pub age: f32,
}
#[derive(Default)]
pub(crate) struct Drill {
    on: bool,
    pub ticks: u32,
    pub down: u8,
    pub hits: u8,
    wave: usize,
    pause: f32,
    throw: f32,
    grace: f32,
    dummies: [Dummy; 6],
    balls: Vec<Ball>,
    splats: Vec<Splat>,
    pub stains: Vec<Stain>,
    seed: u32,
    yaw0: bool,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Kit {
    dummy: usize,
    arm: usize,
    ball: usize,
    splats: [usize; 2],
}
impl Kit {
    fn new(b: &mut Builder) -> Self {
        let mut add = |name: &str| b.model(pieces::model(name));
        Self { dummy: add("dummy"), arm: add("dummy_arm"), ball: add("paint_ball"), splats: ["splat_a", "splat_b"].map(&mut add) }
    }
}

impl Dummy {
    fn rot(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-1.5 * (1. - self.lift) - self.sway.y) * Quat::from_rotation_z(self.sway.x)
    }
    fn up(&self) -> bool {
        self.lift > 0.72 && !matches!(self.act, Act::Down | Act::Soon(_) | Act::Duck(_))
    }
    fn spring(&mut self, dt: f32) {
        let goal = if matches!(self.act, Act::Down | Act::Soon(_) | Act::Duck(_)) { 0. } else { 1. };
        self.rise += ((goal - self.lift) * 150. - self.rise * 11.) * dt;
        self.lift += self.rise * dt;
        if self.lift < 0. {
            (self.lift, self.rise) = (0., self.rise.abs() * 0.3);
        }
        self.shake += (self.sway * -190. - self.shake * 6.5) * dt;
        self.sway += self.shake * dt;
        self.flash = (self.flash - dt * 7.).max(0.);
    }
}

impl Drill {
    pub(crate) fn running(&self) -> bool {
        self.on
    }
    fn dice(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }
    pub(crate) fn start(&mut self) {
        let (dummies, seed) = (self.dummies, self.seed);
        *self = Self { on: true, pause: 1.3, throw: AWAKE, seed: seed + 17, dummies, splats: std::mem::take(&mut self.splats), yaw0: self.yaw0, ..Default::default() };
    }
    pub(crate) fn stop(&mut self) {
        self.on = false;
        for d in &mut self.dummies {
            d.act = Act::Down;
        }
    }
    pub(crate) fn inside(p: Vec3) -> bool {
        p.xz().cmpgt(YARD[0]).all() && p.xz().cmplt(YARD[1]).all()
    }

    pub(crate) fn targets(&self) -> Vec<Target> {
        let up = |(k, d): (usize, &Dummy)| {
            d.up().then(|| Target { id: FIRST_ID + k as u32, pos: SEATS[k] + d.rot() * Y * 1.38, radius: 0.34, hp: d.health / TOUGH, boss: false })
        };
        self.dummies.iter().enumerate().filter_map(up).collect()
    }

    fn strike(&mut self, ev: &mut Vec<Event>) {
        let hits: Vec<_> = ev
            .iter()
            .filter_map(|e| match *e {
                Event::HitEnemy { id, amount, at, dir } if id >= FIRST_ID => Some(((id - FIRST_ID) as usize, amount, at, dir)),
                _ => None,
            })
            .collect();
        for (k, amount, at, dir) in hits {
            let d = &mut self.dummies[k];
            if !d.up() {
                continue;
            }
            let bold = d.health > TOUGH * 0.5;
            d.health -= amount;
            d.flash = 1.;
            let push = Quat::from_rotation_y(-d.yaw) * dir;
            d.shake += vec2(-push.x, -push.z) * (1.2 + amount * 0.07).min(3.4);
            ev.push(Event::Sfx(Sfx::ShotHit, at));
            if d.health <= 0. {
                d.act = Act::Down;
                d.rise = -7.;
                self.down += 1;
                ev.extend([Event::Sfx(Sfx::Bell, at), Event::Burst(Burst::Straw, at, dir + Y * 0.8)]);
            } else if bold && d.health <= TOUGH * 0.5 && self.wave > 0 {
                // Half done for, it takes cover too.
                d.act = Act::Duck(1.1);
            }
        }
    }

    /// Returns true when the last one has gone down.
    pub(crate) fn update(&mut self, dt: f32, p: &Player, ph: &Physics, ev: &mut Vec<Event>) -> bool {
        if !self.yaw0 {
            self.yaw0 = true;
            for d in &mut self.dummies {
                d.yaw = FRAC_PI_2;
            }
        }
        self.strike(ev);
        self.grace = (self.grace - dt).max(0.);
        for s in &mut self.stains {
            s.age += dt;
        }
        self.stains.retain(|s| s.age < Stain::LIFE);
        for s in &mut self.splats {
            s.age += dt;
        }
        for (k, d) in self.dummies.iter_mut().enumerate() {
            d.spring(dt);
            let to = p.pos - SEATS[k];
            let turn = (to.x.atan2(to.z) - d.yaw + PI).rem_euclid(TAU) - PI;
            d.yaw += turn * (dt * 5.).min(1.) * d.lift.clamp(0., 1.);
            let goal = match d.act {
                Act::Aim(t) => -2.5 * (1. - (t / WINDUP)).clamp(0., 1.).powf(0.6) - 0.2,
                _ => 0.35,
            };
            // Back slowly, and over the top like a whip.
            let pace = if matches!(d.act, Act::Aim(_)) { 14. } else { 24. };
            d.arm += (goal - d.arm) * (dt * pace).min(1.);
        }
        self.fly(dt, p, ph, ev);
        if !self.on {
            return false;
        }
        self.ticks += 1;
        if self.pause > 0. {
            self.pause -= dt;
            if self.pause <= 0. {
                for (j, &k) in WAVES[self.wave].iter().enumerate() {
                    self.dummies[k].act = Act::Soon(0.05 + 0.42 * j as f32);
                    self.dummies[k].health = TOUGH;
                }
            }
            return false;
        }
        for k in 0..self.dummies.len() {
            let at = SEATS[k] + Y;
            let next = match self.dummies[k].act {
                Act::Soon(t) | Act::Duck(t) if t <= dt => {
                    ev.push(Event::Sfx(Sfx::Spring, at));
                    Act::Ready
                }
                Act::Soon(t) => Act::Soon(t - dt),
                Act::Duck(t) => Act::Duck(t - dt),
                Act::Aim(t) if t <= dt => {
                    self.launch(k, p, ph, ev);
                    if self.dice() < SHY[self.wave] { Act::Duck(0.8 + self.dice()) } else { Act::Ready }
                }
                Act::Aim(t) => Act::Aim(t - dt),
                a => a,
            };
            self.dummies[k].act = next;
        }
        self.throw -= dt;
        if self.throw <= 0. {
            let ready: Vec<_> = (0..self.dummies.len()).filter(|k| self.dummies[*k].act == Act::Ready && self.dummies[*k].lift > 0.9).collect();
            if !ready.is_empty() {
                let k = ready[(self.dice() * ready.len() as f32) as usize % ready.len()];
                self.dummies[k].act = Act::Aim(WINDUP);
                self.throw = PACE[self.wave] * (0.8 + 0.4 * self.dice());
            } else {
                self.throw = 0.;
            }
        }
        if self.dummies.iter().all(|d| d.act == Act::Down) {
            self.wave += 1;
            (self.pause, self.throw) = (1.5, AWAKE);
            if self.wave == WAVES.len() {
                self.on = false;
                return true;
            }
        }
        false
    }

    fn launch(&mut self, k: usize, p: &Player, _ph: &Physics, ev: &mut Vec<Event>) {
        let from = SEATS[k] + self.dummies[k].rot() * vec3(-0.25, 1.95, 0.3);
        let to = p.pos + Y * if p.crouching { 0.75 } else { 1.15 };
        let t = (to - from).with_y(0.).length() / SPEED;
        // It leads her a little: whoever keeps moving and changes direction is hard to hit.
        let miss = vec3(self.dice() - 0.5, (self.dice() - 0.5) * 0.5, self.dice() - 0.5) * 0.7;
        let d = to + p.vel.with_y(0.) * t * 0.7 + miss - from;
        let vel = d / t.max(0.1) + Y * 0.5 * FALL * t;
        let paint = (self.dice() * PAINTS.len() as f32) as usize % PAINTS.len();
        self.balls.push(Ball { pos: from, vel, from, paint });
        ev.push(Event::Sfx(Sfx::MeleeSwing, from));
    }

    fn fly(&mut self, dt: f32, p: &Player, ph: &Physics, ev: &mut Vec<Event>) {
        let tall = if p.crouching { 0.95 } else { 1.55 };
        let mut balls = std::mem::take(&mut self.balls);
        balls.retain_mut(|b| {
            b.vel.y -= FALL * dt;
            let step = b.vel * dt;
            let heart = vec3(p.pos.x, b.pos.y.clamp(p.pos.y + 0.25, p.pos.y + tall), p.pos.z);
            if heart.distance(b.pos) < 0.42 && p.invulnerable <= 0. && self.grace <= 0. && !p.shielded(b.from) {
                self.grace = 0.55;
                self.hits = self.hits.saturating_add(u8::from(self.on));
                let n = if self.stains.len() > 5 { 1 } else { 3 };
                for j in 0..n {
                    let size = if j == 0 { 1. } else { 0.4 + 0.3 * self.dice() };
                    let at = vec2(self.dice() * 1.5 - 0.75, self.dice() * 1.1 - 0.6);
                    self.stains.push(Stain { at, size, paint: b.paint, age: 0. });
                }
                ev.extend([
                    Event::Sfx(Sfx::Splat, b.pos),
                    Event::Burst(Burst::Paint(b.paint as u8), b.pos, -b.vel.normalize() + Y * 0.4),
                    Event::Rumble(0.38, 0.13),
                    Event::Shake(0.16),
                ]);
                return false;
            }
            if let Some(hit) = ph.ray(b.pos, step, step.length() + 0.05) {
                let n = hit.normal;
                let turn = Quat::from_rotation_arc(Z, n) * Quat::from_rotation_z(self.dice() * TAU);
                let mut size = 0.24 + 0.16 * self.dice();
                // Near an edge only a smaller one fits: none of it may hang in the air.
                let rests = |size: f32| {
                    [X, -X, Y, -Y].into_iter().all(|d| ph.ray(hit.point + turn * d * size * 0.85 + n * 0.1, -n, 0.16).is_some())
                };
                while size > 0.12 && !rests(size) {
                    size *= 0.7;
                }
                let kind = usize::from(self.dice() > 0.5);
                if self.splats.len() >= 36 {
                    self.splats.remove(0);
                }
                let at = Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, hit.point + n * 0.004);
                if size > 0.12 {
                    self.splats.push(Splat { at, paint: b.paint, kind, age: 0. });
                }
                ev.extend([Event::Sfx(Sfx::Splat, hit.point), Event::Burst(Burst::Paint(b.paint as u8), hit.point, n)]);
                return false;
            }
            b.pos += step;
            b.pos.y > -6.
        });
        self.balls = balls;
    }

    pub(super) fn draw(&self, kit: &Kit, show: &mut impl FnMut(usize, Mat4, Vec4)) {
        for (k, d) in self.dummies.iter().enumerate() {
            let d = if self.yaw0 { *d } else { Dummy { yaw: FRAC_PI_2, ..*d } };
            let at = Mat4::from_rotation_translation(d.rot(), SEATS[k]);
            let glow = Vec4::splat(1. + 0.6 * d.flash).with_w(1.);
            show(kit.dummy, at, glow);
            show(kit.arm, at * Mat4::from_rotation_translation(Quat::from_rotation_x(d.arm), SHOULDER), glow);
        }
        let tone = |k: usize| PAINTS[k].extend(1.);
        for b in &self.balls {
            let turn = Quat::from_rotation_arc(Z, b.vel.normalize());
            show(kit.ball, Mat4::from_scale_rotation_translation(vec3(1., 1., 1.35), turn, b.pos), tone(b.paint));
        }
        for s in &self.splats {
            let grow = 1. - 0.75 * (-s.age * 26.).exp();
            show(kit.splats[s.kind], s.at * Mat4::from_scale(vec3(grow, grow, 1.)), tone(s.paint));
        }
    }
}
impl Stain {
    pub const LIFE: f32 = 3.4;
}

pub(super) fn build(b: &mut Builder) -> Kit {
    let across = FRAC_PI_2;
    // Her side: low, high, low again, and a second line to run to.
    let crate_half = vec3(0.75, 0.515, 0.35);
    for (x, z, turn) in [(-25.7, -30.1, 0.), (-32.9, -25.3, 0.05)] {
        pieces::solid(b, "crate", vec3(x, 0., z), across + turn, crate_half);
    }
    pieces::place(b, "pots", vec3(-25.7, 1.03, -30.15), across + 0.2);
    for (x, z, turn) in [(-25.9, -24.9, -0.06), (-33.2, -30.2, 0.08)] {
        let at = vec3(x, 0., z);
        pieces::solid(b, "bale", at, across + turn, vec3(0.64, 0.3, 0.31));
        pieces::solid(b, "bale", at + vec3(0.02, 0.585, 0.05), across + turn - 0.05, vec3(0.64, 0.3, 0.31));
        pieces::solid(b, "bale", at + vec3(0.1, 0., 1.33), across + turn + 0.04, vec3(0.64, 0.3, 0.31));
    }
    for (x, z) in [(-29.3, -31.1), (-29.6, -22.9)] {
        let at = vec3(x, 0., z);
        pieces::place(b, "screen", at, across);
        b.hull_at(Frame3::yaw(at + Y * 1.16, across), vec3(0.85, 1.16, 0.075), Surface::Wood);
    }
    for (x, z) in [(-29.3, -28.15), (-29.42, -27.45), (-22.9, -21.1)] {
        let at = vec3(x, 0., z);
        pieces::place(b, "keg", at, x * 3.1 + z);
        round(b, at, 0.325, 1.03, Surface::Wood);
    }
    // Theirs: a bale or two to fold down behind.
    for (k, q) in SEATS.into_iter().enumerate() {
        for s in [-0.66, 0.66] {
            let turn = 0.05 * ((k as f32 * 2.3 + s).sin());
            pieces::solid(b, "bale", q + vec3(1.02, 0., s), across + turn, vec3(0.64, 0.3, 0.31));
        }
        b.hull_at(Frame3::at(q + Y * 0.05), vec3(0.24, 0.05, 0.24), Surface::Wood);
    }
    // A post with a bell, and paint for the next round.
    gym::bell(b, EASEL);
    pieces::solid(b, "crate", EASEL + vec3(1.6, 0., 0.5), 1.3, crate_half);
    pieces::place(b, "pots", EASEL + vec3(1.6, 1.03, 0.5), 0.5);
    Kit::new(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_has_as_many_dummies_as_it_says() {
        assert_eq!(WAVES.iter().map(|w| w.len()).sum::<usize>(), DUMMIES);
        assert!(SEATS.iter().all(|s| Drill::inside(*s)) && Drill::inside(EASEL));
    }
}
