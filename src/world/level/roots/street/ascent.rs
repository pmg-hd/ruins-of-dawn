//! The stair to the archive: three flights between hanging gardens, with the facade growing above them.
use super::*;

pub(super) fn build(b: &mut Builder) {
    // Foot and head of each flight along the way, and its heights.
    let flights = [(25.5, 34.1, 12., Cheek::Jaguar), (39., 47.6, 16., Cheek::Plain), (52.5, 61.1, 20., Cheek::Volute)];
    for (k, (foot, head, y, cheek)) in flights.into_iter().enumerate() {
        let k = k as i32;
        stairway(b, vec3(0., y, foot), vec3(0., y + 4., head), 9., &Stairs::new(cheek, 0.4, 80 + k));
        terrace_wall(b, &Line::new(&[vec2(12., head), vec2(-12., head)], 0., false), y, y + 4., 83 + k);
        // Walls on both sides hold the hill back.
        for s in [-1., 1.] {
            let (near, far) = (if k == 0 { 27. } else { foot - 4.9 }, head);
            let (a, c) = if s < 0. { (far, near) } else { (near, far) };
            wall(b, vec2(s * 12.3, a), vec2(s * 12.3, c), y, y + 4.9, &Wall { thick: 0.7, course: 1.15, paint: Some(Paintwork { left: 0.3, ..Paintwork::GOLD }), seed: 86 + k, ..Wall::default() });
        }
    }
    for (z0, z1, y, seed) in [(34.65, 47.3, 16., 91), (48.15, 60.8, 20., 92)] {
        let stair = Plan::rect(vec2(0., (z0 + z1) * 0.5 + 4.), vec2(5.1, (z1 - z0) * 0.5 - 0.35), 0.);
        pave(b, &Plan::rect(vec2(0., (z0 + z1) * 0.5), vec2(6.2, (z1 - z0) * 0.5), 0.), y, &Paving { size: 1.7, cut: vec![stair], ..Paving::new(Style::Flagstone, 0.45, Rim::Cut, seed) });
    }
    let stair = Plan::rect(vec2(0., 29.9), vec2(5.1, 4.1), 0.);
    pave(b, &Plan::rect(vec2(0., 29.6), vec2(11.9, 4.15), 0.), 12., &Paving { size: 1.8, cut: vec![stair, Plan::disc(flat(FORUM), 25.4)], ..Paving::new(Style::Flagstone, 0.5, Rim::Cut, 94) });
    pave(b, &Plan::rect(vec2(0., 61.83), vec2(11.4, 0.17), 0.), 24., &Paving { size: 0.8, ..Paving::new(Style::Ashlar, 0.3, Rim::Cut, 93) });
    b.start_route(vec3(0., FORUM.y, 23.));
    for (y, z) in [(12., 25.), (16., 34.8), (16., 38.4), (20., 48.4), (20., 52.), (24., 61.8)] {
        b.go(Move::Walk, vec3(0., y, z));
    }
}
