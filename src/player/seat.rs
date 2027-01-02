//! Lying down on a lounger. She keeps standing beside it as far as the world is concerned, and the clips move her over from there.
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Approach,
    Down,
    Rest,
    Up,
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
}
impl Seat {
    fn spot(&self) -> Vec3 {
        self.at + Quat::from_rotation_y(self.yaw) * (BESIDE * vec3(self.side, 1.0, 1.0))
    }
    fn facing(&self) -> f32 {
        wrap(self.yaw + std::f32::consts::FRAC_PI_2 * self.side)
    }
}

impl Player {
    /// Goes to lie down on the lounger that stands there, if there is room beside it.
    pub fn recline(&mut self, at: Vec3, yaw: f32, ph: &Physics) -> bool {
        if self.seat.is_some() || !self.grounded || !matches!(self.act, Act::Free) || !matches!(self.state, MoveState::Ground | MoveState::Land) {
            return false;
        }
        let side = |side| Seat { at, yaw, side, phase: Phase::Approach, t: 0.0, left: 0.0, done: 0, over: 0.0, leaving: false };
        let free = |s: &Seat| ph.capsule_free(s.spot() + Vec3::Y * 0.06, RADIUS * 0.85, HEIGHT);
        let gap = |s: &Seat| flat(s.spot() - self.pos).length();
        self.seat = [side(1.0), side(-1.0)].into_iter().filter(free).min_by(|a, b| gap(a).total_cmp(&gap(b)));
        self.seat.is_some()
    }
    pub fn taking_a_seat(&self) -> bool {
        self.seat.is_some()
    }
    /// The lounger she uses, its direction, and how much of her is on it.
    pub fn lounging(&self) -> Option<(Vec3, f32, f32)> {
        self.seat.filter(|_| self.state == MoveState::Lounge).map(|s| (s.at, s.yaw, s.over))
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
        let called = c.i.interact.pressed || c.i.jump.pressed || c.i.dodge.pressed || c.i.crouch.pressed;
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
                self.anim.combo = 0;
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
        s.leaving |= s.t > 0.3 && (called || pushed);
        let over = match s.phase {
            Phase::Down => ((s.t - 0.5) / 2.3).clamp(0.0, 1.0),
            Phase::Up => 1.0 - ((s.t - 0.2) / 2.0).clamp(0.0, 1.0),
            _ => 1.0,
        };
        s.over = over * over * (3.0 - 2.0 * over);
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
            Phase::Up if s.t >= UP => {
                self.seat = None;
                (self.jump_buf, self.dodge_buf, self.interact_buf) = (0.0, 0.0, 0.0);
                self.set(MoveState::Ground);
                return true;
            }
            _ => {}
        }
        self.seat = Some(s);
        true
    }
    /// Which side she got on from, for the mirrored clips.
    pub(super) fn seat_side(&self) -> f32 {
        self.seat.map_or(1.0, |s| s.side)
    }
}
