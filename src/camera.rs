//! Orbit camera with collision, framing hints, lock-on and shake.
//!
//! `yaw` and `pitch` are the only authority on direction: hints, lock-on and auto-align turn them, so the stick always matches
//! what is on screen. Distance, field of view and shoulder offset are separate values eased towards the framing of each situation.
//!
//! The eye hangs from her by an arm. Walls shorten the arm; things that stand alone in the open, such as columns, do not: the eye
//! goes around them. A fan of probes around the arm tells which is which and where there is room. The eye itself never passes through
//! anything: it slides along what it meets, and cuts to her only when it has lost sight of her for a moment.
use crate::{
    player::{HEIGHT, Player},
    types::*,
    world::{CameraHint, World, physics::Physics},
};
use std::f32::consts::{PI, TAU};

mod handheld;
pub use handheld::{Gait, Handheld};

/// Kept free around the eye; larger than the corner of the near plane.
const EYE_RADIUS: f32 = 0.22;
/// A little more for the point it hangs from, or an arm along a wall would touch it all the time.
const PIVOT_RADIUS: f32 = 0.28;
/// What the eye leaves between that and whatever it slides along.
const SKIN: f32 = 0.01;
const PITCH: (f32, f32) = (-1.25, 0.95);
/// Resting pitch: slightly from above.
const REST_PITCH: f32 = -0.17;
const BASE_FOV: f32 = 0.9;
/// While she pulls at the hook.
const HAUL_ARM: f32 = 4.0;
const HAUL_FOV: f32 = 0.64;
/// Height of the point she orbits around, above the feet.
const PIVOT: f32 = 1.42;
/// Closer than this she does not fit in the picture.
const TIGHT: f32 = 1.9;
/// With no room at all: how far the eye rises, how much it looks down at most, and how much wider it sees.
const OVER_HEAD: f32 = 0.8;
const LOOK_DOWN: f32 = 1.0;
/// Fastest turn down to her, in rad/s.
const DIP_TURN: f32 = 1.0;
const WIDER: f32 = 0.16;
/// Seconds without looking around before the camera helps.
const PATIENCE: f32 = 0.9;
/// The same for whoever falls.
const URGENT: f32 = 0.3;
/// Shoulder offset while she aims.
const SHOULDER: f32 = 0.55;
/// Fastest turn behind a run, in rad/s. The stick is relative to the view, so running sideways draws
/// a circle: at this rate its radius is 8 m.
const TURN: f32 = 0.65;
/// How quickly the camera gathers speed when it turns by itself, in rad/s2, and with a locked target.
const PUSH: f32 = 7.0;
const LOCK_PUSH: f32 = 11.0;
const LOCK_TURN: f32 = 2.5;
const ARM_PUSH: f32 = 14.0;
/// Without a fight it leans gently.
const LEAN_PUSH: f32 = 3.0;
const ARM_TURN: f32 = 2.8;
/// How far the arm may lean aside, and the length it is content with.
const LEANS: [f32; 5] = [0.0, 0.25, -0.25, 0.5, -0.5];
const ENOUGH: f32 = 2.6;
/// Yaw offsets of the probes; the middle one is the arm itself.
const FAN: [f32; 11] = [-1.7, -1.2, -0.8, -0.5, -0.25, 0.0, 0.25, 0.5, 0.8, 1.2, 1.7];
const ARM: usize = FAN.len() / 2;
/// Seconds it looks ahead.
const SOON: f32 = 0.2;
/// The same when it looks for a place in a fight, which takes longer to reach.
const FORESIGHT: f32 = 0.45;
/// Seconds that something may hide her before the camera cuts to the front of it.
const VEIL: f32 = 0.5;
/// The same when the eye is stuck this far from its place.
const STRAY: f32 = 3.0;
/// Places around her for a fight, off the line to the target.
const SIDES: [f32; 12] = [-1.75, -1.4, -1.15, -0.85, -0.5, -0.12, 0.12, 0.5, 0.85, 1.15, 1.4, 1.75];
/// From above when no place on her level will do.
const HIGH: f32 = -0.75;
/// Half of the picture, with a margin: across on a 16:9 screen, and up.
const HALF: Vec2 = vec2(0.56, 0.4);
/// The narrowest screen, and what stays free at its sides.
const WIDE: f32 = 16.0 / 9.0;
const MARGIN: f32 = 0.14;
/// Radius of a flame and its bowl.
const FIRE: f32 = 0.85;

/// What the current situation asks for.
#[derive(Clone, Copy, Debug)]
struct Framing {
    dist: f32,
    fov: f32,
    shoulder: f32,
    height: f32,
    /// Direction to turn to, with its speed in rad/s.
    yaw: Option<(f32, f32)>,
    pitch: Option<(f32, f32)>,
}

pub struct CameraRig {
    pub yaw: f32,
    pub pitch: f32,
    pub cam: Camera,
    pub sensitivity: f32,
    pub invert_y: bool,
    /// Smoothed body position; `None` until the first update or after a cut.
    focus: Option<Vec3>,
    ahead: Vec3,
    dist: f32,
    /// Length of the arm that the walls allow.
    room: Spring,
    /// 0..1: how little that is.
    tight: Spring,
    /// With no room: how far the eye rises, and how much further down than `pitch` it looks, to see her from above.
    lift: Spring,
    dip: Spring,
    /// Free length in the direction of every probe.
    fan: [f32; FAN.len()],
    /// Yaw and pitch of the arm relative to the view, and their speed: it leans aside to where there is room, and in a fight to
    /// wherever both fit in the picture.
    swing: Vec2,
    whirl: Vec2,
    /// The side it leans to, and seconds since anything has changed around her.
    lean: f32,
    calm: f32,
    /// Her position and the direction of the arm a frame ago, and how fast both really change.
    was: Option<(Vec3, f32)>,
    drift: Vec3,
    sweep: f32,
    /// Seconds that she has been hidden.
    veil: f32,
    /// Where the eye is without the shaking, and how far that is from its place while something holds it back. `None` after a cut.
    seat: Option<(Vec3, Vec3)>,
    fov: f32,
    shoulder: f32,
    height: f32,
    /// Speed of the turns that nobody asked for by hand: yaw and pitch.
    spin: Vec2,
    /// With a locked target: direction to it, and where around her the eye stands, off that direction.
    line: Option<f32>,
    side: Vec2,
    /// How far down it may look before the target leaves the picture.
    floor: f32,
    still: f32,
    /// The player has chosen the direction since she stands.
    chosen: bool,
    trauma: f32,
    kick: f32,
    time: f32,
    last: MoveState,
    /// What the picture adds to `cam`, which stays steady for everything that aims or steers.
    hand: Handheld,
}

