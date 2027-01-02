//! The cave below the meadow: a round hall with a deep pool under the old well, three galleries, each higher than the last one, and a
//! clay dam at the end of each. With every dam that breaks the water climbs to the sill of the next gallery.
use super::{wood::*, *};
use std::sync::LazyLock;
use crate::world::level::wares::Ware;
use terrain::{noise, smooth};

/// Height of the water after none, one, two and three dams.
const LEVELS: [f32; 4] = [3., 6.2, 9.2, 11.7];
pub(super) const LOW: f32 = LEVELS[0];
pub(super) const FULL: f32 = LEVELS[3];
/// Where the broken basket comes to rest.
pub(super) const BASKET: Vec3 = vec3(55.6, -3.1, 66.4);
/// Floor of the hall and of the three galleries.
const FLOORS: [f32; 3] = [3.8, 8.1, 10.9];
const HALL: Vec2 = vec2(58.5, 71.);
const ROOM: Vec2 = vec2(11.5, 12.5);
const ROOF: f32 = 13.2;
const POOL: Vec2 = vec2(58.5, 69.5);
const BASIN: Vec2 = vec2(8.6, 8.2);
const BED: f32 = -4.;
/// Galleries as lines in plan. Each ends at its dam; behind it goes the channel of the spring.
const WAYS: [[Vec2; 4]; 3] = [
    [vec2(48.5, 71.5), vec2(43.4, 71.), vec2(39.6, 66.6), vec2(38.6, 62.6)],
    [vec2(68.6, 72.6), vec2(73.4, 73.), vec2(77.4, 76.4), vec2(78.6, 80.6)],
    [vec2(57., 82.), vec2(56.5, 87.), vec2(59.4, 90.6), vec2(64., 91.6)],
];
/// Hollow of the great stalactite: the sun hangs in it, and the only way in is from below.
const BELL: Vec2 = vec2(60.3, 74.2);

fn flat(p: Vec3) -> Vec2 { vec2(p.x, p.z) }
fn up(p: Vec2, y: f32) -> Vec3 { vec3(p.x, y, p.y) }
fn capsule(p: Vec3, a: Vec3, c: Vec3, r: f32) -> f32 {
    let t = ((p - a).dot(c - a) / (c - a).length_squared()).clamp(0., 1.);
    p.distance(a.lerp(c, t)) - r
}
/// How many dams are gone. Each can only be reached on the water of the one before.
pub(super) fn goal(f: &Keys) -> f32 {
    LEVELS[CLAYS.iter().filter(|k| f.contains(k)).count()]
}
/// Middle of the threshold of a dam, and the way out of it into its gallery.
pub(super) fn dam(k: usize) -> (Vec3, Vec3) {
    let w = WAYS[k];
    (up(w[3], FLOORS[k]), up((w[2] - w[3]).normalize(), 0.))
}
/// The larger of two distances, rounded where they meet.
fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0., 1.);
    b + (a - b) * h + k * h * (1. - h)
}
/// Floor of the hall: a bank all around, a beach in the west and the deep pool in the middle.
fn bottom(p: Vec2) -> f32 {
    let q = (p - POOL) / BASIN;
    let m = 8.4 * (1. - q.length());
    let deep = (FLOORS[0] - BED) * smooth(0., 4.6, m);
    let shore = (0.46 * m).clamp(0., 7.8);
    let west = smooth(0.45, 0.9, -q.x / q.length().max(0.01));
    FLOORS[0] - (deep + (shore - deep) * west)
}
/// Negative in the open, positive in the rock.
fn rock(p: Vec3) -> f32 {
    let rough = noise(p * 0.31) * 0.42 + noise(p * 0.83 + Vec3::splat(7.)) * 0.16;
    let q = (flat(p) - HALL) / ROOM;
    let side = (q.length() - 1.) * ROOM.x + 2.2 + rough;
    // Stalactites: the ceiling comes down in points.
    let drip = smooth(0.35, 0.8, noise(vec3(p.x * 0.75, 3., p.z * 0.75))) * 1.5;
    let top = p.y - ROOF + 2.2 + rough * 0.6 + drip;
    let hall = side.max(top).min(0.) + vec2(side.max(0.), top.max(0.)).length() - 2.2;
    let hall = join(hall, bottom(flat(p)) + rough * 0.25 * smooth(3.4, 2., p.y) - p.y, 0.9);
    // The great stalactite reaches down to the bed.
    let d = flat(p).distance(BELL);
    let thick = 2.75 + 0.5 * smooth(8., 13., p.y) + 0.5 * smooth(1., -3.5, p.y) + rough * 0.7;
    let mut v = join(hall, thick - d, 0.8);
    let b = |y: f32| up(BELL, y);
    v = v.min(capsule(p, b(-1.1), b(12.2), 1.5) + rough * 0.3);
    v = v.min(capsule(p, b(-1.3), vec3(BELL.x - 0.6, -1.3, BELL.y - 4.6), 1.15));
    for to in WINDOWS {
        v = v.min(capsule(p, b(9.2), up(BELL + to * 4., 9.2), 0.95));
    }
    for (k, w) in WAYS.iter().enumerate() {
        let y = FLOORS[k] + 1.15;
        let tube = w.windows(2).map(|s| capsule(p, up(s[0], y), up(s[1], y), 2.25)).fold(f32::MAX, f32::min) + rough * 0.8;
        v = v.min(join(tube, FLOORS[k] - p.y, 0.7));
        let (at, out) = dam(k);
        v = v.min(capsule(p, at + Y * 1.1, at - out * 4. + Y * 1.3, 1.25) + rough * 0.3);
    }
    // The shaft up to the meadow, which is lined with stone.
    let (top, low) = (WELLHEAD + Y * 3., WELLHEAD.with_y(12.));
    v.min((flat(p).distance(flat(WELLHEAD)) - 2.85).max(p.y - top.y).max(low.y - p.y))
}
const WINDOWS: [Vec2; 2] = [vec2(0.94, -0.34), vec2(-0.9, -0.44)];

