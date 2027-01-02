//! Carriage of a big cat: where every part of its body is for a given crouch, turn of the spine, look and place of the paws.
//! The stone jaguar, its cubs and the living one share it and only differ in their `Build`.
//! Local axes: +Z forward, +X left, +Y up. Lengths are those of the great idol, 2.6 m at the shoulder; `Build::size` scales them.
use super::{
    rig::{Joint, basis, elbow, smooth},
    steer::{angle_diff, flat},
};
use crate::types::*;
use std::f32::consts::PI;

/// Piece indices, shared with `models::jaguar`.
pub mod piece {
    pub const CHEST: usize = 0;
    pub const LOINS: usize = 1;
    pub const HIPS: usize = 2;
    pub const NECK: usize = 3;
    pub const HEAD: usize = 4;
    pub const JAW: usize = 5;
    pub const TAIL: usize = 6;
    pub const TAILS: usize = 4;
    pub const UPPER: usize = 10; // left, right, as all the limbs
    pub const FORE: usize = 12;
    pub const PAW: usize = 14;
    pub const THIGH: usize = 16;
    pub const SHIN: usize = 18;
    pub const FOOT: usize = 20;
    pub const COUNT: usize = 22;
}
use piece::*;

pub const SIDES: [f32; 2] = [1.0, -1.0];

/// Proportions.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub size: f32,
    pub leg: f32,
    pub head: f32,
    pub paw: f32,
    /// Thickness of trunk and limbs.
    pub girth: f32,
}
pub const IDOL: Build = Build { size: 1.0, leg: 1.0, head: 1.12, paw: 1.0, girth: 1.14 };
/// Big head, big paws, short legs.
pub const CUB: Build = Build { size: 0.30, leg: 0.86, head: 1.42, paw: 1.24, girth: 1.24 };
/// Flesh and blood: lean.
pub const LIVING: Build = Build { size: 0.285, leg: 1.0, head: 0.92, paw: 0.9, girth: 0.86 };

const CHEST_HIGH: f32 = 1.80;
const HIPS_HIGH: f32 = 1.84;
const SPINE: f32 = 2.30;
const HIPS_BACK: f32 = -1.45;
pub const NECK_AT: Vec3 = Vec3::new(0.0, 0.24, 0.66);
pub const NECK_LONG: f32 = 0.66;
pub const SHOULDER: Vec3 = Vec3::new(0.42, -0.05, 0.38);
pub const HIP: Vec3 = Vec3::new(0.36, -0.02, -0.10);
pub const TAIL_AT: Vec3 = Vec3::new(0.0, 0.26, -0.60);
pub const TAIL_LONG: [f32; TAILS] = [0.66, 0.62, 0.58, 0.52];
/// Upper and lower part of the front leg, then of the hind leg.
pub const FRONT: [f32; 2] = [0.78, 0.80];
pub const HIND: [f32; 2] = [0.86, 0.86];
/// Height of the wrist over the sole, and place of the hock from the hind paw.
pub const WRIST: f32 = 0.27;
pub const HOCK: Vec3 = Vec3::new(0.0, 0.60, -0.34);
pub const JAW_AT: Vec3 = Vec3::new(0.0, -0.10, 0.24);

impl Build {
    /// Places of the paws of a cat that stands still: front left, front right, hind left, hind right.
    pub fn stand(&self, root: Joint) -> [Vec3; 4] {
        [(0.42, 1.20), (-0.42, 1.20), (0.40, -1.52), (-0.40, -1.52)].map(|(x, z)| root.point(vec3(x, 0.0, z) * self.size))
    }
    fn reach(&self, k: usize) -> ([f32; 2], f32) {
        let leg = self.leg * self.size;
        let long = if k < 2 { FRONT } else { HIND };
        (long.map(|l| l * leg), leg)
    }
}