/// Critically damped and never past its goal.
#[derive(Clone, Copy, Debug)]
struct Spring {
    at: f32,
    speed: f32,
}
impl Spring {
    fn follow(&mut self, dt: f32, goal: f32, pace: f32) {
        let (gap, fade) = (self.at - goal, (-pace * dt).exp());
        let n = self.speed + pace * gap;
        *self = Self { at: goal + (gap + n * dt) * fade, speed: (self.speed - pace * n * dt) * fade };
        if (self.at - goal) * gap < 0.0 {
            *self = Self { at: goal, speed: 0.0 }
        }
    }
    /// The same for a goal that swings to and fro.
    fn follow_freely(&mut self, dt: f32, goal: f32, pace: f32) {
        let (gap, fade) = (self.at - goal, (-pace * dt).exp());
        let n = self.speed + pace * gap;
        *self = Self { at: goal + (gap + n * dt) * fade, speed: (self.speed - pace * n * dt) * fade };
    }
}
fn ease(dt: f32, seconds: f32) -> f32 {
    1.0 - (-dt / seconds).exp()
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn flat(v: Vec3) -> Vec3 {
    vec3(v.x, 0.0, v.z)
}
fn view(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
}
fn inside(h: &CameraHint, p: Vec3) -> bool {
    p.cmpge(h.min).all() && p.cmple(h.max).all()
}

impl CameraRig {
    pub fn new(yaw: f32) -> Self {
        Self {
            yaw,
            pitch: REST_PITCH,
            cam: Camera::default(),
            sensitivity: 1.0,
            invert_y: false,
            focus: None,
            ahead: Vec3::ZERO,
            dist: 4.2,
            room: Spring { at: 4.2, speed: 0.0 },
            tight: Spring { at: 0.0, speed: 0.0 },
            lift: Spring { at: 0.0, speed: 0.0 },
            dip: Spring { at: 0.0, speed: 0.0 },
            fan: [4.2; FAN.len()],
            swing: Vec2::ZERO,
            whirl: Vec2::ZERO,
            lean: 0.0,
            calm: 0.0,
            was: None,
            drift: Vec3::ZERO,
            sweep: 0.0,
            veil: 0.0,
            seat: None,
            fov: BASE_FOV,
            shoulder: 0.0,
            height: PIVOT,
            spin: Vec2::ZERO,
            line: None,
            side: vec2(0.12, REST_PITCH),
            floor: PITCH.0,
            still: 10.0,
            chosen: false,
            trauma: 0.0,
            kick: 0.0,
            time: 0.0,
            last: MoveState::Ground,
            hand: Handheld::default(),
        }
    }
    /// Cut behind the player, without easing.
    pub fn snap(&mut self, pos: Vec3, yaw: f32) {
        self.hand.cut();
        *self = Self { sensitivity: self.sensitivity, invert_y: self.invert_y, hand: self.hand.clone(), ..Self::new(yaw) };
        self.cam.target = pos + Vec3::Y * PIVOT;
        self.cam.eye = self.cam.target - view(yaw, self.pitch) * self.dist;
    }
    /// Call it after `update` for the movements of the camera in somebody's hands. `late`: seconds by which the picture is behind the
    /// last step of the simulation. `wanted`: 0..1.
    pub fn carry(&mut self, dt: f32, p: &Player, gait: Gait, late: f32, wanted: f32, ph: &Physics) {
        self.hand.update(dt, p, gait, late, self.yaw, wanted);
        self.hand.place(dt, &self.cam, ph)
    }
    /// The camera of the picture and its roll. `cam` is the one to aim with.
    pub fn picture(&self) -> (Camera, f32) {
        self.hand.picture(&self.cam)
    }
    /// Adds trauma, 0..1; the visible shake grows with its square.
    pub fn shake(&mut self, amount: f32) {
        if amount.is_finite() {
            self.trauma = (self.trauma + amount.max(0.0)).min(1.0)
        }
    }

    pub fn update(&mut self, dt: f32, i: &Input, player: &Player, lock: Option<Vec3>, w: &World, ph: &Physics) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.time += dt;
        let body = player.body();
        if !body.is_finite() {
            return;
        }
        let lock = lock.filter(|l| l.is_finite());
        self.look(dt, i, lock.is_some());
        self.chosen = flat(player.vel).length() < 1.5 && (self.chosen || self.still == 0.0);
        // Over to the lounger with her, while her feet wait beside it.
        let body = player.lounging().map_or(body, |(at, _, over)| body.lerp(at, over));
        let mut f = self.framing(player, w);
        let o = Obstacles { ph, fire: w.fire_near((body + self.cam.eye) * 0.5).map(|f| f + Vec3::Y * 0.2) };
        match lock {
            Some(t) => self.frame_target(dt, &mut f, player, t, &o),
            None => {
                (self.line, self.floor) = (None, PITCH.0);
                // Settled, or two places that both look better from the other one would draw it to and fro.
                self.calm = if self.still == 0.0 || self.veil > 0.0 || self.drift.length() > 0.3 { 0.0 } else { self.calm + dt };
                if self.calm < PATIENCE {
                    self.lean = self.best_lean()
                }
                self.turn_arm(dt, vec2(self.lean, 0.0) - self.swing, LEAN_PUSH)
            }
        }
        self.steer(dt, &f, lock.is_some());
        // Whoever falls into the void leaves the frame; the view stays at the edge.
        if player.state != MoveState::Dead || player.on_ground() || self.focus.is_none() {
            self.follow(dt, player, body)
        }
        self.dist += (f.dist - self.dist) * ease(dt, if f.dist < self.dist { 0.16 } else { 0.35 });
        self.shoulder += (f.shoulder - self.shoulder) * ease(dt, 0.14);
        self.height += (f.height - self.height) * ease(dt, 0.16);
        if player.state == MoveState::Dodge && self.last != MoveState::Dodge {
            self.kick = 1.0
        }
        self.last = player.state;
        self.kick *= (-dt * 4.5).exp();
        self.fov += (f.fov - self.fov) * ease(dt, 0.18);
        self.place(dt, body, player.lift, &o);
        self.trauma = (self.trauma - dt * 1.4).max(0.0);
        if !(self.cam.eye.is_finite() && self.cam.target.is_finite() && self.yaw.is_finite() && self.pitch.is_finite()) {
            self.snap(body, player.yaw)
        }
    }

    fn facing(&self) -> Vec3 {
        view(self.yaw, (self.pitch - self.dip.at).max(PITCH.0))
    }

    fn look(&mut self, dt: f32, i: &Input, locked: bool) {
        let l = if i.look.is_finite() { i.look } else { Vec2::ZERO };
        self.still = if l.length() > 1e-4 { 0.0 } else { self.still + dt };
        if self.still == 0.0 && !locked {
            self.spin *= 1.0 - ease(dt, 0.05)
        }
        // While locked on, the target owns the framing; looking around only nudges it.
        let l = if locked { l * 0.25 } else { l };
        self.yaw = wrap(self.yaw - l.x);
        self.pitch = (self.pitch + if self.invert_y { -l.y } else { l.y }).clamp(PITCH.0, PITCH.1);
    }

    fn framing(&self, p: &Player, w: &World) -> Framing {
        use MoveState::*;
        let speed = flat(p.vel).length();
        let run = ((p.anim.speed - 3.0) / 2.2).clamp(0.0, 1.0);
        let sprint = if p.agility.sprinting { ((p.anim.speed - crate::player::RUN) * 0.5).clamp(0.0, 1.0) } else { 0.0 };
        let mut f = Framing {
            dist: 4.0 + 0.35 * run + 0.23 * sprint,
            fov: BASE_FOV + 0.06 * run + 0.055 * sprint,
            shoulder: 0.0,
            height: if p.crouching { 1.0 } else { PIVOT },
            yaw: None,
            pitch: None,
        };
        let relaxed = self.still > PATIENCE;
        match p.state {
            Swim => {
                f.height = 1.12;
                f.dist = 3.35;
                f.fov = BASE_FOV + 0.11;
                if relaxed {
                    if speed > 1.0 {
                        f.yaw = Some(self.behind(p.vel, TURN));
                    }
                    f.pitch = Some((if p.air < 1.0 { -0.03 } else { -0.21 }, 0.8));
                }
            }
            GrappleSwing | PoleSwing => {
                (f.dist, f.fov) = (6.4, BASE_FOV + 0.12);
                if relaxed && speed > 3.0 && p.state == GrappleSwing {
                    // Along the rope's swing, whichever way she looks, or the view would sway with it.
                    f.yaw = Some(self.behind(p.vel * p.vel.dot(yaw_dir(self.yaw)).signum(), 0.9))
                }
            }
            LedgeHang | LedgeShimmy | LedgeSlip | WallClimb | LedgeClimb => {
                f.dist = 4.6;
                // Turning over a lip puts the wall between the old eye and
                // her hands. Arc out over the drop with her, until manual look.
                if let Some(yaw) = p.descent_yaw {
                    f.yaw = Some((yaw, 3.7));
                    f.pitch = Some((-0.40, 1.2));
                    f.fov = BASE_FOV + 0.15;
                } else if relaxed {
                    f.yaw = Some((p.yaw, 1.3));
                    f.pitch = Some((-0.02, 0.5))
                }
            }
            Push => {
                f.dist = 4.8;
                if relaxed {
                    f.yaw = Some((p.yaw, 0.8))
                }
            }
            Dead => f.dist = 5.0,
            // Leave both the windup and the opponent in frame when a lunge changes direction.
            Guard | Melee | AirKick | Haul => {
                f.dist = 4.5 + 1.4 * p.crowd;
                f.height = PIVOT + 0.3 * p.crowd;
                f.fov = BASE_FOV + 0.08;
                // A little from above she and those behind her can be told apart.
                if relaxed && p.crowd > 0.3 { f.pitch = Some((0.30, 0.6)) }
            }
            Ground | Land if p.crowd > 0.05 && p.anim.aim.is_none() => {
                f.dist += (1.4 * p.crowd).min(6.0 - f.dist).max(0.0);
                f.height += 0.3 * p.crowd;
                f.fov = BASE_FOV + 0.08 * p.crowd;
                if relaxed && p.crowd > 0.3 { f.pitch = Some((0.30, 0.6)) }
            }
            Cover => {
                f.dist = 3.5;
                f.fov = BASE_FOV + 0.05;
                f.height = if p.crouching { 1.22 } else { PIVOT };
            }
            Lounge => {
                let (_, yaw, over) = p.lounging().unwrap_or_default();
                f.height = PIVOT + (0.86 - PIVOT) * over;
                f.dist = 3.3;
                if let Some(bed) = p.resting() {
                    // Close to her face: from the foot of the bed while she lies on her back, from the pillows when she looks that way,
                    // and from the other side while she sleeps facing it.
                    f.height = PIVOT + (0.98 - PIVOT) * over;
                    f.dist = 2.5 - 0.25 * bed.asleep;
                    // What she could do next stands on the right of her.
                    f.shoulder = 0.30 * over * (1.0 - bed.asleep);
                    f.fov = BASE_FOV - 0.06 * over;
                    let round = if bed.asleep > 0.0 { -1.05 } else if bed.front { 2.0 } else { 0.85 };
                    if self.still > URGENT {
                        f.yaw = Some((yaw + PI + round * bed.side * over, 1.1));
                        f.pitch = Some((-0.42, 0.8));
                    }
                } else if self.still > URGENT {
                    // From the side she came from, a little ahead of her.
                    f.yaw = Some((yaw + PI + 0.62 * p.anim.shimmy, 0.9));
                    f.pitch = Some((-0.27, 0.6));
                }
            }
            Slide => {
                f.height = 0.82;
                f.dist = 4.65;
                f.fov = BASE_FOV + 0.10;
            }
            // Running towards the camera is left alone, or it would spin around.
            _ if relaxed && speed > 1.5 => {
                f.yaw = Some(self.behind(p.vel, TURN));
                if p.on_ground() {
                    // Down a flight of steps the eye would hit the treads behind her, and nobody would see where it leads.
                    let rise = p.grade().dot(yaw_dir(self.yaw));
                    let slope = if rise < 0.0 { (rise * 0.55).max(-0.38) } else { (rise * 0.12).min(0.08) };
                    f.pitch = Some((REST_PITCH + slope, 0.35 + slope.abs() * 1.5))
                }
            }
            _ => {}
        }
        // From below the bar, so the one she leaves behind never crosses the picture in front of her.
        if p.state == PoleSwing && relaxed {
            f.pitch = Some((0.16, 1.2))
        }
        if p.state == Fall && p.vel.y < -9.0 && self.still > URGENT {
            f.pitch = Some((-0.55, 0.9))
        }
        if let Some(h) = w.camera_hints.iter().find(|h| inside(h, p.pos)) {
            f.dist = if h.dist > 0.1 { h.dist } else { f.dist };
            f.fov = if h.fov > 0.1 { h.fov } else { f.fov };
            let d = h.dir.normalize_or_zero();
            if self.still > PATIENCE * 1.6 && d != Vec3::ZERO {
                if flat(d).length() > 0.1 {
                    f.yaw = Some((dir_yaw(d), 1.6))
                }
                f.pitch = Some((d.y.asin().clamp(PITCH.0, PITCH.1), 1.0));
            }
        }
        if p.anim.aim.is_some() && p.state != Melee {
            (f.dist, f.fov, f.shoulder, f.height, f.yaw, f.pitch) = (2.1, 0.74, SHOULDER, 1.5, None, None);
            // Out of a corner the view comes from the open side.
            if let Some(open) = p.cover_side() && open.dot(yaw_dir(self.yaw).cross(Vec3::Y)) < -0.3 {
                f.shoulder = -SHOULDER
            }
        } else if relaxed
            && (speed > 1.5 || !self.chosen && self.room.at < 0.6)
            && let Some((turn, need)) = self.better_view()
        {
            f.yaw = Some((self.yaw + turn, need * TURN * 1.5))
        }
        f
    }
    /// Turns behind the direction of travel, more slowly the more it opposes the view.
    fn behind(&self, vel: Vec3, rate: f32) -> (f32, f32) {
        let yaw = dir_yaw(vel);
        let away = wrap(yaw - self.yaw).abs();
        (yaw, if away > 2.6 { 0.0 } else { rate * (away.sin() * 1.4).clamp(0.0, 1.0) })
    }
    /// Free length of the arm if it leaned that far from the view.
    fn room_at(&self, lean: f32) -> f32 {
        let a = lean - self.swing.x;
        let k = FAN.partition_point(|f| *f < a).clamp(1, FAN.len() - 1);
        let t = (a - FAN[k - 1]) / (FAN[k] - FAN[k - 1]);
        self.fan[k - 1] + (self.fan[k] - self.fan[k - 1]) * t.clamp(0.0, 1.0)
    }
    /// With a wall right behind her, where leaning aside is no help: the turn to the nearest direction with a decent view, and 0..1
    /// how much it matters.
    fn better_view(&self) -> Option<(f32, f32)> {
        let home = self.room_at(self.lean);
        let need = 1.0 - home / TIGHT;
        // The nearest one wins, not the most open one far away.
        let score = |k: usize| self.fan[k].min(3.0) - (self.swing.x + FAN[k]).abs();
        let best = (0..FAN.len()).filter(|k| (self.swing.x + FAN[*k]).abs() < 1.3).max_by(|a, b| score(*a).total_cmp(&score(*b)))?;
        (need > 0.0 && score(best) > home + 0.3).then(|| (self.swing.x + FAN[best], need.sqrt()))
    }
    /// Without a target the arm hangs straight behind the view. Where that leaves no room it leans aside, so the view can stay.
    fn best_lean(&self) -> f32 {
        let enough = if self.veil > 0.0 { self.dist * 0.95 } else { ENOUGH };
        // A little to both sides as well, so it sets out before the arm gets there.
        let room = |a: f32| self.room_at(a - 0.12).min(self.room_at(a)).min(self.room_at(a + 0.12));
        let score = |a: f32| (room(a) / enough).min(1.0) - 0.8 * a.abs() - 0.25 * (a - self.swing.x).abs() + if a == self.lean { 0.2 } else { 0.0 };
        LEANS.into_iter().max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(0.0)
    }
    /// The less room there is, the more it hurries.
    fn turn_arm(&mut self, dt: f32, gap: Vec2, push: f32) {
        let hurry = 1.0 + 1.5 * self.tight.at.max(self.veil / VEIL);
        let rate = Vec2::splat(ARM_TURN * hurry);
        let want = (gap * 4.0 * hurry).clamp(-rate, rate);
        self.whirl += (want - self.whirl).clamp_length_max(push * hurry * hurry * dt);
        self.swing += self.whirl * dt
    }

    /// Stands a little to the side of the line from her to the target, further round or higher when a wall is behind her, and looks
    /// between the two.
    fn frame_target(&mut self, dt: f32, f: &mut Framing, p: &Player, t: Vec3, o: &Obstacles) {
        let from = p.body() + Vec3::Y * f.height;
        let d = t - from;
        let far = flat(d).length();
        // Next to her every direction shows both, so the view rests instead of turning with each step.
        let slack = 1.2 * (1.0 - far / 4.5).max(0.0);
        let arm = vec2(self.yaw, self.pitch) + self.swing;
        let line = self.line.unwrap_or(arm.x);
        let gap = wrap(dir_yaw(d) - line);
        let line = wrap(line + gap - gap.clamp(-slack, slack));
        self.line = Some(line);

        // Whatever is high up is big too, and needs more room.
        let big = 0.6 + 0.5 * d.y.max(0.0);
        let dist = (3.9 + (far * 0.13).min(2.2)).max(d.y.abs() * 1.3 - far * 0.4).min(6.6);
        let step = (flat(self.drift) * FORESIGHT).clamp_length_max(2.4);
        let soon = from + step.normalize_or_zero() * o.reach(from, step, step.length());
        // The line will have turned until then.
        let bend = wrap(dir_yaw(t - soon) - dir_yaw(d));
        let bend = bend - bend.clamp(-slack, slack);
        // How far apart both appear from an arm in that direction, and the size of the target.
        let spread = |a: Vec2, dist: f32| {
            let to = t - (from - view(a.x, a.y) * dist);
            (wrap(dir_yaw(to) - a.x), big.atan2(to.length()))
        };
        let (old, here) = (self.side, wrap(arm.x - line));
        let mut best = (old, f32::MAX);
        for pitch in [REST_PITCH, HIGH] {
            // Only a tight corner is worth the look from above.
            if pitch == HIGH && best.1 < 1.2 && old.y != HIGH {
                break;
            }
            let rooms = SIDES.map(|x| {
                (x, o.reach(from, -view(line + x, pitch), dist).min(o.reach(soon, -view(line + bend + x, pitch), dist)))
            });
            for (x, room) in rooms {
                let a = vec2(x, pitch);
                let blind = o.ph.ray(from - view(line + x, pitch) * room, t - from, 1.5).is_some();
                let (apart, size) = spread(vec2(line + x, pitch), room.max(TIGHT).min(dist));
                // What the arm sweeps over on its way there counts as well.
                let way = rooms.iter().filter(|(s, _)| *s > here.min(x) && *s < here.max(x)).fold(room, |w, r| w.min(r.1));
                let cost = 1.5 * (1.0 - room / dist) + 2.5 * (1.0 - room / TIGHT).max(0.0) + 0.6 * (1.0 - way / TIGHT).max(0.0)
                    + 0.45 * x.abs() + 0.3 * (a - old).length() + 3.0 * (apart.abs() + size - 2.0 * HALF.x).max(0.0)
                    + if blind { 0.4 } else { 0.0 } + if pitch == HIGH { 0.6 } else { 0.0 } + if a == old { 0.0 } else { 0.3 };
                if cost < best.1 {
                    best = (a, cost)
                }
            }
        }
        self.side = best.0;
        let goal = vec2(line + self.side.x, self.side.y);
        // Slides off a wall that the arm touches.
        let slip = (self.fan[ARM + 1] - self.fan[ARM - 1]) / dist * (1.0 - self.fan[ARM] / dist).max(0.0);
        self.turn_arm(dt, vec2(wrap(goal.x - arm.x) + 0.3 * slip.clamp(-1.0, 1.0), goal.y - arm.y), ARM_PUSH);

        // The target in the middle; once she or the target would leave the picture, both share it.
        let (apart, size) = spread(goal, self.room.at.max(TIGHT));
        let half = ((self.cam.fov_y * 0.5).tan() * WIDE).atan() - MARGIN;
        let turn = apart.signum() * apart.abs().min((apart.abs() - half + size).max(0.3)).min(half);
        f.yaw = Some((goal.x + turn, LOCK_TURN * (1.0 + 0.3 * self.tight.at)));
        let eye = self.cam.eye;
        let rise = |q: Vec3| (q.y - eye.y).atan2(flat(q - eye).length());
        // In a tight corner the view dips to her by itself.
        let (up, low) = (rise(t), rise(from - Vec3::Y * 0.3).max(rise(t) + size - 0.9 * self.cam.fov_y));
        let low = low + (up - low).max(0.0) * self.tight.at;
        self.floor = up + size - HALF.y;
        let pitch = (-0.13f32).max(up + size - HALF.y).min(up + 0.2).min(low + 0.3).clamp(-0.9, 0.6);
        f.pitch = Some((pitch, 2.5));
        let across = 2.0 * ((apart.abs() * 0.5 + MARGIN).min(1.2).tan() / WIDE).atan();
        (f.dist, f.shoulder, f.fov) = (dist, 0.0, (BASE_FOV - 0.02).max(up + size - low + 0.15).max(across).min(1.15));
        if p.state == MoveState::Haul {
            // A tug of war: closer to her back and through a longer lens, so what she pulls at stands right in front of her.
            let (up, low) = (rise(t) + (1.1 - 0.05 * far).max(0.6).atan2(far), rise(from - Vec3::Y * 0.95));
            f.dist = dist.min(HAUL_ARM);
            f.fov = (up - low + 0.24).max(across).clamp(HAUL_FOV, BASE_FOV + 0.1);
            // The bar of the boss covers the top of the picture.
            f.pitch = Some((((up + low) * 0.5 + 0.06).clamp(-0.5, 0.45), 2.5));
        }
    }

    /// Starts and stops softly: proportional near the goal, and limited in speed and in how fast it gathers speed.
    fn steer(&mut self, dt: f32, f: &Framing, locked: bool) {
        let push = if locked { LOCK_PUSH } else { PUSH } * dt;
        let turn = |speed: f32, goal: Option<(f32, f32)>| {
            let want = goal.map_or(0.0, |(gap, rate)| (gap * 3.2).clamp(-rate, rate));
            speed + (want - speed).clamp(-push, push)
        };
        self.spin = vec2(
            turn(self.spin.x, f.yaw.map(|(yaw, rate)| (wrap(yaw - self.yaw), rate))),
            turn(self.spin.y, f.pitch.map(|(pitch, rate)| (pitch - self.pitch, rate))),
        );
        let before = vec2(self.yaw, self.pitch);
        self.yaw = wrap(self.yaw + self.spin.x * dt);
        self.pitch = (self.pitch + self.spin.y * dt).clamp(PITCH.0, PITCH.1);
        if locked {
            // The arm keeps its own direction, as long as she stays in the picture. She is below it while the eye is above her.
            let free = HALF.x + 0.5 * self.tight.at;
            let arm = self.swing - vec2(wrap(self.yaw - before.x), self.pitch - before.y);
            self.swing = vec2(arm.x.clamp(-free, free), arm.y);
        }
    }

    fn follow(&mut self, dt: f32, p: &Player, body: Vec3) {
        // Up a flight of steps she is followed along its slope.
        let body = body + Vec3::Y * p.lift;
        let mut focus = self.focus.filter(|f| f.distance(body) < 7.0).unwrap_or(body);
        let gap = body - focus;
        // Small jumps barely move the horizon; long falls are followed closely.
        // Uphill at a sprint the steps in front of her would otherwise reach the pivot.
        let calm = if p.on_ground() { 0.11 / (1.0 + 1.2 * p.grade().dot(flat(p.vel).normalize_or_zero()).max(0.0)) } else { 0.2 / (1.0 + (gap.y.abs() * 1.6).powi(2)) };
        focus += flat(gap) * ease(dt, 0.055) + Vec3::Y * gap.y * ease(dt, calm.max(0.03));
        // Limits how far behind it can be at any speed.
        let late = flat(body - focus);
        focus += late - late.clamp_length_max(0.6);
        focus.y = focus.y.clamp(body.y - 1.1, body.y + 1.1);
        self.focus = Some(focus);
        let want = if p.anim.aim.is_some() && p.state != MoveState::Melee { Vec3::ZERO } else { (flat(p.vel) * 0.13).clamp_length_max(0.9) };
        self.ahead += (want - self.ahead) * ease(dt, 0.45);
    }

    /// `lift`: how far above `body` she is drawn.
    fn place(&mut self, dt: f32, body: Vec3, lift: f32, o: &Obstacles) {
        let d = view(self.yaw, self.pitch);
        let right = flat(d).normalize_or(Vec3::Z).cross(Vec3::Y);
        // The capsule axis is always free; anything added to it is checked, so the pivot never enters a wall.
        let (body, lift) = if self.last == MoveState::Dead { (self.focus.unwrap_or(body), 0.0) } else { (body, lift) };
        let safe = body + Vec3::Y * (self.height + lift).min(HEIGHT - 0.1);
        let wish = self.focus.unwrap_or(body) + Vec3::Y * self.height + right * self.shoulder + self.ahead;
        let pivot = safe + (wish - safe).normalize_or_zero() * o.slide(safe, wish - safe, PIVOT_RADIUS, wish.distance(safe));
        let (arm, len) = (-view(self.yaw + self.swing.x, self.pitch + self.swing.y), self.dist);
        let (now, goal) = self.probe(dt, safe, pivot, arm, len, o);
        let pace = if goal < self.room.at { 15.0 } else if self.room.at < TIGHT { 11.0 } else { 4.5 };
        self.room.follow(dt, goal, pace);

        // Pressed against her back it rises, looks down as far as it takes to see her, and sees wider.
        self.tight.follow(dt, ((TIGHT - self.room.at.min(goal)) / (TIGHT - 0.5)).clamp(0.0, 1.0), 10.0);
        let hand = 1.0 - (self.shoulder / SHOULDER).clamp(0.0, 1.0);
        let up = OVER_HEAD * self.tight.at.max((1.0 - self.room.at / 0.8) * 1.6).clamp(0.0, 1.0) * (0.3 + 0.7 * hand);
        self.lift.follow(dt, o.reach(pivot, Vec3::Y, up), 12.0);
        let want = pivot + arm * self.room.at + Vec3::Y * self.lift.at;
        let (eye, lag) = match self.seat.filter(|(eye, _)| self.veil < VEIL && eye.distance(want) < STRAY) {
            // Once it is free again it catches up softly.
            Some((eye, lag)) => {
                let eye = o.glide(eye, want + lag * (-10.0 * dt).exp());
                (eye, eye - want)
            }
            None => {
                self.room = Spring { at: self.room.at.min(now), speed: 0.0 };
                let eye = pivot + arm * self.room.at;
                (eye + Vec3::Y * o.reach(eye, Vec3::Y, self.lift.at), Vec3::ZERO)
            }
        };
        self.veil = if o.open(pivot, eye) || o.open(safe, eye) { 0.0 } else { self.veil + dt };
        self.seat = Some((eye, lag));
        let room = self.room.at;
        let low = (body.y + lift + 1.3 - eye.y).atan2(flat(eye - body).length()) + self.cam.fov_y * 0.5 - 0.1;
        // Unless the player wants to see what is above, or aims: then the direction is hers alone.
        let most = LOOK_DOWN * (1.0 - (self.pitch / PITCH.1).max(0.0)) * hand;
        let low = low.max(self.floor);
        let turn = (((self.pitch - low).clamp(0.0, most) - self.dip.at) * 6.0).clamp(-DIP_TURN, DIP_TURN);
        self.dip.speed += (turn - self.dip.speed).clamp(-PUSH * dt, PUSH * dt);
        self.dip.at += self.dip.speed * dt;
        let d = self.facing();

        let s = self.trauma * self.trauma;
        let wave = |f: f32, p: f32| (self.time * f + p).sin() * 0.6 + (self.time * f * 1.7 + p * 2.3).sin() * 0.4;
        let shake = (right * wave(37.0, 0.0) + Vec3::Y * wave(43.0, 1.3)) * s;
        self.cam.eye = eye + shake * 0.07;
        self.cam.target = eye + d * (2.0 + room) - shake * 0.16;
        self.cam.fov_y = (self.fov + self.kick * 0.13 + WIDER * self.tight.at).clamp(0.4, 1.5);
    }

    /// How long the arm can be right now, and what it should ease to.
    fn probe(&mut self, dt: f32, head: Vec3, pivot: Vec3, arm: Vec3, len: f32, o: &Obstacles) -> (f32, f32) {
        if dt > 0.0 {
            let now = (head, dir_yaw(arm));
            let was = self.was.replace(now).unwrap_or(now);
            self.drift += (((now.0 - was.0) / dt).clamp_length_max(9.0) - self.drift) * ease(dt, 0.05);
            self.sweep += ((wrap(now.1 - was.1) / dt).clamp(-3.0, 3.0) - self.sweep) * ease(dt, 0.05)
        }
        // Looks ahead to where she and the arm are about to be, so it meets nothing by surprise.
        let step = self.drift * SOON;
        let soon = pivot + step.normalize_or_zero() * o.slide(pivot, step, PIVOT_RADIUS, step.length());
        let fan = FAN.map(|a| Quat::from_rotation_y(a + self.sweep * SOON) * arm);
        self.fan = fan.map(|d| o.reach(soon, d, len));
        let hit = self.fan;
        let clear = |k: usize| hit[k] > len * if k == ARM { 0.95 } else { 0.8 };
        // Whatever leaves the view open on both sides stands alone. Seen from there, the eye is not behind a wall either.
        let around = |k: usize| {
            let (p, end) = (soon + fan[k] * hit[k], soon + fan[ARM] * len);
            clear(ARM) || o.ph.ray(p, end - p, p.distance(end)).is_none()
        };
        let ajar = |step: isize| (1..=ARM).map(|k| ARM.wrapping_add_signed(step * k as isize)).find(|k| clear(*k)).is_some_and(around);
        // Leaning a little is enough to get past it.
        let lean = if self.line.is_some() { 0.0 } else { self.swing.x };
        let near = |k: usize| clear(k) && (lean + FAN[k]).abs() < 0.6;
        let alone = (clear(ARM) || (0..FAN.len()).any(near)) && ajar(-1) && ajar(1);

        let now = o.reach(pivot, arm, len);
        self.fan[ARM] = hit[ARM].min(now);
        // Something beside her may cut the arm while its end still sees her, and what stands alone may hide her for a moment. Then
        // the arm stays as it is. It must not grow, or it would touch something, fall back and start again.
        let (long, here) = (self.room.at.min(len), pivot + arm * self.room.at.min(len));
        let bear = || o.free(here) && (alone || o.open(head, here));
        let limit = if now < len * 0.95 && now < long && bear() { long } else { now };
        let mut goal = limit;
        if !alone {
            // The probes beside the arm tell of a wall as well, so it comes closer gradually, but not closer than needed.
            for (k, weight) in [(ARM - 2, 0.22), (ARM - 1, 0.37), (ARM + 1, 0.37), (ARM + 2, 0.22)] {
                goal = goal.min((limit + (hit[k] - limit) * weight).max(TIGHT))
            }
            goal = goal.min(limit + (hit[ARM] - limit) * 0.9)
        }
        (now, goal)
    }
}

