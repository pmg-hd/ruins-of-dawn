//! Orbit camera with collision, framing hints, lock-on and shake.
//!
//! `yaw` and `pitch` are the only authority on direction: hints, lock-on and auto-align turn them, so the stick always matches
//! what is on screen. Distance, field of view and shoulder offset are separate values eased towards the framing of each situation.
use crate::{
    player::{HEIGHT, Player},
    types::*,
    world::{CameraHint, World, physics::Physics},
};
use std::f32::consts::{PI, TAU};

/// Kept free around the eye; larger than the corner of the near plane.
const EYE_RADIUS: f32 = 0.22;
const MIN_DIST: f32 = 0.35;
const PITCH: (f32, f32) = (-1.25, 0.95);
/// Resting pitch: slightly from above.
const REST_PITCH: f32 = -0.17;
const BASE_FOV: f32 = 0.9;
/// Height of the point she orbits around, above the feet.
const PIVOT: f32 = 1.42;
/// How far the view rises when it is pressed against her back.
const OVER_HEAD: f32 = 0.62;
/// Closer than this she does not fit in the picture.
const TIGHT: f32 = 1.8;
/// Seconds without looking around before the camera helps.
const PATIENCE: f32 = 0.9;
/// Fastest turn behind a run, in rad/s. The stick is relative to the view, so running sideways draws
/// a circle: at this rate its radius is 8 m.
const TURN: f32 = 0.65;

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
    /// Distance allowed by the walls, eased only outwards.
    room: f32,
    fov: f32,
    shoulder: f32,
    height: f32,
    still: f32,
    trauma: f32,
    kick: f32,
    time: f32,
    last: MoveState,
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
            room: 4.2,
            fov: BASE_FOV,
            shoulder: 0.0,
            height: PIVOT,
            still: 10.0,
            trauma: 0.0,
            kick: 0.0,
            time: 0.0,
            last: MoveState::Ground,
        }
    }
    /// Cut behind the player, without easing.
    pub fn snap(&mut self, pos: Vec3, yaw: f32) {
        *self = Self { sensitivity: self.sensitivity, invert_y: self.invert_y, ..Self::new(yaw) };
        self.cam.target = pos + Vec3::Y * PIVOT;
        self.cam.eye = self.cam.target - view(yaw, self.pitch) * self.dist;
    }
    /// Adds trauma, 0..1; the visible shake grows with its square.
    pub fn shake(&mut self, amount: f32) {
        if amount.is_finite() {
            self.trauma = (self.trauma + amount.max(0.0)).min(1.0)
        }
    }

    pub fn update(&mut self, dt: f32, i: &Input, player: &Player, lock: Option<Vec3>, w: &World, ph: &Physics) {
        let dt = dt.clamp(0.0, 0.1);
        self.time += dt;
        let body = player.body();
        if !body.is_finite() {
            return;
        }
        self.look(dt, i, lock.is_some());
        let f = self.framing(player, lock.filter(|l| l.is_finite()), w);
        self.steer(dt, &f);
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
        self.place(dt, body, ph);
        if self.still > 0.3 && lock.is_none() && player.anim.aim.is_none() {
            self.slip_past(dt, body, ph)
        }
        self.trauma = (self.trauma - dt * 1.4).max(0.0);
        if !(self.cam.eye.is_finite() && self.cam.target.is_finite() && self.yaw.is_finite() && self.pitch.is_finite()) {
            self.snap(body, player.yaw)
        }
    }

    fn look(&mut self, dt: f32, i: &Input, locked: bool) {
        let l = if i.look.is_finite() { i.look } else { Vec2::ZERO };
        self.still = if l.length() > 1e-4 { 0.0 } else { self.still + dt };
        // While locked on, the target owns the framing; looking around only nudges it.
        let l = if locked { l * 0.25 } else { l };
        self.yaw = wrap(self.yaw - l.x);
        self.pitch = (self.pitch + if self.invert_y { -l.y } else { l.y }).clamp(PITCH.0, PITCH.1);
    }

    fn framing(&self, p: &Player, lock: Option<Vec3>, w: &World) -> Framing {
        use MoveState::*;
        let speed = flat(p.vel).length();
        let run = ((p.anim.speed - 3.0) / 2.2).clamp(0.0, 1.0);
        let mut f = Framing {
            dist: 4.0 + 0.35 * run,
            fov: BASE_FOV + 0.06 * run,
            shoulder: 0.0,
            height: if p.crouching { 1.0 } else { PIVOT },
            yaw: None,
            pitch: None,
        };
        let relaxed = self.still > PATIENCE;
        match p.state {
            GrappleSwing | PoleSwing => {
                (f.dist, f.fov) = (6.4, BASE_FOV + 0.12);
                if relaxed && speed > 3.0 && p.state == GrappleSwing {
                    f.yaw = Some(self.behind(p.vel, 0.9))
                }
            }
            LedgeHang | LedgeShimmy | LedgeSlip | WallClimb | LedgeClimb => {
                f.dist = 4.6;
                if relaxed {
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
            // Running towards the camera is left alone, or it would spin around.
            _ if relaxed && speed > 1.5 => {
                f.yaw = Some(self.behind(p.vel, TURN));
                if p.on_ground() {
                    f.pitch = Some((REST_PITCH, 0.35))
                }
            }
            _ => {}
        }
        // From below the bar, so the one she leaves behind never crosses the picture in front of her.
        if p.state == PoleSwing && relaxed {
            f.pitch = Some((0.14, 0.9))
        }
        if p.state == Fall && p.vel.y < -9.0 {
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
        if let Some(t) = lock {
            self.frame_target(&mut f, p, t)
        } else if p.anim.aim.is_some() {
            (f.dist, f.fov, f.shoulder, f.height, f.yaw, f.pitch) = (2.1, 0.74, 0.55, 1.5, None, None)
        }
        f
    }
    /// Turns behind the direction of travel, more slowly the more it opposes the view.
    fn behind(&self, vel: Vec3, rate: f32) -> (f32, f32) {
        let yaw = dir_yaw(vel);
        let away = wrap(yaw - self.yaw).abs();
        (yaw, if away > 2.6 { 0.0 } else { rate * (away.sin() * 1.4).clamp(0.0, 1.0) })
    }
    /// Player in the lower left, target near the centre, further back the further apart they are.
    fn frame_target(&self, f: &mut Framing, p: &Player, t: Vec3) {
        let d = t - (p.body() + Vec3::Y * PIVOT);
        let far = flat(d).length();
        f.dist = 3.8 + (far * 0.13).min(2.4);
        f.fov = BASE_FOV - 0.02;
        f.shoulder = 0.5;
        if far > 0.6 {
            f.yaw = Some((dir_yaw(d), 5.0))
        }
        f.pitch = Some(((d.y.atan2(far.max(0.6)) * 0.55 - 0.13).clamp(-0.8, 0.45), 3.0));
    }

    fn steer(&mut self, dt: f32, f: &Framing) {
        // Proportional near the goal and limited far from it: starts and stops softly.
        let part = |gap: f32, rate: f32| (gap * 3.2).clamp(-rate, rate) * dt;
        if let Some((yaw, rate)) = f.yaw {
            self.yaw = wrap(self.yaw + part(wrap(yaw - self.yaw), rate))
        }
        if let Some((pitch, rate)) = f.pitch {
            self.pitch = (self.pitch + part(pitch - self.pitch, rate)).clamp(PITCH.0, PITCH.1)
        }
    }

    fn follow(&mut self, dt: f32, p: &Player, body: Vec3) {
        let mut focus = self.focus.filter(|f| f.distance(body) < 7.0).unwrap_or(body);
        let gap = body - focus;
        // Small jumps barely move the horizon; long falls are followed closely.
        let calm = if p.on_ground() { 0.11 } else { 0.2 / (1.0 + (gap.y.abs() * 1.6).powi(2)) };
        focus += flat(gap) * ease(dt, 0.055) + Vec3::Y * gap.y * ease(dt, calm.max(0.03));
        // Limits how far behind it can be at any speed.
        let late = flat(body - focus);
        focus += late - late.clamp_length_max(0.6);
        focus.y = focus.y.clamp(body.y - 1.1, body.y + 1.1);
        self.focus = Some(focus);
        let want = if p.anim.aim.is_some() { Vec3::ZERO } else { (flat(p.vel) * 0.13).clamp_length_max(0.9) };
        self.ahead += (want - self.ahead) * ease(dt, 0.45);
    }

    fn place(&mut self, dt: f32, body: Vec3, ph: &Physics) {
        let d = view(self.yaw, self.pitch);
        let right = flat(d).normalize_or(Vec3::Z).cross(Vec3::Y);
        // The capsule axis is always free; anything added to it is checked, so the pivot never enters a wall.
        let body = if self.last == MoveState::Dead { self.focus.unwrap_or(body) } else { body };
        let safe = body + Vec3::Y * self.height.min(HEIGHT - 0.1);
        let wish = self.focus.unwrap_or(body) + Vec3::Y * self.height + right * self.shoulder + self.ahead;
        let pivot = safe + (wish - safe).normalize_or_zero() * reach(ph, safe, wish - safe, wish.distance(safe));
        let free = reach(ph, pivot, -d, self.dist);
        // Whiskers see a wall before the camera meets it, so it comes closer gradually instead of popping.
        let near = [(-0.5, 0.45), (-0.25, 0.75), (0.25, 0.75), (0.5, 0.45)].into_iter().fold(free, |best, (a, weight)| {
            let hit = reach(ph, pivot, -view(self.yaw + a, self.pitch), self.dist);
            best.min(free + (hit - free) * weight * 0.5)
        });
        let goal = near.clamp(MIN_DIST, self.dist.max(MIN_DIST));
        self.room += (goal - self.room)
            * ease(
                dt,
                if goal < self.room {
                    0.09
                } else if self.room < TIGHT {
                    0.12
                } else {
                    0.4
                },
            );
        self.room = self.room.max(MIN_DIST).min(free);
        // With no room at all it looks over her head, never from inside it.
        let up = OVER_HEAD * (1.0 - self.room / 1.1).clamp(0.0, 1.0).sqrt();
        let pivot = if up > 0.01 { pivot + Vec3::Y * reach(ph, pivot, Vec3::Y, up) } else { pivot };
        let back = if up > 0.01 { self.room.min(reach(ph, pivot, -d, self.room)) } else { self.room };
        let s = self.trauma * self.trauma;
        let wave = |f: f32, p: f32| (self.time * f + p).sin() * 0.6 + (self.time * f * 1.7 + p * 2.3).sin() * 0.4;
        let shake = (right * wave(37.0, 0.0) + Vec3::Y * wave(43.0, 1.3)) * s;
        self.cam.eye = pivot - d * back + shake * 0.07;
        self.cam.target = pivot + d * 2.0 - shake * 0.16;
        self.cam.fov_y = (self.fov + self.kick * 0.13).clamp(0.4, 1.5);
    }

    /// A column right behind her would push the camera into her back: swings around it, to the side with more room.
    fn slip_past(&mut self, dt: f32, body: Vec3, ph: &Physics) {
        let head = body + Vec3::Y * self.height.min(HEIGHT - 0.1);
        let room = |a: f32| reach(ph, head, -view(self.yaw + a, self.pitch), self.dist);
        let free = room(0.0);
        if free > TIGHT {
            // A pillar coming in from one side: moves away before it arrives. Open space beyond it tells it from a wall.
            let push = |side: f32| {
                let near = room(0.3 * side).min(room(0.6 * side));
                if near < TIGHT && room(1.8 * side) > 2.5 { 1.0 - near / TIGHT } else { 0.0 }
            };
            self.yaw = wrap(self.yaw + (push(-1.0) - push(1.0)) * 3.0 * dt);
            return;
        }
        // The nearest angle with a decent view wins, not the most open one far away.
        let score = |a: f32| room(a).min(3.0) - a.abs();
        let Some(best) = [0.4, -0.4, 0.8, -0.8, 1.2, -1.2].into_iter().max_by(|a, b| score(*a).total_cmp(&score(*b))) else { return };
        if score(best) > free + 0.3 {
            self.yaw = wrap(self.yaw + best.signum() * 3.5 * (1.0 - free / TIGHT).sqrt() * dt)
        }
    }
}

/// Free distance along `dir` for the eye, up to `max`. Falls back to thinner probes when it starts next to a wall.
fn reach(ph: &Physics, from: Vec3, dir: Vec3, max: f32) -> f32 {
    if max < 1e-3 {
        return 0.0;
    }
    for r in [EYE_RADIUS, 0.1] {
        match ph.sphere_cast(from, dir, r, max) {
            None => return max,
            Some(h) if h.t > 1e-3 => return h.t,
            _ => {}
        }
    }
    ph.ray(from, dir, max).map_or(max, |h| (h.t - 0.1).max(0.0))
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
        for k in 0..3000 {
            let t = k as f32 * DT;
            r.step(vec2((t * 0.7).sin(), (t * 0.43).cos()), vec2(0.03 * (t * 0.9).sin(), 0.012 * (t * 1.7).cos()), None);
            assert!(r.eye_is_free(), "inside a wall at {k}: eye {} player {}", r.c.cam.eye, r.p.pos);
        }
    }
    #[test]
    fn a_wall_behind_brings_it_closer_and_back_without_popping_out() {
        let mut r = Rig::new(&[(vec3(-9.0, 0.0, -2.5), vec3(9.0, 5.0, -2.0))]);
        for _ in 0..120 {
            r.step(Vec2::ZERO, Vec2::ZERO, None)
        }
        assert!(r.c.cam.eye.z > -2.0 && r.c.cam.eye.z < -1.4);
        let mut room = r.c.room;
        for _ in 0..200 {
            r.step(Vec2::Y, Vec2::ZERO, None);
            assert!(r.c.room - room < 0.2, "popped out by {}", r.c.room - room);
            room = r.c.room
        }
        assert!(room > 3.9);
    }
    #[test]
    fn lock_frames_both() {
        let mut r = Rig::new(&[]);
        let t = vec3(6.0, 1.2, -5.0);
        for _ in 0..150 {
            r.step(Vec2::ZERO, Vec2::ZERO, Some(t))
        }
        let c = r.c.cam;
        for p in [t, r.p.chest(), r.p.pos] {
            let q = crate::game::project(&c, 16.0 / 9.0, p).unwrap();
            assert!((40.0..1240.0).contains(&q.x) && (20.0..715.0).contains(&q.y), "{p} at {q}");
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
