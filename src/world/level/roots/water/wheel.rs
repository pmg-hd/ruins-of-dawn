//! The great wheel: twelve hanging decks between two rims, and jars on the outer one that lift the water into the flume.
use super::*;

pub(super) const RACE: f32 = 5.;
/// Radians a second.
pub(super) const SPEED: f32 = 0.1;
const HUB: Vec3 = vec3(104., 18.5, -8.);
const R: f32 = 14.;
/// Where the decks hang.
const PIN: f32 = 14.6;
const DECKS: usize = 12;
/// Middle of the flume and the level of the water in it.
pub(super) const FLUME_X: f32 = 106.25;
pub(super) const FLUME: f32 = 31.5;
/// Wedges: place, and the side they can be hit from.
const WEDGES: [(Vec3, Vec3, Flag); 2] = [(vec3(102.72, 8.2, -17.5), Vec3::NEG_X, WEST_WEDGE), (vec3(105.34, 12.6, 4.7), Vec3::X, EAST_WEDGE)];

pub(super) fn level(race: f32) -> f32 {
    2.75 + (RACE - 2.75) * race
}
/// Where a deck hangs at an angle, counted from below towards the tower, and how far it tips.
pub(super) fn deck(angle: f32) -> (Vec3, f32) {
    let a = angle.rem_euclid(TAU);
    let tip = terrain::smooth(1.78, 2.15, a) * terrain::smooth(4.6, 3.9, a);
    (HUB + PIN * vec3(0., -a.cos(), a.sin()), tip * 1.25)
}

#[derive(Default)]
pub(super) struct Works {
    pub pools: Vec<usize>,
    wheel: Piece,
    decks: Vec<Piece>,
    wedge: Piece,
    water: Piece,
    flume: Piece,
}
impl Works {
    pub(super) fn pose(&self, s: &Water, _t: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        put(self.wheel, HUB, Quat::from_rotation_x(-s.turn));
        for k in 0..DECKS {
            let (at, tip) = deck(s.turn + k as f32 * TAU / DECKS as f32);
            put(self.decks[k], at, Quat::from_rotation_x(tip));
        }
        for (k, (at, side, _)) in WEDGES.iter().enumerate() {
            let fall = s.loose[k];
            if fall < 1. {
                let p = *at + side.with_y(0.) * fall * 1.6 + Y * (1.1 * fall - 9. * fall * fall);
                put(self.wedge, p, Quat::from_rotation_y(dir_yaw(*side)) * Quat::from_rotation_x(fall * 5.));
            }
        }
        put(self.water, Y * level(s.race), Quat::IDENTITY);
        if s.spin > 0.3 {
            put(self.flume, Y * (FLUME - 0.3 + 0.3 * terrain::smooth(0.3, 1., s.spin)), Quat::IDENTITY);
        }
    }
}
/// The mouths that feed the race once the flour gate is open.
pub(super) fn spouts(race: f32, out: &mut [Option<Stream>]) {
    if race < 0.02 {
        return;
    }
    let flow = terrain::smooth(0., 0.15, race);
    for (slot, (x, y, width, reach)) in out.iter_mut().zip([(104., 9.3, 1.5, 2.1), (102.95, 7.5, 0.9, 1.4), (105.05, 7.5, 0.9, 1.4)]) {
        *slot = Some(Stream { top: vec3(x, y, -43.3), out: Z, width, drop: y - level(race), reach, flow });
    }
}
/// What the jars pour into the flume.
pub(super) fn dump(s: &Water, out: &mut [Option<Stream>]) {
    if s.spin < 0.5 {
        return;
    }
    for (slot, z) in out.iter_mut().zip([-9.6, -7.2]) {
        *slot = Some(Stream { top: vec3(105.7, 32.5, z), out: X, width: 0.9, drop: 1.1, reach: 0.6, flow: s.spin });
    }
}

