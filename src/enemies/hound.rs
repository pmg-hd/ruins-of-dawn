//! Gait of the guard dogs. Legs move in the plane of the body: every joint is an angle around X, and the paws stay where they step.
use super::{
    guardian::{Guardian, Mode},
    rig::smooth,
    steer::angle_diff,
};
use crate::{character::{model::Model, skeleton::Skeleton}, types::*};
use std::f32::consts::{PI, TAU};

/// Height of the leap in the middle of its flight.
const LEAP: f32 = 0.55;
/// A beaten dog is thrown on its side, slides, and scrambles to its feet: seconds until it runs.
pub const TUMBLE: f32 = 1.1;
/// How far the hips may trail behind the head in a turn.
const TRAIL: f32 = 1.0;

/// Joints by name, in the order of `NAMES`.
const NAMES: [&str; 25] = [
    "hips", "spine", "chest", "neck", "head", "jaw", "tail0", "tail1", "tail2", "leftEar", "rightEar", "leftArm0", "leftArm1", "leftArm2", "rightArm0", "rightArm1",
    "rightArm2", "leftLeg0", "leftLeg1", "leftLeg2", "leftLeg3", "rightLeg0", "rightLeg1", "rightLeg2", "rightLeg3",
];
const ARMS: [usize; 2] = [11, 14];
const LEGS: [usize; 2] = [17, 21];

pub struct Gait {
    joints: [usize; NAMES.len()],
    clock: f32,
    /// Fraction of the current stride.
    phase: f32,
    speed: f32,
    /// Springs without overshoot: how low it crouches, how far it flies, how angry it is.
    crouch: f32,
    anger: f32,
    look: Vec2,
    /// Heading of the hips. The front goes where the guardian faces at once, the rest of the dog has to walk there.
    yaw: Option<f32>,
    /// How fast the hips turn, and how fast it walks sideways.
    turn: f32,
    drift: f32,
    bend: f32,
}

fn ease(x: &mut f32, goal: f32, rate: f32, dt: f32) {
    *x += (goal - *x) * (1.0 - (-dt * rate).exp());
}
/// Turn around X in the plane (z, y).
fn turned(p: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(p.x * c + p.y * s, p.y * c - p.x * s)
}
/// Angle around X that takes `from` to `to`.
fn between(from: Vec2, to: Vec2) -> f32 {
    -from.angle_to(to)
}

/// Angles of two bones, from their rest `a`-`b`-`c`, that take the end from a root at `at` to `goal`.
fn bend(a: Vec2, b: Vec2, c: Vec2, at: Vec2, goal: Vec2) -> [f32; 2] {
    let (u, l) = (b - a, c - b);
    let (lu, ll) = (u.length(), l.length());
    let to = goal - at;
    let d = to.length().clamp((lu - ll).abs() + 0.01, lu + ll - 0.002);
    let along = to.normalize_or(Vec2::NEG_Y);
    let x = (lu * lu - ll * ll + d * d) / (2.0 * d);
    let side = (c - a).perp_dot(u).signum();
    let knee = along * x + along.perp() * side * (lu * lu - x * x).max(0.0).sqrt();
    [between(u, knee), between(l, along * d - knee)]
}

/// From the middle of the dog to its paws, front and back.
const REACH: f32 = 0.34;

/// Angle of a leg to the side: the way of its step, or kicking in the air while the dog lies there.
fn splay(way: f32, down: f32, h: usize, clock: f32) -> f32 {
    let kick = (clock * 17.0 + h as f32 * 2.2).sin() * 0.22 * down;
    (way / 0.55).atan() * (1.0 - down) + kick
}

/// Place of a paw over its rest and its height, for a share `p` of the stride.
fn step(p: f32, duty: f32, reach: f32, lift: f32) -> (f32, f32) {
    let p = p.rem_euclid(1.0);
    if p < duty {
        return (reach * (1.0 - 2.0 * p / duty), 0.0);
    }
    let k = (p - duty) / (1.0 - duty);
    (reach * (2.0 * smooth(k) - 1.0), lift * (k * PI).sin())
}

