//! Great birds that circle far out among the islands. Their flight is a function of time: nothing to simulate.
use super::{Brush, Dice, joint, models, motion::stance};
use crate::{types::*, world::terrain::smooth};
use std::f32::consts::TAU;

/// Long round in the air.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub center: Vec3,
    /// Half length and half width.
    pub half: Vec2,
    pub yaw: f32,
}
impl Circle {
    pub fn new(center: Vec3, dice: &mut Dice) -> Self {
        Self { center, half: vec2(dice.range(17.0, 24.0), dice.range(11.0, 16.0)), yaw: dice.around() }
    }
    fn at(&self, a: f32) -> Vec3 {
        let (s, c) = a.sin_cos();
        self.center + Quat::from_rotation_y(self.yaw) * vec3(c * self.half.x, (a * 2.0 + self.yaw).sin() * 1.6, s * self.half.y)
    }
    /// Points along the round.
    pub fn ring(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..16).map(|k| self.at(k as f32 / 16.0 * TAU))
    }
}

pub struct Glider {
    round: Circle,
    /// Radians per second; the sign tells the way.
    pace: f32,
    phase: f32,
    size: f32,
    /// How many fly together.
    company: usize,
}

impl Glider {
    pub fn new(round: Circle, dice: &mut Dice) -> Self {
        let way = if dice.unit() < 0.5 { -1.0 } else { 1.0 };
        let company = 1 + dice.index(3);
        Self { round, pace: way * dice.range(5.5, 6.8) / (round.half.x + round.half.y) * 2.0, phase: dice.around(), size: dice.range(0.9, 1.15), company }
    }

    /// Place, direction and lean of each bird.
    pub fn birds(&self, time: f32) -> impl Iterator<Item = (Vec3, Quat, f32)> + '_ {
        (0..self.company).map(move |k| {
            let clock = time + k as f32 * 7.3;
            let a = self.phase + time * self.pace - self.pace.signum() * k as f32 * 0.62;
            let offset = vec3(0.0, k as f32 * 1.9, 0.0);
            let at = self.round.at(a) + offset;
            let ahead = self.round.at(a + self.pace * 0.25) + offset - at;
            let later = self.round.at(a + self.pace * 0.5) + offset - at - ahead;
            let lean = -(ahead.cross(later).y / ahead.length_squared().max(1e-3) * 9.0).clamp(-0.6, 0.6);
            let climb = (ahead.y / ahead.length().max(1e-3)).asin();
            // A few slow strokes, then a long glide.
            let effort = smooth(0.35, 0.75, (clock * 0.62 + self.phase).sin());
            (at, stance(dir_yaw(ahead), climb + effort * 0.06, lean), effort)
        })
    }

    pub fn draw(&self, time: f32, m: &models::Glider, b: &mut Brush) {
        for (k, (at, rot, effort)) in self.birds(time).enumerate() {
            if !b.sees(at, 230.0) {
                continue;
            }
            let beat = (time + k as f32 * 0.4) * 7.2 + self.phase;
            let body = Mat4::from_scale_rotation_translation(Vec3::splat(self.size), rot, at + Vec3::Y * effort * 0.08 * (beat - 1.6).sin());
            b.put(m.body, body);
            let arm = 0.1 + 0.5 * effort * beat.sin() + 0.03 * (time * 1.7 + self.phase).sin();
            let hand = 0.2 * effort - 0.18 + 0.62 * effort * (beat - 1.1).sin();
            let shoulder = joint(vec3(0.07, 0.05, 0.08), Quat::from_rotation_z(arm));
            b.pair(m.arm, body, shoulder);
            b.pair(m.hand, body, shoulder * joint(vec3(0.62, 0.0, 0.0), Quat::from_rotation_z(hand)));
        }
    }
}