pub(super) fn dark(p: Vec3) -> f32 {
    if !(33. ..86.).contains(&p.x) || !(55. ..98.).contains(&p.z) || !(-8. ..17.).contains(&p.y) {
        return 0.;
    }
    smooth(1.3, 0.3, rock(p)) * smooth(16.6, 12.4, p.y)
}
/// Whether anything of the cave can be seen: from inside, or down the well.
pub(crate) fn seen(eye: Vec3) -> bool {
    dark(eye) > 0. || eye.y > WELLHEAD.y - 4. && flat(eye).distance(flat(WELLHEAD)) < 3. + 1.5 * (eye.y - WELLHEAD.y).max(0.)
}

fn paint(p: Vec3, n: Vec3) -> Vec3 {
    let bed = (p.y * 1.3 + noise(p * 0.2) * 3.).sin() * 0.5 + 0.5;
    let c = vec3(0.6, 0.56, 0.5).lerp(vec3(0.78, 0.72, 0.6), bed * 0.6 + 0.3 * noise(p * 0.7));
    let run = smooth(0.2, 0.7, noise(vec3(p.x * 0.9, p.y * 0.1, p.z * 0.9)));
    let c = c.lerp(vec3(0.42, 0.46, 0.42), run * 0.6);
    // Silt on the floors, green where the light of the well falls.
    let c = c.lerp(vec3(0.5, 0.42, 0.31), smooth(0.6, 0.95, n.y) * 0.75);
    let lit = smooth(9., 3., flat(p).distance(vec2(54., 69.))) * smooth(0.1, 0.7, n.y + noise(p * 0.8) * 0.5);
    c.lerp(vec3(0.34, 0.47, 0.22), lit * 0.7)
}
/// The walls of the cave, as one closed skin: what is drawn is what is solid.
fn skin(b: &mut Builder) {
    const S: f32 = 0.7;
    let lo = vec3(33.9, -6.5, 54.9);
    let n = [73usize, 32, 59];
    let id = |i: usize, j: usize, k: usize| (k * n[1] + j) * n[0] + i;
    let at = |i: usize, j: usize, k: usize| lo + vec3(i as f32, j as f32, k as f32) * S;
    let mut v = vec![0f32; n[0] * n[1] * n[2]];
    for (i, j, k) in cells(n) {
        v[id(i, j, k)] = rock(at(i, j, k));
    }
    let mut verts = std::collections::HashMap::new();
    let mut ids = std::collections::HashMap::new();
    let mut g = Buf { uv_scale: 6., ..Default::default() };
    for (i, j, k) in cells(n.map(|n| n - 1)) {
        let corner = |c: usize| (i + (c & 1), j + (c >> 1 & 1), k + (c >> 2));
        let value = |c: usize| { let (i, j, k) = corner(c); v[id(i, j, k)] };
        let (mut sum, mut count) = (Vec3::ZERO, 0.);
        for (a, c) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
            let (x, y) = (value(a), value(c));
            if (x < 0.) != (y < 0.) {
                let ((ai, aj, ak), (ci, cj, ck)) = (corner(a), corner(c));
                sum += at(ai, aj, ak).lerp(at(ci, cj, ck), x / (x - y));
                count += 1.;
            }
        }
        if count > 0. {
            let p = sum / count;
            const E: f32 = 0.3;
            let d = |e: Vec3| rock(p - e * E) - rock(p + e * E);
            let n = vec3(d(X), d(Y), d(Z)).normalize_or(Y);
verts.insert((i, j, k), (p, n));
        }
    }
    for (i, j, k) in cells(n.map(|n| n - 1)) {
        for (e, q) in [((1, 0, 0), [(0, 0, 0), (0, 1, 0), (0, 1, 1), (0, 0, 1)]), ((0, 1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]), ((0, 0, 1), [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)])] {
            if (v[id(i, j, k)] < 0.) == (v[id(i + e.0, j + e.1, k + e.2)] < 0.) {
                continue;
            }
            let c = q.map(|d| i.checked_sub(d.0).zip(j.checked_sub(d.1)).zip(k.checked_sub(d.2)).and_then(|((i, j), k)| verts.get(&(i, j, k)).map(|v| ((i, j, k), *v))));
            if let [Some(a), Some(b), Some(c), Some(d)] = c {
                // Every patch takes its stone from one side, or it would smear where the wall turns.
                let n = (a.1.1 + b.1.1 + c.1.1 + d.1.1).abs();
                let axis = if n.y > n.x.max(n.z) { 1 } else if n.x > n.z { 0 } else { 2 };
                let ids = [a, b, c, d].map(|(id, (p, n))| {
                    *ids.entry((id, axis)).or_insert_with(|| {
                        let uv = match axis { 0 => vec2(p.z, -p.y), 1 => vec2(p.x, p.z), _ => vec2(p.x, -p.y) } / 6.;
                        g.vert(p, n, uv.into(), paint(p, n), 0.)
                    })
                });
                g.idx.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
            }
        }
    }
    face_out(&mut g);
    let col = b.mesh_hull(&g, Surface::Stone);
    b.level.slopes.push(col);
    terrain::split_into_cells(b, Mat::Rock, &g);
}
fn cells(n: [usize; 3]) -> impl Iterator<Item = (usize, usize, usize)> {
    (0..n[2]).flat_map(move |k| (0..n[1]).flat_map(move |j| (0..n[0]).map(move |i| (i, j, k))))
}

