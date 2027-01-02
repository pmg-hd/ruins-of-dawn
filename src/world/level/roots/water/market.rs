//! Stalls, washing, pennants and paint: what the people of the lower town left behind.
use super::*;
use crate::world::level::cloth::{Dye, INDIGO as BLUE, MADDER, SAFFRON, UNDYED, VERDIGRIS};

pub(super) fn build(b: &mut Builder) {
    quay(b);
    roofs(b);
    bakery(b);
    dock(b);
    yard(b);
    tower(b);
}

/// Stall that stands on its own: two posts with a beam behind, the cloth in front, and a counter with goods.
fn stall(b: &mut Builder, at: Vec3, out: Vec3, w: f32, dye: Dye, seed: i32) {
    let side = Y.cross(out);
    for s in [-1., 1.] {
        let p = at + side * s * (w * 0.5 - 0.1);
        bar(b, Mat::Wood, p - Y * 0.1, p + Y * 2.75, 0.14, 0.14, OAK, true);
    }
    bar(b, Mat::Wood, at - side * w * 0.55 + Y * 2.62, at + side * w * 0.55 + Y * 2.62, 0.12, 0.14, OAK, false);
    b.market_awning(at + Y * 2.72 + out * 0.08, out, w, 2., 0.55, dye);
    b.awning_posts(at + Y * 2.72 + out * 0.08, out, w, 2., 0.55, at.y);
    // Counter of planks on two blocks.
    let c = at + out * 1.05;
    let yaw = dir_yaw(out);
    for s in [-1., 1.] {
        b.solid_at(Mat::Stone, Frame3::yaw(c + side * s * (w * 0.5 - 0.45) + Y * 0.38, yaw), vec3(0.2, 0.38, 0.34));
    }
    for k in 0..3 {
        let f = Frame3::yaw(c + out * (k as f32 - 1.) * 0.29 + Y * 0.81, yaw);
        timber(b.buf(Mat::Ware, c), f, vec3(w * 0.5 - 0.12, 0.045, 0.135), OAK * (0.9 + 0.08 * k as f32));
    }
    b.hull_at(Frame3::yaw(c + Y * 0.8, yaw), vec3(w * 0.5 - 0.12, 0.055, 0.43), Surface::Wood);
    let n = (w / 0.62) as i32;
    for k in 0..n {
        let h = |s: i32| terrain::hash(k, seed, s);
        let p = c + side * ((k as f32 + 0.5) / n as f32 - 0.5) * (w - 0.5) + out * 0.12 * (h(1) - 0.5) + Y * 0.856;
        b.breakable(if h(2) < 0.4 { Ware::Basket((h(3) * 3.) as u8) } else { Ware::Urn((h(3) * 3.) as u8) }, p, h(4) * TAU, if h(2) < 0.4 { 0.7 } else { 1.2 });
    }
}

