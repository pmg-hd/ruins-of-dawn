//! The yard of the mill and the quay below its wheel, closed in by high walls between the lake, the river and the cliff.
use super::*;
use crate::world::Watch;

/// Parts of the fight in the yard.
const ZONES: [u32; 3] = [1020, 1021, 1022];
/// Height of the roof of the granary, where the archers stand.
const LOFT: f32 = QUAY + STOREY + DOORSTEP;

pub(super) fn build(b: &mut Builder) {
    walls(b);
    floors(b);
    granary(b);
    shed(b);
    cover(b);
    fight(b);
}

fn walls(b: &mut Builder) {
    let low = 11.5;
    rampart(b, vec2(72.8, -44.05), vec2(72.8, -29.9), 0.4, low, QUAY, 41);
    rampart(b, vec2(73.35, -24.4), vec2(79.5, -24.4), 0., low, QUAY, 42);
    rampart(b, vec2(88.9, -24.4), vec2(94.45, -24.4), 0., low, QUAY, 43);
    rampart(b, vec2(72.25, -44.6), vec2(99., -44.6), 2., low, QUAY, 44);
    rampart(b, vec2(99., -44.6), vec2(123., -44.6), 2., 19., QUAY, 45);
    rampart(b, vec2(95., -24.95), vec2(95., -10.1), 0., low, QUAY, 46);
    rampart(b, vec2(95., -6.9), vec2(95., 9.), 0., low, QUAY, 47);
    rampart(b, vec2(106., 9.6), vec2(122.5, 9.6), 1., 19., QUAY, 48);
    // Gate to the bridge: barred until the flour gate runs, and then the way home.
    gate(b, vec3(72.8, QUAY, -27.5), FRAC_PI_2, 4.8, low, FlourGate);
    block(b, Mat::Stone, vec3(72.1, 0., -25.1), vec3(73.5, low, -23.7), Vec3::ONE);
    // Gate to the lake, with steps that go down into it. The wheel pulls it up.
    gate(b, vec3(95., QUAY, -8.5), FRAC_PI_2, 3.2, low, Mill);
    for k in 0..6 {
        let x = 94.4 - k as f32 * 0.42;
        block(b, Mat::Stone, vec3(x - 0.42, 0., -9.7), vec3(x, QUAY - 0.34 * (k + 1) as f32, -7.3), vec3(0.9, 0.9, 0.84));
    }
}
/// Arched gate in a rampart; `yaw` turns its passage from the heading of Z.
fn gate(b: &mut Builder, at: Vec3, yaw: f32, wide: f32, top: f32, key: Flag) {
    let f = |p: Vec3| Frame3::yaw(at + Quat::from_rotation_y(yaw) * p, yaw);
    let (open, high) = (2.4, 2.1);
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    g.arched_wall(f(Vec3::ZERO), wide, top - at.y, 1.3, open, 0., high);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Stone, at).append(&g, Mat4::IDENTITY);
    b.solid_at(Mat::Stone, f(Y * -2.6), vec3(wide * 0.5, 2.6, 0.65));
    // Solid all through: what is only a skin could be climbed from inside.
    let (head, tall) = (high + open * 0.5 + 0.01, top - at.y);
    b.hull_at(f(Y * (head + tall) * 0.5), vec3(wide * 0.5, (tall - head) * 0.5, 0.65), Surface::Stone);
    for s in [-1., 1.] {
        let side = (wide - open) * 0.25;
        b.hull_at(f(vec3(s * (open * 0.5 + side), tall * 0.5, 0.)), vec3(side, tall * 0.5, 0.65), Surface::Stone);
    }
    ring(b, Mat::Plaster, f(Y * high), open, 0.34, 1.42, vec3(0.95, 0.9, 0.8));
    for s in [-1., 1.] {
        b.show_at(Mat::Plaster, f(vec3(s * (open * 0.5 + 0.17), high * 0.5, 0.)), vec3(0.17, high * 0.5, 0.74), vec3(0.95, 0.9, 0.8));
    }
    b.show_at(Mat::Plaster, f(Y * (top - at.y + 0.16)), vec3(wide * 0.5 + 0.1, 0.18, 0.8), Vec3::ONE);
    let mut m = Model::new();
    let mut flat = Model::new();
    super::bakery::grille(&mut flat, open + 0.1, 3.4);
    for (mat, g) in &flat {
        buf(&mut m, *mat).append(g, Mat4::from_rotation_y(yaw));
    }
    heights::moving(b, m, at + Y * 1.7, vec3(open * 0.5, 1.7, 0.08), Quat::from_rotation_y(yaw), Y * 2.6, key);
}

