//! Walls of any length with arched openings, and the joinery around them: casings, windows, skirting, panelling, cornices, railings and
//! floors laid in patterns. Along a wall, places are world coordinates, so that what lines up in the plan lines up in the numbers.
use super::*;
use crate::world::level::shapes::box_uv;
use std::collections::BTreeMap;

/// Half the thickness of an outer wall and of a partition.
pub(super) const THICK: f32 = 0.275;
pub(super) const THIN: f32 = 0.09;

/// Opening with a round or flattened arch. A door has no sill.
#[derive(Clone, Copy)]
pub(super) struct Hole {
    pub at: f32,
    pub r: f32,
    pub sill: f32,
    pub spring: f32,
    /// Height of the arch over the springing line.
    pub rise: f32,
}
impl Hole {
    pub(super) const fn door(at: f32, r: f32, spring: f32, rise: f32) -> Self {
        Self { at, r, sill: 0., spring, rise }
    }
    pub(super) const fn window(at: f32, r: f32, sill: f32, spring: f32, rise: f32) -> Self {
        Self { at, r, sill, spring, rise }
    }
    pub(super) fn top(&self, w: f32) -> f32 {
        let t = ((w - self.at) / self.r).clamp(-1., 1.);
        self.spring + self.rise * (1. - t * t).sqrt()
    }
    /// From the foot of one jamb over the arch to the foot of the other one.
    fn path(&self) -> Vec<Vec2> {
        let mut v = vec![vec2(self.at - self.r, self.sill)];
        v.extend((0..=ARC).map(|k| {
            let w = self.at - self.r * (PI * k as f32 / ARC as f32).cos();
            vec2(w, self.top(w))
        }));
        v.push(vec2(self.at + self.r, self.sill));
        v
    }
}
const ARC: usize = 14;

/// Wall on a plane across X or Z. `n` is its front, usually the outside.
#[derive(Clone, Copy)]
pub(super) struct Wall<'a> {
    pub n: Vec3,
    pub plane: f32,
    pub from: f32,
    pub to: f32,
    pub base: f32,
    /// Its upper edge, from one end to the other.
    pub top: &'a [(f32, f32)],
    pub half: f32,
    pub holes: &'a [Hole],
    /// Plaster in front and behind.
    pub tint: [Vec3; 2],
}

