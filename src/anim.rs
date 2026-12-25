//! Clips, blending, aim layers and IK. `AnimInput` -> `Pose` + `Face`.
//!
//! Every step: pick a clip for the current `MoveState`, hide the seam with an inertial offset, then stack procedural layers on top
//! (foot locking, breathing, aiming, hand grips, head look-at, fingers). Clips are baked by `tools/build_anims.py`.
//!
//! Hand convention, for whoever attaches weapons: fingers point along the hand's local ±X (+X left, -X right), the palm faces local -Y
//! and the thumb side is +Z. While aiming, a barrel lies along the fingers with its top towards the thumb.
use crate::types::*;
use clip::{C, clips};
use rig::Body;
use std::f32::consts::PI;

/// Grip point in front of the wrist: along the fingers and towards the palm.
const GRIP: Vec2 = vec2(0.075, 0.018);
/// Planted feet are allowed to drift this far (metres, radians) from where the clip wants them before they step.
const LOCK_DISTANCE: f32 = 0.14;
const LOCK_ANGLE: f32 = 0.6;

#[derive(Default)]
pub struct Animator {
    pub pose: Pose,
    pub face: Face,
    /// Footsteps taken this frame (0 left, 1 right), for sound and dust.
    pub footsteps: Vec<u8>,
    /// Where the eyes point relative to the face: x = towards her left, y = up, in radians.
    pub gaze: Vec2,
    /// Hand that fires the next shot (0 left, 1 right).
    pub next_gun: u8,

    motion: Option<Motion>,
    clock: f32,
    last_t: f32,
    time: f32,
    last_pos: Option<Vec3>,
    /// Measured velocity in body axes: x towards her left, y up, z forward.
    vel: Vec3,
    speed: f32,
    accel: f32,
    phase: f32,
    travel: f32,
    still: f32,
    gestures: u32,
    effort: f32,
    breath: f32,

    out: Body,
    out_vel: rig::Delta,
    inertia: rig::Inertia,
    feet: [FootLock; 2],
    aim: f32,
    aim_dir: Vec3,
    recoil: [Spring; 2],
    grip: [f32; 2],
    look: [Spring; 2],
    lean: Spring,
    fingers: [Fingers; 2],
    mood: face::Mood,
}

/// What is playing. A change starts a transition.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Locomotion,
    Strafe,
    /// Looping or one-shot clip driven by time.
    Play(C),
    /// Clip driven by the distance travelled along a wall or ledge.
    Travel(C),
}

