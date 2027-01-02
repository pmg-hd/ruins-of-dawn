//! A bot that plays the main route with the real player controller.
//! It depends on the feel of the controls, so it only runs on demand: `cargo test bot -- --ignored --nocapture`.
use super::build::{Flag, Leg, Move};
use crate::{
    chapter::Chapter,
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
    secrets: usize,
}

fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.0)
}
fn press(on: bool) -> Btn {
    Btn { held: on, pressed: on, released: false }
}

impl Bot {
    /// At the start of a level, with everything still to do.
    fn in_chapter(chapter: Chapter) -> Self {
        let mut ph = Physics::new();
        let mut w = World::from_level(super::build(chapter), &mut ph);
        w.restore(0, &mut ph);
        ph.step(DT);
        let c = w.checkpoints[0];
        Self { w, ph, p: Player::new(c.pos, c.yaw), frames: 0, secrets: 0 }
    }
    fn new() -> Self {
        let mut ph = Physics::new();
        let mut w = World::from_level(super::build(Default::default()), &mut ph);
        let last = w.checkpoints.len() as u32 - 1;
        w.restore(last, &mut ph);
        ph.step(DT);
        let c = w.checkpoints[0];
        Self { w, ph, p: Player::new(c.pos, c.yaw), frames: 0, secrets: 0 }
    }

    /// One step looking towards `dir`. `mv` is relative to that view.
    fn step(&mut self, dir: Vec3, mv: Vec2, set: impl FnOnce(&mut Input)) {
        let mut i = Input { mv, ..Default::default() };
        set(&mut i);
        let mut ev = vec![];
        self.w.update(DT, &mut self.ph, self.p.pos, 0, &mut ev);
        self.secrets += ev.iter().filter(|e| matches!(e, Event::Pickup(Pickup::Secret))).count();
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
            self.step(dir(self), mv, |i| i.jump.held = true);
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
                if self.grounded() {
                    // Off an edge: forward until she lands lower down.
                    return self.until(120, ahead, FWD, |b| b.grounded() && (b.p.pos.y - to.y).abs() < 0.2);
                }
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
                self.until(600, |_| wall, mv, |b| flat(to - b.p.pos).dot(wall.cross(Vec3::Y)).abs() < 0.26 || b.p.state == MoveState::Dead);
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
                let wall = ahead(self);
                self.until(60, |_| wall, FWD, |b| b.p.state == MoveState::WallClimb);
                if self.p.state != MoveState::WallClimb {
                    self.step(wall, FWD, |i| i.jump = press(true));
                }
                self.until(600, move |_| wall, FWD, |b| b.grounded() && (b.p.pos.y - to.y).abs() < 0.3)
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
        let on = |l: &&crate::world::Ledge| {
            (p - l.a).dot((l.b - l.a).normalize()) > -0.1 && (p - l.b).dot((l.a - l.b).normalize()) > -0.1 && (l.a.y - p.y).abs() < 0.05
        };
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
            let near = |ahead: f32| (mover_pos(m, self.w.state.time + ahead).x - self.p.pos.x).abs() < 1.0;
            if near(0.0) && near(0.9) {
                return;
            }
            self.step(Vec3::Z, Vec2::ZERO, |_| {});
        }
    }
    /// Gets on the slab that passes between here and `to`, waits for it to stop by `to` and walks there.
    fn ride(&mut self, to: Vec3) -> bool {
        let from = self.p.pos;
        let gap = |p: Vec3, q: Vec3| flat(p - q).abs().max_element();
        let near = |m: &super::build::Mover, p: Vec3| gap(m.a, p).min(gap(m.b, p));
        let score = |m: &super::build::Mover| near(m, from) + near(m, to) + (m.a.z - from.z).abs();
        let Some(m) = self.w.level.movers.iter().min_by(|a, b| score(a).total_cmp(&score(b))).copied() else { return false };
        let later = move |b: &Self, secs: f32| mover_pos(&m, b.w.state.time + secs) + Vec3::Y * 0.22;
        let slab = move |b: &Self| later(b, 0.0);
        let stop = if gap(m.a, to) + (m.a.y - to.y).abs() < gap(m.b, to) + (m.b.y - to.y).abs() { m.a } else { m.b } + Vec3::Y * 0.22;
        let aboard = move |b: &Self| gap(slab(b), b.p.pos) < 1.0 && (slab(b).y - b.p.pos.y).abs() < 0.1;
        self.until(
            1500,
            |_| Vec3::Z,
            Vec2::ZERO,
            |b| aboard(b) || [0.0, 0.8].iter().all(|t| gap(later(b, *t), from) < 3.0 && (later(b, *t).y - from.y).abs() < 0.1),
        );
        self.until(90, |b| flat(slab(b) - b.p.pos).normalize_or(Vec3::Z), vec2(0.0, 1.0), aboard);
        self.until(1500, |_| Vec3::Z, Vec2::ZERO, |b| slab(b).distance(stop) < 0.05);
        self.until(90, |b| flat(to - b.p.pos).normalize_or(Vec3::Z), vec2(0.0, 1.0), |b| flat(to - b.p.pos).length() < 0.3) && self.grounded()
    }
}