impl Wall<'_> {
    pub(super) fn along(&self) -> Vec3 {
        if self.n.x.abs() > 0.5 { Z } else { X }
    }
    /// Place on the wall: along it, height over its base, and out of its middle towards the front.
    pub(super) fn p(&self, w: f32, y: f32, out: f32) -> Vec3 {
        self.along() * w + Y * (self.base + y) + self.n.abs() * self.plane + self.n * out
    }
    pub(super) fn half(&self, w: f32, y: f32, out: f32) -> Vec3 {
        self.along() * w + Y * y + self.n.abs() * out
    }
    fn roofline(&self, w: f32) -> f32 {
        let t = self.top;
        for q in t.windows(2) {
            if w <= q[1].0 {
                return q[0].1 + (q[1].1 - q[0].1) * ((w - q[0].0) / (q[1].0 - q[0].0)).clamp(0., 1.);
            }
        }
        t[t.len() - 1].1
    }

    pub(super) fn raise(&self, b: &mut Builder) {
        self.faces(b, false);
    }
    /// Only a coat of plaster on the back of a wall that is there already.
    pub(super) fn coat(&self, b: &mut Builder) {
        self.faces(b, true);
    }

    fn faces(&self, b: &mut Builder, coat: bool) {
        let half = if coat { self.half + 0.006 } else { self.half };
        let mut us: Vec<f32> = vec![self.from, self.to];
        us.extend(self.top.iter().map(|t| t.0).filter(|w| (self.from..self.to).contains(w)));
        for h in self.holes {
            us.extend((0..=ARC).map(|k| h.at - h.r * (PI * k as f32 / ARC as f32).cos()));
        }
        us.sort_by(f32::total_cmp);
        us.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        // Solid parts of every strip, as heights at its left and at its right edge.
        let mut strips = vec![];
        let mut seams: BTreeMap<usize, Vec<f32>> = BTreeMap::new();
        for k in 0..us.len() - 1 {
            let (a, c) = (us[k], us[k + 1]);
            let mid = (a + c) * 0.5;
            let mut here: Vec<&Hole> = self.holes.iter().filter(|h| (mid - h.at).abs() < h.r).collect();
            here.sort_by(|a, b| a.sill.total_cmp(&b.sill));
            let mut low = (0., 0.);
            for h in here {
                if h.sill > 0. {
                    strips.push((k, low, (h.sill, h.sill)));
                }
                low = (h.top(a), h.top(c));
            }
            strips.push((k, low, (self.roofline(a), self.roofline(c))));
        }
        for &(k, lo, hi) in &strips {
            seams.entry(k).or_default().extend([lo.0, hi.0]);
            seams.entry(k + 1).or_default().extend([lo.1, hi.1]);
        }
        for (side, tint) in [1., -1.].into_iter().zip(self.tint).skip(coat as usize) {
            let n = self.n * side;
            let mut g = Buf { tint, ..Default::default() };
            for &(k, lo, hi) in &strips {
                // Every height that the next strip uses at a shared edge is used here as well: no light gets through.
                let edge = |k: usize, lo: f32, hi: f32| {
                    let mut v: Vec<f32> = seams[&k].iter().copied().filter(|y| *y > lo + 1e-3 && *y < hi - 1e-3).collect();
                    v.extend([lo, hi]);
                    v.sort_by(f32::total_cmp);
                    v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
                    v
                };
                let (l, r) = (edge(k, lo.0, hi.0), edge(k + 1, lo.1, hi.1));
                let vert = |g: &mut Buf, w: f32, y: f32| {
                    let p = self.p(w, y, half * side);
                    // Darker at the foot, except outside above the ground floor, where the wall goes on below.
                    let shade = if side > 0. && self.base > 0. && self.half == THICK { 1. } else { 1. - 0.14 * (1. - y / 1.1).clamp(0., 1.).powi(2) };
                    // Outside the plaster has come off in places. Indoors only the half of the picture without bricks is used.
                    let weathered = tint == WALL || tint == annexe::PINK;
                    let uv = if weathered { box_uv(p, n, 9.) } else { [0.46 + 0.5 * (w - self.from) / (self.to - self.from), -y / 21.] };
                    g.vert(p, n, uv, Vec3::splat(shade), 0.)
                };
                let (mut i, mut j) = (0, 0);
                while i + 1 < l.len() || j + 1 < r.len() {
                    let left = j + 1 == r.len() || i + 1 < l.len() && l[i + 1] - lo.0 <= r[j + 1] - lo.1;
                    let q = if left { [(us[k], l[i]), (us[k + 1], r[j]), (us[k], l[i + 1])] } else { [(us[k], l[i]), (us[k + 1], r[j]), (us[k + 1], r[j + 1])] };
                    if left { i += 1 } else { j += 1 }
                    let p = q.map(|(w, y)| self.p(w, y, 0.));
                    let id = q.map(|(w, y)| vert(&mut g, w, y));
                    if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) > 0. { g.tri(id[0], id[1], id[2]) } else { g.tri(id[0], id[2], id[1]) }
                }
            }
            // The reveals take the plaster of the rooms.
            if side < 0. && !coat {
                for h in self.holes {
                    let mut path = h.path();
                    if h.sill > 0. {
                        path.push(path[0]);
                    }
                    let mid = vec2(h.at, h.spring);
                    for q in path.windows(2) {
                        let t = (q[1] - q[0]).normalize_or_zero();
                        let mut m = vec2(t.y, -t.x);
                        if m.dot(mid - (q[0] + q[1]) * 0.5) < 0. {
                            m = -m;
                        }
                        let v = [(q[0], -1.), (q[1], -1.), (q[1], 1.), (q[0], 1.)].map(|(q, s)| self.p(q.x, q.y, self.half * s));
                        let n = self.along() * m.x + Y * m.y;
                        g.quad(v, n, v.map(|p| box_uv(p, n, 9.)), [1.; 4]);
                    }
                }
            }
            if side > 0. {
                for (w, d) in [(self.from, -1.), (self.to, 1.)] {
                    let n = self.along() * d;
                    let (h, t) = (self.roofline(w), self.half);
                    let v = [self.p(w, 0., -t), self.p(w, 0., t), self.p(w, h, t), self.p(w, h, -t)];
                    g.quad(v, n, v.map(|p| box_uv(p, n, 9.)), [0.86, 0.86, 1., 1.]);
                }
            }
            cast(b, Mat::Plaster, self.p((self.from + self.to) * 0.5, 0., 0.), &g);
        }
    }

    /// Moulding around an opening, on one side of the wall.
    pub(super) fn casing(&self, b: &mut Builder, h: &Hole, side: f32, mat: Mat, tone: Vec3, wide: f32, deep: f32) {
        // Across the moulding: away from the opening, and out of the wall.
        // Those on the two sides of a partition meet inside it; a thick wall keeps its plaster in between.
        let back = if self.half < 0.15 { -self.half } else { -0.05 };
        let across = [(-0.012, back), (-0.012, deep * 0.62), (wide * 0.16, deep), (wide * 0.72, deep), (wide * 0.86, deep * 0.7), (wide, deep * 0.6), (wide, -0.02)];
        let path = h.path();
        let n = path.len();
        let mut g = Buf { tint: tone, ..Default::default() };
        let out: Vec<Vec2> = (0..n)
            .map(|k| {
                let normal = |a: Vec2, c: Vec2| {
                    let t = (c - a).normalize_or_zero();
                    vec2(-t.y, t.x)
                };
                let (a, c) = (normal(path[k.max(1) - 1], path[k.max(1)]), normal(path[k.min(n - 2)], path[k.min(n - 2) + 1]));
                let m = (a + c).normalize_or(a);
                m / m.dot(a).max(0.35)
            })
            .collect();
        for k in 0..n - 1 {
            if path[k].distance(path[k + 1]) < 1e-3 {
                continue;
            }
            for q in across.windows(2) {
                let at = |i: usize, (o, d): (f32, f32)| {
                    let v = path[i] + out[i] * o;
                    self.p(v.x, v.y, side * (self.half + d))
                };
                let v = [at(k, q[0]), at(k + 1, q[0]), at(k + 1, q[1]), at(k, q[1])];
                let core = self.p((path[k].x + path[k + 1].x) * 0.5 + out[k].x * wide * 0.5, (path[k].y + path[k + 1].y) * 0.5 + out[k].y * wide * 0.5, side * (self.half - 0.1));
                let mut m = (v[1] - v[0]).cross(v[3] - v[0]).normalize_or(self.n * side);
                if m.dot((v[0] + v[2]) * 0.5 - core) < 0. {
                    m = -m;
                }
                // Coarse along the arch, so that the grain follows it.
                let u = k as f32 * 0.37;
                g.quad(v, m, [[q[0].0 * 0.25, u], [q[0].0 * 0.25, u + 0.2], [q[1].0 * 0.25, u + 0.2], [q[1].0 * 0.25, u]], [1.; 4]);
            }
        }
        b.buf(mat, self.p(h.at, h.spring, 0.)).append(&g, Mat4::IDENTITY);
        // Keystone, and blocks for the feet of a door.
        let top = self.p(h.at, h.spring + h.rise + wide * 0.5, side * (self.half + deep * 0.5));
        trim(b, mat, top, self.half(wide * 0.42, wide * 0.72, deep * 0.5 + 0.03), tone * 1.06);
        if h.sill == 0. {
            for s in [-1., 1.] {
                let p = self.p(h.at + s * (h.r + wide * 0.5), 0.16, side * (self.half + deep * 0.5));
                trim(b, mat, p, self.half(wide * 0.58, 0.16, deep * 0.5 + 0.022), tone * 0.9);
            }
        }
    }

    /// Glazed sashes in an opening: frame, meeting stiles, glazing bars and a fanlight. Nobody gets through.
    pub(super) fn sash(&self, b: &mut Builder, h: &Hole, tone: Vec3) {
        let c = self.p(h.at, (h.sill + h.spring) * 0.5, 0.);
        let bar = |b: &mut Builder, w: f32, y: f32, hw: f32, hy: f32, d: f32| painted(b, Mat::Wood, self.p(w, y, 0.), self.half(hw, hy, d), tone, 0.012);
        let (tall, mid) = ((h.spring - h.sill) * 0.5, (h.spring + h.sill) * 0.5);
        for s in [-1., 1.] {
            bar(b, h.at + s * (h.r - 0.035), mid, 0.05, tall, 0.06);
            bar(b, h.at + s * 0.045, mid, 0.036, tall, 0.045);
            if h.r > 0.75 {
                bar(b, h.at + s * h.r * 0.5, mid, 0.018, tall, 0.026);
            }
        }
        bar(b, h.at, h.sill + 0.05, h.r, 0.06, 0.055);
        bar(b, h.at, h.spring, h.r, 0.055, 0.065);
        let rows = ((h.spring - h.sill) / 0.62).round().max(1.) as usize;
        for k in 1..rows {
            bar(b, h.at, h.sill + (h.spring - h.sill) * k as f32 / rows as f32, h.r, 0.018, 0.024);
        }
        // The fanlight follows the arch.
        let g = b.buf(Mat::Wood, c);
        g.tint = tone;
        let rim: Vec<Vec3> = h.path()[1..=ARC + 1].iter().map(|v| self.p(h.at + (v.x - h.at) * 0.97, h.spring + (v.y - h.spring) * 0.95, 0.)).collect();
        g.tube(&rim, 0.05, 0.05, 5);
        for k in 1..6 {
            let a = PI * k as f32 / 6.;
            let w = h.at - a.cos() * h.r;
            let (q, o) = (self.p(w, h.top(w), 0.), self.p(h.at, h.spring, 0.));
            g.tube(&[o.lerp(q, 0.24), q], 0.02, 0.02, 5);
        }
        let hub: Vec<Vec3> = (0..=8).map(|k| PI * k as f32 / 8.).map(|a| self.p(h.at - a.cos() * h.r * 0.25, h.spring + a.sin() * h.rise * 0.25, 0.)).collect();
        g.tube(&hub, 0.026, 0.026, 5);
        g.tint = Vec3::ONE;
        b.hull_at(Frame3::at(self.p(h.at, (h.sill + h.spring + h.rise * 0.8) * 0.5, 0.)), self.half(h.r + 0.02, (h.spring + h.rise * 0.8 - h.sill) * 0.5, 0.05), Surface::Wood);
    }

    /// Board on the inside and weathered stone outside.
    pub(super) fn ledge(&self, b: &mut Builder, h: &Hole, board: Vec3, stone: Vec3) {
        let y = h.sill - 0.02;
        painted(b, Mat::Wood, self.p(h.at, y, -self.half - 0.04), self.half(h.r + 0.2, 0.035, 0.17), board, 0.016);
        painted(b, Mat::Marble, self.p(h.at, y - 0.02, self.half * 0.6 + 0.02), self.half(h.r + 0.22, 0.06, self.half * 0.4 + 0.1), stone, 0.02);
        for s in [-1., 1.] {
            trim(b, Mat::Wood, self.p(h.at + s * (h.r + 0.05), y - 0.1, -self.half - 0.05), self.half(0.035, 0.075, 0.07), board * 0.86);
        }
    }

    /// Window with everything that belongs to it on both sides.
    pub(super) fn window(&self, b: &mut Builder, h: &Hole, sash: Vec3, inside: Vec3, outside: Vec3) {
        self.sash(b, h, sash);
        self.casing(b, h, -1., Mat::Wood, inside, 0.13, 0.05);
        self.casing(b, h, 1., Mat::Marble, outside, 0.2, 0.07);
        self.ledge(b, h, inside, outside);
    }

    /// Parts of the wall that openings reaching down to `y` leave free, each shortened by `gap` next to them.
    pub(super) fn free(&self, y: f32, gap: f32) -> Vec<(f32, f32)> {
        let mut cut: Vec<(f32, f32)> = self.holes.iter().filter(|h| h.sill < y && h.spring + h.rise > y).map(|h| (h.at - h.r - gap, h.at + h.r + gap)).collect();
        cut.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = self.from;
        let mut out = vec![];
        for (a, c) in cut {
            out.push((at, a.min(self.to)));
            at = at.max(c);
        }
        out.push((at, self.to));
        out.into_iter().filter(|(a, c)| c - a > 0.12).collect()
    }

    /// Strip along the free parts of the wall: height of its middle, half its height, and how far it stands out.
    pub(super) fn strip(&self, b: &mut Builder, side: f32, parts: &[(f32, f32)], mat: Mat, tone: Vec3, (y, tall, out): (f32, f32, f32)) {
        // Strips of different heights reach differently deep into the wall, so that no two of them share a plane there.
        let back = 0.012 + tall * 0.02;
        for (a, c) in parts {
            let p = self.p((a + c) * 0.5, y, side * (self.half + (out - back) * 0.5));
            painted(b, mat, p, self.half((c - a) * 0.5, tall, (out + back) * 0.5), tone, 0.011);
        }
    }

    pub(super) fn skirting(&self, b: &mut Builder, side: f32, tone: Vec3) {
        let parts = self.free(0.1, 0.13);
        self.strip(b, side, &parts, Mat::Wood, tone, (0.085, 0.085, 0.032));
        self.strip(b, side, &parts, Mat::Wood, tone * 1.08, (0.185, 0.02, 0.045));
    }

    /// Framed panels up to `high` metres, with skirting below and a rail on top.
    pub(super) fn panelling(&self, b: &mut Builder, side: f32, high: f32, frame: Vec3, field: Vec3) {
        let parts = self.free(high * 0.5, 0.125);
        // The field ends a little before its frame.
        let inner: Vec<_> = parts.iter().map(|(a, c)| (a + 0.006, c - 0.006)).collect();
        self.strip(b, side, &inner, Mat::Wood, field, (high * 0.5 + 0.002, high * 0.5 - 0.022, 0.03));
        self.strip(b, side, &parts, Mat::Wood, frame * 0.86, (0.09, 0.09, 0.085));
        self.strip(b, side, &parts, Mat::Wood, frame, (0.235, 0.05, 0.062));
        self.strip(b, side, &parts, Mat::Wood, frame, (high - 0.12, 0.07, 0.062));
        self.strip(b, side, &parts, Mat::Wood, frame * 1.12, (high - 0.02, 0.028, 0.105));
        for (a, c) in parts {
            let n = ((c - a) / 0.72).round().max(1.) as usize;
            for k in 0..=n {
                let w = a + (c - a) * k as f32 / n as f32;
                let w = w.clamp(a + 0.049, c - 0.049);
                painted(b, Mat::Wood, self.p(w, high * 0.5, side * (self.half + 0.02)), self.half(0.045, high * 0.5 - 0.19, 0.036), frame, 0.011);
            }
        }
    }

    /// Glazed tiles from one place to another and between two heights, in bond, with a border of `line` at the upper edge.
    pub(super) fn tiling(&self, b: &mut Builder, side: f32, (from, to): (f32, f32), (low, high): (f32, f32), size: f32, tones: [Vec3; 2], line: Option<Vec3>) {
        let d = side * (self.half + 0.018);
        let n = self.n * side;
        let mut g = Buf::default();
        let mut face = |w: [f32; 2], y: [f32; 2], out: f32, c: Vec3| {
            let q = [(w[0], y[0]), (w[1], y[0]), (w[1], y[1]), (w[0], y[1])].map(|(w, y)| self.p(w, y, d + side * out));
            g.tint = c;
            g.quad(q, n, q.map(|p| box_uv(p, n, 3.)), [0.94, 0.94, 1., 1.]);
        };
        let rows = ((high - low) / size).round().max(1.);
        let (tall, cols) = ((high - low) / rows, ((to - from) / (size * 2.)).round().max(1.));
        let wide = (to - from) / cols;
        for j in 0..rows as i32 {
            let y = low + tall * j as f32;
            let last = j + 1 == rows as i32;
            let shift = if j % 2 == 0 { 0. } else { 0.5 };
            for i in 0..=cols as i32 {
                let (a, c) = (((i as f32 - shift) * wide + from).max(from), ((i as f32 + 1. - shift) * wide + from).min(to));
                if c - a < 0.02 {
                    continue;
                }
                let tone = match line {
                    Some(l) if last => l,
                    _ => tones[(terrain::hash(i, j, (from * 7.) as i32) * 2.) as usize % 2],
                };
                // Cut to fit the casing of every opening and the board under a window.
                let mut parts = vec![(a, c, y, y + tall)];
                for h in self.holes {
                    let (l, r, lo, hi) = (h.at - h.r - 0.13, h.at + h.r + 0.13, h.sill - 0.055, h.spring + h.rise + 0.16);
                    let cut = |(a, c, y, t): (f32, f32, f32, f32)| {
                        if c <= l || a >= r || t <= lo || y >= hi {
                            return vec![(a, c, y, t)];
                        }
                        let (m, n) = (a.max(l), c.min(r));
                        vec![(a, c.min(l), y, t), (a.max(r), c, y, t), (m, n, y, t.min(lo)), (m, n, y.max(hi), t)]
                    };
                    parts = parts.into_iter().flat_map(cut).filter(|(a, c, y, t)| c - a > 0.02 && t - y > 0.02).collect();
                }
                for (a, c, y, t) in parts {
                    face([a + 0.003, c - 0.003], [y + 0.003, t - 0.003], 0.0, tone * (0.95 + 0.06 * terrain::hash(i, j, 3)));
                }
            }
        }
        b.buf(Mat::Marble, self.p((from + to) * 0.5, low, 0.)).append(&g, Mat4::IDENTITY);
        // Grout behind them, in strips between the openings.
        let mut at = from;
        let mut cuts: Vec<(f32, f32)> = self.holes.iter().filter(|h| h.sill - 0.16 < high && h.spring + h.rise + 0.16 > low).map(|h| (h.at - h.r - 0.05, h.at + h.r + 0.05)).collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.push((to, to));
        for (a, c) in cuts {
            if a > at {
                let e = a.min(to);
                painted(b, Mat::Marble, self.p((at + e) * 0.5, (low + high) * 0.5, side * (self.half + 0.004)), self.half((e - at) * 0.5, (high - low) * 0.5, 0.008), LIME * 0.86, 0.);
            }
            at = at.max(c);
        }
        for h in self.holes.iter().filter(|h| h.sill - 0.05 > low && h.at > from && h.at < to) {
            let tall = h.sill - 0.05 - low;
            painted(b, Mat::Marble, self.p(h.at, low + tall * 0.5, side * (self.half + 0.004)), self.half(h.r + 0.05, tall * 0.5, 0.008), LIME * 0.86, 0.);
        }
    }

    /// Cornice in three steps below a ceiling or along a beam at height `y`.
    pub(super) fn cornice(&self, b: &mut Builder, side: f32, y: f32, tone: Vec3, line: Vec3) {
        let all = [(self.from + 0.012, self.to - 0.012)];
        self.strip(b, side, &all, Mat::Wood, tone, (y - 0.06, 0.06, 0.16));
        self.strip(b, side, &all, Mat::Wood, line, (y - 0.15, 0.035, 0.1));
        self.strip(b, side, &all, Mat::Wood, tone * 0.9, (y - 0.235, 0.05, 0.05));
    }
}

