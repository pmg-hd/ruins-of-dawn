//! What lives in the quarter: cloth of the dyers and weavers, signs of the wind, plants and trees, and what lies hidden among them.
use super::{super::super::{cloth::{Dye, INDIGO as BLUE, MADDER, SAFFRON, UNDYED, VERDIGRIS}, wares::Ware}, *};
use std::f32::consts::{FRAC_PI_2, PI};

const DYES: [Dye; 6] = [Dye::Plain(MADDER), Dye::Bands(SAFFRON, MADDER), Dye::Plain(BLUE), Dye::Sun(VERDIGRIS, SAFFRON), Dye::Stripes(BLUE, UNDYED, 7), Dye::Bands(VERDIGRIS, UNDYED)];

pub(super) fn build(b: &mut Builder) {
    foot(b);
    dyers(b);
    weavers(b);
    temple(b);
    court(b);
    ravines(b);
}
/// Tub of the dyers, full to the brim.
fn vat(b: &mut Builder, at: Vec3, r: f32, c: Vec3) {
    let profile = [(r * 0.94, -0.05), (r, 0.1), (r * 0.96, 0.5), (r * 1.06, 0.66), (r * 1.02, 0.74), (r * 0.84, 0.72), (r * 0.82, 0.5)];
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(at), &[(r * 0.97, -0.05), (r * 1.03, 0.73), (0., 0.73)], 14, false);
    b.mesh_hull(&hull, Surface::Stone);
    let g = b.buf(Mat::Plaster, at);
    g.tint = vec3(0.95, 0.9, 0.8);
    g.lathe(Frame3::at(at), &profile, 22, true);
    g.tint = c;
    g.cylinder(Frame3::at(at + Y * 0.4), r * 0.85, r * 0.85, 0.2, 22);
    g.tint = Vec3::ONE;
}
/// Upright loom with cloth half done on it. It looks along its yaw.
fn loom(b: &mut Builder, at: Vec3, yaw: f32, seed: i32) {
    let f = Frame3::yaw(at, yaw);
    let g = b.buf(Mat::Wood, at);
    g.tint = vec3(0.74, 0.56, 0.44);
    for s in [-1., 1.] {
        g.bevel_box(Frame3 { at: f.p(vec3(s * 0.95, 1.05, 0.)), ..f }, vec3(0.06, 1.1, 0.07), 0.015);
        g.bevel_box(Frame3 { at: f.p(vec3(s * 0.95, 0.05, 0.)), ..f }, vec3(0.07, 0.07, 0.42), 0.015);
    }
    for y in [0.45, 2.05] {
        let (a, c) = (f.p(vec3(-1.05, y, 0.)), f.p(vec3(1.05, y, 0.)));
        g.tube(&[a, c], 0.055, 0.055, 8);
    }
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Cloth, at);
    let c = [MADDER, SAFFRON, BLUE, UNDYED, VERDIGRIS];
    for k in 0..5 {
        g.tint = c[(k + seed as usize) % 5];
        g.bevel_box(Frame3 { at: f.p(vec3(0., 0.58 + 0.16 * k as f32, 0.)), ..f }, vec3(0.8, 0.08, 0.012), 0.);
    }
    g.tint = UNDYED;
    for k in 0..17 {
        g.bevel_box(Frame3 { at: f.p(vec3(-0.78 + 0.0975 * k as f32, 1.66, 0.)), ..f }, vec3(0.008, 0.38, 0.006), 0.);
    }
    g.tint = Vec3::ONE;
    b.hull_at(Frame3 { at: f.p(Y * 1.05), ..f }, vec3(1.02, 1.1, 0.08), Surface::Wood);
}

