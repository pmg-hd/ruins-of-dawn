use super::*;
use crate::{
    player::HEIGHT,
    world::{
        level::build::{Builder, Shape as Solid},
        physics::{ColId, Surface},
    },
};

/// A yard with a floor at 0 and a wall at z = 8, which reaches from x = -20 to 8 and turns towards the south there.
struct Yard {
    level: Level,
    ph: Physics,
    cols: Vec<ColId>,
    heap: Tumble,
    wreck: Wreck,
    her: Presence,
    log: Vec<Event>,
    /// Height of the water, where there is any: x beyond 10.
    sea: Option<f32>,
}
impl Yard {
    fn new(f: impl FnOnce(&mut Builder)) -> Self {
        let mut b = Builder::default();
        b.hull(vec3(-20.0, -1.0, -20.0), vec3(10.0, 0.0, 20.0), Surface::Stone);
        b.hull(vec3(-20.0, 0.0, 8.0), vec3(8.0, 4.0, 9.0), Surface::Stone);
        b.hull(vec3(8.0, 0.0, 0.0), vec3(9.0, 4.0, 9.0), Surface::Stone);
        f(&mut b);
        let level = b.finish();
        let mut ph = Physics::new();
        let cols = level.colliders.iter().map(|c| match &c.shape {
            Solid::Box { center, half, rot } => ph.add_box(*center, *half, *rot, c.surface),
            Solid::Mesh { verts, idx } => ph.add_mesh(verts, idx, c.surface),
        }).collect();
        let her = Presence { pos: vec3(-15.0, 0.0, -15.0), vel: Vec3::ZERO, crouching: false };
        Self { heap: Tumble::new(&level), wreck: Wreck::new(&level), level, ph, cols, her, log: vec![], sea: None }
    }
    fn step(&mut self) {
        self.step_among(&[]);
    }
    fn step_among(&mut self, crowd: &[Walker]) {
        let sea = self.sea;
        let water = |p: Vec3| sea.filter(|y| p.x > 10.0 && p.y < *y);
        self.heap.update(&self.level, &self.her, crowd, -30.0, water, &self.ph, &mut self.log);
        self.heap.breaks(&self.level, &mut self.wreck, self.her.pos, &mut self.log);
        self.ph.step(DT);
    }
    fn wait(&mut self, seconds: f32) {
        (0..(seconds / DT) as usize).for_each(|_| self.step());
    }
    /// She walks as the player does: her capsule against the level, and nothing else.
    fn walk(&mut self, vel: Vec3, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            let m = self.ph.move_capsule(self.her.pos, 0.32, HEIGHT, vel * DT, true);
            self.her.vel = (m.pos - self.her.pos) / DT;
            self.her.pos = m.pos;
            self.step();
        }
        self.her.vel = Vec3::ZERO;
    }
    fn stir(&mut self, rush: Rush, strike: impl Fn(Vec3, f32) -> Option<Vec3>, shots: &[Flight], events: &[Event]) -> Vec<(Pickup, Vec3)> {
        let mut ev = events.to_vec();
        let loot = self.heap.stir(&self.level, rush, strike, shots, &mut ev);
        self.heap.breaks(&self.level, &mut self.wreck, self.her.pos, &mut ev);
        self.log.extend(ev.split_off(events.len()));
        loot
    }
    fn shoot(&mut self, from: Vec3, to: Vec3) -> Vec<(Pickup, Vec3)> {
        let rush = Rush { feet: self.her.pos, ..Default::default() };
        self.stir(rush, |_, _| None, &[Flight { from, to, push: 3.6 }], &[])
    }
    fn at(&self, k: usize) -> Vec3 {
        self.heap.things[k].com
    }
    fn heard(&self) -> usize {
        self.log.iter().filter(|e| matches!(e, Event::Clatter { .. })).count()
    }
    fn broke(&self, s: Sfx) -> bool {
        self.log.iter().any(|e| matches!(e, Event::Sfx(x, _) if *x == s))
    }
}

