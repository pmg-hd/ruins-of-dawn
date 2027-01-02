//! Cloth, paper and ropes that the wind moves: awnings, garlands, washing, scrolls, prayer strips and flags.
//!
//! They belong to the static geometry of the level and cost no draw call of their own. The vertex shader bends them, see
//! `shaders/cloth.wgsl`; what it has to know about each vertex travels in its texture coordinates and in the alpha of its colour.
use super::{
    build::{Builder, Mat},
    shapes::{Buf, Frame3},
};
use crate::{types::*, world::terrain::hash};
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
};

/// How something is held. The numbers are those of `cloth.wgsl`.
#[derive(Clone, Copy, Debug)]
pub enum Hold {
    /// All around; it can give this many metres.
    Spread(f32),
    /// From a rope or a rod that many metres above, with its front towards a heading. What it hangs from may itself be a slack rope: the
    /// last number is how far it has sunk there.
    Hung(f32, f32, f32),
    /// The same of paper and ribbon.
    Light(f32, f32, f32),
    /// Slack rope, that many metres below the line between its ends.
    Rope(f32, f32),
    /// By a pole that many metres away, in the direction opposite to the heading.
    Flag(f32, f32),
}
impl Hold {
    pub fn uv(self) -> [f32; 2] {
        let (kind, r, heading, sunk) = match self {
            Hold::Spread(r) => (0.0, r, 0.0, 0.0),
            Hold::Hung(r, a, sunk) => (1.0, r, a, sunk),
            Hold::Light(r, a, sunk) => (2.0, r, a, sunk),
            Hold::Rope(sunk, a) => (3.0, 0.0, a, sunk),
            Hold::Flag(r, a) => (4.0, r, a, 0.0),
        };
        // Short of a full turn, which would be another kind.
        [32.0 * (kind + (heading / TAU).rem_euclid(1.0).min(0.9999)), 16.0 * (sunk.max(0.0) * 64.0).round() + r.clamp(0.0, 15.0)]
    }
}

/// Colours and pattern of a cloth. `u` runs along its upper edge and `v` down, both 0..1.
#[derive(Clone, Copy, Debug)]
pub enum Dye {
    Plain(Vec3),
    /// So many stripes along `v`, of the two colours in turn.
    Stripes(Vec3, Vec3, usize),
    /// The first colour with bands of the second one near both ends.
    Bands(Vec3, Vec3),
    /// Ground, border and sun of the ruins.
    Sun(Vec3, Vec3),
}
impl Dye {
    fn colour(self, u: f32, v: f32) -> Vec3 {
        match self {
            Dye::Plain(c) => c,
            Dye::Stripes(a, b, n) => if (u * n as f32) as usize % 2 == 0 { a } else { b },
            Dye::Bands(a, b) => if (0.1..0.16).contains(&v) || (0.19..0.22).contains(&v) || (0.74..0.82).contains(&v) || (0.85..0.9).contains(&v) { b } else { a },
            Dye::Sun(a, b) => if (0.07..0.11).contains(&v) || (0.89..0.93).contains(&v) { b } else { a },
        }
    }
    /// Where a grid has to have lines so that no border of the pattern runs through a cell.
    fn lines(self) -> (Vec<f32>, Vec<f32>) {
        match self {
            Dye::Plain(_) => (vec![], vec![]),
            Dye::Stripes(_, _, n) => ((1..n).map(|k| k as f32 / n as f32).collect(), vec![]),
            Dye::Bands(..) => (vec![], vec![0.1, 0.16, 0.19, 0.22, 0.74, 0.82, 0.85, 0.9]),
            Dye::Sun(..) => (vec![], vec![0.07, 0.11, 0.89, 0.93]),
        }
    }
}

/// Colours of this world's cloth: madder, indigo, saffron, verdigris, and undyed.
pub const MADDER: Vec3 = vec3(0.80, 0.25, 0.22);
pub const INDIGO: Vec3 = vec3(0.20, 0.33, 0.55);
pub const SAFFRON: Vec3 = vec3(0.96, 0.67, 0.22);
pub const VERDIGRIS: Vec3 = vec3(0.25, 0.56, 0.50);
pub const UNDYED: Vec3 = vec3(0.97, 0.92, 0.80);
const DYES: [Vec3; 5] = [MADDER, SAFFRON, VERDIGRIS, UNDYED, INDIGO];
const ROPE: Vec3 = vec3(0.70, 0.56, 0.38);
const INK: Vec3 = vec3(0.20, 0.17, 0.24);