/// What the eye has to stay out of: everything solid, and flames, which have no collision.
struct Obstacles<'a> {
    ph: &'a Physics,
    fire: Option<Vec3>,
}
impl Obstacles<'_> {
    /// Free distance along `dir` for the eye, up to `max`.
    fn reach(&self, from: Vec3, dir: Vec3, max: f32) -> f32 {
        let max = self.fire.map_or(max, |fire| {
            let (off, dir) = (from - fire, dir.normalize_or_zero());
            let radius = FIRE.min(off.length() - 0.05);
            let (along, hit) = (off.dot(dir), off.dot(dir).powi(2) - off.length_squared() + radius * radius);
            if along < 0.0 && hit > 0.0 { max.min(-along - hit.sqrt()) } else { max }
        });
        self.slide(from, dir, EYE_RADIUS, max)
    }
    /// The same for any solid ball. Falls back to thinner probes when it starts next to a wall.
    fn slide(&self, from: Vec3, dir: Vec3, radius: f32, max: f32) -> f32 {
        if max < 1e-3 {
            return 0.0;
        }
        for r in [radius, 0.1] {
            match self.ph.sphere_cast(from, dir, r, max) {
                None => return max,
                Some(h) if h.t > 1e-3 => return h.t,
                _ => {}
            }
        }
        self.ph.ray(from, dir, max).map_or(max, |h| (h.t - 0.1).max(0.0))
    }
    /// The same for a small movement of the eye from where it is.
    fn margin(&self, eye: Vec3, dir: Vec3, max: f32) -> f32 {
        self.ph.sphere_cast(eye, dir, EYE_RADIUS * 0.7, max).map_or(max, |h| h.t)
    }
    /// Moves the eye towards its place and along whatever it touches on the way.
    fn glide(&self, from: Vec3, to: Vec3) -> Vec3 {
        let out = self.fire.map_or(Vec3::ZERO, |f| (to - f).normalize_or(Vec3::Y) * (FIRE - f.distance(to)).max(0.0));
        let (mut at, mut to) = (from, to + out);
        for _ in 0..4 {
            let (dir, len) = ((to - at).normalize_or_zero(), at.distance(to));
            let Some(h) = self.ph.sphere_cast(at, dir, EYE_RADIUS * 0.8, len) else { return to };
            // Always stops at the same distance, or it would tremble where it leans on something.
            let back = SKIN / (-dir.dot(h.normal)).max(0.05);
            at += if h.t > 0.0 { dir * (h.t - back).max(0.0) } else { h.normal * SKIN };
            to -= h.normal * (to - at).dot(h.normal).min(0.0);
        }
        at
    }
    /// Whether nothing is between two points.
    fn open(&self, from: Vec3, to: Vec3) -> bool {
        self.ph.sphere_cast(from, to - from, 0.1, from.distance(to)).is_none()
    }
    fn free(&self, eye: Vec3) -> bool {
        self.fire.is_none_or(|f| f.distance(eye) > FIRE) && self.ph.sphere_cast(eye, Vec3::Y, EYE_RADIUS * 0.8, 1e-3).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::RUN, world::physics::Surface};
    const DT: f32 = 1.0 / 60.0;
    struct Rig {
        w: World,
        ph: Physics,
        p: Player,
        c: CameraRig,
    }
    impl Rig {
        fn new(boxes: &[(Vec3, Vec3)]) -> Self {
            let mut ph = Physics::new();
            ph.add_box(vec3(0.0, -0.5, 0.0), vec3(60.0, 0.5, 60.0), Quat::IDENTITY, Surface::Stone);
            for (min, max) in boxes {
                ph.add_box((*min + *max) * 0.5, (*max - *min) * 0.5, Quat::IDENTITY, Surface::Stone);
            }
            Self { w: World::default(), ph, p: Player::new(Vec3::ZERO, 0.0), c: CameraRig::new(0.0) }
        }
        fn step(&mut self, mv: Vec2, look: Vec2, lock: Option<Vec3>) {
            let i = Input { mv, look, ..Default::default() };
            self.p.update(DT, &i, self.c.yaw, None, &mut self.w, &mut self.ph, &mut vec![]);
            self.c.update(DT, &i, &self.p, lock, &self.w, &self.ph);
            let k = &self.c.cam;
            assert!(k.eye.is_finite() && k.target.is_finite() && k.fov_y.is_finite() && k.eye.distance(k.target) > 0.5);
        }
        fn dir(&self) -> Vec3 {
            (self.c.cam.target - self.c.cam.eye).normalize()
        }
        /// Distance from the eye to the nearest surface is positive in every direction that matters.
        fn eye_is_free(&self) -> bool {
            let (eye, head) = (self.c.cam.eye, self.p.body() + Vec3::Y * PIVOT);
            self.ph.ray(head, eye - head, eye.distance(head)).is_none() && self.ph.sphere_cast(eye, Vec3::Y, 0.09, 0.01).is_none()
        }
    }

    #[test]
    fn sits_behind_and_above() {
        let mut r = Rig::new(&[]);
        for _ in 0..60 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.c.cam.eye.z < -3.5 && r.c.cam.eye.y > 1.6 && r.dir().z > 0.95, "{:?}", r.c.cam);
        for _ in 0..30 {
            r.step(Vec2::ZERO, vec2(0.02, 0.0), None)
        }
        assert!(r.dir().x < -0.5, "looking right turns the view right (-X when facing +Z)");
        let p = r.c.pitch;
        r.step(Vec2::ZERO, vec2(0.0, 0.1), None);
        assert!(r.c.pitch > p);
        r.c.invert_y = true;
        r.step(Vec2::ZERO, vec2(0.0, 0.1), None);
        assert!((r.c.pitch - p).abs() < 1e-5);
        for _ in 0..200 {
            r.step(Vec2::ZERO, vec2(0.0, -0.1), None)
        }
        assert!(r.c.pitch <= PITCH.1 && r.c.pitch >= PITCH.0);
    }
    #[test]
    fn stays_at_the_edge_when_she_dies_in_the_void() {
        let mut r = Rig::new(&[]);
        r.p.pos.z = 58.0;
        r.c.snap(r.p.pos, 0.0);
        for _ in 0..90 {
            r.step(Vec2::Y, Vec2::ZERO, None)
        }
        assert!(!r.p.on_ground() && r.p.pos.y < -1.0);
        r.p.hurt(2.0, Vec3::ZERO, &mut vec![]);
        let eye = r.c.cam.eye;
        for _ in 0..240 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.p.state == MoveState::Dead && r.p.pos.y < -20.0, "{:?} {}", r.p.state, r.p.pos);
        assert!(r.c.cam.eye.distance(eye) < 4.0, "followed her down: {eye} to {}", r.c.cam.eye);
        r.p.respawn(Vec3::ZERO, 0.0);
        r.c.snap(Vec3::ZERO, 0.0);
        r.step(Vec2::ZERO, Vec2::ZERO, None);
        assert!(r.c.cam.eye.distance(Vec3::Y * PIVOT) < 5.0 && r.dir().z > 0.9, "{:?}", r.c.cam);
    }
    #[test]
    fn bars_do_not_cross_in_front_of_her_between_leaps() {
        let mut r = Rig::new(&[]);
        let bars = [6.0, 9.2, 12.4].map(|z| vec3(0.0, 3.1, z));
        r.w.poles = bars.iter().map(|b| crate::world::Pole { a: *b - Vec3::X * 2.0, b: *b + Vec3::X * 2.0 }).collect();
        r.p.pos.z = 2.0;
        r.c.snap(r.p.pos, 0.0);
        let mut worst = f32::MAX;
        let mut swings = 0;
        for k in 0..900 {
            let on = r.p.state == MoveState::PoleSwing;
            swings = swings.max(bars.iter().filter(|b| on && b.z < r.p.pos.z + 0.8).count());
            let leap = on && k % 60 == 0 || r.p.on_ground() && r.p.pos.z > 4.0 && r.p.pos.z < 5.0;
            let i = Input { mv: Vec2::Y, jump: Btn { pressed: leap, held: leap, released: false }, ..Default::default() };
            r.p.update(DT, &i, r.c.yaw, None, &mut r.w, &mut r.ph, &mut vec![]);
            r.c.update(DT, &i, &r.p, None, &r.w, &r.ph);
            if r.p.on_ground() && swings == 3 {
                break;
            }
            let (eye, chest) = (r.c.cam.eye, r.p.body() + Vec3::Y * 1.1);
            // The last leap really goes over the bar.
            if swings == 0 || swings == 3 && !on {
                continue;
            }
            for b in bars.iter().filter(|b| eye.z < b.z - 0.5 && b.z < chest.z - 0.3) {
                worst = worst.min((b.y - eye.lerp(chest, (b.z - eye.z) / (chest.z - eye.z)).y).abs());
            }
        }
        assert!(swings == 3 && worst > 0.2, "{swings} bars, one passed {worst} m from the line of sight");
    }
    #[test]
    fn slips_past_a_column_behind_her() {
        let mut r = Rig::new(&[(vec3(-0.3, 0.0, -1.2), vec3(0.3, 4.0, -0.6))]);
        for _ in 0..90 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        let near = r.c.cam.eye.distance(r.p.body() + Vec3::Y * PIVOT);
        assert!(near > 2.0 && wrap(r.c.yaw).abs() < 1.3, "{near} m away, yaw {}", r.c.yaw);
        // It settles instead of swinging back and forth, and a wall all around leaves it alone.
        let yaw = r.c.yaw;
        for _ in 0..60 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(wrap(r.c.yaw - yaw).abs() < 0.02);
        let mut r = Rig::new(&[(vec3(-9.0, 0.0, -1.2), vec3(9.0, 4.0, -0.7))]);
        for _ in 0..30 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        let yaw = r.c.yaw;
        for _ in 0..60 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(wrap(r.c.yaw - yaw).abs() < 0.02 && r.eye_is_free());
    }
    #[test]
    fn looks_over_her_head_when_there_is_no_room() {
        // A niche barely wider than she is.
        let wall = |a: Vec3, b: Vec3| (a, b);
        let mut r = Rig::new(&[
            wall(vec3(-2.0, 0.0, -0.9), vec3(2.0, 5.0, -0.4)),
            wall(vec3(-1.0, 0.0, -0.4), vec3(-0.4, 5.0, 2.0)),
            wall(vec3(0.4, 0.0, -0.4), vec3(1.0, 5.0, 2.0)),
        ]);
        for _ in 0..60 {
            r.step(Vec2::ZERO, Vec2::ZERO, None);
            assert!(r.eye_is_free());
        }
        assert!(r.c.cam.eye.y > HEIGHT + 0.1, "inside her head: {}", r.c.cam.eye);
        let chest = crate::game::project(&r.c.cam, 16.0 / 9.0, r.p.chest()).unwrap();
        assert!((0.0..720.0).contains(&chest.y), "out of the picture at {chest}");
    }
    #[test]
    fn waits_a_moment_when_she_slips_around_a_corner() {
        // The block starts right beside her and is as long as the way she runs.
        let mut r = Rig::new(&[(vec3(0.5, 0.0, 0.0), vec3(9.0, 5.0, 3.0))]);
        r.p.pos = vec3(-1.5, 0.0, 3.6);
        r.c.snap(r.p.pos, 0.0);
        let (mut hidden, mut longest) = (0, 0);
        for k in 0..90 {
            r.step(Vec2::X, if k % 20 == 0 { vec2(0.001, 0.0) } else { Vec2::ZERO }, None);
            assert!(r.ph.sphere_cast(r.c.cam.eye, Vec3::Y, 0.09, 0.01).is_none(), "inside the block at {k}");
            hidden = if r.eye_is_free() { 0 } else { hidden + 1 };
            longest = longest.max(hidden);
        }
        assert!((longest as f32) * DT < VEIL + 0.1 && r.eye_is_free(), "hidden for {longest} frames");
    }
    #[test]
    fn running_sideways_is_a_wide_curve() {
        let mut r = Rig::new(&[]);
        for _ in 0..90 {
            r.step(Vec2::X, Vec2::ZERO, None)
        }
        let yaw = r.c.yaw;
        for _ in 0..60 {
            r.step(Vec2::X, Vec2::ZERO, None)
        }
        let turned = wrap(r.c.yaw - yaw).abs();
        assert!((0.3..0.8).contains(&turned), "{turned} rad in a second");
    }
    #[test]
    fn aligns_behind_when_running_but_not_against_the_view() {
        let mut r = Rig::new(&[]);
        let start = r.c.yaw;
        for _ in 0..240 {
            r.step(vec2(0.7, 0.7), Vec2::ZERO, None)
        }
        assert!(wrap(r.c.yaw - start).abs() > 0.4, "did not follow");
        let mut r = Rig::new(&[]);
        for _ in 0..120 {
            r.step(vec2(0.0, -1.0), Vec2::ZERO, None)
        }
        assert!(wrap(r.c.yaw).abs() < 0.05, "spun around while running towards the camera: {}", r.c.yaw);
        // Looking by hand always wins.
        let mut r = Rig::new(&[]);
        for k in 0..90 {
            r.step(vec2(1.0, 0.0), if k % 30 == 0 { vec2(0.001, 0.0) } else { Vec2::ZERO }, None)
        }
        assert!(wrap(r.c.yaw).abs() < 0.05);
    }
    #[test]
    fn follow_is_smooth_through_jumps_and_stops() {
        let mut r = Rig::new(&[]);
        for _ in 0..60 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        let (mut last, mut v) = (r.c.cam.eye, Vec3::ZERO);
        for k in 0..300 {
            let mut i = Input { mv: if k < 200 { Vec2::Y } else { Vec2::ZERO }, ..Default::default() };
            if k == 100 {
                i.jump = Btn { held: true, pressed: true, released: false }
            } else {
                i.jump.held = k > 100 && k < 130
            }
            r.p.update(DT, &i, r.c.yaw, None, &mut r.w, &mut r.ph, &mut vec![]);
            r.c.update(DT, &i, &r.p, None, &r.w, &r.ph);
            let now = (r.c.cam.eye - last) / DT;
            assert!((now - v).length() < 1.6, "jerk of {} at {k}", (now - v).length());
            assert!(now.length() < RUN * 1.5);
            (last, v) = (r.c.cam.eye, now);
        }
    }
    #[test]
    fn never_inside_walls() {
        // A room with pillars, walked in every direction while the view spins.
        let pillars: Vec<_> = (0..5)
            .flat_map(|x| {
                (0..5).map(move |z| {
                    let c = vec3(x as f32 * 2.2 - 4.4, 0.0, z as f32 * 2.2 - 3.3);
                    (c - vec3(0.3, 0.0, 0.3), c + vec3(0.3, 4.0, 0.3))
                })
            })
            .collect();
        let walls = [
            (vec3(-7.0, 0.0, -6.0), vec3(-6.0, 4.0, 6.0)),
            (vec3(6.0, 0.0, -6.0), vec3(7.0, 4.0, 6.0)),
            (vec3(-7.0, 0.0, -7.0), vec3(7.0, 4.0, -6.0)),
            (vec3(-7.0, 0.0, 6.0), vec3(7.0, 4.0, 7.0)),
            (vec3(-7.0, 3.2, -7.0), vec3(7.0, 4.2, 7.0)),
        ];
        let mut r = Rig::new(&[pillars, walls.to_vec()].concat());
        r.p.respawn(vec3(1.0, 0.0, 0.4), 0.0);
        let mut hidden = 0.0;
        for k in 0..3000 {
            let t = k as f32 * DT;
            r.step(vec2((t * 0.7).sin(), (t * 0.43).cos()), vec2(0.03 * (t * 0.9).sin(), 0.012 * (t * 1.7).cos()), None);
            let clear = r.ph.sphere_cast(r.c.cam.eye, Vec3::Y, 0.09, 0.01).is_none();
            hidden = if r.eye_is_free() { 0.0 } else { hidden + DT };
            assert!(clear && hidden < VEIL + 0.1, "inside a wall at {k}: eye {} player {}", r.c.cam.eye, r.p.pos);
        }
    }
    #[test]
    fn rests_and_keeps_the_view_wherever_she_stands() {
        // Pillars, a low beam and walls, at every distance from her.
        let mut r = Rig::new(&[
            (vec3(-6.0, 0.0, -6.5), vec3(6.0, 5.0, -6.0)),
            (vec3(-6.5, 0.0, -6.0), vec3(-6.0, 5.0, 6.0)),
            (vec3(-3.0, 0.0, -3.0), vec3(-2.4, 5.0, -2.4)),
            (vec3(1.0, 2.2, -4.0), vec3(1.6, 3.0, 4.0)),
            (vec3(3.0, 0.0, -1.0), vec3(3.3, 1.7, 5.0)),
        ]);
        for k in 0..9 * 9 * 8 {
            let at = vec3((k % 9) as f32 * 1.33 - 5.5, 0.0, (k / 9 % 9) as f32 * 1.33 - 5.5);
            if r.ph.sphere_cast(at + Vec3::Y * 0.9, Vec3::Y, 0.34, 0.5).is_some() {
                continue;
            }
            let yaw = (k / 81) as f32 * TAU / 8.0;
            r.p.respawn(at, yaw);
            r.c.snap(at, yaw);
            let mut path = 0.0;
            for n in 0..260 {
                let (eye, look) = (r.c.cam.eye, if n == 0 { vec2(1e-3, 0.0) } else { Vec2::ZERO });
                r.step(Vec2::ZERO, look, None);
                path += if n > 220 { eye.distance(r.c.cam.eye) } else { 0.0 }
            }
            assert!(path < 0.02 && wrap(r.c.yaw - yaw).abs() < 0.01, "at {at} looking {yaw}: moves {path} m, view {}", r.c.yaw);
        }
    }
    #[test]
    fn follows_over_an_edge_without_a_jump() {
        for height in [2.5, 4.0] {
            let mut r = Rig::new(&[(vec3(-9.0, 0.0, -9.0), vec3(9.0, height, 0.0))]);
            r.p.pos = vec3(0.0, height, -4.0);
            r.c.snap(r.p.pos, 0.0);
            let mut last = None;
            for k in 0..150 {
                r.step(Vec2::Y, Vec2::ZERO, None);
                let arm = r.c.cam.eye - r.p.body();
                let step = arm.distance(last.replace(arm).unwrap_or(arm));
                assert!(step < 0.3, "jumps by {step} at {k}");
            }
            assert!(r.p.pos.y < 0.1);
        }
    }
    #[test]
    fn a_wall_at_her_back_leaves_the_aim_alone() {
        // Backwards through a doorway and against the wall behind it.
        let mut r = Rig::new(&[
            (vec3(-9.0, 0.0, -7.0), vec3(9.0, 5.0, -6.0)),
            (vec3(-9.0, 0.0, -2.5), vec3(-0.8, 5.0, -2.0)),
            (vec3(0.8, 0.0, -2.5), vec3(9.0, 5.0, -2.0)),
            (vec3(-0.8, 2.4, -2.5), vec3(0.8, 5.0, -2.0)),
        ]);
        let mut last = None;
        for k in 0..400 {
            let i = Input { mv: if k > 40 { Vec2::NEG_Y } else { Vec2::ZERO }, ..Default::default() };
            r.p.update(DT, &i, r.c.yaw, Some(vec3(0.0, 1.4, 30.0)), &mut r.w, &mut r.ph, &mut vec![]);
            r.c.update(DT, &i, &r.p, None, &r.w, &r.ph);
            assert!(k < 40 || (r.c.facing().y - REST_PITCH.sin()).abs() < 0.03, "looks along {} at {k}", r.c.facing());
            let arm = r.c.cam.eye - r.p.body();
            let step = arm.distance(last.replace(arm).unwrap_or(arm));
            assert!(step < 0.25, "jumps by {step} at {k}");
        }
        assert!(r.p.pos.z < -5.0, "{}", r.p.pos);
    }
    #[test]
    fn a_swing_or_a_fall_does_not_fight_the_hand() {
        let mut r = Rig::new(&[]);
        // Seen from the side, both halves of a swing ask for the same turn.
        (r.p.state, r.c.yaw) = (MoveState::GrappleSwing, 1.2);
        let mut turn = |v: f32| {
            r.p.vel = Vec3::Z * v;
            r.c.framing(&r.p, &r.w).yaw.map(|(yaw, _)| yaw)
        };
        assert!(turn(5.0).is_some() && turn(5.0) == turn(-5.0));
        (r.p.state, r.p.vel) = (MoveState::Fall, Vec3::NEG_Y * 15.0);
        assert!(r.c.framing(&r.p, &r.w).pitch.is_some());
        r.c.still = 0.0;
        assert!(r.c.framing(&r.p, &r.w).pitch.is_none());
    }
    #[test]
    fn a_wall_behind_brings_it_closer_and_back_without_popping_out() {
        let mut r = Rig::new(&[(vec3(-9.0, 0.0, -2.5), vec3(9.0, 5.0, -2.0))]);
        for _ in 0..120 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.c.cam.eye.z > -2.0 && r.c.cam.eye.z < -1.4);
        let mut room = r.c.room.at;
        for _ in 0..200 {
            r.step(Vec2::Y, Vec2::ZERO, None);
            assert!(r.c.room.at - room < 0.2, "popped out by {}", r.c.room.at - room);
            room = r.c.room.at
        }
        assert!(room > 3.9);
    }
    #[test]
    fn a_column_passes_by_without_a_jump() {
        let mut r = Rig::new(&[(vec3(-0.25, 0.0, 2.0), vec3(0.25, 5.0, 2.5))]);
        r.p.pos = vec3(-4.0, 0.0, 4.5);
        r.c.snap(r.p.pos, 0.0);
        let mut last = None;
        for k in 0..150 {
            // Looking around a little keeps the camera from turning by itself.
            r.step(Vec2::NEG_X, if k % 20 == 0 { vec2(0.001, 0.0) } else { Vec2::ZERO }, None);
            let arm = r.c.cam.eye - r.p.pos;
            let step = arm.distance(last.replace(arm).unwrap_or(arm));
            assert!(step < 0.3 && arm.length() > 3.0, "jumps by {step} to {arm} at {k}");
        }
        assert!(r.p.pos.x > 3.0, "{}", r.p.pos);
    }
    #[test]
    fn stays_out_of_flames() {
        let r = Rig::new(&[]);
        let o = Obstacles { ph: &r.ph, fire: Some(vec3(0.0, 1.5, 0.0)) };
        let reach = o.reach(vec3(0.0, 1.5, 3.0), Vec3::NEG_Z, 5.0);
        assert!((reach - 3.0 + FIRE).abs() < 1e-3 && !o.free(vec3(0.3, 1.5, 0.3)) && o.free(vec3(0.0, 1.5, 1.0)));
        assert_eq!(o.reach(vec3(1.0, 1.5, 3.0), Vec3::NEG_Z, 5.0), 5.0, "past it");
        // Whoever stands at the fire gets out of it.
        assert!(o.reach(vec3(0.0, 1.5, 0.5), Vec3::Z, 4.0) == 4.0);
    }
    #[test]
    fn lock_frames_both() {
        let wall = (vec3(-9.0, 0.0, -1.2), vec3(9.0, 5.0, -0.7));
        // Beside her, ahead with a wall at her back, right next to her, far above and far below.
        for (t, walls) in [
            (vec3(6.0, 1.2, -5.0), &[][..]),
            (vec3(0.5, 1.2, 7.0), &[wall]),
            (vec3(0.8, 1.0, 0.6), &[]),
            (vec3(1.0, 6.0, 9.0), &[]),
            (vec3(2.0, -3.0, 6.0), &[]),
        ] {
            let mut r = Rig::new(walls);
            for _ in 0..150 {
                r.step(Vec2::ZERO, Vec2::ZERO, Some(t));
                assert!(r.eye_is_free() && r.c.spin.length() < 5.5);
            }
            let c = r.c.cam;
            for p in [t, r.p.chest(), r.p.pos + Vec3::Y * 0.5] {
                let q = crate::game::project(&c, 16.0 / 9.0, p).unwrap();
                assert!((40.0..1240.0).contains(&q.x) && (20.0..715.0).contains(&q.y), "{t}: {p} at {q}");
            }
        }
    }
    #[test]
    fn hints_shake_and_cuts() {
        let mut r = Rig::new(&[]);
        r.w.camera_hints.push(CameraHint { min: Vec3::splat(-2.0), max: Vec3::splat(2.0), dir: vec3(1.0, -0.4, 0.0), dist: 8.0, fov: 0.7 });
        for _ in 0..300 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.dir().x > 0.85 && (r.c.dist - 8.0).abs() < 0.1 && (r.c.cam.fov_y - 0.7).abs() < 0.02);
        let calm = r.c.cam.eye;
        r.c.shake(5.0);
        r.c.shake(f32::NAN);
        r.step(Vec2::ZERO, Vec2::ZERO, None);
        assert!(r.c.trauma <= 1.0 && r.c.cam.eye.distance(calm) < 0.15);
        for _ in 0..90 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.c.trauma == 0.0 && r.c.cam.eye.distance(calm) < 0.01);
        r.p.respawn(vec3(30.0, 0.0, 30.0), 2.0);
        r.c.snap(r.p.pos, 2.0);
        r.step(Vec2::ZERO, Vec2::ZERO, None);
        assert!(r.c.cam.eye.distance(r.p.pos) < 6.0 && r.dir().dot(yaw_dir(2.0)) > 0.9);
        // Broken input leaves a valid camera.
        let i = Input { look: Vec2::NAN, ..Default::default() };
        r.c.update(f32::NAN, &i, &r.p, Some(Vec3::NAN), &r.w, &r.ph);
        r.c.update(DT, &i, &r.p, Some(Vec3::NAN), &r.w, &r.ph);
        assert!(r.c.cam.eye.is_finite() && r.c.yaw.is_finite());
    }
}