pub(super) fn build(b: &mut Builder) -> Works {
    channel(b);
    piers(b);
    flume(b);
    for (at, facing, key) in WEDGES {
        mark(b, at + facing * 0.1, 0.42, How::Shot, None, key, facing);
    }
    let deck = platform(b);
    let mut w = Works { pools: vec![b.level.pools.len()], wheel: wheel(b), decks: (0..DECKS).map(|_| twin(b, deck)).collect(), ..Default::default() };
    b.level.pools.push(Aabb::new(vec3(102.6, 1., -43.4), vec3(105.4, RACE, 8.3)));
    let mut m = Model::new();
    part(&mut m, Mat::Wood, Vec3::ZERO, vec3(0.34, 0.2, 0.3), vec3(1., 0.72, 0.5));
    part(&mut m, Mat::Trim, vec3(0., 0., 0.18), vec3(0.37, 0.07, 0.15), vec3(1., 0.55, 0.42));
    w.wedge = Piece::shown(b, m);
    let mut m = Model::new();
    surface(&mut m, vec2(102.6, -43.4), vec2(105.4, 8.3), 2.4);
    w.water = Piece::shown(b, m);
    let mut m = Model::new();
    surface(&mut m, vec2(105.85, -10.3), vec2(106.65, 12.8), 0.35);
    surface(&mut m, vec2(103.1, 12.), vec2(105.85, 12.8), 0.35);
    w.flume = Piece::shown(b, m);
    w
}

fn channel(b: &mut Builder) {
    let (z0, z1) = (-44., 8.9);
    let lime = vec3(0.92, 0.91, 0.85);
    block(b, Mat::Stone, vec3(101.3, 1.4, z0), vec3(106.9, 2.4, z1), WET);
    for (x0, x1, lip) in [(101.3, 102.6, 102.68), (105.4, 106.9, 105.32)] {
        block(b, Mat::Stone, vec3(x0, 2.4, z0), vec3(x1, QUAY - 0.28, z1), lime);
        block(b, Mat::Plaster, vec3(x0.max(lip - 1.45).min(x1), QUAY - 0.28, z0), vec3(x1.min(x0.max(lip) + 1.6).max(x0), QUAY, z1), vec3(0.97, 0.95, 0.88));
    }
    block(b, Mat::Stone, vec3(102.6, 2.4, 8.3), vec3(105.4, QUAY - 0.28, z1), lime);
    // Crossings: planks in the north, the landing stage of the wheel in the south.
    for k in 0..9 {
        let z = -36.6 + k as f32 * 0.36;
        plank(b, vec3(102.2, QUAY + 0.02, z), vec3(105.8, QUAY + 0.1, z + 0.33), OAK * (0.85 + 0.2 * terrain::hash(k, 7, 7)));
    }
    b.hull(vec3(102.2, QUAY - 0.1, -36.6), vec3(105.8, QUAY + 0.1, -33.4), Surface::Wood);
    for k in 0..16 {
        let z = 2.2 + k as f32 * 0.38;
        plank(b, vec3(102.3, QUAY + 0.02, z), vec3(105.7, QUAY + 0.1, z + 0.35), OAK * (0.85 + 0.2 * terrain::hash(k, 9, 7)));
    }
    b.hull(vec3(102.3, QUAY - 0.1, 2.2), vec3(105.7, QUAY + 0.1, 8.3), Surface::Wood);
    for x in [102.9, 105.1] {
        bar(b, Mat::Wood, vec3(x, QUAY - 0.16, 2.3), vec3(x, QUAY - 0.16, 8.3), 0.24, 0.3, OAK, false);
    }
    // Wall of the spring, where the stream of the mill comes in.
    jaguar_head(b, vec3(104., 9.6, -44.05), 0., 1.25);
    for x in [102.95, 105.05] {
        jaguar_head(b, vec3(x, 7.6, -44.05), 0., 0.5);
    }
}

/// Block that grows narrower upwards.
pub(super) fn tapered(b: &mut Builder, mat: Mat, c: Vec2, [low, high]: [Vec2; 2], y0: f32, y1: f32, tint: Vec3) {
    let ring = |h: Vec2, y: f32| [vec3(c.x - h.x, y, c.y + h.y), vec3(c.x + h.x, y, c.y + h.y), vec3(c.x + h.x, y, c.y - h.y), vec3(c.x - h.x, y, c.y - h.y)];
    let (a, d) = (ring(low, y0), ring(high, y1));
    let mut g = Buf { tint, uv_scale: 4., ..Default::default() };
    for k in 0..4 {
        let j = (k + 1) % 4;
        let p = [a[k], a[j], d[j], d[k]];
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize();
        g.quad(p, n, p.map(|q| shapes_uv(q, n)), [0.86, 0.86, 1., 1.]);
    }
    g.quad(d, Y, d.map(|q| shapes_uv(q, Y)), [1.; 4]);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(mat, a[0]).append(&g, Mat4::IDENTITY);
}
fn shapes_uv(p: Vec3, n: Vec3) -> [f32; 2] {
    super::super::super::shapes::box_uv(p, n, 4.)
}