/// Everything there is, in rows.
fn store(b: &mut Builder) -> usize {
    let all = crate::world::level::loose::all().into_iter().filter(|w| !matches!(w, Ware::Doll(_) | Ware::Sign(_) | Ware::Bell));
    let extra = [Ware::Jar(0), Ware::Jar(1), Ware::Jar(2), Ware::Urn(0), Ware::Urn(2), Ware::Basket(0), Ware::Barrel(0)];
    let all: Vec<Ware> = all.chain(extra).collect();
    for (k, w) in all.iter().enumerate() {
        b.loose(*w, vec3(-18.0 + (k % 9) as f32 * 2.0, 0.0, -18.0 + (k / 9) as f32 * 2.0), 0.4, 1.0);
    }
    all.len()
}

#[test]
fn nothing_moves_by_itself() {
    let mut n = 0;
    let mut y = Yard::new(|b| n = store(b));
    let before: Vec<_> = (0..n).map(|k| y.heap.pose(k)).collect();
    y.her.pos = vec3(-9.0, 0.0, -13.0);
    y.wait(1.0);
    assert_eq!(y.heap.busy(), 0);
    assert!(before == (0..n).map(|k| y.heap.pose(k)).collect::<Vec<_>>() && y.log.is_empty());
}

/// Woken where they stand, they stay there: their solids stand on their feet. What can only fall over falls asleep as well.
#[test]
fn they_settle_and_sleep() {
    let mut n = 0;
    let mut y = Yard::new(|b| n = store(b));
    y.heap.allow(200);
    y.her.pos = vec3(-9.0, 0.0, -10.0);
    for k in 0..n {
        y.heap.wake(&y.level, k);
    }
    y.wait(9.0);
    for k in 0..n {
        let (t, l) = (&y.heap.things[k], &y.level.loose[k]);
        assert_eq!(t.state, State::Asleep, "{:?} is still restless: {} {}", l.ware, t.vel, t.spin);
        assert!(t.bounds.lo.y > -0.03 && t.bounds.lo.y < 0.03, "{:?} lies at {}", l.ware, t.bounds.lo.y);
        let falls = matches!(l.ware, Ware::Plank(_) | Ware::Shield(_) | Ware::Cog(_));
        assert!(falls || t.pos.distance(l.pos) < 0.08, "{:?} went from {} to {}", l.ware, l.pos, t.pos);
    }
    assert_eq!(y.heap.busy(), 0);
}

#[test]
fn walking_pushes_lightly_and_running_shoves() {
    let gone = |speed: f32| {
        let mut y = Yard::new(|b| { b.loose(Ware::Bucket(0), vec3(0.0, 0.0, 0.0), 0.0, 1.0); });
        y.her.pos = vec3(0.1, 0.0, -2.0);
        y.walk(Vec3::Z * speed, 2.4 / speed);
        y.wait(4.0);
        assert!(y.heard() > 0 && y.heap.busy() == 0);
        y.at(0).z
    };
    let (walk, run) = (gone(1.6), gone(5.2));
    assert!((0.4..2.2).contains(&walk), "walking took it to {walk}");
    assert!(run > walk + 0.4 && run < 7.0, "running took it to {run}");
}

/// Her steps are the same with and without them, through a heap along a wall and into a corner.
#[test]
fn she_walks_through_a_heap_as_if_it_were_not_there() {
    let heap = |b: &mut Builder| {
        for k in 0..36 {
            let w = [Ware::Box(0), Ware::Stool(1), Ware::Bucket(1), Ware::Barrel(0), Ware::Chair(0), Ware::Sack(1)][k % 6];
            b.loose(w, vec3(2.0 + (k % 12) as f32 * 0.5, (k / 12) as f32 * 0.5, 7.5 - (k % 3) as f32 * 0.45), k as f32, 1.0);
        }
    };
    let route = [(vec3(3.0, 0.0, 0.4), 2.5), (vec3(1.0, 0.0, 3.0), 2.0), (vec3(-5.0, 0.0, 0.3), 1.0), (vec3(5.0, 0.0, 2.0), 2.0)];
    let walk = |full: bool| {
        let mut y = Yard::new(|b| if full { heap(b) });
        y.her.pos = vec3(0.5, 0.0, 7.0);
        let mut path = vec![];
        for (v, t) in route {
            y.walk(v, t);
            path.push(y.her.pos);
        }
        (path, y)
    };
    let (alone, (path, y)) = (walk(false).0, walk(true));
    assert_eq!(alone, path);
    assert!(path[1].x > 7.6 && path[1].z > 7.6, "she reaches the corner: {}", path[1]);
    for t in &y.heap.things {
        assert!(t.state == State::Gone || t.bounds.lo.y > -0.3 && t.com.z < 8.1 && t.com.x < 8.1 && t.com.y < 3.0, "one got out: {}", t.com);
    }
}

