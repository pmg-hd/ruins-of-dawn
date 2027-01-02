use super::*;
use feeder::{BALANCED, NOTES, index, turn, wind};
use std::collections::VecDeque;

#[test]
fn a_saved_pickup_still_names_the_same_sun_or_supply() {
    let level = crate::world::level::build(Chapter::Canopy);
    let original = [
        (Pickup::Secret, forest::MILL_SUN + Y * 0.67),
        (Pickup::Secret, forest::VIOLET_SUN + Y * 0.67),
        (Pickup::Medkit, K - Z * 4. + Y * 0.55),
    ];
    for (id, expected) in original.into_iter().enumerate() {
        let item = &level.items[id];
        assert_eq!((item.kind, item.pos), expected, "Run::taken[{id}]");
    }
}

/// All dials and transfer handles are reversible, or have a way to
/// recover. A player should never have to reload to reset a feeder.
fn closing<const N: usize>(
    initial: [u8; N],
    complete: impl Fn([u8; N]) -> bool,
    tap: impl Fn(&mut [u8; N], usize),
) -> (usize, usize) {
    let mut seen = BTreeSet::from([initial]);
    let mut queue = VecDeque::from([(initial, 0)]);
    let mut shortest = None;
    let mut won = BTreeSet::new();
    while let Some((p, t)) = queue.pop_front() {
        if complete(p) {
            shortest.get_or_insert(t);
            won.insert(p);
            continue;
        }
        for i in 0..3 {
            let mut q = p;
            tap(&mut q, i);
            if seen.insert(q) {
                queue.push_back((q, t + 1));
            }
        }
    }
    loop {
        let n = won.len();
        for &p in &seen {
            if (0..3).any(|i| {
                let mut q = p;
                tap(&mut q, i);
                won.contains(&q)
            }) {
                won.insert(p);
            }
        }
        if won.len() == n {
            break;
        }
    }
    assert_eq!(seen, won, "unrecoverable valve positions");
    (won.len(), shortest.expect("no solution"))
}

#[test]
fn six_turns_reach_the_marks_from_every_distribution() {
    let r = Rain::default();
    assert_eq!(
        closing(
            r.loads,
            |q| q == BALANCED,
            |q, i| {
                let pulled = wind(q, i);
                assert_eq!(q.iter().sum::<u8>(), 6);
                assert!(pulled || q[i] == 0);
            }
        ),
        (28, 5)
    );
    for i in 0..3 {
        assert_eq!(index((i as f32 - 1.) * 3.32), i);
    }
}
#[test]
fn a_turn_at_the_lower_winch_moves_the_same_rope_as_the_upper_gauge() {
    let mut r = Rain::default();
    let control = Device {
        prompt: "prompt.rain_wind",
        needs: Some(Weir),
        sets: Some(Tension),
    };
    let mut flags = BTreeSet::new();
    let mut ev = Vec::new();
    assert!(!r.operate(control, tackle::WINCH, &mut flags, &mut ev));
    assert_eq!(r.loads, [5, 1, 0]);
    flags.insert(Weir);
    let other = C - X * 4.15;
    for (step, (point, expected)) in [
        (tackle::WINCH, [4, 2, 0]),
        (tackle::WINCH, [3, 3, 0]),
        (tackle::WINCH, [2, 4, 0]),
        (other, [2, 3, 1]),
        (other, [2, 2, 2]),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(r.operate(control, point, &mut flags, &mut ev), step == 4);
        assert_eq!(r.loads, expected);
        r.tick(0.861, point, &flags, &mut ev);
        assert_eq!(r.knots, expected.map(f32::from));
    }
    assert!(flags.contains(&Tension));
    assert!(!r.operate(control, tackle::WINCH, &mut flags, &mut ev));
    assert_eq!(r.loads, BALANCED);
    let mut saved = Rain::default();
    saved.restore(&flags);
    assert_eq!(saved.knots, r.knots);
}