fn floors(b: &mut Builder) {
    // Around the house of the shaft.
    let yard = Plan::Poly([(73.35, -44.05), (95.25, -44.05), (95.25, -24.95), (88.9, -24.95), (88.9, -31.4), (79.5, -31.4), (79.5, -24.95), (73.35, -24.95)].map(|(x, z)| vec2(x, z)).to_vec());
    pave(b, &yard, QUAY, &Paving::new(Style::Flagstone, 0.45, Rim::Cut, 51));
    let quay = Plan::rect(vec2(98.4, -17.5), vec2(3.1, 26.5), 0.);
    pave(b, &quay, QUAY, &Paving::new(Style::Ashlar, 0.4, Rim::Ragged, 52));
}

/// Store of the mill: one floor and a flat roof with an outside stair.
fn granary(b: &mut Builder) {
    let built = house(b, &House {
        roof: Roof::Flat,
        stairs: Climb::Outside(Side::Left),
        doors: vec![(Side::Front, 0.)],
        paint: Paintwork::RED,
        furnished: false,
        ..House::new(vec3(77.4, QUAY, -39.6), 0., vec2(7.4, 7.), 1, 61)
    });
    b.item(Pickup::Medkit, built.floors[0] + vec3(-2., 0.556, -1.6));
}

/// Open shed where the carts were loaded.
fn shed(b: &mut Builder) {
    let (x0, x1, z0, z1) = (87., 94.2, -43.6, -38.6);
    for x in [x0, (x0 + x1) * 0.5, x1] {
        for (z, high) in [(z0 + 0.4, 4.3), (z1, 3.1)] {
            bar(b, Mat::Wood, vec3(x, QUAY - 0.1, z), vec3(x, QUAY + high, z), 0.28, 0.28, OAK, true);
            b.show_tinted(Mat::Stone, vec3(x - 0.27, QUAY, z - 0.27), vec3(x + 0.27, QUAY + 0.3, z + 0.27), Vec3::ONE);
        }
        bar(b, Mat::Wood, vec3(x, QUAY + 4.5, z0 + 0.1), vec3(x, QUAY + 2.98, z1 + 0.6), 0.2, 0.24, OAK, false);
    }
    let n = 22;
    for k in 0..n {
        let h = |s: i32| terrain::hash(k, 71, s);
        let x = x0 - 0.3 + (x1 - x0 + 0.6) * (k as f32 + 0.5) / n as f32;
        if k == 7 || k == 15 {
            continue;
        }
        bar(b, Mat::Wood, vec3(x, QUAY + 4.7, z0 - 0.1), vec3(x, QUAY + 3.12 + 0.03 * h(1), z1 + 0.7 - 0.5 * h(2)), 0.31, 0.06, OAK * (0.82 + 0.25 * h(3)), false);
    }
    b.hull_at(Frame3 { at: vec3((x0 + x1) * 0.5, QUAY + 3.9, (z0 + z1) * 0.5 + 0.3), rot: Quat::from_rotation_x(0.283) }, vec3(3.9, 0.08, 2.9), Surface::Wood);
}

