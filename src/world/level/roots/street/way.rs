//! From the gate of the city down to the forum: the landing, the square of the watch and the quiet terrace.
use super::*;

/// Depth of the square behind its walls, and how high those stand: nothing she can climb on reaches within her grasp of their top.
const SIDE: f32 = 21.5;
const CREST: f32 = 32.5;
/// Front of the houses on both sides.
const FRONT: f32 = 13.6;
/// Middle of the houses on both sides, along the way.
const NORTH: f32 = -70.3;
const SOUTH: f32 = -56.6;

/// Houses on the left and on the right look at each other.
const EAST_WARDS: f32 = FRAC_PI_2;
const WEST_WARDS: f32 = -FRAC_PI_2;

pub(super) fn build(b: &mut Builder) {
    landing(b);
    walls(b);
    let whole = b.area;
    b.area = Area::Ward(1);
    square(b);
    houses(b);
    b.area = whole;
    terrace(b);
    fight(b);
    cell(b);
    route(b);
}

fn landing(b: &mut Builder) {
    let floor = Paving { size: 1.5, ..Paving::new(Style::Flagstone, 0.4, Rim::Cut, 11) };
    pave(b, &Plan::rect(vec2(0., -81.15), vec2(20.9, 3.6), 0.), LANDING, &floor);
    pave(b, &Plan::rect(vec2(0., -85.4), vec2(3.15, 0.65), 0.), LANDING, &Paving { style: Style::Ashlar, ..floor });
    terrace_wall(b, &Line::new(&[vec2(-21.6, -77.), vec2(21.6, -77.)], 0., false), SQUARE, LANDING, 21);
    stairway(b, vec3(0., SQUARE, -66.2), vec3(0., LANDING, -77.), 9., &Stairs::new(Cheek::Jaguar, 0.35, 2));
    for s in [-1., 1.] {
        balustrade(b, vec3(s * 5.6, LANDING, -77.45), vec3(s * 12.4, LANDING, -77.45), 3);
    }
}

/// What closes the square in.
fn walls(b: &mut Builder) {
    let coat = Paintwork { left: 0.34, ..Paintwork::RED };
    let d = Wall { thick: 1.2, course: 1.35, batter: 0.012, paint: Some(coat), rough: 0.9, seed: 31, ..Wall::default() };
    wall(b, vec2(-SIDE - 0.6, -47.2), vec2(-SIDE - 0.6, -85.8), SQUARE, CREST, &d);
    wall(b, vec2(SIDE + 0.6, -85.8), vec2(SIDE + 0.6, -47.2), SQUARE, CREST, &Wall { seed: 32, ..d.clone() });
    // Towards the gate of the city.
    let door = Opening { along: SIDE, width: 6.4, sill: 0., head: 5.2, shape: Head::Arch };
    wall(b, vec2(-SIDE, -85.2), vec2(SIDE, -85.2), LANDING, CREST, &Wall { thick: 1., openings: vec![door], seed: 33, ..d.clone() });
    bronze::gate(b, vec3(0., LANDING, -85.2), 0., &[0.], 6.4, 5.2, StreetWon, Some(StreetSealed));
    // Towards the forum: three arches, low enough to see the palms over them.
    let arches = [2.5, 6.9, 11.3].map(|along| Opening { along, width: 3.2, sill: 0., head: 4.6, shape: Head::Arch }).to_vec();
    wall(b, vec2(6.9, -47.9), vec2(-6.9, -47.9), SQUARE, 26.6, &Wall { thick: 1., course: 0.55, openings: arches, paint: Some(Paintwork { left: 0.6, ..Paintwork::BLUE }), seed: 34, ..d.clone() });
    bronze::gate(b, vec3(0., SQUARE, -47.9), 0., &[-4.4, 0., 4.4], 3.2, 4.6, StreetWon, None);
    for (a, c, seed) in [(SIDE + 0.6, 6.9, 35), (-6.9, -SIDE - 0.6, 36)] {
        wall(b, vec2(a, -47.9), vec2(c, -47.9), SQUARE, CREST, &Wall { thick: 1.1, seed, ..d.clone() });
    }
}

