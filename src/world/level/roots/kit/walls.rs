//! Walls, terraces, pillars, arches and balustrades.
use super::{bond::*, figures::*, floors::pave_into, ornament::guard, stones::*, *};

/// Plan of the top of an opening.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::world::level) enum Head {
    /// Straight lintel.
    Flat,
    /// Lintel with round corners.
    Soft,
    /// Half circle of wedge stones.
    Arch,
    /// Courses that step together until they meet.
    Corbel,
}
/// Door, window or niche. `along` is its middle, in metres from the start of the wall; `sill` and `head` are heights above its foot.
#[derive(Clone, Copy, Debug)]
pub(in crate::world::level) struct Opening {
    pub along: f32,
    pub width: f32,
    pub sill: f32,
    pub head: f32,
    pub shape: Head,
}
impl Opening {
    pub(in crate::world::level) fn door(along: f32) -> Self {
        Self { along, width: 1.5, sill: 0.0, head: 2.5, shape: Head::Soft }
    }
    pub(in crate::world::level) fn window(along: f32) -> Self {
        Self { along, width: 0.9, sill: 1.1, head: 2.3, shape: Head::Soft }
    }
}
/// Width of the stones that frame an opening, and height of its lintel.
pub(super) const JAMB: f32 = 0.3;
pub(super) const LINTEL: f32 = 0.44;
const SILL: f32 = 0.2;

