//! Clips, blending, aim layers and IK. `AnimInput` -> `Pose` + `Face`.
//!
//! Every step: pick a clip for the current `MoveState`, hide the seam with an inertial offset, then stack procedural layers on top
//! (foot locking, breathing, aiming, hand grips, head look-at, fingers). Clips are baked by `tools/build_anims.py`.
//!
//! Hand convention, for whoever attaches weapons: fingers point along the hand's local ±X (+X left, -X right), the palm faces local -Y
//! and the thumb side is +Z. While aiming, a barrel lies along the fingers with its top towards the thumb.
use crate::{combat::Move, player::bed, types::*};
use clip::{BED, C, clips};
use glam::Vec3Swizzles;
use rig::Body;
use std::f32::consts::PI;

/// Grip point in front of the wrist: along the fingers and towards the palm.
const GRIP: Vec2 = vec2(0.078, 0.02);
/// Relative to the soles when holding the helm, facing along local +Z.
pub(crate) const WHEEL_HUB: Vec3 = vec3(0., 1.136, 0.322);
pub(crate) const WHEEL_RADIUS: f32 = 0.458;
/// Ball of the foot relative to the ankle, on the sole.
const BALL: Vec3 = vec3(0.0, -0.14, 0.11);
/// Joint of the toes, relative to the ankle: the toes stay flat while the heel rises.
const PIVOT: Vec3 = vec3(0.0, -0.065, 0.1105);
/// Tip of the boot, relative to the ankle.
const TIP: Vec3 = vec3(0.0, -0.11, 0.164);
/// How far the kneecap is from the middle of the knee.
const KNEE: f32 = 0.07;
/// A foot in mid swing stays this far off the ground.
const CLEARANCE: f32 = 0.035;
/// A planted foot may drift this far (metres, radians) from where the clip wants it before she takes a step.
const LOCK_DISTANCE: f32 = 0.16;
const LOCK_ANGLE: f32 = 0.55;
/// Half-life in seconds of position or heading jumps of the root (snapping to a ledge, letting go of a rope).
const ROOT_HALF_LIFE: f32 = 0.045;
/// Strides per second she never exceeds on the flat, and on steep stairs, where they are short.
const MAX_CADENCE: f32 = 2.1;
const STAIR_CADENCE: f32 = 2.7;
/// Length of the boot behind and before the ball of the foot.
const HEEL_ROOM: f32 = 0.185;
const TOE_ROOM: f32 = 0.09;
/// The ground below a foot is never further than this from the slope she walks on. Beyond it there is a wall or an edge.
const OFF_SLOPE: f32 = 0.37;
/// No bone turns faster than this, in radians per second: a safety net for hands and knees that have to swap sides.
const FASTEST: f32 = 28.0;
/// Peak of the dip of a `Spring` with this half-life is its starting speed divided by this.
const DIP_HALF_LIFE: f32 = 0.08;
const DIP_KICK: f32 = std::f32::consts::E * 2.0 * std::f32::consts::LN_2 / DIP_HALF_LIFE;
/// Speed at which a fall stops being part of a jump.
const LONG_FALL: f32 = 9.5;
/// Second of the idle loop from which she stands on her left leg; at the start she stands on the right one.
const OTHER_LEG: f32 = 6.1;

#[derive(Default)]
pub struct Animator {
    pub pose: Pose,
    pub face: Face,
    /// Footsteps taken this frame (0 left, 1 right), for sound and dust.
    pub footsteps: Vec<u8>,
    /// Where the eyes should point relative to the face, beyond what the head reaches: x towards her left, y up, in radians.
    pub gaze: Vec2,
    /// Hand that fires the next shot (0 left, 1 right).
    pub next_gun: u8,
    /// Walks crouched. `AnimInput` has no field for it, so the owner sets it before `update`.
    pub crouching: bool,
    /// One weapon for both hands instead of a pistol in each.
    pub long_gun: bool,
    /// How far the hands have come together for it.
    both: f32,
    /// The pistols are in her hands, not in the holsters: the hands pass the holsters when she draws and when she puts them away.
    pub armed: bool,

    motion: Option<Motion>,
    /// Seconds since `motion` started.
    clock: f32,
    last: (MoveState, f32),
    root: Option<Root>,
    dodge: Option<C>,
    /// Smoothed speed, acceleration over the ground in world axes, and recent top speed.
    speed: f32,
    accel: Vec3,
    momentum: f32,
    moving: f32,
    /// Weights of the strafing gaits: forward, back, left, right.
    ways: [f32; 4],
    /// Where the strafing stride leads, in the world.
    course: Vec3,
    /// Foot on which she turns around, and whether the stride has just been cut short.
    pivot: Option<usize>,
    cut_short: bool,
    /// How far the hips give way for a foot that is out of reach.
    give: f32,
    /// How far the gait still moves the balls of both feet before they touch down, in root space.
    landing: Option<[Vec3; 2]>,
    /// She was standing in the last step.
    rested: bool,
    /// Rise of the ground per metre along world X and Z, learnt from the path of the root.
    slope: Vec2,
    /// The same along the way she goes, smoothed: how steeply she climbs, or goes down.
    climb: f32,
    /// How much of its usual length the stride keeps on stairs, and how many treads a step takes there.
    short: f32,
    treads: f32,
    /// Height of the root in the last step.
    stood: f32,
    /// Direction of travel over the ground, in the world.
    way: Vec3,
    /// Strides per second of the gait.
    cadence: f32,
    turning: f32,
    /// Fraction of the current stride; the left foot lands at 0.
    phase: f32,
    /// Cycles climbed or shuffled along a wall or ledge.
    travel: f32,
    braking: bool,
    stop: C,
    /// Clock of the idle loop, seconds of waiting, and when the next fidget is due.
    idle: f32,
    still: f32,
    patience: f32,
    fidget: Option<C>,
    /// Last kind of fidget, and the state of the dice.
    fidgeted: usize,
    seed: u32,
    /// She pushed off (or will land) with the other foot than `C::Leap` does.
    mirrored: bool,
    /// She left the ground by jumping, not by walking off an edge.
    jumped: bool,
    /// Standing (0) or running (1) jump.
    leaping: f32,
    /// Seconds since a jump left the ground, and the height it started from.
    launch: Option<(f32, f32)>,
    /// How far the body trails the root while the legs push off.
    trail: f32,
    /// Speed of the last touch-down.
    impact: f32,
    effort: f32,
    breath: f32,
    drop: f32,
    /// Where the clip holds on, in root space.
    grips: [Vec3; 2],
    /// Frame of the pull-up to start from: low ledges skip the hang.
    climb_from: f32,
    climbed: f32,
    /// Middle of its holds on the edge, in the world.
    edge: Vec3,
    climb_time: f32,

    out: Body,
    out_vel: rig::Delta,
    inertia: rig::Inertia,
    root_gap: (Vec3, Vec3),
    feet: [Foot; 2],
    dip: Spring,
    /// How far the hips are lower because of the slope, or because one foot stands lower than the other.
    sink: Spring,
    crouch: Spring,
    drag: Spring,
    lean: [Spring; 2],
    aim: Spring,
    aim_dir: Vec3,
    recoil: [Spring; 2],
    grip: [f32; 2],
    /// Which hands have arrived at their holds, and where those are, in root space.
    held: [bool; 2],
    holds: [Vec3; 2],
    /// Seconds since she has been hanging by her hands.
    hung: f32,
    hang: [Spring; 3],
    /// How firmly the feet stand on the wall, and how much they mind it.
    sole: f32,
    near: f32,
    /// Last footholds on the wall, in root space.
    wall: [Vec3; 2],
    look: [Spring; 2],
    fingers: [Fingers; 2],
    water: Water,
    mood: face::Mood,
    begun: bool,
    /// Fastest turn of a bone that the last pose asked for, as a fraction of what is allowed.
    wanted: f32,
}

/// Her swimming stroke. It keeps its own clock, so breaking the surface does not start it over.
#[derive(Default)]
struct Water {
    /// How much of the pose is swimming: it fades in and out at the surface.
    wet: f32,
    /// Progress of the stroke, in radians.
    phase: f32,
    /// From treading water (0) to a full crawl (1).
    crawl: f32,
    /// How much she is swimming up.
    rise: f32,
}

#[cfg(test)]
impl Animator {
    pub(crate) fn trace(&self) -> String {
        let f = |h: usize| {
            let f = &self.feet[h];
            format!("h {:6.3} air {:.2} next {:6.3} off {:5.2} aside {:5.2} step {:.2}", f.height, f.air, f.next.map_or(0.0, |n| n.z), f.offset.z, f.aside.z, f.step)
        };
        format!("ph {:.3} cad {:.2} short {:.2} climb {:5.2} give {:.3} sink {:.3} {} {}", self.phase, self.cadence, self.short, self.climb, self.give, self.sink.x, f(0), f(1))
    }
}
#[cfg(test)]
pub(crate) struct Stance {
    pub hips: Vec3,
    pub head: Vec3,
    pub balls: [Vec3; 2],
    pub soles: [Vec<Vec3>; 2],
    pub planted: [bool; 2],
    pub loose: [bool; 2],
    pub entered: bool,
    pub held_back: bool,
}

/// What is playing. A change starts a transition.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Locomotion,
    Strafe,
    /// Looping or one-shot clip driven by time.
    Play(C),
    /// Jump or fall, driven by the vertical speed.
    Air,
    /// Clip driven by the distance travelled along a wall or ledge.
    Travel(C),
    /// Clip driven by the position in the swing.
    Swing(C),
}

/// Character root as seen last step.
#[derive(Clone, Copy, Debug)]
struct Root {
    pos: Vec3,
    rot: Quat,
    /// World velocity.
    vel: Vec3,
    /// The last step was a sudden change of place, not movement.
    jump: Vec3,
}

/// Critically damped spring.
#[derive(Clone, Copy, Debug, Default)]
struct Spring {
    x: f32,
    v: f32,
}
impl Spring {
    fn to(&mut self, goal: f32, half_life: f32, dt: f32) -> f32 {
        let y = 2.0 * std::f32::consts::LN_2 / half_life;
        let gap = self.x - goal;
        let j = self.v + gap * y;
        let e = (-y * dt).exp();
        self.x = e * (gap + j * dt) + goal;
        self.v = e * (self.v - j * y * dt);
        self.x
    }
}
fn fade(half_life: f32, dt: f32) -> f32 {
    (-std::f32::consts::LN_2 * dt / half_life).exp()
}
fn ease(x: &mut f32, goal: f32, half_life: f32, dt: f32) {
    *x = goal + (*x - goal) * fade(half_life, dt)
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}
fn yaw_pitch(d: Vec3) -> (f32, f32) {
    (d.x.atan2(d.z), d.y.atan2(vec2(d.x, d.z).length()))
}
/// +1 for the left hand or foot, -1 for the right one.
fn side(h: usize) -> f32 {
    1.0 - 2.0 * h as f32
}

/// Curl of each finger (thumb to little, 0..1) and sideways spread.
#[derive(Clone, Copy, Debug, Default)]
struct Fingers {
    curl: [f32; 5],
    spread: f32,
}
impl Fingers {
    const RELAXED: Self = Self { curl: [0.25, 0.20, 0.27, 0.33, 0.38], spread: 0.25 };
    const LOOSE_FIST: Self = Self { curl: [0.45, 0.45, 0.52, 0.56, 0.6], spread: 0.0 };
    const FIST: Self = Self { curl: [0.75, 0.9, 0.95, 0.95, 0.95], spread: 0.0 };
    const PISTOL: Self = Self { curl: [0.55, 0.42, 0.85, 0.88, 0.9], spread: 0.0 };
    const THINK: Self = Self { curl: [0.55, 0.09, 0.72, 0.79, 0.82], spread: 0.10 };
    const LEDGE: Self = Self { curl: [0.25, 0.42, 0.42, 0.42, 0.42], spread: 0.15 };
    const BAR: Self = Self { curl: [0.7, 0.85, 0.88, 0.9, 0.9], spread: 0.0 };
    const FLAT: Self = Self { curl: [0.05, 0.06, 0.05, 0.05, 0.06], spread: 0.6 };
    const OPEN: Self = Self { curl: [0.0, 0.1, 0.14, 0.18, 0.2], spread: 1.0 };

    fn approach(&mut self, goal: &Self, dt: f32) {
        for (c, g) in self.curl.iter_mut().zip(goal.curl) {
            ease(c, g, 0.04, dt)
        }
        ease(&mut self.spread, goal.spread, 0.04, dt);
    }
    /// Writes the 15 finger bones of one hand; `s` is +1 for the left hand.
    fn write(&self, s: f32, rot: &mut [Quat]) {
        let t = self.curl[0];
        rot[0] = Quat::from_rotation_y(s * (0.15 + 0.35 * t)) * Quat::from_rotation_x(0.5 * t) * Quat::from_rotation_z(-s * 0.25 * t);
        rot[1] = Quat::from_rotation_y(s * 0.75 * t);
        rot[2] = Quat::from_rotation_y(s * 0.9 * t);
        for f in 1..5 {
            let (c, sideways) = (self.curl[f], (2.2 - f as f32) * 0.09 * self.spread);
            rot[f * 3] = Quat::from_rotation_y(-s * sideways) * Quat::from_rotation_z(-s * 1.45 * c);
            rot[f * 3 + 1] = Quat::from_rotation_z(-s * 1.75 * c);
            rot[f * 3 + 2] = Quat::from_rotation_z(-s * 1.1 * c);
        }
    }
}

/// Keeps a planted foot where it touched the ground.
#[derive(Clone, Copy, Debug, Default)]
struct Foot {
    /// The clip has this foot on the ground.
    planted: bool,
    /// World position and heading it is held at.
    held: Option<(Vec3, f32)>,
    /// Correction applied to the clip, in world space.
    offset: Vec3,
    turn: f32,
    /// How much the foot has to stay clear of the ground, 0 while it stands to 1 in the middle of its swing, and the same smoothed.
    swing: f32,
    lift: f32,
    /// It had to give up its foothold, and is on its way to the next one.
    loose: bool,
    /// Where the clip has it, in root space.
    clip: Vec3,
    /// Remaining part of a corrective step while standing, 1..0.
    step: f32,
    /// Smoothed height of the ground below it, relative to the root.
    height: f32,
    /// Fraction of its swing, and how much longer it takes, in seconds.
    air: f32,
    left: f32,
    /// Where it left the ground, and where it will come down, in the world.
    from: Vec3,
    next: Option<Vec3>,
    /// At rest: how far beside its usual place it has room to stand.
    aside: Vec3,
    /// The same for one that has let go.
    swerve: Vec3,
    /// Rise of the ground below it per metre along world X and Z.
    tilt: Vec2,
}

/// Finds the ground near a point: its height and its normal.
pub type Ground<'a> = &'a dyn Fn(Vec3) -> Option<(f32, Vec3)>;

impl Water {
    /// Rotate about the hips. In a crawl the body rolls into the reaching shoulder while the other arm pulls below it,
    /// with two kicks per stroke. Straight up, both arms reach overhead and pull down together.
    fn pose(&self, body: &mut Body, vy: f32) {
        let (k, phase) = (self.crawl, self.phase);
        let lift = self.rise * (1.0 - k);
        let pitch = (0.26 + k * 1.06 - vy * 0.105).clamp(0.0, 1.63);
        body.hips = Vec3::Y * (phase.cos() * 0.034 + k * 0.11);
        let q = &mut body.rot;
        q[0] = Quat::from_rotation_x(pitch) * Quat::from_rotation_y(phase.cos() * k * 0.24);
        for joint in &mut q[rig::SPINE..=rig::UPPER_CHEST] {
            *joint = Quat::from_rotation_x(-0.048);
        }
        q[rig::NECK] = Quat::from_rotation_x(-pitch * 0.37 - lift * 0.14);
        q[rig::HEAD] = Quat::from_rotation_x(-pitch * 0.30 - lift * 0.16);
        // From overhead down to the hips, and back up close to the chest with the elbows folded.
        let sweep = 1.45 - 1.05 * phase.cos();
        let fold = (-phase.sin()).max(0.0);
        for h in 0..2 {
            let (s, arm, thigh) = (side(h), rig::UPPER_ARM[h], rig::UPPER_LEG[h]);
            let (pull, reach) = (s * phase.sin(), s * phase.cos());
            let scull = vec3(s * 0.72, -0.52 + pull * 0.10, 0.3 + reach * 0.35);
            let stroke = vec3(s * (0.24 + 0.52 * pull.abs()), reach, pull * 0.85);
            let haul = vec3(s * sweep.sin() * (0.85 - 0.35 * fold) + s * 0.12, sweep.cos(), sweep.sin() * (0.45 + 0.3 * fold));
            let upper = scull.lerp(stroke, k).lerp(haul, lift).normalize_or(Vec3::X * s);
            let bend = vec3(-s * 0.44, -0.25, 0.68) * (1.0 - reach.max(0.) * k);
            let forearm = (upper + bend.lerp(vec3(-s * 0.35, 0.2 + 1.1 * fold, 0.3), lift)).normalize_or(upper);
            q[rig::SHOULDER[h]] = Quat::IDENTITY;
            q[arm] = Quat::from_rotation_arc(Vec3::X * s, upper);
            q[arm + 1] = q[arm].inverse() * Quat::from_rotation_arc(upper, forearm) * q[arm];
            q[arm + 2] = Quat::IDENTITY;
            let kick = s * (phase * 2.0).sin();
            q[thigh] = Quat::from_rotation_x(-0.14 * (1.0 - lift) + kick * 0.22) * Quat::from_rotation_z(s * 0.10 * (1.0 - 0.6 * lift));
            q[thigh + 1] = Quat::from_rotation_x(0.26 + kick * 0.19);
            q[thigh + 2] = Quat::from_rotation_x(0.41);
            q[thigh + 3] = Quat::IDENTITY;
        }
    }
}

/// She stands on something, so nothing of her may be below it.
fn grounded(s: MoveState) -> bool {
    use MoveState::*;
    matches!(s, Ground | Land | HardLand | Dodge | Slide | Guard | Cover | Push | Interact | Melee | Haul | Hurt | Dead | Victory)
}

impl Animator {
    pub fn new() -> Self {
        Self { aim_dir: Vec3::Z, next_gun: 1, fingers: [Fingers::RELAXED; 2], patience: 6.0, short: 1.0, ..Self::default() }
    }

    /// `pos`/`rot` = character root; needed for world-space IK.
    pub fn update(&mut self, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        self.update_on(dt, pos, rot, i, &|_| None)
    }
    /// The same over known ground: her feet stand on the treads of a stair while `pos` follows their slope.
    pub fn update_on(&mut self, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput, ground: Ground) {
        let dt = dt.clamp(1e-4, 0.1);
        self.footsteps.clear();
        // Carry planted contacts and the previous body sample together. A
        // moving floor contributes neither a stride nor a braking impulse.
        if let Some(root) = &mut self.root {
            root.pos += i.support_delta;
            for foot in &mut self.feet {
                if let Some((at, _)) = &mut foot.held {
                    *at += i.support_delta;
                }
                foot.from += i.support_delta;
                if let Some(next) = &mut foot.next {
                    *next += i.support_delta
                }
            }
        }
        self.measure(dt, pos, rot, i);
        let motion = self.choose(i);
        let continuous = matches!(motion, Motion::Locomotion | Motion::Strafe | Motion::Air | Motion::Travel(_) | Motion::Swing(_));
        let restarted = i.state == self.last.0 && i.t + 1e-4 < self.last.1 && !continuous;
        let changed = self.motion != Some(motion) || restarted;
        self.last = (i.state, i.t);
        if changed {
            self.clock = 0.0
        } else {
            self.clock += dt
        }
        if changed {
            self.enter(motion)
        }
        let mut body = self.sample(motion, dt, rot, i);
        // Taken before the seam is blended: hands still on their way must not drag the body along.
        let own = body.world();
        self.grips = std::array::from_fn(|h| rig::grip(&own, h));
        self.touch(&own, dt, motion, i);
        if let Some(from) = self.motion.filter(|_| changed) {
            self.inertia.start(&self.out, &self.out_vel, &body, transition(from, motion))
        } else if self.cut_short {
            self.inertia.start(&self.out, &self.out_vel, &body, 0.07)
        }
        self.motion = Some(motion);
        self.inertia.apply(&mut body, dt);
        self.out_vel = rig::Delta::between(&self.out, &body, dt);
        self.out = body.clone();

        self.absorb_root(&mut body, dt, rot);
        self.push_off(&mut body, dt, pos, i);
        self.stand(&mut body, dt, pos, rot, i, ground);
        self.breathe(&mut body, dt, i);
        self.aim_guns(&mut body, dt, pos, rot, i);
        self.hold(&mut body, dt, pos, rot, i);
        self.clear_floor(&mut body, dt, pos, rot, i);
        self.look(&mut body, dt, pos, rot, i);
        let thinking = matches!(self.fidget, Some(C::IdleLook | C::IdleLookR | C::IdleThink | C::IdleThinkR));
        self.face = self.mood.update(dt, i, self.effort, self.clock, thinking);
        if matches!(i.state, MoveState::Ground | MoveState::Victory) && i.look_at.is_none() && i.aim.is_none() {
            body.rot[rig::HEAD] *= self.face.tilt();
        }
        self.swim(&mut body, dt, i);
        self.write(&body, dt, i);
    }

