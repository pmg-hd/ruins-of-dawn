//! The court before the archive and its front: three steps of stone with the mask of a jaguar over the door, whose leaves hang on two drums.
use super::{stone::*, *};
use crate::world::{Watch, level::{cloth::{Dye, INDIGO, MADDER, SAFFRON, UNDYED, VERDIGRIS}, wares::Ware}, SpawnKind};

/// Steps of the front: lower and upper edge, half its width and its face.
pub(super) const TIERS: [(f32, f32, f32, f32); 3] = [(G, 33., 18., FRONT), (33., 42., 16.5, FRONT + 1.5), (42., ROOF, 15., FRONT + 3.)];
/// Middles of the five windows of the highest step, half their width, their sill and their head.
pub(super) const WINDOWS: [f32; 5] = [-8., -4., 0., 4., 8.];
pub(super) const PANE: (f32, f32, f32) = (1., 42.8, 48.2);
/// Half the width of the door and its height above the floor.
const DOOR: (f32, f32) = (2.5, 6.);
const DRUM: f32 = 4.1;
pub(super) const SPOUTS: [Vec3; 2] = [vec3(-10.4, 28.2, FRONT), vec3(10.4, 28.2, FRONT)];
const CHANNEL: f32 = 10.4;
pub(super) const LEVER: Vec3 = vec3(6.6, G, FRONT - 2.6);

#[derive(Default)]
pub(super) struct Court {
    /// West and east: each one stops her where it stands.
    leaf: [Piece; 2],
    drum: [Piece; 2],
    chain: Piece,
    palm: Piece,
    water: Piece,
    strand: usize,
}

pub(super) fn build(b: &mut Builder) -> Court {
    floor(b);
    front(b);
    sides(b);
    cover(b);
    life(b);
    guards(b);
    works(b)
}

fn floor(b: &mut Builder) {
    let round = Plan::disc(vec2(0., 82.), 14.);
    let way = Plan::rect(vec2(0., 99.5), vec2(6.5, 4.45), 0.);
    pave(b, &way, G, &Paving { cut: vec![round.clone()], ..Paving::new(Style::Ashlar, 0.3, Rim::Ragged, 21) });
    pave(b, &round, G, &Paving { sign: Motif::Jaguar, ..Paving::new(Style::Radial, 0.35, Rim::Ragged, 11) });
    let south = Plan::rect(vec2(0., 65.2), vec2(5.5, 3.4), 0.);
    pave(b, &south, G, &Paving { cut: vec![round], ..Paving::new(Style::Ashlar, 0.4, Rim::Ragged, 31) });
    // Two channels that wait for the water of the three streams.
    for x in [-CHANNEL, CHANNEL] {
        for z in 0..9 {
            let (z0, z1) = (66. + z as f32 * 3.7, 66. + (z as f32 + 1.) * 3.7);
            for s in [-1., 1.] {
                let wear = terrain::hash(z, (x + s) as i32, 77) * 0.05;
                b.solid(Mat::Plaster, vec3(x + s * 0.72 - 0.17, G - 0.5, z0 + 0.01), vec3(x + s * 0.72 + 0.17, G + 0.2 - wear, z1 - 0.01));
            }
            b.solid(Mat::Tiles, vec3(x - 0.55, G - 0.5, z0), vec3(x + 0.55, G - 0.02, z1));
        }
        basin(b, vec3(x, G, FRONT - 1.75));
    }
}
/// Trough below a spout.
fn basin(b: &mut Builder, at: Vec3) {
    let p = [(1.5, -0.3), (1.55, 0.25), (1.42, 0.62), (1.5, 0.78), (1.2, 0.78), (1.1, 0.3), (0., 0.24)];
    let f = Frame3::at(at);
    let mut g = Buf { tint: LIMEWASH * 0.95, uv_scale: 3., ..Default::default() };
    g.lathe(f, &p, 32, false);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Plaster, at).append(&g, Mat4::IDENTITY);
}

