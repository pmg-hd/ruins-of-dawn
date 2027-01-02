//! What happens to pots, crates and lanterns when they are hit. `level::wares` builds them.
//!
//! Nobody has to aim at anything here: whatever already happens in a step (an impact, a blast, a kick, a slide) is compared with the
//! things that stand near it. Their pieces are only for show, so that they never stop or hurt anybody.
use super::{
    dangle::Dangle,
    level::{
        build::Level,
        scene::Scene,
        wares::{Stuff, Ware},
    },
    physics::{ColId, Physics},
    terrain::hash,
};
use crate::types::*;

/// Something placed in a level. `pos` is its foot, or the anchor of what hangs on `drop` metres of cord.
#[derive(Clone, Copy, Debug)]
pub struct Breakable {
    pub ware: Ware,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    /// Index in `Level::colliders`.
    pub col: usize,
    pub half: Vec3,
    pub drop: f32,
}
impl Breakable {
    pub fn hangs(&self) -> bool {
        self.drop > 0.0
    }
    pub fn centre(&self) -> Vec3 {
        self.pos + Vec3::Y * if self.hangs() { -self.drop - self.half.y } else { self.half.y }
    }
    /// Distance from its box.
    fn gap(&self, p: Vec3) -> f32 {
        ((self.rot.inverse() * (p - self.centre())).abs() - self.half).max(Vec3::ZERO).length()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    #[default]
    Whole,
    /// On its way down, its top at a place with a speed.
    Falling(Vec3, Vec3, Quat),
    Broken,
}

/// Piece on its way to the floor, and then on it until it fades.
#[derive(Clone, Copy, Debug)]
struct Shard {
    model: usize,
    pos: Vec3,
    vel: Vec3,
    rot: Quat,
    /// Axis and speed of its tumbling.
    spin: Vec3,
    scale: f32,
    flat: Vec3,
    low: [f32; 2],
    round: bool,
    t: f32,
    /// Seconds it stays.
    stay: f32,
    /// Height of the floor it has come to rest on, and when.
    lies: Option<(f32, f32)>,
}
const FADE: f32 = 1.1;
/// The oldest ones make room.
const MOST: usize = 220;
/// Pieces of what breaks farther away than this are not worth following.
const FAR: f32 = 34.0;

/// How she could break something this step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rush {
    pub feet: Vec3,
    /// Direction of a slide, a kick in the air or a dodge. Zero otherwise.
    pub way: Vec3,
    /// Hard enough for planks.
    pub hard: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Wreck {
    state: Vec<State>,
    looted: Vec<bool>,
    shards: Vec<Shard>,
}

impl Wreck {
    pub fn new(level: &Level) -> Self {
        let n = level.breakables.len();
        Self { state: vec![State::Whole; n], looted: vec![false; n], shards: vec![] }
    }

    pub fn whole(&self, k: usize) -> bool {
        self.state.get(k) == Some(&State::Whole)
    }

    /// Puts back what gives cover in the fights. Everything else stays as it is until the level starts again.
    pub fn restore(&mut self, level: &Level, cols: &[ColId], ph: &mut Physics) {
        self.shards.clear();
        for (b, state) in level.breakables.iter().zip(&mut self.state) {
            let fight = level.encounters.iter().any(|e| e.zone.has(b.centre()));
            if fight && !b.hangs() {
                *state = State::Whole;
            }
            ph.set_enabled(cols[b.col], *state == State::Whole);
        }
    }

