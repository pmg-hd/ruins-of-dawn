//! A bot that plays the main route with the real player controller.
//! Slow and sensitive to the feel of the controls, so it only runs on demand: `cargo test bot -- --ignored --nocapture`.
use super::build::{Leg, Move};
use crate::{
    player::Player,
    types::*,
    world::{World, physics::Physics, puzzles::mover_pos},
};

const DT: f32 = 1.0 / 60.0;

struct Bot {
    w: World,
    ph: Physics,
    p: Player,
    frames: u32,
    log: Vec<String>,
}

fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.0)
}
fn press(on: bool) -> Btn {
    Btn { held: on, pressed: on, released: false }
}

impl Bot {
    fn new() -> Self {
        let mut ph = Physics::new();
        let mut w = World::from_level(super::build(), &mut ph);
        let last = w.checkpoints.len() as u32 - 1;
        w.restore(last, &mut ph);
        ph.step(DT);
        let c = w.checkpoints[0];
        Self { w, ph, p: Player::new(c.pos, c.yaw), frames: 0, log: vec![] }
    }

    /// One step looking towards `dir`. `mv` is relative to that view.
    fn step(&mut self, dir: Vec3, mv: Vec2, set: impl FnOnce(&mut Input)) {
        let mut i = Input { mv, ..Default::default() };
        set(&mut i);
        let mut ev = vec![];
        self.w.update(DT, &mut self.ph, self.p.pos, 0, &mut ev);
        self.ph.step(DT);
        self.p.update(DT, &i, dir_yaw(dir), None, &mut self.w, &mut self.ph, &mut ev);
        self.frames += 1;
        if self.p.state == MoveState::LedgeSlip {
            self.p.update(DT, &Input { interact: press(true), ..Default::default() }, dir_yaw(dir), None, &mut self.w, &mut self.ph, &mut ev);
        }
    }
    fn grounded(&self) -> bool {
        self.p.on_ground() && matches!(self.p.state, MoveState::Ground | MoveState::Land)
    }
    fn hanging(&self) -> bool {
        self.p.state == MoveState::LedgeHang
    }
    /// Distance from her hands to a point of a ledge.
    fn hands(&self, p: Vec3) -> f32 {
        (self.p.pos + Vec3::Y * 1.95 - p).length()
    }

    fn until(&mut self, max: u32, dir: impl Fn(&Self) -> Vec3, mv: Vec2, done: impl Fn(&Self) -> bool) -> bool {
        for _ in 0..max {
            if done(self) {
                return true;
            }
            self.step(dir(self), mv, |_| {});
        }
        done(self)
    }

