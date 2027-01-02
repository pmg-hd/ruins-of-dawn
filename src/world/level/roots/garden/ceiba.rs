//! The great ceiba. Shelf fungi lead up its bark to a knothole, its heart is hollow, and from the upper knothole her way goes on over
//! the boughs to the deck of the keepers in the fork. There hangs the cradle with the basket of seeds.
use super::{wood::*, *};
use std::f32::consts::PI;
use terrain::{noise, smooth};

/// Middle of its foot.
pub(super) const TREE: Vec3 = vec3(72., 17., 72.);
/// Floor of the keepers' deck.
pub(super) const DECK: f32 = 41.2;
const DECK_R: f32 = 6.7;
/// Radius of the trunk above its buttresses, and of the hollow in it.
const R: f32 = 4.7;
const HEART: f32 = 3.2;
/// Floor of the hollow, and the sill of the upper knothole.
pub(super) const CELLAR: f32 = 24.9;
pub(super) const SILL: f32 = 36.8;
/// For her hook, between the two boughs.
pub(super) const RING: Vec3 = vec3(64.755, 44.6, 65.702);
/// Where the trunk ends below the deck, over its foot.
const HIGH: f32 = 24.;

pub(super) const fn deg(a: f32) -> f32 { a * PI / 180. }
/// Knotholes: bearing, lower and upper edge over the foot, half their width at the bark.
const KNOTS: [(f32, f32, f32, f32); 2] = [(deg(-210.), CELLAR - TREE.y, CELLAR - TREE.y + 2.75, 1.0), (deg(-112.), SILL - TREE.y, SILL - TREE.y + 2.75, 1.0)];
/// Buttresses: bearing, reach, height, half their width in radians.
const FINS: [(f32, f32, f32, f32); 8] = [
    (deg(-82.), 6.2, 4.6, 0.1),
    (deg(-30.), 5.2, 5.6, 0.12),
    (deg(8.), 5.8, 7.4, 0.11),
    (deg(50.), 4.6, 6.2, 0.13),
    (deg(92.), 5.6, 8.2, 0.11),
    (deg(138.), 4.9, 6.4, 0.12),
    (deg(-176.), 6.0, 5.2, 0.1),
    (deg(-131.), 5.0, 4.4, 0.12),
];
pub(super) fn on(a: f32, r: f32, y: f32) -> Vec3 {
    (TREE + yaw_dir(a) * r).with_y(y)
}
/// Distance of the bark from the middle at a bearing and a height over the foot.
fn girth(a: f32, h: f32) -> f32 {
    let core = R - 0.5 * smooth(8., HIGH, h) + 0.7 * (1. - (h / 5.).clamp(0., 1.)).powi(2);
    let core = core * (1. + 0.022 * (a * 3. + h * 0.22).sin()) + 0.05 * (a * 19. + (h * 0.5).sin() * 1.5).sin() + 0.12 * noise(vec3(a * 3., h * 0.35, 4.));
    FINS.iter().fold(core, |m, (fa, long, tall, wide)| {
        let d = (a - fa + h * 0.02 + 5. * PI).rem_euclid(TAU) - PI;
        let t = (1. - h / tall).clamp(0., 1.);
        let out = long * (t.powf(2.1) * 0.84 + 0.16 * t);
        let edge = (-(d / wide).powi(2)).exp() * 0.8 + (-(d / (wide * 2.8)).powi(2)).exp() * 0.2;
        m + out * edge
    })
}
fn heart(a: f32, h: f32) -> f32 {
    HEART * (1. + 0.03 * (a * 4. + h * 0.5).sin()) + 0.14 * noise(vec3(a.sin() * 3., h * 0.6, a.cos() * 3.))
}
/// Where a place on the bark lies around a knothole: below 1 inside of it.
fn knot(k: usize, a: f32, h: f32) -> (Vec2, f32) {
    let (ka, lo, hi, half) = KNOTS[k];
    let d = (a - ka + 5. * PI).rem_euclid(TAU) - PI;
    let q = vec2(d / (half / 4.), (h - (lo + hi) * 0.5) / ((hi - lo) * 0.5));
    (q, (q.x.abs().powf(3.4) + q.y.abs().powf(3.4)).powf(1. / 3.4))
}