impl Gait {
    pub fn new(model: &Model) -> Self {
        let joints = NAMES.map(|n| model.joint(n).unwrap_or(0));
        Self { joints, clock: 0.0, phase: 0.0, speed: 0.0, crouch: 0.0, anger: 0.0, look: Vec2::ZERO, yaw: None, turn: 0.0, drift: 0.0, bend: 0.0 }
    }

    pub fn advance(&mut self, dt: f32, g: &Guardian, player: Vec3, s: &mut Skeleton) {
        self.clock += dt;
        let time = g.timing();
        let (windup, flight) = match g.mode {
            Mode::Windup => (smooth(g.t / (time.windup * 0.6)), None),
            Mode::Strike => (0.0, Some((g.t / time.active).min(1.0))),
            _ => (0.0, None),
        };
        let hurt = if g.mode == Mode::Stagger { 1.0 - smooth(g.t / 1.0) } else { 0.0 };
        let forward = g.velocity().dot(yaw_dir(g.yaw));
        ease(&mut self.speed, forward, 14.0, dt);
        ease(&mut self.crouch, windup.max(hurt), 16.0, dt);
        ease(&mut self.anger, u8::from(g.hunting()) as f32, 6.0, dt);
        let before = self.yaw.unwrap_or(g.yaw);
        let lag = angle_diff(before, g.yaw).clamp(-TRAIL, TRAIL);
        let heading = g.yaw - lag * (-dt * 7.0).exp();
        self.yaw = Some(heading);
        let turn = if dt > 0.0 { angle_diff(before, heading) / dt } else { 0.0 };
        ease(&mut self.turn, turn.clamp(-6.0, 6.0), 14.0, dt);
        ease(&mut self.drift, g.velocity().dot(Quat::from_rotation_y(g.yaw) * Vec3::X), 14.0, dt);
        self.bend = lag * (-dt * 7.0).exp();
        // How far it lies on its side, and to which one.
        let down = if g.mode == Mode::Flee { smooth(g.t / 0.22) * (1.0 - smooth((g.t - TUMBLE * 0.6) / (TUMBLE * 0.4))) } else { 0.0 };
        let side = if g.id / 16 % 2 == 0 { 1.0 } else { -1.0 };

        // Trot, and from there on gallop.
        let ahead = self.speed.abs();
        let gallop = smooth((ahead - 4.0) / 1.6);
        // On the spot the paws still have a way to go: around the middle of the dog, or sideways.
        let v = ahead.max(vec3(self.speed, self.drift, self.turn * REACH).length());
        let going = smooth(v / 0.5);
        let rate = 1.25 + 0.22 * v.min(8.0);
        self.phase = (self.phase + dt * rate * going * if self.speed < -0.4 { -1.0 } else { 1.0 }).rem_euclid(1.0);
        let duty = 0.56 - 0.24 * gallop;
        let long = |v: f32, most: f32| (v * duty / rate * 0.5).clamp(-most, most) * going;
        let reach = long(ahead, 0.30 + 0.06 * gallop);
        let back = if self.speed < -0.4 { -1.0 } else { 1.0 };
        // Sideways: the front paws cross over to one side while the hind ones go to the other.
        let across = [REACH, -REACH].map(|z| long(self.drift + self.turn * z, 0.17) * back * (1.0 - 0.7 * gallop));
        let lift = (0.07 + 0.07 * gallop) * going;
        let wave = (self.phase * TAU).sin();

        // Trunk: pitch of hips, spine and chest, positive nose down.
        let bob = 0.012 * (self.clock * 2.6).sin() * (1.0 - going) * 0.4 + going * (1.0 - gallop) * 0.012 * (self.phase * TAU * 2.0).cos() + gallop * 0.035 * wave;
        let flex = gallop * 0.20 * (self.phase * TAU + 0.6).cos();
        let impact = if g.mode == Mode::Recover { (g.t * PI / 0.21).clamp(0., PI).sin() } else { 0. };
        let mut root = vec2(0.0, bob - 0.15 * self.crouch - impact * 0.058);
        let mut pitch = gallop * 0.07 * wave - 0.10 * self.crouch;
        let mut arched = [pitch, pitch + flex, pitch - 0.3 * flex + 0.27 * self.crouch + 0.13 * impact];
        let mut stretch = 0.0;
        if let Some(k) = flight {
            root.y += LEAP * (k * PI).sin();
            pitch = 0.55 * (k - 0.42);
            arched = [pitch, pitch - 0.08, pitch - 0.05];
            stretch = smooth(k * 3.0) * (1.0 - 0.6 * smooth((k - 0.7) / 0.3));
        }

        let rest = |k: usize| {
            let p = s.rest(self.joints[k]);
            vec2(p.z, p.y)
        };
        let mut turns = [Quat::IDENTITY; NAMES.len()];
        // World angles of the trunk become those of each joint against the one before.
        let bones = [0, 1, 2];
        let mut at = rest(0) + root;
        let mut places = [at; 3];
        for k in 1..3 {
            at += turned(rest(k) - rest(k - 1), arched[k - 1]);
            places[k] = at;
        }
        for k in bones {
            let side = Quat::from_rotation_y(if k == 0 { 0.0 } else { self.bend * 0.38 });
            turns[k] = side * Quat::from_rotation_x(arched[k] - if k > 0 { arched[k - 1] } else { 0.0 });
        }

        // Legs. A trot moves them in crossed pairs; a gallop first the hind ones, then the front ones.
        let mix = |trot: f32, run: f32| self.phase + trot + (run - trot) * gallop;
        for (h, first) in ARMS.into_iter().enumerate() {
            let p = mix([0.0, 0.5][h], [0.46, 0.60][h]);
            let (x, y) = step(p, duty, reach, lift);
            let out = splay(step(p, duty, across[0], 0.0).0, down, h, self.clock);
            let shoulder = places[2] + turned(rest(first) - rest(2), arched[2]);
            let wrist = rest(first + 2);
            let paws = wrist + vec2(x + 0.05 * self.crouch, y);
            let tuck = flight.map_or(0., |k| (k * PI).sin().powi(2));
            let paws = paws.lerp(shoulder + vec2(0.36 - 0.23 * tuck, -0.12 - 0.08 * tuck), stretch);
            let [a, b] = bend(rest(first), rest(first + 1), wrist, shoulder, paws);
            let flat = stretch * 0.9 + (y / 0.14) * 0.7;
            turns[first] = Quat::from_rotation_z(out) * Quat::from_rotation_x(a - arched[2]);
            turns[first + 1] = Quat::from_rotation_x(b - a);
            turns[first + 2] = Quat::from_rotation_x(flat - b);
        }
        for (h, first) in LEGS.into_iter().enumerate() {
            let p = mix([0.5, 0.0][h], [0.0, 0.14][h]);
            let (x, y) = step(p, duty, reach, lift);
            let out = splay(step(p, duty, across[1], 0.0).0, down, h, self.clock + 0.2);
            let hip = places[0] + turned(rest(first) - rest(0), arched[0]);
            // The hock rises before the paw leaves the floor.
            let heel = 0.25 * (-x / 0.3).clamp(-0.6, 1.0) * going + y * 3.0;
            let ball = rest(first + 3) + vec2(x + 0.03 * self.crouch, y);
            let hock = ball + turned(rest(first + 2) - rest(first + 3), heel);
            let heel = heel + (1.1 - heel) * stretch;
            let hock = hock.lerp(hip + vec2(-0.30, -0.26), stretch);
            let [a, b] = bend(rest(first), rest(first + 1), rest(first + 2), hip, hock);
            turns[first] = Quat::from_rotation_z(out) * Quat::from_rotation_x(a - arched[0]);
            turns[first + 1] = Quat::from_rotation_x(b - a);
            turns[first + 2] = Quat::from_rotation_x(heel - b);
            turns[first + 3] = Quat::from_rotation_x(y * 2.0 + stretch * 0.6 - heel);
        }

        // Head: towards whatever it looks at; low when it stalks.
        let eyes = if g.hunting() { player + Vec3::Y } else { g.outlook() };
        let to = Quat::from_rotation_y(-g.yaw) * (eyes - (g.pos + Vec3::Y * 0.9));
        let goal = if g.mode == Mode::Flee { Vec2::ZERO } else { vec2(to.x.atan2(to.z).clamp(-1.0, 1.0), (-to.y.atan2(to.with_y(0.0).length())).clamp(-0.4, 0.4)) };
        self.look += (goal - self.look) * (1.0 - (-dt * 7.0).exp());
        let time = self.clock + 0.47 * (g.id / 16) as f32;
        let idle = (1. - self.anger) * (1. - going) * (1. - down);
        let sniff = idle * (time * 1.52).cos().max(0.).powi(3) * (0.48 + 0.055 * (time * 16.5).cos());
        let low = 0.30 * self.anger + 0.25 * gallop + 0.25 * self.crouch + sniff;
        turns[3] = Quat::from_rotation_y(self.look.x * 0.5 + self.bend * 0.24)
            * Quat::from_rotation_z(-side * 0.35 * down)
            * Quat::from_rotation_x(low - arched[2]);
        turns[4] = Quat::from_rotation_y(self.look.x * 0.5) * Quat::from_rotation_x(self.look.y - low + 1.22 * sniff);
        // Barks as long as the alarm lasts; bites in the air.
        let bark = g.barking().map_or(0.0, |t| (t * 13.0).sin().max(0.0));
        let snarl = 0.12 * self.anger + 0.25 * self.crouch * self.anger;
        turns[5] = Quat::from_rotation_x(0.55 * bark.max(stretch).max(snarl));
        turns[4] *= Quat::from_rotation_x(-0.22 * bark);
        // The tail wags at ease, stands up in a fight and hides when it runs away.
        let tail = if g.mode == Mode::Flee || hurt > 0.0 { 0.75 } else { -0.65 * self.anger - 0.35 * gallop };
        let wag = (time * if g.hunting() { 9.0 } else { 5.0 }).sin() * if g.hunting() { 0.08 } else { 0.22 };
        for k in 6..9 {
            // It swings out against the turn.
            turns[k] = Quat::from_rotation_y(wag + self.bend * 0.35 + self.turn * 0.05) * Quat::from_rotation_x((tail + 0.10 * wave * going) * if k == 6 { 0.8 } else { 0.35 });
        }
        for k in [9, 10] {
            let flick = idle * (time * 2.4 + (k - 9) as f32 * 1.7).sin().max(0.).powi(18);
            turns[k] = Quat::from_rotation_x(-0.55 * self.anger - 0.3 * gallop - 0.4 * hurt - 0.49 * flick)
                * Quat::from_rotation_z(flick * if k == 9 { 0.26 } else { -0.26 });
        }

        for (k, q) in turns.into_iter().enumerate() {
            s.local[self.joints[k]] = q;
        }
        let pose = Pose { hips: vec3(0.0, root.y, 0.0), ..Default::default() };
        // It leans into a turn at speed, and lies flat on its side once it is thrown.
        let bank = -(self.turn * 0.07 * smooth((ahead - 1.5) / 3.0)).clamp(-0.26, 0.26);
        let roll = Quat::from_rotation_z(bank * (1.0 - down) + side * 1.42 * down);
        let trunk = Quat::from_rotation_y(heading);
        let lying = trunk * vec3(side * 0.30, 0.13, 0.0) * down;
        let root = g.bowl(super::rig::Joint::new(g.pos + lying, trunk * roll));
        s.pose(root.pos, root.rot, &pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bones_reach_their_goal() {
        let (a, b, c) = (vec2(0.22, 0.56), vec2(0.155, 0.37), vec2(0.19, 0.105));
        for goal in [vec2(0.19, 0.105), vec2(0.40, 0.2), vec2(-0.05, 0.18)] {
            let [u, l] = bend(a, b, c, a, goal);
            let end = a + turned(b - a, u) + turned(c - b, l);
            assert!(end.distance(goal) < 0.01, "{end} instead of {goal}");
        }
        let still = bend(a, b, c, a, c);
        assert!(still.iter().all(|x| x.abs() < 1e-3), "at rest nothing turns: {still:?}");
    }

    #[test]
    fn a_stride_is_closed_and_the_paw_stays_down_while_it_carries() {
        let (a, b) = (step(0.0, 0.5, 0.2, 0.1), step(0.99999, 0.5, 0.2, 0.1));
        assert!((a.0 - b.0).abs() < 1e-3 && a.1 == 0.0 && b.1.abs() < 1e-3);
        assert!((0..50).all(|k| step(k as f32 * 0.0099, 0.5, 0.2, 0.1).1 == 0.0));
    }
}
