//! The Jaguar of the Well: the idol that guards the city under the roots. It fights on the ground, and every blow has its answer.
//!
//! 1. The hunter prowls around her. It leaps at a marked place, strikes with its claws, which she can turn aside, and sweeps with its
//!    tail, to be jumped or ducked. Parries crack the plates of its paws; those and shots at the gem on its chest bring it to its knees,
//!    with its head in reach.
//! 2. The flood: water breaks out of the floor along marked lines, and then it charges. Behind a pillar she makes it run into the stone;
//!    the hook on the ring of its collar pulls it off balance while it braces itself, and takes a third of the collar along each time.
//! 3. The roots: in the dark only its eyes show. Her lamp in them makes it rear up and bare its heart. Once it calls its cubs.
//!
//! In the end the stone lets go of what it held: a small living jaguar steps out, looks at her and walks away.
use super::{
    Field,
    cat::{self, Carriage, IDOL, LIVING, Paws, piece::*},
    forge::hash,
    hazards::{Hazards, Marker, Shape},
    models::jaguar::{GEM_AT, HEART_AT, RING_AT, SIDE_RING_AT, extra::{COLLAR, COLLARS, COUNT as PIECES, GARDEN, GEM, HEART, PLATE}},
    rig::{Joint, Rig, smooth},
    steer::{self, angle_diff, flat, turn_towards},
    tear::{self, Armour, Tug},
};
use crate::{types::*, world::physics::Physics};
use std::f32::consts::{PI, TAU};

pub mod part {
    pub const BODY: u32 = 0;
    pub const GEM: u32 = 1;
    pub const HEAD: u32 = 2;
    pub const HEART: u32 = 3;
    pub const FLANK: u32 = 4;
}

pub const PHASE_HP: [f32; 3] = [1650.0, 1800.0, 1600.0];
/// Damage to the gem, or cracks worth as much, that brings it to its knees.
const BALANCE: [f32; 3] = [230.0, 260.0, 260.0];
/// What a parry takes from its balance.
const PARRIED: f32 = 80.0;
/// Parries that a plate takes until it breaks.
const PLATE_LIFE: u8 = 2;

pub const PILLAR: f32 = 0.75;
pub const PILLAR_HIGH: f32 = 5.2;
pub const CHUNKS: usize = 7;
pub const CHUNK_HIGH: f32 = 0.62;

const AWAKEN: f32 = 3.6;
const SHIFT: f32 = 2.8;
const PACE: [f32; 3] = [3.4, 4.0, 3.8];
const POUNCE_WINDUP: f32 = 0.80;
const POUNCE_TIME: f32 = 0.55;
const POUNCE_LAND: f32 = 0.95;
const POUNCE_RADIUS: f32 = 2.1;
const CLAW_WINDUP: [f32; 2] = [0.70, 0.54];
const CLAW_TIME: f32 = 0.20;
const CLAW_REST: f32 = 1.05;
const REEL: f32 = 0.85;
const TAIL_WINDUP: f32 = 0.66;
const TAIL_TIME: f32 = 0.42;
const TAIL_REST: f32 = 0.55;
pub const TAIL_REACH: f32 = 4.2;
const KNEEL: f32 = 0.45;
const DOWN: f32 = 5.2;
const STUNNED: f32 = 6.2;
const RISE: f32 = 0.9;
const SURGE: f32 = 2.9;
/// How long a line on the floor is announced, how fast the water runs along it and how long it stands.
pub const JET_WARNING: f32 = 1.05;
pub const JET_SPEED: f32 = 26.0;
pub const JET_STAY: f32 = 0.55;
pub const JET_WIDE: f32 = 0.85;
const BRACE: f32 = 1.45;
const BRACE_LOCK: f32 = 0.40;
const CHARGE_SPEED: f32 = 16.0;
const SKID: f32 = 1.0;
const HIDE: f32 = 7.0;
/// It watches from the dark while its cubs are about, but not for ever.
const WATCH: f32 = 15.0;
const DAZZLE: f32 = 0.75;
const REAR: f32 = 0.55;
const REARED: f32 = 5.4;
const CUBS: u32 = 3;
pub const BLAST: f32 = 3.6;
/// The fight is over once it has looked at her.
const FAREWELL: f32 = 6.0;
const LEFT: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dormant,
    Awaken,
    Prowl,
    /// Comes close for its claws.
    Stalk,
    Pounce,
    Claws,
    /// A parry threw its paw aside.
    Reel,
    Tail,
    /// Roars, and the floor breaks open.
    Surge,
    /// Ready to charge, with the ring of its collar in reach of the hook.
    Brace,
    Charge,
    Skid,
    /// On its knees.
    Down,
    Rise,
    /// Somewhere in the dark.
    Hide,
    Reared,
    Shift,
    Dying,
    Gone,
}

/// Water on its way out of the floor: from `at` along `dir`.
#[derive(Clone, Copy, Debug)]
pub struct Jet {
    pub at: Vec3,
    pub dir: Vec3,
    pub long: f32,
    pub t: f32,
    hit: bool,
}
impl Jet {
    /// Where the water stands now: from, to along the line.
    pub fn front(&self) -> Option<(f32, f32)> {
        let run = (self.t - JET_WARNING) * JET_SPEED;
        (run > 0.0).then(|| ((run - JET_STAY * JET_SPEED).max(0.0), run.min(self.long))).filter(|(a, b)| a < b)
    }
    fn over(&self) -> bool {
        self.t > JET_WARNING + JET_STAY + self.long / JET_SPEED
    }
}

/// A column of the arena that its weight can bring down.
#[derive(Clone, Debug)]
pub struct Pillar {
    pub at: Vec3,
    pub broken: bool,
    /// The pieces of it that fell, and for how long they have been falling.
    pub rubble: Rig,
    pub since: f32,
}

/// What was inside the stone.
#[derive(Clone, Debug)]
pub struct Spirit {
    pub pos: Vec3,
    pub yaw: f32,
    pub pose: Vec<Joint>,
    /// 1 = there, 0 = gone among the trees.
    pub presence: f32,
    now: Carriage,
    paws: Paws,
    vel: Vec3,
}

#[derive(Clone, Debug)]
pub struct Jaguar {
    pub id: u32,
    pub zone: u32,
    pub mode: Mode,
    pub t: f32,
    pub phase: u8,
    /// On the floor, under the middle of its body.
    pub pos: Vec3,
    pub yaw: f32,
    pub flash: f32,
    /// Part that was hit last: only that one lights up.
    pub struck: u32,
    pub rig: Rig,
    pub pillars: Vec<Pillar>,
    pub jets: Vec<Jet>,
    /// Parries that each front paw has taken.
    pub cracks: [u8; 2],
    /// 0..1: how blinded it is by the flashlight.
    pub dazzled: f32,
    /// 0..1: how much of it the dark hides.
    pub veil: f32,
    pub spirit: Option<Spirit>,
    /// Cubs that it calls in this very step.
    pub calls: u32,
    /// Cubs still about.
    pub litter: usize,
    called: bool,
    seg: f32,
    balance: f32,
    vel: Vec3,
    now: Carriage,
    paws: Paws,
    /// Weight of the place each paw is told to go to, against the one of its gait.
    told: [f32; 4],
    clock: f32,
    turn: f32,
    pattern: u32,
    beat: u32,
    beats: u32,
    paw: usize,
    rest: f32,
    count: u32,
    from: Vec3,
    aim: Vec3,
    hit_done: bool,
    center: Vec3,
    radius: f32,
    /// The hook in the ring of its collar.
    pub(super) tug: Option<Tug>,
}

impl Jaguar {
    pub fn new(id: u32, zone: u32, pos: Vec3, yaw: f32, pillars: &[Vec3]) -> Self {
        let root = Joint::new(pos, Quat::from_rotation_y(yaw));
        let paws = Paws::new(IDOL.stand(root));
        let mut s = Self {
            id, zone, pos, yaw, mode: Mode::Dormant, t: 0.0, phase: 1, flash: 0.0, struck: part::BODY, rig: Rig::default(), jets: vec![], cracks: [0; 2], dazzled: 0.0, veil: 0.0,
            pillars: pillars.iter().map(|at| Pillar { at: *at, broken: false, rubble: Rig::default(), since: 0.0 }).collect(),
            spirit: None, calls: 0, litter: 0, called: false, seg: PHASE_HP[0], balance: 0.0, vel: Vec3::ZERO, now: Carriage { root, paws: paws.at, ..Default::default() }, paws, told: [0.0; 4],
            clock: 0.0, turn: 1.0, pattern: 0, beat: 0, beats: 2, paw: 0, rest: 0.0, count: 0, from: pos, aim: pos, hit_done: false, center: pos, radius: 16.0, tug: None,
        };
        s.now = s.carriage(pos + yaw_dir(yaw) * 9.0);
        s.rig = Rig::new(&s.pose(), pos);
        s
    }
    fn go(&mut self, mode: Mode) {
        (self.mode, self.t, self.hit_done, self.count) = (mode, 0.0, false, 0);
    }
    fn k(&self) -> usize {
        self.phase as usize - 1
    }
    /// Stands still at its place at once.
    #[cfg(test)]
    pub(super) fn settle(&mut self) {
        let root = Joint::new(self.pos, Quat::from_rotation_y(self.yaw));
        (self.paws, self.vel, self.rest, self.beats, self.beat) = (Paws::new(IDOL.stand(root)), Vec3::ZERO, DOWN, 2, 0);
        (self.hit_done, self.count, self.from) = (false, 0, self.pos);
        self.now = self.carriage(self.pos + self.front() * 9.0);
        self.rig = Rig::new(&self.pose(), self.pos);
        self.jets.clear();
    }
    #[cfg(test)]
    pub(super) fn aim_at(&mut self, at: Vec3) {
        self.aim = at;
    }
    fn front(&self) -> Vec3 {
        yaw_dir(self.yaw)
    }

