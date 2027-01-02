//! Cover: tucked in behind anything solid, out from it only to shoot. Nothing is marked in the levels: what she can hide behind is
//! felt out with rays, so a crate, a parapet or the corner of a house all serve.
//!
//! In a shoot-out she also tucks in by herself when she is walked against something that hides her, and the stick alone takes her
//! out again: away from the wall, or on past its end.
use super::*;

/// How far away a wall may be when she goes for it.
const REACH_COVER: f32 = 1.25;
/// From her axis to the wall.
const GAP: f32 = RADIUS + 0.07;
/// Heights that are felt: her middle, the least that hides her, and what she can shoot over.
const KNEE: f32 = 0.5;
const LEAST: f32 = 0.86;
const OVER: f32 = 1.27;
/// A wall that she cannot look over is only of use this close to its end.
const CORNER: f32 = 1.6;
const SHOULDER: f32 = 0.28;
const ALONG: f32 = 2.3;
const STEP_OUT: f32 = 4.2;
/// Side step while she shoots over a low one.
const CREEP: f32 = 1.5;
/// Pushing away for this long leaves the cover.
const LEAVE: f32 = 0.09;
const LEAVE_END: f32 = 0.24;
/// Walking against the wall for this long is enough in a shoot-out, unless she has only just left it.
const LEAN: f32 = 0.1;
const AGAIN: f32 = 0.5;
const RISE: f32 = 0.14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cover {
    /// Out of the wall, level.
    normal: Vec3,
    low: bool,
    /// Towards which end she looks: 1 = to the right of someone who faces the wall.
    side: f32,
    /// Hidden 0, out in the open 1.
    peek: f32,
    /// Where she goes back to after a shot around the corner.
    tuck: Option<Vec3>,
    away: f32,
}
impl Cover {
    fn along(&self) -> Vec3 {
        right_of(-self.normal)
    }
}

/// The wall in that direction: distance from her axis, and its normal if it is upright.
fn wall(ph: &Physics, at: Vec3, height: f32, dir: Vec3, reach: f32) -> Option<(f32, Vec3)> {
    let h = ph.ray(at + Vec3::Y * height, dir, reach)?;
    (h.normal.y.abs() < 0.35).then(|| (h.t, flat(h.normal).normalize_or(-dir)))
}
/// There is enough wall to hide a shoulder.
fn hides(ph: &Physics, at: Vec3, normal: Vec3, reach: f32) -> bool {
    [KNEE, LEAST].iter().all(|&h| wall(ph, at, h, -normal, reach).is_some())
}
/// Distance to the end of a tall wall on that side, if she could step out there.
fn corner(ph: &Physics, at: Vec3, normal: Vec3, side: f32) -> Option<f32> {
    let along = right_of(-normal) * side;
    let end = (1..=(CORNER / 0.1) as u32).map(|k| k as f32 * 0.1).find(|d| ph.ray(at + along * *d + Vec3::Y * OVER, -normal, GAP + 0.7).is_none())?;
    let out = along * (end + RADIUS);
    let free = ph.sphere_cast(at + Vec3::Y * 0.9, along, RADIUS * 0.8, end + RADIUS).is_none();
    let floor = ph.ray(at + out + Vec3::Y * 0.5, Vec3::NEG_Y, 0.9).is_some();
    (free && floor).then_some(end)
}

impl Player {
    /// In cover, with nothing of her showing.
    pub fn tucked(&self) -> bool {
        self.state == MoveState::Cover && self.cover.is_some_and(|k| k.peek < 0.5)
    }
    /// What comes from beyond the wall does not reach her. Blows do: whoever is that close has come around it.
    pub fn shielded(&self, from: Vec3) -> bool {
        let to = flat(from - self.pos).normalize_or_zero();
        self.tucked() && self.cover.is_some_and(|k| to.dot(-k.normal) > 0.2)
    }
    /// The wall is not in the way of her pistols.
    pub fn clear_to_fire(&self) -> bool {
        self.state != MoveState::Cover || self.cover.is_some_and(|k| k.peek >= 1.0)
    }
    /// Towards the end of the wall around which she looks; `None` if she looks over it.
    pub fn cover_side(&self) -> Option<Vec3> {
        self.cover.filter(|k| self.state == MoveState::Cover && !k.low).map(|k| k.along() * k.side)
    }

