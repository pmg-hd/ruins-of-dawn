//! What lives in the water quarter: lilies, weed, fish and drowned treasure, the light on them, and the main way for the tests.
use super::*;
use crate::world::level::{build::Move, craft::flora::tuft};

/// Schools of fish: the middle of their round, how wide it is, seconds for a round and which kind.
const SCHOOLS: [(Vec3, Vec2, f32, usize); 9] = [
    (vec3(64.5, 1.3, 0.), vec2(2.1, 6.5), 21., 0),
    (vec3(65.4, 0.2, 9.), vec2(1.2, 4.2), 16., 1),
    (vec3(64.8, 1.6, -14.), vec2(2., 2.4), 13., 2),
    (vec3(68., 0.4, 30.5), vec2(5., 2.2), 24., 1),
    (vec3(78., 1.2, 23.), vec2(1.4, 5.), 18., 0),
    (vec3(86., 1.5, 19.), vec2(6., 1.3), 25., 2),
    (vec3(80., -0.2, -4.), vec2(1.4, 3.2), 15., 1),
    (vec3(92., 0.8, 2.), vec2(1.1, 6.), 19., 0),
    (vec3(37.7, 9.8, 17.), vec2(4.4, 2.), 17., 2),
];

#[derive(Default)]
pub(super) struct Works {
    fish: [Piece; 3],
}
impl Works {
    pub(super) fn pose(&self, t: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for (k, (c, r, round, kind)) in SCHOOLS.into_iter().enumerate() {
            let way = if k % 2 == 0 { 1. } else { -1. };
            let a = way * (t / round * TAU + k as f32 * 1.9);
            let wander = 1. + 0.16 * (t * 0.31 + k as f32).sin();
            let at = c + vec3(r.x * a.sin() * wander, 0.22 * (t * 0.5 + k as f32).sin(), r.y * a.cos());
            let on = vec3(r.x * a.cos(), 0., -r.y * a.sin()) * way;
            put(self.fish[kind], at, Quat::from_rotation_y(dir_yaw(on) + 0.1 * (t * 5. + k as f32).sin()));
        }
    }
}

/// A few fish that keep together, heads along +Z.
fn school(kind: usize) -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Ware);
    let (back, belly) = [(vec3(0.95, 0.5, 0.2), vec3(1., 0.9, 0.7)), (vec3(0.25, 0.5, 0.62), vec3(0.85, 0.95, 0.9)), (vec3(0.9, 0.76, 0.3), vec3(1., 0.97, 0.82))][kind];
    for k in 0..5 {
        let h = |s: i32| terrain::hash(k, kind as i32 + 40, s);
        let s = 0.2 + 0.1 * h(1);
        let at = vec3((h(2) - 0.5) * 1.1, (h(3) - 0.5) * 0.7, (h(4) - 0.5) * 1.5);
        let first = g.verts.len();
        g.surface(8, 7, |u, v| {
            let (sin, cos) = (u * TAU).sin_cos();
            let fat = (v * PI).sin().max(0.).powf(0.7) * (1.15 - 0.5 * v);
            at + s * vec3(0.2 * sin * fat, 0.34 * cos * fat, 1. - 1.9 * v)
        });
        for v in &mut g.verts[first..] {
            let up = ((v.pos[1] - at.y) / (0.3 * s)).clamp(-1., 1.) * 0.5 + 0.5;
            v.uv = [0.; 2];
            v.color = crate::world::level::shapes::rgba(belly.lerp(back, terrain::smooth(0.3, 0.75, up)), 0.);
        }
        // Tail and fin from both sides.
        for [p, q, r] in [[vec3(0., 0., -0.8), vec3(0., 0.34, -1.35), vec3(0., 0., -1.15)], [vec3(0., 0., -0.8), vec3(0., 0., -1.15), vec3(0., -0.34, -1.35)], [vec3(0., 0.28, 0.35), vec3(0., 0.56, -0.15), vec3(0., 0.27, -0.25)]] {
            for n in [X, -X] {
                let i = [p, q, r].map(|p| g.vert(at + p * s, n, [0.; 2], back * 0.9, 0.));
                g.idx.extend(if n.x > 0. { [i[0], i[2], i[1]] } else { i });
            }
        }
    }
    m
}

