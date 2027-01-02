//! The meadow over the cave: walls and a gate that have given in to flowers, a stream from a spring in the south, the old well, a pergola,
//! a glasshouse without a gardener, the seed house, and the pool under the cliff.
use super::{wood::*, *};
use crate::world::level::wares::Ware;
use terrain::{Lawn, Reed, Thicket, Tuft, fbm, hash, noise, smooth};

/// Course of the stream: middle, height of the water and half its width.
const STREAM: [(f32, f32, f32, f32); 24] = [
    (47.4, 92.3, 20.5, 1.3),
    (47.5, 91.3, 20.3, 0.8),
    (47.6, 90.6, 18.9, 0.8),
    (47.9, 89.4, 17.4, 0.95),
    (48.4, 88.2, 16.5, 1.3),
    (49.2, 86.2, 16.38, 1.4),
    (50.2, 84.6, 15.95, 1.1),
    (51., 83., 15.66, 1.5),
    (51.7, 77.6, 15.62, 1.7),
    (51., 72.4, 15.55, 1.4),
    (50.2, 70.8, 15.14, 1.4),
    (49.8, 65.5, 15.1, 1.5),
    (49.9, 59.4, 15.06, 1.4),
    (50.3, 57.6, 14.95, 1.2),
    (51.1, 55.6, 14.4, 1.1),
    (51.5, 53.7, 13.6, 1.1),
    (52.1, 51.9, 12.8, 1.1),
    (53.2, 50.1, 11.9, 1.1),
    (55., 48.7, 10.9, 1.1),
    (57.2, 47.9, 9.9, 1.1),
    (59.6, 47.6, 8.9, 1.1),
    (62., 47.5, 7.8, 1.1),
    (64.4, 47.4, 6.7, 1.2),
    (67., 47., 5.55, 2.7),
];
pub(super) const POND: Vec3 = vec3(90., 8.45, 56.);

/// Patches of tall grass: middle and radius.
const TALL: [(f32, f32, f32); 7] = [(61.2, 75.8, 2.8), (56.4, 85.6, 2.9), (63.4, 59.4, 3.), (55.4, 57.6, 2.7), (44., 71.4, 2.6), (55.2, 80.2, 1.9), (76.5, 88.2, 2.6)];
/// Ways that stay short: points and half their width.
const PATHS: [(&[Vec2], f32); 4] = [
    (&[vec2(44., 62.), vec2(48.5, 64.6), vec2(53., 65.6)], 1.3),
    (&[vec2(52.6, 66.), vec2(54.3, 71.6), vec2(57.1, 76.4), vec2(60.5, 81.2), vec2(63.4, 83.)], 1.1),
    (&[vec2(61., 66.5), vec2(66., 62.), vec2(74., 57.5), vec2(79., 52.5), vec2(84., 49.5)], 1.1),
    (&[vec2(42.5, 64.), vec2(40.4, 69.), vec2(40.6, 74.)], 0.9),
];
fn on(x: f32, z: f32) -> Vec3 { land::on_ground(x, z) }
fn way(p: Vec2) -> f32 {
    PATHS.iter().flat_map(|(w, half)| w.windows(2).map(move |s| {
        let t = ((p - s[0]).dot(s[1] - s[0]) / (s[1] - s[0]).length_squared()).clamp(0., 1.);
        p.distance(s[0].lerp(s[1], t)) - half
    })).fold(f32::MAX, f32::min)
}
fn brook(p: Vec2) -> f32 {
    STREAM.windows(2).map(|s| {
        let (a, c) = (vec2(s[0].0, s[0].1), vec2(s[1].0, s[1].1));
        let t = ((p - a).dot(c - a) / (c - a).length_squared()).clamp(0., 1.);
        p.distance(a.lerp(c, t)) - s[0].3 + (s[0].3 - s[1].3) * t
    }).fold(f32::MAX, f32::min)
}

