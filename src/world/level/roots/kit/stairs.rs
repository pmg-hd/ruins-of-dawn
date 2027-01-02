//! Broad stairs of worn stones between ramped cheeks, straight and winding.
use super::{bond::*, ornament::*, stones::*, *};

/// What closes a stair at its side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Cheek {
    /// Nothing: the ends of the steps, down to the ground.
    Open,
    /// Ramp of stone, 0.55 m wide, that stands 0.3 m over the steps.
    Plain,
    /// The ramp rolls up into a volute at the foot of the stair.
    Volute,
    /// Head of a jaguar on a pedestal at the foot.
    Jaguar,
}
#[derive(Clone, Copy, Debug)]
pub(in crate::world::level) struct Stairs {
    pub ruin: f32,
    /// On the left and on the right of whoever climbs it. They stand outside the width of the steps.
    pub cheeks: [Cheek; 2],
    /// How far it reaches below its first step.
    pub foot: f32,
    pub seed: i32,
}
impl Stairs {
    pub(in crate::world::level) fn new(cheek: Cheek, ruin: f32, seed: i32) -> Self {
        Self { ruin, cheeks: [cheek; 2], foot: FOOTING, seed }
    }
}
/// Width of a cheek.
pub(in crate::world::level) const CHEEK: f32 = 0.55;
/// Length in plan of a comfortable stair for a rise.
pub(in crate::world::level) fn stair_run(rise: f32) -> f32 {
    (rise / 0.17).round().max(1.0) * 0.36
}

/// Stair between two points, which are the middle of its first and last edge, in either order. `width` is that of the steps. Where the way
/// is longer than the steps need, it gets landings.
pub(in crate::world::level) fn stairway(b: &mut Builder, from: Vec3, to: Vec3, width: f32, d: &Stairs) {
    let mut w = Work::default();
    stairway_into(&mut w, from, to, width, d);
    let (a, c) = (flat(from), flat(to));
    b.footprints.push(Footprint { center: (a + c) * 0.5, half: vec2(width * 0.5 + CHEEK, a.distance(c) * 0.5), yaw: dir_yaw((to - from).with_y(0.0)), y: from.y.min(to.y) });
    w.done(b);
}
pub(super) fn stairway_into(w: &mut Work, from: Vec3, to: Vec3, width: f32, d: &Stairs) {
    let (a, c) = if from.y < to.y { (from, to) } else { (to, from) };
    let on = (flat(c) - flat(a)).normalize_or(Vec2::Y);
    let right = on.perp();
    let at = |v: f32, x: f32| flat(a) + on * v + right * x;
    flight(w, &at, flat(a).distance(flat(c)), width, [a.y, c.y], 0.0, d);
}
/// Stair around `center`, between the radii `r0` and `r1`, that climbs from the bearing `a0` at `y0` to `a1` at `y1`. It is solid down to
/// the ground at `y0`.
pub(in crate::world::level) fn winding(b: &mut Builder, center: Vec2, [r0, r1]: [f32; 2], [y0, y1]: [f32; 2], [a0, a1]: [f32; 2], d: &Stairs) {
    let w = winding_into(center, [r0, r1], [y0, y1], [a0, a1], d);
    let (mid, s) = ((r0 + r1) * 0.5, if a1 > a0 { 1.0 } else { -1.0 });
    let run = mid * (a1 - a0).abs();
    let at = |v: f32, x: f32| {
        let a = a0 + s * v / mid;
        center + vec2(a.sin(), a.cos()) * (mid + x * s)
    };
    for k in 0..(run / 1.5).ceil() as i32 {
        let p = at((k as f32 + 0.5) * 1.5, 0.0);
        b.footprints.push(Footprint { center: p, half: vec2((r1 - r0) * 0.5 + 0.3, 1.0), yaw: a0 + s * (k as f32 + 0.5) * 1.5 / mid, y: y0 });
    }
    w.done(b);
}
pub(super) fn winding_into(center: Vec2, [r0, r1]: [f32; 2], [y0, y1]: [f32; 2], [a0, a1]: [f32; 2], d: &Stairs) -> Work {
    let mut w = Work::default();
    let (mid, s) = ((r0 + r1) * 0.5, if a1 > a0 { 1.0 } else { -1.0 });
    let at = |v: f32, x: f32| {
        let a = a0 + s * v / mid;
        center + vec2(a.sin(), a.cos()) * (mid + x * s)
    };
    flight(&mut w, &at, mid * (a1 - a0).abs(), r1 - r0, [y0, y1], (a1 - a0).abs(), d);
    w
}