    /// Breaks what was hit in this step. `strike` tells whether her fist or her foot reaches a place, and where it pushes.
    #[allow(clippy::too_many_arguments)]
    pub fn smash(&mut self, level: &Level, cols: &[ColId], dangle: &Dangle, rush: Rush, strike: impl Fn(Vec3, f32) -> Option<Vec3>, ph: &mut Physics, ev: &mut Vec<Event>) -> Vec<(Pickup, Vec3)> {
        let hits: Vec<(Burst, Vec3, Vec3)> = ev.iter().filter_map(|e| match *e {
            Event::Burst(b @ (Burst::Impact | Burst::Explosion), p, n) => Some((b, p, n)),
            _ => None,
        }).collect();
        let swings: Vec<(Vec3, Vec3, f32)> = ev.iter().filter_map(|e| match *e {
            Event::Swing { from, way, reach } => Some((from, way, reach)),
            _ => None,
        }).collect();
        let mut loot = vec![];
        for (k, b) in level.breakables.iter().enumerate() {
            let c = b.centre();
            if self.state[k] != State::Whole || (c.distance_squared(rush.feet) > 70.0 * 70.0) {
                continue;
            }
            // A shot goes on the way it came, a blast pushes away from its middle.
            let shot = hits.iter().find_map(|(kind, p, n)| match kind {
                Burst::Impact => (b.gap(*p) < 0.07).then(|| -*n * 2.2),
                _ => (b.gap(*p) < 2.0).then(|| (c - *p).normalize_or(Vec3::Y) * 4.2),
            });
            let swung = || swings.iter().find_map(|(from, way, reach)| {
                let out = (c - *from).with_y(0.0).normalize_or(*way);
                (!b.hangs() && b.gap(*from) < *reach && (*way == Vec3::ZERO || out.dot(*way) > 0.3)).then(|| out * 3.4)
            });
            let strong = strong(level, b.ware);
            let blow = || strike(c, b.half.x.max(b.half.z)).map(|d| d * 1.9);
            let pushed = || {
                let d = c - rush.feet;
                let level_with = d.y > -0.3 && d.y - b.half.y < 1.5;
                let ahead = d.with_y(0.0).dot(rush.way) > -0.15;
                let reach = b.half.x.max(b.half.z) + 0.5;
                (rush.way != Vec3::ZERO && !b.hangs() && (rush.hard || !strong) && level_with && ahead && d.with_y(0.0).length() < reach).then(|| rush.way * 3.2)
            };
            // Clay does not carry her.
            let stood_on = || {
                let d = rush.feet - c;
                (!strong && !b.hangs() && (d.y - b.half.y).abs() < 0.08 && d.with_y(0.0).length() < b.half.x + 0.12).then_some(Vec3::NEG_Y)
            };
            let Some(push) = shot.or_else(swung).or_else(blow).or_else(pushed).or_else(stood_on) else { continue };
            ph.set_enabled(cols[b.col], false);
            if !std::mem::replace(&mut self.looted[k], true) && let Some(kind) = inside(b.ware, b.pos) {
                loot.push((kind, c));
            }
            if b.hangs() {
                let (anchor, rot, vel) = dangle.pose(level, k).unwrap_or((b.pos, Quat::IDENTITY, Vec3::ZERO));
                self.state[k] = State::Falling(anchor - rot * Vec3::Y * b.drop, vel + push * 0.25, rot * b.rot);
                ev.push(Event::Sfx(Sfx::Rustle, c));
            } else {
                self.state[k] = State::Broken;
                self.burst(level, b.ware, b.scale, Mat4::from_rotation_translation(b.rot, b.pos), c, push, rush.feet, ev);
            }
        }
        loot
    }

    /// Turns something whole, at that pose, into flying pieces.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn burst(&mut self, level: &Level, ware: Ware, scale: f32, whole: Mat4, c: Vec3, push: Vec3, her: Vec3, ev: &mut Vec<Event>) {
        let make = &level.wares.makes[&ware];
        let clay = make.stuff == Stuff::Clay;
        ev.push(Event::Sfx(match make.stuff {
            Stuff::Clay => Sfx::Shatter,
            Stuff::Pulp => Sfx::Splat,
            _ => Sfx::Splinter,
        }, c));
        ev.push(Event::Burst(if clay { Burst::Shards } else { Burst::Chips }, c, push.normalize_or(Vec3::Y)));
        if matches!(ware, Ware::Plant(_)) {
            ev.push(Event::Burst(Burst::Leaves, c + Vec3::Y * 0.3, Vec3::Y));
        }
        if c.distance(her) > FAR {
            return;
        }
        let (_, rot, _) = whole.to_scale_rotation_translation();
        let seed = |s: i32, k: usize| hash((c.x * 53.0) as i32 + k as i32 * 7, (c.z * 53.0) as i32, s);
        for (k, p) in make.pieces.iter().enumerate() {
            let h = |s: i32| seed(s, k) - 0.5;
            let pos = whole.transform_point3(p.at * scale);
            let out = (pos - c).normalize_or(Vec3::Y);
            // Light pieces fly, planks fall over.
            let eager = match make.stuff {
                Stuff::Clay => 1.0,
                Stuff::Wood | Stuff::Pulp => 0.72,
                Stuff::Wicker | Stuff::Paper => 0.66,
            };
            let vel = (out * (2.0 + 1.3 * h(1)) + push * (0.55 + 0.5 * h(2)) + vec3(h(3), 1.3 + 1.6 * (h(4) + 0.5), h(5)) * 1.1) * eager;
            self.shards.push(Shard {
                model: p.model,
                pos,
                vel,
                rot,
                spin: (out.cross(Vec3::Y) * -3.0 + vec3(h(6), h(7), h(8)) * 15.0) * eager,
                scale,
                flat: p.flat,
                low: p.low.map(|x| x * scale),
                round: p.round,
                t: 0.0,
                stay: 6.0 + 3.0 * (h(9) + 0.5),
                lies: None,
            });
        }
        let over = self.shards.len().saturating_sub(MOST);
        self.shards.drain(..over);
    }

