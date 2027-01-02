//! Everything that moves in a visit has one pose for the camera and for collision.
use super::*;
use crate::{
    player::Resting,
    world::physics::{ColId, Physics},
};

#[derive(Default)]
pub(crate) struct House {
    pieces: Vec<(usize, Vec3, Motion)>,
    pub(super) shelf: Option<usize>,
    pub(super) bag: Option<usize>,
    pub(super) targets: [Option<usize>; 5],
    pub(super) kit: yard::Kit,
    pub(super) plumage: swallow::Plumage,
    /// The middle of her bed, and where its foot points.
    pub bed: Option<(Vec3, f32)>,
}

pub(super) enum Motion {
    Shelf,
    Ball,
    Drawing(u8),
    Fish(f32),
    Trout(f32),
    Bubble(f32),
    Wheel,
    Bag,
    Target(usize),
    Keepsake(usize),
    Windowsill(usize),
    Trophy(usize, f32),
    Socket(usize, u8),
    Sun(usize, u8),
    Orrery(f32),
    Bedside(bed::Thing),
}

#[derive(Default)]
pub(crate) struct Visit {
    pub display: u16,
    pub suns: [u16; 12],
    pub slots: [u8; 12],
    pub found: u16,
    pub inspect: Option<usize>,
    pub turn: f32,
    pub bookmark: u8,
    pub open: bool,
    pub food: f32,
    pub shelf: f32,
    pub struck: Vec3,
    pub velocity: Vec3,
    pub down: [f32; 5],
    pub ball: waters::Ball,
    pub lap: Option<u32>,
    pub gate: usize,
    pub guide: swallow::Swallow,
    pub drill: yard::Drill,
    /// Seconds until the next thought on a lounger.
    pub muse: f32,
    /// What she does on the bed, and what she holds meanwhile.
    pub rest: Option<Resting>,
    pub keepers: bed::Keepers,
    /// How often she has slept since she came home: the sun has moved on by then.
    pub hour: u32,
}
pub(crate) const PANEL: Vec3 = vec3(19.616, 1.72, -2.5);
pub(crate) const BAG: Vec3 = vec3(6.7, 3.773, -16.);
pub(crate) const RANGE: [Vec3; 5] = [
    vec3(12., 1.49, -28.1),
    vec3(14.4, 2.33, -30.2),
    vec3(16.8, 1.43, -31.3),
    vec3(19.2, 2.02, -30.2),
    vec3(21.6, 1.27, -28.1),
];

impl Visit {
    pub(crate) fn tick(&mut self, dt: f32, h: &House, ph: &mut Physics, cols: &[ColId]) {
        self.food = (self.food - dt).max(0.);
        if self.open && self.shelf < 1. {
            self.shelf = (self.shelf + dt * 0.63).min(1.);
            if let Some(i) = h.shelf {
                ph.set_pose(cols[i], self.door(), Quat::IDENTITY);
            }
        }
        // A damped pendulum about the chain eye. Further punches add momentum.
        self.velocity -= (17.4 * self.struck + 2.119 * self.velocity) * dt;
        self.struck = (self.struck + self.velocity * dt).clamp_length_max(0.78);
        for t in &mut self.down {
            *t = (*t - dt).max(0.);
        }
        self.keepers.tick(dt, self.rest.as_ref());
        h.rigs(self, ph, cols);
    }
    /// The light outside by the hour: an afternoon, a golden evening, the next morning.
    pub(crate) fn daylight(&self, mut e: Environment) -> Environment {
        let (dir, sun, top, horizon) = match self.hour % 3 {
            0 => return e,
            1 => (vec3(0.66, -0.46, -0.43), vec3(1.06, 0.76, 0.56), vec3(0.88, 0.86, 0.94), vec3(1.05, 0.86, 0.72)),
            _ => (vec3(-0.30, -0.56, 0.66), vec3(0.94, 1.0, 1.09), vec3(1.05, 1.06, 1.03), vec3(0.95, 1.02, 1.09)),
        };
        e.sun_dir = dir.normalize() * e.sun_dir.length();
        e.sun_color *= sun;
        e.sky_top *= top;
        e.sky_horizon *= horizon;
        e.fog_color *= horizon;
        e
    }
    fn bag_rotation(&self) -> Quat {
        Quat::from_rotation_arc(-Y, (-Y + self.struck).normalize())
    }
    pub(crate) fn bag_at(&self) -> Vec3 {
        BAG - self.bag_rotation() * Y * 2.524
    }
    fn target(&self, k: usize) -> (Vec3, Quat) {
        let a = self.down[k];
        let u = ((4.7 - a) * 7.7).min(1.).min(a * 3.9);
        let r = Quat::from_rotation_x(-1.414 * u);
        (RANGE[k] + (r * Y - Y) * 0.69, r)
    }
    fn door(&self) -> Vec3 {
        PANEL + Z * (3.713 * self.shelf * self.shelf * (3. - 2. * self.shelf))
    }
}

