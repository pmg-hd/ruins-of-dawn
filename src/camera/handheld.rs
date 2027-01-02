//! Somebody runs after her with the camera: every step she takes is felt in the picture.
//!
//! This comes after everything `CameraRig` decides and only changes what is drawn. Aim, lock and movement keep using the steady
//! camera, so nothing here can turn a shot, the stick or a replay. All of it is made of a few smooth curves of the time and of the
//! phase of her stride, and every one of them passes through a spring: whatever happens to her, the picture never jumps.
use super::{Obstacles, Spring, ease, flat};
use crate::{player::Player, types::*, world::physics::Physics};
use std::f32::consts::{PI, TAU};

/// The picture never goes further than this from the steady one: metres and radians.
pub const FAR: f32 = 0.06;
pub const TURN: f32 = 0.0105;
/// Phases of the stride in which the left and the right foot land are half a stride apart.
const LANDING: f32 = 0.02;
/// Pace of the springs that round off the steps, and by how many seconds that delays them.
const ROUND: f32 = 44.0;
const LATE: f32 = 2.0 / ROUND;
/// Free room in front of a wall at which the movement starts to fade.
const MARGIN: f32 = 0.1;

/// The stride as the animation plays it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gait {
    /// Fraction of the stride; the left foot lands at 0.02, the right one at 0.52.
    pub phase: f32,
    /// Strides per second.
    pub rate: f32,
    /// 0 while she stands.
    pub weight: f32,
}

/// Sideways, up and ahead in metres, then pitch, yaw and roll in radians.
type Sway = [f32; 6];

#[derive(Clone, Debug)]
pub struct Handheld {
    /// The rounded steps.
    steps: [Spring; 6],
    /// Blows that fade on their own: landings, kicks of a slide, walls.
    jolts: [Spring; 6],
    level: f32,
    gain: f32,
    lean: f32,
    room: f32,
    time: f32,
    yaw: Option<f32>,
    state: MoveState,
    vel: Vec3,
    sway: Sway,
    /// What walls leave of it: the way of the eye.
    off: Vec3,
}
impl Default for Handheld {
    fn default() -> Self {
        let rest = Spring { at: 0.0, speed: 0.0 };
        Self {
            steps: [rest; 6],
            jolts: [rest; 6],
            level: 0.0,
            gain: 0.0,
            lean: 0.0,
            room: 1.0,
            time: 0.0,
            yaw: None,
            state: MoveState::Ground,
            vel: Vec3::ZERO,
            sway: [0.0; 6],
            off: Vec3::ZERO,
        }
    }
}

/// Smooth noise in -1..1 that repeats only after hours.
fn noise(t: f32, seed: u32) -> f32 {
    let at = |k: i32| {
        let h = (k as u32).wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77);
        let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        ((h ^ (h >> 12)) & 0xFFFF) as f32 / 32767.5 - 1.0
    };
    let (k, f) = (t.floor(), t - t.floor());
    let s = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    at(k as i32) + (at(k as i32 + 1) - at(k as i32)) * s
}
/// Nearly `x` while it is small, and never more than `most`.
fn soft(x: f32, most: f32) -> f32 {
    most * (x / most).tanh()
}
/// Starting speed of a critically damped spring that is to reach `peak`.
fn blow(peak: f32, pace: f32) -> f32 {
    peak * pace * std::f32::consts::E
}
const JOLT: f32 = 11.0;

impl Handheld {
    /// A cut: what comes next has nothing to do with what was before.
    pub(super) fn cut(&mut self) {
        *self = Self { time: self.time, level: self.level, ..Self::default() }
    }

    fn kick(&mut self, peak: Sway) {
        for (s, p) in self.jolts.iter_mut().zip(peak) {
            s.speed += blow(p, JOLT)
        }
    }