/// Weed that grows from the bed towards the light.
fn kelp(b: &mut Builder, at: Vec3, high: f32, seed: i32) {
    let g = b.buf(Mat::Grass, at);
    for k in 0..5 {
        let h = |s: i32| terrain::hash(k, seed, s + 20);
        let foot = at + yaw_dir(h(1) * TAU) * 0.35 * h(2);
        let (side, lean) = (yaw_dir(h(3) * TAU), yaw_dir(h(4) * TAU) * 0.3);
        let tall = high * (0.55 + 0.45 * h(5));
        let n = (Y + side.cross(Y) * 0.6).normalize();
        const N: u32 = 7;
        let base = g.verts.len() as u32;
        for i in 0..=N {
            let t = i as f32 / N as f32;
            let p = foot + Y * tall * t + lean * (t * 5. + h(6) * 6.).sin() * t;
            let w = (0.05 + 0.07 * (t * 13. + h(7) * 6.).sin().abs()) * (1. - 0.9 * t * t);
            let c = vec3(0.16, 0.36, 0.2).lerp(vec3(0.62, 0.72, 0.3), t);
            g.vert(p - side * w, n, [0.; 2], c, t * 0.8);
            g.vert(p + side * w, n, [0.; 2], c, t * 0.8);
        }
        for i in 0..N {
            let q = base + i * 2;
            g.idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
        }
    }
}
/// Leaves that float on the water, with blossoms between them.
fn lilies(b: &mut Builder, c: Vec2, y: f32, r: f32, n: i32, seed: i32) {
    for k in 0..n {
        let h = |s: i32| terrain::hash(k, seed, s + 50);
        let d = yaw_dir(k as f32 * 2.4 + h(1)) * r * ((k as f32 + 0.5) / n as f32).sqrt();
        let at = vec3(c.x + d.x, y + 0.03 + 0.012 * (k % 3) as f32, c.y + d.z);
        let size = 0.22 + 0.24 * h(2);
        let turn = h(3) * TAU;
        let g = b.buf(Mat::Grass, at);
        let tint = vec3(0.2, 0.5, 0.26).lerp(vec3(0.52, 0.72, 0.3), h(4));
        let mid = g.vert(at, Y, [0.; 2], tint * 1.1, 0.);
        const N: u32 = 11;
        for i in 0..=N {
            let a = turn + 0.22 + i as f32 / N as f32 * (TAU - 0.44);
            let rim = yaw_dir(a) * size * (0.94 + 0.06 * (a * 5.).sin());
            g.vert(at + rim + Y * 0.02, (Y + yaw_dir(a) * 0.25).normalize(), [0.; 2], tint * 0.86, 0.);
        }
        for i in 1..=N {
            g.idx.extend([mid, mid + i, mid + i + 1]);
        }
        if k % 4 == 1 {
            // Blossom: three rings of petals around a golden heart.
            let heart = at + yaw_dir(turn) * size * 1.1 + Y * 0.03;
            let hue = if h(5) < 0.6 { vec3(1., 0.66, 0.76) } else { vec3(1., 0.95, 0.86) };
            for ring in 0..3 {
                let (long, rise) = (0.19 - 0.035 * ring as f32, 0.35 + 0.75 * ring as f32);
                for i in 0..7 {
                    let out = yaw_dir(i as f32 * TAU / 7. + ring as f32 * 0.45);
                    let (on, side) = ((out + Y * rise).normalize(), Y.cross(out));
                    let n = (Y - out * 0.3).normalize();
                    let q = [Vec3::ZERO, on * long * 0.55 + side * 0.045, on * long, on * long * 0.55 - side * 0.045];
                    let i = [0, 1, 2, 3].map(|j| g.vert(heart + q[j], n, [0.; 2], hue * [0.82, 0.95, 1., 0.95][j], 0.));
                    g.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
                }
            }
            g.tint = vec3(1., 0.8, 0.25);
            let first = g.verts.len();
            g.lathe(Frame3::at(heart), &[(0., 0.), (0.03, 0.02), (0.03, 0.07), (0., 0.08)], 7, true);
            g.verts[first..].iter_mut().for_each(|v| v.uv = [0.; 2]);
            g.tint = Vec3::ONE;
        }
    }
}
/// Storage jar that lies or stands on the bed.
pub(super) fn jar(b: &mut Builder, at: Vec3, rot: Quat, s: f32, tint: Vec3) {
    let shape = [(0., 0.), (0.14, 0.01), (0.3, 0.3), (0.35, 0.55), (0.27, 0.84), (0.13, 1.), (0.12, 1.1), (0.19, 1.16), (0.13, 1.16), (0.08, 1.02)].map(|(r, y)| (r * s, y * s));
    let g = b.buf(Mat::Ware, at);
    let first = g.verts.len();
    g.tint = tint;
    g.lathe(Frame3 { at, rot }, &shape, 18, true);
    g.tint = BONE;
    for y in [0.42, 0.66] {
        g.lathe(Frame3 { at, rot }, &[(0.335 * s, y * s), (0.362 * s, (y + 0.03) * s), (0.335 * s, (y + 0.06) * s)], 18, true);
    }
    g.tint = Vec3::ONE;
    g.verts[first..].iter_mut().for_each(|v| v.uv = [0.; 2]);
}