// ---------- The square and its market ----------
fn foot(b: &mut Builder) {
    let y = SQUARE - 0.06;
    for (z0, z1, seed) in [(16f32, 1.5f32, 1), (-4., -6.8, 2), (-16.2, -33., 3)] {
        hem(b, vec3(LOW_X + 0.75, y, z0), vec3(LOW_X + 0.75, y, z1), X, 0.75, 100 + seed);
    }
    for (z0, z1, seed) in [(17., 8.4, 1), (-9., -15.4, 2)] {
        ledge_garden(b, vec3(LOW_X + 0.05, LOW, z0), vec3(LOW_X + 0.05, LOW, z1), X, 1.9, true, 110 + seed);
    }
    strangler(b, vec3(LOW_X, LOW, 4.4), FRAC_PI_2, LOW - SQUARE, 5., 0.05, 0., 4);
    b.bunting(vec3(-63.2, 20.4, -33.7), vec3(-60.6, 20.7, -18.9), 0.7, 5);
    b.flag_pole(land::on_ground(-60.5, -18.7) - Y * 0.1, 3.9, vec2(1.1, 0.6), Dye::Plain(MADDER));
    b.flag_pole(land::on_ground(-56.6, -29.6) - Y * 0.1, 4.4, vec2(1.3, 0.7), Dye::Bands(SAFFRON, MADDER));
    b.flag_pole(land::on_ground(-54.4, -15.6) - Y * 0.1, 4.4, vec2(1.3, 0.7), Dye::Bands(BLUE, UNDYED));
    // A third stall, a cart's load of jars, and what fell from it.
    let back = vec3(-69.9, SQUARE + 2.9, -4.2);
    b.market_awning(back, X, 3.4, 2.4, 0.5, Dye::Bands(SAFFRON, UNDYED));
    b.awning_posts(back, X, 3.4, 2.4, 0.5, SQUARE);
    for (k, (x, z)) in [(-69.3, -5.2), (-68.5, -4.9), (-69.2, -4.1), (-68.4, -3.7), (-69.4, -3.1)].into_iter().enumerate() {
        b.breakable([Ware::Amphora(k as u8), Ware::Jar(k as u8)][k % 2], vec3(x, SQUARE, z), k as f32, 1.);
    }
    b.breakable(Ware::Plant(1), vec3(-62.4, SQUARE, -36.2), 0., 1.2);
    b.breakable(Ware::Plant(2), vec3(-62.4, SQUARE, -39.9), 1., 1.2);
    for (z, k) in [(-10.9, 0), (-15.5, 1)] {
        b.hang(Ware::Lantern(k), vec3(-67.9, SQUARE + 2.45, z), 0.35, 1.);
    }
    // Scrolls of the dyers on the great wall.
    for (k, z) in [-11.2f32, -6.8, -2.].into_iter().enumerate() {
        b.scroll(vec3(LOW_X + 0.1, LOW - 0.5, z), X, 1.5, 2.5, DYES[k]);
    }
    terrain::tree(b, land::on_ground(-57.4, -41.5) - Y * 0.15, 6.5, 4., 1.25, 71);
    terrain::palm(b, land::on_ground(-58.2, -9.) - Y * 0.1, 7., 72);
    terrain::palm(b, land::on_ground(-56.4, -5.6) - Y * 0.1, 5.6, 73);
    b.litter(vec3(-63., SQUARE, -26.), 6., 5, 12, 74);
}