/// Turned balusters under a handrail from `a` to `c`, both on the floor or on the nosings of a stair, with a post at the ends that ask for
/// one. The hull is as high as the rail.
pub(super) fn balustrade(b: &mut Builder, a: Vec3, c: Vec3, posts: [bool; 2], wood: Vec3, white: Vec3) {
    const HIGH: f32 = 1.;
    let flat = (c - a).with_y(0.);
    let (d, long) = (flat.normalize(), flat.length());
    let yaw = dir_yaw(d);
    let n = (long / 0.19).round().max(1.) as usize;
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let p = a.lerp(c, t);
        let g = b.buf(Mat::Wood, p);
        g.tint = white;
        g.lathe(
            Frame3::at(p),
            &[(0.032, 0.04), (0.032, 0.17), (0.02, 0.2), (0.036, 0.34), (0.03, 0.46), (0.017, 0.68), (0.026, 0.72), (0.026, HIGH - 0.03)],
            7,
            true,
        );
        g.tint = Vec3::ONE;
    }
    let tilt = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-((c.y - a.y) / long).atan());
    let run = a.distance(c) * 0.5;
    for (y, w, h, tone) in [(HIGH, 0.052, 0.034, wood), (HIGH - 0.045, 0.032, 0.02, wood * 0.85), (0.045, 0.045, 0.03, wood)] {
        angled(b, Mat::Wood, (a + c) * 0.5 + Y * y, vec3(w, h, run), tilt, tone, 0.016);
    }
    for (p, _) in [a, c].into_iter().zip(posts).filter(|(_, on)| *on) {
        painted(b, Mat::Wood, p + Y * 0.52, vec3(0.075, 0.56, 0.075), wood, 0.014);
        trim(b, Mat::Wood, p + Y * 1.1, vec3(0.1, 0.03, 0.1), wood * 1.1);
        turn(b, Mat::Wood, wood, p + Y * 1.12, &[(0.05, 0.), (0.085, 0.07), (0.07, 0.14), (0., 0.17)], 10);
    }
    b.hull_at(Frame3 { at: (a + c) * 0.5 + Y * HIGH * 0.5, rot: tilt }, vec3(0.05, HIGH * 0.5 + 0.02, run), Surface::Wood);
}

