//! The signs of the city: jaguar, water spiral, open hand and leaf. Each is a set of strokes, which are carved, painted or laid as mosaic.
use super::{stones::*, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Motif {
    Jaguar,
    Spiral,
    Hand,
    Leaf,
}

/// Curve through control points, with `sub` pieces between two of them.
pub(super) fn smoothed(p: &[Vec2], sub: usize) -> Vec<Vec2> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=sub {
            let t = k as f32 / sub as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2 + (b * 3.0 - a - c * 3.0 + d) * t3) * 0.5);
        }
    }
    out
}
pub(super) fn spiral(at: Vec2, r: f32, turns: f32, from: f32, hand: f32) -> Vec<Vec2> {
    let n = (turns * 20.0).ceil() as i32;
    (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            at + Vec2::from_angle(from + hand * turns * TAU * (1.0 - t)) * r * (0.16 + 0.84 * t)
        })
        .collect()
}
/// Strokes (line, width) of a sign in a square from -1 to 1.
pub(super) fn strokes(m: Motif) -> Vec<(Vec<Vec2>, f32)> {
    let mut out: Vec<(Vec<Vec2>, f32)> = vec![];
    let both = |out: &mut Vec<(Vec<Vec2>, f32)>, p: &[[f32; 2]], w: f32, sub: usize| {
        for s in [1.0, -1.0f32] {
            let q: Vec<Vec2> = p.iter().map(|p| vec2(p[0] * s, p[1])).collect();
            out.push((if sub > 1 { smoothed(&q, sub) } else { q }, w));
        }
    };
    match m {
        Motif::Spiral => out.push((spiral(Vec2::ZERO, 0.9, 2.3, FRAC_PI_2, 1.0), 0.19)),
        Motif::Leaf => {
            both(&mut out, &[[0.0, -0.95], [0.34, -0.6], [0.6, -0.05], [0.42, 0.5], [0.0, 0.98]], 0.13, 3);
            out.push((vec![vec2(0.0, -0.98), vec2(0.0, 0.66)], 0.11));
            for y in [-0.5, -0.12, 0.26] {
                both(&mut out, &[[0.0, y], [0.2, y + 0.16], [0.4 - y.abs() * 0.15, y + 0.24]], 0.07, 1);
            }
        }
        Motif::Hand => {
            for (x, t, y) in [(-0.42, -0.56, 0.6), (-0.14, -0.19, 0.9), (0.14, 0.17, 0.95), (0.42, 0.52, 0.72)] {
                out.push((vec![vec2(x, -0.1), vec2((x + t) * 0.5, y * 0.5), vec2(t, y)], 0.23));
            }
            out.push((smoothed(&[vec2(0.34, -0.72), vec2(0.66, -0.42), vec2(0.97, 0.02)], 2), 0.23));
            out.push((smoothed(&[vec2(-0.47, -0.02), vec2(-0.5, -0.5), vec2(-0.26, -0.86), vec2(0.0, -0.94), vec2(0.26, -0.86), vec2(0.42, -0.55)], 2), 0.18));
            out.push((spiral(vec2(-0.02, -0.46), 0.27, 1.5, 0.3, 1.0), 0.1));
        }
        Motif::Jaguar => {
            both(&mut out, &[[0.3, 0.64], [0.44, 0.96], [0.76, 0.97], [0.86, 0.56]], 0.15, 2);
            both(&mut out, &[[0.0, 0.64], [0.3, 0.64]], 0.13, 1);
            both(&mut out, &[[0.86, 0.56], [0.96, 0.12], [0.84, -0.38], [0.52, -0.76], [0.0, -0.9]], 0.14, 2);
            both(&mut out, &[[0.1, 0.16], [0.22, 0.43], [0.56, 0.47], [0.74, 0.26]], 0.13, 2);
            let eye: Vec<[f32; 2]> = (0..=8).map(|k| (k as f32 * TAU / 8.0).sin_cos()).map(|(s, c)| [0.44 + c * 0.14, 0.17 + s * 0.11]).collect();
            both(&mut out, &eye, 0.08, 1);
            both(&mut out, &[[0.0, 0.3], [0.07, -0.02], [0.21, -0.14], [0.13, -0.27], [0.0, -0.28]], 0.11, 2);
            both(&mut out, &[[0.0, -0.28], [0.06, -0.44], [0.34, -0.47], [0.52, -0.28], [0.44, -0.1]], 0.1, 2);
            both(&mut out, &[[0.25, -0.45], [0.21, -0.74]], 0.13, 1);
            for p in [[0.68, -0.02], [0.72, -0.2], [0.6, -0.5]] {
                both(&mut out, &[p, [p[0] + 0.03, p[1] - 0.03]], 0.1, 1);
            }
        }
    }
    out
}