pub(super) fn hole(o: &Opening, y: f32) -> Hole {
    Hole { u: [o.along - o.width * 0.5 - JAMB, o.along + o.width * 0.5 + JAMB], y: [y + o.sill - if o.sill > 0.0 { SILL } else { 0.0 }, y + o.head + LINTEL], frame: 1.0 }
}
/// Moves the upper and lower ends of openings to the nearest joint of the courses, so that no gap is left between a frame and the wall.
pub(super) fn fitted(bands: &[Band], mut holes: Vec<Hole>) -> Vec<Hole> {
    let mut cuts: Vec<f32> = bands.iter().flat_map(|b| b.y).collect();
    for hole in &mut holes {
        for y in &mut hole.y {
            match cuts.iter().find(|c| (**c - *y).abs() <= 0.125) {
                Some(c) => *y = *c,
                None => cuts.push(*y),
            }
        }
    }
    holes
}
/// The stones around an opening, through the whole wall. `f` is at the foot of the wall in the middle of the opening, looking out of it.
pub(super) fn surround(w: &mut Work, f: Frame3, o: &Opening, hole: &Hole, [back, front]: [f32; 2], tint: Vec3, age: Age) {
    let (a, top) = (o.width * 0.5, hole.y[1] - f.at.y);
    let (b, sill, low) = (a + JAMB, o.sill, hole.y[0] - f.at.y);
    let seed = (f.at.x * 7.0 + f.at.z * 13.0 + o.along * 3.0) as i32;
    let mut n = 0;
    let mut put = |poly: &[Vec2], out: f32| {
        n += 1;
        let tone = stone_tone(h(seed, n, 3), 0.7) * tint;
        // Alternating blocks stand out a little.
        let z = [back - out - 0.012 * (n % 2) as f32, front + out + 0.012 * (n % 2) as f32];
        block(w, MASON, f, poly, z, 0.03, &|p| age.on(p, tone));
    };
    let r = match o.shape {
        Head::Flat | Head::Corbel => 0.0,
        Head::Soft => (a * 0.8).min(0.42),
        Head::Arch => a,
    };
    let spring = match o.shape {
        Head::Corbel => o.head - (a * 1.25).min((o.head - sill) * 0.45),
        _ => o.head - r,
    };
    let high = spring - sill;
    let courses = (high / 0.72).round().max(1.0) as i32;
    for k in 0..courses {
        let (y0, y1) = (sill + high * k as f32 / courses as f32, sill + high * (k + 1) as f32 / courses as f32);
        for s in [-1.0, 1.0f32] {
            let (x0, x1) = ((s * a).min(s * b), (s * a).max(s * b));
            put(&[vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)], 0.0);
        }
    }
    match o.shape {
        Head::Flat => put(&[vec2(-b, spring), vec2(b, spring), vec2(b, top), vec2(-b, top)], 0.03),
        Head::Corbel => {
            let steps = 4;
            let (rise, close) = ((o.head - spring) / steps as f32, a * 0.84);
            for k in 0..steps {
                let y = [spring + rise * k as f32, spring + rise * (k + 1) as f32];
                let x = [a - close * (k as f32 / steps as f32).powf(1.25), a - close * ((k as f32 + 1.0) / steps as f32).powf(1.25)];
                // Each course reaches over the one below and its edge is cut back.
                let low = x[0] - (x[0] - x[1]) * 0.45;
                put(&[vec2(low, y[0]), vec2(b, y[0]), vec2(b, y[1]), vec2(x[1], y[1])], 0.0);
                put(&[vec2(-b, y[0]), vec2(-low, y[0]), vec2(-x[1], y[1]), vec2(-b, y[1])], 0.0);
            }
            put(&[vec2(-b, o.head), vec2(b, o.head), vec2(b, top), vec2(-b, top)], 0.03);
        }
        Head::Soft | Head::Arch => {
            let parts = if o.shape == Head::Arch { 4 } else { 2 };
            let c = vec2(a - r, spring);
            // Where a joint meets the outer edge of the frame.
            let rim = |t: f32| {
                let d = Vec2::from_angle(t);
                let (x, y) = ((b - c.x) / d.x.max(1e-4), (top - c.y) / d.y.max(1e-4));
                c + d * x.min(y)
            };
            for k in 0..parts {
                let (t0, t1) = (FRAC_PI_2 * k as f32 / parts as f32, FRAC_PI_2 * (k + 1) as f32 / parts as f32);
                let (p0, pm, p1) = (c + Vec2::from_angle(t0) * r, c + Vec2::from_angle((t0 + t1) * 0.5) * r, c + Vec2::from_angle(t1) * r);
                let (q0, q1) = (rim(t0), rim(t1));
                // The intrados is hollow: two convex halves.
                let qm = if q0.x > b - 1e-3 && q1.y > top - 1e-3 && (q0.y < top - 1e-3) && (q1.x < b - 1e-3) { vec2(b, top) } else { (q0 + q1) * 0.5 };
                for s in [1.0, -1.0f32] {
                    let m = |p: Vec2| vec2(p.x * s, p.y);
                    let halves = if parts == 4 { vec![vec![p0, q0, qm, q1, p1]] } else { vec![vec![p0, q0, qm, pm], vec![pm, qm, q1, p1]] };
                    for mut poly in halves {
                        poly = poly.into_iter().map(m).collect();
                        if s < 0.0 {
                            poly.reverse();
                        }
                        put(&poly, if parts == 4 { 0.0 } else { 0.015 });
                    }
                }
            }
            if o.shape == Head::Soft {
                let c = a - r;
                put(&[vec2(-c, o.head), vec2(c, o.head), vec2(c, top), vec2(-c, top)], 0.03);
            } else {
                // Keystone in front of the joint at the crown.
                let k = 0.17;
                put(&[vec2(-k * 0.7, o.head - 0.07), vec2(k * 0.7, o.head - 0.07), vec2(k, top + 0.05), vec2(-k, top + 0.05)], 0.07);
            }
        }
    }
    if sill > 0.0 {
        put(&[vec2(-b, low), vec2(b, low), vec2(b, sill), vec2(-b, sill)], 0.07);
    }
}

/// How the top of a wall ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::world::level) enum Top {
    /// Course of large slabs that stand out on both sides.
    Coping,
    Plain,
    /// Worn away by up to so many metres, in steps of a course.
    Broken(f32),
}
/// Coat of paint: a darker base up to `dado` metres, a line above it, and the wall.
#[derive(Clone, Copy, Debug)]
pub(in crate::world::level) struct Paintwork {
    pub wall: Vec3,
    pub base: Vec3,
    pub line: Vec3,
    pub dado: f32,
    /// 0..1: how much of the plaster is left.
    pub left: f32,
}
impl Paintwork {
    pub(in crate::world::level) const RED: Self = Self { wall: LIMEWASH, base: TERRACOTTA, line: OCHRE, dado: 1.05, left: 0.5 };
    pub(in crate::world::level) const BLUE: Self = Self { wall: BONE, base: TURQUOISE, line: TERRACOTTA, dado: 0.95, left: 0.5 };
    pub(in crate::world::level) const GOLD: Self = Self { wall: OCHRE, base: TERRACOTTA, line: TURQUOISE, dado: 1.1, left: 0.5 };
    pub(super) fn hue(&self, y: f32) -> Vec3 {
        if y < self.dado {
            self.base
        } else if y < self.dado + 0.1 {
            self.line
        } else {
            self.wall
        }
    }
    /// Where the plaster is still on: metres in, about.
    pub(super) fn mask(&self, p: Vec3, salt: f32) -> f32 {
        let n = terrain::noise(p * vec3(0.52, 0.62, 0.52) + Vec3::splat(salt)) * 0.7 + terrain::noise(p * 1.5 + Vec3::splat(salt * 1.7)) * 0.3;
        n + (self.left * 2.0 - 1.0) * 0.72
    }
}