    pub fn update(&mut self, dt: f32, level: &Level, her: Vec3, ph: &Physics, ev: &mut Vec<Event>) {
        for k in 0..self.state.len() {
            let State::Falling(mut at, mut vel, rot) = self.state[k] else { continue };
            let b = &level.breakables[k];
            vel.y -= 9.81 * dt;
            at += vel * dt;
            let (high, low) = (at, at - rot * Vec3::Y * b.half.y * 2.0);
            let floor = ph.ray(high, Vec3::NEG_Y, b.half.y * 2.0 + 0.05);
            self.state[k] = State::Falling(at, vel, rot);
            if floor.is_some() {
                self.state[k] = State::Broken;
                self.burst(level, b.ware, b.scale, Mat4::from_rotation_translation(rot, at), (high + low) * 0.5, vel * 0.25, her, ev);
            } else if at.y < b.pos.y - 60.0 {
                self.state[k] = State::Broken;
            }
        }
        for s in &mut self.shards {
            s.fly(dt, ph);
        }
        self.shards.retain(|s| s.t < s.stay + FADE && s.pos.y > her.y - 60.0);
    }

    pub(super) fn draw(&self, f: &mut Frame, level: &Level, scene: &Scene, dangle: &Dangle, near: &impl Fn(Vec3, f32) -> bool) {
        for (k, (b, state)) in level.breakables.iter().zip(&self.state).enumerate() {
            if *state == State::Broken || !near(b.pos, if b.half.y < 0.25 { 42.0 } else { 75.0 }) {
                continue;
            }
            let make = &level.wares.makes[&b.ware];
            let (at, rot) = match *state {
                State::Falling(at, _, rot) => (at, rot),
                _ if b.hangs() => {
                    let (anchor, tilt, _) = dangle.pose(level, k).unwrap_or((b.pos, Quat::IDENTITY, Vec3::ZERO));
                    let cord = Mat4::from_scale_rotation_translation(vec3(1.0, b.drop, 1.0), tilt, anchor);
                    f.draws.push(Draw::new(scene.trinkets[super::level::trinkets::CORD], cord));
                    (anchor - tilt * Vec3::Y * b.drop, tilt * b.rot)
                }
                _ => (b.pos, b.rot),
            };
            f.draws.push(Draw::new(scene.wares[make.model], Mat4::from_scale_rotation_translation(Vec3::splat(b.scale), rot, at)));
        }
        for s in &self.shards {
            let xf = Mat4::from_scale_rotation_translation(Vec3::splat(s.scale), s.rot, s.pos);
            f.draws.push(Draw { dissolve: ((s.t - s.stay) / FADE).clamp(0.0, 1.0), ..Draw::new(scene.wares[s.model], xf) });
        }
    }

    /// Middles of what stands around her, for the crosshair, with their radius.
    pub fn around(&self, level: &Level, p: Vec3, reach: f32) -> Vec<(Vec3, f32)> {
        level.breakables.iter().zip(&self.state).filter(|(b, s)| **s == State::Whole && b.centre().distance(p) < reach).map(|(b, _)| (b.centre(), b.half.length())).collect()
    }
}

/// Planks do not give way to a tumble.
fn strong(level: &Level, w: Ware) -> bool {
    level.wares.makes[&w].stuff == Stuff::Wood || matches!(w, Ware::Amphora(_))
}

