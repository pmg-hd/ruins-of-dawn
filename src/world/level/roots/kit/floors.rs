//! Floors and streets of single stones. What she walks on is one smooth surface at the height of their faces.
use super::{bond::*, figures::*, stones::*, *};

/// Area of a floor in plan (x, z).
#[derive(Clone, Debug)]
pub(in crate::world::level) enum Plan {
    Disc { at: Vec2, r: f32 },
    /// Half size along the local X and Z of `yaw`.
    Rect { at: Vec2, half: Vec2, yaw: f32 },
    /// Part of a ring between two bearings (yaw). With a full turn it is a whole ring.
    Sector { at: Vec2, r0: f32, r1: f32, a0: f32, a1: f32 },
    /// Any simple outline, in either order.
    Poly(Vec<Vec2>),
}
impl Plan {
    pub(in crate::world::level) fn disc(at: Vec2, r: f32) -> Self {
        Self::Disc { at, r }
    }
    pub(in crate::world::level) fn rect(at: Vec2, half: Vec2, yaw: f32) -> Self {
        Self::Rect { at, half, yaw }
    }
    pub(in crate::world::level) fn ring(at: Vec2, r0: f32, r1: f32) -> Self {
        Self::Sector { at, r0, r1, a0: 0.0, a1: TAU }
    }
    /// Distances to its sides, positive inside. Stones are cut along each of them.
    fn sides(&self, p: Vec2) -> [f32; 4] {
        const FAR: f32 = 1e4;
        match self {
            Self::Disc { at, r } => [r - p.distance(*at), FAR, FAR, FAR],
            Self::Rect { at, half, yaw } => {
                let q = turned_by(p - *at, -yaw);
                [half.x - q.x, half.x + q.x, half.y - q.y, half.y + q.y]
            }
            Self::Sector { at, r0, r1, a0, a1 } => {
                let d = p - *at;
                let r = d.length();
                let (x, y) = if a1 - a0 > TAU - 1e-3 {
                    (FAR, FAR)
                } else {
                    // Beside the ray of each end; past half a turn only the nearer one counts.
                    let beside = |a: f32, s: f32| vec2(a.cos(), -a.sin()).dot(d) * s;
                    let (x, y) = (beside(*a0, 1.0), beside(*a1, -1.0));
                    if a1 - a0 > PI { (x.max(y), FAR) } else { (x, y) }
                };
                [r1 - r, r - r0, x, y]
            }
            Self::Poly(v) => {
                let (mut near, mut inside) = (f32::MAX, false);
                for (i, a) in v.iter().enumerate() {
                    let c = v[(i + 1) % v.len()];
                    let d = c - *a;
                    near = near.min((p - *a - d * ((p - *a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)).length());
                    if (a.y > p.y) != (c.y > p.y) && p.x < a.x + (p.y - a.y) / (c.y - a.y) * d.x {
                        inside = !inside;
                    }
                }
                [if inside { near } else { -near }, FAR, FAR, FAR]
            }
        }
    }
    /// How far a place lies inside, in metres; negative outside.
    pub(in crate::world::level) fn depth(&self, p: Vec2) -> f32 {
        self.sides(p).into_iter().fold(f32::MAX, f32::min)
    }
    /// Its borders. Each has its front outside.
    pub(in crate::world::level) fn borders(&self) -> Vec<Line> {
        match self {
            Self::Disc { at, r } => vec![Line::ring(*at, *r)],
            Self::Rect { at, half, yaw } => vec![Line::rect(*at, *half, *yaw, 0.1)],
            Self::Sector { at, r0, r1, a0, a1 } if a1 - a0 > TAU - 1e-3 => {
                let mut v = vec![Line::ring(*at, *r1)];
                if *r0 > 0.05 {
                    v.push(Line::hollow(*at, *r0));
                }
                v
            }
            Self::Sector { .. } | Self::Poly(_) => vec![Line::new(&self.outline(), 0.08, true)],
        }
    }
    /// The same with every side `d` metres further in.
    pub(in crate::world::level) fn shrunk(&self, d: f32) -> Self {
        match self {
            Self::Disc { at, r } => Self::Disc { at: *at, r: r - d },
            Self::Rect { at, half, yaw } => Self::Rect { at: *at, half: *half - d, yaw: *yaw },
            Self::Sector { at, r0, r1, a0, a1 } if a1 - a0 > TAU - 1e-3 => Self::Sector { at: *at, r0: if *r0 > 0.05 { r0 + d } else { *r0 }, r1: r1 - d, a0: *a0, a1: *a1 },
            _ => Self::Poly(inset(&self.outline(), d)),
        }
    }
    pub(super) fn outline(&self) -> Vec<Vec2> {
        let round = |at: Vec2, r: f32, a0: f32, a1: f32| {
            let n = ((a1 - a0).abs() / facet(r)).ceil().max(2.0) as i32;
            (0..=n).map(move |k| a0 + (a1 - a0) * k as f32 / n as f32).map(move |a| at + vec2(a.sin(), a.cos()) * r)
        };
        let mut p: Vec<Vec2> = match self {
            Self::Disc { at, r } => round(*at, *r, 0.0, TAU).skip(1).collect(),
            Self::Rect { at, half, yaw } => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| *at + turned_by(vec2(x, y) * *half, *yaw)).to_vec(),
            Self::Sector { at, r0, r1, a0, a1 } => round(*at, *r1, *a0, *a1).chain(round(*at, r0.max(0.01), *a1, *a0)).collect(),
            Self::Poly(v) => v.clone(),
        };
        if area(&p) < 0.0 {
            p.reverse();
        }
        p
    }
    fn middle(&self) -> Vec2 {
        match self {
            Self::Disc { at, .. } | Self::Rect { at, .. } | Self::Sector { at, .. } => *at,
            Self::Poly(v) => middle(v),
        }
    }
    /// Triangles that fill it.
    fn fill(&self) -> Vec<[Vec2; 3]> {
        if let Self::Sector { at, r0, r1, a0, a1 } = self {
            let n = ((a1 - a0) / facet(*r1)).ceil().max(2.0) as i32;
            let p = |k: i32, r: f32| {
                let a = a0 + (a1 - a0) * k as f32 / n as f32;
                *at + vec2(a.sin(), a.cos()) * r
            };
            return (0..n).flat_map(|k| [[p(k, *r0), p(k, *r1), p(k + 1, *r1)], [p(k, *r0), p(k + 1, *r1), p(k + 1, *r0)]]).collect();
        }
        let p = self.outline();
        ears(&p).into_iter().map(|t| t.map(|i| p[i])).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Style {
    /// Irregular slabs: streets and yards.
    Flagstone,
    /// Dressed stones in courses: halls and terraces.
    Ashlar,
    /// Rings of wedge stones around the middle, with a medallion of bronze and mosaic: squares and altars.
    Radial,
    /// Bands of water spirals in coloured tiles around a dressed field: the best places of the city.
    Mosaic,
    /// Small round stones, about 160 triangles for each square metre: gutters, thresholds, yards of a few metres.
    Cobble,
    /// Boards along the local Z: lofts and jetties.
    Planks,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Rim {
    /// Stones thin out into the earth.
    Ragged,
    /// Ring of long flat stones, whose sides go down to `FOOTING`.
    Kerb,
    /// Cut off along the border: against walls.
    Cut,
}
#[derive(Clone, Debug)]
pub(in crate::world::level) struct Paving {
    pub style: Style,
    /// 0..1: cracked, sunk and missing stones, moss and weeds.
    pub ruin: f32,
    pub rim: Rim,
    /// Mean size of a stone in metres.
    pub size: f32,
    /// Direction of the courses. A rectangle has its own.
    pub turn: f32,
    pub sign: Motif,
    /// Areas that have a floor of their own.
    pub cut: Vec<Plan>,
    pub seed: i32,
}
impl Paving {
    pub(in crate::world::level) fn new(style: Style, ruin: f32, rim: Rim, seed: i32) -> Self {
        let size = match style {
            Style::Cobble => 0.34,
            Style::Planks => 0.3,
            Style::Ashlar => 1.05,
            _ => 1.2,
        };
        Self { style, ruin, rim, size, turn: 0.0, sign: Motif::Spiral, cut: vec![], seed }
    }
}
const KERBSTONE: f32 = 0.42;
/// Earth between the stones of a floor.
const SOLE: Vec3 = vec3(0.46, 0.38, 0.27);

/// Stones of a floor before they are laid: outline and tone.
type Stones = Vec<(Vec<Vec2>, Vec3)>;
/// Stones in rows. The rows run along X and are stacked along Y.
fn courses(lo: Vec2, hi: Vec2, size: f32, tall: f32, seed: i32) -> Stones {
    let mut out = vec![];
    let n = ((hi.y - lo.y) / (size * tall)).round().max(1.0) as i32;
    let y = |k: i32| lo.y + (hi.y - lo.y) * (k as f32 + if k == 0 || k == n { 0.0 } else { (h(k, seed, 1) - 0.5) * 0.3 }) / n as f32;
    for k in 0..n {
        let mut x = lo.x - size * h(k, seed, 2) * 1.2;
        let mut i = 0;
        while x < hi.x {
            let long = size * (0.75 + 0.85 * h(i, k, seed + 3));
            out.push((vec![vec2(x, y(k)), vec2(x + long, y(k)), vec2(x + long, y(k + 1)), vec2(x, y(k + 1))], stone_tone(h(i, k, seed + 4), 0.85)));
            x += long;
            i += 1;
        }
    }
    out
}
fn wedges(at: Vec2, r0: f32, r1: f32, size: f32, seed: i32) -> Stones {
    let mut out = vec![];
    let n = ((r1 - r0) / (size * 0.9)).round().max(1.0) as i32;
    let r = |k: i32| r0 + (r1 - r0) * (k as f32 + if k == 0 || k == n { 0.0 } else { (h(k, seed, 5) - 0.5) * 0.3 }) / n as f32;
    for k in 0..n {
        let (a, c) = (r(k), r(k + 1));
        let m = ((a + c) * PI / (size * (0.95 + 0.3 * h(k, seed, 6)))).round().max(7.0) as i32;
        let joint = |i: i32| (i as f32 + (h(i.rem_euclid(m), k, seed + 7) - 0.5) * 0.4 + h(k, seed, 8)) * TAU / m as f32;
        for i in 0..m {
            let (t0, t1) = (joint(i), joint(i + 1));
            let bow = 1.0 / ((t1 - t0) * 0.5).cos();
            let cols = ((t1 - t0) / 0.2).ceil().max(1.0) as i32;
            let on = |t: f32, r: f32| at + Vec2::from_angle(t) * r;
            let mut p = vec![on(t1, a * bow), on(t0, a * bow)];
            p.extend((0..=cols).map(|j| on(t0 + (t1 - t0) * j as f32 / cols as f32, c)));
            out.push((p, stone_tone(h(i, k, seed + 9), 0.85)));
        }
    }
    out
}

pub(super) struct Lay<'a> {
    pub map: Map<'a>,
    /// Distances to the sides of the field at a place of the face.
    pub sides: &'a dyn Fn(Vec2) -> [f32; 4],
    /// Taken out of it: positive inside.
    pub cut: &'a dyn Fn(Vec2) -> f32,
    pub ruin: f32,
    pub ragged: bool,
    pub style: Style,
    pub age: Age,
    pub seed: i32,
}
/// Lays the stones: cuts them along the border, cracks some, and leaves earth where others are gone.
pub(super) fn lay(w: &mut Work, stones: Stones, l: &Lay) {
    for (k, (mut poly, tone)) in stones.into_iter().enumerate() {
        if area(&poly) < 0.0 {
            poly.reverse();
        }
        let c = middle(&poly);
        let world = (l.map)(c.x, c.y, 0.0);
        let d = (l.sides)(c).into_iter().fold(f32::MAX, f32::min);
        if d < -2.5 || (l.cut)(c) > 1.5 {
            continue;
        }
        let mut parts = vec![];
        fit(l, poly, 4, &mut parts);
        for (part, poly) in parts.into_iter().enumerate() {
            stone(w, l, poly, tone, world, d, k as i32 + part as i32 * 4001);
        }
    }
}
/// The parts of a stone that lie on the floor. Where its border bends inwards, the stone breaks.
fn fit(l: &Lay, poly: Vec<Vec2>, depth: i32, out: &mut Vec<Vec<Vec2>>) {
    let limit = |p: Vec2, side: usize| {
        let wander = || {
            let q = (l.map)(p.x, p.y, 0.0);
            (0.45 + 0.4 * terrain::noise(q * 0.9) + 0.18 * terrain::noise(q * 2.7)).max(0.0)
        };
        if side == 4 { -(l.cut)(p) } else { (l.sides)(p)[side] - if l.ragged { wander() } else { 0.0 } }
    };
    let (n, mut left) = (poly.len(), poly.clone());
    for side in 0..5 {
        left = clip(&left, |p| limit(p, side));
        if left.len() < 3 {
            break;
        }
    }
    let between = |p: &[Vec2]| (0..p.len()).flat_map(|i| [0.25, 0.5, 0.75].map(|t| p[i].lerp(p[(i + 1) % p.len()], t))).collect::<Vec<_>>();
    let off = |p: &[Vec2]| between(p).into_iter().any(|q| (0..5).any(|s| limit(q, s) < -0.03));
    // Too much of it was cut off, or too little.
    let bad = if left.len() < 3 { between(&poly).into_iter().chain([middle(&poly)]).any(|q| (0..5).all(|s| limit(q, s) > 0.03)) } else { off(&left) };
    if !bad {
        if left.len() >= 3 && area(&left) >= 0.015 {
            out.push(left);
        }
    } else if depth > 0 {
        let long = (0..n).map(|i| poly[(i + 1) % n] - poly[i]).max_by(|a, b| a.length().total_cmp(&b.length())).unwrap().normalize_or(Vec2::X);
        let m = middle(&poly);
        for s in [-1.0, 1.0] {
            fit(l, clip(&poly, |p| (p - m).dot(long) * s), depth - 1, out);
        }
    }
}
/// Lays one stone. `world` is where it was before it was cut, `d` how far that is from the border.
fn stone(w: &mut Work, l: &Lay, poly: Vec<Vec2>, tone: Vec3, world: Vec3, d: f32, k: i32) {
    let dry = Age { moss: 0.0, ..l.age };
    let roll = |s: i32| h(k, l.seed * 31 + 7, s);
    let c = middle(&poly);
    // Ruin comes in patches.
    let patch = terrain::smooth(-0.35, 0.55, terrain::noise(world * 0.19 + Vec3::splat(l.seed as f32)));
    let worn = l.ruin * (0.25 + 1.1 * patch);
    let loose = if l.ragged { terrain::smooth(1.5, 0.0, d) * 0.35 } else { 0.0 };
    if l.style == Style::Planks {
        if roll(1) < worn * 0.2 {
            return;
        }
        let g = w.buf(Mat::Wood);
        let first = g.verts.len();
        let tone = vec3(1.0, 1.0, 0.92).lerp(vec3(0.86, 1.0, 0.95), roll(5)) * (1.0 + 0.35 * roll(2));
        slab(g, l.map, &poly, Cut { joint: 0.014, bevel: 0.012, lift: (roll(3) - 0.5) * 0.012, sink: 0.07, tilt: Vec2::ZERO }, &|_| tone);
        let (x, z) = (((l.map)(1.0, 0.0, 0.0) - (l.map)(0.0, 0.0, 0.0)).normalize_or(Vec3::X), ((l.map)(0.0, 1.0, 0.0) - (l.map)(0.0, 0.0, 0.0)).normalize_or(Vec3::Z));
        for v in &mut g.verts[first..] {
            let p = Vec3::from(v.pos);
            v.uv = [p.dot(z) * 0.25, p.dot(x) * 0.25 + roll(4)];
        }
        return;
    }
    if roll(1) < worn * 0.32 + loose {
        // Earth or moss fills the hole.
        let green = roll(2) < 0.5;
        let tint = if green { MOSSY } else { EARTH } * (0.85 + 0.25 * roll(3));
        slab(w.buf(Mat::Ground), l.map, &poly, Cut { joint: 0.0, bevel: 0.12, lift: -0.012, sink: 0.05, tilt: Vec2::ZERO }, &|_| tint);
        if roll(4) < 0.75 {
            weed(w, world.with_y((l.map)(c.x, c.y, 0.0).y - 0.02), 0.16 + 0.2 * roll(5), k + l.seed);
        }
        return;
    }
    let mossy = (worn * 0.8 + 0.1) * (0.3 + 0.7 * patch);
    let tone = tone.lerp(vec3(0.66, 0.75, 0.47), if roll(6) < mossy { 0.55 } else { 0.0 });
    let small = l.style == Style::Cobble;
    let cut = Cut {
        lift: (roll(7) - 0.5) * 0.014 - if roll(8) < worn * 0.2 { 0.014 } else { 0.0 },
        tilt: vec2(roll(9) - 0.5, roll(10) - 0.5) * 0.016 * (0.4 + l.ruin),
        bevel: if small { 0.06 } else { Cut::FLOOR.bevel + 0.012 * roll(11) },
        joint: Cut::FLOOR.joint + 0.014 * l.ruin * roll(12),
        ..Cut::FLOOR
    };
    let paint = |p: Vec3| {
        let stain = terrain::noise(p * 0.55 + Vec3::splat(9.0)) * 0.5 + 0.5;
        dry.on(p, tone) * (0.86 + 0.16 * stain)
    };
    let mut put = |poly: &[Vec2], drop: f32| slab(w.buf(MASON), l.map, poly, Cut { lift: cut.lift - drop, ..cut }, &paint);
    if !small && area(&poly) > 0.4 && roll(13) < 0.05 + worn * 0.4 {
        // Cracked across.
        let a = Vec2::from_angle(roll(14) * PI);
        let m = c + a * (roll(15) - 0.5) * 0.3;
        let (one, two) = (clip(&poly, |p| (p - m).dot(a) - 0.004), clip(&poly, |p| (m - p).dot(a) - 0.004));
        put(&one, 0.0);
        put(&two, 0.008 * roll(16));
    } else {
        put(&poly, 0.0);
    }
    if roll(17) < worn * 0.3 {
        let p = poly[(roll(18) * poly.len() as f32) as usize % poly.len()];
        weed(w, (l.map)(p.x, p.y, -0.03), 0.1 + 0.16 * roll(19), k * 3 + l.seed);
    }
}
/// Few blades of grass out of a joint.
pub(super) fn weed(w: &mut Work, at: Vec3, size: f32, seed: i32) {
    let g = w.buf(Mat::Grass);
    let n = 5 + (h(seed, 1, 71) * 4.0) as i32;
    let green = vec3(0.34, 0.6, 0.25).lerp(vec3(0.66, 0.76, 0.3), h(seed, 2, 71));
    for k in 0..n {
        let r = |s: i32| h(seed, k, s);
        let d = yaw_dir((k as f32 + r(3)) * 2.4);
        let side = vec3(d.z, 0.0, -d.x) * size * 0.1;
        let tall = size * (0.6 + 0.7 * r(4));
        let root = at + d * size * 0.12;
        let mid = root + d * tall * 0.2 + Vec3::Y * tall * 0.62;
        let tip = root + d * tall * (0.5 + 0.4 * r(5)) + Vec3::Y * tall;
        let n = (Vec3::Y * 1.3 + d).normalize();
        let tone = green * (0.8 + 0.35 * r(6));
        let i = [(root - side, 0.6, 0.0), (root + side, 0.6, 0.0), (mid + side * 0.8, 0.95, 0.12), (mid - side * 0.8, 0.95, 0.12), (tip, 1.15, 0.3)].map(|(p, s, sway)| g.vert(p, n, [0.0; 2], tone * s, sway));
        g.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3], i[3], i[2], i[4]]);
    }
}