/// Critically damped spring.
#[derive(Clone, Copy, Debug, Default)]
struct Spring { x: f32, v: f32 }
impl Spring {
    fn to(&mut self, goal: f32, half_life: f32, dt: f32) -> f32 {
        let y = 2.0 * std::f32::consts::LN_2 / half_life.max(1e-4);
        let (j0, e) = (self.x - goal, (-y * dt).exp());
        let j1 = self.v + j0 * y;
        self.x = e * (j0 + j1 * dt) + goal;
        self.v = e * (self.v - j1 * y * dt);
        self.x
    }
}
fn ease(x: &mut f32, goal: f32, half_life: f32, dt: f32) -> f32 { *x += (goal - *x) * (1.0 - (-std::f32::consts::LN_2 * dt / half_life).exp()); *x }
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Curl of each finger (thumb to little, 0..1) and sideways spread.
#[derive(Clone, Copy, Debug, Default)]
struct Fingers { curl: [f32; 5], spread: f32 }
impl Fingers {
    const RELAXED: Self = Self { curl: [0.25, 0.22, 0.28, 0.33, 0.38], spread: 0.25 };
    const FIST: Self = Self { curl: [0.6, 0.62, 0.68, 0.72, 0.75], spread: 0.0 };
    const PISTOL: Self = Self { curl: [0.55, 0.42, 0.85, 0.88, 0.9], spread: 0.0 };
    const LEDGE: Self = Self { curl: [0.2, 0.42, 0.42, 0.42, 0.42], spread: 0.1 };
    const ROPE: Self = Self { curl: [0.7, 0.85, 0.88, 0.9, 0.9], spread: 0.0 };
    const FLAT: Self = Self { curl: [0.05, 0.06, 0.05, 0.05, 0.06], spread: 0.6 };
    const OPEN: Self = Self { curl: [0.0, 0.1, 0.14, 0.18, 0.2], spread: 1.0 };
    fn approach(&mut self, goal: &Self, dt: f32) {
        for k in 0..5 { ease(&mut self.curl[k], goal.curl[k], 0.05, dt); }
        ease(&mut self.spread, goal.spread, 0.05, dt);
    }
    /// Writes the 15 finger bones of one hand; `s` is +1 for the left hand.
    fn write(&self, s: f32, rot: &mut [Quat]) {
        let t = self.curl[0];
        rot[0] = Quat::from_rotation_y(s * (0.15 + 0.35 * t)) * Quat::from_rotation_x(0.5 * t) * Quat::from_rotation_z(-s * 0.25 * t);
        rot[1] = Quat::from_rotation_y(s * 0.75 * t);
        rot[2] = Quat::from_rotation_y(s * 0.9 * t);
        for f in 1..5 {
            let c = self.curl[f];
            let side = (2.2 - f as f32) * 0.09 * self.spread;
            rot[f * 3] = Quat::from_rotation_y(-s * side) * Quat::from_rotation_z(-s * 1.45 * c);
            rot[f * 3 + 1] = Quat::from_rotation_z(-s * 1.75 * c);
            rot[f * 3 + 2] = Quat::from_rotation_z(-s * 1.1 * c);
        }
    }
}

/// Keeps a planted foot where it touched the ground.
#[derive(Clone, Copy, Debug, Default)]
struct FootLock { planted: bool, at: Vec3, yaw: f32, offset: Vec3, turn: f32, step: f32, step_len: f32 }

impl Animator {
    pub fn new() -> Self { Self { aim_dir: Vec3::Z, next_gun: 1, fingers: [Fingers::RELAXED; 2], ..Self::default() } }

    /// `pos`/`rot` = character root; needed for world-space IK.
    pub fn update(&mut self, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let dt = dt.clamp(1e-4, 0.1);
        self.footsteps.clear();
        self.measure(dt, pos, rot, i);
        let motion = self.choose(i);
        let restarted = i.t + 1e-4 < self.last_t && !matches!(motion, Motion::Locomotion | Motion::Strafe);
        let changed = self.motion != Some(motion) || restarted;
        self.last_t = i.t;
        if changed { self.clock = 0.0 } else { self.clock += dt }
        let mut body = self.sample(motion, dt, i);
        if changed && self.motion.is_some() { self.inertia.start(&self.out, &self.out_vel, &body, transition(self.motion, motion)) }
        self.motion = Some(motion);
        self.inertia.apply(&mut body, dt);
        self.out_vel = rig::Delta::between(&self.out, &body, dt);
        self.out = body.clone();

        self.ground(&mut body, dt, pos, rot, i);
        self.breathe(&mut body, dt, i);
        self.aim_guns(&mut body, dt, pos, rot, i);
        self.hold(&mut body, dt, pos, rot, i);
        self.look(&mut body, dt, pos, rot, i);
        self.write(&body, dt, i);
        self.face = self.mood.update(dt, i, self.effort, self.clock);
    }

    pub fn set_expression(&mut self, f: Face, seconds: f32) { self.mood.hold(f, seconds) }
    /// Moves the mouth while she talks.
    pub fn set_talking(&mut self, on: bool) { self.mood.talking = on }