    /// Blends the stroke over the pose. Its rhythm does not follow the speed: swimming up is a long, slow pull.
    fn swim(&mut self, body: &mut Body, dt: f32, i: &AnimInput) {
        let swimming = i.state == MoveState::Swim;
        // Hands that reach for a hold must not wait for the stroke to end.
        let fade = if swimming { 0.06 } else if i.hands.is_some() { 0.02 } else { 0.08 };
        let w = &mut self.water;
        if w.wet < 0.01 {
            if !swimming {
                w.wet = 0.0;
                return;
            }
            (w.phase, w.crawl, w.rise) = (0.0, smooth(0.12, 3.2, i.speed), 0.0);
        }
        ease(&mut w.wet, if swimming { 1.0 } else { 0.0 }, fade, dt);
        if swimming {
            ease(&mut w.crawl, smooth(0.12, 3.2, i.speed), 0.06, dt);
            ease(&mut w.rise, smooth(0.6, 2.2, i.vy), 0.12, dt);
        }
        w.phase = (w.phase + dt * (5.6 - 1.8 * w.rise)).rem_euclid(2.0 * PI);
        let mut stroke = body.clone();
        w.pose(&mut stroke, i.vy.clamp(-4.0, 4.0));
        *body = body.blend(&stroke, w.wet);
    }
    pub fn set_expression(&mut self, f: Face, seconds: f32) {
        self.mood.hold(f, seconds)
    }
    /// Fallback for a line without text.
    pub fn set_talking(&mut self, on: bool) {
        self.mood.talking = on;
        self.mood.speech = None;
    }
    /// Localised subtitle and its current character position, or silence.
    pub fn set_dialogue(&mut self, line: Option<(&str, f32)>) {
        self.mood.talking = false;
        self.mood.speech = line.map(|(text, cursor)| face::vowels(text, cursor));
    }

    /// Her stride, for whoever wants to move in time with it.
    pub fn gait(&self) -> crate::camera::Gait {
        let walking = matches!(self.motion, Some(Motion::Locomotion | Motion::Strafe));
        crate::camera::Gait { phase: self.phase, rate: self.cadence, weight: if walking { self.moving } else { 0.0 } }
    }

    /// Tracks speed, turning, exertion and jumps of the root.
    fn measure(&mut self, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let last = self.root.unwrap_or(Root { pos, rot, vel: Vec3::ZERO, jump: Vec3::ZERO });
        let step = pos - last.pos;
        let mut vel = step / dt;
        let expected = last.vel * dt;
        let jump = step - expected;
        // Stopping dead, like landing, is no jump. Neither is a second one in a row, unless it takes the first one back: that is a new speed.
        // `push_off` takes care of leaving the ground.
        let launched = self.launch.is_some() && i.state == MoveState::Jump;
        let jumped = !launched && jump.length() > 0.1 && step.length() > expected.length() && jump.dot(last.jump) <= 0.0;
        let spin = (last.rot * rot.inverse()).normalize();
        let spin = if spin.w < 0.0 { -spin } else { spin }.to_scaled_axis();
        if step.length() > 1.5 {
            // This far in one step is a respawn, not movement.
            self.feet = Default::default();
            self.root_gap = Default::default();
            vel = Vec3::ZERO;
        } else {
            if jumped {
                self.root_gap.0 -= jump;
                vel = last.vel
            }
            if spin.length() > 0.35 {
                self.root_gap.1 += spin
            }
        }
        self.learn_slope(step, dt, i);
        if grounded(self.last.0) && matches!(i.state, MoveState::Jump | MoveState::Fall) {
            self.leave_ground(last, i)
        }
        let grounded = i.state == MoveState::Ground;
        let push = if grounded && !jumped { ((vel - last.vel) / dt).with_y(0.0).clamp_length_max(45.0) } else { Vec3::ZERO };
        self.accel = push + (self.accel - push) * fade(0.03, dt);
        self.root = Some(Root { pos, rot, vel, jump: if jumped { jump } else { Vec3::ZERO } });
        let turn = if spin.length() > 0.35 { 0.0 } else { -spin.y / dt };
        ease(&mut self.turning, turn, 0.06, dt);

        ease(&mut self.speed, i.speed, 0.04, dt);
        self.momentum = if grounded { i.speed.max(self.momentum - 14.0 * dt) } else { 0.0 };
        self.braking = grounded && i.aim.is_none() && i.speed < 0.4 && (self.momentum > 2.4 || (self.braking && self.clock < clips().info(self.stop).seconds));
        self.wait(dt, grounded && i.speed < 0.1 && i.aim.is_none() && !self.braking && !self.crouching, i.look_at.is_some());
        if self.braking || self.fidget.is_some() {
            self.feet.iter_mut().for_each(Foot::rest);
        }
        if matches!(i.state, MoveState::Jump | MoveState::Fall) {
            self.drop = i.vy
        } else {
            self.impact = if self.drop < 0.0 { -self.drop } else { self.impact };
            self.drop = 0.0
        }
        let hard = match i.state {
            MoveState::Ground => smooth(2.0, 6.0, i.speed) * 0.7,
            MoveState::LedgeClimb | MoveState::LedgeSlip | MoveState::Melee | MoveState::Haul | MoveState::Dodge | MoveState::AirKick | MoveState::Slide | MoveState::Push | MoveState::WallClimb => 0.9,
            MoveState::Dead | MoveState::Lounge => 0.0,
            _ => 0.45,
        };
        let half_life = if hard > self.effort { 1.6 } else { 3.0 };
        ease(&mut self.effort, hard, half_life, dt);
    }

    /// Remembers with which foot she leaves the ground. That foot stays there while the leg pushes.
    fn leave_ground(&mut self, last: Root, i: &AnimInput) {
        self.jumped = i.state == MoveState::Jump;
        self.mirrored = self.phase < 0.5;
        self.leaping = smooth(1.2, 3.2, i.speed);
        self.launch = self.jumped.then_some((0.0, last.pos.y));
        if self.jumped {
            let w = self.shown().world();
            for (h, f) in self.feet.iter_mut().enumerate() {
                let foot = rig::UPPER_LEG[h] + 2;
                let ball = last.pos + last.rot * (w.pos[foot] + w.rot[foot] * PIVOT);
                f.planted = ball.y < last.pos.y + f.height + 0.05 && (self.leaping < 0.5 || self.mirrored == (h == 0));
                f.held = Some((ball, yaw_pitch(last.rot * w.rot[foot] * Vec3::Z).0));
                f.step = 0.0
            }
        }
    }

    /// What the stair measurements need to know about a pose: joints and skin of the feet relative to the root, which feet stand, and
    /// whether the motion has just changed.
    #[cfg(test)]
    pub(crate) fn stance(&self) -> Stance {
        let w = self.shown().world();
        let skin = |leg: usize| (leg + 2..leg + 4).flat_map(|b| clips().hull[b].iter().map(move |p| (b, *p))).map(|(b, p)| w.pos[b] + w.rot[b] * p).collect();
        Stance {
            hips: w.pos[0],
            head: w.pos[rig::HEAD],
            balls: rig::UPPER_LEG.map(|leg| w.pos[leg + 2] + w.rot[leg + 2] * PIVOT),
            soles: rig::UPPER_LEG.map(skin),
            planted: self.feet.map(|f| f.planted),
            loose: self.feet.map(|f| f.loose),
            entered: self.clock == 0.0,
            held_back: self.wanted > 1.0,
        }
    }

    /// Pose either stance for the model sheet without waiting for the random idle.
    #[cfg(test)]
    pub(crate) fn preview_thought(&mut self, other: bool) {
        self.fidget = Some(if other { C::IdleThinkR } else { C::IdleThink });
    }