/// Plays the whole adventure through the real game and measures what the player gets to see:
///
///     cargo test --lib camera_tour -- --ignored --nocapture
///
/// `TOUR=7` plays only from that checkpoint to the next one. `TOUR_RHYTHM=70` changes how often she dodges, so every fight takes
/// another course. `TOUR_SHOTS=dir,from,to,every` also saves pictures of those frames.
#[cfg(test)]
mod tour {
    use super::*;
    use crate::{
        audio::Audio,
        game::{Game, STEP, project},
        gpu::Gpu,
        input::TouchView,
        player::RUN,
        render::{Quality, Renderer},
        ui::Screen,
        world::{
            level::build::{Area, Leg, Mat, Move},
            physics::Surface,
        },
    };
    use MoveState::*;
    const SIZE: (u32, u32) = (640, 360);
    const PRESS: Btn = Btn { held: true, pressed: true, released: false };

    /// What the camera did during a stretch of the game. Turns asked for by hand do not count.
    #[derive(Default)]
    struct Report {
        /// Metres between the lens and her body.
        near: Vec<f32>,
        /// Turning speed of the view in rad/s and its change per second.
        turn: Vec<f32>,
        jolt: Vec<f32>,
        /// Speed of the lens relative to her, in m/s.
        slide: Vec<f32>,
        hidden: u32,
        inside: u32,
        locked: u32,
        /// Kaia or the locked target outside the picture.
        lost: u32,
        /// Frames worth a look, with what happened.
        notes: Vec<(u32, &'static str)>,
    }
    impl Report {
        fn print(&self, name: &str) {
            let n = self.near.len().max(1);
            let share = |k: u32, of: usize| k as f32 * 100.0 / of.max(1) as f32;
            let below = |v: &[f32], x: f32| share(v.iter().filter(|d| **d < x).count() as u32, n);
            let (close, faded) = (below(&self.near, 1.3), below(&self.near, FADES));
            let at = |v: &[f32], q: f32| {
                let mut v = v.to_vec();
                v.sort_by(f32::total_cmp);
                v.get((v.len() as f32 * q) as usize).copied().unwrap_or(0.0)
            };
            println!(
                "{name:12} {n:6} frames | metres 1% {:.2} 50% {:.2} | close {close:4.1}% faded {faded:4.1}% hidden {:4.1}% inside {:4.1}% | \
                 turn 99% {:.2} top {:.2} jolt 99% {:5.1} top {:5.1} | slide 99% {:4.1} top {:5.1} | locked {:4.1}%, lost {:4.1}%",
                at(&self.near, 0.01), at(&self.near, 0.5), share(self.hidden, n), share(self.inside, n),
                at(&self.turn, 0.99), at(&self.turn, 0.99999), at(&self.jolt, 0.99), at(&self.jolt, 0.99999),
                at(&self.slide, 0.99), at(&self.slide, 0.99999), share(self.locked, n), share(self.lost, self.locked as usize),
            );
            let mut notes = self.notes.clone();
            notes.sort_by_key(|n| n.1);
            for c in notes.chunk_by(|a, b| a.1 == b.1 && b.0 - a.0 < 20).filter(|_| std::env::var_os("TOUR_NOTES").is_some()) {
                println!("    {:6} {} for {} frames", c[0].0, c[0].1, c.len());
            }
        }
        fn add(&mut self, o: &Self) {
            for (a, b) in [(&mut self.near, &o.near), (&mut self.turn, &o.turn), (&mut self.jolt, &o.jolt), (&mut self.slide, &o.slide)] {
                a.extend(b)
            }
            self.hidden += o.hidden;
            self.inside += o.inside;
            self.locked += o.locked;
            self.lost += o.lost;
        }
    }
    /// The renderer dissolves her from here on.
    const FADES: f32 = 0.95;