/// What the whole body does.
#[derive(Clone, Copy, Debug)]
pub struct Carriage {
    /// On the floor, under the middle of the body.
    pub root: Joint,
    /// Height of the shoulders and of the hips: 1 standing, 0.5 pressed to the floor.
    pub front: f32,
    pub rear: f32,
    /// Lifts the chest around the hips, in radians.
    pub lift: f32,
    /// Shifts the whole trunk forward over the paws, in metres.
    pub lean: f32,
    pub roll: f32,
    /// Sideways curve of the spine, positive to its left.
    pub bend: f32,
    /// Humps the back.
    pub arch: f32,
    /// World point that the eyes follow, and how much they do.
    pub look: Vec3,
    pub heed: f32,
    /// Extra pitch (down) and roll of the head, and height of the neck.
    pub nod: f32,
    pub tilt: f32,
    pub neck: f32,
    pub jaw: f32,
    /// Lift, side and curl of the tail.
    pub tail: Vec3,
    pub paws: [Vec3; 4],
    /// Pitch of each paw: positive points the toes down.
    pub toes: [f32; 4],
}
impl Default for Carriage {
    fn default() -> Self {
        Self {
            root: Joint::default(), front: 1.0, rear: 1.0, lift: 0.0, lean: 0.0, roll: 0.0, bend: 0.0, arch: 0.0, look: Vec3::ZERO, heed: 0.0, nod: 0.0, tilt: 0.0,
            neck: 0.35, jaw: 0.0, tail: Vec3::ZERO, paws: [Vec3::ZERO; 4], toes: [0.0; 4],
        }
    }
}

impl Carriage {
    /// Goes a part of the way towards another carriage. The place of the body itself is never late.
    pub fn ease(&mut self, to: &Self, k: f32) {
        let mix = |a: &mut f32, b: f32| *a += (b - *a) * k;
        self.root = to.root;
        for (a, b) in [
            (&mut self.front, to.front), (&mut self.rear, to.rear), (&mut self.lift, to.lift), (&mut self.lean, to.lean), (&mut self.roll, to.roll),
            (&mut self.bend, to.bend), (&mut self.arch, to.arch), (&mut self.heed, to.heed), (&mut self.nod, to.nod), (&mut self.tilt, to.tilt),
            (&mut self.neck, to.neck), (&mut self.jaw, to.jaw),
        ] {
            mix(a, b);
        }
        self.look += (to.look - self.look) * k;
        self.tail += (to.tail - self.tail) * k;
        self.paws = to.paws;
        for n in 0..4 {
            mix(&mut self.toes[n], to.toes[n]);
        }
    }
}

/// Joint at the upper end of a limb that runs down its -Y.
fn limb(a: Vec3, b: Vec3, front: Vec3) -> Joint {
    Joint::new(a, basis(a - b, front))
}