/// Full sack of grain.
pub(super) fn sack(b: &mut Builder, at: Vec3, yaw: f32, s: f32, seed: i32) {
    let g = b.buf(Mat::Cloth, at);
    g.tint = vec3(0.9, 0.78, 0.56) * (0.88 + 0.16 * terrain::hash(seed, 3, 9));
    let f = Frame3 { at, rot: Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.08 * (terrain::hash(seed, 5, 1) - 0.5)) };
    let shape = [(0., 0.), (0.27, 0.01), (0.38, 0.1), (0.4, 0.3), (0.35, 0.52), (0.2, 0.68), (0.09, 0.73), (0.15, 0.86), (0., 0.84)].map(|(r, y)| (r * s, y * s));
    g.lathe(f, &shape, 12, true);
    g.tint = Vec3::ONE;
}
/// A stack of sacks that stops shots, `n` long and `rows` high.
pub(super) fn sacks(b: &mut Builder, at: Vec3, yaw: f32, n: i32, rows: i32, seed: i32) {
    let q = Quat::from_rotation_y(yaw);
    for r in 0..rows {
        for k in 0..n - r {
            let h = |s: i32| terrain::hash(k + r * 9, seed, s);
            let p = at + q * vec3((k as f32 - (n - r - 1) as f32 * 0.5) * 0.7, r as f32 * 0.56, (h(1) - 0.5) * 0.12);
            sack(b, p, h(2) * TAU, 1., seed + k + r * 9);
        }
    }
    b.hull_at(Frame3::yaw(at + Y * (0.34 * rows as f32), yaw), vec3(n as f32 * 0.35, 0.34 * rows as f32, 0.34), Surface::Grass);
}
/// Millstone: lying or leaning, with the hole in its middle and its furrows.
pub(super) fn millstone(b: &mut Builder, f: Frame3, r: f32) {
    let t = r * 0.3;
    let p = [(0.16 * r, 0.), (r * 0.96, 0.), (r, t * 0.1), (r, t * 0.9), (r * 0.96, t), (0.16 * r, t), (0.16 * r, 0.)];
    let mut g = Buf::default();
    g.lathe(f, &p, 28, false);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Rock, f.at).append(&g, Mat4::IDENTITY);
    for k in 0..10 {
        let q = f.rot * Quat::from_rotation_y(k as f32 * TAU / 10.);
        b.show_at(Mat::StoneDeep, Frame3 { at: f.p(Vec3::ZERO) + q * vec3(0., t, r * 0.58), rot: q * Quat::from_rotation_y(0.3) }, vec3(0.025, 0.012, r * 0.32), vec3(0.6, 0.6, 0.55));
    }
}