/// Steps along any way: `at` gives the place at a distance along it and to the right of it.
fn flight(w: &mut Work, at: &dyn Fn(f32, f32) -> Vec2, run: f32, width: f32, [y0, y1]: [f32; 2], bend: f32, d: &Stairs) {
    let rise = y1 - y0;
    let n = (rise / 0.17).round().max(1.0) as i32;
    let riser = rise / n as f32;
    // Landings take up what the steps do not need.
    let spare = run - 0.42 * n as f32;
    let rests = if spare > 0.0 { (spare / 1.9).ceil() as i32 } else { 0 };
    let rest = if rests > 0 { (run - 0.37 * n as f32) / rests as f32 } else { 0.0 };
    let tread = (run - rest * rests as f32) / n as f32;
    let mut steps = vec![];
    let mut v = 0.0;
    for k in 0..n {
        let wide = tread + if (1..=rests).any(|r| (n * r / (rests + 1)).max(1) - 1 == k) { rest } else { 0.0 };
        steps.push((v, v + wide, y0 + riser * (k + 1) as f32));
        v += wide;
    }
    let half = width * 0.5;
    let age = Age { soil: y0, moss: 0.5 };
    let cols = |long: f32| ((bend * long / run / 0.15).ceil() as usize).max(1);
    let blocks = (width / 1.25).round().max(1.0) as i32;
    for (k, (v0, v1, y)) in steps.iter().copied().enumerate() {
        let k = k as i32;
        let top = |u: f32, v: f32, l: f32| up(at(v, u), y + l);
        let front = |u: f32, h: f32, l: f32| up(at(v0 - l, u), h);
        let joint = |i: i32| if i == 0 { -half } else if i == blocks { half } else { -half + width * (i as f32 + (h(i, k, d.seed) - 0.5) * 0.55) / blocks as f32 };
        for i in 0..blocks {
            let (u0, u1) = (joint(i), joint(i + 1));
            let roll = |s: i32| h(i + d.seed * 5, k, s);
            let tone = stone_tone(roll(1), 0.75) * (0.95 + 0.08 * roll(2));
            // Feet have polished the middle; moss keeps to the corners.
            let paint = |p: Vec3| {
                let side = ((flat(p) - at((v0 + v1) * 0.5, 0.0)).length() / half).min(1.0);
                let base = age.on(p, tone);
                base.lerp(vec3(0.5, 0.58, 0.36) * (0.8 + 0.3 * roll(3)), terrain::smooth(0.55, 1.0, side) * (0.25 + 0.5 * d.ruin) * roll(4)) * (1.0 + 0.05 * (1.0 - side))
            };
            let cut = Cut { joint: 0.024, bevel: 0.026, lift: (roll(5) - 0.5) * 0.008, sink: 0.032, tilt: vec2((roll(6) - 0.5) * 0.01, 0.0) };
            let chip = if roll(7) < 0.12 + 0.5 * d.ruin { 0.05 + 0.1 * roll(8) } else { 0.0 };
            let (a, c) = (v0 - 0.018, v1 + 0.004);
            if chip > 0.0 && cols(v1 - v0) == 1 {
                let poly = if roll(9) < 0.5 { vec![vec2(u0 + chip * 1.5, a), vec2(u1, a), vec2(u1, c), vec2(u0, c), vec2(u0, a + chip)] } else { vec![vec2(u0, a), vec2(u1 - chip * 1.5, a), vec2(u1, a + chip), vec2(u1, c), vec2(u0, c)] };
                slab(w.buf(MASON), &top, &poly, cut, &paint);
            } else {
                let on = |v: f32, u: f32, l: f32| top(u, v, l);
                if bend > 0.0 {
                    cushion(w.buf(MASON), &on, [a, c, u0, u1], cols(v1 - v0).max(2), cut, &paint);
                } else {
                    cushion(w.buf(MASON), &top, [u0, u1, a, c], 1, cut, &paint);
                }
            }
            let under = |p: Vec3| age.on(p, tone * 0.88);
            cushion(w.buf(MASON), &front, [u0, u1, y - riser - 0.02, y - 0.02], 1, Cut { joint: 0.022, bevel: 0.02, sink: 0.026, ..Cut::WALL }, &under);
        }
        // Bed and collision: tread and riser.
        let n = cols(v1 - v0);
        let vs: Vec<f32> = (0..=n).map(|i| v0 + (v1 - v0) * i as f32 / n as f32).collect();
        let long = |v: f32, u: f32, l: f32| top(u, v, l);
        strip(&mut w.hull, &long, &vs, [-half, half], 0.0, &|_| Vec3::ONE);
        strip(&mut w.hull, &front, &[-half, half], [y - riser - if k == 0 { d.foot } else { 0.0 }, y], 0.0, &|_| Vec3::ONE);
        strip(w.buf(MASON), &long, &vs, [-half, half], -UNDER, &|p| age.on(p, BED));
        strip(w.buf(MASON), &front, &[-half, half], [y - riser - 0.03, y - 0.04], -UNDER, &|p| age.on(p, BED));
        if h(k, d.seed, 91) < 0.08 + 0.35 * d.ruin {
            let s = if h(k, d.seed, 92) < 0.5 { -1.0 } else { 1.0 };
            weed(w, up(at(v1 - 0.03, s * half * (0.55 + 0.42 * h(k, d.seed, 93))), y - 0.01), 0.14 + 0.16 * h(k, d.seed, 94), k + d.seed * 9);
        }
        for s in [-1.0, 1.0] {
            if d.cheeks[(s > 0.0) as usize] != Cheek::Open {
                continue;
            }
            let side = |v: f32, h: f32, l: f32| up(at(v, s * (half + l)), h);
            strip(&mut w.hull, &side, &vs, [y0 - d.foot, y], 0.0, &|_| Vec3::ONE);
            strip(w.buf(MASON), &side, &vs, [y0 - d.foot, y - UNDER], -UNDER, &|p| age.on(p, BED));
        }
    }
    for (i, s) in [-1.0, 1.0f32].into_iter().enumerate() {
        if d.cheeks[i] == Cheek::Open {
            // The masonry under the steps.
            let under = |v: f32| steps.iter().find(|t| v <= t.1).map_or(y1, |t| t.2);
            let side = |v: f32, h: f32, l: f32| up(at(v, s * (half + l)), h);
            courses_under(w, &side, [0.0, run], y0 - d.foot, &under, bend / run, age, d.seed + i as i32);
        } else {
            cheek(w, at, &steps, run, s, half, [y0, y1], bend, d.cheeks[i], age, d.seed + i as i32);
        }
    }
}
/// Courses of stones on a face whose top follows `top`.
fn courses_under(w: &mut Work, map: Map, v: [f32; 2], low: f32, top: &dyn Fn(f32) -> f32, bend: f32, age: Age, seed: i32) {
    let high = (0..=40).map(|k| top(v[0] + (v[1] - v[0]) * k as f32 / 40.0)).fold(f32::MIN, f32::max);
    let n = ((high - low) / 0.45).ceil() as i32;
    for k in 0..n {
        let (a, c) = (low + 0.45 * k as f32, low + 0.45 * (k + 1) as f32);
        let mut x = v[0] - h(k, seed, 1) * 0.7;
        let mut i = 0;
        while x < v[1] {
            let long = (0.65 + 0.7 * h(i, k, seed + 1)).min(0.13 / bend.max(1e-3));
            let poly: Vec<Vec2> = [vec2(x, a), vec2(x + long, a), vec2(x + long, c), vec2(x, c)].into_iter().map(|p| vec2(p.x.clamp(v[0], v[1]), p.y)).collect();
            let poly = clip(&poly, |p| top(p.x) - p.y);
            let tone = stone_tone(h(i, k, seed + 2), 0.8);
            if poly.len() > 2 {
                slab(w.buf(MASON), map, &poly, Cut { lift: (h(i, k, seed + 3) - 0.5) * 0.014, ..Cut::WALL }, &|p| age.on(p, tone));
            }
            x += long;
            i += 1;
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn cheek(w: &mut Work, at: &dyn Fn(f32, f32) -> Vec2, steps: &[(f32, f32, f32)], run: f32, s: f32, half: f32, [y0, y1]: [f32; 2], bend: f32, kind: Cheek, age: Age, seed: i32) {
    const OVER: f32 = 0.3;
    // Its top runs over the edges of the steps, level at the landings.
    let mut line = vec![vec2(-0.5, steps[0].2 + OVER - 0.1)];
    for (k, t) in steps.iter().enumerate() {
        let before = k.checked_sub(1).map(|p| steps[p]);
        let usual = steps[0].1 - steps[0].0;
        if let Some(b) = before.filter(|b| b.1 - b.0 > usual.min(0.45) + 0.05) {
            line.push(vec2(b.0 + 0.1, b.2 + OVER));
            line.push(vec2(t.0 - 0.1, b.2 + OVER));
        }
    }
    line.push(vec2(run - 0.15, y1 + OVER));
    line.push(vec2(run + 0.3, y1 + OVER));
    let top = |v: f32| {
        let k = line.partition_point(|p| p.x <= v).clamp(1, line.len() - 1);
        let (a, c) = (line[k - 1], line[k]);
        a.y + (c.y - a.y) * ((v - a.x) / (c.x - a.x).max(1e-4)).clamp(0.0, 1.0)
    };
    let ends = [line[0].x, line[line.len() - 1].x];
    let mut vs: Vec<f32> = line.iter().map(|p| p.x).collect();
    let n = (((ends[1] - ends[0]) * bend / run / 0.15).ceil() as i32).max(1);
    vs.extend((1..n).map(|k| ends[0] + (ends[1] - ends[0]) * k as f32 / n as f32));
    vs.sort_by(f32::total_cmp);
    vs.dedup_by(|a, b| (*a - *b).abs() < 0.02);
    let low = y0 - FOOTING;
    let (inner, outer) = (half, half + CHEEK);
    for (x, face) in [(inner, -1.0), (outer, 1.0)] {
        let side = |v: f32, h: f32, l: f32| up(at(v, s * (x + face * l)), h);
        for v in vs.windows(2) {
            let p = [side(v[0], low, 0.0), side(v[1], low, 0.0), side(v[1], top(v[1]), 0.0), side(v[0], top(v[0]), 0.0)];
            let n = (side(v[0], low, 1.0) - side(v[0], low, 0.0)).normalize();
            quad(&mut w.hull, p, n);
            let q = [side(v[0], low, -UNDER), side(v[1], low, -UNDER), side(v[1], top(v[1]) - 0.05, -UNDER), side(v[0], top(v[0]) - 0.05, -UNDER)];
            let g = w.tinted(MASON, age.on((q[0] + q[2]) * 0.5, BED));
            quad(g, q, n);
            g.tint = Vec3::ONE;
        }
        let under = |v: f32| top(v) - 0.13;
        if face > 0.0 {
            courses_under(w, &side, ends, low, &under, bend / run, age, seed);
        } else {
            // Only what shows over the steps.
            let m = ((ends[1] - ends[0]) / 0.9).ceil() as i32;
            for k in 0..m {
                let (a, c) = (ends[0] + (ends[1] - ends[0]) * k as f32 / m as f32, ends[0] + (ends[1] - ends[0]) * (k + 1) as f32 / m as f32);
                let tone = stone_tone(h(k, seed, 51), 0.7);
                slab(w.buf(MASON), &side, &[vec2(a, under(a) - 0.55), vec2(c, under(c) - 0.55), vec2(c, under(c)), vec2(a, under(a))], Cut { sink: 0.03, ..Cut::WALL }, &|p| age.on(p, tone));
            }
        }
    }
    let mid = s * (inner + outer) * 0.5;
    let wide = CHEEK * 0.5;
    let lid = |v: f32, x: f32, l: f32| up(at(v, mid + x), top(v) + l);
    strip(&mut w.hull, &lid, &vs, [-wide, wide], 0.0, &|_| Vec3::ONE);
    let m = (((ends[1] - ends[0]) / 1.15).round() as i32).max(1);
    for k in 0..m {
        let joint = |k: i32| ends[0] + (ends[1] - ends[0]) * (k as f32 + if k == 0 || k == m { 0.0 } else { (h(k, seed, 61) - 0.5) * 0.4 }) / m as f32;
        let (a, c) = (joint(k), joint(k + 1));
        let tone = stone_tone(h(k, seed, 62), 0.6) * vec3(1.0, 0.985, 0.95);
        // Bends of the top are followed with more columns.
        let cols = ((c - a) / 0.3).ceil() as usize;
        let paint = |p: Vec3| age.on(p, tone);
        cushion(w.buf(MASON), &lid, [a, c, -wide - 0.03, wide + 0.03], cols, Cut { lift: 0.0, bevel: 0.03, ..Cut::WALL }, &paint);
        for f in [-1.0, 1.0] {
            let edge = |v: f32, h: f32, l: f32| up(at(v, mid + f * (wide + 0.03 + l)), top(v) + h);
            cushion(w.buf(MASON), &edge, [a, c, -0.16, -0.018], cols, Cut { sink: 0.03, bevel: 0.02, ..Cut::WALL }, &paint);
        }
    }
    for (v, d) in [(ends[0], -1.0), (ends[1], 1.0)] {
        let face = |x: f32, h: f32, l: f32| up(at(v + d * l, mid + x), h);
        strip(&mut w.hull, &face, &[-wide, wide], [low, top(v)], 0.0, &|_| Vec3::ONE);
        let n = ((top(v) - low) / 0.5).round().max(1.0) as i32;
        for k in 0..n {
            let y = |k: i32| low + (top(v) - low) * k as f32 / n as f32;
            cushion(w.buf(MASON), &face, [-wide, wide, y(k), y(k + 1) - 0.002], 1, Cut::WALL, &|p| age.on(p, stone_tone(h(k, seed, 64), 0.7)));
        }
    }
    let (p, q) = (at(ends[0], mid), at(ends[0] - 0.1, mid));
    let out = (q - p).normalize_or(Vec2::Y);
    let yaw = dir_yaw(up(out, 0.0));
    match kind {
        Cheek::Volute => volute(w, Frame3::yaw(up(p + out * 0.12, y0 + 0.44), yaw), 0.5, CHEEK + 0.1, age),
        Cheek::Jaguar => {
            let c = p + out * 0.42;
            let high = top(ends[0]) - y0 + 0.16;
            pedestal(w, up(c, y0), yaw, 0.5, high, age);
            jaguar(w, Frame3::yaw(up(c, y0 + high + 0.42), yaw), 0.5, age);
        }
        _ => {}
    }
}