    fn play(&mut self, leg: &Leg) -> bool {
        const FWD: Vec2 = vec2(0.0, 1.0);
        let to = leg.to;
        let ahead = move |b: &Self| flat(to - b.p.pos).normalize_or(Vec3::Z);
        match leg.how {
            Move::Walk => {
                let time = (flat(to - self.p.pos).length() / 5.2 * 60.0) as u32 + 90;
                self.until(time, ahead, FWD, |b| b.grounded() && flat(to - b.p.pos).length() < 0.3)
            }
            Move::Drop => {
                self.step(ahead(self), Vec2::ZERO, |i| i.crouch = press(true));
                self.until(90, ahead, Vec2::ZERO, Self::grounded)
            }
            Move::Jump => {
                self.wait_for_platform(to);
                self.step(ahead(self), FWD, |i| i.jump = press(true));
                for _ in 0..70 {
                    let close = flat(to - self.p.pos).length() < 0.3;
                    self.step(ahead(self), if close { Vec2::ZERO } else { FWD }, |i| i.jump.held = true);
                    if self.grounded() {
                        break;
                    }
                }
                self.grounded() && (self.p.pos.y - to.y).abs() < 0.4
            }
            Move::Grab => {
                let wall = self.wall_at(to);
                self.step(wall, FWD, |i| i.jump = press(true));
                for _ in 0..70 {
                    self.step(wall, FWD, |i| i.jump.held = true);
                    if self.hanging() {
                        break;
                    }
                }
                self.settle() && self.hands(to) < 1.2
            }
            Move::Shimmy => {
                let wall = self.wall_at(to);
                let along = (to - self.p.pos).with_y(0.0).dot(wall.cross(Vec3::Y));
                let mv = vec2(along.signum(), 0.0);
                self.until(600, |_| wall, mv, |b| flat(to - b.p.pos).dot(wall.cross(Vec3::Y)).abs() < 0.12 || b.p.state == MoveState::Dead);
                self.settle() && self.hands(to) < 0.8
            }
            Move::Hop => {
                let wall = self.wall_at(to);
                let side = flat(to - self.p.pos).dot(wall.cross(Vec3::Y));
                let mv = if side.abs() > 0.6 { vec2(side.signum(), if to.y > leg.from.y + 0.3 { 0.6 } else { 0.0 }) } else { FWD };
                self.step(wall, mv, |i| i.jump = press(true));
                self.until(90, |_| wall, mv, |b| b.hanging() && b.hands(to) < 1.3);
                self.settle() && (self.p.pos.y + 1.95 - to.y).abs() < 0.2
            }
            Move::Mantle => {
                let wall = ahead(self);
                self.until(150, |_| wall, FWD, Self::grounded) && (self.p.pos.y - to.y).abs() < 0.2
            }
            Move::Vines => {
                self.until(60, ahead, FWD, |b| b.p.state == MoveState::WallClimb);
                if self.p.state != MoveState::WallClimb {
                    self.step(ahead(self), FWD, |i| i.jump = press(true));
                }
                self.until(600, |_| -Vec3::Z * -1.0, FWD, |b| b.grounded() && (b.p.pos.y - to.y).abs() < 0.3)
            }
            Move::Swing if self.w.grapples.iter().any(|g| g.pos == to) => {
                self.step(ahead(self), FWD, |i| i.jump = press(true));
                (0..14).for_each(|_| self.step(ahead(self), FWD, |i| i.jump.held = true));
                self.step(ahead(self), FWD, |i| i.grapple = press(true));
                self.until(10, ahead, FWD, |b| b.p.state == MoveState::GrappleSwing)
            }
            Move::Swing => {
                let dir = flat(to - leg.from).normalize();
                for _ in 0..900 {
                    let v = flat(self.p.vel).dot(dir);
                    let left = flat(to - self.p.pos).dot(dir);
                    if v > 3.0 && left < 4.2 && self.p.vel.y > 0.5 {
                        break;
                    }
                    self.step(dir, vec2(0.0, if v >= 0.0 { 1.0 } else { -1.0 }), |_| {});
                }
                self.step(dir, FWD, |i| i.jump = press(true));
                self.until(120, ahead, FWD, Self::grounded) && (self.p.pos.y - to.y).abs() < 0.3
            }
            Move::Pole => {
                let landing = !self.w.poles.iter().any(|p| ((p.a + p.b) * 0.5 - to).length() < 3.0 && (p.a.y - to.y).abs() < 0.1);
                let dir = flat(to - self.p.pos).normalize_or(Vec3::Z);
                let first = self.grounded();
                self.step(dir, FWD, |i| i.jump = press(true));
                if first {
                    return self.until(90, |_| dir, FWD, |b| b.p.state == MoveState::PoleSwing);
                }
                self.until(150, |_| dir, FWD, |b| b.p.state != MoveState::PoleSwing);
                if landing {
                    self.until(120, ahead, FWD, Self::grounded) && (self.p.pos.y - to.y).abs() < 0.4
                } else {
                    self.until(120, |_| dir, FWD, |b| b.p.state == MoveState::PoleSwing)
                }
            }
            Move::Ride => self.ride(to),
        }
    }