#[test]
fn all_sixty_four_channel_positions_drain() {
    assert_eq!(
        closing(Rain::default().turns, |q| q == [0; 3], turn),
        (64, 7)
    );
}
#[test]
fn the_float_requires_six_valve_operations() {
    let (_, n) = closing(
        [0, 0],
        |q| q[0] == 4,
        |q, i| {
            measures::valve(q, i);
            assert!(q[0] <= 5 && q[1] <= 3);
        },
    );
    assert_eq!(n, 6);
}
#[test]
fn a_missed_beat_replays_the_pattern_but_does_not_advance() {
    let mut r = Rain::default();
    let mut f = BTreeSet::from([Perch]);
    let drum = Device {
        prompt: "prompt.rain_strike",
        needs: Some(Perch),
        sets: Some(Beat),
    };
    let tap = |r: &mut Rain, f: &mut BTreeSet<Flag>, i: usize| {
        r.operate(drum, O + X * (i as f32 - 1.) * 3.32, f, &mut Vec::new())
    };
    assert!(!tap(&mut r, &mut f, NOTES[0]));
    assert!(!tap(&mut r, &mut f, NOTES[2]));
    assert!(r.demo.is_some() && r.struck == 0);
    assert!(!f.contains(&Beat));
    for (j, note) in NOTES.into_iter().enumerate() {
        assert_eq!(tap(&mut r, &mut f, note), j + 1 == NOTES.len());
    }
    assert!(f.contains(&Beat));
    assert!(!tap(&mut r, &mut f, 0));
}
#[test]
fn checkpoints_restore_only_latched_repairs() {
    let mut r = Rain::default();
    for n in 0..16 {
        let f: BTreeSet<_> = [Tension, ForkSet, Reed, Beat]
            .into_iter()
            .enumerate()
            .filter_map(|(i, k)| (n & (1 << i) != 0).then_some(k))
            .collect();
        r.restore(&f);
        r.tick(1. / 60., B, &f, &mut Vec::new());
        assert_eq!(r.knots == [2.; 3], f.contains(&Tension));
        assert_eq!(r.angles == [0.; 3], f.contains(&ForkSet));
        assert_eq!(r.depth == [4., 3.], f.contains(&Reed));
        assert_eq!(r.struck == NOTES.len(), f.contains(&Beat));
    }
}
#[test]
fn the_seed_needs_to_be_planted_and_the_crown_only_fires_once() {
    let mut r = Rain::default();
    let mut ev = Vec::new();
    let mut f = BTreeSet::new();
    let plant = Device {
        prompt: "prompt.rain_bloom",
        needs: Some(BronzeSeed),
        sets: None,
    };
    r.operate(plant, FLOWER, &mut f, &mut ev);
    assert!(!r.looking());
    f.insert(BronzeSeed);
    r.operate(plant, FLOWER, &mut f, &mut ev);
    r.tick(2., FLOWER, &f, &mut ev);
    r.operate(plant, FLOWER, &mut f, &mut ev);
    assert!(r.passage().unwrap().transform_point3(Vec3::ZERO).y > 0.);
    r.tick(6., FLOWER, &f, &mut ev);
    assert!(r.looking());
    assert!(!ev.iter().any(|e| matches!(e, Event::RelicTaken)));
    for _ in 0..3 {
        r.tick(3., FLOWER, &f, &mut ev);
    }
    assert_eq!(
        ev.iter().filter(|e| matches!(e, Event::RelicTaken)).count(),
        1
    );
    assert!(r.passage().is_none());
}

#[test]
fn a_full_turn_restores_the_flow_direction() {
    let mut r = Rain::default();
    let f = BTreeSet::new();
    for first in 0..4 {
        for i in 0..3 {
            r.angles = [first as f32; 3];
            r.turns = [first; 3];
            // One real pull exercises the same interpolation in both directions.
            let at = E + X * (i as f32 - 1.) * 3.32;
            let mut keys = f.clone();
            let mut ev = vec![];
            r.operate(
                Device {
                    prompt: "prompt.rain_channel",
                    needs: None,
                    sets: Some(ForkSet),
                },
                at,
                &mut keys,
                &mut ev,
            );
            for _ in 0..37 {
                r.tick(1. / 60., at, &keys, &mut ev);
            }
            assert_eq!(r.angles, r.turns.map(f32::from));
        }
    }
}