    struct Tour {
        gpu: Gpu,
        r: Renderer,
        g: Game,
        audio: Audio,
        /// Everything that can be seen and stands still, foliage aside.
        seen: Physics,
        faces: Vec<[Vec3; 3]>,
        route: Vec<Leg>,
        shots: Option<(String, [u32; 3])>,
        n: u32,
        hold: u32,
        /// Frames between two dodges.
        rhythm: u32,
        /// Eye relative to her, direction of the view and its turning speed in the last frame.
        last: Option<(Vec3, Vec3, Vec3)>,
        walk: Report,
        fight: Report,
    }

    /// Whether the front of a triangle is on the way from `o` to `o + d`; nobody sees the back.
    fn stops([a, b, c]: [Vec3; 3], o: Vec3, d: Vec3) -> bool {
        let (u, v) = (b - a, c - a);
        let (p, s) = (d.cross(v), o - a);
        let (det, q) = (u.dot(p), s.cross(u));
        let (x, y, t) = (s.dot(p), d.dot(q), v.dot(q));
        det > 1e-9 && x >= 0.0 && y >= 0.0 && x + y <= det && t > 0.0 && t < det
    }

    impl Tour {
        fn new() -> Option<Self> {
            let gpu = Gpu::new(None, SIZE).ok()?;
            let mut r = Renderer::new(&gpu, Quality::Medium);
            let g = Game::new(&gpu, &mut r, crate::chapter::tested());
            let level = crate::world::level::build(Default::default());
            let (mut seen, mut faces) = (Physics::new(), vec![]);
            let airy = [Mat::Leaf, Mat::Vine, Mat::Banner, Mat::Grass, Mat::Fall, Mat::Streak, Mat::Shaft, Mat::Mist];
            // The shell is only drawn from outside.
            let near = level.chunks.iter().filter(|c| !matches!(c.area, Area::Shell | Area::Vista));
            for (_, b) in near.flat_map(|c| &c.model).filter(|(m, _)| !airy.contains(m)) {
                let verts: Vec<Vec3> = b.verts.iter().map(|v| v.pos.into()).collect();
                seen.add_mesh(&verts, &b.idx, Surface::Stone);
                faces.extend(b.idx.chunks_exact(3).map(|t| [verts[t[0] as usize], verts[t[1] as usize], verts[t[2] as usize]]));
            }
            let shots = std::env::var("TOUR_SHOTS").ok().map(|s| {
                let (dir, n) = s.split_once(',').expect("dir,from,to,every");
                let n: Vec<_> = n.split(',').map(|n| n.parse().expect("a number")).collect();
                (dir.to_owned(), [n[0], n[1], n[2]])
            });
            Some(Self {
                gpu,
                r,
                g,
                audio: Audio::new(None),
                seen,
                faces,
                route: level.route,
                shots,
                n: 0,
                hold: 0,
                rhythm: std::env::var("TOUR_RHYTHM").map_or(80, |r| r.parse().expect("a number")),
                last: None,
                walk: Report::default(),
                fight: Report::default(),
            })
        }

