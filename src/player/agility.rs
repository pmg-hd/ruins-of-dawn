//! Short ground manoeuvres, sprint intent and the shared stamina pool.
use super::*;

pub(super) const SPRINT: f32 = 8.6;
const SPRINT_SECONDS: f32 = 7.5;
const SLIDE_TIME: f32 = 0.52;
const SLIDE_RECOVERY: f32 = 0.78;
const SLIDE_COST: f32 = 0.18;
const BLOCK_COST: f32 = 0.24;
pub const PARRY: f32 = 0.20;
pub const RECOVER_AT: f32 = 0.4;

#[derive(Clone)]
pub struct Agility {
    pub stamina: f32,
    pub exhausted: bool,
    pub sprinting: bool,
    /// How fast running spends her strength and a rest brings it back, 1 = as usual. See `comfort`.
    pub(super) drain: f32,
    pub(super) rest: f32,
    mode: SprintMode,
    requested: bool,
    recovery: f32,
    slide_dir: Vec3,
    slide_buf: f32,
    slide_wait: f32,
    guard_buf: f32,
    guard_wait: f32,
    parry: f32,
    kicked: bool,
}

impl Default for Agility {
    fn default() -> Self {
        Self {
            stamina: 1.0, exhausted: false, sprinting: false, drain: 1.0, rest: 1.0, mode: SprintMode::Hold, requested: false,
            recovery: 0.0, slide_dir: Vec3::ZERO, slide_buf: 0.0, slide_wait: 0.0,
            guard_buf: 0.0, guard_wait: 0.0, parry: 0.0, kicked: false,
        }
    }
}

impl Agility {
    pub fn configure(&mut self, mode: SprintMode) {
        if self.mode != mode {
            self.mode = mode;
            self.requested = false;
        }
    }

    pub(super) fn begin(&mut self, c: &Ctx, grounded: bool) {
        self.sprinting = false;
        if grounded { self.kicked = false }
        for t in [&mut self.recovery, &mut self.slide_buf, &mut self.slide_wait, &mut self.guard_buf, &mut self.guard_wait, &mut self.parry] {
            *t = (*t - c.dt).max(0.0)
        }
        if c.i.slide.pressed { self.slide_buf = 0.17 }
        if c.i.guard.pressed { self.guard_buf = 0.13 }
        self.requested = self.sprint_input(c.i.sprint);
    }

    pub fn sprint_input(&self, button: Btn) -> bool {
        !self.exhausted && match self.mode {
            SprintMode::Hold => button.held,
            SprintMode::Toggle => self.requested ^ button.pressed,
            SprintMode::Off => false,
        }
    }

    /// The outer ring on the slide button tracks the slower of the two
    /// requirements. No ring means both the move and its energy are ready.
    pub fn slide_recharge(&self) -> Option<f32> {
        let needed = if self.exhausted { RECOVER_AT } else { SLIDE_COST };
        (self.slide_wait > 0.0 || self.stamina < needed)
            .then(|| (1.0 - self.slide_wait / SLIDE_RECOVERY).min(self.stamina / needed))
    }

    pub fn can_parry(&self) -> bool { self.guard_wait <= 0.0 || self.parry > 0.0 }

    /// Her guard came up just now and turns a blow aside.
    pub fn parrying(&self) -> bool { self.parry > 0.0 }

    pub fn wants_sprint(&self) -> bool { self.requested && !self.exhausted }

    pub(super) fn interrupt(&mut self) {
        self.guard_buf = 0.0;
        self.slide_buf = 0.0;
        self.parry = 0.0;
        self.requested = false;
    }

    fn spend(&mut self, cost: f32) {
        self.recovery = 0.70;
        self.stamina = (self.stamina - cost).max(0.0);
        if self.stamina <= 1e-5 {
            self.stamina = 0.0;
            self.exhausted = true;
            self.requested = false;
        }
    }

    pub(super) fn finish(&mut self, dt: f32, distance: f32, guarding: bool) {
        // Running into a wall, aiming, menus and ordinary jogging cost nothing.
        self.sprinting &= distance > RUN * dt;
        if self.sprinting {
            self.spend(dt / SPRINT_SECONDS * self.drain);
        } else if self.recovery <= 0.0 && !guarding {
            self.stamina = (self.stamina + dt / 3.0 * self.rest).min(1.0);
            self.exhausted &= self.stamina < RECOVER_AT;
        }
    }
}

impl Player {
    pub fn can_air_kick(&self) -> bool {
        matches!(self.act, Act::Free) && !self.grounded && !self.agility.kicked
            && matches!(self.state, MoveState::Jump | MoveState::Fall) && self.guided <= 0.0
    }

    pub fn air_kick(&mut self, dir: Vec3) {
        self.agility.kicked = true;
        self.coyote = 0.0;
        self.yaw = dir_yaw(dir);
        // Keep gravity, fall damage and the momentum of a grapple release.
        self.vel = (dir * flat(self.vel).length().max(4.6)).with_y(self.vel.y);
        self.set(MoveState::AirKick);
    }