/// Everything about a wall but its plan. `Wall::default()` is a plain dressed wall.
#[derive(Clone, Debug)]
pub(in crate::world::level) struct Wall {
    /// Distance between its faces at the top.
    pub thick: f32,
    /// How much each face leans back: metres for each metre of height.
    pub batter: f32,
    /// Height of a course of stones.
    pub course: f32,
    pub top: Top,
    /// Wider course at the foot.
    pub plinth: bool,
    pub paint: Option<Paintwork>,
    pub openings: Vec<Opening>,
    /// 0..1: how far the stones have moved and worn.
    pub rough: f32,
    pub moss: f32,
    /// Nobody ever sees its back, so that is not drawn.
    pub hollow: bool,
    pub seed: i32,
}
impl Default for Wall {
    fn default() -> Self {
        Self { thick: 0.7, batter: 0.0, course: 0.5, top: Top::Coping, plinth: true, paint: None, openings: vec![], rough: 0.8, moss: 0.8, hollow: false, seed: 1 }
    }
}
/// Straight wall between two points in plan, from the ground at `y0` to its top at `y1`. Its front is on the right of whoever goes from
/// `a` to `c`.
pub(in crate::world::level) fn wall(b: &mut Builder, a: Vec2, c: Vec2, y0: f32, y1: f32, d: &Wall) {
    wall_along(b, &Line::new(&[a, c], 0.0, false), y0, y1, d);
}
/// The same along any line, which runs through its middle.
pub(in crate::world::level) fn wall_along(b: &mut Builder, line: &Line, y0: f32, y1: f32, d: &Wall) {
    let mut w = Work::default();
    wall_into(&mut w, line, y0, y1, d);
    let n = (line.len() / 2.0).ceil() as i32;
    for k in 0..n {
        let (p, out) = line.eval((k as f32 + 0.5) * line.len() / n as f32);
        guard(b, up(p, y0), vec2(line.len() / n as f32 * 0.5, d.thick * 0.5), dir_yaw(up(out, 0.0)));
    }
    w.done(b);
}
pub(super) fn wall_into(w: &mut Work, line: &Line, y0: f32, y1: f32, d: &Wall) {
    let age = Age { soil: y0, moss: d.moss };
    let t = d.thick * 0.5;
    let out = |y: f32| t + d.batter * (y1 - y).max(0.0);
    let plain = Band { y: [0.0; 2], front: [t; 2], back: [t; 2], course: d.course, long: d.course * 2.1, tint: Vec3::ONE, rough: d.rough };
    let mut bands = vec![];
    let foot = y0 - FOOTING * 0.6;
    let coping = if d.top == Top::Coping { 0.2 } else { 0.0 };
    let base = if d.plinth && y1 - y0 > 1.6 { 0.42 } else { 0.0 };
    if base > 0.0 {
        let o = out(y0) + 0.07;
        bands.push(Band { y: [foot, y0 + base], front: [o + 0.03, o], back: [o + 0.03, o], course: 0.5, long: 1.5, tint: vec3(0.96, 0.95, 0.93), ..plain });
    }
    let low = if base > 0.0 { y0 + base } else { foot };
    let o = [out(low), out(y1 - coping)];
    bands.push(Band { y: [low, y1 - coping], front: o, back: o, ..plain });
    if coping > 0.0 {
        let o = [t + 0.05, t + 0.07];
        bands.push(Band { y: [y1 - coping, y1], front: o, back: o, course: coping, long: 1.35, tint: vec3(1.0, 0.99, 0.95), rough: d.rough * 0.8 });
    }
    let long = line.len();
    let holes: Vec<Hole> = d.openings.iter().map(|o| hole(o, y0)).collect();
    let holes = fitted(&bands, holes);
    let broken = |u: f32| {
        let Top::Broken(deep) = d.top else { return y1 };
        let p = up(line.eval(u).0, y0 * 0.1 + d.seed as f32 * 3.3);
        let n = terrain::noise(p * vec3(0.31, 1.0, 0.31)) * 0.5 + 0.5 + terrain::noise(p * vec3(1.1, 1.0, 1.1)) * 0.2;
        let held = d.openings.iter().filter(|o| (o.along - u).abs() < o.width * 0.5 + 0.9).map(|o| y0 + o.head + LINTEL + 0.1).fold(f32::MIN, f32::max);
        (y1 - deep * terrain::smooth(0.25, 0.95, n)).max(held.min(y1))
    };
    let side = |o: f32, s: f32| {
        move |u: f32, y: f32, l: f32| {
            up(line.shift(u, s * (o + d.batter * (y1 - y).max(0.0))) + line.eval(u).1 * s * l, y)
        }
    };
    let top: &dyn Fn(f32) -> f32 = &broken;
    let top = matches!(d.top, Top::Broken(_)).then_some(top);
    let bond = Bond { line, bands: &bands, top, holes: &holes, blind: d.hollow, cover: [None, None], age, seed: d.seed };
    let crest = bond.skyline();
    let crest = &crest;
    let cover = d.paint.map(|paint| {
        [1.0, -1.0].map(|s| {
            let holes = holes.clone();
            let on = side(t, s);
            move |u: f32, y: f32| {
                let edge = (crest(u) - if top.is_none() { coping } else { 0.0 } - 0.05 - y).min(u - 0.08).min(long - 0.08 - u).min(y - low - 0.01);
                let clear = holes.iter().map(|h| outside(h, u, y)).fold(f32::MAX, f32::min) - 0.05;
                paint.mask(on(u, y, 0.0), 11.0 * s + d.seed as f32).min(edge * 2.0).min(clear * 2.0)
            }
        })
    });
    let masks = cover.as_ref().map(|c| [Some(&c[0] as Mask), Some(&c[1] as Mask)]).unwrap_or([None, None]);
    Bond { cover: masks, ..bond }.build(w);
    if let Some(paint) = d.paint {
        for (k, s) in [1.0, -1.0].into_iter().enumerate().take(if d.hollow { 1 } else { 2 }) {
            let at = side(t, s);
            let us = grid(0.0, long, 0.38, &line.knots(0.0, long));
            let vs = grid(low, y1 - coping, 0.38, &[y0 + paint.dado, y0 + paint.dado + 0.1]);
            plaster(w, &at, &us, &vs, masks[k].unwrap(), 0.026, &|_, y| paint.hue(y - y0), age);
        }
    }
    for (o, hole) in d.openings.iter().zip(&holes) {
        let (p, n) = line.eval(o.along);
        let f = Frame3::yaw(up(p, y0), dir_yaw(up(n, 0.0)));
        let deep = out(y0 + o.sill) + if o.sill < base { 0.13 } else { 0.05 };
        surround(w, f, o, hole, [-deep, deep], Vec3::ONE, age);
    }
}
/// Distance of a place on a wall from an opening in it; negative inside.
pub(super) fn outside(h: &Hole, u: f32, y: f32) -> f32 {
    let d = vec2((h.u[0] - u).max(u - h.u[1]), (h.y[0] - y).max(y - h.y[1]));
    if d.x > 0.0 && d.y > 0.0 { d.length() } else { d.max_element() }
}

