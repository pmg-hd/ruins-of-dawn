//! Tearing off with the hook: it flies, bites, the rope goes taut, and she heaves with her whole body until the metal gives way.
//! One press is enough. Who holds the button or presses again at every pull is through sooner.
use super::{Combat, FOE_VIEW, RIP_RANGE, smooth};
use crate::{
    enemies::{
        Enemies,
        steer::{flat, ground, turn_towards},
        tear::Tug,
    },
    player::Player,
    types::*,
    world::physics::Physics,
};

/// Which part of it the body shows: `AnimInput::combo` in `MoveState::Haul`.
pub mod pose {
    pub const THROW: u8 = 0;
    /// Two pulls that take turns.
    pub const HEAVE: [u8; 2] = [1, 2];
    /// It came off: a stumble back.
    pub const RELEASE: u8 = 3;
}

/// Flight of the hook.
const FLIGHT: f32 = 0.18;
/// From the bite until the rope is taut and her feet are set.
const BRACE: f32 = 0.14;
/// Top of a pull, when it counts.
pub const PEAK: f32 = 0.22;
/// When the next pull begins: if she asked for it, if the button is still held, and by itself.
const NEXT: [f32; 3] = [0.32, 0.40, 0.60];
const RELEASE: f32 = 0.50;
/// Speed of the stumble back. The steps of `haul_release` are made for it, and for the brake in `Player::haul`.
const RECOIL: f32 = 3.4;
/// The rope comes back.
const RETURN: f32 = 0.26;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Throw,
    Brace,
    Heave,
    Release,
    /// Over, with the hook still on its way back.
    Return,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rip {
    part: Part,
    /// Seconds in this part, and since the throw.
    s: f32,
    t: f32,
    /// Where the hook is, or goes.
    at: Vec3,
    /// Where it was when it came off.
    seat: Vec3,
    /// In an enemy, not in something of the world.
    foe: bool,
    /// She stands with the rope in both hands.
    braced: bool,
    pulls: u8,
    of: u8,
    /// The button was pressed again during this pull.
    again: bool,
}
impl Rip {
    fn go(&mut self, part: Part) {
        (self.part, self.s, self.again) = (part, 0.0, false);
    }
    /// 0..1: how hard the rope is pulled.
    pub fn strain(&self) -> f32 {
        match self.part {
            Part::Brace => 0.25 * smooth(self.s / BRACE),
            Part::Heave => {
                let up = smooth(self.s / PEAK);
                let down = smooth((self.s - PEAK) / 0.16);
                0.25 + 0.75 * up * (1.0 - 0.8 * down)
            }
            _ => 0.0,
        }
    }
    /// 0..1: how much of the work is done.
    fn given(&self) -> f32 {
        let now = if self.part == Part::Heave && self.s < PEAK { smooth(self.s / PEAK) * 0.5 } else { 0.0 };
        ((self.pulls as f32 + now) / self.of.max(1) as f32).min(1.0)
    }
    /// The hook is in something.
    fn holds(&self) -> bool {
        matches!(self.part, Part::Brace | Part::Heave)
    }
    /// How far the hook is out, 0 at the launcher and 1 at its goal, and how much the rope hangs through.
    pub fn rope(&self) -> (f32, f32) {
        match self.part {
            Part::Throw => ((self.s / FLIGHT).min(1.0), 0.25),
            Part::Brace => (1.0, 0.25 * (1.0 - smooth(self.s / BRACE))),
            Part::Heave => (1.0, 0.03 * (1.0 - self.strain())),
            // It whips back with the plate for a moment before she reels it in.
            Part::Release => (1.0 - smooth((self.s - 0.10) / RETURN), 0.5),
            Part::Return => (1.0 - smooth(self.s / RETURN), 0.35),
        }
    }
    pub fn at(&self) -> Vec3 {
        self.at
    }
    pub fn age(&self) -> f32 {
        self.t
    }
    /// The rope runs through both hands.
    pub fn in_hands(&self) -> bool {
        self.braced && self.part != Part::Return
    }
    /// What she looks at while her hands are still free to point there.
    pub fn aim(&self) -> Option<Vec3> {
        (!self.braced && self.part != Part::Return).then_some(self.at)
    }
    /// What the camera has to show together with her.
    fn focus(&self) -> Option<Vec3> {
        (self.foe && self.part != Part::Return).then(|| self.seat.lerp(self.at, 0.55))
    }
    /// Shooting has to wait.
    pub fn busy(&self) -> bool {
        self.part != Part::Return
    }
}