// ---------- First terrace: the dyers ----------
fn dyers(b: &mut Builder) {
    // Lines across the yards in front of the mouths: nothing tells better when they blow.
    b.laundry(vec3(-76.8, LOW + 3.45, -16.), vec3(-76.8, LOW + 3.45, -8.), 0.5, 81);
    b.laundry(vec3(-74.4, LOW + 3.35, -16.), vec3(-74.4, LOW + 3.35, -8.), 0.45, 82);
    b.flag_pole(vec3(-79., LOW, -32.4), 4.2, vec2(1.2, 0.6), Dye::Plain(MADDER));
    b.laundry(vec3(-79., LOW + 3.7, -32.4), vec3(-78.6, LOW + 3.4, -24.1), 0.5, 83);
    // Pennants on both sides of each of them.
    for (k, z) in [-31.9f32, -24.7, -15.5, -8.7, 0.7, 7.5].into_iter().enumerate() {
        b.flag_pole(vec3(-71.1, LOW, z), 4.3, vec2(1.25, 0.55), if k % 2 == 0 { Dye::Plain(MADDER) } else { Dye::Bands(SAFFRON, MADDER) });
    }
    for (k, (x, z)) in [(-78.5, -38.4), (-78.4, -40.5), (-76.5, -44.6), (-74.6, -44.9)].into_iter().enumerate() {
        vat(b, vec3(x, LOW, z), 0.82, [MADDER, BLUE, SAFFRON, VERDIGRIS][k] * 0.85);
    }
    for (k, z) in [-44.5f32, -41.7, -38.9].into_iter().enumerate() {
        b.scroll(vec3(-79.35, HIGH - 5.4, z), X, 1.7, 3.1, DYES[k + 1]);
    }
    for (k, z) in [11., 16.8].into_iter().enumerate() {
        b.scroll(vec3(MIDDLE_X + 0.1, MIDDLE - 0.6, z), X, 1.5, 2.6, DYES[k + 3]);
    }
    vat(b, vec3(-73., LOW, 15.6), 0.8, SAFFRON * 0.9);
    vat(b, vec3(-74.8, LOW, 16.9), 0.8, MADDER * 0.85);
    b.breakable(Ware::Barrel(2), vec3(-72.2, LOW, 11.2), 0., 1.);
    b.breakable(Ware::Crate(0), vec3(-78.9, LOW, 17.4), 0.3, 1.);
    b.breakable(Ware::Plant(0), vec3(-72.92, LOW, -22.9), 0., 1.);
    b.breakable(Ware::Plant(3), vec3(-72.92, LOW, -6.9), 2., 1.);
    for z in [-21.9, -5.8] {
        b.hang(Ware::Lantern(2), vec3(-72.85, LOW + 2.85, z), 0.3, 1.);
    }
    hem(b, vec3(-79.5, LOW, -33.5), vec3(-79.5, LOW, -46.), X, 0.5, 121);
    hem(b, vec3(-79.5, LOW, 18.), vec3(-79.5, LOW, 15.7), X, 0.6, 122);
    b.litter(vec3(-75., LOW, 11.), 3., 3, 9, 84);
    // Roofs.
    b.breakable(Ware::Tiles, vec3(-78.6, LOW + 3.6, -22.8), 0., 1.);
    b.breakable(Ware::Urn(1), vec3(-73.9, LOW + 3.6, -16.9), 0., 1.);
    for x in [-77.4, -76.5, -75.6] {
        b.item(Pickup::Gem, vec3(x, LOW + 4.5, -3.4));
    }
}