fn square(b: &mut Builder) {
    let sun = Plan::disc(vec2(0., -57.2), 4.8);
    pave(b, &sun, SQUARE, &Paving { sign: Motif::Jaguar, ..Paving::new(Style::Mosaic, 0.3, Rim::Kerb, 3) });
    let field = Plan::rect(vec2(0., -62.1), vec2(13.45, 14.8), 0.);
    let stair = Plan::rect(vec2(0., -71.6), vec2(5.1, 5.4), 0.);
    pave(b, &field, SQUARE, &Paving { size: 1.9, cut: vec![sun, stair], ..Paving::new(Style::Flagstone, 0.45, Rim::Cut, 5) });
    // Cover between the stair and the arches, never in one line.
    for (a, c, seed) in [
        (vec2(-7.6, -61.9), vec2(-5.1, -62.6), 41),
        (vec2(5.4, -60.9), vec2(7.9, -61.5), 42),
        (vec2(-8.8, -53.2), vec2(-6.6, -52.2), 43),
        (vec2(6.2, -52.9), vec2(8.6, -53.5), 44),
    ] {
        low_wall(b, a, c, SQUARE, 1.05, seed);
    }
    for (x, z, yaw, sign) in [(-3.4, -50.6, PI, Motif::Spiral), (3.4, -50.6, PI, Motif::Hand)] {
        stela(b, vec3(x, SQUARE, z), yaw, 2.3, 0.05, sign, x as i32);
    }
}

fn houses(b: &mut Builder) {
    let at = |s: f32, z: f32| vec3(s * 17.6, SQUARE, z);
    // North west: two storeys, a stair inside, and a balcony over the square.
    let d = House::new(at(-1., NORTH), EAST_WARDS, vec2(9., 8.), 2, 4);
    house(b, &House { stairs: Climb::Inside, windows: vec![(Side::Front, -2.9, 0), (Side::Front, 2.9, 0), (Side::Front, -2.9, 1), (Side::Front, 2.9, 1), (Side::Right, 1.2, 1), (Side::Left, 1.4, 1)], gates: vec![(Side::Front, 0., 1)], paint: Paintwork::RED, ..d });
    // North east: a great root has broken it open.
    house(b, &House { roof: Roof::Collapsed, windows: vec![(Side::Front, -2.8, 0), (Side::Front, 2.8, 0), (Side::Right, 0.6, 1)], gates: vec![(Side::Left, 0.8, 1)], ruin: 0.7, furnished: false, paint: Paintwork::BLUE, ..House::new(at(1., NORTH), WEST_WARDS, vec2(9., 8.), 2, 2) });
    // South west, and south east with a stair to its roof.
    house(b, &House { windows: vec![(Side::Front, -3., 0), (Side::Front, 3., 0), (Side::Left, 0.5, 0)], paint: Paintwork::GOLD, ..House::new(at(-1., SOUTH), EAST_WARDS, vec2(9., 8.), 1, 8) });
    house(b, &House { stairs: Climb::Outside(Side::Right), windows: vec![(Side::Front, -3., 0), (Side::Front, 3., 0)], paint: Paintwork::RED, ..House::new(at(1., SOUTH), WEST_WARDS, vec2(9., 8.), 1, 7) });

    // The balcony on its posts.
    let floor = SQUARE + STOREY;
    block(b, Mat::Wood, vec3(-FRONT + 0.95, floor - 0.2, NORTH), 0., vec3(0.8, 0.09, 4.3), vec3(0.9, 0.74, 0.58), Surface::Wood);
    for z in [-4.05, -1.35, 1.35, 4.05] {
        let p = vec3(-FRONT + 1.6, SQUARE, NORTH + z);
        block(b, Mat::Wood, p, 0., vec3(0.09, (STOREY - 0.2) * 0.5, 0.09), vec3(0.74, 0.56, 0.42), Surface::Wood);
    }
    let rail = vec3(-FRONT + 1.68, floor - 0.02, NORTH);
    block(b, Mat::Wood, rail + Y * 0.86, 0., vec3(0.05, 0.05, 4.3), vec3(0.8, 0.62, 0.46), Surface::Wood);
    for k in 0..=14 {
        let p = rail + Z * ((k as f32 / 14. - 0.5) * 8.4);
        b.show_tinted(Mat::Wood, p - vec3(0.035, 0., 0.035), p + vec3(0.035, 0.88, 0.035), vec3(0.8, 0.62, 0.46));
    }
    b.hull(rail - vec3(0.03, 0., 4.3), rail + vec3(0.03, 0.9, 4.3), Surface::Wood);

    // What is left of a loft between the two houses on the east side.
    let sill = at(1., NORTH) + vec3(-0.8, STOREY - 0.2, 5.3);
    block(b, Mat::Wood, sill, 0., vec3(1.35, 0.09, 0.82), vec3(0.9, 0.74, 0.58), Surface::Wood);
    for x in [-1.1, 1.1] {
        let g = b.buf(Mat::Wood, sill);
        g.tint = vec3(0.74, 0.56, 0.42);
        g.tube(&[sill + vec3(x, 0.02, 0.6), sill + vec3(x, -0.95, -0.76)], 0.07, 0.08, 7);
        g.tint = Vec3::ONE;
    }
    // Awnings carry her: a way up to the roofs on the south side.
    for (s, z, dye) in [(-1., SOUTH, Dye::Stripes(silk::MADDER, silk::UNDYED, 7)), (1., SOUTH, Dye::Stripes(silk::INDIGO, silk::UNDYED, 7))] {
        awning(b, vec3(s * (FRONT - 0.06), SQUARE + 2.95, z), X * -s, 3.8, 2.1, 0.75, dye, SQUARE);
    }
    // Broad steps behind the parapets, where she comes over them.
    for (x, z, hx, hz, floors) in [(-17.6, NORTH - 3.97, 1., 0.47, 2.), (-14.13, SOUTH, 0.47, 1.1, 1.), (14.13, SOUTH, 0.47, 1.1, 1.)] {
        block(b, Mat::Plaster, vec3(x, SQUARE + floors * STOREY - 0.05, z), 0., vec3(hx, 0.25, hz), LIMEWASH * 0.94, Surface::Stone);
    }
    // Two great roots from the fig on one roof into the broken house on the other side.
    let y = SQUARE + 2. * STOREY;
    for (dz, seed) in [(-0.42, 7), (0.42, 12)] {
        let z = NORTH + 0.3 + dz;
        kit::roots(b, &[vec3(-17.6, y + 0.35, z), vec3(-14.6, y + 0.75, z), vec3(-9., y + 0.55, z + 0.2), vec3(0., y - 0.2, z - 0.25), vec3(9., y - 1.3, z + 0.15), vec3(14., y - 2.5, z), vec3(17.4, y - 3.45, z + dz)], 0.62, seed);
    }
}