/// A living sheet of water along a course, white where it falls.
fn stream(b: &mut Builder) {
    let pts: Vec<(Vec3, f32)> = flow(&STREAM.map(|(x, z, y, half)| (vec3(x, y, z), half)), 4);
    let side = |k: usize| {
        let d = pts[(k + 1).min(pts.len() - 1)].0 - pts[k.saturating_sub(1)].0;
        (d.normalize(), Y.cross(d.with_y(0.).normalize()))
    };
    for k in 0..pts.len() - 1 {
        let ((p, r), (q, s)) = (pts[k], pts[k + 1]);
        let ((d, a), (_, c)) = (side(k), side(k + 1));
        let n = -a.cross(d).normalize();
        let n = if n.y < 0. { -n } else { n };
        for i in 0..4 {
            let u = [i as f32 / 2. - 1., (i + 1) as f32 / 2. - 1.];
            let corner = [q + c * u[0] * s * 1.25, q + c * u[1] * s * 1.25, p + a * u[1] * r * 1.25, p + a * u[0] * r * 1.25];
            let deep = corner.map(|v| [(v.y - land::ground(v.x, v.z)).clamp(0.03, 0.5), 0.]);
            b.buf(Mat::Water, p).quad(corner, n, deep, [1.; 4]);
        }
        let fall = (p.y - q.y) / p.distance(q);
        if fall > 0.16 {
            // White water: a thin veil over the steep parts.
            let g = b.buf(Mat::Fall, p);
            let white = ((fall - 0.16) * 2.6).min(0.8);
            let base = g.verts.len() as u32;
            for (v, a, r, t) in [(p, a, r, 0.), (q, c, s, 1.)] {
                for i in 0..=4 {
                    let u = i as f32 / 2. - 1.;
                    g.vert(v + a * u * r * 0.9 + n * 0.035, n, [u * r, (k as f32 + t) * 0.06], Vec3::ONE, white * (1. - u.powi(4)));
                }
            }
            for i in 0..4 {
                let i = base + i;
                g.idx.extend([i, i + 5, i + 1, i + 1, i + 5, i + 6]);
            }
        }
    }
    // Stones and plants along its banks.
    for k in (0..pts.len()).step_by(2) {
        let ((p, r), (_, a)) = (pts[k], side(k));
        for s in [-1., 1.] {
            let h = |i: i32| hash(k as i32, 801 + s as i32, i);
            let at = p + a * s * (r + 0.35 + 0.5 * h(1));
            let at = on(at.x, at.z);
            if way(vec2(at.x, at.z)) < 0.5 {
                continue;
            }
            match (h(2) * 9.) as i32 {
                0 | 1 => terrain::irises(b, at, 0.75 + 0.3 * h(3), (k * 2) as u32 + 810),
                2 | 3 => terrain::fern(b, at, 0.6 + 0.4 * h(3), (k * 2) as u32 + 860),
                4 => terrain::broad_herb(b, at, 0.55 + 0.35 * h(3), (k * 2) as u32 + 910),
                5 | 6 => {
                    let size = vec3(0.45 + 0.4 * h(3), 0.3 + 0.25 * h(4), 0.4 + 0.4 * h(5));
                    terrain::rock(b, at + Y * 0.06, size, (k as i32) * 3 + 5);
                }
                _ => {}
            }
        }
    }
    // Stepping stones on the way from the gate, worn hollow in the middle.
    for (k, (x, z, y)) in [(48.55, 64.6, 15.62), (49.7, 65.05, 15.62), (50.8, 64.85, 15.66), (51.85, 65.1, 15.97)].into_iter().enumerate() {
        let k = k as i32;
        let (rx, rz) = (0.5 + 0.08 * roll(81, k, 1), 0.44 + 0.08 * roll(81, k, 2));
        let mut g = Buf::default();
        let ring = |r: f32, y: f32| move |i: usize| {
            let a = i as f32 / 14. * TAU;
            let w = 1. + 0.07 * (a * 3. + k as f32 * 2.).sin();
            vec3(x + a.sin() * rx * r * w, y, z + a.cos() * rz * r * w)
        };
        g.tint = Vec3::ONE;
        let mut rows = vec![];
        for (r, dy, c) in [(1.12, -1., 0.45), (1.1, -0.2, 0.62), (1., -0.03, 0.9), (0.9, 0., 1.), (0.3, 0., 1.05)] {
            let f = ring(r, y + dy);
            rows.push((0..=14).map(|i| {
                let p = f(i % 14);
                let out = (p - vec3(x, p.y, z)).normalize_or(Y);
                let n = if dy >= 0. { Y } else if dy > -0.1 { (out + Y).normalize() } else { out };
                g.vert(p, n, [0.; 2], vec3(0.84, 0.8, 0.7).lerp(GREEN, if dy < -0.1 { 0.5 } else { 0.1 }) * c, 0.)
            }).collect::<Vec<_>>());
        }
        for w in rows.windows(2) {
            for i in 0..14 {
                g.idx.extend([w[0][i], w[1][i], w[1][i + 1], w[0][i], w[1][i + 1], w[0][i + 1]]);
            }
        }
        let c = g.vert(vec3(x, y, z), Y, [0.; 2], vec3(0.84, 0.8, 0.7), 0.);
        for i in 0..14 {
            g.idx.extend([c, rows[4][i], rows[4][i + 1]]);
        }
        face_out(&mut g);
        solid(b, &g, vec3(x, y, z), Surface::Stone);
        b.footprints.push(Footprint { center: vec2(x, z), half: vec2(rx, rz), yaw: 0., y });
    }
}

