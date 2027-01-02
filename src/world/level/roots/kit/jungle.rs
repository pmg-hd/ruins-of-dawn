//! The jungle on the stone: strangler figs, roots, lianas, moss and ferns, and the great ceiba.
use super::{floors::weed, stones::*, *};
use crate::world::{level::craft::flora::tuft, terrain as flora};

/// Bark of the figs: pale, with lichen, darker and green towards the soil.
fn bark(p: Vec3, soil: f32) -> Vec3 {
    let n = terrain::noise(p * 0.8) * 0.5 + 0.5;
    let fine = terrain::noise(vec3(p.x * 3.1, p.y * 0.7, p.z * 3.1)) * 0.5 + 0.5;
    let c = vec3(0.6, 0.53, 0.45).lerp(vec3(0.9, 0.84, 0.73), (n * 0.6 + fine * 0.5).min(1.0));
    // Lichen in pale patches.
    let c = c.lerp(vec3(0.72, 0.78, 0.6), terrain::smooth(0.25, 0.5, terrain::noise(p * 1.1 + Vec3::splat(5.0))) * 0.5);
    let damp = terrain::smooth(1.3, -0.1, p.y - soil + terrain::noise(p * 1.3) * 0.5);
    c.lerp(vec3(0.38, 0.48, 0.24), damp * 0.6)
}
/// Root in the world: drawn round, and solid where it is thick enough to step on or to lean against.
fn strand(w: &mut Work, pts: &[(Vec3, f32)], soil: f32) {
    // Both ends close.
    let (n, mut all) = (pts.len() - 1, pts.to_vec());
    let (on, off) = ((pts[1].0 - pts[0].0).normalize_or(Vec3::Y), (pts[n].0 - pts[n - 1].0).normalize_or(Vec3::Y));
    for (thin, far) in [(0.7, 0.3), (0.25, 0.5)] {
        all.push((pts[n].0 + off * pts[n].1 * far, pts[n].1 * thin));
        all.insert(0, (pts[0].0 - on * pts[0].1 * far, pts[0].1 * thin));
    }
    let pts = &all[..];
    let thick = pts.iter().map(|p| p.1).fold(0.0, f32::max);
    let sides = (8.0 + thick * 26.0).min(22.0) as usize;
    limb(w.buf(MASON), pts, sides, if thick > 0.1 { 0.07 } else { 0.0 }, &|p| bark(p, soil));
    if thick > 0.06 {
        limb(&mut w.timber, pts, (sides * 2 / 3).max(7), 0.0, &|_| Vec3::ONE);
    }
}
/// Smooth curve through points with a thickness each.
pub(super) fn flow(p: &[(Vec3, f32)], sub: i32) -> Vec<(Vec3, f32)> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=sub {
            let t = k as f32 / sub as f32;
            let (t2, t3) = (t * t, t * t * t);
            let q = (b.0 * 2.0 + (c.0 - a.0) * t + (a.0 * 2.0 - b.0 * 5.0 + c.0 * 4.0 - d.0) * t2 + (b.0 * 3.0 - a.0 - c.0 * 3.0 + d.0) * t3) * 0.5;
            out.push((q, b.1 + (c.1 - b.1) * t));
        }
    }
    out
}