    fn measure(&mut self, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        self.time += dt;
        let step = pos - self.last_pos.unwrap_or(pos);
        self.last_pos = Some(pos);
        // A jump this long is a respawn, not movement.
        let teleported = step.length() > 1.5;
        if teleported { self.feet = Default::default(); }
        let v = if teleported { Vec3::ZERO } else { rot.inverse() * step / dt };
        self.vel += (v - self.vel) * 0.35;
        let before = self.speed;
        ease(&mut self.speed, i.speed, 0.045, dt);
        ease(&mut self.accel, (self.speed - before) / dt, 0.05, dt);
        let grounded = i.state == MoveState::Ground;
        self.still = if grounded && i.speed < 0.1 && i.aim.is_none() { self.still + dt } else { 0.0 };
        let hard = match i.state {
            MoveState::Ground => smooth(2.0, 6.0, i.speed) * 0.7,
            MoveState::LedgeClimb | MoveState::LedgeSlip | MoveState::Melee | MoveState::Dodge | MoveState::Push | MoveState::WallClimb => 0.9,
            MoveState::Dead => 0.0,
            _ => 0.45,
        };
        let half_life = if hard > self.effort { 1.6 } else { 3.0 };
        ease(&mut self.effort, hard, half_life, dt);
    }

    /// Maps the simulation state to a clip.
    fn choose(&self, i: &AnimInput) -> Motion {
        use Motion::*;
        match i.state {
            MoveState::Ground if i.aim.is_some() => Strafe,
            MoveState::Ground => match gesture(self.still, self.gestures) { Some(c) => Play(c), None => Locomotion },
            _ => Play(C::Idle),
        }
    }

    fn sample(&mut self, m: Motion, dt: f32, i: &AnimInput) -> Body {
        match m {
            Motion::Locomotion => self.locomotion(dt),
            Motion::Strafe => self.locomotion(dt),
            Motion::Play(c) => clips().at(c, self.clock),
            Motion::Travel(c) => { let _ = i; clips().phase(c, self.travel) }
        }
    }

    /// Idle, walk, jog, run and sprint blended by speed. The cadence follows from speed / stride, so feet match the ground.
    fn locomotion(&mut self, dt: f32) -> Body {
        const GAITS: [C; 3] = [C::Walk, C::Jog, C::Run];
        let lib = clips();
        let v = self.speed;
        let idle = lib.at(C::Idle, self.time);
        let first = lib.info(GAITS[0]).speed;
        let k = GAITS.iter().rposition(|g| lib.info(*g).speed <= v).unwrap_or(0).min(GAITS.len() - 2);
        let (a, b) = (lib.info(GAITS[k]), lib.info(GAITS[k + 1]));
        let w = ((v - a.speed) / (b.speed - a.speed)).clamp(0.0, 1.0);
        let moving = smooth(0.05, first * 0.8, v);
        let stride = (a.stride() + (b.stride() - a.stride()) * w) * moving.max(0.15);
        let duty = a.duty + (b.duty - a.duty) * w;
        if moving > 0.0 { self.advance(v / stride, dt, duty, moving > 0.3) } else { self.phase = 0.8 }
        let gait = lib.phase(GAITS[k], self.phase).blend(&lib.phase(GAITS[k + 1], self.phase), w);
        idle.blend(&gait, moving)
    }

    /// Advances the gait and reports the contacts crossed on the way.
    fn advance(&mut self, cadence: f32, dt: f32, duty: f32, audible: bool) {
        let before = self.phase;
        self.phase = (self.phase + cadence * dt).fract();
        for (foot, at) in [(0u8, 0.02), (1u8, 0.52)] {
            if audible && (before - at).rem_euclid(1.0) > (self.phase - at).rem_euclid(1.0) { self.footsteps.push(foot) }
        }
        self.feet[0].planted = self.phase < duty;
        self.feet[1].planted = (self.phase + 0.5).fract() < duty;
    }

    /// Leans the body and keeps planted feet still in the world.
    fn ground(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let _ = (body, dt, pos, rot, i);
    }