    /// Direction from her to the wall that carries the ledge at `p`.
    fn wall_at(&self, p: Vec3) -> Vec3 {
        let on = |l: &&crate::world::Ledge| (p - l.a).dot((l.b - l.a).normalize()) > -0.1 && (p - l.b).dot((l.a - l.b).normalize()) > -0.1 && (l.a.y - p.y).abs() < 0.05;
        let gap = |l: &crate::world::Ledge| (p - l.a).dot(l.normal).abs();
        self.w.ledges.iter().filter(on).min_by(|a, b| gap(a).total_cmp(&gap(b))).map_or(Vec3::Z, |l| -l.normal)
    }
    /// Waits until she is firmly hanging.
    fn settle(&mut self) -> bool {
        let dir = yaw_dir(self.p.yaw);
        for _ in 0..40 {
            self.step(dir, Vec2::ZERO, |_| {});
        }
        self.hanging()
    }
    /// If a moving slab carries the target, waits until it is in front.
    fn wait_for_platform(&mut self, to: Vec3) {
        for _ in 0..1200 {
            let lane = |m: &&super::build::Mover| (to.z - m.a.z).abs() < 1.7 && (m.a.x - m.b.x).abs() > 1.0;
            let Some(m) = self.w.level.movers.iter().find(lane) else { return };
            let soon = mover_pos(m, self.w.state.time + 0.4);
            if (soon.x - self.p.pos.x).abs() < 0.9 {
                return;
            }
            self.step(Vec3::Z, Vec2::ZERO, |_| {});
        }
    }
    /// Walks to the far edge of a moving slab, or waits for a lift to arrive.
    fn ride(&mut self, to: Vec3) -> bool {
        if to.y > self.p.pos.y + 2.0 {
            // Step on when the lift is down, then wait.
            for _ in 0..900 {
                let y = self.w.level.movers.iter().map(|m| mover_pos(m, self.w.state.time)).find(|p| p.y > 32.0).map_or(0.0, |p| p.y + 0.22);
                if (y - self.p.pos.y).abs() < 0.05 {
                    break;
                }
                self.step(Vec3::X, Vec2::ZERO, |_| {});
            }
            self.until(60, move |b| flat(to - b.p.pos).normalize_or(Vec3::X), vec2(0.0, 1.0), |b| (b.p.pos.x - to.x).abs() < 0.4);
            return self.until(900, |_| Vec3::X, Vec2::ZERO, |b| (b.p.pos.y - to.y).abs() < 0.05);
        }
        self.until(60, |_| Vec3::Z, vec2(0.0, 1.0), |b| b.p.pos.z > to.z - 0.15);
        self.grounded()
    }
}

#[test]
#[ignore = "slow, depends on the feel of the controls"]
fn bot_plays_the_main_route() {
    let mut b = Bot::new();
    let route = b.w.level.route.clone();
    let mut failures = vec![];
    for (k, leg) in route.iter().enumerate() {
        let start = b.frames;
        let ok = b.play(leg);
        let state = b.p.state;
        println!("{k:3} {:?} -> {:.1} {} in {:.1} s: {:?} at {:.2}", leg.how, leg.to, if ok { "ok" } else { "FAILED" }, (b.frames - start) as f32 * DT, state, b.p.pos);
        if ok {
            continue;
        }
        failures.push(k);
        // Carry on from the next place where she stands on her feet.
        let Some(next) = route[k..].iter().find(|l| matches!(l.how, Move::Walk)) else { break };
        b.p.respawn(next.from, 0.0);
        b.log.push(format!("{leg:?}"));
        if !std::ptr::eq(next, leg) {
            // Skip the legs in between.
            let to = next.from;
            println!("    respawned at {to}");
        }
    }
    println!("{:.0} s of pure movement, {} of {} legs failed: {failures:?}", b.frames as f32 * DT, failures.len(), route.len());
    assert!(failures.is_empty());
}