fn pond(b: &mut Builder) {
    let (c, y) = (POND, POND.y);
    for (hx, hz) in [(7.9, 5.), (5., 7.9)] {
        b.level.pools.push(Aabb::new(vec3(c.x - hx, 3., c.z - hz), vec3(c.x + hx, y, c.z + hz)));
    }
    const S: f32 = 1.5;
    for (i, j) in (-7..8).flat_map(|j| (-6..6).map(move |i| (i, j))) {
        let q = [(0, 1), (1, 1), (1, 0), (0, 0)].map(|(a, k)| vec3(c.x + (j + a) as f32 * S, y, c.z + (i + k) as f32 * S));
        let d = q.map(|p| y - land::ground(p.x, p.z));
        if d.iter().any(|d| *d > -0.25) && (q[0] - c).length() < 11.5 {
            b.buf(Mat::Water, q[0]).quad(q, Y, d.map(|d| [d.max(0.03), 0.]), [1.; 4]);
        }
    }
    // It is fed by a fall from a cleft in the cliff.
    let (lip, face) = land::wall_at(1.045, 31.);
    let out = face.with_y(0.).normalize();
    let top = lip + out * 0.3;
    terrain::waterfall(b, top, out, 3.2, top.y - y, 6.5);
    let cross = Y.cross(out);
    for (k, s) in [-1.9, 1.8].into_iter().enumerate() {
        terrain::rock(b, top + cross * s - Y * 0.3 - out * 0.4, vec3(0.95, 1.1, 1.3), 820 + k as i32);
    }
    terrain::curtain(b, lip + cross * 6. + Y * 3., lip + cross * 2.4 + Y * 2., out, 7., true, 823);
    terrain::curtain(b, lip - cross * 2.4 + Y * 1.4, lip - cross * 7. + Y * 2., out, 9., false, 824);
    for k in 0..26 {
        let h = |s: i32| hash(k, 830, s);
        let a = h(1) * TAU;
        let p = vec2(c.x, c.z) + vec2(a.sin(), a.cos()) * (7.4 + 1.5 * h(2));
        let at = on(p.x, p.y);
        if at.y > 9.6 {
            continue;
        }
        match k % 5 {
            0 | 1 => terrain::irises(b, at, 0.9 + 0.3 * h(3), 840 + k as u32),
            2 => terrain::broad_herb(b, at, 0.8 + 0.3 * h(3), 870 + k as u32),
            3 => terrain::fern(b, at, 0.9, 900 + k as u32),
            _ => terrain::rock(b, at + Y * 0.12, vec3(0.7 + 0.6 * h(4), 0.5 + 0.3 * h(5), 0.7 + 0.4 * h(6)), 930 + k),
        }
    }
    // Lilies.
    for k in 0..34 {
        let h = |s: i32| hash(k, 835, s);
        let a = -2.6 + 2.2 * h(1);
        let r = 4.4 + 2.5 * h(2);
        let p = vec3(c.x + a.sin() * r, y + 0.015 + 0.01 * h(5), c.z + a.cos() * r);
        let size = 0.2 + 0.2 * h(3);
        let g = b.buf(PAINTED, p);
        let mid = g.vert(p, Y, [0.; 2], vec3(0.5, 0.66, 0.3), 0.);
        let rim: Vec<u32> = (0..=11).map(|i| {
            let a = h(4) * TAU + 0.25 + i as f32 / 11. * (TAU - 0.5);
            g.vert(p + yaw_dir(a) * size, Y, [0.; 2], vec3(0.3, 0.5, 0.22).lerp(vec3(0.46, 0.55, 0.25), h(6)), 0.)
        }).collect();
        rim.windows(2).for_each(|w| g.idx.extend([mid, w[0], w[1]]));
        if k % 4 == 0 {
            g.tint = vec3(1., 0.86, 0.9);
            for i in 0..7 {
                let d = yaw_dir(i as f32 * 0.9);
                g.tube(&[p + Y * 0.02 + d * 0.03, p + d * 0.13 + Y * 0.13], 0.035, 0.008, 5);
            }
            g.tint = Vec3::ONE;
        }
    }
}