fn front(b: &mut Builder) {
    let (half, high) = DOOR;
    let foot = G - 1.;
    for s in [-1., 1.] {
        b.solid(Mat::Stone, vec3(s * half, foot, FRONT), vec3(s * 13., 33., NORTH));
        b.solid(Mat::Stone, vec3(s * 13., foot, FRONT), vec3(s * 18., 33., 126.));
        b.solid(Mat::Stone, vec3(s * 13., 33., FRONT + 1.5), vec3(s * 16.5, 42., 128.));
        b.solid(Mat::Stone, vec3(s * 13., 42., FRONT + 3.), vec3(s * 15., ROOF, 131.));
    }
    b.solid(Mat::Stone, vec3(-half, G + high, FRONT), vec3(half, 33., NORTH));
    b.solid(Mat::Stone, vec3(-13., 33., FRONT + 1.5), vec3(13., 42., NORTH));
    // Highest step: five windows.
    let (w, sill, head) = PANE;
    b.solid(Mat::Stone, vec3(-13., 42., FRONT + 3.), vec3(13., sill, NORTH));
    b.solid(Mat::Stone, vec3(-13., head, FRONT + 3.), vec3(13., ROOF, NORTH));
    let mut from = -13.;
    for x in WINDOWS.into_iter().map(Some).chain([None]) {
        let to = x.map_or(13., |x| x - w);
        b.solid(Mat::Stone, vec3(from, sill, FRONT + 3.), vec3(to, head, NORTH));
        from = x.unwrap_or(0.) + w;
    }
    // Floor of the gateway, sunk into the ground.
    b.solid(Mat::Paving, vec3(-half, foot, FRONT - 0.2), vec3(half, G, NORTH));

    for (k, (y0, y1, half, z)) in TIERS.into_iter().enumerate() {
        let gap = if k == 0 { half - DOOR.0 - 0.5 } else { half };
        let parts: &[f32] = if k == 0 { &[-1., 1.] } else { &[0.] };
        // Plinth, and a cornice of two courses on all three sides.
        for s in parts {
            let (a, c) = if *s == 0. { (-half, half) } else { (s * (half - gap), s * half) };
            course(b, vec3(a, y0, z), vec3(c, y0, z), -Z, 0.55, 0.28, LIMEWASH * 0.94);
        }
        course(b, vec3(-half - 0.2, y1 - 0.8, z), vec3(half + 0.2, y1 - 0.8, z), -Z, 0.36, 0.26, TERRACOTTA * 1.05);
        course(b, vec3(-half - 0.4, y1 - 0.44, z), vec3(half + 0.4, y1 - 0.44, z), -Z, 0.46, 0.48, LIMEWASH);
        for s in [-1., 1.] {
            let (a, c) = (vec3(s * half, 0., z), vec3(s * half, 0., 124. + 2. * k as f32));
            course(b, a.with_y(y1 - 0.44), c.with_y(y1 - 0.44), X * s, 0.46, 0.4, LIMEWASH);
            course(b, a.with_y(y1 - 0.8), c.with_y(y1 - 0.8), X * s, 0.36, 0.2, TERRACOTTA * 1.05);
            course(b, a.with_y(y0), c.with_y(y0), X * s, 0.55, 0.28, LIMEWASH * 0.94);
        }
    }
    // Pillars in the wall and pictures between them.
    for s in [-1., 1.] {
        for x in [3.1, 7.9, 12.9, 17.3] {
            b.solid(Mat::Stone, vec3(s * x - 0.55, G + 0.5, FRONT - 0.34), vec3(s * x + 0.55, 32.2, FRONT + 0.1));
        }
        for x in [5.8, 11.2, 15.9] {
            b.solid(Mat::Stone, vec3(s * x - 0.5, 33.5, FRONT + 1.2), vec3(s * x + 0.5, 41.2, FRONT + 1.6));
        }
        panel(b, vec3(s * 15.1, 28.8, FRONT), PI, vec2(1.45, 2.3), if s < 0. { Motif::Leaf } else { Motif::Hand }, TURQUOISE);
        panel(b, vec3(s * 8.5, 37.4, FRONT + 1.5), PI, vec2(1.9, 2.3), Motif::Jaguar, TERRACOTTA);
        mural(b, vec3(s * 13.55, 37.4, FRONT + 1.5), PI, vec2(1.6, 2.9), Motif::Spiral, [OCHRE, INDIGO, TERRACOTTA], 0.55);
        frieze(b, vec3(s * 10.4 + 2.2, 31., FRONT), vec3(s * 10.4 - 2.2, 31., FRONT), 0.9, INDIGO, 5 + s as i32);
    }
    // The mask, with the door between its teeth.
    jaguar_head(b, vec3(0., 36.3, FRONT + 1.2), PI, 4.5);
    for s in [-1., 1.] {
        let fang = |b: &mut Builder, top: Vec3, tip: Vec3, r: f32| {
            let mut g = Buf { tint: BONE, uv_scale: 3., ..Default::default() };
            let bend = (top + tip) * 0.5 - Z * 0.22;
            g.tube(&[top, top.lerp(bend, 0.5) - Z * 0.03, bend], r, r * 0.72, 14);
            g.tube(&[bend, bend.lerp(tip, 0.6), tip], r * 0.72, 0.03, 14);
            b.mesh_hull(&g, Surface::Stone);
            b.buf(Mat::Plaster, top).append(&g, Mat4::IDENTITY);
        };
        fang(b, vec3(s * 1.95, 30.4, FRONT - 0.3), vec3(s * 1.75, 28.5, FRONT - 0.45), 0.42);
        fang(b, vec3(s * 2.15, G - 0.2, FRONT - 0.45), vec3(s * 2.05, G + 1.7, FRONT - 0.5), 0.34);
        jaguar_head(b, SPOUTS[if s < 0. { 0 } else { 1 }], PI, 0.9);
    }
    // Comb of the roof.
    for k in 0..9 {
        let x = (k as f32 - 4.) * 2.6;
        let high = 3.4 - 0.9 * terrain::hash(k, 5, 5) - if k > 6 { 1.5 } else { 0. };
        b.solid(Mat::Stone, vec3(x - 0.42, ROOF, 107.6), vec3(x + 0.42, ROOF + high, 108.5));
        if k < 6 {
            b.solid(Mat::Stone, vec3(x - 1.05, ROOF + 1.3, 107.75), vec3(x + 1.05, ROOF + 1.7, 108.35));
        }
    }
    b.solid(Mat::Stone, vec3(-11.2, ROOF + 2.3, 107.5), vec3(3.4, ROOF + 2.9, 108.6));
    // Three palms over the door. Each stream lights one.
    for k in 0..3 {
        panel(b, palm(k) + Z * 0.1, PI, Vec2::splat(0.62), Motif::Hand, INDIGO);
    }
}
pub(super) fn palm(k: usize) -> Vec3 {
    vec3((k as f32 - 1.) * 1.55, 31.35, FRONT - 0.12)
}

