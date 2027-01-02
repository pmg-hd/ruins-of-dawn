//! Wind that wanders, and weather that comes and goes with it.
//!
//! Nothing here pushes Kaia: `World::gale` does that, where a level asks for it. This is the air that everybody sees in her hair, in the
//! grass and in the rain. All of it follows from the time of the level, so a replay meets the same gusts and the same showers.
use super::{physics::Physics, terrain::smooth};
use crate::{chapter::Chapter, types::*};
use glam::Vec3Swizzles;

/// What the sky of a level tends to do. The table is part of the level design: see docs/campaign/Pillars.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Climate {
    Clear,
    /// Fair hours with fronts that bring a short drizzle and leave.
    Showers,
}

pub fn climate(chapter: Chapter) -> Climate {
    match chapter {
        Chapter::Orrery => Climate::Showers,
        _ => Climate::Clear,
    }
}

/// Colour of the leaves in the air of a level, and how many there are.
fn litter(chapter: Chapter) -> Vec4 {
    match chapter {
        Chapter::Orrery => vec4(0.98, 0.72, 0.42, 1.0),
        _ => Vec4::ZERO,
    }
}

/// State of the sky. Every part runs from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub cloud: f32,
    pub rain: f32,
    pub snow: f32,
    /// How much stronger than a breeze the wind blows.
    pub storm: f32,
}
impl Sky {
    pub const STORM: Self = Self { cloud: 0.94, rain: 0.85, snow: 0.0, storm: 1.0 };
    pub fn blend(self, to: Self, k: f32) -> Self {
        let s = |a: f32, b: f32| a + (b - a) * k;
        Self { cloud: s(self.cloud, to.cloud), rain: s(self.rain, to.rain), snow: s(self.snow, to.snow), storm: s(self.storm, to.storm) }
    }
}

/// Smooth random curve through one value per unit of `x`.
pub(super) fn drift(x: f32, salt: i32) -> f32 {
    let i = x.floor();
    let at = |k: i32| super::terrain::hash(i as i32 + k, salt, 977) * 2.0 - 1.0;
    let t = x - i;
    at(0) + (at(1) - at(0)) * t * t * (3.0 - 2.0 * t)
}

/// Seconds from one front to the next.
const FRONT: f32 = 168.0;

pub fn forecast(climate: Climate, time: f32) -> Sky {
    match climate {
        Climate::Clear => Sky { cloud: 0.06 + 0.06 * drift(time / 60.0, 3), ..Default::default() },
        Climate::Showers => {
            // The first one waits until she has seen the place in the sun.
            let (n, t) = ((time / FRONT).floor() as i32, time.rem_euclid(FRONT));
            let (late, long) = (78.0 + 26.0 * super::terrain::hash(n, 5, 41), 30.0 + 18.0 * super::terrain::hash(n, 6, 41));
            let cloud = smooth(late - 30.0, late + 4.0, t) * smooth(late + long + 26.0, late + long - 6.0, t);
            let rain = smooth(late, late + 9.0, t) * smooth(late + long, late + long - 12.0, t);
            Sky { cloud: 0.1 + 0.56 * cloud, rain: 0.42 * rain, snow: 0.0, storm: 0.25 * cloud }
        }
    }
}

/// Where the wind comes from on average, as a heading it blows to. Each level has its own.
fn prevailing(chapter: Chapter) -> f32 {
    match chapter {
        Chapter::Orrery => 0.95,
        _ => 1.18,
    }
}

/// The breeze at a place: it veers slowly, freshens and dies down, and its gusts travel across the land in the direction they blow.
pub fn breeze(chapter: Chapter, p: Vec3, time: f32, storm: f32) -> Vec3 {
    let veer = 0.62 * drift(time / 47.0, 11) + 0.3 * drift(time / 17.0, 12);
    let dir = yaw_dir(prevailing(chapter) + veer);
    // Calm spells happen, but never in a storm.
    let steady = (1.15 + 0.75 * drift(time / 23.0, 13)).max(0.25) * (1.0 + 1.6 * storm);
    let along = p.dot(dir) / 24.0 - time * (0.17 + 0.1 * storm);
    let gust = smooth(-0.05, 0.75, drift(along, 14)) * (1.5 + 2.6 * storm);
    // A gust does not blow from quite the same side.
    let side = 0.38 * drift(along * 1.7, 15);
    Quat::from_rotation_y(side * (gust * 0.6).min(1.0)) * dir * (steady + gust)
}

