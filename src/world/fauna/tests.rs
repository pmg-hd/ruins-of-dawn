use super::*;
use crate::world::{World, level, level::build::Move, physics::Surface};

const STEP: f32 = 1.0 / 60.0;

fn world() -> (World, Physics) {
    let mut ph = Physics::new();
    let w = World::from_level(level::build(Default::default()), &mut ph);
    ph.step(STEP);
    (w, ph)
}
fn at(pos: Vec3) -> Presence {
    Presence { pos, ..Default::default() }
}
impl Fauna {
    /// All that move freely; lizards change place while they are under their stone.
    fn places(&self) -> Vec<Vec3> {
        let (birds, fliers) = (self.flocks.birds().map(|b| b.at), self.flutterers.all().map(|b| b.at));
        birds.chain(fliers).chain(self.insects.all()).chain(self.rabbits.iter().map(|r| r.at)).collect()
    }
    fn birds_near(&self, p: Vec3) -> Vec<usize> {
        self.flocks.birds().enumerate().filter(|(_, b)| b.at.distance(p) < 4.0).map(|(k, _)| k).collect()
    }
    fn birds(&self, list: &[usize]) -> Vec<Vec3> {
        let all: Vec<Vec3> = self.flocks.birds().map(|b| b.at).collect();
        list.iter().map(|k| all[*k]).collect()
    }
}
/// Steps with Kaia moving from `from` until `done` says so, and returns where she is then.
fn approach(f: &mut Fauna, ph: &Physics, from: Vec3, vel: Vec3, crouching: bool, mut done: impl FnMut(&Fauna, &[Event]) -> bool) -> Vec3 {
    let mut guest = Presence { pos: from, vel, crouching };
    for _ in 0..2400 {
        guest.pos += vel * STEP;
        let mut ev = vec![];
        f.update(STEP, &guest, Breeze::default(), ph, &mut ev);
        if done(f, &ev) {
            break;
        }
    }
    guest.pos
}
fn fluttering(ev: &[Event]) -> usize {
    ev.iter().filter(|e| matches!(e, Event::Sfx(Sfx::Flutter, _))).count()
}

#[test]
fn every_part_of_the_way_is_alive() {
    let (w, _) = world();
    let f = &w.fauna;
    let near = |z: std::ops::Range<f32>| f.places().iter().filter(|p| z.contains(&p.z)).count();
    for (z, n) in [(-20.0..30.0, 25), (30.0..56.0, 10), (56.0..100.0, 25), (100.0..150.0, 15), (150.0..200.0, 50), (200.0..375.0, 15), (375.0..430.0, 10)] {
        let found = near(z.clone());
        assert!(found >= n, "only {found} animals in {z:?}");
    }
    assert!(f.lizards.len() >= 5 && f.rabbits.len() >= 3 && f.gliders.len() >= 6, "{} {} {}", f.lizards.len(), f.rabbits.len(), f.gliders.len());
}

#[test]
fn a_flock_leaves_together_and_settles_again() {
    let (mut w, ph) = world();
    let f = &mut w.fauna;
    let home = f.flocks.birds().nth(4).unwrap().at;
    let flock = f.birds_near(home);
    let before = f.birds(&flock);
    approach(f, &ph, home - Vec3::Z * 12.0, Vec3::ZERO, false, |f, ev| {
        assert_eq!(fluttering(ev), 0, "calm birds stay");
        f.time > 10.0
    });
    let mut wings = 0;
    let end = f.time + 1.8;
    let guest = approach(f, &ph, home - Vec3::Z * 12.0, Vec3::Z * 6.0, false, |f, ev| {
        wings += fluttering(ev);
        f.time > end
    });
    assert_eq!(wings, 1, "one sound for the whole flock");
    assert!(f.birds(&flock).iter().zip(&before).all(|(a, b)| a.distance(*b) > 1.5), "somebody stayed: {before:?}");
    let end = f.time + 14.0;
    approach(f, &ph, guest, Vec3::ZERO, false, |f, _| f.time > end);
    let rest = f.birds(&flock);
    f.update(STEP, &at(guest), Breeze::default(), &ph, &mut vec![]);
    for (a, b) in f.birds(&flock).iter().zip(rest) {
        assert!(a.distance(b) < 0.06, "still in the air at {a}");
        assert!(f.flocks.perches().any(|p| p.distance(*a) < 1.0), "sits on nothing at {a}");
    }
}