/// What solving the block puzzle takes, using nothing but her controls.
impl Bot {
    fn at_checkpoint(id: u32) -> Self {
        let mut b = Self::new();
        b.w.restore(id, &mut b.ph);
        b.ph.step(DT);
        let c = b.w.checkpoints[id as usize];
        b.p.respawn(c.pos, c.yaw);
        b
    }
    fn walk(&mut self, x: f32, z: f32) {
        let ahead = move |b: &Self| flat(vec3(x, 0.0, z) - b.p.pos).normalize_or(Vec3::Z);
        let gap = move |b: &Self| flat(vec3(x, 0.0, z) - b.p.pos).length();
        self.until(900, ahead, vec2(0.0, 1.0), |b| gap(b) < 1.0);
        let there = self.until(200, ahead, vec2(0.0, 0.4), |b| gap(b) < 0.12);
        assert!(there, "cannot walk to {x} {z}: {:?} at {:.2}", self.p.state, self.p.pos);
    }
    fn wait(&mut self, frames: u32) {
        (0..frames).for_each(|_| self.step(Vec3::Z, Vec2::ZERO, |_| ()));
    }
    fn block(&self, id: usize) -> Vec3 {
        self.w.blocks[id].pos
    }
    /// Holds the face seen when looking along `dir` and moves the block `metres` that way, or towards her if negative.
    fn move_block(&mut self, id: usize, dir: Vec3, metres: f32) {
        let from = self.block(id);
        let hold = from - dir * (self.w.blocks[id].half.x + 0.55);
        self.walk(hold.x, hold.z);
        (0..12).for_each(|_| self.step(dir, vec2(0.0, 0.05), |_| ()));
        self.step(dir, Vec2::ZERO, |i| i.interact = press(true));
        assert_eq!(self.p.state, MoveState::Push, "cannot hold block {id} at {:.2} from {:.2}", self.block(id), self.p.pos);
        let done = self.until(1500, |_| dir, vec2(0.0, metres.signum()), |b| (b.block(id) - from).dot(dir) * metres.signum() >= metres.abs());
        assert!(done, "block {id} is stuck at {:.2}, {metres} m from {from:.2}", self.block(id));
        self.wait(10);
        self.step(dir, Vec2::ZERO, |i| i.interact = press(true));
        self.wait(20);
    }
    fn pull_lever(&mut self, dir: Vec3) {
        (0..8).for_each(|_| self.step(dir, vec2(0.0, 0.05), |_| ()));
        self.step(dir, Vec2::ZERO, |i| i.interact = press(true));
        assert_eq!(self.p.state, MoveState::Interact, "no lever within reach of {:.2}", self.p.pos);
        self.wait(90);
    }
}

#[test]
#[ignore = "depends on the feel of the controls"]
fn bot_solves_the_puzzle() {
    let mut b = Bot::at_checkpoint(Flag::PuzzleSolved.done_by() - 1);
    b.walk(0.0, 252.0);
    // The first block becomes a step under the balcony.
    b.walk(1.4, 256.6);
    b.move_block(0, -Vec3::X, 8.0);
    b.walk(-9.6, 253.8);
    b.move_block(0, Vec3::Z, 3.4);
    // Up to the balcony, for the lever that opens the alcove.
    b.walk(-8.2, 260.0);
    let up = |b: &Bot, y: f32| b.grounded() && b.p.pos.y > y;
    let (floor, west) = (b.p.pos.y, |_: &Bot| -Vec3::X);
    b.step(-Vec3::X, vec2(0.0, 0.5), |i| i.jump = press(true));
    b.until(90, west, vec2(0.0, 0.5), |b| b.p.pos.x < b.block(0).x + 0.4);
    assert!(b.until(60, west, Vec2::ZERO, |b| up(b, floor + 0.9)), "cannot climb the block: {:?} at {:.2}", b.p.state, b.p.pos);
    b.wait(20);
    b.step(-Vec3::X, vec2(0.0, 1.0), |i| i.jump = press(true));
    assert!(b.until(90, west, vec2(0.0, 0.4), Bot::hanging), "cannot reach the balcony: {:?} at {:.2}", b.p.state, b.p.pos);
    b.wait(20);
    assert!(b.until(150, west, vec2(0.0, 1.0), |b| up(b, floor + 4.0)), "cannot get onto the balcony: {:?} at {:.2}", b.p.state, b.p.pos);
    b.walk(-12.0, 260.0);
    b.pull_lever(-Vec3::X);
    assert!(b.w.state.has(Flag::AlcoveOpen));
    // Down beside the block and across to the alcove.
    b.walk(-11.0, 258.0);
    assert!(b.until(120, |_| Vec3::X, vec2(0.0, 1.0), |b| b.grounded() && b.p.pos.y < floor + 0.1), "cannot get down: {:.2}", b.p.pos);
    b.walk(0.0, 257.0);
    let side = b.block(1);
    b.walk(12.0, side.z);
    b.move_block(1, Vec3::X, 8.2 - side.x);
    let plates = [0, 1].map(|k| b.w.level.plates[k].pos);
    b.walk(6.4, 254.4);
    b.walk(8.2, 254.2);
    let far = plates[1].z - b.block(1).z;
    b.move_block(1, Vec3::Z, far);
    // The first block has to come back out from under the balcony.
    b.walk(0.0, 258.0);
    b.walk(-7.4, 260.0);
    b.move_block(0, -Vec3::X, b.block(0).x - plates[0].x);
    b.walk(-6.6, 257.6);
    b.walk(plates[0].x, 257.6);
    let far = plates[0].z - b.block(0).z;
    b.move_block(0, Vec3::Z, far);
    b.wait(60);
    assert!(b.w.state.has(Flag::PlatesHeld), "blocks at {:.2} and {:.2}", b.block(0), b.block(1));
    b.walk(0.0, 262.0);
    b.walk(0.0, 270.2);
    b.pull_lever(Vec3::Z);
    assert!(b.w.state.has(Flag::PuzzleSolved));
    b.wait(200);
    b.walk(2.0, 271.4);
    b.walk(0.6, 273.4);
    b.walk(0.0, 280.0);
    println!("puzzle solved in {:.0} s without thinking", b.frames as f32 * DT);
}

