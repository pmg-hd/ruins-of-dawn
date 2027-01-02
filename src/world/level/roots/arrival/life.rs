//! What people left here and what grows and moves around it. None of it is in the way.
use super::{super::kit::*, crag::*, *};
use super::super::super::{cloth::Dye, wares::Ware};
use std::f32::consts::{FRAC_PI_2, PI};
use terrain::hash;

const RED: Vec3 = vec3(0.8, 0.27, 0.18);
const GOLD: Vec3 = vec3(0.96, 0.72, 0.3);
const TEAL: Vec3 = vec3(0.16, 0.55, 0.54);
const CREAM: Vec3 = vec3(0.96, 0.9, 0.78);

/// Jars and urns close together, as somebody put them down.
fn offerings(b: &mut Builder, at: Vec3, seed: i32, n: i32) {
    for k in 0..n {
        let h = |s: i32| hash(seed, k, s);
        let p = at + yaw_dir(k as f32 * 2.4 + h(1)) * (0.24 + 0.27 * (k as f32).sqrt());
        let ware = if k == 0 { Ware::Jar((h(2) * 4.) as u8) } else { Ware::Urn((h(2) * 3.) as u8) };
        b.breakable(ware, p, h(3) * TAU, 0.9 + 0.3 * h(4));
    }
}

pub(super) fn rim(b: &mut Builder) {
    let on = |x: f32, z: f32| land::on_ground(x, z);
    b.area = Area::Exterior;
    // The living gate half way: what lies behind it shows through it, bright against the shade.
    root_arch(b, on(15.9, -165.), on(25.4, -165.6), 4.6, 0.42, 91);
    for (x, z, h, r, seed) in [(13.4, -187.6, 9., 5., 301), (34.2, -178.4, 10., 5.4, 302), (9.2, -160.5, 9.5, 5., 303), (31.6, -159.8, 8.4, 4.6, 304), (8.4, -143., 7.6, 4.2, 305), (33.4, -143.6, 8., 4.4, 306)] {
        terrain::tree(b, vec3(x, 68.2, z), h, r, 0.1 * hash(seed, 1, 1), seed as u32);
    }
    // Trees in the hollow way itself. Their crowns close over the path as far as the gate of roots, and behind it there is light.
    for (x, z, h, r, seed) in [(17.8, -188.8, 9.4, 4.8, 321), (29.8, -181.4, 10.2, 5., 322), (20., -179.6, 9., 4.6, 323), (29.2, -171.8, 9.6, 4.8, 324), (18.6, -171.2, 10., 4.8, 325), (15.8, -158.8, 8.6, 4.4, 326), (26.2, -157.2, 8.8, 4.2, 327)] {
        terrain::tree(b, on(x, z) - Y * 0.1, h, r, 0.12 * hash(seed, 2, 1), seed as u32);
    }
    for (x, z) in [(23.4, -183.), (25.6, -175.2), (22., -168.6), (20.8, -158.4)] {
        b.level.shafts.push((vec3(x + 2.4, 72.5, z - 1.6), vec3(x, 63.9, z), 1.5));
    }
    // Waystone of the pilgrims with its strips of paper.
    stela(b, on(29.6, -177.2), -2.2, 2.3, 0.07, Motif::Hand, 92);
    offerings(b, on(28.6, -178.6) + Y * 0.02, 93, 4);
    b.prayer_strips(vec3(16.4, 67.4, -171.6), vec3(28., 67.6, -172.4), 0.9, 94);
    b.prayer_strips(vec3(15.2, 67.2, -155.), vec3(28.6, 67.3, -156.), 1., 95);
    b.chimes(vec3(20.6, 69., -165.3), 0.5);
    for (k, (x, z)) in [(16.4, -185.), (33.6, -183.), (28.4, -169.6), (14.2, -158.6), (27.6, -160.4), (13., -149.)].into_iter().enumerate() {
        let p = on(x, z);
        terrain::fern(b, p, 1.1, 700 + k as u32);
        terrain::broad_herb(b, p + vec3(1.1, 0., 0.7), 0.9, 720 + k as u32);
        terrain::irises(b, on(x + 0.6, z - 1.2), 0.7, 740 + k as u32);
        terrain::rock(b, on(x - 1.2, z + 0.8) + Y * 0.1, vec3(0.6, 0.45, 0.5), 760 + k as i32);
    }
    b.litter(vec3(21.5, 64.02, -147.5), 4.5, 5, 24, 96);
    // ---------- The overlook ----------
    b.area = Area::Highlands;
    brazier(b, vec3(13.6, 64., -139.6), 1.1);
    brazier(b, vec3(27.4, 64., -139.6), 1.1);
    for (k, x) in [15.6, 26.4].into_iter().enumerate() {
        b.flag_pole(vec3(x, 64., -133.4), 5.6, vec2(2.1, 1.1), Dye::Sun(if k == 0 { RED } else { TEAL }, GOLD));
    }
    for (k, (x, z)) in [(13.4, -133.6), (27.6, -133.6), (27.6, -137.)].into_iter().enumerate() {
        b.breakable(Ware::Plant(k as u8), vec3(x, 64., z), k as f32, 1.);
    }
    offerings(b, vec3(25.6, 64., -139.), 97, 5);
    b.gems(vec3(10.9, 63.2, -134.9), vec3(7., 61.4, -134.9), 3, 0.);
    b.level.camera_hints.push(crate::world::CameraHint { min: vec3(17.2, 63., -134.6), max: vec3(24.8, 66.5, -129.8), dir: vec3(-0.1, -0.3, 1.).normalize(), dist: 5.6, fov: 0.98 });
    // Cloth of the old festival, down the front.
    for (x, dye) in [(14.6, Dye::Bands(RED, GOLD)), (26.9, Dye::Bands(TEAL, CREAM))] {
        b.scroll(vec3(x, 62.9, -132.25), Z, 1.6, 5.2, dye);
    }
}