/// Old walls with a gate, through which the ceiba is first seen.
fn walls(b: &mut Builder) {
    let y = 15.9;
    let old = |seed: i32, lost: f32| kit::Wall { thick: 0.62, top: kit::Top::Broken(lost), rough: 0.7, moss: 0.8, seed, ..Default::default() };
    kit::wall(b, vec2(46.4, 54.6), vec2(46.9, 62.1), y, y + 2.2, &old(3, 1.1));
    kit::wall(b, vec2(46.9, 67.2), vec2(46.8, 72.8), y, y + 2.3, &old(4, 1.3));
    kit::arch(b, vec2(46.85, 61.8), vec2(46.9, 67.5), y, y + 4.7, 3.5, 3.5, kit::Head::Arch, 8);
    terrain::curtain(b, vec3(46.45, y + 4.72, 67.4), vec3(46.4, y + 4.72, 61.9), Vec3::NEG_X, 1.5, true, 940);
    terrain::curtain(b, vec3(47.3, y + 4.72, 61.9), vec3(47.35, y + 4.72, 67.4), X, 1.3, true, 941);
    kit::ledge_garden(b, vec3(46.3, y + 1.5, 59.), vec3(46.1, y + 1.5, 55.4), Vec3::NEG_X, 1.1, true, 942);
    kit::hem(b, vec3(46.4, y, 61.6), vec3(45.9, y, 55.), Vec3::NEG_X, 0.8, 943);
    kit::hem(b, vec3(47.4, y, 67.6), vec3(47.3, y, 72.6), X, 0.9, 944);
    kit::rubble(b, vec3(46.6, y, 74.6), 1.3, 9);
    for (k, (x, z)) in [(45.5, 60.9), (45.5, 68.3)].into_iter().enumerate() {
        b.breakable(Ware::Plant(k as u8), on(x, z), k as f32 * 2., 1.1);
    }
}

/// The well in the middle: a ring of worn stone between pillars. One lintel is still up.
fn well(b: &mut Builder) {
    let c = vec2(WELLHEAD.x, WELLHEAD.z);
    kit::pave(b, &kit::Plan::ring(c, 2.6, 5.), WELLHEAD.y, &kit::Paving { sign: kit::Motif::Leaf, ..kit::Paving::new(kit::Style::Radial, 0.5, kit::Rim::Kerb, 21) });
    for (k, (a, high, broken)) in [(0.45, 3.6, false), (1.3, 3.6, false), (2.3, 1.7, true), (3.8, 1.1, true), (5.4, 2.4, true)].into_iter().enumerate() {
        let p = WELLHEAD + yaw_dir(a) * 4.4;
        kit::round_pillar(b, p, 0.34, high, broken, 24 + k as i32);
    }
    let (p, q) = (WELLHEAD + yaw_dir(0.45) * 4.4, WELLHEAD + yaw_dir(1.3) * 4.4);
    let d = (q - p).normalize();
    let mut g = Buf { tint: vec3(0.86, 0.82, 0.72), ..Default::default() };
    g.bevel_box(Frame3::yaw((p + q) * 0.5 + Y * 3.83, dir_yaw(d)), vec3(0.34, 0.24, p.distance(q) * 0.5 + 0.55), 0.05);
    solid(b, &g, p, Surface::Stone);
    terrain::curtain(b, p + Y * 4.05 - d * 0.4, q + Y * 4.05 + d * 0.4, d.cross(Y), 1.7, true, 950);
    kit::fallen_pillar(b, on(63.3, 69.4) + Y * 0.02, 0.5, 0.33, 4, 29);
    for (k, a) in [0.9f32, 3.4, 5.].into_iter().enumerate() {
        kit::moss(b, WELLHEAD + yaw_dir(a) * 4., 0.5 + 0.2 * k as f32, 30 + k as i32);
    }
}