#[test]
#[ignore = "depends on the feel of the controls"]
fn bot_plays_the_main_route() {
    let mut b = Bot::new();
    let route = b.w.level.route.clone();
    let mut failures = vec![];
    let mut resume = 0;
    for (k, leg) in route.iter().enumerate() {
        if k < resume {
            continue;
        }
        let start = b.frames;
        let ok = b.play(leg);
        let state = b.p.state;
        println!(
            "{k:3} {:?} -> {:.1} {} in {:.1} s: {:?} at {:.2}",
            leg.how,
            leg.to,
            if ok { "ok" } else { "FAILED" },
            (b.frames - start) as f32 * DT,
            state,
            b.p.pos
        );
        if ok {
            continue;
        }
        failures.push(k);
        // Carry on from the next place where she stands on her feet.
        let Some(next) = route[k..].iter().find(|l| matches!(l.how, Move::Walk)) else { break };
        println!("    carries on at {:.1}", next.from);
        b.p.respawn(next.from, 0.0);
        resume = k + route[k..].iter().position(|l| std::ptr::eq(l, next)).unwrap_or(0);
    }
    println!("{:.0} s of pure movement, {} of {} legs failed: {failures:?}", b.frames as f32 * DT, failures.len(), route.len());
    assert!(failures.is_empty());
}