/// Floor of real stones over an area at the height `y`.
pub(in crate::world::level) fn pave(b: &mut Builder, shape: &Plan, y: f32, p: &Paving) {
    let mut w = Work::default();
    pave_into(&mut w, shape, y, p, FOOTING);
    for f in footprints(shape, y) {
        b.footprints.push(f);
    }
    if p.style == Style::Planks {
        std::mem::swap(&mut w.hull, &mut w.timber);
    }
    w.done(b);
}
/// Keeps grass off a floor.
pub(super) fn footprints(shape: &Plan, y: f32) -> Vec<Footprint> {
    match shape {
        Plan::Rect { at, half, yaw } => vec![Footprint { center: *at, half: *half, yaw: *yaw, y }],
        Plan::Disc { at, r } => (0..4).map(|k| Footprint { center: *at, half: vec2(r * 0.96, r * 0.4), yaw: k as f32 * PI / 4.0, y }).collect(),
        _ => {
            let p = shape.outline();
            let (lo, hi) = p.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            let n = ((hi - lo) / 2.0).ceil().max(Vec2::ONE);
            let half = (hi - lo) / n * 0.5;
            let mut v = vec![];
            for (i, j) in (0..n.x as i32).flat_map(|i| (0..n.y as i32).map(move |j| (i, j))) {
                let center = lo + (vec2(i as f32, j as f32) * 2.0 + 1.0) * half;
                if shape.depth(center) > 0.0 {
                    v.push(Footprint { center, half, yaw: 0.0, y });
                }
            }
            v
        }
    }
}
/// `deep` is how far its sides go down.
pub(super) fn pave_into(w: &mut Work, shape: &Plan, y: f32, p: &Paving, deep: f32) {
    let (at, turn) = match shape {
        Plan::Rect { at, yaw, .. } => (*at, *yaw),
        _ => (shape.middle(), p.turn),
    };
    let age = Age { soil: y - 4.0, moss: 0.0 };
    let map = |u: f32, v: f32, l: f32| up(at + turned_by(vec2(u, v), turn), y + l);
    let plan = |q: Vec2| at + turned_by(q, turn);
    let cut = |q: Vec2| p.cut.iter().map(|s| s.depth(plan(q))).fold(-1e4, f32::max);
    // What she walks on, closed all around, and the bed under the stones.
    for t in shape.fill() {
        let n = if (t[1] - t[0]).perp_dot(t[2] - t[0]) < 0.0 { t } else { [t[0], t[2], t[1]] };
        let i = n.map(|q| w.hull.vert(up(q, y), Vec3::Y, [0.0; 2], Vec3::ONE, 0.0));
        w.hull.idx.extend(i);
        let (deep, tint) = if p.style == Style::Planks { (0.06, vec3(0.3, 0.22, 0.16)) } else { (0.045, SOLE) };
        let g = w.buf(MASON);
        let i = n.map(|q| g.vert(up(q, y - deep), Vec3::Y, [0.0; 2], tint, 0.0));
        g.idx.extend(i);
    }
    let mut taken = 0.0;
    for line in shape.borders() {
        let k = line.knots(0.0, line.len());
        let side = |u: f32, v: f32, l: f32| {
            let (q, n) = line.eval(u);
            up(q + n * l, v)
        };
        if p.rim != Rim::Kerb {
            strip(&mut w.hull, &side, &k, [y - deep, y], 0.0, &|_| Vec3::ONE);
            strip(w.buf(MASON), &side, &k, [y - deep, y - 0.045], 0.0, &|_| vec3(0.5, 0.42, 0.31));
            continue;
        }
        let band = Band { y: [y - deep, y], front: [0.0; 2], back: [KERBSTONE; 2], course: deep * 0.5, long: 1.35, tint: vec3(0.99, 0.97, 0.93), rough: 0.6 };
        Bond { line: &line, bands: &[band], top: None, holes: &[], blind: true, cover: [None, None], age: Age { soil: y - 0.7, moss: 0.8 }, seed: p.seed }.build(w);
        taken = KERBSTONE;
    }
    let (style, mut core) = (p.style, 0.0);
    if style == Style::Mosaic {
        for line in shape.borders() {
            mosaic_band(w, &line, y, taken, p.seed);
        }
        taken += BAND;
    }
    let r = match shape {
        Plan::Disc { r, .. } => *r,
        Plan::Sector { r1, .. } => *r1,
        _ => 0.0,
    };
    let round = r > 0.0;
    if let (Plan::Disc { .. }, Style::Mosaic | Style::Radial) = (shape, style) {
        core = (r * 0.26).clamp(0.6, 2.8).min((r - taken) * 0.8);
        medallion(w, at, y, core, p.sign, style == Style::Mosaic, p.seed);
    } else if let Plan::Sector { r0, .. } = shape {
        core = *r0;
    }
    let outline = shape.outline();
    let local: Vec<Vec2> = outline.iter().map(|q| turned_by(*q - at, -turn)).collect();
    let (lo, hi) = local.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), q| (l.min(*q), h.max(*q)));
    let (lo, hi) = (lo + taken.min(0.0), hi);
    let stones = match style {
        Style::Flagstone => cells(lo, hi, p.size, 0.62, p.seed).into_iter().enumerate().map(|(k, c)| (c, stone_tone(h(k as i32, p.seed, 21), 0.9))).collect(),
        Style::Cobble => cells(lo, hi, p.size, 0.45, p.seed).into_iter().enumerate().map(|(k, c)| (c, stone_tone(h(k as i32, p.seed, 21), 1.0) * 0.94)).collect(),
        Style::Radial | Style::Mosaic if round => wedges(Vec2::ZERO, core, r - taken, p.size, p.seed),
        Style::Planks => courses(lo, hi, p.size * 9.0, 1.0 / 9.0, p.seed),
        _ => courses(lo + taken, hi - taken, p.size, 0.78, p.seed),
    };
    let sides = |q: Vec2| shape.sides(plan(q)).map(|d| d - taken);
    // Inside a ring around a medallion the inner side is not a border.
    let inner = |q: Vec2| {
        let mut d = sides(q);
        if let Plan::Sector { .. } = shape
            && p.rim != Rim::Kerb
        {
            d[1] += taken;
        }
        d
    };
    lay(w, stones, &Lay { map: &map, sides: &inner, cut: &cut, ruin: p.ruin, ragged: p.rim == Rim::Ragged, style, age, seed: p.seed });
}
/// Width of the band of water spirals around a mosaic floor.
const BAND: f32 = 1.5;
/// Tiles in the colours of the city along a border: two rows of squares with a frieze of waves between them.
fn mosaic_band(w: &mut Work, line: &Line, y: f32, from: f32, seed: i32) {
    let long = line.len();
    // Measured on the middle of the band, where the tiles keep their size.
    let map = |u: f32, v: f32, l: f32| {
        up(line.shift(u, -from - v), y + l)
    };
    let knots = line.knots(0.0, long);
    for (v, c) in [([0.0, 0.27], vec3(0.5, 0.45, 0.36)), ([0.27, 1.23], vec3(0.79, 0.44, 0.31)), ([1.23, BAND], vec3(0.5, 0.45, 0.36))] {
        strip(w.buf(MASON), &map, &knots, v, -0.019, &|p| c * (0.9 + 0.14 * terrain::noise(p * 1.9)));
    }
    let n = (long / 0.26).round() as i32;
    let step = long / n as f32;
    for (row, v) in [0.02, 1.25].into_iter().enumerate() {
        for k in 0..n {
            let roll = h(k, row as i32, seed);
            if roll < 0.035 {
                continue;
            }
            let tint = [TURQUOISE, BONE, TURQUOISE, OCHRE][(k + row as i32 * 2).rem_euclid(4) as usize] * (0.86 + 0.16 * roll);
            let g = w.buf(MASON);
            let (a, c) = (k as f32 * step + 0.012, (k + 1) as f32 * step - 0.012);
            let p = [map(a, v, 0.0), map(c, v, 0.0), map(c, v + 0.23, 0.0), map(a, v + 0.23, 0.0)];
            g.tint = tint;
            quad(g, p, Vec3::Y);
            g.tint = Vec3::ONE;
        }
    }
    let m = (long / 1.0).round().max(1.0) as i32;
    let step = long / m as f32;
    for k in 0..m {
        let c = vec2((k as f32 + 0.5) * step, 0.75);
        // Sharp corners stay plain: there is no room for a wave.
        if line.eval(c.x - step * 0.5).1.dot(line.eval(c.x + step * 0.5).1) < 0.6 {
            continue;
        }
        inlay(w.buf(MASON), &map, &wave(c, 0.37, step), 0.13, &|_| BONE);
        let dot: Vec<Vec2> = (0..=6).map(|i| c + vec2(step * 0.46, 0.27) + Vec2::from_angle(i as f32 * TAU / 6.0) * 0.06).collect();
        inlay(w.buf(MASON), &map, &dot, 0.1, &|_| TURQUOISE);
    }
}
/// Round sign in the middle of a square: bronze rings around an inlaid figure.
fn medallion(w: &mut Work, at: Vec2, y: f32, r: f32, sign: Motif, rich: bool, seed: i32) {
    let on = |u: f32, v: f32, l: f32| up(at + vec2(u, -v), y + l);
    let ground = if rich { INDIGO } else { vec3(0.77, 0.5, 0.37) };
    w.buf(MASON).lathe(Frame3::at(up(at, y)), &[(r * 0.86, -0.019), (0.0, -0.019)], 40, false);
    let n = w.buf(MASON).verts.len();
    for v in &mut w.buf(MASON).verts[n - 82..] {
        let p = Vec3::from(v.pos);
        v.color = crate::world::level::shapes::rgba(ground * (0.92 + 0.12 * terrain::noise(p * 2.3)), 0.0);
    }
    for (a, c) in [(0.985, 0.93), (0.9, 0.86)] {
        w.tinted(Mat::Gold, vec3(0.86, 0.68, 0.44)).lathe(Frame3::at(up(at, y)), &[(r * a, -0.05), (r * a, 0.004), (r * c, 0.004), (r * c, -0.05)], 48, false);
        w.buf(Mat::Gold).tint = Vec3::ONE;
    }
    let dots = (r * 13.0) as i32;
    for k in 0..dots {
        let a = k as f32 * TAU / dots as f32;
        let c = at + Vec2::from_angle(a) * r * 0.915;
        let t = Vec2::from_angle(a) * r * 0.012;
        let s = t.perp() * 1.6;
        let p = [c - t - s, c + t - s, c + t + s, c - t + s].map(|q| up(q, y));
        let g = w.tinted(MASON, [TURQUOISE, BONE][(k % 2) as usize]);
        quad(g, p, Vec3::Y);
        g.tint = Vec3::ONE;
    }
    // Small stones in rings. The sign decides the colour of each one.
    let lines: Vec<(Vec<Vec2>, f32, Vec3)> = strokes(sign)
        .into_iter()
        .enumerate()
        .map(|(k, (line, width))| (line.iter().map(|p| *p * r * 0.72).collect(), width * r * 0.34, if rich { [BONE, OCHRE, TURQUOISE][(k + seed as usize) % 3] } else { BONE }))
        .collect();
    let bit = (r * 0.027).clamp(0.045, 0.085);
    let rings = (r * 0.85 / bit) as i32;
    for j in 1..rings {
        let (a, c) = (r * 0.85 * j as f32 / rings as f32, r * 0.85 * (j + 1) as f32 / rings as f32);
        let n = ((a + c) * PI / bit).round().max(5.0) as i32;
        for i in 0..n {
            let t = |i: f32| (i + 0.5 * (j % 2) as f32) * TAU / n as f32;
            let mid = Vec2::from_angle(t(i as f32 + 0.5)) * (a + c) * 0.5;
            let near = lines.iter().map(|(l, w, tint)| {
                let d = l.windows(2).map(|s| {
                    let e = s[1] - s[0];
                    (mid - s[0] - e * ((mid - s[0]).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0)).length()
                });
                (d.fold(f32::MAX, f32::min) - w, *tint)
            });
            let near = near.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let roll = h(i, j, seed + 61);
            if roll < 0.025 {
                continue;
            }
            let base = if rich { INDIGO * 1.25 } else { vec3(0.84, 0.5, 0.36) };
            let tint = if near.0 < 0.0 { near.1 } else { base } * (0.8 + 0.24 * h(j, i, seed + 62));
            let e = 0.005;
            let (t0, t1) = (t(i as f32), t(i as f32 + 1.0));
            let p = [(t0, a + e, e), (t1, a + e, -e), (t1, c - e, -e), (t0, c - e, e)].map(|(t, r, s)| {
                let d = Vec2::from_angle(t);
                let q = d * r + d.perp() * s;
                on(q.x, q.y, 0.0)
            });
            let g = w.tinted(MASON, tint);
            quad(g, p, Vec3::Y);
            g.tint = Vec3::ONE;
        }
    }
}

