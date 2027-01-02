//! What makes the way and the forum look lived in: wares, carts, stalls, gardens in stone, cloth in the colours of the quarters.
use super::*;

pub(super) fn build(b: &mut Builder) {
    landing(b);
    precinct(b);
    terrace(b);
    let whole = b.area;
    for (ward, parts) in [(1, &[square][..]), (2, &[forum_rim, stalls, signs][..]), (3, &[gardens][..])] {
        b.area = Area::Ward(ward);
        parts.iter().for_each(|f| f(b));
    }
    b.area = whole;
}

fn wares(b: &mut Builder, all: &[(Ware, f32, f32, f32)]) {
    for (k, (w, x, y, z)) in all.iter().enumerate() {
        b.breakable(*w, vec3(*x, *y, *z), x * 1.7 + z + k as f32, 0.94 + 0.12 * terrain::hash((x * 10.) as i32, (z * 10.) as i32, 9));
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Green { Fern, Herb, Bush(f32), Tree(f32) }
/// Round tub of carved stone with something growing in it. High enough to hide behind from half a metre of radius on.
pub(super) fn tub(b: &mut Builder, at: Vec3, r: f32, high: f32, green: Green, seed: u32) {
    let rim = [(r * 0.72, -0.05), (r * 0.78, 0.06), (r * 0.7, 0.13), (r * 0.94, high * 0.62), (r * 0.98, high - 0.16), (r * 1.08, high - 0.12), (r * 1.08, high - 0.02), (r * 1.02, high), (r * 0.86, high), (r * 0.84, high - 0.1)];
    let f = Frame3::at(at);
    let g = b.buf(Mat::Plaster, at);
    g.tint = [LIMEWASH, TERRACOTTA, BONE][seed as usize % 3] * 0.95;
    g.lathe(f, &rim, 26, false);
    g.tint = [TURQUOISE, OCHRE, TERRACOTTA][seed as usize % 3];
    g.lathe(f, &[(r * 0.97, high - 0.34), (r * 1.01, high - 0.33), (r * 1.02, high - 0.24), (r * 0.97, high - 0.22)], 26, false);
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Plaster, at);
    g.tint = vec3(0.34, 0.25, 0.18);
    g.lathe(f, &[(r * 0.88, high - 0.1), (0., high - 0.03)], 14, false);
    g.tint = Vec3::ONE;
    let mut hull = Buf::default();
    hull.lathe(f, &[(r * 0.8, 0.), (r * 1.06, high * 0.85), (r * 1.06, high), (0., high)], 14, false);
    b.mesh_hull(&hull, Surface::Stone);
    b.footprints.push(Footprint { center: flat(at), half: Vec2::splat(r), yaw: 0., y: at.y });
    let soil = at + Y * (high - 0.06);
    match green {
        Green::Fern => {
            terrain::fern(b, soil, r * 0.95, seed);
            terrain::fern(b, soil + vec3(r * 0.4, 0., r * 0.2), r * 0.6, seed + 1);
        }
        Green::Herb => {
            terrain::broad_herb(b, soil, r * 1.05, seed);
            terrain::irises(b, soil + vec3(0.1, 0., r * 0.3), 0.6, seed + 2);
        }
        Green::Bush(hue) => terrain::bush(b, soil + Y * r * 0.45, r * 0.95, hue, seed),
        Green::Tree(hue) => terrain::tree(b, soil, 2.2 + r, 1.3 + r * 0.9, hue, seed),
    }
}
/// Two-wheeled cart with its shafts on the ground, along `yaw`. Its bed is 0.95 m high: cover, and a step up to an awning.
fn cart(b: &mut Builder, at: Vec3, yaw: f32, load: i32) {
    let f = Frame3::yaw(at, yaw);
    let tone = vec3(0.92, 0.7, 0.5);
    for k in 0..5 {
        b.show_at(Mat::Wood, Frame3::yaw(f.p(vec3((k as f32 - 2.) * 0.27, 0.72, 0.)), yaw), vec3(0.128, 0.035, 1.15), tone * (0.85 + 0.2 * terrain::hash(k, load, 3)));
    }
    for s in [-1., 1.] {
        b.show_at(Mat::Wood, Frame3::yaw(f.p(vec3(s * 0.67, 0.86, 0.)), yaw), vec3(0.03, 0.12, 1.15), tone * 0.9);
        let g = b.buf(Mat::Wood, at);
        g.tint = tone * 0.8;
        g.tube(&[f.p(vec3(s * 0.55, 0.68, 1.)), f.p(vec3(s * 0.5, 0.45, 1.8)), f.p(vec3(s * 0.42, 0.05, 2.5))], 0.045, 0.035, 7);
        let hub = f.p(vec3(s * 0.84, 0.56, -0.1));
        let (u, v) = (f.rot * Z, Y);
        for (r, thick) in [(0.53, 0.05), (0.13, 0.07)] {
            let hoop: Vec<Vec3> = (0..=24).map(|i| { let a = i as f32 / 24. * TAU; hub + u * (a.cos() * r) + v * (a.sin() * r) }).collect();
            g.tube(&hoop, thick, thick, 6);
        }
        for i in 0..8 {
            let a = i as f32 / 8. * TAU + 0.2;
            g.tube(&[hub, hub + (u * a.cos() + v * a.sin()) * 0.5], 0.03, 0.025, 5);
        }
        g.tint = Vec3::ONE;
    }
    for z in [-1.12, 1.12] {
        b.show_at(Mat::Wood, Frame3::yaw(f.p(vec3(0., 0.84, z)), yaw), vec3(0.68, 0.1, 0.03), tone * 0.95);
    }
    b.hull_at(Frame3::yaw(f.p(vec3(0., 0.5, 0.)), yaw), vec3(0.74, 0.48, 1.18), Surface::Wood);
    for (k, (x, z)) in [(-0.3, -0.6), (0.3, 0.1)].into_iter().enumerate() {
        b.breakable([Ware::Basket((load + k as i32) as u8 % 3), Ware::Jar(load as u8 % 4)][k], f.p(vec3(x, 0.98, z)), yaw + k as f32, 0.9);
    }
}

fn landing(b: &mut Builder) {
    let y = LANDING;
    for s in [-1., 1.] {
        tub(b, vec3(s * 17.6, y, -81.9), 1.35, 0.72, Green::Tree(if s < 0. { 1.8 } else { 1.55 }), 311 + s as i32 as u32 % 7);
        tub(b, vec3(s * 12.9, y, -78.3), 0.62, 0.75, Green::Herb, 320);
        plain::fire(b, vec3(s * 5.9, y, -78.5), 1.5);
        hem(b, vec3(s * 20.9, y, -84.4), vec3(s * 20.9, y, -78.), X * -s, 0.8, 71);
        hem(b, vec3(s * 20.2, y, -84.66), vec3(s * 13., y, -84.66), Z, 0.55, 72);
        b.scroll(vec3(s * 5.6, y + 6.4, -84.6), Z, 1.5, 4.2, Dye::Sun(silk::MADDER, silk::SAFFRON));
    }
    wares(b, &[
        (Ware::Amphora(0), 8.4, y, -83.9), (Ware::Jar(1), 9.3, y, -83.7), (Ware::Jar(2), 8.9, y, -82.9),
        (Ware::Crate(0), -8.6, y, -83.8), (Ware::Basket(1), -9.5, y, -83.5), (Ware::Plant(0), 14.6, y, -78.1), (Ware::Plant(1), -15.2, y, -78.3),
    ]);
    b.litter(vec3(-3., y + 0.02, -80.5), 3., 2, 6, 201);
}

fn square(b: &mut Builder) {
    let y = SQUARE;
    cart(b, vec3(-11.2, y, -50.3), -1.9, 0);
    cart(b, vec3(11.6, y, -49.9), 1.9, 1);
    for (x, z, r, green, seed) in [(-9.9, -60.2, 0.95, Green::Tree(0.3), 331), (9.9, -59.9, 0.95, Green::Tree(0.9), 332), (6.6, -66.9, 0.7, Green::Herb, 335), (-6.6, -66.9, 0.7, Green::Herb, 336)] {
        tub(b, vec3(x, y, z), r, 0.85, green, seed);
    }
    rubble(b, vec3(11.3, y, -74.6), 1.5, 5);
    plain::column(b, vec3(7.9, y, -64.3), 0.42, 2.4, true, 6);
    plain::column(b, vec3(-7.9, y, -55.3), 0.42, 1.7, true, 7);
    fallen_pillar(b, vec3(8.6, y, -55.4), -0.5, 0.42, 3, 8);
    wares(b, &[
        (Ware::Jar(0), -12.9, y, -67.3), (Ware::Amphora(0), -12.9, y, -68.2), (Ware::Jar(3), -12.1, y, -67.7), (Ware::Crate(1), -12.8, y, -73.4), (Ware::Crate(0), -12., y, -74.1),
        (Ware::Barrel(0), 12.9, y, -67.4), (Ware::Barrel(1), 12.1, y, -66.7), (Ware::Jar(1), 12.9, y, -72.9),
        (Ware::Basket(0), -12.9, y, -53.1), (Ware::Basket(2), -12.2, y, -52.5), (Ware::Crate(0), 12.8, y, -60.3), (Ware::Crate(1), 12.7, y, -53.2), (Ware::Amphora(1), 12.9, y, -52.2),
        (Ware::Jar(2), 7., y, -49.2), (Ware::Jar(0), -7.1, y, -49.2), (Ware::Urn(1), -7.9, y, -49.), (Ware::Amphora(1), 7.9, y, -49.),
        // In the houses, and on the roofs.
        (Ware::Jar(1), -20., y + 0.15, -72.4), (Ware::Urn(2), -19.2, y + 0.15, -73.3), (Ware::Basket(1), -15., y + STOREY, -73.6), (Ware::Jar(3), -15.6, y + STOREY, -67.2),
        (Ware::Plant(0), -14.6, y + 2. * STOREY, -66.9), (Ware::Plant(1), -14.7, y + 2. * STOREY, -73.5), (Ware::Crate(0), -20.3, y + 2. * STOREY, -66.9),
        (Ware::Jar(0), -20., y + STOREY, -60.), (Ware::Crate(1), -20.2, y + STOREY, -53.4), (Ware::Plant(1), -14.5, y + STOREY, -53.), (Ware::Basket(2), 15., y + STOREY, -53.1), (Ware::Jar(2), 20.4, y + STOREY, -53.2), (Ware::Plant(0), 14.5, y + STOREY, -60.2),
    ]);
    // Washing between the houses, garlands over the square.
    let (w, e) = (-13.75, 13.75);
    b.laundry(vec3(-16.2, 23.3, -65.7), vec3(-16.2, 23.3, -61.2), 0.35, 11);
    b.laundry(vec3(-18.9, 23.1, -65.7), vec3(-18.9, 23.1, -61.2), 0.4, 14);
    b.bunting(vec3(w, 27.3, -66.), vec3(e, 27., -66.), 2., 5);
    b.bunting(vec3(w, 23.9, -60.9), vec3(-5.6, 26., -48.5), 1.1, 9);
    b.bunting(vec3(e, 23.9, -60.9), vec3(5.6, 26., -48.5), 1.1, 12);
    b.chimes(vec3(-12.4, SQUARE + STOREY - 0.12, NORTH_DOOR), 0.35);
    for (x, z) in [(-12.3, -73.9), (-12.3, -66.8)] { b.hang(Ware::Lantern(0), vec3(x, SQUARE + STOREY - 0.12, z), 0.5, 1.); }
    for (x, z, out) in [(-13.5, -59.8, X), (-13.5, -53.4, X), (13.5, -59.9, -X), (13.5, -53.4, -X)] {
        b.scroll(vec3(x, 23.2, z), out, 0.62, 1.9, if x < 0. { Dye::Sun(silk::SAFFRON, silk::MADDER) } else { Dye::Bands(silk::VERDIGRIS, silk::UNDYED) });
    }
    b.urn_shelf(vec3(-13.55, y + 1.55, -58.35), X, 1.3, 3);
    b.litter(vec3(0., y + 0.02, -62.), 7., 5, 12, 202);
    for (a, c, out, lush) in [
        (vec3(-13.5, y, -74.6), vec3(-13.5, y, -72.1), X, 0.6), (vec3(13.5, y, -69.), vec3(13.5, y, -66.), -X, 0.9), (vec3(-13.5, y, -55.), vec3(-13.5, y, -52.3), X, 0.6),
        (vec3(-21.3, y, -65.2), vec3(-21.3, y, -61.6), X, 1.), (vec3(-20.9, y, -48.6), vec3(-13.6, y, -48.6), -Z, 1.), (vec3(13.6, y, -48.6), vec3(20.9, y, -48.6), -Z, 1.),
        (vec3(-13., y, -76.6), vec3(-6.2, y, -76.6), Z, 1.), (vec3(6.2, y, -76.6), vec3(13., y, -76.6), Z, 1.),
    ] { hem(b, a, c, out, lush, (a.x * 3. + a.z) as i32) }
}
const NORTH_DOOR: f32 = -72.6;

/// The high walls around the square: crest, carvings, banners, and the forest that climbs over them.
fn precinct(b: &mut Builder) {
    let (side, top) = (22.1, 32.5);
    let mut teeth = |p: Vec3, along: Vec3, n: i32, step: f32| {
        for k in 0..n {
            if terrain::hash(k, (p.x + p.z) as i32, 5) > 0.84 { continue }
            let q = p + along * (k as f32 * step);
            let yaw = dir_yaw(along);
            for (w, lo, hi) in [(0.92, 0.0, 0.55), (0.6, 0.55, 1.05), (0.28, 1.05, 1.45)] {
                let f = Frame3::yaw(q + Y * ((lo + hi) * 0.5 - 0.01), yaw);
                b.show_at(Mat::Plaster, f, vec3(0.42, (hi - lo) * 0.5 + 0.01, w), LIMEWASH * (0.8 + 0.15 * terrain::hash(k, 3, 7)));
            }
        }
    };
    for s in [-1., 1.] {
        teeth(vec3(s * side, top, -84.3), Z, 14, 2.72);
        teeth(vec3(s * 8.4, top, -47.9), X * s, 6, 2.6);
        teeth(vec3(s * 1.4, top, -85.2), X * s, 8, 2.72);
    }
    // Masks and banners beside the arches, on both faces.
    for s in [-1., 1.] {
        for (z, out) in [(-48.5, -Z), (-47.3, Z)] {
            let yaw = dir_yaw(out);
            if out.z < 0. { jaguar_head(b, vec3(s * 9.9, 29.3, z), yaw, 1.15); } else { plain::spiral(b, vec3(s * 9.9, 29.4, z), yaw, 1.1, TURQUOISE); }
            b.scroll(vec3(s * 9.9, 27.3, z + out.z * 0.06), out, 1.9, 5., Dye::Sun(silk::MADDER, silk::SAFFRON));
            panel(b, vec3(s * 17., 28., z), yaw, vec2(1.9, 2.4), if s < 0. { Motif::Hand } else { Motif::Leaf }, if s < 0. { TURQUOISE } else { TERRACOTTA });
        }
        mural(b, vec3(s * 13., 29., -84.68), 0., vec2(3.6, 1.9), if s < 0. { Motif::Jaguar } else { Motif::Spiral }, [OCHRE, TERRACOTTA, TURQUOISE], 0.7);
        plain::fire(b, vec3(s * 6.9, SQUARE, -50.2), 1.5);
    }
    frieze(b, vec3(-6.6, 25.7, -48.42), vec3(6.6, 25.7, -48.42), 0.5, TURQUOISE, 3);
    frieze(b, vec3(6.6, 25.7, -47.38), vec3(-6.6, 25.7, -47.38), 0.5, TURQUOISE, 4);
    // The forest comes over the wall.
    plain::fig(b, vec3(-21.5, top, -63.4), FRAC_PI_2, 12.5, 3.4, 5.4, 21);
    plain::fig(b, vec3(21.5, top, -80.4), -FRAC_PI_2, 7.4, 3., 5., 22);
    plain::fig(b, vec3(15.4, top, -48.5), PI, 12.5, 3., 4.6, 23);
    for (a, c, len, seed) in [
        (vec3(-21.4, top, -61.), vec3(-21.4, top, -50.), 4.2, 31), (vec3(21.4, top, -76.), vec3(21.4, top, -58.), 4.6, 32),
        (vec3(-20., top, -48.4), vec3(-13., top, -48.4), 4., 33), (vec3(-18., top, -84.6), vec3(-9., top, -84.6), 3., 34), (vec3(-20., top, -47.2), vec3(-12., top, -47.2), 4.5, 35), (vec3(12., top, -47.2), vec3(20., top, -47.2), 4.5, 36),
    ] { lianas(b, a, c, len, seed) }
    // Lianas on the great roots, and the fig they come from.
    let y = SQUARE + 2. * STOREY;
    for (a, c, len, seed) in [(vec3(-8., y + 0.1, -70.), vec3(-1., y - 0.6, -70.), 2.2, 41), (vec3(2., y - 0.9, -70.), vec3(9., y - 1.8, -70.), 1.8, 42)] { lianas(b, a, c, len, seed) }
    plain::fig(b, vec3(-21.5, top, -70.6), FRAC_PI_2, top - y, 3.2, 4.4, 24);
}

fn terrace(b: &mut Builder) {
    let y = TERRACE;
    for s in [-1., 1.] {
        ledge_garden(b, vec3(s * 21., SQUARE, -45.5), vec3(s * 6., SQUARE, -45.5), Z, 2.2, s < 0., 51);
        ledge_garden(b, vec3(s * 21., y, -33.5), vec3(s * 6.6, y, -33.5), Z, 1.1, s > 0., 52);
        tub(b, vec3(s * 9.6, y, -36.1), 1.1, 0.7, Green::Tree(if s < 0. { 1.9 } else { 0.5 }), 341 + (s > 0.) as u32);
        plain::fire(b, vec3(s * 6., y, -35.2), 1.4);
        hem(b, vec3(s * 11.9, y, -45.1), vec3(s * 5.2, y, -45.1), Z, 1., 53);
        b.bunting(vec3(s * 11.7, y + 3.5, -42.5), vec3(s * 6.9, 25.9, -47.2), 0.7, 21);
    }
    cart(b, vec3(8.2, y, -41.9), -0.4, 2);
    wares(b, &[
        (Ware::Jar(0), -11.3, y, -42.4), (Ware::Amphora(1), -11.2, y, -43.3), (Ware::Basket(0), -11.1, y, -36.9), (Ware::Crate(1), -8., y, -44.), (Ware::Crate(0), -9., y, -43.9),
        (Ware::Barrel(1), 11.2, y, -43.9), (Ware::Plant(0), 7., y, -35.), (Ware::Plant(1), -7.2, y, -35.), (Ware::Jar(3), 11.2, y, -37.), (Ware::Urn(0), -12.4, 15.98, -31.3), (Ware::Jar(1), 12.5, 15.98, -31.2), (Ware::Amphora(0), 17.4, 15.98, -31.4),
    ]);
    b.laundry(vec3(-11.5, y + 2.9, -37.), vec3(-6.1, y + 2.5, -36.3), 0.35, 24);
    b.litter(vec3(0., y + 0.02, -36.), 3.5, 2, 5, 203);
}

/// Ruined front of a building behind the square: windows with the sky in them, and its two sides.
fn facade(b: &mut Builder, bearing: f32, r: f32, wide: f32, high: f32, paint: Paintwork, seed: i32) {
    let c = forum::at(bearing, r);
    let out = yaw_dir((bearing + 180.).to_radians());
    let side = flat(Y.cross(out));
    let c2 = flat(c);
    let y = [-1., 0., 1.].map(|s| { let p = c2 + side * (s * wide * 0.5); land::ground(p.x, p.y) }).into_iter().fold(f32::MAX, f32::min);
    let n = (wide / 3.2).round() as i32;
    let mut openings = vec![];
    for k in 0..n {
        let along = (k as f32 + 0.5) * wide / n as f32;
        openings.push(Opening { along, width: 1.5, sill: 0.02, head: 2.7, shape: Head::Soft });
        if high > 7. { openings.push(Opening { along, width: 1.3, sill: 4.4, head: 6.2, shape: Head::Arch }) }
    }
    let d = Wall { thick: 0.8, course: 1.15, top: Top::Broken(high * 0.28), paint: Some(Paintwork { left: 0.55, ..paint }), openings, seed, ..Wall::default() };
    let (a, e) = (c2 + side * (wide * 0.5), c2 - side * (wide * 0.5));
    wall(b, e, a, y, y + high, &d);
    let back = -flat(out) * 5.;
    for (p, q, seed) in [(a, a + back, seed + 1), (e + back, e, seed + 2)] {
        wall(b, p, q, y, y + high * 0.72, &Wall { openings: vec![], top: Top::Broken(high * 0.35), seed, ..d.clone() });
    }
    lianas(b, up2(c2 + flat(out) * 0.4 + side * wide * 0.4, y + high * 0.62), up2(c2 + flat(out) * 0.4 - side * wide * 0.1, y + high * 0.62), 2.4, seed);
}
fn up2(p: Vec2, y: f32) -> Vec3 { vec3(p.x, y, p.y) }

fn forum_rim(b: &mut Builder) {
    for (bearing, r, wide, high, paint, seed) in [
        (61., 33.5, 11., 8.6, Paintwork::GOLD, 141), (93., 35., 9.6, 7.4, Paintwork::RED, 144), (-62., 33.5, 10., 9., Paintwork::RED, 147), (-96., 35., 10., 7.6, Paintwork::BLUE, 150),
        (131., 32., 12., 9.4, Paintwork::BLUE, 153), (-134., 32.5, 12., 8.4, Paintwork::GOLD, 156),
    ] { facade(b, bearing, r, wide, high, paint, seed) }
    // Pillars of the old ring, each at another point of its ruin.
    for (k, bearing) in [26.5, 57., 64.5, 92., 122., 133., 144., -26.5, -57., -64.5, -93., -126., -136., -146.].into_iter().enumerate() {
        let p = forum::at(bearing, 23.6);
        let high = [5.2, 5.2, 2.2, 5.2, 3.3, 5.2, 1.4, 5.2, 3.9, 5.2, 5.2, 2.6, 5.2, 5.2][k];
        plain::column(b, p, 0.46, high, high < 5., 160 + k as i32);
    }
    for (a, c) in [(57., 64.5), (122., 133.), (-136., -146.), (-57., -64.5)] {
        b.bunting(forum::at(a, 23.6) + Y * 3.1, forum::at(c, 23.6) + Y * 3.1, 0.3, a as i32);
    }
    // Benches with what has grown behind them.
    for (a, c) in [(119., 141.), (-121., -145.), (55., 66.), (-55., -66.)] {
        let n = 6;
        let arc: Vec<Vec2> = (0..=n).map(|k| flat(forum::at(a + (c - a) * k as f32 / n as f32, 24.9))).collect();
        wall_along(b, &Line::new(&arc, 0., false), FORUM.y, FORUM.y + 0.55, &Wall { thick: 0.7, course: 0.3, plinth: false, seed: 170, ..Wall::default() });
        for k in 0..4 {
            let p = forum::at(a + (c - a) * (k as f32 + 0.5) / 4., 26.);
            terrain::bush(b, p.with_y(land::ground(p.x, p.z) + 0.35), 0.8 + 0.3 * terrain::hash(k, a as i32, 1), 0.2 + 1.5 * (k % 2) as f32, 400 + k as u32);
        }
    }
    for (k, (bearing, r, green)) in [(100., 19.5, Green::Tree(1.7)), (-103., 19.5, Green::Tree(0.9)), (33., 19.4, Green::Bush(1.8)), (-33., 19.4, Green::Bush(0.3)), (52., 18.4, Green::Herb), (-53., 18.4, Green::Fern), (151., 18., Green::Tree(0.3)), (-151., 18., Green::Tree(1.8))].into_iter().enumerate() {
        tub(b, forum::at(bearing, r), 1., 0.8, green, 350 + k as u32);
    }
    b.litter(forum::at(160., 12.) + Y * 0.02, 5., 4, 8, 204);
    b.litter(forum::at(-20., 16.) + Y * 0.02, 5., 3, 8, 205);
    let w = |bearing: f32, r: f32| { let p = forum::at(bearing, r); (p.x, p.y, p.z) };
    for (k, (ware, bearing, r)) in [(Ware::Amphora(0), 71., 20.6), (Ware::Jar(1), 69.3, 20.3), (Ware::Jar(3), 84., 20.9), (Ware::Amphora(1), -72., 20.9), (Ware::Jar(0), -87., 21.2), (Ware::Crate(0), 152., 20.6), (Ware::Crate(1), 154.5, 21.2), (Ware::Barrel(0), -154.5, 21.), (Ware::Jar(2), -149.5, 21.2), (Ware::Basket(1), 118., 20.8)].into_iter().enumerate() {
        let (x, y, z) = w(bearing, r);
        b.breakable(ware, vec3(x, y, z), k as f32 * 1.3, 1.);
    }
}

fn stalls(b: &mut Builder) {
    let dyes = [Dye::Stripes(silk::MADDER, silk::UNDYED, 6), Dye::Stripes(silk::INDIGO, silk::UNDYED, 6), Dye::Stripes(silk::SAFFRON, silk::MADDER, 6), Dye::Stripes(silk::VERDIGRIS, silk::UNDYED, 6)];
    for (k, (bearing, r)) in [(60.5, 20.), (92., 19.6), (127., 19.6), (139., 20.), (-61., 20.), (-95., 19.6), (-127., 19.6), (-139.5, 20.)].into_iter().enumerate() {
        stall(b, forum::at(bearing, r), (bearing + 180.).to_radians(), dyes[k % 4], k as i32);
    }
}
/// Market stall: a counter with goods under an awning, and its stock behind.
fn stall(b: &mut Builder, at: Vec3, yaw: f32, dye: Dye, k: i32) {
    const W: f32 = 3.3;
    let f = Frame3::yaw(at, yaw);
    let out = f.rot * Z;
    let back = f.p(vec3(0., 2.85, -1.15));
    way::awning(b, back, out, W, 2.3, 0.62, dye, at.y);
    let tone = vec3(0.86, 0.68, 0.52);
    for s in [-1., 1.] {
        block(b, Mat::Wood, f.p(vec3(s * (W * 0.5 - 0.08), 0., -1.2)), yaw, vec3(0.06, 1.44, 0.06), tone, Surface::Wood);
    }
    b.show_at(Mat::Wood, Frame3::yaw(f.p(vec3(0., 2.83, -1.2)), yaw), vec3(W * 0.5 + 0.05, 0.05, 0.05), tone);
    // Counter: boards on trestles behind a cloth.
    block(b, Mat::Wood, f.p(vec3(0., 0.84, 0.35)), yaw, vec3(1.35, 0.04, 0.42), vec3(0.98, 0.8, 0.6), Surface::Wood);
    for s in [-1., 1.] {
        b.show_at(Mat::Wood, Frame3::yaw(f.p(vec3(s * 1.15, 0.42, 0.35)), yaw), vec3(0.045, 0.42, 0.34), tone * 0.9);
    }
    b.hull_at(Frame3::yaw(f.p(vec3(0., 0.42, 0.35)), yaw), vec3(1.3, 0.42, 0.38), Surface::Wood);
    b.scroll(f.p(vec3(0., 0.86, 0.79)), out, 2.5, 0.62, [Dye::Bands(silk::UNDYED, silk::INDIGO), Dye::Bands(silk::SAFFRON, silk::MADDER), Dye::Bands(silk::UNDYED, silk::VERDIGRIS)][k as usize % 3]);
    let top = |x: f32, z: f32| f.p(vec3(x, 0.92, 0.35 + z));
    match k % 4 {
        // Fruit in flat baskets.
        0 | 2 => for (i, (x, c)) in [(-0.9, vec3(0.95, 0.5, 0.2)), (-0.05, vec3(0.86, 0.24, 0.2)), (0.85, vec3(0.62, 0.72, 0.25))].into_iter().enumerate() {
            let p = top(x, 0.);
            let g = b.buf(Mat::Wood, p);
            g.tint = vec3(0.95, 0.78, 0.5);
            g.lathe(Frame3::at(p), &[(0.24, 0.), (0.35, 0.16), (0.37, 0.17), (0.33, 0.15), (0.22, 0.05), (0., 0.05)], 16, false);
            g.tint = Vec3::ONE;
            let g = b.buf(Mat::Plaster, p);
            for j in 0..11 {
                let h = |s: i32| terrain::hash(j, i as i32 + k, s);
                let (a, ring) = (j as f32 * 2.4, if j < 7 { 0.19 } else { 0.08 });
                let q = p + yaw_dir(a) * ring + Y * (0.15 + if j < 7 { 0. } else { 0.1 });
                g.tint = c * (0.85 + 0.2 * h(1));
                let r = 0.075 + 0.015 * h(2);
                g.lathe(Frame3::at(q), &[(0., -r), (r * 0.8, -r * 0.6), (r, 0.), (r * 0.75, r * 0.65), (0., r * 0.9)], 8, true);
            }
            g.tint = Vec3::ONE;
        },
        // Bales of cloth.
        1 => for i in 0..7 {
            let h = |s: i32| terrain::hash(i, k, s);
            let p = top((i as f32 - 3.) * 0.33, 0.) + Y * 0.085;
            let g = b.buf(Mat::Cloth, p);
            g.tint = [silk::MADDER, silk::SAFFRON, silk::INDIGO, silk::VERDIGRIS, silk::UNDYED][i as usize % 5];
            g.lathe(Frame3 { at: p - out * 0.3, rot: f.rot * Quat::from_rotation_x(FRAC_PI_2) }, &[(0., 0.), (0.05, 0.), (0.085 + 0.02 * h(1), 0.01), (0.09, 0.3), (0.085 + 0.02 * h(1), 0.59), (0.05, 0.6), (0., 0.6)], 12, true);
            g.tint = Vec3::ONE;
        },
        // Pots.
        _ => for (i, x) in [-1., -0.45, 0.1, 0.65, 1.1].into_iter().enumerate() {
            b.breakable(if i % 2 == 0 { Ware::Urn(i as u8 / 2) } else { Ware::Plant(i as u8 % 2) }, top(x, 0.05), i as f32, if i % 2 == 0 { 1.1 } else { 0.6 });
        },
    }
    for (x, ware) in [(-0.9, Ware::Gourd), (0.1, Ware::Lantern(k as u8 % 3)), (1., Ware::Gourd)] {
        b.hang(ware, f.p(vec3(x, 2.38, 0.85)), 0.16, 0.8);
    }
    b.breakable([Ware::Crate(0), Ware::Barrel(1), Ware::Basket(0), Ware::Amphora(0)][k as usize % 4], f.p(vec3(-1., 0., -0.75)), yaw, 0.95);
    b.breakable([Ware::Basket(2), Ware::Jar(1), Ware::Crate(1), Ware::Jar(3)][k as usize % 4], f.p(vec3(0.9, 0., -0.8)), yaw + 0.4, 0.95);
}

/// Each lane tells where it leads: its colour, its flags, and a small piece of what waits there.
fn signs(b: &mut Builder) {
    for (k, (p, d, dye, _)) in forum::LANES.into_iter().enumerate() {
        let side = d.perp();
        let on = |along: f32, off: f32| { let q = p + d * along + side * off; vec3(q.x, land::ground(q.x, q.y) + 0.05, q.y) };
        let out = -up2(d, 0.);
        // Cloth on both piers, a garland across, and flags that lead on.
        let y = on(2.2, 0.).y;
        for s in [-1., 1.] {
            b.scroll(up2(p + d * 1.62 + side * (s * 3.82), y + 4.5), out, 0.95, 2.9, dye);
            b.flag_pole(on(5.6, s * 4.2), 4.4, vec2(1.5, 0.75), dye);
            if flat(on(9.5, 0.)).length() < 37. { b.flag_pole(on(9.5, s * 4.3), 3.9, vec2(1.3, 0.65), dye); }
        }
        match k {
            // Water: a spring in a shell, and turquoise spirals.
            0 => {
                let q = on(-3.4, -5.1);
                plain::spring(b, q.with_y(FORUM.y), dir_yaw(up2(-d + side * 0.6, 0.)), 1.35);
                tub(b, on(-2.6, 4.9).with_y(FORUM.y), 0.7, 0.7, Green::Herb, 363);
            }
            // Wind: chimes in the arch, wheels of cloth on poles, wishes on a cord.
            1 => {
                for s in [-1.7, 0., 1.7] { b.chimes(up2(p + d * 2.2 + side * s, y + 4.55 - s.abs() * 0.5), 0.35); }
                let (a, c) = (up2(p + d * 1.2 + side * 3.6, y + 3.5), up2(p + d * 1.2 - side * 3.6, y + 3.5));
                b.prayer_strips(a, c, 0.35, 8);
                for s in [-1., 1.] { pinwheel(b, on(-2.4, s * 5.).with_y(FORUM.y), -d, s as i32); }
            }
            // Garden: everything in flower.
            2 => {
                for s in [-1., 1.] {
                    tub(b, on(-2.6, s * 5.2).with_y(FORUM.y), 1.05, 0.75, Green::Tree(1.9), 360 + s as i32 as u32 % 9);
                    tub(b, on(-4.2, s * 4.4).with_y(FORUM.y), 0.55, 0.55, Green::Herb, 364);
                }
                let (a, c) = (up2(p + d * 1.65 + side * 3.2, y + 5.4), up2(p + d * 1.65 - side * 3.2, y + 5.4));
                ledge_garden(b, a, c, out, 1.3, true, 77);
            }
            // Ball court: the ring and its balls.
            _ => {
                let q = on(-2.6, 5.2).with_y(FORUM.y);
                hoop(b, q, dir_yaw(out));
                for (i, (x, r)) in [(-1.5, 0.3), (-2., 0.24), (1.6, 0.27)].into_iter().enumerate() {
                    let c = on(-3.2 + 0.4 * i as f32, 5.2 + x).with_y(FORUM.y + r);
                    ball(b, c, r);
                }
            }
        }
    }
}
/// Wheel of cloth on a pole.
fn pinwheel(b: &mut Builder, foot: Vec3, out: Vec2, seed: i32) {
    let o = up2(out, 0.);
    block(b, Mat::Wood, foot, 0., vec3(0.06, 1.7, 0.06), vec3(0.84, 0.66, 0.5), Surface::Wood);
    let hub = foot + Y * 3.3 + o * 0.16;
    let side = Y.cross(o);
    for k in 0..8 {
        let a = k as f32 / 8. * TAU + seed as f32 * 0.3;
        let (u, v) = (side * a.cos() + Y * a.sin(), side * -a.sin() + Y * a.cos());
        let g = b.buf(Mat::Cloth, hub);
        g.tint = if k % 2 == 0 { silk::SAFFRON } else { silk::UNDYED };
        for face in [1., -1.] {
            g.surface(4, 3, |x, t| {
                let x = if face > 0. { x } else { 1. - x };
                hub + u * (0.1 + 0.8 * x) + v * (t * 0.42 * (x * 2.4).sin().max(0.1)) + o * (0.16 * t + face * 0.006)
            });
        }
        g.tint = Vec3::ONE;
    }
    let g = b.buf(Mat::Gold, hub);
    g.lathe(Frame3 { at: hub - o * 0.12, rot: Quat::from_rotation_arc(Y, o) }, &[(0.05, 0.), (0.12, 0.08), (0.1, 0.18), (0., 0.24)], 14, false);
}
/// Stone ring of the ball game on a post.
fn hoop(b: &mut Builder, at: Vec3, yaw: f32) {
    plain::column(b, at, 0.34, 2.3, false, 181);
    let c = at + Y * 3.02;
    let side = yaw_dir(yaw + FRAC_PI_2);
    let p: Vec<Vec3> = (0..=28).map(|i| { let a = i as f32 / 28. * TAU; c + side * (a.cos() * 0.56) + Y * (a.sin() * 0.56) }).collect();
    let mut g = Buf::default();
    g.tint = LIMEWASH;
    g.tube(&p, 0.2, 0.2, 10);
    b.buf(Mat::Plaster, c).append(&g, Mat4::IDENTITY);
    let col = b.mesh_hull(&g, Surface::Stone);
    b.level.slopes.push(col);
}
fn ball(b: &mut Builder, c: Vec3, r: f32) {
    let g = b.buf(Mat::Plaster, c);
    g.tint = vec3(0.42, 0.25, 0.2);
    g.lathe(Frame3::at(c), &(0..=10).map(|k| { let a = (k as f32 / 10. - 0.5) * PI; (r * a.cos(), r * a.sin()) }).collect::<Vec<_>>(), 18, true);
    g.tint = TERRACOTTA;
    g.lathe(Frame3::at(c), &[(r * 0.99, -0.05), (r * 1.015, -0.03), (r * 1.015, 0.03), (r * 0.99, 0.05)], 18, false);
    g.tint = Vec3::ONE;
    b.hull(c - Vec3::splat(r * 0.75), c + Vec3::splat(r * 0.75), Surface::Wood);
}

/// Terraces beside the stair to the archive.
fn gardens(b: &mut Builder) {
    for s in [-1., 1.] {
        for (k, (z, y, hue)) in [(42.2, 16., 0.3), (55.6, 20., 1.8)].into_iter().enumerate() {
            terrain::tree(b, vec3(s * 9.2, y - 0.1, z + s * 0.8), 4.6, 2.9, if s < 0. { hue } else { 2.1 - hue }, 371 + k as u32 * 3 + (s > 0.) as u32);
            let (x, y) = (s * 8.9, y + 0.1);
            terrain::bush(b, vec3(x - 1.2, y + 0.2, z - 3.), 0.8, 0.4, 381 + k as u32);
            terrain::broad_herb(b, vec3(x + 1.2, y - 0.1, z - 2.2), 0.8, 383);
            terrain::irises(b, vec3(x - 0.9, y - 0.1, z + 2.6), 0.7, 384);
            terrain::fern(b, vec3(x + 1.6, y - 0.1, z + 2.9), 0.8, 385);
        }
        for (z, y) in [(34.1, 12.), (47.6, 16.), (61.1, 20.)] {
            let p = vec3(s * 8.7, y + 2.35, z - 0.42);
            if y < 13. { jaguar_head(b, p, PI, 0.62); } else { plain::spiral(b, p, PI, 0.6, TERRACOTTA); }
            ledge_garden(b, vec3(s * 11.6, y + 4., z - 0.1), vec3(s * 5.6, y + 4., z - 0.1), -Z, 1.5, y > 15., (z * 3.) as i32);
            hem(b, vec3(s * 11.7, y, z - 0.5), vec3(s * 5.8, y, z - 0.5), -Z, 0.9, z as i32);
        }
        plain::fire(b, vec3(s * 6.6, 12., 25.9), 1.5);
        plain::fire(b, vec3(s * 6., 16., 35.6), 1.3);
        plain::fire(b, vec3(s * 6., 20., 49.1), 1.3);
        tub(b, vec3(s * 9., 12., 30.4), 1.05, 0.75, Green::Tree(if s < 0. { 1.9 } else { 0.9 }), 390 + (s > 0.) as u32);
        b.flag_pole(vec3(s * 5.9, 12., 23.9), 5., vec2(1.7, 0.85), Dye::Sun(silk::MADDER, silk::SAFFRON));
    }
    wares(b, &[
        (Ware::Jar(0), -11., 12., 28.), (Ware::Amphora(0), -10.6, 12., 33.), (Ware::Jar(2), 11.1, 12., 27.6), (Ware::Crate(0), 10.9, 12., 32.8), (Ware::Urn(1), 6.9, 12., 33.),
        (Ware::Plant(0), -6.1, 16., 37.), (Ware::Plant(1), 6.1, 16., 37.), (Ware::Amphora(1), -11.2, 16., 46.6), (Ware::Jar(1), 11.2, 16., 36.), (Ware::Jar(3), -11.1, 20., 49.6), (Ware::Urn(2), 11., 20., 60.2), (Ware::Plant(0), 6.2, 24., 61.6), (Ware::Plant(1), -6.2, 24., 61.6),
    ]);
    b.litter(vec3(0., 16.02, 37.), 3., 2, 5, 206);
}

#[cfg(test)]
pub(super) fn parts() -> Vec<(&'static str, fn(&mut Builder))> {
    vec![("l landing", landing), ("l square", square), ("l precinct", precinct), ("l terrace", terrace), ("l forum_rim", forum_rim), ("l stalls", stalls), ("l signs", signs), ("l gardens", gardens)]
}