fn sides(b: &mut Builder) {
    // A fig has taken the western shoulder of the front.
    strangler(b, vec3(-14.6, 33., FRONT), PI, 9., 4.6, 0., 5.5, 7);
    for (k, x) in [-9., -4.6, 2.6, 6.5, 10.8, 13.4].into_iter().enumerate() {
        let h = |s: i32| terrain::hash(k as i32, s, 88) - 0.5;
        let w = |y: f32, z: f32, s: i32| vec3(x + h(s) * 1.9, y, z);
        let end = if k % 2 == 0 { 34. } else { 37.5 };
        roots(b, &[w(ROOF + 0.1, 108.6, 1), w(ROOF + 0.12, 106.9, 2), w(46.5, 106.85, 3), w(42.3, 106.85, 4), w(42.15, 105.3, 5), w(39., 105.35, 6), w(end, 105.35, 7)], 0.14 + 0.1 * (h(8) + 0.5), 40 + k as i32);
    }
    for (x, len) in [(-6.3, 3.2), (4.9, 4.4), (9.4, 2.6)] {
        lianas(b, vec3(x - 1.4, 41.4, FRONT + 1.1), vec3(x + 1.4, 41.4, FRONT + 1.1), len, (x * 3.) as i32);
    }
    for (x, l) in [(-12., 5.), (1.5, 7.), (12., 5.)] {
        ledge_garden(b, vec3(x - l * 0.5, 42.02, FRONT + 2.3), vec3(x + l * 0.5, 42.02, FRONT + 2.3), -Z, 1.5, x > 0., x as i32);
    }
    for s in [-1., 1.] {
        balustrade(b, vec3(s * 17.6, G, 70.), vec3(s * 17.6, G, 76.), 3);
        balustrade(b, vec3(s * 17.6, G, 88.), vec3(s * 17.6, G, 94.), 4);
    }
}