/// What falls on the land around the camera: for each cell of a grid, the height where a drop would land.
#[derive(Clone, Debug, Default)]
pub struct Roofs {
    cells: Vec<(i32, i32, f32)>,
}
impl Roofs {
    pub const SIDE: i32 = 24;
    pub const CELL: f32 = 1.5;
    fn key(p: Vec3) -> (i32, i32) {
        ((p.x / Self::CELL).floor() as i32, (p.z / Self::CELL).floor() as i32)
    }
    fn slot(i: i32, j: i32) -> usize {
        (j.rem_euclid(Self::SIDE) * Self::SIDE + i.rem_euclid(Self::SIDE)) as usize
    }
    /// Height of the topmost thing at a place. `None`: too far away, or not looked at yet.
    pub fn top(&self, p: Vec3) -> Option<f32> {
        let (i, j) = Self::key(p);
        self.cells.get(Self::slot(i, j)).filter(|c| (c.0, c.1) == (i, j)).map(|c| c.2)
    }
    /// Looks again at a few cells in every step.
    fn survey(&mut self, around: Vec3, turn: u32, ph: &Physics) {
        const EACH: u32 = 12;
        if self.cells.is_empty() {
            self.cells = vec![(i32::MAX, 0, 0.0); (Self::SIDE * Self::SIDE) as usize];
        }
        let (ci, cj) = Self::key(around);
        for k in 0..EACH {
            // A stride without a common factor visits every cell before any of them again.
            let n = ((turn * EACH + k).wrapping_mul(97) % (Self::SIDE * Self::SIDE) as u32) as i32;
            let (i, j) = (ci - Self::SIDE / 2 + n % Self::SIDE, cj - Self::SIDE / 2 + n / Self::SIDE);
            let from = vec3((i as f32 + 0.5) * Self::CELL, around.y + 24.0, (j as f32 + 0.5) * Self::CELL);
            let top = ph.ray(from, Vec3::NEG_Y, 60.0).map_or(-1e4, |h| h.point.y);
            self.cells[Self::slot(i, j)] = (i, j, top);
        }
    }
}

/// What the renderer needs to know about the air.
#[derive(Clone, Debug, Default)]
pub struct Air {
    /// Metres per second.
    pub wind: Vec3,
    /// Way the falling drops have been carried so far.
    pub drift: Vec2,
    /// Seconds of the level it belongs to.
    pub time: f32,
    /// Colour of the leaves that the gusts carry, and how many.
    pub litter: Vec4,
    pub sky: Sky,
    /// 0..1: water on the ground.
    pub wet: f32,
    /// 0..1: rainbow opposite the sun.
    pub bow: f32,
    /// 0..1: light of a distant stroke of lightning.
    pub flash: f32,
    pub roofs: Roofs,
}

#[derive(Default)]
pub struct Weather {
    pub air: Air,
    /// 0..1: how much of the wind reaches her behind walls.
    lee: f32,
    /// 0..1: darkness of something else than clouds, which takes the light away for a while.
    pub gloom: f32,
    dark: f32,
    /// Water that the rain has left on her so far.
    pub soak: f32,
    turn: u32,
    started: bool,
}

impl Weather {
    /// `local`: what the level wants at this place instead of the forecast, and how much of it.
    pub fn tick(&mut self, dt: f32, chapter: Chapter, player: Vec3, time: f32, indoor: f32, local: Option<(Sky, f32)>, ph: &Physics) {
        let mut goal = forecast(climate(chapter), time);
        if let Some((sky, k)) = local {
            goal = goal.blend(sky, k);
        }
        let k = if self.started { 1.0 - (-dt * 0.4).exp() } else { 1.0 };
        self.started = true;
        let a = &mut self.air;
        a.sky = a.sky.blend(goal, k);
        self.turn = self.turn.wrapping_add(1);
        self.dark += (self.gloom - self.dark) * (1.0 - (-dt * 1.3).exp());

        // Walls upwind of her take the force out of it.
        let free = breeze(chapter, player, time, a.sky.storm);
        let upwind = -free.normalize_or(Vec3::X);
        if self.turn % 6 == 0 {
            let chest = player + Vec3::Y * 1.1;
            let open = [upwind, Quat::from_rotation_y(0.5) * upwind, Quat::from_rotation_y(-0.5) * upwind]
                .into_iter()
                .filter(|d| ph.ray(chest, *d, 6.0).is_none())
                .count() as f32 / 3.0;
            self.lee += (open - self.lee) * 0.12;
        }
        a.wind = free * (0.3 + 0.7 * self.lee) * (0.16 + 0.84 * (1.0 - indoor));
        a.drift += a.wind.xz() * dt;
        a.time = time;
        a.litter = litter(chapter);

        let falls = a.sky.rain.max(a.sky.snow);
        if falls > 0.005 || a.wet > 0.0 {
            a.roofs.survey(player, self.turn, ph);
        }
        let speed = if a.sky.rain * 1.25 > a.wet { 1.0 / 11.0 } else { 1.0 / 38.0 };
        a.wet += ((a.sky.rain * 1.9).min(1.0) - a.wet).clamp(-dt * speed, dt * speed);
        // The sun has to come through while the drops are still in the air.
        let clears = smooth(0.06, 0.2, a.wet) * smooth(0.62, 0.34, a.sky.cloud);
        a.bow += (clears - a.bow) * (1.0 - (-dt * 0.35).exp());

        let stroke = (time / 7.0).floor() as i32;
        let since = time.rem_euclid(7.0) - 3.0 * super::terrain::hash(stroke, 8, 55);
        let strikes = super::terrain::hash(stroke, 9, 55) < 0.55 && since > 0.0;
        // Two soft pulses, far below what flickers.
        let pulse = (-since * 5.0).exp() + 0.6 * (-(since - 0.34).max(0.0) * 4.0).exp() * smooth(0.28, 0.36, since);
        a.flash = if strikes { pulse * smooth(0.6, 0.95, a.sky.storm) * 0.4 } else { 0.0 };

        let under = a.roofs.top(player).is_some_and(|y| y > player.y + 0.9) || indoor > 0.4;
        let goal = if under { 0.0 } else { (a.sky.rain * 1.4).min(0.86) };
        self.soak = if goal > self.soak { (self.soak + dt * 0.045 * (0.3 + a.sky.rain)).min(goal) } else { (self.soak - dt * 0.35).max(0.0) };
    }