/// The world of her controller does not know them.
#[test]
fn rays_and_casts_pass_through() {
    let mut y = Yard::new(|b| { b.loose(Ware::Barrel(0), Vec3::ZERO, 0.0, 1.0); });
    for _ in 0..2 {
        assert!(y.ph.ray(vec3(0.0, 0.5, -3.0), Vec3::Z, 5.0).is_none());
        assert!(y.ph.sphere_cast(vec3(0.0, 0.5, -3.0), Vec3::Z, 0.3, 5.0).is_none());
        assert!(y.ph.ground_near(vec3(0.0, 0.9, 0.0)).is_none());
        y.heap.wake(&y.level, 0);
        y.wait(0.2);
    }
    assert_eq!(y.cols.len(), y.level.colliders.len());
}

#[test]
fn a_kick_makes_it_fly_and_a_punch_only_nudges() {
    let hit = |power: f32| {
        let mut y = Yard::new(|b| { b.loose(Ware::Bucket(1), vec3(0.0, 0.0, 0.9), 0.0, 1.0); });
        y.her.pos = Vec3::ZERO;
        let rush = Rush::default();
        y.stir(rush, |at, half| (at.distance(vec3(0.0, 0.9, 0.9)) < 0.8 + half).then_some(Vec3::Z * power), &[], &[]);
        let mut high = 0.0f32;
        for _ in 0..90 {
            y.step();
            high = high.max(y.at(0).y);
        }
        (y.at(0).z, high)
    };
    let (punch, kick) = (hit(1.28 + 14.0 * 0.027), hit(1.28 + 44.0 * 0.027));
    assert!(punch.0 > 1.3 && kick.0 > punch.0 + 1.5, "{punch:?} {kick:?}");
    assert!(kick.1 > 0.6 && punch.1 < 0.4, "{punch:?} {kick:?}");
}

/// The same bullet above and below the middle turns it one way and the other.
#[test]
fn where_a_shot_hits_decides_how_it_spins() {
    let spin = |h: f32, x: f32| {
        let mut y = Yard::new(|b| { b.loose(Ware::Bucket(1), vec3(0.0, 0.0, 0.0), 0.0, 1.0); });
        y.her.pos = vec3(0.0, 0.0, -4.0);
        y.shoot(vec3(x, h, -3.0), vec3(x, h, 3.0));
        assert!(y.log.iter().any(|e| matches!(e, Event::Burst(Burst::Impact, p, _) if p.z < 0.0 && p.z > -0.25)), "it shows where it was hit");
        let t = &y.heap.things[0];
        let w = from(y.heap.solver.bodies[t.body].angvel());
        assert!(t.vel.z > 1.0, "{}", t.vel);
        y.wait(4.0);
        assert!(y.at(0).z > 0.2 && y.heap.busy() == 0);
        w
    };
    let (high, low) = (spin(0.27, 0.0), spin(0.05, 0.0));
    assert!(high.x > 2.0 && low.x < -2.0, "{high} {low}");
    let (left, right) = (spin(0.16, 0.1), spin(0.16, -0.1));
    assert!(left.y < -2.0 && right.y > 2.0, "{left} {right}");
}

#[test]
fn a_bullet_goes_on_through_them() {
    let mut y = Yard::new(|b| (0..4).for_each(|k| { b.loose(Ware::Bucket(1), vec3(0.0, 0.0, k as f32), 0.0, 1.0); }));
    y.her.pos = vec3(0.0, 0.0, -4.0);
    y.shoot(vec3(0.0, 0.2, -3.0), vec3(0.0, 0.2, 6.0));
    let v: Vec<f32> = (0..4).map(|k| y.heap.things[k].vel.z).collect();
    assert!(v[0] > v[1] && v[1] > v[2] && v[2] > 0.5 && v[3] == 0.0, "{v:?}");
}