fn cover(b: &mut Builder) {
    let y = QUAY;
    low_wall(b, vec2(75.4, -31.6), vec2(78.6, -31.6), y, 1.05, 3);
    low_wall(b, vec2(89.6, -35.6), vec2(92.6, -34.6), y, 1.05, 4);
    sacks(b, vec3(84.9, y, -38.7), 0.15, 4, 2, 1);
    sacks(b, vec3(91.9, y, -42.2), 0., 5, 3, 2);
    sacks(b, vec3(88.3, y, -42.3), 0.2, 2, 2, 3);
    sacks(b, vec3(92.6, y, -29.4), FRAC_PI_2, 3, 2, 4);
    sacks(b, vec3(99.7, y, -31.), 1.2, 3, 2, 5);
    millstone(b, Frame3::at(vec3(79.6, y, -33.6)), 0.95);
    millstone(b, Frame3::at(vec3(79.65, y + 0.285, -33.55)), 0.85);
    millstone(b, Frame3 { at: vec3(88.95, y + 0.9, -29.), rot: Quat::from_rotation_z(-1.36) }, 0.95);
    for (ware, x, z, yaw) in [
        (Ware::Crate(0), 86.9, -33.6, 0.3), (Ware::Crate(1), 87.9, -33.4, 0.9), (Ware::Barrel(0), 76., -34.6, 0.), (Ware::Barrel(1), 76.9, -34.9, 0.4),
        (Ware::Amphora(0), 85.7, -43.1, 0.), (Ware::Amphora(1), 84.7, -43.2, 1.), (Ware::Barrel(0), 90.6, -40., 0.), (Ware::Crate(2), 100.4, -41.6, 0.2),
        (Ware::Crate(0), 100.6, -40.4, 1.2), (Ware::Basket(0), 80.4, -26., 0.), (Ware::Jar(1), 89.5, -26.4, 0.), (Ware::Jar(2), 90.1, -26.1, 2.), (Ware::Amphora(2), 74.4, -26.3, 0.),
    ] {
        b.breakable(ware, vec3(x, y, z), yaw, 1.);
    }
    // The bank behind the wheel: old millstones between the flowers, and walls to creep along.
    low_wall(b, vec2(109.6, -24.6), vec2(112.4, -23.6), y, 1.05, 5);
    low_wall(b, vec2(113., -14.2), vec2(116., -13.4), y, 1.05, 6);
    low_wall(b, vec2(109.2, -12.), vec2(109.2, -15.), y, 1.05, 7);
    for (x, z, tip, r) in [(116.6, -27.5, 1.25, 1.05), (116.9, -25.4, 1.32, 0.9), (110.4, -33., 0., 1.1), (110.5, -33.1, 0., 0.9), (115.9, 1.4, 0., 1.), (112.9, -4.9, 0.3, 1.)] {
        let lift = if x == 110.5 { 0.33 } else if tip > 1. { r * 0.94 } else { tip * r };
        millstone(b, Frame3 { at: vec3(x, y + lift, z), rot: Quat::from_rotation_z(tip) }, r);
    }
    for (ware, x, z) in [(Ware::Crate(0), 109.4, -28.6), (Ware::Crate(2), 110.5, -28.9), (Ware::Barrel(0), 116.4, -17.6), (Ware::Barrel(1), 110.2, -7.6), (Ware::Amphora(0), 111.3, -7.5), (Ware::Amphora(3), 116.5, -5.2), (Ware::Jar(1), 109., 3.2)] {
        b.breakable(ware, vec3(x, y, z), x + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(116.2, y + 0.556, 6.2));
    b.item(Pickup::Medkit, vec3(91.8, y + 0.556, -40.6));
}

fn fight(b: &mut Builder) {
    let y = QUAY;
    use SpawnKind::*;
    for (kind, x, h, z, zone) in [
        (Warrior, 91., y, -37.4, 0), (Warrior, 78., y, -33., 0), (Archer, 77.4, LOFT, -38., 0),
        (Cub, 98., y, -30., 1), (Cub, 98.4, y, -36., 1), (Cub, 93., y, -33., 1), (Archer, 76., LOFT, -37.6, 1),
        (Brute, 98., y, -40.5, 2), (Warrior, 91., y, -31.6, 2), (Archer, 79., LOFT, -38.6, 2),
    ] {
        b.spawn(kind, vec3(x, h, z), dir_yaw(vec3(84. - x, 0., -33. - z)), ZONES[zone]);
    }
    let zone = Aabb::new(vec3(73.6, y - 1., -43.8), vec3(101., y + 7., -24.6));
    // Watch on the bank behind the wheel. Whoever goes quietly from stone to stone gets past it.
    const BANK: u32 = 1023;
    b.sentry(Warrior, vec3(112.4, y, -27.), BANK, Watch::Round(vec3(112.4, y, -29.), vec3(112., y, -15.)));
    b.sentry(Cub, vec3(110.6, y, -3.), BANK, Watch::Round(vec3(110.6, y, -3.), vec3(114.4, y, -8.5)));
    b.sentry(Cub, vec3(115.4, y, -20.), BANK, Watch::Round(vec3(115.4, y, -20.), vec3(114.8, y, -10.5)));
    b.sentry(Archer, vec3(113.6, y, 4.6), BANK, Watch::Post(vec3(110., y, -20.), vec3(108.5, y, 2.)));
    b.level.encounters.push(Encounter { zone, waves: ZONES.to_vec(), seals: None, won: YARD_WON });
}