    /// Plays a fidget now and then while she waits: never the same kind twice in a row, and on the leg she stands on.
    fn wait(&mut self, dt: f32, waiting: bool, curious: bool) {
        const FIDGETS: [[C; 2]; 6] = [
            [C::IdleLook, C::IdleLookR],
            [C::IdleThink, C::IdleThinkR],
            [C::IdleHair, C::IdleHairR],
            [C::IdleStretch, C::IdleStretchR],
            [C::IdleGlove, C::IdleGloveR],
            [C::IdleBoot, C::IdleBootR],
        ];
        if !waiting {
            self.still = 0.0;
            self.fidget = None;
            return;
        }
        self.still += dt;
        let half = self.idle.rem_euclid(clips().info(C::Idle).seconds);
        let other = half > OTHER_LEG && half < 10.0;
        match self.fidget {
            Some(c) if self.motion == Some(Motion::Play(c)) && self.clock >= clips().info(c).seconds => {
                self.fidget = None;
                self.still = 0.0;
                self.patience = 3.5 + 6.0 * self.dice();
            }
            None if self.still > self.patience && (other || half < 4.0) => {
                // While something nearby has her attention she does not look around.
                let first = if curious { 2 } else { 0 };
                let kinds = FIDGETS.len() - first;
                let pick = first + (self.dice() * kinds as f32) as usize % kinds;
                self.fidgeted = if pick == self.fidgeted { first + (pick - first + 1) % kinds } else { pick };
                self.fidget = Some(FIDGETS[self.fidgeted][other as usize]);
            }
            _ => {}
        }
    }
    /// Deterministic noise in 0..1.
    fn dice(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 16) as f32 / 65536.0
    }

    /// Velocity in body axes: x towards her left, y up, z forward.
    fn velocity(&self) -> Vec3 {
        self.root.map_or(Vec3::ZERO, |r| r.rot.inverse() * r.vel)
    }

    /// Maps the simulation state to a clip.
    fn choose(&mut self, i: &AnimInput) -> Motion {
        use Motion::*;
        if i.state != MoveState::Dodge {
            self.dodge = None
        }
        if self.braking && self.motion != Some(Play(self.stop)) {
            // Which leg brakes: tried out from every phase, this one leaves her the fewest frames without a foot on the ground.
            let p = (self.phase - 0.04).rem_euclid(1.0);
            self.stop = if (0.19..0.37).contains(&(p % 0.5)) != (p >= 0.5) { C::StopR } else { C::Stop }
        }
        match i.state {
            MoveState::Swim => Air,
            MoveState::Ground if self.finishing(i) => self.motion.unwrap_or(Locomotion),
            MoveState::Ground if i.aim.is_some() => Strafe,
            MoveState::Ground if self.braking => Play(self.stop),
            MoveState::Ground => self.fidget.map_or(Locomotion, Play),
            MoveState::Fall if i.vy < -LONG_FALL => Play(C::FallLong),
            MoveState::Jump | MoveState::Fall => Air,
            MoveState::Land if i.aim.is_some() => Strafe,
            MoveState::Land if i.speed > 1.5 => Locomotion,
            MoveState::Land => Play(C::Land),
            MoveState::HardLand => Play(C::LandHard),
            MoveState::Dodge => {
                let v = i.local_vel;
                Play(*self.dodge.get_or_insert(if v.x.abs() > v.y.abs() {
                    if v.x > 0.0 { C::CartwheelR } else { C::CartwheelL }
                } else if v.y < 0.0 {
                    C::Backflip
                } else {
                    C::Roll
                }))
            }
            MoveState::LedgeHang => Play(C::Hang),
            MoveState::LedgeShimmy => {
                let v = self.velocity().x;
                let left = if v.abs() > 0.05 { v > 0.0 } else { i.shimmy < 0.0 };
                Travel(if left { C::ShimmyL } else { C::ShimmyR })
            }
            MoveState::LedgeClimb => Play(C::Climb),
            MoveState::LedgeSlip => Play(C::Slip),
            MoveState::WallClimb => Travel(C::Wall),
            MoveState::PoleSwing => Swing(C::Pole),
            MoveState::GrappleSwing => Swing(C::Rope),
            MoveState::Push => Travel(if i.local_vel.y < -0.05 || (i.local_vel.y < 0.05 && self.motion == Some(Travel(C::Pull))) { C::Pull } else { C::Push }),
            MoveState::Interact => Play(C::Lever),
            MoveState::Melee => Play(blow_clip(Move::of(i.combo))),
            MoveState::Haul => Play([C::HaulThrow, C::Haul1, C::Haul2, C::HaulRelease][i.combo as usize % 4]),
            MoveState::Guard => Play(C::Guard),
            MoveState::Cover if i.aim.is_some() => Strafe,
            MoveState::Cover => Locomotion,
            MoveState::Lounge if i.combo >= bed::IN => Play(BED[(i.combo - bed::IN) as usize % BED.len()]),
            MoveState::Lounge => Play([C::Recline, C::Lounge, C::LoungeFeet, C::LoungeSky, C::LoungeStretch, C::Rise][i.combo as usize % 6]),
            MoveState::AirKick => Play(if Move::of(i.combo) == Move::Dive { C::Dive } else { C::AirKick }),
            MoveState::Slide => Play(C::Slide),
            MoveState::Hurt => Play(C::Hurt),
            MoveState::Dead => Play(C::Death),
            MoveState::Victory => Play(C::Victory),
        }
    }

    /// The controller is already free to move, but standing still she completes the recovery of landings, kicks and the like.
    fn finishing(&self, i: &AnimInput) -> bool {
        use C::*;
        let Some(Motion::Play(c @ (Land | LandHard | Roll | CartwheelL | CartwheelR | Backflip | Kick1 | Kick2 | Kick3 | HaulRelease | Lever | Hurt))) = self.motion else {
            return false;
        };
        i.aim.is_none() && i.speed < 0.6 && !self.crouching && self.clock * rate(c) < clips().info(c).seconds
    }

    /// Prepares what the start of a motion depends on.
    fn enter(&mut self, m: Motion) {
        let falling = matches!(self.motion, Some(Motion::Air | Motion::Play(C::FallLong)));
        match m {
            Motion::Locomotion | Motion::Strafe if falling => {
                // The leading leg takes the weight and the knees give in.
                (self.phase, self.rested) = (if self.mirrored { 0.52 } else { 0.02 }, false);
                self.dip.v -= (self.impact * 0.018).min(0.16) * DIP_KICK;
            }
            // The roll has just put the right foot down.
            Motion::Locomotion | Motion::Strafe if self.motion == Some(Motion::Play(C::Roll)) => (self.phase, self.rested) = (0.55, false),
            Motion::Play(c @ (C::Land | C::LandHard | C::Stop)) => self.idle = -clips().info(c).seconds / rate(c),
            Motion::Play(c @ (C::StopR | C::Roll)) => self.idle = OTHER_LEG - clips().info(c).seconds / rate(c),
            _ => {}
        }
    }

    fn sample(&mut self, m: Motion, dt: f32, rot: Quat, i: &AnimInput) -> Body {
        let lib = clips();
        self.idle += dt;
        match m {
            Motion::Locomotion => self.locomotion(dt, i.tread),
            Motion::Strafe => self.strafe(dt, i),
            Motion::Air => {
                ease(&mut self.leaping, smooth(1.2, 3.2, i.speed), 0.08, dt);
                // The way down never comes to rest before the long fall takes over.
                let down = (1.0 - (1.0 + i.vy / LONG_FALL).clamp(0.0, 1.0).powf(1.7)) * 0.5;
                let p = if i.vy > 0.0 { 0.5 - i.vy / 12.0 } else { 0.5 + down };
                // Without a jump the legs just reach for the ground.
                let p = if self.jumped { p } else { 0.7 + 0.6 * down };
                let mut body = lib.phase(C::Hop, p).blend(&lib.phase(if self.mirrored { C::LeapR } else { C::Leap }, p), self.leaping);
                let (sin, cos) = (self.clock * 11.0).sin_cos();
                let paddle = smooth(-2.0, -8.0, i.vy);
                for h in 0..2 {
                    body.turn(rig::UPPER_ARM[h], Quat::from_scaled_axis(vec3(0.16 * cos * side(h), 0.0, 0.14 * sin) * paddle));
                    body.turn(rig::UPPER_LEG[h] + 1, Quat::from_rotation_x((0.16 + 0.16 * sin * side(h)) * paddle));
                }
                body
            }
            Motion::Play(C::Land) => lib.at(C::Idle, 0.0).blend(&lib.at(C::Land, self.clock * rate(C::Land)), (self.impact / 8.0).clamp(0.12, 1.0)),
            Motion::Play(C::Climb) => self.climb(i),
            Motion::Play(c) if i.state == MoveState::Lounge && i.shimmy < 0.0 => lib.at(c, self.clock).mirrored(),
            Motion::Play(c) if matches!(i.state, MoveState::Melee | MoveState::AirKick) => {
                let body = lib.at(c, self.clock * i.pace * if i.state == MoveState::AirKick { rate(c) } else { blow_rate(c) });
                if i.combo & crate::combat::MIRROR != 0 { body.mirrored() } else { body }
            }
            Motion::Play(c) => lib.at(c, self.clock * rate(c)),
            Motion::Travel(c) => {
                let v = self.velocity();
                let along = match c {
                    C::ShimmyL => v.x,
                    C::ShimmyR => -v.x,
                    C::Push => v.z,
                    C::Pull => -v.z,
                    _ => {
                        if v.y.abs() >= v.x.abs() {
                            v.y
                        } else {
                            v.x.abs()
                        }
                    }
                };
                if let (C::Push | C::Pull, 0.0) = (c, self.clock) {
                    self.travel = self.match_stride(|p| lib.phase(c, p), lib.info(c).duty)
                }
                self.travel = (self.travel + along * dt / lib.info(c).stride()).rem_euclid(1.0);
                lib.phase(c, self.travel)
            }
            Motion::Swing(c) => {
                // Ahead of the pivot the feet lead, and at speed they trail.
                let up = Quat::from_rotation_y(-yaw_pitch(rot * Vec3::Z).0) * rot * Vec3::Y;
                let goal = 0.5 + 0.55 * (-up.z).atan2(up.y) - 0.07 * self.velocity().z.clamp(-7.0, 7.0);
                if self.clock == 0.0 {
                    self.travel = goal
                }
                ease(&mut self.travel, goal.clamp(0.0, 1.0), 0.08, dt);
                lib.phase(c, self.travel)
            }
        }
    }

    /// The pull-up. The controller takes 0.42 s plus 0.2 s per metre and moves the root like `climb_path` in build_anims.py.
    fn climb(&mut self, i: &AnimInput) -> Body {
        let lib = clips();
        let root = self.root.unwrap_or(Root { pos: Vec3::ZERO, rot: Quat::IDENTITY, vel: Vec3::ZERO, jump: Vec3::ZERO });
        if self.clock == 0.0 {
            self.edge = i.hands.map_or(root.pos + root.rot * vec3(0.0, lib.ledge_height(), 0.4), |h| (h[0] + h[1]) * 0.5);
            let height = (self.edge.y - root.pos.y).clamp(0.0, lib.ledge_height());
            let above = |p: f32| lib.ledge_height() * (1.0 - smooth(0.0, 0.68, p));
            self.climb_from = (0..34).map(|k| k as f32 / 50.0).find(|p| above(*p) <= height).unwrap_or(0.68);
            self.climb_time = 0.42 + 0.2 * height;
        }
        let t = (self.clock / self.climb_time).min(1.0);
        let p = self.climb_from + (1.0 - self.climb_from) * t;
        self.climbed = p;
        let mut body = lib.phase(C::Climb, p);
        // From a low ledge or a wall the root starts elsewhere than in the clip, but the stone is where it is.
        let clip = vec3(0.0, lib.ledge_height() * (smooth(0.0, 0.68, p) - 1.0), -0.40 + 0.74 * smooth(0.42, 1.0, p));
        let gap = clip - root.rot.inverse() * (root.pos - self.edge);
        body.hips += gap.with_x(0.0).clamp_length_max(0.5) * smooth(0.0, 0.4, t);
        body
    }

    /// Idle, walk, jog, run and sprint blended by speed. The cadence follows from speed / stride, so feet match the ground.
    fn locomotion(&mut self, dt: f32, tread: f32) -> Body {
        const GAITS: [C; 4] = [C::Walk, C::Jog, C::Run, C::Sprint];
        let lib = clips();
        let v = self.speed;
        let k = GAITS.iter().rposition(|g| lib.info(*g).speed <= v).unwrap_or(0).min(GAITS.len() - 2);
        let (a, b) = (lib.info(GAITS[k]), lib.info(GAITS[k + 1]));
        let w = ((v - a.speed) / (b.speed - a.speed)).clamp(0.0, 1.0);
        let moving = self.set_off(dt);
        let gait = Stride { length: a.stride() + (b.stride() - a.stride()) * w, duty: a.duty + (b.duty - a.duty) * w };
        let low = self.crouch.to(self.crouching as u8 as f32, 0.07, dt).clamp(0.0, 1.0);
        let sneak = lib.info(C::CrouchWalk);
        let gait = Stride { length: gait.length + (sneak.stride() - gait.length) * low, duty: gait.duty + (sneak.duty - gait.duty) * low };
        self.fit_stride(gait.length, tread, dt);
        let gait = Stride { length: gait.length * self.short, ..gait };
        let legs = |p: f32| lib.phase(GAITS[k], p).blend(&lib.phase(GAITS[k + 1], p), w);
        // The controller turns the body at once, and the motion follows. Meanwhile she stands on one foot, and the stride waits for it.
        let front = self.root.map_or(Vec3::Z, |r| r.rot * Vec3::Z);
        let way = self.root.map_or(Vec3::ZERO, |r| r.vel.with_y(0.0));
        let turns = moving > 0.3 && way.length() > 0.3 && front.dot(way.normalize()) < 0.6;
        let pivot = self.pivot.filter(|_| turns);
        self.cut_short = turns && pivot.is_none();
        self.pivot = turns.then(|| self.pick_up(&legs(0.0), &gait, front, pivot));
        if moving > 0.0 && std::mem::take(&mut self.rested) {
            self.phase = self.match_stride(|p| legs(p).blend(&lib.phase(C::CrouchWalk, p), low), gait.duty)
        }
        self.advance(v, moving, gait, dt);
        self.landing = Some(touch_down(|p| legs(p).blend(&lib.phase(C::CrouchWalk, p), low), self.phase));
        let upright = lib.at(C::Idle, self.idle).blend(&legs(self.phase), moving);
        if low < 1e-3 {
            return upright;
        }
        upright.blend(&lib.at(C::Crouch, self.idle).blend(&lib.phase(C::CrouchWalk, self.phase), moving), low)
    }

    /// Forward, backward and sideways steps blended by direction while the upper body stays on target.
    fn strafe(&mut self, dt: f32, i: &AnimInput) -> Body {
        let lib = clips();
        let moving = self.set_off(dt);
        let veers = self.veers(dt);
        (self.cut_short, self.pivot) = (veers, None);
        let v = vec2(-i.local_vel.x, i.local_vel.y);
        if v.length() > 0.2 {
            let d = v / (v.x.abs() + v.y.abs());
            let goals = [d.y.max(0.0), (-d.y).max(0.0), d.x.max(0.0), (-d.x).max(0.0)];
            // From standing the direction is free; while moving it has to turn over.
            let snap = moving < 0.15 || veers;
            for (w, goal) in self.ways.iter_mut().zip(goals) {
                if snap { *w = goal } else { ease(w, goal, 0.05, dt) }
            }
        }
        let total = self.ways.iter().sum::<f32>().max(1e-3);
        let ways = self.ways.map(|w| w / total);
        let all = || [C::AimF, C::AimB, C::AimL, C::AimR].into_iter().zip(ways).enumerate().filter(|(_, (_, w))| *w > 1e-3);
        let legs = |p: f32| {
            let (mut legs, mut sum) = (lib.phase(C::AimF, p), 0.0);
            for (_, (c, w)) in all() {
                sum += w;
                legs = legs.blend(&lib.phase(c, p), w / sum)
            }
            legs
        };
        let (mut length, mut duty) = (Vec2::ZERO, 0.0);
        for (k, (c, w)) in all() {
            length += lib.info(c).stride() * w * if k < 2 { Vec2::Y } else { Vec2::X };
            duty += lib.info(c).duty * w
        }
        let gait = Stride { length: length.length().max(0.4), duty };
        self.fit_stride(gait.length, i.tread, dt);
        let gait = Stride { length: gait.length * self.short, ..gait };
        if veers || moving > 0.0 && std::mem::take(&mut self.rested) {
            self.phase = self.match_stride(legs, gait.duty)
        }
        self.advance(self.speed, moving, gait, dt);
        self.landing = Some(touch_down(legs, self.phase));
        lib.at(C::AimIdle, self.clock).blend(&legs(self.phase), moving)
    }

    /// She has turned off her course sharply since the last call.
    fn veers(&mut self, dt: f32) -> bool {
        let v = self.root.map_or(Vec3::ZERO, |r| r.vel.with_y(0.0));
        if self.moving < 0.3 {
            self.course = Vec3::ZERO
        }
        if self.moving < 0.3 || v.length() < 0.5 {
            return false;
        }
        let way = v.normalize();
        let new = self.course == Vec3::ZERO;
        let sharp = !new && self.course.dot(way) < 0.5;
        self.course = way.lerp(self.course, if new || sharp { 0.0 } else { fade(0.05, dt) }).normalize_or(way);
        sharp
    }
    /// Goes on with the stride from wherever the foot on the ground is, seen along the new `course`. `landing` = the gait as the left
    /// foot touches down. Returns that foot.
    fn pick_up(&mut self, landing: &Body, gait: &Stride, course: Vec3, foot: Option<usize>) -> usize {
        let Some(root) = self.root else { return 0 };
        let ball = |b: &Body, h: usize| {
            let (w, foot) = (b.world(), rig::UPPER_LEG[h] + 2);
            root.pos + root.rot * (w.pos[foot] + w.rot[foot] * PIVOT)
        };
        let now = self.shown();
        let at: [Vec3; 2] = std::array::from_fn(|h| self.feet[h].held.map_or(ball(&now, h), |f| f.0));
        let h = foot.unwrap_or(match self.feet.map(|f| f.planted) {
            [true, false] => 0,
            [false, true] => 1,
            _ => (at[1].y < at[0].y) as usize,
        });
        let ahead = (ball(landing, 0) - at[h]).dot(course);
        self.phase = ((ahead / (gait.length * gait.duty)).clamp(0.0, 0.85) * gait.duty + 0.5 * h as f32).fract();
        h
    }

    /// Fraction of a stride that fits best to how she stands now: above all, the foot that carries her stays where it is.
    fn match_stride(&self, legs: impl Fn(f32) -> Body, duty: f32) -> f32 {
        let ball = |b: Body| {
            let w = b.world();
            rig::UPPER_LEG.map(|leg| w.pos[leg + 2] + w.rot[leg + 2] * PIVOT)
        };
        let now = ball(self.shown());
        let cost = |p: f32| {
            let there = ball(legs(p));
            let part = |h: usize| {
                let since = (p + 0.5 * h as f32).fract();
                // It should not have to leave right away.
                let (weight, late) = if since < duty { (3.0, (since / duty - 0.6).max(0.0) * 0.1) } else { (1.0, 0.0) };
                now[h].distance_squared(there[h]) * weight + late
            };
            part(0) + part(1)
        };
        (0..32).map(|k| k as f32 / 32.0).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(0.0)
    }

    /// Weight of the gait against standing. It lags behind the speed, because the controller reaches full speed in a few frames.
    fn set_off(&mut self, dt: f32) -> f32 {
        let goal = smooth(0.05, 1.1, self.speed);
        ease(&mut self.moving, goal, 0.04, dt);
        if goal == 0.0 && self.moving < 0.01 {
            self.moving = 0.0
        }
        self.moving
    }

    /// Advances the gait at ground speed `v` and reports the contacts crossed on the way.
    fn advance(&mut self, v: f32, moving: f32, gait: Stride, dt: f32) {
        if moving <= 0.0 {
            self.feet.iter_mut().for_each(Foot::rest);
            (self.rested, self.cadence) = (true, 0.0);
            return;
        }
        let before = self.phase;
        let most = MAX_CADENCE + (STAIR_CADENCE - MAX_CADENCE) * smooth(1.0, 0.8, self.short);
        self.cadence = (v / (gait.length * smooth(0.05, 1.1, v).max(0.2))).min(most);
        self.phase = (before + self.cadence * dt).fract();
        for (foot, at) in [(0u8, 0.02), (1u8, 0.52)] {
            if moving > 0.3 && (before - at).rem_euclid(1.0) > (self.phase - at).rem_euclid(1.0) {
                self.footsteps.push(foot)
            }
        }
        for (h, f) in self.feet.iter_mut().enumerate() {
            let p = (self.phase + 0.5 * h as f32).fract();
            f.walk(p, gait.duty);
            f.air = ((p - gait.duty) / (1.0 - gait.duty)).clamp(0.0, 1.0);
            f.left = (1.0 - p) / self.cadence.max(0.2)
        }
    }

    /// On steep ground she takes shorter steps, whole treads at a time where there are any.
    fn fit_stride(&mut self, length: f32, tread: f32, dt: f32) {
        let steep = smooth(0.14, 0.5, self.climb.abs());
        let mut goal = 1.0 - 0.38 * steep;
        // No faster than the legs can turn over.
        let least = (self.speed / (STAIR_CADENCE * length.max(0.1))).min(1.0);
        goal = goal.max(least);
        if tread > 0.15 && steep > 0.3 {
            let whole = |treads: f32| 2.0 * treads * tread / length.max(0.1);
            let treads = 0.5 * length * goal / tread;
            if (treads - self.treads).abs() > 0.65 { self.treads = treads.round().max(1.0) }
            let whole = if whole(self.treads) < least { whole(self.treads + 1.0) } else { whole(self.treads) };
            if (0.75..1.3).contains(&(whole / goal)) { goal = whole.min(1.05) }
        }
        let goal = if self.speed < 0.3 { 1.0 } else { goal };
        ease(&mut self.short, goal, 0.1, dt)
    }

    /// Clips that are not gaits: a foot stands if it is down and still, over the ground or relative to the root.
    fn touch(&mut self, w: &rig::World, dt: f32, m: Motion, i: &AnimInput) {
        let moving = self.velocity();
        let clip = matches!(m, Motion::Play(c) if !(c == self.stop && self.braking) && Some(c) != self.fidget);
        if let Motion::Travel(c @ (C::Push | C::Pull)) = m {
            for (h, f) in self.feet.iter_mut().enumerate() {
                f.walk((self.travel + 0.5 * h as f32).fract(), clips().info(c).duty)
            }
        }
        for (h, f) in self.feet.iter_mut().enumerate() {
            let foot = rig::UPPER_LEG[h] + 2;
            let at = w.pos[foot] + w.rot[foot] * PIVOT;
            // Between two motions there is no speed to speak of.
            let v = if self.clock > 0.0 { ((at - f.clip) / dt).with_y(0.0) } else { Vec3::ZERO };
            f.clip = at;
            if clip {
                let still = v.length() < 0.3 || (v + moving.with_y(0.0)).length() < 0.8;
                f.stand(grounded(i.state) && at.y < 0.095 && still, smooth(0.09, 0.13, at.y))
            }
        }
    }

    fn learn_slope(&mut self, step: Vec3, dt: f32, i: &AnimInput) {
        let run = step.xz().length();
        if !grounded(i.state) || i.state == MoveState::Hurt || run > 1.5 {
            self.slope = Vec2::ZERO;
        } else if run > 1e-3 && grounded(self.last.0) {
            // Learnt per distance, not per time, so it stays right while she stands on a ramp.
            let along = step.xz() / run;
            let rise = (step.y / run).clamp(-1.2, 1.2);
            self.slope += along * (rise - self.slope.dot(along)) * (1.0 - fade(0.18, run));
        }
        let vel = self.root.map_or(Vec3::ZERO, |r| r.vel.with_y(0.0));
        if vel.length() > 0.3 {
            self.way = vel.normalize()
        }
        let climb = if vel.length() > 0.3 { self.slope.dot(self.way.xz()) } else { 0.0 };
        ease(&mut self.climb, climb, 0.07, dt);
    }

    /// Hides sudden jumps of the root by letting the body catch up.
    fn absorb_root(&mut self, body: &mut Body, dt: f32, rot: Quat) {
        let (gap, spin) = self.root_gap;
        if gap == Vec3::ZERO && spin == Vec3::ZERO {
            return;
        }
        body.hips += rot.inverse() * gap.clamp_length_max(1.0);
        body.rot[0] = rot.inverse() * Quat::from_scaled_axis(spin) * rot * body.rot[0];
        let keep = fade(ROOT_HALF_LIFE, dt);
        self.root_gap = if gap.length() + spin.length() < 1e-3 { Default::default() } else { (gap * keep, spin * keep) };
    }

    /// The controller leaves the ground at full speed in one step. The body follows a moment later: it sinks, the legs stretch, and then
    /// it has caught up.
    fn push_off(&mut self, body: &mut Body, dt: f32, pos: Vec3, i: &AnimInput) {
        self.trail = match &mut self.launch {
            Some((t, from)) if matches!(i.state, MoveState::Jump | MoveState::Fall) && *t < 0.2 => {
                *t += dt;
                (pos.y - *from) * (1.0 - smooth(0.02, 0.2, *t)) + 0.09 * (smooth(0.0, 0.05, *t) - smooth(0.05, 0.12, *t))
            }
            _ => {
                self.launch = None;
                self.trail * fade(0.03, dt)
            }
        };
        body.hips.y -= self.trail;
    }

    /// Uphill she steps further ahead of her hips, and downhill closer below them, or the leg would not reach the tread.
    fn ahead(&self) -> f32 {
        (self.climb * if self.climb > 0.0 { 0.2 } else { 0.3 }).clamp(-0.2, 0.13) * smooth(0.3, 1.5, self.speed)
    }

    /// How far the balls of both feet still have to go in the world before they touch down. Only a gait knows.
    fn landings(&self, way: Vec3, rot: Quat) -> Option<[Vec3; 2]> {
        let (root, legs) = (self.root?, self.landing?);
        if self.moving < 0.3 || self.cadence < 0.3 {
            return None;
        }
        Some(std::array::from_fn(|h| {
            let left = legs[h] + way * (legs[h].dot(way) * (self.short - 1.0));
            root.vel.with_y(0.0) * self.feet[h].left + rot * left
        }))
    }

    /// Leans against whatever pushes her, and keeps planted feet still in the world, on uneven ground too.
    fn stand(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput, ground: Ground) {
        let air = self.motion == Some(Motion::Air);
        let walking = match self.motion {
            Some(Motion::Locomotion | Motion::Strafe) => true,
            Some(Motion::Play(c)) => c == self.stop && self.braking || Some(c) == self.fidget,
            _ => false,
        };
        let footed = walking || i.state != MoveState::Slide && grounded(i.state) && matches!(self.motion, Some(Motion::Play(_) | Motion::Travel(_)));
        let load = if walking { self.accel * if i.aim.is_some() { 0.5 } else { 1.0 } } else { Vec3::ZERO };
        let dip = self.dip.to(-0.05 * smooth(12.0, 32.0, load.length()), DIP_HALF_LIFE, dt).max(-0.24);
        // Into the hill on the way up, and a little back on the way down.
        let hill = if walking { self.way * (self.climb * if self.climb > 0.0 { 0.17 } else { 0.06 }).clamp(-0.05, 0.13) * smooth(0.3, 1.5, self.speed) } else { Vec3::ZERO };
        let lean = (load * 0.0105 + hill).clamp_length_max(0.24);
        let lean = rot.inverse() * vec3(self.lean[0].to(lean.x, 0.06, dt), 0.0, self.lean[1].to(lean.z, 0.06, dt));
        if !footed {
            for f in &mut self.feet {
                if air && f.planted {
                    continue;
                }
                f.held = None;
                f.planted = false;
                f.loose = false;
                f.step = 0.0;
                f.offset *= fade(0.05, dt);
                f.turn *= fade(0.05, dt);
                ease(&mut f.height, 0.0, 0.05, dt);
                f.next = None;
                f.tilt *= fade(0.05, dt)
            }
            let still = lean.length() < 1e-3 && dip > -1e-3;
            if still && i.state != MoveState::Land && self.feet.iter().all(|f| !f.planted && f.offset.length() < 1e-3) {
                self.give = 0.0;
                return;
            }
        }
        // A foot stays where it is while the root goes up and down.
        let gone = pos.y - std::mem::replace(&mut self.stood, pos.y) - i.support_delta.y;
        if gone.abs() < 0.3 && !air {
            self.feet.iter_mut().for_each(|f| f.height -= gone)
        }
        let w = body.world();
        let standing = self.speed < 0.15 || !matches!(self.motion, Some(Motion::Locomotion | Motion::Strafe | Motion::Play(C::Roll)));
        // Soles lie flat on a ramp too.
        let slope = self.slope;
        let soles: [Quat; 2] = std::array::from_fn(|h| {
            let tilt = self.feet[h].tilt;
            let up = rot.inverse() * vec3(-tilt.x, 1.0, -tilt.y).normalize();
            Quat::from_rotation_arc(Vec3::Y, up) * w.rot[rig::UPPER_LEG[h] + 2]
        });
        let mut ankles: [Vec3; 2] = std::array::from_fn(|h| {
            let foot = rig::UPPER_LEG[h] + 2;
            w.pos[foot] + w.rot[foot] * PIVOT - soles[h] * PIVOT
        });
        if standing {
            ease(&mut self.short, 1.0, 0.1, dt)
        }
        // Short steps keep their feet closer to the hips.
        let (way, front) = (rot.inverse() * self.way, rot * Vec3::Z);
        if walking {
            let ahead = self.ahead();
            for a in &mut ankles {
                *a += way * (a.dot(way) * (self.short - 1.0) + ahead)
            }
        }
        // Without it the controller has to say how high a standing foot is.
        let known = ground(pos).is_some();
        let landing = (walking && !standing).then(|| self.landings(way, rot)).flatten();
        let other_steps = [self.feet[1].step > 0.0, self.feet[0].step > 0.0];
        for (h, f) in self.feet.iter_mut().enumerate() {
            // The pivot is the ball: the heel is free to rise.
            let ball = soles[h] * PIVOT;
            if air {
                if let Some((place, _)) = f.held.filter(|_| f.planted) {
                    // Until the leg is straight.
                    let ankle = rot.inverse() * (place - pos) - ball;
                    f.offset = rot * (ankle - ankles[h]);
                    f.planted = ankle.distance(w.pos[rig::UPPER_LEG[h]]) < clips().length(rig::UPPER_LEG[0]);
                }
                ankles[h] += rot.inverse() * f.offset + Vec3::Y * f.height;
                continue;
            }
            let heading = yaw_pitch(rot * soles[h] * Vec3::Z).0;
            let reach = if self.pivot == Some(h) { 0.6 } else if standing { LOCK_DISTANCE } else { 1.75 * LOCK_DISTANCE };
            let at = pos + rot * (ankles[h] + ball);
            let plan = match landing {
                Some(l) => f.plan(at + l[h], at, pos, slope, self.way, front, ground),
                None => {
                    f.next = None;
                    Vec3::ZERO
                }
            };
            // At rest no boot stays halfway inside of a riser: she looks for room beside the place where it came to stand.
            let site = Site { root: pos, slope, front, ground };
            let (mut aside, mut reach) = (Vec3::ZERO, reach);
            if standing && landing.is_none() && (known || i.feet.is_none()) {
                aside = site.nearest(at, self.way, f.aside);
                if f.held.is_some_and(|(place, _)| !site.fits(place)) && site.fits(at + aside) { reach = 0.03 }
            }
            f.aside = aside;
            f.offset -= aside;
            f.hold(at + aside, heading, !walking, standing, reach, other_steps[h], plan, dt);
            f.offset += aside;
            ankles[h] += ball - Quat::from_rotation_y(f.turn) * ball;
            let under = pos + rot * (ankles[h] + ball) + f.offset;
            match i.feet.filter(|_| !known) {
                Some(t) => ease(&mut f.height, (t[h].y - pos.y).clamp(-0.35, 0.35), 0.007, dt),
                None => f.settle(under, pos, slope, front, ground, dt),
            }
            ankles[h] += rot.inverse() * f.offset + Vec3::Y * (f.height + 0.06 * (f.step * PI).sin());
        }

        // Tilt around the ground point below the hips, then let the legs reach back to their footholds.
        let tilt = Quat::from_scaled_axis(vec3(lean.z, 0.0, -lean.x));
        let rest = clips().offset[0];
        // The lower foot takes the hips down with it, unless it is only on its way there.
        let low = self.feet.iter().filter(|f| f.planted || !walking).map(|f| f.height).fold(0.0, f32::min);
        let low = if walking { -(0.06 + 0.1 * smooth(2.5, 5.0, self.speed)) * smooth(0.1, 0.7, self.climb.abs()) * smooth(0.3, 1.2, self.speed) + low * smooth(1.0, 0.2, self.speed) } else { low };
        body.hips = tilt * (rest + body.hips) - rest + Vec3::Y * (dip + self.sink.to(low, 0.05, dt));
        body.rot[0] = tilt * body.rot[0];
        let mut w = body.world();
        // The hips give way for a foot that is out of reach, but only a little while she moves: then it is time to lift the foot.
        let missing = |w: &rig::World, h: usize| ankles[h].distance(w.pos[rig::UPPER_LEG[h]]) - clips().length(rig::UPPER_LEG[0]);
        let mut room: f32 = if air {
            0.0
        } else if standing && walking {
            0.3
        } else {
            // The leg that goes down to the next tread takes the hips along.
            let down = self.feet.iter().filter_map(|f| f.next).map(|n| pos.y - n.y).fold(0.0, f32::max);
            0.07 + 0.06 * smooth(0.05, 0.3, down)
        };
        let before = body.hips.y;
        for _ in 0..3 {
            let excess = (missing(&w, 0).max(missing(&w, 1)) * 1.1).min(room);
            if excess <= 0.0 {
                break;
            }
            body.hips.y -= excess;
            room -= excess;
            w = body.world();
        }
        for (h, f) in self.feet.iter_mut().enumerate() {
            // One that is on its way has nothing to let go of.
            if footed && missing(&w, h) > 0.02 && !(f.next.is_some() && f.swing > 0.0) {
                f.let_go()
            }
        }
        let full = before - body.hips.y;
        let half_life = if full > self.give { 0.012 } else { 0.03 };
        ease(&mut self.give, full, half_life, dt);
        body.hips.y = before - self.give;
        w = body.world();
        for h in 0..2 {
            let hinge = w.rot[rig::UPPER_LEG[h]] * Vec3::X;
            let sole = Quat::from_rotation_y(self.feet[h].turn) * soles[h];
            body.reach(&mut w, rig::UPPER_LEG[h], ankles[h], hinge, sole, 1.0);
        }
    }

    /// Blends and corrections know nothing of the ground. Feet and hands that ended up below it are lifted one by one; anything else
    /// takes the whole body along.
    fn clear_floor(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let level = match self.launch {
            Some((_, from)) => from - pos.y,
            None if grounded(i.state) => 0.0,
            None => return,
        };
        let slope = rot.inverse() * vec3(self.slope.x, 0.0, self.slope.y);
        // Under a boot it is the ground below this foot that counts.
        let planes: [(Vec3, f32); 2] = std::array::from_fn(|h| {
            let f = &self.feet[h];
            (rot.inverse() * vec3(f.tilt.x, 0.0, f.tilt.y), f.height)
        });
        let depth = |w: &rig::World, bones: std::ops::Range<usize>| {
            let below = |b: usize| clips().hull[b].iter().map(move |p| (b, *p));
            bones.flat_map(below).map(|(b, p)| w.pos[b] + w.rot[b] * p).map(|p| level + slope.dot(p.with_y(0.0)) - p.y).fold(f32::MIN, f32::max)
        };
        for f in &mut self.feet {
            ease(&mut f.lift, f.swing, 0.015, dt)
        }
        let mut w = body.world();
        let limbs = [rig::UPPER_LEG[0], rig::UPPER_LEG[1], rig::UPPER_ARM[0], rig::UPPER_ARM[1]];
        let trunk = [0..rig::UPPER_ARM[0], 14..16, 18..20].into_iter().map(|r| depth(&w, r)).fold(f32::MIN, f32::max);
        if trunk > 0.0 {
            body.hips.y += trunk;
            w = body.world();
        }
        for (k, limb) in limbs.into_iter().enumerate() {
            let bones = if k < 2 { limb + 2..limb + 4 } else { limb + 2..limb + 3 };
            let sunk = if k < 2 {
                let ((tilt, height), middle) = (planes[k], w.pos[limb + 3]);
                let skin = bones.flat_map(|b| clips().hull[b].iter().map(move |p| (b, *p))).map(|(b, p)| w.pos[b] + w.rot[b] * p);
                let deep = skin.map(|p| level + height + tilt.dot((p - middle).with_y(0.0)) - p.y).fold(f32::MIN, f32::max);
                deep + CLEARANCE * self.feet[k].lift
            } else {
                depth(&w, bones)
            };
            if sunk > 0.0 {
                let (tip, end) = (w.pos[limb + 2] + Vec3::Y * sunk, w.rot[limb + 2]);
                let hinge = w.rot[limb] * rig::rest_hinge(limb);
                body.reach(&mut w, limb, tip, hinge, end, 1.0);
            }
        }
    }

    fn breathe(&mut self, body: &mut Body, dt: f32, i: &AnimInput) {
        if i.state == MoveState::Dead {
            return;
        }
        self.breath = (self.breath + dt * (0.24 + 0.5 * self.effort)).fract();
        // Inhaling is quicker than exhaling.
        let p = self.breath;
        let air = if p < 0.4 { 0.5 - 0.5 * (p / 0.4 * PI).cos() } else { 0.5 + 0.5 * ((p - 0.4) / 0.6 * PI).cos() } * (1.0 + 1.2 * self.effort);
        body.turn(rig::CHEST, Quat::from_rotation_x(-0.014 * air));
        body.turn(rig::UPPER_CHEST, Quat::from_rotation_x(-0.026 * air));
        body.turn(rig::NECK, Quat::from_rotation_x(0.03 * air));
        for h in 0..2 {
            body.turn(rig::SHOULDER[h], Quat::from_rotation_z(side(h) * 0.04 * air))
        }
    }

    /// Turns the torso to the target and points both pistols at it.
    fn aim_guns(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let able = matches!(i.state, MoveState::Ground | MoveState::Cover | MoveState::Jump | MoveState::Fall | MoveState::Land)
            || i.state == MoveState::Melee && Move::of(i.combo) == Move::PointBlank;
        let target = i.aim.filter(|_| able).map(|p| rot.inverse() * (p - pos));
        let weight = smooth(0.0, 1.0, self.aim.to(target.is_some() as u8 as f32, 0.05, dt));
        self.armed = weight > if self.armed { 0.12 } else { 0.06 };
        for r in &mut self.recoil {
            r.to(0.0, 0.05, dt);
        }
        if i.fired {
            if self.long_gun {
                self.recoil[0].v += 30.0;
                self.recoil[1].v += 44.0;
            } else {
                self.recoil[self.next_gun as usize].v += 26.0;
                self.next_gun ^= 1
            }
        }
        self.both += (self.long_gun as u8 as f32 - self.both) * (1.0 - fade(0.06, dt));
        if weight < 1e-3 {
            return;
        }

        let mut w = body.world();
        let eye = (w.pos[rig::UPPER_ARM[0]] + w.pos[rig::UPPER_ARM[1]]) * 0.5;
        if let Some(t) = target {
            let (yaw, pitch) = yaw_pitch(t - eye);
            let wanted = Quat::from_rotation_y(yaw.clamp(-1.9, 1.9)) * Quat::from_rotation_x(-pitch.clamp(-1.2, 1.2)) * Vec3::Z;
            self.aim_dir = if weight < 0.05 { wanted } else { self.aim_dir.lerp(wanted, 1.0 - fade(0.025, dt)).normalize_or(wanted) };
        }
        let (yaw, pitch) = yaw_pitch(self.aim_dir);
        let facing = yaw_pitch(w.rot[rig::UPPER_CHEST] * Vec3::Z).0;
        const TORSO: [(usize, f32); 3] = [(rig::SPINE, 0.3), (rig::CHEST, 0.35), (rig::UPPER_CHEST, 0.35)];
        let kick = self.recoil[0].x + self.recoil[1].x;
        body.bend(&TORSO, Quat::from_rotation_y(wrap(yaw.clamp(-1.15, 1.15) - facing) * weight));
        body.bend(&TORSO, Quat::from_axis_angle(yaw_dir(yaw + PI / 2.0), (-0.45 * pitch - 0.05 * kick) * weight));

        w = body.world();
        let eye = (w.pos[rig::UPPER_ARM[0]] + w.pos[rig::UPPER_ARM[1]]) * 0.5;
        let across = Vec3::Y.cross(self.aim_dir).normalize_or(Vec3::X);
        for h in 0..2 {
            let (s, r) = (side(h), self.recoil[h].x);
            // The right hand holds the grip near the chest, the left one carries the barrel from below.
            let apart = self.aim_dir * (0.40 - 0.07 * r) + across * (s * 0.085) + Vec3::Y * (0.02 * r - 0.015);
            let long = if h == 0 { self.aim_dir * (0.43 - 0.05 * r) - across * 0.045 - Vec3::Y * 0.135 } else { self.aim_dir * (0.24 - 0.08 * r) - across * 0.075 - Vec3::Y * 0.10 };
            let wrist = eye + apart.lerp(long, self.both);
            let barrel = target.map_or(self.aim_dir, |t| (t - wrist).normalize_or(self.aim_dir));
            let barrel = Quat::from_axis_angle(across, -0.38 * r) * if barrel.dot(self.aim_dir) > 0.9 { barrel } else { self.aim_dir };
            // Wrists pass over the handles on the back of the belt (left)
            // and the thigh (right) on the way to the aiming pose.
            let (anchor, offset) = if h == 0 {
                (0, vec3(0.178, 0.038, -0.082))
            } else {
                (rig::UPPER_LEG[h], vec3(-0.112, 0.046, 0.091))
            };
            let holster = w.pos[anchor] + w.rot[anchor] * offset;
            let up = smooth(0.1, 0.9, weight);
            let hand = rig::hand(h, vec3(0.0, -1.0, 0.25), Vec3::NEG_X * s).slerp(rig::hand(h, barrel, -across * s), up);
            let out = across * (s * 0.12 * (up * PI).sin());
            let wrist = holster.lerp(wrist, up) + out;
            let hinge = (across * (s * 0.75) - Vec3::Y * up - self.aim_dir * (1.0 - up)).cross(wrist - w.pos[rig::UPPER_ARM[h]]);
            let to = wrist - w.pos[rig::UPPER_ARM[h]];
            self.bring(body, &mut w, h, to, hinge, hand, (1.0, smooth(0.0, 0.25, weight)), dt);
        }
    }

    /// Hands on ledges, walls, ropes, blocks and levers; the body hangs from where they really are.
    fn hold(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let gripping = if i.hands.is_some() { self.gripping(i) } else { [0.0; 2] };
        let near = |p: Vec3| rot.inverse() * (p - pos);
        let before = self.holds;
        self.holds = i.hands.map_or(self.holds, |p| p.map(near));
        self.wall = i.feet.map_or(self.wall, |p| p.map(near));
        for h in 0..2 {
            // A hold that suddenly is somewhere else is a new one.
            self.held[h] &= gripping[h] > 0.0 && before[h].distance(self.holds[h]) < 0.12;
            // A hand sets off from where it is, so there is nothing to blend on the way in.
            self.grip[h] = gripping[h].max(self.grip[h] - dt / 0.2)
        }
        let mut goals = self.holds;
        if i.state == MoveState::LedgeClimb {
            // The fingers stay hooked over the edge until the palms can lie on top.
            goals.iter_mut().for_each(|g| g.z -= 0.06 * (1.0 - smooth(0.12, 0.36, self.climbed)))
        }
        let total = (gripping[0] + gripping[1]).max(1.0);
        let shift = (0..2).map(|h| (goals[h] - self.grips[h]) * gripping[h] / total).sum::<Vec3>();
        let shift = match i.state {
            MoveState::Push => vec3(shift.x, 0.0, shift.z).clamp_length_max(0.2),
            MoveState::LedgeClimb | MoveState::Jump | MoveState::Fall => Vec3::ZERO,
            _ => shift.clamp_length_max(0.45),
        };
        let half_life = if i.hands.is_some() { 0.04 } else { 0.06 };
        let mut axis = 0..3;
        body.hips += Vec3::from(self.hang.each_mut().map(|s| s.to(shift[axis.next().unwrap()], half_life, dt)));
        if self.grip.iter().chain([&self.near, &self.sole]).all(|w| *w < 0.01) {
            return;
        }
        if i.state == MoveState::GrappleSwing {
            // Sideways motion drags the legs behind, pivoting on the hands.
            let pivot = (goals[0] + goals[1]) * 0.5 - clips().offset[0];
            let drag = Quat::from_rotation_z(self.drag.to(i.lean * 0.9, 0.12, dt));
            body.hips = pivot + drag * (body.hips - pivot);
            body.rot[0] = drag * body.rot[0];
        }
        let hanging = matches!(i.state, MoveState::LedgeHang | MoveState::LedgeShimmy | MoveState::WallClimb);
        let stone = i.feet.is_some() || i.state == MoveState::LedgeClimb;
        let caught = !matches!(i.state, MoveState::Push | MoveState::Jump | MoveState::Fall);
        self.hung = if hanging { self.hung + dt } else { 0.0 };
        let mut w = body.world();
        if hanging {
            // Hands far apart pull her up: the arms do not get longer. Just caught, she still has to fall into them.
            for h in [0, 1, 0, 1, 0, 1] {
                let arm = rig::UPPER_ARM[h];
                let to = goals[h] - w.rot[arm + 2] * rig::grip_offset(h) - w.pos[arm];
                let excess = to.length() - clips().length(arm);
                if excess > 0.0 {
                    body.hips += to.normalize() * excess * self.grip[h] * smooth(0.0, 0.2, self.hung);
                    w = body.world()
                }
            }
        }
        let last = self.shown().world();
        for h in 0..2 {
            let arm = rig::UPPER_ARM[h];
            let soft = 1.0 - fade(0.03, dt) * smooth(0.0, 0.5, self.grip[h]);
            let turn = last.rot[arm + 2].slerp(w.rot[arm + 2], soft);
            let goal = goals[h] - turn * rig::grip_offset(h) - w.pos[arm];
            let from = last.pos[arm + 2] - last.pos[arm];
            // Letting go, the arm leaves from where it is.
            let mut to = if gripping[h] > 0.0 { goal } else { from };
            if !self.held[h] && gripping[h] > 0.0 {
                to = rig::swing(from, goal.clamp_length_max(clips().length(arm)), h, if caught { 26.0 } else { 14.0 } * dt, dt);
                let face = goal.z - 0.04;
                if stone && to.y < goal.y - 0.03 && to.z > face {
                    // Up along the face of the stone, not through it.
                    to.z = face.max(from.z - 3.0 * dt)
                }
            }
            if self.grip[h] == 0.0 {
                continue;
            }
            let elbow = w.rot[arm] * rig::rest_hinge(arm);
            let shoulder = w.pos[arm];
            self.bring(body, &mut w, h, to, elbow, turn, (soft, smooth(0.0, 1.0, self.grip[h])), dt);
            self.held[h] |= gripping[h] > 0.0 && w.pos[arm + 2].distance(shoulder + goal) < 0.01;
        }
        // Feet on the wall, and in any case none in it.
        ease(&mut self.sole, (i.feet.is_some() && hanging) as u8 as f32, 0.06, dt);
        ease(&mut self.near, i.feet.is_some() as u8 as f32, 0.015, dt);
        let firm = self.sole.max(self.near);
        if firm < 0.01 {
            return;
        }
        let wall = (goals[0].z + goals[1].z) * 0.5;
        for h in 0..2 {
            let leg = rig::UPPER_LEG[h];
            let (mut ankle, mut sole) = (w.pos[leg + 2], w.rot[leg + 2]);
            // Balls of the feet on the wall, toes out a little.
            sole = sole.slerp(Quat::from_rotation_y(side(h) * 0.35) * Quat::from_rotation_x(-0.15), self.sole);
            ankle = ankle.lerp(self.wall[h] - sole * BALL, self.sole);
            ankle.z = ankle.z.min(wall - 0.01 - (sole * TIP).z);
            let hinge = w.rot[leg] * Vec3::X - Vec3::Y * (side(h) * 0.7 * self.sole);
            let hinge = rig::knee_before(wall - KNEE, ankle - w.pos[leg], w.pos[leg].z, hinge, h);
            let hinge = rig::hinge(&last, leg, ankle - w.pos[leg], hinge, 1.0 - fade(0.02, dt));
            body.reach(&mut w, leg, ankle, hinge, sole, firm);
        }
    }

    /// Moves the hand `h` to `to`, relative to the shoulder. Elbow and forearm follow from where they were: they turn a share `soft` of
    /// the way. An arm that would have to snap around goes only part of the way.
    fn bring(&self, body: &mut Body, w: &mut rig::World, h: usize, to: Vec3, elbow: Vec3, hand: Quat, (soft, weight): (f32, f32), dt: f32) {
        let arm = rig::UPPER_ARM[h];
        let shown = self.shown();
        let last = shown.world();
        let from = last.pos[arm + 2] - last.pos[arm];
        let before = (body.clone(), w.clone());
        for share in [1.0, 0.7, 0.45, 0.25] {
            (*body, *w) = before.clone();
            let to = from.lerp(to, share);
            let hinge = rig::hinge(&last, arm, to, elbow, soft * share);
            let hand = last.rot[arm + 2].slerp(hand, share);
            let wrist = w.pos[arm] + to;
            body.reach(w, arm, wrist, hinge, hand, weight);
            body.untwist(w, &last, arm, soft * share);
            if (arm..arm + 3).all(|b| shown.rot[b].angle_between(body.rot[b]) < FASTEST * dt) {
                break;
            }
        }
    }

    /// Grip the two upper quadrants without disturbing the locomotion
    /// solver. The wheel turns about the character's forward axis.
    pub fn at_wheel(&self, angle: f32) -> Pose {
        let mut pose = self.pose.clone();
        let mut body = self.shown();
        body.turn(rig::UPPER_CHEST, Quat::from_rotation_z(angle * 0.284));
        let mut w = body.world();
        for h in 0..2 {
            let radial = Quat::from_rotation_z(angle) * vec3(0.78 * side(h), 0.62578, 0.);
            let rim = WHEEL_HUB + radial * WHEEL_RADIUS;
            let hand = rig::hand(h, Vec3::Z, -radial);
            let wrist = rim - hand * rig::grip_offset(h);
            let joint = rig::UPPER_ARM[h];
            let hinge = vec3(side(h) * 0.29, -1., -0.43).cross(wrist - w.pos[joint]);
            body.reach(&mut w, joint, wrist, hinge, hand, 1.);
            let first = rig::BODY + 15 * h;
            Fingers::BAR.write(side(h), &mut pose.rot[first..first + 15]);
        }
        pose.rot[..rig::BODY].copy_from_slice(&body.rot);
        pose
    }

    /// The body as the last step left it.
    fn shown(&self) -> Body {
        Body { hips: self.pose.hips, rot: std::array::from_fn(|b| self.pose.rot[b]) }
    }

    /// How firmly each hand holds in the current state, 0..1.
    fn gripping(&self, i: &AnimInput) -> [f32; 2] {
        let t = self.clock;
        match i.state {
            MoveState::LedgeHang | MoveState::LedgeShimmy | MoveState::WallClimb | MoveState::PoleSwing | MoveState::GrappleSwing | MoveState::Push => [1.0; 2],
            MoveState::LedgeClimb => [(self.climbed < 0.64) as u8 as f32; 2],
            MoveState::LedgeSlip => [(t < 0.04) as u8 as f32, 1.0],
            // About to catch something.
            MoveState::Jump | MoveState::Fall => [1.0; 2],
            _ => [0.0; 2],
        }
    }

    /// Turns neck and head towards `look_at` (or the aim point) within comfortable limits.
    fn look(&mut self, body: &mut Body, dt: f32, pos: Vec3, rot: Quat, i: &AnimInput) {
        let busy = matches!(i.state, MoveState::Dead | MoveState::Dodge | MoveState::Hurt | MoveState::LedgeClimb | MoveState::LedgeSlip | MoveState::Melee | MoveState::Haul
            | MoveState::Guard | MoveState::Slide | MoveState::AirKick | MoveState::Lounge);
        let w = body.world();
        let (chest, _) = yaw_pitch(w.rot[rig::UPPER_CHEST] * Vec3::Z);
        let (yaw, pitch) = yaw_pitch(w.rot[rig::HEAD] * Vec3::Z);
        let goal = i.look_at.or(i.aim).filter(|_| !busy).map(|p| yaw_pitch(rot.inverse() * (p - pos) - w.pos[rig::HEAD] - vec3(0.0, 0.07, 0.0)));
        let goal = goal.filter(|g| wrap(g.0 - chest).abs() < 2.1);
        let (dy, dp) = goal.map_or((if busy { 0.0 } else { (self.turning * 0.14).clamp(-0.4, 0.4) }, 0.0), |(y, p)| {
            (wrap(chest + wrap(y - chest).clamp(-1.1, 1.1) - yaw), p.clamp(-0.7, 0.75) - pitch)
        });
        let (dy, dp) = (self.look[0].to(dy, 0.1, dt), self.look[1].to(dp, 0.1, dt));
        const NECK: [(usize, f32); 2] = [(rig::NECK, 0.4), (rig::HEAD, 0.6)];
        body.bend(&NECK, Quat::from_rotation_y(dy));
        body.bend(&NECK, Quat::from_axis_angle(yaw_dir(yaw + dy + PI / 2.0), -dp));
        self.gaze = goal.map_or(Vec2::ZERO, |(y, p)| vec2(wrap(y - yaw - dy), p - pitch - dp).clamp(Vec2::splat(-0.35), Vec2::splat(0.35)));
    }

    fn write(&mut self, body: &Body, dt: f32, i: &AnimInput) {
        self.pose.hips = body.hips;
        // In a somersault or a kick the limbs really are that fast.
        self.wanted = 0.0;
        let hurry = match i.state {
            MoveState::Dodge => 2.0,
            MoveState::Melee | MoveState::Haul => 1.3,
            _ => 1.0,
        };
        let first = std::mem::replace(&mut self.begun, true);
        for (b, (old, new)) in self.pose.rot.iter_mut().zip(body.rot).enumerate() {
            // The knee of a runner is quicker than any arm.
            let most = FASTEST * hurry * dt * if (rig::UPPER_LEG[0]..rig::BODY).contains(&b) { 1.3 } else { 1.0 };
            let turn = old.angle_between(new);
            self.wanted = self.wanted.max(turn / most);
            *old = if turn > most && first { old.slerp(new, most / turn) } else { new }
        }
        let shapes = self.hand_shapes(i);
        for h in 0..2 {
            self.fingers[h].approach(&shapes[h], dt);
            let first = rig::BODY + 15 * h;
            self.fingers[h].write(side(h), &mut self.pose.rot[first..first + 15]);
        }
        for q in &mut self.pose.rot {
            *q = q.normalize()
        }
    }

    fn hand_shapes(&self, i: &AnimInput) -> [Fingers; 2] {
        if self.aim.x > 0.3 {
            return [Fingers::PISTOL; 2];
        }
        let both = |f| [f, f];
        match i.state {
            MoveState::Ground if self.speed > 2.4 => both(Fingers::LOOSE_FIST),
            MoveState::Ground if matches!(self.fidget, Some(C::IdleThink | C::IdleThinkR)) && (0.35..3.1).contains(&self.clock) =>
                [Fingers::RELAXED, Fingers::THINK],
            MoveState::Fall | MoveState::Hurt => both(Fingers::OPEN),
            MoveState::LedgeHang | MoveState::LedgeShimmy | MoveState::WallClimb => both(Fingers::LEDGE),
            MoveState::LedgeClimb if self.clock < 0.3 => both(Fingers::LEDGE),
            MoveState::LedgeSlip => [Fingers::OPEN, Fingers::LEDGE],
            MoveState::PoleSwing | MoveState::GrappleSwing | MoveState::Interact => both(Fingers::BAR),
            MoveState::Push | MoveState::HardLand | MoveState::LedgeClimb => both(Fingers::FLAT),
            MoveState::Dodge if self.dodge != Some(C::Roll) => both(Fingers::FLAT),
            MoveState::Melee => match Move::of(i.combo) {
                Move::Palms | Move::Roll | Move::WheelLeft | Move::WheelRight | Move::Flash => both(Fingers::FLAT),
                Move::PointBlank => both(Fingers::PISTOL),
                _ => both(Fingers::FIST),
            },
            MoveState::AirKick | MoveState::Guard => both(Fingers::FIST),
            // Open while the hook flies and when the rope gives way, closed on it in between.
            MoveState::Haul if i.combo == 0 && self.clock < 0.22 || i.combo == 3 && self.clock > 0.06 => [Fingers::OPEN, Fingers::RELAXED],
            MoveState::Haul => both(Fingers::BAR),
            MoveState::Slide => [Fingers::FLAT, Fingers::LOOSE_FIST],
            MoveState::Victory => [Fingers::RELAXED, Fingers::LEDGE],
            _ => both(Fingers::RELAXED),
        }
    }
}