/// Root of a fig along points in the world, `thick` metres in radius where it starts, with thinner ones that wind around it. The points
/// are the middle of the root: let them lie half a radius out of the stone they cross. Where it ends on the ground it spreads.
pub(in crate::world::level) fn roots(b: &mut Builder, path: &[Vec3], thick: f32, seed: i32) {
    let mut w = Work::default();
    let n = path.len();
    let soil = path.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let main: Vec<(Vec3, f32)> = path.iter().enumerate().map(|(k, p)| (*p, thick * (1.0 - 0.42 * k as f32 / (n - 1).max(1) as f32))).collect();
    let main = flow(&main, 5);
    strand(&mut w, &main, soil);
    for s in 0..3 {
        let phase = h(seed, s, 1) * TAU;
        let (from, to) = ((h(seed, s, 2) * 0.3 * main.len() as f32) as usize, main.len() - (h(seed, s, 3) * 0.2 * main.len() as f32) as usize);
        let side: Vec<(Vec3, f32)> = main[from..to]
            .iter()
            .enumerate()
            .map(|(k, (p, r))| {
                let on = (main[(from + k + 1).min(main.len() - 1)].0 - main[(from + k).saturating_sub(1)].0).normalize_or(Vec3::Y);
                let (x, y) = on.any_orthonormal_pair();
                let a = phase + k as f32 * 0.3;
                let d = (x * a.cos() + y * a.sin()) * r * (0.75 + 0.35 * (k as f32 * 0.5 + phase).sin());
                (*p + d, r * (0.34 + 0.12 * h(seed, s, 4)) * if k == 0 { 0.5 } else { 1.0 })
            })
            .collect();
        if side.len() > 2 {
            strand(&mut w, &side, soil);
        }
    }
    let (end, r) = *main.last().unwrap();
    let on = (end - main[main.len() - 4].0).with_y(0.0).normalize_or(yaw_dir(h(seed, 0, 9) * TAU));
    if (end - main[main.len() - 2].0).normalize_or(Vec3::Y).y.abs() < 0.9 || n > 1 {
        toes(&mut w, end, on, r, 1.3 + thick * 3.0, 1.2, 4, seed, soil - thick * 0.5);
    }
    w.done(b);
}
/// Roots that creep over the ground at the height `y` and dive into it.
#[allow(clippy::too_many_arguments)]
fn toes(w: &mut Work, from: Vec3, on: Vec3, r: f32, long: f32, fan: f32, n: i32, seed: i32, y: f32) {
    for k in 0..n {
        let roll = |s: i32| h(seed * 7 + k, 21, s);
        let a = dir_yaw(on) + ((k as f32 + 0.5) / n as f32 - 0.5) * 2.0 * fan + (roll(1) - 0.5) * 0.4;
        let long = long * (0.65 + 0.6 * roll(2));
        let r = r * (0.5 + 0.25 * roll(3));
        let bend = (roll(4) - 0.5) * 1.6;
        let mut p = from;
        let m = 6;
        let mut pts = vec![(from, r)];
        for i in 1..=m {
            let t = i as f32 / m as f32;
            let thin = r * (1.0 - 0.72 * t);
            p += yaw_dir(a + bend * t * t + (roll(9 + i) - 0.5) * 0.5) * long / m as f32;
            // Half sunk, then gone.
            let high = y + thin * (0.55 - 1.5 * terrain::smooth(0.72, 1.0, t));
            p.y += (high - p.y) * if i == 1 { 0.72 } else { 1.0 };
            pts.push((p, thin));
        }
        strand(w, &flow(&pts, 3), y);
    }
}