/// Posts, beams and laths under wisteria, over the way to the tree.
fn pergola(b: &mut Builder) {
    let line = [vec2(55.5, 74.), vec2(57.1, 76.4), vec2(58.8, 78.8), vec2(60.5, 81.2)];
    let mut g = Buf::default();
    let high = 2.75;
    let rows: Vec<[Vec3; 2]> = line.iter().enumerate().map(|(k, p)| {
        let d = (line[(k + 1).min(3)] - line[k.saturating_sub(1)]).normalize();
        let side = vec2(-d.y, d.x) * 1.5;
        [*p + side, *p - side].map(|q| on(q.x, q.y))
    }).collect();
    let top = rows.iter().flatten().map(|p| p.y).fold(0., f32::max) + high;
    for (k, pair) in rows.iter().enumerate() {
        for (s, p) in pair.iter().enumerate() {
            g.tint = vec3(0.58, 0.45, 0.32) * (0.9 + 0.2 * roll(83, k as i32, s as i32));
            let yaw = dir_yaw(vec3(line[1].x - line[0].x, 0., line[1].y - line[0].y));
            g.bevel_box(Frame3::yaw(*p + Y * ((top - p.y) * 0.5 - 0.15), yaw), vec3(0.11, (top - p.y) * 0.5 + 0.15, 0.11), 0.025);
            g.bevel_box(Frame3::yaw(*p + Y * 0.12, yaw), vec3(0.2, 0.2, 0.2), 0.05);
            b.hull_at(Frame3::yaw(*p + Y * high * 0.5, yaw), vec3(0.12, high * 0.5 + 0.1, 0.12), Surface::Wood);
        }
        let (a, c) = (pair[0].with_y(top), pair[1].with_y(top));
        let d = (c - a).normalize();
        g.tint = vec3(0.54, 0.41, 0.29);
        g.bevel_box(Frame3::yaw((a + c) * 0.5 + Y * 0.19, dir_yaw(d)), vec3(0.07, 0.09, a.distance(c) * 0.5 + 0.45), 0.02);
    }
    for s in 0..2 {
        for w in rows.windows(2) {
            let (a, c) = (w[0][s].with_y(top + 0.02), w[1][s].with_y(top + 0.02));
            let d = (c - a).normalize();
            g.bevel_box(Frame3::yaw((a + c) * 0.5, dir_yaw(d)), vec3(0.08, 0.09, a.distance(c) * 0.5 + 0.12), 0.02);
        }
    }
    b.buf(PAINTED, rows[1][0]).append(&g, Mat4::IDENTITY);
    for (k, w) in rows.windows(2).enumerate() {
        for s in 0..2 {
            let (a, c) = (w[0][s].with_y(top + 0.3), w[1][s].with_y(top + 0.3));
            let out = (w[0][s] - w[0][1 - s]).with_y(0.).normalize();
            let (a, c) = if Y.cross(out).dot(c - a) > 0. { (a, c) } else { (c, a) };
            terrain::curtain(b, a, c, out, 1. + 0.5 * roll(84, k as i32, s as i32), true, 960 + (k * 2 + s) as u32);
        }
        // Leaves lie on the laths.
        let mid = (w[0][0] + w[1][1]) * 0.5;
        for i in 0..3 {
            let p = w[0][0].lerp(w[1][0], (i as f32 + 0.5) / 3.).lerp(w[0][1].lerp(w[1][1], (i as f32 + 0.5) / 3.), 0.5);
            terrain::bush(b, p.with_y(top + 0.18), 0.95, if (i + k) % 2 == 0 { 1.5 } else { 0.2 }, 970 + (k * 3 + i) as u32);
        }
        let _ = mid;
    }
}