/// Rounded ridge along a line on a face. `high` stands out of it.
pub(super) fn ridge(g: &mut Buf, at: Map, line: &[Vec2], width: f32, high: f32, paint: Paint) {
    profile(g, at, line, width, high, paint, &[(-1.0, -0.3, 0.85), (-0.62, 0.82, 0.5), (0.0, 1.0, 0.0), (0.62, 0.82, -0.5), (1.0, -0.3, -0.85)]);
}
/// The same with half the triangles, for long friezes.
pub(super) fn crease(g: &mut Buf, at: Map, line: &[Vec2], width: f32, high: f32, paint: Paint) {
    profile(g, at, line, width, high, paint, &[(-1.0, -0.3, 0.8), (0.0, 1.0, 0.0), (1.0, -0.3, -0.8)]);
}
fn profile(g: &mut Buf, at: Map, line: &[Vec2], width: f32, high: f32, paint: Paint, cut: &[(f32, f32, f32)]) {
    let last = line.len() - 1;
    let way = |k: usize| (line[(k + 1).min(last)] - line[k.saturating_sub(1)]).normalize_or(Vec2::X);
    // Both ends are rounded off.
    let mut rows = vec![(line[0] - way(0) * width * 0.42, way(0), 0.35, 0.0)];
    rows.extend(line.iter().enumerate().map(|(k, p)| (*p, way(k), 1.0, 1.0)));
    rows.push((line[last] + way(last) * width * 0.42, way(last), 0.35, 0.0));
    let (base, scale, n) = (g.verts.len() as u32, g.uv_scale, cut.len() as u32);
    let mut flip = false;
    for (k, (p, d, wide, lift)) in rows.iter().enumerate() {
        let side = d.perp();
        let o = at(p.x, p.y, 0.0);
        let up = (at(p.x, p.y, 0.5) - o).normalize_or(Vec3::Y);
        let across = (at(p.x + side.x * 0.02, p.y + side.y * 0.02, 0.0) - o).normalize_or(Vec3::X);
        if k == 1 {
            let on = at(p.x + d.x * 0.02, p.y + d.y * 0.02, 0.0) - o;
            flip = on.cross(across).dot(up) < 0.0;
        }
        for (x, y, lean) in cut {
            let q = *p - side * *x * *wide * width * 0.5;
            let pos = at(q.x, q.y, high * (y * lift - (1.0 - lift) * 0.3));
            let nor = (up * (1.0 - lean.abs() * 0.6) + across * *lean).normalize();
            let c = paint(pos) * if *y < 0.0 { 0.62 } else { 1.0 };
            g.vert(pos, nor, box_uv(pos, up, scale), c, 0.0);
        }
    }
    for k in 0..rows.len() as u32 - 1 {
        for i in 0..n - 1 {
            let a = base + k * n + i;
            let (b, c, d) = (a + 1, a + n + 1, a + n);
            g.idx.extend(if flip { [a, c, b, a, d, c] } else { [a, b, c, a, c, d] });
        }
    }
}
/// Carves a sign into a face around `at`, `size` from its middle to its edge.
pub(super) fn relief(w: &mut Work, map: Map, motif: Motif, at: Vec2, size: f32, high: f32, paint: Paint) {
    for (line, width) in strokes(motif) {
        let line: Vec<Vec2> = line.iter().map(|p| at + *p * size).collect();
        ridge(w.buf(MASON), map, &line, width * size, high, paint);
    }
}
/// Running water: spirals one after another along a face from `u[0]` to `u[1]`, around the height `v`; `s` is half of its own height.
pub(super) fn scroll(w: &mut Work, map: Map, u: [f32; 2], v: f32, s: f32, high: f32, paint: Paint, seed: i32) {
    let long = u[1] - u[0];
    let n = (long / (s * 2.3)).round() as i32;
    for k in 0..n {
        let step = long / n as f32;
        let c = vec2(u[0] + (k as f32 + 0.5) * step, v);
        // Time has taken one here and there.
        if h(k, seed, 311) < 0.1 {
            continue;
        }
        crease(w.buf(MASON), map, &wave(c, s, step), s * 0.3, high, paint);
    }
}
/// One wave of the scroll: it rises from the foot of the one before and curls in.
pub(super) fn wave(c: Vec2, s: f32, step: f32) -> Vec<Vec2> {
    let mut p = vec![c + vec2(-step * 0.56, -s * 0.9), c + vec2(-step * 0.3, -s * 0.78)];
    p.extend((0..=22).map(|k| {
        let t = k as f32 / 22.0;
        c + vec2(step * 0.06, 0.0) + Vec2::from_angle(PI * 1.12 - t * TAU * 1.3) * s * (0.95 - 0.62 * t)
    }));
    p
}
/// Ribbon of small tiles along a line in a floor, flush with it. Two triangles for each tile.
pub(super) fn inlay(g: &mut Buf, at: Map, line: &[Vec2], width: f32, paint: Paint) {
    let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = (long / (width * 1.25).max(0.1)).round().max(1.0) as i32;
    let (mut k, mut left) = (0, 0.0);
    let mut walk = |u: f32| {
        while k + 2 < line.len() && u > left + line[k].distance(line[k + 1]) {
            left += line[k].distance(line[k + 1]);
            k += 1;
        }
        let d = line[k + 1] - line[k];
        let t = (u - left) / d.length().max(1e-5);
        let ahead = if k + 2 < line.len() { (line[k + 2] - line[k + 1]).normalize_or(d) } else { d.normalize_or(Vec2::X) };
        (line[k] + d * t, d.normalize_or(Vec2::X).lerp(ahead, t.clamp(0.0, 1.0) * 0.5).normalize_or(Vec2::X).perp() * width * 0.5)
    };
    let mut from = walk(0.0);
    let scale = g.uv_scale;
    for i in 1..=n {
        let to = walk(long * i as f32 / n as f32);
        let p = [from.0 - from.1, to.0 - to.1, to.0 + to.1, from.0 + from.1];
        let c = middle(&p);
        let e = (to.0 - from.0).normalize_or(Vec2::X) * 0.006;
        let q = [p[0] + e, p[1] - e, p[2] - e, p[3] + e];
        // Where the ribbon turns too sharply there is no room for a stone.
        if (q[1] - q[0]).dot(e) <= 0.0 || (q[2] - q[3]).dot(e) <= 0.0 {
            from = to;
            continue;
        }
        let roll = h((c.x * 90.0) as i32, (c.y * 90.0) as i32, i);
        from = to;
        if roll < 0.04 {
            continue;
        }
        let p = q.map(|q| at(q.x, q.y, 0.0));
        let n = (at(c.x, c.y, 0.5) - at(c.x, c.y, 0.0)).normalize_or(Vec3::Y);
        let old = g.tint;
        g.tint = old * paint(p[0]) * (0.84 + 0.2 * roll);
        g.quad(p, n, p.map(|p| box_uv(p, n, scale)), [1.0; 4]);
        g.tint = old;
    }
}