// ---------- Streets ----------
#[derive(Clone, Debug)]
pub(in crate::world::level) struct Street {
    pub width: f32,
    /// `Flagstone`, `Ashlar`, `Cobble` or `Planks`.
    pub style: Style,
    pub ruin: f32,
    pub kerb: bool,
    /// Shallow gutter with water: 1 on the right of the way, -1 on the left.
    pub runnel: Option<f32>,
    /// Squares and crossings with a floor of their own.
    pub cut: Vec<Plan>,
    pub seed: i32,
}
impl Street {
    pub(in crate::world::level) fn new(width: f32, style: Style, ruin: f32, seed: i32) -> Self {
        Self { width, style, ruin, kerb: true, runnel: None, cut: vec![], seed }
    }
}
/// Smooth way through points: level across, and never steeper than between two of them.
pub(super) struct Way {
    at: Vec<Vec3>,
    right: Vec<Vec3>,
    s: Vec<f32>,
}
impl Way {
    pub(super) fn new(points: &[Vec3]) -> Self {
        let n = points.len();
        assert!(n > 1, "a street has two ends");
        let get = |i: isize| {
            if i < 0 {
                points[0] * 2.0 - points[1]
            } else if i as usize >= n {
                points[n - 1] * 2.0 - points[n - 2]
            } else {
                points[i as usize]
            }
        };
        // Heights that do not overshoot: the slope at a point is at most twice the gentler of its neighbours.
        let run = |i: isize| (get(i + 1) - get(i)).with_y(0.0).length().max(1e-3);
        let slope = |i: isize| (get(i + 1).y - get(i).y) / run(i);
        let tangent = |i: isize| {
            let (a, c) = (slope(i - 1), slope(i));
            if a * c <= 0.0 { 0.0 } else { 2.0 * a * c / (a + c) }
        };
        let mut way = Self { at: vec![], right: vec![], s: vec![] };
        for i in 0..n as isize - 1 {
            let (p0, p1, p2, p3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
            let long = run(i);
            let k = (long / 0.5).ceil() as i32;
            let (m1, m2) = ((p2 - p0) / (run(i - 1) + long) * long, (p3 - p1) / (run(i + 1) + long) * long);
            let (e1, e2) = (if i == 0 { slope(0) } else { tangent(i) } * long, if i == n as isize - 2 { slope(i) } else { tangent(i + 1) } * long);
            for j in if i == 0 { 0 } else { 1 }..=k {
                let t = j as f32 / k as f32;
                let (t2, t3) = (t * t, t * t * t);
                let f = [2.0 * t3 - 3.0 * t2 + 1.0, t3 - 2.0 * t2 + t, -2.0 * t3 + 3.0 * t2, t3 - t2];
                let p = p1 * f[0] + m1 * f[1] + p2 * f[2] + m2 * f[3];
                way.at.push(p.with_y(p1.y * f[0] + e1 * f[1] + p2.y * f[2] + e2 * f[3]));
            }
        }
        let last = way.at.len() - 1;
        let mut s = 0.0;
        for i in 0..=last {
            let d = (way.at[(i + 1).min(last)] - way.at[i.saturating_sub(1)]).with_y(0.0).normalize_or(Vec3::Z);
            way.right.push(vec3(-d.z, 0.0, d.x));
            if i > 0 {
                s += way.at[i].distance(way.at[i - 1]);
            }
            way.s.push(s);
        }
        way
    }
    pub(super) fn len(&self) -> f32 {
        *self.s.last().unwrap()
    }
    /// Place `v` metres along it, and the direction to its right.
    pub(super) fn eval(&self, v: f32) -> (Vec3, Vec3) {
        let k = self.s.partition_point(|s| *s <= v).clamp(1, self.s.len() - 1);
        let t = (v - self.s[k - 1]) / (self.s[k] - self.s[k - 1]);
        (self.at[k - 1].lerp(self.at[k], t), self.right[k - 1].lerp(self.right[k], t.clamp(0.0, 1.0)).normalize_or(Vec3::X))
    }
}
/// Street of real stones along a smooth curve through points, which are the middle of its surface. No steeper than 20 degrees: use stairs
/// beyond that. It is level across.
pub(in crate::world::level) fn street(b: &mut Builder, points: &[Vec3], d: &Street) {
    let way = Way::new(points);
    let mut w = Work::default();
    let (half, long) = (d.width * 0.5, way.len());
    let map = |u: f32, v: f32, l: f32| {
        let (p, r) = way.eval(v);
        p + r * u + Vec3::Y * l
    };
    let age = Age { soil: points.iter().map(|p| p.y).fold(f32::MAX, f32::min) - 4.0, moss: 0.0 };
    let cut = |q: Vec2| {
        let p = flat(map(q.x, q.y, 0.0));
        d.cut.iter().map(|s| s.depth(p)).fold(-1e4, f32::max)
    };
    let kerb = if d.kerb { 0.36 } else { 0.0 };
    // Gutter along one kerb.
    let (gut, deep) = (0.42, 0.11);
    let gutter = d.runnel.map(|s| {
        let a = s.signum() * (half - kerb - 0.06);
        let c = a - s.signum() * gut;
        [a.min(c), a.max(c)]
    });
    let mut across = vec![[-half, 0.0], [half, 0.0]];
    if let Some([a, c]) = gutter {
        across.extend([[a, 0.0], [a + 0.05, -deep], [c - 0.05, -deep], [c, 0.0]]);
        across.sort_by(|a, b| a[0].total_cmp(&b[0]));
    }
    let n = (long / 0.75).ceil() as i32;
    let vs: Vec<f32> = (0..=n).map(|k| long * k as f32 / n as f32).collect();
    let surface = |g: &mut Buf, drop: f32, c: Vec3| {
        let base = g.verts.len() as u32;
        for v in &vs {
            for a in &across {
                let p = map(a[0], *v, a[1] - drop);
                g.vert(p, Vec3::Y, [0.0; 2], c, 0.0);
            }
        }
        let m = across.len() as u32;
        for (k, i) in (0..n as u32).flat_map(|k| (0..m - 1).map(move |i| (k, i))) {
            let a = base + k * m + i;
            g.idx.extend([a, a + 1, a + m + 1, a, a + m + 1, a + m]);
        }
    };
    surface(&mut w.hull, 0.0, Vec3::ONE);
    if d.style != Style::Planks {
        surface(w.buf(MASON), 0.045, SOLE);
    }
    for s in [-1.0, 1.0] {
        let side = |u: f32, v: f32, l: f32| map(s * (half + l), u, v);
        strip(&mut w.hull, &side, &vs, [-FOOTING, 0.0], 0.0, &|_| Vec3::ONE);
        strip(w.buf(MASON), &side, &vs, [-FOOTING, -0.05], -UNDER, &|p| age.on(p, BED));
        if d.kerb {
            let m = (long / 1.3).round().max(1.0) as i32;
            let joint = |k: i32| if k == 0 || k == m { k as f32 } else { k as f32 + (h(k, d.seed, s as i32 + 5) - 0.5) * 0.5 } * long / m as f32;
            for k in 0..m {
                let (v0, v1) = (joint(k), joint(k + 1));
                if cut(vec2(s * half, (v0 + v1) * 0.5)) > 0.1 {
                    continue;
                }
                let tone = stone_tone(h(k, d.seed, 9 + s as i32), 0.6) * 0.98;
                let moss = Age { soil: map(0.0, (v0 + v1) * 0.5, 0.0).y - 0.9, moss: 0.7 };
                let cols = ((v1 - v0) / 0.8).ceil() as usize;
                let top = |a: f32, c: f32, l: f32| map(s * c, a, l);
                cushion(w.buf(MASON), &top, [v0, v1, half - kerb, half], cols, Cut { lift: (h(k, d.seed, 15) - 0.5) * 0.012, ..Cut::FLOOR }, &|p| moss.on(p, tone));
                cushion(w.buf(MASON), &side, [v0, v1, -0.42, 0.0], cols, Cut { sink: 0.03, ..Cut::WALL }, &|p| moss.on(p, tone * 0.96));
            }
        }
    }
    let sides = |q: Vec2| {
        let mut d = [half - kerb - q.x, half - kerb + q.x, q.y, long - q.y];
        if let Some([a, c]) = gutter {
            if a > 0.0 { d[0] = a - q.x } else { d[1] = q.x - c }
        }
        d
    };
    let (lo, hi) = (vec2(-half + kerb, 0.0), vec2(half - kerb, long));
    let size = Paving::new(d.style, 0.0, Rim::Cut, 0).size * if d.style == Style::Cobble { 1.0 } else { (d.width / 5.0).clamp(0.72, 1.0) };
    let stones: Stones = match d.style {
        Style::Flagstone | Style::Cobble => cells(lo, hi, size, 0.6, d.seed).into_iter().enumerate().map(|(k, c)| (c, stone_tone(h(k as i32, d.seed, 21), 0.9))).collect(),
        Style::Planks => courses(lo, hi, 12.0, 0.025, d.seed),
        _ => courses(lo, hi, size, 0.8, d.seed),
    };
    lay(&mut w, stones, &Lay { map: &map, sides: &sides, cut: &cut, ruin: d.ruin, ragged: false, style: d.style, age, seed: d.seed });
    if let Some([a, c]) = gutter {
        let m = (long / 0.9).round() as i32;
        let floor = |u: f32, v: f32, l: f32| map(u, v, l - deep);
        for k in 0..m {
            let (v0, v1) = (long * k as f32 / m as f32, long * (k + 1) as f32 / m as f32);
            if cut(vec2(a, (v0 + v1) * 0.5)) > 0.0 {
                continue;
            }
            let tone = vec3(0.5, 0.6, 0.52) * (0.85 + 0.25 * h(k, d.seed, 77));
            cushion(w.buf(MASON), &floor, [a + 0.03, c - 0.03, v0, v1], 1, Cut { joint: 0.02, sink: 0.02, ..Cut::FLOOR }, &|_| tone);
            let p = [map(a + 0.02, v0, -0.035), map(c - 0.02, v0, -0.035), map(c - 0.02, v1, -0.035), map(a + 0.02, v1, -0.035)];
            w.buf(Mat::Water).quad(p, Vec3::Y, [[1.2, 0.0]; 4], [1.0; 4]);
        }
    }
    if d.style == Style::Planks {
        std::mem::swap(&mut w.hull, &mut w.timber);
    }
    let steps = (long / 2.0).ceil() as i32;
    for k in 0..steps {
        let (p, r) = way.eval(long * (k as f32 + 0.5) / steps as f32);
        b.footprints.push(Footprint { center: flat(p), half: vec2(half, long / steps as f32 * 0.5 + 0.1), yaw: dir_yaw(vec3(r.z, 0.0, -r.x)), y: p.y });
    }
    w.done(b);
}