/// Wall that holds a terrace: battered, in two or three tiers with a recessed panel, and a cornice whose top is the edge of the terrace.
/// `line` is the edge in plan; its front looks down. The earth behind starts 0.55 m in from the edge.
pub(in crate::world::level) fn terrace_wall(b: &mut Builder, line: &Line, y0: f32, y1: f32, seed: i32) {
    let mut w = Work::default();
    terrace_into(&mut w, line, y0, y1, seed);
    w.done(b);
}
/// Solid platform: a terrace wall all around an area and its floor on top, at `y1`. The cornice is the border of the floor.
pub(in crate::world::level) fn platform(b: &mut Builder, shape: &Plan, y0: f32, y1: f32, floor: &Paving) {
    let mut w = Work::default();
    platform_into(&mut w, shape, y0, y1, floor);
    b.footprints.extend(super::floors::footprints(shape, y0));
    w.done(b);
}
pub(super) fn platform_into(w: &mut Work, shape: &Plan, y0: f32, y1: f32, floor: &Paving) {
    for line in shape.borders() {
        terrace_into(w, &line, y0, y1, floor.seed);
    }
    pave_into(w, &shape.shrunk(0.55), y1, &Paving { rim: Rim::Cut, ..floor.clone() }, 0.3);
}
fn terrace_into(w: &mut Work, line: &Line, y0: f32, y1: f32, seed: i32) {
    let rise = y1 - y0;
    let age = Age { soil: y0, moss: 1.0 };
    let band = |y: [f32; 2], o: [f32; 2], course: f32, long: f32, tint: Vec3| Band { y, front: o, back: [0.55; 2], course, long, tint, rough: 0.85 };
    let foot = y0 - FOOTING;
    let white = Vec3::ONE;
    let mut bands = vec![];
    // Each tier: sloping base, then a panel between frames.
    let tiers = (rise / 4.2).round().max(1.0) as i32;
    let high = rise / tiers as f32;
    let step = if tiers > 1 { 0.22 } else { 0.0 };
    for t in 0..tiers {
        let (lo, hi) = (y0 + high * t as f32, y0 + high * (t + 1) as f32);
        let back = -0.16 + step * (tiers - 1 - t) as f32;
        let low = if t == 0 { foot } else { lo };
        if high < 2.0 {
            bands.push(band([low, hi - 0.22], [back + 0.12 * (hi - low), back], 0.48, 1.05, white));
        } else {
            let mid = lo + high * 0.42;
            bands.push(band([low, mid], [back + 0.05 + 0.15 * (mid - low), back + 0.05], 0.52, 1.15, white));
            bands.push(band([mid, mid + 0.2], [back + 0.13; 2], 0.2, 1.3, vec3(1.0, 0.98, 0.94)));
            bands.push(band([mid + 0.2, hi - 0.46], [back; 2], 0.4, 0.8, vec3(0.97, 0.93, 0.86)));
            bands.push(band([hi - 0.46, hi - 0.22], [back + 0.1, back + 0.13], 0.24, 1.3, white));
        }
        let lip = back + 0.16;
        bands.push(band([hi - 0.22, hi], [lip - 0.03, lip], 0.22, 1.25, vec3(1.0, 0.99, 0.95)));
    }
    Bond { line, bands: &bands, top: None, holes: &[], blind: true, cover: [None, None], age, seed }.build(w);
    // A frieze of water in the panel of the highest tier.
    if high >= 2.6 {
        let (lo, hi) = (y1 - high * 0.58 + 0.2, y1 - 0.46);
        let at = |u: f32, v: f32, l: f32| {
            let (p, n) = line.eval(u);
            up(p + n * (l - 0.16), v)
        };
        let (y, s) = ((lo + hi) * 0.5, ((hi - lo) * 0.34).min(0.42));
        scroll(w, &at, [0.3, line.len() - 0.3], y, s, 0.055, &|p| age.on(p, vec3(1.0, 0.9, 0.74)), seed);
    }
}