#[test]
fn a_blast_throws_them_away_from_it() {
    let mut y = Yard::new(|b| {
        for (x, z) in [(1.5, 0.0), (-1.5, 0.0), (0.0, 1.8), (-9.0, 0.0)] {
            b.loose(Ware::Box(1), vec3(x, 0.0, z), 0.0, 1.0);
        }
    });
    y.her.pos = vec3(0.0, 0.0, -6.0);
    y.stir(Rush { feet: y.her.pos, ..Default::default() }, |_, _| None, &[], &[Event::Burst(Burst::Explosion, vec3(0.0, 0.2, 0.0), Vec3::Y)]);
    assert!(y.heap.things[0].vel.x > 3.0 && y.heap.things[1].vel.x < -3.0 && y.heap.things[2].vel.z > 3.0 && y.heap.things[2].vel.y > 1.0);
    assert_eq!(y.heap.things[3].vel, Vec3::ZERO);
}

#[test]
fn guardians_push_them_and_heavy_ones_scatter_them() {
    let push = |heavy: bool| {
        let mut y = Yard::new(|b| { b.loose(Ware::Stool(0), Vec3::ZERO, 0.0, 1.0); });
        y.her.pos = vec3(-6.0, 0.0, 0.0);
        let mut w = Walker { id: Some(7), feet: vec3(0.0, 0.0, -1.5), vel: Vec3::Z * 1.9, radius: 0.45, height: 1.7, heavy };
        for _ in 0..90 {
            w.feet += w.vel * DT;
            y.step_among(&[w]);
        }
        y.wait(2.0);
        y.at(0).z
    };
    let (light, heavy) = (push(false), push(true));
    assert!(light > 1.2 && heavy > light + 0.2, "{light} {heavy}");
}

#[test]
fn something_in_flight_bumps_into_a_guardian() {
    let mut y = Yard::new(|b| { b.loose(Ware::Ball(0), vec3(0.0, 0.0, 0.0), 0.0, 1.0); });
    y.her.pos = vec3(0.0, 0.0, -2.0);
    let guard = Walker { id: Some(7), feet: vec3(0.0, 0.0, 2.5), vel: Vec3::ZERO, radius: 0.45, height: 1.7, heavy: false };
    y.heap.wake(&y.level, 0);
    y.heap.push(0, vec3(0.0, 1.0, 4.5), y.at(0));
    let mut who = vec![];
    for _ in 0..60 {
        y.step_among(&[guard]);
        who.extend(y.heap.bumps().iter().map(|b| b.0));
    }
    assert!(!who.is_empty() && who.iter().all(|id| *id == 7));
    assert!(y.at(0).z < 2.4, "it does not fly on through: {}", y.at(0));
}

/// A jar rolls when it is pushed, breaks against a wall, and pays what was in it once.
#[test]
fn clay_rolls_before_it_breaks() {
    let mut y = Yard::new(|b| (0..30).for_each(|k| { b.loose(Ware::Jar(0), vec3(-16.0 + 0.8 * k as f32, 0.0, 6.4), 0.0, 1.0); }));
    y.heap.allow(64);
    y.her.pos = vec3(0.0, 0.0, -2.0);
    let throw = |y: &mut Yard, v: f32| {
        for k in 0..30 {
            if y.heap.wake(&y.level, k) {
                let m = y.heap.things[k].mass;
                y.heap.push(k, Vec3::Z * v * m, y.at(k));
            }
        }
        y.wait(1.0);
        y.stir(Rush { feet: y.her.pos, ..Default::default() }, |_, _| None, &[], &[])
    };
    assert!(throw(&mut y, 1.5).is_empty() && !y.broke(Sfx::Shatter), "a nudge breaks nothing");
    y.heap.restore(&y.level);
    let loot = throw(&mut y, 9.0);
    assert!(y.broke(Sfx::Shatter) && (4..25).contains(&loot.len()), "{}", loot.len());
    assert!((0..30).all(|k| y.heap.pose(k).is_none()));
    y.heap.restore(&y.level);
    assert!((0..30).all(|k| y.heap.pose(k).is_some_and(|p| p.0 == y.level.loose[k].pos)), "they stand there again");
    assert!(throw(&mut y, 9.0).is_empty(), "nothing is paid twice");
    y.heap.renew(&y.level);
    assert!(!throw(&mut y, 9.0).is_empty(), "a new game");
}

