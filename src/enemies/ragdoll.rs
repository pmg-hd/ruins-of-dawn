//! Bodies that fall over by themselves: a handful of points held together by bones of fixed length, which hit the floor, the walls and the
//! furniture of the level. The skeleton takes its turns from them. What a hand lets go of falls the same way.
use crate::{character::{model::Model, skeleton::Skeleton}, types::*, world::physics::Physics};

const GRAVITY: f32 = 14.0;
/// Rounds in which the bones pull their ends back into place.
const ROUNDS: usize = 10;
/// Speed along the floor that is left after a second of sliding, and off it after a hit.
const GRIP: f32 = 0.0015;
const BOUNCE: f32 = 0.18;
/// Seconds in which the muscles give way.
const TONE: f32 = 0.35;
/// Below this speed for a while nothing moves any more.
const STILL: f32 = 0.06;

#[derive(Clone, Copy)]
enum Hold {
    Exactly,
    /// Joints that do not close any further.
    AtLeast,
    /// Pose of the last moment on its feet, for as long as there are muscles.
    Tone,
}
#[derive(Clone, Copy)]
struct Link {
    a: usize,
    b: usize,
    len: f32,
    hold: Hold,
}

#[derive(Default)]
struct Points {
    at: Vec<Vec3>,
    was: Vec<Vec3>,
    radius: Vec<f32>,
    links: Vec<Link>,
    age: f32,
    calm: f32,
}

impl Points {
    fn add(&mut self, at: Vec3, vel: Vec3, radius: f32) -> usize {
        self.at.push(at);
        self.was.push(at - vel / 60.0);
        self.radius.push(radius);
        self.at.len() - 1
    }
    fn link(&mut self, a: usize, b: usize, len: f32, hold: Hold) {
        self.links.push(Link { a, b, len, hold });
    }
    fn speed(&self, dt: f32) -> f32 {
        self.at.iter().zip(&self.was).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max) / dt
    }

    /// One step. False once everything lies still.
    fn step(&mut self, dt: f32, ph: &Physics, more: impl Fn(&mut [Vec3])) -> bool {
        if self.calm > 0.4 {
            return false;
        }
        self.age += dt;
        let from = self.at.clone();
        for (at, was) in self.at.iter_mut().zip(&self.was) {
            // Nothing in a street falls faster than this, and nobody flies away.
            *at += ((*at - *was) * 0.994).clamp_length_max(14.0 * dt) + Vec3::NEG_Y * (GRAVITY * dt * dt);
        }
        let tone = 0.5 * (1.0 - self.age / TONE).max(0.0);
        for _ in 0..ROUNDS {
            for l in &self.links {
                let d = self.at[l.b] - self.at[l.a];
                let now = d.length().max(1e-4);
                let share = match l.hold {
                    Hold::Exactly => 1.0,
                    Hold::AtLeast if now < l.len => 0.6,
                    Hold::AtLeast => 0.0,
                    Hold::Tone => tone * 0.3,
                };
                let push = d * (0.5 * share * (now - l.len) / now);
                self.at[l.a] += push;
                self.at[l.b] -= push;
            }
            more(&mut self.at);
        }
        for k in 0..self.at.len() {
            let (at, hit) = slide(ph, from[k], self.at[k], self.radius[k]);
            let mut vel = at - from[k];
            if let Some(n) = hit {
                let into = (self.at[k] - from[k]).dot(n).min(0.0);
                vel = vel.reject_from(n) * GRIP.powf(dt) - n * (into * BOUNCE);
            }
            self.at[k] = at;
            self.was[k] = at - vel;
        }
        self.calm = if self.speed(dt) < STILL { self.calm + dt } else { 0.0 };
        true
    }
}

/// Way of a ball that slides along what it hits, and the direction of that surface.
fn slide(ph: &Physics, from: Vec3, to: Vec3, r: f32) -> (Vec3, Option<Vec3>) {
    const GAP: f32 = 0.004;
    let (mut at, mut left, mut hit) = (from, to - from, None);
    for _ in 0..3 {
        let len = left.length();
        if len < 1e-5 {
            break;
        }
        let dir = left / len;
        let Some(h) = ph.sphere_cast(at, dir, r, len + GAP) else {
            at += left;
            break;
        };
        // A limb may begin inside of something: then it only has to find its way out.
        if h.t <= 0.0 && left.dot(h.normal) >= 0.0 {
            at += left;
            break;
        }
        let way = (h.t - GAP).max(0.0);
        at += dir * way;
        if h.t <= 0.0 {
            at += h.normal * 0.01;
        }
        left = (left - dir * way).reject_from(h.normal);
        hit = Some(h.normal);
    }
    (at, hit)
}