/// Low wall to hide behind, 0.9 to 1.2 m high, as a stretch of an old balustrade: thick, with a wide coping.
pub(in crate::world::level) fn low_wall(b: &mut Builder, a: Vec2, c: Vec2, y: f32, high: f32, seed: i32) {
    wall(b, a, c, y, y + high, &Wall { thick: 0.52, course: 0.38, plinth: false, batter: 0.05, moss: 1.0, seed, ..Wall::default() });
}

/// Freestanding arch or corbelled vault between two points: two piers and what is left above them.
pub(in crate::world::level) fn arch(b: &mut Builder, a: Vec2, c: Vec2, y0: f32, y1: f32, width: f32, head: f32, shape: Head, seed: i32) {
    let along = a.distance(c) * 0.5;
    let o = Opening { along, width, sill: 0.0, head, shape };
    wall(b, a, c, y0, y1, &Wall { thick: 1.0, top: Top::Broken((y1 - y0 - head - LINTEL).max(0.1)), openings: vec![o], seed, ..Wall::default() });
}

/// Square pillar with rounded corners, `wide` across: a plinth, carved bands and a capital that flares out.
pub(in crate::world::level) fn square_pillar(b: &mut Builder, at: Vec3, wide: f32, high: f32, yaw: f32, seed: i32) {
    let mut w = Work::default();
    square_pillar_into(&mut w, at, wide, high, yaw, seed);
    guard(b, at, Vec2::splat(wide * 0.62), yaw);
    w.done(b);
}
pub(super) fn square_pillar_into(w: &mut Work, at: Vec3, wide: f32, high: f32, yaw: f32, seed: i32) {
    let half = wide * 0.5;
    let line = Line::rect(flat(at), Vec2::splat(half), yaw, wide * 0.16);
    let (y, top) = (at.y, at.y + high);
    let core = half * 0.8;
    let band = |y: [f32; 2], o: [f32; 2], tint: Vec3| Band { y, front: o, back: [core; 2], course: 0.75, long: wide, tint, rough: 0.7 };
    let bands = [
        band([y - 0.3, y + 0.34], [0.14, 0.12], vec3(0.97, 0.96, 0.92)),
        band([y + 0.34, y + 0.46], [0.06, 0.05], Vec3::ONE),
        band([y + 0.46, top - 0.62], [0.03, 0.0], Vec3::ONE),
        band([top - 0.62, top - 0.5], [0.06, 0.06], TERRACOTTA.lerp(LIMEWASH, 0.25)),
        band([top - 0.5, top - 0.22], [0.02, 0.16], Vec3::ONE),
        band([top - 0.22, top], [0.18, 0.18], vec3(1.0, 0.98, 0.94)),
    ];
    Bond { line: &line, bands: &bands, top: None, holes: &[], blind: true, cover: [None, None], age: Age { soil: y, moss: 0.9 }, seed }.build(w);
    cap(w, &line, top, half * 0.78);
    for k in 0..4 {
        let f = Frame3::yaw(up(flat(at), at.y + high * 0.56), yaw + k as f32 * FRAC_PI_2);
        let map = |u: f32, v: f32, l: f32| f.p(vec3(u, v, half + 0.012 + l));
        let size = (wide * 0.3).min(high * 0.14);
        let motif = [Motif::Spiral, Motif::Leaf][(seed + k).rem_euclid(2) as usize];
        relief(w, &map, motif, vec2(0.0, 0.0), size, 0.04, &|_| vec3(1.0, 0.91, 0.76));
    }
}
/// Fills the middle of a closed ring of stones at height `y`, from `inner` metres inside the line.
pub(super) fn cap(w: &mut Work, line: &Line, y: f32, inner: f32) {
    let k = line.knots(0.0, line.len());
    let ring: Vec<Vec2> = k[..k.len() - 1].iter().map(|u| {
        line.shift(*u, -inner)
    }).collect();
    let c = middle(&ring);
    for i in 0..ring.len() {
        let t = [c, ring[i], ring[(i + 1) % ring.len()]];
        let t = if (t[1] - t[0]).perp_dot(t[2] - t[0]) < 0.0 { t } else { [t[0], t[2], t[1]] };
        for (solid, tint, lift) in [(false, vec3(0.93, 0.9, 0.82), -0.004), (true, Vec3::ONE, 0.0)] {
            let g = if solid { &mut w.hull } else { w.buf(MASON) };
            let ids = t.map(|p| g.vert(up(p, y + lift), Vec3::Y, [p.x * 0.25, p.y * 0.25], tint, 0.0));
            g.idx.extend(ids);
        }
    }
}