/// Lines of a grid: those that have to be there and others between them, no farther apart than `gap`.
fn grid(mut must: Vec<f32>, gap: f32) -> Vec<f32> {
    must.extend([0.0, 1.0]);
    must.sort_by(f32::total_cmp);
    must.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let mut out = vec![0.0];
    for w in must.windows(2) {
        let n = ((w[1] - w[0]) / gap).ceil().max(1.0) as usize;
        out.extend((1..=n).map(|k| w[0] + (w[1] - w[0]) * k as f32 / n as f32));
    }
    out
}

/// What a sheet is made from. `at` gives the place and the front for `u` and `v`, `hold` how it is held there and how freely the wind
/// reaches it, 0..1.
struct Sheet<'a> {
    size: Vec2,
    /// Metres between the lines of its grid.
    fine: f32,
    dye: Dye,
    /// Cut-away corners and scallops: how far down the cloth reaches at `u`, 0..1.
    cut: Option<&'a dyn Fn(f32) -> f32>,
    at: &'a dyn Fn(f32, f32) -> (Vec3, Vec3),
    hold: &'a dyn Fn(f32, f32) -> (Hold, f32),
}

/// Added to `uv.x` of what is sewn or painted on a cloth. A bent sheet has flat facets that would swallow it here and there, so the shader
/// draws it a little nearer than it is.
const ON_TOP: f32 = 256.0;
/// Half the thickness of cloth, and of its hem.
const THICK: f32 = 0.004;
const HEM: f32 = 0.009;
const HEM_WIDE: f32 = 0.035;

impl Sheet<'_> {
    /// Two sides that meet in a sewn hem.
    fn sew(&self, g: &mut Buf) {
        let (mut us, mut vs) = self.dye.lines();
        let hem = vec2(HEM_WIDE / self.size.x, HEM_WIDE / self.size.y).min(Vec2::splat(0.12));
        us.extend([hem.x, 1.0 - hem.x]);
        vs.extend([hem.y, 1.0 - hem.y]);
        let (us, vs) = (grid(us, self.fine / self.size.x), grid(vs, self.fine / self.size.y));
        let (last_u, last_v) = (us.len() - 1, vs.len() - 1);
        for side in [1.0f32, -1.0] {
            let mut ids: HashMap<(usize, usize, [u32; 3]), u32> = HashMap::new();
            for (j, v) in vs.windows(2).enumerate() {
                for (i, u) in us.windows(2).enumerate() {
                    let (mu, mv) = ((u[0] + u[1]) * 0.5, (v[0] + v[1]) * 0.5);
                    let sewn = i == 0 || j == 0 || i + 1 == last_u || j + 1 == last_v;
                    // The back is paler, and the hem takes two layers of dye.
                    let c = self.dye.colour(mu, mv) * if sewn { 0.80 } else { 1.0 };
                    let c = if side < 0.0 { c.lerp(Vec3::splat(0.86), 0.16) * 0.94 } else { c };
                    let key = c.to_array().map(f32::to_bits);
                    let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| {
                        *ids.entry((i, j, key)).or_insert_with(|| {
                            let (u, v) = (us[i], vs[j] * self.cut.map_or(1.0, |f| f(us[i])));
                            let (p, n) = (self.at)(u, v);
                            let edge = i == 0 || j == 0 || i == last_u || j == last_v;
                            let inner = i == 1 || j == 1 || i + 1 == last_u || j + 1 == last_v;
                            let off = if edge { 0.0 } else if inner { HEM } else { THICK };
                            let (hold, free) = (self.hold)(u, v);
                            g.vert(p + n * (off * side), n * side, hold.uv(), c, free)
                        })
                    });
                    // Down and along make the front.
                    if side > 0.0 {
                        g.idx.extend([q[0], q[3], q[2], q[0], q[2], q[1]]);
                    } else {
                        g.idx.extend([q[0], q[2], q[3], q[0], q[1], q[2]]);
                    }
                }
            }
        }
        if let Dye::Sun(_, ink) = self.dye {
            self.sun(g, vec2(0.5, 0.45), 0.34 * self.size.x.min(self.size.y * 0.8), ink);
        }
    }

    /// Flat shape sewn on both sides. `q` are metres from `mid`, x along the upper edge and y up.
    fn patch(&self, g: &mut Buf, mid: Vec2, q: [Vec2; 3], c: Vec3) {
        for side in [1.0, -1.0] {
            let id = q.map(|q| {
                let (u, v) = (mid.x + q.x / self.size.x, mid.y - q.y / self.size.y);
                let (p, n) = (self.at)(u, v);
                let (hold, free) = (self.hold)(u, v);
                let [x, y] = hold.uv();
                g.vert(p + n * (side * (THICK + 0.005)), n * side, [x + ON_TOP, y], c, free)
            });
            let front = (q[1] - q[0]).perp_dot(q[2] - q[0]) * side > 0.0;
            g.idx.extend(if front { [id[0], id[1], id[2]] } else { [id[0], id[2], id[1]] });
        }
    }

    fn sun(&self, g: &mut Buf, mid: Vec2, r: f32, c: Vec3) {
        const N: usize = 16;
        for k in 0..N {
            let d = |x: f32| Vec2::from_angle(x / N as f32 * TAU) * r;
            let k2 = k as f32;
            self.patch(g, mid, [Vec2::ZERO, d(k2) * 0.5, d(k2 + 1.0) * 0.5], c);
            self.patch(g, mid, [d(k2 + 0.1) * 0.6, d(k2 + 0.9) * 0.6, d(k2 + 0.5) * if k % 2 == 0 { 1.0 } else { 0.8 }], c);
        }
    }
}