/// Points of the body. The pairs go left, right.
const SHOULDERS: usize = 0;
const HIPS: usize = 2;
const ELBOWS: usize = 4;
const HANDS: usize = 6;
const KNEES: usize = 8;
const ANKLES: usize = 10;
const TOES: usize = 12;
const HEAD: usize = 14;
/// Joint and thickness of each one. The head has its point in the middle of the skull.
const BODY: [(&str, f32); 15] = [
    ("leftUpperArm", 0.10), ("rightUpperArm", 0.10), ("leftUpperLeg", 0.12), ("rightUpperLeg", 0.12), ("leftLowerArm", 0.055), ("rightLowerArm", 0.055), ("leftHand", 0.05),
    ("rightHand", 0.05), ("leftLowerLeg", 0.07), ("rightLowerLeg", 0.07), ("leftFoot", 0.06), ("rightFoot", 0.06), ("leftToes", 0.035), ("rightToes", 0.035), ("head", 0.11),
];
const SKULL: Vec3 = Vec3::new(0.0, 0.10, 0.01);

/// What a joint does with the points.
#[derive(Clone, Copy)]
enum Drive {
    /// Keeps its turn against the joint before.
    Rest,
    /// Follows the pelvis (0) up to the shoulders (1).
    Trunk(f32),
    /// Points from one place to another.
    Bone { from: usize, to: usize },
    Neck,
}

pub struct Ragdoll {
    points: Points,
    drives: Vec<Drive>,
    /// Turn of every joint against its parent.
    locals: Vec<Quat>,
    /// From the middle of both hip joints to the root, in the space of the pelvis.
    root: Vec3,
    /// Turn of the trunk that belongs to its points at rest.
    square: [Quat; 2],
    rest: Vec<Vec3>,
}

/// Turn whose X runs along `side` (to the left of the body) and whose Y is as close to `up` as that allows.
fn frame(side: Vec3, up: Vec3) -> Quat {
    let x = side.normalize_or(Vec3::X);
    let y = up.reject_from(x).normalize_or(x.any_orthonormal_vector());
    Quat::from_mat3(&glam::Mat3::from_cols(x, y, x.cross(y)))
}
/// Turns of pelvis and shoulders.
fn trunk(p: &[Vec3]) -> [Quat; 2] {
    let up = (p[SHOULDERS] + p[SHOULDERS + 1] - p[HIPS] - p[HIPS + 1]) * 0.5;
    [frame(p[HIPS] - p[HIPS + 1], up), frame(p[SHOULDERS] - p[SHOULDERS + 1], up)]
}