fn trunk(b: &mut Builder) {
    let mut angles: Vec<f32> = (0..104).map(|k| k as f32 / 104. * TAU).collect();
    for (a, _, _, wide) in FINS {
        angles.extend([-1.7, -1.1, -0.7, -0.35, 0., 0.35, 0.7, 1.1, 1.7].map(|k| (a + k * wide).rem_euclid(TAU)));
    }
    for (a, _, _, half) in KNOTS {
        angles.extend([-1., -0.6, 0., 0.6, 1.].map(|k| (a + k * half / 4.).rem_euclid(TAU)));
    }
    angles.sort_by(f32::total_cmp);
    angles.dedup_by(|a, b| (*a - *b).abs() < 0.016);
    angles.push(angles[0] + TAU);
    let mut hs = vec![-0.9, 0., 0.25, 0.55, 0.9, 1.3, 1.8, 2.3, 2.9, 3.5, 4.2, 4.9, 5.6, 6.4, 7.2];
    let (k1, k2) = (KNOTS[0], KNOTS[1]);
    let span = |(_, lo, hi, _): (f32, f32, f32, f32)| (0..=6).map(move |k| lo + (hi - lo) * k as f32 / 6.);
    hs.extend(span(k1));
    hs.extend([11.4, 12.4, 13.5, 14.6, 15.7, 16.8, 17.9, 18.9]);
    hs.extend(span(k2));
    hs.extend([23.2, HIGH]);
    let m = angles.len();
    // A vertex next to a knothole lies on its edge.
    let snap = |a: f32, h: f32| {
        let mut q = (a, h);
        for (k, (ka, lo, hi, half)) in KNOTS.into_iter().enumerate() {
            let (u, far) = knot(k, a, h);
            if far < 1.001 {
                let u = u / far.max(0.05);
                q = (ka + u.x * half / 4., (lo + hi) * 0.5 + u.y * (hi - lo) * 0.5);
            }
        }
        q
    };
    let open = |i: usize, j: usize| {
        let (a, h) = ((angles[i] + angles[i + 1]) * 0.5, (hs[j] + hs[j + 1]) * 0.5);
        (0..KNOTS.len()).any(|k| knot(k, a, h).1 < 1.)
    };
    let place = |inner: bool, a: f32, h: f32| TREE + yaw_dir(a) * if inner { heart(a, h) } else { girth(a, h.max(0.)) } + Y * h;
    let hollow = hs.iter().position(|h| *h >= k1.1 - 0.01).unwrap() - 1..hs.len() - 1;
    let mut g = Buf::default();
    for inner in [false, true] {
        let rows = if inner { hollow.clone() } else { 0..hs.len() };
        let base = g.verts.len();
        for j in rows.clone() {
            for a in &angles {
                let (a, h) = snap(*a, hs[j]);
                let p = place(inner, a, h);
                let (x, v) = (place(inner, a + 0.012, h) - place(inner, a - 0.012, h), place(inner, a, h + 0.06) - place(inner, a, h - 0.06));
                let n = x.cross(v).normalize_or(yaw_dir(a)) * if inner { -1. } else { 1. };
                let rut = smooth(-0.2, -1., (a * 19. + (h * 0.5).sin() * 1.5).sin());
                let c = if inner {
                    vec3(0.5, 0.36, 0.25).lerp(vec3(0.72, 0.56, 0.4), noise(vec3(a * 9., h * 0.35, 1.)) * 0.5 + 0.5)
                } else {
                    // Darker in the folds between the buttresses, with moss that climbs out of them.
                    let fold = smooth(0., 1.6, girth(a, h.max(0.)) - R);
                    let c = bark(p, TREE.y) * (1. - 0.3 * (1. - fold) * smooth(4.5, 0., h)) * (1. - 0.16 * rut);
                    c.lerp(GREEN * (0.9 + 0.3 * noise(p * 1.9)), smooth(0.05, 0.5, noise(vec3(p.x * 0.6, p.y * 0.2, p.z * 0.6)) + 0.3 - h / 11. + 0.2 * rut) * 0.7)
                };
                g.vert(p, n, [a * 2.2, h * 0.3], c, 0.);
            }
        }
        for j in rows.clone().take(rows.len() - 1) {
            for i in 0..m - 1 {
                if open(i, j) {
                    continue;
                }
                let q = (base + (j - rows.start) * m + i) as u32;
                let m = m as u32;
                g.idx.extend([q, q + 1, q + m + 1, q, q + m + 1, q + m]);
            }
        }
    }
    // The thickness of the wood shows in the knotholes.
    for (i, j) in (0..m - 1).flat_map(|i| (0..hs.len() - 1).map(move |j| (i, j))).filter(|(i, j)| open(*i, *j)) {
        let (i1, j1) = (i + 1, j + 1);
        let around = [((i + m - 2) % (m - 1), j, (i, j), (i, j1)), ((i + 1) % (m - 1), j, (i1, j), (i1, j1)), (i, j.wrapping_sub(1), (i, j), (i1, j)), (i, j1, (i, j1), (i1, j1))];
        for (ni, nj, p, q) in around {
            if nj < hs.len() - 1 && open(ni, nj) {
                continue;
            }
            let c = [p, q].map(|(i, j)| snap(angles[i], hs[j]));
            let k = usize::from(c[0].1 > 15.);
            let (ka, lo, hi, _) = KNOTS[k];
            let mid = on(ka, 4., TREE.y + (lo + hi) * 0.5);
            let v = [place(false, c[0].0, c[0].1), place(false, c[1].0, c[1].1), place(true, c[1].0, c[1].1), place(true, c[0].0, c[0].1)];
            let n = (v[1] - v[0]).cross(v[3] - v[0]).normalize_or(Y);
            let n = if n.dot(mid - (v[0] + v[2]) * 0.5) < 0. { -n } else { n };
            let ids = [0, 1, 2, 3].map(|k| g.vert(v[k], n, [k as f32 * 0.3, 0.], if k < 2 { vec3(0.66, 0.54, 0.4) } else { vec3(0.46, 0.34, 0.24) }, 0.));
            g.idx.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
        }
    }
    // Its top under the deck.
    let lid = g.vert(TREE + Y * HIGH, Y, [0.; 2], vec3(0.6, 0.5, 0.38), 0.);
    let rim: Vec<u32> = angles.iter().map(|a| g.vert(place(false, *a, HIGH), Y, [0.; 2], vec3(0.6, 0.5, 0.38), 0.)).collect();
    for w in rim.windows(2) {
        g.idx.extend([lid, w[0], w[1]]);
    }
    face_out(&mut g);
    living(b, &g, TREE);
    // Blunt thorns, as every young ceiba has them and some old ones keep them.
    let mut g = Buf::default();
    for k in 0..190 {
        let (a, h) = (roll(91, k, 1) * TAU, 1.6 + 17.5 * roll(91, k, 2));
        if girth(a, h) > R + 1.6 || (0..KNOTS.len()).any(|i| knot(i, a, h).1 < 1.5) || (9.4..10.6).contains(&h) {
            continue;
        }
        let (d, r) = (yaw_dir(a), 0.07 + 0.07 * roll(91, k, 3));
        let p = on(a, girth(a, h) - 0.03, TREE.y + h);
        g.tint = bark(p, TREE.y) * 0.86;
        g.lathe(Frame3 { at: p, rot: Quat::from_rotation_arc(Y, (d + Y * 0.25).normalize()) }, &[(r * 1.5, 0.), (r, r * 0.5), (0., r * 2.)], 6, true);
    }
    b.buf(BARK, TREE).append(&g, Mat4::IDENTITY);
    for k in 0..4 {
        b.footprints.push(Footprint { center: vec2(TREE.x, TREE.z), half: vec2(R * 1.25, R * 0.6), yaw: k as f32 * PI / 4., y: TREE.y });
    }
    for (k, (a, long, _, wide)) in FINS.iter().enumerate() {
        let k = k as i32;
        let far = R * 0.9 + long;
        b.footprints.push(Footprint { center: vec2(TREE.x, TREE.z) + vec2(a.sin(), a.cos()) * far * 0.75, half: vec2(0.55, far * 0.3), yaw: *a, y: TREE.y });
        // Each buttress goes on as a root over the ground.
        let bend = (roll(k, 1, 2) - 0.5) * 0.9;
        let mut p = on(*a, girth(*a, 0.) - 1.1, 0.);
        let thick = 0.42 + wide;
        let mut pts = vec![(p.with_y(land::ground(p.x, p.z)) - yaw_dir(*a) * 1.3, 0.1)];
        for i in 0..=9 {
            let t = i as f32 / 9.;
            let r = thick * (1. - 0.72 * t);
            p += yaw_dir(a + bend * t + (roll(k, i, 3) - 0.5) * 0.35) * (3.6 + 3. * roll(k, 4, 4)) / 9.;
            pts.push((p.with_y(land::ground(p.x, p.z) + r * (0.45 - 1.7 * smooth(0.8, 1., t))), r));
        }
        bough(b, &flow(&pts, 2), false, TREE.y);
    }
}