/// Curve of a slack rope and how far it hangs below the straight line, at `t` 0..1.
pub fn slack(a: Vec3, b: Vec3, sag: f32, t: f32) -> (Vec3, f32) {
    let low = 4.0 * sag * t * (1.0 - t);
    (a.lerp(b, t) - Vec3::Y * low, low)
}

/// Heading square to the line from `a` to `b`.
fn square_to(a: Vec3, b: Vec3) -> f32 {
    dir_yaw((b - a).cross(Vec3::Y))
}

impl Builder {
    /// 0..1: how much of the wind gets to what is placed next. Halls are sheltered by themselves.
    pub(super) fn free(&self) -> f32 {
        (1.0 - self.shelter).clamp(0.0, 1.0) * if self.area.indoors() { 0.22 } else { 1.0 }
    }

    fn rope(&mut self, a: Vec3, b: Vec3, sag: f32, r: f32, c: Vec3) {
        let (free, heading) = (self.free(), square_to(a, b));
        let n = (a.distance(b) / 0.45).ceil().clamp(4.0, 40.0) as usize;
        let line: Vec<Vec3> = (0..=n).map(|k| slack(a, b, sag, k as f32 / n as f32).0).collect();
        let g = self.buf(Mat::Sail, (a + b) * 0.5);
        let first = g.verts.len();
        g.tint = c;
        g.tube(&line, r, r, 5);
        g.tint = Vec3::ONE;
        for (k, v) in g.verts[first..].iter_mut().enumerate() {
            let t = (k / 6) as f32 / n as f32;
            v.uv = Hold::Rope(slack(a, b, sag, t).1, heading).uv();
            v.color[3] = (free * 255.0) as u8;
        }
    }