/// Everything that stands badly, in one list. The last lines are the landings for the sheet.
#[test]
#[ignore = "prints faults of the ground and the landings of the sheet"]
fn faults_and_landings() {
    use crate::world::{Watch, level::build::Move};
    let mut ph = crate::world::physics::Physics::new();
    let mut w = crate::world::World::from_level(super::super::build(Chapter::Canopy), &mut ph);
    w.restore(w.checkpoints.len() as u32 - 1, &mut ph);
    w.open_everything(&mut ph);
    ph.step(1. / 60.);
    let ground = |p: Vec3| ph.ray(p + Y * 0.6, -Y, 30.).map_or(f32::MIN, |h| h.point.y);
    let free = |p: Vec3, up: f32| ph.capsule_free(p + Y * up, 0.5, 1.5);
    for v in &w.walls {
        let foot = v.center - Y * v.half_h + v.normal * 0.5;
        let top = v.center + Y * v.half_h - v.normal * 0.6;
        if foot.y - ground(foot) > 2.5 || v.top_exit && (ground(top) - top.y).abs() > 0.15 {
            println!("vines {} half {:.2}: ground {:.2} at the foot {foot:.2}, {:.2} on top", v.center, v.half_h, ground(foot), ground(top));
        }
    }
    for v in w.walls.iter().filter(|v| v.top_exit) {
        let n = (v.half_h * 2. / 0.3) as i32;
        let shut: Vec<_> = (0..n).map(|k| v.center + v.normal * 0.5 + Y * (k as f32 * 0.3 - v.half_h + 0.1)).filter(|p| { let n = (v.half_w / 0.3) as i32; (-n..=n).all(|u| !ph.capsule_free(*p + Y.cross(v.normal) * (u as f32 * 0.3), 0.3, 1.5)) }).map(|p| p.y).collect();
        if let (Some(a), Some(b)) = (shut.first(), shut.last()) {
            println!("vines {:.2} facing {:.1}, half {:.2}: blocked between {a:.1} and {b:.1}", v.center, v.normal, v.half_h);
        }
    }
    for s in &w.spawns {
        let y = ground(s.pos);
        if (y - s.pos.y).abs() > 0.3 || !free(s.pos.with_y(y), 0.5) {
            println!("{:?} zone {} at {:.2}: ground {y:.2}", s.kind, s.zone, s.pos);
        }
    }
    for (k, watch) in &w.watches {
        let Watch::Round(a, b) = watch else { continue };
        let bad: Vec<_> = (0..=20).map(|k| a.lerp(*b, k as f32 / 20.)).filter(|p| !free(*p, 0.5)).collect();
        if !bad.is_empty() {
            println!("round {k} {a:.2} {b:.2}: {} blocked from {:.2}, ground {:.2}", bad.len(), bad[0], ground(bad[0]));
        }
    }
    for l in w.level.route.iter().filter(|l| l.how == Move::Walk) {
        for k in 0..=20 {
            let p = l.from.lerp(l.to, k as f32 / 20.);
            if (ground(p) - p.y).abs() > 0.4 {
                println!("walk {:.1} {:.1}: {:.2} at {p:.2}", l.from, l.to, ground(p));
                break;
            }
        }
    }
    for i in &w.level.items {
        let y = ground(i.pos);
        if !(0.2..1.6).contains(&(i.pos.y - y)) {
            println!("item at {:.2}: ground {y:.2}", i.pos);
        }
    }
    for (_, t) in &w.level.thickets {
        let bad: Vec<_> = t.reeds.iter().map(|r| r.foot()).filter(|p| {
            let hit = ph.ray(*p + Y, -Y, 3.);
            hit.is_none_or(|h| (h.point.y - p.y).abs() > 0.2 || h.surface != Surface::Grass)
                || (0..8).any(|k| { let a = k as f32 * PI / 4.; ground(*p + vec3(a.sin(), 0., a.cos())) < -99. })
        }).collect();
        println!("reeds at {:.2}: {} of {} bad, density {:.2}, {:?}", t.center, bad.len(), t.reeds.len(), t.density(t.center), bad.first());
    }
    for c in &w.checkpoints {
        let y = ground(c.pos);
        println!("landing [{}, {}, {}]{}", c.pos.x, c.pos.y, c.pos.z, if (y - c.pos.y).abs() > 0.1 || !ph.capsule_free(c.pos + Y * 0.06, 0.3, 1.7) { format!(" BAD ground {y:.2}") } else { String::new() });
    }
}

/// `PROBE="x,y,z>x,y,z;..."`: what a body would meet on the straight way between two points.
#[test]
#[ignore = "looks for what stands in the way"]
fn probe() {
    let mut ph = crate::world::physics::Physics::new();
    let mut w = crate::world::World::from_level(super::super::build(Chapter::Canopy), &mut ph);
    w.open_everything(&mut ph);
    ph.step(1. / 60.);
    for line in std::env::var("PROBE").unwrap().split(';') {
        let p: Vec<Vec3> = line.split('>').map(|p| { let v: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect(); vec3(v[0], v[1], v[2]) }).collect();
        let d = p[1] - p[0];
        let hit = ph.ray(p[0], d.normalize(), d.length());
        println!("{line}: {:?}, ground below {:.2} and terrain {:.2}", hit.map(|h| (h.point, h.normal, h.surface, h.col)),
            ph.ray(p[0], -Y, 60.).map_or(-99., |h| h.point.y), valley::stand(vec2(p[0].x, p[0].z)).y);
    }
}