/// Top of a bough from points on it: bearing, distance from the middle, height of the top, radius.
fn walkway(pts: &[(f32, f32, f32, f32)]) -> Vec<(Vec3, f32)> {
    flow(&pts.iter().map(|(a, r, y, thick)| (on(deg(*a), *r, y - thick * CREST), *thick)).collect::<Vec<_>>(), 5)
}
/// Limbs of the crown: bearing, and height and reach of their ends.
const LIMBS: [(f32, f32, f32); 6] = [(-88., 52.4, 13.6), (-34., 50.6, 11.4), (28., 51.8, 12.4), (84., 50.2, 11.6), (170., 52.2, 13.0), (-128., 53.4, 13.8)];

fn climb(b: &mut Builder) {
    // A root as thick as a horse leans on the trunk: the way up begins like a path.
    bough(b, &walkway(&[(-38., 13.6, 15.9, 0.72), (-41., 11.8, 17.2, 0.8), (-45., 9.6, 18.7, 0.84), (-50., 7.6, 20.4, 0.86), (-55., 6.2, 21.1, 0.9), (-60., 4.5, 21.2, 0.9)]), true, TREE.y);
    let shelf = |b: &mut Builder, a: f32, y: f32, half: f32, deep: f32, seed: i32| {
        let a = deg(a);
        bracket(b, on(a, girth(a, y - TREE.y) - 0.15, y), yaw_dir(a), half, deep, seed);
    };
    shelf(b, -56., 21.25, 1.7, 1.7, 1);
    shelf(b, -88., 22.4, 1.35, 1.65, 2);
    shelf(b, -120., 24.9, 1.35, 1.6, 3);
    shelf(b, -195., CELLAR, 1.75, 1.75, 4);
    // Small ones that only grow there.
    for (k, (a, y)) in [(-70., 24.1), (-104., 20.6), (-142., 22.2), (-170., 30.4), (-20., 27.), (30., 25.), (75., 29.), (-60., 33.), (120., 34.)].into_iter().enumerate() {
        shelf(b, a, y, 0.3 + 0.16 * roll(k as i32, 1, 9), 0.34, 20 + k as i32);
    }
    // A band that the keepers cut around the trunk, for hands.
    let mut g = Buf::default();
    let (from, to, y) = (deg(-128.), deg(-189.), 27.2);
    let n = 22;
    let rows = [(0.05, -0.62), (0.3, -0.3), (0.32, -0.02), (0.3, 0.), (-0.35, 0.)];
    for w in rows.windows(2) {
        let base = g.verts.len() as u32;
        for (out, up) in w {
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let a = from + (to - from) * t;
                let end = smooth(0., 0.05, t) * smooth(1., 0.95, t);
                let d = yaw_dir(a);
                let p = on(a, girth(a, y - TREE.y) + if *out > 0. { out * (0.3 + 0.7 * end) } else { *out }, y + up);
                let n = if *up == 0. && w[1].0 < 0. { Y } else if *up < -0.1 { (d - Y * 0.5).normalize() } else { d };
                g.vert(p, n, [t * 4., *up], vec3(0.94, 0.86, 0.7) * (0.92 + 0.1 * noise(p * 3.)), 0.);
            }
        }
        for k in 0..n as u32 {
            let (i, w) = (base + k, n as u32 + 1);
            g.idx.extend([i, i + w, i + w + 1, i, i + w + 1, i + 1]);
        }
    }
    face_out(&mut g);
    living(b, &g, on((from + to) * 0.5, R, y));

    // Inside: the floor of the hollow, two shelves, and the roots of a fig that has climbed down to it.
    let mut g = Buf::default();
    let mid = g.vert(TREE.with_y(CELLAR), Y, [0.; 2], vec3(0.5, 0.4, 0.28), 0.);
    let ring: Vec<u32> = (0..=36).map(|k| {
        let a = k as f32 / 36. * TAU;
        g.vert(on(a, HEART + 0.5, CELLAR), Y, [a, 1.], vec3(0.4, 0.31, 0.22), 0.)
    }).collect();
    for w in ring.windows(2) {
        g.idx.extend([mid, w[0], w[1]]);
    }
    face_out(&mut g);
    living(b, &g, TREE.with_y(CELLAR));
    for (a, y, seed) in [(-20., 27.3, 7), (-104., 29.8, 8)] {
        let a = deg(a);
        bracket(b, on(a, heart(a, y - TREE.y) + 0.12, y), -yaw_dir(a), 1.35, 1.45, seed);
    }
    let a = KNOTS[1].0;
    b.vines(on(a, heart(a, 15.) - 0.1, 33.25), -yaw_dir(a), 0.75, SILL - 33.25, true);
    // Worn thresholds in both knotholes.
    for (k, y) in [CELLAR, SILL].into_iter().enumerate() {
        let a = KNOTS[k].0;
        let mut g = Buf { tint: vec3(0.74, 0.6, 0.43), ..Default::default() };
        g.bevel_box(Frame3::yaw(on(a, 3.85, y - 0.14), a), vec3(0.86, 0.14, 1.02), 0.05);
        solid(b, &g, on(a, 4., y), Surface::Wood);
    }

    // Out on the first bough, over the well, and across to the second one.
    bough(b, &walkway(&[(-112., 4.1, SILL, 1.05), (-112., 6.4, SILL, 1.), (-111., 9.2, 37.1, 0.9), (-112., 11.6, 37.5, 0.78), (-113., 13.4, 37.7, 0.6)]), true, TREE.y);
    bough(b, &walkway(&[(-152., 2.8, 39.5, 1.1), (-152., 5.2, 39.35, 1.), (-153., 7.6, 38.3, 1.), (-152., 10., 37.7, 0.98), (-150., 12.6, 37.5, 0.7)]), true, TREE.y);
    b.grapple_facing(RING, 5.5, RING + Y * 5.6, yaw_dir(deg(-172.)));
    // And the long one over the pool.
    bough(b, &walkway(&[(132., 2.6, 40.2, 1.1), (132., 5., 40.7, 1.05), (132., 6.8, 41.16, 1.), (132., 8.6, 41.3, 0.95), (131., 12., 41.7, 0.84), (132., 15., 41.9, 0.7), (132., 17.2, 41.95, 0.5)]), true, TREE.y);
    // Whoever dares to jump finds some on the way down.
    let (from, way) = (on(deg(132.), 17.4, 42.2), vec3(0.76, 0., -0.65));
    for t in [0.55, 1., 1.4, 1.75] {
        b.item(Pickup::Gem, from + way * 4.9 * t + Y * (1. + 5.5 * t - 8.1 * t * t));
    }
}