        fn frame(&mut self, mut i: Input) {
            if self.hold > 0 {
                self.hold -= 1;
                i.jump.held = true
            }
            self.g.player.hp = 1.0;
            let fighting = self.g.enemies.in_combat();
            self.g.update(STEP + 1e-6, &i, &mut self.audio);
            self.measure(i.look, fighting);
            if let Some((dir, [from, to, every])) = &self.shots
                && (*from..*to).contains(&self.n)
                && self.n % every == 0
            {
                let tex = self.gpu.offscreen();
                let f = self.g.frame(SIZE, &TouchView::default(), Device::KeyboardMouse);
                self.r.render(&self.gpu, &tex.create_view(&Default::default()), &f);
                self.gpu.save_png(&tex, &std::path::Path::new(dir).join(format!("{:06}.png", self.n))).expect("a writable folder");
            }
            self.n += 1;
        }

        fn measure(&mut self, by_hand: Vec2, fighting: bool) {
            let (g, r) = (&self.g, if fighting { &mut self.fight } else { &mut self.walk });
            let (c, body) = (&g.cam.cam, g.player.body());
            let mut note = |what| r.notes.push((self.n, what));
            let axis = body + Vec3::Y * (c.eye.y - body.y).clamp(0.2, 1.5);
            let near = c.eye.distance(axis);
            if near < FADES {
                note("faded")
            }
            let blocked = |p: Vec3| {
                let (d, len) = (p - c.eye, p.distance(c.eye));
                g.ph.ray(c.eye, d, len).is_some() || self.seen.ray(c.eye, d, len).is_some() && self.faces.iter().any(|f| stops(*f, c.eye, d))
            };
            if [0.8, 1.15, 1.5].into_iter().filter(|h| blocked(body + Vec3::Y * *h)).count() > 1 {
                r.hidden += 1;
                note("hidden")
            }
            // The near plane cuts holes into whatever it touches.
            let right = (c.target - c.eye).normalize().cross(Vec3::Y);
            let lens = [-0.1, 0.0, 0.1].map(|x| (c.target - c.eye).normalize() * 0.12 + right * x);
            let near_face = self.seen.sphere_cast(c.eye, Vec3::Y, 0.16, 0.001).is_some();
            let burns = g.world.fire_near(c.eye).is_some_and(|f| f.distance(c.eye) < 0.6);
            let cut = || near_face && self.faces.iter().any(|f| lens.iter().any(|d| stops(*f, c.eye, *d)));
            if burns || g.ph.sphere_cast(c.eye, Vec3::Y, 0.1, 0.001).is_some() || cut() {
                r.inside += 1;
                note("inside")
            }
            if let Some(t) = g.combat.locked.and_then(|id| g.enemies.targets().into_iter().find(|t| t.id == id)) {
                r.locked += 1;
                let on_screen = |p: Vec3| {
                    let q = project(c, 16.0 / 9.0, p).map_or(Vec2::NEG_ONE, |q| q / vec2(1280.0, 720.0));
                    q.cmpgt(Vec2::splat(0.02)).all() && q.cmplt(Vec2::splat(0.98)).all()
                };
                if !on_screen(t.pos) || !on_screen(body + Vec3::Y * 1.2) {
                    r.lost += 1;
                    note("lost")
                }
            }
            // Without the shaking, which is meant to be felt.
            let (eye, dir) = (c.eye - body, g.cam.facing());
            let mut turn = Vec3::ZERO;
            // Cuts are not movements.
            if let Some((eye0, dir0, turn0)) = self.last.filter(|l| l.0.distance(eye) < 3.0) {
                let right = dir0.cross(Vec3::Y).normalize_or(Vec3::X);
                let asked = right * by_hand.x + right.cross(dir0) * by_hand.y;
                // With a target the camera only follows a part of it.
                let own = [1.0, 0.25].map(|part| (dir - dir0 - asked * part) / STEP);
                turn = if own[0].length() < own[1].length() { own[0] } else { own[1] };
                let jolt = (turn - turn0).length() / STEP;
                let slide = eye.distance(eye0) / STEP;
                if jolt > 40.0 {
                    note("jolt")
                }
                if slide > 9.0 {
                    note("slide")
                }
                r.near.push(near);
                r.turn.push(turn.length());
                r.jolt.push(jolt);
                r.slide.push(slide);
            }
            self.last = Some((eye, dir, turn));
        }