pub(super) fn wall(b: &mut Builder) {
    // Hanging gardens below the shelves.
    for (k, (a, c, z, y, len)) in [
        (5.4, 3.8, -132.75, 60.7, 2.4), (1.0, -0.4, -131.6, 60.3, 2.), (4.6, 1.2, -130.1, 55.2, 3.2), (-2., -7.6, -128.9, 55.2, 2.8), (-9., -11.4, -128.1, 58., 2.4),
        (-26., -28.4, -126.6, 57.6, 2.6), (-32., -36.4, -126.8, 52.6, 3.), (-49., -52., -121.6, 51.4, 3.4), (-24.6, -27.6, -126.5, 38.5, 2.6),
    ].into_iter().enumerate() {
        ledge_garden(b, vec3(a, y, z), vec3(c, y, z), Z, len, k % 2 == 0, 110 + k as i32);
    }
    for (k, (a, c, y)) in [(9., 6., 63.4), (-1.4, -4., 65.7), (-14., -17.4, 62.4), (-25.5, -29., 62.8), (-35., -39., 60.2)].into_iter().enumerate() {
        let z = |x: f32| face(x, y) + 0.35;
        terrain::hanging_vines(b, vec3(a, y, z(a)), vec3(c, y, z(c)), Z, 3.4, 130 + k as u32);
    }
    lianas(b, vec3(-20.9, 67.5, -129.6), vec3(-22.4, 66.6, -132.8), 3.4, 136);
    lianas(b, vec3(-38.4, 57.2, -126.4), vec3(-40.6, 57.2, -130.), 1.2, 137);
    // A jaguar looks out of the rock over the last jumps.
    jaguar_head(b, vec3(-41.5, 61.6, face(-41.5, 61.6) - 0.7), 0.15, 1.7);
    // ---------- Things to find ----------
    b.gems(vec3(-1.6, 62.3, -131.), vec3(-4.6, 62.3, -131.), 3, 0.);
    b.gems(vec3(-17.4, 59.6, -128.6), vec3(-23.6, 59.4, -128.6), 5, -0.35);
    // Under the ledges, for whoever looks down or falls: a pilgrim's store.
    offerings(b, vec3(3.6, 55.2, -132.6), 98, 5);
    b.item(Pickup::Gem, vec3(2.4, 55.95, -131.6));
    b.item(Pickup::Gem, vec3(1.4, 55.95, -131.4));
    // On the landing that only the swing reaches.
    b.breakable(Ware::Amphora(1), vec3(-28.9, 57.6, -131.), 0.4, 1.);
    b.breakable(Ware::Crate(0), vec3(-27.6, 57.6, -131.4), 0.2, 1.);
    b.item(Pickup::Gem, vec3(-30.2, 58.35, -128.9));
    // Behind the fall.
    offerings(b, vec3(-21.8, 52.6, -131.6), 99, 4);
    b.item(Pickup::Gem, vec3(-20.4, 53.35, -131.4));
    b.item(Pickup::Gem, vec3(-19.2, 53.35, -131.4));
    b.gems(vec3(-40.4, 54., -128.3), vec3(-44., 54., -127.1), 2, 0.);

    // ---------- The place to rest ----------
    let y = tunnel::TOP;
    b.item(Pickup::Medkit, vec3(-54.6, y + 0.556, -121.7));
    balustrade(b, vec3(-49.6, y, -122.5), vec3(-53.6, y, -120.1), 141);
    fallen_pillar(b, vec3(-55.6, y, -120.4), 0.6, 0.34, 3, 142);
    offerings(b, vec3(-50.4, y, -126.4), 143, 5);
    b.breakable(Ware::Basket(0), vec3(-55.6, y, -122.4), 0.9, 1.);
    b.breakable(Ware::Amphora(2), vec3(-48.6, y, -128.4), 0.3, 1.);
    b.flag_pole(vec3(-48.8, y, -123.2), 4.2, vec2(1.6, 0.9), Dye::Sun(RED, CREAM));
    b.prayer_strips(vec3(-48.8, y + 3.4, -123.2), vec3(-50.3, y + 3.9, -127.6), 0.5, 144);
    b.litter(vec3(-51., y + 0.02, -123.6), 2.6, 5, 9, 145);
}