fn crown(b: &mut Builder) {
    for (k, (a, y, reach)) in LIMBS.into_iter().enumerate() {
        let k = k as i32;
        let pts = flow(&[(on(deg(a), 2., 38.6), 1.3), (on(deg(a), 2.5, 41.6), 1.15), (on(deg(a + 3.), 4.2, 45.4), 0.92), (on(deg(a - 2.), 8.6, 49.2), 0.64), (on(deg(a + 2.), reach, y), 0.34)], 4);
        bough(b, &pts, false, 0.);
        let end = on(deg(a + 2.), reach, y);
        // Branches off the limb, each with its own cloud of leaves.
        let mut ends = vec![(end, 5.)];
        for s in [-1., 1.] {
            let from = on(deg(a), 7.4, 47.6);
            let to = on(deg(a + s * (24. + 8. * roll(k, 5, 1))), reach * (0.72 + 0.16 * roll(k, 6, 2)), y + 0.6 + 2. * roll(k, 7, s as i32));
            let mut g = Buf::default();
            limb(&mut g, &flow(&[(from, 0.42), (from.lerp(to, 0.5) + Y * 0.9, 0.3), (to, 0.14)], 3), 9, false, &|p| bark(p, 0.));
            b.buf(BARK, from).append(&g, Mat4::IDENTITY);
            ends.push((to, 4.2));
        }
        for (i, (p, r)) in ends.into_iter().enumerate() {
            let seed = (k * 7 + i as i32) as u32 + 300;
            terrain::crown(b.buf(Mat::Leaf, p), p + Y * 1.3, r * (0.9 + 0.25 * roll(k, i as i32, 8)), 0.06 + 0.2 * roll(k, i as i32, 5), seed);
        }
        if k % 2 == 0 {
            let p = on(deg(a + 1.), 9.6, 48.6);
            kit::lianas(b, p, on(deg(a + 1.), reach - 1., y - 0.6), 9., 40 + k);
        }
    }
    for k in 0..4 {
        let p = on(k as f32 * 1.57 + 0.5, 4.6, 56. + roll(k, 2, 2));
        terrain::crown(b.buf(Mat::Leaf, p), p, 5.2, 0.05, 340 + k as u32);
    }
}