#[derive(Default)]
pub(super) struct Works {
    /// Places in `Level::pools` that rise together.
    pub pools: Vec<usize>,
    water: Piece,
    clay: [Piece; 3],
    clods: Vec<Piece>,
    jets: [usize; 3],
    beam: Piece,
    bat: [Piece; 3],
}

/// Dressed stones under the mouth of a gallery, from the floor of the hall up to a sill whose edge holds her hands.
fn sill(b: &mut Builder, at: Vec3, out: Vec3, half: f32) {
    let mut g = Buf::default();
    let side = Y.cross(out);
    let low = FLOORS[0] - 0.5;
    let rows = ((at.y - low - 0.34) / 0.56).round() as i32;
    let high = (at.y - low - 0.34) / rows as f32;
    for r in 0..=rows {
        // The sill is one course of wide slabs, which stand out a little.
        let top = r == rows;
        let n = if top { 3 } else { 4 + r % 2 };
        let (y, h) = if top { (at.y - 0.17, 0.17) } else { (low + (r as f32 + 0.5) * high, high * 0.5) };
        for k in 0..n {
            let w = half / n as f32;
            let p = at + side * (w * (2 * k + 1) as f32 - half);
            let worn = roll(61, k + r * 7, at.y as i32);
            g.tint = vec3(0.8, 0.76, 0.66) * (0.84 + 0.2 * worn);
            g.tint = g.tint.lerp(GREEN, smooth(5.5, 3.5, y) * 0.35);
            g.bevel_box(Frame3::yaw((p - out * (if top { 0. } else { 0.06 + 0.05 * worn })).with_y(y), dir_yaw(out)), vec3(w - 0.008, h - 0.008, 0.75), if top { 0.03 } else { 0.045 });
        }
    }
    b.buf(PAINTED, at).append(&g, Mat4::IDENTITY);
    b.hull_at(Frame3::yaw(at.with_y((at.y + low) * 0.5), dir_yaw(out)), vec3(half, (at.y - low) * 0.5, 0.75), Surface::Stone);
}

