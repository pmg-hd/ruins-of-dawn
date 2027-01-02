//! Lying down, on a lounger or on her bed. She keeps standing beside it as far as the world is concerned, and the clips move her over
//! from there.
use super::*;

/// Where she stands, from the middle of the lounger; on the other side it is the mirror image. Like `stand` in `lounging()` of
/// build_anims.py.
const BESIDE: Vec3 = vec3(0.74, 0.0, 0.72);
const DOWN: f32 = 3.5;
const UP: f32 = 2.5;
const PATIENCE: f32 = 3.2;
/// What she does, by `anim.combo`, and for how long. In between she just lies there.
const REST: u8 = 1;
const PASTIMES: [(u8, f32); 3] = [(2, 11.0), (3, 8.9), (4, 6.4)];
const RISE: u8 = 5;

/// The clips of the bed by `anim.combo`, in the order of `RESTS` in build_anims.py.
pub mod bed {
    pub const IN: u8 = 10;
    pub const BACK: u8 = 11;
    pub const CEILING: u8 = 12;
    pub const STRETCH: u8 = 13;
    pub const CUDDLE: u8 = 14;
    pub const KNEE: u8 = 15;
    pub const HAIR: u8 = 16;
    pub const OVER: u8 = 17;
    pub const FRONT: u8 = 18;
    pub const KICK: u8 = 19;
    pub const READ: u8 = 20;
    pub const CHEEK: u8 = 21;
    pub const ROUND: u8 = 22;
    pub const CURL: u8 = 23;
    pub const SLEEP: u8 = 24;
    pub const WAKE: u8 = 25;
    pub const OUT: u8 = 26;
    pub const OFF: u8 = 27;
    /// How long each of them takes, in seconds. Three go round and round: on her back, on her front, asleep.
    pub const SECONDS: [f32; 18] = [4.5, 9.0, 8.3, 5.8, 9.2, 9.3, 6.9, 2.9, 8.4, 6.6, 12.1, 8.5, 2.6, 3.3, 4.4, 7.1, 2.85, 3.2];
    pub fn seconds(clip: u8) -> f32 {
        SECONDS[(clip - IN) as usize]
    }
    pub(super) const SUPINE: [u8; 5] = [CEILING, STRETCH, CUDDLE, KNEE, HAIR];
    pub(super) const PRONE: [u8; 3] = [KICK, READ, CHEEK];
    /// Where she stands, from the middle of the bed, and the line she lies on. Like BEDSIDE and BERTH in build_anims.py, only that
    /// everything takes place 0.1 m further from the headboard: room for her hair.
    pub(crate) const BESIDE: glam::Vec3 = glam::vec3(1.19, 0.0, 0.30);
    pub(super) const BERTH: f32 = 0.36;
    /// Seconds she sleeps for.
    pub const NAP: f32 = 8.0;
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Approach,
    Down,
    Rest,
    Up,
    /// Only on the bed: from her back to her front or the other way round, curling up, asleep, waking up.
    Turn,
    Curl,
    Sleep,
    Wake,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Seat {
    at: Vec3,
    yaw: f32,
    side: f32,
    phase: Phase,
    t: f32,
    /// Seconds until she does something else, and how many things she has done.
    left: f32,
    done: usize,
    /// How much of her is over it, 0..1.
    over: f32,
    leaving: bool,
    bed: bool,
    /// Of the bed: on her front, about to sleep, seconds since the clip began, and what she did last.
    front: bool,
    sleepy: bool,
    since: f32,
    last: [u8; 3],
    /// Asleep, 0..1, and whether she has slept enough.
    asleep: f32,
    rested: bool,
}
impl Seat {
    fn spot(&self) -> Vec3 {
        let beside = if self.bed { bed::BESIDE } else { BESIDE };
        self.at + Quat::from_rotation_y(self.yaw) * (beside * vec3(self.side, 1.0, 1.0))
    }
    fn facing(&self) -> f32 {
        wrap(self.yaw + std::f32::consts::FRAC_PI_2 * self.side)
    }
    /// The middle of what she lies on, as the camera sees it.
    fn middle(&self) -> Vec3 {
        let berth = if self.bed { bed::BERTH } else { 0.0 };
        self.at + Quat::from_rotation_y(self.yaw) * (Vec3::X * (berth * self.side))
    }
}

/// What she does on her bed, for what moves along with her.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resting {
    /// 1 or -1: the side she got in from. On the other one everything is the mirror image.
    pub side: f32,
    /// One of `bed`, and for how long.
    pub clip: u8,
    pub t: f32,
    pub front: bool,
    /// She would turn over or go to sleep if asked to.
    pub ready: bool,
    /// 0..1.
    pub asleep: f32,
    /// True during the step in which she wakes up by herself.
    pub rested: bool,
}