/// Everything in the court that stops an arrow.
fn cover(b: &mut Builder) {
    low_wall(b, vec2(-8.6, 73.6), vec2(-5.2, 73.2), G, 1.1, 1);
    low_wall(b, vec2(4.9, 74.2), vec2(8.2, 73.4), G, 1.1, 2);
    low_wall(b, vec2(-7.8, 93.6), vec2(-4.2, 93.9), G, 1.15, 3);
    low_wall(b, vec2(4.2, 93.9), vec2(7.8, 93.6), G, 1.15, 4);
    fallen_pillar(b, vec3(-3.4, G, 84.6), 0.9, 0.62, 3, 5);
    tilted_slab(b, vec3(7.2, G, 84.4), 0.5, vec3(1.5, 0.3, 0.9), vec2(0.35, 0.12), 6);
    for (k, (x, z, m)) in [(-13.4, 80., Motif::Jaguar), (-13.4, 90., Motif::Spiral), (13.4, 80., Motif::Leaf), (13.4, 90., Motif::Hand)].into_iter().enumerate() {
        stela(b, vec3(x, G, z), if x < 0. { PI * 0.5 } else { -PI * 0.5 }, 3.3, 0.03 * (k as f32 - 1.5), m, 60 + k as i32);
    }
    brazier(b, vec3(-4.6, G, 99.4), 1.3);
    brazier(b, vec3(4.6, G, 99.4), 1.3);
    for (w, x, z) in [
        (Ware::Amphora(0), -8.9, 92.6), (Ware::Jar(0), -9., 93.9), (Ware::Jar(2), -8.4, 94.6), (Ware::Amphora(1), 8.9, 92.6), (Ware::Jar(1), 8.9, 93.8),
        (Ware::Crate(0), 9.2, 74.4), (Ware::Basket(1), 9.1, 75.7), (Ware::Jar(3), -9.2, 74.6), (Ware::Plant(0), -6.9, 101.6), (Ware::Plant(1), -3.9, 102.5),
        (Ware::Amphora(0), 13.6, 85.2), (Ware::Jar(0), 13.9, 86.3), (Ware::Urn(0), -13.8, 85.), (Ware::Jar(1), -13.3, 86.), (Ware::Barrel(0), 1.6, 88.4),
        (Ware::Crate(1), 0.2, 88.9), (Ware::Amphora(1), -1.4, 79.3),
    ] {
        b.breakable(w, vec3(x, G, z), x * 1.7 + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(-15.6, G + 0.55, 97.6));
    b.gems(vec3(-16., G, 70.), vec3(-16., G, 76.), 4, 0.);
    b.gems(vec3(15.6, G, 97.), vec3(15.6, G, 101.), 3, 0.);
    for (k, x) in [-16.4, 16.4].into_iter().enumerate() {
        let dye = [Dye::Sun(MADDER, SAFFRON), Dye::Bands(INDIGO, UNDYED)][k];
        b.flag_pole(vec3(x, G - 0.1, 66.5), 6.4, vec2(0.9, 3.), dye);
        b.scroll(vec3(x * 0.64, 41.1, FRONT + 1.1), -Z, 1.3, 5.2, Dye::Bands(VERDIGRIS, UNDYED));
    }
}

/// What grows at the foot of the front and hangs across the court.
fn life(b: &mut Builder) {
    for (k, (x0, x1)) in [(-17.6, -12.6), (-8.4, -3.4), (3.4, 8.4), (12.6, 17.6)].into_iter().enumerate() {
        hem(b, vec3(x0, G, FRONT - 0.3), vec3(x1, G, FRONT - 0.3), -Z, 0.9, 60 + k as i32);
    }
    for s in [-1., 1.] {
        b.bunting(vec3(s * 16.4, G + 6.1, 66.5), vec3(s * 16.6, 32.4, FRONT - 0.2), 2.6, 3 + s as i32);
        b.bunting(vec3(s * 3.6, 32.3, FRONT - 0.35), vec3(s * 17., 32.3, FRONT - 0.35), 1.1, 8 + s as i32);
        ledge_garden(b, vec3(s * 12., 33.02, FRONT + 0.7), vec3(s * 6., 33.02, FRONT + 0.7), -Z, 1.1, s > 0., 90);
    }
    b.litter(vec3(0., G + 0.02, 90.), 7., 7, 6, 81);
    b.litter(vec3(3., G + 0.02, 100.), 3., 4, 3, 82);
    b.chimes(vec3(-2.9, 33., FRONT - 0.5), 1.1);
    // Somebody kept his jars in the gap between the front and the cliff.
    for (w, x, z) in [(Ware::Urn(1), 18.9, 109.4), (Ware::Jar(1), 18.2, 110.4), (Ware::Jar(3), 19.3, 110.9)] {
        b.breakable(w, land::on_ground(x, z), x, 1.);
    }
    for z in [111.8, 113., 114.2] {
        b.item(Pickup::Gem, land::on_ground(18.6, z) + Y * 0.6);
    }
    lantern(b, land::on_ground(19.6, 107.6), 0.3);
}

/// Archers on the steps of the front, behind the low walls, and warriors who walk their round in the court.
fn guards(b: &mut Builder) {
    b.sentry(SpawnKind::Warrior, vec3(-5., G, 88.), ZONES[0], Watch::Round(vec3(-5., G, 88.), vec3(4.6, G, 90.4)));
    b.sentry(SpawnKind::Archer, vec3(-6., G, 96.4), ZONES[0], Watch::Post(vec3(-6., G, 90.), vec3(4., G, 74.)));
    b.sentry(SpawnKind::Archer, vec3(6., G, 96.4), ZONES[0], Watch::Post(vec3(6., G, 90.), vec3(-4., G, 74.)));
    b.sentry(SpawnKind::Warrior, vec3(11.8, G, 82.), ZONES[0], Watch::Round(vec3(11.8, G, 82.), vec3(11.8, G, 92.)));
    b.trigger(Aabb::new(vec3(-20., G - 1., 62.), vec3(20., G + 5., 103.)), Action::Wake(ZONES[0]));
}

fn works(b: &mut Builder) -> Court {
    // One leaf, its edge at the middle of the door. The other one is the same turned around.
    let (half, high) = DOOR;
    let mut m = Model::new();
    let g = buf(&mut m, Mat::StoneDeep);
    g.bevel_box(Frame3::at(vec3(half * 0.5, high * 0.5, 0.)), vec3(half * 0.5, high * 0.5 + 0.1, 0.34), 0.05);
    let g = buf(&mut m, Mat::Gold);
    for y in [0.9, 3., 5.1] {
        g.bevel_box(Frame3::at(vec3(half * 0.5 + 0.05, y, 0.)), vec3(half * 0.5 - 0.1, 0.13, 0.39), 0.03);
    }
    for (x, y) in [(0.5, 1.9), (1.3, 1.9), (2., 1.9), (0.5, 4.1), (1.3, 4.1), (2., 4.1)] {
        g.lathe(Frame3 { at: vec3(x, y, 0.), rot: Quat::from_rotation_x(PI * 0.5) }, &[(0., -0.44), (0.16, -0.38), (0.2, -0.3), (0.2, 0.3), (0.16, 0.38), (0., 0.44)], 14, false);
    }
    let leaf = [Piece::solid(b, m.clone(), Surface::Stone), Piece::solid(b, m, Surface::Stone)];
    // Drum of stone on a chain.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Plaster);
    g.tint = vec3(0.86, 0.8, 0.7);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.9), (0.66, -0.9), (0.76, -0.8), (0.76, 0.66), (0.62, 0.86), (0.2, 0.95), (0., 0.95)], 28, false);
    let g = buf(&mut m, Mat::Gold);
    for y in [-0.55, 0.42] {
        g.lathe(Frame3::at(Y * y), &[(0.755, -0.09), (0.81, -0.07), (0.81, 0.07), (0.755, 0.09)], 28, false);
    }
    let drum = [Piece::solid(b, m.clone(), Surface::Stone), Piece::solid(b, m, Surface::Stone)];
    for s in [-1., 1.] {
        // The stone it comes down on, and the wheel its chain runs over.
        let at = vec3(s * DRUM, G, FRONT - 1.15);
        let mut g = Buf { tint: LIMEWASH * 0.9, uv_scale: 3., ..Default::default() };
        g.lathe(Frame3::at(at), &[(1.05, -0.3), (1.05, 0.36), (0.92, 0.5), (0., 0.5)], 26, false);
        b.mesh_hull(&g, Surface::Stone);
        b.buf(Mat::Plaster, at).append(&g, Mat4::IDENTITY);
        let hub = vec3(s * (DRUM - 0.28), 32.15, FRONT - 1.15);
        b.buf(Mat::Wood, hub).bevel_box(Frame3::at(hub + Z * 0.5 + Y * 0.02), vec3(0.14, 0.17, 1.25), 0.03);
        b.buf(Mat::Gold, hub).lathe(Frame3 { at: hub, rot: Quat::from_rotation_x(PI * 0.5) }, &[(0., -0.1), (0.3, -0.1), (0.22, 0.), (0.3, 0.1), (0., 0.1)], 18, false);
    }
    let chain = Piece::shown(b, links(0.05));
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Glow);
    for (r, w) in [(0.66, 0.05), (0.3, 0.035)] {
        let ring: Vec<Vec3> = (0..=28).map(|k| k as f32 / 28. * TAU).map(|a| vec3(a.cos() * r, a.sin() * r, 0.)).collect();
        g.tube(&ring, w, w, 7);
    }
    let palm = Piece::shown(b, m);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Water);
    for x in [-CHANNEL, CHANNEL] {
        for z in 0..11 {
            let (z0, z1) = (66. + z as f32 * 3.1, 66. + (z as f32 + 1.) * 3.1);
            g.quad([vec3(x - 0.56, 0., z1), vec3(x + 0.56, 0., z1), vec3(x + 0.56, 0., z0), vec3(x - 0.56, 0., z0)], Y, [[0.25, 0.]; 4], [1.; 4]);
        }
        let n = 24;
        for k in 0..n {
            let p = |k: i32| vec3(x, 0.45, FRONT - 1.75) + yaw_dir(k as f32 / n as f32 * TAU) * 1.16;
            g.quad([vec3(x, 0.45, FRONT - 1.75), p(k), p(k + 1), p(k + 1)], Y, [[0.4, 0.]; 4], [1.; 4]);
        }
    }
    let water = Piece::shown(b, m);
    let strand = b.model(terrain::strand_model());
    // The brake of both drums. It gives way once all three streams run.
    super::super::super::heights::device(b, LEVER, Z, "prompt.brake", Some(ArchivePower), Brake);
    Court { leaf, drum, chain, palm, water, strand }
}
/// Three links of a chain that hang from the origin.
pub(super) fn links(r: f32) -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Gold);
    g.tint = vec3(0.62, 0.52, 0.4);
    for k in 0..3 {
        let c = -Y * ((k as f32 + 0.5) * LINKS / 3.);
        let side = if k % 2 == 0 { X } else { Z };
        let p: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8. * TAU).map(|a| c + side * a.cos() * r * 1.9 + Y * a.sin() * 0.21).collect();
        g.tube(&p, r * 0.62, r * 0.62, 5);
    }
    m
}
const LINKS: f32 = 1.02;
/// A chain between its wheel and whatever hangs on it. The last links reach into that.
pub(super) fn hang(links: Piece, top: Vec3, low: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    for k in 0..((top.y - low) / LINKS).ceil().max(0.) as i32 {
        put(links, top - Y * (k as f32 * LINKS), if k % 2 == 0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI * 0.5) });
    }
}