    /// Something to hide behind where she is heading.
    pub(super) fn find_cover(&self, ph: &Physics, wish: Vec3) -> Option<Cover> {
        let ahead = if wish.length() > 0.3 { wish.normalize() } else { yaw_dir(self.yaw) };
        let (_, normal) = [0.0, 0.6, -0.6, 1.2, -1.2].iter()
            .filter_map(|&a| wall(ph, self.pos, KNEE, Quat::from_rotation_y(a) * ahead, REACH_COVER))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        // The same wall, met squarely.
        let (gap, normal) = wall(ph, self.pos, KNEE, -normal, REACH_COVER)?;
        let along = right_of(-normal);
        // Near its end she still fits, a little further in.
        let slip = [0.0, 0.2, -0.2, 0.4, -0.4].into_iter().find(|s| {
            [-SHOULDER, SHOULDER].iter().all(|o| hides(ph, self.pos + along * (s + o), normal, gap + 0.25))
        })?;
        let low = ph.ray(self.pos + along * slip + Vec3::Y * OVER, -normal, gap + 0.7).is_none();
        let at = self.pos + along * slip - normal * (gap - GAP);
        ph.ray(at + Vec3::Y * 0.5, Vec3::NEG_Y, 0.9)?;
        let ends = [1.0, -1.0].map(|s| corner(ph, at, normal, s).unwrap_or(f32::MAX));
        if !low && ends == [f32::MAX; 2] {
            return None;
        }
        let side = if low { along.dot(ahead).signum() } else if ends[0] <= ends[1] { 1.0 } else { -1.0 };
        Some(Cover { normal, low, side, peek: 0.0, tuck: None, away: 0.0 })
    }

    /// Walked against something solid under fire: nobody has to press anything.
    pub(super) fn lean(&mut self, c: &Ctx) -> Option<Cover> {
        self.left_cover = (self.left_cover - c.dt).max(0.0);
        let calm = !self.hunted || c.aim.is_some() || self.left_cover > 0.0 || c.i.sprint.held || c.wish.length() < 0.5;
        let dir = c.wish.normalize_or_zero();
        let against = !calm && wall(c.ph, self.pos, KNEE, dir, GAP + 0.3).is_some_and(|(_, n)| dir.dot(-n) > 0.7);
        self.leaning = if against { self.leaning + c.dt } else { 0.0 };
        if self.leaning < LEAN { return None }
        self.find_cover(c.ph, c.wish)
    }

    pub(super) fn take_cover(&mut self, c: &mut Ctx, k: Cover) {
        self.interact_buf = 0.0;
        self.agility.interrupt();
        self.cover = Some(k);
        self.crouching = k.low;
        self.set(MoveState::Cover);
        c.sfx(Sfx::LedgeGrab, self.chest());
        self.covered(c);
    }
    pub(super) fn leave_cover(&mut self, c: &Ctx) {
        self.cover = None;
        (self.left_cover, self.leaning) = (AGAIN, 0.0);
        self.interact_buf = 0.0;
        self.stand(c);
        if self.state == MoveState::Cover {
            self.set(MoveState::Ground)
        }
    }

    pub(super) fn covered(&mut self, c: &mut Ctx) {
        let Some(mut k) = self.cover else { return self.set(MoveState::Ground) };
        if self.jump_buf > 0.0 && self.stand(c) {
            return self.jump(c);
        }
        if self.dodge_buf > 0.0 && self.dodge_wait <= 0.0 {
            return self.start_dodge(c);
        }
        if self.try_technique(c) { return }
        let push = c.wish.length();
        if c.i.interact.pressed && self.t > 0.15 || c.i.sprint.pressed && push > 0.5 {
            return self.leave_cover(c);
        }
        match c.aim {
            Some(aim) => self.peek(c, &mut k, aim),
            None => self.hide(c, &mut k),
        }
        // Either may have given it up.
        if self.state != MoveState::Cover { return }
        self.cover = Some(k);
        let height = self.height();
        if !self.shift(c, flat(self.vel) * c.dt, height).grounded {
            self.leave_cover(c);
            self.leave_ground(c)
        }
    }