fn piers(b: &mut Builder) {
    for (x, s) in [(100.85, -1.), (107.45, 1.)] {
        let c = vec2(x, HUB.z);
        tapered(b, Mat::Stone, c, [vec2(1.5, 3.3), vec2(1.1, 1.9)], QUAY - 0.5, 17.4, vec3(0.97, 0.94, 0.86));
        block(b, Mat::Plaster, vec3(x - 1.25, 17.4, HUB.z - 2.05), vec3(x + 1.25, 17.8, HUB.z + 2.05), vec3(0.97, 0.95, 0.88));
        // Bearing: two cheeks and a strap of bronze over the axle.
        for z in [-1., 1.] {
            block(b, Mat::Wood, vec3(x - 0.55, 17.8, HUB.z + z * 1.02 - 0.4), vec3(x + 0.55, 19., HUB.z + z * 1.02 + 0.4), OAK);
        }
        b.buf(Mat::Gold, HUB).arch(Frame3::yaw(HUB.with_x(x + 0.02 * s), FRAC_PI_2), 1.28, 0.14, 0.5, 0., PI);
        for y in [8.4, 12.6] {
            let k = (y - QUAY) / (17.4 - QUAY);
            let h = vec2(1.5, 3.3).lerp(vec2(1.1, 1.9), k) + Vec2::splat(0.05);
            b.show_tinted(Mat::Tiles, vec3(x - h.x, y, HUB.z - h.y), vec3(x + h.x, y + 0.4, HUB.z + h.y), vec3(0.85, 0.95, 0.95));
        }
    }
    // What the wedges are driven against.
    bar(b, Mat::Wood, vec3(102.3, 4.6, -18.15), vec3(102.3, 9.3, -18.15), 0.42, 0.42, OAK, true);
    bar(b, Mat::Wood, vec3(101.4, 5.4, -18.15), vec3(102.3, 8.2, -18.15), 0.24, 0.24, OAK, false);
}

/// Wooden gutter on trestles from the head of the wheel to the tower.
fn flume(b: &mut Builder) {
    let tint = vec3(0.82, 0.7, 0.58);
    let (x0, x1) = (105.75, 106.75);
    for (lo, hi) in [
        (vec3(x0, 31.02, -10.4), vec3(x1, 31.16, 12.9)),
        (vec3(x0, 31.16, -10.4), vec3(x0 + 0.1, 31.85, 11.9)),
        (vec3(x1 - 0.1, 31.16, -10.4), vec3(x1, 31.85, 12.9)),
        (vec3(x0, 31.16, -10.5), vec3(x1, 31.85, -10.4)),
        (vec3(103., 31.02, 11.9), vec3(x0, 31.16, 12.9)),
        (vec3(103., 31.16, 11.8), vec3(x0 + 0.1, 31.85, 11.9)),
        (vec3(103., 31.16, 12.8), vec3(x1 - 0.1, 31.85, 12.9)),
    ] {
        plank(b, lo, hi, tint);
        b.hull(lo, hi, Surface::Wood);
    }
    for z in [-9.6, -6.4, 5.6] {
        let foot = if z > 0. { QUAY } else { 17.8 };
        for x in [x0 + 0.02, x1 - 0.02] {
            let out = if x < FLUME_X { -0.05 } else { if z > 0. { 1.5 } else { 0.9 } };
            bar(b, Mat::Wood, vec3(x + out, foot, z), vec3(x, 31., z), 0.28, 0.28, OAK, true);
        }
        for k in 1..4 {
            let y = foot + (31. - foot) * k as f32 / 4.;
            bar(b, Mat::Wood, vec3(x0 - 0.05, y, z), vec3(x1 + 1.1 * (1. - k as f32 / 4.), y, z), 0.16, 0.2, OAK * 0.9, false);
        }
        b.show_tinted(Mat::Trim, vec3(x0 - 0.12, 30.86, z - 0.2), vec3(x1 + 0.12, 31.02, z + 0.2), BRONZE);
    }
    for (a, c) in [(-9.6, -6.4), (-6.4, 5.6), (5.6, 12.4)] {
        bar(b, Mat::Wood, vec3(x1 - 0.1, 30.7, a), vec3(x1 - 0.1, 30.7, c), 0.18, 0.5, OAK * 0.95, false);
        bar(b, Mat::Wood, vec3(x0 + 0.1, 30.7, a), vec3(x0 + 0.1, 30.7, c), 0.18, 0.5, OAK * 0.95, false);
    }
}