impl Player {
    /// Goes to lie down on the lounger that stands there, if there is room beside it.
    pub fn recline(&mut self, at: Vec3, yaw: f32, ph: &Physics) -> bool {
        self.lie_down(at, yaw, false, ph)
    }
    /// The same with her bed. `yaw` points from its head to its foot.
    pub fn go_to_bed(&mut self, at: Vec3, yaw: f32, ph: &Physics) -> bool {
        self.lie_down(at, yaw, true, ph)
    }
    fn lie_down(&mut self, at: Vec3, yaw: f32, bed: bool, ph: &Physics) -> bool {
        if self.seat.is_some() || !self.grounded || !matches!(self.act, Act::Free) || !matches!(self.state, MoveState::Ground | MoveState::Land) {
            return false;
        }
        self.seat = self.place_beside(at, yaw, bed, ph);
        self.seat.is_some()
    }
    /// The side of it that she gets on from, if there is room to stand.
    fn place_beside(&self, at: Vec3, yaw: f32, bed: bool, ph: &Physics) -> Option<Seat> {
        let side = |side| Seat {
            at,
            yaw,
            side,
            phase: Phase::Approach,
            t: 0.0,
            left: 0.0,
            done: 0,
            over: 0.0,
            leaving: false,
            bed,
            front: false,
            sleepy: false,
            since: 0.0,
            last: [0; 3],
            asleep: 0.0,
            rested: false,
        };
        let free = |s: &Seat| ph.capsule_free(s.spot() + Vec3::Y * 0.06, RADIUS * 0.85, HEIGHT);
        let gap = |s: &Seat| flat(s.spot() - self.pos).length();
        // Never through the bed to its other side.
        let near = |s: &Seat| !bed || gap(s) < 1.7;
        [side(1.0), side(-1.0)].into_iter().filter(near).filter(free).min_by(|a, b| gap(a).total_cmp(&gap(b)))
    }
    /// Whether she could go to bed from where she stands.
    pub fn bed_in_reach(&self, at: Vec3, yaw: f32, ph: &Physics) -> bool {
        self.place_beside(at, yaw, true, ph).is_some()
    }
    pub fn taking_a_seat(&self) -> bool {
        self.seat.is_some()
    }
    /// The middle of what she lies on, its direction, and how much of her is on it.
    pub fn lounging(&self) -> Option<(Vec3, f32, f32)> {
        self.seat.filter(|_| self.state == MoveState::Lounge).map(|s| (s.middle(), s.yaw, s.over))
    }
    /// Where the lounger or the bed stands, its direction, and whether it is the bed.
    pub fn couch(&self) -> Option<(Vec3, Quat, bool)> {
        self.seat.filter(|_| self.state == MoveState::Lounge).map(|s| (s.at, Quat::from_rotation_y(s.yaw), s.bed))
    }
    pub fn resting(&self) -> Option<Resting> {
        self.seat.filter(|s| s.bed && self.state == MoveState::Lounge).map(|s| Resting {
            side: s.side,
            clip: self.anim.combo,
            t: s.since,
            front: s.front,
            ready: s.phase == Phase::Rest && !s.leaving,
            asleep: s.asleep,
            rested: s.rested && s.phase == Phase::Wake && s.t == 0.0,
        })
    }
    /// She has settled down and nothing is going on.
    pub fn at_ease(&self) -> bool {
        self.state == MoveState::Lounge && self.seat.is_some_and(|s| s.phase == Phase::Rest && !s.leaving)
    }