/// Round pillar of stacked drums with a torus at the foot, painted rings and a flat capital. `r` is the radius of its shaft. A `broken`
/// one ends in a cracked drum and has no capital.
pub(in crate::world::level) fn round_pillar(b: &mut Builder, at: Vec3, r: f32, high: f32, broken: bool, seed: i32) {
    let mut w = Work::default();
    round_pillar_into(&mut w, at, r, high, broken, seed);
    guard(b, at, Vec2::splat(r * 1.25), 0.0);
    w.done(b);
}
pub(super) const ROUND: usize = 28;
pub(super) fn round_pillar_into(w: &mut Work, at: Vec3, r: f32, high: f32, broken: bool, seed: i32) {
    let age = Age { soil: at.y, moss: 0.9 };
    let f = Frame3::at(at);
    let cap = if broken { 0.0 } else { r * 1.1 };
    let mut drum = |y0: f32, y1: f32, r0: f32, r1: f32, tone: Vec3, turn: f32| {
        let n = 0.022;
        let p = [(0.0, y0), (r0 - n, y0), (r0, y0 + n), (r1, y1 - n), (r1 - n, y1), (0.0, y1)];
        let g = w.buf(MASON);
        let first = g.verts.len();
        g.lathe(Frame3::yaw(at, turn), &p, ROUND, false);
        for v in &mut g.verts[first..] {
            let c = age.on(v.pos.into(), tone);
            v.color = crate::world::level::shapes::rgba(c, 0.0);
        }
    };
    drum(-0.3, r * 0.34, r * 1.42, r * 1.38, vec3(0.95, 0.93, 0.88), 0.0);
    drum(r * 0.34, r * 0.62, r * 1.2, r * 1.14, Vec3::ONE, 0.0);
    let (foot, top) = (r * 0.62, high - cap);
    let n = ((top - foot) / (r * 1.7)).round().max(1.0) as i32;
    let wide = |y: f32| r * (1.06 - 0.16 * ((y - foot) / (top - foot)).clamp(0.0, 1.0));
    for k in 0..n {
        let y = |k: i32| foot + (top - foot) * k as f32 / n as f32;
        let roll = h(seed, k, 31);
        drum(y(k), y(k + 1), wide(y(k)), wide(y(k + 1)), stone_tone(roll, 0.9) * (0.93 + 0.1 * roll), roll * TAU);
    }
    if !broken {
        drum(top, top + cap * 0.18, r * 1.02, r * 1.06, TERRACOTTA.lerp(LIMEWASH, 0.3), 0.0);
        drum(top + cap * 0.18, top + cap * 0.62, r * 0.94, r * 1.42, Vec3::ONE, 0.0);
        drum(top + cap * 0.62, high, r * 1.5, r * 1.5, vec3(1.0, 0.98, 0.93), 0.0);
    }
    // One smooth surface for her.
    let profile = if broken {
        vec![(r * 1.42, -0.3), (r * 1.38, r * 0.34), (r * 1.2, r * 0.34), (r * 1.14, foot), (wide(foot), foot), (wide(top), top), (0.0, top)]
    } else {
        vec![(r * 1.42, -0.3), (r * 1.38, r * 0.34), (r * 1.2, r * 0.34), (r * 1.14, foot), (wide(foot), foot), (wide(top), top), (r * 1.06, top + cap * 0.18), (r * 0.94, top + cap * 0.18), (r * 1.42, top + cap * 0.62), (r * 1.5, top + cap * 0.62), (r * 1.5, high), (0.0, high)]
    };
    w.hull.lathe(f, &profile, ROUND, false);
}