/// Strangler fig on a wall. Its roots flow down the face from `crest`, a point on the upper edge, part and meet, and spread on the ground
/// `drop` metres below. `yaw` looks out of the wall, `wide` is their width at the foot. `tree` is the height of the tree on top, or 0.
/// The roots stand up to 0.35 m out of the wall.
#[allow(clippy::too_many_arguments)]
pub(in crate::world::level) fn strangler(b: &mut Builder, crest: Vec3, yaw: f32, drop: f32, wide: f32, batter: f32, tree: f32, seed: i32) {
    let mut w = Work::default();
    let f = Frame3::yaw(crest, yaw);
    let soil = crest.y - drop;
    // The roots lie on the face, which leans back by `batter`.
    let on = |x: f32, down: f32, z: f32| f.p(vec3(x, -down, z + down.max(0.0) * batter));
    let n = (4.0 + wide * 1.7) as i32;
    for k in 0..n {
        let roll = |s: i32| h(k, seed * 5 + 1, s);
        let goal = ((k as f32 + 0.5 + (roll(1) - 0.5) * 0.7) / n as f32 - 0.5) * wide;
        let big = 1.0 - (goal / wide).abs() * 1.1;
        let r0 = (0.07 + 0.13 * roll(2)) * (0.6 + 0.7 * big) * (drop / 4.0).clamp(0.7, 1.5);
        let steps = (drop / 0.55).ceil() as i32;
        let mut pts = vec![(f.p(vec3(goal * 0.1, 0.12 + r0, -0.75)), r0 * 1.15), (f.p(vec3(goal * 0.14, 0.07 + r0 * 0.5, -0.22)), r0 * 1.2)];
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let spread = t.powf(0.62);
            // Neighbours swing towards each other and apart again.
            let sway = (t * (5.0 + 2.0 * roll(3)) + roll(4) * TAU).sin() * 0.28 * (wide / n as f32 + 0.16) * (t * 6.0).min(1.0);
            let r = r0 * (1.15 - 0.45 * t);
            pts.push((on(goal * (0.16 + 0.84 * spread) + sway, drop * t, r * 0.5 + 0.05 * (k % 3) as f32 * (1.0 - t)), r));
        }
        let (end, r) = pts[pts.len() - 1];
        // The last piece of wall bends out into the ground.
        let foot = pts.len() - 1;
        pts[foot].0 += f.rot * Vec3::Z * 0.16 + Vec3::Y * r * 0.7;
        strand(&mut w, &flow(&pts, 3), soil);
        let out = (f.rot * vec3(goal / wide * 1.3, 0.0, 1.0)).normalize();
        toes(&mut w, pts[foot].0, out, r * 1.15, 0.9 + 5.0 * r, 0.5, 2, seed + k * 3, soil);
        let _ = end;
        // A thin one that crosses over to the neighbour.
        if k + 1 < n && drop > 1.5 {
            let (t0, t1) = (0.15 + 0.4 * roll(5), 0.55 + 0.35 * roll(6));
            let g1 = goal + wide / n as f32;
            let x = |g: f32, t: f32| g * (0.16 + 0.84 * t.powf(0.62));
            let pts: Vec<_> = (0..=5).map(|i| {
                let s = i as f32 / 5.0;
                let t = t0 + (t1 - t0) * s;
                (on(x(goal, t) + (x(g1, t) - x(goal, t)) * s, drop * t, 0.05 + 0.1 * (s * PI).sin()), r0 * 0.36)
            }).collect();
            strand(&mut w, &flow(&pts, 2), soil);
        }
    }
    if tree > 0.0 {
        let base = f.p(vec3(0.0, -0.05, -0.75));
        let lean = f.rot * vec3((h(seed, 1, 41) - 0.5) * 0.5, 0.0, 0.3);
        let r = 0.16 + tree * 0.05;
        let trunk = |t: f32| base + Vec3::Y * tree * t + lean * tree * 0.4 * t * t;
        // It is made of several stems that have grown together.
        for k in 0..4 {
            let a = k as f32 * TAU / 4.0 + h(seed, k, 42);
            let pts: Vec<_> = (0..=6).map(|i| {
                let t = i as f32 / 6.0;
                let d = yaw_dir(a + t * 1.6) * r * (1.3 - 0.9 * t);
                (trunk(t) + d, r * (0.85 - 0.45 * t) * if i == 0 { 1.3 } else { 1.0 })
            }).collect();
            strand(&mut w, &flow(&pts, 3), soil);
        }
        let g = w.buf(Mat::Leaf);
        let spread = tree * 0.62;
        flora::crown(g, trunk(1.0) + Vec3::Y * spread * 0.3, spread, 0.0, seed as u32 + 5);
        for k in 0..3 {
            let d = yaw_dir(yaw + (k as f32 - 1.0) * 1.9 + 0.3) * tree * 0.5;
            let (p, q) = (trunk(0.7), trunk(0.95) + d + Vec3::Y * tree * 0.1);
            strand(&mut w, &flow(&[(p, r * 0.5), (p.lerp(q, 0.55) + Vec3::Y * 0.2, r * 0.36), (q, r * 0.16)], 3), soil);
            flora::crown(w.buf(Mat::Leaf), q + Vec3::Y * 0.2, spread * 0.6, 0.12, seed as u32 + 11 + k);
        }
    }
    w.done(b);
}

