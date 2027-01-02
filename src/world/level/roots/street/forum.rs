//! The round square where all ways of the city meet.
use super::*;

/// The lanes to the quarters: where each leaves the square, which way it goes, and its colours. Water, wind, garden, ball court.
pub(super) const LANES: [(Vec2, Vec2, Dye, Vec3); 4] = [
    (vec2(25.4, -8.4), vec2(0.958, -0.287), Dye::Bands(silk::INDIGO, silk::UNDYED), TURQUOISE),
    (vec2(-25.4, -10.6), vec2(-0.928, -0.371), Dye::Bands(silk::SAFFRON, silk::UNDYED), OCHRE),
    (vec2(18.9, 19.5), vec2(0.524, 0.852), Dye::Bands(silk::VERDIGRIS, silk::SAFFRON), vec3(0.42, 0.62, 0.32)),
    (vec2(-18.8, 19.5), vec2(-0.504, 0.864), Dye::Bands(silk::MADDER, silk::UNDYED), TERRACOTTA),
];

pub(super) fn at(bearing: f32, r: f32) -> Vec3 {
    let a = bearing.to_radians();
    FORUM + vec3(a.sin(), 0., a.cos()) * r
}

pub(super) fn build(b: &mut Builder) {
    let c = flat(FORUM);
    // Rings of stone, each of its own kind.
    pave(b, &Plan::ring(c, 9.35, 14.6), FORUM.y, &Paving { size: 1.1, ..Paving::new(Style::Mosaic, 0.3, Rim::Kerb, 51) });
    pave(b, &Plan::ring(c, 14.6, 21.), FORUM.y, &Paving { size: 1.8, ..Paving::new(Style::Radial, 0.35, Rim::Cut, 52) });
    let foot = Plan::rect(vec2(0., -27.5), vec2(5.7, 3.), 0.);
    pave(b, &Plan::ring(c, 21., 25.4), FORUM.y, &Paving { size: 2., cut: vec![foot.clone(), Plan::rect(vec2(0., 27.), vec2(5.7, 2.), 0.)], ..Paving::new(Style::Flagstone, 0.4, Rim::Cut, 53) });
    let disc = Plan::disc(c, 25.4);
    for s in [-1., 1.] {
        pave(b, &Plan::rect(vec2(s * 13.6, -28.6), vec2(7.6, 4.3), 0.), FORUM.y, &Paving { size: 1.9, cut: vec![disc.clone()], ..Paving::new(Style::Flagstone, 0.5, Rim::Cut, 54 + s as i32) });
    }
    // Covered walks under the terrace; their roofs are its balconies.
    walk(b, -20.6, 61);
    walk(b, 7., 62);
    // The two halls that look at each other across the square.
    for (x, z, paint, seed) in [(26., 6., Paintwork::BLUE, 13), (-26.2, 5.2, Paintwork::GOLD, 11)] {
        let p = vec3(x, FORUM.y, z);
        let yaw = dir_yaw(FORUM - p);
        house(b, &House { roof: Roof::Comb, windows: vec![(Side::Front, -3.2, 0), (Side::Front, 3.2, 0)], furnished: false, paint, ..House::new(p, yaw, vec2(9.4, 6.4), 1, seed) });
    }
    for (k, (p, d, _, tint)) in LANES.into_iter().enumerate() {
        let side = d.perp();
        let gate = p + d * 2.2;
        let y = land::ground(gate.x, gate.y) + 0.06;
        let coat = Paintwork { wall: tint, base: LIMEWASH, line: BONE, dado: 0.7, left: 0.85 };
        let door = Opening { along: 4.6, width: 6.1, sill: 0., head: 4.7, shape: Head::Arch };
        wall(b, gate + side * 4.6, gate - side * 4.6, y - 0.1, y + 6.4, &Wall { thick: 1., openings: vec![door], paint: Some(coat), seed: 70 + k as i32, ..Wall::default() });
    }
    for a in [172., -172., 109.8 - 24., -87.] {
        plain::fire(b, at(a, if a.abs() > 90. { 22.4 } else { 16.2 }), 1.4);
    }
    company(b);
    hidden(b);
}

/// Covered walk below the terrace, 13.6 m long from `x` on. Its roof belongs to the terrace.
fn walk(b: &mut Builder, x: f32, seed: i32) {
    const LONG: f32 = 13.6;
    let (front, back, top) = (-29.6, -33.4, TERRACE - 0.03);
    for k in 0..5 {
        plain::column(b, vec3(x + 0.6 + 3.1 * k as f32, FORUM.y, front - 0.55), 0.36, 3.3, false, seed * 5 + k);
    }
    let mid = vec3(x + LONG * 0.5, 0., (front + back) * 0.5);
    b.show_at(Mat::Plaster, Frame3::at(vec3(mid.x, FORUM.y + 3.44, front - 0.55)), vec3(LONG * 0.5, 0.15, 0.3), LIMEWASH * 0.92);
    for k in 0..10 {
        let p = vec3(x + LONG * (k as f32 + 0.5) / 10., FORUM.y + 3.66, mid.z - 0.1);
        b.show_at(Mat::Wood, Frame3::at(p), vec3(0.1, 0.085, 1.85), vec3(0.9, 0.74, 0.56) * (0.85 + 0.2 * terrain::hash(k, seed, 4)));
    }
    b.show_at(Mat::Plaster, Frame3::at(mid.with_y(top - 0.11)), vec3(LONG * 0.5 + 0.1, 0.1, 1.95), LIMEWASH);
    b.hull(vec3(x - 0.1, FORUM.y + 3.3, back), vec3(x + LONG + 0.1, top, front + 0.08), Surface::Stone);
    pave(b, &Plan::rect(vec2(mid.x, mid.z), vec2(LONG * 0.5, 1.84), 0.), top + 0.02, &Paving { size: 1.7, ..Paving::new(Style::Ashlar, 0.3, Rim::Cut, seed) });
}