    // ---------- Queries ----------

    pub fn awake(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Gone) && !(self.mode == Mode::Dying && self.t > FAREWELL)
    }
    pub fn fighting(&self) -> bool {
        self.awake() && !(self.mode == Mode::Dying && self.t > BLAST)
    }
    pub fn health(&self) -> f32 {
        if matches!(self.mode, Mode::Dying | Mode::Gone) {
            return 0.0;
        }
        ((2 - self.k()) as f32 + (self.seg / PHASE_HP[self.k()]).clamp(0.0, 1.0)) / 3.0
    }
    fn vulnerable(&self) -> bool {
        !matches!(self.mode, Mode::Dormant | Mode::Awaken | Mode::Shift | Mode::Dying | Mode::Gone)
    }
    pub fn kneels(&self) -> bool {
        self.mode == Mode::Down && self.t > KNEEL * 0.6
    }
    pub fn heart_open(&self) -> bool {
        self.mode == Mode::Reared && (REAR * 0.7..REARED).contains(&self.t)
    }
    /// The part of its collar that hangs loose now: both sides first, and the nape at last.
    pub fn loose_part(&self) -> Option<usize> {
        (self.mode == Mode::Brace).then(|| COLLARS.into_iter().find(|k| !self.rig.is_gone(*k))).flatten()
    }
    /// The ring on that part, while the hook can pull at it.
    pub fn anchor(&self) -> Option<Vec3> {
        self.loose_part().filter(|_| self.t > 0.12).map(|k| self.ring(k))
    }
    pub fn ring(&self, part: usize) -> Vec3 {
        self.rig.joint(part).point(ring_at(part))
    }
    pub fn armour(&self) -> Armour {
        Armour::of(&self.rig, &COLLARS, self.loose_part())
    }
    /// 0..1: an attack is on its way.
    pub fn charge(&self) -> f32 {
        let (w, spent) = match self.mode {
            Mode::Pounce => (POUNCE_WINDUP, POUNCE_TIME),
            Mode::Claws => (self.claw_windup(), CLAW_TIME),
            Mode::Tail => (TAIL_WINDUP, TAIL_TIME),
            Mode::Surge => (0.8, 1.2),
            Mode::Brace => (BRACE, 1.0),
            Mode::Charge => return 1.0,
            _ => return 0.0,
        };
        (self.t / w).min(1.0) * (1.0 - smooth((self.t - w - spent) / 0.25))
    }
    /// How dark the roots make the place.
    pub fn gloom(&self) -> f32 {
        match (self.phase, self.mode) {
            (_, Mode::Dormant | Mode::Gone) => 0.0,
            (3, Mode::Dying) => 0.86 * (1.0 - smooth((self.t - BLAST + 0.5) / 2.0)),
            (3, Mode::Shift) => 0.86 * smooth(self.t / 1.8),
            (3, _) => 0.86,
            _ => 0.0,
        }
    }
    /// The pillars that fell, one bit each. Whoever owns the colliders keeps them in step with it.
    pub fn rubble(&self) -> u32 {
        self.pillars.iter().enumerate().filter(|(_, p)| p.broken).map(|(k, _)| 1 << k).sum()
    }
    /// 0..1: how far the tail has swept, from the side where it was drawn back, and that side.
    pub fn sweeping(&self) -> Option<(f32, f32)> {
        (self.mode == Mode::Tail && (TAIL_WINDUP..TAIL_WINDUP + TAIL_TIME + 0.15).contains(&self.t)).then(|| (((self.t - TAIL_WINDUP) / TAIL_TIME).min(1.0), self.turn))
    }
    /// Paw that strikes now and how far its blow has gone, with its glow after it.
    pub fn clawing(&self) -> Option<(usize, f32)> {
        let w = self.claw_windup();
        let k = (self.t - w) / (CLAW_TIME + 0.14);
        (self.mode == Mode::Claws && (0.0..1.0).contains(&k)).then_some((self.paw, k))
    }
    fn claw_windup(&self) -> f32 {
        CLAW_WINDUP[usize::from(self.beat > 0)]
    }

    /// Time until claws that she could turn aside reach her, with the head they belong to.
    pub fn incoming(&self, player: Vec3) -> Option<(Vec3, f32)> {
        let left = self.claw_windup() + CLAW_TIME * 0.35 - self.t;
        let near = flat(player - self.claw_center()).length() < 3.4 && (player.y - self.pos.y).abs() < 1.5;
        (self.mode == Mode::Claws && !self.hit_done && (-0.1..0.48).contains(&left) && near).then(|| (self.rig.joint(HEAD).pos + Vec3::Y * 0.5, left.max(0.0)))
    }

    pub fn targets(&self, out: &mut Vec<Target>) {
        if !self.vulnerable() || self.veil > 0.55 {
            return;
        }
        let mut add = |part: u32, pos: Vec3, radius: f32| out.push(Target { id: self.id + part, pos, radius, hp: self.health(), boss: true });
        if self.heart_open() {
            return add(part::HEART, self.rig.joint(HEART).pos, 0.75);
        }
        if self.kneels() {
            add(part::HEAD, self.rig.joint(HEAD).child(vec3(0.0, 0.05, 0.38) * IDOL.head, Quat::IDENTITY).pos, 0.72);
        } else {
            add(part::GEM, self.rig.joint(GEM).pos, 0.55);
        }
        add(part::BODY, self.rig.joint(CHEST).pos, 0.95);
        add(part::FLANK, self.rig.joint(HIPS).pos, 0.85);
    }
    /// Its body for whoever walks into it.
    pub fn columns(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        let solid = !matches!(self.mode, Mode::Gone) && !(self.mode == Mode::Dying && self.t > BLAST) && !(self.mode == Mode::Pounce && self.airborne());
        let floor = self.pos.y;
        let spots: &[(usize, f32)] = if solid { &[(CHEST, 0.85), (LOINS, 0.72), (HIPS, 0.80)] } else { &[] };
        // Its head only stands in her way while it lies on the floor.
        let lies = if solid && matches!(self.mode, Mode::Down | Mode::Dying) { 2 } else { 0 };
        let head = [(0.15, 0.50), (0.72, 0.42)].into_iter().take(lies).map(move |(z, r)| (self.rig.joint(HEAD).point(Vec3::Z * z).with_y(floor), r));
        spots.iter().map(move |(k, r)| (self.rig.joint(*k).pos.with_y(floor), *r)).chain(head)
    }
    /// Where the cub with that number comes from: out of the dark, far from her.
    pub fn den(&self, ph: &Physics, n: u32) -> (Vec3, f32) {
        let away = dir_yaw(flat(self.pos - self.center).normalize_or(self.front()));
        let at = self.center + yaw_dir(away + (n as f32 - 1.0) * 0.85) * (self.radius - 2.2);
        let at = at.with_y(steer::ground(ph, at.with_y(self.center.y + 0.6), 3.0).unwrap_or(self.center.y));
        (at, dir_yaw(self.center - at))
    }
    /// In the middle of its leap.
    pub fn airborne_now(&self) -> bool {
        self.mode == Mode::Pounce && self.airborne()
    }
    /// The paw of this blow.
    pub fn striking(&self) -> usize {
        self.paw
    }
    fn airborne(&self) -> bool {
        (POUNCE_WINDUP..POUNCE_WINDUP + POUNCE_TIME).contains(&self.t)
    }

    // ---------- Damage ----------

    pub fn damage(&mut self, f: &mut Field, hz: &mut Hazards, part: u32, amount: f32, at: Vec3, dir: Vec3) {
        if !self.vulnerable() {
            return;
        }
        let dealt = match part {
            part::HEART if self.heart_open() => amount * 1.7,
            part::HEAD if self.kneels() => amount * 1.7,
            part::GEM => amount * 0.9,
            _ if self.kneels() => amount * 0.7,
            _ => amount * 0.35,
        };
        // Without its collar the stone of its neck is bare.
        let dealt = dealt * (1.0 + 0.1 * self.armour().off() as f32);
        f.sfx(Sfx::EnemyHit, at);
        f.burst(if dealt >= amount * 0.9 { Burst::Magic } else { Burst::Impact }, at, -dir);
        (self.flash, self.struck) = (1.0, part);
        self.seg -= dealt;
        if self.seg <= 0.0 {
            hz.cancel(self.id);
            if self.phase == 3 { self.start_dying(f, hz) } else { self.next_phase(f) }
        } else if part == part::GEM && !matches!(self.mode, Mode::Charge | Mode::Hide) {
            self.unbalance(f, hz, amount);
        }
    }
    fn unbalance(&mut self, f: &mut Field, hz: &mut Hazards, amount: f32) {
        self.balance += amount;
        if self.balance >= BALANCE[self.k()] && !matches!(self.mode, Mode::Down | Mode::Rise | Mode::Reared) && !self.airborne_now() {
            self.kneel(f, hz, DOWN);
        }
    }
    /// Down on its knees: its head can be reached.
    fn kneel(&mut self, f: &mut Field, hz: &mut Hazards, rest: f32) {
        (self.balance, self.dazzled, self.rest) = (0.0, 0.0, rest);
        self.go(Mode::Down);
        hz.cancel(self.id);
        f.sfx(Sfx::BossRoar, self.pos + Vec3::Y * 2.0);
        f.burst(Burst::Dust, self.pos + self.front() * 1.4, Vec3::Y);
        f.ev.push(Event::SlowMo(0.4));
        f.ev.push(Event::Shake(0.4));
        f.hint("combat.hint_jaguar_head");
    }
    /// Her bracer threw the claws aside. The plate over that paw cracks, and the second time it breaks.
    pub fn parried(&mut self, f: &mut Field, hz: &mut Hazards) {
        if self.mode != Mode::Claws {
            return;
        }
        let paw = self.paw;
        let at = self.rig.joint(PAW + paw).pos;
        self.cracks[paw] = self.cracks[paw].saturating_add(1);
        f.burst(Burst::Explosion, at, Vec3::Y * 0.3);
        f.burst(Burst::Impact, at, Vec3::Y);
        f.sfx(Sfx::EnemyDie, at);
        hz.cancel(self.id);
        self.seg = (self.seg - 30.0).max(1.0);
        self.flash = 1.0;
        if self.cracks[paw] == PLATE_LIFE {
            let out = Quat::from_rotation_y(self.yaw) * vec3(cat::SIDES[paw] * 2.5, 3.5, 1.5);
            f.scraps.tear(&mut self.rig, tear::From::Jaguar, PLATE + paw, at + out, 0.1);
            f.burst(Burst::Rivets, at, out.normalize());
            return self.kneel(f, hz, DOWN);
        }
        self.go(Mode::Reel);
        self.unbalance(f, hz, PARRIED);
    }
    /// The hook pulls at its collar in the moment when all its weight hangs forward.
    pub fn yank(&mut self, f: &mut Field, hz: &mut Hazards) {
        let Some(k) = self.anchor().and(self.loose_part()) else { return };
        let at = self.ring(k);
        let way = flat(f.player - self.pos).normalize_or(self.front());
        f.scraps.tear(&mut self.rig, tear::From::Jaguar, k, f.player, 0.4);
        tear::rupture(f, at, way, 0.6);
        f.burst(Burst::Magic, at, Vec3::Y);
        self.tug = None;
        f.quake(self.pos + self.front() * 1.6, 0.5);
        self.seg = (self.seg - 60.0).max(1.0);
        self.kneel(f, hz, DOWN);
    }
    fn next_phase(&mut self, f: &mut Field) {
        self.phase += 1;
        self.seg = PHASE_HP[self.k()];
        (self.pattern, self.balance, self.dazzled) = (0, 0.0, 0.0);
        self.jets.clear();
        self.go(Mode::Shift);
        f.ev.push(Event::SlowMo(0.6));
    }
    fn start_dying(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.go(Mode::Dying);
        self.jets.clear();
        hz.clear();
        f.ev.push(Event::SlowMo(1.4));
        f.ev.push(Event::Rumble(1.0, 1.0));
        f.sfx(Sfx::BossRoar, self.pos + Vec3::Y * 2.0);
    }
    pub fn wake(&mut self, f: &mut Field) {
        if self.mode == Mode::Dormant {
            if let Some((c, r)) = f.arena {
                (self.center, self.radius) = (c, r);
            }
            self.go(Mode::Awaken);
            f.sfx(Sfx::EnemyAlert, self.pos);
        }
    }

    // ---------- Decisions ----------

    pub fn update(&mut self, f: &mut Field, hz: &mut Hazards, torch: Option<&Torch>) {
        self.t += f.dt;
        self.clock += f.dt;
        self.calls = 0;
        self.flash = (self.flash - f.dt * 7.0).max(0.0);
        self.flow(f);
        let before = self.pos;
        match self.mode {
            Mode::Dormant | Mode::Gone => {}
            Mode::Awaken => self.awaken(f),
            Mode::Shift => self.shift(f),
            Mode::Prowl => self.prowl(f, hz),
            Mode::Stalk => self.stalk(f),
            Mode::Pounce => self.pounce(f, hz),
            Mode::Claws => self.claws(f),
            Mode::Reel => self.pause(f, REEL),
            Mode::Tail => self.tail(f),
            Mode::Surge => self.surge(f),
            Mode::Brace => self.brace(f),
            Mode::Charge => self.run(f, hz),
            Mode::Skid => {
                self.vel *= (-f.dt * 4.5).exp();
                self.advance(f);
                self.pause(f, SKID);
            }
            Mode::Down => {
                if self.t > self.rest {
                    self.go(Mode::Rise);
                }
            }
            Mode::Rise => self.pause(f, RISE),
            Mode::Hide => self.hide(f, hz),
            Mode::Reared => self.rear(f),
            Mode::Dying => self.let_go(f),
        }
        self.shy_from(torch, f);
        let hidden = matches!(self.mode, Mode::Hide) || self.mode == Mode::Shift && self.phase == 3 && self.t > 1.6;
        self.veil = (self.veil + f.dt * if hidden { 1.8 } else { -2.6 }).clamp(0.0, 1.0);
        for p in self.pillars.iter_mut().filter(|p| p.broken) {
            p.since += f.dt;
            p.rubble.tumble(f.dt, self.center.y, CHUNK_HIGH * 0.5, PILLAR);
            // None of them through the wall.
            for n in 0..p.rubble.len() {
                let j = p.rubble.joint(n);
                let at = self.center + flat(j.pos - self.center).clamp_length_max(self.radius - 0.9);
                p.rubble.place(n, Joint::new(at.with_y(j.pos.y), j.rot));
            }
        }
        if self.mode != Mode::Gone {
            self.move_body(f, before);
        }
    }

    /// Joints follow the carriage, which eases towards what the mode asks for.
    fn move_body(&mut self, f: &mut Field, before: Vec3) {
        if let Some(y) = steer::ground(f.ph, self.pos.with_y(self.center.y + 0.6), 3.0) {
            self.pos.y += (y - self.pos.y).clamp(-6.0 * f.dt, 6.0 * f.dt);
        }
        let root = self.root();
        let real = (self.pos - before) / f.dt.max(1e-4);
        if self.mode != Mode::Dormant && let Some(k) = self.paws.walk(f.dt, IDOL.size, IDOL.stand(Joint::new(self.pos, root.rot)), flat(real)) && self.told[k] < 0.3 {
            let at = self.paws.at[k];
            if flat(real).length() > 6.0 {
                f.sfx(Sfx::EnemyStep, at);
                f.burst(Burst::Dust, at, Vec3::Y * 0.4);
                f.ev.push(Event::Shake(0.10 * (1.0 - self.pos.distance(f.player) / 24.0).max(0.0)));
            } else if k < 2 {
                f.sfx(Sfx::EnemyStep, at);
            }
        }
        let goal = self.carriage(f.player);
        let hurry = match self.mode {
            Mode::Claws if self.t > self.claw_windup() => 26.0,
            Mode::Pounce if self.t > POUNCE_WINDUP => 20.0,
            Mode::Claws | Mode::Reel | Mode::Tail => 13.0,
            Mode::Down if self.t < KNEEL => 11.0,
            _ => 7.0,
        };
        self.now.ease(&goal, 1.0 - (-hurry * f.dt).exp());
        let pose = self.pose();
        self.rig.follow(f.dt, &pose, self.pos, self.center.y, |_| 34.0);
        // What is set into the stone does not lag behind it.
        for k in (COLLAR..PIECES).filter(|k| !self.rig.is_loose(*k)).collect::<Vec<_>>() {
            let (parent, at) = self.mount(k);
            if !self.rig.is_loose(parent) {
                let j = self.rig.joint(parent).child(at.pos, at.rot);
                self.rig.place(k, j);
            }
        }
    }
    fn root(&self) -> Joint {
        let k = (self.t - POUNCE_WINDUP) / POUNCE_TIME;
        let high = if self.mode == Mode::Pounce && (0.0..1.0).contains(&k) { (k * PI).sin() * 2.1 } else { 0.0 };
        Joint::new(self.pos + Vec3::Y * high, Quat::from_rotation_y(self.yaw))
    }

    fn roar(&self, f: &mut Field) {
        let head = self.rig.joint(HEAD).pos;
        f.sfx(Sfx::BossRoar, head);
        f.ev.push(Event::Shake(0.7));
        f.ev.push(Event::Rumble(0.8, 0.9));
        f.burst(Burst::Magic, head, Vec3::Y);
    }
    fn awaken(&mut self, f: &mut Field) {
        if self.count == 0 && self.t > 0.5 {
            // A thousand years of dust.
            self.count = 1;
            for k in [CHEST, HIPS, HEAD, LOINS] {
                f.burst(Burst::Dust, self.rig.joint(k).pos, Vec3::Y);
            }
            f.burst(Burst::Leaves, self.rig.joint(CHEST).pos + Vec3::Y, Vec3::Y);
            f.ev.push(Event::Shake(0.3));
        }
        if self.t > 1.9 && !self.hit_done {
            self.hit_done = true;
            self.roar(f);
        }
        if self.t > AWAKEN {
            f.hint("combat.hint_jaguar_gem");
            self.go(Mode::Prowl);
        }
    }
    fn shift(&mut self, f: &mut Field) {
        self.face(f, 2.0);
        if self.t > 0.9 && !self.hit_done {
            self.hit_done = true;
            self.roar(f);
        }
        if self.phase == 3 && self.count == 0 && self.t > 1.2 {
            self.count = 1;
            f.burst(Burst::Leaves, self.pos + Vec3::Y * 2.0, Vec3::Y);
        }
        if self.t > SHIFT {
            self.go(if self.phase == 3 { Mode::Hide } else { Mode::Surge });
            self.from = self.pos;
        }
    }

    /// Around her, always with an eye on her.
    fn prowl(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.circle(f, 7.6, PACE[self.k()]);
        let wait = [1.7, 1.3, 1.1][self.k()];
        if self.t < wait {
            return;
        }
        let to = flat(f.player - self.pos);
        let behind = angle_diff(self.yaw, dir_yaw(to)).abs() > 1.55;
        // Whoever stands at its flank or behind it gets the tail.
        if behind && flat(f.player - self.hips()).length() < TAIL_REACH - 0.3 && self.pattern > 0 {
            return self.begin_tail(f);
        }
        use Mode::*;
        let order: &[(Mode, u32)] = match self.phase {
            1 => &[(Pounce, 0), (Stalk, 2), (Pounce, 0), (Stalk, 3)],
            2 => &[(Stalk, 2), (Surge, 0), (Pounce, 0), (Surge, 0), (Stalk, 3), (Surge, 0)],
            _ => &[(Stalk, 3), (Hide, 0), (Pounce, 0), (Brace, 0), (Hide, 0), (Pounce, 0), (Hide, 0)],
        };
        let (next, beats) = order[self.pattern as usize % order.len()];
        self.pattern += 1;
        self.beats = beats;
        if self.pattern.is_multiple_of(2) {
            self.turn = -self.turn;
        }
        match next {
            Pounce => self.begin_pounce(f, hz),
            Brace => self.begin_brace(f),
            _ => {
                self.go(next);
                f.sfx(Sfx::Growl, self.rig.joint(HEAD).pos);
            }
        }
    }
    /// Walks a circle of that radius around her, within the arena and around the pillars.
    fn circle(&mut self, f: &mut Field, ring: f32, pace: f32) {
        let to = flat(f.player - self.pos);
        let (dist, dir) = (to.length(), to.normalize_or(self.front()));
        let tangent = Vec3::Y.cross(dir) * self.turn;
        let mut way = tangent + dir * ((dist - ring) / 2.5).clamp(-1.0, 1.0);
        let out = flat(self.pos - self.center);
        let edge = self.radius - 3.6;
        if out.length() > edge - 1.5 {
            way -= out.normalize_or_zero() * ((out.length() - edge + 1.5) / 1.5).min(1.4);
        }
        for p in self.pillars.iter().filter(|p| !p.broken) {
            let d = flat(self.pos - p.at);
            way += d.normalize_or_zero() * ((3.4 - d.length()) / 1.4).clamp(0.0, 1.5);
        }
        let want = way.normalize_or_zero() * pace;
        self.vel += (want - self.vel) * (1.0 - (-f.dt * 3.0).exp());
        if self.vel.length() < pace * 0.35 && self.t > 0.8 {
            self.turn = -self.turn;
        }
        self.advance(f);
        if self.vel.length() > 0.6 {
            // Its body goes where it walks, a little turned towards her.
            let along = dir_yaw(self.vel);
            let lean = angle_diff(along, dir_yaw(dir)).clamp(-0.45, 0.45);
            self.yaw = turn_towards(self.yaw, along + lean, 2.9 * f.dt);
        }
    }
    fn stalk(&mut self, f: &mut Field) {
        let to = flat(f.player - self.pos);
        self.face(f, 3.4);
        let ahead = angle_diff(self.yaw, dir_yaw(to)).abs();
        let pace = if ahead > 0.9 { 1.5 } else { 6.6 };
        let want = self.front() * pace * ((to.length() - 3.2) / 1.2).clamp(0.0, 1.0);
        self.vel += (want - self.vel) * (1.0 - (-f.dt * 5.0).exp());
        self.advance(f);
        if to.length() < 4.7 && ahead < 0.5 || self.t > 2.6 {
            (self.beat, self.paw) = (0, usize::from(angle_diff(self.yaw, dir_yaw(to)) < 0.0));
            self.go(Mode::Claws);
            f.sfx(Sfx::Growl, self.rig.joint(HEAD).pos);
        }
    }

    fn begin_pounce(&mut self, f: &mut Field, hz: &mut Hazards) {
        self.go(Mode::Pounce);
        self.aim = self.landing(f, f.player);
        hz.marker(self.id, self.aim, POUNCE_RADIUS, POUNCE_WINDUP + POUNCE_TIME);
        f.sfx(Sfx::EnemyAlert, self.rig.joint(HEAD).pos);
    }
    /// A place on the floor for its paws, off the pillars.
    fn landing(&self, f: &Field, p: Vec3) -> Vec3 {
        let mut d = flat(p - self.center).clamp_length_max(self.radius - 1.6);
        for q in self.pillars.iter().filter(|q| !q.broken) {
            let gap = flat(self.center + d - q.at);
            if gap.length() < 1.9 {
                d += gap.normalize_or(Vec3::Z) * (1.9 - gap.length());
            }
        }
        let at = self.center + d;
        at.with_y(steer::ground(f.ph, at.with_y(self.center.y + 0.6), 3.0).unwrap_or(self.center.y))
    }
    fn pounce(&mut self, f: &mut Field, hz: &mut Hazards) {
        if self.t < POUNCE_WINDUP {
            self.vel *= (-f.dt * 8.0).exp();
            self.advance(f);
            self.face_to(f, self.aim, 5.5);
            if self.t < POUNCE_WINDUP - 0.30 {
                // Her way counts, a little.
                let goal = self.landing(f, f.player + flat(f.player_vel).clamp_length_max(5.0) * 0.28);
                self.aim = self.aim.lerp(goal, 1.0 - (-f.dt * 8.0).exp());
                hz.markers.iter_mut().filter(|m| m.owner == self.id).for_each(|m| m.center = self.aim);
            }
            self.from = self.pos;
            return;
        }
        if self.count == 0 {
            self.count = 1;
            f.sfx(Sfx::MeleeSwing, self.pos);
            f.burst(Burst::Dust, self.pos - self.front(), Vec3::Y);
        }
        let k = ((self.t - POUNCE_WINDUP) / POUNCE_TIME).min(1.0);
        // Its front paws land on the mark.
        let way = flat(self.aim - self.from).normalize_or(self.front());
        let end = self.keep_in(self.aim - way * 1.3);
        if k < 1.0 {
            self.pos = self.from.lerp(end, k);
            self.vel = Vec3::ZERO;
            return;
        }
        if !self.hit_done {
            self.hit_done = true;
            self.pos = end;
            self.paws = Paws::new(IDOL.stand(Joint::new(self.pos, Quat::from_rotation_y(self.yaw))));
            f.quake(self.aim, 0.5);
            let gap = flat(f.player - self.aim).length();
            let level = (f.player.y - self.aim.y).abs() < 1.6;
            *f.near_miss |= gap < POUNCE_RADIUS + 1.3 && level;
            if gap < POUNCE_RADIUS && level {
                f.hurt(0.24, self.aim);
            }
        }
        if self.t > POUNCE_WINDUP + POUNCE_TIME + POUNCE_LAND {
            self.go(Mode::Prowl);
        }
    }

    /// In front of its chest, where the claws meet.
    fn claw_center(&self) -> Vec3 {
        self.pos + self.front() * 2.35
    }
    fn claws(&mut self, f: &mut Field) {
        let w = self.claw_windup();
        if self.t < w {
            self.vel *= (-f.dt * 7.0).exp();
            if self.t < w - 0.14 {
                self.face(f, 3.0);
            }
            self.advance(f);
            return;
        }
        if self.count == 0 {
            self.count = 1;
            f.sfx(Sfx::MeleeSwing, self.claw_center() + Vec3::Y);
        }
        let to = flat(f.player - self.claw_center());
        if self.t < w + CLAW_TIME {
            // Steps into the blow, but never through her.
            let gap = flat(f.player - self.pos).dot(self.front());
            self.vel = self.front() * if gap > 3.2 { 7.5 } else { 0.0 };
            self.advance(f);
            let level = (f.player.y - self.pos.y).abs() < 1.6;
            let ahead = angle_diff(self.yaw, dir_yaw(f.player - self.pos)).abs() < 1.0;
            if self.t > w + CLAW_TIME * 0.35 && !self.hit_done && level && ahead {
                *f.near_miss |= to.length() < 3.0;
                if to.length() < 1.95 {
                    self.hit_done = true;
                    let from = self.claw_center() + self.front() * -0.8;
                    f.ev.push(Event::HurtPlayer { amount: 0.15, from, melee: Some(self.id) });
                    f.burst(Burst::Impact, f.player + Vec3::Y * 1.1, self.front());
                }
            }
            return;
        }
        if self.beat + 1 < self.beats {
            if self.t > w + CLAW_TIME + 0.10 {
                self.beat += 1;
                self.paw = 1 - self.paw;
                self.go(Mode::Claws);
            }
            return;
        }
        if self.t > w + CLAW_TIME + CLAW_REST {
            self.go(Mode::Prowl);
        }
    }

    fn hips(&self) -> Vec3 {
        self.pos - self.front() * 1.5
    }
    fn begin_tail(&mut self, f: &mut Field) {
        self.go(Mode::Tail);
        self.turn = if angle_diff(self.yaw + PI, dir_yaw(f.player - self.hips())) > 0.0 { -1.0 } else { 1.0 };
        f.sfx(Sfx::Growl, self.rig.joint(HEAD).pos);
        f.hint("combat.hint_jaguar_tail");
    }
    fn tail(&mut self, f: &mut Field) {
        self.vel *= (-f.dt * 8.0).exp();
        self.advance(f);
        if self.t >= TAIL_WINDUP && self.count == 0 {
            self.count = 1;
            f.sfx(Sfx::MeleeSwing, self.hips() + Vec3::Y);
        }
        if let Some((k, side)) = self.sweeping() {
            let to = flat(f.player - self.hips());
            // Angle from straight behind, positive towards the side where the sweep starts.
            let angle = angle_diff(self.yaw + PI, dir_yaw(to)) * -side;
            let now = 1.9 - 3.8 * k;
            let level = (f.player.y - self.pos.y).abs() < 2.0;
            if !self.hit_done && level && to.length() < TAIL_REACH && (angle - now).abs() < 0.42 {
                self.hit_done = true;
                *f.near_miss = true;
                let feet = f.player.y - self.pos.y;
                if feet < 0.5 && !f.crouching {
                    f.hurt(0.14, self.hips());
                }
            }
        }
        if self.t > TAIL_WINDUP + TAIL_TIME + TAIL_REST {
            self.go(Mode::Prowl);
        }
    }

    /// Lines of water: first a fan from its paws, then a cross where she stands.
    fn surge(&mut self, f: &mut Field) {
        self.vel *= (-f.dt * 6.0).exp();
        self.advance(f);
        self.face(f, 2.4);
        if self.count == 0 && self.t > 0.55 {
            self.count = 1;
            self.roar(f);
            f.hint("combat.hint_jaguar_water");
            let to = flat(f.player - self.pos).normalize_or(self.front());
            for a in [-0.52, 0.0, 0.52] {
                let dir = Quat::from_rotation_y(a) * to;
                self.spring(f, self.pos + dir * 2.6, dir);
            }
        }
        if self.count == 1 && self.t > 1.45 {
            self.count = 2;
            let lead = flat(f.player_vel).clamp_length_max(5.0) * 0.6;
            let at = self.center + flat(f.player + lead - self.center).clamp_length_max(self.radius - 2.0);
            let base = hash(self.pattern * 7 + 3) * PI;
            for a in [0.0, PI * 0.5] {
                let dir = yaw_dir(base + a);
                // Across the whole floor, through that place.
                let d = flat(at - self.center);
                let back = d.dot(dir) + (d.dot(dir).powi(2) - d.length_squared() + (self.radius - 0.8).powi(2)).max(0.0).sqrt();
                self.spring(f, at - dir * back, dir);
            }
        }
        if self.t > SURGE {
            self.begin_brace(f);
        }
    }
    fn spring(&mut self, f: &mut Field, at: Vec3, dir: Vec3) {
        let d = flat(at - self.center);
        let long = -d.dot(dir) + (d.dot(dir).powi(2) - d.length_squared() + (self.radius - 0.6).powi(2)).max(0.0).sqrt();
        if long > 1.0 {
            self.jets.push(Jet { at: at.with_y(self.center.y), dir, long, t: 0.0, hit: false });
            f.sfx(Sfx::Tick, at);
        }
    }
    fn flow(&mut self, f: &mut Field) {
        for j in &mut self.jets {
            let before = j.front().map_or(0.0, |x| x.1);
            j.t += f.dt;
            let Some((tail, head)) = j.front() else { continue };
            // It sounds and splashes as it runs.
            let step = 2.2;
            if (head / step).floor() > (before / step).floor() || before == 0.0 {
                let at = j.at + j.dir * head;
                f.burst(Burst::Splash, at, Vec3::Y);
                if before == 0.0 {
                    f.sfx(Sfx::BossSlam, at);
                    f.ev.push(Event::Shake(0.2));
                }
            }
            let d = flat(f.player - j.at);
            let (along, across) = (d.dot(j.dir), flat(d - j.dir * d.dot(j.dir)).length());
            let wet = (tail - 0.4..head + 0.4).contains(&along) && (-1.0..1.9).contains(&(f.player.y - j.at.y));
            *f.near_miss |= wet && across < JET_WIDE + 1.1;
            if wet && across < JET_WIDE && !j.hit {
                j.hit = true;
                f.hurt(0.15, j.at + j.dir * (along - 1.0));
            }
        }
        self.jets.retain(|j| !j.over());
    }

    fn begin_brace(&mut self, f: &mut Field) {
        self.go(Mode::Brace);
        self.aim = f.player;
        f.sfx(Sfx::Growl, self.rig.joint(HEAD).pos);
        f.hint("combat.hint_jaguar_charge");
    }
    /// Direction of the charge and how far it can go, for the line on the floor.
    pub fn lane(&self) -> Option<(Vec3, Vec3, f32)> {
        if self.mode != Mode::Brace {
            return None;
        }
        let dir = flat(self.aim - self.pos).normalize_or(self.front());
        Some((self.pos + dir * 1.8, dir, self.run_length(dir) + 1.2))
    }
    fn run_length(&self, dir: Vec3) -> f32 {
        let d = flat(self.pos - self.center);
        (-d.dot(dir) + (d.dot(dir).powi(2) - d.length_squared() + (self.radius - 3.2).powi(2)).max(0.0).sqrt()).max(2.0)
    }
    fn brace(&mut self, f: &mut Field) {
        if let Some(tug) = self.tug {
            // All four paws against the rope, and still it slides.
            self.t -= f.dt;
            self.vel = flat(f.player - self.pos).normalize_or_zero() * 0.9 * tug.strain;
            self.advance(f);
            if (self.clock * 5.0).fract() < 5.0 * f.dt {
                f.burst(Burst::Dust, self.paws.at[(self.clock * 5.0) as usize % 4], Vec3::Y * 0.5 + self.front());
            }
            return;
        }
        self.vel *= (-f.dt * 7.0).exp();
        self.advance(f);
        if self.loose_part().is_some() && self.t < f.dt * 1.5 {
            f.sfx(Sfx::PlateRattle, self.rig.joint(NECK).pos);
        }
        if self.t < BRACE - BRACE_LOCK {
            self.aim = self.aim.lerp(f.player, 1.0 - (-f.dt * 7.0).exp());
        }
        self.face_to(f, self.aim, 4.0);
        // Its hind paw scrapes the floor.
        if (self.t * 2.6).fract() < 2.6 * f.dt && self.t < BRACE - 0.3 {
            let at = self.paws.at[2];
            f.burst(Burst::Dust, at, Vec3::Y * 0.5 - self.front());
            f.sfx(Sfx::EnemyStep, at);
        }
        if self.t > BRACE {
            let dir = flat(self.aim - self.pos).normalize_or(self.front());
            self.yaw = dir_yaw(dir);
            self.aim = self.pos + dir * self.run_length(dir);
            self.go(Mode::Charge);
            f.sfx(Sfx::BossRoar, self.rig.joint(HEAD).pos);
        }
    }
    fn run(&mut self, f: &mut Field, hz: &mut Hazards) {
        let dir = self.front();
        self.vel = dir * CHARGE_SPEED * smooth(self.t / 0.22 + 0.2);
        let step = self.vel.length() * f.dt;
        // The first thing of stone in its way.
        let hit = self.pillars.iter().position(|p| {
            let d = flat(p.at - self.pos);
            !p.broken && (0.0..2.9 + step).contains(&d.dot(dir)) && flat(d - dir * d.dot(dir)).length() < PILLAR + 0.55
        });
        if let Some(k) = hit {
            return self.crash(f, hz, k);
        }
        self.pos += dir * step;
        let to = flat(f.player - self.pos);
        let (along, across) = (to.dot(dir), flat(to - dir * to.dot(dir)).length());
        let level = (f.player.y - self.pos.y).abs() < 2.0;
        *f.near_miss |= level && (-2.0..3.6).contains(&along) && across < 2.4;
        if level && (-1.6..3.0).contains(&along) && across < 1.15 && !self.hit_done {
            self.hit_done = true;
            f.hurt(0.26, self.pos);
        }
        if flat(self.aim - self.pos).dot(dir) < 0.4 {
            self.vel = dir * 7.0;
            self.go(Mode::Skid);
            f.burst(Burst::Dust, self.pos + dir * 2.0, Vec3::Y);
        }
    }
    fn crash(&mut self, f: &mut Field, hz: &mut Hazards, k: usize) {
        let p = &mut self.pillars[k];
        p.broken = true;
        let dir = yaw_dir(self.yaw);
        let pose: Vec<Joint> = (0..CHUNKS).map(|n| {
            let a = n as f32 * 2.4;
            Joint::new(p.at + yaw_dir(a) * 0.30 + Vec3::Y * (0.9 + n as f32 * CHUNK_HIGH), Quat::from_rotation_y(a * 1.7))
        }).collect();
        p.rubble = Rig::new(&pose, p.at);
        for n in 0..CHUNKS {
            let h = |i: u32| hash(k as u32 * 31 + n as u32 * 5 + i) - 0.5;
            p.rubble.release(n, dir * (2.0 + 3.0 * (h(1) + 0.5)) + vec3(h(2), 0.6 + h(3), h(4)) * 4.0);
        }
        let at = p.at + Vec3::Y * 1.6;
        for d in [Vec3::Y, dir, Vec3::Y.cross(dir), dir.cross(Vec3::Y)] {
            f.burst(Burst::Explosion, at + d * 0.5, d);
            f.burst(Burst::Dust, p.at, d + Vec3::Y);
        }
        f.quake(p.at, 1.0);
        f.ev.push(Event::SlowMo(0.5));
        self.vel = Vec3::ZERO;
        self.seg = (self.seg - 90.0).max(1.0);
        self.flash = 1.0;
        self.kneel(f, hz, STUNNED);
    }

    fn hide(&mut self, f: &mut Field, hz: &mut Hazards) {
        // Along the edge of the arena, where the dark is thickest.
        let out = flat(self.pos - self.center);
        let away = flat(self.pos - f.player).normalize_or(self.front());
        let ring = (self.radius - 4.2).max(6.0);
        let goal = self.center + (out.normalize_or(away) + away * 0.25).normalize_or(away) * ring;
        let tangent = Vec3::Y.cross(out.normalize_or(away)) * self.turn;
        let d = flat(goal - self.pos);
        let want = d.clamp_length_max(1.0) * 4.5 + tangent * if d.length() < 2.0 { 2.6 } else { 0.5 };
        self.vel += (want - self.vel) * (1.0 - (-f.dt * 3.0).exp());
        self.advance(f);
        // It always turns its eyes to her.
        self.face(f, 2.4);
        f.hint("combat.hint_jaguar_dark");
        if self.phase == 3 && !self.called && self.t > 1.0 {
            self.called = true;
            self.calls = CUBS;
            self.roar(f);
        }
        let limit = if self.litter > 0 { WATCH } else { HIDE };
        if (self.t * 0.42).fract() < 0.42 * f.dt {
            f.sfx(Sfx::Growl, self.rig.joint(HEAD).pos);
        }
        if self.t > limit {
            self.begin_pounce(f, hz);
        }
    }
    /// Her light in its eyes, in the dark.
    fn shy_from(&mut self, torch: Option<&Torch>, f: &mut Field) {
        let eyes = self.rig.joint(HEAD).point(vec3(0.0, 0.16, 0.66) * IDOL.head);
        let seen = self.mode == Mode::Hide && self.t > 0.8 && torch.is_some_and(|t| t.lights(eyes, 1.3) && steer::visible(f.ph, t.pos, eyes));
        self.dazzled = (self.dazzled + f.dt * if seen { 1.0 / DAZZLE } else { -0.5 }).clamp(0.0, 1.0);
        if self.dazzled >= 1.0 {
            self.dazzled = 0.0;
            self.vel = Vec3::ZERO;
            self.go(Mode::Reared);
            f.burst(Burst::Sparkle, eyes, Vec3::Y);
            f.sfx(Sfx::BossRoar, eyes);
            f.ev.push(Event::SlowMo(0.4));
            f.hint("combat.hint_heart");
        }
    }
    fn rear(&mut self, f: &mut Field) {
        self.face(f, 1.1);
        if self.t > REARED && self.count == 0 {
            self.count = 1;
            f.quake(self.pos + self.front() * 1.6, 0.35);
        }
        if self.t > REARED + 0.5 {
            self.go(Mode::Prowl);
        }
    }
    fn pause(&mut self, f: &mut Field, time: f32) {
        if self.mode != Mode::Skid {
            self.vel *= (-f.dt * 6.0).exp();
            self.advance(f);
        }
        if self.t > time {
            self.go(Mode::Prowl);
        }
    }

    /// The stone lets go, from the tail to the head, and what was inside steps out.
    fn let_go(&mut self, f: &mut Field) {
        const ORDER: [usize; 12] = [TAIL + 3, GARDEN + 1, TAIL + 2, SHIN, TAIL + 1, THIGH + 1, UPPER, PLATE, TAIL, FORE + 1, GARDEN, UPPER + 1];
        let step = ((self.t - 1.1).max(0.0) / 0.19) as u32;
        if step > self.count && self.t < BLAST && step as usize <= ORDER.len() {
            self.count = step;
            let k = ORDER[step as usize - 1];
            let at = self.rig.joint(k).pos;
            self.rig.release(k, flat(at - self.pos).normalize_or_zero() * 2.2 + Vec3::Y * 2.6);
            f.burst(Burst::Impact, at, Vec3::Y);
            f.burst(Burst::Leaves, at, Vec3::Y);
            f.burst(Burst::Sparkle, at, Vec3::Y);
            f.sfx(if step.is_multiple_of(4) { Sfx::BossSlam } else { Sfx::EnemyHit }, at);
            f.ev.push(Event::Shake(0.15));
        }
        if self.t >= BLAST && !self.hit_done {
            self.hit_done = true;
            let chest = self.rig.joint(LOINS).pos;
            self.rig.shatter(chest, Vec3::ZERO, 4.6);
            for d in [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                f.burst(Burst::Sparkle, chest + d * 0.6, d * 2.0);
                f.burst(Burst::Magic, chest, d);
                f.burst(Burst::Leaves, chest + d, d);
                f.burst(Burst::Dust, self.pos + d, Vec3::Y);
            }
            f.sfx(Sfx::EnemyDie, chest);
            f.sfx(Sfx::Relic, chest);
            f.ev.push(Event::Shake(0.5));
            f.ev.push(Event::Rumble(0.7, 0.8));
            f.ev.push(Event::SlowMo(0.9));
            f.ev.push(Event::EnemyDied(self.id));
            self.spirit = Some(Spirit::new(self.pos + Vec3::Y * 0.02, self.yaw));
        }
        if let Some(s) = &mut self.spirit {
            s.update(f, self.t - BLAST, self.center, self.radius);
        }
        if self.t > LEFT {
            self.spirit = None;
            self.go(Mode::Gone);
        }
    }

    // ---------- Movement ----------

    fn keep_in(&self, p: Vec3) -> Vec3 {
        let d = flat(p - self.center).clamp_length_max(self.radius - 2.6);
        (self.center + d).with_y(p.y)
    }
    /// Moves on by its speed, around the pillars and never off the floor.
    fn advance(&mut self, f: &Field) {
        let mut p = self.pos + self.vel * f.dt;
        for q in self.pillars.iter().filter(|q| !q.broken) {
            // Its breast, its waist and its rump keep clear of the stone.
            for reach in [1.5, 0.1, -1.3] {
                let d = flat(p + yaw_dir(self.yaw) * reach - q.at);
                let least = PILLAR + 0.65;
                if d.length() < least {
                    p += d.normalize_or(Vec3::Z) * (least - d.length()).min(6.0 * f.dt);
                }
            }
        }
        self.pos = self.keep_in(p);
    }
    fn face(&mut self, f: &Field, rate: f32) {
        self.face_to(f, f.player, rate);
    }
    fn face_to(&mut self, f: &Field, at: Vec3, rate: f32) {
        self.yaw = turn_towards(self.yaw, dir_yaw(at - self.pos), rate * f.dt);
    }

    // ---------- Pose ----------

    fn pose(&self) -> Vec<Joint> {
        let mut j = cat::pose(&IDOL, &self.now);
        j.resize(PIECES, Joint::default());
        for k in COLLAR..PIECES {
            let (parent, at) = self.mount(k);
            j[k] = j[parent].child(at.pos, at.rot);
        }
        j
    }

    /// Parent and place of what is set into the stone; a loose part of the collar hangs off it.
    fn mount(&self, k: usize) -> (usize, Joint) {
        let (parent, seat) = mount(k);
        if self.loose_part() != Some(k) {
            return (parent, seat);
        }
        let l = tear::loose(self.t, self.clock, self.tug.as_ref());
        let out = (ring_at(k) * vec3(1.0, 1.0, 0.0)).normalize_or(Vec3::Y);
        let neck = self.rig.joint(NECK);
        let pulled = self.tug.map_or(Vec3::ZERO, |t| neck.rot.inverse() * (t.from - neck.pos).normalize_or(Vec3::Z) * 0.20 * t.strain);
        // It opens like a shackle, around the end that still holds.
        let hinge = Quat::from_axis_angle(out.cross(Vec3::Z), 0.35 * l.gap);
        (parent, Joint::new(seat.pos + out * 0.26 * l.gap + Vec3::Z * 0.10 * l.gap + l.shake * 0.8 + pulled, hinge))
    }

    /// What its whole body is after in this moment.
    fn carriage(&mut self, player: Vec3) -> Carriage {
        let root = self.root();
        let breath = (self.clock * 1.7).sin();
        let speed = flat(self.vel).length();
        let mut c = Carriage { root, look: player + Vec3::Y * 1.3, heed: 0.9, ..Default::default() };
        c.front = 0.93 + 0.012 * breath;
        c.rear = 0.95 + 0.008 * breath;
        c.neck = 0.18;
        c.jaw = 0.06 + 0.03 * breath;
        c.tail = vec3(-0.05, 0.28 * (self.clock * 1.3).sin(), 0.44);
        let turn = angle_diff(self.yaw, dir_yaw(player - self.pos)).clamp(-1.0, 1.0);
        c.bend = 0.35 * turn;
        // Places in the space of the body, and how much each paw goes there.
        let at = |x: f32, y: f32, z: f32| root.point(vec3(x, y, z));
        let mut told = [0.0f32; 4];
        let mut place = IDOL.stand(root);
        let gallop = smooth((speed - 7.0) / 5.0);
        if gallop > 0.0 {
            let beat = (self.clock * 3.1 * TAU).sin();
            c.front -= 0.10 * gallop * (1.0 + beat);
            c.rear -= 0.10 * gallop * (1.0 - beat);
            c.arch = 0.16 * gallop * beat;
            c.neck -= 0.15 * gallop;
        }
        match self.mode {
            Mode::Dormant => {
                // A statue that lies with its head up.
                (c.front, c.rear, c.lean, c.heed, c.neck, c.jaw, c.bend) = (0.42, 0.38, 0.0, 0.0, 0.55, 0.0, 0.0);
                c.tail = vec3(-0.58, 0.34, 0.26);
                place = [at(0.46, 0.0, 2.05), at(-0.46, 0.0, 2.05), at(0.66, 0.0, -0.75), at(-0.66, 0.0, -0.75)];
                told = [1.0; 4];
            }
            Mode::Awaken => {
                let up = smooth((self.t - 0.6) / 1.1);
                (c.front, c.rear) = (0.42 + 0.53 * up, 0.38 + 0.58 * smooth((self.t - 0.9) / 1.1));
                c.roll = (self.t * 24.0).sin() * 0.05 * (1.0 - smooth((self.t - 1.0) / 0.5)) * smooth(self.t / 0.4);
                self.howl(&mut c, self.t - 1.7, 1.4);
            }
            Mode::Shift => self.howl(&mut c, self.t - 0.6, 1.7),
            Mode::Surge => self.howl(&mut c, self.t - 0.15, 1.1),
            Mode::Prowl | Mode::Stalk => {
                // Head below the shoulders: it hunts.
                (c.front, c.rear, c.neck, c.nod) = (0.86 + 0.012 * breath, 0.90, -0.05, 0.05);
                let sway = (self.clock * 2.9).sin();
                c.roll = 0.035 * sway * (speed / 3.0).min(1.0);
            }
            Mode::Pounce => {
                let w = smooth(self.t / (POUNCE_WINDUP * 0.7));
                if self.t < POUNCE_WINDUP {
                    // Down in front, and the hips wriggle.
                    (c.front, c.rear, c.lean, c.neck) = (0.93 - 0.38 * w, 0.95 - 0.16 * w, -0.25 * w, 0.1);
                    c.roll = (self.t * 21.0).sin() * 0.045 * w;
                    c.tail = vec3(0.45 * w, 0.55 * (self.t * 11.0).sin() * w, 0.3);
                    c.jaw = 0.25 * w;
                } else if self.airborne() {
                    let k = (self.t - POUNCE_WINDUP) / POUNCE_TIME;
                    (c.front, c.rear, c.lift, c.neck, c.jaw) = (1.0, 0.95, 0.38 - 0.75 * k, 0.1, 0.75);
                    c.arch = -0.25 + 0.4 * k;
                    place = [at(0.42, 0.9 - 0.9 * k, 2.3), at(-0.42, 0.9 - 0.9 * k, 2.3), at(0.38, 0.25 + 0.3 * k, -2.5 + 1.1 * k), at(-0.38, 0.25 + 0.3 * k, -2.5 + 1.1 * k)];
                    told = [1.0; 4];
                    c.toes = [-0.9 + 0.9 * k, -0.9 + 0.9 * k, 1.2 - k, 1.2 - k];
                    c.tail = vec3(0.1, 0.0, 0.05);
                } else {
                    let k = smooth((self.t - POUNCE_WINDUP - POUNCE_TIME) / 0.5);
                    (c.front, c.rear, c.neck) = (0.60 + 0.3 * k, 0.88 + 0.05 * k, 0.15);
                }
            }
            Mode::Claws => {
                let w = self.claw_windup();
                let (p, s) = (self.paw, cat::SIDES[self.paw]);
                let up = smooth(self.t / (w * 0.62));
                let cut = ((self.t - w) / CLAW_TIME).clamp(0.0, 1.0);
                let back = smooth((self.t - w - CLAW_TIME) / 0.35);
                (c.neck, c.nod, c.jaw, c.lean) = (0.1, 0.1, 0.35 * up, 0.28 * smooth(cut));
                c.roll = s * (0.20 * up - 0.34 * smooth(cut)) * (1.0 - back);
                c.bend = s * (0.42 * up - 0.75 * smooth(cut)) * (1.0 - back);
                c.lift = 0.14 * up * (1.0 - cut);
                // High beside the head, then down and across.
                let high = at(1.15 * s, 2.35, 1.75);
                let a = (0.95 - 1.75 * smooth(cut)) * s;
                let low = at(a * 1.35, 1.35 - 0.75 * cut, 2.0 + 1.05 * a.cos());
                place[p] = if cut > 0.0 { high.lerp(low, smooth(cut * 2.2)) } else { high };
                told[p] = up * (1.0 - back);
                c.toes[p] = (-0.9 * (1.0 - cut) + 0.25 * cut) * (1.0 - back);
            }
            Mode::Reel => {
                let k = 1.0 - smooth(self.t / REEL);
                let s = cat::SIDES[self.paw];
                (c.lift, c.neck, c.jaw, c.roll, c.bend, c.nod) = (0.30 * k, 0.2 + 0.5 * k, 0.6 * k, 0.22 * s * k, 0.55 * s * k, -0.35 * k);
                c.heed *= 1.0 - 0.7 * k;
                place[self.paw] = at(1.5 * s, 1.9, 0.9);
                told[self.paw] = smooth(k * 1.8);
            }
            Mode::Tail => {
                let up = smooth(self.t / (TAIL_WINDUP * 0.8));
                let k = smooth((self.t - TAIL_WINDUP) / TAIL_TIME);
                let back = smooth((self.t - TAIL_WINDUP - TAIL_TIME) / 0.4);
                // Drawn back to one side, then around.
                let side = -self.turn * (1.0 - 2.0 * k) * (1.0 - back);
                c.tail = vec3(-0.13 * up * (1.0 - back), 0.52 * side * up, 0.03 + 0.4 * back);
                c.bend = 0.5 * side * up;
                (c.rear, c.front) = (0.95 - 0.10 * up, 0.92);
                c.heed = 1.0;
            }
            Mode::Brace => {
                let w = smooth(self.t / 0.5);
                (c.front, c.rear, c.lean, c.neck, c.nod, c.jaw) = (0.93 - 0.30 * w, 0.96, -0.38 * w, -0.25 * w, 0.28 * w, 0.2);
                c.arch = 0.12 * w;
                let scrape = (self.t * 2.6 * TAU).sin();
                c.tail = vec3(0.6 * w, 0.2 * scrape, 0.3);
                place[2] = at(0.42, 0.10 * scrape.max(0.0), -1.60 - 0.36 * scrape);
                told[2] = w;
                if let Some(tug) = &self.tug {
                    // It sits back on its haunches, throws its head about and is dragged forward with every pull.
                    let (s, wild) = (tug.strain, (self.clock * 11.0).sin());
                    (c.front, c.rear, c.lean) = (0.90 - 0.18 * s, 0.74 + 0.10 * s, 0.16 - 0.40 * s);
                    (c.neck, c.nod, c.jaw, c.heed) = (0.42 - 0.75 * s, -0.35 + 0.55 * s, 0.75, 0.4);
                    (c.roll, c.tilt, c.bend) = (0.09 * wild * (1.0 - 0.5 * s), 0.22 * wild, 0.12 * wild);
                    c.tail = vec3(0.5, 0.5 * wild, 0.3);
                    place = [at(0.60, 0.0, 1.95), at(-0.60, 0.0, 1.85), at(0.52, 0.0, -0.95), at(-0.52, 0.0, -1.05)];
                    told = [0.9; 4];
                }
            }
            Mode::Charge => (c.neck, c.nod, c.heed) = (-0.15, 0.25, 0.3),
            Mode::Skid => {
                let k = 1.0 - smooth(self.t / SKID);
                (c.front, c.rear, c.lean, c.neck) = (0.90 - 0.1 * k, 0.9 - 0.2 * k, -0.4 * k, 0.3);
            }
            Mode::Down => {
                let k = smooth(self.t / KNEEL);
                let weary = (self.clock * 2.6).sin();
                // Chin almost on the floor, forelegs folded, the eyes half lost.
                (c.front, c.rear, c.lean, c.neck) = (0.93 - 0.47 * k, 0.95 - 0.33 * k, 0.1 * k, 0.18 - 0.55 * k + 0.03 * weary);
                (c.heed, c.nod, c.tilt, c.jaw) = (0.25, 0.18 * k, 0.16 * k + 0.03 * weary, 0.28 * k);
                c.roll = 0.10 * k;
                place = [at(0.62, 0.0, 1.95), at(-0.66, 0.0, 1.50), at(0.62, 0.0, -1.15), at(-0.55, 0.0, -1.30)];
                told = [k; 4];
                c.tail = vec3(-0.50 * k, 0.15, 0.24);
            }
            Mode::Rise => {
                let k = smooth(self.t / RISE);
                (c.front, c.rear, c.neck) = (0.5 + 0.43 * k, 0.7 + 0.25 * k, 0.25);
                c.roll = (self.t * 26.0).sin() * 0.06 * (1.0 - k);
            }
            Mode::Hide => (c.front, c.rear, c.neck, c.nod) = (0.80, 0.86, 0.0, 0.0),
            Mode::Reared => {
                let k = smooth(self.t / REAR) * (1.0 - smooth((self.t - REARED + 0.1) / 0.45));
                let sway = (self.clock * 2.3).sin();
                (c.lift, c.rear, c.lean, c.neck) = (1.12 * k + 0.03 * sway, 0.95 - 0.16 * k, 0.55 * k, 0.1 - 0.5 * k);
                (c.heed, c.jaw, c.tilt, c.nod) = (0.35, 0.65 * k, 0.16 * sway * k, 0.15 * k);
                let paddle = (self.clock * 5.0).sin() * 0.18;
                place = [at(0.85, 3.05 + paddle, 0.75), at(-0.85, 3.05 - paddle, 0.75), at(0.55, 0.0, -1.25), at(-0.55, 0.0, -1.25)];
                told = [k, k, 0.8 * k, 0.8 * k];
                (c.toes[0], c.toes[1]) = (0.5 * k, 0.5 * k);
                c.tail = vec3(0.45 * k, 0.2 * sway, 0.24);
            }
            Mode::Dying => {
                let k = smooth(self.t / 1.2);
                (c.front, c.rear, c.neck, c.heed) = (0.93 - 0.51 * k, 0.95 - 0.56 * k, 0.3 * k, 0.8);
                place = [at(0.46, 0.0, 2.0), at(-0.46, 0.0, 2.0), at(0.66, 0.0, -0.85), at(-0.66, 0.0, -0.85)];
                told = [k; 4];
                c.tail = vec3(-0.58, 0.3, 0.26);
            }
            Mode::Gone => {}
        }
        self.told = told;
        c.paws = std::array::from_fn(|k| self.paws.at[k].lerp(place[k], told[k]));
        // Whoever comes down from a blow starts to walk from there.
        for k in 0..4 {
            if told[k] > 0.95 && place[k].y < self.pos.y + 0.05 {
                self.paws.set(k, place[k]);
            }
        }
        c
    }
    fn howl(&self, c: &mut Carriage, t: f32, long: f32) {
        let k = smooth(t / 0.35) * (1.0 - smooth((t - long) / 0.4));
        let shake = (self.clock * 37.0).sin() * 0.02 * k;
        (c.neck, c.nod, c.jaw, c.heed) = (c.neck + 0.38 * k, -0.48 * k, c.jaw + 0.95 * k, c.heed * (1.0 - 0.5 * k));
        (c.front, c.rear, c.lean) = (c.front + 0.05 * k, c.rear - 0.12 * k, c.lean - 0.12 * k);
        c.roll += shake;
        c.tail.x += 0.3 * k;
    }
    /// What the view needs to know about the paw that hangs in the air.
    pub fn claw_tip(&self, paw: usize) -> Vec3 {
        self.rig.joint(PAW + paw).point(vec3(0.0, -0.15, 0.45))
    }
}