#[test]
fn clay_gives_way_to_a_bullet_and_planks_to_a_few() {
    let mut y = Yard::new(|b| {
        b.loose(Ware::Jar(1), vec3(0.0, 0.0, 0.0), 0.0, 1.0);
        b.loose(Ware::Box(0), vec3(3.0, 0.0, 0.0), 0.0, 1.0);
    });
    y.her.pos = vec3(1.0, 0.0, -4.0);
    y.shoot(vec3(0.0, 0.3, -3.0), vec3(0.0, 0.3, 3.0));
    assert!(y.broke(Sfx::Shatter) && y.heap.pose(0).is_none());
    for n in 0..3 {
        assert!(y.heap.pose(1).is_some(), "{n}");
        let c = y.at(1);
        y.shoot(c - Vec3::Z * 3.0, c + Vec3::Z * 3.0);
        y.wait(1.5);
    }
    assert!(y.broke(Sfx::Splinter) && y.heap.pose(1).is_none());
}

#[test]
fn a_plank_slides_down_its_wall() {
    let mut y = Yard::new(|b| {
        b.lean(Ware::Plank(0), vec3(0.0, 0.0, 8.0), Vec3::NEG_Z, 1.0);
        b.lean(Ware::Shield(0), vec3(2.0, 0.0, 8.0), Vec3::NEG_Z, 1.0);
        b.lean(Ware::Plank(2), vec3(4.0, 0.0, 8.0), Vec3::NEG_Z, 1.0);
        b.lean(Ware::Cog(0), vec3(6.0, 0.0, 8.0), Vec3::NEG_Z, 1.0);
    });
    for t in &y.heap.things {
        assert!(t.bounds.hi.z < 8.01 && t.bounds.hi.z > 7.93 && t.bounds.lo.y > -0.01 && t.bounds.lo.y < 0.02, "{:?}", t.bounds);
    }
    y.her.pos = vec3(0.0, 0.0, 5.0);
    assert!(y.heap.things[0].bounds.hi.y > 1.8);
    y.heap.wake(&y.level, 0);
    y.heap.push(0, vec3(4.0, 0.0, -6.0), vec3(0.0, 1.7, 7.9));
    y.wait(4.0);
    assert!(y.heap.things[0].bounds.hi.y < 0.5 && y.heap.busy() == 0, "{:?}", y.heap.things[0].bounds);
}

#[test]
fn what_hangs_swings_and_comes_to_rest() {
    let mut y = Yard::new(|b| {
        b.swing(Ware::Bell, vec3(0.0, 3.0, 0.0), 1.2, 0.0, 1.0);
        b.swing(Ware::Sign(0), vec3(3.0, 3.0, 0.0), 0.4, 0.0, 1.0);
        b.swing(Ware::Sack(0), vec3(-3.0, 3.0, 0.0), 1.3, 0.0, 1.0);
        b.swing(Ware::Lantern(0), vec3(-6.0, 3.0, 0.0), 0.6, 0.0, 1.0);
    });
    y.her.pos = vec3(0.0, 0.0, -4.0);
    y.wait(0.5);
    assert_eq!(y.heap.busy(), 0);
    let home: Vec<Vec3> = (0..4).map(|k| y.at(k)).collect();
    let c = home[0];
    y.shoot(c - Vec3::Z * 2.0, c + Vec3::Z * 2.0);
    for k in 1..4 {
        y.heap.wake(&y.level, k);
        let m = y.heap.things[k].mass;
        y.heap.push(k, Vec3::Z * m * 1.5, y.at(k));
    }
    let mut far = [0.0f32; 4];
    for _ in 0..120 {
        y.step();
        for k in 0..4 {
            far[k] = far[k].max((y.at(k) - home[k]).length());
            let chain = y.level.ties.iter().find(|t| t.of == k).unwrap();
            let Hold::Chain { anchor, long, .. } = chain.hold else { unreachable!() };
            let (t, l) = (&y.heap.things[k], &y.level.loose[k]);
            let end = t.pos + t.rot * (l.rot.inverse() * (chain.at - l.pos));
            assert!(end.distance(anchor) < long + 0.08, "thing {k}: a chain of {long} is {} long", end.distance(anchor));
        }
    }
    assert!(far.iter().all(|f| (0.1..1.6).contains(f)), "{far:?}");
    y.wait(25.0);
    assert_eq!(y.heap.busy(), 0);
    for k in 0..4 {
        assert!(y.at(k).distance(home[k]) < 0.12, "{k}: {} instead of {}", y.at(k), home[k]);
    }
    assert!(y.log.iter().any(|e| matches!(e, Event::Clatter { sound: Sfx::Chime, .. })), "the bell rings");
}