/// Row of turned balusters under a rail between two points at the same height, with a post at each end and every 3 m. 1.0 m high.
pub(in crate::world::level) fn balustrade(b: &mut Builder, a: Vec3, c: Vec3, seed: i32) {
    let mut w = Work::default();
    let (d, long) = ((c - a).with_y(0.0).normalize_or(Vec3::X), a.distance(c));
    let yaw = dir_yaw(d);
    let age = Age { soil: a.y.min(c.y), moss: 0.8 };
    let n = (long / 3.0).round().max(1.0) as i32;
    let tilt = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-((c.y - a.y) / (c - a).with_y(0.0).length()).atan());
    for k in 0..=n {
        let p = a.lerp(c, k as f32 / n as f32);
        cube(&mut w, MASON, Frame3::yaw(p + Vec3::Y * 0.5, yaw), vec3(0.19, 0.6, 0.19), 0.03, age.on(p + Vec3::Y * 0.6, stone_tone(h(k, seed, 1), 0.6)));
        cube(&mut w, MASON, Frame3::yaw(p + Vec3::Y * 1.14, yaw), vec3(0.24, 0.05, 0.24), 0.02, LIMEWASH);
        if k == n {
            break;
        }
        let q = a.lerp(c, (k + 1) as f32 / n as f32);
        let mid = (p + q) * 0.5;
        let half = p.distance(q) * 0.5 - 0.16;
        for (y, x, t) in [(0.0, 0.16, 0.09), (0.94, 0.17, 0.07)] {
            let f = Frame3 { at: mid + Vec3::Y * y, rot: tilt };
            cube(&mut w, MASON, f, vec3(x, t, half), 0.025, age.on(mid, LIMEWASH));
        }
        let m = ((half * 2.0) / 0.4).round().max(1.0) as i32;
        for i in 0..m {
            if h(i, k, seed) < 0.06 {
                continue;
            }
            let p = p.lerp(q, 0.07 + 0.86 * (i as f32 + 0.5) / m as f32) + Vec3::Y * 0.08;
            let profile = [(0.1, 0.0), (0.1, 0.06), (0.06, 0.12), (0.115, 0.3), (0.1, 0.42), (0.05, 0.62), (0.09, 0.74), (0.09, 0.8)];
            let g = w.tinted(MASON, age.on(p + Vec3::Y * 0.5, LIMEWASH));
            g.ground_shade = 0.2;
            g.lathe(Frame3::at(p), &profile, 12, true);
            g.ground_shade = 0.0;
            g.tint = Vec3::ONE;
        }
    }
    // Solid between the posts, as thick as the balusters.
    let f = Frame3 { at: a.lerp(c, 0.5) + Vec3::Y * 0.47, rot: tilt };
    let s = |x: f32, y: f32| vec2(x * 0.09, y * 0.44);
    prism(&mut w.hull, f, &[s(-1.0, -1.0), s(1.0, -1.0), s(1.0, 1.0), s(-1.0, 1.0)], [-long * 0.5, long * 0.5], 0.0, &|_| Vec3::ONE);
    w.done(b);
}