pub(super) fn pose(c: &Court, s: &Archive, f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    let k = ease(s.door);
    for (n, side) in [-1., 1.].into_iter().enumerate() {
        let turn = if side > 0. { Quat::IDENTITY } else { Quat::from_rotation_y(PI) };
        put(c.leaf[n], vec3(side * (0.01 + k * 2.55), G, FRONT + 2.9), turn);
        let y = 30.3 + (G + 1.42 - 30.3) * k;
        put(c.drum[n], vec3(side * DRUM, y, FRONT - 1.15), Quat::IDENTITY);
        hang(c.chain, vec3(side * DRUM, 32.1, FRONT - 1.15), y + 0.9, put);
    }
    for (n, key) in [WheelPath, WindPath, GardenRoot].into_iter().enumerate() {
        if f.contains(&key) {
            put(c.palm, palm(n) - Z * 0.1, Quat::IDENTITY);
        }
    }
    if s.water > 0. {
        put(c.water, Y * (G - 0.12 + 0.24 * s.water), Quat::IDENTITY);
    }
}
pub(super) fn falls(c: &Court, s: &Archive, time: f32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    if s.water > 0. {
        for p in SPOUTS {
            pour(c.strand, p - Z * 1.35 - Y * 0.34, -Z, 0.5, 2.9 * s.water.max(0.2), 0.5, time, 6, emit);
        }
    }
}
/// A jet from a spout.
#[allow(clippy::too_many_arguments)]
pub(super) fn pour(strand: usize, top: Vec3, out: Vec3, width: f32, drop: f32, reach: f32, time: f32, n: i32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    let w = terrain::Waterfall { top, out, width, drop, reach };
    let yaw = Quat::from_rotation_y(dir_yaw(out));
    for i in 0..n {
        let h = |s: i32| terrain::hash(i, (top.x * 7.) as i32, s);
        let life = (time * (0.7 + 0.3 * h(1)) + h(2)).fract();
        let at = w.point((i as f32 + 0.5) / n as f32 - 0.5, 0.06 + life * 0.5);
        let scale = vec3(width * (0.55 + 0.4 * h(3)), drop * (0.35 + 0.3 * life), 1.);
        emit(strand, Mat4::from_scale_rotation_translation(scale, yaw, at), w);
    }
}