#[test]
fn a_dummy_flops_about_and_holds_together() {
    let mut y = Yard::new(|b| {
        b.dummy(vec3(0.0, 2.6, 0.0), 1.1, 0.0);
        b.dummy_at_rest(vec3(3.0, 0.0, 7.84), std::f32::consts::PI);
    });
    y.her.pos = vec3(0.0, 0.0, -4.0);
    let joints = |y: &Yard| y.level.ties.iter().filter_map(|t| {
        let Hold::Limb { to, .. } = t.hold else { return None };
        let place = |k: usize| {
            let (now, l) = (&y.heap.things[k], &y.level.loose[k]);
            now.pos + now.rot * (l.rot.inverse() * (t.at - l.pos))
        };
        Some(place(t.of).distance(place(to)))
    }).fold(0.0, f32::max);
    assert!(joints(&y) < 1e-4);
    for (n, k) in [(0, 0), (1, 10), (2, 1), (3, 12)] {
        let c = y.at(k);
        y.shoot(c - Vec3::Z * 2.0, c + Vec3::Z * 2.0);
        if n == 1 {
            y.heap.push(10, vec3(0.0, 4.0, -30.0), y.at(10));
        }
        for _ in 0..90 {
            y.step();
            assert!(joints(&y) < 0.06, "a seam opens by {}", joints(&y));
        }
    }
    assert!(y.level.loose.len() == 20 && y.heap.things.iter().all(|t| t.com.is_finite() && t.bounds.lo.y > -0.05));
    y.wait(25.0);
    assert_eq!(y.heap.busy(), 0, "they hang still again");
}

#[test]
fn light_things_float_and_iron_sinks() {
    let mut y = Yard::new(|b| {
        b.hull(vec3(10.0, -4.0, -20.0), vec3(30.0, -3.0, 20.0), Surface::Stone);
        for (k, w) in [Ware::Bucket(0), Ware::Plank(0), Ware::Ball(0), Ware::Cog(0)].into_iter().enumerate() {
            b.loose(w, vec3(12.0 + 3.0 * k as f32, 0.6, 0.0), 0.0, 1.0);
        }
    });
    y.sea = Some(-0.5);
    y.her.pos = vec3(8.0, 0.0, -2.0);
    (0..4).for_each(|k| { y.heap.wake(&y.level, k); });
    y.wait(16.0);
    for k in 0..3 {
        let b = y.heap.things[k].bounds;
        assert!(b.lo.y < -0.5 && b.hi.y > -0.5, "{:?} is at {b:?}", y.level.loose[k].ware);
    }
    assert!(y.heap.things[1].bounds.hi.y < -0.3, "a plank lies flat on the water");
    assert!(y.heap.things[3].bounds.hi.y < -2.4, "{:?}", y.heap.things[3].bounds);
    assert!(y.log.iter().any(|e| matches!(e, Event::Burst(Burst::Splash, p, _) if (p.y + 0.48).abs() < 0.01)));
    let awake: Vec<_> = y.heap.things.iter().zip(&y.level.loose).filter(|t| t.0.state == State::Awake).map(|(t, l)| (l.ware, t.pos, t.vel, t.spin)).collect();
    assert!(awake.is_empty(), "{awake:?}");
}