    /// `yaw`: direction of the steady view. `late`: seconds by which the picture is behind the last step of the simulation.
    /// `wanted`: 0..1, what the player has chosen.
    pub(super) fn update(&mut self, dt: f32, p: &Player, gait: Gait, late: f32, yaw: f32, wanted: f32) {
        use MoveState::*;
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.time += dt;
        let speed = p.anim.speed;
        // Precision first: while she aims nearly nothing moves. Where her hands carry her there are no steps to feel.
        let calm = match p.state {
            _ if p.anim.aim.is_some() => 0.05,
            Dead | Victory | Lounge | Interact => 0.3,
            LedgeHang | LedgeShimmy | LedgeClimb | LedgeSlip | WallClimb | Push | Swim | Cover => 0.45,
            GrappleSwing | PoleSwing => 0.35,
            _ => 1.0,
        };
        let goal = wanted.clamp(0.0, 1.0) * calm;
        // Quickly out of the way of the sights, and slowly back.
        self.level += (goal - self.level) * ease(dt, if goal < self.level { 0.07 } else { 0.35 });
        if wanted <= 0.0 && self.level < 1e-3 {
            self.level = 0.0
        }
        self.events(p);

        let walks = matches!(p.state, Ground | Land) && p.on_ground();
        let pace = ((speed - 1.0) / 6.2).clamp(0.0, 1.0);
        let gain = if walks { gait.weight * (0.34 + 0.66 * pace) * if p.crouching { 0.6 } else { 1.0 } } else { 0.0 };
        self.gain += (gain - self.gain) * ease(dt, 0.12);
        // The springs delay the steps, so they start from where the stride is about to be.
        let phase = gait.phase - LANDING + gait.rate * (LATE - late);
        let side = (TAU * (phase - 0.12)).cos();
        let u = (2.0 * phase).rem_euclid(1.0);
        // Down quickly when the foot lands, and up again until the next one does.
        let dip = 0.45 - (PI * u.powf(0.62)).sin().powi(2);
        let firm = if p.soft_ground() { 0.72 } else { 1.0 };
        let g = self.gain;
        let stride = [
            // To the right over the right foot: the left one has just landed while `side` is positive.
            -0.021 * g * side,
            0.027 * g * dip * firm,
            0.006 * g * dip,
            0.0042 * g * dip * firm,
            0.0016 * g * (TAU * (phase - 0.2)).cos(),
            0.0052 * g * side,
        ];
        for (s, goal) in self.steps.iter_mut().zip(stride) {
            s.follow_freely(dt, goal, ROUND)
        }
        for s in &mut self.jolts {
            s.follow_freely(dt, 0.0, JOLT)
        }

        // Nobody holds a camera perfectly still, least of all out of breath.
        let t = self.time;
        let tired = (1.0 - p.agility.stamina).clamp(0.0, 1.0).powi(2) * if p.agility.exhausted { 1.0 } else { 0.6 };
        let drift = |f: f32, seed: u32| noise(t * f, seed) * 0.7 + noise(t * f * 2.3, seed + 9) * 0.3;
        let breath = (t * (0.24 + 0.2 * tired) * TAU).sin();
        // The view drags a little behind a turn, and leans into it.
        let turn = self.yaw.replace(yaw).map_or(0.0, |was| super::wrap(yaw - was)) / dt.max(1e-3);
        let lean = soft(turn, 3.0) * 0.0019 - p.anim.lean * 0.008;
        self.lean += (lean - self.lean) * ease(dt, 0.16);
        let hand = [
            0.008 * drift(0.33, 1) + self.lean * 3.0,
            0.005 * drift(0.29, 2) + 0.0025 * breath + 0.006 * tired * breath,
            0.0,
            0.0017 * drift(0.37, 3) + 0.0018 * tired * breath,
            0.0021 * drift(0.31, 4),
            0.0019 * drift(0.27, 5) + self.lean,
        ];
        self.sway = std::array::from_fn(|k| {
            let most = if k < 3 { FAR / 1.8 } else { TURN };
            soft((self.steps[k].at + self.jolts[k].at + hand[k]) * self.level, most)
        });
    }

    /// Blows: what happens to her within a moment.
    fn events(&mut self, p: &Player) {
        use MoveState::*;
        let (was, vel) = (std::mem::replace(&mut self.state, p.state), std::mem::replace(&mut self.vel, p.vel));
        let air = |s| matches!(s, Jump | Fall | AirKick | GrappleSwing | PoleSwing);
        let side = vel.cross(Vec3::Y).dot(yaw_dir(self.yaw.unwrap_or(p.yaw))).clamp(-4.0, 4.0) / 4.0;
        if was != p.state {
            match p.state {
                Jump if !air(was) => self.kick([0.0, -0.014, 0.0, -0.0022, 0.0, 0.0]),
                Dodge => self.kick([0.0, -0.035, 0.012, -0.004, 0.0, 0.006 + 0.002 * side]),
                Slide => self.kick([0.0, -0.03, 0.014, -0.0045, 0.0, -0.0055]),
                LedgeHang | WallClimb if air(was) => self.kick([0.0, -0.02, 0.008, -0.003, 0.0, 0.0]),
                Melee | Haul | AirKick => self.kick([0.0, -0.006, 0.01, 0.0015, 0.0, 0.002]),
                _ => {}
            }
            if air(was) && matches!(p.state, Ground | Land | HardLand | Dodge | Hurt | Dead) {
                // A hop from a kerb is hardly noticed; from two metres on it is a blow.
                let force = ((-vel.y - 2.0) / 10.0).clamp(0.0, 1.0);
                self.kick([0.0, -0.066 * force, 0.0, -0.011 * force, 0.0, 0.003 * force])
            }
        }
        // Running into something takes the speed away at once; brakes never do.
        let lost = flat(vel).length() - flat(p.vel).length();
        if lost > 2.2 && p.state == was && matches!(p.state, Ground | Jump | Fall | Dodge | Slide) {
            let force = (lost / 7.0).min(1.0);
            self.kick([0.0, 0.0, 0.03 * force, -0.005 * force, 0.0, 0.003 * force])
        }
    }