impl Combat {
    /// The plate she pulls at: the camera frames both.
    pub fn focus_point(&self) -> Option<Vec3> {
        self.rip.and_then(|r| r.focus())
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn tear_off(&mut self, dt: f32, i: &Input, p: &mut Player, cam: &Camera, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
        let foe = e.grapple_anchor().filter(|a| {
            let view = (cam.target - cam.eye).normalize_or(Vec3::Z);
            let held = self.rip.is_some_and(|r| r.foe && r.holds());
            a.distance(p.pos) < RIP_RANGE && (held || view.dot((*a - cam.eye).normalize_or(view)) > FOE_VIEW)
        });
        let anchor = foe.or(self.hook);
        let free = self.rip.is_none_or(|r| !r.busy());
        self.prompt = anchor.filter(|_| free).map(|_| if foe.is_some() { e.yank_prompt() } else { "prompt.hook" });
        if free && let Some(at) = anchor.filter(|_| i.grapple.pressed && p.rope.is_none() && !matches!(p.state, MoveState::Hurt)) {
            let of = if foe.is_some() { e.pulls() } else { 1 };
            self.rip = Some(Rip { part: Part::Throw, s: 0.0, t: 0.0, at, seat: at, foe: foe.is_some(), braced: false, pulls: 0, of, again: false });
            self.prompt = None;
            ev.push(Event::Sfx(Sfx::Grapple, p.chest()));
            self.take_stand(p, ph, pose::THROW);
            return;
        }
        let Some(mut r) = self.rip else { return };
        (r.s, r.t) = (r.s + dt, r.t + dt);
        if r.busy() {
            // A blow or a dodge takes it out of her hands.
            let lost = if r.braced { p.state != MoveState::Haul } else { matches!(p.state, MoveState::Hurt | MoveState::Dead) || p.rope.is_some() };
            if lost {
                r.braced = false;
                r.go(Part::Return);
            }
        }
        if r.busy() && r.part != Part::Release {
            match if r.foe { foe } else { Some(r.at) } {
                Some(at) => (r.at, r.seat) = (at, at),
                // Whatever it was, it is not there any more.
                None => {
                    self.let_go(&mut r, p);
                }
            }
        }
        r.again |= i.grapple.pressed && r.s > dt;
        if r.part != Part::Return && r.part != Part::Release && !r.braced && self.take_stand(p, ph, if r.part == Part::Heave { pose::HEAVE[r.pulls as usize % 2] } else { pose::THROW }) {
            r.braced = true;
        }
        if r.braced && r.busy() {
            p.yaw = turn_towards(p.yaw, dir_yaw(r.seat - p.pos), 13.0 * dt);
        }
        let way = flat(r.seat - p.pos).normalize_or(yaw_dir(p.yaw));
        match r.part {
            Part::Throw if r.s >= FLIGHT => {
                r.go(Part::Brace);
                if r.foe {
                    e.bite(ph, ev);
                } else {
                    ev.extend([Event::Sfx(Sfx::HookBite, r.at), Event::Burst(Burst::Impact, r.at, -way), Event::Rumble(0.3, 0.08)]);
                }
            }
            Part::Brace if r.s >= BRACE => self.heave(&mut r, p, way, ev),
            Part::Heave => {
                if r.s >= PEAK && r.s - dt < PEAK {
                    r.pulls += 1;
                    if r.pulls >= r.of {
                        if r.foe { e.yank(ph, ev) } else { self.tugged = Some(r.at) }
                        ev.push(Event::Rumble(0.9, 0.3));
                        r.go(Part::Release);
                        // Only back where there is floor; at an edge she catches herself in the pull.
                        if r.braced && ground(ph, p.pos - way * 1.1 + Vec3::Y * 0.4, 0.9).is_some() {
                            p.anim.combo = pose::RELEASE;
                            p.vel = -way * RECOIL;
                        }
                    } else {
                        e.groan(ph, ev);
                    }
                }
                let next = NEXT[if r.again { 0 } else if i.grapple.held { 1 } else { 2 }];
                if r.part == Part::Heave && r.s >= next {
                    self.heave(&mut r, p, way, ev);
                }
            }
            Part::Release => {
                if r.foe && let Some(at) = e.torn() {
                    r.at = at;
                }
                if r.s >= RELEASE {
                    self.let_go(&mut r, p);
                    self.rip = None;
                    return;
                }
            }
            Part::Return if r.s >= RETURN => {
                self.rip = None;
                return;
            }
            _ => {}
        }
        if r.foe && r.holds() {
            e.tug(Tug { from: p.chest(), strain: r.strain(), given: r.given() });
        }
        self.rip = Some(r);
    }

    fn heave(&self, r: &mut Rip, p: &mut Player, way: Vec3, ev: &mut Vec<Event>) {
        r.go(Part::Heave);
        if r.braced {
            p.anim.combo = pose::HEAVE[r.pulls as usize % 2];
            p.vel = -way * 1.1;
        }
        ev.push(Event::Sfx(Sfx::Climb, p.chest()));
    }

    /// Feet apart, both hands on the rope. Only on the ground, and not in the middle of something else.
    fn take_stand(&self, p: &mut Player, ph: &Physics, combo: u8) -> bool {
        let ready = matches!(p.state, MoveState::Ground | MoveState::Land | MoveState::Guard | MoveState::Cover | MoveState::Melee | MoveState::Haul) && p.on_ground() && p.hands_free();
        if !ready || p.crouching && !ph.capsule_free(p.pos, crate::player::RADIUS * 0.9, crate::player::HEIGHT) {
            return false;
        }
        p.crouching = false;
        p.state = MoveState::Haul;
        p.anim.combo = combo;
        p.vel = flat(p.vel) * 0.35;
        true
    }

    fn let_go(&self, r: &mut Rip, p: &mut Player) {
        if r.braced && p.state == MoveState::Haul {
            p.state = if p.on_ground() { MoveState::Ground } else { MoveState::Fall };
        }
        r.braced = false;
        r.go(Part::Return);
    }
}