// ---------- Second terrace: the weavers ----------
fn weavers(b: &mut Builder) {
    for (k, z) in [-29.6f32, -26.9, -12.2, -9.9].into_iter().enumerate() {
        b.scroll(vec3(HIGH_X + 0.12, HIGH - 0.55, z), X, 1.6, 2.6, DYES[(k + 1) % 6]);
    }
    for (z, k) in [(-16.4, 4), (-21.2, 0)] {
        // Far from the wall of the third terrace: from up here nobody is meant to get there.
        let back = vec3(-81.05, MIDDLE + 2.5, z);
        b.market_awning(back, -X, 3.9, 2.4, 0.4, DYES[k]);
        b.awning_posts(back, -X, 3.9, 2.4, 0.4, MIDDLE);
        loom(b, vec3(-81.7, MIDDLE, z), -FRAC_PI_2, k as i32);
    }
    b.laundry(vec3(HIGH_X + 0.15, HIGH - 0.35, -24.2), vec3(-80.7, 32.1, -24.6), 0.5, 91);
    b.laundry(vec3(HIGH_X + 0.15, HIGH - 0.35, 8.), vec3(-80.7, 32.4, 7.4), 0.5, 92);
    b.bunting(vec3(HIGH_X + 0.15, HIGH - 0.3, -13.8), vec3(-80.7, 31.7, -14.6), 0.6, 93);
    b.bunting(vec3(HIGH_X + 0.15, HIGH - 0.3, -28.), vec3(-80.7, 31.7, -25.8), 0.6, 94);
    loom(b, vec3(-86.4, MIDDLE, 17.3), PI, 2);
    for (x, z, w) in [
        (-81.6, -11.4, Ware::Amphora(0)), (-81.5, -12.2, Ware::Jar(0)), (-81.4, -29.8, Ware::Barrel(0)), (-81.5, -28.8, Ware::Barrel(1)), (-82.2, -30.2, Ware::Crate(2)),
        (-87.2, -10.8, Ware::Crate(1)), (-87.1, -24.7, Ware::Basket(1)), (-86.2, -24.9, Ware::Basket(2)), (-81.5, 17.2, Ware::Amphora(1)), (-87.3, 10.3, Ware::Barrel(2)), (-81.3, -18.8, Ware::Plant(1)),
    ] {
        b.breakable(w, vec3(x, MIDDLE, z), x * 3., 1.);
    }
    vat(b, vec3(-87., MIDDLE, -17.6), 0.8, BLUE * 0.95);
    // The gap: roots have pushed it down, and plants have moved in.
    roots(b, &[vec3(-86.9, 28.6, -7.2), vec3(-86.4, 26.6, -6.9), vec3(-85.9, 24.9, -5.2), vec3(-84.9, 24.6, -2.5), vec3(-83.7, 24.5, 0.2)], 0.34, 95);
    rubble(b, vec3(-83.3, 24.44, 3.), 1.3, 96);
    rubble(b, vec3(-86.4, 24.44, -4.2), 1.1, 97);
    hem(b, vec3(-81.15, 24.45, 4.6), vec3(-81.15, 24.45, -7.), -X, 1., 98);
    for (p, r, s) in [(vec3(-86.8, 24.45, 1.8), 0.9, 5), (vec3(-85.2, 24.45, -1.), 0.8, 6), (vec3(-82.4, 24.45, -3.), 1., 7)] {
        terrain::fern(b, p, r, s);
    }
    terrain::broad_herb(b, vec3(-87., 24.45, 3.6), 0.9, 8);
    lianas(b, vec3(-81.2, 31.5, 4.), vec3(-81.2, 31.5, -6.), 2.4, 99);
    for (k, x) in [-84.6, -84., -83.4].into_iter().enumerate() {
        b.item(Pickup::Gem, vec3(x, 25.2, -6.2 + 0.1 * k as f32));
    }
}