/// Living arch: roots of a fig that lean over from both sides and twist around each other. `high` is the clearance in the middle.
pub(in crate::world::level) fn root_arch(b: &mut Builder, a: Vec3, c: Vec3, high: f32, thick: f32, seed: i32) {
    let mut w = Work::default();
    let d = (c - a).normalize_or(Vec3::X);
    let side = d.cross(Vec3::Y);
    let soil = a.y.min(c.y);
    for k in 0..7 {
        let roll = |s: i32| h(seed, k, s);
        let r = thick * [0.9, 0.62, 0.78, 0.4, 0.5, 0.3, 0.24][k as usize];
        let phase = k as f32 * 2.4;
        let pts: Vec<_> = (0..=14).map(|i| {
            let t = i as f32 / 14.0;
            let arc = (t * PI).sin().max(0.0).powf(0.62);
            let twist = phase + t * (5.0 + roll(1));
            let wide = thick * (1.15 + 1.7 * (1.0 - arc)) * (0.8 + 0.5 * roll(3));
            let p = a.lerp(c, t) + Vec3::Y * ((high + thick * 1.7) * arc - 0.25 * (1.0 - arc));
            (p + side * twist.cos() * wide + (Vec3::Y * arc + d * (1.0 - arc) * if t < 0.5 { -1.0 } else { 1.0 }) * twist.sin() * thick * 1.25, r * (0.72 + 0.4 * (1.0 - arc)))
        }).collect();
        strand(&mut w, &flow(&pts, 2), soil);
        for (i, s) in [(0, -1.0), (14, 1.0f32)] {
            if k < 3 {
                let out = d * s + side * (k as f32 - 1.0) * 1.2;
                toes(&mut w, pts[i].0 + Vec3::Y * 0.3, out.normalize(), r, 1.2 + thick * 4.0, 0.7, 2, seed * 3 + k * 2 + i as i32, if i == 0 { a.y } else { c.y });
            }
        }
    }
    let top = a.lerp(c, 0.5) + Vec3::Y * (high + thick * 2.4);
    w.done(b);
    lianas(b, a.lerp(c, 0.28) + Vec3::Y * high * 0.9, a.lerp(c, 0.72) + Vec3::Y * high * 0.9, high * 0.34, seed);
    for k in 0..3 {
        tuft(b, top + d * (k as f32 - 1.0) * 0.9 - Vec3::Y * 0.1 * (k != 1) as i32 as f32, 0.5, seed + k);
    }
}