pub fn pose(b: &Build, c: &Carriage) -> Vec<Joint> {
    let mut j = vec![Joint::default(); COUNT];
    let s = b.size;
    let up = |x: f32| Quat::from_rotation_x(-x);
    let (hf, hr) = (CHEST_HIGH * b.leg * c.front, HIPS_HIGH * b.leg * c.rear);
    let roll = Quat::from_rotation_z(c.roll);
    let pitch = c.lift + ((hf - hr) / SPINE).clamp(-0.9, 0.9).asin();
    let hips = c.root.point(vec3(0.0, hr, HIPS_BACK + c.lean) * s);
    // The spine is an arc: its two ends turn apart.
    let spine = c.root.rot * up(pitch);
    let chest = hips + spine * vec3((c.bend * 0.5).sin() * SPINE * 0.18, 0.0, SPINE) * s;
    let turn = |k: f32| spine * Quat::from_rotation_y(c.bend * k) * roll;
    j[CHEST] = Joint::new(chest, turn(0.55) * up(-c.arch * 0.35));
    j[HIPS] = Joint::new(hips, turn(-0.55) * up(c.arch * 0.45 - c.lift * 0.25));
    let middle = j[HIPS].point(vec3(0.0, 0.0, 0.62) * s).lerp(j[CHEST].point(vec3(0.0, 0.0, -0.58) * s), 0.5);
    j[LOINS] = Joint::new(middle + spine * Vec3::Y * (0.02 + 0.3 * c.arch) * s, j[HIPS].rot.slerp(j[CHEST].rot, 0.5));

    // The neck carries the head level whatever the chest does, within reason.
    let neck_at = j[CHEST].point(NECK_AT * s);
    let level = c.root.rot * Quat::from_rotation_y(c.bend * 0.5);
    let neck = j[CHEST].rot.slerp(level, 0.6);
    let to = (c.look - neck_at).normalize_or(c.root.rot * Vec3::Z);
    let local = neck.inverse() * to;
    let (yaw, drop) = (local.x.atan2(local.z).clamp(-1.25, 1.25) * c.heed, (-local.y).atan2(vec2(local.x, local.z).length()).clamp(-0.6, 0.9) * c.heed);
    j[NECK] = Joint::new(neck_at, neck * Quat::from_rotation_y(yaw * 0.45) * up(c.neck - drop * 0.35));
    let head_at = j[NECK].point(vec3(0.0, 0.0, NECK_LONG) * s);
    let head = neck * Quat::from_rotation_y(yaw) * up(-(drop + c.nod)) * Quat::from_rotation_z(c.tilt);
    j[HEAD] = Joint::new(head_at, head);
    j[JAW] = j[HEAD].child(JAW_AT * s * b.head, Quat::from_rotation_x(c.jaw));

    // It hangs in an S: back from the hips, and up again towards the tip.
    let mut at = j[HIPS].child(TAIL_AT * s, up(-0.15 - c.tail.x));
    for n in 0..TAILS {
        j[TAIL + n] = at;
        at = at.child(vec3(0.0, 0.0, -TAIL_LONG[n] * s), up(-c.tail.z * (0.35 + 0.6 * n as f32)) * Quat::from_rotation_y(c.tail.y * (0.5 + 0.4 * n as f32)));
    }

    for k in 0..4 {
        let (side, w) = (SIDES[k % 2], k % 2);
        let (long, leg) = b.reach(k);
        let ground = c.root.rot * Quat::from_rotation_x(c.toes[k]);
        let front = k < 2;
        let at = |p: Vec3| vec3(p.x * side, p.y, p.z) * s;
        let (top, foot) = if front { (j[CHEST].point(at(SHOULDER)), Joint::new(c.paws[k] + ground * (Vec3::Y * WRIST * leg), ground)) } else { (j[HIPS].point(at(HIP)), Joint::new(c.paws[k] + ground * (HOCK * leg), ground)) };
        // A paw never leaves its leg.
        let foot = Joint::new(top + (foot.pos - top).clamp_length_max((long[0] + long[1]) * 0.995), foot.rot);
        // Elbows point back, knees forward; both a little outwards.
        let pole = if front { vec3(0.25 * side, 0.1, -1.0) } else { vec3(0.3 * side, 0.2, 1.0) };
        let rot = if front { j[CHEST].rot } else { j[HIPS].rot };
        let mid = elbow(top, foot.pos, long[0], long[1], rot * pole);
        let ahead = rot * Vec3::Z;
        let (upper, lower, end) = if front { (UPPER + w, FORE + w, PAW + w) } else { (THIGH + w, SHIN + w, FOOT + w) };
        j[upper] = limb(top, mid, ahead);
        j[lower] = limb(mid, foot.pos, ahead);
        j[end] = foot;
    }
    j
}

