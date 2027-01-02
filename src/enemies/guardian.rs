//! Sentinel, Archer and Brute, and the people and dogs of the harbour: decisions, movement and damage.
use super::{
    Blow, Field, Tokens,
    bodies::{self, Act, Attack, Stance},
    captain::Tactics,
    forge::hash,
    hazards::{Bolt, Hazards},
    hound::TUMBLE,
    pack::{self, Limbs},
    path,
    vermin,
    reel::{Reel, light},
    raiders::{flesh, person},
    rig::{Joint, Rig, Stepper, heap, smooth},
    senses::{self, CURIOUS, HIDDEN, Senses, TOUCH},
    steer::{self, angle_diff, flat, turn_towards},
    tear::{self, From},
    wits,
};
use crate::{
    types::*,
    world::{SpawnKind, Watch, physics::Physics},
};

const ASSEMBLE: f32 = 1.25;
const DYING: f32 = 1.9;
const SIGHT: f32 = 17.0;
const LEASH: f32 = 42.0;
/// Noises and calls do not draw a guardian on watch further from its post than this.
const BEAT: f32 = 12.6;
/// Whoever was on watch loses her once she is this far ahead. It has to be further than its eyes reach (`senses::range`): otherwise
/// it would find her again at once.
const AWAY: f32 = 22.0;
/// Seconds without seeing her before a guardian admits that it lost her.
const LOSE: f32 = 1.5;
/// Damage of a blow that nobody saw coming: enough for everybody but a brute or the captain.
const TAKEDOWN: f32 = 16.0;
/// Seconds that the red mark of the alarm stays.
const ALARM: f32 = 1.3;
/// Her fists and feet count for more against whoever can be thrown about: up close is the quick way through a crowd, lead is the safe one.
const FISTS: f32 = 1.25;
/// Extra reach that still counts as a close call for the perfect dodge.
const NEAR: f32 = 1.3;
pub const BOLT_SPEED: f32 = 23.0;
/// The archer stops tracking this long before shooting, so sidestepping works.
const AIM_LOCK: f32 = 0.3;
/// Whoever fell lies there for a while.
const KNOCKED_OUT: f32 = 4.2;
/// A dog that has had enough runs out of sight.
const FLEE: f32 = 3.6;
/// A guard who has not been called to the fight yet notices her at this distance.
const WARY: f32 = 9.0;
/// Seconds that the captain dodges.
const EVADE: f32 = 0.5;
/// Below this health the captain gives everything.
const DESPERATE: f32 = 0.5;

/// Phases of an attack, in seconds.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub windup: f32,
    pub active: f32,
    pub recover: f32,
    pub damage: f32,
}
pub const fn timing(a: Attack) -> Timing {
    match a {
        Attack::Swipe => Timing { windup: 0.62, active: 0.2, recover: 0.95, damage: 0.14 },
        Attack::Backswing => Timing { windup: 0.48, active: 0.2, recover: 1.1, damage: 0.14 },
        Attack::Bolt => Timing { windup: 1.15, active: 0.12, recover: 0.6, damage: 0.12 },
        Attack::Slam => Timing { windup: 1.0, active: 0.2, recover: 1.7, damage: 0.26 },
        Attack::Bash => Timing { windup: 0.6, active: 0.2, recover: 0.8, damage: 0.14 },
        Attack::Lunge => Timing { windup: 0.6, active: 0.42, recover: 0.95, damage: 0.1 },
        Attack::Lob => Timing { windup: 0.7, active: 0.16, recover: 0.7, damage: 0.17 },
    }
}
/// People have their own way with the same blows.
pub const fn timing_of(kind: SpawnKind, a: Attack) -> Timing {
    match (kind, a) {
        (SpawnKind::Thug, Attack::Swipe) => Timing { windup: 0.72, active: 0.22, recover: 1.05, damage: 0.12 },
        (SpawnKind::Thug, Attack::Backswing) => Timing { windup: 0.55, active: 0.22, recover: 1.2, damage: 0.12 },
        (SpawnKind::Gunner, Attack::Bolt) => Timing { windup: 1.2, active: 0.12, recover: 0.55, damage: 0.11 },
        (SpawnKind::Captain, Attack::Swipe) => Timing { windup: 0.58, active: 0.18, recover: 0.8, damage: 0.13 },
        (SpawnKind::Captain, Attack::Backswing) => Timing { windup: 0.46, active: 0.18, recover: 0.8, damage: 0.13 },
        // His best blow, and the time to answer it.
        (SpawnKind::Captain, Attack::Lunge) => Timing { windup: 0.66, active: 0.26, recover: 2.0, damage: 0.2 },
        (SpawnKind::Cub, Attack::Lunge) => Timing { windup: 0.55, active: 0.42, recover: 0.9, damage: 0.08 },
        (SpawnKind::Warrior, Attack::Swipe) => Timing { windup: 0.68, active: 0.22, recover: 1.0, damage: 0.13 },
        (SpawnKind::Warrior, Attack::Backswing) => Timing { windup: 0.52, active: 0.22, recover: 1.15, damage: 0.13 },
        (SpawnKind::Warrior, Attack::Bash) => Timing { windup: 0.58, active: 0.2, recover: 0.8, damage: 0.1 },
        (SpawnKind::Stalker, Attack::Lunge) => Timing { windup: 0.5, active: 0.34, recover: 1.05, damage: 0.11 },
        (SpawnKind::Spider, Attack::Lunge) => Timing { windup: 0.62, active: 0.34, recover: 1.15, damage: 0.1 },
        (SpawnKind::Captain, Attack::Bolt) => Timing { windup: 1.05, active: 0.12, recover: 0.55, damage: 0.17 },
        _ => timing(a),
    }
}
const SLAM_WAVE: f32 = 0.16;
const SLAM_RADIUS: f32 = 2.3;