        /// One frame with the stick pushed towards `mv` as seen when looking along `look`; turns the view by hand when it is far off.
        fn go(&mut self, look: Vec3, mv: Vec2, set: impl FnOnce(&mut Input)) {
            let p = &self.g.player;
            let (cam, f) = (yaw_dir(self.g.cam.yaw), flat(look).normalize_or(yaw_dir(self.g.cam.yaw)));
            let world = f * mv.y + f.cross(Vec3::Y) * mv.x;
            let on_wall = matches!(p.state, LedgeHang | LedgeShimmy | WallClimb | LedgeSlip) && cam.dot(f).abs() > 0.5;
            let mv = if on_wall { mv * cam.dot(f).signum() } else { vec2(world.dot(cam.cross(Vec3::Y)), world.dot(cam)) };
            let off = wrap(dir_yaw(f) - self.g.cam.yaw);
            let look = if off.abs() > 0.6 && p.on_ground() && p.state != Push { vec2((-off * 0.05).clamp(-0.05, 0.05), 0.0) } else { Vec2::ZERO };
            let slip = if p.state == LedgeSlip { PRESS } else { Btn::default() };
            let mut i = Input { mv, look, interact: slip, ..Default::default() };
            set(&mut i);
            self.frame(i)
        }

        /// Shoots, strafes, retreats and dodges until nobody has been left for two seconds.
        fn fight(&mut self) {
            let (mut quiet, mut hot, start, home) = (0, false, self.n, self.g.player.pos);
            while quiet < 120 && self.n - start < 12000 {
                let (g, n) = (&self.g, self.n);
                let me = g.player.chest();
                let away = |t: &Target| t.pos.distance(me);
                let Some(t) = g.enemies.targets().into_iter().min_by(|a, b| away(a).total_cmp(&away(b))) else {
                    quiet += 1;
                    self.frame(Input::default());
                    continue;
                };
                quiet = 0;
                let d = t.pos - me;
                let off = wrap(dir_yaw(d) - g.cam.yaw);
                hot = g.combat.heat > if hot { 0.25 } else { 0.9 };
                let press = |on: bool| if on { PRESS } else { Btn::default() };
                let back = flat(-d).normalize_or(Vec3::Z);
                let cliff = g.ph.ray(g.player.pos + back * 2.5 + Vec3::Y, Vec3::NEG_Y, 3.0).is_none();
                let range = if cliff || d.length() > 11.0 { 0.9 } else if d.length() < 7.0 { -0.8 } else { 0.0 };
                // Nobody in sight: back to the middle of the room.
                let lost = g.ph.ray(me, d, d.length()).is_some() && flat(home - me).length() > 1.0;
                if lost {
                    self.go(home - me, Vec2::Y, |_| ());
                    continue;
                }
                let i = Input {
                    look: if g.combat.locked.is_none() { vec2((-off * 0.2).clamp(-0.12, 0.12), 0.0) } else { Vec2::ZERO },
                    mv: vec2(if (n / 170) % 2 == 0 { 0.9 } else { -0.9 }, range),
                    // Every few seconds the lock moves on to somebody else.
                    aim: Btn { held: n % 300 > 3, pressed: n % 300 == 4, released: false },
                    fire: Btn { held: !hot, pressed: !hot && n % 10 == 0, released: false },
                    dodge: press(n % self.rhythm == 45),
                    grapple: press(g.combat.prompt.is_some() && n % 20 == 0),
                    ..Default::default()
                };
                self.frame(i);
            }
        }

