//! Every name can be answered from where its floor ends, and not from behind something.
use super::*;
use crate::world::{World, physics::Physics};

#[test]
fn the_names_are_in_sight() {
    let mut ph = Physics::new();
    let mut w = World::from_level(crate::world::level::build(Chapter::Roots), &mut ph);
    w.restore_deeds(11, &[ArchivePower, Brake], &mut ph);
    for (from, sets) in [
        (vec3(-11., F1, 130.4), Wave),
        (vec3(-10.2, F1, 128.8), Wave),
        (vec3(10.6, F2, 126.), LeafStone),
        (vec3(0.5, F1, 126.), LeafStone),
        (vec3(-2., F2, 111.3), NamesLift),
        (vec3(-11., F2, 117.), NamesLift),
    ] {
        let m = *w.marks().iter().find(|m| m.sets == sets).unwrap();
        let chest = from + Y * 1.35;
        let d = m.pos - chest;
        let hit = ph.ray(chest, d.normalize(), d.length() - m.radius.min(0.3) - 0.05);
        assert!(hit.is_none(), "{sets:?} from {from}: {hit:?}");
    }
}

/// On the rim there is ground wherever she gets to, and she gets nowhere but into the precinct.
#[test]
fn the_precinct_is_closed() {
    let mut ph = Physics::new();
    let w = World::from_level(crate::world::level::build(Chapter::Roots), &mut ph);
    drop(w);
    ph.step(1. / 60.);
    let wall = |from: Vec3, d: Vec3| ph.ray(from, d, 60.).map(|h| h.point);
    for (at, turns) in [(vec3(0., 64., 192.), 0..180), (vec3(24., 64., 166.), 0..180), (vec3(-24., 64., 166.), 0..180)] {
        for k in turns {
            let d = yaw_dir(k as f32 * 2. * PI / 180.);
            // Walk out on the ground until something stops her.
            let mut p = at + Y * 0.9;
            for _ in 0..240 {
                let q = p + d * 0.25;
                if wall(p + Y * 0.6, d).is_some_and(|h| h.distance(p + Y * 0.6) < 0.4) { break }
                if q.distance(land::WELL.with_y(q.y)) < land::WELL_RADIUS + 0.5 || land::inside(vec2(q.x, q.z)) > -6. { break }
                let Some(h) = ph.ray(q + Y * 0.8, -Y, 4.) else { panic!("nothing under {q} on the way from {at}") };
                p = h.point + Y * 0.9;
            }
            assert!(p.distance(vec3(0., p.y, 168.)) < 40., "from {at} she gets to {p}");
        }
    }
}