    /// Dims the light of the level. Halls without sky keep theirs.
    pub fn paint(&self, env: &mut Environment) {
        let (sky, open) = (self.air.sky, 1.0 - env.indoor.clamp(0.0, 1.0));
        let (cloud, falls) = (smooth(0.08, 1.0, sky.cloud) * open, sky.rain.max(sky.snow) * open);
        let grey = |c: Vec3, tone: Vec3, k: f32| {
            let l = c.dot(vec3(0.3, 0.5, 0.2));
            c.lerp(tone * l, k)
        };
        env.sun_color *= 1.0 - 0.66 * cloud;
        env.ambient = grey(env.ambient, vec3(0.9, 0.99, 1.13), 0.55 * cloud) * (1.0 - 0.13 * cloud + 0.9 * self.air.flash * open);
        env.sky_top = grey(env.sky_top, vec3(1.0, 1.12, 1.3), 0.72 * cloud);
        env.sky_horizon = grey(env.sky_horizon, vec3(0.76, 0.84, 0.94), 0.78 * cloud);
        env.fog_color = grey(env.fog_color, vec3(0.78, 0.86, 0.95), 0.7 * cloud);
        env.fog_density *= 1.0 + 0.5 * cloud + 1.1 * falls;
        // Night blue rather than black, and lightning shows everything for a moment.
        let left = 1.0 - self.dark * open * (1.0 - self.air.flash);
        let night = |c: Vec3| c * (left * vec3(0.9, 0.96, 1.0)).lerp(Vec3::ONE, left);
        env.sun_color *= left * left;
        (env.ambient, env.sky_top, env.sky_horizon, env.fog_color) = (night(env.ambient) * (0.45 + 0.55 * left), night(env.sky_top), night(env.sky_horizon), night(env.fog_color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_veers_and_never_jumps() {
        let p = vec3(104.0, 70.0, 150.0);
        let mut last = breeze(Chapter::Orrery, p, 0.0, 0.0);
        let (mut lo, mut hi, mut calm, mut fresh) = (f32::MAX, f32::MIN, f32::MAX, 0.0f32);
        for k in 1..60 * 600 {
            let w = breeze(Chapter::Orrery, p, k as f32 / 60.0, 0.0);
            assert!(w.distance(last) < 0.25, "jumps by {} after {k} steps", w.distance(last));
            let yaw = dir_yaw(w);
            (lo, hi, calm, fresh) = (lo.min(yaw), hi.max(yaw), calm.min(w.length()), fresh.max(w.length()));
            last = w;
        }
        assert!(hi - lo > 0.9, "always from the same side: {lo}..{hi}");
        assert!(calm < 0.9 && (2.6..6.0).contains(&fresh), "{calm}..{fresh} m/s");
    }

    #[test]
    fn showers_come_and_leave() {
        let wet = |from: f32, to: f32| (from as i32..to as i32).filter(|s| forecast(Climate::Showers, *s as f32).rain > 0.05).count();
        assert_eq!(wet(0.0, 75.0), 0, "the level opens in the sun");
        for n in 0..6 {
            let hours = wet(n as f32 * FRONT, (n + 1) as f32 * FRONT);
            assert!((20..70).contains(&hours), "front {n} rains for {hours} s");
        }
        assert!((0..1200).all(|s| forecast(Climate::Clear, s as f32).rain == 0.0));
    }

    #[test]
    fn a_roof_keeps_the_rain_off() {
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -0.5, 0.0), vec3(30.0, 0.5, 30.0), Quat::IDENTITY, super::super::physics::Surface::Stone);
        ph.add_box(vec3(0.0, 4.0, 0.0), vec3(3.0, 0.2, 3.0), Quat::IDENTITY, super::super::physics::Surface::Stone);
        ph.step(1.0 / 60.0);
        for (at, dry) in [(Vec3::ZERO, true), (vec3(9.0, 0.0, 0.0), false)] {
            let mut w = Weather::default();
            for k in 0..60 * 30 {
                w.tick(1.0 / 60.0, Chapter::Orrery, at, k as f32 / 60.0, 0.0, Some((Sky::STORM, 1.0)), &ph);
            }
            assert_eq!(w.soak == 0.0, dry, "{at}: {}", w.soak);
            assert!(w.air.wet > 0.9);
        }
    }
}