/// Planks of uneven width, cut round.
fn planks(g: &mut Buf, at: Vec3, r: f32, seed: i32) {
    let mut z = -r;
    let mut k = 0;
    while z < r - 0.05 {
        let w = (0.34 + 0.24 * roll(seed, k, 1)).min(r - z);
        let half = |z: f32| (r * r - z * z).max(0.).sqrt();
        let (h0, h1) = (half(z + 0.02), half(z + w - 0.02));
        let tone = vec3(0.66, 0.5, 0.34).lerp(vec3(0.84, 0.7, 0.52), roll(seed, k, 2)) * (0.94 + 0.1 * roll(seed, k, 3));
        
        let top = [vec3(-h1, 0., z + w - 0.02), vec3(h1, 0., z + w - 0.02), vec3(h0, 0., z + 0.02), vec3(-h0, 0., z + 0.02)].map(|v| at + v);
        g.tint = tone;
        g.quad(top, Y, top.map(|p| [p.x * 0.24, p.z * 0.24]), [1.; 4]);
        g.tint = tone * 0.55;
        g.quad(top.map(|p| p - Y * 0.09), -Y, [[0.; 2]; 4], [1.; 4]);
        g.tint = tone * 0.62;
        for (p, q, n) in [(top[0], top[1], Z), (top[3], top[2], -Z)] {
            g.quad([p, q, q - Y * 0.09, p - Y * 0.09], n, [[0.; 2]; 4], [1.; 4]);
        }
        z += w;
        k += 1;
    }
    g.tint = Vec3::ONE;
}
/// Landing of planks where the second bough is thickest in leaves: whoever swings across has somewhere to come down.
fn landing(b: &mut Builder) {
    const R: f32 = 2.;
    let at = on(deg(-151.5), 9.9, 37.78);
    let mut g = Buf::default();
    planks(&mut g, at, R, 9);
    g.tint = vec3(0.56, 0.42, 0.29);
    let hoop: Vec<Vec3> = (0..=20).map(|k| at - Y * 0.16 + yaw_dir(k as f32 / 20. * TAU) * (R - 0.02)).collect();
    g.tube(&hoop, 0.09, 0.09, 7);
    let way = yaw_dir(deg(-151.5));
    let side = Y.cross(way);
    for s in [-1., 1.] {
        g.tube(&[at - Y * 0.24 - way * 1.1 + side * s * 1.5, at - Y * 0.24 + way * 1.1 + side * s * 1.5], 0.09, 0.09, 7);
        for w in [-1., 1.] {
            g.tube(&[at - Y * 1.25 + way * w * 0.5 + side * s * 0.3, at - Y * 0.2 + way * w + side * s * 1.5], 0.07, 0.07, 6);
        }
    }
    g.tint = Vec3::ONE;
    for w in [-0.55, 0.6] {
        // Lashed to the bough.
        let round: Vec<Vec3> = (0..=14).map(|k| { let a = k as f32 / 14. * TAU; at - Y * 0.62 + way * w + side * a.sin() * 1.02 + Y * a.cos() * 0.6 }).collect();
        rope(&mut g, &round, 0.045);
    }
    b.buf(PAINTED, at).append(&g, Mat4::IDENTITY);
    let mut plate = Buf::default();
    plate.lathe(Frame3::at(at), &[(0., -0.24), (R, -0.24), (R, 0.), (0., 0.)], 28, false);
    b.mesh_hull(&plate, Surface::Wood);
}