    /// Striped cloth stretched from a wall over poles of iron, with a valance that flaps. `back` is the middle of its upper edge, `out` the
    /// way it reaches over `depth` metres while it falls by `fall`.
    pub fn market_awning(&mut self, back: Vec3, out: Vec3, w: f32, depth: f32, fall: f32, dye: Dye) {
        let (free, side) = (self.free(), Vec3::Y.cross(out));
        let bays = (w / 1.5).round().max(1.0);
        let run = vec2(depth, fall).length();
        let slope = (Vec3::Y * depth + out * fall).normalize();
        // It sags between the rafters and towards the middle.
        let sag = |u: f32, v: f32| 0.13 * (PI * (u * bays).fract()).sin().abs().sqrt() * (0.3 + 0.7 * (PI * v).sin());
        let place = move |u: f32, v: f32| back + side * ((u - 0.5) * w) + out * (depth * v) - Vec3::Y * (fall * v + sag(u, v));
        let at = move |u: f32, v: f32| {
            let (du, dv) = (place(u + 0.01, v) - place(u - 0.01, v), place(u, v + 0.01) - place(u, v - 0.01));
            (place(u, v), dv.cross(du).normalize())
        };
        let give = move |u: f32, v: f32| 0.13 * (PI * (u * bays).fract()).sin().abs() * (PI * v).sin().max(0.0).sqrt();
        let hold = move |u: f32, v: f32| (Hold::Spread(give(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0))), free);
        let g = self.buf(Mat::Sail, back);
        Sheet { size: vec2(w, run), fine: 0.26, dye, cut: None, at: &at, hold: &hold }.sew(g);
        // Scallops along the front.
        let teeth = (w / 0.27).round();
        let front = place(0.5, 1.0);
        let heading = dir_yaw(out);
        let drop = 0.24;
        let edge = move |u: f32, v: f32| (place(u, 1.0) + out * 0.006 - Vec3::Y * (v * drop), out);
        let hangs = move |_: f32, v: f32| (Hold::Light(v * drop, heading, 0.0), free);
        let cut = move |u: f32| 0.55 + 0.45 * (PI * (u * teeth).fract()).sin();
        let g = self.buf(Mat::Sail, back);
        Sheet { size: vec2(w, drop), fine: 0.085, dye, cut: Some(&cut), at: &edge, hold: &hangs }.sew(g);
        // Rod along the front and the rafters below the cloth.
        let g = self.buf(Mat::Wood, back);
        g.tint = vec3(0.86, 0.68, 0.54);
        let end = front.with_y(back.y - fall - 0.035);
        g.tube(&[end - side * (w * 0.5 + 0.07), end + side * (w * 0.5 + 0.07)], 0.028, 0.028, 7);
        for k in 0..=bays as i32 {
            let x = side * ((k as f32 / bays - 0.5) * (w - 0.06));
            g.tube(&[back + x - Vec3::Y * 0.06, end + x - slope * 0.02], 0.02, 0.02, 6);
        }
        g.tint = Vec3::ONE;
    }

    /// Two turned poles that carry the front of an awning.
    pub fn awning_posts(&mut self, back: Vec3, out: Vec3, w: f32, depth: f32, fall: f32, floor: f32) {
        let side = Vec3::Y.cross(out);
        for s in [-1.0, 1.0] {
            let top = back + out * depth + side * (s * (w * 0.5 - 0.05)) - Vec3::Y * (fall + 0.035);
            let foot = top.with_y(floor);
            let g = self.buf(Mat::Wood, back);
            g.tint = vec3(0.86, 0.68, 0.54);
            g.lathe(Frame3::at(foot), &[(0.075, 0.0), (0.075, 0.07), (0.05, 0.11), (0.042, 0.4), (0.036, top.y - floor - 0.1), (0.055, top.y - floor - 0.06), (0.05, top.y - floor + 0.03), (0.0, top.y - floor + 0.075)], 9, true);
            g.tint = Vec3::ONE;
            self.hull(foot - vec3(0.06, 0.0, 0.06), foot + vec3(0.06, top.y - floor, 0.06), crate::world::physics::Surface::Wood);
        }
    }

    /// Garland of pennants between two points.
    pub fn bunting(&mut self, a: Vec3, b: Vec3, sag: f32, seed: i32) {
        self.rope(a, b, sag, 0.011, ROPE);
        let (free, heading) = (self.free(), square_to(a, b));
        let front = yaw_dir(heading);
        let long = a.distance(b);
        let n = (long / 0.46).floor().max(2.0) as usize;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let (top, _) = slack(a, b, sag, t);
            let (ahead, _) = slack(a, b, sag, t + 0.01);
            let dir = (ahead - top).normalize();
            let (w, h) = (0.28, 0.36 + 0.06 * hash(seed, k as i32, 5));
            let c = DYES[(k + seed.unsigned_abs() as usize) % DYES.len()];
            let dye = if k % 3 == 2 { Dye::Bands(c, UNDYED) } else { Dye::Plain(c) };
            // A swallow tail every other time, a point otherwise.
            let tail = (k + seed.unsigned_abs() as usize / 3) % 2 == 0;
            let taper = move |v: f32| if tail { 1.0 } else { 1.0 - 0.94 * v };
            let at = move |u: f32, v: f32| (top + dir * (taper(v) * (u - 0.5) * w) - Vec3::Y * (v * h + 0.012), front);
            let hold = move |u: f32, v: f32| {
                let t = t + (u - 0.5) * w * taper(v) / long;
                (Hold::Light(v * h, heading, slack(a, b, sag, t).1), free)
            };
            let cut = move |u: f32| if tail { 0.72 + 0.28 * (2.0 * u - 1.0).abs() } else { 1.0 };
            let g = self.buf(Mat::Sail, (a + b) * 0.5);
            Sheet { size: vec2(w, h), fine: 0.12, dye, cut: Some(&cut), at: &at, hold: &hold }.sew(g);
        }
    }

    /// Washing on a line: shirts, sheets and towels held by pegs.
    pub fn laundry(&mut self, a: Vec3, b: Vec3, sag: f32, seed: i32) {
        self.rope(a, b, sag, 0.008, UNDYED * 0.85);
        let (free, heading) = (self.free(), square_to(a, b));
        let front = yaw_dir(heading);
        let long = a.distance(b);
        let (mut x, mut k) = (0.35, 0);
        while x < long - 0.5 {
            let h = |s: i32| hash(seed, k, s);
            let shirt = h(1) < 0.36;
            let w = if shirt { 0.62 } else { 0.5 + 0.75 * h(2) }.min(long - 0.25 - x);
            let tall = if shirt { 0.74 } else { 0.55 + 0.75 * h(3) };
            let c = [UNDYED, vec3(0.90, 0.80, 0.68), INDIGO.lerp(UNDYED, 0.35), MADDER.lerp(UNDYED, 0.3), SAFFRON.lerp(UNDYED, 0.25), VERDIGRIS.lerp(UNDYED, 0.3)][(h(4) * 6.0) as usize % 6];
            let dye = match (h(5) * 4.0) as i32 {
                _ if shirt => Dye::Plain(c),
                0 => Dye::Stripes(c, UNDYED, 9),
                1 | 2 => Dye::Bands(c, if c == UNDYED { INDIGO } else { UNDYED }),
                _ => Dye::Plain(c),
            };
            // It hangs in shallow folds from two or three pegs.
            let pegs = if w > 0.85 { 3.0 } else { 2.0 };
            let fold = 0.03 + 0.03 * h(6);
            let at = move |u: f32, v: f32| {
                let (p, _) = slack(a, b, sag, (x + u * w) / long);
                let droop = 0.035 * (PI * (u * (pegs - 1.0)).fract()).sin() * (1.0 - v);
                let wave = (u * TAU * (1.5 + h(7)) + h(8) * 6.0).sin() * fold * v.sqrt();
                let slope = (u * TAU * (1.5 + h(7)) + h(8) * 6.0).cos() * fold * v.sqrt() * TAU * (1.5 + h(7)) / w;
                let side = Vec3::Y.cross(front);
                (p - Vec3::Y * (v * tall + droop) + front * wave, (front - side * slope).normalize())
            };
            let hold = move |u: f32, v: f32| (Hold::Hung(v * tall, heading, slack(a, b, sag, (x + u * w) / long).1), free);
            let g = self.buf(Mat::Sail, (a + b) * 0.5);
            let sheet = Sheet { size: vec2(w, tall), fine: 0.17, dye, cut: None, at: &at, hold: &hold };
            sheet.sew(g);
            if shirt {
                // Sleeves spread along the line, and a neck of another colour.
                for s in [0.0f32, 1.0] {
                    let out = s * 2.0 - 1.0;
                    let arm = move |u: f32, v: f32| {
                        let u2 = if s == 0.0 { -u * 0.36 } else { 1.0 + u * 0.36 };
                        let (p, n) = at(u2, v * 0.27);
                        (p - Vec3::Y * (0.16 * u * tall), n)
                    };
                    let held = move |u: f32, v: f32| (Hold::Hung((v * 0.27 + 0.16 * u) * tall, heading, slack(a, b, sag, (x + s * w + out * u * 0.36 * w) / long).1), free);
                    // Seen from the front, the left sleeve runs the other way.
                    let (flip, flipped) = (move |u: f32, v: f32| arm(1.0 - u, v), move |u: f32, v: f32| held(1.0 - u, v));
                    let size = vec2(0.36 * w, 0.27 * tall);
                    if s == 0.0 {
                        Sheet { size, fine: 0.14, dye, cut: None, at: &flip, hold: &flipped }.sew(g);
                    } else {
                        Sheet { size, fine: 0.14, dye, cut: None, at: &arm, hold: &held }.sew(g);
                    }
                }
                let neck = c * 0.62;
                sheet.patch(g, vec2(0.5, 0.0), [vec2(-0.11, -0.004), vec2(0.0, -0.15), vec2(0.11, -0.004)], neck);
            }
            for p in 0..pegs as i32 {
                let u = 0.06 + 0.88 * p as f32 / (pegs - 1.0);
                let (at, low) = slack(a, b, sag, (x + u * w) / long);
                let first = g.verts.len();
                g.tint = vec3(0.86, 0.68, 0.46);
                g.bevel_box(Frame3::yaw(at - Vec3::Y * 0.018, heading), vec3(0.009, 0.042, 0.016), 0.004);
                g.tint = Vec3::ONE;
                for v in &mut g.verts[first..] {
                    v.uv = Hold::Rope(low, heading).uv();
                    v.color[3] = (free * 255.0) as u8;
                }
            }
            x += w * if shirt { 1.36 } else { 1.0 } + 0.12 + 0.2 * h(9);
            k += 1;
        }
    }

    /// Cloth that hangs from a rod, with a second rod sewn into its lower end. `top` is the middle of the upper one.
    pub fn scroll(&mut self, top: Vec3, normal: Vec3, w: f32, h: f32, dye: Dye) {
        let (free, side, heading) = (self.free(), Vec3::Y.cross(normal), dir_yaw(normal));
        let at = move |u: f32, v: f32| (top + side * ((u - 0.5) * w) - Vec3::Y * (v * h + 0.01) + normal * 0.012 * (v * 5.0).sin(), normal);
        let hold = move |_: f32, v: f32| (Hold::Hung(v * h, heading, 0.0), free);
        let g = self.buf(Mat::Sail, top);
        Sheet { size: vec2(w, h), fine: 0.2, dye, cut: None, at: &at, hold: &hold }.sew(g);
        for (y, r) in [(0.0, 0.02), (h, 0.024)] {
            let first = g.verts.len();
            let n = (w / 0.25).ceil() as usize;
            let line: Vec<Vec3> = (0..=n).map(|k| top + side * ((k as f32 / n as f32 - 0.5) * (w + 0.12)) - Vec3::Y * (y + 0.01) + normal * 0.012 * (y / h * 5.0).sin()).collect();
            g.tint = vec3(0.50, 0.32, 0.24);
            g.tube(&line, r, r, 7);
            g.tint = SAFFRON * 0.9;
            for s in [-1.0, 1.0] {
                let p = top + side * (s * (w * 0.5 + 0.06)) - Vec3::Y * (y + 0.01) + normal * 0.012 * (y / h * 5.0).sin();
                g.lathe(Frame3 { at: p, rot: Quat::from_rotation_arc(Vec3::Y, side * s) }, &[(0.0, -0.01), (r * 1.7, 0.0), (r * 1.9, 0.02), (r * 0.8, 0.035), (0.0, 0.055)], 8, true);
            }
            g.tint = Vec3::ONE;
            for v in &mut g.verts[first..] {
                v.uv = Hold::Hung(y, heading, 0.0).uv();
                v.color[3] = (free * 255.0) as u8;
            }
        }
        // The cord it hangs from.
        let g = self.buf(Mat::Ware, top);
        g.tint = ROPE;
        g.tube(&[top - side * (w * 0.5) - Vec3::Y * 0.01, top + Vec3::Y * (0.16 + 0.06 * w) - normal * 0.015, top + side * (w * 0.5) - Vec3::Y * 0.01], 0.007, 0.007, 5);
        g.tint = Vec3::ONE;
    }

    /// Gathered cloth that hangs from a rod between `a` and `b`. `free` is how much of the wind gets at it, 0..1.
    pub fn curtain(&mut self, a: Vec3, b: Vec3, n: Vec3, h: f32, dye: Dye, free: f32) {
        let (long, heading) = (a.distance(b), dir_yaw(n));
        let side = (b - a) / long;
        let folds = (long / 0.13).round().max(2.0);
        let at = move |u: f32, v: f32| {
            // The pleats open a little on the way down.
            let (deep, a2) = (0.028 + 0.022 * v, u * folds * TAU);
            let p = a + side * (u * long) - Vec3::Y * (v * h) + n * (deep * a2.sin());
            (p, (n - side * (deep * a2.cos() * folds * TAU / long)).normalize())
        };
        let hold = move |u: f32, v: f32| (Hold::Hung(v * h, heading, 0.0), free * (0.55 + 0.45 * (u * 3.0).sin().abs()));
        let g = self.buf(Mat::Sail, a);
        Sheet { size: vec2(long * 2.0, h * 0.25), fine: 2.0 * long / (folds * 6.0), dye, cut: None, at: &at, hold: &hold }.sew(g);
    }

    /// Strips of paper with written wishes, tied to a cord from `a` to `b`.
    pub fn prayer_strips(&mut self, a: Vec3, b: Vec3, sag: f32, seed: i32) {
        self.rope(a, b, sag, 0.009, ROPE);
        let (free, heading) = (self.free(), square_to(a, b));
        let (front, along) = (yaw_dir(heading), Vec3::Y.cross(yaw_dir(heading)));
        let long = a.distance(b);
        let n = (long / 0.155).floor().max(1.0) as i32;
        for k in 0..n {
            let h = |s: i32| hash(seed, k, s);
            if h(0) < 0.12 {
                continue;
            }
            let t = (k as f32 + 0.3 + 0.4 * h(1)) / n as f32;
            let (top, low) = slack(a, b, sag, t);
            let (w, tall) = (0.085, 0.34 + 0.34 * h(2));
            let c = if h(3) < 0.18 { MADDER } else if h(3) < 0.3 { SAFFRON } else { vec3(0.98, 0.95, 0.86) * (0.92 + 0.08 * h(4)) };
            // Each one has its own twist and answers a little sooner or later than the next.
            let twist = (h(5) - 0.5) * 1.1;
            let own = front * twist.cos() + along * twist.sin();
            let side = Vec3::Y.cross(own);
            let turn = dir_yaw(own);
            let at = move |u: f32, v: f32| (top + side * ((u - 0.5) * w) - Vec3::Y * (v * tall + 0.006), own);
            let hold = move |_: f32, v: f32| (Hold::Light(v * tall, turn, low * 0.3), free);
            let g = self.buf(Mat::Sail, (a + b) * 0.5);
            let strip = Sheet { size: vec2(w, tall), fine: 0.1, dye: Dye::Plain(c), cut: None, at: &at, hold: &hold };
            strip.sew(g);
            let ink = if c.x > 0.9 && c.z > 0.7 { INK } else { UNDYED };
            // A seal and a few strokes of the brush.
            for d in 0..3 {
                let x = |k: i32| Vec2::from_angle((d + k) as f32 / 3.0 * TAU) * 0.018;
                strip.patch(g, vec2(0.5, 0.14), [Vec2::ZERO, x(0), x(1)], MADDER * 0.9);
            }
            let strokes = ((tall - 0.15) / 0.055) as i32;
            for d in 0..strokes {
                let v = 0.24 + 0.66 * d as f32 / strokes as f32;
                let (lean, w) = ((hash(seed + k, d, 6) - 0.5) * 0.016, 0.014 + 0.012 * hash(seed + k, d, 7));
                strip.patch(g, vec2(0.5, v), [vec2(-w, lean), vec2(w, -lean), vec2(w * 0.8, 0.010 - lean)], ink);
                strip.patch(g, vec2(0.5, v), [vec2(-0.003, 0.014), vec2(0.004, 0.014), vec2(0.0, -0.02)], ink);
            }
        }
    }

    /// Pole with a flag of `size` metres, whose lower corner is cut like a swallow's tail. The cloth starts below the finial.
    pub fn flag_pole(&mut self, foot: Vec3, h: f32, size: Vec2, dye: Dye) {
        let g = self.buf(Mat::Wood, foot);
        g.tint = vec3(0.84, 0.66, 0.52);
        g.lathe(Frame3::at(foot), &[(0.10, 0.0), (0.10, 0.10), (0.06, 0.16), (0.048, h * 0.5), (0.034, h)], 9, true);
        g.tint = Vec3::ONE;
        let g = self.buf(Mat::Gold, foot);
        g.lathe(Frame3::at(foot + Vec3::Y * h), &[(0.034, -0.02), (0.06, 0.0), (0.03, 0.03), (0.07, 0.10), (0.045, 0.17), (0.0, 0.29)], 10, true);
        self.hull(foot - vec3(0.06, 0.0, 0.06), foot + vec3(0.06, h, 0.06), crate::world::physics::Surface::Wood);
        self.flag(foot + Vec3::Y * (h - 0.14), size, dye);
    }

    /// Cloth held by something upright at its upper corner `top`. At rest, for the light and the tests, it points along X.
    pub fn flag(&mut self, top: Vec3, size: Vec2, dye: Dye) {
        let free = self.free();
        let heading = dir_yaw(Vec3::X);
        let at = move |u: f32, v: f32| (top + Vec3::X * (0.045 + u * size.x) - Vec3::Y * (v * size.y + 0.1 * u * size.y * (1.0 - v)), Vec3::Z);
        let hold = move |u: f32, _: f32| (Hold::Flag(u * size.x + 0.045, heading), free);
        // Cut from the free end: `cut` works on `v`, so a flag is sewn lying on its side.
        let (lying, held) = (move |u: f32, v: f32| at(v, 1.0 - u), move |u: f32, v: f32| hold(v, 1.0 - u));
        let tail = move |u: f32| 0.76 + 0.24 * (2.0 * u - 1.0).abs();
        let g = self.buf(Mat::Sail, top);
        let sheet = Sheet { size: vec2(size.y, size.x), fine: 0.2, dye, cut: Some(&tail), at: &lying, hold: &held };
        sheet.sew(g);
        // Rings that hold it.
        let g = self.buf(Mat::Ware, top);
        g.tint = ROPE;
        for v in [0.04, 0.5, 0.96] {
            g.lathe(Frame3::at(top - Vec3::Y * (v * size.y)), &[(0.055, -0.012), (0.062, 0.0), (0.055, 0.012)], 8, true);
        }
        g.tint = Vec3::ONE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloth(f: impl FnOnce(&mut Builder)) -> Buf {
        let mut b = Builder::default();
        f(&mut b);
        let l = b.finish();
        let mut all = Buf::default();
        l.chunks.iter().filter_map(|c| c.model.get(&Mat::Sail)).for_each(|g| all.append(g, Mat4::IDENTITY));
        all
    }

    fn everything() -> Buf {
        cloth(|b| {
            b.market_awning(vec3(0.0, 3.0, 0.0), Vec3::Z, 3.0, 1.5, 0.6, Dye::Stripes(MADDER, UNDYED, 8));
            b.bunting(vec3(0.0, 4.0, 0.0), vec3(8.0, 5.0, 3.0), 0.8, 3);
            b.laundry(vec3(0.0, 4.0, 0.0), vec3(6.0, 4.0, 0.0), 0.4, 1);
            b.scroll(vec3(0.0, 3.0, 0.0), Vec3::X, 0.8, 1.6, Dye::Sun(INDIGO, SAFFRON));
            b.prayer_strips(vec3(0.0, 3.0, 0.0), vec3(2.0, 3.0, 0.0), 0.1, 2);
            b.flag_pole(Vec3::ZERO, 5.0, vec2(1.6, 0.9), Dye::Bands(VERDIGRIS, UNDYED));
        })
    }

    #[test]
    fn every_vertex_says_how_it_is_held() {
        let g = everything();
        assert!(g.verts.len() > 2000);
        let mut kinds = [0; 5];
        assert!(g.verts.iter().any(|v| v.uv[0] >= ON_TOP) && g.verts.iter().any(|v| v.uv[0] < ON_TOP));
        for v in &g.verts {
            let kind = (v.uv[0] % ON_TOP / 32.0).floor();
            assert!((0.0..5.0).contains(&kind) && (0.0..9.0).contains(&(v.uv[1] % 16.0)), "{:?}", v.uv);
            kinds[kind as usize] += 1;
            assert_eq!(v.color[3], 255, "nothing shelters it here");
            assert!((Vec3::from(v.normal).length() - 1.0).abs() < 0.01);
        }
        assert!(kinds.iter().all(|n| *n > 50), "{kinds:?}");
    }

    /// Cloth that is not closed would show daylight at its hem, and could not cast a shadow from both sides.
    #[test]
    fn both_sides_meet_in_the_hem() {
        let g = cloth(|b| b.scroll(Vec3::Y * 3.0, Vec3::X, 0.8, 1.6, Dye::Plain(MADDER)));
        let volume: f32 = g.idx.chunks(3).map(|t| {
            let p = |k: usize| Vec3::from(g.verts[t[k] as usize].pos) - Vec3::Y * 2.0;
            p(0).dot(p(1).cross(p(2))) / 6.0
        }).sum();
        assert!((0.004..0.04).contains(&volume), "{volume}");
        for t in g.idx.chunks(3) {
            let v = |k: usize| g.verts[t[k] as usize];
            let p = |k: usize| Vec3::from(v(k).pos);
            let face = (p(1) - p(0)).cross(p(2) - p(0));
            let n: Vec3 = (0..3).map(|k| Vec3::from(v(k).normal)).sum();
            assert!(face.length() < 1e-6 || face.normalize().dot(n.normalize()) > -0.05);
        }
    }

    #[test]
    fn halls_and_corners_keep_the_wind_out() {
        let most = |g: Buf| g.verts.iter().map(|v| v.color[3]).max().unwrap();
        let put = |b: &mut Builder| b.scroll(Vec3::Y * 3.0, Vec3::X, 0.8, 1.6, Dye::Plain(MADDER));
        let hall = most(cloth(|b| {
            b.area = super::super::build::Area::Nave;
            put(b);
        }));
        let corner = most(cloth(|b| {
            b.shelter = 0.5;
            put(b);
        }));
        assert!(hall < 70 && (120..135).contains(&corner), "{hall} {corner}");
    }
}