impl Ragdoll {
    /// Takes over from `s`. `vel` is the way of the whole body and `blow` what hit it, both in metres per second.
    pub fn new(model: &Model, s: &Skeleton, vel: Vec3, blow: Vec3) -> Self {
        let joints = BODY.map(|(name, _)| model.joint(name).unwrap_or(0));
        let rest: Vec<Vec3> = (0..BODY.len()).map(|k| s.rest(joints[k]) + if k == HEAD { SKULL } else { Vec3::ZERO }).collect();
        let mut points = Points::default();
        for (k, (_, r)) in BODY.iter().enumerate() {
            // Hit in the chest: the head and the shoulders go first, and the feet stay behind.
            let share = match k {
                HEAD => 1.0,
                _ if k < HIPS => 1.0,
                _ if k < ELBOWS => 0.45,
                _ if k < KNEES => 0.7,
                _ => 0.0,
            };
            points.add(s.point(joints[k], rest[k]), vel + blow * share, *r);
        }
        let len = |a: usize, b: usize| rest[a].distance(rest[b]);
        let now: Vec<Vec3> = points.at.clone();
        let mut exact = |a: usize, b: usize| points.link(a, b, len(a, b), Hold::Exactly);
        for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3), (0, 3), (1, 2)] {
            exact(a, b);
        }
        for h in 0..2 {
            exact(HEAD, SHOULDERS + h);
            for (a, b) in [(SHOULDERS, ELBOWS), (ELBOWS, HANDS), (HIPS, KNEES), (KNEES, ANKLES), (ANKLES, TOES)] {
                exact(a + h, b + h);
            }
        }
        for h in 0..2 {
            let other = 1 - h;
            for (a, b, share) in [
                (HEAD, HIPS + h, 0.88), (SHOULDERS + h, HANDS + h, 0.42), (HIPS + h, ANKLES + h, 0.45), (SHOULDERS + h, KNEES + h, 0.45), (KNEES + h, TOES + h, 0.88),
                (HIPS + other, KNEES + h, 0.9),
            ] {
                points.link(a, b, len(a, b) * share, Hold::AtLeast);
            }
            for (a, b, least) in [(HANDS + h, HIPS + h, 0.18), (HANDS + h, HIPS + other, 0.18), (ELBOWS + h, HIPS + h, 0.2), (HANDS + h, HEAD, 0.2), (ELBOWS + h, SHOULDERS + other, 0.3)] {
                points.link(a, b, least, Hold::AtLeast);
            }
            for (a, b) in [(SHOULDERS, HANDS), (HIPS, ANKLES), (SHOULDERS, KNEES)] {
                points.link(a + h, b + h, now[a + h].distance(now[b + h]), Hold::Tone);
            }
        }
        for (a, b, least) in [(KNEES, KNEES + 1, 0.17), (ANKLES, ANKLES + 1, 0.15), (HANDS, HANDS + 1, 0.12)] {
            points.link(a, b, least, Hold::AtLeast);
        }

        let n = model.joints.len();
        let mut drives = vec![Drive::Rest; n];
        for (name, k) in [("hips", 0.0), ("spine", 0.33), ("chest", 0.67), ("upperChest", 1.0)] {
            drives[model.joint(name).unwrap_or(0)] = Drive::Trunk(k);
        }
        for h in 0..2 {
            for (a, b) in [(SHOULDERS, ELBOWS), (ELBOWS, HANDS), (HIPS, KNEES), (KNEES, ANKLES), (ANKLES, TOES)] {
                drives[joints[a + h]] = Drive::Bone { from: a + h, to: b + h };
            }
        }
        drives[model.joint("neck").unwrap_or(0)] = Drive::Neck;
        let locals = (0..n).map(|i| s.parent(i).map_or(s.rot(i), |p| s.rot(p).inverse() * s.rot(i))).collect();
        let square = trunk(&rest);
        let root = s.rest(0) - (rest[HIPS] + rest[HIPS + 1]) * 0.5;
        Self { points, drives, locals, root, square, rest }
    }

    pub fn advance(&mut self, dt: f32, ph: &Physics) {
        self.points.step(dt, ph, |p| {
            let ahead = trunk(p)[0] * Vec3::Z;
            for h in 0..2 {
                // Knees only bend forward.
                let (hip, knee, ankle) = (p[HIPS + h], p[KNEES + h], p[ANKLES + h]);
                let bend = (knee - (hip + ankle) * 0.5).dot(ahead);
                if bend < 0.01 {
                    let fix = ahead * ((0.01 - bend) * 0.3);
                    p[KNEES + h] += fix;
                    p[HIPS + h] -= fix * 0.5;
                    p[ANKLES + h] -= fix * 0.5;
                }
                // And thighs hardly go back.
                let back = (knee - hip).dot(ahead) + 0.10;
                if back < 0.0 {
                    p[KNEES + h] -= ahead * (back * 0.3);
                    p[HIPS + h] += ahead * (back * 0.3);
                }
            }
        });
    }

    /// Puts the skeleton where the points are.
    pub fn pose(&mut self, s: &mut Skeleton) {
        let p = &self.points.at;
        let now = trunk(p);
        let [pelvis, top] = [0, 1].map(|k| now[k] * self.square[k].inverse());
        for i in 0..self.drives.len() {
            let (mut at, parent) = s.follow(i);
            if s.parent(i).is_none() {
                at = (p[HIPS] + p[HIPS + 1]) * 0.5 + pelvis * self.root;
            }
            let base = if s.parent(i).is_some() { parent * self.locals[i] } else { self.locals[i] };
            let towards = |rest: Vec3, goal: Vec3| Quat::from_rotation_arc((base * rest).normalize_or(Vec3::Y), goal.normalize_or(Vec3::Y)) * base;
            let rot = match self.drives[i] {
                Drive::Rest => base,
                Drive::Trunk(k) => pelvis.slerp(top, k),
                Drive::Bone { from, to } => towards(self.rest[to] - self.rest[from], p[to] - p[from]),
                Drive::Neck => towards(self.rest[HEAD] - s.rest(i), p[HEAD] - at),
            }
            .normalize();
            s.set(i, at, rot);
            self.locals[i] = if s.parent(i).is_some() { (parent.inverse() * rot).normalize() } else { rot };
        }
    }

    #[cfg(test)]
    pub fn points(&self) -> impl Iterator<Item = (Vec3, f32)> {
        self.points.at.iter().copied().zip(self.points.radius.iter().copied())
    }
    #[cfg(test)]
    pub fn still(&self) -> bool {
        self.points.calm > 0.4
    }
}

