//! The line she is drawn on.
//!
//! The capsule takes a stair one riser at a time, in two or three steps of the simulation, and the level is built around that. Drawn
//! like that she would tremble, so the picture uses the mean height of the ground around her instead: a flight of steps becomes a
//! ramp that starts a little before the first riser. Her feet still stand on the real treads (see `anim`). Nothing here ever moves
//! the capsule.
use crate::{types::*, world::physics::Physics};
use std::f32::consts::PI;

/// How far the mean reaches ahead and back. Every usual tread is shorter than half of it, so nothing is left of the single steps.
const REACH: f32 = 0.66;
const SAMPLES: usize = 7;
const SPACING: f32 = REACH / SAMPLES as f32;
/// Rises and drops larger than this are walls and edges, where the ground that counts ends.
const STEP: f32 = 0.37;
/// Share of the gap, and of the speed, that is made up in a step. Together they follow a ramp without falling behind.
const PULL: f32 = 0.30;
const PUSH: f32 = 0.027;
/// The body never leaves the capsule further than this.
const MOST: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Footing {
    /// Drawn height above the feet of the capsule.
    lift: f32,
    /// Vertical speed of the line.
    speed: f32,
    /// Height of the capsule in the last step.
    was: f32,
    way: Vec3,
    /// How much of the mean is used: none while she stands.
    share: f32,
    /// Depth of the treads below her, 0 where there are none.
    tread: f32,
    /// Rise per metre of the way she goes.
    grade: f32,
}

/// Share of the weight that lies before `x`, for a soft window of ±`REACH`.
fn before(x: f32) -> f32 {
    let t = (x / REACH).clamp(-1.0, 1.0);
    0.5 + 0.5 * t + (PI * t).sin() / (2.0 * PI)
}

impl Footing {
    pub fn lift(&self) -> f32 {
        self.lift
    }
    pub fn tread(&self) -> f32 {
        self.tread
    }
    /// The way she goes over the ground, as long as it rises per metre. Downhill it points back.
    pub fn grade(&self) -> Vec3 {
        self.way * self.grade
    }

    /// `carried`: how far the floor itself took her. `walking`: she is on her feet on solid ground.
    pub fn update(&mut self, dt: f32, pos: Vec3, vel: Vec3, carried: Vec3, walking: bool, ph: &Physics) {
        let gone = pos.y - self.was;
        self.was = pos.y;
        if gone.abs() > 1.0 || !pos.is_finite() {
            *self = Self { was: pos.y, ..Default::default() };
            return;
        }
        if !walking {
            self.lift *= (-dt * 13.0).exp();
            self.grade *= (-dt * 14.0).exp();
            (self.speed, self.share, self.tread) = (0.0, 0.0, 0.0);
            return;
        }
        let vel = vel.with_y(0.0);
        let pace = vel.length();
        if pace > 0.3 {
            let way = vel / pace;
            let keep = if self.way.dot(way) < -0.5 { 0.0 } else { (-dt * 14.0).exp() };
            self.way = way.lerp(self.way, keep).normalize_or(way);
        }
        let goal = ((pace - 0.25) / 1.2).clamp(0.0, 1.0);
        self.share += (goal - self.share) * (1.0 - (-dt * 9.0).exp());
        let mut level = pos.y;
        if self.share > 0.01 {
            let (mean, tread) = mean(ph, pos, self.way);
            level += (mean - pos.y) * self.share;
            self.tread = tread
        } else {
            self.tread = 0.0
        }
        // In the frame of the capsule: a lift carries the line along.
        let now = pos.y - gone + self.lift + carried.y;
        let next = now + self.speed * dt;
        let gap = level - next;
        self.speed += gap * PUSH / dt;
        self.lift = (next + gap * PULL - pos.y).clamp(-MOST, MOST);
        if self.lift.abs() < 1e-4 && self.speed.abs() < 1e-3 && gap.abs() < 1e-4 {
            (self.lift, self.speed) = (level - pos.y, 0.0)
        }
        let grade = (self.speed / pace.max(1.0)).clamp(-1.0, 1.0);
        self.grade += (grade - self.grade) * (1.0 - (-dt * 5.0).exp());
    }
}

/// Mean height of the ground on both sides of `pos` along `way`, and the depth of the treads in between.
fn mean(ph: &Physics, pos: Vec3, way: Vec3) -> (f32, f32) {
    // The ground may be up to a whole step from a capsule that is still catching up.
    let probe = |along: f32, from: f32| {
        let p = (pos + way * along).with_y(from + STEP);
        ph.ray(p, Vec3::NEG_Y, 2.0 * STEP + 0.03).filter(|h| h.normal.y > 0.6).map(|h| h.point.y)
    };
    let here = probe(0.0, pos.y).unwrap_or(pos.y);
    let (mut sum, mut noses, mut count) = (0.0, [0.0f32; 2], 0);
    for side in [1.0, -1.0] {
        let (mut last, mut end) = (here, false);
        for k in 0..SAMPLES {
            let (a, b) = (k as f32 * SPACING, (k + 1) as f32 * SPACING);
            let (wa, wb) = (before(a), before(b));
            let next = if end { None } else { probe(side * b, last) };
            let Some(next) = next else {
                end = true;
                sum += last * (wb - wa);
                continue;
            };
            if (next - last).abs() < 0.06 {
                sum += (last + next) * 0.5 * (wb - wa);
                last = next;
                continue;
            }
            // A riser, or steep ground. Where exactly is what keeps the mean from trembling.
            let (mut low, mut high, mut near, mut far) = (a, b, last, next);
            for _ in 0..4 {
                let m = (low + high) * 0.5;
                match probe(side * m, near) {
                    Some(y) if (y - near).abs() <= (y - far).abs() => (low, near) = (m, y),
                    Some(y) => (high, far) = (m, y),
                    None => break,
                }
            }
            let edge = before((low + high) * 0.5);
            sum += (last + near) * 0.5 * (edge - wa) + (far + next) * 0.5 * (wb - edge);
            if (far - near).abs() > 0.06 {
                let at = side * (low + high) * 0.5;
                noses = if count == 0 { [at; 2] } else { [noses[0].min(at), noses[1].max(at)] };
                count += 1
            }
            last = next
        }
    }
    let tread = if count > 1 { (noses[1] - noses[0]) / (count - 1) as f32 } else { 0.0 };
    (sum, tread)
}