/// Openings in the rail of the deck, in degrees, and half their width.
const GAPS: [(f32, f32); 3] = [(-112., 13.), (-152., 11.), (132., 11.)];
fn deck(b: &mut Builder) {
    let mut g = Buf::default();
    planks(&mut g, TREE.with_y(DECK), DECK_R, 3);
    g.tint = vec3(0.56, 0.42, 0.29);
    let hoop: Vec<Vec3> = (0..=36).map(|k| on(k as f32 / 36. * TAU, DECK_R - 0.02, DECK - 0.17)).collect();
    g.tube(&hoop, 0.13, 0.13, 8);
    for k in 0..11 {
        let a = k as f32 / 11. * TAU + 0.2;
        g.tube(&[on(a, girth(a, 20.) - 0.2, 37.6), on(a, DECK_R - 0.1, DECK - 0.24)], 0.15, 0.12, 7);
    }
    // Posts and two ropes between them, or a bar at the sides of a gap.
    let posts: Vec<f32> = (0..24).map(|k| -180. + k as f32 * 15.).filter(|a| GAPS.iter().all(|(g, w)| (a - g).abs() > *w)).collect();
    for a in &posts {
        g.tint = vec3(0.6, 0.46, 0.32);
        g.cylinder(Frame3::at(on(deg(*a), DECK_R - 0.22, DECK - 0.1)), 0.075, 0.06, 1.16, 8);
    }
    g.tint = Vec3::ONE;
    let rails: Vec<(f32, f32)> = posts.iter().enumerate().map(|(i, a)| (*a, posts[(i + 1) % posts.len()])).filter(|(a, c)| (c - a).rem_euclid(360.) < 16.).collect();
    for (a, c) in &rails {
        let (p, q) = (on(deg(*a), DECK_R - 0.22, DECK), on(deg(*c), DECK_R - 0.22, DECK));
        for h in [1., 0.72, 0.42] {
            rope(&mut g, &sagging(p + Y * h, q + Y * h, 0.05, 4), 0.024);
        }
        for i in 0..5 {
            let t = (i as f32 + 0.5) / 5.;
            rope(&mut g, &[p.lerp(q, t) + Y * 0.97, p.lerp(q, t + if i % 2 == 0 { 0.09 } else { -0.09 }) + Y * 0.02], 0.016);
        }
    }
    b.buf(PAINTED, TREE.with_y(DECK)).append(&g, Mat4::IDENTITY);
    for (a, c) in rails {
        let (p, q) = (on(deg(a), DECK_R - 0.22, DECK), on(deg(c), DECK_R - 0.22, DECK));
        b.hull_at(Frame3::yaw((p + q) * 0.5 + Y * 0.49, dir_yaw((p + q) * 0.5 - TREE.with_y(DECK))), vec3(p.distance(q) * 0.5 + 0.06, 0.53, 0.05), Surface::Wood);
    }
    let mut plate = Buf::default();
    plate.lathe(Frame3::at(TREE.with_y(DECK)), &[(0., -0.3), (DECK_R, -0.3), (DECK_R, 0.), (0., 0.)], 48, false);
    b.mesh_hull(&plate, Surface::Wood);
    // The crane of the cradle: two posts, a beam, and the line that runs out to the limb over the well.
    let (start, end) = (line(0.), line(1.));
    let way = yaw_dir(deg(-112.));
    let side = Y.cross(way);
    let mut g = Buf { tint: vec3(0.55, 0.41, 0.28), ..Default::default() };
    let head = on(deg(-112.), 6.2, 45.1);
    for s in [-1., 1.] {
        let foot = on(deg(-112.), 6.05, DECK) + side * s * 1.25;
        g.cylinder(Frame3::at(foot - Y * 0.1), 0.13, 0.11, 4.05, 9);
        g.tube(&[foot + Y * 2.9, head + side * s * 0.35 - Y * 0.1], 0.07, 0.07, 6);
        b.hull(foot - vec3(0.13, 0., 0.13), foot + vec3(0.13, 3.9, 0.13), Surface::Wood);
    }
    g.tube(&[head - side * 1.6, head + side * 1.6], 0.14, 0.14, 9);
    g.tint = Vec3::ONE;
    let anchor = end - way * -1.6 + Y * 0.04;
    rope(&mut g, &[head, start, end, anchor], 0.035);
    rope(&mut g, &[head + side * 1.5, on(deg(-88.), 5.9, DECK + 1.3)], 0.03);
    for (a, r) in [(LIMBS[0].0, 13.2), (LIMBS[5].0, 13.4)] {
        rope(&mut g, &[anchor, on(deg(a + 2.), r, if a == LIMBS[0].0 { 52.1 } else { 53.1 })], 0.03);
    }
    b.buf(PAINTED, head).append(&g, Mat4::IDENTITY);
    heights::device(b, on(deg(-88.), 5.1, DECK), yaw_dir(deg(-88.)), "prompt.vine", None, Vine);
}

/// Seconds that the cradle takes along its line, and the basket down to the lid of the well.
pub(super) const SLIDE: f32 = 3.4;
pub(super) const DROP: f32 = 1.55;
/// The pulley on the line, 0 at the deck and 1 over the well.
fn line(t: f32) -> Vec3 {
    on(deg(-112.), 7.9, 44.95).lerp(vec3(WELLHEAD.x, 44.5, WELLHEAD.z), t)
}
/// Pulley and middle of the basket, so many seconds after the cradle was unhooked.
pub(super) fn cradle(t: f32) -> (Vec3, Vec3) {
    let k = smooth(0.15, SLIDE, t);
    let p = line(k);
    let sway = (t * 2.1).sin() * 0.5 * smooth(0.2, 1.4, t) * smooth(SLIDE + 4., 2., t);
    let long = 3.1 + 4.9 * smooth(1.6, SLIDE + 0.8, t);
    (p, p - Y * long + (line(1.) - line(0.)).normalize().with_y(0.) * sway)
}