/// Awning whose cloth is strong enough to stand on. `back` is the middle of its upper edge.
pub(super) fn awning(b: &mut Builder, back: Vec3, out: Vec3, w: f32, depth: f32, fall: f32, dye: Dye, floor: f32) {
    b.market_awning(back, out, w, depth, fall, dye);
    b.awning_posts(back, out, w, depth, fall, floor);
    // It carries her where the cloth hangs, between its rafters.
    let (side, bays) = (Y.cross(out), (w / 1.5).round().max(1.));
    let mut hull = Buf::default();
    for low in [0., 0.07] {
        hull.surface(bays as usize * 4, 4, |u, v| {
            let (u, v) = (u.clamp(0., 1.), v.clamp(0., 1.));
            let sag = 0.13 * (PI * (u * bays).fract()).sin().abs().sqrt() * (0.3 + 0.7 * (PI * v).sin());
            let u = if low > 0. { 1. - u } else { u };
            back + side * ((u - 0.5) * w) + out * (depth * v) - Y * (fall * v + sag + low)
        });
    }
    b.mesh_hull(&hull, Surface::Wood);
}

/// Below the square: two houses by themselves, and a second stair.
fn terrace(b: &mut Builder) {
    terrace_wall(b, &Line::new(&[vec2(-22.6, -45.6), vec2(22.6, -45.6)], 0., false), TERRACE, SQUARE, 22);
    pave(b, &Plan::rect(vec2(0., -46.75), vec2(21.9, 0.59), 0.), SQUARE, &Paving { size: 0.9, ..Paving::new(Style::Ashlar, 0.35, Rim::Cut, 12) });
    stairway(b, vec3(0., TERRACE, -37.2), vec3(0., SQUARE, -45.6), 8., &Stairs::new(Cheek::Volute, 0.4, 4));
    let stair = Plan::rect(vec2(0., -41.3), vec2(4.6, 4.2), 0.);
    pave(b, &Plan::rect(vec2(0., -39.3), vec2(7.6, 5.14), 0.), TERRACE, &Paving { size: 1.3, cut: vec![stair], ..Paving::new(Style::Flagstone, 0.5, Rim::Cut, 13) });
    terrace_wall(b, &Line::new(&[vec2(-22.6, -33.6), vec2(22.6, -33.6)], 0., false), FORUM.y, TERRACE, 23);
    stairway(b, vec3(0., FORUM.y, -25.), vec3(0., TERRACE, -33.6), 10., &Stairs::new(Cheek::Plain, 0.35, 5));
    house(b, &House { roof: Roof::Thatch, paint: Paintwork::GOLD, ..House::new(vec3(-15., TERRACE, -39.7), EAST_WARDS, vec2(7., 6.), 1, 5) });
    house(b, &House { roof: Roof::Collapsed, paint: Paintwork::BLUE, ruin: 0.6, furnished: false, ..House::new(vec3(15., TERRACE, -39.7), WEST_WARDS, vec2(7.4, 6.), 1, 10) });
}