#[test]
fn what_falls_out_of_the_world_is_gone_until_it_starts_again() {
    let mut y = Yard::new(|b| { b.loose(Ware::Ball(1), vec3(9.6, 0.0, -4.0), 0.0, 1.0); });
    y.her.pos = vec3(8.4, 0.0, -4.0);
    y.walk(Vec3::X * 3.0, 0.3);
    y.wait(4.0);
    assert!(y.heap.pose(0).is_none() && y.heap.busy() == 0);
    y.heap.restore(&y.level);
    assert_eq!(y.heap.pose(0).unwrap().0, y.level.loose[0].pos);
}

/// A lift takes along what sleeps on it, and whatever loses its floor falls.
#[test]
fn they_ride_on_what_moves() {
    let mut y = Yard::new(|b| {
        b.hull(vec3(-1.0, 0.0, -1.0), vec3(1.0, 0.3, 1.0), Surface::Stone);
        b.loose(Ware::Bucket(0), vec3(0.3, 0.3, 0.2), 0.0, 1.0);
        b.loose(Ware::Box(0), vec3(-0.4, 0.3, 0.2), 0.0, 1.0);
    });
    y.her.pos = vec3(0.0, 0.0, -4.0);
    let lift = y.cols[3];
    y.step();
    for k in 0..240 {
        let h = 0.15 + 2.0 * (k as f32 / 240.0);
        if k == 120 {
            // Awake, the floor carries them as well.
            y.heap.wake(&y.level, 1);
        }
        y.ph.set_pose(lift, vec3(k as f32 * 0.005, h, 0.0), Quat::IDENTITY);
        y.step();
    }
    for k in 0..2 {
        let t = &y.heap.things[k];
        assert!((t.bounds.lo.y - 2.29).abs() < 0.03, "{k} at {:?}", t.bounds);
        assert!((t.pos.x - y.level.loose[k].pos.x - 1.2).abs() < 0.1, "{k} at {}", t.pos);
    }
    y.ph.set_enabled(lift, false);
    y.wait(3.0);
    assert!((0..2).all(|k| y.heap.pose(k).is_none_or(|p| p.0.y < 0.6)));
}

#[test]
fn stacks_fall_when_their_foot_goes() {
    let mut y = Yard::new(|b| {
        b.loose(Ware::Box(0), vec3(0.0, 0.0, 0.0), 0.0, 1.0);
        b.loose(Ware::Box(0), vec3(0.0, 0.32, 0.0), 0.1, 1.0);
        b.loose(Ware::Bucket(0), vec3(0.0, 0.64, 0.0), 0.0, 1.0);
    });
    y.her.pos = vec3(0.0, 0.0, -4.0);
    y.heap.wake(&y.level, 0);
    y.wait(2.0);
    assert!(y.at(2).y > 0.6, "woken, the pile stands");
    y.heap.wake(&y.level, 0);
    y.heap.push(0, vec3(0.0, 0.0, 30.0), y.at(0));
    y.wait(3.0);
    assert!(y.at(2).y < 0.5, "{}", y.at(2));
}

#[test]
fn only_so_many_move_at_once() {
    let mut y = Yard::new(|b| (0..60).for_each(|k| { b.loose(Ware::Box(k as u8), vec3((k % 10) as f32 * 0.7 - 3.0, 0.0, (k / 10) as f32 * 0.7), 0.0, 1.0); }));
    for most in [0, 6, 20] {
        y.heap.restore(&y.level);
        y.heap.allow(most);
        y.her.pos = vec3(-4.0, 0.0, 1.0);
        let mut top = 0;
        for n in 0..4 {
            y.stir(Rush { feet: y.her.pos, ..Default::default() }, |_, _| None, &[], &[Event::Burst(Burst::Explosion, vec3(n as f32, 0.2, 1.0), Vec3::Y)]);
            for _ in 0..40 {
                y.walk(Vec3::X * 3.0, DT * 1.5);
                top = top.max(y.heap.busy());
            }
        }
        assert!(top <= most && top * 2 >= most, "{top} of {most}");
    }
}

