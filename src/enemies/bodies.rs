//! Procedural poses of the three guardians. Each function lists where every piece of the body wants to be.
//! Local axes: +Z forward, +X left, +Y up.
use super::rig::{Joint, basis, elbow, segment, smooth};
use crate::types::*;

/// Piece indices, shared with `models`.
pub mod sentinel {
    pub const TORSO: usize = 0;
    pub const WAIST: usize = 1;
    pub const HIP: usize = 2;
    pub const TAIL: usize = 3;
    pub const HEAD: usize = 4;
    pub const PAULDRON: usize = 5; // left, right
    pub const UPPER: usize = 7;
    pub const FORE: usize = 9;
    pub const BLADE: usize = 11;
    pub const COUNT: usize = 12;
}
pub mod archer {
    pub const TORSO: usize = 0;
    pub const WAIST: usize = 1;
    pub const TAIL: usize = 2;
    pub const HEAD: usize = 3;
    pub const PAULDRON: usize = 4;
    pub const FORE: usize = 6;
    pub const LIMB: usize = 8; // upper and lower half of the bow
    pub const HALO: usize = 10;
    pub const COUNT: usize = 11;
}
pub mod brute {
    pub const TORSO: usize = 0;
    pub const BELLY: usize = 1;
    pub const PELVIS: usize = 2;
    pub const HEAD: usize = 3;
    pub const PAULDRON: usize = 4;
    pub const UPPER: usize = 6;
    pub const FORE: usize = 8;
    pub const FIST: usize = 10;
    pub const FOOT: usize = 12;
    pub const SHIELD: usize = 14;
    pub const COUNT: usize = 15;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Act {
    #[default]
    Idle,
    Windup,
    Strike,
    Recover,
    Reel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Attack {
    /// Blade from right to left.
    #[default]
    Swipe,
    /// Follow-up from left to right.
    Backswing,
    Bolt,
    Slam,
    Bash,
    /// Leaps or thrusts forward.
    Lunge,
    /// Throws a pot of embers in a high arc.
    Lob,
}

/// Everything a pose depends on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stance {
    pub root: Joint,
    pub clock: f32,
    /// Planar velocity in body axes: x left, y forward.
    pub vel: Vec2,
    pub act: Act,
    pub attack: Attack,
    /// Progress of `act`, 0..1.
    pub k: f32,
    /// World point the head follows.
    pub look: Vec3,
    pub feet: [Vec3; 2],
    pub sway: f32,
    pub shield: bool,
    /// Down behind its cover, 0..1.
    pub duck: f32,
}

const SIDES: [f32; 2] = [1.0, -1.0];

impl Stance {
    /// Body frame that hovers, leans into the motion and tilts with it.
    fn body(&self, height: f32, bob: f32, rate: f32) -> Joint {
        let lean = Quat::from_rotation_x((self.vel.y * 0.07).clamp(-0.3, 0.35)) * Quat::from_rotation_z((-self.vel.x * 0.06).clamp(-0.25, 0.25));
        let reel = if self.act == Act::Reel { (1.0 - self.k) * -0.55 } else { 0.0 };
        self.root.child(Vec3::Y * (height + (self.clock * rate).sin() * bob), lean * Quat::from_rotation_x(reel))
    }
    /// Head joint that looks at the target without breaking its neck, plus a curious tilt every few seconds.
    fn head(&self, body: Joint, at: Vec3) -> Joint {
        let pos = body.point(at);
        let local = body.rot.inverse() * (self.look - pos).normalize_or(body.rot * Vec3::Z);
        let yaw = local.x.atan2(local.z).clamp(-0.9, 0.9);
        let pitch = -local.y.atan2(vec2(local.x, local.z).length()).clamp(-0.5, 0.5);
        let quirk = if self.act == Act::Idle { smooth(((self.clock * 0.9).sin() - 0.75) * 4.0) * 0.38 } else { 0.0 };
        Joint::new(pos, body.rot * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(quirk))
    }
    /// Twist of the upper body for a horizontal cut: negative winds up to the right.
    fn cut(&self) -> (f32, f32) {
        let s = if self.attack == Attack::Backswing { -1.0 } else { 1.0 };
        let (from, to) = (-1.15 * s, 1.0 * s);
        let twist = match self.act {
            Act::Windup => from * smooth(self.k * 1.6),
            Act::Strike => from + (to - from) * smooth(self.k * 1.25),
            Act::Recover => to * (1.0 - smooth(self.k * 1.3 - 0.3)),
            _ => 0.0,
        };
        (twist, s)
    }
}

pub fn sentinel(s: &Stance) -> Vec<Joint> {
    use sentinel::*;
    let mut j = vec![Joint::default(); COUNT];
    let busy = matches!(s.act, Act::Windup | Act::Strike | Act::Recover);
    let (twist, dir) = s.cut();
    let body = s.body(1.28, 0.045, 1.9);
    let crouch = if s.act == Act::Strike { 0.3 } else if s.act == Act::Windup { -0.12 * s.k } else { 0.0 };
    let chest = body.child(Vec3::ZERO, Quat::from_rotation_y(twist * 0.55) * Quat::from_rotation_x(crouch));
    j[TORSO] = chest;
    // The lower pieces trail behind like a pendulum.
    let sway = |k: f32| vec3((s.clock * 1.3 - k).sin() * 0.03, 0.0, -s.vel.y * 0.025 * k - 0.02 * k);
    j[WAIST] = s.root.child(vec3(0.0, 0.88, 0.0) + sway(1.0), Quat::from_rotation_y(s.clock * 0.35));
    j[HIP] = s.root.child(vec3(0.0, 0.64, 0.0) + sway(2.0), Quat::from_rotation_y(-s.clock * 0.5));
    j[TAIL] = s.root.child(vec3(0.0, 0.36, 0.0) + sway(3.2), Quat::from_rotation_y(s.clock * 0.7));
    j[HEAD] = s.head(body, vec3(0.0, 0.5, 0.05));

    for (k, side) in SIDES.into_iter().enumerate() {
        let breath = (s.clock * 1.9 + side).sin() * 0.02;
        j[PAULDRON + k] = chest.child(vec3(0.47 * side, 0.2 + breath, 0.0), Quat::from_rotation_z(-0.12 * side));
        let shoulder = chest.point(vec3(0.5 * side, 0.1, 0.0));
        let hand = match (k, busy) {
            (1, true) => sword_hand(s, body, twist, dir),
            (0, true) => chest.point(vec3(0.45, -0.18, -0.25)),
            _ => chest.point(vec3(0.58 * side, -0.5 + breath, 0.16 + 0.05 * (s.clock * 1.1).sin())),
        };
        let mid = elbow(shoulder, hand, 0.36, 0.42, body.rot * vec3(side, -0.4, -1.0));
        j[UPPER + k] = segment(shoulder, mid, body.rot * Vec3::Z);
        j[FORE + k] = segment(mid, hand, body.rot * Vec3::Z);
        if k == 1 {
            j[BLADE] = Joint::new(hand, blade_rot(s, body, twist, dir, busy));
        }
    }
    j
}

/// The sword hand sweeps on a circle around the body while the torso follows half as much.
fn sword_hand(s: &Stance, body: Joint, twist: f32, dir: f32) -> Vec3 {
    let raise = match s.act {
        Act::Windup => 0.42 * smooth(s.k * 1.5),
        Act::Strike => 0.42 * (1.0 - smooth(s.k * 2.0)) - 0.12,
        _ => -0.2,
    };
    let a = twist * 1.35 - 0.25 * dir;
    body.point(vec3(a.sin() * 0.82, raise, a.cos() * 0.72))
}

fn blade_rot(s: &Stance, body: Joint, twist: f32, dir: f32, busy: bool) -> Quat {
    if !busy {
        let idle = vec3(-0.18, -0.85, 0.55 + 0.06 * (s.clock * 1.1).sin());
        return basis(body.rot * idle, body.rot * vec3(0.0, 0.5, 1.0));
    }
    let a = twist * 1.5 - 0.35 * dir;
    let lift = if s.act == Act::Windup { 0.75 * smooth(s.k * 1.5) } else { 0.05 };
    let out = vec3(a.sin(), lift, a.cos());
    let edge = vec3(a.cos(), 0.0, -a.sin()) * dir;
    basis(body.rot * out, body.rot * edge)
}

pub fn archer(s: &Stance) -> Vec<Joint> {
    use archer::*;
    let mut j = vec![Joint::default(); COUNT];
    let drawing = match s.act {
        Act::Windup => smooth(s.k * 1.4),
        Act::Strike => 1.0 - s.k,
        _ => 0.0,
    };
    let mut body = s.body(1.42 - 0.62 * s.duck, 0.08, 1.5);
    if s.act == Act::Strike {
        body.pos -= body.rot * Vec3::Z * 0.14 * (1.0 - s.k);
    }
    let chest = body.child(Vec3::ZERO, Quat::from_rotation_y(-0.5 * drawing));
    j[TORSO] = chest;
    j[WAIST] = s.root.child(vec3((s.clock * 1.2).sin() * 0.03, 1.05 - 0.5 * s.duck, -0.03 * s.vel.y), Quat::from_rotation_y(-s.clock * 0.6));
    j[TAIL] = s.root.child(vec3((s.clock * 1.2 - 0.8).sin() * 0.05, 0.66 - 0.32 * s.duck, -0.06 * s.vel.y), Quat::from_rotation_y(s.clock * 0.9));
    j[HEAD] = s.head(body, vec3(0.0, 0.48, 0.03));
    j[HALO] = chest.child(vec3(0.0, 0.2, -0.3), Quat::from_rotation_z(s.clock * (0.25 + 2.6 * drawing)));

    let aim = (s.look - body.pos).normalize_or(body.rot * Vec3::Z);
    let bow = bow_center(s, body, aim, drawing);
    let up = basis(aim.cross(body.rot * Vec3::X), aim);
    for (k, side) in SIDES.into_iter().enumerate() {
        let breath = (s.clock * 1.5 + side).sin() * 0.03;
        j[PAULDRON + k] = chest.child(vec3(0.36 * side, 0.24 + breath, -0.02), Quat::from_rotation_z(-(0.25 + 0.2 * drawing) * side));
        let shoulder = chest.point(vec3(0.38 * side, 0.12, 0.0));
        let nock = bow - aim * (0.12 + 0.46 * drawing);
        let idle = body.point(vec3(-0.42, -0.38 + breath, 0.12));
        let hand = if k == 0 { bow - aim * 0.1 } else { idle.lerp(nock, smooth(drawing * 2.0)) };
        j[FORE + k] = segment(shoulder.lerp(hand, 0.35), hand, aim);
        // The two halves of the bow open up while the bolt charges.
        let spread = 0.3 + 0.12 * drawing + breath;
        let flip = if k == 0 { Quat::IDENTITY } else { Quat::from_rotation_z(std::f32::consts::PI) };
        let bend = Quat::from_rotation_x(-0.32 * drawing);
        j[LIMB + k] = Joint::new(bow + up * Vec3::Y * spread * side, up * flip * bend);
    }
    j
}

/// Centre of the bow: at rest by the left side, in front while drawing.
fn bow_center(_s: &Stance, body: Joint, aim: Vec3, drawing: f32) -> Vec3 {
    let rest = body.point(vec3(0.5, -0.1, 0.32));
    rest.lerp(body.pos + aim * 0.75 + Vec3::Y * 0.12 + body.rot * Vec3::X * 0.12, drawing)
}

/// Where bolts are born, given the current pieces of the bow.
pub fn bow_grip(upper: Joint, lower: Joint) -> Vec3 {
    (upper.pos + lower.pos) * 0.5
}

pub fn brute(s: &Stance) -> Vec<Joint> {
    use brute::*;
    let mut j = vec![Joint::default(); COUNT];
    let slam = s.attack == Attack::Slam;
    // -1 = everything raised, 1 = everything smashed down.
    let swing = match (s.act, slam) {
        (Act::Windup, true) => -smooth(s.k * 1.3),
        (Act::Strike, true) => -1.0 + 2.0 * smooth(s.k * 1.6),
        (Act::Recover, true) => 1.0 - smooth(s.k * 2.5 - 1.5),
        _ => 0.0,
    };
    let bash = match (s.act, slam) {
        (Act::Windup, false) => -smooth(s.k * 1.4),
        (Act::Strike, false) => 1.0,
        (Act::Recover, false) => 1.0 - smooth(s.k * 2.0),
        _ => 0.0,
    };
    let heave = (s.clock * 1.4).sin();
    let reel = if s.act == Act::Reel { 1.0 - s.k } else { 0.0 };
    let crouch = 0.25 * swing.max(0.0) + 0.12 * reel;
    let hips = s.root.child(vec3(0.06 * s.sway, 0.78 - crouch, -0.05), Quat::from_rotation_z(0.05 * s.sway));
    let pitch = 0.12 + 0.5 * swing + 0.12 * bash - 0.4 * reel + s.vel.y * 0.03;
    let chest = hips.child(vec3(0.05 * s.sway, 0.92 + 0.025 * heave, 0.02 + 0.25 * swing.max(0.0)), Quat::from_rotation_x(pitch));
    j[PELVIS] = hips;
    j[BELLY] = Joint::new(hips.pos.lerp(chest.pos, 0.42), hips.rot.slerp(chest.rot, 0.5));
    j[TORSO] = chest;
    j[HEAD] = s.head(chest, vec3(0.0, 0.42, 0.42));

    for (k, side) in SIDES.into_iter().enumerate() {
        j[PAULDRON + k] = chest.child(vec3(0.82 * side, 0.36 + 0.03 * heave, 0.0), Quat::from_rotation_z(-0.1 * side));
        let shoulder = chest.point(vec3(0.82 * side, 0.15, 0.0));
        let hand = fist_target(s, side, swing, bash, heave);
        let mid = elbow(shoulder, hand, 0.62, 0.66, s.root.rot * vec3(side * 1.2, -0.2, -0.8));
        j[UPPER + k] = segment(shoulder, mid, s.root.rot * Vec3::Z);
        j[FORE + k] = segment(mid, hand, s.root.rot * Vec3::Z);
        j[FIST + k] = Joint::new(hand, basis(mid - hand + Vec3::Y * 0.4, s.root.rot * Vec3::Z));
        j[FOOT + k] = Joint::new(s.feet[k] + Vec3::Y * 0.26, s.root.rot * Quat::from_rotation_y(0.18 * side));
    }
    let guard = j[FIST];
    let tilt = Quat::from_rotation_x(-0.1 + 0.6 * swing.min(0.0) + 0.9 * swing.max(0.0));
    j[SHIELD] = Joint::new(guard.pos + s.root.rot * vec3(-0.28 * (1.0 - swing.abs()), 0.1, 0.42), s.root.rot * tilt);
    j
}

/// Left hand carries the shield in front; the right one hangs like a hammer. Both rise for the slam.
fn fist_target(s: &Stance, side: f32, swing: f32, bash: f32, heave: f32) -> Vec3 {
    let left = side > 0.0;
    let guard = left && s.shield;
    let rest = if guard { vec3(0.42, 1.12 + 0.02 * heave, 0.78) } else { vec3(1.05 * side, 0.72 + 0.03 * heave, 0.2 - s.vel.y * 0.1 * s.sway * side) };
    let raised = vec3(0.55 * side, 2.95, -0.05);
    let smashed = vec3(0.5 * side, 0.36, 1.75);
    let slam = if swing < 0.0 { rest.lerp(raised, -swing) } else { rest.lerp(smashed, swing) };
    // During the downswing both ends of the arc are blended so the fists travel over the head and not through the chest.
    let arc = if s.act == Act::Strike && s.attack == Attack::Slam { raised.lerp(smashed, (swing + 1.0) * 0.5) + Vec3::Z * 0.7 * (1.0 - swing * swing) } else { slam };
    let push = if left { Vec3::Z * 0.75 * bash } else { Vec3::Z * -0.25 * bash };
    s.root.point(arc + push)
}