    /// Returns false when she has changed her mind on the way.
    pub(super) fn sit(&mut self, c: &mut Ctx) -> bool {
        let Some(mut s) = self.seat else { return false };
        s.t += c.dt;
        let pushed = c.wish.length() > 0.5;
        if s.phase == Phase::Approach {
            let way = flat(s.spot() - self.pos);
            let off = wrap(s.facing() - self.yaw);
            let lost = !self.grounded || c.i.jump.pressed || c.i.dodge.pressed || pushed && s.t > 0.35 || s.t > PATIENCE && way.length() > 0.4;
            if lost {
                self.seat = None;
                return false;
            }
            if way.length() < 0.03 && off.abs() < 0.03 || s.t > PATIENCE {
                (self.pos, self.yaw, self.vel, self.lean) = (s.spot().with_y(self.pos.y), s.facing(), Vec3::ZERO, 0.0);
                (s.phase, s.t, self.crouching) = (Phase::Down, 0.0, false);
                self.anim.combo = if s.bed { bed::IN } else { 0 };
                self.set(MoveState::Lounge);
                c.sfx(Sfx::Rustle, s.at + Vec3::Y * 0.4);
            } else {
                let speed = (way.length() * 6.0).min(WALK);
                self.vel = toward(flat(self.vel), way.normalize_or_zero() * speed, ACCEL * c.dt);
                let yaw = if way.length() > 0.3 { dir_yaw(way) } else { s.facing() };
                self.face(c.dt, yaw, 11.0);
                self.shift(c, flat(self.vel) * c.dt, HEIGHT);
            }
            self.seat = Some(s);
            return true;
        }
        self.vel = Vec3::ZERO;
        let called = c.i.jump.pressed || c.i.dodge.pressed || !s.bed && (c.i.interact.pressed || c.i.crouch.pressed);
        s.leaving |= (s.phase != Phase::Down || s.t > 0.3) && (called || pushed);
        let up = if s.bed { bed::seconds(if s.front { bed::OFF } else { bed::OUT }) } else { UP };
        let over = match s.phase {
            Phase::Down if s.bed => ((s.t - 0.8) / 2.6).clamp(0.0, 1.0),
            Phase::Down => ((s.t - 0.5) / 2.3).clamp(0.0, 1.0),
            Phase::Up => 1.0 - ((s.t - 0.2) / (up - 0.5)).clamp(0.0, 1.0),
            _ => 1.0,
        };
        s.over = over * over * (3.0 - 2.0 * over);
        if s.phase == Phase::Up && s.t >= up {
            self.seat = None;
            (self.jump_buf, self.dodge_buf, self.interact_buf) = (0.0, 0.0, 0.0);
            self.set(MoveState::Ground);
            return true;
        }
        if s.bed {
            self.doze(&mut s, c)
        } else {
            self.sunbathe(&mut s, c)
        }
        self.seat = Some(s);
        true
    }

    fn sunbathe(&mut self, s: &mut Seat, c: &mut Ctx) {
        match s.phase {
            Phase::Down if s.t >= DOWN => (s.phase, s.t, s.left, self.anim.combo) = (Phase::Rest, 0.0, 3.0, REST),
            Phase::Rest if s.leaving => {
                (s.phase, s.t, self.anim.combo) = (Phase::Up, 0.0, RISE);
                c.sfx(Sfx::Rustle, s.at + Vec3::Y * 0.4);
            }
            Phase::Rest => {
                s.left -= c.dt;
                if s.left <= 0.0 && self.anim.combo == REST {
                    (self.anim.combo, s.left) = PASTIMES[s.done % PASTIMES.len()];
                    s.done += 1;
                } else if s.left <= 0.0 {
                    (self.anim.combo, s.left) = (REST, 9.0)
                }
            }
            _ => {}
        }
    }