/// Paws that stay where they stand: each one lifts, swings and lands in its turn, at a walk, a trot or a gallop.
#[derive(Clone, Debug)]
pub struct Paws {
    pub at: [Vec3; 4],
    from: [Vec3; 4],
    up: [bool; 4],
    phase: f32,
}
impl Paws {
    pub fn new(at: [Vec3; 4]) -> Self {
        Self { at, from: at, up: [false; 4], phase: 0.0 }
    }
    /// Puts them there at once, for leaps and blows.
    pub fn set(&mut self, k: usize, at: Vec3) {
        (self.at[k], self.from[k], self.up[k]) = (at, at, false);
    }
    /// One step of the gait. `ideal` is where they would stand; returns the paw that lands.
    pub fn walk(&mut self, dt: f32, size: f32, ideal: [Vec3; 4], vel: Vec3) -> Option<usize> {
        let speed = flat(vel).length() / size;
        let off = (0..4).map(|k| flat(ideal[k] - self.at[k]).length()).fold(0.0, f32::max) / size;
        let run = smooth((speed - 4.5) / 4.0);
        if speed < 0.25 && off < 0.3 && !self.up.contains(&true) {
            return None;
        }
        // Each leg covers the way of one stride; the faster, the longer.
        let stride = (1.5 + speed * 0.42).min(5.2);
        let rate = (speed / stride).max(0.95) / size.sqrt().max(0.5);
        self.phase = (self.phase + dt * rate).fract();
        let share = 0.38 + 0.27 * run;
        // Lateral sequence of a walk, two and two in a gallop.
        const WALK: [f32; 4] = [0.75, 0.25, 0.0, 0.5];
        const GALLOP: [f32; 4] = [0.45, 0.57, 0.0, 0.12];
        let mut landed = None;
        for k in 0..4 {
            let offset = WALK[k] + (GALLOP[k] - WALK[k]) * run;
            let p = (self.phase + 1.0 - offset).fract();
            if p >= share {
                if self.up[k] {
                    self.up[k] = false;
                    landed = Some(k);
                }
                continue;
            }
            let u = p / share;
            if !self.up[k] {
                // Too late to start: it waits for its next turn.
                if u > 0.25 {
                    continue;
                }
                (self.up[k], self.from[k]) = (true, self.at[k]);
            }
            let ahead = flat(vel) * ((1.0 - u) * share + (1.0 - share) * 0.5) / rate;
            let goal = ideal[k] + ahead;
            let high = (0.20 + 0.25 * run) * size * (u * PI).sin();
            self.at[k] = self.from[k].lerp(goal, smooth(u)) + Vec3::Y * high;
        }
        landed
    }
}

/// How far the body has to turn to look at a place: for legs and spine that anticipate.
pub fn bearing(root: Joint, yaw: f32, at: Vec3) -> f32 {
    angle_diff(yaw, dir_yaw(at - root.pos))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_still_the_paws_are_on_the_floor_and_the_legs_reach_them() {
        for b in [IDOL, CUB, LIVING] {
            let root = Joint::new(vec3(3.0, 1.0, -2.0), Quat::from_rotation_y(0.7));
            let c = Carriage { root, paws: b.stand(root), look: root.point(Vec3::Z * 9.0 + Vec3::Y), heed: 1.0, ..Default::default() };
            let j = pose(&b, &c);
            for k in 0..2 {
                let sole = j[PAW + k].point(vec3(0.0, -WRIST * b.leg * b.size, 0.0));
                assert!((sole.y - 1.0).abs() < 1e-3);
                let (elbow, wrist) = (j[FORE + k].pos, j[PAW + k].pos);
                assert!((elbow.distance(wrist) - FRONT[1] * b.leg * b.size).abs() < 0.02, "the leg falls short");
                assert!((j[SHIN + k].pos.distance(j[FOOT + k].pos) - HIND[1] * b.leg * b.size).abs() < 0.02);
            }
            assert!(j[HEAD].pos.y > j[CHEST].pos.y, "proud");
        }
    }

    #[test]
    fn paws_do_not_slide_while_they_carry() {
        let b = IDOL;
        let mut root = Joint::default();
        let mut paws = Paws::new(b.stand(root));
        for speed in [1.2, 3.0, 9.0] {
            let mut steps = 0;
            for _ in 0..240 {
                let vel = Vec3::Z * speed;
                root.pos += vel / 60.0;
                let before = paws.at;
                steps += u32::from(paws.walk(1.0 / 60.0, b.size, b.stand(root), vel).is_some());
                for k in 0..4 {
                    assert!(paws.up[k] || before[k] == paws.at[k], "slides");
                    let gap = flat(paws.at[k] - b.stand(root)[k]).length();
                    assert!(gap < 0.9 + speed * 0.36, "paw {k} left {gap} m behind at {speed}");
                }
            }
            assert!(steps >= 6, "{steps}");
        }
    }
}