pub(super) fn build(b: &mut Builder) -> Works {
    plants(b);
    wreck(b);
    shrine(b);
    route(b);
    Works { fish: [0, 1, 2].map(|k| { let m = school(k); Piece::shown(b, m) }) }
}
fn bed(x: f32, z: f32) -> Vec3 {
    vec3(x, land::ground(x, z), z)
}
fn plants(b: &mut Builder) {
    for (k, (x, z, r, n)) in [
        (62.3, -8., 1.5, 12), (67.6, -10.6, 1.4, 11), (67.7, 2.5, 1.2, 9), (64.9, 10.4, 0.9, 7), (66.3, 14.2, 1., 8), (66.4, 21.6, 1.1, 9), (60.4, 29.6, 1.9, 15), (72.5, 31., 2.2, 17),
        (78.6, 16., 1., 8), (92.3, 15., 1.3, 10), (91.5, 24.2, 2., 15), (80., -15.6, 1.8, 14), (90.6, -19.8, 1.5, 12), (74.6, -21.5, 1.3, 10), (65., -38., 1.4, 10), (67.8, -20.6, 1., 8),
    ].into_iter().enumerate() {
        lilies(b, vec2(x, z), LAKE, r, n, k as i32);
    }
    lilies(b, vec2(33.6, 19.3), 11.6, 0.9, 8, 31);
    lilies(b, vec2(42.2, 14.6), 11.6, 0.9, 8, 32);
    for (k, (x, z, high)) in [
        (62.4, -6.4, 2.6), (66.9, -5.6, 2.9), (63., 3.3, 2.4), (66.9, 6.6, 3.), (65.6, 15.8, 2.8), (66.6, 19.9, 2.9), (59.6, 19.4, 2.6), (64., 28.7, 3.), (69.6, 29.5, 2.7), (76.3, 22.3, 2.9),
        (78., 27.6, 2.6), (90.6, 28.4, 2.8), (86.6, 20.6, 3.), (91., 18.9, 2.5), (80.6, 18.8, 2.7), (92., 5., 2.6), (92.4, -3., 2.4), (78., -17., 1.9), (82.6, -20.6, 2.2), (70.6, 39., 2.),
    ].into_iter().enumerate() {
        kelp(b, bed(x, z), high, k as i32);
    }
    // In the rooms of the bakery and along the conduit.
    for (k, (x, y, z, high)) in [(77.1, -1.5, 11.4, 1.9), (88.6, -1.5, 11.2, 2.2), (77.1, -1.5, -10.6, 2.4), (84., -1.5, -10.4, 1.6), (77.2, -1.5, 0.9, 2.1), (84.9, -2.2, -14.1, 1.5), (87., -2.2, -18.6, 1.7), (84.8, -2.2, -23., 1.9), (87.6, -2.2, -27.9, 3.4)].into_iter().enumerate() {
        kelp(b, vec3(x, y, z), high, 60 + k as i32);
    }
    // Rushes along the banks.
    for k in 0..46 {
        let h = |s: i32| terrain::hash(k, 77, s);
        let (x, z) = if k < 20 { (57.5 + 12. * h(1), -62. + 48. * h(2)) } else if k < 34 { (60. + 32. * h(1), 33. + 8. * h(2)) } else { (74. + 22. * h(1), -24. + 5. * h(2)) };
        let p = bed(x, z);
        if (LAKE - 0.5..LAKE + 0.35).contains(&p.y) {
            terrain::irises(b, p, 0.9 + 0.5 * h(3), k as u32);
            tuft(b, p + yaw_dir(h(4) * TAU) * 0.5, 0.5, k);
        }
    }
}
/// A boat that went down with its load, just off the quay.
fn wreck(b: &mut Builder) {
    let at = bed(64.4, 5.4) + Y * 0.3;
    let xf = Mat4::from_rotation_translation(Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.42), at);
    for (mat, g) in &super::town::boat(4.6) {
        b.buf(*mat, at).append(g, xf);
    }
    b.hull_at(Frame3 { at: at - Y * 0.05, rot: Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.42) }, vec3(0.6, 0.28, 1.7), Surface::Wood);
    for (k, (x, z, lie)) in [(66.1, 5.3, 1.45), (66.5, 3.9, 1.3), (62.6, 6.2, 1.5), (65.7, 7.3, 0.1), (62.9, 3.7, 0.2)].into_iter().enumerate() {
        let p = bed(x, z) + Y * if lie > 1. { 0.28 } else { -0.05 };
        jar(b, p, Quat::from_rotation_y(k as f32 * 2.1) * Quat::from_rotation_x(lie), 0.8, [TERRACOTTA, OCHRE, TERRACOTTA * 0.8][k % 3]);
    }
    for (x, z) in [(66.3, 4.6), (65.9, 6.2), (63.3, 4.9), (64.2, 7.6), (64.9, 3.4)] {
        b.item(Pickup::Gem, bed(x, z) + Y * 0.6);
    }
    b.level.lamps.push(PointLight { pos: at + Y * 1.3, color: vec3(0.5, 0.85, 0.7), radius: 6. });
}
/// Crown of a stepped temple that the lake has taken: a place to rest on top, and its chamber below the water.
fn shrine(b: &mut Builder) {
    let c = vec2(84.2, 30.2);
    let lime = vec3(0.95, 0.92, 0.83);
    let around = |h: f32, y0: f32, y1: f32| (vec3(c.x - h, y0, c.y - h), vec3(c.x + h, y1, c.y + h));
    // Lowest step with the chamber and the way in from the north.
    let (lo, hi) = around(5.4, -1.3, 0.9);
    slab(b, Mat::Stone, lo, hi, &[[c.x - 2., c.x + 2., c.y - 2., c.y + 2.2], [c.x - 0.85, c.x + 0.85, c.y - 5.5, c.y - 2.]], WET);
    let (lo, hi) = around(5.55, 0.9, 1.25);
    block(b, Mat::Plaster, lo, hi, WET * 1.2);
    for s in [-1., 1.] {
        b.show_tinted(Mat::Plaster, vec3(c.x + s * 1.05 - 0.2, -1.2, c.y - 5.56), vec3(c.x + s * 1.05 + 0.2, 0.9, c.y - 5.36), TERRACOTTA);
    }
    for (h, y0, y1, tint) in [(4.2, 1.25, 3.4, lime), (2.9, 3.4, 5.5, lime), (1.9, 5.5, 7.4, vec3(0.98, 0.86, 0.72))] {
        let (lo, hi) = around(h, y0, y1 - 0.22);
        block(b, Mat::Stone, lo, hi, tint);
        let (lo, hi) = around(h + 0.1, y1 - 0.22, y1);
        block(b, Mat::Plaster, lo, hi, vec3(0.97, 0.95, 0.88));
    }
    b.show_tinted(Mat::Tiles, vec3(c.x - 2.94, 4.5, c.y - 2.94), vec3(c.x + 2.94, 4.8, c.y + 2.94), vec3(0.8, 0.95, 0.95));
    // Steps up its northern side, and the comb of its roof.
    for k in 0..6 {
        let t = k as f32;
        block(b, Mat::Plaster, vec3(c.x - 0.9, 3.4, c.y - 2.95 - 0.3 * (6. - t)), vec3(c.x + 0.9, 3.4 + 0.35 * (t + 1.), c.y - 2.95 - 0.3 * (5. - t)), vec3(0.97, 0.95, 0.88));
    }
    for k in -2..=2 {
        let high = 1.5 - 0.24 * (k as f32).abs();
        block(b, Mat::Plaster, vec3(c.x + k as f32 * 0.66 - 0.24, 7.4, c.y - 0.22), vec3(c.x + k as f32 * 0.66 + 0.24, 7.4 + high, c.y + 0.22), [OCHRE, TERRACOTTA, TURQUOISE][(k + 2) as usize % 3]);
    }
    panel(b, vec3(c.x, 6.3, c.y - 1.9), PI, vec2(1.1, 0.7), Motif::Jaguar, TERRACOTTA);
    mural(b, vec3(c.x - 2.9, 4., c.y), -FRAC_PI_2, vec2(1.6, 0.42), Motif::Spiral, [INDIGO, BONE, TERRACOTTA], 0.7);
    terrain::curtain(b, vec3(c.x - 3.9, 3.4, c.y - 4.32), vec3(c.x - 1.3, 3.4, c.y - 4.32), -Z, 1., true, 5);
    terrain::curtain(b, vec3(c.x - 4.32, 3.4, c.y + 3.), vec3(c.x - 4.32, 3.4, c.y - 2.), Vec3::NEG_X, 1.1, false, 6);
    hem(b, vec3(c.x + 3., 3.4, c.y - 3.1), vec3(c.x + 1.1, 3.4, c.y - 3.1), -Z, 0.8, 7);
    // The chamber: an altar, offerings and the light that gives it away.
    block(b, Mat::Plaster, vec3(c.x - 0.7, -1.1, c.y + 1.2), vec3(c.x + 0.7, -0.4, c.y + 2.1), vec3(0.95, 0.9, 0.8));
    for (x, z, s) in [(-1.6, 1.7, 0.7), (1.6, 1.7, 0.8), (1.5, -1.4, 0.6)] {
        jar(b, vec3(c.x + x, -1.1, c.y + z), Quat::IDENTITY, s, TERRACOTTA);
    }
    for (x, z) in [(-1., 0.2), (1., 0.2), (0., -1.), (-0.35, 1.6), (0.35, 1.6), (0., 0.6)] {
        b.item(Pickup::Gem, vec3(c.x + x, if z > 1. { 0.1 } else { -0.5 }, c.y + z));
    }
    b.item(Pickup::Medkit, vec3(c.x - 1.4, -0.5, c.y - 1.3));
    b.level.lamps.push(PointLight { pos: vec3(c.x, 0., c.y + 0.6), color: vec3(1.5, 1., 0.4), radius: 7. });
    b.level.lamps.push(PointLight { pos: vec3(c.x, 0., c.y - 6.), color: vec3(0.9, 0.7, 0.35), radius: 5. });
    for (x, z) in [(-2.4, -2.4), (2.4, 2.4)] {
        b.item(Pickup::Gem, vec3(c.x + x, 6.1, c.y + z));
    }
}