fn wheel(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    let mut hull = Buf::default();
    let turn = |a: f32| Quat::from_rotation_x(-a);
    const ARMS: usize = 8;
    for s in [-1., 1.] {
        let g = buf(&mut m, Mat::Ware);
        // Rim: two courses of felloes with staggered joints.
        for (r, thick, n, shift, tint) in [(R - 0.2, 0.2, 24, 0., 0.95), (R - 0.72, 0.16, 24, 0.5, 0.8)] {
            for k in 0..n {
                let q = turn((k as f32 + shift) * TAU / n as f32);
                let long = (r + 0.26) * (PI / n as f32).tan();
                // The outer course is painted in turns.
                let paint = if shift == 0. { [TERRACOTTA * 1.25, vec3(0.5, 0.95, 1.)][k % 2] } else { OAK };
                timber(g, Frame3 { at: q * vec3(s, -r, 0.), rot: q }, vec3(thick * 0.5, 0.27, long), paint.min(Vec3::splat(1.3)) * tint);
            }
        }
        hull_ring(&mut hull, s, R - 0.98, R + 0.07, 0.11);
        // Arms in pairs on both sides of the hub, and the ring that ties them.
        for k in 0..ARMS {
            let q = turn(k as f32 * PI / ARMS as f32 * 2. + 0.13);
            for side in [-0.5, 0.5] {
                let f = Frame3 { at: q * vec3(s * 0.98, -R * 0.5 + 0.2, side), rot: q };
                timber(g, f, vec3(0.1, R * 0.5 - 0.55, 0.13), OAK * (0.86 + 0.14 * terrain::hash(k as i32, s as i32, 4)));
                hull.bevel_box(f, vec3(0.1, R * 0.5 - 0.55, 0.13), 0.);
            }
        }
        for k in 0..16 {
            let q = turn(k as f32 * TAU / 16.);
            timber(g, Frame3 { at: q * vec3(s * 0.86, -7.4, 0.), rot: q }, vec3(0.08, 0.17, 7.6 * (PI / 16.).tan()), OAK * 0.82);
        }
    }
    // Paddles, and sleepers between the rims.
    let g = buf(&mut m, Mat::Ware);
    for k in 0..24 {
        let q = turn((k as f32 + 0.5) * TAU / 24.);
        timber(g, Frame3 { at: q * vec3(0., -12.95, 0.), rot: q }, vec3(0.9, 0.5, 0.045), OAK * (0.72 + 0.16 * terrain::hash(k, 3, 3)));
    }
    g.tint = BEAM;
    let first = g.verts.len();
    let axle = Quat::from_rotation_z(-FRAC_PI_2);
    g.lathe(Frame3 { at: X * -3.9, rot: axle }, &[(0., 0.), (0.52, 0.), (0.56, 0.1), (0.56, 7.7), (0.52, 7.8), (0., 7.8)], 18, false);
    g.lathe(Frame3 { at: X * -1.2, rot: axle }, &[(0.56, 0.), (1.15, 0.), (1.25, 0.1), (1.25, 2.3), (1.15, 2.4), (0.56, 2.4)], 24, false);
    g.verts[first..].iter_mut().for_each(|v| v.uv = [0.; 2]);
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Trim);
    g.tint = BRONZE;
    for x in [-1.24, 0.98] {
        g.lathe(Frame3 { at: X * x, rot: axle }, &[(1.24, 0.), (1.31, 0.03), (1.31, 0.23), (1.24, 0.26)], 24, false);
    }
    hull.cylinder(Frame3 { at: X * -3.8, rot: axle }, 0.56, 0.56, 7.6, 10);
    hull.cylinder(Frame3 { at: X * -1.2, rot: axle }, 1.25, 1.25, 2.4, 12);
    // Jars on the outer side.
    let g = buf(&mut m, Mat::Plaster);
    for k in 0..24 {
        let q = turn(k as f32 * TAU / 24. + 0.065);
        g.tint = [TERRACOTTA, OCHRE * 0.95, TERRACOTTA * 0.9][k % 3];
        // Its mouth looks the way it travels and a little outwards.
        let f = Frame3 { at: q * vec3(1.36, -R + 0.24, -0.46), rot: q * Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(-0.2) };
        g.lathe(f, &[(0., 0.), (0.14, 0.02), (0.27, 0.22), (0.28, 0.44), (0.17, 0.68), (0.13, 0.76), (0.19, 0.9), (0.13, 0.9), (0.08, 0.72)], 10, true);
    }
    let g = buf(&mut m, Mat::Trim);
    g.tint = BRONZE;
    for k in 0..24 {
        let q = turn(k as f32 * TAU / 24. + 0.065);
        g.bevel_box(Frame3 { at: q * vec3(1.2, -R + 0.24, -0.05), rot: q }, vec3(0.2, 0.33, 0.035), 0.01);
    }
    Piece { col: Some(b.mesh_hull(&hull, Surface::Wood)), model: Some(b.model(m)) }
}
fn hull_ring(g: &mut Buf, x: f32, r0: f32, r1: f32, t: f32) {
    const N: usize = 32;
    let p = |k: usize, r: f32, side: f32| {
        let a = k as f32 * TAU / N as f32;
        vec3(x + side, -r * a.cos(), r * a.sin())
    };
    for k in 0..N {
        for [q0, q1, q2, q3] in [
            [p(k, r1, -t), p(k, r1, t), p(k + 1, r1, t), p(k + 1, r1, -t)],
            [p(k, r0, t), p(k, r0, -t), p(k + 1, r0, -t), p(k + 1, r0, t)],
            [p(k, r0, -t), p(k, r1, -t), p(k + 1, r1, -t), p(k + 1, r0, -t)],
            [p(k, r1, t), p(k, r0, t), p(k + 1, r0, t), p(k + 1, r1, t)],
        ] {
            let n = (q1 - q0).cross(q3 - q0).normalize_or(Y);
            g.quad([q0, q1, q2, q3], n, [[0.; 2]; 4], [1.; 4]);
        }
    }
}