#[derive(Default)]
pub(super) struct Works {
    pulley: Piece,
    cord: Piece,
    basket: Piece,
    wreck: Piece,
    lid: Piece,
    shards: Vec<Piece>,
    bloom: Vec<Piece>,
}
/// Basket of a man's height, woven of bast and filled with seed pods. Its middle is the origin.
fn basket(broken: bool) -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, PAINTED);
    let wall = |t: f32| (0.62 + 0.5 * (t * 2.6).sin().max(0.), -0.95 + 1.7 * t);
    for k in 0..11 {
        let t = k as f32 / 10.;
        let (r, y) = wall(t);
        let hoop: Vec<Vec3> = (0..=22).map(|i| {
            let a = i as f32 / 22. * TAU;
            yaw_dir(a) * (r + if (i + k) % 2 == 0 { 0.045 } else { -0.03 }) + Y * y
        }).collect();
        g.tint = vec3(0.74, 0.56, 0.34).lerp(vec3(0.9, 0.74, 0.5), roll(5, k, 1));
        if !(broken && k > 6) { g.tube(&hoop, 0.085, 0.085, 6) }
    }
    g.tint = vec3(0.5, 0.36, 0.22);
    for k in 0..11 {
        let a = k as f32 / 11. * TAU;
        let top = if broken { 0.55 + 0.4 * roll(6, k, 1) } else { 1. };
        let rib: Vec<Vec3> = (0..=7).map(|i| {
            let (r, y) = wall(i as f32 / 7. * top);
            yaw_dir(a) * (r + 0.02) + Y * y
        }).collect();
        g.tube(&rib, 0.05, 0.04, 5);
    }
    // Ballast of stones below, pods on top with their silk.
    for k in 0..16 {
        let d = yaw_dir(k as f32 * 2.4) * 0.75 * roll(7, k, 1).sqrt();
        let f = Frame3 { at: d + Y * (0.62 + 0.2 * roll(7, k, 2)) * if broken { -0.6 } else { 1. }, rot: Quat::from_euler(glam::EulerRot::XYZ, 1.2 + roll(7, k, 3), k as f32, 0.) };
        g.tint = if k % 3 == 0 { vec3(0.98, 0.94, 0.86) } else { vec3(0.62, 0.34, 0.2).lerp(vec3(0.82, 0.55, 0.28), roll(7, k, 4)) };
        g.lathe(f, &[(0., -0.3), (0.12, -0.17), (0.15, 0.), (0.1, 0.19), (0., 0.3)], 8, true);
    }
    g.tint = Vec3::ONE;
    if !broken {
        for k in 0..4 {
            rope(g, &[yaw_dir(k as f32 * 1.571 + 0.4) * 0.95 + Y * 0.72, Y * 1.9], 0.035);
        }
        let ring: Vec<Vec3> = (0..=14).map(|k| Y * 2.03 + vec3((k as f32 / 14. * TAU).cos(), (k as f32 / 14. * TAU).sin(), 0.) * 0.13).collect();
        g.tint = vec3(0.9, 0.7, 0.34);
        g.tube(&ring, 0.035, 0.035, 6);
        g.tint = Vec3::ONE;
    }
    m
}
/// Roots that have woven the mouth of the well shut.
fn lid(g: &mut Buf, part: Option<i32>) {
    let paint = |p: Vec3| bark(p + WELLHEAD, WELLHEAD.y - 2.).lerp(vec3(0.5, 0.38, 0.27), 0.35);
    for k in 0..19 {
        if part.is_some_and(|q| k % 6 != q) {
            continue;
        }
        let a = roll(8, k, 1) * 0.5 + if k % 2 == 0 { 0.3 } else { 1.8 };
        let off = ((k / 2) as f32 / 9. - 0.5) * 2. * 2.5;
        let (d, n) = (yaw_dir(a), yaw_dir(a + PI / 2.));
        let half = (2.95f32 * 2.95 - off * off).max(0.3).sqrt();
        let r = 0.1 + 0.11 * roll(8, k, 3);
        let pts: Vec<(Vec3, f32)> = (0..=8).map(|i| {
            let t = i as f32 / 4. - 1.;
            let bend = (t * 2.4 + roll(8, k, 4) * 6.).sin() * 0.28;
            (n * (off + bend) + d * half * t + Y * (0.02 + 0.3 * (1. - t * t) + if (i + k) % 2 == 0 { 0.07 } else { -0.05 }), r * (1. - 0.3 * t.abs()))
        }).collect();
        limb(g, &pts, 8, false, &paint);
    }
}

pub(super) fn build(b: &mut Builder) -> Works {
    trunk(b);
    b.tally("trunk");
    climb(b);
    b.tally("climb");
    crown(b);
    b.tally("crown");
    landing(b);
    b.tally("landing");
    deck(b);
    b.tally("deck");
    b.level.marks.push(crate::world::marks::Mark { pos: cradle(DONE).1 + Y * 3.6, radius: 0.5, how: crate::world::marks::How::Shot, needs: Some(Vine), sets: Basket, facing: Vec3::ZERO, hint: None });
    let mut pulley = Model::new();
    {
        let g = buf(&mut pulley, PAINTED);
        g.tint = vec3(0.56, 0.42, 0.28);
        g.lathe(Frame3 { at: -Y * 0.14, rot: Quat::from_rotation_arc(Y, yaw_dir(deg(-22.))) }, &[(0., -0.06), (0.17, -0.06), (0.12, 0.), (0.17, 0.06), (0., 0.06)], 14, false);
        g.tint = vec3(0.86, 0.66, 0.32);
        for s in [-1., 1.] {
            g.tube(&[yaw_dir(deg(-22.)) * 0.09 * s + Y * 0.1, yaw_dir(deg(-22.)) * 0.09 * s - Y * 0.42], 0.03, 0.03, 6);
        }
    }
    // One metre of cord, set as often as it takes.
    let mut cord = Model::new();
    rope(buf(&mut cord, PAINTED), &[Vec3::ZERO, -Y * 1.02], 0.045);
    let mut whole = Model::new();
    lid(buf(&mut whole, PAINTED), None);
    let mut plate = Buf::default();
    plate.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.25), (3., -0.25), (3., 0.02), (2.2, 0.24), (0., 0.34)], 24, false);
    let lid_piece = Piece { model: Some(b.model(whole)), col: Some(b.mesh_hull(&plate, Surface::Wood)) };
    let shards = (0..6).map(|k| {
        let mut m = Model::new();
        lid(buf(&mut m, PAINTED), Some(k));
        Piece::shown(b, m)
    }).collect();
    // Blossom that opens once the roots drink again, a few limbs at a time.
    let bloom = (0..3).map(|k| {
        let mut m = Model::new();
        for (i, (a, y, reach)) in LIMBS.into_iter().enumerate().filter(|(i, _)| i % 3 == k) {
            let g = buf(&mut m, Mat::Leaf);
            for s in 0..3 {
                let p = on(deg(a + (s as f32 - 1.) * 22.), reach * [0.86, 1.08, 0.78][s], y + [3.2, 1.2, 3.6][s]);
                terrain::crown(g, p, 2.9, 1.99, (400 + i * 5 + s) as u32);
            }
        }
        Piece::shown(b, m)
    }).collect();
    Works {
        pulley: Piece::shown(b, pulley),
        cord: Piece::shown(b, cord),
        basket: Piece::shown(b, basket(false)),
        wreck: Piece::solid(b, basket(true), Surface::Wood),
        lid: lid_piece,
        shards,
        bloom,
    }
}