/// Ribs and the last panes of a glasshouse, full of what nobody has cut back.
fn glasshouse(b: &mut Builder) {
    let c = vec3(40.2, 16.6, 79.4);
    let yaw = 0.18;
    let f = Frame3::yaw(c, yaw);
    let (half, long, n) = (2.9, 4.6, 6);
    let low = 0.75;
    let plan = |x: f32, z: f32| { let p = f.p(vec3(x, 0., z)); vec2(p.x, p.z) };
    for (k, (a, d)) in [((-half, -long), (-half, long)), ((half, long), (half, -long)), ((-half, long), (half, long)), ((-half, -long), (-1.1, -long)), ((1.1, -long), (half, -long))].into_iter().enumerate() {
        kit::wall(b, plan(a.0, a.1), plan(d.0, d.1), c.y, c.y + low, &kit::Wall { thick: 0.4, plinth: false, rough: 0.5, moss: 0.9, seed: 60 + k as i32, ..Default::default() });
    }
    kit::pave(b, &kit::Plan::rect(vec2(c.x, c.z), vec2(1.0, long - 0.2), yaw), c.y, &kit::Paving::new(kit::Style::Flagstone, 0.7, kit::Rim::Ragged, 66));
    let rib = |t: f32, z: f32| {
        let a = (t - 0.5) * std::f32::consts::PI;
        f.p(vec3(a.sin() * half, low + 0.1 + a.cos().max(0.).powf(0.75) * 2.9, z))
    };
    let mut g = Buf { tint: vec3(0.3, 0.42, 0.37), ..Default::default() };
    for k in 0..n {
        let z = (k as f32 / (n - 1) as f32 * 2. - 1.) * (long - 0.05);
        // One has lost its crown.
        let to = if k == 2 { 9 } else { 16 };
        let pts: Vec<Vec3> = (0..=to).map(|i| rib(i as f32 / 16., z)).collect();
        g.tube(&pts, 0.05, 0.05, 6);
        if k == 2 {
            let pts: Vec<Vec3> = (13..=16).map(|i| rib(i as f32 / 16., z)).collect();
            g.tube(&pts, 0.05, 0.05, 6);
        }
    }
    for t in [0.02, 0.2, 0.36, 0.5, 0.64, 0.8, 0.98] {
        let to = if t > 0.55 && t < 0.9 { 0.25 } else { 1. };
        g.tube(&[rib(t, -long + 0.05), rib(t, (long - 0.05) * to)], 0.035, 0.035, 5);
    }
    b.buf(PAINTED, c).append(&g, Mat4::IDENTITY);
    // The glass is long gone. Wisteria has moved in over the ribs.
    for (k, (z0, z1, t, side)) in [(-4.4, -1.2, 0.3, -1.), (-0.4, 2.9, 0.24, -1.), (1., 4.3, 0.72, 1.), (-4.2, -2.6, 0.8, 1.)].into_iter().enumerate() {
        let out = f.rot * X * side;
        let (a, d) = (rib(t, z0), rib(t, z1));
        let (a, d) = if Y.cross(out).dot(d - a) > 0. { (a, d) } else { (d, a) };
        terrain::curtain(b, a, d, out, 1.2, true, 975 + k as u32);
    }
    for k in 0..26 {
        let h = |s: i32| roll(86, k, s);
        let p = f.p(vec3((1.35 + 1.1 * h(1)) * if k % 2 == 0 { 1. } else { -1. }, -0.05, (h(2) * 2. - 1.) * (long - 0.7)));
        let seed = 980 + k as u32;
        match k % 6 {
            0 => terrain::irises(b, p, 0.9, seed),
            1 | 2 => terrain::broad_herb(b, p, 0.7 + 0.5 * h(3), seed),
            3 => terrain::fern(b, p, 0.9, seed),
            _ => terrain::bush(b, p, 0.5 + 0.35 * h(3), 1.4 + 0.5 * h(4), seed),
        }
    }
    for (k, (x, z)) in [(-0.7, 3.5), (0.5, 3.8), (0.8, -1.2), (-0.8, -2.6)].into_iter().enumerate() {
        b.breakable(Ware::Plant(k as u8 + 1), f.p(vec3(x, 0., z)), k as f32, 0.9);
    }
    b.item(Pickup::Medkit, f.p(vec3(0., 0.55, 2.9)));
}