#[test]
fn walking_softly_gets_closer() {
    let distance = |speed: f32, crouching: bool| {
        let (mut w, ph) = world();
        let f = &mut w.fauna;
        let birds: Vec<Vec3> = f.birds(&f.birds_near(f.flocks.birds().nth(4).unwrap().at));
        let end = approach(f, &ph, birds[0] - Vec3::Z * 14.0, Vec3::Z * speed, crouching, |_, ev| fluttering(ev) > 0);
        birds.iter().map(|b| b.distance(end)).fold(f32::MAX, f32::min)
    };
    let (run, walk, sneak) = (distance(5.2, false), distance(1.9, false), distance(1.5, true));
    assert!(run > 4.5 && walk < run - 1.5 && sneak < walk - 1.0 && sneak > 0.8, "run {run}, walk {walk}, sneak {sneak}");
}

#[test]
fn a_shot_scares_the_birds_around() {
    let (mut w, ph) = world();
    let f = &mut w.fauna;
    let home = f.flocks.birds().nth(4).unwrap().at;
    let guest = at(home + Vec3::Z * 18.0);
    f.hear(&[Event::Sfx(Sfx::StepGrass, home)]);
    let mut ev = vec![];
    f.update(STEP, &guest, Breeze::default(), &ph, &mut ev);
    assert_eq!(fluttering(&ev), 0);
    f.hear(&[Event::Sfx(Sfx::Shot, guest.pos)]);
    f.update(STEP, &guest, Breeze::default(), &ph, &mut ev);
    assert!(fluttering(&ev) > 0);
}

#[test]
fn after_a_shot_nobody_stays_startled() {
    let (_, ph) = world();
    let level = level::build(Default::default());
    let outdoors = level.route.iter().map(|l| l.from).filter(|p| p.z < 210.0 || p.z > 370.0);
    for place in outdoors.step_by(7) {
        let mut f = Fauna::new(&level, &ph);
        let mut stiff = vec![0; f.flocks.birds().count()];
        for step in 0..60 * 60 {
            if step % 1200 == 60 {
                f.hear(&[Event::Sfx(Sfx::Shot, place)]);
            }
            f.update(STEP, &at(place), Breeze::default(), &ph, &mut vec![]);
            for (n, b) in stiff.iter_mut().zip(f.flocks.birds()) {
                *n = if b.startled() { *n + 1 } else { 0 };
            }
            assert!(stiff.iter().all(|n| *n < 60), "stiff with Kaia at {place}");
        }
    }
}

/// Goes the whole way of the game and hands every step to `each`.
fn run(speed: f32, each: impl FnMut(&mut Fauna, &Presence, &Physics)) {
    let (mut w, ph) = world();
    let mut each = each;
    for leg in level::build(Default::default()).route {
        let way = leg.to - leg.from;
        let speed = if leg.how == Move::Walk { speed } else { 3.0 };
        let steps = (way.length() / speed / STEP).ceil().max(1.0);
        for k in 0..steps as i32 {
            let guest = Presence { pos: leg.from + way * (k as f32 / steps), vel: way.normalize_or_zero() * speed, crouching: false };
            each(&mut w.fauna, &guest, &ph);
        }
    }
}

#[test]
fn nobody_jumps_or_loses_a_part() {
    let mut old: Vec<Vec3> = vec![];
    let (mut step, mut before) = (0, Vec3::ZERO);
    run(6.0, |f, guest, ph| {
        let unseen: Vec<bool> = f.flocks.birds().map(|b| b.gone()).collect();
        f.update(STEP, guest, Breeze::default(), ph, &mut vec![]);
        let now = f.places();
        // Between two legs of the way she is put somewhere else, and the flowers around her spring back at once.
        let moved = std::mem::replace(&mut before, guest.pos).distance(guest.pos) > 0.3;
        for (k, (a, b)) in now.iter().zip(&old).enumerate().filter(|(k, _)| !moved && !unseen.get(*k).is_some_and(|u| *u)) {
            // She runs right through a flower: it bends to the other side at once, with the bee on it.
            let swept = a.with_y(guest.pos.y).distance(guest.pos) < 1.0 && a.distance(*b) < 0.9;
            assert!(a.is_finite() && (swept || a.distance(*b) < 0.3), "animal {k} from {b} to {a}");
        }
        old = now;
        step += 1;
        if step % 20 == 0 {
            let mut frame = Frame { camera: Camera { eye: guest.pos + Vec3::Y * 2.0, target: guest.pos + yaw_dir(step as f32) * 9.0, ..Default::default() }, ..Default::default() };
            f.draw(&mut frame);
            assert!(frame.draws.iter().all(|d| d.xf.is_finite()) && frame.particles.iter().all(|p| p.pos.is_finite()), "broken at {}", guest.pos);
        }
    });
}