/// Weapon that fell out of a hand: a stick with two thick ends.
pub struct Dropped {
    points: Points,
    rot: Quat,
    /// Both ends in the space of the weapon.
    ends: [Vec3; 2],
}

impl Dropped {
    pub fn new(at: Mat4, ends: [Vec3; 2], vel: Vec3) -> Self {
        let (_, rot, _) = at.to_scale_rotation_translation();
        let mut points = Points::default();
        for (e, spin) in ends.into_iter().zip([0.6, 1.3]) {
            points.add(at.transform_point3(e), vel * spin, 0.025);
        }
        points.link(0, 1, ends[0].distance(ends[1]), Hold::Exactly);
        Self { points, rot, ends }
    }
    pub fn advance(&mut self, dt: f32, ph: &Physics) {
        self.points.step(dt, ph, |_| {});
        let (a, b) = (self.points.at[0], self.points.at[1]);
        let turn = Quat::from_rotation_arc((self.rot * (self.ends[1] - self.ends[0])).normalize_or(Vec3::Y), (b - a).normalize_or(Vec3::Y));
        self.rot = (turn * self.rot).normalize();
    }
    pub fn mat(&self) -> Mat4 {
        let mid = (self.points.at[0] + self.points.at[1]) * 0.5;
        Mat4::from_rotation_translation(self.rot, mid - self.rot * ((self.ends[0] + self.ends[1]) * 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets, world::physics::Surface};

    const DT: f32 = 1.0 / 60.0;

    fn room() -> Physics {
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -1.0, 0.0), vec3(20.0, 1.0, 20.0), Quat::IDENTITY, Surface::Stone);
        ph.add_box(vec3(0.0, 2.0, 2.0), vec3(20.0, 2.0, 0.5), Quat::IDENTITY, Surface::Stone);
        ph.add_box(vec3(-2.0, 0.5, 0.0), vec3(0.5, 0.5, 0.5), Quat::from_rotation_y(0.5), Surface::Stone);
        ph.step(DT);
        ph
    }

    #[test]
    fn a_body_falls_lies_down_and_stays_in_one_piece() {
        let ph = room();
        for name in ["thug", "gunner", "captain"] {
            let model = Model::parse(assets::load(&format!("raiders/{name}.bin"))).expect(name);
            for k in 0..8 {
                let mut s = Skeleton::new(&model);
                s.pose(Vec3::Y * 0.02, Quat::from_rotation_y(k as f32), &Pose::default());
                let blow = Quat::from_rotation_y(k as f32 * 0.785) * Vec3::Z * 3.4 + Vec3::Y * 0.9;
                let mut d = Ragdoll::new(&model, &s, blow * 0.4, blow);
                let places = |s: &Skeleton| -> Vec<Vec3> { (0..model.joints.len()).map(|i| s.world(i).w_axis.truncate()).collect() };
                let (mut slept, mut before) = (None, places(&s));
                for n in 0..240 {
                    d.advance(DT, &ph);
                    d.pose(&mut s);
                    let now = places(&s);
                    let jump = now.iter().zip(&before).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                    assert!(now.iter().all(|m| m.is_finite()) && jump < 0.45, "{name} {k}: jumps {jump} m in step {n}");
                    before = now;
                    slept = slept.or_else(|| d.still().then_some(n));
                }
                for (p, r) in d.points() {
                    assert!(p.y > r - 0.03 && p.z < 1.5 - r + 0.03, "{name} {k}: {p} is inside of something");
                }
                let head = s.world(model.joint("head").unwrap()).w_axis.y;
                assert!(head < 1.25, "{name} {k}: the head stays at {head}");
                for l in d.points.links.iter().filter(|l| matches!(l.hold, Hold::Exactly)) {
                    let len = d.points.at[l.a].distance(d.points.at[l.b]);
                    assert!((len - l.len).abs() < 0.05, "{name} {k}: a bone of {} m became {len}", l.len);
                }
                println!("{name} {k}: head at {head:.2}, still after {slept:?}");
            }
        }
    }

    #[test]
    fn what_is_dropped_ends_up_flat_on_the_floor() {
        let ph = room();
        let mut d = Dropped::new(Mat4::from_translation(vec3(0.5, 1.2, 0.0)), [Vec3::Y * -0.1, Vec3::Y * 0.5], vec3(0.5, 0.0, -1.0));
        (0..240).for_each(|_| d.advance(DT, &ph));
        let m = d.mat();
        assert!(m.y_axis.y.abs() < 0.1 && (0.0..0.1).contains(&m.w_axis.y), "{m}");
    }
}