/// Where the seeds were dried: a room under palm leaves that looks out over the valley.
fn seed_house(b: &mut Builder) {
    let at = vec3(38.5, 15., 51.5);
    let built = kit::house(b, &kit::House { roof: kit::Roof::Thatch, paint: kit::Paintwork::GOLD, ..kit::House::new(at, 0.62, vec2(7., 6.), 1, 14) });
    let (door, yaw) = built.doors[0];
    let out = yaw_dir(yaw);
    b.item(Pickup::Gem, built.floors[0] + Y * 0.75);
    for (k, s) in [-1.5, 1.6].into_iter().enumerate() {
        let p = door + Y.cross(out) * s + out * 0.8;
        b.breakable(if k == 0 { Ware::Basket(1) } else { Ware::Amphora(2) }, on(p.x, p.z), s, 1.);
    }
}

/// Tall grass on land, as `terrain::grow_thickets` plants it on islands.
fn tall(b: &mut Builder) {
    const PITCH: f32 = 0.42;
    for (x, z, r) in TALL {
        let c = vec2(x, z);
        let n = (r / PITCH) as i32 + 1;
        let (ci, cj) = ((x / PITCH).round() as i32, (z / PITCH).round() as i32);
        let mut reeds = vec![];
        for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (ci + i, cj + j))) {
            let h = |s: i32| hash(i, j, s + 1400);
            let p = vec2(i as f32 + h(1) * 0.7 - 0.35, j as f32 + h(2) * 0.7 - 0.35) * PITCH;
            let ragged = noise(vec3(p.x, 5., p.y) * 0.9) * 0.4;
            let edge = r - p.distance(c) - ragged;
            let taken = b.level.items.iter().any(|i| vec2(i.pos.x - p.x, i.pos.z - p.y).length() < 1.5);
            if edge < 0. || taken || way(p) < 0.1 || brook(p) < 0.4 || footed(b, p, land::ground(p.x, p.y)) {
                continue;
            }
            let (y, up) = (land::ground(p.x, p.y), land::normal(p.x, p.y));
            let tall = (0.94 + 0.16 * h(7)) * (0.78 + 0.22 * smooth(0., 0.9, edge));
            let xf = rooted(p, y - 0.03, up, h(3) * TAU, 1., tall);
            reeds.push(Reed { xf, tint: Vec3::splat(0.94 + 0.12 * h(5)) * vec3(0.96 + 0.08 * h(6), 1., 1.), kind: (h(4) * terrain::REED_KINDS as f32) as usize % terrain::REED_KINDS });
        }
        let area = b.area;
        b.level.thickets.push((area, Thicket { center: on(x, z), radius: r, reeds }));
    }
}
/// Upright on a slope: sheared, not tilted.
fn rooted(p: Vec2, y: f32, n: Vec3, turn: f32, wide: f32, tall: f32) -> Mat4 {
    let mut xf = Mat4::from_quat(Quat::from_rotation_y(turn)) * Mat4::from_scale(vec3(wide, tall, wide));
    for axis in [&mut xf.x_axis, &mut xf.z_axis] {
        let flat = axis.truncate();
        *axis = (flat - Y * flat.dot(n) / n.y.max(0.3)).extend(0.);
    }
    xf.w_axis = vec3(p.x, y, p.y).extend(1.);
    xf
}
fn footed(b: &Builder, p: Vec2, y: f32) -> bool {
    b.footprints.iter().any(|f| {
        let d = Vec2::from_angle(f.yaw).rotate(p - f.center).abs();
        f.y > y - 0.3 && f.y < y + 3. && d.x < f.half.x + 0.12 && d.y < f.half.y + 0.12
    })
}