/// What it holds, by where it stands: always the same, and never anything that is needed.
pub(super) fn inside(ware: Ware, pos: Vec3) -> Option<Pickup> {
    let h = hash((pos.x * 31.0).round() as i32, (pos.y * 31.0).round() as i32, (pos.z * 31.0).round() as i32);
    // Gem, medkit and loads, in this order.
    let odds: [f32; 3] = match ware {
        Ware::Jar(_) => [0.26, 0.05, 0.05],
        Ware::Amphora(_) | Ware::Crate(_) | Ware::Barrel(_) => [0.28, 0.12, 0.12],
        Ware::Plant(_) | Ware::Urn(_) | Ware::Gourd | Ware::Lantern(_) => [0.14, 0.0, 0.0],
        Ware::Basket(_) | Ware::Tiles => [0.0, 0.06, 0.0],
        Ware::Box(_) | Ware::Calabash => [0.2, 0.04, 0.04],
        _ => [0.0; 3],
    };
    let mut floor = 0.0;
    for (p, kind) in odds.into_iter().zip([Pickup::Gem, Pickup::Medkit, Pickup::Loads]) {
        floor += p;
        if h < floor {
            return Some(kind);
        }
    }
    None
}

impl Shard {
    fn fly(&mut self, dt: f32, ph: &Physics) {
        self.t += dt;
        if let Some((floor, since)) = self.lies {
            // It topples on to its flat side.
            if self.t - since < 0.6 && !self.round {
                let (to, low) = self.rest();
                let k = 1.0 - (-dt * 13.0).exp();
                self.rot = (Quat::IDENTITY.slerp(to, k) * self.rot).normalize();
                self.pos.y += (floor + low + 0.002 - self.pos.y) * k;
            }
            return;
        }
        self.vel.y -= 9.81 * dt;
        self.vel *= 1.0 - 0.25 * dt;
        let step = self.vel * dt;
        let long = step.length();
        let low = (self.low[0] + self.low[1]) * 0.5;
        let hit = (long > 1e-6).then(|| ph.ray(self.pos, step / long, long + low)).flatten().filter(|h| h.normal.dot(step) < 0.0);
        if let Some(h) = hit {
            let into = self.vel.dot(h.normal);
            let along = self.vel - h.normal * into;
            let bounce = if self.round { 0.42 } else { 0.30 };
            self.vel = along * if self.round { 0.90 } else { 0.58 } - h.normal * into * bounce;
            self.pos = h.point + h.normal * low;
            if self.round {
                // It rolls.
                self.spin = h.normal.cross(self.vel) / low.max(0.01);
            } else {
                self.spin = (self.spin * 0.5 + h.normal.cross(along) * 2.0).clamp_length_max(12.0);
            }
            let slow = if self.round { 0.10 } else { 0.35 };
            if h.normal.y > 0.7 && self.vel.length() < slow && into.abs() < 0.7 {
                self.lies = Some((h.point.y, self.t));
            }
        } else {
            self.pos += step;
        }
        self.rot = (Quat::from_scaled_axis(self.spin * dt) * self.rot).normalize();
        // Each bounce turns it a little more towards the side it will lie on.
        if !self.round && hit.is_some_and(|h| h.normal.y > 0.7) && self.vel.length() < 1.6 {
            self.rot = (Quat::IDENTITY.slerp(self.rest().0, 0.3) * self.rot).normalize();
        }
    }
    /// The turn that lays it flat, and how high its middle is then.
    fn rest(&self) -> (Quat, f32) {
        let flat = self.rot * self.flat;
        if flat.y >= 0.0 { (Quat::from_rotation_arc(flat, Vec3::Y), self.low[0]) } else { (Quat::from_rotation_arc(flat, Vec3::NEG_Y), self.low[1]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        level::build::{Aabb, Builder, Encounter, Flag},
        physics::Surface,
    };
    const DT: f32 = crate::game::STEP;

    struct Yard {
        level: Level,
        ph: Physics,
        cols: Vec<ColId>,
        wreck: Wreck,
        dangle: Dangle,
    }
    impl Yard {
        fn new(f: impl FnOnce(&mut Builder)) -> Self {
            let mut b = Builder::default();
            b.hull(vec3(-20.0, -1.0, -20.0), vec3(20.0, 0.0, 20.0), Surface::Stone);
            f(&mut b);
            let level = b.finish();
            let mut ph = Physics::new();
            let cols = level.colliders.iter().map(|c| match c.shape {
                super::super::level::build::Shape::Box { center, half, rot } => ph.add_box(center, half, rot, c.surface),
                _ => unreachable!(),
            }).collect();
            Self { wreck: Wreck::new(&level), dangle: Dangle::new(&level), level, ph, cols }
        }
        fn smash(&mut self, rush: Rush, events: &[Event]) -> (Vec<Event>, Vec<(Pickup, Vec3)>) {
            let mut ev = events.to_vec();
            let loot = self.wreck.smash(&self.level, &self.cols, &self.dangle, rush, |_, _| None, &mut self.ph, &mut ev);
            (ev.split_off(events.len()), loot)
        }
        fn wait(&mut self, seconds: f32) -> Vec<Event> {
            let mut ev = vec![];
            for _ in 0..(seconds / DT) as usize {
                self.wreck.update(DT, &self.level, Vec3::ZERO, &self.ph, &mut ev);
            }
            ev
        }
    }
    fn shot(p: Vec3) -> Event {
        Event::Burst(Burst::Impact, p, Vec3::NEG_Z)
    }

    #[test]
    fn a_shot_breaks_what_it_hits_and_nothing_else() {
        let mut y = Yard::new(|b| {
            b.breakable(Ware::Jar(0), vec3(0.0, 0.0, 3.0), 0.3, 1.0);
            b.breakable(Ware::Crate(0), vec3(1.6, 0.0, 3.0), 0.0, 1.0);
        });
        let hit = y.ph.ray(vec3(0.0, 0.3, 0.0), Vec3::Z, 10.0).unwrap();
        assert_eq!(hit.col, y.cols[y.level.breakables[0].col]);
        let (ev, _) = y.smash(Rush::default(), &[shot(hit.point)]);
        assert!(ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Shatter, _))) && ev.iter().any(|e| matches!(e, Event::Burst(Burst::Shards, ..))));
        assert!(!y.wreck.whole(0) && y.wreck.whole(1));
        assert!(y.ph.ray(vec3(0.0, 0.3, 0.0), Vec3::Z, 10.0).is_none(), "nothing is left to stop her");
        assert!(y.smash(Rush::default(), &[shot(hit.point)]).0.is_empty(), "it breaks once");
    }

    #[test]
    fn pieces_come_to_rest_on_the_floor_and_fade() {
        for ware in [Ware::Jar(1), Ware::Crate(1), Ware::Basket(0), Ware::Barrel(0), Ware::Tiles, Ware::Plant(1)] {
            let run = || {
                let mut y = Yard::new(|b| { b.breakable(ware, vec3(0.0, 0.0, 3.0), 0.3, 1.0); });
                y.smash(Rush::default(), &[shot(vec3(0.0, 0.3, 2.8))]);
                let n = y.wreck.shards.len();
                assert!((8..=26).contains(&n), "{ware:?}: {n} pieces");
                y.wait(4.5);
                y
            };
            let mut y = run();
            for s in &y.wreck.shards {
                assert!(s.pos.y > 0.0 && s.pos.y < 0.6, "{ware:?}: a piece at {}", s.pos);
                assert!(s.pos.distance(vec3(0.0, 0.0, 3.0)) < 7.0, "{ware:?}: a piece at {}", s.pos);
            }
            let lie = y.wreck.shards.iter().filter(|s| s.lies.is_some()).count();
            assert!(lie * 10 >= y.wreck.shards.len() * 8, "{ware:?}: {lie} of {} lie still", y.wreck.shards.len());
            let again = run();
            assert!(y.wreck.shards.iter().zip(&again.wreck.shards).all(|(a, b)| a.pos == b.pos && a.rot == b.rot), "the same every time");
            y.wait(7.0);
            assert!(y.wreck.shards.is_empty());
        }
    }

    #[test]
    fn she_kicks_planks_to_pieces_but_only_tumbles_through_pots() {
        let yard = || Yard::new(|b| {
            b.breakable(Ware::Jar(0), vec3(0.0, 0.0, 0.7), 0.0, 1.0);
            b.breakable(Ware::Crate(0), vec3(0.0, 0.0, -0.9), 0.0, 1.0);
        });
        let mut y = yard();
        y.smash(Rush { feet: Vec3::ZERO, way: Vec3::ZERO, hard: false }, &[]);
        assert!(y.wreck.whole(0) && y.wreck.whole(1), "walking breaks nothing");
        y.smash(Rush { feet: Vec3::ZERO, way: Vec3::Z, hard: false }, &[]);
        assert!(!y.wreck.whole(0));
        y.smash(Rush { feet: Vec3::ZERO, way: Vec3::NEG_Z, hard: false }, &[]);
        assert!(y.wreck.whole(1));
        y.smash(Rush { feet: Vec3::ZERO, way: Vec3::NEG_Z, hard: true }, &[]);
        assert!(!y.wreck.whole(1));
        let mut y = yard();
        y.smash(Rush { feet: vec3(0.0, 0.62, 0.7), ..Default::default() }, &[]);
        assert!(!y.wreck.whole(0) && y.wreck.whole(1), "clay does not carry her");
    }

    #[test]
    fn a_lantern_comes_down_when_it_is_hit() {
        let mut y = Yard::new(|b| { b.hang(Ware::Lantern(0), vec3(0.0, 4.0, 3.0), 0.5, 1.0); });
        let c = y.level.breakables[0].centre();
        let (ev, _) = y.smash(Rush::default(), &[shot(c)]);
        assert!(!ev.iter().any(|e| matches!(e, Event::Sfx(Sfx::Splinter, _))), "not in the air");
        let ev = y.wait(1.2);
        let at = ev.iter().find_map(|e| match e { Event::Sfx(Sfx::Splinter, p) => Some(*p), _ => None }).expect("it lands");
        assert!(at.y < 0.6, "{at}");
    }

    /// Cover comes back with the fight, and what it held was taken once.
    #[test]
    fn crates_of_a_fight_are_there_again_after_a_fall() {
        let mut y = Yard::new(|b| {
            for k in 0..30 {
                b.breakable(Ware::Crate(k), vec3(k as f32 * 1.2 - 18.0, 0.0, 3.0), 0.0, 1.0);
            }
            b.breakable(Ware::Jar(0), vec3(0.0, 0.0, 12.0), 0.0, 1.0);
            b.level.encounters.push(Encounter { zone: Aabb::new(vec3(-20.0, -1.0, 0.0), vec3(20.0, 4.0, 6.0)), waves: vec![1], seals: None, won: Flag::WharfWon });
        });
        let all: Vec<Event> = y.level.breakables.iter().map(|b| shot(b.centre())).collect();
        let (_, loot) = y.smash(Rush::default(), &all);
        assert!((8..25).contains(&loot.len()), "{}", loot.len());
        assert!((0..31).all(|k| !y.wreck.whole(k)));
        y.wreck.restore(&y.level, &y.cols, &mut y.ph);
        assert!((0..30).all(|k| y.wreck.whole(k)) && !y.wreck.whole(30));
        assert!(y.ph.ray(vec3(-18.0, 0.5, 0.0), Vec3::Z, 5.0).is_some());
        assert!(y.smash(Rush::default(), &all).1.is_empty(), "nothing is paid twice");
    }

    #[test]
    fn a_heavy_blow_takes_the_cover_in_front_of_it() {
        let yard = || Yard::new(|b| {
            b.breakable(Ware::Crate(0), vec3(0.0, 0.0, 1.6), 0.0, 1.0);
            b.breakable(Ware::Barrel(0), vec3(0.0, 0.0, -1.6), 0.0, 1.0);
            b.breakable(Ware::Crate(1), vec3(0.0, 0.0, 4.5), 0.0, 1.0);
            b.hang(Ware::Lantern(0), vec3(0.0, 3.0, 1.0), 0.3, 1.0);
        });
        let after = |way: Vec3| {
            let mut y = yard();
            y.smash(Rush::default(), &[Event::Swing { from: Vec3::Y, way, reach: 2.5 }]);
            [0, 1, 2, 3].map(|k| y.wreck.whole(k))
        };
        assert_eq!(after(Vec3::Z), [false, true, true, true]);
        assert_eq!(after(Vec3::ZERO), [false, false, true, true], "a slam goes all around");
    }

    #[test]
    fn a_blast_takes_everything_around_it() {
        let mut y = Yard::new(|b| {
            b.breakable(Ware::Barrel(0), vec3(1.5, 0.0, 0.0), 0.0, 1.0);
            b.breakable(Ware::Urn(1), vec3(-1.0, 0.0, 1.0), 0.0, 1.0);
            b.breakable(Ware::Urn(1), vec3(-6.0, 0.0, 1.0), 0.0, 1.0);
        });
        y.smash(Rush::default(), &[Event::Burst(Burst::Explosion, Vec3::ZERO, Vec3::Y)]);
        assert_eq!([0, 1, 2].map(|k| y.wreck.whole(k)), [false, false, true]);
    }
}