impl House {
    /// What lives: birds, painters and their paint. None of it stops her.
    pub(crate) fn animate(&self, v: &Visit, t: f32, mut show: impl FnMut(usize, Mat4, Vec4)) {
        v.guide.draw(&self.plumage, &mut show);
        for j in 0..3 {
            let j = j as f32;
            swallow::carefree(vec3(-30., 13.4 + 0.9 * j, 14.), 2.1 * j, t, &self.plumage, &mut show);
        }
        v.drill.draw(&self.kit, &mut show);
    }
    fn rigs(&self, v: &Visit, ph: &mut Physics, cols: &[ColId]) {
        if let Some(i) = self.bag {
            ph.set_pose(cols[i], v.bag_at(), v.bag_rotation());
        }
        for (k, slot) in self.targets.iter().enumerate() {
            if let Some(i) = *slot {
                let (p, q) = v.target(k);
                ph.set_pose(cols[i], p, q);
            }
        }
    }
    pub(crate) fn close(&self, ph: &mut Physics, cols: &[ColId]) {
        self.rigs(&Visit::default(), ph, cols);
        if let Some(i) = self.shelf {
            ph.set_pose(cols[i], PANEL, Quat::IDENTITY);
        }
    }
    pub(super) fn pair(&mut self, b: &mut Builder, m: Model, at: Vec3, rest: Vec3, k: usize) {
        let id = b.model(m);
        self.pieces.push((id, at, Motion::Keepsake(k)));
        self.pieces.push((id, rest, Motion::Windowsill(k)));
    }
    pub(super) fn put(&mut self, b: &mut Builder, m: Model, at: Vec3, how: Motion) {
        self.pieces.push((b.model(m), at, how));
    }
    pub(crate) fn pose(&self, v: &Visit, t: f32, mut show: impl FnMut(usize, Vec3, Quat)) {
        use Motion::*;
        for &(id, at, ref how) in &self.pieces {
            let q = Quat::IDENTITY;
            let (p, r) = match *how {
                Drawing(k) if k == v.bookmark % 4 => (at, Quat::from_rotation_z(0.127)),
                Ball => (v.ball.pos + Y * (0.023 * (2.77 * t).sin()), v.ball.twist),
                Shelf => (v.door(), q),
                Fish(phase) => {
                    let a = t * (0.53 + 0.037 * phase) + phase;
                    let d = vec3(1.69 * a.cos(), 0.067 * (2.1 * a).cos(), -0.357 * a.sin());
                    let seek = (v.food * 0.436).min((6.42 - v.food) * 0.776).clamp(0., 1.);
                    let u = seek * seek * (3. - 2. * seek);
                    let swim = at + vec3(1.69 * a.sin(), (2.1 * a).sin() * 0.146, 0.357 * a.cos());
                    let eat = vec3(
                        14. + 0.791 * phase.sin() + 0.34 * a.sin(),
                        2.318 + 0.202 * (2.1 * a).sin(),
                        5.581 + 0.312 * phase.cos(),
                    );
                    (
                        swim.lerp(eat, u),
                        Quat::from_rotation_arc(X, d.normalize())
                            * Quat::from_rotation_y(0.123 * (t * 8. + phase).sin()),
                    )
                }
                Trout(phase) => {
                    let a = phase + t * 0.614;
                    let (s, c) = a.sin_cos();
                    let d = vec3(0.683 * c, 0.262 * (a * 2.143).cos(), -s * 2.856);
                    let swim = at + vec3(0.683 * s, 0.122 * (a * 2.143).sin(), c * 2.856);
                    (
                        swim,
                        Quat::from_rotation_arc(X, d.normalize())
                            * Quat::from_rotation_y(0.137 * (t * 7.83 + phase).sin()),
                    )
                }
                Bubble(phase) => {
                    let u = (phase + t * 0.395).fract();
                    (
                        at + vec3(
                            0.058 * (t * 4.737 + phase).sin(),
                            u * 1.566,
                            0.043 * (6.2 * u).sin(),
                        ),
                        q,
                    )
                }
                Wheel => (at, Quat::from_rotation_x(t * 0.219)),
                Bag => (at, v.bag_rotation()),
                Target(k) => v.target(k),
                Keepsake(k) if v.found & (1 << k) == 0 => (
                    at + Y * (0.046 * (3. * t + k as f32).sin()),
                    Quat::from_rotation_y(t * 1.28),
                ),
                Windowsill(k) if v.found & (1 << k) != 0 => (
                    at,
                    Quat::from_rotation_y(if k == 3 { 0.719 } else { 0.168 }),
                ),
                Trophy(k, yaw) if v.display & (1 << k) != 0 => (
                    at,
                    Quat::from_rotation_y(yaw + if v.inspect == Some(k) { v.turn } else { 0. }),
                ),
                Socket(k, j) | Sun(k, j) if j < v.slots[k] => {
                    let lit = v.suns[k] & (1 << j) != 0;
                    if lit != matches!(*how, Sun(..)) {
                        continue;
                    }
                    let dx = (j as f32 - 0.5 * (v.slots[k] as f32 - 1.)) * 0.347;
                    (at + X * dx, q)
                }
                Orrery(s) => (at, Quat::from_rotation_y(s * t)),
                Bedside(thing) => {
                    let (Some((_, yaw)), Some((p, r))) = (self.bed, v.keepers.pose(thing)) else { continue };
                    let turn = Quat::from_rotation_y(yaw);
                    (at + turn * p, turn * r)
                }
                _ => continue,
            };
            show(id, p, r);
        }
    }
}