/// Flowers in drifts: each kind has its own stretch of the meadow and runs out into the next one.
fn flowers(b: &mut Builder) {
    let mut lawns: std::collections::BTreeMap<(i32, i32), Lawn> = Default::default();
    for (i, j) in (0..74).flat_map(|j| (0..92).map(move |i| (i, j))) {
        let h = |s: i32| hash(i, j, s + 1500);
        let p = vec2(40., 46.5) + (vec2(i as f32, j as f32) + vec2(h(1), h(2)) * 0.9) * 0.66;
        // Long waves across the slope, as the wind has sown them.
        let q = vec2(p.x * 0.8 + p.y * 0.6, p.y * 0.8 - p.x * 0.6);
        let wave = fbm(vec3(q.x * 0.055, 21., q.y * 0.15));
        let full = smooth(0.0, 0.3, wave);
        if h(3) > full * 0.72 || land::inside(p) < 3. {
            continue;
        }
        let (y, n) = (land::ground(p.x, p.y), land::normal(p.x, p.y));
        let (cover, k) = land::cover(p);
        if n.y < 0.8 || y < 5.5 || way(p) < 0.15 || brook(p) < 0.5 || cover != Grass && k > 0.25 || p.distance(vec2(POND.x, POND.z)) < 8.4 || footed(b, p, y) {
            continue;
        }
        if TALL.iter().any(|(x, z, r)| p.distance(vec2(*x, *z)) < r - 0.3) {
            continue;
        }
        let band = fbm(vec3(q.x * 0.05 + 9., 33., q.y * 0.09)) * 4.6 + 6.;
        let kind = (if h(4) < 0.8 { band } else { band + 1. + h(5) * 2. }) as usize % terrain::FLOWER_KINDS;
        let size = 0.8 + 0.45 * h(6) * (0.5 + 0.5 * full);
        let lawn = lawns.entry(((p.x / 12.).floor() as i32, (p.y / 12.).floor() as i32)).or_default();
        lawn.tufts.push(Tuft { xf: rooted(p, y - 0.01, n, h(7) * TAU, 1., size), color: Vec3::ONE, kind: terrain::GRASS_KINDS + kind });
    }
    let area = b.area;
    b.level.lawns.extend(lawns.into_values().map(|mut l| {
        l.center = l.tufts.iter().map(|t| t.xf.w_axis.truncate()).sum::<Vec3>() / l.tufts.len() as f32;
        (area, l)
    }));
}

fn trees(b: &mut Builder) {
    for (k, (x, z, h, r, hue)) in [
        (44.2, 55.6, 6.4, 3.6, 1.62), (44.4, 77.2, 5.6, 3.2, 0.2), (57.4, 92., 7.2, 4., 1.5), (67.6, 56.4, 6.2, 3.5, 1.75), (45., 86.4, 7.6, 4.2, 0.05),
        (84.4, 65.8, 6.8, 3.8, 1.45), (64.6, 90.6, 6., 3.4, 0.3), (82.4, 48., 5.8, 3.2, 0.2), (98.4, 49.6, 7.4, 4., 0.1), (60.6, 54.4, 5.4, 3., 0.15),
    ].into_iter().enumerate() {
        terrain::tree(b, on(x, z) - Y * 0.12, h, r, hue, 1100 + k as u32);
    }
    for k in 0..44 {
        let h = |s: i32| hash(k, 1200, s);
        let p = vec2(42. + 42. * h(1), 52. + 40. * h(2));
        let at = on(p.x, p.y);
        if way(p) < 1. || brook(p) < 0.8 || land::normal(p.x, p.y).y < 0.8 || p.distance(vec2(72., 72.)) < 7. || p.distance(vec2(WELLHEAD.x, WELLHEAD.z)) < 6.6 || footed(b, p, at.y) || TALL.iter().any(|(x, z, r)| p.distance(vec2(*x, *z)) < r + 0.6) {
            continue;
        }
        match k % 5 {
            0 => terrain::bush(b, at - Y * 0.08, 0.7 + 0.5 * h(3), 1.4 + 0.5 * h(4), 1210 + k as u32),
            1 | 2 => terrain::fern(b, at, 0.7 + 0.5 * h(3), 1210 + k as u32),
            3 => terrain::broad_herb(b, at, 0.6 + 0.5 * h(3), 1210 + k as u32),
            _ => terrain::irises(b, at, 0.8 + 0.3 * h(3), 1210 + k as u32),
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    walls(b);
    b.tally("walls");
    well(b);
    b.tally("well");
    stream(b);
    b.tally("stream");
    pond(b);
    b.tally("pond");
    pergola(b);
    b.tally("pergola");
    glasshouse(b);
    b.tally("glasshouse");
    seed_house(b);
    b.tally("seed_house");
    trees(b);
    b.tally("trees");
    tall(b);
    b.tally("tall");
    flowers(b);
    b.tally("flowers");
}