    /// Behind it: back where she was, then along the wall as far as it hides her.
    fn hide(&mut self, c: &mut Ctx, k: &mut Cover) {
        k.peek = (k.peek - c.dt / RISE).max(0.0);
        self.crouching = k.low;
        if let Some(home) = k.tuck {
            let d = flat(home - self.pos);
            if d.length() > 0.06 && k.away < 1.0 {
                // `away` is the patience for a way back that something blocks.
                k.away += c.dt;
                self.vel = d.normalize() * STEP_OUT.min(d.length() / c.dt);
                return self.face(c.dt, dir_yaw(d), 9.0);
            }
            (k.tuck, k.away, self.vel) = (None, 0.0, Vec3::ZERO);
        }
        // Columns are round: the wall turns with her.
        let Some((gap, normal)) = wall(c.ph, self.pos, KNEE, -k.normal, REACH_COVER) else { return self.leave_cover(c) };
        k.normal = normal;
        let along = k.along();
        let stick = c.wish.dot(along);
        let walks = stick.abs() > 0.35;
        if walks { k.side = stick.signum() }
        let shoulder = self.pos + along * k.side * (SHOULDER + ALONG * c.dt);
        let goes = walks && hides(c.ph, shoulder, normal, gap + 0.3);
        // Further along it may get higher or lower.
        k.low = c.ph.ray(self.pos + Vec3::Y * OVER, -normal, gap + 0.7).is_none();
        let (off, over) = (c.wish.dot(normal) > 0.55, walks && !goes && stick.abs() > 0.8);
        k.away = if off || over { k.away + c.dt } else { 0.0 };
        if off && k.away > LEAVE || over && k.away > LEAVE_END {
            return self.leave_cover(c);
        }
        let speed = if goes { along * stick * ALONG } else { Vec3::ZERO };
        self.vel = toward(flat(self.vel), speed, ACCEL * c.dt).reject_from(normal) - normal * ((gap - GAP) * 12.0).clamp(-2.0, 5.0);
        // Low she keeps a shoulder to it, and against a tall one her back.
        let rest = along * k.side * 0.8 + normal * if k.low { -0.35 } else { 0.62 };
        self.face(c.dt, dir_yaw(if goes { speed } else { rest }), 9.0);
    }

    /// Out to shoot: over a low one, around the end of a tall one.
    fn peek(&mut self, c: &mut Ctx, k: &mut Cover, aim: Vec3) {
        let to = flat(aim - self.pos).normalize_or(yaw_dir(self.yaw));
        self.face(c.dt, dir_yaw(to), 18.0);
        self.vel = Vec3::ZERO;
        // The stick still means what it means everywhere else: away from the wall she walks off, aiming.
        let out = k.tuck.is_some() && k.peek >= 1.0 && c.wish.dot(k.along() * k.side) > 0.6;
        k.away = if out || c.wish.dot(k.normal) > 0.55 { k.away + c.dt } else { 0.0 };
        if k.away > LEAVE { return self.leave_cover(c) }
        let behind = to.dot(-k.normal) < 0.0;
        if k.low || behind && k.tuck.is_none() {
            if self.stand(c) { k.peek = (k.peek + c.dt / RISE).min(1.0) }
            let stick = c.wish.dot(k.along());
            let step = k.along() * stick.signum();
            if k.low && stick.abs() > 0.35 && hides(c.ph, self.pos + step * (SHOULDER + CREEP * c.dt), k.normal, GAP + 0.35) {
                self.vel = k.along() * stick * CREEP;
            }
            return;
        }
        if k.tuck.is_none() {
            // Between two corners she takes the one on the side of what she aims at.
            let turn = to.dot(k.along());
            let first = if turn.abs() > 0.25 { turn.signum() } else { k.side };
            let side = [first, -first].into_iter().find_map(|s| Some((s, corner(c.ph, self.pos, k.normal, s)?)));
            let Some((side, _)) = side else { return self.leave_cover(c) };
            (k.side, k.tuck) = (side, Some(self.pos));
        }
        let home = k.tuck.unwrap_or(self.pos);
        let Some(end) = corner(c.ph, home, k.normal, k.side) else { return self.leave_cover(c) };
        let d = flat(home + k.along() * k.side * (end + RADIUS) - self.pos);
        self.vel = d.normalize_or_zero() * STEP_OUT.min(d.length() / c.dt);
        k.peek = (1.0 - (d.length() - 0.12).max(0.0) / (end + RADIUS)).clamp(0.0, 1.0);
    }
}
