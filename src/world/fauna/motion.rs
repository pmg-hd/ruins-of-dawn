//! Smooth movement shared by the animals.
use crate::types::*;
use std::f32::consts::{PI, TAU};

/// Moves `x` towards `goal`, the faster the farther; independent of the step.
pub fn ease(x: f32, goal: f32, rate: f32, dt: f32) -> f32 {
    goal + (x - goal) * (-rate * dt).exp()
}
/// The same for angles, by the short way.
pub fn turn(x: f32, goal: f32, rate: f32, dt: f32) -> f32 {
    x + (ease(0.0, wrap(goal - x), rate, dt))
}
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// Rotation of a body that looks along `yaw`, nose up by `pitch`, leaning to its right by `roll`.
pub fn stance(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Quat::from_rotation_z(roll)
}
/// 0 at both ends of `t` in 0..1, 1 in the middle. Never below 0 (the sine is, by a hair, at 1), so it can be raised to any power.
pub fn bump(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * PI).sin().max(0.0)
}

/// Smooth way through the air: take off, two places to pass by, and the landing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Path {
    p: [Vec3; 4],
    /// Direction at each point.
    dir: [Vec3; 4],
    leg: usize,
    u: f32,
}
impl Path {
    /// `rise` and `land` are the directions at the ends.
    pub fn new(p: [Vec3; 4], rise: Vec3, land: Vec3) -> Self {
        let leg = |k: usize| (p[k + 1] - p[k]).normalize_or_zero();
        let bend = |k: usize| (leg(k - 1) + leg(k)).normalize_or(rise);
        Self { p, dir: [rise, bend(1), bend(2), land], leg: 0, u: 0.0 }
    }
    pub fn at(&self) -> Vec3 {
        self.point(self.leg, self.u)
    }
    /// The whole way as points, `n` for each leg.
    pub fn points(&self, n: usize) -> impl Iterator<Item = Vec3> + '_ {
        (0..=n * 3).map(move |k| if k == n * 3 { self.p[3] } else { self.point(k / n, (k % n) as f32 / n as f32) })
    }
    /// Both ends of a leg, and how fast it leaves the first and reaches the second. In step with its length, or a short leg would make a loop.
    fn ends(&self, leg: usize) -> [Vec3; 4] {
        let (a, b) = (self.p[leg], self.p[leg + 1]);
        let far = a.distance(b);
        [a, self.dir[leg] * far, b, self.dir[leg + 1] * far]
    }
    fn point(&self, leg: usize, u: f32) -> Vec3 {
        let ([a, from, b, to], u2) = (self.ends(leg), u * u);
        let u3 = u2 * u;
        a * (2.0 * u3 - 3.0 * u2 + 1.0) + from * (u3 - 2.0 * u2 + u) + b * (3.0 * u2 - 2.0 * u3) + to * (u3 - u2)
    }
    /// Change of position per unit of `u`.
    pub fn slope(&self) -> Vec3 {
        let ([a, from, b, to], u) = (self.ends(self.leg), self.u);
        let u2 = u * u;
        (a - b) * (6.0 * u2 - 6.0 * u) + from * (3.0 * u2 - 4.0 * u + 1.0) + to * (3.0 * u2 - 2.0 * u)
    }
    /// Advances by `dist` metres; true at the end. The slope changes a lot in a narrow bend, so it goes bit by bit.
    pub fn advance(&mut self, mut dist: f32) -> bool {
        while dist > 1e-4 {
            let pace = self.slope().length().max(0.05);
            let du = (dist / pace).min(0.04).min(1.0 - self.u);
            self.u += du;
            dist -= du * pace;
            if self.u >= 1.0 {
                if self.leg == 2 {
                    return true;
                }
                (self.leg, self.u) = (self.leg + 1, 0.0);
            }
        }
        false
    }
    /// Straight distance to the landing.
    pub fn left(&self) -> f32 {
        self.at().distance(self.p[3])
    }
    #[cfg(test)]
    pub fn gone(&self) -> f32 {
        self.at().distance(self.p[0])
    }
}