/// The ring on that part of the collar, in the space of the neck.
fn ring_at(part: usize) -> Vec3 {
    match part - COLLAR {
        2 => RING_AT,
        k => SIDE_RING_AT * vec3(cat::SIDES[k], 1.0, 1.0),
    }
}

/// Parent and place of what is set into the stone.
fn mount(k: usize) -> (usize, Joint) {
    let set = |parent: usize, pos: Vec3, rot: Quat| (parent, Joint::new(pos, rot));
    match k {
        k if (COLLAR..GEM).contains(&k) => set(NECK, Vec3::ZERO, Quat::IDENTITY),
        GEM => set(CHEST, GEM_AT, Quat::from_rotation_x(0.12)),
        HEART => set(CHEST, HEART_AT, Quat::from_rotation_x(1.5)),
        GARDEN => set(CHEST, Vec3::ZERO, Quat::IDENTITY),
        k if k == GARDEN + 1 => set(HIPS, Vec3::ZERO, Quat::IDENTITY),
        k => set(PAW + (k - PLATE).min(1), Vec3::ZERO, Quat::IDENTITY),
    }
}

impl Spirit {
    fn new(pos: Vec3, yaw: f32) -> Self {
        let root = Joint::new(pos, Quat::from_rotation_y(yaw));
        let paws = Paws::new(LIVING.stand(root));
        let now = Carriage { root, front: 0.5, rear: 0.5, paws: paws.at, look: pos + yaw_dir(yaw) * 5.0, neck: -0.2, ..Default::default() };
        Self { pos, yaw, pose: cat::pose(&LIVING, &now), presence: 1.0, now, paws, vel: Vec3::ZERO }
    }
    /// Shakes the dust off, looks at her, turns and walks away to the edge of the arena.
    fn update(&mut self, f: &mut Field, t: f32, center: Vec3, radius: f32) {
        let her = f.player + Vec3::Y * 1.3;
        let going = t > 4.1;
        let (mut want, mut look) = (Vec3::ZERO, her);
        if going {
            // Where she does not stand, and never straight through her.
            let out = flat(self.pos - center);
            let away = (flat(self.pos - f.player).normalize_or(yaw_dir(self.yaw)) + out.normalize_or_zero() * 0.6).normalize_or(Vec3::Z);
            want = away * 1.35;
            // Once more over its shoulder.
            look = if (6.2..7.6).contains(&t) { her } else { self.pos + away * 6.0 + Vec3::Y * 0.6 };
            self.yaw = turn_towards(self.yaw, dir_yaw(away), 1.9 * f.dt);
            want *= (1.0 - angle_diff(self.yaw, dir_yaw(away)).abs() * 0.8).max(0.15);
            self.presence = (1.0 - ((out.length() - radius * 0.55) / (radius * 0.3)).clamp(0.0, 1.0)).min(1.0 - smooth((t - 9.6) / 1.6));
        } else if t > 1.5 {
            self.yaw = turn_towards(self.yaw, dir_yaw(f.player - self.pos), 1.3 * f.dt);
        }
        self.vel += (want - self.vel) * (1.0 - (-f.dt * 3.0).exp());
        self.pos += self.vel * f.dt;
        if let Some(y) = steer::ground(f.ph, self.pos, 2.0) {
            self.pos.y = y;
        }
        let root = Joint::new(self.pos, Quat::from_rotation_y(self.yaw));
        self.paws.walk(f.dt, LIVING.size, LIVING.stand(root), self.vel);
        let shake = smooth((t - 0.7) / 0.2) * (1.0 - smooth((t - 1.5) / 0.3));
        let up = smooth((t - 0.15) / 0.6);
        let goal = Carriage {
            root, look, heed: 1.0, paws: self.paws.at, front: 0.5 + 0.45 * up, rear: 0.5 + 0.46 * up,
            roll: (t * 34.0).sin() * 0.20 * shake, tilt: (t * 34.0 + 0.9).sin() * 0.45 * shake, neck: 0.22, nod: 0.25 * shake,
            tail: vec3(-0.25, 0.3 * (t * 2.1).sin(), 0.50), bend: 0.3 * angle_diff(self.yaw, dir_yaw(f.player - self.pos)).clamp(-1.0, 1.0) * f32::from(u8::from(!going)),
            jaw: 0.35 * smooth((t - 3.0) / 0.25) * (1.0 - smooth((t - 3.6) / 0.3)), ..Default::default()
        };
        self.now.ease(&goal, 1.0 - (-f.dt * 14.0).exp());
        self.pose = cat::pose(&LIVING, &self.now);
        if t < 2.0 && (t * 9.0).fract() < 9.0 * f.dt {
            f.burst(Burst::Sparkle, self.pos + Vec3::Y * 0.5, Vec3::Y);
        }
    }
}

/// Mark on the floor for the tail, in the space of the other hazards.
pub fn tail_mark(b: &Jaguar) -> Option<Marker> {
    (b.mode == Mode::Tail && b.t < TAIL_WINDUP + TAIL_TIME * 0.5)
        .then(|| Marker { owner: b.id, center: b.hips(), yaw: b.yaw + PI, radius: TAIL_REACH, shape: Shape::Sector, t: b.t, time: TAIL_WINDUP })
}