    fn breathe(&mut self, body: &mut Body, dt: f32, i: &AnimInput) {
        if i.state == MoveState::Dead { return }
        self.breath = (self.breath + dt * (0.24 + 0.5 * self.effort)).fract();
        // Inhaling is quicker than exhaling.
        let p = self.breath;
        let air = if p < 0.4 { 0.5 - 0.5 * (p / 0.4 * PI).cos() } else { 0.5 + 0.5 * ((p - 0.4) / 0.6 * PI).cos() } * (0.8 + 1.2 * self.effort);
        body.turn(rig::CHEST, Quat::from_rotation_x(-0.012 * air));
        body.turn(rig::UPPER_CHEST, Quat::from_rotation_x(-0.022 * air));
        body.turn(rig::NECK, Quat::from_rotation_x(0.026 * air));
        for (b, s) in [(rig::SHOULDER[0], 1.0), (rig::SHOULDER[1], -1.0)] { body.turn(b, Quat::from_rotation_z(s * 0.035 * air)); }
    }

    fn aim_guns(&mut self, _body: &mut Body, _dt: f32, _pos: Vec3, _rot: Quat, _i: &AnimInput) {}
    fn hold(&mut self, _body: &mut Body, _dt: f32, _pos: Vec3, _rot: Quat, _i: &AnimInput) {}

    /// Turns neck and head towards `look_at` (or the aim point) with limits.
    fn look(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let _ = (body, dt, pos, rot, i);
    }

    fn write(&mut self, body: &Body, dt: f32, i: &AnimInput) {
        let _ = i;
        self.pose.hips = body.hips;
        self.pose.rot[..rig::BODY].copy_from_slice(&body.rot);
        for (h, s) in [(0, 1.0), (1, -1.0)] {
            self.fingers[h].approach(&Fingers::RELAXED, dt);
            let first = rig::BODY + 15 * h;
            self.fingers[h].write(s, &mut self.pose.rot[first..first + 15]);
        }
        for q in &mut self.pose.rot { *q = q.normalize() }
    }
}

/// Occasional fidget while she waits.
fn gesture(_still: f32, _played: u32) -> Option<C> { None }
/// Half-life in seconds of the seam between two motions.
fn transition(_from: Option<Motion>, _to: Motion) -> f32 { 0.07 }

/// Baked clips.
mod clip {
    use super::rig::{BODY, Body};
    use crate::types::*;
    use std::sync::LazyLock;

    macro_rules! clip_ids {
        ($($id:ident $name:literal),* $(,)?) => {
            #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum C { $($id),* }
            pub const ALL: &[(C, &str)] = &[$((C::$id, $name)),*];
        };
    }
    clip_ids!(Idle "idle", Walk "walk", Jog "jog", Run "run");

    #[derive(serde::Deserialize)] struct Header { fps: f32, offset: Vec<[f32; 3]>, clips: Vec<Info> }
    #[derive(serde::Deserialize, Clone, Debug, Default)]
    pub struct Info { name: String, pub frames: usize, pub looped: bool, /// Ground speed of a gait at normal rate.
        pub speed: f32, /// Fraction of the cycle each foot is planted.
        pub duty: f32, #[serde(skip)] pub seconds: f32, #[serde(skip)] first: usize }
    impl Info { pub fn stride(&self) -> f32 { self.speed * self.seconds } }