/// Out of the world.
const AWAY: Vec3 = vec3(0., -400., 0.);
pub(super) fn pose(w: &Works, s: &Garden, time: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    let t = s.fall;
    let (pulley, hang) = cradle(s.cradle);
    let turn = Quat::from_rotation_y(0.2 * (time * 0.4).sin());
    put(w.pulley, pulley, Quat::IDENTITY);
    let low = if t == 0. { hang.y + 2. } else { pulley.y - 1.4 };
    let n = (pulley.y - 0.4 - low).max(0.).ceil() as i32;
    let way = (hang - pulley).normalize_or(-Y);
    for k in 0..n {
        let y = (k as f32).min((pulley.y - 0.4 - low - 1.).max(0.));
        put(w.cord, pulley + way * (0.4 + y), Quat::from_rotation_arc(-Y, way));
    }
    let bed = cave::BASKET;
    if t == 0. {
        put(w.basket, hang, turn);
    } else if t < DROP + 1.4 {
        // Down through the lid, and slowly through the water.
        let fast = (t * t * 0.5 * (hang.y - WELLHEAD.y) / (0.5 * DROP * DROP)).min(hang.y - cave::LOW);
        put(w.basket, hang - Y * fast, Quat::from_rotation_z(0.5 * smooth(0., DROP, t)));
    }
    let settled = smooth(DROP + 1.4, DROP + 4., t);
    let rest = vec3(hang.x, cave::LOW, hang.z).lerp(bed, settled);
    put(w.wreck, if t > DROP + 1.4 { rest } else { AWAY }, Quat::from_rotation_z(0.5));
    put(w.lid, if t < DROP { WELLHEAD } else { AWAY }, Quat::IDENTITY);
    if t >= DROP && t < DROP + 2.6 {
        for (k, p) in w.shards.iter().enumerate() {
            let (u, k) = (t - DROP, k as f32);
            let d = yaw_dir(k * 1.05 + 0.3);
            put(*p, WELLHEAD + d * u * 0.5 - Y * (0.7 * u + 5.5 * u * u), Quat::from_axis_angle(Y.cross(d).normalize(), u * (0.7 + 0.25 * k)));
        }
    }
    for (k, p) in w.bloom.iter().enumerate() {
        if s.bloom > 0.9 + 0.8 * k as f32 {
            put(*p, Vec3::ZERO, Quat::IDENTITY);
        }
    }
}

/// Silk of its seeds in the air, and petals once it blooms.
pub(super) fn air(s: &Garden, f: &mut Frame) {
    let eye = f.camera.eye;
    if eye.distance(TREE + Y * 14.) > 70. {
        return;
    }
    let t = f.time;
    let n = if s.bloom > 0. { 54 } else { 26 };
    for i in 0..n {
        let h = |s: i32| terrain::hash(i, 91, s);
        let long = 16. + 12. * h(1);
        let life = (t / long + h(2)).fract();
        let a = h(3) * TAU;
        let r = 4. + 15. * h(4).sqrt();
        let drift = vec3((t * 0.5 + h(5) * 9.).sin(), 0., (t * 0.37 + h(6) * 9.).cos()) * 1.3 + vec3(-2.5, 0., 1.2) * life;
        let p = TREE + yaw_dir(a) * r + Y * (34. * (1. - life) + 0.4) + drift;
        let petal = i >= 26;
        let fade = (life * 8.).min(1.) * ((1. - life) * 8.).min(1.);
        f.particles.push(Particle {
            pos: p,
            size: if petal { 0.07 } else { 0.05 + 0.04 * h(7) },
            rot: t * (0.5 + h(8)) + h(9) * TAU,
            color: if petal { vec4(1., 0.76, 0.84, fade) } else { vec4(1., 0.98, 0.92, 0.75 * fade) },
            sprite: if petal { Sprite::Leaf } else { Sprite::Soft },
            additive: false,
            stretch: Vec3::ZERO,
        });
    }
}