/// Herringbone parquet between two corners, drawn on a subfloor a little below. The joints stay open.
pub(super) fn parquet(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32, tone: Vec3) {
    const LONG: f32 = 0.96;
    const WIDE: f32 = 0.16;
    let border = 0.3;
    let g = b.buf(Mat::Wood, vec3((lo.x + hi.x) * 0.5, y, (lo.y + hi.y) * 0.5));
    let board = |g: &mut Buf, q: [Vec2; 4], dir: Vec2, seed: i32| {
        // The grain runs along every board; texels are metres divided by four.
        let side = vec2(-dir.y, dir.x);
        let slip = terrain::hash(seed, 71, 5) * 3.;
        let p = q.map(|v| vec3(v.x, y, v.y));
        let uv = q.map(|v| [v.dot(side) * 0.25 + (slip * 8.).floor() / 16., v.dot(dir) * 0.25 + slip]);
        let c = tone * (0.84 + 0.2 * terrain::hash(seed, 13, 2));
        g.tint = c;
        g.quad(p, Y, uv, [1.; 4]);
        g.tint = Vec3::ONE;
    };
    let (a, c) = (lo + border, hi - border);
    // Boards at 45 degrees, clipped to the field.
    let (u, v) = (vec2(0.5f32.sqrt(), 0.5f32.sqrt()), vec2(-(0.5f32.sqrt()), 0.5f32.sqrt()));
    let mid = (a + c) * 0.5;
    let reach = ((c - a).length() / WIDE) as i32 / 2 + 8;
    let gap = 0.004;
    let steps = (LONG / WIDE) as i32;
    for i in -reach..reach {
        for j in -(reach / steps + 2)..(reach / steps + 2) {
            for turned in [false, true] {
                let (i, j) = (i as f32, j as f32);
                // Classic herringbone: every step moves one width along both axes.
                let o = if turned { vec2(i * WIDE + LONG, i * WIDE - (LONG - WIDE)) } else { vec2(i * WIDE, i * WIDE) } + vec2(j * LONG, -j * LONG);
                let size = if turned { vec2(WIDE, LONG) } else { vec2(LONG, WIDE) };
                let q = [o + gap, vec2(o.x + size.x - gap, o.y + gap), o + size - gap, vec2(o.x + gap, o.y + size.y - gap)].map(|t| mid + u * t.x + v * t.y);
                let clipped = clip(&q, a, c);
                if clipped.len() < 3 {
                    continue;
                }
                let seed = (i * 131. + j * 977.) as i32 + turned as i32 * 7;
                let dir = if turned { v } else { u };
                for k in (1..clipped.len() - 1).step_by(2) {
                    let last = clipped[(k + 2).min(clipped.len() - 1)];
                    board(g, [clipped[0], clipped[k], clipped[k + 1], last], dir, seed);
                }
            }
        }
    }
    // A border of two long boards with mitred corners.
    for (o, w, k) in [(0., 0.2, 1), (0.2, 0.1, 2)] {
        let (l, h, l2, h2) = (lo + o + gap, hi - o - gap, lo + o + w - gap, hi - o - w + gap);
        for (q, dir, s) in [
            ([l, vec2(h.x, l.y), vec2(h2.x, l2.y), l2], Vec2::X, 0),
            ([vec2(h.x, l.y), h, h2, vec2(h2.x, l2.y)], Vec2::Y, 1),
            ([h, vec2(l.x, h.y), vec2(l2.x, h2.y), h2], Vec2::X, 2),
            ([vec2(l.x, h.y), l, l2, vec2(l2.x, h2.y)], Vec2::Y, 3),
        ] {
            let side = vec2(-dir.y, dir.x);
            let c = if k == 1 { tone * 0.66 } else { vec3(0.92, 0.66, 0.4) };
            g.tint = c;
            g.quad(q.map(|v| vec3(v.x, y, v.y)), Y, q.map(|v| [v.dot(side) * 0.25, v.dot(dir) * 0.25 + s as f32 * 0.31]), [1.; 4]);
        }
    }
    g.tint = Vec3::ONE;
}