    pub struct Library { pub offset: [Vec3; BODY], infos: Vec<Info>, frames: Vec<Body> }
    pub fn clips() -> &'static Library {
        static LIB: LazyLock<Library> = LazyLock::new(|| Library::parse(crate::assets::load("anims/clips.bin")).unwrap_or_else(|| {
            log::error!("anims/clips.bin is damaged: she will stay in T-pose");
            Library { offset: [Vec3::ZERO; BODY], infos: vec![Info { frames: 1, seconds: 1.0, ..Default::default() }; ALL.len()], frames: vec![Body::default()] }
        }));
        &LIB
    }
    impl Library {
        /// Layout in `pack` of tools/build_anims.py.
        fn parse(data: &[u8]) -> Option<Self> {
            let data = data.strip_prefix(b"RDA1")?;
            let len = u32::from_le_bytes(data.get(..4)?.try_into().ok()?) as usize;
            let head: Header = serde_json::from_slice(data.get(4..4 + len)?).ok()?;
            let raw: Vec<f32> = data[4 + len..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32).collect();
            let frames: Vec<Body> = raw.chunks_exact(3 + 4 * BODY).map(|f| Body { hips: Vec3::from_slice(f) / 8000.0,
                rot: std::array::from_fn(|b| Quat::from_slice(&f[3 + b * 4..]).normalize()) }).collect();
            let mut all = head.clips;
            let mut first = 0;
            for c in &mut all { c.first = first; first += c.frames; c.seconds = (c.frames.max(2) - 1) as f32 / head.fps }
            if first != frames.len() || head.offset.len() != BODY { return None }
            let infos = ALL.iter().map(|(_, n)| all.iter().find(|c| c.name == *n).cloned()).collect::<Option<Vec<_>>>()?;
            Some(Self { offset: std::array::from_fn(|b| Vec3::from_array(head.offset[b])), infos, frames })
        }
        pub fn info(&self, c: C) -> &Info { &self.infos[c as usize] }
        /// Pose at `t` seconds: loops wrap, the rest hold their last frame.
        pub fn at(&self, c: C, t: f32) -> Body { self.phase(c, t / self.info(c).seconds) }
        /// Pose at a fraction of the clip.
        pub fn phase(&self, c: C, p: f32) -> Body {
            let i = self.info(c);
            let x = if i.looped { p.rem_euclid(1.0) } else { p.clamp(0.0, 1.0) } * (i.frames - 1) as f32;
            let k = (x as usize).min(i.frames.saturating_sub(2));
            let f = &self.frames[i.first..];
            f[k].blend(&f[(k + 1).min(i.frames - 1)], x - k as f32)
        }
    }
}

/// The 22 body bones: forward kinematics, two-bone IK and pose arithmetic.
mod rig {
    use super::clip::clips;
    use crate::types::*;

    pub const BODY: usize = 22;
    pub const CHEST: usize = 2;
    pub const UPPER_CHEST: usize = 3;
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
    /// [left, right].
    pub const SHOULDER: [usize; 2] = [6, 10];
    pub const UPPER_ARM: [usize; 2] = [7, 11];
    pub const UPPER_LEG: [usize; 2] = [14, 18];
    pub const PARENT: [usize; BODY] = [0, 0, 1, 2, 3, 4, 3, 6, 7, 8, 3, 10, 11, 12, 0, 14, 15, 16, 0, 18, 19, 20];

    /// Hips offset and local rotations.
    #[derive(Clone, Debug, Default)] pub struct Body { pub hips: Vec3, pub rot: [Quat; BODY] }
    /// Global rotations and joint positions in root space.
    pub struct World { pub rot: [Quat; BODY], pub pos: [Vec3; BODY] }

