//! Kaia controller: run, jump, ledges, climb, grapple, poles, push and dodge.
//!
//! `Player::state` is what the rest of the game sees; the private `Act` says what she is holding on to and carries its data.
//! While `Act::Free` she is a capsule driven by velocity. Every other act places her kinematically relative to what she holds.
use crate::{
    types::*,
    world::{
        UseKind, World,
        physics::{ColId, Moved, Physics, Surface},
    },
};
mod agility;
pub mod comfort;
mod cover;
mod footing;
mod seat;
pub use seat::{Resting, bed};
pub use agility::{Agility, PARRY, RECOVER_AT};
use glam::FloatExt as _;
use std::f32::consts::{PI, TAU};

// ---------- Metrics. The level is built around them: do not change them casually ----------
pub const RADIUS: f32 = 0.32;
pub const HEIGHT: f32 = 1.65;
pub const CROUCH_HEIGHT: f32 = 1.0;
pub const RUN: f32 = 5.2;
pub const JUMP_HEIGHT: f32 = 1.25;
/// Highest ledge above the feet she can grab.
pub const REACH: f32 = 2.3;
pub const GRAPPLE_RANGE: f32 = 14.0;
/// Feet below the edge while hanging, and distance from the body to the wall while hanging or climbing.
pub const HANG_DROP: f32 = 1.95;
pub const WALL_GAP: f32 = 0.34;
/// Distance from the feet to the hands with the arms stretched up; ropes and poles use it.
pub const ARMS_UP: f32 = 1.95;
/// Two edges closer than this are the same one.
const SAME_EDGE: f32 = 0.3;
/// Seconds before a grab at which her hands set out for the hold.
const HANDS_OUT: f32 = 0.16;
/// How far ahead a bar may be for a jump to lead to it, and how fast she flies there.
const BAR_REACH: f32 = 5.8;
const BAR_SPEED: f32 = 6.4;

/// On touch screens, how far the stick may be pushed without running off an edge.
const GENTLE: f32 = 0.45;
const WALK: f32 = 1.9;
const CROUCH: f32 = 1.6;
const STRAFE: f32 = 3.2;
const ACCEL: f32 = 30.0;
const BRAKE: f32 = 36.0;
const AIR_ACCEL: f32 = 9.0;
/// Rising and falling gravity: together they give 1.25 m of height and 4.2 m of distance at full run.
const G_UP: f32 = 14.2;
const G_DOWN: f32 = 16.6;
/// Extra gravity while rising with the button released.
const CUT: f32 = 2.4;
const MAX_FALL: f32 = 22.0;
const COYOTE: f32 = 0.12;
const JUMP_BUFFER: f32 = 0.15;
const DODGE_TIME: f32 = 0.5;
const DODGE_SPEED: f32 = 8.6;
const DODGE_SAFE: f32 = 0.36;
/// Falls: hard landing, first damage and death, in metres.
const HARD_FALL: f32 = 4.2;
pub const HURT_FALL: f32 = 5.5;
const DEADLY_FALL: f32 = 13.0;
const SHIMMY: f32 = 1.35;
const CLIMB: f32 = 1.6;
const BREATH_HEIGHT: f32 = 1.43;
/// Seconds to recover from a slippery ledge.
pub const SLIP_TIME: f32 = 0.9;
/// Hands keep this distance to the end of a ledge.
const HAND_ROOM: f32 = 0.22;
/// Thin body used to check that a hanging spot is free; the full one would touch the wall she hangs from.
const HANG_RADIUS: f32 = 0.26;
/// Centre of mass above the feet; the body turns around it when a swing ends.
const CENTER: f32 = 0.95;
/// g / length of the pole pendulum: a full swing takes about two seconds.
const POLE_STIFF: f32 = 9.5;
const PUSH_GAP: f32 = 0.5;

/// Something she hangs from. Indices point into the lists of `World`, which may move their elements.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    /// Metres from `a`.
    Ledge { i: usize, s: f32 },
    /// Feet position in the plane of the wall, from its centre.
    Wall { i: usize, u: f32, v: f32 },
    /// Any solid edge that nobody marked: where her hands are, and what it belongs to.
    Rim { at: Vec3, normal: Vec3, col: ColId },
}
#[derive(Clone, Copy, Debug)]
struct Spot {
    feet: Vec3,
    normal: Vec3,
}
/// Guided move between two holds: leaps and corners. The arc is added at mid-flight.
#[derive(Clone, Copy, Debug)]
struct Path {
    from: Vec3,
    yaw: f32,
    to: Hold,
    t: f32,
    dur: f32,
    arc: Vec3,
}
#[derive(Clone, Copy, Debug)]
struct Mantle {
    from: Vec3,
    to: Vec3,
    normal: Vec3,
    /// How far the edge is above the floor behind it.
    over: f32,
    t: f32,
    dur: f32,
}
/// `angle` grows towards `dir`; zero hangs straight down.
#[derive(Clone, Copy, Debug)]
struct Swing {
    i: usize,
    s: f32,
    dir: Vec3,
    angle: f32,
    speed: f32,
    launch: bool,
}
#[derive(Clone, Copy, Debug)]
struct Rope {
    anchor: Vec3,
    len: f32,
    goal: f32,
    taut: bool,
    grounded: f32,
}
#[derive(Clone, Copy, Debug, Default)]
enum Act {
    #[default]
    Free,
    Hang(Hold),
    Travel(Path),
    Mantle(Mantle),
    Pole(Swing),
    Rope(Rope),
    Push {
        id: u32,
        normal: Vec3,
        sound: f32,
    },
    Use {
        id: u32,
        kind: UseKind,
        done: bool,
    },
}

/// A hand or foot that stays put until the body has moved away, then steps.
#[derive(Clone, Copy, Debug, Default)]
struct Limb {
    at: Vec3,
    from: Vec3,
    to: Vec3,
    t: f32,
}
const LIMB_TIME: f32 = 0.16;
impl Limb {
    fn moving(&self) -> bool {
        self.t < 1.0
    }
    fn place(&mut self, p: Vec3) {
        *self = Self { at: p, from: p, to: p, t: 1.0 }
    }
    fn step(&mut self, to: Vec3) {
        *self = Self { at: self.at, from: self.at, to, t: 0.0 }
    }
    fn update(&mut self, dt: f32, out: Vec3) {
        if !self.moving() {
            self.at = self.to;
            return;
        }
        self.t = (self.t + dt / LIMB_TIME).min(1.0);
        self.at = self.from.lerp(self.to, smooth(self.t)) + out * ((self.t * PI).sin() * 0.06);
    }
}

/// Everything one step needs, so the state functions stay short.
struct Ctx<'a> {
    dt: f32,
    i: &'a Input,
    /// Camera-relative stick in world space, length 0..1.
    wish: Vec3,
    cam: Vec3,
    aim: Option<Vec3>,
    w: &'a mut World,
    ph: &'a mut Physics,
    ev: &'a mut Vec<Event>,
}
impl Ctx<'_> {
    fn sfx(&mut self, s: Sfx, p: Vec3) {
        self.ev.push(Event::Sfx(s, p))
    }
    /// Stick relative to a wall she faces: x to her right, y up. Works from any camera angle.
    fn wall_stick(&self, normal: Vec3) -> Vec2 {
        let facing = self.cam.dot(-normal);
        if facing.abs() > 0.5 {
            return self.i.mv * facing.signum();
        }
        vec2(self.wish.dot(right_of(-normal)), self.wish.dot(-normal))
    }
}

#[derive(Clone)]
pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    /// Full body tilt (swinging).
    pub tilt: Quat,
    /// How far above `pos` she is drawn: on stairs the picture follows their slope, not the single risers.
    pub lift: f32,
    pub state: MoveState,
    pub hp: f32,
    pub medkits: u32,
    pub arms: Arsenal,
    pub gems: u32,
    pub secrets: u32,
    pub invulnerable: f32,
    pub agility: Agility,
    /// Cold, heat and wet, and the clothes against them.
    pub comfort: comfort::Comfort,
    pub anim: AnimInput,
    /// Grapple end while active.
    pub rope: Option<Vec3>,
    /// Available action for the UI (i18n key).
    pub prompt: Option<&'static str>,
    pub lamp: bool,
    /// Lower collision; the animation only sees the speed.
    pub crouching: bool,
    /// Grapple point the button would use now, for a marker.
    pub grapple_at: Option<Vec3>,
    /// Fraction of a full breath remaining. Only deep water spends it.
    pub air: f32,
    /// Seconds in the current state.
    pub t: f32,
    act: Act,
    /// Height of the water around her a moment ago.
    tide: f32,
    last: MoveState,
    combo: u8,
    grounded: bool,
    surface: Surface,
    carrier: Vec3,
    coyote: f32,
    jump_buf: f32,
    dodge_buf: f32,
    dodge_dir: Vec3,
    dodge_wait: f32,
    no_grab: f32,
    skip: Option<(usize, f32)>,
    /// Highest point since she left the ground.
    peak: f32,
    jumped: bool,
    stride: f32,
    lean: f32,
    speed: f32,
    blend: Vec3,
    limbs: [Limb; 4],
    up_held: f32,
    /// Keep the approach stick from climbing straight back up as the camera turns.
    lowering_from: Vec2,
    pub(crate) descent_yaw: Option<f32>,
    heal_wait: f32,
    hurt_t: f32,
    wall_t: f32,
    /// Seconds left of an aimed leap, which steering only cancels by pulling back.
    guided: f32,
    /// A press of the button a moment before she can use anything still counts.
    interact_buf: f32,
    /// The current jump goes to full height even if the button is let go.
    committed: bool,
    animated_steps: bool,
    /// Danger is near: walls are for hiding. The game tells.
    pub wary: bool,
    /// Somebody shoots at her from a distance: here she tucks in by herself.
    pub hunted: bool,
    /// `Combat` is in charge of her blow for this much longer.
    pub lease: f32,
    /// How many are around her, 0..1: the camera makes room.
    pub crowd: f32,
    /// Seconds that she has been walked against a wall, and until it counts again after leaving one.
    leaning: f32,
    left_cover: f32,
    cover: Option<cover::Cover>,
    seat: Option<seat::Seat>,
    /// Rolls the dice for what she does on her bed.
    dice: u32,
    footing: footing::Footing,
}