// ---------- Third terrace: what was the temple of the winds ----------
fn temple(b: &mut Builder) {
    // What still stands of the colonnade on both sides of the chasm.
    for (k, (x, z)) in [(-100.4, -32.2), (-92.6, -32.2), (-100.8, -11.7), (-92.4, -11.7)].into_iter().enumerate() {
        round_pillar(b, vec3(x, HIGH, z), 0.58, 4.3, k == 3, 130 + k as i32);
    }
    stone(b, Frame3 { at: vec3(-100.2, HIGH + 4.62, -31.8), rot: Quat::from_rotation_y(0.05) }, vec3(1.7, 0.3, 0.46), vec3(0.97, 0.93, 0.84));
    stone(b, Frame3 { at: vec3(-101.1, HIGH + 4.62, -12.1), rot: Quat::from_rotation_y(-0.08) }, vec3(1.5, 0.3, 0.46), vec3(0.97, 0.93, 0.84));
    tilted_slab(b, vec3(-91.1, MIDDLE + 0.5, -24.), 0.5, vec3(1.7, 0.28, 0.5), vec2(0.42, 0.1), 131);
    for (x, z, h) in [(-100.8, -27.2, 1.9), (-101., -20.2, 2.6), (-100.6, -16.6, 1.1), (-92.3, -20.6, 1.5)] {
        round_pillar(b, vec3(x, MIDDLE, z), 0.62, h, true, 132 + x as i32);
    }
    hem(b, vec3(-106., MIDDLE - 0.06, -14.2), vec3(-106., MIDDLE - 0.06, -29.8), X, 1., 133);
    hem(b, vec3(-89.1, MIDDLE - 0.06, -29.8), vec3(-89.1, MIDDLE - 0.06, -14.2), -X, 1., 134);
    for (k, (x, z)) in [(-98.4, -28.6), (-94.6, -25.2), (-103.6, -21.), (-94., -15.4), (-90.6, -27.6)].into_iter().enumerate() {
        terrain::fern(b, vec3(x, MIDDLE - 0.08, z), 0.9, 140 + k as u32);
    }
    ledge_garden(b, vec3(-100., HIGH, CHASM_S - 0.02), vec3(-98., HIGH, CHASM_S - 0.02), -Z, 2.2, true, 135);
    ledge_garden(b, vec3(-95., HIGH, CHASM_S - 0.02), vec3(-93., HIGH, CHASM_S - 0.02), -Z, 1.8, false, 136);
    // The hill leans over its wall.
    lianas(b, vec3(BACK_X + 0.12, 38.7, -38.), vec3(BACK_X + 0.12, 38.7, -33.6), 3., 137);
    ledge_garden(b, vec3(BACK_X + 0.05, 38.8, -12.6), vec3(BACK_X + 0.05, 38.8, -15.), X, 2., true, 138);
    ledge_garden(b, vec3(BACK_X + 0.05, 38.8, -20.), vec3(BACK_X + 0.05, 38.8, -24.5), X, 2.4, true, 139);
    ledge_garden(b, vec3(BAY_X + 0.05, 38.8, 9.), vec3(BAY_X + 0.05, 38.8, 3.), X, 1.7, true, 141);
    terrain::tree(b, vec3(-108., HIGH - 0.1, -8.6), 6., 4., 1.3, 142);
    terrain::tree(b, vec3(-91., HIGH - 0.1, 15.8), 5.5, 3.6, 1.15, 143);
    for (at, seed) in [(vec3(-108., HIGH, -8.6), 1), (vec3(-91., HIGH, 15.8), 2)] {
        moss(b, at, 1.3, seed);
    }
    // Before the tower: two stones that tell of it, and wishes for a good wind.
    for s in [-1., 1.] {
        stela(b, vec3(TOWER.x + s * 3.6, HIGH, -4.6), PI, 2.5, 0., Motif::Spiral, s as i32 + 2);
    }
    b.prayer_strips(vec3(TOWER.x - 3.4, HIGH + 2.35, -4.6), vec3(TOWER.x + 3.4, HIGH + 2.35, -4.6), 0.35, 144);
    for (k, a) in [0.785f32, 2.356, 3.927, 5.498].into_iter().enumerate() {
        let n = vec3(a.sin(), 0., -a.cos());
        for d in 0..2 {
            let p = vec3(TOWER.x, HIGH + 8. * d as f32 + 7., TOWER.y) + n * (tower::RADII[d] + 0.07);
            b.scroll(p, n, 1.3, 4.6 - 0.8 * d as f32, DYES[(k + d * 2) % 6]);
        }
    }
    for (k, a) in [0.62f32, 2.05, 3.52, 5.3].into_iter().enumerate() {
        let n = vec3(a.sin(), 0., -a.cos());
        b.flag_pole(vec3(TOWER.x, HEAD, TOWER.y) + n * 4.55, 3.1, vec2(1.5, 0.7), DYES[k]);
    }
    for (x, z, w) in [(-105.2, -4., Ware::Amphora(0)), (-105., -5., Ware::Jar(1)), (-90.2, 1., Ware::Amphora(3)), (-89.9, 7.6, Ware::Urn(1)), (-106.9, 13.6, Ware::Crate(1)), (-107.8, 13.2, Ware::Barrel(0)), (-90., -36., Ware::Amphora(1)), (-90.6, -35., Ware::Jar(3))] {
        b.breakable(w, vec3(x, HIGH, z), z, 1.);
    }
    brazier(b, vec3(-95.2, HIGH, -37.), 1.1);
    brazier(b, vec3(-103.4, HIGH, -43.2), 1.1);
    for (x, z) in [(-104.8, -44.6), (-93., -45.4)] {
        terrain::bush(b, vec3(x, HIGH - 0.1, z), 1., 0.9, x as i32 as u32);
    }
    b.litter(vec3(-98., HIGH, -8.), 6., 4, 12, 145);
}
const CHASM_S: f32 = -13.4;