    impl Body {
        pub fn blend(&self, o: &Self, w: f32) -> Self {
            Self { hips: self.hips.lerp(o.hips, w), rot: std::array::from_fn(|b| self.rot[b].lerp(o.rot[b], w)) }
        }
        pub fn turn(&mut self, bone: usize, q: Quat) { self.rot[bone] = q * self.rot[bone] }
        pub fn world(&self) -> World {
            let off = &clips().offset;
            let mut w = World { rot: self.rot, pos: [off[0] + self.hips; BODY] };
            for b in 1..BODY {
                let p = PARENT[b];
                w.rot[b] = w.rot[p] * self.rot[b];
                w.pos[b] = w.pos[p] + w.rot[p] * off[b];
            }
            w
        }
        /// Sets a bone from its global rotation.
        pub fn set_global(&mut self, w: &mut World, bone: usize, q: Quat) {
            self.rot[bone] = w.rot[PARENT[bone]].inverse() * q;
            w.rot[bone] = q;
        }
        /// Bends a limb so its end joint reaches `target`. `hinge` is the wanted flexion axis; `end` the global rotation of hand or foot.
        pub fn reach(&mut self, w: &mut World, upper: usize, target: Vec3, hinge: Vec3, end: Quat, weight: f32) {
            let off = &clips().offset;
            let (lower, tip) = (upper + 1, upper + 2);
            let (a, b) = (off[lower].length(), off[tip].length());
            let to = target - w.pos[upper];
            let len = to.length().clamp((a - b).abs() + 0.02, (a + b) * 0.9985);
            let dir = to.normalize_or(Vec3::NEG_Y);
            let bend = dir.cross(hinge).normalize_or(Vec3::Z);
            let axis = bend.cross(dir);
            let cos = ((a * a + len * len - b * b) / (2.0 * a * len)).clamp(-1.0, 1.0);
            let mid = dir * cos * a + bend * (1.0 - cos * cos).sqrt() * a;
            let rest = rest_hinge(upper);
            let up = w.rot[upper].slerp(frame(mid, axis) * frame(off[lower], rest).inverse(), weight);
            let low = w.rot[lower].slerp(frame(dir * len - mid, axis) * frame(off[tip], rest).inverse(), weight);
            let end = w.rot[tip].slerp(end, weight);
            self.set_global(w, upper, up);
            self.set_global(w, lower, low);
            self.set_global(w, tip, end);
            for k in [lower, tip] { w.pos[k] = w.pos[PARENT[k]] + w.rot[PARENT[k]] * off[k] }
        }
    }
    /// Axis a positive flexion of the elbow or knee turns around, in T-pose.
    pub fn rest_hinge(upper: usize) -> Vec3 {
        if upper == UPPER_ARM[0] { Vec3::NEG_Y } else if upper == UPPER_ARM[1] { Vec3::Y } else { Vec3::X }
    }
    /// Rotation taking +X to `x` with +Y as close as possible to `y`.
    pub fn frame(x: Vec3, y: Vec3) -> Quat {
        let x = x.normalize_or(Vec3::X);
        let z = x.cross(y).normalize_or(x.any_orthonormal_vector());
        Quat::from_rotation_axes(x, z.cross(x), z)
    }
    fn short(q: Quat) -> Vec3 { if q.w < 0.0 { -q } else { q }.to_scaled_axis() }

    /// Velocity or difference between two poses.
    #[derive(Clone, Copy, Debug, Default)] pub struct Delta { pub hips: Vec3, pub rot: [Vec3; BODY] }
    impl Delta {
        pub fn between(a: &Body, b: &Body, dt: f32) -> Self {
            Self { hips: (b.hips - a.hips) / dt, rot: std::array::from_fn(|k| short(b.rot[k] * a.rot[k].inverse()) / dt) }
        }
    }
    /// Hides the seam between two motions: the gap at the switch decays on its own while the new motion plays at full weight.
    #[derive(Clone, Copy, Debug, Default)] pub struct Inertia { gap: Delta, vel: Delta, half_life: f32 }
    impl Inertia {
        pub fn start(&mut self, from: &Body, vel: &Delta, to: &Body, half_life: f32) {
            self.gap = Delta::between(to, from, 1.0);
            self.vel = Delta { hips: vel.hips.clamp_length_max(3.0) * 0.6, rot: vel.rot.map(|v| v.clamp_length_max(8.0) * 0.6) };
            self.half_life = half_life;
        }
        pub fn apply(&mut self, b: &mut Body, dt: f32) {
            if self.half_life <= 0.0 { return }
            let y = 2.0 * std::f32::consts::LN_2 / self.half_life;
            let e = (-y * dt).exp();
            let decay = |x: &mut Vec3, v: &mut Vec3| { let j = *v + *x * y; *x = (*x + j * dt) * e; *v = (*v - j * y * dt) * e; };
            b.hips += self.gap.hips;
            for k in 0..BODY { b.rot[k] = Quat::from_scaled_axis(self.gap.rot[k]) * b.rot[k] }
            decay(&mut self.gap.hips, &mut self.vel.hips);
            for k in 0..BODY { decay(&mut self.gap.rot[k], &mut self.vel.rot[k]) }
        }
    }
}