struct Stride {
    length: f32,
    duty: f32,
}
/// Way of the ball of each foot relative to the root from `phase` of a gait to the moment it lands.
fn touch_down(legs: impl Fn(f32) -> Body, phase: f32) -> [Vec3; 2] {
    let ball = |w: &rig::World, h: usize| w.pos[rig::UPPER_LEG[h] + 2] + w.rot[rig::UPPER_LEG[h] + 2] * PIVOT;
    let now = legs(phase).world();
    std::array::from_fn(|h| ball(&legs(0.5 * h as f32).world(), h) - ball(&now, h))
}

impl Foot {
    /// `lifted`: how much the clip itself raises the foot, 0..1. One that merely slides must not hover instead.
    fn stand(&mut self, down: bool, lifted: f32) {
        self.loose &= down && (self.offset - self.swerve).length() + 0.3 * self.turn.abs() > 0.03;
        self.planted = down && !self.loose;
        self.swing = if self.loose { 1.0 } else { lifted }
    }
    /// `p` = fraction of the stride since this foot landed.
    fn walk(&mut self, p: f32, duty: f32) {
        self.stand(p < duty * 0.96, ((p - duty).max(0.0) / (1.0 - duty) * PI).sin().max(0.0).sqrt())
    }
    fn rest(&mut self) {
        (self.loose, self.next) = (false, None);
        self.stand(true, 0.0)
    }
    fn let_go(&mut self) {
        (self.planted, self.loose, self.held) = (false, true, None);
        self.swing = 1.0
    }
    /// Updates the correction that keeps the foot at its foothold. `at` and `heading` are where the clip wants it, in the world.
    /// `free`: it may turn on its ball as the clip wants.
    /// `plan`: how far beside its usual place it is about to land, to come down on the middle of a tread.
    fn hold(&mut self, at: Vec3, heading: f32, free: bool, standing: bool, reach: f32, other_steps: bool, plan: Vec3, dt: f32) {
        if self.step > 0.0 {
            self.step = (self.step - dt / 0.26).max(0.0);
            self.swing = (self.step > 0.25) as u8 as f32;
            self.offset *= fade(0.05, dt);
            self.turn *= fade(0.05, dt);
            return;
        }
        if !self.planted {
            self.held = None;
            // In time for the contact.
            let half_life = if self.next.is_some() { (self.left * 0.3).clamp(0.006, 0.045) } else { 0.045 };
            self.offset = plan + (self.offset - plan) * fade(half_life, dt);
            self.turn *= fade(0.05, dt);
            return;
        }
        if free {
            self.turn *= fade(0.05, dt)
        }
        let held = self.held.get_or_insert((at + self.offset, heading + self.turn));
        if free {
            held.1 = heading + self.turn
        }
        if !standing {
            // In a sharp turn she pivots on the ball.
            held.1 = heading + wrap(held.1 - heading).clamp(-LOCK_ANGLE, LOCK_ANGLE)
        }
        let (place, facing) = *held;
        let (gap, turn) = (vec3(place.x - at.x, 0.0, place.z - at.z), wrap(facing - heading));
        if gap.length() > reach || turn.abs() > LOCK_ANGLE + 1e-3 {
            // Too far: standing, she takes a step (one foot at a time); moving, the foot just lets go until its next contact.
            if standing {
                if !other_steps {
                    self.step = 1.0;
                    self.swing = 1.0;
                    self.held = None
                }
            } else {
                self.let_go()
            }
            self.offset = gap.clamp_length_max(LOCK_DISTANCE * 1.5);
            self.turn = turn.clamp(-LOCK_ANGLE * 1.5, LOCK_ANGLE * 1.5);
            return;
        }
        self.offset = gap;
        self.turn = turn;
    }
}