/// The main way, one leg for every move, for the tests.
fn route(b: &mut Builder) {
    use Move::*;
    let y = QUAY;
    b.start_route(vec3(55., y, -11.));
    b.go(Walk, vec3(55., y, 5.));
    b.leg(Jump, vec3(57.8, y, 3.6), vec3(60.6, 3.5, 4.8));
    b.start_route(vec3(60.9, 6.2, 9.6));
    b.go(Walk, vec3(60.9, 6.2, 13.4));
    b.leg(Pole, vec3(59.4, 6.2, 13.7), vec3(59.4, 8.8, 17.1));
    b.start_route(vec3(59.4, 7., 20.9));
    b.go(Walk, vec3(61.4, 7., 23.4));
    b.go(Walk, vec3(64.3, 7., 23.4));
    b.leg(Grab, vec3(65.9, 7., 23.4), vec3(67.9, 8.6, 23.4));
    b.start_route(vec3(68.6, 8.6, 23.4));
    b.go(Walk, vec3(71., 8.6, 21.2));
    b.leg(Pole, vec3(71., 8.6, 20.9), vec3(71., 11.2, 17.35));
    b.start_route(vec3(71., 8.4, 13.4));
    b.go(Walk, vec3(69.9, 8.4, 13.));
    b.go(Walk, vec3(69.9, 8.4, 4.5));
    // Through the water, then from the shaft into the yard.
    b.leg(Ride, vec3(73., 5.8, 2.), vec3(86., 2.5, -26.4));
    b.leg(Walk, vec3(84.2, 4., -26.4), vec3(83.8, 4., -26.4));
    b.start_route(vec3(82., y, -26.4));
    b.go(Walk, vec3(82., y, -29.8));
    b.go(Walk, vec3(84., y, -30.1));
    b.go(Walk, vec3(84., y, -35.));
    b.go(Walk, vec3(88., y, -34.));
    b.go(Walk, vec3(95., y, -31.));
    b.go(Walk, vec3(98.4, y, -24.));
    b.go(Walk, vec3(98.4, y, -36.));
    b.go(Walk, vec3(101.9, y, -35.));
    b.go(Walk, vec3(108., y, -35.));
    b.start_route(vec3(98.4, y, -24.));
    b.go(Walk, vec3(98.4, y, 5.));
    b.go(Walk, vec3(103.8, y + 0.1, 5.6));
    b.leg(Ride, vec3(104., y, 4.), vec3(104., 18.2, 8.2));
    b.start_route(vec3(103.8, 18.2, 8.3));
    b.go(Walk, vec3(92.4, 18.2, 8.3));
    b.go(Walk, vec3(92.4, 18.2, 9.6));
    b.leg(Grab, vec3(92.35, 18.2, 10.), vec3(92.5, 20.4, 10.));
    b.leg(Shimmy, vec3(92.7, 20.4, 10.), vec3(92.7, 20.4, 15.4));
    b.start_route(vec3(92.2, 17.9, 15.2));
    b.go(Walk, vec3(92.2, 17.9, 17.4));
    b.leg(Pole, vec3(92.2, 17.9, 17.5), vec3(92.2, 20.5, 19.6));
    b.start_route(vec3(92.2, 18.9, 21.9));
    b.go(Walk, vec3(96.2, 18.9, 21.9));
    b.leg(Vines, vec3(96.2, 20.4, 21.3), vec3(96.2, 27.8, 21.3));
    b.start_route(vec3(96.2, 28., 20.2));
    b.go(Walk, vec3(95., 28., 17.));
    b.go(Walk, vec3(46.2, 28., 17.));
    b.leg(Ride, vec3(45.5, 28., 17.), vec3(38.5, 11.6, 17.));
}

pub(super) fn lights(_s: &Water, all: &mut Vec<PointLight>, _f: &Keys) {
    let lamp = |pos: Vec3, color: Vec3, radius: f32| PointLight { pos, color, radius };
    all.extend([
        lamp(vec3(80., 1.3, 6.), vec3(1.3, 0.95, 0.4), 6.),
        lamp(vec3(85.5, 0.6, 9.), vec3(0.3, 0.8, 0.75), 8.),
        lamp(vec3(80.5, 0.6, -4.), vec3(0.3, 0.8, 0.75), 9.),
        lamp(vec3(86.2, 2.2, -1.), vec3(1.2, 0.62, 0.3), 4.5),
        lamp(vec3(86.2, 2.2, -5.2), vec3(1.2, 0.62, 0.3), 4.5),
        lamp(vec3(86.2, 2.2, -9.4), vec3(1.2, 0.62, 0.3), 4.5),
        lamp(vec3(85.9, 0., -18.), vec3(0.3, 0.8, 0.75), 7.),
        lamp(vec3(85., 8., -27.), vec3(1., 0.85, 0.6), 8.),
    ]);
}
pub(super) fn air(_s: &Water, _frame: &mut Frame, _f: &Keys) {}