/// Expressions, blinking and the talking mouth.
mod face {
    use super::{ease, smooth};
    use crate::types::*;

    #[derive(Default)] pub struct Mood { now: Face, held: Face, hold: f32, pub talking: bool, talk: f32, time: f32, next_blink: f32, blink: f32, seed: u32 }
    fn channels(f: &mut Face) -> [&mut f32; 8] {
        [&mut f.blink, &mut f.joy, &mut f.angry, &mut f.sorrow, &mut f.surprised, &mut f.fun, &mut f.mouth_a, &mut f.mouth_o]
    }
    impl Mood {
        pub fn hold(&mut self, f: Face, seconds: f32) { self.held = f; self.hold = seconds }
        /// Deterministic noise in 0..1.
        fn noise(&mut self) -> f32 {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.seed >> 16) as f32 / 65535.0
        }
        pub fn update(&mut self, dt: f32, i: &AnimInput, effort: f32, t: f32) -> Face {
            self.time += dt;
            self.hold = (self.hold - dt).max(0.0);
            let mut goal = if self.hold > 0.0 { self.held } else { expression(i, effort, t) };
            let keep = self.now.blink;
            for (x, g) in channels(&mut self.now).into_iter().zip(channels(&mut goal)) { ease(x, *g, 0.05, dt); }
            self.now.blink = keep + (goal.blink - keep) * (1.0 - (-dt * 9.0f32).exp());
            let mut f = self.now;
            self.next_blink -= dt;
            if self.next_blink <= 0.0 { self.blink = 0.16; self.next_blink = 1.6 + 3.6 * self.noise(); if self.noise() > 0.82 { self.next_blink = 0.28 } }
            self.blink = (self.blink - dt).max(0.0);
            let lid = 1.0 - ((self.blink / 0.16 - 0.55).abs() / 0.45).min(1.0);
            f.blink = f.blink.max(smooth(0.0, 0.8, lid) * (self.blink > 0.0) as u8 as f32);
            ease(&mut self.talk, self.talking as u8 as f32, 0.04, dt);
            if self.talk > 0.01 {
                // Two incommensurate syllable rates look like speech without needing phonemes.
                let s = (self.time * 21.0).sin() * 0.5 + (self.time * 13.7 + 1.0).sin() * 0.5;
                f.mouth_a = f.mouth_a.max(self.talk * smooth(-0.3, 0.9, s) * 0.65);
                f.mouth_o = f.mouth_o.max(self.talk * smooth(0.2, 1.0, (self.time * 7.3).sin()) * 0.4);
            }
            f
        }
    }
    /// Expression that goes with what the body is doing.
    fn expression(i: &AnimInput, effort: f32, t: f32) -> Face {
        let _ = (i, effort, t);
        Face::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn every_clip_is_present_and_finite() {
        for (c, name) in clip::ALL {
            for k in 0..=20 {
                let b = clips().phase(*c, k as f32 / 20.0);
                assert!(b.hips.is_finite() && b.rot.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 0.02), "{name} at {k}");
            }
        }
        assert!(clips().info(C::Walk).frames > 5);
    }
    #[test]
    fn walking_is_finite_and_steps() {
        let mut a = Animator::new();
        let (mut pos, mut steps) = (Vec3::ZERO, 0);
        for _ in 0..240 {
            pos.z += 1.45 * DT;
            a.update(DT, pos, Quat::IDENTITY, &AnimInput { speed: 1.45, local_vel: vec2(0.0, 1.45), ..Default::default() });
            steps += a.footsteps.len();
            assert!(a.pose.rot.iter().all(|q| q.is_finite() && (q.length() - 1.0).abs() < 1e-3));
        }
        assert!((6..=9).contains(&steps), "{steps} steps in 4 s");
    }
}