fn fight(b: &mut Builder) {
    use SpawnKind::{Archer, Cub, Warrior};
    const FIRST: u32 = 40;
    let y = SQUARE;
    for (kind, at, wave) in [
        (Warrior, vec3(-12.9, y, NORTH), 0),
        (Warrior, vec3(12.3, y, NORTH + 0.6), 0),
        (Warrior, vec3(12.6, y, SOUTH), 0),
        (Archer, vec3(15., y + STOREY, SOUTH + 1.4), 0),
        (Cub, vec3(-12.7, y, -64.1), 1),
        (Cub, vec3(12.7, y, -64.4), 1),
        (Cub, vec3(0., y, -50.4), 1),
        (Archer, vec3(-15., y + STOREY, SOUTH - 1.4), 1),
        (Warrior, vec3(-12.6, y, SOUTH), 2),
        (Warrior, vec3(-12.3, y, NORTH + 0.6), 2),
        (Warrior, vec3(12.3, y, NORTH + 0.6), 2),
    ] {
        b.spawn(kind, at, dir_yaw(vec3(0., 0., -62.) - at), FIRST + wave);
    }
    let zone = Aabb::new(vec3(-SIDE, y - 1., -74.5), vec3(SIDE, y + 12., -48.7));
    b.level.encounters.push(Encounter { zone, waves: vec![FIRST, FIRST + 1, FIRST + 2], seals: Some(StreetSealed), won: StreetWon });
    b.item(Pickup::Medkit, vec3(-10.8, LANDING + 0.55, -83.4));
    b.item(Pickup::Medkit, vec3(-16.2, y + STOREY + 0.55, NORTH + 2.4));
    b.item(Pickup::Medkit, vec3(18.6, y + STOREY + 0.55, SOUTH));
}

/// The bronze drum over the stair of the square opens the barred room in the broken house.
fn cell(b: &mut Builder) {
    let drum = vec3(0.6, 25.4, -70.3);
    let g = b.buf(Mat::Gold, drum);
    g.tint = vec3(1., 0.78, 0.42);
    g.lathe(Frame3 { at: drum - Z * 0.06, rot: Quat::from_rotation_x(FRAC_PI_2) }, &[(0., -0.02), (0.34, 0.), (0.42, 0.03), (0.42, 0.1), (0.34, 0.12), (0.14, 0.1), (0.1, 0.17), (0., 0.19)], 26, true);
    g.tint = Vec3::ONE;
    for s in [-1., 1.] { b.buf(Mat::Wood, drum).tube(&[drum + vec3(s * 0.26, 0.28, 0.), vec3(0.6 + s * 0.2, 27., -70.1)], 0.018, 0.018, 5); }
    b.level.marks.push(Mark { pos: drum, radius: 0.42, how: How::Shot, needs: Some(StreetWon), sets: NICHE, facing: Vec3::ZERO, hint: None });
    bronze::gate(b, vec3(13.85, SQUARE + DOORSTEP, NORTH), FRAC_PI_2, &[0.], 1.5, 2.5, NICHE, None);
    for (k, (x, z)) in [(19.8, -72.6), (20.4, -70.2), (19.8, -67.9)].into_iter().enumerate() {
        b.gems(vec3(x, SQUARE + DOORSTEP, z), vec3(x - 0.9, SQUARE + DOORSTEP, z), 2, 0.);
        b.breakable([Ware::Amphora(1), Ware::Jar(2), Ware::Amphora(0)][k], vec3(x + 0.6, SQUARE + DOORSTEP, z + 0.6), k as f32, 1.);
    }
    b.item(Pickup::Medkit, vec3(17.4, SQUARE + DOORSTEP + 0.55, -72.8));
}

fn route(b: &mut Builder) {
    b.start_route(vec3(0., LANDING, -83.));
    b.go(Move::Walk, vec3(0., LANDING, -77.6));
    b.go(Move::Walk, vec3(0., SQUARE, -65.2));
    b.go(Move::Walk, vec3(0., SQUARE, -50.));
    b.go(Move::Walk, vec3(0., SQUARE, -46.4));
    b.go(Move::Walk, vec3(0., TERRACE, -36.));
    b.go(Move::Walk, vec3(0., TERRACE, -34.4));
    b.go(Move::Walk, vec3(0., FORUM.y, -23.));
}

#[cfg(test)]
pub(super) fn parts() -> Vec<(&'static str, fn(&mut Builder))> {
    vec![("w landing", landing), ("w walls", walls), ("w square", square), ("w houses", houses), ("w terrace", terrace)]
}