#[test]
#[ignore = "depends on the feel of the controls"]
fn bot_finds_every_secret() {
    use Move::*;
    const T: f32 = 7.5;
    const Y: f32 = 19.2;
    let ring = vec3(8.4, Y + 7.7, 322.0);
    let ways: [(&str, Vec3, Vec<(Move, Vec3)>); 5] = [
        ("meadow", vec3(-3.0, 0.4, -9.0), vec![(Walk, vec3(-3.4, 0.4, -14.0)), (Walk, vec3(-9.0, 0.4, -13.5))]),
        (
            "terrace slab",
            vec3(12.0, 8.0, 63.6),
            vec![(Walk, vec3(16.6, T, 63.6)), (Jump, vec3(21.0, T, 63.6)), (Walk, vec3(20.6, T, 63.6)), (Jump, vec3(16.6, 8.0, 63.6))],
        ),
        ("facade", vec3(-13.0, 19.4, 192.8), vec![(Walk, vec3(-20.0, Y, 192.8)), (Walk, vec3(-20.0, Y, 198.4)), (Walk, vec3(-17.6, Y, 198.4))]),
        (
            "niche",
            vec3(-12.6, 23.7, 262.0),
            vec![
                (Walk, vec3(-12.8, 23.5, 263.6)),
                (Grab, vec3(-13.7, 25.9, 263.6)),
                (Shimmy, vec3(-13.7, 25.9, 270.5)),
                (Drop, vec3(-13.4, 23.8, 270.5)),
                (Walk, vec3(-12.4, 23.8, 272.4)),
            ],
        ),
        (
            "abyss",
            vec3(0.0, 19.4, 322.0),
            vec![
                (Walk, vec3(2.6, Y, 322.0)),
                (Swing, ring),
                (Swing, vec3(13.4, Y, 322.0)),
                (Walk, vec3(15.4, Y, 322.0)),
                (Walk, vec3(13.6, Y, 322.0)),
                (Swing, ring),
                (Swing, vec3(1.0, Y, 322.0)),
            ],
        ),
    ];
    let mut failures = vec![];
    for (name, start, legs) in ways {
        let mut b = Bot::new();
        b.p.respawn(start, 0.0);
        b.wait(20);
        for (how, to) in legs {
            let ok = b.play(&Leg { how, from: b.p.pos, to });
            println!("{name}: {how:?} -> {to:.1} {ok}: {:?} at {:.2}", b.p.state, b.p.pos);
            if !ok {
                failures.push(name);
                break;
            }
        }
        if b.secrets != 1 {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

/// The second level has to be solved and not just walked: every sun in the order of the route.
#[test]
#[ignore = "depends on the feel of the controls"]
fn bot_solves_the_court() {
    let mut b = Bot::in_chapter(Chapter::Court);
    let route = b.w.level.route.clone();
    let next = std::cell::Cell::new(0);
    let go = |b: &mut Bot, upto: Vec3| {
        while next.get() < route.len() {
            let leg = &route[next.get()];
            assert!(b.play(leg), "leg {} {:?} to {:.1} failed: {:?} at {:.2}", next.get(), leg.how, leg.to, b.p.state, b.p.pos);
            next.set(next.get() + 1);
            if leg.to.distance(upto) < 0.1 {
                return;
            }
        }
        panic!("no leg goes to {upto}");
    };
    let time = |b: &Bot, what: &str| println!("{what} after {:.0} s", b.frames as f32 * DT);
    go(&mut b, vec3(-18.5, 5.4, 3.0));
    b.walk(-18.5, 2.5);
    b.pull_lever(-Vec3::Z);
    assert!(b.w.state.has(Flag::ClockOpen));
    time(&b, "clock hall open");
    go(&mut b, vec3(21.8, 11.9, 27.4));
    b.walk(22.0, 27.4);
    b.pull_lever(Vec3::X);
    assert!(b.w.state.has(Flag::HighSun));
    time(&b, "sun on the wall");
    go(&mut b, vec3(15.6, 0.0, 38.4));

    // The block belongs on the plate.
    b.walk(6.0, 31.0);
    b.walk(1.4, 23.0);
    b.walk(-2.0, 20.6);
    let plate = b.w.level.plates[0].pos;
    let dx = b.block(0).x - plate.x;
    b.move_block(0, -Vec3::X, dx);
    b.walk(-11.0, 22.4);
    b.walk(-14.4, 22.0);
    let dz = b.block(0).z - plate.z;
    b.move_block(0, -Vec3::Z, dz);
    b.wait(60);
    assert!(b.w.state.has(Flag::TilesOpen), "block at {:.2}", b.block(0));
    time(&b, "tile hall open");
    b.walk(-11.0, 16.4);
    b.walk(-16.6, 14.9);
    b.walk(-18.0, 13.0);
    b.walk(-26.4, 13.0);
    let cross = |b: &mut Bot, way: &[(i32, i32)]| {
        for w in way.windows(2) {
            let (from, to) = (super::court::tile_at(w[0].0, w[0].1), super::court::tile_at(w[1].0, w[1].1));
            let how = if (w[0].0 - w[1].0).abs() > 1 { Move::Jump } else { Move::Walk };
            if how == Move::Jump {
                let edge = from + (to - from).normalize() * 0.6;
                b.play(&Leg { how: Move::Walk, from, to: edge });
            }
            assert!(b.play(&Leg { how, from, to }), "tile {:?} to {:?}: {:?} at {:.2}", w[0], w[1], b.p.state, b.p.pos);
        }
    };
    let way = [(-1, 2), (0, 2), (1, 2), (2, 2), (2, 1), (3, 1), (4, 1), (4, 2), (6, 2), (7, 2)];
    cross(&mut b, &way);
    b.walk(-46.4, 13.0);
    b.pull_lever(-Vec3::X);
    assert!(b.w.state.has(Flag::TilesSun));
    time(&b, "sun of the tiles");
    b.wait(300);
    b.walk(-43.2, 13.0);
    let back: Vec<_> = way.iter().rev().copied().collect();
    cross(&mut b, &back);
    b.walk(-18.0, 13.0);

    // Against the clock.
    b.walk(-16.6, 14.9);
    b.walk(-11.0, 15.4);
    b.walk(0.0, 16.0);
    b.walk(17.0, 17.6);
    b.walk(18.4, 14.6);
    b.walk(18.6, 13.0);
    b.walk(27.0, 13.0);
    b.walk(27.0, 18.8);
    b.pull_lever(Vec3::Z);
    let start = b.frames;
    b.walk(31.6, 14.0);
    let leg = |how, to: Vec3| Leg { how, from: to, to };
    assert!(b.play(&leg(Move::Walk, vec3(43.4, 0.0, 13.0))));
    assert!(b.play(&leg(Move::Jump, vec3(47.4, 0.0, 13.0))), "{:.2}", b.p.pos);
    assert!(b.play(&leg(Move::Walk, vec3(52.6, 0.0, 13.0))), "shut out at {:.2}", b.p.pos);
    println!("through the door {:.1} s after letting go of the lever", (b.frames - start) as f32 * DT);
    b.walk(57.6, 13.0);
    b.wait(60);
    b.walk(60.6, 13.0);
    b.pull_lever(Vec3::X);
    assert!(b.w.state.has(Flag::ClockSun));
    assert!(b.w.state.has(Flag::RootsOpen));
    time(&b, "sun of the clock");
    b.wait(300);
    b.walk(52.6, 13.0);
    b.walk(47.6, 13.0);
    assert!(b.play(&leg(Move::Jump, vec3(43.4, 0.0, 13.0))), "{:.2}", b.p.pos);
    for (x, z) in [(27.0, 13.0), (18.6, 13.0), (17.0, 17.6), (8.8, 19.6), (8.6, 24.0), (2.0, 24.0), (0.6, 34.0), (0.0, 39.0), (0.0, 49.0), (0.0, 66.0)] {
        b.walk(x, z);
    }
    next.set(route.iter().position(|l| l.to.distance(vec3(0.0, 0.0, 66.0)) < 0.1).unwrap() + 1);
    go(&mut b, vec3(0.0, 7.74, 76.4));
    b.step(Vec3::Z, Vec2::ZERO, |i| i.interact = press(true));
    b.wait(120);
    assert!(b.w.state.has(Flag::SeedTaken));
    time(&b, "the seed is hers");
    b.wait(120);

    // The gorge: first the high sluice, then the deep one.
    go(&mut b, vec3(14.0, 6.2, 127.0));
    b.pull_lever(Vec3::X);
    assert!(b.w.state.has(Flag::HighFlow));
    time(&b, "high sluice");
    b.wait(30);
    go(&mut b, vec3(21.6, 4.2, 105.6));
    b.pull_lever(-Vec3::X);
    assert!(b.w.state.has(Flag::DeepFlow) && b.w.state.has(Flag::Flow));
    time(&b, "deep sluice");
    b.wait(180);
    go(&mut b, vec3(0.0, 0.08, 186.9));
    b.step(Vec3::Z, Vec2::ZERO, |i| i.interact = press(true));
    b.wait(120);
    assert!(b.w.state.has(Flag::RelicTaken));
    time(&b, "the seed is planted");
    println!("{} secrets on the way", b.secrets);
}

/// The deep sluice first, starting with a failed jump. Swim below the
/// landing, get out behind it and reach the other sluice via the high gate.
#[test]
#[ignore = "replays the alternate crossing with the controller"]
fn bot_court_waterworks() {
    let mut b = Bot::in_chapter(Chapter::Court);
    b.p.pos = vec3(29.836, 0.0, 100.247);
    b.wait(94);
    assert_eq!(b.p.state, MoveState::Swim);
    for (x, z) in [(35.747, 100.21), (40.841, 100.21), (40.841, 106.162)] {
        let goal = vec3(x, 0., z);
        for _ in 0..380 {
            let d = flat(goal - b.p.pos);
            if d.length() < 0.19 { break; }
            b.step(d.normalize(), Vec2::Y, |i| i.slide = press(true));
        }
        assert!(flat(goal - b.p.pos).length() < 0.3 && b.p.pos.y < -2.7, "hatch at {:.2} {:?}", b.p.pos, b.p.state);
    }
    b.wait(140);
    let play = |b: &mut Bot, how: Move, to: Vec3| {
        let from = b.p.pos;
        assert!(b.play(&Leg { how, from, to }), "{how:?} from {from:.2} to {to:.2} failed: {:?} at {:.2}", b.p.state, b.p.pos);
    };
    play(&mut b, Move::Vines, vec3(40.843, 3.75, 103.51));
    b.walk(40.843, 102.29);
    b.walk(37.069, 102.29);
    b.walk(37., 105.6);
    for (x, y) in [(33.2, 6.35), (30., 6.5), (26.8, 6.65), (22.6, 4.2)] {
        play(&mut b, Move::Pole, vec3(x, y, 105.6));
    }
    b.walk(21.6, 105.6);
    assert!(!b.w.state.has(Flag::DeepFlow));
    b.pull_lever(-Vec3::X);
    assert!(b.w.state.has(Flag::DeepFlow) && !b.w.state.has(Flag::HighFlow));
    b.wait(170);
    b.walk(21.56, 102.764);
    play(&mut b, Move::Jump, vec3(21.56, 4.47, 99.379));
    b.walk(11.612, 99.);
    b.walk(11.612, 108.942);
    play(&mut b, Move::Jump, vec3(11.612, 4.86, 112.863));
    b.walk(11.612, 115.399);
    b.walk(-7.105, 115.399);
    b.walk(-7.105, 116.421);
    play(&mut b, Move::Jump, vec3(-7.105, 5.455, 120.044));
    b.walk(-7.105, 123.29);
    play(&mut b, Move::Jump, vec3(-7.105, 6.2, 126.107));
    b.walk(-6.9, 127.);
    play(&mut b, Move::Jump, vec3(-3.5, 6.2, 127.));
    b.walk(-0.8, 127.);
    play(&mut b, Move::Swing, vec3(5.05, 13.9, 127.));
    play(&mut b, Move::Swing, vec3(11.3, 6.2, 127.));
    b.walk(14., 127.);
    b.pull_lever(Vec3::X);
    assert!(b.w.state.has(Flag::Flow));
}

/// The optional garden keeps the two-block puzzle independently of the
/// expedition. The full game replay in game/voyage.rs covers the main route.
#[test]
#[ignore = "depends on the feel of the controls"]
fn bot_solves_the_port_garden() {
    let mut b = Bot::in_chapter(Chapter::Harbour);
    b.walk(-1.5, 7.5);
    b.walk(11., 7.5);
    b.walk(11., 19.55);
    assert!(b.play(&Leg { how: Move::Jump, from: b.p.pos, to: vec3(11., 0., 23.) }));
    b.walk(11., 38.);
    b.walk(16., 48.);
    b.walk(24., 53.);
    b.walk(28.8, 53.);
    b.walk(29.6, 50.0);
    b.move_block(0, Vec3::X, 6.8);
    b.walk(31.6, 50.4);
    b.move_block(1, Vec3::Z, 3.0);
    b.walk(29.4, 54.4);
    b.walk(29.0, 56.0);
    b.move_block(1, Vec3::X, 7.6);
    b.wait(200);
    assert!(b.w.state.has(Flag::GardenOpen), "blocks at {:.2} and {:.2}", b.block(0), b.block(1));
    b.walk(39., 53.);
    b.walk(44.2, 53.);
    b.pull_lever(Vec3::X);
    assert!(b.w.state.has(Flag::GardenChain) && !b.w.state.has(Flag::ArsenalOpen));
}

/// Whoever falls gets wet or full of sand, and is back where the crossing starts within seconds.
#[test]
fn every_pit_has_a_way_out() {
    let mut b = Bot::in_chapter(Chapter::Court);
    // From the sand of both pits to an edge: the tile hall, then the clock hall on either side.
    for (at, edge, z) in [(-30.0, -27.0, 7.0), (-38.0, -27.0, 19.0), (45.4, 44.0, 11.0), (45.4, 46.8, 15.0)] {
        b.p.pos = vec3(at, -2.2, z);
        b.wait(30);
        let (hp, out) = (b.p.hp, f32::signum(edge - at));
        assert!(b.grounded() && b.p.pos.y > -2.8, "no floor at {:.2}", b.p.pos);
        let near = vec3(edge - out * 0.7, -2.5, z);
        for (how, to) in [(Move::Walk, near), (Move::Grab, vec3(edge, 0.0, z)), (Move::Mantle, vec3(edge + out * 0.45, 0.0, z))] {
            let leg = Leg { how, from: b.p.pos, to };
            assert!(b.play(&leg), "{how:?} to {to}: {:?} at {:.2}", b.p.state, b.p.pos);
        }
        assert!(b.p.pos.y > -0.1 && b.p.hp >= hp);
    }

    // Same fall as before the reservoir was refilled, now with a
    // swim to the original west bank and a climb instead of a walk.
    let mut b = Bot::in_chapter(Chapter::Court);
    b.p.pos = vec3(28.6, -2.2, 95.4);
    let hp = b.p.hp;
    b.wait(95);
    assert_eq!(b.p.state, MoveState::Swim);
    b.walk(25.473, 94.197);
    b.walk(23.92, 95.4);
    let leg = Leg { how: Move::Vines, from: b.p.pos, to: vec3(23.042, 0.0, 95.385) };
    assert!(b.play(&leg) && b.grounded() && b.p.pos.y > -0.1 && b.p.hp >= hp, "bank: {:?} at {:.2}", b.p.state, b.p.pos);

    // The canals: up on every quay, both sides of them.
    let mut b = Bot::in_chapter(Chapter::Harbour);
    for (at, edge) in [
        ((5.0, -9.0), (2.0, -9.0)),
        ((5.0, 0.0), (8.0, 0.0)),
        ((5.0, 30.0), (8.0, 30.0)),
        ((10.0, 76.0), (10.0, 74.0)),
        ((23.0, 80.0), (23.0, 74.0)),
        ((-6.0, 150.0), (-6.0, 148.0)),
    ] {
        let [from, edge] = [at, edge].map(|(x, z)| vec3(x, 0.0, z));
        let out = (edge - from).normalize();
        b.p.pos = from - Vec3::Y * 2.1;
        b.wait(30);
        let foot = edge - out * 0.7;
        b.walk(foot.x, foot.z);
        b.step(out, Vec2::Y, |i| i.jump = press(true));
        b.until(200, |_| out, Vec2::Y, |b| b.grounded() && b.p.pos.y > -0.1);
        assert!(b.grounded() && b.p.pos.y > -0.1, "no way up at {edge}: {:?} at {:.2}", b.p.state, b.p.pos);
    }

    // The flooded hall: up the steps on either side, past the wall.
    let mut b = Bot::new();
    for s in [-1.0, 1.0] {
        b.p.pos = vec3(s * 9.0, 17.4, 330.0);
        b.wait(30);
        for (x, z) in [(s * 14.6, 308.0), (s * 14.6, 304.6), (s * 7.6, 304.6), (s * 7.6, 303.5), (s * 4.0, 303.6), (0.0, 305.4)] {
            b.walk(x, z);
        }
        assert!((b.p.pos.y - 19.2).abs() < 0.1, "still at {:.2}", b.p.pos);
    }
}

/// A deep basin needs a real bed and a way out at the surface. Drop
/// from the crossing, then use only the same inputs as a player.
fn swim_back(b: &mut Bot, from: Vec3) -> bool {
    b.p = Player::new(from, 0.);
    let hp = b.p.hp;
    b.wait(152);
    if b.p.state != MoveState::Swim || b.w.swim_surface(b.p.pos).is_none() {
        return false;
    }
    match b.w.chapter() {
        Chapter::Court => {
            b.walk(24., 103.5);
            b.walk(23.92, 95.4);
            let leg = Leg { how: Move::Vines, from: b.p.pos, to: vec3(23.042, 0., 95.385) };
            if !b.play(&leg) { return false; }
        }
        Chapter::Canopy => {
            b.walk(129.3, 132.);
            b.walk(131.494, 131.59);
            b.wait(22);
            let dir = flat(vec3(136.178, 8.24, 131.99) - b.p.pos).normalize();
            b.step(dir, Vec2::Y, |i| i.jump = press(true));
            b.until(160, |_| dir, Vec2::Y, |b| b.grounded() && b.p.pos.y > 8.);
        }
        Chapter::Pass => {
            if from.x < -95. {
                b.walk(-96.654, 94.174);
            }
            for x in [-93., -87.495, -85.] {
                b.walk(x, 89.726);
            }
            b.wait(79);
            b.step(Vec3::X, Vec2::Y, |i| i.jump = press(true));
            b.until(170, |_| Vec3::X, Vec2::Y, |b| b.grounded() && b.p.pos.y > 24.4);
        }
        _ => return false,
    }
    b.grounded() && b.p.hp >= hp && b.w.swim_surface(b.p.pos).is_none()
}

/// The four salvage ladders return to the departure side of a failed
/// crossing. Check both approaches on foot, including the dismount.
#[test]
fn back_up_from_the_salvage_decks() {
    for (chapter, top, out, bed) in [
        (Chapter::Lagoon, vec3(-7.316, 2.061, -10.019), -Vec3::X, -3.265),
        (Chapter::Lagoon, vec3(-25.858, 5.554, -9.258), -Vec3::X, -0.661),
        (Chapter::Lagoon, vec3(23.387, 9.063, 64.), Vec3::X, 2.944),
        (Chapter::Pass, vec3(-81.747, 30.073, 111.391), Vec3::Z, 23.635),
    ] {
        let mut b = Bot::in_chapter(chapter);
        for side in [-1., 1.] {
            // Drop short of the automatic hand catch on the far edge.
            let from = top + out * 1.38 + out.cross(Vec3::Y) * side * 1.07 + Vec3::Y * 0.4;
            b.p = Player::new(from, 0.);
            b.wait(125);
            assert!(b.grounded() && (b.p.pos.y - bed).abs() < 0.15, "fell from {from:.2} to {:.2} {:?}", b.p.pos, b.p.state);
            let foot = top + out * 0.83;
            b.walk(foot.x, foot.z);
            let climb = Leg { how: Move::Vines, from: b.p.pos, to: top };
            assert!(b.play(&climb) && (b.p.pos - top).dot(out) < 0. && b.p.hp > 0., "climb at {top:.2} ended {:.2} {:?}", b.p.pos, b.p.state);
        }
    }
}

/// Every missed jump, ledge and rope needs a survivable return by land or water.
#[test]
fn nobody_is_stranded_below_the_route() {
    for chapter in Chapter::ALL {
        stranded(&Bot::in_chapter(chapter));
    }
}
fn stranded(b: &Bot) {
    const CELL: f32 = 0.5;
    let floor = |p: Vec3, reach: f32| b.ph.ray(p, Vec3::NEG_Y, reach).map(|h| h.point);
    let route = &b.w.level.route;
    let back = |start: Vec3| {
        let key = |p: Vec3| ((p.x / CELL).round() as i32, (p.z / CELL).round() as i32, (p.y / 1.5).round() as i32);
        let (mut seen, mut open) = (std::collections::HashSet::from([key(start)]), std::collections::VecDeque::from([start]));
        while let Some(p) = open.pop_front() {
            if route.iter().any(|l| l.how == Move::Walk && flat(l.to - p).length() < 1.0 && (l.to.y - p.y).abs() < 0.5) {
                return true;
            }
            // Or climb, where an edge is in reach of her hands.
            let edge = |l: &&crate::world::Ledge| {
                let near = l.a + (l.b - l.a) * ((p - l.a).dot(l.b - l.a) / (l.b - l.a).length_squared()).clamp(0.0, 1.0);
                l.top && flat(near - p).length() < 1.0 && (1.0..2.65).contains(&(near.y - p.y))
            };
            if b.w.ledges.iter().any(|l| edge(&l)) {
                return true;
            }
            // Or there is a ladder.
            let foot = |w: &crate::world::ClimbWall| w.top_exit && (w.center - Vec3::Y * w.half_h).distance(p) < 1.0;
            if b.w.level.walls.iter().any(foot) {
                return true;
            }
            for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                let q = p + d * CELL;
                let Some(q) = floor(q + Vec3::Y * 0.95, 12.0).filter(|_| b.ph.ray(p + Vec3::Y * 0.95, d, CELL).is_none()) else { continue };
                if q.y - p.y < CELL * 1.1 && seen.insert(key(q)) {
                    open.push_back(q);
                }
            }
        }
        false
    };
    let mut faults = vec![];
    let mut swimmer = None;
    for (k, l) in route.iter().enumerate().filter(|(_, l)| !matches!(l.how, Move::Walk | Move::Drop) && l.to.z < 350.0) {
        for (t, side) in [0.3, 0.7].into_iter().flat_map(|t| [-1.0, 0.0, 1.0].map(|s| (t, s))) {
            let across = flat(l.to - l.from).cross(Vec3::Y).normalize_or_zero();
            let p = l.from.lerp(l.to, t) + across * side * 1.23 + Vec3::Y * 0.4;
            match floor(p, 60.0) {
                None => faults.push(format!("{k} {:?}: nothing below {p:.1}", l.how)),
                Some(g) if p.y - g.y > 12.5 => {
                    let wet = b.w.level.pools.iter().any(|pool| {
                        pool.has(g + Vec3::Y * 0.1) && pool.hi.y < p.y && p.y - pool.hi.y <= 12.5
                    });
                    if !wet || !swim_back(swimmer.get_or_insert_with(|| Bot::in_chapter(b.w.chapter())), p) {
                        faults.push(format!("{k} {:?}: {:.1} m deep, no exit at {p:.1}", l.how, p.y - g.y));
                    }
                }
                Some(g) if !back(g) => faults.push(format!("{k} {:?}: no way back from {g:.1}", l.how)),
                _ => {}
            }
        }
    }
    assert!(faults.is_empty(), "{:?}\n{}", b.w.level.chapter, faults.join("\n"));
}

/// Sweep the first arc at 60 Hz instead of teaching the route a perfect
/// release tick. A failed crossing must leave a live player on the awning,
/// the takeoff side or a reachable handhold.
#[test]
#[ignore = "release window with the full Marenza collision mesh"]
fn roof_market_swing_window() {
    let mut b = Bot::in_chapter(Chapter::Harbour);
    b.w.restore_deeds(4, &[Flag::BoatDocked], &mut b.ph);
    let edge = vec3(-26.82, 9., 73.6);
    let aim = (vec3(-14., 9., 76.25) - edge).normalize();
    for degrees in [-15_f32, 0., 15.] {
        let heading = Quat::from_rotation_y(degrees.to_radians()) * aim;
        let mut best = 0;
        let mut streak = 0;
        let mut first = None;
        let mut last = None;
        for release in 18..=125 {
            b.p = Player::new(edge, dir_yaw(heading));
            for _ in 0..8 {
                b.step(heading, Vec2::ZERO, |_| {});
            }
            for tick in 0..=release {
                b.step(heading, Vec2::Y, |i| {
                    i.jump = press(tick == 0 || tick == release);
                    i.jump.held |= tick < 12;
                    i.grapple = press(tick == 12);
                });
                if tick == 16 {
                    assert_eq!(b.p.state, MoveState::GrappleSwing, "yaw {degrees}");
                }
            }
            for _ in 0..180 {
                if b.grounded() || b.hanging() {
                    break;
                }
                b.step(heading, Vec2::Y, |i| i.jump.held = true);
            }
            let at = b.p.pos;
            assert!(b.p.hp > 0. && (b.grounded() || b.hanging()) && at.y > 4.5, "yaw {degrees}, release {release} at {at:.2} {:?}", b.p.state);
            if at.x >= -16.45 && at.y >= 8.3 {
                streak += 1;
                best = best.max(streak);
                first.get_or_insert(release);
                last = Some(release);
            } else {
                streak = 0;
            }
        }
        println!("yaw {degrees}, first {first:?}, last {last:?}, longest clean window {best} ticks");
        assert!(best >= 24, "only {best} ticks at yaw {degrees}");
    }
}