/// Height of the ground at `p` if it belongs to the slope she is on: neither the top of a wall nor the bottom of a drop.
fn level_at(p: Vec3, root: Vec3, slope: Vec2, ground: Ground) -> Option<(f32, Vec2)> {
    let line = root.y + slope.dot((p - root).xz());
    let (y, n) = ground(p.with_y(line))?;
    ((y - line).abs() < OFF_SLOPE && n.y > 0.6).then(|| (y, -n.xz() / n.y))
}

/// The ground around her, for a boot that points to `front`.
struct Site<'a> {
    root: Vec3,
    slope: Vec2,
    front: Vec3,
    ground: Ground<'a>,
}
impl Site<'_> {
    fn level(&self, p: Vec3) -> Option<(f32, Vec2)> {
        level_at(p, self.root, self.slope, self.ground)
    }
    /// A boot with its ball at `p` touches no riser, and the ball does not stand on the edge.
    fn fits(&self, p: Vec3) -> bool {
        let Some((h, tilt)) = self.level(p) else { return false };
        let y = |d: f32| self.level(p + self.front * d).map(|g| g.0 - h);
        // On a ramp heel and toes differ. Whatever is lower may stay below the sole, but not below the ball.
        let clear = |d: f32| y(d).is_none_or(|g| g < 0.03 + 1.3 * tilt.length() * d.abs());
        let firm = |d: f32| y(d).is_some_and(|g| g > -0.06);
        clear(TOE_ROOM) && clear(-HEEL_ROOM) && firm(0.035) && firm(-0.045)
    }
    /// The highest ground below a boot.
    fn top(&self, p: Vec3) -> Option<f32> {
        [-HEEL_ROOM, 0.0, TOE_ROOM].into_iter().filter_map(|d| self.level(p + self.front * d)).map(|g| g.0).reduce(f32::max)
    }
    /// Way from `p` to the closest place where it fits, or nothing. It does not change its mind easily: `last` is the last answer.
    fn nearest(&self, p: Vec3, way: Vec3, last: Vec3) -> Vec3 {
        let score = |d: f32| d.abs() + 0.7 * (way * d - last).length();
        let mut shifts: [f32; 17] = std::array::from_fn(|k| (k as f32 - 8.0) * 0.025);
        shifts.sort_by(|a, b| score(*a).total_cmp(&score(*b)));
        way * shifts.into_iter().find(|d| self.fits(p + way * *d)).unwrap_or(0.0)
    }
}

impl Foot {
    /// Chooses the next foothold close to `to`: with the ball on one tread, the toes clear of the next riser and the heel of the last
    /// one. Returns how far that is from `to`. `front` is where the boot points.
    fn plan(&mut self, to: Vec3, at: Vec3, root: Vec3, slope: Vec2, way: Vec3, front: Vec3, ground: Ground) -> Vec3 {
        let site = Site { root, slope, front, ground };
        if self.planted || self.loose && self.air == 0.0 {
            self.next = None;
            let p = at + self.offset;
            let level = if self.planted { site.level(p).map(|g| g.0) } else { site.top(p) };
            self.from = p.with_y(level.unwrap_or(root.y + self.height));
            self.swerve = if self.planted { Vec3::ZERO } else { site.nearest(at, way, self.swerve) };
            return self.swerve;
        }
        self.swerve = Vec3::ZERO;
        let last = self.next.map(|n| (n - to).with_y(0.0));
        let shift = site.nearest(to, way, last.unwrap_or(Vec3::ZERO));
        // Once chosen it stays where it is, unless she changes her way.
        let shift = last.filter(|l| l.length() < (shift.length() + 0.06).min(0.24) && site.fits(to + *l)).unwrap_or(shift);
        let next = to + shift;
        self.next = Some(next.with_y(site.level(next).map_or(root.y + slope.dot((next - root).xz()), |g| g.0)));
        shift
    }

    /// Height that the sole has to clear on the way from one foothold to the next: a string drawn tight over the edges in between.
    /// `x` is the fraction of that way.
    fn over(&self, next: Vec3, x: f32, root: Vec3, slope: Vec2, front: Vec3, ground: Ground) -> f32 {
        const N: usize = 11;
        let high = |p: Vec3| {
            let y = |d: f32| level_at(p + front * d, root, slope, ground).map(|g| g.0);
            [-0.12, 0.0, 0.08].into_iter().filter_map(y).fold(f32::MIN, f32::max)
        };
        let bar: [f32; N + 1] = std::array::from_fn(|k| match k {
            0 => self.from.y,
            N => next.y,
            _ => high(self.from.lerp(next, k as f32 / N as f32)),
        });
        let (x, line) = (x * N as f32, |a: usize, b: usize, x: f32| bar[a] + (bar[b] - bar[a]) * (x - a as f32) / (b - a) as f32);
        let k = (x as usize).min(N - 1);
        let mut top = f32::MIN;
        for a in 0..=k {
            for b in k + 1..=N {
                if bar[a] > f32::MIN && bar[b] > f32::MIN { top = top.max(line(a, b, x)) }
            }
        }
        top
    }

    /// Height of the ground for this foot, which is at `p`: below it while it stands; in the air it changes from one tread to the next.
    fn settle(&mut self, p: Vec3, root: Vec3, slope: Vec2, front: Vec3, ground: Ground, dt: f32) {
        let line = slope.dot((p - root).xz());
        let (goal, tilt, half_life) = match self.next.filter(|_| !self.planted) {
            Some(next) => {
                let (gone, all) = ((p - self.from).xz(), (next - self.from).xz());
                let x = (gone.dot(all) / all.length_squared().max(1e-4)).clamp(0.0, 1.0);
                let tilt = level_at(next, root, slope, ground).map_or(slope, |g| g.1);
                (self.over(next, x, root, slope, front, ground) - root.y, tilt, 0.006)
            }
            None => match level_at(p, root, slope, ground) {
                Some((y, tilt)) if self.planted && self.step < 0.3 => (y - root.y, tilt, 0.01),
                // One that has let go, or takes a step at rest, stays above whatever it passes.
                Some((y, tilt)) => {
                    let top = Site { root, slope, front, ground }.top(p);
                    (top.unwrap_or(y) - root.y, tilt, 0.02)
                }
                None => (line, slope, 0.01),
            },
        };
        ease(&mut self.height, goal.clamp(-0.75, 0.75), half_life, dt);
        self.tilt = tilt + (self.tilt - tilt) * fade(0.025, dt);
    }
}

/// The clip of a blow.
fn blow_clip(m: Move) -> C {
    match m {
        Move::Rise => C::Kick1,
        Move::Round => C::Kick2,
        Move::Jab => C::Jab,
        Move::Cross => C::Cross,
        Move::Hook => C::Hook,
        Move::Elbow => C::Elbow,
        Move::Knee => C::Knee,
        Move::Heel => C::Kick3,
        Move::Uppercut => C::Uppercut,
        Move::Thrust => C::SideKick,
        Move::Sweep => C::Sweep,
        Move::Palms => C::Palms,
        Move::Axe => C::AxeKick,
        Move::BackFist => C::BackFist,
        Move::Flash => C::FlashKick,
        Move::Hammer => C::Hammer,
        Move::LeapPunch => C::LeapPunch,
        Move::LeapKick => C::LeapKick,
        Move::Mule => C::MuleKick,
        Move::Counter => C::Counter,
        Move::PointBlank => C::PointBlank,
        Move::Tempest => C::Tempest,
        Move::Crash => C::Crash,
        Move::Slide | Move::Under => C::Slide,
        Move::Flying => C::AirKick,
        Move::Dive => C::Dive,
        Move::Roll => C::Roll,
        Move::WheelLeft => C::CartwheelL,
        Move::WheelRight => C::CartwheelR,
    }
}

/// The moments of contact in `combat::moves` belong to these.
fn blow_rate(c: C) -> f32 {
    match c {
        C::Roll | C::CartwheelL | C::CartwheelR => 1.35,
        C::Slide => 1.0,
        _ => rate(c),
    }
}

/// Playback rate that fits a clip into the time the controller gives it.
fn rate(c: C) -> f32 {
    match c {
        C::Roll => 1.3,
        C::CartwheelL | C::CartwheelR => 1.35,
        C::Backflip => 1.45,
        C::LandHard | C::Land => 1.15,
        C::Lever => 1.3,
        C::Kick2 => 1.1,
        C::Kick3 => 1.05,
        _ => 1.0,
    }
}

fn blow(c: C) -> bool {
    (C::Jab as u8..=C::Tempest as u8).contains(&(c as u8)) || matches!(c, C::Kick1 | C::Kick2 | C::Kick3 | C::Counter)
}
fn fidget(c: C) -> bool {
    (C::IdleLook as u8..=C::IdleBootR as u8).contains(&(c as u8))
}

/// Half-life in seconds of the seam between two motions.
fn transition(from: Motion, to: Motion) -> f32 {
    use Motion::*;
    match (from, to) {
        (_, Play(C::Recline)) => 0.13,
        (_, Play(C::BedIn)) => 0.13,
        (_, Play(c)) if BED.contains(&c) => 0.28,
        (_, Play(C::Lounge | C::LoungeFeet | C::LoungeSky | C::LoungeStretch | C::Rise)) => 0.28,
        (_, Play(C::Guard)) => 0.048,
        (_, Play(C::Counter | C::AirKick)) => 0.037,
        // Out of a circle the other way, or out of a wheel, the arms have a long way.
        (Play(C::Sweep | C::BackFist | C::Kick3 | C::Tempest | C::FlashKick | C::CartwheelL | C::CartwheelR | C::Roll), Play(c)) if blow(c) => 0.050,
        (_, Play(C::Jab | C::Cross | C::Elbow)) => 0.030,
        (_, Play(c)) if blow(c) => 0.038,
        (Locomotion | Strafe, Play(C::Slide)) => 0.045,
        // From the supporting palm on the ground to an overhead grip is
        // nearly a half turn. Give that arm room to swing both ways.
        (Play(C::Slide), Play(C::Climb | C::Slip)) => 0.11,
        (_, Play(C::Slide)) => 0.088,
        (Play(C::Slide), Locomotion | Air) => 0.046,
        (Play(C::Guard), _) => 0.046,
        (_, Play(C::HaulThrow)) => 0.05,
        (_, Play(C::Haul1 | C::Haul2 | C::HaulRelease)) => 0.03,
        (_, Play(C::Hurt | C::Kick1 | C::Kick2 | C::Kick3)) => 0.035,
        (_, Play(C::Roll | C::CartwheelL | C::CartwheelR | C::Backflip | C::Land | C::LandHard)) => 0.045,
        (_, Play(C::Climb | C::Slip)) => 0.05,
        (Play(c), Locomotion) if fidget(c) => 0.09,
        (Locomotion, Play(c)) if fidget(c) => 0.14,
        (Strafe, Locomotion) | (Locomotion, Strafe) => 0.09,
        (Play(C::Climb | C::LandHard), _) | (Air, Play(C::Hang) | Travel(_)) => 0.11,
        (_, Play(C::FallLong)) => 0.13,
        (Locomotion | Strafe | Play(_), Air) => 0.06,
        _ => 0.075,
    }
}

/// Baked clips.
mod clip {
    use super::rig::{BODY, Body};
    use crate::types::*;
    use std::sync::LazyLock;

    macro_rules! clip_ids {
        ($($id:ident $name:literal),* $(,)?) => {
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum C { #[default] $($id),* }
            pub const ALL: &[(C, &str)] = &[$((C::$id, $name)),*];
        };
    }
    clip_ids!(Idle "idle", IdleLook "idle_look", IdleLookR "idle_look_r", IdleHair "idle_hair", IdleHairR "idle_hair_r",
        IdleThink "idle_think", IdleThinkR "idle_think_r",
        IdleStretch "idle_stretch", IdleStretchR "idle_stretch_r", IdleGlove "idle_glove", IdleGloveR "idle_glove_r",
        IdleBoot "idle_boot", IdleBootR "idle_boot_r", Stop "stop", StopR "stop_r",
        Walk "walk", Jog "jog", Run "run", Sprint "sprint", AimIdle "aim_idle", AimF "aim_f", AimB "aim_b", AimL "aim_l", AimR "aim_r",
        Leap "leap", LeapR "leap_r", Hop "hop", FallLong "fall_long", Land "land", LandHard "land_hard",
        Crouch "crouch", CrouchWalk "crouch_walk",
        Roll "roll", CartwheelL "cartwheel_l", CartwheelR "cartwheel_r", Backflip "backflip",
        Hang "hang", ShimmyL "shimmy_l", ShimmyR "shimmy_r", Slip "slip", Climb "climb", Wall "wall", Pole "pole", Rope "rope",
        Push "push", Pull "pull", Lever "lever", Kick1 "kick_1", Kick2 "kick_2", Kick3 "kick_3", Hurt "hurt", Death "death", Victory "victory",
        Guard "guard", Counter "counter", AirKick "air_kick", Slide "slide",
        Jab "jab", Cross "cross", Hook "hook", Uppercut "uppercut", SideKick "side_kick", Sweep "sweep", Palms "palms", AxeKick "axe_kick",
        BackFist "back_fist", Elbow "elbow", Knee "knee", FlashKick "flash_kick", Hammer "hammer", LeapPunch "leap_punch", LeapKick "leap_kick",
        MuleKick "mule_kick", Dive "dive", Crash "crash", PointBlank "point_blank", Tempest "tempest",
        Recline "recline", Lounge "lounge", LoungeFeet "lounge_feet", LoungeSky "lounge_sky", LoungeStretch "lounge_stretch", Rise "rise",
        HaulThrow "haul_throw", Haul1 "haul_1", Haul2 "haul_2", HaulRelease "haul_release",
        BedIn "bed_in", BedBack "bed_back", BedCeiling "bed_ceiling", BedStretch "bed_stretch", BedCuddle "bed_cuddle", BedKnee "bed_knee", BedHair "bed_hair",
        BedOver "bed_over", BedFront "bed_front", BedKick "bed_kick", BedBook "bed_book", BedCheek "bed_cheek", BedRound "bed_round", BedCurl "bed_curl",
        BedSleep "bed_sleep", BedWake "bed_wake", BedOut "bed_out", BedOff "bed_off");

/// On the bed, in the order of `player::bed`.
pub const BED: [C; 18] = [
    C::BedIn, C::BedBack, C::BedCeiling, C::BedStretch, C::BedCuddle, C::BedKnee, C::BedHair, C::BedOver, C::BedFront, C::BedKick, C::BedBook, C::BedCheek,
    C::BedRound, C::BedCurl, C::BedSleep, C::BedWake, C::BedOut, C::BedOff,
];

    #[derive(serde::Deserialize)]
    struct Header {
        fps: f32,
        ledge: f32,
        offset: Vec<[f32; 3]>,
        hull: Vec<Vec<[f32; 3]>>,
        clips: Vec<Info>,
    }
    #[derive(serde::Deserialize, Clone, Debug, Default)]
    pub struct Info {
        name: String,
        pub frames: usize,
        pub looped: bool,
        /// Ground speed of a gait at normal rate.
        pub speed: f32,
        /// Fraction of the cycle each foot is planted.
        pub duty: f32,
        #[serde(skip)]
        pub seconds: f32,
        #[serde(skip)]
        first: usize,
    }
    impl Info {
        pub fn stride(&self) -> f32 {
            self.speed * self.seconds
        }
    }

    pub struct Library {
        pub offset: [Vec3; BODY],
        /// Outermost points of her skin, hair and gear around every bone.
        pub hull: [Vec<Vec3>; BODY],
        infos: Vec<Info>,
        frames: Vec<Body>,
        ledge: f32,
    }
    pub fn clips() -> &'static Library {
        static LIB: LazyLock<Library> = LazyLock::new(|| {
            Library::parse(crate::assets::load("anims/clips.bin")).unwrap_or_else(|| {
                log::error!("anims/clips.bin is damaged: she will stay in T-pose");
                Library {
                    offset: [Vec3::ZERO; BODY],
                    hull: Default::default(),
                    infos: vec![Info { frames: 1, seconds: 1.0, ..Default::default() }; ALL.len()],
                    frames: vec![Body::default()],
                    ledge: 0.0,
                }
            })
        });
        &LIB
    }
    impl Library {
        /// Layout in `pack` of tools/build_anims.py.
        fn parse(data: &[u8]) -> Option<Self> {
            let data = data.strip_prefix(b"RDA1")?;
            let len = u32::from_le_bytes(data.get(..4)?.try_into().ok()?) as usize;
            let head: Header = serde_json::from_slice(data.get(4..4 + len)?).ok()?;
            let raw: Vec<f32> = data[4 + len..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32).collect();
            let frames: Vec<Body> = raw
                .chunks_exact(3 + 4 * BODY)
                .map(|f| Body { hips: Vec3::from_slice(f) / 8000.0, rot: std::array::from_fn(|b| Quat::from_slice(&f[3 + b * 4..]).normalize()) })
                .collect();
            let mut all = head.clips;
            let mut first = 0;
            for c in &mut all {
                c.first = first;
                first += c.frames;
                c.seconds = (c.frames.max(2) - 1) as f32 / head.fps
            }
            if first != frames.len() || head.offset.len() != BODY || head.hull.len() != BODY {
                return None;
            }
            let infos = ALL.iter().map(|(_, n)| all.iter().find(|c| c.name == *n).cloned()).collect::<Option<Vec<_>>>()?;
            Some(Self {
                offset: std::array::from_fn(|b| Vec3::from_array(head.offset[b])),
                hull: std::array::from_fn(|b| head.hull[b].iter().map(|p| Vec3::from_array(*p)).collect()),
                infos,
                frames,
                ledge: head.ledge,
            })
        }
        pub fn info(&self, c: C) -> &Info {
            &self.infos[c as usize]
        }
        /// Longest usable distance between the joint `upper` of a limb and its wrist or ankle.
        pub fn length(&self, upper: usize) -> f32 {
            (self.offset[upper + 1].length() + self.offset[upper + 2].length()) * 0.998
        }
        /// Height of the edge above the root in the hanging clips.
        pub fn ledge_height(&self) -> f32 {
            self.ledge
        }
        /// Pose at `t` seconds: loops wrap, the rest hold their last frame.
        pub fn at(&self, c: C, t: f32) -> Body {
            self.phase(c, t / self.info(c).seconds)
        }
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
    pub const SPINE: usize = 1;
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
    #[derive(Clone, Debug, Default)]
    pub struct Body {
        pub hips: Vec3,
        pub rot: [Quat; BODY],
    }
    /// Global rotations and joint positions in root space.
    #[derive(Clone)]
    pub struct World {
        pub rot: [Quat; BODY],
        pub pos: [Vec3; BODY],
    }

