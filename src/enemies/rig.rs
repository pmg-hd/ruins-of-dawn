//! Floating stone bodies: every piece chases its place in the pose with a spring, which gives weight and follow-through for free.
use super::{forge::hash, steer::flat};
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub pos: Vec3,
    pub rot: Quat,
}
impl Default for Joint {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, rot: Quat::IDENTITY }
    }
}
impl Joint {
    pub fn new(pos: Vec3, rot: Quat) -> Self {
        Self { pos, rot }
    }
    pub fn mat(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.rot, self.pos)
    }
    pub fn point(&self, local: Vec3) -> Vec3 {
        self.pos + self.rot * local
    }
    /// Child joint given in this joint's space.
    pub fn child(&self, pos: Vec3, rot: Quat) -> Joint {
        Joint { pos: self.point(pos), rot: self.rot * rot }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Piece {
    joint: Joint,
    vel: Vec3,
    spin: Vec3,
    loose: bool,
    /// Torn off: it is no longer part of the body, see `tear`.
    gone: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Rig {
    pieces: Vec<Piece>,
    root: Vec3,
}

impl Rig {
    pub fn new(pose: &[Joint], root: Vec3) -> Self {
        Self { pieces: pose.iter().map(|j| Piece { joint: *j, ..Default::default() }).collect(), root }
    }
    pub fn joint(&self, k: usize) -> Joint {
        self.pieces.get(k).map_or_else(Joint::default, |p| p.joint)
    }
    /// Puts a piece exactly there, without spring.
    pub fn place(&mut self, k: usize, j: Joint) {
        if let Some(p) = self.pieces.get_mut(k) {
            p.joint = j;
        }
    }
    /// Moves a piece straight towards its goal by a fraction, for blows that must land where they were announced.
    pub fn pull(&mut self, k: usize, goal: Joint, weight: f32) {
        if let Some(p) = self.pieces.get_mut(k).filter(|p| !p.loose) {
            p.joint = Joint::new(p.joint.pos.lerp(goal.pos, weight), p.joint.rot.slerp(goal.rot, weight).normalize());
            p.vel *= 1.0 - weight;
        }
    }
    pub fn len(&self) -> usize {
        self.pieces.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// Chases `pose` with springs of frequency `stiff` (rad/s). Loose pieces fall instead.
    pub fn follow(&mut self, dt: f32, pose: &[Joint], root: Vec3, floor: f32, stiff: impl Fn(usize) -> f32) {
        // Most of the root motion is carried so that speed does not turn into constant lag.
        let carry = (root - self.root) * 0.85;
        self.root = root;
        for (k, (p, goal)) in self.pieces.iter_mut().zip(pose).enumerate() {
            if p.loose {
                p.fall(dt, floor);
                continue;
            }
            let w = stiff(k);
            p.joint.pos += carry;
            p.vel += ((goal.pos - p.joint.pos) * w * w - p.vel * 1.5 * w) * dt;
            p.joint.pos += p.vel * dt;
            p.joint.rot = p.joint.rot.slerp(goal.rot, 1.0 - (-w * 0.9 * dt).exp()).normalize();
        }
    }

    /// Lets drums of that half height and radius fall, roll and come to rest on a face or on their side.
    pub fn tumble(&mut self, dt: f32, floor: f32, half: f32, radius: f32) {
        for p in &mut self.pieces {
            p.vel.y -= 14.0 * dt;
            p.joint.pos += p.vel * dt;
            p.joint.rot = (Quat::from_scaled_axis(p.spin * dt) * p.joint.rot).normalize();
            let up = p.joint.rot * Vec3::Y;
            let under = floor + up.y.abs() * half + up.with_y(0.0).length() * radius;
            if p.joint.pos.y > under {
                continue;
            }
            p.joint.pos.y = under;
            if p.vel.y < -1.5 {
                p.vel = vec3(p.vel.x * 0.7, -p.vel.y * 0.25, p.vel.z * 0.7);
                p.spin *= 0.6;
                continue;
            }
            // Its weight pulls it down to whichever is closer, and the floor slows it.
            let flat = Vec3::Y * up.y.signum();
            let rest = if up.y.abs() > 0.55 { flat } else { up.with_y(0.0).normalize_or(Vec3::X) };
            let calm = (-6.0 * dt).exp();
            p.vel = vec3(p.vel.x * calm, 0.0, p.vel.z * calm);
            p.spin *= calm;
            p.joint.rot = (Quat::IDENTITY.slerp(Quat::from_rotation_arc(up, rest), 1.0 - calm) * p.joint.rot).normalize();
        }
    }

    /// Turns piece `k` into debris.
    pub fn release(&mut self, k: usize, vel: Vec3) {
        if let Some(p) = self.pieces.get_mut(k).filter(|p| !p.loose) {
            let h = |n: u32| hash(k as u32 * 7 + n) - 0.5;
            p.loose = true;
            p.vel = p.vel * 0.3 + vel;
            p.spin = vec3(h(1), h(2), h(3)) * 9.0;
        }
    }
    pub fn is_loose(&self, k: usize) -> bool {
        self.pieces.get(k).is_some_and(|p| p.loose)
    }
    /// Takes a piece off for good: where it was. It keeps its place in the pose, but nobody draws it any more.
    pub fn take(&mut self, k: usize) -> Option<Joint> {
        let p = self.pieces.get_mut(k).filter(|p| !p.gone)?;
        p.gone = true;
        Some(p.joint)
    }
    pub fn is_gone(&self, k: usize) -> bool {
        self.pieces.get(k).is_some_and(|p| p.gone)
    }
    /// Breaks the whole body apart, away from `center`.
    pub fn shatter(&mut self, center: Vec3, push: Vec3, force: f32) {
        for k in 0..self.pieces.len() {
            let out = (self.pieces[k].joint.pos - center).normalize_or(Vec3::Y);
            let kick = 0.5 + hash(k as u32 + 91);
            self.release(k, (out * force + push + Vec3::Y * force * 0.7) * kick);
        }
    }
    /// Sudden shove, used for hit reactions.
    pub fn kick(&mut self, vel: Vec3) {
        for (k, p) in self.pieces.iter_mut().enumerate() {
            p.vel += vel * (0.6 + 0.8 * hash(k as u32 + 37));
        }
    }
}

impl Piece {
    fn fall(&mut self, dt: f32, floor: f32) {
        self.vel.y -= 14.0 * dt;
        self.joint.pos += self.vel * dt;
        self.joint.rot = (Quat::from_scaled_axis(self.spin * dt) * self.joint.rot).normalize();
        if self.joint.pos.y < floor + 0.15 && self.vel.y < 0.0 {
            self.joint.pos.y = floor + 0.15;
            self.vel = vec3(self.vel.x * 0.55, -self.vel.y * 0.3, self.vel.z * 0.55);
            self.spin *= 0.5;
        }
    }
}

/// Resting place of a dormant guardian: a heap of tumbled pieces.
pub fn heap(count: usize, center: Vec3, spread: f32, seed: u32) -> Vec<Joint> {
    (0..count as u32)
        .map(|k| {
            let h = |n: u32| hash(seed.wrapping_mul(131).wrapping_add(k * 11 + n));
            let angle = k as f32 * 2.4 + h(0);
            let dist = spread * (0.25 + 0.75 * h(1)) * (k as f32 / count as f32).sqrt();
            let tilt = Quat::from_euler(glam::EulerRot::YXZ, h(2) * 6.3, (h(3) - 0.5) * 2.4, (h(4) - 0.5) * 2.4);
            Joint::new(center + yaw_dir(angle) * dist + Vec3::Y * (0.12 + 0.2 * h(5)), tilt)
        })
        .collect()
}

/// Rotation whose Y axis is `y` and whose Z axis is as close as possible to `z`.
pub fn basis(y: Vec3, z: Vec3) -> Quat {
    let y = y.normalize_or(Vec3::Y);
    let x = y.cross(z).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&glam::Mat3::from_cols(x, y, x.cross(y))).normalize()
}

/// Elbow or knee of a two-segment limb, bent towards `pole`. Limbs float, so overreaching just stretches the gaps.
pub fn elbow(root: Vec3, tip: Vec3, upper: f32, lower: f32, pole: Vec3) -> Vec3 {
    let d = tip - root;
    let len = d.length().max(1e-3);
    if len >= upper + lower {
        return root + d * (upper / (upper + lower));
    }
    let along = ((upper * upper - lower * lower + len * len) / (2.0 * len)).clamp(-upper, upper);
    let height = (upper * upper - along * along).max(0.0).sqrt();
    let dir = d / len;
    let bend = (pole - dir * pole.dot(dir)).normalize_or(dir.any_orthonormal_vector());
    root + dir * along + bend * height
}

/// Joint for a limb segment modelled along Y with its top end at `a`.
pub fn segment(a: Vec3, b: Vec3, front: Vec3) -> Joint {
    Joint::new((a + b) * 0.5, basis(a - b, front))
}

/// Two feet that stay planted and step in turns: heavy bodies never skate.
#[derive(Clone, Debug)]
pub struct Stepper {
    pub feet: [Vec3; 2],
    from: Vec3,
    active: Option<usize>,
    t: f32,
    pub stride: f32,
    pub lift: f32,
    pub time: f32,
}
impl Stepper {
    pub fn new(feet: [Vec3; 2], stride: f32, lift: f32, time: f32) -> Self {
        Self { feet, from: Vec3::ZERO, active: None, t: 0.0, stride, lift, time }
    }
    /// Moves the feet towards their ideal place; returns the foot that lands on this step.
    pub fn update(&mut self, dt: f32, ideal: [Vec3; 2]) -> Option<usize> {
        let Some(k) = self.active else {
            let gap = |k: usize| flat(ideal[k] - self.feet[k]).length();
            let worst = if gap(0) > gap(1) { 0 } else { 1 };
            if gap(worst) > self.stride {
                self.active = Some(worst);
                self.from = self.feet[worst];
                self.t = 0.0;
            }
            return None;
        };
        self.t = (self.t + dt / self.time).min(1.0);
        let e = self.t * self.t * (3.0 - 2.0 * self.t);
        // Lands ahead of the ideal spot because the body keeps moving meanwhile.
        let goal = ideal[k] + (flat(ideal[k] - self.from) * 0.35).clamp_length_max(self.stride * 0.6);
        self.feet[k] = self.from.lerp(goal, e) + Vec3::Y * (self.t * std::f32::consts::PI).sin() * self.lift;
        if self.t < 1.0 {
            return None;
        }
        self.active = None;
        Some(k)
    }
    /// -1..1: how much weight rests on the left (+X) foot rather than the right one.
    pub fn sway(&self) -> f32 {
        match self.active {
            Some(k) => (self.t * std::f32::consts::PI).sin() * if k == 0 { -1.0 } else { 1.0 },
            None => 0.0,
        }
    }
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