/// Lianas that hang from an edge between two points, up to `len` metres long, with leaves along them. They have no collision.
pub(in crate::world::level) fn lianas(b: &mut Builder, a: Vec3, c: Vec3, len: f32, seed: i32) {
    let mut w = Work::default();
    let n = (a.distance(c) / 0.42).ceil() as i32 + 1;
    for k in 0..n {
        let roll = |s: i32| h(k, seed * 3 + 2, s);
        let top = a.lerp(c, ((k as f32 + roll(1)) / n as f32).min(1.0));
        let long = len * (0.3 + 0.7 * roll(2));
        let r = 0.012 + 0.022 * roll(3);
        let d = yaw_dir(roll(4) * TAU) * (0.1 + 0.16 * roll(5));
        let m = (long / 0.5).ceil().max(3.0) as i32;
        let at = |t: f32| top - Vec3::Y * long * t + d * (t * (3.0 + 4.0 * roll(6))).sin() * (t * 3.0).min(1.0);
        let pts: Vec<_> = (0..=m).map(|i| (at(i as f32 / m as f32), r * (1.0 - 0.5 * i as f32 / m as f32))).collect();
        let green = vec3(0.5, 0.52, 0.3).lerp(vec3(0.62, 0.5, 0.36), roll(7));
        let g = w.buf(Mat::Grass);
        let first = g.verts.len();
        limb(g, &pts, 5, 0.0, &|_| green);
        for (i, v) in g.verts[first..].iter_mut().enumerate() {
            v.uv = [0.0; 2];
            v.color[3] = ((i / 6) as f32 / m as f32 * 70.0) as u8;
        }
        for i in 0..(long * 7.0) as i32 {
            let t = (i as f32 + 0.5) / (long * 7.0);
            let out = yaw_dir(i as f32 * 2.4 + roll(8) * 5.0);
            leaf(g, at(t), (out - Vec3::Y * 0.9).normalize(), 0.13 + 0.1 * h(k, i, seed), vec3(0.3, 0.58, 0.28).lerp(vec3(0.66, 0.82, 0.34), h(i, k, 7)), t * 0.3);
        }
    }
    w.done(b);
}
/// Pointed leaf with a fold along its middle.
fn leaf(g: &mut Buf, p: Vec3, on: Vec3, long: f32, tint: Vec3, sway: f32) {
    let side = on.cross(Vec3::Y).normalize_or(Vec3::X);
    let n = side.cross(on).normalize_or(Vec3::Y);
    let n = if n.y < 0.0 { -n } else { n };
    let q = [p, p + on * long * 0.45 + side * long * 0.27 + n * long * 0.07, p + on * long, p + on * long * 0.45 - side * long * 0.27 + n * long * 0.07];
    let i = [0, 1, 2, 3].map(|k| g.vert(q[k], (n + side * [0.0, 0.4, 0.0, -0.4][k]).normalize(), [0.0; 2], tint * [0.72, 1.0, 1.12, 0.92][k], sway));
    g.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
}
/// One thick liana between two points, `sag` metres deep in the middle.
pub(in crate::world::level) fn swag(b: &mut Builder, a: Vec3, c: Vec3, sag: f32, r: f32, seed: i32) {
    let mut w = Work::default();
    let side = (c - a).cross(Vec3::Y).normalize_or(Vec3::X);
    for k in 0..2 {
        let pts: Vec<_> = (0..=18).map(|i| {
            let t = i as f32 / 18.0;
            let twist = t * 14.0 + k as f32 * PI;
            (a.lerp(c, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) + (side * twist.cos() + Vec3::Y * twist.sin()) * r * 0.75, r * if k == 0 { 1.0 } else { 0.6 })
        }).collect();
        limb(w.buf(MASON), &pts, 8, 0.0, &|p| bark(p, p.y - 2.0) * vec3(0.9, 0.95, 0.75));
    }
    for i in 0..(a.distance(c) * 5.0) as i32 {
        let t = (i as f32 + h(i, seed, 1)) / (a.distance(c) * 5.0);
        let p = a.lerp(c, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
        leaf(w.buf(Mat::Grass), p, (yaw_dir(i as f32 * 2.4) - Vec3::Y * 0.6).normalize(), 0.16 + 0.1 * h(i, seed, 2), vec3(0.3, 0.58, 0.28).lerp(vec3(0.66, 0.82, 0.34), h(i, seed, 3)), 0.15);
    }
    w.done(b);
}

/// Cushion of moss about `r` wide, on the ground or a flat ledge. It is at most 4 cm high and has no collision.
pub(in crate::world::level) fn moss(b: &mut Builder, at: Vec3, r: f32, seed: i32) {
    let mut w = Work::default();
    moss_into(&mut w, at, r, seed);
    w.done(b);
}
fn moss_into(w: &mut Work, at: Vec3, r: f32, seed: i32) {
    let g = w.buf(Mat::Ground);
    let n = 14u32;
    let tint = MOSSY * (0.9 + 0.25 * h(seed, 1, 3));
    let m = g.vert(at + Vec3::Y * 0.04, Vec3::Y, [at.x * 0.3, at.z * 0.3], tint * 1.12, 0.0);
    for (k, (s, y)) in [(0.6, 0.032), (1.0, -0.015)].into_iter().enumerate() {
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            let d = yaw_dir(a) * r * s * (0.75 + 0.4 * h(i as i32, seed, 5));
            g.vert(at + d + Vec3::Y * y, (Vec3::Y + d * 0.5 * k as f32 / r).normalize(), [(at.x + d.x) * 0.3, (at.z + d.z) * 0.3], tint * [1.05, 0.72][k], 0.0);
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        g.idx.extend([m, m + 1 + i, m + 1 + j, m + 1 + i, m + 1 + n + i, m + 1 + n + j, m + 1 + i, m + 1 + n + j, m + 1 + j]);
    }
    for k in 0..(r * 9.0) as i32 {
        let d = yaw_dir(k as f32 * 2.4) * r * 0.85 * h(k, seed, 7).sqrt();
        weed(w, at + d, 0.06 + 0.06 * h(k, seed, 8), k + seed * 5);
    }
}
/// What grows along the foot of a wall or a kerb from `a` to `c`: moss, grass, ferns and broad leaves. `out` points away from the wall.
pub(in crate::world::level) fn hem(b: &mut Builder, a: Vec3, c: Vec3, out: Vec3, lush: f32, seed: i32) {
    let mut w = Work::default();
    let n = (a.distance(c) / 0.55).ceil() as i32;
    for k in 0..n {
        let roll = |s: i32| h(k, seed * 7 + 3, s);
        // Plants come in groups.
        let p = a.lerp(c, (k as f32 + roll(1)) / n as f32);
        let here = terrain::noise(p * 0.5 + Vec3::splat(seed as f32)) * 0.5 + 0.5;
        if roll(2) > lush * (0.3 + 1.1 * here) {
            continue;
        }
        let q = p + out * (0.1 + 0.3 * roll(3));
        moss_into(&mut w, p + out * 0.12, 0.3 + 0.35 * roll(4), seed + k);
        match (roll(5) * 10.0) as i32 {
            0..=2 => flora::fern(b, q, 0.4 + 0.45 * roll(6), (seed * 31 + k) as u32),
            3..=4 => flora::broad_herb(b, q, 0.35 + 0.35 * roll(6), (seed * 31 + k) as u32),
            5..=6 => tuft(b, q, 0.3 + 0.3 * roll(6), seed * 31 + k),
            _ => {
                for i in 0..3 {
                    weed(&mut w, q + yaw_dir(i as f32 * 2.1) * 0.16, 0.24 + 0.2 * roll(7), seed + k * 3 + i);
                }
            }
        }
    }
    w.done(b);
}
/// Plants on a ledge from `a` to `c`: ferns on top and ivy that hangs `len` metres down in front of it. `out` points out of the wall.
pub(in crate::world::level) fn ledge_garden(b: &mut Builder, a: Vec3, c: Vec3, out: Vec3, len: f32, flowers: bool, seed: i32) {
    flora::curtain(b, a, c, out, len, flowers, seed as u32);
    let n = (a.distance(c) / 0.8).ceil() as i32;
    for k in 0..n {
        let p = a.lerp(c, (k as f32 + h(k, seed, 1)) / n as f32) - out * 0.12;
        if h(k, seed, 2) < 0.5 {
            flora::fern(b, p, 0.35 + 0.25 * h(k, seed, 3), (seed * 13 + k) as u32);
        } else {
            tuft(b, p, 0.3 + 0.2 * h(k, seed, 3), seed * 13 + k);
        }
    }
}

/// Giant ceiba. Its trunk is `r` metres thick (3 to 6) above the buttresses, which reach out to about 2.2 `r`; from there roots as thick as
/// a man creep on for another `r` or two and can be walked on. `high` is the height of the trunk under the crown. The ground is flat at
/// `at.y` within 4 `r`.
pub(in crate::world::level) fn ceiba(b: &mut Builder, at: Vec3, r: f32, high: f32, crown: bool, seed: i32) {
    let mut w = Work::default();
    let n = 7 + (h(seed, 1, 1) * 3.0) as i32;
    let fin = |k: i32| {
        let roll = |s: i32| h(k, seed, s);
        let a = (k as f32 + (roll(2) - 0.5) * 0.5) / n as f32 * TAU;
        (a, r * (0.95 + 0.6 * roll(3)), r * (1.5 + 1.1 * roll(4)), 0.11 + 0.05 * roll(5))
    };
    let fins: Vec<_> = (0..n).map(fin).collect();
    let reach = |a: f32, y: f32| {
        let core = r * (0.72 + 0.12 * (1.0 - (y / (r * 3.0)).min(1.0)).powi(2) - 0.16 * (y / high).clamp(0.0, 1.0)) * (1.0 + 0.03 * (a * 3.0 + y * 0.25).sin() + 0.02 * (a * 17.0 + (y * 0.6).sin() * 1.5).sin());
        fins.iter().fold(core, |m, (fa, long, tall, wide)| {
            let d = (a - fa + y * 0.03 + 3.0 * PI).rem_euclid(TAU) - PI;
            // The crest of the buttress falls steeply from the trunk and runs out flat.
            let t = (1.0 - y / tall).clamp(0.0, 1.0);
            let out = long * (t.powf(2.1) * 0.86 + 0.14 * t) + 0.16 * r * (1.0 - y / high).max(0.0);
            // Thin far out, thick at the trunk.
            let edge = (-(d / wide).powi(2)).exp() * 0.82 + (-(d / (wide * 2.6)).powi(2)).exp() * 0.18;
            m + out * edge
        })
    };
    // Columns gather at the crests.
    let mut angles: Vec<f32> = (0..96).map(|k| k as f32 / 96.0 * TAU).collect();
    for (a, _, _, wide) in &fins {
        angles.extend([-1.6, -1.1, -0.75, -0.45, -0.2, 0.0, 0.2, 0.45, 0.75, 1.1, 1.6].map(|k| (a + k * wide).rem_euclid(TAU)));
    }
    angles.sort_by(f32::total_cmp);
    angles.dedup_by(|a, b| (*a - *b).abs() < 0.012);
    angles.push(angles[0] + TAU);
    let mut ys = vec![-0.5, 0.0, 0.2, 0.45, 0.75, 1.1, 1.5, 2.0, 2.5, 3.0, 3.6, 4.2, 4.9, 5.6, 6.4, 7.2, 8.1, 9.0, 10.0];
    ys.retain(|y| *y < high - 1.0);
    while *ys.last().unwrap() < high - 1.5 {
        ys.push(ys.last().unwrap() + 1.2);
    }
    ys.push(high);
    let lean = yaw_dir(h(seed, 2, 2) * TAU) * 0.06;
    let place = |a: f32, y: f32| at + yaw_dir(a) * reach(a, y.max(0.0)) * if y < 0.0 { 1.02 } else { 1.0 } + Vec3::Y * y + lean * y * y / high;
    let m = angles.len() as u32;
    for solid in [false, true] {
        let g = if solid { &mut w.timber } else { w.buf(MASON) };
        let base = g.verts.len() as u32;
        for y in &ys {
            for a in &angles {
                let p = place(*a, *y);
                let (x, v) = (place(a + 0.01, *y) - place(a - 0.01, *y), place(*a, y + 0.05) - place(*a, y - 0.05));
                let n = x.cross(v).normalize_or(yaw_dir(*a));
                // Darker in the folds between the buttresses.
                let core = r * 0.8;
                let fold = terrain::smooth(0.0, 0.5, (reach(*a, y.max(0.0)) - core) / r);
                let low = 1.0 - terrain::smooth(0.0, r, *y);
                let c = bark(p, at.y) * (1.0 - 0.34 * (1.0 - fold) * low);
                // Furrows in the bark, and moss in tongues that climb out of the folds.
                let rut = terrain::smooth(-0.2, -1.0, (a * 17.0 + (y * 0.6).sin() * 1.5).sin());
                let green = terrain::smooth(0.05, 0.45, terrain::noise(vec3(p.x * 0.7, p.y * 0.22, p.z * 0.7)) + 0.25 - y / (r * 3.2) + 0.25 * rut);
                let c = (c * (1.0 - 0.22 * rut)).lerp(vec3(0.4, 0.52, 0.23) * (0.85 + 0.3 * terrain::noise(p * 1.9)), green * 0.7);
                g.vert(p, n, [a * r * 0.5, y * 0.3], c, 0.0);
            }
        }
        for (j, i) in (0..ys.len() as u32 - 1).flat_map(|j| (0..m - 1).map(move |i| (j, i))) {
            let q = base + j * m + i;
            g.idx.extend([q, q + 1, q + m + 1, q, q + m + 1, q + m]);
        }
    }
    for (k, (a, long, _, _)) in fins.iter().enumerate() {
        // Each buttress goes on as a root over the ground.
        let k = k as i32;
        let start = reach(*a, 0.0) - r * 0.25;
        let far = r * (1.0 + 1.1 * h(k, seed, 11));
        let bend = (h(k, seed, 12) - 0.5) * 1.1;
        let thick = 0.1 * r + 0.05 * long;
        let mut p = at + yaw_dir(*a) * (start - 0.9);
        let steps = 9;
        let mut pts = vec![];
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let rr = thick * (1.0 - 0.7 * t) * (0.55 + 0.45 * terrain::smooth(0.0, 0.3, t));
            p += yaw_dir(a + bend * t + (h(k * 20 + i, seed, 13) - 0.5) * 0.35) * (far + 0.9) / steps as f32;
            pts.push((p.with_y(at.y + rr * (0.42 - 1.6 * terrain::smooth(0.8, 1.0, t)) + 0.06 * (t * 9.0).sin() * (1.0 - t)), rr));
        }
        strand(&mut w, &flow(&pts, 3), at.y);
        let fork = pts[3 + (k as usize % 3)];
        toes(&mut w, fork.0, yaw_dir(a + 0.9 * if k % 2 == 0 { 1.0 } else { -1.0 }), fork.1, far * 0.7, 0.3, 1, seed + k, at.y);
    }
    // Thorns where nobody climbs, and plants that live on the crests of the buttresses.
    let g = w.tinted(MASON, vec3(0.66, 0.6, 0.52));
    for k in 0..(r * high * 1.6) as i32 {
        let (a, y) = (h(k, seed, 31) * TAU, r * 0.9 + (high - r * 1.1) * h(k, seed, 32));
        if y < 3.2 || reach(a, y) > r {
            continue;
        }
        let (p, size) = (place(a, y), 0.07 + 0.07 * h(k, seed, 33));
        g.lathe(Frame3 { at: p - yaw_dir(a) * 0.03, rot: Quat::from_rotation_arc(Vec3::Y, (yaw_dir(a) + Vec3::Y * 0.25).normalize()) }, &[(size * 0.75, 0.0), (size * 0.3, size * 0.7), (0.0, size * 1.7)], 7, true);
    }
    g.tint = Vec3::ONE;
    for (k, (a, _, tall, _)) in fins.iter().enumerate() {
        let k = k as i32;
        let y = tall * (0.3 + 0.25 * h(k, seed, 34));
        let a = a - y * 0.03;
        let p = place(a, y) - yaw_dir(a) * 0.05;
        match k % 3 {
            0 => tuft(b, p, 0.5, seed * 7 + k),
            1 => flora::fern(b, p, 0.55, (seed * 7 + k) as u32),
            _ => {}
        }
    }
    if crown {
        let top = place(0.0, high) * 0.5 + place(PI, high) * 0.5;
        for k in 0..6 {
            let a = k as f32 * TAU / 6.0 + h(k, seed, 15) * 0.6;
            let out = r * (1.9 + 1.1 * h(k, seed, 16));
            let end = top + yaw_dir(a) * out + Vec3::Y * r * (0.5 + 0.7 * h(k, seed, 17));
            let p = [(top - Vec3::Y * 1.5, r * 0.42), (top.lerp(end, 0.4) + Vec3::Y * 0.4, r * 0.27), (end, r * 0.1)];
            limb(w.buf(MASON), &flow(&p, 4), 12, 0.04, &|p| bark(p, at.y));
            if k % 2 == 0 {
                lianas(b, p[1].0 - Vec3::Y * r * 0.15, p[1].0.lerp(end, 0.8) - Vec3::Y * r * 0.05, high * 0.4, seed * 5 + k);
            }
            flora::crown(w.buf(Mat::Leaf), end + Vec3::Y * r * 0.2, r * (0.85 + 0.35 * h(k, seed, 18)), 0.0, seed as u32 * 3 + k as u32);
        }
        flora::crown(w.buf(Mat::Leaf), top + Vec3::Y * r * 1.1, r * 1.35, 0.0, seed as u32 + 77);
    }
    b.footprints.extend((0..4).map(|k| Footprint { center: flat(at), half: vec2(r * 1.25, r * 0.55), yaw: k as f32 * PI / 4.0, y: at.y }));
    w.done(b);
}