    impl Body {
        pub fn blend(&self, o: &Self, w: f32) -> Self {
            Self { hips: self.hips.lerp(o.hips, w), rot: std::array::from_fn(|b| self.rot[b].lerp(o.rot[b], w)) }
        }
        pub fn turn(&mut self, bone: usize, q: Quat) {
            self.rot[bone] = q * self.rot[bone]
        }
        /// The same with left and right swapped.
        pub fn mirrored(mut self) -> Self {
            for k in 0..4 {
                self.rot.swap(SHOULDER[0] + k, SHOULDER[1] + k);
                self.rot.swap(UPPER_LEG[0] + k, UPPER_LEG[1] + k);
            }
            for q in &mut self.rot {
                *q = Quat::from_xyzw(q.x, -q.y, -q.z, q.w)
            }
            self.hips.x = -self.hips.x;
            self
        }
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
        /// Applies a global rotation spread over consecutive bones; the weights add up to 1.
        pub fn bend(&mut self, chain: &[(usize, f32)], q: Quat) {
            for (bone, share) in chain {
                let parent = self.world().rot[PARENT[*bone]];
                self.rot[*bone] = parent.inverse() * Quat::IDENTITY.slerp(q, *share) * parent * self.rot[*bone];
            }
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
            let mut len = to.length();
            if upper < UPPER_LEG[0] {
                // The last centimetre of a stretching arm is slow, or the elbow would snap straight.
                const SOFT: f32 = 0.012;
                let bent = (a + b) * 0.9985 - SOFT;
                if len > bent { len = bent + SOFT * (1.0 - ((bent - len) / SOFT).exp()) }
            }
            let len = len.clamp((a - b).abs() + 0.02, (a + b) * 0.9985);
            let dir = to.normalize_or(Vec3::NEG_Y);
            let bend = dir.cross(hinge).normalize_or(Vec3::Z);
            let axis = bend.cross(dir);
            let cos = ((a * a + len * len - b * b) / (2.0 * a * len)).clamp(-1.0, 1.0);
            let mid = dir * cos * a + bend * (1.0 - cos * cos).sqrt() * a;
            let rest = rest_hinge(upper);
            let up = w.rot[upper].slerp(frame(mid, axis) * frame(off[lower], rest).inverse(), weight);
            let low = w.rot[lower].slerp(frame(dir * len - mid, axis) * frame(off[tip], rest).inverse(), weight);
            let end = w.rot[tip].slerp(end, weight);
            // The forearm takes half of the roll of the hand, or the wrist would look wrung.
            let rel = low.inverse() * end;
            let roll = Quat::from_xyzw(rel.x, 0.0, 0.0, rel.w);
            let low = if upper < UPPER_LEG[0] && roll.length_squared() > 1e-6 { low * Quat::IDENTITY.slerp(roll.normalize(), 0.5 * weight) } else { low };
            self.set_global(w, upper, up);
            self.set_global(w, lower, low);
            self.set_global(w, tip, end);
            for k in [lower, tip] {
                w.pos[k] = w.pos[PARENT[k]] + w.rot[PARENT[k]] * off[k]
            }
        }
    }
    impl Body {
        /// Lets the roll of the upper and the lower arm follow slowly from `last`. The joints stay where they are.
        pub fn untwist(&mut self, w: &mut World, last: &World, upper: usize, share: f32) {
            for b in [upper, upper + 1] {
                let axis = clips().offset[b + 1].normalize_or(Vec3::X);
                let kept = Quat::from_rotation_arc(last.rot[b] * axis, w.rot[b] * axis) * last.rot[b];
                self.set_global(w, b, kept.slerp(w.rot[b], share))
            }
            let hand = w.rot[upper + 2];
            self.set_global(w, upper + 2, hand)
        }
    }
    /// Turns the knee outwards until it stays before a wall at `wall`. `to` leads from the hip, at depth `z`, to the ankle.
    pub fn knee_before(wall: f32, to: Vec3, z: f32, hinge: Vec3, h: usize) -> Vec3 {
        let off = &clips().offset;
        let (a, b) = (off[UPPER_LEG[h] + 1].length(), off[UPPER_LEG[h] + 2].length());
        let (len, dir) = (to.length().clamp((a - b).abs() + 0.02, a + b), to.normalize_or(Vec3::NEG_Y));
        let along = ((a * a + len * len - b * b) / (2.0 * len)).clamp(-a, a);
        let front = (Vec3::Z - dir * dir.z).normalize_or(Vec3::Y);
        let out = (a * a - along * along).sqrt() * front.z;
        let most = ((wall - z - dir.z * along) / out.max(1e-3)).clamp(-1.0, 1.0);
        let bend = dir.cross(hinge).normalize_or(front);
        if bend.dot(front) <= most {
            return hinge;
        }
        let aside = dir.cross(front) * dir.cross(front).x.signum() * super::side(h);
        (front * most + aside * (1.0 - most * most).sqrt()).cross(dir)
    }
    /// Next step of a hand on its way around the shoulder, from one place relative to it to another. A long way leads past the front.
    pub fn swing(from: Vec3, to: Vec3, h: usize, most: f32, dt: f32) -> Vec3 {
        let (a, b) = (from.normalize_or(Vec3::NEG_Y), to.normalize_or(Vec3::Y));
        let far = super::smooth(1.7, 2.5, a.angle_between(b));
        let via = b.lerp(vec3(0.5 * super::side(h), 0.0, 0.85), far).normalize_or(b);
        let angle = a.angle_between(via).max(1e-4);
        let step = (angle * (1.0 - super::fade(0.02, dt)) + 1.5 * dt).min(most).min(angle);
        let longer = (to.length() - from.length()).clamp(-0.25 * most, 0.25 * most);
        Quat::from_axis_angle(a.cross(via).normalize_or(Vec3::X), step) * a * (from.length() + longer)
    }
    /// Axis of an elbow or knee on its way from where it was to `goal`, while hand or foot moves on to `to` relative to the upper joint.
    pub fn hinge(last: &World, upper: usize, to: Vec3, goal: Vec3, share: f32) -> Vec3 {
        let from = (last.pos[upper + 2] - last.pos[upper]).normalize_or(Vec3::NEG_Y);
        let was = Quat::from_rotation_arc(from, to.normalize_or(from)) * last.rot[upper] * rest_hinge(upper);
        was.lerp(goal.normalize_or(was), share)
    }
    /// Global rotation of a hand with the given finger and palm directions.
    pub fn hand(h: usize, fingers: Vec3, palm: Vec3) -> Quat {
        let along = if h == 0 { Vec3::X } else { Vec3::NEG_X };
        frame(fingers, palm) * frame(along, Vec3::NEG_Y).inverse()
    }
    /// From the wrist to the point the hand holds, in hand axes.
    pub fn grip_offset(h: usize) -> Vec3 {
        vec3(super::side(h) * super::GRIP.x, -super::GRIP.y, 0.0)
    }
    pub fn grip(w: &World, h: usize) -> Vec3 {
        w.pos[UPPER_ARM[h] + 2] + w.rot[UPPER_ARM[h] + 2] * grip_offset(h)
    }
    /// Axis a positive flexion of the elbow or knee turns around, in T-pose.
    pub fn rest_hinge(upper: usize) -> Vec3 {
        if upper == UPPER_ARM[0] {
            Vec3::NEG_Y
        } else if upper == UPPER_ARM[1] {
            Vec3::Y
        } else {
            Vec3::X
        }
    }
    /// Rotation taking +X to `x` with +Y as close as possible to `y`.
    pub fn frame(x: Vec3, y: Vec3) -> Quat {
        let x = x.normalize_or(Vec3::X);
        let z = x.cross(y).normalize_or(x.any_orthonormal_vector());
        Quat::from_rotation_axes(x, z.cross(x), z)
    }
    fn short(q: Quat) -> Vec3 {
        if q.w < 0.0 { -q } else { q }.to_scaled_axis()
    }

    /// Velocity or difference between two poses.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Delta {
        pub hips: Vec3,
        pub rot: [Vec3; BODY],
    }
    impl Delta {
        pub fn between(a: &Body, b: &Body, dt: f32) -> Self {
            Self { hips: (b.hips - a.hips) / dt, rot: std::array::from_fn(|k| short(b.rot[k] * a.rot[k].inverse()) / dt) }
        }
    }
    /// Hides the seam between two motions: the gap at the switch decays on its own while the new motion plays at full weight.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Inertia {
        gap: Delta,
        vel: Delta,
        half_life: f32,
    }
    impl Inertia {
        pub fn start(&mut self, from: &Body, vel: &Delta, to: &Body, half_life: f32) {
            self.gap = Delta::between(to, from, 1.0);
            self.vel = Delta { hips: vel.hips.clamp_length_max(3.0) * 0.6, rot: vel.rot.map(|v| v.clamp_length_max(8.0) * 0.6) };
            self.half_life = half_life;
        }
        pub fn apply(&mut self, b: &mut Body, dt: f32) {
            if self.half_life <= 0.0 {
                return;
            }
            let y = 2.0 * std::f32::consts::LN_2 / self.half_life;
            let e = (-y * dt).exp();
            let decay = |x: &mut Vec3, v: &mut Vec3| {
                let j = *v + *x * y;
                *x = (*x + j * dt) * e;
                *v = (*v - j * y * dt) * e;
            };
            b.hips += self.gap.hips;
            for k in 0..BODY {
                b.rot[k] = Quat::from_scaled_axis(self.gap.rot[k]) * b.rot[k]
            }
            decay(&mut self.gap.hips, &mut self.vel.hips);
            for k in 0..BODY {
                decay(&mut self.gap.rot[k], &mut self.vel.rot[k])
            }
        }
    }
}

impl Face {
    /// Small head accents for the idle and victory poses. The clip still
    /// leads the movement and a specific gaze target takes priority.
    pub(crate) fn tilt(&self) -> Quat {
        let pitch = self.sorrow * 0.097 + self.angry * 0.068 - self.surprised * 0.064 - self.joy * 0.048;
        let roll = -self.wink * 0.114 + self.fun * 0.032 + self.joy * 0.065 - self.sorrow * 0.045;
        Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch)
    }
}

/// Expressions, blinking and the talking mouth.
mod face {
    use super::{ease, smooth};
    use crate::{player::bed, types::*};

    #[derive(Default)]
    pub struct Mood {
        now: Face,
        held: Face,
        hold: f32,
        pub talking: bool,
        pub speech: Option<[f32; 5]>,
        talk: f32,
        time: f32,
        next_blink: f32,
        blink: f32,
        seed: u32,
    }
    fn channels(f: &mut Face) -> [&mut f32; 13] {
        [&mut f.blink, &mut f.wink, &mut f.joy, &mut f.angry, &mut f.sorrow, &mut f.surprised, &mut f.fun, &mut f.thoughtful,
         &mut f.mouth_a, &mut f.mouth_i, &mut f.mouth_u, &mut f.mouth_e, &mut f.mouth_o]
    }