/// Carved standing stone, `high` metres tall: a figure in relief on both faces, a border and a rounded crest. It can lean by `lean` radians.
pub(in crate::world::level) fn stela(b: &mut Builder, at: Vec3, yaw: f32, high: f32, lean: f32, motif: Motif, seed: i32) {
    let mut w = Work::default();
    let half = high * 0.24;
    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(lean);
    let f = Frame3 { at, rot };
    let age = Age { soil: at.y, moss: 1.0 };
    cube(&mut w, MASON, Frame3::yaw(at + Vec3::Y * 0.02, yaw), vec3(half * 1.5, 0.2, half * 0.95), 0.04, age.on(at + Vec3::Y * 0.5, vec3(0.9, 0.88, 0.82)));
    let mut poly = vec![vec2(-half * 0.94, 0.1), vec2(half * 0.94, 0.1), vec2(half, high - half * 0.8)];
    poly.extend((1..20).map(|k| {
        let a = PI * k as f32 / 20.0;
        vec2(a.cos() * half, high - half * 0.8 + a.sin() * half * 0.8)
    }));
    poly.push(vec2(-half, high - half * 0.8));
    let t = high * 0.07 + 0.05;
    block(&mut w, MASON, f, &poly, [-t, t], 0.05, &|p| age.on(p, vec3(0.96, 0.93, 0.85)));
    for s in [1.0, -1.0f32] {
        let map = |u: f32, v: f32, l: f32| f.p(vec3(u * s, v, s * (t + l)));
        // Sunken, painted field, fine enough to take the weather.
        let paint = |p: Vec3| age.on(p, vec3(0.96, 0.93, 0.85)) * (0.94 + 0.12 * terrain::noise(p * 2.6));
        sheet(w.buf(MASON), &map, [-half * 0.8, half * 0.8, high * 0.24, high - half * 0.95], [8, 14], 0.018, &paint);
        let paint = |p: Vec3| age.on(p, vec3(1.0, 0.93, 0.8));
        relief(&mut w, &map, motif, vec2(0.0, high - half * 1.25), half * 0.62, 0.05, &paint);
        relief(&mut w, &map, if seed % 2 == 0 { Motif::Hand } else { Motif::Leaf }, vec2(0.0, high * 0.42), half * 0.55, 0.045, &paint);
        let edge = half * 0.84;
        let border = [vec2(-edge, high * 0.2), vec2(-edge, high - half * 0.85), vec2(edge, high - half * 0.85), vec2(edge, high * 0.2)];
        for p in [&border[..2], &border[2..]] {
            ridge(w.buf(MASON), &map, p, 0.07, 0.03, &paint);
        }
        for k in 0..3 {
            let y = high * (0.21 + 0.035 * k as f32);
            ridge(w.buf(MASON), &map, &[vec2(-edge, y), vec2(edge, y)], 0.05, 0.03, &paint);
        }
    }
    guard(b, at, vec2(half * 1.5, half * 0.95), yaw);
    w.done(b);
}