    /// The bed: interact turns her over, crouch sends her to sleep, anything else gets her up.
    fn doze(&mut self, s: &mut Seat, c: &mut Ctx) {
        let dt = c.dt;
        s.since += dt;
        let (over, nap) = (c.i.interact.pressed, c.i.crouch.pressed);
        let lying = if s.front { bed::FRONT } else { bed::BACK };
        let done = s.since >= bed::seconds(self.anim.combo) - 0.5 * dt;
        let depth = match s.phase {
            Phase::Curl => 0.3 * ((s.t - 1.9) / 1.4).clamp(0.0, 1.0),
            Phase::Sleep => 0.3 + 0.7 * (s.t / 2.6).clamp(0.0, 1.0),
            _ => 0.0,
        };
        // It gets dark slowly, and light again a little faster.
        s.asleep += (depth - s.asleep).clamp(-0.55 * dt, 0.6 * dt);
        let mut go = |p: &mut Self, s: &mut Seat, phase: Phase, clip: u8| {
            (s.phase, s.t, s.since, p.anim.combo) = (phase, 0.0, 0.0, clip);
            if !matches!(phase, Phase::Rest | Phase::Sleep) {
                c.sfx(Sfx::Rustle, s.at + Vec3::Y * 0.6);
            }
        };
        let turn = |s: &Seat| if s.front { bed::ROUND } else { bed::OVER };
        match s.phase {
            Phase::Down if done => {
                go(self, s, Phase::Rest, lying);
                s.left = 2.5;
            }
            Phase::Rest if s.leaving => go(self, s, Phase::Up, if s.front { bed::OFF } else { bed::OUT }),
            Phase::Rest if s.sleepy && !s.front => go(self, s, Phase::Curl, bed::CURL),
            Phase::Rest if s.sleepy => go(self, s, Phase::Turn, turn(s)),
            Phase::Rest => {
                s.left -= dt;
                if self.anim.combo != lying {
                    if done {
                        go(self, s, Phase::Rest, lying);
                        s.left = 2.5 + 3.5 * self.chance();
                    }
                } else if s.left <= 0.0 {
                    let clip = self.pastime(s);
                    go(self, s, Phase::Rest, clip)
                }
                // Both answers come at once, whatever she is doing.
                if over {
                    go(self, s, Phase::Turn, turn(s))
                } else if nap {
                    s.sleepy = true
                }
            }
            Phase::Turn if done => {
                s.front = !s.front;
                let lying = if s.front { bed::FRONT } else { bed::BACK };
                go(self, s, Phase::Rest, lying);
                s.left = 2.0 + 2.5 * self.chance();
            }
            Phase::Curl if s.leaving || done => {
                let woken = s.leaving;
                go(self, s, if woken { Phase::Wake } else { Phase::Sleep }, if woken { bed::WAKE } else { bed::SLEEP });
                s.sleepy = false;
            }
            Phase::Sleep if s.leaving || s.t >= bed::NAP => {
                s.rested = !s.leaving;
                if s.rested {
                    self.hp = 1.0
                }
                go(self, s, Phase::Wake, bed::WAKE)
            }
            // Whoever calls her spares her the yawn.
            Phase::Wake if done || s.leaving && s.t > 2.2 => {
                go(self, s, Phase::Rest, bed::BACK);
                s.left = 3.5
            }
            _ => {}
        }
    }
    /// Something she has not done for a while.
    fn pastime(&mut self, s: &mut Seat) -> u8 {
        let all: &[u8] = if s.front { &bed::PRONE } else { &bed::SUPINE };
        // On her back she skips the last three, on her front only the last one.
        let recent = &s.last[..if s.front { 1 } else { 3 }];
        let fresh: Vec<u8> = all.iter().copied().filter(|k| !recent.contains(k)).collect();
        let k = fresh[(self.chance() * fresh.len() as f32) as usize % fresh.len()];
        s.last = [k, s.last[0], s.last[1]];
        k
    }
    /// 0..1, the same for the same course of events.
    fn chance(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Which side she got on from, for the mirrored clips.
    pub(super) fn seat_side(&self) -> f32 {
        self.seat.map_or(1.0, |s| s.side)
    }
}