pub(super) fn tunnel(b: &mut Builder) {
    let m = tunnel::MIDDLE;
    for (k, (x, z)) in [(-5.7, -5.7), (5.7, 5.7), (-5.7, 5.7), (5.6, -5.6)].into_iter().enumerate() {
        offerings(b, m + vec3(x, 0., z), 150 + k as i32, 3 + k as i32 % 2);
    }
    b.breakable(Ware::Amphora(0), m + vec3(2.1, 0., 5.8), 0.5, 1.);
    b.breakable(Ware::Amphora(3), m + vec3(-2.1, 0., -5.8), 1.5, 1.);
    b.litter(m + Y * 0.02, 5., 9, 12, 155);
    roots(b, &[m + vec3(-6.6, 5.4, 3.), m + vec3(-5.9, 3., 2.9), m + vec3(-6., 1., 2.3), m + vec3(-5., 0.1, 1.6)], 0.16, 156);
    roots(b, &[m + vec3(6.7, 4.6, -3.1), m + vec3(6., 2.6, -2.9), m + vec3(6.1, 0.9, -2.4), m + vec3(5.2, 0.1, -2.)], 0.14, 157);
    b.item(Pickup::Medkit, vec3(tunnel::EXIT, 42.95 + 0.556, -144.3));
    b.bead_curtain(vec3(m.x + 6.9, m.y + 2.6, m.z), X, 2.8, 2.2, 158);
    b.urn_shelf(vec3(-28.6, 46.6, m.z - 1.58), Z, 1.6, 159);
}