pub(super) fn build(b: &mut Builder) -> Works {
    let was = std::mem::replace(&mut b.area, Area::Hollow);
    skin(b);
    // The well: dressed stone down to the rock, and a worn kerb in the meadow.
    let w = flat(WELLHEAD);
    kit::wall_along(b, &kit::Line::hollow(w, 2.98), 12.6, WELLHEAD.y - 0.06, &kit::Wall { thick: 0.6, top: kit::Top::Plain, plinth: false, rough: 0.6, seed: 31, ..Default::default() });
    // A root as thick as her waist hangs from the kerb to the beach: the ladder of everybody who ever fell in.
    kit::roots(b, &[vec3(53.5, 16.1, 65.2), vec3(54., 14.6, 65.9), vec3(54.02, 11., 66.), vec3(53.95, 7., 66.05), vec3(53.9, 3.4, 66.), vec3(53.6, 1.4, 66.3)], 0.42, 71);
    b.vines(vec3(54.52, 9.2, 66.), X, 0.75, WELLHEAD.y - 9.2, true);
    // Roots of the ceiba that have found a way through the roof.
    for (k, path) in [
        [vec3(67.4, 13.8, 76.), vec3(68.6, 10.6, 76.4), vec3(68.9, 7., 76.2), vec3(68., 3.7, 75.6)],
        [vec3(66.2, 13.7, 63.6), vec3(66.6, 11., 63.), vec3(67.1, 7.5, 63.2), vec3(66., 3.7, 63.6)],
        [vec3(74.6, 11.9, 71.6), vec3(74.9, 10.6, 71.2), vec3(75.2, 9.4, 71.4), vec3(75.4, 8.1, 72.)],
        [vec3(64., 13.9, 80.), vec3(64.8, 11., 81.2), vec3(65., 7.4, 81.2), vec3(64.2, 3.7, 80.6)],
    ].into_iter().enumerate() {
        kit::roots(b, &path, 0.24 + 0.05 * (k % 2) as f32, 80 + k as i32);
    }
    for k in 0..7 {
        let a = k as f32 * 0.9 + 0.5;
        let p = up(HALL + vec2(a.sin() * 7.6, a.cos() * 8.6), 13.3);
        kit::lianas(b, p, p + yaw_dir(a + 1.2) * 1.8, 2.4 + 2. * roll(63, k, 1), 90 + k);
    }
    sill(b, vec3(69.75, FLOORS[1] + 0.03, 72.6), Vec3::NEG_X, 2.);
    sill(b, vec3(56.95, FLOORS[2] + 0.03, 83.1), Vec3::NEG_Z, 2.);
    // Lattices of root over the windows of the great stalactite.
    for (k, to) in WINDOWS.into_iter().enumerate() {
        let (out, side) = (up(to, 0.), up(vec2(-to.y, to.x), 0.));
        let mid = up(BELL + to * 2.5, 9.2);
        for i in 0..7 {
            let t = i as f32 / 3. - 1.;
            let lean = if i % 2 == 0 { 0.25 } else { -0.2 };
            let pts: Vec<(Vec3, f32)> = (0..=4).map(|j| {
                let y = j as f32 * 0.65 - 1.3;
                (mid + side * (t * 0.95 + lean * y) + Y * y + out * 0.1 * (y * 2. + i as f32).sin(), 0.075 + 0.03 * roll(64, i, k as i32))
            }).collect();
            bough(b, &pts, false, -9.);
        }
    }
    // Who built the dams left their hands in the clay and jars of oil before them.
    let mut clay = [Piece::default(); 3];
    for (k, piece) in clay.iter_mut().enumerate() {
        let (at, out) = dam(k);
        let d = Y.cross(out) * 3.1;
        kit::wall(b, flat(at - d), flat(at + d), at.y - 0.02, at.y + 3.7, &kit::Wall {
            thick: 0.8,
            top: kit::Top::Plain,
            plinth: false,
            openings: vec![kit::Opening { along: 3.1, width: 1.8, sill: 0.3, head: 2.45, shape: kit::Head::Arch }],
            rough: 0.5,
            seed: 40 + k as i32,
            ..Default::default()
        });
        let mut m = Model::new();
        let g = buf(&mut m, PAINTED);
        let mut lump = terrain::boulder(Vec3::ZERO, vec3(1.15, 1.3, 0.42), 51 + k as i32);
        for v in &mut lump.verts {
            let p = Vec3::from(v.pos);
            let crack = smooth(0.1, 0.02, noise(p * 2.1 + Vec3::splat(k as f32 * 5.)).abs());
            let c = vec3(0.72, 0.42, 0.26).lerp(vec3(0.84, 0.55, 0.35), noise(p * 1.3) * 0.5 + 0.5) * (1. - 0.45 * crack);
            v.color = crate::world::level::shapes::rgba(c, 0.);
            v.normal = (Vec3::from(v.normal) * vec3(0.4, 0.4, 1.)).normalize_or(Z).into();
        }
        g.append(&lump, Mat4::IDENTITY);
        // Hands in white.
        for h in 0..3 {
            let q = vec3(-0.45 + 0.45 * h as f32, 0.2 + 0.25 * roll(65, h, k as i32), 0.455);
            g.tint = vec3(0.97, 0.93, 0.84);
            for f in 0..5 {
                let a = (f as f32 - 2.) * 0.34 + 0.2 * (roll(66, h, k as i32) - 0.5);
                let tip = vec3(a.sin(), a.cos(), 0.) * if f == 0 { 0.13 } else { 0.19 };
                g.tube(&[q, q + tip], 0.03, 0.022, 5);
            }
            g.tube(&[q - Y * 0.05, q + Y * 0.03], 0.06, 0.05, 7);
        }
        g.tint = vec3(0.45, 0.33, 0.22);
        for s in 0..4 {
            let y = -0.85 + 0.5 * s as f32;
            g.tube(&[vec3(-1.2, y, 0.3), vec3(0., y + 0.12 * (s as f32).sin(), 0.5), vec3(1.2, y + 0.1, 0.3)], 0.045, 0.04, 6);
        }
        *piece = Piece::solid(b, m, Surface::Stone);
        b.level.marks.push(crate::world::marks::Mark { pos: at + Y * 1.35 + out * 0.3, radius: 0.85, how: crate::world::marks::How::Shot, needs: None, sets: CLAYS[k], facing: Vec3::ZERO, hint: None });
        let side = Y.cross(out);
        kit::panel(b, at + side * 1.9 + out * 0.4 + Y * 1.7, dir_yaw(out), vec2(0.5, 0.6), kit::Motif::Spiral, kit::TURQUOISE);
        for (s, n) in [(1.55, 0), (-1.6, 1)] {
            b.breakable(Ware::Amphora(n + k as u8), at + side * s + out * (1.25 + 0.4 * n as f32), s, 0.9);
        }
        // What the spring has washed together in the channel.
        b.gems(at - out * 1.4 + Y * 0.35, at - out * 3. + Y * 0.35, 2, 0.);
    }
    b.item(Pickup::Gem, vec3(58.4, -2.6, 68.));
    b.item(Pickup::Gem, vec3(62.6, -2.4, 67.));
    b.item(Pickup::Gem, vec3(61.4, -1.9, 64.6));
    // The store of the keepers on the south bank.
    for (k, (x, z)) in [(61.4, 81.6), (62.5, 80.8), (53.2, 80.8), (52.2, 79.6)].into_iter().enumerate() {
        b.breakable(if k % 2 == 0 { Ware::Amphora(k as u8) } else { Ware::Jar(k as u8) }, vec3(x, FLOORS[0], z), k as f32, 1.);
    }
    b.item(Pickup::Medkit, vec3(60., FLOORS[0] + 0.55, 81.8));
    b.area = was;

    // The water itself: one sheet wherever it can come to stand.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Water);
    const S: f32 = 1.4;
    for j in 0..30 {
        for i in 0..36 {
            let p = vec2(33.6 + i as f32 * S, 54.2 + j as f32 * S);
            let mid = p + Vec2::splat(S * 0.5);
            if (0..8).all(|k| rock(up(mid, 2.6 + k as f32 * 1.3)) > 1.) {
                continue;
            }
            let c = [vec2(0., S), vec2(S, S), vec2(S, 0.), vec2(0., 0.)].map(|d| up(p + d, 0.));
            g.quad(c, Y, [[3.5, 0.]; 4], [1.; 4]);
        }
    }
    let water = Piece::shown(b, m);
    let pools = [
        (vec3(46., -6., 57.), vec3(71., FULL, 84.4)),
        (vec3(36., 3., 57.), vec3(46., FULL, 75.)),
        (vec3(71., 7.5, 69.), vec3(83., FULL, 86.)),
        (vec3(53., 10.3, 84.4), vec3(70., FULL, 95.)),
    ].map(|(lo, hi)| {
        b.level.pools.push(Aabb::new(lo, hi));
        b.level.pools.len() - 1
    }).to_vec();
    let clods = (0..7).map(|k| {
        let mut m = Model::new();
        let mut g = terrain::boulder(Vec3::ZERO, vec3(0.34, 0.26, 0.22) * (0.8 + 0.5 * roll(67, k, 1)), 60 + k);
        g.verts.iter_mut().for_each(|v| v.color = crate::world::level::shapes::rgba(vec3(0.7, 0.42, 0.27) * (0.85 + 0.2 * noise(Vec3::from(v.pos) * 4.)), 0.));
        buf(&mut m, PAINTED).append(&g, Mat4::IDENTITY);
        Piece::shown(b, m)
    }).collect();
    let jets = [0, 1, 2].map(|k| {
        let mut m = Model::new();
        terrain::fall_sheet(buf(&mut m, Mat::Fall), &jet(k));
        b.model(m)
    });
    // Sunlight down the well, with the slant of the day.
    let mut m = Model::new();
    let (top, foot) = BEAM;
    let way = (foot - top).normalize();
    for k in 0..3 {
        let side = Quat::from_axis_angle(way, k as f32 * 1.047) * way.any_orthonormal_vector();
        buf(&mut m, Mat::Shaft).quad([top - side * 1.5, top + side * 1.5, foot + side * 2.1, foot - side * 2.1], side.cross(way).normalize(), [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    }
    let beam = Piece::shown(b, m);
    let bat = [0.9f32, 0.05, -0.75].map(|lift| {
        let mut m = Model::new();
        let g = buf(&mut m, PAINTED);
        g.tint = vec3(0.16, 0.13, 0.14);
        g.lathe(Frame3 { at: -Z * 0.09, rot: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) }, &[(0., 0.), (0.035, 0.04), (0.04, 0.1), (0.025, 0.16), (0., 0.2)], 6, true);
        for s in [-1., 1.] {
            let p = |x: f32, z: f32, k: f32| vec3(s * x, (lift * k).sin() * x, z);
            let (a, c, d, e, f) = (p(0.02, 0.06, 1.), p(0.17, 0.1, 1.), p(0.36, -0.02, 0.5), p(0.2, -0.1, 0.8), p(0.02, -0.05, 1.));
            for t in [[a, c, e], [a, e, f], [c, d, e]] {
                for n in [Y, -Y] {
                    let ids = t.map(|q| g.vert(q, n, [0.; 2], vec3(0.2, 0.16, 0.17), 0.));
                    g.idx.extend(ids);
                }
            }
        }
        face_out(g);
        Piece::shown(b, m)
    });
    Works { pools, water, clay, clods, jets, beam, bat }
}
const BEAM: (Vec3, Vec3) = (vec3(58.2, 16.9, 64.9), vec3(50.4, 3.2, 71.9));

fn jet(k: usize) -> terrain::Waterfall {
    let (at, out) = dam(k);
    terrain::Waterfall { top: at + Y * 1.15 + out * 0.3, out, width: 1.6, drop: 1.2, reach: 2.6 }
}

pub(super) fn pose(w: &Works, s: &Garden, time: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    put(w.water, Y * s.level, Quat::IDENTITY);
    if s.fall > ceiba::DROP {
        put(w.beam, Vec3::ZERO, Quat::IDENTITY);
    }
    for (k, t) in s.clay.into_iter().enumerate() {
        let (at, out) = dam(k);
        let turn = Quat::from_rotation_y(dir_yaw(out));
        put(w.clay[k], if t == 0. { at + Y * 1.3 } else { vec3(0., -420., 0.) }, turn);
        if t > 0. && t < 3. {
            for (i, clod) in w.clods.iter().enumerate() {
                let h = |s: i32| roll(70 + k as i32, i as i32, s);
                let way = out * (2.4 + 2.6 * h(1)) + Y.cross(out) * (h(2) - 0.5) * 3.;
                let y = 0.5 + 1.7 * h(3) + 2.2 * h(4) * t - 4.9 * t * t;
                let sink = (t - 1.8).max(0.) * 0.5;
                put(*clod, at + way * t.min(0.75) + Y * (y.max(0.15) - sink), Quat::from_axis_angle(vec3(h(5) - 0.5, 0.3, h(6) - 0.5).normalize(), t.min(0.8) * (4. + 5. * h(7))));
            }
        }
    }
    // Bats circle under the roof. When the lid breaks they all go up the well at once.
    for i in 0..16 {
        let h = |s: i32| roll(75, i, s);
        let fled = s.fall - ceiba::DROP - 0.15 * i as f32;
        let a = time * (0.55 + 0.35 * h(1)) * if i % 3 == 0 { -1. } else { 1. } + h(2) * TAU;
        let at = |a: f32| {
            let r = 6. + 2.2 * h(3) + 0.8 * (a * 2.3 + h(4) * 9.).sin();
            up(HALL + vec2(a.sin(), a.cos() * 1.08) * r, (s.level + 2.2).clamp(8.2, 12.2) + 1.2 * h(5) * (a * 3.1).sin().abs() - 0.3)
        };
        let (mut p, mut q) = (at(a), at(a + 0.05 * if i % 3 == 0 { -1. } else { 1. }));
        if fled > 0. && i % 4 != 0 {
            if fled > 6. {
                continue;
            }
            let fly = |t: f32| {
                let away = WELLHEAD + yaw_dir(t * 2.6 + h(6) * TAU) * (1.2 + 1.3 * (t - 1.2).max(0.)) + Y * (-5. + 4.4 * t);
                at(a).lerp(away, smooth(0., 1.1, t))
            };
            (p, q) = (fly(fled), fly(fled + 0.05));
        }
        let beat = (time * (9. + 3. * h(7)) + h(8)).fract();
        let wing = if beat < 0.33 { 0 } else if beat < 0.5 || beat > 0.84 { 1 } else { 2 };
        put(w.bat[wing], p, Quat::from_rotation_y(dir_yaw(q - p)) * Quat::from_rotation_z(0.25 * (a * 3.).sin()));
    }
}
pub(super) fn falls(w: &Works, s: &Garden, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    for k in 0..3 {
        let j = jet(k);
        if s.clay[k] > 0.12 && s.level < j.top.y - 0.1 {
            emit(w.jets[k], Mat4::IDENTITY, j);
        }
    }
}

/// Worms that hang their threads from the roof. The same places every time.
static WORMS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    let mut all = vec![];
    for i in 0..1100 {
        let h = |s: i32| roll(77, i, s);
        let p = vec2(36. + 47. * h(1), 57. + 38. * h(2));
        // In colonies, and none where the day comes in.
        if noise(vec3(p.x, 9., p.y) * 0.3) < 0.02 || p.distance(flat(WELLHEAD)) < 5.5 {
            continue;
        }
        let Some(from) = [4.6, 9., 11.8].into_iter().rev().find(|y| rock(up(p, *y)) < -0.5) else { continue };
        let Some(y) = (0..70).map(|k| from + k as f32 * 0.12).find(|y| rock(up(p, *y)) > -0.06) else { continue };
        if y < 14.6 {
            all.push(up(p, y));
        }
    }
    all
});
pub(super) fn lights(s: &Garden, all: &mut Vec<PointLight>) {
    let t = 1.;
    if s.fall > ceiba::DROP {
        all.push(PointLight { pos: vec3(56., 11.6, 66.8), color: vec3(1.25, 1.02, 0.66) * t, radius: 11. });
        all.push(PointLight { pos: vec3(51.5, 5.4f32.max(s.level + 0.8), 71.), color: vec3(1.3, 1.1, 0.72) * t, radius: 8.5 });
    } else {
        all.push(PointLight { pos: vec3(57., 12.4, 66.), color: vec3(0.34, 0.3, 0.2), radius: 7. });
    }
    for p in [vec3(64.5, 11., 78.5), vec3(66.5, 11., 66.), vec3(52., 11., 79.), vec3(43., 6.4, 69.), vec3(75., 10.6, 74.4), vec3(57., 13.2, 88.)] {
        all.push(PointLight { pos: p, color: vec3(0.1, 0.4, 0.5), radius: 7.5 });
    }
}
pub(super) fn air(s: &Garden, f: &mut Frame) {
    let eye = f.camera.eye;
    if !seen(eye) {
        return;
    }
    let t = f.time;
    let mut dot = |pos: Vec3, size: f32, color: Vec4, stretch: Vec3| f.particles.push(Particle { pos, size, rot: 0., color, sprite: Sprite::Soft, additive: true, stretch });
    for (i, p) in WORMS.iter().enumerate() {
        let d = p.distance(eye);
        if d > 24. {
            continue;
        }
        let h = |s: i32| roll(78, i as i32, s);
        let k = (0.55 + 0.45 * (t * (0.5 + h(1)) + h(2) * TAU).sin()) * smooth(24., 17., d);
        dot(*p - Y * 0.05, 0.05 + 0.03 * h(3), vec4(0.35, 0.95, 1., k), Vec3::ZERO);
        dot(*p - Y * 0.05, 0.26, vec4(0.12, 0.6, 0.8, 0.22 * k), Vec3::ZERO);
        if d < 11. {
            dot(*p, 0.008, vec4(0.4, 0.9, 1., 0.3 * k), -Y * (0.25 + 0.5 * h(4)));
        }
    }
    if s.fall > ceiba::DROP {
        // Motes and drops in the light of the well.
        let (top, foot) = BEAM;
        for i in 0..46 {
            let h = |s: i32| roll(79, i, s);
            let k = (h(1) + t * (0.01 + 0.014 * h(2))).fract();
            let off = vec3((t * 0.21 + h(3) * 9.).sin(), (t * 0.3 + h(4) * 9.).sin() * 0.4, (t * 0.17 + h(5) * 9.).cos()) * 1.4;
            dot(top.lerp(foot, k) + off, 0.03 + 0.03 * h(6), vec4(1., 0.93, 0.7, 0.5), Vec3::ZERO);
        }
        for i in 0..5 {
            let h = |s: i32| roll(76, i, s);
            let life = (t * (0.3 + 0.2 * h(1)) + h(2)).fract() * 1.7;
            let y = 13. - 4.9 * life * life;
            if y > s.level {
                dot(vec3(57. + 2.4 * (h(3) - 0.5) * 2., y, 66. + 2.4 * (h(4) - 0.5) * 2.), 0.012, vec4(0.9, 0.97, 1., 0.8), -Y * 0.12);
            }
        }
    }
}