/// Part of a convex polygon inside a rectangle.
fn clip(q: &[Vec2], lo: Vec2, hi: Vec2) -> Vec<Vec2> {
    let mut poly = q.to_vec();
    for (n, d) in [(Vec2::X, lo.x), (-Vec2::X, -hi.x), (Vec2::Y, lo.y), (-Vec2::Y, -hi.y)] {
        let old = std::mem::take(&mut poly);
        for k in 0..old.len() {
            let (a, c) = (old[k], old[(k + 1) % old.len()]);
            let (da, dc) = (a.dot(n) - d, c.dot(n) - d);
            if da >= 0. {
                poly.push(a);
            }
            if (da >= 0.) != (dc >= 0.) {
                poly.push(a.lerp(c, da / (da - dc)));
            }
        }
    }
    poly.dedup_by(|a, b| a.distance(*b) < 1e-4);
    poly
}

/// Cement tiles: squares with a star of eight points where four of them meet, and a border.
pub(super) fn star_tiles(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32, size: f32, ground: [Vec3; 2], star: Vec3, border: Vec3) {
    let g = b.buf(Mat::Marble, vec3((lo.x + hi.x) * 0.5, y, (lo.y + hi.y) * 0.5));
    let mut face = |q: [Vec2; 4], c: Vec3, shade: [f32; 4]| {
        g.tint = c;
        let p = q.map(|v| vec3(v.x, y, v.y));
        g.quad(p, Y, q.map(|v| (v * 0.25).to_array()), shade);
    };
    let edge = 0.22;
    let (a, c) = (lo + edge, hi - edge);
    let n = ((c - a) / size).round().max(Vec2::ONE);
    let step = (c - a) / n;
    let cut = step.min_element() * 0.3;
    let gap = 0.003;
    for i in 0..n.x as i32 {
        for j in 0..n.y as i32 {
            let o = a + step * vec2(i as f32, j as f32);
            let e = o + step;
            let (o, e) = (o + gap, e - gap);
            let tone = ground[((i + j) % 2) as usize] * (0.93 + 0.1 * terrain::hash(i, j, 77));
            // An octagon, and a quarter of a star in every corner.
            let m = cut;
            face([vec2(o.x + m, o.y), vec2(e.x - m, o.y), vec2(e.x, o.y + m), vec2(o.x, o.y + m)], tone, [1.; 4]);
            face([vec2(o.x, o.y + m), vec2(e.x, o.y + m), vec2(e.x, e.y - m), vec2(o.x, e.y - m)], tone, [1.; 4]);
            face([vec2(o.x, e.y - m), vec2(e.x, e.y - m), vec2(e.x - m, e.y), vec2(o.x + m, e.y)], tone, [1.; 4]);
            for (corner, d) in [(o, vec2(1., 1.)), (vec2(e.x, o.y), vec2(-1., 1.)), (e, vec2(-1., -1.)), (vec2(o.x, e.y), vec2(1., -1.))] {
                let t = m * 0.93;
                face([corner, corner + vec2(d.x * t, 0.), corner + d * t * 0.36, corner + vec2(0., d.y * t)], star, [1., 0.85, 1.05, 0.85]);
            }
        }
    }
    for (q, w) in [(0., 0.15), (0.15, 0.07)] {
        let (l, h, l2, h2) = (lo + q + gap, hi - q - gap, lo + q + w - gap, hi - q - w + gap);
        let t = if q == 0. { border } else { star };
        for v in [
            [l, vec2(h.x, l.y), vec2(h2.x, l2.y), l2],
            [vec2(h.x, l.y), h, h2, vec2(h2.x, l2.y)],
            [h, vec2(l.x, h.y), vec2(l2.x, h2.y), h2],
            [vec2(l.x, h.y), l, l2, vec2(l2.x, h2.y)],
        ] {
            face(v, t, [1.; 4]);
        }
    }
    g.tint = Vec3::ONE;
}