    pub fn can_strike(&self) -> bool {
        self.grounded && matches!(self.act, Act::Free)
            && matches!(self.state, MoveState::Ground | MoveState::Land | MoveState::Guard | MoveState::Cover)
    }

    pub(super) fn try_technique(&mut self, c: &mut Ctx) -> bool {
        // Coming back to a held guard after attacking must not score another parry.
        let resume = matches!(self.state, MoveState::Ground | MoveState::Land)
            && c.i.guard.held && self.agility.slide_buf <= 0.0;
        if (self.agility.guard_buf > 0.0 || resume) && self.stand(c) {
            let fresh = self.agility.guard_buf > 0.0 && self.agility.guard_wait <= 0.0;
            self.agility.guard_buf = 0.0;
            self.agility.parry = if fresh { PARRY } else { 0.0 };
            if fresh { self.agility.guard_wait = 0.46; }
            if c.wish.length() > 0.35 { self.yaw = dir_yaw(c.wish); }
            self.set(MoveState::Guard);
            self.glide(c, 42.0);
            if !self.grounded { self.set(MoveState::Fall) }
            return true;
        }
        if self.agility.slide_buf <= 0.0 || self.agility.slide_recharge().is_some() {
            return false;
        }
        self.agility.slide_buf = 0.0;
        self.agility.slide_wait = SLIDE_RECOVERY;
        self.agility.slide_dir = if c.wish.length() > 0.2 { c.wish.normalize() } else { yaw_dir(self.yaw) };
        self.agility.spend(SLIDE_COST);
        self.yaw = dir_yaw(self.agility.slide_dir);
        self.crouching = true;
        self.set(MoveState::Slide);
        c.sfx(Sfx::Dodge, self.pos);
        self.slide(c);
        true
    }

    pub(super) fn slide(&mut self, c: &mut Ctx) {
        let k = self.t / SLIDE_TIME;
        let dir = self.agility.slide_dir;
        self.vel = dir * 10.6f32.lerp(2.0, smooth((k - 0.21) / 0.79));
        let m = self.shift(c, self.vel * c.dt, CROUCH_HEIGHT);
        if !m.grounded {
            self.crouching = false;
            return self.leave_ground(c);
        }
        if (self.t * 10.0).floor() != ((self.t - c.dt) * 10.0).floor() && k < 0.75 {
            c.ev.push(match c.w.splash(self.pos) {
                Some(p) => Event::Burst(Burst::Splash, p, Vec3::Y),
                None => Event::Burst(Burst::Dust, self.pos, -dir * 0.4),
            });
        }
        if self.t >= 0.15 && self.jump_buf > 0.0 && self.stand(c) {
            return self.jump(c);
        }
        if self.t >= 0.23 && self.agility.guard_buf > 0.0 && self.try_technique(c) { return }
        if k >= 1.0 || m.wall.is_some_and(|n| n.dot(dir) < -0.65) {
            // Under fire a slide ends behind whatever is there.
            if self.wary && let Some(k) = self.find_cover(c.ph, dir) {
                return self.take_cover(c, k);
            }
            self.stand(c);
            self.set(MoveState::Ground)
        }
    }

    pub(super) fn defend(&mut self, c: &mut Ctx) {
        self.agility.guard_buf = 0.0;
        if self.dodge_buf > 0.0 && self.dodge_wait <= 0.0 { return self.start_dodge(c) }
        if self.jump_buf > 0.0 { return self.jump(c) }
        if self.agility.slide_buf > 0.0 && self.try_technique(c) { return }
        if c.wish.length() > 0.35 { self.face(c.dt, dir_yaw(c.wish), 12.0) }
        self.glide(c, 42.0);
        if !self.grounded {
            self.set(MoveState::Fall)
        } else if self.t >= PARRY && !c.i.guard.held {
            self.set(MoveState::Ground)
        }
    }

    fn facing_strike(&self, from: Vec3) -> bool {
        self.grounded && flat(from - self.pos).normalize_or_zero().dot(yaw_dir(self.yaw)) >= 0.26
    }

    /// None = unprotected, Some(false) = ordinary block, Some(true) = timed parry.
    pub fn intercept(&mut self, from: Vec3) -> Option<bool> {
        if self.state != MoveState::Guard || !self.facing_strike(from) {
            return None;
        }
        if self.agility.parry > 0.0 {
            self.agility.parry = 0.0;
            self.agility.stamina = (self.agility.stamina + 0.18).min(1.0);
            self.agility.exhausted &= self.agility.stamina < RECOVER_AT;
            Some(true)
        } else if !self.agility.exhausted && self.agility.stamina >= BLOCK_COST {
            self.agility.spend(BLOCK_COST);
            Some(false)
        } else {
            self.agility.spend(self.agility.stamina);
            None
        }
    }
}
