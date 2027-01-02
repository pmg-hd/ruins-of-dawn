//! Walls of any plan: courses of stones along a line, with openings, ledges, broken tops, plaster, and the surface she can touch.
//! Everything that is drawn and everything that is solid comes from the same courses.
use super::{stones::*, *};

/// Line in plan (x, z) that a wall follows. Its front is on the right of whoever walks along it; around a closed one it is outside.
#[derive(Clone, Debug)]
pub(in crate::world::level) struct Line {
    at: Vec<Vec2>,
    out: Vec<Vec2>,
    s: Vec<f32>,
    turn: Vec<f32>,
    bends: Vec<Bend>,
    closed: bool,
}
/// Rounded corner of a line.
#[derive(Clone, Copy, Debug)]
struct Bend {
    u: f32,
    middle: Vec2,
    r: f32,
    /// Outward direction half way around it.
    out: Vec2,
    /// To which side of the line its middle lies: 1 outwards, -1 inwards.
    side: f32,
    /// Half of its angle.
    half: f32,
}
/// Angle between two sides of something that looks round at arm's length.
pub(super) fn facet(r: f32) -> f32 {
    (0.03 / r.max(0.05)).sqrt().clamp(0.1, 0.27)
}
impl Line {
    /// Through points, with corners rounded to a radius of `round`. The points of a closed line may come in either order.
    pub(in crate::world::level) fn new(points: &[Vec2], round: f32, closed: bool) -> Self {
        let mut p = points.to_vec();
        if closed && area(&p) > 0.0 {
            p.reverse();
        }
        let n = p.len();
        let mut line = Self { at: vec![], out: vec![], s: vec![], turn: vec![], bends: vec![], closed };
        for i in 0..n {
            if !closed && (i == 0 || i == n - 1) {
                let d = if i == 0 { p[1] - p[0] } else { p[i] - p[i - 1] };
                line.add(p[i], d.normalize_or(Vec2::X).perp());
                continue;
            }
            let (a, c) = (p[i] - p[(i + n - 1) % n], p[(i + 1) % n] - p[i]);
            let (d0, d1) = (a.normalize_or(Vec2::X), c.normalize_or(Vec2::X));
            let (sine, cosine) = (d0.perp_dot(d1), d0.dot(d1));
            let bend = sine.abs().atan2(cosine);
            if bend < 0.01 {
                line.add(p[i], d0.perp());
                continue;
            }
            let half = (bend * 0.5).tan();
            let t = (round.max(0.06) * half).min(a.length().min(c.length()) * 0.48);
            let (r, sign) = (t / half, sine.signum());
            let centre = p[i] - d0 * t + d0.perp() * sign * r;
            let steps = (bend / facet(r)).ceil().max(1.0) as usize;
            for k in 0..=steps {
                let out = Vec2::from_angle(sign * bend * k as f32 / steps as f32).rotate(d0.perp());
                line.add(centre - out * sign * r, out);
            }
            let (s1, s0) = (line.len(), line.s[line.s.len() - 1 - steps]);
            line.bends.push(Bend { u: (s0 + s1) * 0.5, middle: centre, r, out: Vec2::from_angle(sign * bend * 0.5).rotate(d0.perp()), side: sign, half: bend * 0.5 });
        }
        if closed {
            line.add(line.at[0], line.out[0]);
        }
        line
    }
    pub(in crate::world::level) fn ring(at: Vec2, r: f32) -> Self {
        let n = (TAU / facet(r)).ceil().max(24.0) as usize;
        let mut line = Self { at: vec![], out: vec![], s: vec![], turn: vec![], bends: vec![], closed: true };
        for k in 0..=n {
            let d = Vec2::from_angle(-TAU * (k % n) as f32 / n as f32);
            line.add(at + d * r, d);
        }
        line
    }
    /// Circle whose front looks to its middle.
    pub(in crate::world::level) fn hollow(at: Vec2, r: f32) -> Self {
        Self { closed: true, ..Self::arc(at, r, TAU, 0.0) }
    }
    /// Part of a circle, from one bearing (yaw, in radians) to another. Its front looks outwards where `a1` is larger than `a0`.
    pub(in crate::world::level) fn arc(at: Vec2, r: f32, a0: f32, a1: f32) -> Self {
        let n = ((a1 - a0).abs() / facet(r)).ceil().max(1.0) as usize;
        let side = if a1 > a0 { 1.0 } else { -1.0 };
        let mut line = Self { at: vec![], out: vec![], s: vec![], turn: vec![], bends: vec![], closed: false };
        for k in 0..=n {
            let (sn, cs) = (a0 + (a1 - a0) * k as f32 / n as f32).sin_cos();
            line.add(at + vec2(sn, cs) * r, vec2(sn, cs) * side);
        }
        line
    }
    /// Rectangle with rounded corners. `half` is its half size along the local X and Z of `yaw`.
    pub(in crate::world::level) fn rect(at: Vec2, half: Vec2, yaw: f32, round: f32) -> Self {
        let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| at + turned_by(vec2(x, z) * half, yaw));
        Self::new(&p, round, true)
    }
    fn add(&mut self, at: Vec2, out: Vec2) {
        let (s, turn) = match self.at.last() {
            Some(l) => (self.s.last().unwrap() + l.distance(at), self.turn.last().unwrap() + self.out.last().unwrap().angle_to(out).abs()),
            None => (0.0, 0.0),
        };
        self.at.push(at);
        self.out.push(out);
        self.s.push(s);
        self.turn.push(turn);
    }
    pub(in crate::world::level) fn len(&self) -> f32 {
        *self.s.last().unwrap()
    }
    /// Place along it, in metres, that lies closest to `p`.
    pub(in crate::world::level) fn near(&self, p: Vec2) -> f32 {
        let on = |k: usize| {
            let d = self.at[k + 1] - self.at[k];
            let t = ((p - self.at[k]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            ((self.at[k] + d * t).distance_squared(p), self.s[k] + (self.s[k + 1] - self.s[k]) * t)
        };
        (0..self.at.len() - 1).map(on).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
    }
    fn find(&self, u: f32) -> (usize, f32) {
        let u = if self.closed { u.rem_euclid(self.len()) } else { u };
        let k = self.s.partition_point(|s| *s <= u).clamp(1, self.s.len() - 1);
        (k - 1, (u - self.s[k - 1]) / (self.s[k] - self.s[k - 1]).max(1e-6))
    }
    /// Place and outward direction at `u` metres from its start.
    pub(in crate::world::level) fn eval(&self, u: f32) -> (Vec2, Vec2) {
        let (k, t) = self.find(u);
        // Straight on beyond its ends.
        let n = self.out[k].lerp(self.out[k + 1], t.clamp(0.0, 1.0)).normalize_or(self.out[k]);
        (self.at[k].lerp(self.at[k + 1], t), n)
    }
    /// Place `d` metres out of the line (negative: behind it). Beyond the middle of a rounded corner the faces meet in a sharp one.
    pub(super) fn shift(&self, u: f32, d: f32) -> Vec2 {
        let (p, n) = self.eval(u);
        let q = p + n * d;
        for b in self.bends.iter().filter(|b| b.side * d > b.r) {
            let over = d.abs() - b.r;
            let mut away = u - b.u;
            if self.closed {
                away -= self.len() * (away / self.len()).round();
            }
            if away.abs() > (over * b.half.tan() + b.r * b.half) * 1.4 + 0.02 {
                continue;
            }
            if (q - b.middle).dot(-b.out.perp()) * away <= 1e-5 {
                return b.middle + b.out * b.side * over / b.half.cos();
            }
        }
        q
    }
    fn bend(&self, u0: f32, u1: f32) -> f32 {
        let at = |u: f32| {
            let (k, t) = self.find(u);
            let laps = if self.closed { (u / self.len()).floor() * self.turn.last().unwrap() } else { 0.0 };
            self.turn[k] + (self.turn[k + 1] - self.turn[k]) * t.clamp(0.0, 1.0) + laps
        };
        at(u1) - at(u0)
    }
    pub(super) fn cols(&self, u0: f32, u1: f32) -> usize {
        // So many that the middle of a side lies no deeper than 5 mm, and that corners look round.
        let bend = self.bend(u0 + 1e-3, u1 - 1e-3);
        ((bend / 0.2).max(((u1 - u0) * bend / 0.04).sqrt()).ceil() as usize).max(1)
    }
    /// Places where the line bends between `u0` and `u1`, both included.
    pub(super) fn knots(&self, u0: f32, u1: f32) -> Vec<f32> {
        let mut v = vec![u0];
        let laps = if self.closed { -1..=2 } else { 0..=0 };
        for lap in laps {
            v.extend(self.s.iter().map(|s| s + lap as f32 * self.len()).filter(|s| *s > u0 + 1e-3 && *s < u1 - 1e-3));
        }
        v.push(u1);
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        v
    }
}
/// Local X and Z of a yaw, in plan.
pub(super) fn turned_by(v: Vec2, yaw: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    vec2(v.x * c + v.y * s, v.y * c - v.x * s)
}

/// Part of the height of a wall with courses of its own. Offsets are measured from the line, outwards in front and inwards at the back.
#[derive(Clone, Copy)]
pub(super) struct Band {
    pub y: [f32; 2],
    pub front: [f32; 2],
    pub back: [f32; 2],
    pub course: f32,
    /// Mean length of its stones.
    pub long: f32,
    pub tint: Vec3,
    /// How much the stones differ in tone and depth.
    pub rough: f32,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Hole {
    pub u: [f32; 2],
    pub y: [f32; 2],
    /// How far the frame around it stands out of the line. Courses that stand out further show their ends.
    pub frame: f32,
}
pub(super) type Mask<'a> = &'a dyn Fn(f32, f32) -> f32;
pub(super) struct Bond<'a> {
    pub line: &'a Line,
    pub bands: &'a [Band],
    /// Height of a broken top along the wall.
    pub top: Option<&'a dyn Fn(f32) -> f32>,
    pub holes: &'a [Hole],
    /// Nothing is drawn or solid behind it.
    pub blind: bool,
    /// Where it is positive, plaster hides the stones: in front and at the back.
    pub cover: [Option<Mask<'a>>; 2],
    pub age: Age,
    pub seed: i32,
}
struct Row {
    y: [f32; 2],
    front: [f32; 2],
    back: [f32; 2],
    pieces: Vec<[f32; 2]>,
    tint: Vec3,
    rough: f32,
}
/// What is left of `from` after taking away `list`, which may lie a lap ahead or behind.
fn minus(from: [f32; 2], list: impl Iterator<Item = [f32; 2]>, lap: Option<f32>) -> Vec<[f32; 2]> {
    let mut left = vec![from];
    for h in list {
        for d in lap.map_or(vec![0.0], |l| vec![-l, 0.0, l]) {
            let (a, c) = (h[0] + d, h[1] + d);
            left = left
                .into_iter()
                .flat_map(|[u0, u1]| if c <= u0 || a >= u1 { vec![[u0, u1]] } else { vec![[u0, a], [c, u1]] })
                .filter(|[u0, u1]| u1 - u0 > 0.05)
                .collect();
        }
    }
    left
}
/// Strip along a wall between two heights or depths.
pub(super) fn strip(g: &mut Buf, at: Map, knots: &[f32], v: [f32; 2], lift: f32, paint: Paint) {
    let scale = g.uv_scale;
    let base = g.verts.len() as u32;
    for u in knots {
        let (p, q) = (at(*u, v[0], lift), at(*u, v[1], lift));
        let n = (at(*u, v[0], lift + 0.5) - p).normalize_or(Vec3::Y);
        for p in [p, q] {
            g.vert(p, n, box_uv(p, n, scale), paint(p), 0.0);
        }
    }
    for k in 0..knots.len() as u32 - 1 {
        let i = base + k * 2;
        let p = |k: u32| Vec3::from(g.verts[(i + k) as usize].pos);
        let n = Vec3::from(g.verts[i as usize].normal) + Vec3::from(g.verts[i as usize + 2].normal);
        let flip = ((p(2) + p(3) - p(0) - p(1)).cross(p(1) + p(3) - p(0) - p(2))).dot(n) < 0.0;
        g.idx.extend(if flip { [i, i + 1, i + 3, i, i + 3, i + 2] } else { [i, i + 3, i + 1, i, i + 2, i + 3] });
    }
}
const PLAIN: fn(Vec3) -> Vec3 = |_| Vec3::ONE;

impl Bond<'_> {
    fn rows(&self) -> Vec<Row> {
        let lap = self.line.closed.then(|| self.line.len());
        let long = self.line.len();
        let mut rows: Vec<Row> = vec![];
        for (b, band) in self.bands.iter().enumerate() {
            let [y0, y1] = band.y;
            let mut cuts = vec![y0, y1];
            for y in self.holes.iter().flat_map(|h| h.y).filter(|y| *y > y0 + 0.12 && *y < y1 - 0.12) {
                if cuts.iter().all(|c| (c - y).abs() > 0.1) {
                    cuts.push(y);
                }
            }
            cuts.sort_by(f32::total_cmp);
            let mut ys = vec![y0];
            for c in cuts.windows(2) {
                let n = ((c[1] - c[0]) / band.course).round().max(1.0) as i32;
                let step = (c[1] - c[0]) / n as f32;
                ys.extend((1..n).map(|k| c[0] + (k as f32 + (h(self.seed + k, b as i32, 5) - 0.5) * 0.36) * step));
                ys.push(c[1]);
            }
            for (k, y) in ys.windows(2).enumerate() {
                let (k, on) = (k as i32 + b as i32 * 20, |o: [f32; 2], y: f32| o[0] + (o[1] - o[0]) * (y - y0) / (y1 - y0).max(1e-3));
                let n = (long / band.long).round().max(if self.line.closed { 4.0 } else { 1.0 }) as i32;
                let step = long / n as f32;
                let wob = |i: i32| (h(i.rem_euclid(n), k, self.seed * 3 + 1) - 0.5) * 0.5;
                let shift = if k % 2 == 0 { 0.0 } else { 0.5 };
                let joints: Vec<f32> = if self.line.closed {
                    (0..=n).map(|i| (i as f32 + shift + wob(i)) * step).collect()
                } else {
                    let mut j = vec![0.0];
                    j.extend((0..n).map(|i| (i as f32 + if shift > 0.0 { 0.5 } else { 1.0 } + wob(i)) * step).filter(|u| *u < long - step * 0.3));
                    j.push(long);
                    j
                };
                let holes = || self.holes.iter().filter(|h| y[0] < h.y[1] - 0.04 && y[1] > h.y[0] + 0.04).map(|h| h.u);
                let mut pieces: Vec<[f32; 2]> = joints.windows(2).flat_map(|j| minus([j[0], j[1]], holes(), lap)).collect();
                if let Some(top) = self.top {
                    pieces.retain(|p| y[1] <= top((p[0] + p[1]) * 0.5) + 0.12);
                    // Nothing hangs in the air.
                    if let Some(under) = rows.last().filter(|_| self.holes.iter().all(|h| h.frame >= 0.0)) {
                        pieces.retain(|p| {
                            let bare: f32 = minus(*p, under.pieces.iter().copied(), lap).iter().map(|b| b[1] - b[0]).sum();
                            let over = self.holes.iter().any(|h| (h.y[1] - y[0]).abs() < 0.06 && h.u[0] < p[1] && h.u[1] > p[0]);
                            over || bare < (p[1] - p[0]) * 0.45
                        });
                    }
                }
                rows.push(Row { y: [y[0], y[1]], front: [on(band.front, y[0]), on(band.front, y[1])], back: [on(band.back, y[0]), on(band.back, y[1])], pieces, tint: band.tint, rough: band.rough });
            }
        }
        rows
    }

    /// Height up to which the wall really stands at a place along it, when its top is broken.
    pub(super) fn skyline(&self) -> impl Fn(f32) -> f32 + use<> {
        let mut steps: Vec<[f32; 3]> = self.rows().iter().flat_map(|r| r.pieces.iter().map(|p| [p[0], p[1], r.y[1]]).collect::<Vec<_>>()).collect();
        steps.sort_by(|a, b| b[2].total_cmp(&a[2]));
        let lap = if self.line.closed { self.line.len() } else { 1e6 };
        move |u| [-0.1, 0.0, 0.1].map(|d| steps.iter().find(|s| [0.0, -lap, lap].iter().any(|l| u + d + l >= s[0] && u + d + l <= s[1])).map_or(-1e3, |s| s[2])).into_iter().fold(f32::MAX, f32::min)
    }
    pub(super) fn build(&self, w: &mut Work) {
        let rows = self.rows();
        let line = self.line;
        let lap = line.closed.then(|| line.len());
        let age = self.age;
        
        for (r, row) in rows.iter().enumerate() {
            let ([y0, y1], tall) = (row.y, row.y[1] - row.y[0]);
            let bed = |p: Vec3| age.on(p, BED * row.tint);
            let below = r.checked_sub(1).map(|r| &rows[r]);
            let side = |front: bool| {
                let (o, s) = if front { (row.front, 1.0) } else { (row.back, -1.0) };
                let slope = (o[0] - o[1]) / tall;
                let (out, up) = (1.0 / (1.0 + slope * slope).sqrt(), slope / (1.0 + slope * slope).sqrt());
                move |u: f32, v: f32, lift: f32| {
                    let q = line.shift(u, s * (o[0] - slope * (v - y0))) + line.eval(u).1 * s * lift * out;
                    vec3(q.x, v + lift * up, q.y)
                }
            };
            let over = |u: f32, v: f32, lift: f32| {
                let q = line.shift(u, v);
                vec3(q.x, y1 + lift, q.y)
            };
            // Runs of stones without a gap.
            let mut runs: Vec<[f32; 2]> = vec![];
            for p in &row.pieces {
                match runs.last_mut() {
                    Some(l) if (l[1] - p[0]).abs() < 2e-3 => l[1] = p[1],
                    _ => runs.push(*p),
                }
            }
            let whole = lap.is_some_and(|l| runs.len() == 1 && runs[0][1] - runs[0][0] > l - 1e-2);
            if let Some(l) = lap.filter(|_| !whole && runs.len() > 1)
                && (runs[0][0] + l - runs.last().unwrap()[1]).abs() < 2e-3
            {
                let first = runs.remove(0);
                runs.last_mut().unwrap()[1] = first[1] + l;
            }
            for front in [true, false] {
                if !front && self.blind {
                    continue;
                }
                let at = side(front);
                for run in &runs {
                    let knots = line.knots(run[0], run[1]);
                    // Down behind the ledge of the course below.
                    let set = below.is_some_and(|b| if front { b.front[1] > row.front[0] + 0.01 } else { b.back[1] > row.back[0] + 0.01 });
                    // And up behind one that hangs over it.
                    let hung = rows.get(r + 1).is_some_and(|a| if front { a.front[0] > row.front[1] + 0.01 } else { a.back[0] > row.back[1] + 0.01 });
                    strip(w.buf(MASON), &at, &knots, [if set { y0 - 0.07 } else { y0 }, if hung { y1 + 0.03 } else { y1 }], -UNDER, &bed);
                    strip(&mut w.hull, &at, &knots, [y0, y1], 0.0, &PLAIN);
                }
                for (k, p) in row.pieces.iter().enumerate() {
                    let roll = |s: i32| h(k as i32 + self.seed * 11, r as i32 * 5 + front as i32, s);
                    let hidden = self.cover[!front as usize].is_some_and(|m| {
                        let n = ((p[1] - p[0]) / 0.3).ceil() as i32;
                        (0..=n).all(|i| [0.0, 0.5, 1.0].iter().all(|t| m(p[0] + (p[1] - p[0]) * i as f32 / n as f32, y0 + tall * t) > 0.1))
                    });
                    if hidden {
                        continue;
                    }
                    let tone = stone_tone(roll(1), row.rough) * row.tint * (1.0 + (roll(2) - 0.5) * 0.2 * row.rough);
                    let deep = if roll(6) < 0.05 * row.rough { -0.006 } else { 0.0 };
                    let cut = Cut { lift: ((roll(3) - 0.5) * 0.018 - 0.005) * row.rough + deep, tilt: vec2(roll(4) - 0.5, roll(5) - 0.5) * 0.02 * row.rough, ..Cut::WALL };
                    cushion(w.buf(MASON), &at, [p[0], p[1], y0, y1], line.cols(p[0], p[1]), cut, &|p| age.on(p, tone));
                }
            }
            // Ends, where the courses stop.
            if !whole {
                for (run, end) in runs.iter().flat_map(|r| [(r, 0), (r, 1)]) {
                    let u = run[end];
                    let framed = self.holes.iter().any(|h| row.front[0] < h.frame + 0.02 && h.u.iter().any(|e| lap.map_or(vec![0.0], |l| vec![-l, 0.0, l]).iter().any(|d| (e + d - u).abs() < 0.03)) && y0 < h.y[1] - 0.04 && y1 > h.y[0] + 0.04);
                    let s = if end == 0 { -1.0 } else { 1.0 };
                    let at = |v: f32, y: f32, lift: f32| {
                        let (p, n) = line.eval(u);
                        let t = (y - y0) / tall;
                        let (f, k) = (row.front[0] + (row.front[1] - row.front[0]) * t, row.back[0] + (row.back[1] - row.back[0]) * t);
                        let q = p + n * (f - (f + k) * v) - n.perp() * s * lift;
                        vec3(q.x, y, q.y)
                    };
                    strip(&mut w.hull, &at, &[0.0, 1.0], [y0, y1], 0.0, &PLAIN);
                    if !framed {
                        // In metres, for the joints.
                        let wide = row.front[0] + row.back[0];
                        let tone = stone_tone(h(r as i32, end as i32, self.seed), row.rough) * row.tint;
                        cushion(w.buf(MASON), &|v, y, l| at(v / wide, y, l), [0.0, wide, y0, y1], 1, Cut { joint: 0.0, ..Cut::WALL }, &|p| age.on(p, tone));
                    }
                }
            }
            // Tops that nothing stands on.
            let above = rows.get(r + 1);
            for (k, p) in row.pieces.iter().enumerate() {
                let bare = match above {
                    Some(a) => minus(*p, a.pieces.iter().copied(), lap),
                    None => vec![*p],
                };
                let tone = stone_tone(h(k as i32, r as i32, self.seed + 9), row.rough) * row.tint * 1.02;
                let lay = |w: &mut Work, a: f32, c: f32, v0: f32, v1: f32, sole: [f32; 2]| {
                    strip(&mut w.hull, &over, &line.knots(a, c), [v0, v1], 0.0, &PLAIN);
                    strip(w.buf(MASON), &over, &line.knots(a, c), sole, -UNDER, &bed);
                    // Its sides hide the joint with the faces below it.
                    cushion(w.buf(MASON), &over, [a, c, v0 - 0.008, v1 + 0.008], line.cols(a, c), Cut { sink: 0.03, lift: (h(k as i32, r as i32, 77) - 0.5) * 0.012, ..Cut::WALL }, &|p| age.on(p, tone));
                };
                for [a, c] in &bare {
                    let back = if self.blind { -row.back[1].max(0.02) } else { -row.back[1] };
                    lay(w, *a, *c, back, row.front[1], [back + 0.01, row.front[1] - 0.01]);
                }
                let Some(a) = above else { continue };
                for front in [true, false] {
                    if !front && self.blind {
                        continue;
                    }
                    let (s, own, next) = if front { (1.0, row.front[1], a.front[0]) } else { (-1.0, row.back[1], a.back[0]) };
                    let step = own - next;
                    for [u0, u1] in covered(*p, &bare) {
                        if step > 0.02 {
                            let (v0, v1) = (s * (next - 0.015), s * own);
                            // Its bed reaches below the next course.
                            let (b0, b1) = (s * (next - 0.09), s * (own - 0.01));
                            lay(w, u0, u1, v0.min(v1), v0.max(v1), [b0.min(b1), b0.max(b1)]);
                        } else if step < -0.02 {
                            let knots = line.knots(u0, u1);
                            let under = |u: f32, v: f32, l: f32| up(line.shift(u, s * v), y1 - l);
                            strip(w.buf(MASON), &under, &knots, [own - 0.09, next], 0.0, &|p| age.on(p, a.tint * 0.72));
                            strip(&mut w.hull, &under, &knots, [own - 0.02, next], 0.0, &PLAIN);
                        }
                    }
                }
            }
        }
    }
}
/// The parts of `p` that are not in `bare`.
fn covered(p: [f32; 2], bare: &[[f32; 2]]) -> Vec<[f32; 2]> {
    minus(p, bare.iter().copied(), None)
}
/// Cream, honey, grey and rose: the quarries of the city.
pub(super) fn stone_tone(t: f32, rough: f32) -> Vec3 {
    const QUARRY: [Vec3; 6] = [vec3(0.84, 0.86, 0.84), vec3(1.0, 0.985, 0.94), vec3(0.98, 0.92, 0.81), vec3(1.0, 0.975, 0.91), vec3(0.95, 0.87, 0.79), vec3(0.88, 0.91, 0.85)];
    QUARRY[3].lerp(mix(&QUARRY, t), rough.clamp(0.0, 1.0))
}

/// Coat of plaster with ragged edges over part of a face: it lies where `mask` is positive, in the colour that `hue` gives at each height.
pub(super) fn plaster(w: &mut Work, at: Map, us: &[f32], vs: &[f32], mask: Mask, lift: f32, hue: &dyn Fn(f32, f32) -> Vec3, age: Age) {
    let g = w.buf(MASON);
    let scale = g.uv_scale;
    for (v, u) in vs.windows(2).flat_map(|v| us.windows(2).map(move |u| (v, u))) {
        let c = [vec2(u[0], v[0]), vec2(u[1], v[0]), vec2(u[1], v[1]), vec2(u[0], v[1])];
        let m = c.map(|c| mask(c.x, c.y));
        if m.iter().all(|m| *m <= 0.0) {
            continue;
        }
        let mut poly: Vec<(Vec2, bool)> = vec![];
        for i in 0..4 {
            let k = (i + 1) % 4;
            if m[i] > 0.0 {
                poly.push((c[i], false));
            }
            if (m[i] > 0.0) != (m[k] > 0.0) {
                // The side that starts where it leaves the plaster is the torn one.
                poly.push((c[i].lerp(c[k], m[i] / (m[i] - m[k])), m[i] > 0.0));
            }
        }
        let tint = hue((u[0] + u[1]) * 0.5, (v[0] + v[1]) * 0.5);
        let base = g.verts.len() as u32;
        let normal = |u: f32| (at(u, v[0], 0.5) - at(u, v[0], 0.0)).normalize_or(Vec3::Y);
        let n = normal((u[0] + u[1]) * 0.5);
        let (x, y) = (at(u[1], v[0], 0.0) - at(u[0], v[0], 0.0), at(u[0], v[1], 0.0) - at(u[0], v[0], 0.0));
        if x.length() < 0.004 {
            continue;
        }
        let flip = x.cross(y).dot(n) < 0.0;
        for (q, _) in &poly {
            let p = at(q.x, q.y, lift);
            let n = normal(q.x);
            g.vert(p, n, box_uv(p, n, scale), age.on(p, tint), 0.0);
        }
        for i in 1..poly.len() as u32 - 1 {
            g.idx.extend(if flip { [base, base + i + 1, base + i] } else { [base, base + i, base + i + 1] });
        }
        for i in (0..poly.len()).filter(|i| poly[*i].1) {
            let (a, c) = (poly[i].0, poly[(i + 1) % poly.len()].0);
            let (p, q) = (at(a.x, a.y, lift), at(c.x, c.y, lift));
            if p.distance(q) < 0.01 {
                continue;
            }
            let (r, s) = (at(c.x, c.y, -0.01), at(a.x, a.y, -0.01));
            let mid = at((a.x + c.x) * 0.5, (a.y + c.y) * 0.5, lift);
            let inside = poly.iter().map(|q| at(q.0.x, q.0.y, lift)).sum::<Vec3>() / poly.len() as f32;
            let out = (mid - inside).normalize_or(n);
            let old = g.tint;
            g.tint = vec3(0.83, 0.76, 0.62);
            quad(g, [p, q, r, s], (out + n * 0.3).normalize());
            g.tint = old;
        }
    }
}
/// Grid lines between two places, at most `step` apart, through all of `through`.
pub(super) fn grid(a: f32, c: f32, step: f32, through: &[f32]) -> Vec<f32> {
    let mut v = vec![a, c];
    v.extend(through.iter().copied().filter(|t| *t > a + 0.02 && *t < c - 0.02));
    v.sort_by(f32::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 0.015);
    let mut out = vec![v[0]];
    for w in v.windows(2) {
        let n = ((w[1] - w[0]) / step).ceil().max(1.0) as i32;
        out.extend((1..=n).map(|k| w[0] + (w[1] - w[0]) * k as f32 / n as f32));
    }
    out
}