// ---------- The ball court ----------
fn court(b: &mut Builder) {
    let at = court::at;
    for u in [-9.5, 9.5] {
        b.bunting(at(u, 21.2, -9.1), at(u, 21.2, 9.1), 1.5, u as i32 + 30);
    }
    for v in [-3.9, 3.9] {
        brazier(b, at(15.1, COURT, v), 1.15);
        b.flag_pole(at(22.6, COURT - 0.1, v * 1.5), 5.4, vec2(1.5, 0.8), if v < 0. { Dye::Plain(MADDER) } else { Dye::Plain(BLUE) });
    }
    terrain::palm(b, land::on_ground(-38.6, 55.6) - Y * 0.1, 7.4, 151);
    terrain::palm(b, land::on_ground(-50.6, 51.4) - Y * 0.1, 6., 152);
    terrain::tree(b, land::on_ground(-40.8, 73.6) - Y * 0.15, 6.5, 4., 1.2, 153);
    for (u, v, s) in [(-14.9, -3.2, 1), (14.6, 1.6, 2), (-5., 5.9, 3), (7.6, -6., 4)] {
        moss(b, at(u, COURT, v), 0.7, s);
    }
    for s in [-1f32, 1.] {
        let (a, c) = (at(-14., 21.5, 9.15 * s), at(-10.5, 21.5, 9.15 * s));
        let out = (at(0., 0., 0.) - at(0., 0., s)).normalize();
        ledge_garden(b, a, c, out, 1.9, true, 154 + s as i32);
        let (a, c) = (at(4.6, 21.5, 9.15 * s), at(7.6, 21.5, 9.15 * s));
        ledge_garden(b, a, c, out, 1.5, false, 157 + s as i32);
    }
    b.litter(at(0., COURT, 0.), 9., 3, 16, 159);
}

// ---------- Ends of the two ravines ----------
fn ravines(b: &mut Builder) {
    for (k, (x, z)) in [(-111.6, 24.6), (-110., -54.2)].into_iter().enumerate() {
        let p = land::on_ground(x, z);
        stela(b, p - Y * 0.1, FRAC_PI_2, 2.2, 0.06, [Motif::Jaguar, Motif::Hand][k], 160 + k as i32);
        for (n, (dx, dz)) in [(0.9, 1.5), (1.5, 2.3), (0.7, -1.6), (1.6, -2.2)].into_iter().enumerate() {
            b.breakable([Ware::Amphora(1), Ware::Jar(0), Ware::Urn(2), Ware::Jar(3)][n], land::on_ground(x + dx, z + dz), n as f32, 1.);
        }
        b.item(if k == 0 { Pickup::Medkit } else { Pickup::Gem }, land::on_ground(x + 1.6, z) + Y * 0.56);
        for s in [-1., 1.] {
            b.item(Pickup::Gem, land::on_ground(x + 1.4, z + s * 0.8) + Y * 0.75);
        }
        terrain::broad_herb(b, land::on_ground(x + 0.2, z + 3.4), 1., 165 + k as u32);
        terrain::fern(b, land::on_ground(x + 0.4, z - 3.3), 1., 167 + k as u32);
    }
}