    /// Finds room for the movement of the eye. It never comes closer to a wall than the steady one may.
    pub(super) fn place(&mut self, dt: f32, steady: &Camera, ph: &Physics) {
        let [side, up, ahead, ..] = self.sway;
        let d = (steady.target - steady.eye).normalize_or(Vec3::Z);
        let off = flat(d).normalize_or(Vec3::Z).cross(Vec3::Y) * side + Vec3::Y * up + d * ahead;
        let len = off.length();
        if self.level == 0.0 || len < 1e-5 || !off.is_finite() {
            self.off = Vec3::ZERO;
            return;
        }
        let free = Obstacles { ph, fire: None }.margin(steady.eye, off / len, len + MARGIN);
        let goal = free / (len + MARGIN);
        self.room = (self.room + (goal - self.room) * ease(dt, 0.1)).min(free / len);
        self.off = off * self.room
    }

    /// The camera for the picture, and its roll.
    pub(super) fn picture(&self, steady: &Camera) -> (Camera, f32) {
        let mut c = *steady;
        let [.., pitch, yaw, roll] = self.sway;
        if self.level == 0.0 || !(pitch + yaw + roll).is_finite() {
            return (c, 0.0);
        }
        let d = (c.target - c.eye).normalize_or(Vec3::Z);
        let right = flat(d).normalize_or(Vec3::Z).cross(Vec3::Y);
        c.eye += self.off;
        c.target = c.eye + Quat::from_rotation_y(yaw) * Quat::from_axis_angle(right, pitch) * (steady.target - steady.eye);
        (c, roll)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{camera::CameraRig, world::{World, physics::Surface}};
    const DT: f32 = 1.0 / 60.0;

    struct Rig {
        w: World,
        ph: Physics,
        p: Player,
        c: CameraRig,
        a: crate::anim::Animator,
        shown: (Camera, f32),
    }
    impl Rig {
        fn new() -> Self {
            let mut ph = Physics::new();
            ph.add_box(vec3(0.0, -0.5, 0.0), vec3(90.0, 0.5, 90.0), Quat::IDENTITY, Surface::Stone);
            Self { w: World::default(), ph, p: Player::new(Vec3::ZERO, 0.0), c: CameraRig::new(0.0), a: crate::anim::Animator::new(), shown: Default::default() }
        }
        /// Offset of the eye and turn of the view against the steady camera.
        fn step(&mut self, level: f32, aim: Option<Vec3>, edit: impl FnOnce(&mut Input)) -> (Vec3, f32, f32) {
            let mut i = Input::default();
            edit(&mut i);
            self.p.update(DT, &i, self.c.yaw, aim, &mut self.w, &mut self.ph, &mut vec![]);
            self.a.update(DT, self.p.pos, self.p.rot(), &self.p.anim);
            self.c.update(DT, &i, &self.p, None, &self.w, &self.ph);
            self.c.carry(DT, &self.p, self.a.gait(), 0.0, level, &self.ph);
            self.shown = self.c.picture();
            let (c, s) = (&self.shown.0, &self.c.cam);
            (c.eye - s.eye, (c.target - c.eye).angle_between(s.target - s.eye), self.shown.1)
        }
    }
    fn forward(i: &mut Input) {
        i.mv = Vec2::Y
    }

    #[test]
    fn stays_small_and_never_jumps_whatever_she_does() {
        let mut r = Rig::new();
        let mut last: Option<(Vec3, f32)> = None;
        let (mut far, mut most, mut moved, mut rolled) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for n in 0..1500u32 {
            let (off, turn, roll) = r.step(1.0, None, |i| {
                i.mv = match n / 100 { 0 => Vec2::ZERO, 1 => vec2(0.0, 0.4), 4 => vec2(0.6, -0.8), 7 | 12 => Vec2::ZERO, _ => Vec2::Y };
                i.sprint.held = (300..400).contains(&n) || n > 800;
                i.jump = Btn { pressed: n % 170 == 150, held: n % 170 > 150, released: false };
                i.slide.pressed = n == 950;
                i.dodge.pressed = n == 1050;
                i.look = vec2(if (500..520).contains(&n) { 0.12 } else { 0.0 }, 0.0);
            });
            (far, most, rolled) = (far.max(off.length()), most.max(turn), rolled.max(roll.abs()));
            if let Some((o, l)) = last {
                moved = moved.max((off - o).length());
                assert!((roll - l).abs() < 0.0024, "the roll jumps at {n}");
            }
            last = Some((off, roll));
        }
        assert!(far <= FAR && most < 0.0151 && rolled <= TURN, "{far} m, {most} rad, roll {rolled}");
        assert!(far > 0.02 && rolled > 0.004, "nobody feels {far} m and {rolled} rad");
        assert!(moved < 0.012, "the eye jumps {moved} m in one frame");
    }

    #[test]
    fn nothing_moves_when_it_is_off() {
        let mut r = Rig::new();
        for _ in 0..240 {
            r.step(0.0, None, forward);
            assert_eq!((r.shown.0.eye, r.shown.0.target, r.shown.1), (r.c.cam.eye, r.c.cam.target, 0.0));
        }
        // Switched off on the run it fades out completely.
        (0..120).for_each(|_| _ = r.step(1.0, None, forward));
        (0..120).for_each(|_| _ = r.step(0.0, None, forward));
        assert_eq!(r.shown.0.eye, r.c.cam.eye);
    }

    #[test]
    fn the_sights_stay_where_they_are() {
        let mut r = Rig::new();
        (0..120).for_each(|_| _ = r.step(1.0, None, forward));
        let aim = Some(vec3(0.0, 1.4, 60.0));
        (0..40).for_each(|_| _ = r.step(1.0, aim, forward));
        for _ in 0..200 {
            let (off, turn, roll) = r.step(1.0, aim, forward);
            assert!(off.length() < 0.004 && turn < 0.0008 && roll.abs() < 0.0008, "{off} {turn} {roll}");
        }
    }

    /// The steady camera, which aims and steers, is the same with and without it.
    #[test]
    fn only_the_picture_changes() {
        let (mut a, mut b) = (Rig::new(), Rig::new());
        for n in 0..400 {
            let push = |i: &mut Input| (i.mv, i.sprint.held) = (vec2(0.3, 1.0), n > 200);
            a.step(0.0, None, push);
            b.step(1.0, None, push);
            assert_eq!((a.c.cam.eye, a.c.cam.target, a.c.yaw, a.p.pos), (b.c.cam.eye, b.c.cam.target, b.c.yaw, b.p.pos));
        }
    }

    /// The lowest point comes right after a foot has landed, and the picture sways once for every two steps.
    #[test]
    fn steps_are_in_time_with_her_feet() {
        for sprint in [false, true] {
            let mut r = Rig::new();
            let (mut low, mut steps, mut since) = (vec![], vec![], 0);
            let mut heights = vec![];
            for n in 0..360 {
                r.step(1.0, None, |i| (i.mv, i.sprint.held) = (Vec2::Y, sprint));
                since += 1;
                if !r.a.footsteps.is_empty() {
                    since = 0;
                    steps.push((n, r.a.footsteps[0]))
                }
                heights.push((r.c.hand.steps[1].at, since));
                if n > 120 && n > 2 && heights[n - 1].0 < heights[n - 2].0 && heights[n - 1].0 <= heights[n].0 { low.push(heights[n - 1].1) }
            }
            assert!(low.len() >= 8, "{} dips", low.len());
            assert!(low.iter().all(|s| (1..=8).contains(s)), "dips this many frames after the steps: {low:?}");
            assert!(steps.windows(2).all(|w| w[0].1 != w[1].1));
        }
    }

    #[test]
    fn a_wall_beside_the_eye_is_not_entered() {
        let mut r = Rig::new();
        r.ph.add_box(vec3(1.0, 2.0, 0.0), vec3(0.5, 2.0, 60.0), Quat::IDENTITY, Surface::Stone);
        r.p.pos.x = 0.17;
        r.c.snap(r.p.pos, 0.0);
        for _ in 0..300 {
            r.step(1.0, None, |i| (i.mv, i.sprint.held) = (vec2(-0.25, 1.0), true));
            assert!(r.shown.0.eye.x < 0.5 - 0.1, "{}", r.shown.0.eye);
        }
    }
}