pub(super) fn court(b: &mut Builder) {
    let y = COURT;
    // Shade of the guards on both sides of the gate.
    for (k, (x, dye)) in [(-9., Dye::Stripes(RED, CREAM, 5)), (9.4, Dye::Stripes(TEAL, CREAM, 5))].into_iter().enumerate() {
        let back = vec3(x, y + 3., -91.9);
        b.market_awning(back, -Z, 4., 2.6, 0.7, dye);
        b.awning_posts(back, -Z, 4., 2.6, 0.7, y);
        for (i, ware) in [Ware::Crate(k as u8), Ware::Amphora(k as u8), Ware::Barrel(k as u8), Ware::Basket(k as u8)].into_iter().enumerate() {
            b.breakable(ware, vec3(x - 1.4 + i as f32 * 0.95, y, -92.9 - 0.25 * (i % 2) as f32), 0.3 * i as f32, 1.);
        }
    }
    // Cover in the open, for what wakes when a cord is cut.
    low_wall(b, vec2(-7., -102.), vec2(-4., -101.2), y, 1.05, 160);
    low_wall(b, vec2(5.2, -109.8), vec2(8., -111.), y, 1.1, 161);
    fallen_pillar(b, vec3(-9.5, y, -109.), 0.7, 0.42, 4, 162);
    tilted_slab(b, vec3(8.6, y + 0.3, -99.4), 0.5, vec3(1.2, 0.16, 0.8), vec2(0.3, 0.1), 163);
    for (k, (x, z)) in [(-5.2, -99.6), (6.4, -113.), (11.4, -105.6)].into_iter().enumerate() {
        b.breakable(Ware::Barrel(k as u8 + 1), vec3(x, y, z), k as f32, 1.);
        b.breakable(Ware::Crate(k as u8 + 1), vec3(x + 0.95, y, z + 0.4), k as f32 * 0.4, 1.);
    }
    for (k, s) in [-1., 1.].into_iter().enumerate() {
        stela(b, vec3(s * 6.6, y, -96.6), PI + s * 0.3, 3., 0.05 * s, if k == 0 { Motif::Jaguar } else { Motif::Leaf }, 164 + k as i32);
        b.scroll(vec3(s * 2.75, y + 6.1, -94.25), -Z, 1.1, 3.2, Dye::Sun(if k == 0 { RED } else { TEAL }, GOLD));
    }
    b.bunting(vec3(-3.4, 32.4, -94.), vec3(-13.3, 32.6, -96.2), 1.3, 166);
    b.bunting(vec3(3.4, 32.4, -94.), vec3(14.2, 31.4, -101.6), 1.4, 167);
    b.laundry(vec3(-18., y + 3.1, -92.6), vec3(-23.4, y + 3.1, -94.4), 0.35, 168);
    // The hand of the city, half sunk in the bank of the lake. It shows the way to whoever comes down the wall.
    open_hand(b, vec3(-36.4, 23.6, -119.4), 1.1, 6.4);
    // ---------- Green ----------
    for (x, z, h, r, seed) in [(-38., -113., 8., 5., 311), (-41., -104., 7., 4.4, 312), (24.5, -117., 9., 5.4, 313), (27., -106., 7.4, 4.6, 314), (-25.5, -101.5, 6.4, 4., 315), (11., -120.5, 8., 4.8, 316)] {
        terrain::tree(b, land::on_ground(x, z), h, r, 0.12, seed as u32);
    }
    for k in 0..26 {
        let h = |s: i32| hash(k, 17, 900 + s);
        // Around the lake, at the height of its bank.
        let a = k as f32 / 26. * TAU;
        let p = vec2(-25. + a.sin() * (12.3 + h(1)), -118.2 + a.cos() * (9.2 + h(2)));
        if p.y < -126. { continue }
        let at = land::on_ground(p.x, p.y);
        match k % 4 {
            0 => terrain::irises(b, at, 0.9, 800 + k as u32),
            1 => terrain::fern(b, at, 0.9 + 0.4 * h(3), 800 + k as u32),
            2 => terrain::broad_herb(b, at, 0.9 + 0.4 * h(3), 800 + k as u32),
            _ => terrain::rock(b, at, vec3(0.7 + h(3), 0.5 + 0.3 * h(4), 0.7 + h(5)), 800 + k),
        }
    }
    hem(b, vec3(-8., y, -92.1), vec3(-22., y, -92.1), -Z, 0.8, 171);
    hem(b, vec3(8., y, -92.1), vec3(21., y, -92.1), -Z, 0.8, 172);
    strangler(b, vec3(-19.5, 33., -91.9), PI, 7., 4.6, 0.03, 4.4, 173);
    thicket(b, vec2(18.5, -115.5), 2.3);
    thicket(b, vec2(-14.5, -101.), 2.);
    b.item(Pickup::Medkit, vec3(4.2, y + 0.556, -112.4));
    b.gems(vec3(17., y, -101.8), vec3(18.6, y, -103.6), 3, 0.);
    b.gems(vec3(-25., 23., -118.), vec3(-28., 23., -120.), 3, 0.);
    b.gems(vec3(-23.8, 38.5, -128.4), vec3(-26.6, 38.5, -128.4), 3, 0.);
    let _ = FRAC_PI_2;
}