/// The same twice, to the last bit.
#[test]
fn the_same_input_gives_the_same_result() {
    let run = || {
        let mut y = Yard::new(|b| {
            store(b);
            b.dummy(vec3(-9.0, 2.6, -9.0), 1.1, 0.0);
            (0..8).for_each(|k| { b.loose(Ware::Jar(k), vec3(-12.0 + k as f32, 0.0, -11.0), 0.0, 1.0); });
        });
        y.her.pos = vec3(-17.0, 0.0, -17.6);
        y.walk(vec3(5.0, 0.0, 2.0), 2.0);
        y.stir(Rush { feet: y.her.pos, ..Default::default() }, |_, _| None, &[], &[Event::Burst(Burst::Explosion, vec3(-9.0, 0.2, -12.0), Vec3::Y)]);
        y.walk(vec3(-3.0, 0.0, 3.0), 1.5);
        y.shoot(vec3(-9.0, 1.0, -14.0), vec3(-9.0, 1.0, -4.0));
        y.wait(2.0);
        let poses: Vec<_> = y.heap.things.iter().map(|t| (t.state, t.pos.to_array().map(f32::to_bits), t.rot.to_array().map(f32::to_bits))).collect();
        (poses, format!("{:?}", y.log))
    };
    let (a, b) = (run(), run());
    assert!(a.0.iter().filter(|t| t.0 != State::Asleep).count() > 0 && a == b);
}

/// Whatever the levels place stands on something, outside of walls, and stays there when it wakes.
#[test]
fn the_levels_place_them_well() {
    use crate::chapter::Chapter;
    let mut bad = vec![];
    for chapter in Chapter::ALL.into_iter().chain([Chapter::Home]) {
        let mut ph = Physics::new();
        let mut w = crate::world::World::from_level(crate::world::level::build(chapter), &mut ph);
        w.tumble.allow(4000);
        let n = w.level.loose.len();
        for k in 0..n {
            // Waiting until somebody comes near, they stand where they were put.
            let l = w.level.loose[k];
            let t = &w.tumble.things[k];
            let hangs = w.level.ties.iter().any(|t| level_group(&w.level, t.of) == l.group);
            let under = t.bounds.lo.y - ph.ray(t.com, Vec3::NEG_Y, 3.0).map_or(t.com.y - 3.0, |h| h.point.y);
            let on_other = w.tumble.things.iter().enumerate().any(|(i, o)| i != k && o.bounds.grown(0.03).touches(&t.bounds) && o.com.y < t.bounds.lo.y);
            if !hangs && !on_other && under.abs() > 0.05 {
                bad.push(format!("{chapter:?}: {:?} at {} stands {under:.2} m from its floor", l.ware, l.pos));
            }
            if w.swim_surface(t.com).or_else(|| w.water.surface(t.com, &w.state)).is_some() {
                bad.push(format!("{chapter:?}: {:?} at {} stands in the water", l.ware, l.pos));
            }
        }
        let home: Vec<Vec3> = w.tumble.things.iter().map(|t| t.com).collect();
        // In small heaps, as she would meet them.
        for k in 0..n {
            if w.level.loose[k].group != k {
                continue;
            }
            w.guest = Presence { pos: home[k] + Vec3::Y * 2.5, vel: Vec3::ZERO, crouching: false };
            w.tumble.restore(&w.level);
            let mut ev = vec![];
            w.tumble(&ph, &mut ev);
            w.tumble.wake(&w.level, k);
            for _ in 0..90 {
                w.tumble(&ph, &mut ev);
            }
            let (t, l) = (&w.tumble.things[k], &w.level.loose[k]);
            let far = t.com.distance(home[k]);
            let most = if matches!(l.ware, Ware::Doll(_) | Ware::Sign(_) | Ware::Bell) { 0.25 } else { 0.12 };
            if t.state == State::Gone || far > most {
                bad.push(format!("{chapter:?}: {:?} at {} moves {far:.2} m to {} by itself", l.ware, l.pos, t.com));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
fn level_group(level: &Level, k: usize) -> usize {
    level.loose[k].group
}