/// Something solid between `a` and `b`, and not just an edge that a bird brushes past.
fn blocked(ph: &Physics, a: Vec3, b: Vec3) -> bool {
    let dir = (b - a).normalize_or_zero();
    let side = dir.any_orthonormal_vector() * 0.05;
    let around = [side, -side, dir.cross(side), -dir.cross(side)];
    ph.ray(a, dir, a.distance(b)).is_some() && around.iter().all(|gap| ph.ray(a + *gap - dir * 0.15, dir, a.distance(b) + 0.3).is_some())
}

#[test]
fn birds_fly_around_the_walls() {
    for speed in [1.9, 3.6, 5.2] {
        let mut old: Vec<Option<Vec3>> = vec![];
        run(speed, |f, guest, ph| {
            f.update(STEP, guest, Breeze::default(), ph, &mut vec![]);
            let now: Vec<Option<Vec3>> = f.flocks.birds().map(|b| b.aloft().then_some(b.at + Vec3::Y * 0.08)).collect();
            for (a, b) in old.iter().zip(&now).filter_map(|(a, b)| Some(((*a)?, (*b)?))) {
                assert!(!blocked(ph, a, b), "through a wall at {b}, with Kaia at {}", guest.pos);
            }
            old = now;
        });
    }
}

#[test]
fn every_bird_has_a_place_of_its_own() {
    let mut step = 0;
    run(6.0, |f, guest, ph| {
        f.update(STEP, guest, Breeze::default(), ph, &mut vec![]);
        step += 1;
        if step % 30 == 0 {
            let seated: Vec<Vec3> = f.flocks.birds().filter(|b| b.seated()).map(|b| b.at).collect();
            for (k, a) in seated.iter().enumerate() {
                assert!(seated[..k].iter().all(|b| a.distance(*b) > 0.2), "two birds at {a}");
            }
        }
    });
}

#[test]
fn rabbits_graze_on_earth_and_rustle_in_the_grass() {
    let (mut w, ph) = world();
    let f = &mut w.fauna;
    for k in 0..f.rabbits.len() {
        let home = f.rabbits[k].at;
        let ground = |p: Vec3| ph.ray(p + Vec3::Y * 0.5, Vec3::NEG_Y, 2.0).map(|h| h.surface);
        approach(f, &ph, home + Vec3::X * 25.0, Vec3::ZERO, false, |f, _| {
            assert_eq!(ground(f.rabbits[k].at), Some(Surface::Grass), "rabbit {k} at {}", f.rabbits[k].at);
            false
        });
        let from = f.rabbits[k].at - Vec3::X * 14.0;
        let mut heard = 0;
        let end = f.time + 6.0;
        approach(f, &ph, from, Vec3::X * 5.2, false, |f, ev| {
            for at in ev.iter().filter_map(|e| if let Event::Sfx(Sfx::Rustle, at) = e { Some(*at) } else { None }).filter(|p| p.distance(home) < 20.0) {
                heard += 1;
                assert!(f.rabbits.iter().any(|r| r.at == at && r.in_the_grass()), "rustles on bare ground at {at}");
            }
            f.time > end
        });
        assert!(heard > 0, "rabbit {k} did not flee");
    }
}

#[test]
fn the_same_way_gives_the_same_animals() {
    let film = || {
        let (mut w, ph) = world();
        approach(&mut w.fauna, &ph, Vec3::ZERO, Vec3::Z * 5.0, false, |f, _| f.time > 6.0);
        w.fauna.places()
    };
    assert_eq!(film(), film());
}

/// cargo test fauna -- --ignored --nocapture cost
#[test]
#[ignore = "measures time"]
fn cost() {
    let measure = || {
        let mut times = vec![];
        run(6.0, |f, guest, ph| {
            let t = std::time::Instant::now();
            f.update(STEP, guest, Breeze::default(), ph, &mut vec![]);
            times.push(t.elapsed().as_secs_f32() * 1e3);
        });
        times
    };
    // Every run is the same: the fastest of each step is the one without other programs in between.
    let mut times = measure();
    for _ in 0..3 {
        times.iter_mut().zip(measure()).for_each(|(a, b)| *a = a.min(b));
    }
    let mean = times.iter().sum::<f32>() / times.len() as f32;
    times.sort_by(f32::total_cmp);
    println!("{} steps: mean {mean:.4} ms, 99 % {:.4} ms, worst {:.4} ms", times.len(), times[times.len() * 99 / 100], times[times.len() - 1]);
}