        /// Plays one leg and tells whether she made it.
        fn leg(&mut self, leg: Leg) -> bool {
            let to = leg.to;
            let ring = self.g.world.grapples.iter().any(|g| g.pos.distance(to) < 0.1);
            let limit = if leg.how == Move::Walk { (leg.from.distance(to) / RUN * 60.0) as u32 + 150 } else { 600 };
            let (mut pressed, mut n) = (false, 0);
            while n < limit {
                n += 1;
                let p = &self.g.player;
                let (pos, ground, state) = (p.pos, p.on_ground(), p.state);
                if self.g.enemies.in_combat() && ground {
                    self.fight();
                    n = 0;
                    continue;
                }
                let d = to - pos;
                let (near, dir, front) = (flat(d).length(), flat(d).normalize_or_zero(), yaw_dir(p.yaw));
                let hanging = matches!(state, LedgeHang | LedgeShimmy);
                let hands = pos + Vec3::Y * 1.95 + front * 0.34;
                let floor = |k: f32| self.g.ph.ray(pos + dir * k + Vec3::Y * 0.3, Vec3::NEG_Y, 0.8).is_some();
                let landed = ground && n > 5 && (d.y.abs() < 0.4 || pressed && state != Jump);
                let side = (to - hands).dot(front.cross(Vec3::Y));
                let (done, look, mv, act): (bool, Vec3, Vec2, Option<fn(&mut Input) -> &mut Btn>) = match leg.how {
                    Move::Walk | Move::Drop => {
                        let let_go = hanging.then_some((|i| &mut i.crouch) as fn(&mut Input) -> &mut Btn);
                        (near < 0.3 && ground && d.y.abs() < 0.6, d, vec2(0.0, if near < 1.0 { 0.45 } else { 1.0 }), let_go)
                    }
                    Move::Jump | Move::Grab => {
                        // Moving slabs: waits until one is there.
                        let there = (0..=6).any(|k| self.g.ph.ray(to + vec3(k as f32 * 0.2 - 0.6, 0.5, 0.0), Vec3::NEG_Y, 1.0).is_some());
                        let edge = there && (!floor(0.3) || d.y > 0.4);
                        let now = !pressed && ground && if leg.how == Move::Grab { near < 1.0 } else { edge };
                        let wait = leg.how == Move::Jump && !pressed && !there && !floor(0.5);
                        pressed |= now;
                        let done = if leg.how == Move::Grab { hanging && n > 3 } else { landed && near < 1.6 };
                        (done, d, if wait { Vec2::ZERO } else { Vec2::Y }, now.then_some(|i| &mut i.jump))
                    }
                    Move::Shimmy => {
                        let there = side.abs() < 0.1 || side.abs() < 0.4 && state == LedgeHang && n > 20;
                        (there || ground, front, vec2(side.signum(), 0.0), None)
                    }
                    Move::Hop => {
                        let now = hanging && !pressed;
                        pressed |= now;
                        let mv = match (to - hands).dot(front) {
                            back if back < -1.0 => Vec2::NEG_Y,
                            _ if side.abs() > 0.8 => vec2(side.signum(), 0.0),
                            _ => Vec2::Y,
                        };
                        (hanging && n > 1 && to.distance(hands) < 0.75 || ground, front, mv, now.then_some(|i| &mut i.jump))
                    }
                    Move::Mantle | Move::Vines => (ground && d.y.abs() < 0.3, if ground { d } else { front }, Vec2::Y, None),
                    Move::Swing if ring => {
                        let now = ground && !pressed;
                        pressed |= now;
                        let throw = !ground && p.vel.y < 1.5;
                        (state == GrappleSwing, d, Vec2::Y, if now { Some(|i| &mut i.jump) } else { throw.then_some(|i| &mut i.grapple) })
                    }
                    Move::Swing => {
                        let far = (pos - p.rope.unwrap_or(pos)).dot(dir) > 2.4 && p.vel.dot(dir) > 0.0;
                        (landed, d, Vec2::Y, (state == GrappleSwing && far).then_some(|i| &mut i.jump))
                    }
                    Move::Pole => {
                        let bar = self.g.world.poles.iter().any(|q| (q.a + q.b).distance(to * 2.0) < 1.0);
                        let now = !pressed && (state == PoleSwing || ground && !floor(0.3));
                        pressed |= now;
                        (if bar { state == PoleSwing && near < 1.2 } else { landed }, d, Vec2::Y, now.then_some(|i| &mut i.jump))
                    }
                    Move::Ride => {
                        let aboard = near < 1.0 && d.y.abs() > 0.4;
                        let push = if aboard { 0.0 } else if floor(1.0) { 0.5 } else if floor(1.5) { 1.0 } else { 0.0 };
                        (landed && near < 1.2, d, vec2(0.0, push), None)
                    }
                };
                if done {
                    return true;
                }
                let jump = pressed && self.hold == 0 && act.is_some();
                self.hold = if jump { 24 } else { self.hold };
                self.go(look, mv, |i| {
                    if let Some(b) = act {
                        *b(i) = PRESS
                    }
                });
                if state == Dead {
                    break;
                }
            }
            println!("    {:6} {:?} to {to:.1} went wrong at {:.1}", self.n, leg.how, self.g.player.pos);
            false
        }

        /// From one checkpoint to the next one.
        fn play(&mut self, from: u32) {
            self.g.ui.screen = Screen::Play;
            self.g.warp(from);
            self.last = None;
            (self.walk, self.fight) = Default::default();
            let away = |k: usize, p: Vec3| self.route[k].to.distance(p);
            let nearest = |p: Vec3| (0..self.route.len()).min_by(|a, b| away(*a, p).total_cmp(&away(*b, p))).unwrap_or(0);
            let at = |id: u32| self.g.world.checkpoints.iter().find(|c| c.id == id).map(|c| nearest(c.pos));
            let (a, b) = (at(from).unwrap_or(0), at(from + 1).unwrap_or(self.route.len()));
            let mut legs = self.route[a..b.max(a)].to_vec().into_iter();
            while let Some(leg) = legs.next() {
                if self.leg(leg) {
                    continue;
                }
                // Carries on from the next place where she can stand. That also takes her past the puzzle.
                let floor = |l: &Leg| self.g.ph.ray(l.to + Vec3::Y * 0.5, Vec3::NEG_Y, 1.0).is_some();
                let Some(l) = std::iter::once(leg).chain(legs.by_ref()).find(floor) else { break };
                self.g.player.respawn(l.to, dir_yaw(l.to - l.from));
                self.g.cam.snap(l.to, dir_yaw(l.to - l.from));
                self.last = None;
            }
        }
    }

    #[test]
    #[ignore = "takes minutes and only informs"]
    fn camera_tour() {
        let Some(mut t) = Tour::new() else { return eprintln!("no GPU: skipped") };
        let only = std::env::var("TOUR").ok().and_then(|v| v.parse::<u32>().ok());
        let (mut walk, mut fight) = (Report::default(), Report::default());
        for id in (0..t.g.world.checkpoints.len() as u32).filter(|id| only.is_none_or(|o| o == *id)) {
            t.play(id);
            walk.add(&t.walk);
            fight.add(&t.fight);
            t.walk.print(&format!("{id} route"));
            if !t.fight.near.is_empty() {
                t.fight.print(&format!("{id} fight"))
            }
        }
        walk.print("all routes");
        fight.print("all fights");
    }
}