fn quay(b: &mut Builder) {
    let y = QUAY;
    stall(b, vec3(50.9, y, -7.6), X, 3.2, Dye::Stripes(MADDER, UNDYED, 9), 1);
    stall(b, vec3(50.9, y, -2.6), X, 2.8, Dye::Stripes(BLUE, UNDYED, 8), 2);
    b.market_awning(vec3(53.2, y + 3.1, 5.5), -Z, 3.6, 1.9, 0.6, Dye::Stripes(SAFFRON, UNDYED, 10));
    b.awning_posts(vec3(53.2, y + 3.1, 5.5), -Z, 3.6, 1.9, 0.6, y);
    for (ware, x, z) in [
        (Ware::Amphora(0), 51.8, 4.9), (Ware::Amphora(2), 52.7, 5.0), (Ware::Amphora(1), 53.6, 4.9), (Ware::Basket(1), 54.5, 4.8), (Ware::Crate(0), 50.7, -11.), (Ware::Crate(1), 51.7, -11.2),
        (Ware::Barrel(0), 50.6, 1.), (Ware::Barrel(1), 50.7, 2.), (Ware::Basket(0), 57.2, -9.), (Ware::Plant(0), 57.5, -3.2), (Ware::Plant(1), 57.5, 1.2), (Ware::Plant(2), 57.4, -6.4), (Ware::Tiles, 56.9, 5.1),
    ] {
        b.breakable(ware, vec3(x, y, z), x * 3. + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(50.7, y + 0.556, 3.6));
    // Lines over the quay and out to the first arch.
    b.bunting(vec3(50.9, y + 2.8, -4.1), vec3(57.9, 11.6, 5.7), 0.9, 3);
    b.bunting(vec3(57.9, 11.8, 7.2), vec3(61.5, 12.4, 15.1), 0.7, 4);
    b.prayer_strips(vec3(55.4, y + 3.3, 5.4), vec3(57.4, y + 3.2, 5.4), 0.25, 5);
    panel(b, vec3(56.2, y + 1.9, 5.85), PI, vec2(0.75, 0.95), Motif::Hand, TURQUOISE);
    for z in [-11.3, 4.2] {
        lantern(b, vec3(57.4, y, z), 0.);
    }
    b.litter(vec3(54., y, -3.), 3.4, 9, 10, 11);
    for (a, c, seed) in [(vec3(50.6, 12.7, 5.75), vec3(55., 12.7, 5.75), 1), (vec3(56.75, 12.7, 20.), vec3(56.75, 12.7, 9.), 2)] {
        let out = if seed == 1 { -Z } else { X };
        ledge_garden(b, a, c, out, 2.1, true, seed);
    }
    hem(b, vec3(50.6, y, 5.5), vec3(57.6, y, 5.5), -Z, 0.5, 12);
    // Hooks and lines between the houses in the lake.
    hem(b, vec3(61.4, y, -25.4), vec3(61.4, y, -18.), X, 0.7, 13);
    b.flag_pole(vec3(58.6, y, -25.2), 4.4, vec2(1.6, 0.9), Dye::Sun(MADDER, SAFFRON));
    b.flag_pole(vec3(58.6, y, -29.9), 4.4, vec2(1.6, 0.9), Dye::Sun(BLUE, SAFFRON));
}

fn roofs(b: &mut Builder) {
    let [(_, _, a), (_, _, d), (_, _, e)] = super::town::ROOFS;
    // Washing above the second terrace, between two posts.
    for x in [58.3, 64.7] {
        bar(b, Mat::Wood, vec3(x, d, 25.6), vec3(x, d + 2.5, 25.6), 0.12, 0.12, OAK, true);
    }
    b.laundry(vec3(58.3, d + 2.4, 25.6), vec3(64.7, d + 2.4, 25.6), 0.25, 7);
    for (ware, x, y, z) in [
        (Ware::Plant(1), 62.5, a, 9.7), (Ware::Jar(0), 62.5, a, 13.5), (Ware::Urn(1), 62., a, 13.6), (Ware::Basket(2), 58.6, d, 21.), (Ware::Jar(2), 58.5, d, 22.), (Ware::Crate(0), 64.2, d, 25.1), (Ware::Plant(2), 64.5, d, 20.8),
        (Ware::Amphora(1), 73.9, e, 25.9), (Ware::Amphora(0), 73., e, 26.1), (Ware::Plant(0), 68.6, e, 26.), (Ware::Tiles, 74., e, 21.2), (Ware::Jar(1), 69., e, 20.9), (Ware::Basket(1), 73.8, e, 24.6),
    ] {
        b.breakable(ware, vec3(x, y, z), x + z * 2., 1.);
    }
    b.market_awning(vec3(70.4, e + 2.5, 26.5), -Z, 3., 2., 0.5, Dye::Stripes(VERDIGRIS, UNDYED, 9));
    b.awning_posts(vec3(70.4, e + 2.5, 26.5), -Z, 3., 2., 0.5, e);
    for x in [69., 71.8] {
        bar(b, Mat::Wood, vec3(x, e, 26.55), vec3(x, e + 2.5, 26.55), 0.12, 0.12, OAK, true);
    }
    b.hang(Ware::Lantern(0), vec3(70.4, e + 2.1, 25.2), 0.3, 1.);
    b.bunting(vec3(64.7, d + 2.5, 25.6), vec3(69., e + 2.5, 26.5), 0.5, 8);
    b.litter(vec3(61.5, d, 23.), 2.2, 6, 6, 21);
    b.litter(vec3(71., e, 23.), 2.2, 5, 7, 22);
    b.gems(vec3(61., a, 10.), vec3(61., a, 13.), 3, 0.);
    b.gems(vec3(72.6, e, 22.), vec3(72.6, e, 25.), 3, 0.);
    // Green that hangs from the arches, away from where she climbs.
    for (x0, x1, y, len, seed) in [(78., 82., 14.9, 2.6, 31), (84.2, 88., 14.9, 2., 32), (47., 53., 14.9, 2.2, 33), (77., 81.6, 28.8, 3.1, 34), (56., 61., 28.8, 2.6, 35)] {
        let z = if y > 20. { 15.22 } else { 15.3 };
        terrain::curtain(b, vec3(x0, y, z), vec3(x1, y, z), -Z, len, seed % 2 == 0, seed as u32);
    }
}

fn bakery(b: &mut Builder) {
    let y = 6.6;
    // Roof among the humps of the ovens.
    for x in [78.3, 84.] {
        bar(b, Mat::Wood, vec3(x, y, -7.), vec3(x, y + 2.4, -7.), 0.12, 0.12, OAK, true);
    }
    b.laundry(vec3(78.3, y + 2.3, -7.), vec3(84., y + 2.3, -7.), 0.22, 9);
    for (ware, x, z) in [(Ware::Basket(0), 79.2, 9.), (Ware::Basket(2), 80.2, 9.6), (Ware::Jar(1), 82.8, 2.), (Ware::Crate(1), 78.2, 4.6), (Ware::Crate(0), 79.1, 5.), (Ware::Amphora(0), 83.2, -2.9), (Ware::Urn(0), 82.9, 1.2)] {
        b.breakable(ware, vec3(x, y, z), x + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(88.9, y + 0.556, 11.6));
    b.flag_pole(vec3(76.6, y, -11.2), 4., vec2(1.5, 0.9), Dye::Sun(SAFFRON, MADDER));
    // Painted signs of the house: loaves as spirals over the door and along the lake.
    mural(b, vec3(82., 4.4, 12.8), 0., vec2(3.6, 1.1), Motif::Spiral, [TERRACOTTA, BONE, OCHRE], 0.75);
    mural(b, vec3(90., 4.4, 1.), FRAC_PI_2, vec2(5., 1.1), Motif::Leaf, [INDIGO, BONE, OCHRE], 0.7);
    mural(b, vec3(81., 4.4, -12.), PI, vec2(3.6, 1.1), Motif::Spiral, [TERRACOTTA, BONE, OCHRE], 0.7);
    // Inside, where everything heavy still stands in its place.
    for (k, (x, z, lie)) in [(77.3, 3.8, 0.), (77.2, 7.2, 0.1), (88.3, 1.3, 0.), (87.5, 1.1, 0.), (88.5, 6.4, 0.), (77.3, -3.2, 0.), (77.2, -4.4, 0.), (77.3, -8.4, 1.5), (83.2, -7., 1.45), (78.9, -10.4, 0.)].into_iter().enumerate() {
        super::life::jar(b, vec3(x, -1.5 + if lie > 1. { 0.3 } else { 0. }, z), Quat::from_rotation_y(k as f32 * 1.3) * Quat::from_rotation_x(lie), 0.85 + 0.08 * (k % 3) as f32, [TERRACOTTA, OCHRE, BONE * 0.8][k % 3]);
    }
    for (k, z) in [7.4, 8.1, 8.8, 9.5, 10.3, 11.1].into_iter().enumerate() {
        super::life::jar(b, vec3(85.3, -0.5, z), Quat::from_rotation_y(k as f32), 0.34 + 0.05 * (k % 3) as f32, [TERRACOTTA, TURQUOISE, OCHRE][k % 3]);
    }
    panel(b, vec3(89.2, 0.4, 9.), -FRAC_PI_2, vec2(1.3, 0.9), Motif::Leaf, TERRACOTTA);
    mural(b, vec3(80., 0.7, -11.2), 0., vec2(2.4, 0.9), Motif::Jaguar, [TERRACOTTA, BONE, OCHRE], 0.6);
    mural(b, vec3(76.5, 0.5, -6.), FRAC_PI_2, vec2(2.6, 0.9), Motif::Spiral, [INDIGO, BONE, TERRACOTTA], 0.6);
    // Courses of brick inside the domes, and the pane on top through which the day comes in.
    for z in [-1., -5.2, -9.4] {
        let c = vec3(86.2, 0., z);
        for k in 1..6 {
            let a = k as f32 / 6. * FRAC_PI_2;
            let (r, h) = (1.6 * 1.42 * a.sin(), 1.75 + 1.6 * a.cos());
            let g = b.buf(Mat::Plaster, c);
            g.tint = vec3(0.4, 0.27, 0.22);
            g.lathe(Frame3::at(c), &[(r - 0.045, h - 0.01), (r - 0.03, h - 0.05), (r + 0.01, h - 0.05)], 24, false);
            g.tint = Vec3::ONE;
        }
        b.buf(Mat::Ember, c).lathe(Frame3::at(c + Y * 3.26), &[(0., 0.), (0.2, 0.01), (0.26, 0.05), (0.26, 0.08)], 16, true);
        b.light_shaft(c + Y * 3.2, c + Y * 0.9, 0.55);
    }
    // Loaves of stone-hard bread and a few gems on the sills of the ovens.
    b.gems(vec3(86.2, 0.2, -1.6), vec3(86.2, 0.2, -0.4), 2, 0.);
    b.gems(vec3(86.2, 0.2, -5.8), vec3(86.2, 0.2, -4.6), 2, 0.);
}

fn dock(b: &mut Builder) {
    let (x0, x1, z0, z1) = (80.1, 88.3, -30.8, -24.4);
    // Painted band all around and the picture of the mill.
    frieze(b, vec3(x0, 8.9, z1), vec3(x0, 8.9, z0), 0.6, TERRACOTTA, 3);
    frieze(b, vec3(x1, 8.9, z0), vec3(x1, 8.9, z1), 0.6, TERRACOTTA, 4);
    frieze(b, vec3(x1, 8.9, z1), vec3(x0, 8.9, z1), 0.6, TERRACOTTA, 5);
    mural(b, vec3(84.6, 7.2, z1), PI, vec2(2.6, 0.95), Motif::Spiral, [INDIGO, BONE, OCHRE], 0.75);
    mural(b, vec3(x1, 7.2, -27.4), -FRAC_PI_2, vec2(1.9, 0.95), Motif::Leaf, [TERRACOTTA, BONE, OCHRE], 0.7);
    brazier(b, vec3(87.3, QUAY, -30.), 1.1);
    super::mill::sacks(b, vec3(80.75, QUAY, -29.6), FRAC_PI_2, 2, 2, 9);
    // Hoist over the shaft: beam, pulley and the basket that has hung there ever since.
    bar(b, Mat::Wood, vec3(85.9, 9.5, z0), vec3(85.9, 9.5, z1), 0.22, 0.26, OAK, false);
    b.buf(Mat::Gold, vec3(85.9, 9.1, -26.)).lathe(Frame3 { at: vec3(85.84, 9.14, -26.2), rot: Quat::from_rotation_z(-FRAC_PI_2) }, &[(0., 0.), (0.24, 0.), (0.2, 0.06), (0.24, 0.12), (0., 0.12)], 18, false);
    b.hang(Ware::Basket(1), vec3(85.9, 9., -26.2), 1.7, 1.1);
    b.hang(Ware::Lantern(1), vec3(82., 9.7, -28.2), 0.8, 1.);
    b.breakable(Ware::Crate(1), vec3(80.8, QUAY, -25.2), 0.2, 1.);
    b.litter(vec3(82., QUAY, -28.), 1.3, 5, 3, 41);
    // Outside: the gate to the yard and the wall above the lake.
    for s in [-1., 1.] {
        b.show_tinted(Mat::Plaster, vec3(84. + s * 1.2 - 0.2, QUAY, -31.5), vec3(84. + s * 1.2 + 0.2, 8.3, -31.4), TERRACOTTA);
    }
    b.show_tinted(Mat::Plaster, vec3(82.5, 8.3, -31.55), vec3(85.5, 8.65, -31.4), TERRACOTTA);
    frieze(b, vec3(88.9, 9.25, -31.4), vec3(79.5, 9.25, -31.4), 0.7, TURQUOISE, 6);
    mural(b, vec3(87.2, 7.2, -31.4), PI, vec2(1.3, 1.1), Motif::Jaguar, [TERRACOTTA, BONE, INDIGO], 0.7);
    frieze(b, vec3(79.5, 9.6, -23.7), vec3(88.9, 9.6, -23.7), 0.8, TURQUOISE, 7);
    mural(b, vec3(84.2, 6.9, -23.7), 0., vec2(3.4, 1.3), Motif::Spiral, [INDIGO, BONE, OCHRE], 0.7);
    terrain::curtain(b, vec3(85.5, 10.3, -23.6), vec3(88.8, 10.3, -23.6), Z, 2.4, true, 44);
}

fn yard(b: &mut Builder) {
    let y = QUAY;
    b.market_awning(vec3(81., y + 2.75, -31.45), -Z, 2.4, 1.6, 0.5, Dye::Stripes(MADDER, UNDYED, 7));
    b.awning_posts(vec3(81., y + 2.75, -31.45), -Z, 2.4, 1.6, 0.5, y);
    for (ware, x, z) in [(Ware::Basket(0), 80.3, -32.1), (Ware::Basket(1), 81.2, -32.), (Ware::Urn(2), 81.9, -32.), (Ware::Plant(0), 86., -31.9), (Ware::Plant(1), 88.5, -31.9), (Ware::Tiles, 74.2, -43.3), (Ware::Plant(2), 74., -29.4), (Ware::Plant(1), 74., -25.8)] {
        b.breakable(ware, vec3(x, y, z), x + z, 1.);
    }
    // Pennants from house to house, and lanterns under the roof of the shed.
    b.bunting(vec3(80.9, 10.2, -36.3), vec3(86., 10.2, -31.5), 0.8, 51);
    b.bunting(vec3(80.9, 10.2, -38.), vec3(90.6, 9.6, -43.6), 1., 52);
    b.bunting(vec3(86., 10.2, -31.5), vec3(94.5, 11.3, -26.), 0.9, 53);
    for x in [88.8, 92.4] {
        b.hang(Ware::Lantern(2), vec3(x, y + 3.35, -39.2), 0.25, 1.);
    }
    b.hang(Ware::Gourd, vec3(90.6, y + 3.3, -38.9), 0.3, 1.);
    b.chimes(vec3(87.2, y + 3., -38.1), 0.15);
    b.flag_pole(vec3(74.3, y, -29.7), 5.6, vec2(1.8, 1.), Dye::Sun(MADDER, SAFFRON));
    b.flag_pole(vec3(94.2, y, -32.6), 5.6, vec2(1.8, 1.), Dye::Sun(BLUE, SAFFRON));
    b.litter(vec3(84., y, -35.), 4., 8, 12, 54);
    b.litter(vec3(98.4, y, -22.), 2.4, 4, 9, 55);
    hem(b, vec3(73.6, y, -43.7), vec3(73.6, y, -36.), X, 0.6, 56);
    hem(b, vec3(82., y, -43.8), vec3(86.6, y, -43.8), Z, 0.6, 57);
    hem(b, vec3(95.8, y, -24.), vec3(95.8, y, -10.5), X, 0.55, 58);
    hem(b, vec3(95.8, y, -6.), vec3(95.8, y, 8.4), X, 0.55, 59);
    ledge_garden(b, vec3(95.65, 11.8, -12.), vec3(95.65, 11.8, -20.), X, 2.4, true, 60);
    ledge_garden(b, vec3(74., 11.8, -25.06), vec3(79., 11.8, -25.06), -Z, 1.9, true, 61);
    for (x, z) in [(97.6, -42.6), (96.4, -2.)] {
        brazier(b, vec3(x, y, z), 1.25);
    }
    cart(b, vec3(97., y, -26.8), 0.5);
    super::mill::sacks(b, vec3(96.5, y, 1.6), FRAC_PI_2, 2, 2, 12);
    // Signs on the long wall of the quay and behind the wheel.
    for (z, sign) in [(-14.6, Motif::Spiral), (-1.2, Motif::Jaguar), (4.4, Motif::Leaf)] {
        panel(b, vec3(95.55, y + 2.6, z), FRAC_PI_2, vec2(0.95, 1.15), sign, TURQUOISE);
    }
    mural(b, vec3(112., 10.6, -44.05), 0., vec2(4.6, 3.), Motif::Spiral, [INDIGO, BONE, TERRACOTTA], 0.72);
    mural(b, vec3(114., 10.6, 9.05), PI, vec2(3.6, 2.6), Motif::Jaguar, [TERRACOTTA, BONE, INDIGO], 0.72);
    hem(b, vec3(107.4, y, -43.7), vec3(118., y, -43.7), Z, 0.9, 62);
    hem(b, vec3(118., y, 8.6), vec3(107.4, y, 8.6), -Z, 0.9, 63);
    stela(b, vec3(110.4, y, -39.), 0.6, 2.6, 0.05, Motif::Spiral, 64);
    fallen_pillar(b, vec3(115., y, -37.), 2.3, 0.45, 3, 65);
}
/// Cart for the sacks, with two solid wheels, its shafts on the ground.
fn cart(b: &mut Builder, at: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| at + q * vec3(x, y, z);
    for s in [-1., 1.] {
        let f = Frame3 { at: p(s * 0.72, 0.58, 0.2), rot: q * Quat::from_rotation_z(-FRAC_PI_2) };
        let g = b.buf(Mat::Ware, at);
        g.tint = BEAM;
        let first = g.verts.len();
        g.lathe(f, &[(0., -0.07), (0.1, -0.07), (0.12, -0.04), (0.54, -0.04), (0.58, 0.), (0.54, 0.04), (0.12, 0.04), (0.1, 0.07), (0., 0.07)], 22, false);
        g.verts[first..].iter_mut().for_each(|v| v.uv = [0.; 2]);
        g.tint = Vec3::ONE;
        bar(b, Mat::Wood, p(s * 0.42, 0.72, 1.), p(s * 0.34, 0.12, 2.9), 0.09, 0.09, OAK, false);
    }
    bar(b, Mat::Wood, p(-0.75, 0.58, 0.2), p(0.75, 0.58, 0.2), 0.1, 0.1, OAK, false);
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.29;
        bar(b, Mat::Wood, p(x, 0.78, -0.95), p(x, 0.78, 1.15), 0.27, 0.06, OAK * (0.88 + 0.05 * k as f32), false);
    }
    for s in [-1., 1.] {
        bar(b, Mat::Wood, p(s * 0.58, 0.98, -0.95), p(s * 0.58, 0.98, 1.15), 0.05, 0.3, OAK * 0.9, false);
    }
    b.hull_at(Frame3 { at: p(0., 0.56, 0.1), rot: q }, vec3(0.74, 0.56, 1.06), Surface::Wood);
    for (k, z) in [-0.5, 0.15, 0.75].into_iter().enumerate() {
        super::mill::sack(b, p(0.05 * k as f32, 0.8, z), yaw + k as f32, 0.9, 70 + k as i32);
    }
}

fn tower(b: &mut Builder) {
    let floor = super::head::FLOOR;
    // Long cloths on the faces that she only looks at.
    for x in [95.4, 101.4] {
        b.scroll(vec3(x, 27.2, 8.9), -Z, 1.3, 3.9, Dye::Sun(MADDER, SAFFRON));
    }
    for z in [12., 18.] {
        b.scroll(vec3(106.1, 24.5, z), X, 1.5, 5.5, Dye::Sun(BLUE, SAFFRON));
    }
    for (x, z, c) in [(93.7, 9.9, MADDER), (105.2, 20.2, BLUE)] {
        b.flag_pole(vec3(x, floor, z), 4.6, vec2(1.7, 1.), Dye::Sun(c, SAFFRON));
    }
    for (ware, x, z) in [(Ware::Plant(0), 94., 20.2), (Ware::Plant(2), 100.2, 20.3), (Ware::Amphora(2), 95.4, 9.9), (Ware::Jar(0), 96.2, 9.8), (Ware::Jar(3), 105., 10.), (Ware::Basket(1), 100.8, 9.9)] {
        b.breakable(ware, vec3(x, floor, z), x + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(94.2, floor + 0.556, 11.6));
    b.litter(vec3(97., floor, 13.), 2.4, 6, 6, 81);
    hem(b, vec3(93.6, floor, 14.8), vec3(93.6, floor, 10.6), X, 0.5, 82);
    // The gate of the channel, in full paint, and a chime in its passage.
    for s in [-1., 1.] {
        mural(b, vec3(83.9, 31.6, 17. + s * 2.9), FRAC_PI_2, vec2(1.1, 1.6), Motif::Hand, [TERRACOTTA, BONE, INDIGO], 0.75);
        mural(b, vec3(82.1, 31.6, 17. + s * 2.9), -FRAC_PI_2, vec2(1.1, 1.6), Motif::Spiral, [INDIGO, BONE, TERRACOTTA], 0.75);
        b.flag_pole(vec3(83., 34.8, 17. + s * 3.6), 3.2, vec2(1.5, 0.9), Dye::Sun(SAFFRON, MADDER));
    }
    b.gems(vec3(80., floor, 17.), vec3(70., floor, 17.), 5, 0.);
    b.gems(vec3(61., floor, 17.), vec3(50., floor, 17.), 5, 0.);
}