#[derive(Clone, Copy, Debug)]
struct Stats {
    hp: f32,
    poise: f32,
    shield: f32,
    radius: f32,
    center: f32,
    speed: f32,
    stiff: f32,
}
const fn stats(kind: SpawnKind) -> Stats {
    match kind {
        SpawnKind::Archer => Stats { hp: 170.0, poise: 55.0, shield: 0.0, radius: 0.5, center: 1.45, speed: 3.0, stiff: 13.0 },
        SpawnKind::Brute => Stats { hp: 620.0, poise: 190.0, shield: 220.0, radius: 1.0, center: 1.6, speed: 1.9, stiff: 15.0 },
        SpawnKind::Thug => Stats { hp: 270.0, poise: 85.0, shield: 0.0, radius: 0.42, center: 1.2, speed: 3.9, stiff: 17.0 },
        SpawnKind::Gunner => Stats { hp: 190.0, poise: 60.0, shield: 0.0, radius: 0.42, center: 1.2, speed: 3.4, stiff: 17.0 },
        SpawnKind::Captain => Stats { hp: 2200.0, poise: 300.0, shield: 0.0, radius: 0.45, center: 1.25, speed: 4.3, stiff: 17.0 },
        SpawnKind::Hound => Stats { hp: 110.0, poise: 38.0, shield: 0.0, radius: 0.42, center: 0.6, speed: 7.4, stiff: 17.0 },
        SpawnKind::Cub => Stats { hp: 50.0, poise: 20.0, shield: 0.0, radius: 0.36, center: 0.5, speed: 6.6, stiff: 30.0 },
        SpawnKind::Warrior => Stats { hp: 200.0, poise: 70.0, shield: 100.0, radius: 0.44, center: 1.2, speed: 3.9, stiff: 26.0 },
        SpawnKind::Stalker => Stats { hp: 160.0, poise: 45.0, shield: 0.0, radius: 0.45, center: 1.05, speed: 5.9, stiff: 21.0 },
        SpawnKind::Spider => Stats { hp: 120.0, poise: 40.0, shield: 0.0, radius: 0.5, center: 0.5, speed: 4.9, stiff: 30.0 },
        _ => Stats { hp: 240.0, poise: 80.0, shield: 0.0, radius: 0.55, center: 1.25, speed: 4.1, stiff: 17.0 },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// A heap of stones, or somebody standing guard, waiting for its zone to be triggered.
    #[default]
    Dormant,
    /// Gets up from its stones, or comes down from the roof.
    Assemble,
    /// Called to a fight that has begun: runs in from where she could not see it.
    Enter,
    Patrol,
    /// Looks around the place where it noticed her last.
    Search,
    Hunt,
    /// Owns an attack token and closes in.
    Engage,
    Windup,
    Strike,
    Recover,
    Stagger,
    /// The captain jumps out of the line of fire.
    Evade,
    /// Falls to pieces, or falls over.
    Dying,
    /// A beaten dog runs away.
    Flee,
    Gone,
}

#[derive(Clone, Debug)]
pub struct Guardian {
    pub id: u32,
    pub kind: SpawnKind,
    pub zone: u32,
    pub mode: Mode,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub shield: f32,
    pub attack: Attack,
    /// Seconds in the current mode.
    pub t: f32,
    pub flash: f32,
    /// Point the archer shoots at.
    pub aim: Vec3,
    pub rig: Rig,
    /// Duty before it knows about her. Without one it is an ambush: it wakes up for a fight.
    pub watch: Option<Watch>,
    pub senses: Senses,
    /// Knows about her and wants her dead, even if it lost sight of her.
    pub(super) hostile: bool,
    alarm: f32,
    /// Which end of the round or place of the search comes next, and how long it has been there.
    stop: u32,
    pause: f32,
    /// Way through tall grass since it rustled last.
    waded: f32,
    home: Vec3,
    vel: Vec3,
    poise: f32,
    guard: f32,
    pub(super) cooldown: f32,
    pub(super) clock: f32,
    side: f32,
    pub(super) strafe: f32,
    rolls: u32,
    hit_done: bool,
    stepper: Stepper,
    /// Way since its last footfall.
    paces: f32,
    /// Seconds until it cries out again.
    breath: f32,
    pub(super) tactics: Tactics,
    /// Seconds until somebody who was called is all there.
    arrival: f32,
    /// Place behind something where a gunner reloads.
    pub(super) refuge: Option<Vec3>,
    /// Places to go through, the next one last.
    pub(super) route: Vec<Vec3>,
    /// Where a pot will land.
    pub(super) goal: Vec3,
    /// Seconds that it will be in the air.
    pub(super) loft: f32,
    /// A friend stands between it and her.
    pub(super) crossed: bool,
    /// Length of the thread that a spider hangs from, and how much of it is left. Felt out once.
    pub(super) thread: Option<[f32; 2]>,
    duck: f32,
    /// Direction, as seen from her, that the group left to it.
    pub(super) side_of_her: Option<f32>,
    /// Body of a cub.
    limbs: Option<Box<Limbs>>,
    pub(super) reel: Reel,
    /// Seconds for which it stands firm against the hook, after having been pulled.
    pub(crate) heels: f32,
}

/// How long it takes to fade in at a door.
const ARRIVAL: f32 = 0.6;

impl Guardian {
    pub fn new(id: u32, kind: SpawnKind, zone: u32, home: Vec3, yaw: f32) -> Self {
        let s = stats(kind);
        let count = match kind {
            SpawnKind::Archer => bodies::archer::COUNT,
            SpawnKind::Brute => bodies::brute::COUNT,
            SpawnKind::Warrior => pack::warrior::COUNT,
            SpawnKind::Spider => 1,
            k if flesh(k) => 0,
            _ => bodies::sentinel::COUNT,
        };
        let spread = if kind == SpawnKind::Brute { 1.3 } else { 0.75 };
        let mut g = Self {
            id, kind, zone, home, yaw, pos: home, mode: Mode::Dormant, hp: s.hp, shield: s.shield, attack: Attack::Swipe, t: 0.0, flash: 0.0,
            aim: home, rig: Rig::new(&heap(count, home, spread, id), home), watch: None, senses: Senses::default(), hostile: false,
            alarm: 0.0, stop: 0, pause: 0.0, waded: 0.0, vel: Vec3::ZERO, poise: s.poise, guard: 0.0, cooldown: 0.0,
            clock: id as f32 * 1.7, side: 1.0, strafe: 1.0, rolls: id, hit_done: false,
            stepper: Stepper::new([home; 2], 0.32, 0.3, 0.42), paces: 0.0, breath: 0.0, tactics: Tactics::default(), arrival: 0.0, refuge: None,
            route: vec![], goal: home, loft: 1.0, crossed: false, thread: None, duck: 0.0,
            side_of_her: None, limbs: (kind == SpawnKind::Cub).then(|| Box::new(Limbs::new(home, yaw))),
            reel: Reel::default(), heels: 0.0,
        };
        // A cub sleeps in one piece.
        if let Some(l) = &g.limbs {
            g.rig = Rig::new(&l.pose(), home);
        }
        if kind == SpawnKind::Warrior {
            g.stepper = Stepper::new(pack::stance(home, yaw), 0.26, 0.13, 0.20);
        }
        g.stepper.feet = g.ideal_feet();
        if kind == SpawnKind::Spider {
            g.rig = Rig::new(&[vermin::pose(&g)], home);
        }
        g.strafe = if g.roll() > 0.5 { 1.0 } else { -1.0 };
        g
    }

    /// Gives it a duty: from the beginning it stands there in one piece, for her to see from afar.
    pub fn post(&mut self, watch: Watch) {
        self.watch = Some(watch);
        if !flesh(self.kind) {
            self.rig = Rig::new(&self.pose(self.outlook()), self.pos);
        }
    }

    /// Next deterministic random value of this guardian.
    pub(super) fn roll(&mut self) -> f32 {
        self.rolls = self.rolls.wrapping_add(0x9E37);
        hash(self.rolls)
    }
    pub(super) fn go(&mut self, mode: Mode) {
        self.mode = mode;
        self.t = 0.0;
        match mode {
            Mode::Patrol => (self.hostile, self.senses.suspicion, self.stop, self.pause) = (false, 0.0, 0, 0.0),
            Mode::Search => (self.stop, self.pause) = (0, 0.0),
            Mode::Hunt => (self.hostile, self.senses.suspicion) = (true, 1.0),
            _ => {}
        }
    }

    /// Beaten in this very step.
    pub fn fell_now(&self) -> bool {
        self.mode == Mode::Dying && self.t == 0.0
    }
    /// Gives up the fight and runs.
    pub fn lose_heart(&mut self, tokens: &mut Tokens, hz: &mut Hazards) {
        if !flesh(self.kind) {
            return;
        }
        tokens.release(self.id);
        hz.cancel(self.id);
        self.go(Mode::Flee);
        // Nobody has hit it: no tumble.
        self.t = TUMBLE;
    }
    pub fn awake(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Dying | Mode::Flee | Mode::Gone)
    }
    /// Somebody of flesh and blood standing there: can be shot at before the fight starts.
    pub fn exposed(&self) -> bool {
        let spider = self.kind == SpawnKind::Spider;
        self.awake() && (self.mode != Mode::Assemble || spider) || self.mode == Mode::Dormant && (self.watch.is_some() || spider)
    }
    /// People without a post are not there at all until their zone calls them.
    pub fn offstage(&self) -> bool {
        self.mode == Mode::Dormant && flesh(self.kind) && self.watch.is_none()
    }
    pub fn hunting(&self) -> bool {
        self.awake() && self.hostile
    }
    /// On watch, without knowing that she is there.
    pub fn unaware(&self) -> bool {
        self.watch.is_some() && !self.hostile
    }
    /// Walking its round in peace.
    pub fn on_rounds(&self) -> bool {
        self.watch.is_some() && self.mode == Mode::Patrol
    }
    /// Found her in the step that just ended.
    pub fn raised_alarm(&self, dt: f32) -> bool {
        self.watch.is_some() && self.alarm > ALARM - dt * 1.5
    }
    /// What the mark over its head shows: how sure it is that she is there, and whether it has just found out.
    pub fn mark(&self) -> Option<(f32, bool)> {
        let doubt = matches!(self.mode, Mode::Patrol | Mode::Search) && self.senses.suspicion > 0.03;
        if self.alarm > 0.0 && self.awake() { Some((self.alarm / ALARM, true)) } else { doubt.then_some((self.senses.suspicion, false)) }
    }
    /// Floor under the web of a spider.
    pub(super) fn pos_of_thread(&self) -> Vec3 {
        self.home
    }
    pub fn velocity(&self) -> Vec3 {
        self.vel
    }
    /// Only its parts give a little.
    pub fn jolt(&mut self, vel: Vec3) {
        self.rig.kick(vel.clamp_length_max(1.5));
    }
    /// What it looks at while it does not know where she is.
    pub fn outlook(&self) -> Vec3 {
        self.pos + yaw_dir(self.gaze()) * 6.0 + Vec3::Y * if self.kind == SpawnKind::Hound { 0.8 } else { 1.5 }
    }
    /// Seconds since the alarm, while it lasts.
    pub fn barking(&self) -> Option<f32> {
        (self.alarm > 0.0 && self.awake()).then_some(ALARM - self.alarm)
    }
    /// The captain fights for his life.
    pub fn desperate(&self) -> bool {
        self.kind == SpawnKind::Captain && self.health() < DESPERATE
    }
    /// Point in the space of the body: x to its left, z forward.
    fn place(&self, local: Vec3) -> Vec3 {
        self.pos + Quat::from_rotation_y(self.yaw) * local
    }
    pub fn crown(&self) -> Vec3 {
        if flesh(self.kind) {
            return self.place(if self.kind == SpawnKind::Hound { vec3(0.0, 0.95, 0.45) } else { vec3(0.0, 1.68, 0.05) });
        }
        let head = match self.kind {
            SpawnKind::Archer => bodies::archer::HEAD,
            SpawnKind::Brute => bodies::brute::HEAD,
            SpawnKind::Cub => super::cat::piece::HEAD,
            SpawnKind::Warrior => return self.rig.joint(pack::warrior::HEAD).pos + Vec3::Y * 0.3,
            SpawnKind::Spider => 0,
            _ => bodies::sentinel::HEAD,
        };
        self.rig.joint(head).pos
    }
    pub fn center(&self) -> Vec3 {
        if self.kind == SpawnKind::Spider || !flesh(self.kind) && self.awake() && self.mode != Mode::Assemble {
            return self.rig.joint(0).pos;
        }
        self.pos + Vec3::Y * (stats(self.kind).center * if self.ducking() { 0.62 } else { 1.0 } - self.lowered())
    }
    /// Down behind his cover.
    pub fn ducking(&self) -> bool {
        self.mode == Mode::Hunt && self.tactics.ducking
    }
    pub fn radius(&self) -> f32 {
        stats(self.kind).radius
    }
    /// Height of its middle.
    pub(super) fn stature(&self) -> f32 {
        stats(self.kind).center
    }
    pub(super) fn push(&mut self, vel: Vec3) {
        self.vel = vel;
    }
    pub fn health(&self) -> f32 {
        (self.hp / stats(self.kind).hp).max(0.0)
    }
    pub fn target(&self) -> Target {
        Target { id: self.id, pos: self.center(), radius: self.radius() + 0.1, hp: self.health(), boss: self.kind == SpawnKind::Captain }
    }
    /// 0..1 dissolve amount for the renderer.
    pub fn dissolve(&self) -> f32 {
        match self.mode {
            Mode::Dying if person(self.kind) => smooth((self.t - KNOCKED_OUT + 1.2) / 1.2),
            // What moved the clay of the warriors leaves it at once.
            Mode::Dying if self.kind == SpawnKind::Warrior => smooth((self.t - 0.2) / 0.9),
            Mode::Dying => smooth((self.t - 0.75) / (DYING - 0.8)),
            Mode::Flee => smooth((self.t - FLEE + 0.7) / 0.7),
            _ => smooth(self.arrival / ARRIVAL),
        }
    }
    /// Charge shown by the core: 0 at rest, 1 at the instant of the blow.
    pub fn charge(&self) -> f32 {
        match self.mode {
            Mode::Windup => (self.t / self.timing().windup).min(1.0),
            Mode::Strike => 1.0,
            _ => 0.0,
        }
    }
    /// Side (1 = from right to left) and progress of a cut in the air, for its trail.
    pub fn cutting(&self) -> Option<(f32, f32)> {
        let dir = match self.attack {
            Attack::Swipe => 1.0,
            Attack::Backswing => -1.0,
            _ => return None,
        };
        let t = match self.mode {
            Mode::Strike => self.t,
            Mode::Recover => self.t + self.timing().active,
            // A chained cut keeps the trail of the first one out of the way.
            _ => return None,
        };
        let k = t / (self.timing().active + 0.16);
        (k < 1.0).then_some((dir, k))
    }
    pub fn timing(&self) -> Timing {
        let mut t = timing_of(self.kind, self.attack);
        if self.desperate() {
            t.windup *= 0.85;
        }
        t
    }
    /// Closing speed and reach of an attack that can meet Kaia's guard.
    fn melee_motion(&self) -> Option<(f32, f32)> {
        match self.attack {
            Attack::Swipe | Attack::Backswing => Some((6.0, 2.5)),
            Attack::Bash => Some((6.0, 2.7)),
            Attack::Lunge if person(self.kind) => Some((10.0, 2.2)),
            Attack::Lunge if self.kind == SpawnKind::Stalker => Some((11.0, 1.9)),
            Attack::Lunge => Some((10.5, 1.25)),
            Attack::Slam | Attack::Bolt | Attack::Lob => None,
        }
    }

    /// Use the same line for the onscreen warning and the physical hit.
    pub(super) fn clear_swing(&self, ph: &Physics, player: Vec3) -> bool {
        steer::visible(ph, self.center(), player + Vec3::Y * 1.1)
    }

    /// Estimate contact for the guard cue, accounting for a moving lunge.
    /// This never advances the attack or decides whether it connects.
    pub(super) fn incoming(&self, player: Vec3) -> Option<f32> {
        if self.hit_done || !matches!(self.mode, Mode::Windup | Mode::Strike) { return None }
        let (speed, reach) = self.melee_motion()?;
        let to = player - self.pos;
        if to.y.abs() > 1.5 || angle_diff(self.yaw, dir_yaw(to)).abs() >= 1.25 { return None }
        let time = self.timing();
        let (windup, active) = if self.mode == Mode::Windup {
            ((time.windup - self.t).max(0.0), time.active)
        } else {
            (0.0, time.active - self.t)
        };
        let travel = ((flat(to).length() - reach) / speed).max(0.0);
        (travel <= active && windup + travel <= 0.48).then_some(windup + travel)
    }

    /// Seconds until an archer that is charging lets go; `None` otherwise.
    pub fn drawing(&self) -> Option<f32> {
        (self.mode == Mode::Windup && self.attack == Attack::Bolt).then(|| self.timing().windup - self.t)
    }
    pub fn muzzle(&self) -> Vec3 {
        if matches!(self.kind, SpawnKind::Stalker | SpawnKind::Spider) {
            return self.center();
        }
        if flesh(self.kind) {
            return self.place(vec3(if self.kind == SpawnKind::Captain { 0.2 } else { -0.2 }, 1.46, 0.7));
        }
        bodies::bow_grip(self.rig.joint(bodies::archer::LIMB), self.rig.joint(bodies::archer::LIMB + 1))
    }
    pub fn blade_tip(&self) -> Vec3 {
        if flesh(self.kind) {
            return if self.kind == SpawnKind::Hound { self.crown() } else { self.place(vec3(-0.4, 1.95, -0.45)) };
        }
        if self.kind == SpawnKind::Warrior {
            return self.rig.joint(pack::warrior::CLUB).point(Vec3::Y * 0.72);
        }
        self.rig.joint(bodies::sentinel::BLADE).point(Vec3::Y * 1.05)
    }

    pub fn wake(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant && self.watch.is_some() {
            return self.go(Mode::Patrol);
        }
        if self.mode == Mode::Dormant && flesh(self.kind) {
            self.find(f);
            match path::entrance(f.ph, self.home, f.player, self.radius()) {
                Some(way) => {
                    if let Some(from) = way.last() {
                        (self.pos, self.route) = (*from, way);
                        self.yaw = dir_yaw(self.home - self.pos);
                        self.go(Mode::Enter);
                    }
                }
                // Nothing to hide behind anywhere near.
                None => self.arrival = ARRIVAL,
            }
            return;
        }
        if self.mode == Mode::Dormant && self.kind == SpawnKind::Spider {
            self.hostile = true;
            f.sfx(Sfx::Rustle, self.center());
            return self.go(Mode::Assemble);
        }
        if self.mode == Mode::Dormant {
            self.go(Mode::Assemble);
            self.hostile = self.watch.is_none();
            f.sfx(if self.hostile { Sfx::EnemyAlert } else { Sfx::EnemyStep }, self.pos);
            f.burst(Burst::Magic, self.pos + Vec3::Y * 0.8, Vec3::Y);
            f.burst(Burst::Dust, self.pos, Vec3::Y);
        }
    }

    pub fn update(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        self.t += f.dt;
        self.clock += f.dt;
        self.cooldown -= f.dt;
        self.guard -= f.dt;
        self.heels -= f.dt;
        self.alarm -= f.dt;
        self.breath -= f.dt;
        self.tactics.tick(f.dt);
        self.arrival = (self.arrival - f.dt).max(0.0);
        self.flash = (self.flash - f.dt * 11.0).max(0.0);
        self.poise = (self.poise + f.dt * 9.0).min(stats(self.kind).poise);
        match self.mode {
            Mode::Dormant if self.kind == SpawnKind::Spider => {
                self.hang(f);
            }
            Mode::Assemble if self.kind == SpawnKind::Spider => {
                if self.descend(f) {
                    self.cooldown = 0.5 + 0.6 * self.roll();
                    self.go(Mode::Hunt);
                }
            }
            Mode::Enter => self.come_in(f, crowd),
            Mode::Dormant if self.watch.is_some() => {
                let near = flat(f.player - self.pos).length() < WARY * (1.0 - f.cover) && (f.player.y - self.pos.y).abs() < 4.0;
                if near && steer::visible(f.ph, self.crown(), f.player + Vec3::Y * 1.3) {
                    self.wake(f);
                }
            }
            Mode::Dormant | Mode::Gone => {}
            Mode::Assemble if self.t > ASSEMBLE => {
                self.cooldown = 0.3 + 0.7 * self.roll();
                let far = flat(f.player - self.pos).length() > SIGHT;
                self.go(if far || self.watch.is_some() { Mode::Patrol } else { Mode::Hunt });
            }
            Mode::Assemble => {}
            Mode::Patrol => self.patrol(f, crowd),
            Mode::Search => self.search(f, crowd),
            Mode::Hunt => self.hunt(f, crowd, tokens, hz),
            Mode::Engage => self.engage(f, crowd, tokens, hz),
            Mode::Windup => self.windup(f, tokens, hz),
            Mode::Strike => self.strike(f, tokens, hz),
            Mode::Recover => {
                if matches!(self.kind, SpawnKind::Hound | SpawnKind::Cub | SpawnKind::Stalker) && self.t < 0.7 {
                    // Jumps back out of reach.
                    self.walk(f, yaw_dir(self.yaw) * -3.4);
                } else {
                    self.brake(f);
                }
                let wait = self.timing().recover;
                if self.t > wait && self.kind == SpawnKind::Captain {
                    self.withdraw(f);
                } else if self.t > wait {
                    self.cooldown = 0.7 + 1.1 * self.roll();
                    if wits::shooter(self.kind) {
                        self.cooldown += 1.0;
                        self.take_refuge(f);
                    }
                    self.go(Mode::Hunt);
                }
            }
            Mode::Stagger => {
                if !self.reel.airborne() && !self.dragged() { self.brake(f) }
                if self.t > self.reel.span() && !self.reel.airborne() {
                    self.recover_from_blow();
                    self.cooldown = 0.4;
                    self.go(Mode::Hunt);
                }
            }
            Mode::Evade => {
                self.vel = self.tactics.leap * 8.2 * (1.0 - 0.7 * smooth(self.t / EVADE - 0.3));
                self.shift(f, self.vel * f.dt);
                if self.t > EVADE {
                    self.go(Mode::Hunt);
                }
            }
            // Still sliding over the floor.
            Mode::Flee if self.t < TUMBLE * 0.75 => {
                self.vel *= (-f.dt * 3.5).exp();
                self.shift(f, self.vel * f.dt);
            }
            Mode::Flee => {
                let away = flat(self.pos - f.player).normalize_or(-yaw_dir(self.yaw));
                self.walk(f, away * 7.8);
                if self.vel.length() > 1.0 {
                    self.face(f, dir_yaw(self.vel), 9.0);
                }
                if self.t > FLEE {
                    self.go(Mode::Gone);
                }
            }
            Mode::Dying => {
                self.brake(f);
                if self.t > if person(self.kind) { KNOCKED_OUT } else { DYING } {
                    self.go(Mode::Gone);
                }
            }
        }
        if self.dragged() { self.ride(f) } else if self.reel.airborne() { self.fly(f, tokens, hz) } else { self.settle(f) }
        self.animate(f);
    }

    /// Moves on through tall grass. True when that is heard.
    pub fn wade(&mut self, dt: f32) -> bool {
        // On the spot it still sways.
        self.waded += (flat(self.vel).length() + 1.2) * dt;
        let heard = self.waded > 1.0;
        if heard {
            self.waded = 0.0;
        }
        heard
    }

    // ---------- Decisions ----------

    fn patrol(&mut self, f: &mut Field, crowd: Vec3) {
        self.attend(f, 0.25);
        let doubt = self.senses.suspicion;
        if doubt >= 1.0 {
            return self.find(f);
        }
        if doubt > CURIOUS {
            self.brake(f);
            self.face(f, dir_yaw(self.senses.place - self.pos), 2.6);
            if self.senses.quiet > 0.8 {
                self.go(Mode::Search);
            }
            return;
        }
        // Back from a chase it walks faster.
        let pace = if flat(self.home - self.pos).length() > 9.0 { 2.3 } else { 1.3 };
        match self.watch {
            Some(Watch::Round(a, b)) => {
                let end = if self.stop.is_multiple_of(2) { a } else { b };
                self.visit(f, end, pace, 2.8, crowd);
            }
            Some(Watch::Post(a, b)) => {
                if self.visit(f, self.home, pace, 4.5, crowd) {
                    let view = if self.stop.is_multiple_of(2) { a } else { b };
                    self.face(f, dir_yaw(view - self.pos), 1.2);
                }
            }
            None => self.wander(f, crowd),
        }
    }
    /// Slow rounds between two points, with a pause to look around at each end.
    fn wander(&mut self, f: &mut Field, crowd: Vec3) {
        let leg = (self.clock * 0.22).fract();
        let end = if (self.clock * 0.22) as u32 % 2 == 0 { 1.0 } else { -1.0 };
        let goal = self.home + yaw_dir(self.id as f32 * 1.9) * 2.8 * end;
        let d = flat(goal - self.pos);
        let speed = if leg > 0.75 || d.length() < 0.3 { 0.0 } else { 1.2 };
        self.walk(f, d.normalize_or_zero() * speed + crowd);
        if speed > 0.0 {
            self.face(f, dir_yaw(d), 2.0);
        }
    }

    /// Goes over the place where it noticed her, then around it, until the doubt is gone.
    fn search(&mut self, f: &mut Field, crowd: Vec3) {
        self.attend(f, 0.12);
        if self.senses.suspicion >= 1.0 {
            return self.find(f);
        }
        if self.senses.suspicion <= 0.0 {
            return self.go(Mode::Patrol);
        }
        if self.senses.quiet < 0.5 {
            // Something moved again: that comes first.
            (self.stop, self.pause) = (0, 0.0);
            self.brake(f);
            return self.face(f, dir_yaw(self.senses.place - self.pos), 3.2);
        }
        let around = if self.stop == 0 { Vec3::ZERO } else { yaw_dir(self.id as f32 + self.stop as f32 * 2.4) * 1.7 };
        let mut way = flat(self.senses.place + around - self.home);
        if !self.hostile {
            way = way.clamp_length_max(BEAT);
        }
        self.visit(f, self.home + way, 2.3, 1.1, crowd);
    }

    /// Walks to a place and stays there for a while before the next stop. True while it is there.
    fn visit(&mut self, f: &mut Field, place: Vec3, speed: f32, stay: f32, crowd: Vec3) -> bool {
        let d = flat(place - self.pos);
        let there = d.length() < if self.pause > 0.0 { 1.0 } else { 0.45 };
        self.walk(f, if there { Vec3::ZERO } else { d.normalize_or_zero() * speed + crowd });
        // Something in the way counts as having arrived.
        if there || self.vel.length() < 0.15 && self.t > 1.0 {
            self.pause += f.dt;
            if self.pause > stay {
                (self.stop, self.pause) = (self.stop + 1, 0.0);
            }
        } else {
            self.face(f, dir_yaw(d), 2.6);
        }
        there
    }

    /// Looks and listens. An ambusher that lost her recognises her at once; one on watch has to make sure.
    fn attend(&mut self, f: &Field, calm: f32) {
        if self.watch.is_some() {
            return self.senses.attend(f, self.crown(), self.gaze(), senses::range(self.kind), calm);
        }
        let to = f.player - self.pos;
        let near = flat(to).length() < if f.cover > HIDDEN { TOUCH } else { SIGHT };
        if near && to.y.abs() < 5.0 && steer::visible(f.ph, self.center(), f.player + Vec3::Y * 1.4) {
            self.senses.suspicion = 1.0;
        } else {
            self.senses.quiet += f.dt;
            self.senses.suspicion = (self.senses.suspicion - calm * f.dt).max(0.0);
        }
    }
    fn find(&mut self, f: &mut Field) {
        self.alert(f);
        self.rig.kick(Vec3::Y * 1.6);
    }
    /// Runs to the fight that others of its group are in.
    pub fn join(&mut self, her: Vec3) {
        if self.mode == Mode::Patrol && self.watch.is_none() && flat(her - self.pos).length() < LEASH {
            self.senses = Senses { suspicion: 1.0, place: her, quiet: 0.0 };
            self.go(Mode::Hunt);
        }
    }
    /// Raises the alarm and goes after her. Whoever was on watch needs a moment before the first blow.
    fn alert(&mut self, f: &mut Field) {
        f.sfx(if person(self.kind) { Sfx::ManAlert } else if flesh(self.kind) { Sfx::Bark } else { Sfx::EnemyAlert }, self.center());
        self.alarm = ALARM;
        self.senses = Senses { suspicion: 1.0, place: f.player, quiet: 0.0 };
        if self.watch.is_some() {
            self.cooldown = self.cooldown.max(0.6);
        }
        self.go(Mode::Hunt);
    }

    /// Follows her with the eyes during a fight. False once it has no idea where she is.
    fn track(&mut self, f: &Field) -> bool {
        let gap = flat(f.player - self.pos).length();
        let away = || gap > AWAY || !steer::visible(f.ph, self.crown(), f.player + Vec3::Y * if f.crouching { 0.8 } else { 1.3 });
        // Whoever hides from her shots knows well where she is.
        if gap > TOUCH && (f.cover > HIDDEN || self.watch.is_some() && self.refuge.is_none() && away()) {
            self.senses.quiet += f.dt;
        } else {
            (self.senses.place, self.senses.quiet) = (f.player, 0.0);
        }
        self.senses.quiet < LOSE
    }
    fn give_chase_up(&mut self, tokens: &mut Tokens) {
        tokens.release(self.id);
        self.senses.suspicion = 0.95;
        self.go(Mode::Search);
    }

    fn hunt(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        if self.kind == SpawnKind::Captain {
            return self.command(f, crowd, tokens, hz);
        }
        if flat(f.player - self.pos).length() > LEASH {
            return self.go(Mode::Patrol);
        }
        if !self.track(f) {
            return self.give_chase_up(tokens);
        }
        self.count_barred(f);
        let way = self.way_round(f);
        // Out of sight it goes for the place where it saw her last.
        let to = flat(self.senses.place - self.pos);
        let dist = to.length();
        let dir = to.normalize_or(yaw_dir(self.yaw));
        self.face(f, dir_yaw(dir), 5.0);
        let tangent = Vec3::Y.cross(dir) * self.strafe;
        let speed = self.speed();
        let level = (f.player.y - self.pos.y).abs() < 1.9;
        let want = match self.kind {
            kind if !wits::shooter(kind) && self.refuge.is_some() => self.recover_breath(self.refuge.unwrap_or(self.pos)),
            _ if way.is_some() => flat(way.unwrap_or(self.pos) - self.pos).normalize_or(dir) * speed,
            SpawnKind::Archer | SpawnKind::Gunner => self.shoot_and_hide(f, dir, dist, tangent),
            SpawnKind::Hound => dir * (dist - 5.5).clamp(-3.0, speed) + tangent * 3.0,
            SpawnKind::Brute => dir * if dist > 2.6 { speed } else { 0.0 },
            k if pack::melee(k) => self.take_place(self.senses.place, speed),
            _ => dir * (dist - 4.8).clamp(-2.0, speed) + tangent * 1.3,
        };
        self.walk(f, want + crowd);
        if self.t > 2.2 && !self.crossed {
            self.t = 0.0;
            self.strafe *= if self.roll() > 0.45 { -1.0 } else { 1.0 };
        }
        if self.cooldown > 0.0 || self.smoke_out(f, tokens, hz) {
            return;
        }
        match self.kind {
            SpawnKind::Archer | SpawnKind::Gunner => {
                // On watch it lets go whoever hangs over the void.
                let fair = self.watch.is_none() || steer::ground(f.ph, f.player, 4.0).is_some();
                let sees = dist < 28.0 && self.senses.quiet == 0.0 && steer::visible(f.ph, self.muzzle(), f.player + Vec3::Y * 1.2);
                if sees && fair && !self.crossed && tokens.take(self.id) {
                    self.aim = f.player + Vec3::Y * 1.1;
                    self.begin(Attack::Bolt, f, hz);
                }
            }
            SpawnKind::Brute if level && dist < 4.8 && tokens.take(self.id) => {
                let bash = self.shield > 0.0 && dist < 3.0 && self.roll() < 0.4;
                self.begin(if bash { Attack::Bash } else { Attack::Slam }, f, hz);
            }
            // Shield to shield there is no room for the club.
            SpawnKind::Warrior if level && self.shield > 0.0 && dist < 2.2 && tokens.take(self.id) => self.begin(Attack::Bash, f, hz),
            SpawnKind::Sentinel | SpawnKind::Thug | SpawnKind::Hound | SpawnKind::Cub | SpawnKind::Warrior | SpawnKind::Stalker | SpawnKind::Spider if level && dist < 13.0 && self.tactics.blind == 0.0 && tokens.take(self.id) => self.go(Mode::Engage),
            _ => {}
        }
    }

    pub(super) fn sure(&self, f: &Field) -> bool {
        self.senses.quiet == 0.0 && steer::visible(f.ph, self.muzzle(), f.player + Vec3::Y * 1.2)
    }

    /// Sentinel charge towards the player.
    fn engage(&mut self, f: &mut Field, crowd: Vec3, tokens: &mut Tokens, hz: &mut Hazards) {
        let captain = self.kind == SpawnKind::Captain;
        if !captain && !self.track(f) {
            return self.give_chase_up(tokens);
        }
        let to = flat(if captain { f.player } else { self.senses.place } - self.pos);
        let dir = to.normalize_or(yaw_dir(self.yaw));
        self.face(f, dir_yaw(dir), 7.0);
        // He does not come in a straight line.
        let weave = if captain { 0.7 } else if matches!(self.kind, SpawnKind::Sentinel | SpawnKind::Thug | SpawnKind::Stalker) { 0.45 } else { 0.0 };
        let weave = Vec3::Y.cross(dir) * (self.t * 5.5).sin() * self.strafe * weave * (to.length() - 2.5).clamp(0.0, 1.0);
        self.walk(f, (dir + weave) * self.speed() * 1.15 * to.length().min(1.0) + crowd * 0.4);
        let (reach, attack) = match self.kind {
            SpawnKind::Hound => (4.4, Attack::Lunge),
            SpawnKind::Cub => (4.2, Attack::Lunge),
            SpawnKind::Stalker => (4.6, Attack::Lunge),
            SpawnKind::Spider => (3.6, Attack::Lunge),
            SpawnKind::Thug => (2.0, Attack::Swipe),
            _ => (2.3, Attack::Swipe),
        };
        if to.length() < reach && self.senses.quiet == 0.0 && (captain || tokens.beat(timing_of(self.kind, attack).windup)) {
            self.begin(attack, f, hz);
        } else if self.t > 3.2 || (f.player.y - self.pos.y).abs() > 2.2 {
            tokens.release(self.id);
            if captain {
                return self.call_off();
            }
            self.cooldown = 1.0;
            self.go(Mode::Hunt);
        }
    }

    pub(super) fn begin(&mut self, attack: Attack, f: &mut Field, hz: &mut Hazards) {
        self.attack = attack;
        self.hit_done = false;
        self.go(Mode::Windup);
        if matches!(self.kind, SpawnKind::Hound | SpawnKind::Cub) {
            f.sfx(Sfx::Growl, self.center());
        }
        if attack == Attack::Slam {
            hz.marker(self.id, self.slam_point(), SLAM_RADIUS, timing(attack).windup + 0.08);
            f.sfx(Sfx::EnemyAlert, self.center());
        }
    }

    fn windup(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        let w = self.timing().windup;
        let left = w - self.t;
        if self.kind == SpawnKind::Captain && self.attack == Attack::Bolt && left > AIM_LOCK && self.sure(f) {
            // Takes aim on the move.
            self.walk(f, Vec3::Y.cross(yaw_dir(self.yaw)) * self.strafe * 1.7);
        } else {
            self.brake(f);
        }
        match self.attack {
            Attack::Bolt => {
                let chest = f.player + Vec3::Y * 1.1;
                if left > AIM_LOCK {
                    let lead = f.player_vel * (chest.distance(self.pos) / BOLT_SPEED) * 0.55;
                    self.aim = self.aim.lerp(chest + flat(lead).clamp_length_max(2.5), 1.0 - (-f.dt * 9.0).exp());
                }
                self.face(f, dir_yaw(self.aim - self.pos), 6.0);
            }
            // The slam is committed from the start: its marker does not move.
            Attack::Slam => {}
            Attack::Lob => self.face(f, dir_yaw(self.goal - self.pos), 6.0),
            _ if left > 0.15 => self.face(f, dir_yaw(f.player - self.pos), 3.2),
            _ => {}
        }
        let was = left + f.dt;
        let glints = matches!(self.kind, SpawnKind::Sentinel | SpawnKind::Thug | SpawnKind::Captain | SpawnKind::Warrior | SpawnKind::Stalker) && !matches!(self.attack, Attack::Bolt | Attack::Lob);
        if glints && left <= 0.24 && was > 0.24 {
            f.burst(Burst::Sparkle, self.blade_tip(), Vec3::ZERO);
        }
        if left <= 0.0 {
            if self.attack == Attack::Lob {
                self.let_fly(f, hz, self.timing().damage);
            }
            self.go(Mode::Strike);
        }
        debug_assert!(tokens.holds(self.id));
    }

    fn strike(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        let time = self.timing();
        let fwd = yaw_dir(self.yaw);
        match self.attack {
            Attack::Bolt if !self.hit_done => {
                self.hit_done = true;
                let from = self.muzzle();
                let dir = (self.aim - from).normalize_or(fwd);
                if self.kind == SpawnKind::Captain {
                    return self.blast(f, hz, from, dir, BOLT_SPEED, time.damage);
                }
                hz.bolts.push(Bolt { pos: from, vel: dir * BOLT_SPEED, life: 3.0, damage: time.damage, lead: flesh(self.kind) });
                let lead = flesh(self.kind);
                f.sfx(if lead { Sfx::Gunshot } else { Sfx::EnemyShot }, from);
                f.burst(if lead { Burst::Dust } else { Burst::Magic }, from, dir);
            }
            Attack::Swipe | Attack::Backswing | Attack::Bash | Attack::Lunge => {
                let Some((speed, reach)) = self.melee_motion() else { return };
                let lunge = self.attack == Attack::Lunge;
                if self.t <= f.dt * 1.5 {
                    let bark = lunge && !person(self.kind);
                    f.sfx(if bark { Sfx::Bark } else { Sfx::MeleeSwing }, self.center());
                }
                // Short lunge that never runs through the player.
                let stop = if lunge { 0.95 } else { 1.25 };
                if flat(f.player - self.pos).length() > stop {
                    self.shift(f, fwd * speed * f.dt);
                }
                self.cut(f, reach, time.damage);
            }
            Attack::Slam if !self.hit_done && self.t > 0.1 => {
                self.hit_done = true;
                self.slam(f, hz, time.damage);
            }
            _ => {}
        }
        if self.t < time.active {
            return;
        }
        // Told when it is over, so that cover takes the blow for her and only then gives way.
        if !self.hit_done && (person(self.kind) || self.kind == SpawnKind::Stalker || self.attack != Attack::Lunge) && let Some((_, reach)) = self.melee_motion() {
            f.ev.push(Event::Swing { from: self.center(), way: fwd, reach });
        }
        let close = flat(f.player - self.pos).length() < 4.0;
        if self.kind == SpawnKind::Captain {
            // Left, right, and all in: the last one leaves him open.
            match self.attack {
                Attack::Swipe if close => return self.begin(Attack::Backswing, f, hz),
                Attack::Backswing if close => return self.begin(Attack::Lunge, f, hz),
                _ => {}
            }
        } else if self.attack == Attack::Swipe && close && self.roll() < 0.5 && tokens.beat(timing_of(self.kind, Attack::Backswing).windup) {
            return self.begin(Attack::Backswing, f, hz);
        }
        tokens.release(self.id);
        self.go(Mode::Recover);
    }

    /// Frontal cut: one hit per swing.
    fn cut(&mut self, f: &mut Field, reach: f32, damage: f32) {
        let to = f.player - self.pos;
        let dist = flat(to).length();
        let front = angle_diff(self.yaw, dir_yaw(to)).abs() < 1.25;
        if to.y.abs() > 1.5 || self.hit_done || dist >= reach + NEAR || !self.clear_swing(f.ph, f.player) {
            return;
        }
        *f.near_miss = true;
        if dist < reach && front {
            self.hit_done = true;
            f.ev.push(Event::HurtPlayer { amount: damage, from: self.pos, melee: Some(self.id) });
            f.burst(Burst::Impact, f.player + Vec3::Y * 1.1, yaw_dir(self.yaw));
        }
    }

    fn slam_point(&self) -> Vec3 {
        self.pos + yaw_dir(self.yaw) * 1.9
    }
    fn slam(&mut self, f: &mut Field, hz: &mut Hazards, damage: f32) {
        let at = self.slam_point();
        hz.wave(at, 9.0, SLAM_WAVE);
        f.quake(at, 0.55);
        f.ev.push(Event::Swing { from: at, way: Vec3::ZERO, reach: SLAM_RADIUS });
        let to = f.player - at;
        if flat(to).length() < SLAM_RADIUS + NEAR && to.y.abs() < 1.8 {
            *f.near_miss = true;
            if flat(to).length() < SLAM_RADIUS {
                f.hurt(damage, at);
                // The blow already landed: its own wave must not hit again.
                if let Some(w) = hz.waves.last_mut() {
                    w.hit = true;
                }
            }
        }
    }

    // ---------- Damage ----------

    /// Applies a hit and returns the damage dealt.
    pub fn damage(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, hit: Blow) -> f32 {
        let Blow { amount, at, dir, by_hand, how, .. } = hit;
        let amount = amount * if by_hand && light(self.kind) { FISTS } else { 1.0 };
        if self.mode == Mode::Dormant && self.exposed() {
            if self.watch.is_some() { self.go(Mode::Patrol) } else { self.wake(f) }
        }
        let rising = self.mode == Mode::Assemble && self.kind != SpawnKind::Spider;
        if rising || matches!(self.mode, Mode::Flee | Mode::Dormant | Mode::Dying | Mode::Gone) {
            return 0.0;
        }
        let surprised = matches!(self.mode, Mode::Patrol | Mode::Search);
        let ambushed = surprised && by_hand;
        // Whatever blow it is, nobody of her size gets up again from an ambush.
        let strength = if !ambushed { 1.0 } else if light(self.kind) { TAKEDOWN.max(self.hp / amount.max(0.01) + 0.01) } else { TAKEDOWN };
        if surprised && amount * strength < self.hp {
            self.alert(f);
        }
        // A slide goes in under the round shield of a warrior.
        let tripped = self.kind == SpawnKind::Warrior && by_hand && (f.crouching || how == Some(Strike::Legs));
        if self.blocks(dir) && !tripped {
            let force = match how {
                // Both palms go through a round shield, and the big one takes two of them.
                Some(Strike::Break) => 2.6,
                Some(Strike::Slam | Strike::Shove) => 1.2,
                _ if self.kind == SpawnKind::Warrior && !by_hand => 0.22,
                _ => 1.0,
            };
            return self.hit_shield(f, tokens, hz, amount * force, at, dir);
        }
        if ambushed {
            f.burst(Burst::Sparkle, at, Vec3::Y);
            f.ev.push(Event::SlowMo(0.3));
        }
        let from_behind = self.kind == SpawnKind::Brute && flat(dir).normalize_or_zero().dot(yaw_dir(self.yaw)) > 0.3;
        let captain = self.kind == SpawnKind::Captain;
        let open = captain && self.mode == Mode::Recover && self.attack == Attack::Lunge;
        let weight = if from_behind { 1.7 } else if open { 1.4 } else if self.mode == Mode::Evade { 0.4 } else { 1.0 };
        // Nobody takes the captain down in one go.
        let dealt = amount * weight * if captain { strength.min(3.0) } else { strength };
        self.hp -= dealt;
        self.flash = 1.0;
        self.rig.kick(dir * (1.2 + amount * 0.05));
        if !flesh(self.kind) {
            f.sfx(Sfx::EnemyHit, at);
        } else if self.hp > 0.0 {
            self.cry(f);
        }
        // Fists and feet bring sparks of their own.
        if how.is_none() || from_behind { f.burst(if from_behind && !flesh(self.kind) { Burst::Magic } else { Burst::Impact }, at, -dir); }
        if self.hp <= 0.0 {
            self.die(f, tokens, hz, dir);
            return dealt;
        }
        if let Some(how) = how.filter(|_| light(self.kind)) {
            self.take_blow(f, tokens, hz, how, dir);
        } else if tripped || self.kind == SpawnKind::Cub && by_hand && self.mode == Mode::Strike {
            // Off its feet, or kicked out of the air.
            self.stagger(f, tokens, hz, dir);
            self.vel = flat(dir) * if self.kind == SpawnKind::Cub { 9.0 } else { 3.0 };
        } else if self.guard <= 0.0 {
            self.poise -= dealt * if amount >= 30.0 { 1.6 } else { 1.0 };
            if self.poise <= 0.0 {
                self.stagger(f, tokens, hz, dir);
            }
        }
        if captain {
            self.flinch(f, tokens, dealt);
        } else {
            self.flinch_from(f, tokens, hz, dealt);
        }
        dealt
    }

    /// Flesh and blood cries out when it is hurt, but not at every blow.
    pub(super) fn cry(&mut self, f: &mut Field) {
        if flesh(self.kind) && self.breath <= 0.0 {
            self.breath = 0.8 + 0.5 * self.roll();
            f.sfx(if person(self.kind) { Sfx::ManHurt } else { Sfx::Yelp }, self.center());
        }
    }
    /// The shield covers the front unless the brute is recovering from a blow.
    pub(super) fn blocks(&self, dir: Vec3) -> bool {
        let open = matches!(self.mode, Mode::Recover | Mode::Stagger) || (self.mode == Mode::Strike && self.attack == Attack::Slam);
        self.shield > 0.0 && !open && flat(dir).normalize_or_zero().dot(yaw_dir(self.yaw)) < -0.3
    }
    fn hit_shield(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, amount: f32, at: Vec3, dir: Vec3) -> f32 {
        self.shield -= amount;
        f.burst(Burst::Sparkle, at, -dir);
        f.sfx(Sfx::EnemyHit, at);
        if self.shield <= 0.0 {
            // Shot to pieces or torn off, it ends up on the floor.
            self.drop_shield(f, at + dir * 4.0, 0.5);
            f.burst(Burst::Explosion, at, -dir);
            f.sfx(Sfx::PlateTear, at);
            self.stagger(f, tokens, hz, dir);
        }
        0.0
    }
    /// Off its balance: now is the time.
    pub fn reeling(&self) -> bool {
        self.mode == Mode::Stagger
    }
    /// A cub in the air: 0..1.
    pub(super) fn leaping(&self) -> Option<f32> {
        (self.kind == SpawnKind::Cub && self.mode == Mode::Strike).then(|| self.act().1)
    }
    /// Its shield goes its own way.
    fn drop_shield(&mut self, f: &mut Field, towards: Vec3, force: f32) {
        let (from, piece) = match self.kind {
            SpawnKind::Warrior => (From::Warrior((self.id / super::ID_STEP) as usize % 2), pack::warrior::SHIELD),
            _ => (From::Brute, bodies::brute::SHIELD),
        };
        f.scraps.tear(&mut self.rig, from, piece, towards, force);
    }
    /// The hook tears the shield off its arm.
    pub(super) fn disarm(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        let to = flat(f.player - self.pos).normalize_or(yaw_dir(self.yaw));
        let at = self.rig.joint(pack::warrior::SHIELD).pos;
        self.shield = 0.0;
        let to_her = f.player;
        self.drop_shield(f, to_her, 0.3);
        tear::rupture(f, at, to, 0.15);
        self.stagger(f, tokens, hz, to);
        self.vel = to * 2.6;
    }
    /// What the hook can pull at.
    pub(super) fn buckle(&self) -> Option<Vec3> {
        (self.kind == SpawnKind::Warrior && self.hunting() && self.shield > 0.0 && self.mode != Mode::Stagger).then(|| self.rig.joint(pack::warrior::SHIELD).pos)
    }
    /// Whoever called it is no more: it goes back to being stone.
    pub(super) fn crumble(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards) {
        if self.awake() {
            self.die(f, tokens, hz, Vec3::ZERO);
        }
    }
    fn stagger(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, dir: Vec3) {
        self.recoil(tokens, hz, dir);
        f.burst(Burst::Dust, self.pos, Vec3::Y);
    }

    pub(super) fn recoil(&mut self, tokens: &mut Tokens, hz: &mut Hazards, dir: Vec3) {
        self.cut_loose();
        tokens.release(self.id);
        hz.cancel(self.id);
        self.poise = stats(self.kind).poise;
        self.guard = 2.6;
        self.vel = flat(dir) * if self.kind == SpawnKind::Brute { 1.5 } else { 5.0 };
        self.rig.kick(dir * 4.0 + Vec3::Y * 1.5);
        self.tactics.drop_it();
        self.recover_from_blow();
        self.go(Mode::Stagger);
    }
    pub(super) fn die(&mut self, f: &mut Field, tokens: &mut Tokens, hz: &mut Hazards, dir: Vec3) {
        self.cut_loose();
        tokens.release(self.id);
        hz.cancel(self.id);
        let c = self.center();
        // Falls on from where the blow has taken it.
        if !flesh(self.kind) { self.recover_from_blow() }
        if flesh(self.kind) {
            let man = person(self.kind);
            self.go(if man { Mode::Dying } else { Mode::Flee });
            self.vel = flat(dir) * if man { 2.0 } else { 3.4 };
            f.ev.push(Event::EnemyDied(self.id));
            return f.sfx(if man { Sfx::ManDown } else { Sfx::Yelp }, c);
        }
        self.go(Mode::Dying);
        self.rig.shatter(c, flat(dir) * 1.8, if self.kind == SpawnKind::Brute { 3.6 } else { 2.8 });
        f.ev.push(Event::EnemyDied(self.id));
        f.sfx(Sfx::EnemyDie, c);
        f.burst(Burst::Explosion, c, Vec3::Y * 0.3);
        f.burst(Burst::Magic, c, Vec3::Y);
        f.ev.push(Event::Shake(0.2));
    }

    // ---------- Movement ----------

    pub(super) fn speed(&self) -> f32 {
        let rage = if self.kind == SpawnKind::Brute && self.shield <= 0.0 { 1.5 } else { 1.0 };
        stats(self.kind).speed * rage
    }
    pub(super) fn face(&mut self, f: &Field, yaw: f32, rate: f32) {
        self.yaw = turn_towards(self.yaw, yaw, rate * f.dt);
    }
    pub(super) fn walk(&mut self, f: &mut Field, want: Vec3) {
        let speed = want.length();
        let goal = if speed > 0.05 { steer::steer(f.ph, self.pos, want / speed, self.radius(), &mut self.side) * speed } else { Vec3::ZERO };
        if speed > 0.05 && goal == Vec3::ZERO {
            self.strafe = -self.strafe;
        }
        self.vel += (goal - self.vel) * (1.0 - (-f.dt * 6.0).exp());
        self.shift(f, self.vel * f.dt);
    }
    fn brake(&mut self, f: &mut Field) {
        self.vel *= (-f.dt * 7.0).exp();
        self.shift(f, self.vel * f.dt);
    }
    /// Moves by `delta` only if the way is clear: inertia and lunges must respect edges too.
    fn shift(&mut self, f: &mut Field, delta: Vec3) {
        let len = delta.length();
        if len < 1e-5 {
            return;
        }
        if !steer::clear(f.ph, self.pos, delta / len, self.radius() * 0.7) {
            self.vel = Vec3::ZERO;
            return;
        }
        self.pos += delta;
        let apart = flat(self.pos - f.player);
        let min = self.radius() + 0.35;
        if apart.length() < min && (f.player.y - self.pos.y).abs() < 1.8 {
            self.pos -= delta;
        }
    }
    /// Follows the height of the floor softly.
    fn settle(&mut self, f: &Field) {
        if let Some(y) = steer::ground(f.ph, self.pos, 3.0) {
            self.pos.y += (y - self.pos.y).clamp(-6.0 * f.dt, 6.0 * f.dt);
        }
    }

    // ---------- Animation ----------

    fn ideal_feet(&self) -> [Vec3; 2] {
        if self.kind == SpawnKind::Warrior {
            return pack::stance(self.pos, self.yaw);
        }
        [0.46, -0.46].map(|x| self.pos + Quat::from_rotation_y(self.yaw) * vec3(x, 0.0, 0.05))
    }

    fn animate(&mut self, f: &mut Field) {
        if self.kind == SpawnKind::Brute && self.awake() {
            self.stepper.time = if self.shield > 0.0 { 0.42 } else { 0.3 };
            if let Some(k) = self.stepper.update(f.dt, self.ideal_feet()) {
                f.sfx(Sfx::EnemyStep, self.stepper.feet[k]);
                f.burst(Burst::Dust, self.stepper.feet[k], Vec3::Y * 0.3);
            }
        }
        if self.kind == SpawnKind::Warrior && self.awake() {
            let pace = flat(self.vel).length();
            (self.stepper.time, self.stepper.stride) = (0.26 - 0.025 * pace.min(4.0), 0.14 + 0.05 * pace);
            if let Some(k) = self.stepper.update(f.dt, self.ideal_feet()) {
                f.sfx(Sfx::StepStone, self.stepper.feet[k]);
            }
        }
        if flesh(self.kind) {
            let pace = flat(self.vel).length();
            self.paces += pace * f.dt;
            let long = if person(self.kind) { 0.55 + 0.17 * pace } else { 0.3 + 0.12 * pace };
            if self.paces > long && self.exposed() {
                self.paces = 0.0;
                f.sfx(Sfx::StepStone, self.pos);
            }
            return;
        }
        // Whoever stands guard breathes and looks around; far away nobody sees that.
        let guards = self.watch.is_some() && flat(self.pos - f.player).length() < 50.0;
        self.duck += (f32::from(u8::from(self.ducking())) - self.duck) * (1.0 - (-f.dt * 9.0).exp());
        let gone = self.mode == Mode::Gone || self.mode == Mode::Dormant && !guards && self.kind != SpawnKind::Spider;
        if gone {
            return;
        }
        let calm = matches!(self.mode, Mode::Dormant | Mode::Patrol | Mode::Search);
        let look = if calm { self.pos + yaw_dir(self.gaze()) * 6.0 + Vec3::Y * 0.8 } else { f.player + Vec3::Y * 1.2 };
        if let Some(mut l) = self.limbs.take() {
            l.step(f.dt, self, self.act().1, self.clock, look);
            self.limbs = Some(l);
        }
        let mut pose = self.pose(f.player);
        if self.mode == Mode::Stagger { pose.iter_mut().for_each(|j| *j = self.bowl(*j)) }
        let base = stats(self.kind).stiff;
        // Assembling starts lazy and snaps into place, one piece after another.
        let (mode, t, kind) = (self.mode, self.t, self.kind);
        let stiff = |k: usize| match mode {
            // It wakes up in one piece.
            Mode::Assemble if kind == SpawnKind::Cub => base,
            Mode::Assemble => base * smooth((t - k as f32 * 0.05) / 0.7) * 0.8,
            Mode::Strike => base * 2.6,
            Mode::Windup => base * 1.3,
            // Limp, but not so much that a blow is not to be seen.
            Mode::Stagger => base * if self.reel.flat_out() { 1.1 } else { 0.8 },
            _ => base,
        };
        self.rig.follow(f.dt, &pose, self.pos, self.pos.y, stiff);
    }

    /// Direction of the eyes while it does not know where she is: from side to side, or fixed on what it has just noticed.
    fn gaze(&self) -> f32 {
        let news = self.senses.suspicion > 0.1 && self.senses.quiet < 0.8;
        if news {
            let to = dir_yaw(self.senses.place - self.pos);
            return self.yaw + steer::angle_diff(self.yaw, to).clamp(-1.2, 1.2);
        }
        self.yaw + (self.clock * 0.7).sin() * 0.7
    }

    /// What its body is at, and how far it has come, 0..1.
    pub(super) fn act(&self) -> (Act, f32) {
        let time = self.timing();
        let (act, span) = match self.mode {
            Mode::Windup => (Act::Windup, time.windup),
            Mode::Strike => (Act::Strike, time.active),
            Mode::Recover => (Act::Recover, time.recover),
            Mode::Stagger => (Act::Reel, self.reel.span()),
            _ => (Act::Idle, 1.0),
        };
        (act, (self.t / span).min(1.0))
    }

    fn pose(&self, player: Vec3) -> Vec<Joint> {
        if let Some(l) = &self.limbs {
            return l.pose();
        }
        if self.kind == SpawnKind::Spider {
            return vec![vermin::pose(self)];
        }
        let (act, k) = self.act();
        let rot = Quat::from_rotation_y(self.yaw);
        let v = rot.inverse() * self.vel;
        let calm = matches!(self.mode, Mode::Dormant | Mode::Patrol | Mode::Search);
        let ahead = self.pos + yaw_dir(self.gaze()) * 6.0 + Vec3::Y * 1.3;
        let look = if matches!(self.attack, Attack::Bolt | Attack::Lob) && act != Act::Idle { self.aim } else if calm { ahead } else { player + Vec3::Y * 1.3 };
        let s = Stance {
            root: Joint::new(self.pos, rot), clock: self.clock, vel: vec2(v.x, v.z), act, attack: self.attack, k, look,
            feet: self.stepper.feet, sway: self.stepper.sway(), shield: self.shield > 0.0, duck: self.duck,
        };
        match self.kind {
            SpawnKind::Archer => bodies::archer(&s),
            SpawnKind::Brute => bodies::brute(&s),
            SpawnKind::Warrior => pack::warrior(&s),
            _ => bodies::sentinel(&s),
        }
    }
}