// ---------- Small maths ----------
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn flat(v: Vec3) -> Vec3 {
    vec3(v.x, 0.0, v.z)
}
/// Right-hand side of someone facing `f`.
fn right_of(f: Vec3) -> Vec3 {
    f.cross(Vec3::Y)
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
fn toward(from: Vec3, to: Vec3, max: f32) -> Vec3 {
    let d = to - from;
    if d.length() <= max { to } else { from + d.normalize() * max }
}
/// Height after `t` seconds of a jump that starts at `vy`.
fn rise_at(vy: f32, t: f32) -> f32 {
    let up = vy.max(0.0) / G_UP;
    if t < up { vy * t - 0.5 * G_UP * t * t } else { 0.5 * vy.max(0.0) * up + vy.min(0.0) * t - 0.5 * G_DOWN * (t - up) * (t - up) }
}
/// Velocity that covers `d` in `t` seconds.
fn lob(d: Vec3, t: f32) -> Vec3 {
    let (mut lo, mut hi) = (-MAX_FALL, MAX_FALL);
    for _ in 0..24 {
        let m = (lo + hi) * 0.5;
        if rise_at(m, t) < d.y { lo = m } else { hi = m }
    }
    (flat(d) / t).with_y(lo)
}
fn turn(from: f32, to: f32, max: f32) -> f32 {
    wrap(from + wrap(to - from).clamp(-max, max))
}

impl Player {
    pub fn new(pos: Vec3, yaw: f32) -> Self {
        Self {
            pos,
            vel: Vec3::ZERO,
            yaw,
            tilt: Quat::IDENTITY,
            lift: 0.0,
            state: MoveState::Ground,
            hp: 1.0,
            medkits: 2,
            arms: Arsenal::default(),
            gems: 0,
            secrets: 0,
            invulnerable: 0.0,
            agility: Agility::default(),
            comfort: Default::default(),
            anim: AnimInput::default(),
            rope: None,
            prompt: None,
            lamp: false,
            crouching: false,
            grapple_at: None,
            air: 1.0,
            t: 0.0,
            act: Act::Free,
            tide: 0.0,
            last: MoveState::Ground,
            combo: 0,
            grounded: true,
            surface: Surface::Stone,
            carrier: Vec3::ZERO,
            coyote: 0.0,
            jump_buf: 0.0,
            dodge_buf: 0.0,
            dodge_dir: Vec3::ZERO,
            dodge_wait: 0.0,
            no_grab: 0.0,
            skip: None,
            peak: pos.y,
            jumped: false,
            stride: 0.0,
            lean: 0.0,
            speed: 0.0,
            blend: Vec3::ZERO,
            limbs: Default::default(),
            up_held: 0.0,
            lowering_from: Vec2::ZERO,
            descent_yaw: None,
            heal_wait: 0.0,
            hurt_t: 0.0,
            wall_t: 0.0,
            guided: 0.0,
            interact_buf: 0.0,
            committed: false,
            animated_steps: false,
            wary: false,
            hunted: false,
            lease: 0.0,
            crowd: 0.0,
            leaning: 0.0,
            left_cover: 0.0,
            cover: None,
            seat: None,
            dice: 0x2545_f491,
            footing: Default::default(),
        }
    }
    pub fn rot(&self) -> Quat {
        self.tilt * Quat::from_rotation_y(self.yaw)
    }
    /// How she runs into pots and crates now: a tumble takes care of clay, a slide or a kick of planks too.
    pub fn rush(&self) -> crate::world::breakables::Rush {
        let hard = matches!(self.state, MoveState::Slide | MoveState::AirKick);
        let way = if hard || self.state == MoveState::Dodge { self.vel.with_y(0.0).normalize_or_zero() } else { Vec3::ZERO };
        crate::world::breakables::Rush { feet: self.pos, way, hard }
    }
    pub fn chest(&self) -> Vec3 {
        self.pos + self.tilt * (Vec3::Y * 1.15)
    }
    /// Feet of the upright collision capsule. Unlike `pos` it does not swing with the legs, so the camera follows it.
    pub fn body(&self) -> Vec3 {
        self.pos + (self.tilt * Vec3::Y - Vec3::Y) * CENTER
    }
    /// Where her feet are in the picture. The simulation knows only `pos`.
    pub fn shown(&self) -> Vec3 {
        self.pos + Vec3::Y * self.lift
    }
    /// The way she goes over the ground, as long as it rises per metre; downhill it points back.
    pub fn grade(&self) -> Vec3 {
        self.footing.grade()
    }
    /// Grass and the like swallow part of a step.
    pub fn soft_ground(&self) -> bool {
        self.surface == Surface::Grass
    }
    pub fn can_release(&self) -> bool {
        matches!(self.act, Act::Hang(_) | Act::Pole(_) | Act::Rope(_)) && self.state != MoveState::LedgeSlip
    }
    pub fn on_ground(&self) -> bool {
        self.grounded
    }

    /// `cam_yaw` orients movement; `aim` comes from `Combat` and enables strafing.
    pub fn update(&mut self, dt: f32, i: &Input, cam_yaw: f32, aim: Option<Vec3>, w: &mut World, ph: &mut Physics, ev: &mut Vec<Event>) {
        let mv = if i.mv.is_finite() { i.mv.clamp_length_max(1.0) } else { Vec2::ZERO };
        let cam = yaw_dir(cam_yaw);
        let c = &mut Ctx { dt, i, wish: cam * mv.y + right_of(cam) * mv.x, cam, aim, w, ph, ev };
        let before = self.body();
        self.timers(c);
        // Kicks, blows and falls end it without asking.
        if self.cover.is_some() && self.state != MoveState::Cover {
            self.leave_cover(c)
        }
        self.comfort.update(dt, &c.w.exposure);
        (self.agility.drain, self.agility.rest) = (self.comfort.drain(), self.comfort.rest());
        self.agility.begin(c, self.grounded);
        if self.alive() {
            self.anytime(c)
        }
        if !matches!(self.act, Act::Travel(_) | Act::Hang(_)) || i.look.length() > 0.01 {
            self.descent_yaw = None;
        }
        match self.act {
            Act::Free => self.free(c),
            Act::Hang(h) => self.hang(c, h),
            Act::Travel(p) => self.travel(c, p),
            Act::Mantle(m) => self.mantle(c, m),
            Act::Pole(s) => self.pole(c, s),
            Act::Rope(r) => self.swing(c, r),
            Act::Push { id, normal, sound } => self.push(c, id, normal, sound),
            Act::Use { id, kind, done } => self.using(c, id, kind, done),
        }
        if self.state != MoveState::Swim {
            self.air = 1.0;
        }
        self.settle(c, before);
        self.find_line(c);
        self.agility.finish(dt, flat(self.body() - before - self.support_delta(dt)).length(), self.state == MoveState::Guard);
        self.prompt = if self.alive() { self.find_prompt(c) } else { None };
        self.fill_anim(c);
    }

    fn alive(&self) -> bool {
        !matches!(self.state, MoveState::Dead | MoveState::Victory)
    }
    fn set(&mut self, s: MoveState) {
        self.state = s;
        self.last = s;
        self.t = 0.0
    }

    fn timers(&mut self, c: &mut Ctx) {
        // Combat starts melee and the pull at the hook by writing `state` and `anim.combo` directly.
        let owned = matches!(self.state, MoveState::Melee | MoveState::Haul);
        if self.state != self.last || (owned && self.anim.combo != self.combo) {
            if owned && !matches!(self.act, Act::Free) {
                self.state = self.last
            } else {
                self.last = self.state;
                self.t = 0.0
            }
        }
        self.combo = self.anim.combo;
        self.t += c.dt;
        for t in [
            &mut self.coyote,
            &mut self.jump_buf,
            &mut self.dodge_buf,
            &mut self.dodge_wait,
            &mut self.no_grab,
            &mut self.invulnerable,
            &mut self.heal_wait,
            &mut self.hurt_t,
            &mut self.lease,
            &mut self.guided,
            &mut self.interact_buf,
        ] {
            *t = (*t - c.dt).max(0.0)
        }
        self.skip = self.skip.map(|(i, t)| (i, t - c.dt)).filter(|s| s.1 > 0.0);
        if c.i.jump.pressed {
            self.jump_buf = JUMP_BUFFER
        }
        if c.i.dodge.pressed {
            self.dodge_buf = 0.2
        }
        if c.i.interact.pressed && matches!(self.act, Act::Free) {
            self.interact_buf = 0.25
        }
    }

    /// Actions available in every living state.
    fn anytime(&mut self, c: &mut Ctx) {
        if self.hp <= 0.0 {
            return self.die(c.ev);
        }
        if c.i.lamp.pressed {
            self.lamp = !self.lamp
        }
        if c.i.heal.pressed && self.medkits > 0 && self.hp < 1.0 && self.heal_wait <= 0.0 {
            (self.medkits, self.hp, self.heal_wait) = (self.medkits - 1, (self.hp + 0.5).min(1.0), 0.6);
            c.sfx(Sfx::Heal, self.pos);
            c.ev.push(Event::Burst(Burst::Heal, self.chest(), Vec3::Y));
        }
        self.grapple_at = self.find_grapple(c);
        if c.i.grapple.pressed
            && self.can_throw()
            && let Some(p) = self.grapple_at
        {
            self.throw_rope(c, p)
        }
    }
    /// She does not hold on to anything.
    pub fn hands_free(&self) -> bool {
        matches!(self.act, Act::Free) && self.alive()
    }
    /// Her hands are free for the rope. It still needs a ring: `grapple_at`.
    pub fn can_throw(&self) -> bool {
        let free = matches!(self.act, Act::Free | Act::Rope(_) | Act::Pole(_));
        free && self.state != MoveState::Swim && self.alive() && !matches!(self.state, MoveState::Hurt | MoveState::HardLand)
    }
    /// She is falling and will land badly unless she rolls. `floor`: metres left to the ground.
    pub fn falls_hard(&self, floor: f32) -> bool {
        let fallen = self.peak - self.pos.y;
        matches!(self.state, MoveState::Fall | MoveState::AirKick) && fallen > 0.9 && (HARD_FALL..DEADLY_FALL).contains(&(fallen + floor))
    }

    fn die(&mut self, ev: &mut Vec<Event>) {
        if self.state == MoveState::Dead {
            return;
        }
        self.hp = 0.0;
        self.let_go();
        self.set(MoveState::Dead);
        ev.push(Event::Sfx(Sfx::Death, self.pos));
    }

    /// Takes `amount` of health (1 = all of it). Dodging and the moment after a hit are safe.
    pub fn hurt(&mut self, amount: f32, from: Vec3, ev: &mut Vec<Event>) {
        if self.invulnerable > 0.0 || !self.alive() || amount <= 0.0 {
            return;
        }
        self.agility.interrupt();
        self.hp = (self.hp - amount).max(0.0);
        self.invulnerable = 0.8;
        ev.extend([Event::Sfx(Sfx::Hurt, self.pos), Event::Shake(0.25 + amount), Event::Rumble(0.6, 0.2)]);
        if self.hp <= 0.0 {
            return self.die(ev);
        }
        // Whatever she has started to use gets used: a lever that does nothing after a hit seems broken.
        if matches!(self.act, Act::Use { .. }) {
            return;
        }
        // A light hit does not throw her off a ledge: falling to death from a scratch is not fun.
        let holding = !matches!(self.act, Act::Free | Act::Push { .. }) || self.state == MoveState::Cover;
        if holding && amount < 0.3 {
            return;
        }
        self.let_go();
        let away = flat(self.pos - from).normalize_or(-yaw_dir(self.yaw));
        self.vel = away * (2.8 + 5.0 * amount.min(0.5)) + Vec3::Y * if self.grounded { 2.0 } else { self.vel.y.min(1.0) };
        self.grounded = false;
        self.peak = self.pos.y;
        self.yaw = dir_yaw(-away);
        self.hurt_t = 0.34;
        self.set(MoveState::Hurt);
    }
    pub fn respawn(&mut self, pos: Vec3, yaw: f32) {
        self.comfort.recover();
        *self = Self {
            gems: self.gems,
            secrets: self.secrets,
            medkits: self.medkits.max(1),
            arms: self.arms,
            lamp: self.lamp,
            comfort: self.comfort.clone(),
            animated_steps: self.animated_steps,
            ..Self::new(pos, yaw)
        }
    }

    // ---------- Free movement ----------
    fn free(&mut self, c: &mut Ctx) {
        if self.seat.is_some() && self.sit(c) {
            return;
        }
        if self.alive()
            // A jump leaves the water. Swimming up fast does not: she would fall and swim by turns.
            && (self.state == MoveState::Swim || self.vel.y <= 3.0)
            && let Some(surface) = c.w.swim_surface(self.pos)
            && self.pos.y < surface - 0.96
        {
            return self.swim(c, surface);
        }
        if self.state == MoveState::Swim {
            self.set(MoveState::Fall);
        }
        match self.state {
            MoveState::Dodge => self.dodge(c),
            MoveState::Slide => self.slide(c),
            MoveState::Guard => self.defend(c),
            MoveState::Cover => self.covered(c),
            MoveState::Lounge => self.set(MoveState::Ground),
            MoveState::AirKick => {
                self.fly(c);
                if self.state == MoveState::AirKick && self.t >= 0.43 {
                    self.set(if self.vel.y > 0.0 { MoveState::Jump } else { MoveState::Fall })
                }
            }
            MoveState::Hurt => {
                self.glide(c, 6.0);
                if self.hurt_t <= 0.0 {
                    self.set(if self.grounded { MoveState::Ground } else { MoveState::Fall })
                }
            }
            // Into the void: falls out of sight, not forever.
            MoveState::Dead if !self.grounded && self.t > 2.5 => self.vel = Vec3::ZERO,
            MoveState::Dead | MoveState::Victory => self.glide(c, 10.0),
            MoveState::Melee => self.melee(c),
            MoveState::Haul => self.haul(c),
            MoveState::HardLand => {
                self.glide(c, 30.0);
                if self.t > 0.55 {
                    self.set(MoveState::Ground)
                }
            }
            _ if self.grounded => self.ground(c),
            _ => self.air(c),
        }
    }

    fn ground(&mut self, c: &mut Ctx) {
        if self.state == MoveState::Land && (self.t > 0.18 || c.wish.length() > 0.3)
            || !matches!(self.state, MoveState::Land | MoveState::Ground)
        {
            self.set(MoveState::Ground)
        }
        if self.jump_buf > 0.0 && self.stand(c) {
            return self.jump(c);
        }
        if self.dodge_buf > 0.0 && self.dodge_wait <= 0.0 {
            return self.start_dodge(c);
        }
        if c.i.slide.pressed && let Some(h) = self.descent(c) {
            self.agility.interrupt();
            return self.lower(c, h);
        }
        if self.try_technique(c) { return }
        if (c.i.interact.pressed || self.interact_buf > 0.0 && self.find_usable(c.w, c.ph).is_some()) && self.interact(c) {
            self.interact_buf = 0.0;
            return;
        }
        if self.wary && self.interact_buf > 0.0 && c.aim.is_none() && let Some(k) = self.find_cover(c.ph, c.wish) {
            return self.take_cover(c, k);
        }
        if let Some(k) = self.lean(c) {
            return self.take_cover(c, k);
        }
        if c.i.crouch.held {
            self.crouching = true
        } else {
            self.stand(c);
        }
        if self.start_wall_climb(c) {
            return;
        }
        self.run(c);
        let height = self.height();
        let step = self.shift(c, flat(self.vel) * c.dt, height);
        if !step.grounded {
            self.leave_ground(c)
        }
    }

    /// Accelerates towards the stick and turns the body.
    fn run(&mut self, c: &mut Ctx) {
        let push = c.wish.length();
        let dir = c.wish.normalize_or_zero();
        let top = if self.crouching {
            CROUCH
        } else if c.aim.is_some() {
            STRAFE
        } else if c.i.walk.held {
            WALK
        } else if self.agility.wants_sprint() && push > 0.75 {
            self.agility.sprinting = true;
            agility::SPRINT
        } else {
            RUN
        };
        // Half the stick is a walk; the rest blends up to the run.
        let speed = if push < 0.12 {
            0.0
        } else if push < 0.55 {
            top.min(WALK) * (push / 0.55).max(0.4)
        } else {
            top.min(WALK).lerp(top, (push - 0.55) / 0.4)
        };
        let speed = speed.min(top);
        // Crouching keeps a foothold when the pass is exposed.
        let goal = if self.crouching { dir * speed } else { dir * speed + c.w.gale * 0.23 };
        let v = flat(self.vel);
        let reversing = goal.dot(v) < -1.0;
        let rate = if goal == Vec3::ZERO {
            BRAKE
        } else if reversing {
            ACCEL * 1.5
        } else {
            ACCEL
        };
        self.vel = toward(v, goal, rate * c.dt);
        let face = match c.aim {
            Some(a) => flat(a - self.pos).normalize_or_zero(),
            None => {
                if push > 0.12 {
                    dir
                } else {
                    Vec3::ZERO
                }
            }
        };
        if face != Vec3::ZERO {
            self.face(c.dt, dir_yaw(face), if v.length() < 1.0 || reversing { 18.0 } else { 11.0 })
        }
    }
    fn face(&mut self, dt: f32, yaw: f32, rate: f32) {
        let before = self.yaw;
        // Fast for large angles, soft at the end.
        self.yaw = turn(self.yaw, yaw, (wrap(yaw - self.yaw).abs() * rate).min(rate * 1.2) * dt);
        let lean = (wrap(self.yaw - before) / dt * self.speed * 0.012).clamp(-0.3, 0.3);
        self.lean += (lean - self.lean) * (1.0 - (-dt * 9.0).exp());
    }

    fn height(&self) -> f32 {
        if self.crouching { CROUCH_HEIGHT } else { HEIGHT }
    }
    /// Leaves the crouch if there is room above.
    fn stand(&mut self, c: &Ctx) -> bool {
        if self.crouching && c.ph.capsule_free(self.pos, RADIUS * 0.9, HEIGHT) {
            self.crouching = false
        }
        !self.crouching
    }

    /// Moves the capsule on the ground and reports the result; also counts footsteps.
    fn shift(&mut self, c: &mut Ctx, d: Vec3, height: f32) -> Moved {
        let m = c.ph.move_capsule(self.pos, RADIUS, height, d, true);
        self.carrier = m.platform / c.dt;
        let travelled = flat(m.pos - self.pos - m.platform);
        self.pos = m.pos;
        if let Some(n) = m.wall {
            let n = flat(n).normalize_or_zero();
            self.vel -= n * self.vel.dot(n).min(0.0)
        }
        if m.grounded {
            (self.grounded, self.surface, self.vel.y, self.peak) = (true, m.surface, 0.0, self.pos.y);
            self.footsteps(c, travelled.length());
        }
        m
    }
    fn footsteps(&mut self, c: &mut Ctx, d: f32) {
        self.stride += d;
        if d / c.dt < 0.3 {
            self.stride = 0.35;
            return;
        }
        if self.animated_steps || self.stride < if d / c.dt > 3.5 { 1.15 } else { 0.72 } {
            return;
        }
        self.stride = 0.0;
        self.foot_down(self.pos, c.w, c.ev);
    }
    fn foot_down(&self, at: Vec3, w: &World, ev: &mut Vec<Event>) {
        let grass = self.surface == Surface::Grass;
        if !self.crouching {
            ev.push(Event::Sfx(if grass { Sfx::StepGrass } else { Sfx::StepStone }, at))
        }
        if let Some(p) = w.splash(at) {
            ev.push(Event::Burst(Burst::Splash, p, Vec3::Y))
        } else if self.speed > 4.0 && !grass {
            ev.push(Event::Burst(Burst::Dust, at, -flat(self.vel).normalize_or_zero() * 0.3))
        }
    }
    /// Steps heard exactly where and when the animation plants a foot. Once the game calls this,
    /// the steps counted by distance stop.
    pub fn animated_footsteps(&mut self, feet: impl Iterator<Item = Vec3>, w: &World, ev: &mut Vec<Event>) {
        self.animated_steps = true;
        if !self.grounded || self.speed < 0.3 {
            return;
        }
        for foot in feet {
            self.foot_down(foot, w, ev)
        }
    }

    fn leave_ground(&mut self, c: &mut Ctx) {
        // Nobody feels the edge of a stick drawn on glass, so there a gentle push stops at a drop, as crouching does.
        let careful = c.i.device == Device::Touch
            && self.state == MoveState::Ground
            && c.wish.length() < GENTLE
            && c.ph.ray(self.pos + Vec3::Y * 0.3, Vec3::NEG_Y, 1.5).is_none();
        if self.crouching || careful {
            // A gentle thumb stops here. Only a deliberate crouch or descent lowers her.
            if self.crouching && let Some(h) = self.ledge_below(c) {
                return self.lower(c, h);
            }
            let back = c.ph.move_capsule(self.pos, RADIUS, CROUCH_HEIGHT, -self.vel * c.dt * 1.5, true);
            (self.pos, self.vel) = (back.pos, Vec3::ZERO);
            if back.grounded {
                return;
            }
        }
        self.grounded = false;
        self.coyote = COYOTE;
        self.peak = self.pos.y;
        self.jumped = false;
        // The level's reachable gaps are authored for a running takeoff.
        self.vel = self.vel.clamp_length_max(RUN) + flat(self.carrier);
        self.set(MoveState::Fall);
    }

    pub fn depth(&self, w: &World) -> f32 {
        w.swim_surface(self.pos).map_or(0.0, |surface| (surface - self.pos.y - BREATH_HEIGHT).max(0.0))
    }

    /// Hold slide to dive, release to float. Gamepads and glass also keep a button of their own for it. Jump accelerates ascent and
    /// reaches for the bank using exactly the usual free-climbing rules.
    fn swim(&mut self, c: &mut Ctx, surface: f32) {
        // Water that rises takes her along.
        let risen = surface - std::mem::replace(&mut self.tide, surface);
        let rise = if self.state == MoveState::Swim { (risen / c.dt).clamp(0.0, 3.0) } else { 0.0 };
        if self.state != MoveState::Swim {
            self.set(MoveState::Swim);
            self.vel = self.vel.clamp_length_max(3.0);
            self.agility.interrupt();
            c.ev.push(Event::Burst(Burst::Drip, self.pos.with_y(surface), Vec3::Y * 2.0));
        }
        self.grounded = false;
        self.crouching = false;
        self.carrier = Vec3::ZERO;
        self.peak = self.pos.y;
        self.grapple_at = None;
        self.coyote = 0.0;
        let dive = c.i.slide.held || c.i.device != Device::KeyboardMouse && c.i.crouch.held;
        let depth = surface - self.pos.y;
        if depth <= BREATH_HEIGHT {
            self.air = (self.air + c.dt * 1.7).min(1.0);
            if self.jump_buf > 0.0 || c.i.jump.held && c.wish.length() > 0.3 {
                self.vel = flat(self.vel);
                return self.jump(c);
            }
        } else {
            self.air = if c.w.chapter() == crate::chapter::Chapter::Home { 1.0 } else { (self.air - c.dt / (32.0 * self.comfort.kit.breath)).max(0.0) };
            if self.air <= 0.0 {
                self.hp -= c.dt * 0.20;
                if self.hp <= 0.0 {
                    return self.die(c.ev);
                }
            }
            if (self.t * 3.0).fract() < c.dt * 3.0 {
                c.ev.push(Event::Burst(Burst::Drip, self.chest(), Vec3::Y * 1.3));
            }
        }
        if self.interact_buf > 0.0
            && let Some(k) = self.find_usable(c.w, c.ph)
        {
            let u = c.w.usables[k];
            if matches!(u.kind, UseKind::Port(_)) {
                self.interact_buf = 0.0;
                c.w.use_item(u.id, c.ev);
            }
        }
        let up = if c.i.jump.held {
            // With nowhere to leap to she comes to rest at the surface instead of bobbing through it.
            if c.wish.length() > 0.3 { 3.1 } else { ((depth - 1.24) * 6.0).clamp(-2.0, 3.1) }
        } else if dive {
            -2.85
        } else {
            ((depth - 1.24) * 6.0).clamp(-2.0, 2.2) + rise
        };
        // At a slant she swims up less steeply, not faster.
        let goal = (c.wish * 3.55 + Vec3::Y * up).clamp_length_max(if c.i.jump.held { 4.0 } else { f32::MAX });
        self.vel = toward(self.vel, goal * self.comfort.kit.swim, 18.0 * c.dt);
        if c.wish.length() > 0.1 {
            self.face(c.dt, dir_yaw(c.wish), 5.5);
        }
        // On the shallow steps at home, regain a footing from a surface swim.
        // Physics still requires walkable ground within the normal step height.
        let wade = c.w.chapter() == crate::chapter::Chapter::Home && depth < 1.46
            && !dive && c.wish.length_squared() > 0.01;
        let m = c.ph.move_capsule(self.pos, RADIUS, 1.18, self.vel * c.dt, wade);
        self.pos = m.pos;
        if m.ceiling && self.vel.y > 0.0 || m.grounded && self.vel.y < 0.0 {
            self.vel.y = 0.0;
        }
    }

    fn jump(&mut self, c: &mut Ctx) {
        (self.jump_buf, self.coyote) = (0.0, 0.0);
        if self.grounded { self.vel = flat(self.vel).clamp_length_max(RUN); }
        // A tap on glass is too short to hold the button on purpose: every jump goes to full height.
        self.committed = c.i.device == Device::Touch || self.leaps_at_something(c);
        let up = (2.0 * G_UP * JUMP_HEIGHT).sqrt();
        if self.grounded {
            self.vel += self.carrier.with_y(self.carrier.y.max(0.0))
        }
        // From a standstill the stick still gives a useful hop.
        if c.wish.length() > 0.3 && flat(self.vel).dot(c.wish) < 2.6 {
            self.vel = c.wish.normalize() * 2.6
        }
        self.vel.y = up + if self.grounded { self.carrier.y.max(0.0) } else { 0.0 };
        if self.grounded
            && let Some(d) = self.pole_ahead(c)
        {
            // Nobody has to aim: the jump leads her hands to the bar.
            let t = (flat(d).length() / BAR_SPEED).max(0.42);
            let v = lob(d, t);
            if v.y < up * 1.35 {
                (self.vel, self.guided) = (v, t)
            }
        }
        self.carrier = Vec3::ZERO;
        self.take_off(MoveState::Jump);
        c.sfx(Sfx::Jump, self.pos);
    }
    /// Way of her hands to a bar in front of her that a jump can reach.
    fn pole_ahead(&self, c: &Ctx) -> Option<Vec3> {
        // Standing still she jumps at the bar that she faces.
        let dir = if c.wish.length() < 0.3 { yaw_dir(self.yaw) } else { c.wish.normalize() };
        let hands = self.pos + Vec3::Y * ARMS_UP;
        c.w.poles
            .iter()
            .filter_map(|p| {
                let axis = p.b - p.a;
                let across = flat(axis.cross(Vec3::Y)).normalize_or_zero().dot(dir).abs();
                let room = 0.3 / axis.length().max(0.6);
                let q = p.a + axis * ((hands - p.a).dot(axis) / axis.length_squared().max(1e-4)).clamp(room, 1.0 - room);
                let d = q - hands;
                let ahead = d.dot(dir);
                (across > 0.6 && (0.5..BAR_REACH).contains(&ahead) && flat(d - dir * ahead).length() < 1.6 && (-0.6..1.4).contains(&d.y)).then_some(d)
            })
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    }
    /// Whether there is a gap, a bar or a ledge ahead. Whoever taps jump there wants to get across;
    /// only hops on open ground are cut short by letting go of the button.
    fn leaps_at_something(&self, c: &Ctx) -> bool {
        let dir = if c.wish.length() > 0.3 { c.wish.normalize() } else { yaw_dir(self.yaw) };
        let gap =
            c.wish.length() > 0.3 && [1.0, 2.2].iter().any(|k| c.ph.ray(self.pos + dir * *k + Vec3::Y * 0.5, Vec3::NEG_Y, 1.6).is_none());
        let above = |a: Vec3, b: Vec3| {
            let line = b - a;
            let q = a + line * ((self.pos + dir * 1.5 - a).dot(line) / line.length_squared().max(1e-4)).clamp(0.0, 1.0);
            let d = q - self.pos;
            let ahead = d.dot(dir);
            (-0.3..3.6).contains(&ahead) && flat(d - dir * ahead).length() < 1.0 && (1.4..3.6).contains(&d.y)
        };
        let rim = || [0.0, 0.7, 1.4].iter().any(|k| self.rim(c, self.pos + dir * *k, dir, 1.0..3.55).is_some());
        gap || rim() || self.pole_ahead(c).is_some() || c.w.poles.iter().any(|p| above(p.a, p.b)) || c.w.ledges.iter().any(|l| above(l.a, l.b))
    }
    fn take_off(&mut self, s: MoveState) {
        (self.grounded, self.jumped, self.peak, self.crouching) = (false, true, self.pos.y, false);
        self.set(s);
    }

    fn air(&mut self, c: &mut Ctx) {
        if self.coyote > 0.0 && self.jump_buf > 0.0 {
            return self.jump(c);
        }
        if self.no_grab <= 0.0 {
            if let Some(h) = self.find_edge(c) {
                return self.grab(c, h);
            }
            if let Some(h) = self.find_wall(c, 0.45) {
                return self.grab(c, h);
            }
            if let Some(s) = self.find_pole(c) {
                return self.grab_pole(c, s);
            }
        }
        if self.guided > 0.0 && c.wish.dot(self.vel) >= 0.0 {
            self.face(c.dt, dir_yaw(self.vel), 6.0);
            return self.fly(c);
        }
        let goal = c.wish * RUN;
        let v = flat(self.vel);
        // Steering never brakes someone who leaves a swing faster than she runs.
        let keep = v.length() > RUN && c.wish.dot(v) > 0.0;
        let v = if c.wish == Vec3::ZERO {
            toward(v, Vec3::ZERO, 1.2 * c.dt)
        } else if keep {
            toward(v, goal.normalize() * v.length(), AIR_ACCEL * 0.6 * c.dt)
        } else {
            toward(v, goal, AIR_ACCEL * c.dt)
        };
        self.vel = v.with_y(self.vel.y);
        if c.wish.length() > 0.2 {
            self.face(c.dt, dir_yaw(c.wish), 6.0)
        }
        self.fly(c);
    }

    /// Gravity, collision and landing.
    fn fly(&mut self, c: &mut Ctx) {
        let before = self.vel.y;
        let cut = if self.state == MoveState::Jump && self.jumped && !self.committed && !c.i.jump.held { CUT } else { 1.0 };
        self.vel.y = (self.vel.y - if self.vel.y > 0.0 { G_UP * cut } else { G_DOWN } * c.dt).max(-MAX_FALL);
        let d = self.vel.with_y((before + self.vel.y) * 0.5) * c.dt;
        let body = self.body();
        let m = c.ph.move_capsule(body, RADIUS, HEIGHT, d, false);
        self.pos += m.pos - body;
        if let Some(n) = m.wall {
            self.vel -= n * self.vel.dot(n).min(0.0)
        }
        if m.ceiling {
            self.vel.y = self.vel.y.min(0.0)
        }
        self.peak = self.peak.max(self.pos.y);
        if m.pos.distance(body) < 0.002 && self.vel.y < -1.0 && !m.grounded {
            // Wedged between steep rocks: nothing to stand on and nowhere to fall. A jump always gets her out.
            (self.vel, self.coyote, self.peak) = (Vec3::ZERO, COYOTE, self.pos.y);
        }
        if m.grounded {
            self.surface = m.surface;
            self.land(c)
        } else if self.vel.y < -0.5 && self.state == MoveState::Jump {
            self.set(MoveState::Fall)
        }
    }

    fn land(&mut self, c: &mut Ctx) {
        let fall = self.peak - self.pos.y;
        (self.grounded, self.vel.y, self.peak, self.carrier) = (true, 0.0, self.pos.y, Vec3::ZERO);
        self.stride = 0.0;
        if !self.alive() {
            return;
        }
        let damage = ((fall - HURT_FALL) / (DEADLY_FALL - HURT_FALL)).max(0.0);
        // A dodge pressed right before the ground turns a bad landing into a roll.
        let roll = self.dodge_buf > 0.0 && fall < DEADLY_FALL;
        let burst = if self.surface == Surface::Grass { Burst::Leaves } else { Burst::Dust };
        if fall > 0.5 {
            c.ev.push(match c.w.splash(self.pos) {
                Some(p) => Event::Burst(Burst::Splash, p, Vec3::Y),
                None => Event::Burst(burst, self.pos, Vec3::Y * 0.2),
            })
        }
        if damage > 0.0 && c.w.chapter() != crate::chapter::Chapter::Home {
            self.hp = (self.hp - damage * if roll { 0.5 } else { 1.0 }).max(0.0);
            c.sfx(Sfx::Hurt, self.pos);
            if self.hp <= 0.0 {
                return self.die(c.ev);
            }
        }
        if self.state == MoveState::Hurt {
            return;
        }
        if roll {
            return self.start_dodge(c);
        }
        if fall > HARD_FALL {
            self.vel = Vec3::ZERO;
            self.set(MoveState::HardLand);
            c.ev.extend([Event::Sfx(Sfx::HardLand, self.pos), Event::Shake(0.35), Event::Rumble(0.7, 0.2)]);
        } else {
            if fall > 0.3 {
                c.sfx(Sfx::Land, self.pos)
            }
            self.set(MoveState::Land);
        }
    }

    /// Uncontrolled movement that slows down: knockback, melee, death.
    fn glide(&mut self, c: &mut Ctx, brake: f32) {
        if !self.grounded {
            return self.fly(c);
        }
        self.vel = toward(flat(self.vel), Vec3::ZERO, brake * c.dt);
        let height = self.height();
        if !self.shift(c, flat(self.vel) * c.dt, height).grounded {
            self.grounded = false;
            self.peak = self.pos.y
        }
    }
    fn melee(&mut self, c: &mut Ctx) {
        // The swing of a blow stops at an edge.
        let way = flat(self.vel);
        if self.grounded && way.length() > 0.4 {
            let ahead = self.pos + way.normalize() * (RADIUS + way.length() * 2.0 * c.dt) + Vec3::Y * 0.6;
            if c.ph.ray(ahead, Vec3::NEG_Y, 1.3).is_none() { self.vel = Vec3::ZERO }
        }
        self.glide(c, 14.0);
        if self.t > 0.12 && self.grounded && self.dodge_buf > 0.0 && self.dodge_wait <= 0.0 {
            return self.start_dodge(c);
        }
        if self.t >= 0.12 && self.grounded && self.try_technique(c) { return }
        if self.t > 0.55 && self.lease <= 0.0 {
            self.set(if self.grounded { MoveState::Ground } else { MoveState::Fall })
        }
    }

    /// Both hands on the rope, see `combat::rip`. She can always let go of it.
    fn haul(&mut self, c: &mut Ctx) {
        self.glide(c, if self.anim.combo == crate::combat::rip::pose::RELEASE { 8.0 } else { 9.0 });
        if self.state != MoveState::Haul {
            return;
        }
        if !self.grounded {
            return self.set(MoveState::Fall);
        }
        if self.dodge_buf > 0.0 && self.dodge_wait <= 0.0 {
            return self.start_dodge(c);
        }
        if self.jump_buf > 0.0 && self.stand(c) {
            return self.jump(c);
        }
        let done = self.anim.combo == crate::combat::rip::pose::RELEASE && self.t > 0.24 && c.wish.length() > 0.3;
        if done || self.t > 1.2 {
            self.set(MoveState::Ground)
        }
    }

    fn start_dodge(&mut self, c: &mut Ctx) {
        self.dodge_buf = 0.0;
        self.dodge_dir = if c.wish.length() > 0.2 {
            c.wish.normalize()
        } else if c.aim.is_some() {
            -yaw_dir(self.yaw)
        } else {
            yaw_dir(self.yaw)
        };
        if c.aim.is_none() {
            self.yaw = dir_yaw(self.dodge_dir)
        }
        self.invulnerable = self.invulnerable.max(DODGE_SAFE);
        self.crouching = true;
        self.set(MoveState::Dodge);
        c.sfx(Sfx::Dodge, self.pos);
        c.ev.push(match c.w.splash(self.pos) {
            Some(p) => Event::Burst(Burst::Splash, p, Vec3::Y),
            None => Event::Burst(Burst::Dust, self.pos, -self.dodge_dir * 0.6),
        });
    }
    fn dodge(&mut self, c: &mut Ctx) {
        let k = self.t / DODGE_TIME;
        self.vel = self.dodge_dir * DODGE_SPEED.lerp(RUN * 0.6, smooth((k - 0.25) / 0.75));
        let m = self.shift(c, self.vel * c.dt, CROUCH_HEIGHT);
        self.dodge_wait = 0.18;
        if !m.grounded {
            self.crouching = false;
            return self.leave_ground(c);
        }
        if k > 0.55 && self.jump_buf > 0.0 && self.stand(c) {
            return self.jump(c);
        }
        if k >= 1.0 {
            self.stand(c);
            self.set(MoveState::Ground)
        }
    }

    // ---------- Ledges and walls ----------
    fn spot(&self, w: &World, h: Hold) -> Option<Spot> {
        match h {
            Hold::Ledge { i, s } => {
                let l = w.ledges.get(i)?;
                let q = l.a + (l.b - l.a).normalize_or_zero() * s;
                Some(Spot { feet: q + l.normal * WALL_GAP - Vec3::Y * HANG_DROP, normal: l.normal })
            }
            Hold::Wall { i, u, v } => {
                let l = w.walls.get(i)?;
                Some(Spot { feet: l.center + right_of(-l.normal) * u + Vec3::Y * v + l.normal * WALL_GAP, normal: l.normal })
            }
            Hold::Rim { at, normal, .. } => Some(Spot { feet: at + normal * WALL_GAP - Vec3::Y * HANG_DROP, normal }),
        }
    }
    /// Keeps the hands inside of the ledge or wall.
    fn clamp_hold(w: &World, h: Hold) -> Hold {
        match h {
            Hold::Ledge { i, s } => {
                let len = w.ledges[i].a.distance(w.ledges[i].b);
                let m = HAND_ROOM.min(len * 0.5);
                Hold::Ledge { i, s: s.clamp(m, len - m) }
            }
            Hold::Wall { i, u, v } => {
                let l = &w.walls[i];
                let side = (l.half_w - 0.2).max(0.0);
                Hold::Wall { i, u: u.clamp(-side, side), v: v.clamp(-l.half_h - 0.9, (l.half_h - 1.4).max(-l.half_h - 0.9)) }
            }
            Hold::Rim { .. } => h,
        }
    }
    /// Closest hold on ledge `i` to the point `p` (hands height).
    fn on_ledge(w: &World, i: usize, p: Vec3) -> Hold {
        let l = &w.ledges[i];
        Self::clamp_hold(w, Hold::Ledge { i, s: (p - l.a).dot((l.b - l.a).normalize_or_zero()) })
    }
    fn on_wall(w: &World, i: usize, feet: Vec3) -> Hold {
        let l = &w.walls[i];
        let d = feet - l.center;
        Self::clamp_hold(w, Hold::Wall { i, u: d.dot(right_of(-l.normal)), v: d.y })
    }
    fn fits(ph: &Physics, s: Spot) -> bool {
        // Ground is only a skin: with its surface between her head and her hands she would hang underneath it.
        let hands = s.feet + Vec3::Y * HANG_DROP;
        ph.capsule_free(s.feet, HANG_RADIUS, HEIGHT - 0.1) && ph.ray(hands, Vec3::NEG_Y, HANG_DROP - HEIGHT + 0.4).is_none()
    }
    /// Nothing solid between two points, ignoring what is right next to the second one.
    fn clear(ph: &Physics, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        ph.ray(a, d, d.length()).is_none_or(|h| h.t > d.length() - 0.3)
    }

    /// Ledge within reach while in the air.
    fn find_ledge(&self, c: &Ctx) -> Option<Hold> {
        let p = self.body();
        let forward = yaw_dir(self.yaw);
        let rise = if self.vel.y > 0.0 { self.vel.y * self.vel.y / (2.0 * G_UP) } else { 0.0 };
        let mut best: Option<(f32, Hold)> = None;
        for (i, l) in c.w.ledges.iter().enumerate() {
            if self.skip.is_some_and(|s| s.0 == i) {
                continue;
            }
            let (axis, len) = ((l.b - l.a).normalize_or_zero(), l.a.distance(l.b));
            let along = (p - l.a).dot(axis);
            if along < -0.25 || along > len + 0.25 {
                continue;
            }
            let q = l.a + axis * along.clamp(0.0, len);
            let (h, out) = (q.y - p.y, (p - q).dot(l.normal));
            if !(0.35..=REACH).contains(&h) || !(-0.25..=WALL_GAP + 0.42).contains(&out) {
                continue;
            }
            let wants = forward.dot(-l.normal) > 0.3 || c.wish.dot(-l.normal) > 0.3;
            if !wants || c.wish.dot(l.normal) > 0.4 {
                continue;
            }
            // Still rising and about to clear it: let her land on top instead.
            if l.top && rise > h - 0.02 {
                continue;
            }
            let hold = Self::on_ledge(c.w, i, p);
            let score = out.abs() + (h - 1.9).abs() * 0.5;
            if best.is_some_and(|b| b.0 <= score) {
                continue;
            }
            if !Self::clear(c.ph, p + Vec3::Y * 1.0, q + l.normal * 0.12 + Vec3::Y * 0.04) {
                continue;
            }
            if !Self::fits(c.ph, self.spot(c.w, hold)?) && self.mantle_from(c, hold, p).is_none() {
                continue;
            }
            best = Some((score, hold));
        }
        best.map(|b| b.1)
    }
    /// Edge of whatever is solid in front of her: `height` above `feet`, towards `dir`. What it takes is what her hands need:
    /// a flat top, an upright face below it and air above it.
    fn rim(&self, c: &Ctx, feet: Vec3, dir: Vec3, height: std::ops::Range<f32>) -> Option<Hold> {
        let dir = flat(dir).normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        // Close to the edge first: behind a narrow shelf there is often a wall.
        [0.42, 0.56, 0.74].into_iter().find_map(|ahead| {
            let top = c.ph.ray(feet + dir * ahead + Vec3::Y * height.end, Vec3::NEG_Y, height.end - height.start)?;
            // Hillsides have no edge to hold on to.
            let slope = c.w.hillside(top.col);
            if slope || top.normal.y.abs() < 0.8 || top.t < 0.02 {
                return None;
            }
            let low = feet.with_y(top.point.y - 0.09);
            let face = c.ph.ray(low, dir, ahead + 0.05)?;
            let normal = flat(face.normal).normalize_or_zero();
            let normal = if normal.dot(dir) > 0.0 { -normal } else { normal };
            if face.normal.y.abs() > 0.35 || normal.dot(dir) > -0.5 {
                return None;
            }
            let at = face.point.with_y(top.point.y);
            let over = low + Vec3::Y * 0.2;
            if c.ph.ray(over, dir, face.t + 0.12).is_some() || !Self::clear(c.ph, feet + Vec3::Y * 1.0, over) {
                return None;
            }
            // Marked edges have rules of their own.
            let marked = c.w.ledges.iter().any(|l| {
                let q = l.a + (l.b - l.a) * ((at - l.a).dot(l.b - l.a) / (l.b - l.a).length_squared().max(1e-4)).clamp(0.0, 1.0);
                q.distance(at) < SAME_EDGE
            });
            (!marked).then_some(Hold::Rim { at, normal, col: top.col })
        })
    }
    /// Unmarked edge within reach while in the air.
    fn find_rim(&self, c: &Ctx) -> Option<Hold> {
        let dir = if c.wish.length() > 0.3 { c.wish } else { yaw_dir(self.yaw) };
        let feet = self.body();
        let h = self.rim(c, feet, dir, 0.35..REACH)?;
        let s = self.spot(c.w, h)?;
        let up = s.feet.y + HANG_DROP - feet.y;
        let rise = if self.vel.y > 0.0 { self.vel.y * self.vel.y / (2.0 * G_UP) } else { 0.0 };
        let way_up = self.mantle_from(c, h, feet);
        if rise > up - 0.02 && way_up.is_some() {
            return None;
        }
        (Self::fits(c.ph, s) || way_up.is_some()).then_some(h)
    }
    fn find_edge(&self, c: &Ctx) -> Option<Hold> {
        self.find_ledge(c).or_else(|| self.find_rim(c))
    }
    /// Ledge of the platform she is standing on, to lower herself.
    fn ledge_below(&self, c: &Ctx) -> Option<Hold> {
        c.w.ledges.iter().enumerate().find_map(|(i, l)| {
            let h = Self::on_ledge(c.w, i, self.pos);
            let s = self.spot(c.w, h)?;
            let q = s.feet + Vec3::Y * HANG_DROP - l.normal * WALL_GAP;
            (q.distance(self.pos) < 0.7 && c.wish.dot(l.normal) > 0.1 && Self::fits(c.ph, s)).then_some(h)
        })
    }
    /// From the dry side of a lip, look back at its face with the same
    /// probes used by a jumping grab. Prefer the rungs over their masonry.
    fn descent(&self, c: &Ctx) -> Option<Hold> {
        let dir = if c.wish.length() > 0.2 { c.wish.normalize() } else { yaw_dir(self.yaw) };
        let feet = self.pos - Vec3::Y * HANG_DROP;
        let safe = |h| {
            let Some(s) = self.spot(c.w, h) else { return false };
            let lip = s.feet + Vec3::Y * HANG_DROP - s.normal * WALL_GAP;
            let delta = lip - self.pos;
            let out = delta.dot(s.normal);
            if dir.dot(s.normal) < 0.55 || delta.y.abs() > 0.24 || !(-0.31..0.82).contains(&out)
                || delta.dot(right_of(s.normal)).abs() > 0.32 {
                return false;
            }
            let over = s.feet.with_y(self.pos.y + 0.35);
            let start = self.pos + Vec3::Y * 0.35;
            // No passing through rails, shallow steps, stacked decks or overhangs.
            Self::fits(c.ph, s) && c.ph.ray(start, over - start, start.distance(over)).is_none()
                && c.ph.ray(over, -Vec3::Y, over.y - s.feet.y).is_none()
        };
        for (i, w) in c.w.walls.iter().enumerate() {
            if w.top_exit && (w.center.y + w.half_h - self.pos.y).abs() < 0.24 {
                let h = Self::on_wall(c.w, i, feet.with_y(w.center.y + w.half_h - HANG_DROP));
                if safe(h) { return Some(h) }
            }
        }
        for (i, l) in c.w.ledges.iter().enumerate() {
            if l.top && (l.a.y - self.pos.y).abs() < 0.24 && l.normal.dot(dir) > 0.55 {
                let h = Self::on_ledge(c.w, i, self.pos);
                if safe(h) { return Some(h) }
            }
        }
        [0.32, 0.82, 1.26].into_iter().find_map(|reach| {
            let h = self.rim(c, feet + dir * reach, -dir, HANG_DROP - 0.19..HANG_DROP + 0.2)?;
            safe(h).then_some(h)
        })
    }

    fn find_wall(&self, c: &Ctx, reach: f32) -> Option<Hold> {
        let p = self.body();
        c.w.walls.iter().enumerate().find_map(|(i, l)| {
            let d = p - l.center;
            let (u, out) = (d.dot(right_of(-l.normal)), d.dot(l.normal));
            let inside = u.abs() < l.half_w + 0.2 && d.y > -l.half_h - 0.9 && d.y < l.half_h - 0.9;
            let wants = c.wish.dot(-l.normal) > 0.3 || (c.wish == Vec3::ZERO && yaw_dir(self.yaw).dot(-l.normal) > 0.5);
            let h = Self::on_wall(c.w, i, p);
            (inside && (-0.2..WALL_GAP + reach).contains(&out) && wants && Self::fits(c.ph, self.spot(c.w, h)?)).then_some(h)
        })
    }
    /// Walking against a climbable wall starts the climb.
    fn start_wall_climb(&mut self, c: &mut Ctx) -> bool {
        let Some(h) = self.find_wall(c, 0.12).filter(|_| c.wish.length() > 0.5) else {
            self.wall_t = 0.0;
            return false;
        };
        self.wall_t += c.dt;
        if self.wall_t < 0.12 {
            return false;
        }
        self.wall_t = 0.0;
        self.grab(c, h);
        true
    }

    fn let_go(&mut self) {
        self.act = Act::Free;
        self.rope = None;
        self.lowering_from = Vec2::ZERO;
        self.descent_yaw = None;
        self.up_held = 0.0
    }

    /// Takes hold, or climbs straight up when the edge is low.
    fn grab(&mut self, c: &mut Ctx, h: Hold) {
        let Some(s) = self.spot(c.w, h) else { return };
        let falling = self.vel.y;
        let body = self.body();
        self.tilt = Quat::IDENTITY;
        (self.vel, self.grounded, self.crouching, self.stride) = (Vec3::ZERO, false, false, 0.0);
        self.peak = body.y;
        if !matches!(h, Hold::Wall { .. }) {
            let height = s.feet.y + HANG_DROP - body.y;
            let cramped = !Self::fits(c.ph, s);
            if (cramped || (height < 1.1 && falling > -9.0))
                && let Some(m) = self.mantle_from(c, h, body)
            {
                c.sfx(Sfx::LedgeGrab, self.pos);
                (self.pos, self.act) = (body, Act::Mantle(m));
                return self.set(MoveState::LedgeClimb);
            }
            if cramped {
                self.pos = body;
                return self.fall(Some(h));
            }
        }
        // From where she is she glides onto the hold.
        self.pos = body;
        self.blend = body - s.feet;
        self.act = Act::Hang(h);
        self.plant(c, h);
        let slippery = matches!(h, Hold::Ledge { i, .. } if c.w.ledges[i].slippery);
        self.set(match h {
            Hold::Wall { .. } => MoveState::WallClimb,
            _ if slippery => MoveState::LedgeSlip,
            _ => MoveState::LedgeHang,
        });
        c.sfx(if slippery { Sfx::Slip } else { Sfx::LedgeGrab }, s.feet + Vec3::Y * HANG_DROP);
    }

    /// From standing on the edge to hanging from it.
    fn lower(&mut self, c: &mut Ctx, h: Hold) {
        (self.vel, self.grounded, self.crouching, self.stride) = (Vec3::ZERO, false, false, 0.0);
        self.descent_yaw = self.spot(c.w, h).map(|s| dir_yaw(-s.normal));
        self.lowering_from = c.i.mv.normalize_or_zero();
        self.plant(c, h);
        c.sfx(Sfx::Climb, self.pos);
        self.start_path(
            Path { from: self.pos, yaw: self.yaw, to: h, t: 0.0, dur: 0.55, arc: Vec3::ZERO },
            MoveState::LedgeHang,
            0.0,
        );
    }

    fn hang(&mut self, c: &mut Ctx, h: Hold) {
        // What she holds may be on the move.
        let h = match h {
            Hold::Rim { at, normal, col } => {
                let d = c.ph.motion(col, at);
                let h = Hold::Rim { at: at + d, normal, col };
                // It draws back into the wall: nothing is left to hold.
                if d.dot(normal) < 0.0 && self.spot(c.w, h).is_some_and(|s| !Self::fits(c.ph, s)) {
                    self.act = Act::Hang(h);
                    return self.fall(None);
                }
                h
            }
            _ => h,
        };
        self.act = Act::Hang(h);
        let Some(s) = self.hold_at(c, h) else { return self.fall(None) };
        if c.i.slide.pressed || c.i.crouch.pressed || c.i.dodge.pressed {
            self.agility.interrupt();
            self.dodge_buf = 0.0;
            return self.fall(Some(h));
        }
        if self.state == MoveState::LedgeSlip {
            return self.slipping(c, h);
        }
        let stick = c.wall_stick(s.normal);
        if self.jump_buf > 0.0 {
            self.jump_buf = 0.0;
            return self.jump_from(c, h, s, stick);
        }
        let stick = if self.lowering_from.dot(c.i.mv) > 0.18 {
            Vec2::ZERO
        } else {
            self.lowering_from = Vec2::ZERO;
            stick
        };
        match h {
            Hold::Ledge { i, s: at } => self.shimmy(c, i, at, s, stick),
            Hold::Rim { .. } => self.shimmy_rim(c, h, s, stick),
            Hold::Wall { i, u, v } => self.climb(c, i, u, v, stick),
        }
    }
    /// Puts her on the hold; it may have moved with a platform since the last step.
    fn hold_at(&mut self, c: &Ctx, h: Hold) -> Option<Spot> {
        let s = self.spot(c.w, h)?;
        self.blend *= (-c.dt * 16.0).exp();
        self.hold_pos(c.w, h);
        self.yaw = turn(self.yaw, dir_yaw(-s.normal), 14.0 * c.dt);
        Some(s)
    }
    fn hold_pos(&mut self, w: &World, h: Hold) {
        if let Some(s) = self.spot(w, h) {
            self.pos = s.feet + self.blend
        }
    }
    /// Drops from whatever she holds.
    fn fall(&mut self, from: Option<Hold>) {
        if let Some(Hold::Ledge { i, .. }) = from {
            self.skip = Some((i, 0.8))
        }
        self.let_go();
        (self.vel, self.no_grab, self.peak, self.jumped, self.blend) = (Vec3::ZERO, 0.3, self.pos.y, false, Vec3::ZERO);
        self.set(MoveState::Fall);
    }
    fn slipping(&mut self, c: &mut Ctx, h: Hold) {
        if c.i.interact.pressed || c.i.jump.pressed {
            self.jump_buf = 0.0;
            self.plant(c, h);
            c.sfx(Sfx::LedgeGrab, self.pos + Vec3::Y * HANG_DROP);
            return self.set(MoveState::LedgeHang);
        }
        if self.t > SLIP_TIME * self.comfort.kit.grip {
            c.sfx(Sfx::Slip, self.pos);
            self.fall(Some(h))
        }
    }

    fn shimmy(&mut self, c: &mut Ctx, i: usize, at: f32, s: Spot, stick: Vec2) {
        self.up_held = if stick.y > 0.6 && stick.x.abs() < 0.5 { self.up_held + c.dt } else { 0.0 };
        if self.up_held > 0.3 && self.t > 0.3 && self.pull_up(c, Hold::Ledge { i, s: at }) {
            return;
        }
        let moving = stick.x.abs() > 0.35;
        let side = stick.x.signum();
        let l = c.w.ledges[i];
        // The ledge may run either way relative to her right hand.
        let sign = side * right_of(-l.normal).dot((l.b - l.a).normalize_or_zero()).signum();
        let mut speed = 0.0;
        if moving {
            let next = Self::clamp_hold(c.w, Hold::Ledge { i, s: at + sign * SHIMMY * stick.x.abs() * c.dt });
            let free = next != Hold::Ledge { i, s: at } && self.spot(c.w, next).is_some_and(|s| Self::fits(c.ph, s));
            if free {
                self.act = Act::Hang(next);
                self.hold_pos(c.w, next);
                speed = SHIMMY * side
            } else if let Some(p) =
                self.corner(c, i, sign, s).or_else(|| self.near(c, Hold::Ledge { i, s: at }, s, right_of(-s.normal) * side))
            {
                return self.start_path(p, MoveState::LedgeShimmy, side);
            }
        }
        self.anim.shimmy = if speed != 0.0 { side } else { 0.0 };
        self.swap(if speed != 0.0 { MoveState::LedgeShimmy } else { MoveState::LedgeHang });
        self.limbs_follow(c, Hold::Ledge { i, s: at }, right_of(-s.normal) * speed);
    }
    /// Along an edge that nobody marked: her hands feel for it step by step, around corners and curves.
    fn shimmy_rim(&mut self, c: &mut Ctx, h: Hold, s: Spot, stick: Vec2) {
        self.up_held = if stick.y > 0.6 && stick.x.abs() < 0.5 { self.up_held + c.dt } else { 0.0 };
        if self.up_held > 0.3 && self.t > 0.3 && self.pull_up(c, h) {
            return;
        }
        let side = stick.x.signum();
        let mut speed = 0.0;
        if stick.x.abs() > 0.35 {
            let along = right_of(-s.normal) * side;
            let level = HANG_DROP - 0.12..HANG_DROP + 0.12;
            let at = |h: Hold| self.spot(c.w, h).filter(|s| Self::fits(c.ph, *s)).map(|t| (h, t));
            // There has to be something to hold for the leading hand too.
            let hand = self.rim(c, s.feet + along * HAND_ROOM, -s.normal, level.clone()).is_some();
            let next = self.rim(c, s.feet + along * SHIMMY * stick.x.abs() * c.dt, -s.normal, level.clone()).filter(|_| hand).and_then(at);
            if let Some((next, _)) = next {
                self.act = Act::Hang(next);
                self.hold_pos(c.w, next);
                speed = SHIMMY * side
            } else {
                let wall = s.feet - s.normal * WALL_GAP;
                let outer = wall + along * (HAND_ROOM + WALL_GAP + 0.12) - s.normal * HAND_ROOM;
                let turned = [(s.feet, along, 0.0), (outer, -along, 0.22)].into_iter().find_map(|(feet, dir, arc)| {
                    let (to, t) = self.rim(c, feet, dir, level.clone()).and_then(at)?;
                    // Round the corner and not back to where she is.
                    (t.normal.dot(s.normal) < 0.7).then_some(Path {
                        from: self.pos,
                        yaw: self.yaw,
                        to,
                        t: 0.0,
                        dur: 0.42,
                        arc: (s.normal + t.normal).normalize_or_zero() * arc,
                    })
                });
                if let Some(p) = turned.or_else(|| self.near(c, h, s, along)) {
                    return self.start_path(p, MoveState::LedgeShimmy, side);
                }
            }
        }
        self.anim.shimmy = if speed != 0.0 { side } else { 0.0 };
        self.swap(if speed != 0.0 { MoveState::LedgeShimmy } else { MoveState::LedgeHang });
        self.limbs_follow(c, h, right_of(-s.normal) * speed);
    }
    fn swap(&mut self, s: MoveState) {
        if self.state != s {
            self.set(s)
        }
    }

    /// Ledge that continues around the corner at the end `sign` points to.
    fn corner(&self, c: &Ctx, i: usize, sign: f32, s: Spot) -> Option<Path> {
        let l = c.w.ledges[i];
        let axis = (l.b - l.a).normalize_or_zero() * sign;
        let end = if sign > 0.0 { l.b } else { l.a };
        // A ledge that runs into another wall ends for her where that wall starts.
        let hands = s.feet + Vec3::Y * HANG_DROP - l.normal * WALL_GAP;
        let end = if (hands - end).dot(axis).abs() > 0.8 { hands + axis * WALL_GAP } else { end };
        c.w.ledges.iter().enumerate().filter(|(j, _)| *j != i).find_map(|(j, k)| {
            let (dir, len) = ((k.b - k.a).normalize_or_zero(), k.a.distance(k.b));
            let near = (end - k.a).dot(dir).clamp(0.0, len);
            if (k.a + dir * near).distance(end) > 0.45 {
                return None;
            }
            let (facing, along) = (k.normal.dot(axis), dir.dot(l.normal).signum());
            let offset = if facing > 0.3 {
                -along * HAND_ROOM
            } else if facing < -0.3 {
                along * (WALL_GAP + 0.06)
            } else if l.normal.dot(k.normal) > 0.7 {
                dir.dot(axis).signum() * HAND_ROOM
            } else {
                return None;
            };
            let to = Self::clamp_hold(c.w, Hold::Ledge { i: j, s: near + offset });
            let t = self.spot(c.w, to)?;
            if !Self::fits(c.ph, t) {
                return None;
            }
            let arc = if facing > 0.3 { (l.normal + k.normal).normalize_or_zero() * 0.22 } else { Vec3::ZERO };
            Some(Path { from: self.pos, yaw: self.yaw, to, t: 0.0, dur: 0.42, arc })
        })
    }
    /// Next hold an arm away, reachable without jumping.
    fn near(&self, c: &Ctx, from: Hold, s: Spot, dir: Vec3) -> Option<Path> {
        let to = self.best_hold(c, from, s, dir, 0.35..1.0, -0.4..0.5)?;
        Some(Path { from: self.pos, yaw: self.yaw, to, t: 0.0, dur: 0.4, arc: s.normal * 0.06 })
    }

    fn climb(&mut self, c: &mut Ctx, i: usize, u: f32, v: f32, stick: Vec2) {
        let l = c.w.walls[i];
        let stick = if stick.length() < 0.25 { Vec2::ZERO } else { stick };
        let at = Hold::Wall { i, u, v };
        let Some(from) = self.spot(c.w, at) else { return };
        let go = |du: f32, dv: f32| {
            let h = Self::clamp_hold(c.w, Hold::Wall { i, u: u + du, v: v + dv });
            self.spot(c.w, h).filter(|s| Self::fits(c.ph, *s)).map(|_| h)
        };
        // An overhanging rim may stop her head a little before the top.
        let at_top = v > l.half_h - 1.45 || (v > l.half_h - 2.0 && go(0.0, 0.05).is_none());
        if stick.y > 0.5 && at_top && self.pull_up(c, self.ledge_on_top(c.w, i, from).unwrap_or(at)) {
            return;
        }
        if stick.y < -0.4
            && let Some(g) = c.ph.ray(from.feet + Vec3::Y * 0.3, Vec3::NEG_Y, 0.36)
        {
            self.let_go();
            self.pos.y = g.point.y;
            (self.grounded, self.peak) = (true, self.pos.y);
            return self.set(MoveState::Ground);
        }
        let go = |du: f32, dv: f32| {
            let h = Self::clamp_hold(c.w, Hold::Wall { i, u: u + du, v: v + dv });
            self.spot(c.w, h).filter(|s| Self::fits(c.ph, *s)).map(|_| h)
        };
        let pace = CLIMB * self.comfort.climb();
        let (du, dv) = (stick.x * pace * 0.85 * c.dt, stick.y * pace * c.dt);
        let next = go(du, dv).or_else(|| go(0.0, dv)).or_else(|| go(du, 0.0)).unwrap_or(at);
        let vel = self.spot(c.w, next).map_or(Vec3::ZERO, |s| (s.feet - from.feet) / c.dt);
        if vel.length() < 0.05 && stick != Vec2::ZERO {
            let dir = right_of(-l.normal) * stick.x + Vec3::Y * stick.y;
            if let Some(p) = self.near(c, at, from, dir.normalize()) {
                return self.start_path(p, MoveState::WallClimb, 0.0);
            }
        }
        self.act = Act::Hang(next);
        self.hold_pos(c.w, next);
        self.vel = vel;
        self.anim.shimmy = stick.x.clamp(-1.0, 1.0);
        self.limbs_follow(c, next, vel);
    }

    /// Climbable ledge along the top of a wall.
    fn ledge_on_top(&self, w: &World, i: usize, s: Spot) -> Option<Hold> {
        let top = (s.feet - s.normal * WALL_GAP).with_y(w.walls[i].center.y + w.walls[i].half_h);
        (0..w.ledges.len()).filter(|k| w.ledges[*k].top).map(|k| Self::on_ledge(w, k, top)).find(|h| {
            self.spot(w, *h)
                .is_some_and(|l| l.normal.dot(s.normal) > 0.7 && (l.feet + Vec3::Y * HANG_DROP - l.normal * WALL_GAP).distance(top) < 0.5)
        })
    }

    fn pull_up(&mut self, c: &mut Ctx, h: Hold) -> bool {
        let Some(m) = self.mantle_from(c, h, self.pos) else { return false };
        c.sfx(Sfx::Climb, self.pos);
        self.act = Act::Mantle(m);
        self.up_held = 0.0;
        self.set(MoveState::LedgeClimb);
        true
    }
    /// Way up to the platform above the hold, if she fits there at least crouching.
    fn mantle_from(&self, c: &Ctx, h: Hold, from: Vec3) -> Option<Mantle> {
        let s = self.spot(c.w, h)?;
        let edge = match h {
            Hold::Ledge { i, .. } => {
                if !c.w.ledges[i].top {
                    return None;
                }
                s.feet.y + HANG_DROP
            }
            Hold::Wall { i, v, .. } => {
                let l = c.w.walls[i];
                if !l.top_exit || v < l.half_h - 2.0 {
                    return None;
                }
                l.center.y + l.half_h
            }
            Hold::Rim { at, .. } => at.y,
        };
        // The floor may lie a little lower behind a parapet, which she climbs over.
        [0.08, 0.4].into_iter().find_map(|deep| {
            let top = (s.feet - s.normal * (WALL_GAP + RADIUS + deep)).with_y(edge);
            let floor = c.ph.ray(top + Vec3::Y * 0.6, Vec3::NEG_Y, 1.15).filter(|g| g.normal.y > 0.6)?;
            let to = top.with_y(floor.point.y);
            let over = (edge - to.y).max(0.0);
            (over > 0.2 || deep < 0.1).then_some(())?;
            c.ph.capsule_free(to, RADIUS * 0.9, CROUCH_HEIGHT).then(|| Mantle {
                from,
                to,
                normal: s.normal,
                over,
                t: 0.0,
                dur: 0.42 + 0.2 * (to.y - from.y).clamp(0.0, 2.2),
            })
        })
    }
    fn mantle(&mut self, c: &mut Ctx, mut m: Mantle) {
        m.t += c.dt;
        let k = m.t / m.dur;
        let (up, forward) = (smooth(k / 0.68), smooth((k - 0.42) / 0.58));
        let before = self.pos;
        self.pos = m.from.lerp(m.to, forward).with_y(m.from.y.lerp(m.to.y + m.over, up) - m.over * smooth((k - 0.78) / 0.22));
        self.vel = (self.pos - before) / c.dt;
        self.yaw = turn(self.yaw, dir_yaw(-m.normal), 14.0 * c.dt);
        self.act = Act::Mantle(m);
        if k < 1.0 {
            return;
        }
        self.let_go();
        self.pos = m.to;
        (self.grounded, self.peak, self.crouching) = (true, self.pos.y, true);
        self.stand(c);
        // Keeps the flow when the stick is still pushed.
        self.vel = -m.normal * if c.wish.dot(-m.normal) > 0.5 { RUN * 0.5 } else { 0.0 };
        self.set(MoveState::Ground);
    }

    /// Jump while hanging: up, sideways or back, helped towards a hold when there is one.
    fn jump_from(&mut self, c: &mut Ctx, h: Hold, s: Spot, stick: Vec2) {
        let right = right_of(-s.normal);
        if stick.x.abs() > 0.5 && stick.x.abs() > stick.y.abs() {
            let dir = right * stick.x.signum();
            if let Some(to) = self.best_hold(c, h, s, dir, 0.6..3.5, -2.2..1.55) {
                return self.leap(c, to, s);
            }
            return self.launch(c, h, dir * 4.4 + s.normal * 0.6 + Vec3::Y * 4.8);
        }
        if stick.y > -0.4 {
            if self.pull_up(c, h) {
                return;
            }
            let above = || self.rim(c, s.feet, -s.normal, HANG_DROP + 0.5..HANG_DROP + 1.9).filter(|h| self.spot(c.w, *h).is_some_and(|s| Self::fits(c.ph, s)));
            if let Some(to) = self.best_hold(c, h, s, Vec3::Y, 0.5..2.3, 0.0..0.0).or_else(above) {
                return self.leap(c, to, s);
            }
            if let Hold::Wall { i, u, v } = h {
                let to = Self::clamp_hold(c.w, Hold::Wall { i, u, v: v + 1.0 });
                if self.spot(c.w, to).is_some_and(|t| t.feet.y > s.feet.y + 0.2 && Self::fits(c.ph, t)) {
                    return self.leap(c, to, s);
                }
            }
            // Nothing above: a plain jump away needs an explicit pull back, so she does not leap into the void by accident.
            if stick.y > 0.3 || !matches!(h, Hold::Wall { .. }) {
                return;
            }
        }
        if let Some(to) = self.best_hold(c, h, s, s.normal, 1.0..5.0, -2.4..1.2) {
            return self.leap(c, to, s);
        }
        self.launch(c, h, s.normal * 5.0 + Vec3::Y * 5.2);
    }
    /// Leaves the hold with a free jump.
    fn launch(&mut self, c: &mut Ctx, from: Hold, v: Vec3) {
        self.fall(Some(from));
        self.vel = v;
        self.yaw = dir_yaw(v);
        self.no_grab = 0.2;
        self.take_off(MoveState::Jump);
        self.jumped = false;
        c.sfx(Sfx::Jump, self.pos);
    }

    /// Best hold in direction `dir` (a unit vector, or up) from a hanging spot: `along` metres that way, `rise` metres of height.
    fn best_hold(&self, c: &Ctx, from: Hold, s: Spot, dir: Vec3, along: std::ops::Range<f32>, rise: std::ops::Range<f32>) -> Option<Hold> {
        let vertical = dir.y > 0.9;
        let back = dir.dot(s.normal) > 0.7;
        let aim = s.feet + dir * if vertical { 1.4 } else { 1.0 };
        let ledges = (0..c.w.ledges.len()).map(|i| Self::on_ledge(c.w, i, if back { s.feet } else { aim }));
        let walls = (0..c.w.walls.len()).map(|i| Self::on_wall(c.w, i, aim));
        let mut best: Option<(f32, Hold)> = None;
        for h in ledges.chain(walls) {
            let same = match (h, from) {
                (Hold::Ledge { i, .. }, Hold::Ledge { i: j, .. }) | (Hold::Wall { i, .. }, Hold::Wall { i: j, .. }) => i == j,
                _ => false,
            };
            if same {
                continue;
            }
            let Some(t) = self.spot(c.w, h) else { continue };
            let d = t.feet - s.feet;
            let (a, off) = (d.dot(dir), if vertical { flat(d).length() } else { flat(d - dir * d.dot(dir)).length() });
            if !along.contains(&a) || off > if vertical { 0.9 } else { 1.3 } || (!vertical && !rise.contains(&d.y)) {
                continue;
            }
            let turned = t.normal.dot(s.normal);
            if if back { turned > -0.3 } else { turned < if vertical { 0.5 } else { -0.2 } } {
                continue;
            }
            // Around a corner is where shimmying leads; a leap prefers what faces the same way.
            let score = a + off * 1.5 + d.y.abs() * if vertical { 0.0 } else { 0.5 } + if back { 0.0 } else { (1.0 - turned) * 2.5 };
            if best.is_some_and(|b| b.0 <= score) || !Self::fits(c.ph, t) {
                continue;
            }
            let (from, to) = (s.feet + s.normal * 0.25 + Vec3::Y * 1.2, t.feet + t.normal * 0.25 + Vec3::Y * 1.2);
            if Self::clear(c.ph, from, to) {
                best = Some((score, h))
            }
        }
        best.map(|b| b.1)
    }
    fn leap(&mut self, c: &mut Ctx, to: Hold, s: Spot) {
        let Some(t) = self.spot(c.w, to) else { return };
        let d = t.feet - self.pos;
        let arc = Vec3::Y * (0.25 + flat(d).length() * 0.12) + if t.normal.dot(s.normal) > 0.5 { s.normal * 0.2 } else { Vec3::ZERO };
        c.sfx(Sfx::Jump, self.pos);
        self.start_path(Path { from: self.pos, yaw: self.yaw, to, t: 0.0, dur: 0.28 + d.length() * 0.095, arc }, MoveState::Jump, 0.0);
    }
    fn start_path(&mut self, p: Path, s: MoveState, shimmy: f32) {
        self.act = Act::Travel(p);
        self.anim.shimmy = shimmy;
        self.blend = Vec3::ZERO;
        self.swap(s);
        if s == MoveState::Jump {
            self.t = 0.0
        }
    }
    fn travel(&mut self, c: &mut Ctx, mut p: Path) {
        let Some(s) = self.spot(c.w, p.to) else { return self.fall(None) };
        p.t += c.dt;
        let k = (p.t / p.dur).min(1.0);
        let jumping = self.state == MoveState::Jump;
        let before = self.pos;
        if self.state == MoveState::LedgeHang {
            // Turn across the sill first. A straight diagonal would pass through the wall.
            let out = smooth((k / 0.57).min(1.));
            let down = smooth(((k - 0.38) / 0.62).max(0.));
            self.pos = p.from.lerp(s.feet, out).with_y(p.from.y + (s.feet.y - p.from.y) * down);
        } else {
            self.pos = p.from.lerp(s.feet, if jumping { k } else { smooth(k) }) + p.arc * (4.0 * k * (1.0 - k));
        }
        self.vel = (self.pos - before) / c.dt;
        let yaw = if jumping && k < 0.7 && flat(self.vel).length() > 2.0 { dir_yaw(self.vel) } else { dir_yaw(-s.normal) };
        self.yaw = if jumping { turn(self.yaw, yaw, 13.0 * c.dt) } else { wrap(p.yaw + wrap(yaw - p.yaw) * smooth(k)) };
        self.act = Act::Travel(p);
        if !jumping {
            self.limbs_follow(c, p.to, Vec3::ZERO)
        }
        if k >= 1.0 {
            let slippery = matches!(p.to, Hold::Ledge { i, .. } if c.w.ledges[i].slippery);
            if jumping || slippery {
                self.grab(c, p.to)
            } else {
                self.act = Act::Hang(p.to);
                self.set(if matches!(p.to, Hold::Wall { .. }) { MoveState::WallClimb } else { MoveState::LedgeHang });
            }
        }
    }

    // ---------- Hands and feet on ledges and walls ----------
    /// Ideal places of [left hand, right hand, left foot, right foot].
    fn grips(&self, c: &Ctx, h: Hold) -> [Vec3; 4] {
        let Some(s) = self.spot(c.w, h) else { return [self.pos; 4] };
        // Ledges stick out of the wall: the feet reach further back than the hands.
        let recess = c.ph.ray(s.feet + Vec3::Y * 0.36, -s.normal, WALL_GAP + 0.4).map_or(0.0, |h| (h.t - WALL_GAP).max(0.0));
        let (right, wall) = (right_of(-s.normal), s.feet - s.normal * WALL_GAP);
        let at = |x: f32, y: f32, out: f32| wall + right * x + Vec3::Y * y + s.normal * out;
        match h {
            Hold::Ledge { .. } | Hold::Rim { .. } => {
                [at(-0.2, HANG_DROP, 0.0), at(0.2, HANG_DROP, 0.0), at(-0.13, 0.42, 0.06 - recess), at(0.13, 0.3, 0.06 - recess)]
            }
            Hold::Wall { .. } => [at(-0.24, 1.72, 0.03), at(0.24, 1.6, 0.03), at(-0.16, 0.3, 0.06), at(0.16, 0.45, 0.06)],
        }
    }
    fn plant(&mut self, c: &Ctx, h: Hold) {
        let g = self.grips(c, h);
        for (l, p) in self.limbs.iter_mut().zip(g) {
            l.place(p)
        }
    }
    /// Steps the limb that is furthest behind, one of each diagonal pair at a time.
    fn limbs_follow(&mut self, c: &mut Ctx, h: Hold, vel: Vec3) {
        let ideal = self.grips(c, h);
        let normal = self.spot(c.w, h).map_or(Vec3::Z, |s| s.normal);
        let lead = vel.normalize_or_zero() * 0.17;
        for k in 0..4 {
            let mate = [1, 0, 3, 2][k];
            let behind = self.limbs[k].at.distance(ideal[k]);
            // At rest they come back only from awkward places.
            let limit = if vel == Vec3::ZERO { 0.24 } else { 0.2 };
            if behind > 0.9 {
                self.limbs[k].place(ideal[k])
            } else if !self.limbs[k].moving() && !self.limbs[mate].moving() && behind > limit {
                self.limbs[k].step(ideal[k] + lead);
                if k < 2 {
                    c.sfx(Sfx::Climb, ideal[k])
                }
            }
        }
        for l in &mut self.limbs {
            l.update(c.dt, normal)
        }
    }

    // ---------- Poles ----------
    fn find_pole(&self, c: &Ctx) -> Option<Swing> {
        if self.vel.y > 4.0 {
            return None;
        }
        let hands = self.body() + Vec3::Y * ARMS_UP;
        c.w.poles.iter().enumerate().find_map(|(i, p)| {
            let (axis, len) = ((p.b - p.a).normalize_or_zero(), p.a.distance(p.b));
            let s = (hands - p.a).dot(axis);
            if s < -0.2 || s > len + 0.2 {
                return None;
            }
            let room = 0.3f32.min(len * 0.5);
            let d = p.a + axis * s.clamp(0.0, len) - hands;
            if flat(d).length() > 0.8 || !(-0.9..0.5).contains(&d.y) {
                return None;
            }
            let across = flat(axis.cross(Vec3::Y)).normalize_or(Vec3::Z);
            let way = if flat(self.vel).length() > 1.0 { self.vel } else { yaw_dir(self.yaw) };
            let dir = across * if across.dot(way) < 0.0 { -1.0 } else { 1.0 };
            Some(Swing {
                i,
                s: s.clamp(room, len - room),
                dir,
                angle: (-d.dot(dir) / ARMS_UP).clamp(-1.0, 1.0).asin(),
                speed: self.vel.dot(dir) / ARMS_UP,
                launch: false,
            })
        })
    }
    /// Way from the centre of the body to a comfortable grab of the next pole in the direction of the swing.
    fn next_pole(&self, w: &World, s: Swing) -> Option<Vec3> {
        let hands = self.body() + Vec3::Y * ARMS_UP;
        let from = w.poles.get(s.i)?;
        let here = from.a + (from.b - from.a).normalize_or_zero() * s.s;
        w.poles
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != s.i)
            .filter_map(|(_, p)| {
                let (axis, len) = ((p.b - p.a).normalize_or_zero(), p.a.distance(p.b));
                let q = p.a + axis * (here - p.a).dot(axis).clamp(0.3f32.min(len * 0.5), (len - 0.3).max(len * 0.5));
                let d = q - here;
                let side = flat(d - s.dir * d.dot(s.dir)).length();
                ((1.5..5.6).contains(&d.dot(s.dir)) && side < 1.0 && (-3.0..1.6).contains(&d.y)).then_some(q - hands)
            })
            .min_by(|a, b| a.length().total_cmp(&b.length()))
    }
    fn grab_pole(&mut self, c: &mut Ctx, s: Swing) {
        let body = self.body();
        self.act = Act::Pole(s);
        (self.grounded, self.crouching) = (false, false);
        self.set(MoveState::PoleSwing);
        self.place_on_pole(c.w, s);
        self.blend = body - self.body();
        self.pos += self.blend;
        c.sfx(Sfx::LedgeGrab, body + Vec3::Y * ARMS_UP);
    }
    fn place_on_pole(&mut self, w: &World, s: Swing) -> Option<Vec3> {
        let p = w.poles.get(s.i)?;
        let axis = (p.b - p.a).normalize_or_zero();
        let up = Vec3::Y * s.angle.cos() - s.dir * s.angle.sin();
        self.tilt = Quat::from_rotation_arc(Vec3::Y, up);
        self.pos = p.a + axis * s.s - up * ARMS_UP;
        Some(axis)
    }
    fn pole(&mut self, c: &mut Ctx, mut s: Swing) {
        self.blend *= (-c.dt * 16.0).exp();
        let Some(axis) = self.place_on_pole(c.w, s) else { return self.fall(None) };
        self.pos += self.blend;
        self.yaw = turn(self.yaw, dir_yaw(s.dir), 12.0 * c.dt);
        if c.i.slide.pressed || c.i.crouch.pressed || c.i.dodge.pressed {
            self.agility.interrupt();
            self.dodge_buf = 0.0;
            return self.fall(None);
        }
        if self.jump_buf > 0.0 {
            self.jump_buf = 0.0;
            s.launch = true
        }
        // Turning around keeps the motion, seen from the other side.
        if c.wish.dot(s.dir) < -0.6 && s.angle.abs() < 0.5 {
            (s.dir, s.angle, s.speed) = (-s.dir, -s.angle, -s.speed)
        }
        if s.launch && s.speed > 0.0 && s.angle > 0.3 {
            (self.vel, self.guided) = match self.next_pole(c.w, s) {
                Some(d) => {
                    let t = (flat(d).length() / 5.4).max(0.5);
                    (lob(d, t), t)
                }
                None => (s.dir * 6.0 + Vec3::Y * 6.0, 0.0),
            };
            self.no_grab = 0.3;
            self.act = Act::Free;
            self.take_off(MoveState::Jump);
            self.jumped = false;
            return c.sfx(Sfx::Jump, self.pos);
        }
        // Pumps energy in or out until the swing reaches the height the player asks for.
        let height = if s.launch || c.wish.dot(s.dir).abs() > 0.3 { 1.1f32 } else { 0.55 };
        let energy = 0.5 * s.speed * s.speed + POLE_STIFF * (1.0 - s.angle.cos());
        let goal = POLE_STIFF * (1.0 - height.cos());
        s.speed += (-POLE_STIFF * s.angle.sin() + ((goal - energy) * 1.4).clamp(-6.0, 6.0) * if s.speed < 0.0 { -1.0 } else { 1.0 }) * c.dt;
        s.angle = (s.angle + s.speed * c.dt).clamp(-1.5, 1.5);
        let len = c.w.poles[s.i].a.distance(c.w.poles[s.i].b);
        let room = 0.3f32.min(len * 0.5);
        s.s = (s.s + c.wish.dot(axis) * 0.9 * c.dt).clamp(room, len - room);
        self.vel = (s.dir * s.angle.cos() + Vec3::Y * s.angle.sin()) * s.speed * ARMS_UP;
        self.peak = self.pos.y;
        self.act = Act::Pole(s);
    }

    // ---------- Grapple ----------
    /// Nearest anchor in front of the camera, above her and in sight.
    fn find_grapple(&self, c: &Ctx) -> Option<Vec3> {
        let chest = self.chest();
        let current = if let Act::Rope(r) = self.act { Some(r.anchor) } else { None };
        let score = |p: Vec3| {
            let d = p - chest;
            let front = flat(d).normalize_or(c.cam).dot(c.cam);
            let valid = d.length() <= GRAPPLE_RANGE && d.y > 1.2 && front > 0.1 && current.is_none_or(|a| a.distance(p) > 0.1);
            valid.then(|| d.length() * (1.6 - 0.6 * front))
        };
        let mut found: Vec<_> = c.w.grapples.iter().filter_map(|g| Some((score(g.pos)?, g.pos))).collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|f| f.1).find(|p| {
            let d = *p - chest;
            c.ph.ray(chest, d, d.length()).is_none_or(|h| h.t > d.length() - 0.7)
        })
    }
    fn throw_rope(&mut self, c: &mut Ctx, anchor: Vec3) {
        let hands = self.body() + Vec3::Y * CENTER;
        let far = (anchor - hands).length();
        let designed = c.w.grapples.iter().find(|g| g.pos.distance(anchor) < 0.1).map_or(far, |g| g.rope);
        // The arc must clear the ground under the anchor.
        let floor = c.ph.ray(anchor - Vec3::Y * 0.8, Vec3::NEG_Y, 40.0).map_or(f32::MAX, |h| h.t + 0.8 - CENTER - 0.4);
        let goal = if designed > 0.5 { designed } else { far }.min(floor).min(far).max(1.5);
        if self.grounded {
            self.vel.y = 3.2;
            self.pos.y += 0.02
        }
        self.act = Act::Rope(Rope { anchor, len: far, goal, taut: false, grounded: 0.0 });
        self.rope = Some(anchor);
        self.crouching = false;
        self.grounded = false;
        self.jump_buf = 0.0;
        self.set(MoveState::GrappleSwing);
        c.sfx(Sfx::Grapple, self.chest());
    }
    /// Pendulum of the centre of mass: free flight, then the rope pulls it back onto the sphere without stealing energy.
    fn swing(&mut self, c: &mut Ctx, mut r: Rope) {
        let center = self.body() + Vec3::Y * CENTER;
        if self.jump_buf > 0.0 {
            self.jump_buf = 0.0;
            return self.release(c, true);
        }
        if c.i.slide.pressed {
            self.agility.interrupt();
            return self.fall(None);
        }
        if c.i.crouch.pressed || c.i.dodge.pressed {
            self.dodge_buf = 0.0;
            return self.release(c, false);
        }
        r.len = (r.len - 7.0 * c.dt).max(r.goal);
        let out = (center - r.anchor).normalize_or(Vec3::NEG_Y);
        let tangent = |v: Vec3| v - out * v.dot(out);
        let mut acc = Vec3::NEG_Y * G_UP;
        // Pumping works with the motion and only below 70 degrees; across it the stick turns the plane of the swing.
        let pump = tangent(c.wish);
        if out.y < -0.34 {
            acc += pump * if pump.dot(self.vel) >= -0.5 { 2.8 } else { 2.2 }
        }
        if c.wish == Vec3::ZERO {
            self.vel *= 1.0 - 0.12 * c.dt
        }
        let v = self.vel + acc * c.dt;
        let mut next = center + (self.vel + v) * 0.5 * c.dt;
        self.vel = v;
        let away = next - r.anchor;
        r.taut = away.length() >= r.len;
        if r.taut {
            let n = away.normalize();
            next = r.anchor + n * r.len;
            let (speed, outward) = (self.vel.length(), self.vel.dot(n));
            // On a taut rope only the direction changes. The first pull does lose the outward speed, and what already goes
            // inwards stays.
            if outward > 0.0 {
                let along = self.vel - n * outward;
                self.vel = if outward < speed * 0.2 { along.normalize_or_zero() * speed } else { along };
            }
        }
        let m = c.ph.move_capsule(center - Vec3::Y * CENTER, RADIUS, HEIGHT, next - center, false);
        if let Some(n) = m.wall {
            self.vel -= n * self.vel.dot(n).min(0.0) * 1.25
        }
        if m.ceiling {
            self.vel.y = self.vel.y.min(0.0)
        }
        r.grounded = if m.grounded {
            self.vel.y = self.vel.y.max(0.0);
            r.grounded + c.dt
        } else {
            0.0
        };
        self.vel = self.vel.clamp_length_max(16.0);
        let feet = m.pos;
        let up = (r.anchor - feet - Vec3::Y * CENTER).normalize_or(Vec3::Y);
        let k = 1.0 - (-c.dt * 9.0).exp();
        self.tilt_to(feet, self.tilt.slerp(Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(up, 0.9).normalize_or(Vec3::Y)), k));
        self.peak = feet.y;
        let goal = if c.wish.length() > 0.3 { c.wish } else { flat(self.vel) };
        if goal.length() > 0.5 {
            self.yaw = turn(self.yaw, dir_yaw(goal), 5.0 * c.dt)
        }
        self.act = Act::Rope(r);
        if r.grounded > 0.15 && self.t > 0.5 {
            self.release(c, false);
            self.surface = m.surface;
            self.land(c)
        }
    }
    fn release(&mut self, c: &mut Ctx, boost: bool) {
        self.let_go();
        if boost {
            let way = flat(self.vel).normalize_or(yaw_dir(self.yaw));
            // The boost helps slow swings; it never turns a fast one into a missile.
            let speed = flat(self.vel).length();
            self.vel = (way * (speed + 1.4).min(speed.max(7.5))).with_y((self.vel.y + 2.6).clamp(3.4, 6.2));
            c.sfx(Sfx::GrappleRelease, self.pos);
        }
        self.no_grab = 0.12;
        self.take_off(MoveState::Jump);
        self.jumped = false;
    }
    /// Changes the tilt around the centre of mass instead of the feet.
    fn tilt_to(&mut self, feet: Vec3, tilt: Quat) {
        self.tilt = tilt;
        self.pos = feet + (Vec3::Y - tilt * Vec3::Y) * CENTER
    }

    // ---------- Blocks and usables ----------
    fn interact(&mut self, c: &mut Ctx) -> bool {
        if let Some(k) = self.find_usable(c.w, c.ph) {
            let u = c.w.usables[k];
            self.act = Act::Use { id: u.id, kind: u.kind, done: false };
            self.vel = Vec3::ZERO;
            self.set(if matches!(u.kind, UseKind::Inscription(_)) { MoveState::Ground } else { MoveState::Interact });
            return true;
        }
        let Some((id, normal)) = self.find_block(c.w) else { return false };
        self.act = Act::Push { id, normal, sound: 0.0 };
        self.vel = Vec3::ZERO;
        self.set(MoveState::Push);
        true
    }
    fn find_usable(&self, w: &World, ph: &Physics) -> Option<usize> {
        // Wherever she looks: she turns towards it by herself.
        const REACH: f32 = 1.9;
        let near = |u: &crate::world::Usable| {
            let d = flat(u.pos - self.pos).length();
            if !u.enabled || (u.pos.y - self.pos.y).abs() >= 1.8 || d >= REACH {
                return None;
            }
            if matches!(w.chapter(), crate::chapter::Chapter::Harbour | crate::chapter::Chapter::Necropolis | crate::chapter::Chapter::Canopy | crate::chapter::Chapter::Pass | crate::chapter::Chapter::Roots | crate::chapter::Chapter::Mine | crate::chapter::Chapter::Basalt | crate::chapter::Chapter::Orrery | crate::chapter::Chapter::Lagoon | crate::chapter::Chapter::Keep) {
                let line = u.pos + Vec3::Y * 0.9 - self.chest();
                if line.length() > 0.2 && ph.ray(self.chest(), line, line.length() - 0.18).is_some() {
                    return None;
                }
            }
            Some(d)
        };
        w.usables.iter().enumerate().filter_map(|(k, u)| Some((k, near(u)?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|k| k.0)
    }
    /// Block in front of her and the normal of the face she would push.
    fn find_block(&self, w: &World) -> Option<(u32, Vec3)> {
        let forward = yaw_dir(self.yaw);
        w.blocks.iter().filter(|b| !w.block_latched(b.id)).find_map(|b| {
            let d = self.pos - b.pos;
            let normal = if d.x.abs() - b.half.x > d.z.abs() - b.half.z { Vec3::X * d.x.signum() } else { Vec3::Z * d.z.signum() };
            let (gap, side) =
                (d.dot(normal) - b.half.dot(normal.abs()), d.dot(right_of(normal)).abs() - b.half.dot(right_of(normal).abs()));
            let level = self.pos.y > b.pos.y - b.half.y - 0.3 && self.pos.y < b.pos.y + b.half.y - 0.4;
            (level && gap < 0.75 && side < -0.05 && forward.dot(normal) < -0.6).then_some((b.id, normal))
        })
    }
    fn push(&mut self, c: &mut Ctx, id: u32, normal: Vec3, mut sound: f32) {
        let block = c.w.blocks.iter().copied().find(|b| b.id == id);
        let Some(b) =
            block.filter(|_| !(c.i.interact.pressed || c.i.jump.pressed || c.i.crouch.pressed || c.i.dodge.pressed) || self.t < 0.1)
        else {
            (self.jump_buf, self.dodge_buf) = (0.0, 0.0);
            self.let_go();
            return self.set(MoveState::Ground);
        };
        self.yaw = turn(self.yaw, dir_yaw(-normal), 12.0 * c.dt);
        let along = c.wish.dot(-normal);
        let goal = if along > 0.3 {
            1.35
        } else if along < -0.3 {
            -1.05
        } else {
            0.0
        };
        self.speed += (goal - self.speed).clamp(-5.0 * c.dt, 3.5 * c.dt);
        let mut d = -normal * self.speed * c.dt;
        if self.speed < 0.0 {
            // Pulling needs room behind her first.
            let m = c.ph.move_capsule(self.pos, RADIUS, HEIGHT, d, true);
            d = if m.grounded && (m.pos.y - self.pos.y).abs() < 0.05 {
                normal * flat(m.pos - self.pos).dot(normal).max(0.0)
            } else {
                Vec3::ZERO
            };
        }
        let moved = if d.length() > 1e-5 { c.w.push_block(id, d, c.ph) } else { Vec3::ZERO };
        if d.length() > 1e-5 && moved.length() < d.length() * 0.3 {
            self.speed = 0.0
        }
        // Eases to arm's length of the face, then travels with the block.
        let gap = (self.pos - b.pos).dot(normal) - b.half.dot(normal.abs());
        let settle = normal * (PUSH_GAP - gap).clamp(-1.5 * c.dt, 1.5 * c.dt);
        let height = self.height();
        let from = self.speed;
        let m = self.shift(c, flat(moved) + settle, height);
        self.speed = from;
        self.vel = moved / c.dt;
        if moved.length() > 1e-4 {
            sound -= c.dt;
            if sound <= 0.0 {
                sound = 0.45;
                c.ev.extend([
                    Event::Sfx(Sfx::BlockPush, b.pos),
                    Event::Burst(Burst::Dust, b.pos - Vec3::Y * b.half.y - normal * b.half.dot(normal.abs()), Vec3::Y * 0.2),
                ])
            }
        }
        self.act = Act::Push { id, normal, sound };
        if !m.grounded || (b.pos.y - b.half.y - self.pos.y).abs() > 0.6 {
            self.let_go();
            self.set(MoveState::Fall);
            self.grounded = m.grounded
        }
    }
    fn using(&mut self, c: &mut Ctx, id: u32, kind: UseKind, done: bool) {
        let (trigger, total) = match kind {
            UseKind::Port(_) | UseKind::Tomb(_) | UseKind::Device(_) => (0.34, 0.72),
            UseKind::Inscription(_) => (0.22, 0.54),
            UseKind::Lever => (0.45, 0.95),
            UseKind::Chest => (0.6, 1.2),
            UseKind::Shrine => (0.6, 1.3),
            UseKind::Relic | UseKind::Seed => (1.0, 1.6),
        };
        if let Some(u) = c.w.usables.iter().copied().find(|u| u.id == id) {
            // Walks to the front of the object while the animation starts.
            let front = flat(u.facing).normalize_or(-yaw_dir(self.yaw));
            let gap = flat(u.pos + front * 0.75 - self.pos);
            let height = self.height();
            self.shift(c, toward(Vec3::ZERO, gap, 2.4 * c.dt), height);
            self.face(c.dt, dir_yaw(-front), 12.0);
        }
        if !done && self.t > trigger {
            let first = c.ev.len();
            c.w.use_item(id, c.ev);
            self.act = Act::Use { id, kind, done: true };
            // The ship and the flowering tree send their own completion
            // event at the end of the sequence, including on a skip.
            if kind == UseKind::Relic
                && !matches!(c.w.chapter(), crate::chapter::Chapter::Harbour | crate::chapter::Chapter::Court)
                && !c.ev[first..].iter().any(|e| matches!(e, Event::RelicTaken))
            {
                c.ev.push(Event::RelicTaken)
            }
        }
        if self.t > total {
            self.let_go();
            self.set(if kind == UseKind::Relic && c.w.chapter() != crate::chapter::Chapter::Harbour { MoveState::Victory } else { MoveState::Ground })
        }
    }

    // ---------- End of the step ----------
    fn settle(&mut self, c: &mut Ctx, before: Vec3) {
        // After a swing she straightens up around her centre of mass.
        if !matches!(self.act, Act::Rope(_) | Act::Pole(_)) && self.tilt != Quat::IDENTITY {
            let feet = self.body();
            let k = 1.0 - (-c.dt * if self.grounded { 18.0 } else { 7.0 }).exp();
            let t = self.tilt.slerp(Quat::IDENTITY, k);
            self.tilt_to(feet, if t.angle_between(Quat::IDENTITY) < 0.01 { Quat::IDENTITY } else { t });
        }
        if !matches!(self.act, Act::Push { .. }) {
            let moved = flat(self.body() - before - self.support_delta(c.dt)).length() / c.dt;
            let v = flat(self.vel).length().min(moved.max(0.0) + 0.4);
            self.speed += (v - self.speed) * (1.0 - (-c.dt * 30.0).exp());
            if self.speed < 0.02 {
                self.speed = 0.0
            }
        }
        if c.wish.length() < 0.1 || !self.grounded {
            self.lean *= (-c.dt * 8.0).exp()
        }
        if !(self.pos.is_finite() && self.vel.is_finite()) {
            self.pos = before;
            self.vel = Vec3::ZERO;
            self.tilt = Quat::IDENTITY
        }
        if self.pos.y < c.w.kill_y(self.pos) && self.alive() {
            self.die(c.ev)
        }
    }

    /// The smooth line along the stairs below her, for the picture.
    fn find_line(&mut self, c: &Ctx) {
        use MoveState::*;
        let walking = self.grounded && matches!(self.act, Act::Free) && matches!(self.state, Ground | Land | Guard | Cover | Melee | Haul | Dodge | Slide);
        self.footing.update(c.dt, self.pos, self.vel, self.support_delta(c.dt), walking, c.ph);
        self.lift = self.footing.lift();
    }

    fn find_prompt(&self, c: &Ctx) -> Option<&'static str> {
        match self.act {
            Act::Hang(_) if self.state == MoveState::LedgeSlip => return Some("prompt.recover"),
            Act::Hang(h @ Hold::Rim { .. }) if self.mantle_from(c, h, self.pos).is_some() => return Some("prompt.climb"),
            Act::Hang(Hold::Ledge { i, .. }) if c.w.ledges.get(i).is_some_and(|l| l.top) => return Some("prompt.climb"),
            Act::Pole(_) => return Some("prompt.launch"),
            Act::Rope(_) => return Some("prompt.release_rope"),
            Act::Push { .. } => return Some("prompt.release_block"),
            Act::Free => {}
            _ => return None,
        }
        if self.state == MoveState::Swim || self.grounded && matches!(self.state, MoveState::Ground | MoveState::Land) {
            if let Some(k) = self.find_usable(c.w, c.ph) {
                return Some(match c.w.usables[k].kind {
                    UseKind::Inscription(_) => "prompt.translate",
                    UseKind::Lever => "prompt.lever",
                    UseKind::Chest => "prompt.chest",
                    UseKind::Shrine => "prompt.shrine",
                    UseKind::Port(p) => p.prompt(),
                    UseKind::Tomb(p) => p.prompt(),
                    UseKind::Device(d) => d.prompt,
                    UseKind::Relic if c.w.chapter() == crate::chapter::Chapter::Harbour => "prompt.page",
                    UseKind::Relic if c.w.chapter().open() => "prompt.plant",
                    UseKind::Relic | UseKind::Seed => "prompt.relic",
                });
            }
            if self.find_block(c.w).is_some() {
                return Some("prompt.push");
            }
            if self.wary && self.grounded && c.aim.is_none() && self.find_cover(c.ph, c.wish).is_some() {
                return Some("prompt.cover");
            }
            // Keep the ring visible on the run-up. At rest the edge gets priority.
            if self.grounded && (self.grapple_at.is_none() || self.vel.length() < 1.) && self.descent(c).is_some() {
                return Some("prompt.lower");
            }
        }
        if self.state == MoveState::Cover && c.aim.is_none() {
            return Some("prompt.leave_cover");
        }
        self.grapple_at.map(|_| "prompt.grapple")
    }

    /// `combo` and `fired` belong to `Combat` and are left alone.
    fn support_delta(&self, dt: f32) -> Vec3 {
        if self.grounded { self.carrier * dt } else { Vec3::ZERO }
    }

    fn fill_anim(&mut self, c: &Ctx) {
        let forward = yaw_dir(self.yaw);
        let v = if matches!(self.act, Act::Push { .. }) { forward * self.speed } else { flat(self.vel).normalize_or_zero() * self.speed };
        let on_wall = matches!(self.act, Act::Hang(_)) || (matches!(self.act, Act::Travel(_)) && self.state != MoveState::Jump);
        let (mut hands, mut feet) = (None, None);
        if on_wall {
            hands = Some([self.limbs[0].at, self.limbs[1].at]);
            // Free-hanging ledges have no wall for the feet.
            let wall = c.ph.ray(self.pos + Vec3::Y * 0.36, forward, WALL_GAP + 0.4).is_some();
            if wall {
                feet = Some([self.limbs[2].at, self.limbs[3].at])
            }
        }
        match self.act {
            Act::Mantle(m) if m.t < m.dur * 0.72 => {
                let (e, r) = ((m.to + m.normal * (RADIUS + 0.02)).with_y(m.to.y), right_of(-m.normal) * 0.2);
                hands = Some([e - r, e + r])
            }
            Act::Pole(s) => hands = Self::on_pole(c.w, s),
            Act::Free if self.no_grab <= 0.0 && matches!(self.state, MoveState::Jump | MoveState::Fall) => (hands, feet) = self.about_to_grab(c),
            Act::Travel(p) if self.state == MoveState::Jump && p.dur - p.t < HANDS_OUT => {
                let [a, b, c, d] = self.grips(c, p.to);
                (hands, feet) = (Some([a, b]), Some([c, d]))
            }
            Act::Rope(r) => {
                let at = self.pos + self.tilt * Vec3::Y * ARMS_UP;
                let d = (r.anchor - at).normalize_or(Vec3::Y);
                hands = Some([at - d * 0.12, at + d * 0.06])
            }
            Act::Push { id, normal, .. } => {
                if let Some(b) = c.w.blocks.iter().find(|b| b.id == id) {
                    let face = (self.pos - normal * ((self.pos - b.pos).dot(normal) - b.half.dot(normal.abs())))
                        .with_y(self.pos.y + 1.15f32.min(b.half.y * 2.0 - 0.1));
                    let r = right_of(-normal) * 0.24;
                    hands = Some([face - r, face + r]);
                }
            }
            _ => {}
        }
        let lean = match self.act {
            Act::Rope(_) => (self.vel.dot(right_of(forward)) * 0.05).clamp(-0.4, 0.4),
            _ => self.lean,
        };
        self.anim = AnimInput {
            support_delta: self.support_delta(c.dt),
            tread: self.footing.tread(),
            state: self.state,
            t: self.t,
            speed: self.speed,
            local_vel: vec2(v.dot(right_of(forward)), v.dot(forward)),
            vy: self.vel.y,
            aim: c.aim,
            hands,
            feet,
            combo: self.anim.combo,
            pace: self.anim.pace,
            shimmy: if self.state == MoveState::Lounge { self.seat_side() } else if on_wall { self.anim.shimmy } else { 0.0 },
            lean,
            look_at: if self.state == MoveState::Lounge { None } else { self.look_at(c) },
            fired: self.anim.fired,
            hp: self.hp,
        };
    }
    fn on_pole(w: &World, s: Swing) -> Option<[Vec3; 2]> {
        let p = w.poles.get(s.i)?;
        let axis = (p.b - p.a).normalize_or_zero();
        let (at, r) = (p.a + axis * s.s, axis * 0.17 * right_of(s.dir).dot(axis).signum());
        Some([at - r, at + r])
    }
    /// The hold she will meet in a moment, for hands that are already on their way, and the wall below it for her feet.
    fn about_to_grab(&mut self, c: &Ctx) -> (Option<[Vec3; 2]>, Option<[Vec3; 2]>) {
        let (pos, vel) = (self.pos, self.vel);
        let mut found = (None, None);
        for t in [HANDS_OUT * 0.5, HANDS_OUT] {
            self.pos = pos + flat(vel) * t + Vec3::Y * rise_at(vel.y, t);
            self.vel.y = vel.y - if vel.y > 0.0 { G_UP } else { G_DOWN } * t;
            if let Some(h) = self.find_edge(c).or_else(|| self.find_wall(c, 0.45)) {
                let g = self.grips(c, h);
                found = (Some([g[0], g[1]]), Some([g[2], g[3]]));
            } else if let Some(s) = self.find_pole(c) {
                found = (Self::on_pole(c.w, s), None);
            }
            if found.0.is_some() {
                break;
            }
        }
        (self.pos, self.vel) = (pos, vel);
        found
    }
    /// Curiosity: she glances at things that can be used, and at where she is about to go.
    fn look_at(&self, c: &Ctx) -> Option<Vec3> {
        if c.aim.is_some() {
            return c.aim;
        }
        let head = self.pos + Vec3::Y * 1.5;
        if let Act::Hang(h) = self.act {
            let s = self.spot(c.w, h)?;
            let stick = c.wall_stick(s.normal);
            return (stick.length() > 0.3).then(|| head + right_of(-s.normal) * stick.x * 2.0 + Vec3::Y * stick.y * 1.5 - s.normal * 0.6);
        }
        let seen = |p: Vec3, far: f32| {
            let d = p - head;
            (d.length() < far && flat(d).normalize_or_zero().dot(yaw_dir(self.yaw)) > 0.3).then_some(p)
        };
        let usable =
            c.w.usables
                .iter()
                .filter(|u| u.enabled)
                .filter_map(|u| seen(u.pos + Vec3::Y * 0.8, 4.5))
                .min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)));
        usable.or_else(|| self.grapple_at.and_then(|p| seen(p, GRAPPLE_RANGE)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Block, ClimbWall, GrapplePoint, Ledge, Pole, Usable};
    use MoveState::*;
    const DT: f32 = 1.0 / 60.0;

    /// Small world plus scripted input. The camera looks towards +Z unless `cam` says otherwise.
    struct Rig {
        w: World,
        ph: Physics,
        p: Player,
        ev: Vec<Event>,
        cam: f32,
        aim: Option<Vec3>,
        seen: Vec<MoveState>,
        held: Input,
    }
    impl Rig {
        fn new(start: Vec3) -> Self {
            let mut ph = Physics::new();
            ph.add_box(vec3(0.0, -0.5, 0.0), vec3(60.0, 0.5, 60.0), Quat::IDENTITY, Surface::Stone);
            Self {
                w: World::default(),
                ph,
                p: Player::new(start, 0.0),
                ev: vec![],
                cam: 0.0,
                aim: None,
                seen: vec![],
                held: Input::default(),
            }
        }
        /// Same without the floor.
        fn void(start: Vec3) -> Self {
            let mut r = Self::new(start);
            r.ph.set_enabled(crate::world::physics::ColId(0), false);
            r
        }
        fn solid(&mut self, min: Vec3, max: Vec3) -> crate::world::physics::ColId {
            self.ph.add_box((min + max) * 0.5, (max - min) * 0.5, Quat::IDENTITY, Surface::Stone)
        }
        /// Box with a grabbable edge on the four sides of its top.
        fn block(&mut self, min: Vec3, max: Vec3) {
            self.solid(min, max);
            let y = max.y;
            for (a, b, n) in [
                ((min.x, min.z), (max.x, min.z), -Vec3::Z),
                ((max.x, min.z), (max.x, max.z), Vec3::X),
                ((max.x, max.z), (min.x, max.z), Vec3::Z),
                ((min.x, max.z), (min.x, min.z), -Vec3::X),
            ] {
                self.ledge(vec3(a.0, y, a.1), vec3(b.0, y, b.1), n);
            }
        }
        fn ledge(&mut self, a: Vec3, b: Vec3, normal: Vec3) {
            self.w.ledges.push(Ledge { a, b, normal, top: true, slippery: false, col: None })
        }
        fn run(&mut self, n: usize, mv: (f32, f32)) -> &mut Self {
            for _ in 0..n {
                self.held.mv = vec2(mv.0, mv.1);
                self.ph.step(DT);
                self.p.update(DT, &self.held.clone(), self.cam, self.aim, &mut self.w, &mut self.ph, &mut self.ev);
                self.held.consume();
                assert!(self.p.pos.is_finite() && self.p.vel.is_finite() && self.p.rot().is_finite());
                assert_eq!(self.p.anim.state, self.p.state);
                if self.seen.last() != Some(&self.p.state) {
                    self.seen.push(self.p.state)
                }
            }
            self
        }
        fn press(&mut self, b: fn(&mut Input) -> &mut Btn) -> &mut Self {
            *b(&mut self.held) = Btn { held: true, pressed: true, released: false };
            self
        }
        fn let_go(&mut self, b: fn(&mut Input) -> &mut Btn) -> &mut Self {
            *b(&mut self.held) = Btn { held: false, pressed: false, released: true };
            self
        }
        fn until(&mut self, s: MoveState, max: usize, mv: (f32, f32)) -> &mut Self {
            for _ in 0..max {
                if self.p.state == s {
                    return self;
                }
                self.run(1, mv);
            }
            panic!("never reached {s:?}; saw {:?}, at {:?}", self.seen, self.p.pos)
        }
        fn heard(&self, s: Sfx) -> bool {
            self.ev.iter().any(|e| matches!(e, Event::Sfx(k, _) if *k == s))
        }
    }
    fn jump(i: &mut Input) -> &mut Btn {
        &mut i.jump
    }
    fn dodge(i: &mut Input) -> &mut Btn {
        &mut i.dodge
    }
    fn crouch(i: &mut Input) -> &mut Btn {
        &mut i.crouch
    }
    fn interact(i: &mut Input) -> &mut Btn {
        &mut i.interact
    }
    fn grapple(i: &mut Input) -> &mut Btn {
        &mut i.grapple
    }
    const FORWARD: (f32, f32) = (0.0, 1.0);
    fn sprint(i: &mut Input) -> &mut Btn { &mut i.sprint }
    fn slide(i: &mut Input) -> &mut Btn { &mut i.slide }
    fn guard(i: &mut Input) -> &mut Btn { &mut i.guard }

    // ---------- Cover ----------
    /// A parapet of that height across her way, two metres ahead.
    fn behind(height: f32, half: f32) -> Rig {
        let mut r = Rig::new(vec3(0.0, 0.0, 0.0));
        r.solid(vec3(-half, 0.0, 2.0), vec3(half, height, 2.6));
        r.p.wary = true;
        r
    }
    fn hidden(height: f32, half: f32) -> Rig {
        let mut r = behind(height, half);
        r.run(18, FORWARD);
        r.press(interact).run(30, (0.0, 0.0));
        assert!(r.p.state == Cover && r.p.tucked(), "{:?} at {:?}", r.p.state, r.p.pos);
        r
    }

    #[test]
    fn a_wall_is_offered_as_cover_only_when_it_is_of_use() {
        let offered = |height, half, wary, x: f32| {
            let mut r = behind(height, half);
            (r.p.wary, r.p.pos) = (wary, vec3(x, 0.0, 1.2));
            r.run(5, (0.0, 0.0));
            r.p.prompt == Some("prompt.cover")
        };
        assert!(offered(1.0, 2.0, true, 0.0));
        assert!(!offered(1.0, 2.0, false, 0.0), "in peace a wall is a wall");
        assert!(!offered(0.5, 2.0, true, 0.0), "a kerb hides nobody");
        assert!(!offered(1.0, 0.1, true, 0.0), "nor does a post");
        assert!(offered(3.0, 2.0, true, 1.2) && offered(3.0, 2.0, true, -1.2), "the end of a tall wall");
        assert!(!offered(3.0, 8.0, true, 0.0), "nothing to do in the middle of one");
    }

    #[test]
    fn low_cover_hides_her_and_she_shoots_over_it() {
        let mut r = hidden(1.0, 2.0);
        assert!(r.p.crouching && (r.p.pos.z - 1.61).abs() < 0.05, "{:?}", r.p.pos);
        assert_eq!(r.p.prompt, Some("prompt.leave_cover"));
        assert!(r.p.shielded(vec3(0.5, 1.4, 12.0)) && !r.p.shielded(vec3(0.0, 1.4, -8.0)), "only from beyond the wall");
        assert!(!r.p.clear_to_fire());
        r.aim = Some(vec3(0.0, 1.3, 12.0));
        r.run(12, (0.0, 0.0));
        assert!(r.p.clear_to_fire() && !r.p.crouching && !r.p.shielded(vec3(0.0, 1.4, 12.0)));
        r.aim = None;
        r.run(20, (0.0, 0.0));
        assert!(r.p.state == Cover && r.p.crouching && r.p.tucked());
    }

    #[test]
    fn around_a_corner_she_steps_out_and_back() {
        for side in [1.0, -1.0] {
            let mut r = behind(3.0, 2.0);
            r.p.pos = vec3(1.3 * side, 0.0, 1.4);
            r.press(interact).run(30, (0.0, 0.0));
            assert!(r.p.state == Cover && !r.p.crouching);
            let home = r.p.pos;
            r.aim = Some(vec3(0.0, 1.3, 14.0));
            r.run(30, (0.0, 0.0));
            assert!(r.p.clear_to_fire() && r.p.pos.x * side > 2.2, "{:?}", r.p.pos);
            let from = r.p.chest() + Vec3::Y * 0.2;
            assert!(r.ph.ray(from, vec3(0.0, 1.3, 14.0) - from, 8.0).is_none(), "the wall is not in the way");
            r.aim = None;
            r.run(40, (0.0, 0.0));
            assert!(r.p.tucked() && r.p.pos.distance(home) < 0.12, "{:?} {home}", r.p.pos);
        }
    }

    #[test]
    fn she_moves_along_it_and_stops_at_the_end() {
        let mut r = hidden(1.0, 2.0);
        // Facing +Z her right is -X.
        r.run(20, (1.0, 0.0));
        assert!(r.p.state == Cover && r.p.pos.x < -0.4, "{:?}", r.p.pos);
        r.run(60, (0.7, 0.0));
        assert!(r.p.state == Cover && (-2.0..-1.5).contains(&r.p.pos.x), "{:?}", r.p.pos);
        r.run(40, (1.0, 0.0));
        assert_eq!(r.p.state, Ground, "going on leaves it");
    }

    #[test]
    fn leaving_cover_is_easy() {
        let mut r = hidden(1.0, 2.0);
        r.run(15, (0.0, -1.0));
        assert!(r.p.state == Ground && !r.p.crouching);
        for b in [interact, jump, dodge, slide, guard] {
            let mut r = hidden(1.0, 2.0);
            r.press(b).run(6, (0.0, 0.0));
            assert!(r.p.state != Cover, "{:?}", r.p.state);
            r.run(90, (0.0, 0.0));
            assert!(!r.p.crouching && !r.p.tucked());
        }
    }

    #[test]
    fn under_fire_walking_into_it_is_enough() {
        let walked = |hunted: bool, aim: bool, run: bool| {
            let mut r = behind(1.0, 2.0);
            (r.p.hunted, r.held.sprint.held) = (hunted, run);
            r.aim = aim.then_some(vec3(0.0, 1.3, 14.0));
            r.run(60, FORWARD);
            r.p.state == Cover
        };
        assert!(walked(true, false, false));
        assert!(!walked(false, false, false), "nobody is shooting");
        assert!(!walked(true, true, false), "she aims: the stick is for walking");
        assert!(!walked(true, false, true), "running past is running past");
        // Along the wall, rather than into it, is no wish to hide either.
        let mut r = behind(1.0, 6.0);
        (r.p.hunted, r.p.pos) = (true, vec3(3.0, 0.0, 1.5));
        r.run(40, (1.0, 0.25));
        assert_eq!(r.p.state, Ground);
    }

    #[test]
    fn cover_lets_go_at_once_and_does_not_snatch_her_back() {
        let mut r = behind(1.0, 2.0);
        r.p.hunted = true;
        r.run(60, FORWARD);
        assert_eq!(r.p.state, Cover);
        r.run(14, (0.0, -1.0));
        assert_eq!(r.p.state, Ground, "a pull on the stick");
        r.run(10, FORWARD);
        assert_eq!(r.p.state, Ground, "not the very next moment");
        r.run(90, FORWARD);
        assert_eq!(r.p.state, Cover, "but when she insists");
    }

    #[test]
    fn she_shifts_along_low_cover_while_she_aims() {
        let mut r = hidden(1.0, 2.0);
        r.aim = Some(vec3(0.0, 1.3, 14.0));
        r.run(20, (0.0, 0.0));
        let x = r.p.pos.x;
        r.run(30, (1.0, 0.0));
        assert!(r.p.state == Cover && r.p.pos.x < x - 0.2 && r.p.clear_to_fire(), "{:?}", r.p.pos);
        r.run(120, (1.0, 0.0));
        assert!(r.p.pos.x > -2.0, "and not past its end: {:?}", r.p.pos);
    }

    #[test]
    fn between_two_corners_she_takes_the_one_by_the_target() {
        for side in [1.0, -1.0] {
            let mut r = behind(3.0, 0.8);
            r.p.pos.z = 1.5;
            r.press(interact).run(30, (0.0, 0.0));
            assert_eq!(r.p.state, Cover);
            r.aim = Some(vec3(9.0 * side, 1.3, 12.0));
            r.run(30, (0.0, 0.0));
            assert!(r.p.pos.x * side > 0.9 && r.p.clear_to_fire(), "{:?}", r.p.pos);
        }
    }

    #[test]
    fn a_slide_ends_in_cover_under_fire() {
        for wary in [true, false] {
            let mut r = behind(1.0, 2.0);
            (r.p.pos.z, r.p.wary) = (-1.6, wary);
            r.run(10, FORWARD);
            r.press(slide).run(50, FORWARD);
            assert_eq!(r.p.state == Cover, wary, "{:?} {:?}", r.p.state, r.p.pos);
        }
    }

    #[test]
    fn a_shot_does_not_throw_her_out_but_a_heavy_blow_does() {
        let mut r = hidden(1.0, 2.0);
        r.p.hurt(0.12, vec3(0.0, 1.0, -5.0), &mut r.ev);
        r.run(2, (0.0, 0.0));
        assert!(r.p.state == Cover && r.p.hp < 1.0);
        r.p.invulnerable = 0.0;
        r.p.hurt(0.4, vec3(0.0, 1.0, -5.0), &mut r.ev);
        r.run(90, (0.0, 0.0));
        assert!(r.p.state == Ground && !r.p.crouching);
    }

    #[test]
    fn sprint_has_a_budget_a_rest_and_a_second_wind() {
        // Leave enough runway for a full bar, recovery and the second sprint.
        let mut r = Rig::new(vec3(0., 0., -42.));
        r.press(sprint).run(60, (0.0, 0.0));
        assert_eq!(r.p.agility.stamina, 1.0);
        r.run(60, FORWARD);
        assert!(r.p.agility.sprinting && (r.p.vel.z - agility::SPRINT).abs() < 0.02);
        r.run(235, FORWARD);
        assert!(r.p.agility.sprinting && r.p.agility.stamina > 0.3);
        r.run(180, FORWARD);
        assert!(r.p.agility.exhausted && r.p.agility.stamina < 0.01);
        assert!((r.p.vel.z - RUN).abs() < 0.01);
        r.run(52, FORWARD);
        assert!(r.p.agility.exhausted && r.p.agility.stamina > 0.08);
        r.run(78, FORWARD);
        assert!(r.p.agility.sprinting && !r.p.agility.exhausted);
        r.let_go(sprint).run(240, (0.0, 0.0));
        assert_eq!(r.p.agility.stamina, 1.0);
    }

    #[test]
    fn sprint_modes_and_reset() {
        let mut r = Rig::new(Vec3::ZERO);
        r.p.agility.configure(SprintMode::Toggle);
        r.press(sprint).run(1, FORWARD).let_go(sprint).run(30, FORWARD);
        assert!(r.p.agility.sprinting);
        r.press(sprint).run(20, FORWARD);
        assert_eq!(r.p.vel.z, RUN);
        r.p.agility.configure(SprintMode::Off);
        r.press(sprint).run(30, FORWARD);
        assert!(!r.p.agility.sprinting && r.p.vel.z == RUN);
        r.p.agility.configure(SprintMode::Hold);
        r.run(30, FORWARD);
        assert!(r.p.agility.sprinting);
        r.p.respawn(Vec3::ZERO, 0.0);
        assert!(!r.p.agility.wants_sprint() && r.p.agility.stamina == 1.0);
    }

    #[test]
    fn holding_sprint_into_stone_can_recover_energy() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-3.0, -0.1, 3.0), vec3(3.0, 4.0, 3.25));
        r.press(sprint).run(32, FORWARD);
        assert!(!r.p.agility.sprinting && r.p.agility.stamina < 1.0);
        r.run(110, FORWARD);
        assert!(r.p.pos.z < 3.0);
        assert_eq!(r.p.agility.stamina, 1.0);
    }

    #[test]
    fn slide_is_ready_only_after_both_recovery_and_recharge() {
        let mut r = Rig::new(Vec3::ZERO);
        let still = (0.0, 0.0);
        assert_eq!(r.p.agility.slide_recharge(), None);
        r.press(slide).run(1, still).let_go(slide);
        assert_eq!(r.p.agility.slide_recharge(), Some(0.0));
        r.run(24, still);
        assert!((0.48..0.54).contains(&r.p.agility.slide_recharge().unwrap()));
        r.run(24, still);
        assert_eq!(r.p.agility.slide_recharge(), None);
        r.p.agility.stamina = 0.18;
        r.press(slide).run(58, still).let_go(slide);
        assert!(r.p.agility.exhausted && r.p.agility.slide_recharge().is_some());
        r.press(slide).run(1, still).let_go(slide);
        assert_ne!(r.p.state, MoveState::Slide);
        r.run(63, still);
        assert_eq!(r.p.agility.slide_recharge(), None);
    }

    #[test]
    fn slide_has_a_low_capsule_and_cannot_jump_into_a_ceiling() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-1.0, 1.10, 1.1), vec3(1.0, 1.45, 4.7));
        r.press(slide).run(11, FORWARD);
        assert_eq!(r.p.state, MoveState::Slide);
        assert!(r.p.crouching && r.p.invulnerable == 0.0);
        r.press(jump).run(26, FORWARD);
        assert!(r.p.crouching && r.p.on_ground() && (3.5..4.7).contains(&r.p.pos.z), "{:?}", r.p.pos);
        r.run(65, FORWARD);
        assert!(!r.p.crouching && r.p.pos.z > 5.0);
    }

    #[test]
    fn slide_stops_at_stone_and_can_chain_into_a_normal_jump() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-2.0, -0.1, 2.1), vec3(2.0, 2.1, 2.2));
        r.press(slide).run(28, FORWARD);
        assert!(r.p.pos.z < 1.81 && r.p.state != MoveState::Slide);
        for action in [slide as fn(&mut Input) -> &mut Btn, sprint] {
            let mut r = Rig::new(Vec3::ZERO);
            r.press(action).run(16, FORWARD).press(jump).run(1, FORWARD);
            assert!(r.p.state == MoveState::Jump && r.p.vel.z <= RUN && !r.p.crouching);
        }
    }

    #[test]
    fn parry_window_is_directional_and_does_not_repeat_while_held() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(guard).run(2, FORWARD);
        assert_eq!(r.p.intercept(-Vec3::Z), None);
        assert_eq!(r.p.intercept(Vec3::Z), Some(true));
        assert_eq!(r.p.intercept(Vec3::Z), Some(false));
        r.run(60, FORWARD);
        assert_eq!(r.p.intercept(Vec3::Z), Some(false));
        assert!(r.p.agility.stamina < 0.80);
        r.p.agility.stamina = 0.12;
        assert_eq!(r.p.intercept(Vec3::Z), None);
        assert!(r.p.agility.exhausted);
    }

    fn heal(i: &mut Input) -> &mut Btn {
        &mut i.heal
    }
    fn walk(i: &mut Input) -> &mut Btn {
        &mut i.walk
    }
    const FWD: (f32, f32) = (0.0, 1.0);
    const IDLE: (f32, f32) = (0.0, 0.0);

    #[test]
    fn runs_at_full_speed_quickly_and_stops_quickly() {
        let mut r = Rig::new(Vec3::ZERO);
        r.run(15, FWD);
        assert!((flat(r.p.vel).length() - RUN).abs() < 1e-3);
        let z = r.p.pos.z;
        r.run(60, FWD);
        assert!((r.p.pos.z - z - RUN).abs() < 0.02 && (r.p.anim.speed - RUN).abs() < 0.05 && (r.p.anim.local_vel.y - RUN).abs() < 0.05);
        let z = r.p.pos.z;
        r.run(20, IDLE);
        assert!(r.p.vel == Vec3::ZERO && r.p.pos.z - z < 0.45);
        assert!(r.heard(Sfx::StepStone));
    }
    #[test]
    fn a_tap_is_a_hop_on_open_ground_but_a_full_jump_at_a_gap() {
        // Peak height and reach of a jump with the button let go after one frame.
        let tap = |z: f32| {
            let mut r = Rig::void(vec3(0.0, 0.0, z));
            r.solid(vec3(-4.0, -1.0, -20.0), vec3(4.0, 0.0, 0.0));
            r.solid(vec3(-4.0, -1.0, 3.0), vec3(4.0, 0.0, 9.0));
            r.run(20, FWD);
            let (from, mut peak) = (r.p.pos, 0.0f32);
            r.press(jump);
            for _ in 0..90 {
                r.run(1, FWD);
                r.let_go(jump);
                peak = peak.max(r.p.pos.y);
                if r.p.on_ground() || r.p.pos.y < -0.4 {
                    break;
                }
            }
            (peak, r.p.pos.z - from.z)
        };
        let (hop, _) = tap(-12.0);
        let (leap, reach) = tap(-2.0);
        assert!(hop < 0.8, "{hop}");
        assert!((leap - JUMP_HEIGHT).abs() < 0.08 && reach > 4.0, "{leap} {reach}");
    }
    #[test]
    fn stick_follows_the_camera_and_right_is_right() {
        for (cam, mv, want) in
            [(0.0, (1.0, 0.0), -Vec3::X), (PI * 0.5, (0.0, 1.0), Vec3::X), (PI, (-1.0, 0.0), -Vec3::X), (PI * 0.5, (1.0, 0.0), Vec3::Z)]
        {
            let mut r = Rig::new(Vec3::ZERO);
            r.cam = cam;
            r.run(40, mv);
            assert!(r.p.pos.normalize().dot(want) > 0.99, "{cam} {mv:?} {}", r.p.pos);
            assert!(yaw_dir(r.p.yaw).dot(want) > 0.98);
        }
    }
    #[test]
    fn walks_crouches_and_turns_around() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(walk).run(40, FWD);
        assert!((r.p.vel.z - WALK).abs() < 1e-3);
        r.let_go(walk).press(crouch).run(40, FWD);
        assert!((r.p.vel.z - CROUCH).abs() < 1e-3 && r.p.crouching);
        r.let_go(crouch).run(30, FWD);
        assert!(!r.p.crouching && (r.p.vel.z - RUN).abs() < 1e-3);
        r.run(20, (0.0, -1.0));
        assert!(r.p.vel.z < -RUN * 0.9 && yaw_dir(r.p.yaw).z < -0.8, "slow turn: {} {}", r.p.vel, r.p.yaw);
        // Half a stick is a walk.
        r.run(40, (0.0, 0.5));
        assert!(r.p.vel.z > 1.0 && r.p.vel.z <= WALK);
    }
    #[test]
    fn stays_crouched_under_a_low_ceiling() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-2.0, 1.2, 1.0), vec3(2.0, 3.0, 4.0));
        r.run(40, FWD);
        assert!(r.p.pos.z < 0.8, "walked through a low beam");
        r.press(crouch).run(90, FWD);
        r.let_go(crouch).run(20, IDLE);
        assert!(r.p.crouching && r.p.pos.z > 1.5);
        r.run(160, FWD);
        assert!(!r.p.crouching && r.p.pos.z > 4.0);
    }
    #[test]
    fn jump_metrics() {
        let mut r = Rig::new(Vec3::ZERO);
        r.run(30, FWD);
        let z = r.p.pos.z;
        r.press(jump);
        let mut top = 0.0f32;
        loop {
            r.run(1, FWD);
            top = top.max(r.p.pos.y);
            if r.p.on_ground() {
                break;
            }
        }
        assert!((top - JUMP_HEIGHT).abs() < 0.02, "height {top}");
        assert!((r.p.pos.z - z - 4.2).abs() < 0.12, "distance {}", r.p.pos.z - z);
        assert!(r.seen.contains(&Jump) && r.seen.contains(&Fall) && r.heard(Sfx::Jump) && r.heard(Sfx::Land));
        // A tap is a low jump.
        let mut r = Rig::new(Vec3::ZERO);
        r.press(jump).run(3, IDLE).let_go(jump);
        let mut top = 0.0f32;
        for _ in 0..40 {
            r.run(1, IDLE);
            top = top.max(r.p.pos.y)
        }
        assert!((0.35..0.8).contains(&top), "short hop {top}");
    }
    #[test]
    fn air_control_and_landing_state() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(jump).run(30, FWD);
        assert!(r.p.pos.z > 0.8 && r.p.pos.z < 2.6, "{}", r.p.pos.z);
        r.until(Land, 40, IDLE).until(Ground, 20, IDLE);
    }
    #[test]
    fn coyote_time_and_jump_buffer() {
        for (late, ok) in [(3, true), (6, true), (10, false)] {
            let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
            r.solid(vec3(-2.0, -1.0, -3.0), vec3(2.0, 0.0, 2.0));
            r.until(Fall, 60, FWD).run(late, FWD).press(jump).run(1, FWD);
            assert_eq!(r.p.vel.y > 3.0, ok, "{late} frames late");
        }
        for (early, ok) in [(4, true), (8, true), (14, false)] {
            let mut r = Rig::new(vec3(0.0, 1.0, 0.0));
            r.p.grounded = false;
            r.p.set(Fall);
            let mut probe = Rig::new(vec3(0.0, 1.0, 0.0));
            probe.p.grounded = false;
            probe.p.set(Fall);
            let mut n = 0;
            while !probe.p.on_ground() {
                probe.run(1, IDLE);
                n += 1
            }
            r.run(n - early, IDLE).press(jump).run(early + 3, IDLE);
            assert_eq!(r.p.vel.y > 3.0, ok, "{early} frames early");
        }
    }
    #[test]
    fn falls_hurt_by_height() {
        for (h, state, hp) in [(2.0, Land, 1.0..=1.0), (5.0, HardLand, 1.0..=1.0), (9.0, HardLand, 0.3..=0.7), (14.0, Dead, 0.0..=0.0)] {
            let mut r = Rig::new(vec3(0.0, h, 0.0));
            (r.p.grounded, r.p.state) = (false, Fall);
            for _ in 0..200 {
                if r.p.on_ground() {
                    break;
                }
                r.run(1, IDLE);
            }
            assert_eq!(r.p.state, state, "{h}");
            assert!(hp.contains(&r.p.hp), "{h}: {}", r.p.hp);
            if state == HardLand {
                assert!(r.heard(Sfx::HardLand));
                r.until(Ground, 60, FWD);
            }
            if state == Dead {
                r.run(30, FWD);
                assert!(r.p.state == Dead && r.heard(Sfx::Death))
            }
        }
        // Rolling softens it.
        let mut r = Rig::new(vec3(0.0, 9.0, 0.0));
        (r.p.grounded, r.p.state) = (false, Fall);
        while r.p.pos.y > 1.2 {
            r.run(1, FWD);
        }
        r.press(dodge).until(Dodge, 20, FWD);
        assert!(r.p.hp > 0.7);
    }
    #[test]
    fn the_void_kills() {
        let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
        r.until(Dead, 400, IDLE);
        assert_eq!(r.p.hp, 0.0);
        r.p.respawn(vec3(1.0, 2.0, 3.0), 0.5);
        assert!(r.p.state == Ground && r.p.hp == 1.0 && r.p.pos == vec3(1.0, 2.0, 3.0));
    }
    #[test]
    fn dodge_is_safe_then_not() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(dodge).run(2, FWD);
        assert_eq!(r.p.state, Dodge);
        let mut ev = vec![];
        r.p.hurt(0.2, Vec3::Z, &mut ev);
        assert_eq!(r.p.hp, 1.0);
        r.run(24, FWD);
        r.p.hurt(0.2, r.p.pos + Vec3::Z, &mut ev);
        assert!((r.p.hp - 0.8).abs() < 1e-5 && r.p.state == Hurt && r.p.vel.z < -2.0);
        r.p.hurt(0.2, Vec3::ZERO, &mut ev);
        assert!((r.p.hp - 0.8).abs() < 1e-5, "hit twice in a row");
        r.until(Ground, 90, IDLE);
        let mut r = Rig::new(Vec3::ZERO);
        r.press(dodge).run(34, FWD);
        assert!((2.4..4.0).contains(&r.p.pos.z), "distance {}", r.p.pos.z);
        r.p.hurt(5.0, Vec3::ZERO, &mut ev);
        r.run(60, IDLE);
        assert!(r.p.state == Dead && r.p.hp == 0.0);
    }
    #[test]
    fn healing_uses_a_medkit() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(heal).run(1, IDLE);
        assert_eq!(r.p.medkits, 2, "wasted at full health");
        r.p.hp = 0.3;
        r.press(heal).run(1, IDLE);
        assert!((r.p.hp - 0.8).abs() < 1e-5 && r.p.medkits == 1 && r.heard(Sfx::Heal));
        r.press(heal).run(1, IDLE);
        assert_eq!(r.p.medkits, 1, "double press");
    }

    // ---------- Ledges ----------
    /// Block 3 m high in front of her, from z = 2.
    fn cliff(height: f32) -> Rig {
        let mut r = Rig::new(Vec3::ZERO);
        r.block(vec3(-2.0, 0.0, 2.0), vec3(2.0, height, 6.0));
        r
    }
    fn hanging() -> Rig {
        let mut r = cliff(3.2);
        r.run(18, FWD).press(jump).until(LedgeHang, 60, FWD).run(30, IDLE);
        r
    }

    #[test]
    fn grabs_hangs_and_climbs() {
        let mut r = hanging();
        assert!((r.p.pos - vec3(0.0, 3.2 - HANG_DROP, 2.0 - WALL_GAP)).length() < 0.01, "{}", r.p.pos);
        assert!(yaw_dir(r.p.yaw).z > 0.99 && r.p.prompt == Some("prompt.climb") && r.heard(Sfx::LedgeGrab));
        let h = r.p.anim.hands.unwrap();
        assert!((h[0] - vec3(0.2, 3.2, 2.0)).length() < 0.02 && (h[1] - vec3(-0.2, 3.2, 2.0)).length() < 0.02, "{h:?}");
        assert!(r.p.anim.feet.is_some());
        r.run(60, IDLE);
        assert_eq!(r.p.state, LedgeHang, "she holds on");
        r.press(jump).run(1, IDLE);
        assert_eq!(r.p.state, LedgeClimb);
        r.until(Ground, 80, IDLE).run(5, IDLE);
        assert!((r.p.pos.y - 3.2).abs() < 1e-3 && r.p.pos.z > 2.1 && r.p.on_ground(), "{}", r.p.pos);
    }
    #[test]
    fn pushing_up_climbs_too_and_reach_is_fair() {
        hanging().run(40, FWD).until(Ground, 80, FWD);
        // 1.25 of jump plus 2.3 of reach.
        for (h, ok) in [(3.4, true), (3.7, false)] {
            let mut r = cliff(h);
            r.run(18, FWD).press(jump).run(90, FWD);
            assert_eq!(r.p.pos.y > 1.0, ok, "{h}: {:?} {}", r.p.state, r.p.pos);
        }
    }
    #[test]
    fn low_edges_are_mantled_or_landed_on() {
        for h in [0.6, 1.0, 1.4, 1.8, 2.1] {
            let mut r = cliff(h);
            r.run(12, FWD).press(jump).run(8, FWD);
            for _ in 0..90 {
                if r.p.on_ground() {
                    break;
                }
                r.run(1, FWD);
            }
            assert!((r.p.pos.y - h).abs() < 1e-3 && r.p.pos.z > 2.0, "{h}: {:?} {}", r.seen, r.p.pos);
            if h < 1.1 {
                assert!(!r.seen.contains(&LedgeClimb), "{h} should be cleared by the jump")
            }
            assert!(!r.seen.contains(&LedgeHang) || h > 1.9, "{h}: {:?}", r.seen);
        }
    }
    #[test]
    fn she_climbs_over_a_parapet_to_the_floor_behind_it() {
        for (low, over) in [(0.3, true), (0.5, true), (0.9, false)] {
            let mut r = Rig::new(vec3(0.0, 0.0, 0.0));
            r.solid(vec3(-4.0, 0.0, 2.0), vec3(4.0, 2.1, 2.3));
            r.solid(vec3(-4.0, 0.0, 2.3), vec3(4.0, 2.1 - low, 9.0));
            r.ledge(vec3(-4.0, 2.1, 2.0), vec3(4.0, 2.1, 2.0), -Vec3::Z);
            r.run(12, FWD).press(jump).run(110, FWD);
            assert_eq!(r.p.on_ground() && (r.p.pos.y - 2.1 + low).abs() < 0.01 && r.p.pos.z > 2.5, over, "{low}: {:?} {}", r.seen, r.p.pos);
        }
    }
    #[test]
    fn shimmy_and_outer_corners_all_the_way_around() {
        for side in [1.0, -1.0] {
            let mut r = hanging();
            let mut faces = vec![];
            // The camera stays behind her, as in the game.
            for _ in 0..60 * 26 {
                r.cam = r.p.yaw;
                r.run(1, (side, 0.0));
                assert!(matches!(r.p.state, LedgeShimmy | LedgeHang), "{:?} at {}", r.p.state, r.p.pos);
                let n = -yaw_dir(r.p.yaw);
                if let Some(k) = [-Vec3::Z, Vec3::X, Vec3::Z, -Vec3::X].iter().position(|a| a.dot(n) > 0.99) {
                    if faces.last() != Some(&k) {
                        faces.push(k)
                    }
                }
            }
            assert!(faces.len() >= 5 && faces[4] == 0, "{side}: {faces:?}");
            assert!((r.p.pos.y - (3.2 - HANG_DROP)).abs() < 0.01 && r.heard(Sfx::Climb));
        }
    }
    #[test]
    fn inner_corner() {
        let mut r = Rig::new(Vec3::ZERO);
        r.block(vec3(-4.0, 0.0, 2.0), vec3(4.0, 3.2, 6.0));
        r.solid(vec3(-6.0, 0.0, -4.0), vec3(-2.0, 3.2, 2.0));
        r.ledge(vec3(-2.0, 3.2, -4.0), vec3(-2.0, 3.2, 2.0), Vec3::X);
        r.run(18, FWD).press(jump).until(LedgeHang, 60, FWD).run(10, IDLE);
        for _ in 0..240 {
            r.cam = r.p.yaw;
            r.run(1, (1.0, 0.0));
        }
        assert!(
            yaw_dir(r.p.yaw).x < -0.99 && (r.p.pos.x - (-2.0 + WALL_GAP)).abs() < 0.02 && r.p.pos.z < 1.5,
            "{:?} {}",
            r.p.state,
            r.p.pos
        );
        assert!(r.p.anim.shimmy > 0.0);
    }
    #[test]
    fn shimmy_stops_at_the_end_and_at_obstacles() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-2.0, 0.0, 2.0), vec3(2.0, 3.2, 6.0));
        r.ledge(vec3(-1.5, 3.2, 2.0), vec3(1.5, 3.2, 2.0), -Vec3::Z);
        r.solid(vec3(0.9, 0.0, 1.0), vec3(1.2, 4.0, 2.0));
        r.run(18, FWD).press(jump).until(LedgeHang, 60, FWD).run(200, (1.0, 0.0));
        assert!((r.p.pos.x - (-1.5 + HAND_ROOM)).abs() < 0.03 && r.p.state == LedgeHang, "{:?} {}", r.p.state, r.p.pos);
        r.run(300, (-1.0, 0.0));
        assert!((0.55..0.7).contains(&r.p.pos.x), "went through the pillar: {}", r.p.pos);
    }
    #[test]
    fn drops_and_does_not_grab_the_same_ledge() {
        let mut r = hanging();
        r.press(crouch).run(1, IDLE);
        assert_eq!(r.p.state, Fall);
        r.let_go(crouch).run(60, FWD);
        assert!(r.p.on_ground() && r.p.pos.y < 0.01, "{:?} {}", r.p.state, r.p.pos);
    }
    #[test]
    fn jumps_back_to_the_opposite_wall_and_sideways() {
        let mut r = hanging();
        r.block(vec3(-2.0, 0.0, -4.0), vec3(2.0, 3.0, -1.2));
        r.press(jump).run(1, (0.0, -1.0));
        assert_eq!(r.p.state, Jump);
        r.until(LedgeHang, 80, IDLE).run(12, IDLE);
        assert!((r.p.pos.z - (-1.2 + WALL_GAP)).abs() < 0.02 && yaw_dir(r.p.yaw).z < -0.99, "{}", r.p.pos);
        // Without another wall it is a free jump.
        let mut r = hanging();
        r.press(jump).run(20, (0.0, -1.0));
        assert!(r.p.state == Jump && r.p.pos.z < 0.6 && yaw_dir(r.p.yaw).z < -0.9);
        // Sideways, over a gap.
        let mut r = hanging();
        r.block(vec3(-7.0, 0.0, 2.0), vec3(-4.0, 3.4, 6.0));
        r.run(70, (1.0, 0.0));
        assert!(r.p.pos.x > -2.1, "crossed the gap without jumping");
        r.press(jump).run(1, (1.0, 0.0)).until(LedgeHang, 80, (1.0, 0.0));
        assert!(r.p.pos.x < -4.0 && (r.p.pos.y - (3.4 - HANG_DROP)).abs() < 0.5, "{}", r.p.pos);
    }
    #[test]
    fn hops_to_a_ledge_above() {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-3.0, 0.0, 2.0), vec3(3.0, 9.0, 6.0));
        for y in [2.9, 4.4, 6.2] {
            r.ledge(vec3(-2.0, y, 2.0), vec3(2.0, y, 2.0), -Vec3::Z);
            r.w.ledges.last_mut().unwrap().top = false
        }
        r.run(18, FWD).press(jump).until(LedgeHang, 60, FWD).run(10, IDLE);
        assert_eq!(r.p.prompt, None);
        for y in [4.4, 6.2] {
            r.press(jump).run(1, FWD);
            let mut early = 0;
            while r.p.state == Jump {
                early += r.p.anim.hands.is_some_and(|h| (h[0].y - y).abs() < 0.1) as u32;
                r.run(1, IDLE);
            }
            assert!(early > 5 && r.p.state == LedgeHang, "hands on their way for {early} frames");
            r.run(15, IDLE);
            assert!((r.p.pos.y - (y - HANG_DROP)).abs() < 0.02, "{y}: {}", r.p.pos);
        }
        r.press(jump).run(20, FWD);
        assert_eq!(r.p.state, LedgeHang, "nothing above: stays");
    }
    #[test]
    fn slippery_ledge_needs_a_reaction() {
        let slip = || {
            let mut r = cliff(3.2);
            r.w.ledges[0].slippery = true;
            r.run(18, FWD).press(jump).until(LedgeSlip, 60, FWD);
            r
        };
        let mut r = slip();
        assert!(r.p.prompt == Some("prompt.recover") && r.heard(Sfx::Slip));
        r.run(20, IDLE).press(interact).run(1, IDLE);
        assert_eq!(r.p.state, LedgeHang);
        r.run(90, IDLE);
        assert_eq!(r.p.state, LedgeHang);
        let mut r = slip();
        r.until(Fall, 70, FWD).run(60, IDLE);
        assert!(r.p.on_ground());
    }
    #[test]
    fn ledges_may_move() {
        let mut r = hanging();
        for _ in 0..60 {
            for l in &mut r.w.ledges {
                l.a.x += 0.02;
                l.b.x += 0.02
            }
            r.run(1, IDLE);
        }
        assert!((r.p.pos.x - 1.2).abs() < 0.03 && r.p.state == LedgeHang);
        r.w.ledges.clear();
        r.run(1, IDLE);
        assert_eq!(r.p.state, Fall);
    }
    #[test]
    fn lower_on_request_then_drop_without_impulse() {
        for marked in [true, false] {
            for z in [1.32, 1.62, 1.98, 2.09] {
                let mut r = Rig::new(vec3(0., 4., z));
                let (lo, hi) = (vec3(-3., 0., -2.), vec3(3., 4., 2.));
                if marked { r.block(lo, hi); } else { r.solid(lo, hi); }
                r.run(3, IDLE);
                assert_eq!(r.p.prompt, Some("prompt.lower"), "marked {marked}, z {z}");
                r.press(slide);
                for _ in 0..60 {
                    r.run(1, IDLE);
                    assert!(r.p.pos.y >= 3.99 || r.p.pos.z >= 2.1);
                }
                assert_eq!(r.p.state, LedgeHang);
                assert!((r.p.pos.z - (2. + WALL_GAP)).abs() < 0.02);
                r.let_go(slide).run(1, IDLE).press(slide).run(1, IDLE);
                assert_eq!((r.p.state, r.p.vel), (Fall, Vec3::ZERO));
                r.run(65, IDLE);
                assert!(r.p.on_ground() && r.p.pos.y < 0.01 && !r.seen.contains(&Slide));
            }
        }
    }

    #[test]
    fn ladder_has_priority_and_approach_does_not_reverse_the_descent() {
        let mut r = Rig::new(vec3(0., 4., 1.53));
        r.block(vec3(-3., 0., -2.), vec3(3., 4., 2.));
        r.w.walls.push(ClimbWall { center: vec3(0., 2., 2.12), normal: Vec3::Z, half_w: 0.5, half_h: 2., top_exit: true });
        r.run(2, IDLE).press(slide).run(70, FWD);
        assert_eq!(r.p.state, WallClimb);
        assert!((r.p.pos.y - (4. - HANG_DROP)).abs() < 0.02);
        r.run(2, IDLE).run(42, FWD);
        assert!(r.p.pos.y < 1.1);
        r.until(Ground, 60, FWD);
        assert!(r.p.pos.y < 0.01);
    }

    #[test]
    fn rail_or_shallow_step_never_offers_a_descent() {
        for rail in [true, false] {
            let mut r = Rig::new(vec3(0., 4., 1.5));
            r.block(vec3(-3., 0., -2.), vec3(3., 4., 2.));
            if rail { r.solid(vec3(-2., 4., 1.92), vec3(2., 5., 2.)); }
            else { r.solid(vec3(-2., 0., 2.), vec3(2., 3.8, 4.)); }
            r.run(3, IDLE);
            assert_ne!(r.p.prompt, Some("prompt.lower"));
        }
    }

    #[test]
    fn crouching_never_falls_off() {
        let mut r = Rig::new(vec3(0.0, 4.0, 0.0));
        r.solid(vec3(-2.0, 0.0, -2.0), vec3(2.0, 4.0, 2.0));
        r.press(crouch).run(200, FWD);
        assert!(r.p.on_ground() && r.p.pos.z < 2.3 && r.p.pos.y > 3.9);
        // With a ledge there, she lowers herself onto it.
        r.ledge(vec3(-2.0, 4.0, 2.0), vec3(2.0, 4.0, 2.0), Vec3::Z);
        r.until(LedgeHang, 60, FWD).run(45, IDLE);
        assert!((r.p.pos.z - (2.0 + WALL_GAP)).abs() < 0.02 && yaw_dir(r.p.yaw).z < -0.99);
    }

    #[test]
    fn a_gentle_push_on_glass_stops_at_a_drop() {
        let rig = |device| {
            let mut r = Rig::new(vec3(0.0, 4.0, 0.0));
            r.solid(vec3(-2.0, 0.0, -2.0), vec3(2.0, 4.0, 2.0));
            r.held.device = device;
            r
        };
        let (gentle, run) = ((0.0, 0.35), FWD);
        let mut r = rig(Device::Touch);
        r.run(250, gentle);
        assert!(r.p.on_ground() && r.p.pos.z > 1.5 && r.p.pos.y > 3.9, "{}", r.p.pos);
        r.run(60, run);
        assert!(r.p.pos.y < 3.9, "a firm push goes over the edge");
        let mut r = rig(Device::Touch);
        r.ledge(vec3(-2.0, 4.0, 2.0), vec3(2.0, 4.0, 2.0), Vec3::Z);
        r.run(250, gentle);
        assert!(r.p.on_ground() && r.p.prompt == Some("prompt.lower"));
        r.press(slide).until(LedgeHang, 5, gentle);
        let mut r = rig(Device::KeyboardMouse);
        r.run(250, gentle);
        assert!(r.p.pos.y < 0.1, "other devices keep walking off");

        // Low steps are walked down, and nothing holds her over a floor that is gone.
        let mut r = Rig::new(vec3(0.0, 0.9, 0.0));
        r.solid(vec3(-2.0, 0.0, -2.0), vec3(2.0, 0.9, 2.0));
        r.held.device = Device::Touch;
        r.run(250, gentle);
        assert!(r.p.pos.y < 0.1 && r.p.pos.z > 2.0, "{}", r.p.pos);
        let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
        let slab = r.solid(vec3(-2.0, -1.0, -2.0), vec3(2.0, 0.0, 2.0));
        r.held.device = Device::Touch;
        r.run(10, IDLE);
        r.ph.set_enabled(slab, false);
        r.run(30, IDLE);
        assert!(r.p.pos.y < -0.5, "{}", r.p.pos);
    }
    #[test]
    fn a_short_tap_on_glass_is_a_whole_jump() {
        let peak = |device, block| {
            let mut r = Rig::new(Vec3::ZERO);
            if block {
                r.solid(vec3(-2.0, 0.0, 2.0), vec3(2.0, 1.0, 6.0));
            }
            r.held.device = device;
            r.run(5, IDLE).press(jump).run(1, FWD).let_go(jump);
            let mut peak = 0.0f32;
            for _ in 0..70 {
                r.run(1, FWD);
                peak = peak.max(r.p.pos.y);
                if r.p.on_ground() {
                    break;
                }
            }
            (peak, r.p.pos.y)
        };
        let ((touch, on), (key, _)) = (peak(Device::Touch, true), peak(Device::KeyboardMouse, false));
        assert!((touch - JUMP_HEIGHT).abs() < 0.08 && (on - 1.0).abs() < 0.02, "{touch} {on}");
        assert!(key < 0.9, "{key}");
    }
    #[test]
    fn only_long_falls_are_announced() {
        let announced = |height: f32| {
            let mut r = Rig::new(vec3(0.0, height, 0.0));
            r.p.state = Fall;
            r.p.grounded = false;
            let mut frames = 0;
            for _ in 0..200 {
                r.run(1, IDLE);
                frames += r.p.falls_hard(r.p.pos.y) as u32;
            }
            frames
        };
        assert_eq!(announced(1.3), 0);
        assert!(announced(6.0) >= 18 && announced(10.0) > 30, "{} {}", announced(6.0), announced(10.0));
        let mut r = Rig::void(vec3(0.0, 9.0, 0.0));
        r.p.state = Fall;
        r.p.grounded = false;
        r.run(60, IDLE);
        assert!(!r.p.falls_hard(40.0), "nothing below");
    }

    #[test]
    fn a_ledge_without_room_does_not_trap_her() {
        let mut r = cliff(3.2);
        // A beam in front of the wall leaves no space to hang, and a roof none to climb.
        r.solid(vec3(-2.0, 1.8, 1.0), vec3(2.0, 2.4, 1.6));
        r.solid(vec3(-2.0, 3.5, 1.9), vec3(2.0, 4.0, 6.0));
        r.p.pos = vec3(0.0, 4.2, 0.8);
        (r.p.grounded, r.p.state) = (false, Fall);
        r.run(200, FWD);
        assert!(r.p.on_ground(), "{:?} {}", r.p.state, r.p.pos);
    }
    #[test]
    fn wedged_between_rocks_she_can_jump_out() {
        let mut r = Rig::void(vec3(0.0, 0.8, 0.0));
        let (v, t) = (
            [
                vec3(-2.0, 4.0, -5.0),
                vec3(0.0, 0.0, -5.0),
                vec3(2.0, 4.0, -5.0),
                vec3(-2.0, 4.0, 5.0),
                vec3(0.0, 0.0, 5.0),
                vec3(2.0, 4.0, 5.0),
            ],
            [0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4],
        );
        r.ph.add_mesh(&v, &t, Surface::Stone);
        (r.p.grounded, r.p.state) = (false, Fall);
        r.run(90, IDLE);
        let y = r.p.pos.y;
        assert!(y > 0.0 && !r.p.on_ground());
        r.press(jump).run(12, IDLE);
        assert!(r.p.pos.y > y + 0.5, "stuck at {}", r.p.pos);
    }
    #[test]
    fn a_vanishing_floor_drops_her_even_crouching() {
        let mut r = Rig::new(Vec3::ZERO);
        r.press(crouch).run(5, IDLE);
        r.ph.set_enabled(crate::world::physics::ColId(0), false);
        r.run(30, IDLE);
        assert!(r.p.state == Fall && r.p.pos.y < -0.5);
    }

    // ---------- Climbing walls ----------
    fn vines(bottom: f32, top: f32) -> Rig {
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-4.0, 0.0, 2.0), vec3(4.0, top, 8.0));
        r.w.walls.push(ClimbWall {
            center: vec3(0.0, (bottom + top) * 0.5, 2.0),
            normal: -Vec3::Z,
            half_w: 1.5,
            half_h: (top - bottom) * 0.5,
            top_exit: true,
        });
        r
    }
    #[test]
    fn climbs_in_every_direction_and_exits_on_top() {
        let mut r = vines(0.0, 5.0);
        r.until(WallClimb, 60, FWD).run(60, FWD);
        assert!((1.2..1.9).contains(&r.p.pos.y), "{}", r.p.pos);
        assert!(r.p.anim.hands.is_some() && r.p.anim.feet.is_some() && r.heard(Sfx::Climb));
        let y = r.p.pos.y;
        r.run(30, (1.0, 0.0));
        assert!(r.p.pos.x < -0.5 && (r.p.pos.y - y).abs() < 1e-3);
        r.run(120, (1.0, 0.0));
        assert!((r.p.pos.x + 1.3).abs() < 0.01, "left the vines: {}", r.p.pos);
        r.run(30, (-1.0, -0.5));
        assert!(r.p.pos.y < y && r.p.pos.x > -1.2);
        r.until(LedgeClimb, 240, FWD).until(Ground, 90, FWD);
        assert!((r.p.pos.y - 5.0).abs() < 1e-3 && r.p.pos.z > 2.0);
        // Down again to the floor.
        let mut r = vines(0.0, 5.0);
        r.until(WallClimb, 60, FWD).run(30, FWD).until(Ground, 90, (0.0, -1.0));
        assert!(r.p.pos.y.abs() < 1e-3);
    }
    #[test]
    fn reaches_high_vines_by_jumping_and_leaves_them() {
        let mut r = vines(2.0, 6.0);
        r.run(18, FWD).press(jump).until(WallClimb, 60, FWD);
        let mut b = vines(2.0, 6.0);
        b.run(18, FWD).press(jump).until(WallClimb, 60, FWD).run(20, IDLE).press(jump).run(10, (0.0, -1.0));
        assert!(b.p.state == Jump && b.p.vel.z < -3.0);
        // Only the top of the wall leads up: from the middle a jump just hops.
        r.press(jump).run(1, IDLE);
        assert_ne!(r.p.state, LedgeClimb);
        r.until(WallClimb, 60, IDLE).run(5, IDLE).press(crouch).run(1, IDLE);
        assert_eq!(r.p.state, Fall);
    }

    // ---------- Poles and grapple ----------
    #[test]
    fn slide_releases_even_a_pumped_rope_or_pole() {
        let mut bar = Rig::void(Vec3::ZERO);
        bar.solid(vec3(-2., -1., -4.), vec3(2., 0., 1.));
        bar.w.poles.push(Pole { a: vec3(-1.5, 2.6, 3.6), b: vec3(1.5, 2.6, 3.6) });
        while bar.p.pos.z < 0.9 { bar.run(1, FWD); }
        bar.press(jump).until(PoleSwing, 60, FWD);
        for mut r in [bar, rope(5.5)] {
            r.run(21, FWD).press(slide).run(1, IDLE);
            assert_eq!((r.p.state, r.p.vel, r.p.rope), (Fall, Vec3::ZERO, None));
        }
    }

    #[test]
    fn swings_on_a_pole_and_launches_far() {
        let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
        r.solid(vec3(-2.0, -1.0, -4.0), vec3(2.0, 0.0, 1.0));
        r.w.poles.push(Pole { a: vec3(-1.5, 2.6, 3.6), b: vec3(1.5, 2.6, 3.6) });
        while r.p.pos.z < 0.9 {
            r.run(1, FWD);
        }
        r.press(jump).until(PoleSwing, 60, FWD);
        assert!(r.p.prompt == Some("prompt.launch"));
        let mut top = 0.0f32;
        r.run(25, FWD);
        for _ in 0..240 {
            r.run(1, FWD);
            let hands = r.p.pos + r.p.tilt * Vec3::Y * ARMS_UP;
            assert!((hands - vec3(hands.x, 2.6, 3.6)).length() < 0.6 && r.p.state == PoleSwing);
            top = top.max(r.p.tilt.angle_between(Quat::IDENTITY));
        }
        assert!((0.9..1.3).contains(&top), "amplitude {top}");
        r.press(jump).until(Jump, 130, FWD);
        let from = r.p.body();
        let mut last = from;
        while r.p.body().y > 0.6 {
            r.run(1, FWD);
            assert!(r.p.body().distance(last) < 0.3, "popped");
            last = r.p.body()
        }
        assert!(last.z - from.z > 4.5, "launch of {}", last.z - from.z);
        assert!(r.p.tilt.angle_between(Quat::IDENTITY) < 0.1);
    }
    #[test]
    fn chains_poles() {
        for (dz, dy) in [(3.2, 0.3), (2.6, 0.0), (4.5, -0.5), (4.0, 1.0), (5.2, -2.0)] {
            let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
            r.solid(vec3(-2.0, -1.0, -4.0), vec3(2.0, 0.0, 1.0));
            for k in 0..3 {
                let k = k as f32;
                r.w.poles.push(Pole { a: vec3(-1.5, 2.8 + dy * k, 3.2 + dz * k), b: vec3(1.5, 2.8 + dy * k, 3.2 + dz * k) })
            }
            while r.p.pos.z < 0.9 {
                r.run(1, FWD);
            }
            r.press(jump).until(PoleSwing, 60, FWD);
            for k in 1..3 {
                r.press(jump).until(Jump, 150, FWD).until(PoleSwing, 90, FWD);
                assert!(matches!(r.p.act, Act::Pole(s) if s.i == k), "{dz} {dy}: {:?}", r.p.act);
            }
        }
    }
    #[test]
    fn aimed_leaps_arrive() {
        for (d, t) in [(vec3(3.0, 1.0, 0.0), 0.6), (vec3(0.0, -2.0, 5.0), 0.9), (vec3(1.0, 0.0, 1.0), 0.5)] {
            let v = lob(d, t);
            assert!((rise_at(v.y, t) - d.y).abs() < 1e-3 && (flat(v) * t).distance(flat(d)) < 1e-3);
        }
        assert!((rise_at((2.0 * G_UP * JUMP_HEIGHT).sqrt(), (2.0 * JUMP_HEIGHT / G_UP).sqrt()) - JUMP_HEIGHT).abs() < 1e-3);
    }
    fn rope(len: f32) -> Rig {
        let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
        r.solid(vec3(-3.0, -1.0, -4.0), vec3(3.0, 0.0, 1.0));
        r.w.grapples.push(GrapplePoint { pos: vec3(0.0, 8.0, 6.0), rope: len });
        while r.p.pos.z < 0.8 {
            r.run(1, FWD);
        }
        assert_eq!(r.p.prompt, Some("prompt.grapple"));
        r.press(jump).run(14, FWD).press(grapple).run(1, FWD);
        assert!(r.p.state == GrappleSwing && r.p.rope == Some(vec3(0.0, 8.0, 6.0)) && r.heard(Sfx::Grapple));
        r
    }
    #[test]
    fn pendulum_keeps_its_energy_without_input() {
        let mut r = rope(6.0);
        r.run(60, IDLE);
        let energy = |r: &Rig| G_UP * (r.p.body().y + CENTER) + 0.5 * r.p.vel.length_squared();
        let e = energy(&r);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for _ in 0..600 {
            r.run(1, IDLE);
            let d = (r.p.body() + Vec3::Y * CENTER).distance(vec3(0.0, 8.0, 6.0));
            assert!(d < 6.02, "rope of {d}");
            (low, high) = (low.min(r.p.pos.z), high.max(r.p.pos.z));
        }
        // Only the light damping: about 12 % of the speed per second would be too much, gaining energy worse.
        let bottom = G_UP * 2.0;
        assert!(energy(&r) < e + 0.5 && (energy(&r) - bottom) > (e - bottom) * 0.05, "{e} -> {}", energy(&r));
        assert!(low < 5.5 && high > 6.5, "does not swing: {low}..{high}");
    }
    #[test]
    fn pumping_grows_the_swing_and_release_boosts() {
        let amplitude = |pump: bool| {
            let mut r = rope(6.0);
            r.run(60, IDLE);
            let mut far = 0.0f32;
            for _ in 0..420 {
                let s = if pump { r.p.vel.z.signum() } else { 0.0 };
                r.run(1, (0.0, s));
                far = far.max((r.p.body().z - 6.0).abs())
            }
            assert!(r.p.body().y + CENTER < 8.0, "over the anchor");
            far
        };
        assert!(amplitude(true) > amplitude(false) + 0.8, "{} {}", amplitude(true), amplitude(false));
        let mut r = rope(6.0);
        while r.p.pos.z < 8.0 || r.p.vel.z < 2.0 {
            r.run(1, FWD);
            assert!(r.seen.len() < 9 && r.p.t < 12.0)
        }
        let v = r.p.vel;
        r.press(jump).run(1, FWD);
        assert!(r.p.state == Jump && r.p.rope.is_none() && r.p.vel.z >= v.z - 0.01 && r.p.vel.y > 3.0 && r.heard(Sfx::GrappleRelease));
    }
    /// The first gap of the temple: 11.2 m between platforms, ring 7.7 m above and 5.4 m ahead.
    #[test]
    fn grapple_crosses_the_abyss() {
        for wait in [0, 6, 12] {
            let mut r = Rig::void(vec3(0.0, 0.0, -3.0));
            r.solid(vec3(-7.0, -1.0, -6.0), vec3(7.0, 0.0, 0.4));
            r.solid(vec3(-3.2, -6.0, 10.2), vec3(3.2, 0.0, 16.6));
            r.w.grapples.push(GrapplePoint { pos: vec3(0.0, 7.7, 5.4), rope: 5.5 });
            r.run(30 + wait, FWD).press(jump).run(8, FWD).press(grapple).run(1, FWD);
            assert_eq!(r.p.state, GrappleSwing);
            for _ in 0..400 {
                r.run(1, FWD);
                if r.p.vel.z > 0.0 && r.p.pos.z > 7.6 {
                    break;
                }
            }
            r.press(jump).until(Land, 90, FWD);
            assert!(r.p.pos.y.abs() < 0.01 && (11.0..15.8).contains(&r.p.pos.z), "{:?} {}", r.seen, r.p.pos);
        }
    }
    #[test]
    fn grapple_needs_range_and_sight() {
        let try_at = |p: Vec3, wall: bool, cam: f32| {
            let mut r = Rig::new(Vec3::ZERO);
            r.w.grapples.push(GrapplePoint { pos: p, rope: 6.0 });
            if wall {
                r.solid(vec3(-3.0, 2.0, 2.0), vec3(3.0, 9.0, 3.0));
            }
            r.cam = cam;
            r.run(1, IDLE).press(grapple).run(2, IDLE);
            r.p.state == GrappleSwing
        };
        assert!(try_at(vec3(0.0, 8.0, 5.0), false, 0.0));
        assert!(
            !try_at(vec3(0.0, 8.0, 5.0), true, 0.0) && !try_at(vec3(0.0, 8.0, 14.0), false, 0.0) && !try_at(vec3(0.0, 8.0, 5.0), false, PI)
        );
        // From the floor she is lifted and swings clear of it; crouch lets go.
        let mut r = Rig::new(Vec3::ZERO);
        r.w.grapples.push(GrapplePoint { pos: vec3(0.0, 8.0, 5.0), rope: 20.0 });
        r.run(1, IDLE).press(grapple).run(200, FWD);
        assert_eq!(r.p.state, GrappleSwing, "{}", r.p.pos);
        r.press(crouch).run(90, IDLE);
        assert!(r.p.on_ground() && r.p.tilt.angle_between(Quat::IDENTITY) < 0.02);
    }

    // ---------- Interaction ----------
    #[test]
    fn lever_and_block_prompts() {
        let mut r = Rig::new(Vec3::ZERO);
        r.w.usables.push(Usable { id: 7, kind: UseKind::Lever, pos: vec3(0.0, 1.0, 1.2), facing: -Vec3::Z, enabled: true });
        r.run(2, IDLE);
        assert_eq!(r.p.prompt, Some("prompt.lever"));
        r.press(interact).run(10, FWD);
        assert!(r.p.state == Interact && r.p.prompt.is_none());
        r.until(Ground, 90, IDLE);
        r.w.usables[0].enabled = false;
        r.press(interact).run(2, IDLE);
        assert_eq!(r.p.state, Ground);
        let half = Vec3::splat(0.7);
        let col = r.solid(vec3(-0.7, 0.0, 1.0), vec3(0.7, 1.4, 2.4));
        r.w.blocks.push(Block { id: 3, pos: vec3(0.0, 0.7, 1.7), half, col });
        r.run(30, FWD);
        assert_eq!(r.p.prompt, Some("prompt.push"));
        r.press(interact).run(30, FWD);
        assert!(r.p.state == Push && r.p.prompt == Some("prompt.release_block") && r.p.anim.hands.is_some());
        r.press(interact).run(2, IDLE);
        assert_eq!(r.p.state, Ground);
    }
    /// From any side, whatever she looks at, even if somebody hits her meanwhile or the button came a moment too early.
    #[test]
    fn a_lever_always_answers() {
        for k in 0..8 {
            for (look, hit) in [(0.0, false), (1.6, false), (3.1, false), (3.1, true)] {
                let mut r = Rig::new(vec3(0.0, 0.0, 0.0));
                let lever = Usable { id: 7, kind: UseKind::Lever, pos: yaw_dir(k as f32 * PI / 4.0) * 1.6, facing: -Vec3::Z, enabled: true };
                r.w.usables.push(lever);
                r.p.yaw = k as f32 * PI / 4.0 + look;
                r.run(2, IDLE);
                assert_eq!(r.p.prompt, Some("prompt.lever"), "side {k}, turned by {look}");
                r.press(interact).run(6, IDLE);
                if hit {
                    let mut ev = vec![];
                    r.p.hurt(0.1, vec3(3.0, 0.0, 0.0), &mut ev);
                }
                r.run(40, IDLE);
                assert!(matches!(r.p.act, Act::Use { done: true, .. }), "side {k}, turned by {look}, hit: {hit}");
            }
        }
        let mut r = Rig::new(Vec3::ZERO);
        r.w.usables.push(Usable { id: 7, kind: UseKind::Lever, pos: vec3(0.0, 0.0, 1.2), facing: -Vec3::Z, enabled: true });
        r.p.pos.y = 0.3;
        r.p.grounded = false;
        r.press(interact).run(16, IDLE);
        assert_eq!(r.p.state, Interact, "pressed just before landing");
    }
    // ---------- Edges that nobody marked ----------
    #[test]
    fn climbs_anything_within_her_reach() {
        for h in [1.6, 2.2, 2.9, 3.4] {
            let mut r = Rig::new(Vec3::ZERO);
            r.solid(vec3(-3.0, 0.0, 2.0), vec3(3.0, h, 30.0));
            r.run(18, FWD).press(jump).run(100, FWD);
            assert!(r.p.pos.y > h - 0.05 && r.p.on_ground(), "{h}: {:?} at {}", r.p.state, r.p.pos);
        }
        let mut r = Rig::new(Vec3::ZERO);
        r.solid(vec3(-3.0, 0.0, 2.0), vec3(3.0, 3.8, 6.0));
        r.run(18, FWD).press(jump).run(100, FWD);
        assert!(r.p.pos.y < 0.1, "too high");
    }
    #[test]
    fn feels_her_way_around_an_unmarked_block_both_ways() {
        for side in [1.0, -1.0] {
            let mut r = Rig::void(vec3(0.0, 0.0, 0.0));
            r.solid(vec3(-1.4, 0.0, 2.0), vec3(1.4, 3.0, 5.0));
            r.p = Player::new(vec3(0.0, 1.4, 1.5), 0.0);
            r.p.grounded = false;
            r.until(LedgeHang, 60, IDLE);
            let mut faces = std::collections::BTreeSet::new();
            for _ in 0..900 {
                // The camera stays behind her.
                r.cam = r.p.yaw;
                r.run(1, (side, 0.0));
                assert!(matches!(r.p.state, LedgeHang | LedgeShimmy), "{side}: {:?} at {}", r.p.state, r.p.pos);
                assert!((r.p.pos.y + HANG_DROP - 3.0).abs() < 0.3);
                faces.insert((r.p.yaw / (PI * 0.5)).round().rem_euclid(4.0) as i32);
            }
            assert_eq!(faces.len(), 4, "{side}: {faces:?}");
        }
    }
    #[test]
    fn a_round_pillar_can_be_climbed_from_every_side() {
        use crate::world::level::shapes::{Buf, Frame3};
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let mut r = Rig::new(vec3(a.sin(), 0.0, a.cos()) * 3.4);
            let mut g = Buf::default();
            g.lathe(Frame3::at(Vec3::ZERO), &[(0.84, 0.0), (0.86, 0.6), (1.18, 1.3), (1.2, 1.5), (1.2, 2.5)], 32, false);
            g.lathe(Frame3::at(Vec3::ZERO), &[(1.2, 2.5), (0.0, 2.5)], 32, false);
            let p: Vec<Vec3> = g.verts.iter().map(|v| Vec3::from(v.pos)).collect();
            r.ph.add_mesh(&p, &g.idx, Surface::Stone);
            r.cam = a + PI;
            r.p.yaw = r.cam;
            r.run(14, FWD).press(jump).run(110, FWD);
            assert!(r.seen.contains(&LedgeClimb), "{k}: {:?} at {}", r.seen, r.p.pos);
        }
    }
    /// From wherever she jumps on the way to a bar, she gets hold of it.
    #[test]
    fn a_jump_finds_the_bar() {
        for (z, x, up) in [(1.5, 0.0, 3.0), (2.2, 1.0, 3.0), (3.0, 0.5, 3.0), (3.6, 0.0, 2.8), (2.4, -1.4, 2.5), (4.0, 0.0, 2.5), (4.8, 0.0, 2.6), (5.6, 0.4, 2.6), (1.0, 0.0, 2.6)] {
            let mut r = Rig::new(Vec3::ZERO);
            r.w.poles.push(Pole { a: vec3(x - 0.6, up, z), b: vec3(x + 3.0, up, z) });
            r.press(jump).run(1, FWD);
            assert!((0..70).any(|_| { r.run(1, FWD); r.p.state == PoleSwing }), "bar at {x} {up} {z}: {:?} at {:.2}", r.p.state, r.p.pos);
        }
    }
    #[test]
    fn combat_owns_melee_and_the_combo() {
        let mut r = Rig::new(Vec3::ZERO);
        (r.p.state, r.p.anim.combo) = (Melee, 1);
        r.run(10, IDLE);
        assert!(r.p.state == Melee && r.p.anim.combo == 1 && r.p.t > 0.1);
        r.p.anim.combo = 2;
        r.run(1, IDLE);
        assert!(r.p.t < 0.05, "a new hit restarts the clock");
        r.until(Ground, 60, IDLE);
        r.aim = Some(vec3(0.0, 1.0, 10.0));
        r.run(60, (1.0, 0.0));
        assert!(
            r.p.anim.local_vel.x > 2.5 && r.p.anim.local_vel.y.abs() < 1.5 && yaw_dir(r.p.yaw).z > 0.8,
            "strafe {:?}",
            r.p.anim.local_vel
        );
    }

    // ---------- The real level ----------
    /// Plays the main route of the level leg by leg with nothing but the stick and the buttons.
    /// Ignored by default because it depends on the level: `cargo test --lib main_route -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn plays_the_main_route() {
        // With the last checkpoint active every gate is open.
        let var = |name| std::env::var(name).ok().and_then(|v| v.parse::<usize>().ok());
        let (from, legs) = (var("ROUTE_FROM"), var("ROUTE_LEGS").unwrap_or(usize::MAX));
        let last = crate::world::level::build(Default::default()).checkpoints.len() - 1;
        let mut b = Bot::new(from.unwrap_or(last) as u32, from.unwrap_or(0));
        let route = b.route.clone();
        let start = b.r.p.pos;
        let first = (0..route.len()).min_by(|x, y| route[*x].to.distance(start).total_cmp(&route[*y].to.distance(start))).unwrap();
        let mut failed = vec![];
        for (k, leg) in route.iter().enumerate().skip(if from.is_some() { first } else { 0 }).take(legs) {
            let start = b.r.seen.len();
            match b.go(k) {
                Ok(n) => println!(
                    "{k:3} {:?} ok in {:.1} s, frame {} at {:.2} hp {:.2}",
                    leg.how,
                    n as f32 * DT,
                    b.log.len(),
                    b.r.p.pos,
                    b.r.p.hp
                ),
                Err(e) => {
                    println!(
                        "{k:3} {:?} FAILED {e}: from {} to {}, at {:.2} {:?} {:?}",
                        leg.how,
                        leg.from,
                        leg.to,
                        b.r.p.pos,
                        b.r.p.state,
                        &b.r.seen[start..]
                    );
                    failed.push(k);
                    b.recover(k);
                }
            }
        }
        println!(
            "{} frames, the view was blocked in {}, too close in {}: {:?}",
            b.log.len(),
            b.blind,
            b.tight.len(),
            b.tight.chunk_by(|a, b| b - a < 30).map(|c| (c[0], c.len())).collect::<Vec<_>>()
        );
        if let Ok(path) = std::env::var("ROUTE_SCRIPT") {
            std::fs::write(path, b.script()).unwrap()
        }
        // A column or a corner may hide her for the moment the camera needs to go around it.
        assert!(failed.is_empty() && b.hidden.1 <= 36, "failed legs: {failed:?}, hidden for {} frames", b.hidden.1);
    }
    use crate::world::level::build::{Leg, Move};
    /// With `rig` it plays through the real camera and `log` keeps a script for `--script` that repeats the run on screen:
    /// `ROUTE_SCRIPT=out.txt ROUTE_FROM=2 ROUTE_LEGS=8 cargo test --lib main_route -- --ignored`, then `--warp 2 --script "$(cat out.txt)"`.
    struct Bot {
        r: Rig,
        route: Vec<Leg>,
        rig: crate::camera::CameraRig,
        log: Vec<(Vec2, Vec<(&'static str, bool)>)>,
        blind: usize,
        /// Frames in a row that something has hidden her, and the longest such stretch.
        hidden: (usize, usize),
        /// Frames with the camera so close that she does not fit in the picture.
        tight: Vec<usize>,
    }
    impl Bot {
        fn new(checkpoint: u32, start: usize) -> Self {
            let level = crate::world::level::build(Default::default());
            let route = level.route.clone();
            let mut ph = Physics::new();
            let mut w = World::from_level(level, &mut ph);
            w.restore(checkpoint, &mut ph);
            ph.step(DT);
            ph.step(DT);
            let c = w.checkpoints[start];
            let mut rig = crate::camera::CameraRig::new(c.yaw);
            rig.snap(c.pos, c.yaw);
            Self {
                r: Rig { w, ph, p: Player::new(c.pos, c.yaw), ev: vec![], cam: 0.0, aim: None, seen: vec![], held: Input::default() },
                route,
                rig,
                log: vec![],
                blind: 0,
                hidden: (0, 0),
                tight: vec![],
            }
        }
        /// Puts her where the leg `k` ends, to carry on after a failure.
        fn recover(&mut self, k: usize) {
            let p = self.route[k].to;
            let floor = self.r.ph.ray(p + Vec3::Y * 0.5, Vec3::NEG_Y, 1.0);
            let ledge = (0..self.r.w.ledges.len()).map(|i| Player::on_ledge(&self.r.w, i, p)).find(|h| {
                self.r.p.spot(&self.r.w, *h).is_some_and(|s| (s.feet + Vec3::Y * HANG_DROP - s.normal * WALL_GAP).distance(p) < 0.4)
            });
            self.r.p.respawn(floor.map_or(p, |f| f.point), dir_yaw(p - self.route[k].from));
            let walk = matches!(self.route[k].how, Move::Walk | Move::Jump | Move::Drop | Move::Mantle | Move::Ride);
            if let Some(h) = ledge.filter(|_| !walk) {
                let s = self.r.p.spot(&self.r.w, h).unwrap();
                self.r.p.pos = s.feet;
                self.r.p.grounded = false;
                self.r.p.yaw = dir_yaw(-s.normal);
                self.r.p.act = Act::Hang(h);
                self.r.p.set(LedgeHang)
            }
        }
        fn hands(&self) -> Vec3 {
            self.r.p.pos + Vec3::Y * HANG_DROP + yaw_dir(self.r.p.yaw) * WALL_GAP
        }
        /// Whether there will be ground at `p` in `t` seconds, following whatever moves near it.
        fn slab_arrives(&self, p: Vec3, t: f32) -> bool {
            (-30..=30).any(|k| {
                let q = p + Vec3::X * (k as f32 * 0.2);
                self.r
                    .ph
                    .ray(q + Vec3::Y * 0.4, Vec3::NEG_Y, 0.8)
                    .is_some_and(|h| (q + self.r.ph.motion(h.col, h.point) * (t / DT) - p).x.abs() < 0.12)
            })
        }
        fn hanging(&self) -> bool {
            matches!(self.r.p.act, Act::Hang(_))
        }
        /// Runs one frame with the world alive, looking towards `look`.
        fn frame(&mut self, look: Vec3, mv: (f32, f32)) {
            let at = self.r.p.pos;
            self.r.cam = self.rig.yaw;
            let mv = self.stick(look, mv);
            self.r.w.update(DT, &mut self.r.ph, at, 0, &mut self.r.ev);
            if self.r.p.state == LedgeSlip {
                self.r.press(interact);
            }
            let i = &self.r.held;
            let names = [("jump", i.jump), ("grapple", i.grapple), ("interact", i.interact), ("crouch", i.crouch)];
            self.log.push((mv, names.into_iter().filter(|b| b.1.pressed || b.1.held).map(|b| (b.0, b.1.pressed)).collect()));
            self.r.run(1, (mv.x, mv.y));
            for b in [&mut self.r.held.jump, &mut self.r.held.grapple, &mut self.r.held.interact] {
                if self.r.p.t > 0.4 {
                    *b = Btn::default()
                }
            }
            self.rig.update(DT + 1e-6, &Input::default(), &self.r.p, None, &self.r.w, &self.r.ph);
            let (head, eye) = (self.r.p.body() + Vec3::Y * 1.4, self.rig.cam.eye);
            if self.r.ph.ray(head, eye - head, head.distance(eye)).is_some() {
                self.blind += 1;
                self.hidden.0 += 1;
                self.hidden.1 = self.hidden.1.max(self.hidden.0);
            } else {
                self.hidden.0 = 0;
            }
            if head.distance(eye) < 1.3 {
                self.tight.push(self.log.len())
            }
        }
        /// Stick that means `mv` for someone looking towards `look`, seen from the real camera. Rounded like the script.
        fn stick(&self, look: Vec3, mv: (f32, f32)) -> Vec2 {
            let (cam, f) = (yaw_dir(self.rig.yaw), flat(look).normalize_or(yaw_dir(self.rig.yaw)));
            let world = f * mv.1 + right_of(f) * mv.0;
            let on_wall = matches!(self.r.p.act, Act::Hang(_)) && cam.dot(f).abs() > 0.5;
            let v = if on_wall { vec2(mv.0, mv.1) * cam.dot(f).signum() } else { vec2(world.dot(right_of(cam)), world.dot(cam)) };
            (v * 100.0).round() / 100.0
        }
        fn script(&self) -> String {
            let mut out: Vec<String> = vec![];
            let mut n = 0;
            while n < self.log.len() {
                let same = self.log[n..].iter().take_while(|l| l.0 == self.log[n].0).count();
                let v = self.log[n].0;
                if v != Vec2::ZERO {
                    out.push(format!("{n}-{}:mv={:.2},{:.2}", n + same - 1, v.x, v.y))
                }
                n += same;
            }
            for b in ["jump", "grapple", "interact", "crouch"] {
                let on = |k: usize| self.log.get(k).and_then(|l| l.1.iter().find(|x| x.0 == b)).map(|x| x.1);
                let mut k = 0;
                while k < self.log.len() {
                    if on(k).is_none() {
                        k += 1;
                        continue;
                    }
                    let a = k;
                    k += 1;
                    while on(k) == Some(false) {
                        k += 1
                    }
                    // A new press right after a hold needs a frame with the button up in between.
                    let end = if on(k) == Some(true) { k.saturating_sub(2) } else { k - 1 };
                    out.push(format!("{a}-{}:{b}", end.max(a)));
                }
            }
            out.join(";")
        }
        fn go(&mut self, k: usize) -> Result<usize, String> {
            let leg = self.route[k];
            let (from, to) = (leg.from, leg.to);
            let limit = match leg.how {
                Move::Walk => 1800,
                Move::Ride => 1500,
                _ => 700,
            };
            let mut pressed = false;
            let ring = |r: &Rig| r.w.grapples.iter().any(|g| g.pos.distance(to) < 0.1);
            for n in 0..limit {
                let p = &self.r.p;
                let (pos, ground, state) = (p.pos, p.on_ground(), p.state);
                if state == Dead {
                    return Err("died".into());
                }
                let d = to - pos;
                let near = flat(d).length();
                let dir = flat(d).normalize_or_zero();
                match leg.how {
                    Move::Walk | Move::Drop => {
                        if near < 0.3 && ground && d.y.abs() < 0.6 {
                            return Ok(n);
                        }
                        if self.hanging() {
                            self.r.press(crouch);
                        } else {
                            self.r.held.crouch = Btn::default()
                        }
                        self.frame(d, (0.0, if near < 1.0 { 0.45 } else { 1.0 }));
                    }
                    Move::Jump => {
                        if pressed && ground && state != Jump {
                            return if near < 1.6 { Ok(n) } else { Err(format!("landed {near:.2} m short")) };
                        }
                        let edge = self.r.ph.ray(pos + dir * 0.3 + Vec3::Y * 0.3, Vec3::NEG_Y, 0.8).is_none();
                        if !pressed && ground && (edge || flat(pos - from).dot(dir) > 0.0 && d.y > 0.4) {
                            // Moving slabs: waits for them.
                            if !self.slab_arrives(to, 0.55) {
                                self.frame(d, (0.0, 0.0));
                                continue;
                            }
                            self.r.press(jump);
                            pressed = true;
                        }
                        self.frame(d, (0.0, 1.0));
                    }
                    Move::Grab => {
                        if self.hanging() && n > 3 {
                            return Ok(n);
                        }
                        if ground && near < 1.0 && !pressed {
                            self.r.press(jump);
                            pressed = true
                        }
                        self.frame(d, (0.0, 1.0));
                    }
                    Move::Shimmy => {
                        if !self.hanging() {
                            return Err("not hanging".into());
                        }
                        let x = (to - self.hands()).dot(right_of(yaw_dir(self.r.p.yaw)));
                        if x.abs() < 0.08 || (x.abs() < 0.3 && state == LedgeHang && n > 20) {
                            return Ok(n);
                        }
                        let look = yaw_dir(self.r.p.yaw);
                        self.frame(look, (x.signum(), 0.0));
                    }
                    Move::Hop => {
                        let gap = to - self.hands();
                        if self.hanging() && n > 0 && gap.length() < 0.75 && state != LedgeSlip {
                            return Ok(n);
                        }
                        if pressed && ground {
                            return Err("fell to the floor".into());
                        }
                        let f = yaw_dir(self.r.p.yaw);
                        let x = gap.dot(right_of(f));
                        let mv = if gap.dot(f) < -1.0 {
                            (0.0, -1.0)
                        } else if x.abs() > 0.8 {
                            (x.signum(), 0.0)
                        } else {
                            (0.0, 1.0)
                        };
                        if self.hanging() && !pressed {
                            self.r.press(jump);
                            pressed = true
                        }
                        self.frame(f, if pressed { mv } else { (0.0, 0.0) });
                    }
                    Move::Mantle => {
                        if ground && (pos.y - to.y).abs() < 0.3 {
                            return Ok(n);
                        }
                        let f = yaw_dir(self.r.p.yaw);
                        self.frame(f, (0.0, 1.0));
                    }
                    Move::Vines => {
                        if ground && (pos.y - to.y).abs() < 0.3 || state == LedgeClimb {
                            return Ok(n);
                        }
                        if ground {
                            self.frame(d, (0.0, 1.0))
                        } else {
                            let f = yaw_dir(self.r.p.yaw);
                            self.frame(f, (0.0, 1.0))
                        }
                    }
                    Move::Swing if ring(&self.r) => {
                        if state == GrappleSwing {
                            return Ok(n);
                        }
                        if ground && !pressed {
                            self.r.press(jump);
                            pressed = true
                        }
                        if !ground && self.r.p.vel.y < 1.5 {
                            self.r.press(grapple);
                        }
                        self.frame(d, (0.0, 1.0));
                    }
                    Move::Swing => {
                        if ground && n > 0 {
                            return if near < 4.0 && d.y.abs() < 0.5 { Ok(n) } else { Err(format!("landed {near:.2} m away")) };
                        }
                        let anchor = self.r.p.rope.unwrap_or(pos);
                        if state == GrappleSwing && self.r.p.vel.dot(dir) > 0.0 && (pos - anchor).dot(dir) > 2.4 {
                            self.r.press(jump);
                        }
                        self.frame(d, (0.0, 1.0));
                    }
                    Move::Pole => {
                        let bar = self.r.w.poles.iter().any(|q| (q.a + q.b).distance(to * 2.0) < 1.0);
                        if bar
                            && matches!(self.r.p.act, Act::Pole(s) if (self.r.w.poles[s.i].a + self.r.w.poles[s.i].b).distance(to * 2.0) < 1.0)
                        {
                            return Ok(n);
                        }
                        if !bar && ground && n > 5 {
                            return if (pos.y - to.y).abs() < 0.4 { Ok(n) } else { Err("missed the floor".into()) };
                        }
                        let edge = self.r.ph.ray(pos + dir * 0.3 + Vec3::Y * 0.3, Vec3::NEG_Y, 0.8).is_none();
                        if !pressed && (state == PoleSwing || ground && edge) {
                            self.r.press(jump);
                            pressed = true
                        }
                        self.frame(d, (0.0, 1.0));
                    }
                    Move::Ride => {
                        if ground && near < 1.2 && d.y.abs() < 0.4 {
                            return Ok(n);
                        }
                        // Boards when the slab is close, then stands still on its middle. A slab may dock with a small gap.
                        let floor = |k: f32| self.r.ph.ray(pos + dir * k + Vec3::Y * 0.3, Vec3::NEG_Y, 0.7).is_some();
                        let wanted = near > 1.0 || d.y.abs() < 0.4;
                        let speed = if !wanted {
                            0.0
                        } else if floor(1.0) {
                            0.5
                        } else if floor(1.5) {
                            1.0
                        } else {
                            0.0
                        };
                        self.frame(d, (0.0, speed));
                    }
                }
            }
            Err("took too long".into())
        }
    }

    /// Under 11 m of water, holding jump.
    fn ascent(mv: (f32, f32), steps: usize) -> (Rig, f32) {
        use crate::world::level::build::{Aabb, Level};
        let mut r = Rig::void(vec3(0.0, 0.5, 0.0));
        let pools = vec![Aabb::new(vec3(-40.0, -4.0, -40.0), vec3(40.0, 12.0, 40.0))];
        r.w = World::from_level(Level { pools, ..Default::default() }, &mut r.ph);
        r.press(jump);
        let (mut a, mut last, mut turned) = (crate::anim::Animator::new(), None::<Vec<Quat>>, 0.0f32);
        for n in 0..steps {
            r.run(1, mv);
            a.update(DT, r.p.pos, r.p.rot(), &r.p.anim);
            let now = a.pose.rot.to_vec();
            if let Some(last) = last.filter(|_| n > 20) {
                turned = now.iter().zip(&last).map(|(a, b)| a.angle_between(*b)).fold(turned, f32::max);
            }
            last = Some(now);
        }
        (r, turned / DT)
    }
    #[test]
    fn swimming_up_is_one_smooth_stroke() {
        for mv in [(0.0, 0.0), FORWARD] {
            let (r, fastest) = ascent(mv, 180);
            assert_eq!(r.seen, [Swim], "{mv:?}");
            // She rises as fast as ever: 3.1 m/s, or 2.6 at a slant.
            let rise = (r.p.pos.y - 0.5) / 3.0;
            assert!(if mv == FORWARD { (2.5..2.75).contains(&rise) } else { (2.95..3.15).contains(&rise) }, "{rise}");
            assert!(fastest < 14.0, "a bone turns at {fastest} rad/s");
        }
    }
    #[test]
    fn holding_jump_floats_at_the_surface_until_she_leaps_somewhere() {
        let (mut r, fastest) = ascent((0.0, 0.0), 480);
        assert_eq!(r.seen, [Swim]);
        assert!((r.p.pos.y - 10.76).abs() < 0.05 && r.p.vel.y.abs() < 0.1, "{:?}", r.p.pos);
        assert!(fastest < 14.0, "a bone turns at {fastest} rad/s");
        r.run(2, FORWARD);
        assert_eq!(r.p.state, Jump);
    }
}