    /// Approximate the five mouth shapes from letters around the text cursor.
    /// Anticipate a vowel by one character to allow for the time the lips take
    /// to move. Close on bilabials and punctuation, including a Spanish ellipsis.
    pub fn vowels(text: &str, cursor: f32) -> [f32; 5] {
        let mut weights = [0.0_f32; 5];
        let mut close = 0.0_f32;
        let at = cursor + 1.0;
        for (k, c) in text.chars().enumerate().skip((at - 2.0) as usize).take(6) {
            let d = (k as f32 - at).abs();
            let i = match c.to_ascii_lowercase() {
                'a' | 'á' | 'Á' => 0,
                'i' | 'í' | 'Í' | 'y' => 1,
                'u' | 'ú' | 'Ú' | 'ü' | 'Ü' => 2,
                'e' | 'é' | 'É' => 3,
                'o' | 'ó' | 'Ó' => 4,
                'p' | 'b' | 'm' | '.' | ',' | '…' | '!' | '?' | '¿' | '¡' | ':' | ';' => {
                    close = close.max(smooth(1.35, 0.26, d));
                    continue;
                }
                _ => continue,
            };
            weights[i] = weights[i].max(smooth(2.1, 0.25, d) * [0.83, 0.62, 0.59, 0.68, 0.74][i]);
        }
        let scale = (1.0 - close) * 0.86 / weights.iter().sum::<f32>().max(0.86);
        weights.map(|v| v * scale)
    }
    impl Mood {
        pub fn hold(&mut self, f: Face, seconds: f32) {
            self.held = f;
            self.hold = seconds
        }
        /// Deterministic noise in 0..1.
        fn noise(&mut self) -> f32 {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.seed >> 16) as f32 / 65535.0
        }
        pub fn update(&mut self, dt: f32, i: &AnimInput, effort: f32, t: f32, thinking: bool) -> Face {
            if self.time == 0.0 {
                self.next_blink = 1.8 + self.noise();
            }
            self.time += dt;
            self.hold = (self.hold - dt).max(0.0);
            let mut goal = if self.hold > 0.0 { self.held } else { expression(i, effort, t, thinking) };
            let keep = self.now.blink;
            if let Some([a, i, u, e, o]) = self.speech {
                (goal.mouth_a, goal.mouth_i, goal.mouth_u, goal.mouth_e, goal.mouth_o) = (a, i, u, e, o);
            }
            for (k, (x, g)) in channels(&mut self.now).into_iter().zip(channels(&mut goal)).enumerate() {
                let lip = self.speech.is_some() && k >= 8;
                ease(x, *g, if lip { 0.016 } else { 0.05 }, dt);
            }
            self.now.blink = keep + (goal.blink - keep) * (1.0 - (-dt * 9.0f32).exp());
            let mut f = self.now;
            self.next_blink -= dt;
            if self.next_blink <= 0.0 {
                self.blink = 0.16;
                self.next_blink = 1.6 + 3.6 * self.noise();
                if self.noise() > 0.82 {
                    self.next_blink = 0.28
                }
            }
            self.blink = (self.blink - dt).max(0.0);
            let lid = 1.0 - ((self.blink / 0.16 - 0.55).abs() / 0.45).min(1.0);
            f.blink = f.blink.max(smooth(0.0, 0.8, lid) * (self.blink > 0.0) as u8 as f32);
            ease(&mut self.talk, self.talking as u8 as f32, 0.04, dt);
            if self.talk > 0.01 {
                // Without a subtitle, vary the timing and shape of each syllable.
                let beat = self.time * 4.2 + (self.time * 3.1).sin() * 0.22;
                let opening = self.talk * smooth(0.02, 0.88, (beat.fract() * std::f32::consts::PI).sin());
                let (lip, amount) = match beat as u32 % 11 {
                    0 | 5 | 9 => (&mut f.mouth_a, 0.73),
                    2 | 8 => (&mut f.mouth_i, 0.61),
                    4 => (&mut f.mouth_u, 0.53),
                    3 | 7 | 10 => (&mut f.mouth_e, 0.60),
                    _ => (&mut f.mouth_o, 0.65),
                };
                *lip = lip.max(opening * amount);
            }
            f
        }
    }
    /// Expression that goes with what the body is doing.
    fn expression(i: &AnimInput, effort: f32, t: f32, thinking: bool) -> Face {
        let calm = Face { fun: 0.10, ..Default::default() };
        let strain = |k: f32| Face { angry: 0.45 * k, blink: 0.22 * k, mouth_a: 0.1 * k, ..Default::default() };
        let pant = 0.22 * smooth(0.45, 0.8, effort);
        match i.state {
            MoveState::Ground | MoveState::Land if i.aim.is_some() => Face { angry: 0.57, blink: 0.08, ..Default::default() },
            MoveState::Ground | MoveState::Land => {
                let uneasy = smooth(0.38, 0.12, i.hp);
                let thoughtful = if thinking { smooth(0.0, 0.4, t) * (1.0 - uneasy) * 0.91 } else { 0.0 };
                Face { thoughtful, mouth_a: pant, sorrow: 0.73 * uneasy, fun: calm.fun * (1.0 - uneasy), ..calm }
            }
            MoveState::Swim => Face { thoughtful: 0.46, ..Default::default() },
            MoveState::Jump => Face { mouth_a: 0.3 * smooth(0.35, 0.1, t), fun: 0.25, ..Default::default() },
            MoveState::Fall if i.vy < -9.5 => Face { surprised: 0.85, mouth_o: 0.6, ..Default::default() },
            MoveState::Fall => Face { surprised: 0.2, mouth_o: 0.12, ..Default::default() },
            MoveState::HardLand => {
                let k = smooth(0.8, 0.3, t);
                Face { sorrow: 0.5 * k, blink: 0.65 * k, mouth_a: 0.25 * k, ..Default::default() }
            }
            MoveState::Dodge => Face { angry: 0.3, mouth_a: 0.15, ..Default::default() },
            MoveState::LedgeHang | MoveState::LedgeShimmy | MoveState::WallClimb => strain(0.4),
            MoveState::LedgeClimb | MoveState::Push | MoveState::Interact => strain(1.0),
            MoveState::LedgeSlip if t < 0.7 => Face { surprised: 0.9, mouth_a: 0.55, ..Default::default() },
            MoveState::LedgeSlip => strain(1.0),
            MoveState::PoleSwing | MoveState::GrappleSwing => Face { fun: 0.6, mouth_a: 0.18, ..Default::default() },
            MoveState::Lounge if i.combo >= bed::IN => {
                let rest = Face { fun: 0.42, blink: 0.12, ..Default::default() };
                let yawn = |a: f32, b: f32, c: f32, d: f32| smooth(a, b, t) * smooth(d, c, t);
                match i.combo {
                    bed::STRETCH => {
                        let y = yawn(1.2, 1.9, 2.6, 3.4);
                        Face { fun: 0.5 * (1.0 - y), blink: 0.12 + 0.75 * y, mouth_a: 0.62 * y, ..rest }
                    }
                    bed::CUDDLE => Face { fun: 0.7, joy: yawn(2.3, 2.9, 6.2, 7.0), ..rest },
                    bed::KNEE => Face { fun: 0.6, blink: 0.35 * yawn(1.0, 2.0, 7.0, 8.0), ..rest },
                    bed::KICK => Face { fun: 0.8, joy: yawn(0.4, 0.9, 2.4, 3.0), ..rest },
                    bed::READ => {
                        let laugh = yawn(5.85, 6.1, 6.7, 7.3);
                        Face { fun: 0.35 + 0.5 * laugh, joy: 0.9 * laugh, mouth_a: 0.25 * laugh, blink: 0.3, ..rest }
                    }
                    bed::CHEEK => Face { fun: 0.45, blink: 0.12 + 0.88 * yawn(1.2, 2.2, 5.8, 6.8), ..rest },
                    bed::CURL => Face { fun: 0.3, blink: 0.12 + 0.88 * smooth(1.6, 3.0, t), ..rest },
                    bed::SLEEP => Face { fun: 0.25, blink: 1.0, ..Default::default() },
                    bed::WAKE => {
                        let y = yawn(2.6, 3.3, 4.3, 5.0);
                        Face { fun: 0.5 * (1.0 - y), blink: (smooth(1.9, 0.7, t) + 0.1).max(0.85 * y), mouth_a: 0.72 * y, ..Default::default() }
                    }
                    _ => rest,
                }
            }
            MoveState::Lounge => {
                // Eyes half shut in the sun. A yawn at the end of the stretch.
                let yawn = if i.combo == 4 { smooth(3.7, 4.3, t) * smooth(5.9, 5.2, t) } else { 0.0 };
                let glad = if i.combo == 2 { 0.75 } else { 0.5 };
                let sun = if i.combo == 3 { 0.1 } else { 0.28 };
                Face { fun: glad * (1.0 - yawn), blink: sun + 0.65 * yawn, mouth_a: 0.75 * yawn, ..Default::default() }
            }
            MoveState::Cover => Face { angry: 0.42, blink: 0.06, ..Default::default() },
            MoveState::Guard => Face { angry: 0.54, blink: 0.11, ..Default::default() },
            MoveState::Slide => Face { angry: 0.36, fun: 0.1, ..Default::default() },
            MoveState::Melee | MoveState::AirKick => Face { angry: 0.65, mouth_a: 0.8 * smooth(0.4, 0.2, t), ..Default::default() },
            // Teeth together in the pull, and a small surprise when it gives way.
            MoveState::Haul if i.combo == 3 => Face { surprised: 0.7 * smooth(0.45, 0.15, t), mouth_o: 0.45 * smooth(0.4, 0.1, t), fun: 0.5 * smooth(0.25, 0.5, t), ..Default::default() },
            MoveState::Haul => {
                let pull = smooth(0.05, 0.2, t) * smooth(0.45, 0.28, t) * f32::from(i.combo > 0);
                Face { angry: 0.45 + 0.3 * pull, blink: 0.45 * pull, mouth_a: 0.35 * pull, ..Default::default() }
            }
            MoveState::Hurt => Face { sorrow: 0.6, blink: 0.75, mouth_a: 0.45, ..Default::default() },
            MoveState::Dead => Face { sorrow: 0.5, blink: smooth(0.6, 1.3, t), mouth_a: 0.15 * smooth(1.6, 0.8, t), ..Default::default() },
            MoveState::Victory => {
                let wink = smooth(1.43, 1.54, t) * smooth(1.93, 1.79, t);
                let joy = smooth(2.92, 3.32, t);
                Face { fun: 0.85 * (1.0 - joy), joy, wink, ..Default::default() }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    const EVERY: [MoveState; 25] = [
        MoveState::Lounge,
        MoveState::Guard,
        MoveState::Cover,
        MoveState::Slide,
        MoveState::AirKick,
        MoveState::Ground,
        MoveState::Jump,
        MoveState::Fall,
        MoveState::Land,
        MoveState::HardLand,
        MoveState::Dodge,
        MoveState::LedgeHang,
        MoveState::LedgeShimmy,
        MoveState::LedgeClimb,
        MoveState::LedgeSlip,
        MoveState::WallClimb,
        MoveState::PoleSwing,
        MoveState::GrappleSwing,
        MoveState::Push,
        MoveState::Interact,
        MoveState::Melee,
        MoveState::Haul,
        MoveState::Hurt,
        MoveState::Dead,
        MoveState::Victory,
    ];

    /// Moves a character the way the controller does and keeps the previous pose to compare.
    struct Stage {
        a: Animator,
        pos: Vec3,
        yaw: f32,
        vel: Vec2,
        i: AnimInput,
        before: Pose,
        worst: f32,
        at: String,
        /// Steps in which a bone had to be held back.
        cut: u32,
        /// Deepest point of the body below the ground at height 0, and where it was.
        depth: (f32, String),
        /// Soles in the last step. Then for every step the height of the lower one, and how fast it moves over the ground.
        soles: [Vec<Vec3>; 2],
        slips: Vec<(f32, f32)>,
    }
    impl Stage {
        fn new() -> Self {
            let mut s = Self {
                a: Animator::new(),
                pos: Vec3::ZERO,
                yaw: 0.0,
                vel: Vec2::ZERO,
                i: AnimInput::default(),
                before: Pose::default(),
                worst: 0.0,
                at: String::new(),
                cut: 0,
                depth: Default::default(),
                soles: Default::default(),
                slips: vec![],
            };
            s.a.update(DT, s.pos, Quat::IDENTITY, &s.i);
            s.before = s.a.pose.clone();
            s
        }
        fn rot(&self) -> Quat {
            Quat::from_rotation_y(self.yaw)
        }
        fn enter(&mut self, m: MoveState) {
            self.i = AnimInput { state: m, ..Default::default() }
        }
        /// One step towards `right`, `forward` m/s in body axes, with the acceleration of the controller.
        fn step(&mut self, right: f32, forward: f32, turn: f32) {
            self.yaw += turn * DT;
            // Rolls and kicks slow down on their own.
            let braking = match self.i.state {
                MoveState::Dodge => Some(8.6 + (3.12 - 8.6) * smooth(0.25, 1.0, self.i.t / 0.5)),
                MoveState::Melee => Some((2.0f32 * 14.0 * 0.35).sqrt() - 14.0 * self.i.t),
                _ => None,
            };
            self.vel = match braking {
                Some(v) => vec2(0.0, v.max(0.0)),
                None => self.vel + (vec2(right, forward) - self.vel).clamp_length_max(34.0 * DT),
            };
            self.pos += self.rot() * vec3(-self.vel.x, 0.0, self.vel.y) * DT;
            self.i.local_vel = self.vel;
            self.i.speed = self.vel.length();
            self.a.update(DT, self.pos, self.rot(), &self.i);
            self.i.t += DT;
            for b in 0..BONES {
                let q = self.a.pose.rot[b];
                assert!(q.is_finite() && (q.length() - 1.0).abs() < 1e-3 && self.a.pose.hips.is_finite(), "{} in {:?}", BONE_NAMES[b], self.i.state);
                let step = q.angle_between(self.before.rot[b]);
                if step > self.worst {
                    self.worst = step;
                    self.at = format!("{} in {:?} at {:.2}", BONE_NAMES[b], self.i.state, self.i.t)
                }
            }
            self.cut += (self.a.wanted > 1.0) as u32;
            self.watch_ground();
            self.before = self.a.pose.clone();
        }
        fn watch_ground(&mut self) {
            let (w, rot) = (self.world(), self.rot());
            let skin = |b: usize| clips().hull[b].iter().map(|p| self.pos + rot * (w.pos[b] + w.rot[b] * p)).collect::<Vec<_>>();
            for b in 0..rig::BODY {
                let low = skin(b).iter().map(|p| -p.y).fold(0.0, f32::max);
                if low > self.depth.0 {
                    self.depth = (low, format!("{} in {:?} at {:.2}", BONE_NAMES[b], self.i.state, self.i.t))
                }
            }
            let soles = rig::UPPER_LEG.map(|leg| [skin(leg + 2), skin(leg + 3)].concat());
            let lowest = |h: usize| (0..soles[h].len()).map(|k| (soles[h][k].y, h, k)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let (y, h, k) = if lowest(0).0 < lowest(1).0 { lowest(0) } else { lowest(1) };
            if let Some(last) = self.soles[h].get(k) {
                self.slips.push((y, (soles[h][k] - *last).with_y(0.0).length() / DT))
            }
            self.soles = soles
        }
        fn run(&mut self, seconds: f32, right: f32, forward: f32, turn: f32) {
            for _ in 0..(seconds / DT).round() as usize {
                self.step(right, forward, turn)
            }
        }
        fn world(&self) -> rig::World {
            Body { hips: self.a.pose.hips, rot: std::array::from_fn(|b| self.a.pose.rot[b]) }.world()
        }
        /// Hand and foot targets like those of the controller. On walls the limbs step in turns while `up` m/s.
        fn reach(&mut self, up: f32) {
            if self.i.state == MoveState::WallClimb {
                self.pos.y += up * DT
            }
            let (pos, rot) = (self.pos, self.rot());
            let at = move |x: f32, y: f32, z: f32| pos + rot * vec3(x, y, z);
            // Height above her feet of a rung that stays put in the world.
            let climbed = move |k: f32, y: f32| ((pos.y + y) / 0.35 + k).floor() * 0.35 - (k - 0.5) * 0.35 - pos.y;
            self.i.hands = match self.i.state {
                MoveState::LedgeHang | MoveState::LedgeSlip => Some([at(0.2, 1.95, 0.34), at(-0.2, 1.95, 0.34)]),
                MoveState::WallClimb => Some([at(0.24, climbed(0.0, 1.66), 0.34), at(-0.24, climbed(0.5, 1.66), 0.34)]),
                MoveState::PoleSwing => Some([at(0.17, 1.95, 0.0), at(-0.17, 1.95, 0.0)]),
                MoveState::GrappleSwing => Some([at(0.0, 1.83, 0.0), at(0.0, 2.01, 0.0)]),
                MoveState::Push => Some([at(0.24, 1.15, 0.5), at(-0.24, 1.15, 0.5)]),
                _ => None,
            };
            self.i.feet = match self.i.state {
                MoveState::LedgeHang => Some([at(0.13, 0.42, 0.28), at(-0.13, 0.30, 0.28)]),
                MoveState::WallClimb => Some([at(0.16, climbed(0.5, 0.37), 0.28), at(-0.16, climbed(0.0, 0.37), 0.28)]),
                _ => None,
            };
        }
        /// Sole below the joint of the toes, in the world.
        fn ball(&self, h: usize) -> Vec3 {
            let w = self.world();
            let foot = rig::UPPER_LEG[h] + 2;
            self.pos + self.rot() * (w.pos[foot] + w.rot[foot] * PIVOT) - Vec3::Y * 0.076
        }
    }

    /// Like `ankle_angles` in build_anims.py, in degrees: how far the toes are pointed, turned out and the sole tipped.
    fn ankle(rel: Quat, side: f32) -> [f32; 3] {
        let ahead = rel * Vec3::Z;
        let (pointed, out) = ((-ahead.y).clamp(-1.0, 1.0).asin(), ahead.x.atan2(ahead.z));
        let rest = (Quat::from_rotation_y(out) * Quat::from_rotation_x(pointed)).inverse() * rel;
        [pointed, out * side, wrap(2.0 * rest.z.atan2(rest.w)) * side].map(f32::to_degrees)
    }
    /// Lowest and highest angle that an ankle can take: with her weight on it, and lying down.
    const ANKLE: [(f32, f32); 3] = [(-46.5, 50.5), (-32.5, 32.5), (-28.5, 28.5)];
    const LYING: [(f32, f32); 3] = [(-17.5, 48.5), (-20.5, 20.5), (-18.5, 18.5)];

    #[test]
    fn no_clip_bends_a_foot_further_than_an_ankle_goes() {
        let lying = [C::Recline, C::Lounge, C::LoungeFeet, C::LoungeSky, C::LoungeStretch, C::Rise];
        let mut wrong = vec![];
        for &(c, _) in clip::ALL {
            let limits = if lying.contains(&c) || BED.contains(&c) { LYING } else { ANKLE };
            for n in 0..(clips().info(c).seconds * 30.0) as usize {
                let b = clips().at(c, n as f32 / 30.0);
                for (leg, side) in rig::UPPER_LEG.into_iter().zip([1.0, -1.0]) {
                    let a = ankle(b.rot[leg + 2], side);
                    let toes = ankle(b.rot[leg + 3], side);
                    if (0..3).any(|k| a[k] < limits[k].0 || a[k] > limits[k].1) || toes[1].abs() > 12.0 || toes[2].abs() > 12.0 || !(-66.0..32.0).contains(&toes[0]) {
                        wrong.push(format!("{c:?} at {:.2}: ankle {a:.0?}, toes {toes:.0?}", n as f32 / 30.0));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Everything she does lying down, from both sides, with all that the animator adds: seams between clips, breathing, glances.
    #[test]
    fn feet_stay_whole_while_she_lies_down() {
        use bed::*;
        let lounger: Vec<(u8, f32)> = vec![(0, 3.5), (1, 3.0), (2, 11.0), (1, 2.0), (3, 8.9), (1, 2.0), (4, 6.4), (1, 1.0), (2, 4.0), (5, 2.5)];
        let all = |list: &[u8]| list.iter().map(|k| (*k, seconds(*k))).collect::<Vec<_>>();
        let nights = all(&[IN, BACK, CEILING, BACK, STRETCH, BACK, CUDDLE, BACK, KNEE, BACK, HAIR, BACK, OVER, FRONT, KICK, FRONT, READ, FRONT, CHEEK, FRONT, ROUND, BACK, CURL, SLEEP, SLEEP, WAKE, BACK, OUT]);
        let fronts = all(&[IN, BACK, OVER, FRONT, OFF]);
        // She may be asked to turn over in the middle of anything.
        let hasty: Vec<(u8, f32)> = vec![(IN, 4.5), (KNEE, 2.9), (OVER, 2.9), (KICK, 1.4), (ROUND, 2.6), (CUDDLE, 3.4), (OVER, 2.9), (READ, 5.0), (OFF, 3.2)];
        for (course, side) in [&lounger, &nights, &fronts, &hasty].into_iter().flat_map(|c| [(c, 1.0), (c, -1.0)]) {
            let mut s = Stage::new();
            s.enter(MoveState::Lounge);
            s.i.shimmy = side;
            let mut turned = 0.0f32;
            for (k, &(clip, seconds)) in course.iter().enumerate() {
                s.i.combo = clip;
                for _ in 0..(seconds / DT).round() as usize {
                    let before = s.a.pose.clone();
                    s.a.update(DT, Vec3::ZERO, Quat::IDENTITY, &s.i);
                    s.i.t += DT;
                    for (leg, side) in rig::UPPER_LEG.into_iter().zip([1.0, -1.0]) {
                        let a = ankle(s.a.pose.rot[leg + 2], side);
                        let wrong = (0..3).any(|k| a[k] < LYING[k].0 - 4.0 || a[k] > LYING[k].1 + 4.0);
                        // The first moments still belong to the way she came.
                        assert!(k == 0 && s.i.t < 0.6 || !wrong, "{clip} at {:.2}: {a:.0?}", s.i.t);
                        turned = turned.max(before.rot[leg + 2].angle_between(s.a.pose.rot[leg + 2]).to_degrees());
                    }
                }
            }
            assert!(turned < 7.0, "a foot jerks by {turned} degrees in one step");
        }
    }

    #[test]
    fn the_bed_knows_its_clips() {
        for (k, c) in BED.into_iter().enumerate() {
            let (told, real) = (bed::SECONDS[k], clips().info(c).seconds);
            assert!((told - real).abs() < 0.04, "{c:?} takes {real} seconds, not {told}");
        }
    }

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
    fn every_transition_is_continuous() {
        let mut failures = vec![];
        for from in EVERY {
            for to in EVERY {
                let mut s = Stage::new();
                s.enter(from);
                s.run(0.35, 0.0, 1.0, 0.0);
                (s.worst, s.cut) = (0.0, 0);
                s.enter(to);
                s.run(0.6, 0.0, 1.0, 0.0);
                let quick = |m| from == m || to == m;
                let most = if quick(MoveState::Dodge) { 0.94 } else if quick(MoveState::Melee) { 0.8 } else { 0.62 };
                if s.worst >= most || s.cut >= 4 {
                    failures.push(format!("{from:?} -> {to:?}: {:.2} rad in one step, {}, {} held back", s.worst, s.at, s.cut));
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
    #[test]
    fn running_starts_turns_and_stops_smoothly() {
        let mut s = Stage::new();
        for (time, speed, turn) in
            [(0.5, 0.0, 0.0), (0.4, 1.9, 0.0), (0.8, 5.2, 0.0), (0.5, 5.2, 4.0), (0.8, 0.0, 0.0), (0.5, 5.2, -6.0), (0.3, 1.0, 0.0), (9.0, 0.0, 0.0)]
        {
            s.run(time, 0.0, speed, turn)
        }
        assert!(s.worst < 0.75, "{:.2} rad in one step, {}", s.worst, s.at);
    }
    /// Everything she does with her feet on the ground, one after the other: nothing sinks in, and what stands does not slide.
    #[test]
    fn she_stands_on_the_ground_whatever_she_does() {
        let mut s = Stage::new();
        let target = Some(vec3(0.0, 1.4, 500.0));
        // State, combo hit, crouching, aiming, then seconds, m/s to the right and forward, turn.
        let course = [
            (MoveState::Ground, 0, false, false, 0.9, 0.0, 5.2, 0.0),
            (MoveState::Ground, 0, false, false, 0.4, 0.0, 5.2, 7.0),
            (MoveState::Ground, 0, false, false, 1.0, 0.0, 0.0, 0.0),
            (MoveState::Ground, 0, true, false, 0.6, 0.0, 0.0, 0.0),
            (MoveState::Ground, 0, true, false, 1.0, 0.0, 1.6, 0.0),
            (MoveState::Ground, 0, false, false, 0.9, 0.0, 1.9, 0.0),
            (MoveState::Ground, 0, false, true, 0.8, 3.2, 0.0, 0.0),
            (MoveState::Ground, 0, false, true, 0.8, -3.2, 0.0, 0.0),
            (MoveState::Ground, 0, false, true, 0.8, 0.0, -3.2, 0.0),
            (MoveState::Ground, 0, false, false, 0.8, 0.0, 0.0, 0.0),
            (MoveState::Guard, 0, false, false, 0.25, 0.0, 0.0, 0.0),
            (MoveState::Melee, 3, false, false, 0.36, 0.0, 1.0, 0.0),
            (MoveState::Melee, 0, false, false, 0.42, 0.0, 1.0, 0.0),
            (MoveState::Melee, 1, false, false, 0.45, 0.0, 1.0, 0.0),
            (MoveState::Melee, 2, false, false, 0.7, 0.0, 1.0, 0.0),
            (MoveState::Haul, 0, false, false, 0.32, 0.0, 0.0, 0.0),
            (MoveState::Haul, 1, false, false, 0.32, 0.0, 0.0, 0.0),
            (MoveState::Haul, 2, false, false, 0.32, 0.0, 0.0, 0.0),
            (MoveState::Ground, 0, false, false, 0.5, 0.0, 5.2, 0.0),
            (MoveState::Dodge, 0, false, false, 0.5, 0.0, 6.0, 0.0),
            (MoveState::Ground, 0, false, false, 0.7, 0.0, 0.0, 0.0),
            (MoveState::HardLand, 0, false, false, 0.55, 0.0, 0.0, 0.0),
            (MoveState::Push, 0, false, false, 1.0, 0.0, 1.3, 0.0),
            (MoveState::Push, 0, false, false, 1.0, 0.0, -1.05, 0.0),
            (MoveState::Interact, 0, false, false, 1.1, 0.0, 0.0, 0.0),
            (MoveState::Hurt, 0, false, false, 0.4, 0.0, 0.0, 0.0),
            (MoveState::Dead, 0, false, false, 2.5, 0.0, 0.0, 0.0),
        ];
        for (state, combo, low, aim, seconds, right, forward, turn) in course {
            if s.i.state != state || s.i.combo != combo {
                s.enter(state)
            }
            (s.i.combo, s.a.crouching, s.i.aim) = (combo, low, target.filter(|_| aim));
            s.slips.clear();
            s.run(seconds, right, forward, turn);
            // A foot that slides just above the ground slides all the same.
            let (n, slid) = (s.slips.len(), s.slips.iter().filter(|(y, v)| *y < 0.06 && *v > 0.5).count());
            assert!(slid as f32 <= n as f32 * 0.45, "{state:?} {combo} at {right} {forward}: a foot slides in {slid} of {n} steps");
        }
        assert!(s.depth.0 < 0.015, "{:.1} cm below the ground: {}", s.depth.0 * 100.0, s.depth.1);
    }
    #[test]
    fn kicks_clear_the_torso_on_the_way_up_and_back() {
        let mut s = Stage::new();
        s.run(0.6, 0.0, 0.0, 0.0);
        for (combo, steps) in [(0, 26), (1, 27), (2, 42)] {
            s.enter(MoveState::Melee);
            s.i.combo = combo;
            for _ in 0..steps {
                s.step(0.0, 1.0, 0.0);
                let w = s.world();
                for (&leg, side) in rig::UPPER_LEG.iter().zip([1.0, -1.0]) {
                    let front = w.pos[3] + w.rot[3] * vec3(0.053 * side, 0.013, 0.097);
                    let thigh = w.pos[leg + 1] - w.pos[leg];
                    let k = ((front - w.pos[leg]).dot(thigh) / thigh.length_squared()).clamp(0.0, 1.0);
                    let distance = front.distance(w.pos[leg] + k * thigh);
                    // Combined radius of the torso and the thigh tapering towards the knee.
                    assert!(distance > 0.177 - 0.045 * k, "kick {combo} at {:.3}, {distance:.3} m", s.i.t);
                }
            }
        }
    }
    /// A roll ends in a stride: one foot stands and carries her while the other one steps past.
    #[test]
    fn a_slide_keeps_the_heel_low_and_a_flying_kick_reaches_forward() {
        let mut s = Stage::new();
        s.run(0.8, 0.0, 7.2, 0.0);
        s.enter(MoveState::Slide);
        s.a.crouching = true;
        s.run(0.22, 0.0, 9.8, 0.0);
        let w = s.world();
        let boot = w.pos[rig::UPPER_LEG[1] + 2];
        let palm = rig::grip(&w, 0);
        assert!(boot.z > 0.84 && boot.y < 0.23 && palm.y < 0.16, "heel {boot} and hand {palm}");
        assert!(w.pos[rig::HEAD].y < 0.9);
        s.run(0.30, 0.0, 2.5, 0.0);
        assert!(s.depth.0 < 0.015, "sank {} m at {}", s.depth.0, s.depth.1);

        s.a.crouching = false;
        s.enter(MoveState::Jump);
        s.i.vy = 4.5;
        s.run(0.12, 0.0, 5.2, 0.0);
        s.enter(MoveState::AirKick);
        s.run(0.20, 0.0, 5.2, 0.0);
        let w = s.world();
        let boot = w.pos[rig::UPPER_LEG[1] + 2];
        assert!(boot.z > 0.84 && (0.5..1.03).contains(&boot.y), "heel {boot}");
    }

    #[test]
    fn a_roll_ends_on_her_feet() {
        let mut s = Stage::new();
        s.run(0.7, 0.0, 5.2, 0.0);
        s.enter(MoveState::Dodge);
        s.run(0.3, 0.0, 0.0, 0.0);
        s.slips.clear();
        s.run(0.2, 0.0, 0.0, 0.0);
        s.enter(MoveState::Ground);
        s.run(0.4, 0.0, 0.0, 0.0);
        let n = s.slips.len();
        let (free, slid) = (s.slips.iter().filter(|(y, _)| *y > 0.012).count(), s.slips.iter().filter(|(y, v)| *y < 0.06 && *v > 0.5).count());
        assert!(free * 4 < n && slid * 5 < n, "of {n} steps {free} without contact and {slid} sliding");
    }
    #[test]
    fn crouching_keeps_her_down() {
        let mut s = Stage::new();
        // From standing, and in the middle of a gesture.
        for waited in [0.5, 8.0] {
            s.a.crouching = false;
            s.run(waited, 0.0, 0.0, 0.0);
            while waited > 1.0 && s.a.fidget.is_none() {
                s.step(0.0, 0.0, 0.0)
            }
            let tall = s.a.pose.hips.y;
            s.a.crouching = true;
            s.run(0.3, 0.0, 0.0, 0.0);
            let low = s.a.pose.hips.y;
            assert!(low < tall - 0.12, "{tall:.2} m to {low:.2} m");
            for _ in 0..20 * 60 {
                s.step(0.0, 0.0, 0.0);
                assert!(s.a.pose.hips.y < low + 0.02, "rises to {:.2} m from {low:.2} m", s.a.pose.hips.y)
            }
        }
    }
    /// The limit on the speed of a bone is a safety net: walking, turning and catching hold do without it.
    #[test]
    fn nothing_is_held_back_in_everyday_moves() {
        let mut s = Stage::new();
        for (seconds, speed, turn) in [(0.6, 5.2, 0.0), (0.5, 5.2, 5.0), (0.8, 0.0, 0.0), (0.5, 1.9, 0.0), (0.3, 5.2, 0.0), (0.3, 1.9, -6.0), (0.6, 0.0, 0.0)] {
            s.cut = 0;
            s.run(seconds, 0.0, speed, turn);
            assert!(s.cut <= 1, "{} steps at {speed} m/s", s.cut)
        }
        for grab in [MoveState::LedgeHang, MoveState::WallClimb, MoveState::PoleSwing, MoveState::GrappleSwing, MoveState::Push] {
            s.enter(if grab == MoveState::Push { MoveState::Ground } else { MoveState::Jump });
            s.i.vy = 3.0;
            s.run(0.3, 0.0, 3.0, 0.0);
            s.enter(grab);
            s.cut = 0;
            for _ in 0..30 {
                s.reach(0.0);
                s.step(0.0, 0.0, 0.0)
            }
            let hands = s.i.hands.unwrap();
            let miss = (0..2).map(|h| (s.pos + s.rot() * rig::grip(&s.world(), h)).distance(hands[h])).fold(0.0, f32::max);
            assert!(s.cut <= 2 && miss < 0.03, "{grab:?}: {} steps, hands {miss:.2} m off", s.cut)
        }
    }
    #[test]
    fn strafes_reverse_smoothly() {
        let mut s = Stage::new();
        s.i.aim = Some(vec3(0.0, 1.4, 50.0));
        for (right, forward) in [(0.0, 0.0), (3.2, 0.0), (-3.2, 0.0), (0.0, -3.2), (0.0, 3.2), (2.2, -2.2), (0.0, 0.0)] {
            s.run(0.6, right, forward, 0.0)
        }
        assert!(s.worst < 0.75, "{:.2} rad in one step, {}", s.worst, s.at);
    }
    #[test]
    fn riding_a_platform_matches_standing_on_dry_land() {
        let (mut deck, mut ground) = (Stage::new(), Stage::new());
        for tick in 0..180 {
            let delta = vec3(0.063, 0.017, -0.021) * if tick < 90 { 1. } else { -1. };
            deck.pos += delta;
            deck.i.support_delta = delta;
            deck.step(0., 0., 0.);
            ground.step(0., 0., 0.);
            for h in 0..2 {
                assert!((deck.ball(h) - deck.pos).distance(ground.ball(h)) < 0.002);
            }
            assert!(deck.a.footsteps.is_empty());
        }
    }

    #[test]
    fn planted_feet_do_not_slide_or_sink() {
        for (right, forward, aim, low) in [
            (0.0, 0.6, false, false),
            (0.0, 1.9, false, false),
            (0.0, 3.4, false, false),
            (0.0, 5.2, false, false),
            (0.0, 7.2, false, false),
            (0.0, 8.6, false, false),
            (0.0, 1.6, false, true),
            (3.2, 0.0, true, false),
            (-3.2, 0.0, true, false),
            (0.0, -3.2, true, false),
            (0.0, 3.2, true, false),
            (2.2, 2.2, true, false),
        ] {
            let mut s = Stage::new();
            s.a.crouching = low;
            s.i.aim = aim.then_some(vec3(0.0, 1.4, 500.0));
            s.run(1.0, right, forward, 0.0);
            let (mut slid, mut planted, mut last) = (0.0f32, 0, [None; 2]);
            for _ in 0..180 {
                s.step(right, forward, 0.0);
                for h in 0..2 {
                    let p = s.ball(h);
                    assert!(p.y > -0.03, "foot {h} sinks to {:.3} at {right} {forward}", p.y);
                    let down = s.a.feet[h].planted;
                    if let Some(q) = last[h].filter(|_| down) {
                        slid = slid.max((p - q as Vec3).with_y(0.0).length());
                        planted += 1
                    }
                    last[h] = down.then_some(p);
                }
            }
            assert!(planted > 60 && slid < 0.012, "slides {:.1} mm per step at {right} {forward}", slid * 1000.0);
        }
    }
    #[test]
    fn feet_follow_ramps() {
        for (slope, speed) in [(0.0, 1.8), (0.4, 1.8), (-0.4, 1.8), (0.4, 5.2), (0.4, 7.2), (-0.4, 7.2)] {
            let mut s = Stage::new();
            let (mut worst, mut planted) = (0.0f32, 0);
            for k in 0..240 {
                s.pos.y = slope * s.pos.z;
                s.step(0.0, speed, 0.0);
                for h in 0..2 {
                    if k > 90 && s.a.feet[h].planted {
                        // `step` moved the root horizontally after setting its height.
                        worst = worst.max((s.ball(h).y - slope * (s.ball(h).z - speed * DT)).abs());
                        planted += 1;
                    }
                }
            }
            // The heel strike alone lifts the ball 5 cm on flat ground.
            assert!(planted > 60 && worst < 0.085, "{worst:.3} m off a slope of {slope} at {speed} m/s");
        }
    }
    #[test]
    fn footsteps_follow_the_gait() {
        let mut s = Stage::new();
        let mut steps = vec![];
        for _ in 0..240 {
            s.step(0.0, 1.8, 0.0);
            steps.extend(s.a.footsteps.iter().copied())
        }
        assert!((7..=11).contains(&steps.len()) && steps.windows(2).all(|w| w[0] != w[1]), "{steps:?}");
        s.run(1.0, 0.0, 0.0, 0.0);
        for _ in 0..60 {
            s.step(0.0, 0.0, 0.0);
            assert!(s.a.footsteps.is_empty())
        }
    }
    #[test]
    fn pistols_point_at_the_target() {
        for target in [vec3(0.0, 1.3, 8.0), vec3(5.0, 3.0, 5.0), vec3(-6.0, 0.3, 4.0), vec3(3.0, 5.0, 4.0)] {
            let mut s = Stage::new();
            s.i.aim = Some(target);
            s.run(0.8, 0.0, 0.0, 0.0);
            let w = s.world();
            for h in 0..2 {
                let hand = rig::UPPER_ARM[h] + 2;
                let barrel = w.rot[hand] * Vec3::X * side(h);
                let off = barrel.angle_between(target - w.pos[hand]);
                assert!(off < 0.05, "hand {h} is {off:.2} rad off {target}");
                assert!((w.rot[hand] * Vec3::Z).y > 0.4, "the pistol lies on its side");
            }
        }
    }
    #[test]
    fn both_hands_follow_the_wheel() {
        let mut a = Animator::new();
        for n in 0..240 {
            let angle = 0.202 * (n as f32 * 0.049).sin();
            a.update(DT, Vec3::ZERO, Quat::IDENTITY, &AnimInput::default());
            let p = a.at_wheel(angle);
            let body = Body { hips: p.hips, rot: std::array::from_fn(|b| p.rot[b]) };
            let w = body.world();
            for h in 0..2 {
                let spoke = Quat::from_rotation_z(angle) * vec3(0.78 * side(h), 0.62578, 0.);
                let rim = WHEEL_HUB + spoke * WHEEL_RADIUS;
                let dist = rig::grip(&w, h).distance(rim);
                assert!(dist < 0.028, "hand {h} at {angle} misses {rim} by {dist} from {}", w.pos[rig::UPPER_ARM[h]]);
            }
        }
    }

    #[test]
    fn hands_hold_the_ledge() {
        let mut s = Stage::new();
        s.enter(MoveState::LedgeHang);
        let edge = [vec3(0.2, 1.95, 0.34), vec3(-0.2, 1.95, 0.34)];
        s.i.hands = Some(edge);
        s.run(0.6, 0.0, 0.0, 0.0);
        let w = s.world();
        for h in 0..2 {
            assert!(rig::grip(&w, h).distance(edge[h]) < 0.015, "{} vs {}", rig::grip(&w, h), edge[h])
        }
        // Moving along, the hands stay where they hold while the body swings past, however far apart they are.
        s.enter(MoveState::LedgeShimmy);
        let edge = [vec3(0.15, 1.95, 0.34), vec3(-0.48, 1.95, 0.34)];
        s.i.hands = Some(edge);
        s.run(0.15, 0.0, 0.0, 0.0);
        for _ in 0..15 {
            s.step(1.35, 0.0, 0.0);
            let w = s.world();
            for h in 0..2 {
                let grip = s.pos + rig::grip(&w, h);
                assert!(grip.distance(edge[h]) < 0.015, "{grip} vs {}", edge[h])
            }
        }
    }
    #[test]
    fn grabbing_a_ledge_does_not_lift_the_body() {
        let mut s = Stage::new();
        s.enter(MoveState::Fall);
        s.run(0.3, 0.0, 0.0, 0.0);
        s.enter(MoveState::LedgeHang);
        let mut top = f32::MIN;
        for _ in 0..40 {
            s.reach(0.0);
            s.step(0.0, 0.0, 0.0);
            top = top.max(s.a.pose.hips.y)
        }
        assert!(top < s.a.pose.hips.y + 0.08, "peaks {:.2} m above the hang", top - s.a.pose.hips.y);
    }
    #[test]
    fn landing_from_high_up_stays_on_the_ground() {
        let mut s = Stage::new();
        s.enter(MoveState::Fall);
        s.pos.y = 12.0;
        while s.pos.y > 0.0 {
            s.i.vy -= 22.0 * DT;
            s.pos.y = (s.pos.y + s.i.vy * DT).max(0.0);
            s.step(0.0, 0.0, 0.0);
        }
        s.enter(MoveState::HardLand);
        for k in 0..90 {
            if k == 33 {
                s.enter(MoveState::Ground)
            }
            s.step(0.0, 0.0, 0.0);
            for h in 0..2 {
                assert!(k < 6 || s.ball(h).y > -0.06, "foot {h} at {:.2} m, step {k}", s.ball(h).y)
            }
        }
        assert!(s.a.pose.hips.y > -0.1, "hips {:.2} m below standing", s.a.pose.hips.y);
    }
    #[test]
    fn a_dash_does_not_leave_the_body_behind() {
        let mut s = Stage::new();
        s.enter(MoveState::Dodge);
        for _ in 0..12 {
            s.pos.z += 9.0 * DT;
            s.step(0.0, 0.0, 0.0)
        }
        assert!(s.a.root_gap.0.length() < 0.06, "{}", s.a.root_gap.0);
    }
    #[test]
    fn one_arm_hangs_when_she_slips() {
        let mut s = Stage::new();
        s.enter(MoveState::LedgeSlip);
        s.i.hands = Some([vec3(0.2, 1.95, 0.34), vec3(-0.2, 1.95, 0.34)]);
        s.run(0.4, 0.0, 0.0, 0.0);
        let w = s.world();
        assert!(rig::grip(&w, 1).distance(vec3(-0.2, 1.95, 0.34)) < 0.02 && rig::grip(&w, 0).y < 1.5);
    }
    #[test]
    fn thinking_keeps_the_fingertip_in_front_of_the_chin_in_both_stances() {
        use crate::character::{model::Model, skeleton::Skeleton};
        let model = Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap();
        let mut rig = Skeleton::new(&model);
        let head = model.joint("head").unwrap();
        let index = model.joint("rightIndexDistal").unwrap();
        let tip = model.verts.iter().filter(|v| v.joints[0] as usize == index)
            .min_by(|a, b| a.pos[0].total_cmp(&b.pos[0])).unwrap();
        for other in [false, true] {
            let mut s = Stage::new();
            s.a.preview_thought(other);
            for step in 0..160 {
                s.step(0.0, 0.0, 0.0);
                if step < 55 { continue }
                rig.pose(s.pos, s.rot(), &s.a.pose);
                let finger = rig.point(index, tip.pos.into());
                let local = rig.world(head).inverse().transform_point3(finger);
                assert!(s.a.face.thoughtful > 0.85);
                assert!(local.x.abs() < 0.055 && local.y.abs() < 0.032 && (0.098..0.142).contains(&local.z),
                    "tip relative to head {local} at step {step}, other leg {other}");
            }
        }
    }

    #[test]
    fn expressions_follow_the_action_and_relax_after_a_wink() {
        let mut s = Stage::new();
        s.i.hp = 0.1;
        s.run(0.5, 0.0, 0.0, 0.0);
        assert!(s.a.face.sorrow > 0.65);
        s.i.aim = Some(vec3(0.0, 1.1, 5.0));
        s.run(0.5, 0.0, 0.0, 0.0);
        assert!(s.a.face.angry > 0.5 && s.a.face.sorrow < 0.01);
        s.enter(MoveState::Victory);
        s.run(1.7, 0.0, 0.0, 0.0);
        assert!(s.a.face.fun > 0.8 && s.a.face.wink > 0.85);
        s.run(1.9, 0.0, 0.0, 0.0);
        assert!(s.a.face.joy > 0.98 && s.a.face.wink < 0.01);
        s.enter(MoveState::Ground);
        s.run(0.5, 0.0, 0.0, 0.0);
        assert!(s.a.face.joy < 0.01 && s.a.face.fun > 0.08);
    }

    #[test]
    fn vowels_follow_the_subtitle_and_the_lips_close_on_stops() {
        for (k, c) in [" á ", " Í ", " ü ", " é ", " o "].into_iter().enumerate() {
            let v = face::vowels(c, 0.0);
            assert!(v[k] > 0.55);
            assert_eq!(v.iter().sum::<f32>(), v[k]);
        }
        for stop in ["ama", "aba", "apa", "a…a", "a.a"] {
            assert_eq!(face::vowels(stop, 0.0), [0.0; 5]);
        }
        let mut s = Stage::new();
        for _ in 0..5 {
            s.a.set_dialogue(Some((" O ", 0.0)));
            s.step(0.0, 0.0, 0.0);
        }
        assert!(s.a.face.mouth_o > 0.65 && s.a.face.mouth_a == 0.0);
        s.a.set_dialogue(None);
        s.run(0.50, 0.0, 0.0, 0.0);
        assert!(s.a.face.mouth_o < 0.01);
    }

    #[test]
    fn dialogue_uses_five_vowels_and_pauses_between_syllables() {
        let mut s = Stage::new();
        s.a.set_talking(true);
        let mut seen = [false; 5];
        let mut closed = 0;
        for _ in 0..195 {
            s.step(0.0, 0.0, 0.0);
            let f = s.a.face;
            let vowels = [f.mouth_a, f.mouth_i, f.mouth_u, f.mouth_e, f.mouth_o];
            for (hit, v) in seen.iter_mut().zip(vowels) {
                *hit |= v > 0.4;
            }
            closed += (vowels.iter().sum::<f32>() < 0.05) as usize;
        }
        assert!(seen.into_iter().all(|v| v) && closed > 8);
        s.a.set_talking(false);
        s.run(0.5, 0.0, 0.0, 0.0);
        let f = s.a.face;
        assert_eq!(f.mouth_a + f.mouth_i + f.mouth_u + f.mouth_e + f.mouth_o, 0.0);
    }
    #[test]
    fn head_turns_with_limits_and_eyes_blink() {
        let mut s = Stage::new();
        s.i.look_at = Some(vec3(4.0, 1.5, 4.0));
        s.run(1.0, 0.0, 0.0, 0.0);
        let yaw = |s: &Stage| yaw_pitch(s.world().rot[rig::HEAD] * Vec3::Z).0;
        assert!((yaw(&s) - PI / 4.0).abs() < 0.12, "{}", yaw(&s));
        s.i.look_at = Some(vec3(0.5, 1.5, -4.0));
        s.run(1.0, 0.0, 0.0, 0.0);
        assert!(yaw(&s).abs() < 1.3);
        let mut blinks = 0;
        for _ in 0..600 {
            let b = s.a.face.blink;
            s.step(0.0, 0.0, 0.0);
            blinks += (b < 0.5 && s.a.face.blink >= 0.5) as u32
        }
        assert!((2..=7).contains(&blinks), "{blinks} blinks in 10 s");
    }

    /// Writes the frames of a scene for an external viewer: ANIM_SCENE=run ANIM_OUT=run.json cargo test --lib dump_scene -- --ignored
    #[test]
    #[ignore]
    fn dump_scene() {
        let (Ok(scene), Ok(out)) = (std::env::var("ANIM_SCENE"), std::env::var("ANIM_OUT")) else { return };
        let mut s = Stage::new();
        let mut frames = vec![];
        for part in scene.split(';') {
            // STATE,seconds,right,forward,turn[,aim_x,aim_y,aim_z]
            let f: Vec<&str> = part.split(',').collect();
            let n: Vec<f32> = f[1..].iter().map(|x| x.parse().unwrap()).collect();
            let state = EVERY.into_iter().find(|m| format!("{m:?}") == f[0]).unwrap();
            let same = s.i.state == state;
            if !same {
                s.enter(state)
            }
            s.i.aim = (n.len() > 6).then(|| vec3(n[4], n[5], n[6]));
            for _ in 0..(n[0] / DT) as usize {
                s.i.fired = s.i.aim.is_some() && frames.len() % 14 == 0;
                s.i.vy = if state == MoveState::Fall { -6.0 } else { 0.0 };
                s.reach(n[2]);
                s.step(n[1], if state == MoveState::WallClimb { 0.0 } else { n[2] }, n[3]);
                let q = s.rot();
                frames.push(serde_json::json!({"rot": s.a.pose.rot.map(|q| q.to_array()).as_slice(), "hips": s.a.pose.hips.to_array(), "root": s.pos.to_array(), "q": q.to_array(), "state": f[0]}));
            }
        }
        std::fs::write(out, serde_json::json!({"bones": BONE_NAMES.as_slice(), "frames": frames}).to_string()).unwrap();
    }
}