/// Once two streams run the watch of the other quarters gathers here. Nothing holds her back: she may fight or go on.
fn company(b: &mut Builder) {
    use SpawnKind::{Archer, Cub, Warrior};
    const FIRST: u32 = 43;
    for (kind, p, wave) in [
        (Warrior, at(75., 18.), 0),
        (Warrior, at(-77., 18.), 0),
        (Archer, vec3(13., 15.97, -31.4), 0),
        (Cub, at(158., 15.), 1),
        (Cub, at(20., 17.), 1),
        (Archer, vec3(-13., 15.97, -31.4), 1),
        (Warrior, at(-6., 20.), 1),
    ] {
        b.spawn(kind, p, dir_yaw(FORUM - p), FIRST + wave);
    }
    let zone = Aabb::new(FORUM + vec3(-16., -1., -13.), FORUM + vec3(16., 6., 15.));
    b.level.fight_locks.insert(b.level.encounters.len(), STREAMS);
    b.level.encounters.push(Encounter { zone, waves: vec![FIRST, FIRST + 1], seals: None, won: FORUM_WON });
    b.item(Pickup::Medkit, vec3(18.6, FORUM.y + 0.55, -31.6));
}

/// At the dark end of the covered walk a painted wall only shows its picture to her lamp, and then lets her in.
fn hidden(b: &mut Builder) {
    let (x, y, z) = (-20.9, FORUM.y, -31.5);
    let door = Opening { along: 1.95, width: 1.5, sill: 0., head: 2.5, shape: Head::Soft };
    wall(b, vec2(x, -33.45), vec2(x, -29.5), y, y + 3.78, &Wall { thick: 0.5, top: Top::Coping, openings: vec![door], paint: Some(Paintwork { left: 0.7, ..Paintwork::BLUE }), seed: 190, ..Wall::default() });
    // The room behind it.
    wall(b, vec2(-24.6, -29.4), vec2(x + 0.25, -29.4), y, y + 3.9, &Wall { thick: 0.6, seed: 191, ..Wall::default() });
    wall(b, vec2(-24.6, -33.3), vec2(-24.6, -29.1), y, y + 3.9, &Wall { thick: 0.6, seed: 192, ..Wall::default() });
    wall(b, vec2(x + 0.2, -33.75), vec2(-24.9, -33.75), y, y + 3.9, &Wall { thick: 0.6, seed: 194, ..Wall::default() });
    block(b, Mat::Plaster, vec3(-22.9, y + 3.6, -31.5), 0., vec3(1.9, 0.14, 2.2), LIMEWASH * 0.9, Surface::Stone);
    pave(b, &Plan::rect(vec2(-22.7, -31.5), vec2(1.65, 1.95), 0.), y, &Paving { size: 0.8, ..Paving::new(Style::Ashlar, 0.3, Rim::Cut, 193) });
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Plaster);
    g.tint = TURQUOISE * 0.8;
    g.bevel_box(Frame3::at(Vec3::ZERO), vec3(0.13, 1.27, 0.74), 0.02);
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Gold);
    for h in [-0.97, 0.97] { g.bevel_box(Frame3::at(Y * h), vec3(0.15, 0.05, 0.7), 0.015); }
    heights::moving(b, m, vec3(x - 0.02, y + 1.28, z), vec3(0.13, 1.27, 0.74), Quat::IDENTITY, Y * -2.75, PAINTING);
    b.level.marks.push(Mark { pos: vec3(x + 0.14, y + 1.35, z), radius: 0.55, how: How::Lamp, needs: None, sets: PAINTING, facing: X, hint: None });
    b.gems(vec3(-22., y, -32.4), vec3(-23.8, y, -32.4), 4, 0.);
    b.gems(vec3(-22., y, -30.6), vec3(-23.8, y, -30.6), 4, 0.);
    b.item(Pickup::Medkit, vec3(-23.8, y + 0.55, -31.5));
    plain::fire(b, vec3(-17.6, y, -28.4), 1.3);
}

#[cfg(test)]
pub(super) fn parts() -> Vec<(&'static str, fn(&mut Builder))> {
    vec![("f build", build), ("f hidden", hidden)]
}