/// Deck of a bucket: planks on a shallow trough that hangs between the rims. Its floor is at the height of its pins.
fn platform(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    for k in 0..5 {
        part(&mut m, Mat::Wood, vec3(0., -0.04, (k as f32 - 2.) * 0.29), vec3(0.74, 0.04, 0.135), OAK * (0.94 + 0.05 * (k % 2) as f32));
    }
    for z in [-0.7, 0.7] {
        part(&mut m, Mat::Wood, vec3(0., -0.26, z), vec3(0.74, 0.18, 0.045), OAK * 0.78);
        part(&mut m, Mat::Trim, vec3(0., -0.07, z * 1.03), vec3(0.76, 0.06, 0.05), BRONZE);
    }
    part(&mut m, Mat::Wood, vec3(0., -0.42, 0.), vec3(0.72, 0.04, 0.68), OAK * 0.7);
    let col = {
        let mut hull = Buf::default();
        hull.bevel_box(Frame3::at(Y * -0.23), vec3(0.76, 0.23, 0.75), 0.);
        b.mesh_hull(&hull, Surface::Wood)
    };
    let g = buf(&mut m, Mat::Trim);
    g.tint = BRONZE;
    for s in [-1., 1.] {
        g.tube(&[vec3(s * 0.7, -0.2, 0.), vec3(s * 1.12, -0.2, 0.)], 0.07, 0.07, 8);
    }
    Piece { model: Some(b.model(m)), col: Some(col) }
}
