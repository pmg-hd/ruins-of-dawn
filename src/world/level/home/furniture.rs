//! Furniture and the small things of a household. Every piece is built around its own origin: its front looks along +Z, X runs along it.
use super::*;
use crate::world::level::cloth::Dye;

pub(super) const LINEN: Vec3 = vec3(0.965, 0.925, 0.845);
pub(super) const ROSE: Vec3 = vec3(0.874, 0.588, 0.522);
pub(super) const SAGE: Vec3 = vec3(0.560, 0.672, 0.545);
pub(super) const OAK: Vec3 = vec3(0.776, 0.556, 0.361);
pub(super) const WALNUT: Vec3 = vec3(0.506, 0.322, 0.228);
pub(super) const TEAL: Vec3 = vec3(0.173, 0.424, 0.427);
pub(super) const PLUM: Vec3 = vec3(0.463, 0.216, 0.298);
pub(super) const COPPER: Vec3 = vec3(1., 0.62, 0.41);
const LEAF: [Vec3; 3] = [vec3(0.30, 0.52, 0.29), vec3(0.22, 0.44, 0.31), vec3(0.47, 0.62, 0.33)];
pub(super) const SPINES: [Vec3; 9] = [RED, BLUE, SEA, CLAY, PLUM, COVE, SAFFRON, PINE, LIME];

/// A place to build in: the builder and where the piece stands.
pub(super) struct Spot<'a> {
    pub b: &'a mut Builder,
    pub f: Frame3,
}

pub(super) fn spot(b: &mut Builder, at: Vec3, yaw: f32) -> Spot<'_> {
    Spot { b, f: Frame3::yaw(at, yaw) }
}

impl Spot<'_> {
    pub(super) fn p(&self, v: Vec3) -> Vec3 {
        self.f.p(v)
    }
    /// The same builder, somewhere on this piece.
    pub(super) fn on(&mut self, at: Vec3, yaw: f32) -> Spot<'_> {
        let f = Frame3 { at: self.f.p(at), rot: self.f.rot * Quat::from_rotation_y(yaw) };
        Spot { b: &mut *self.b, f }
    }
    fn with(&mut self, m: Mat, tone: Vec3, draw: impl FnOnce(&mut Buf, Frame3)) {
        let f = self.f;
        let g = self.b.buf(m, f.at);
        g.tint = tone;
        draw(g, f);
        g.tint = Vec3::ONE;
    }
    pub(super) fn bx(&mut self, m: Mat, c: Vec3, h: Vec3, tone: Vec3, r: f32) {
        self.tilt(m, c, h, Quat::IDENTITY, tone, r);
    }
    pub(super) fn tilt(&mut self, m: Mat, c: Vec3, h: Vec3, rot: Quat, tone: Vec3, r: f32) {
        self.with(m, tone, |g, f| g.bevel_box(Frame3 { at: f.p(c), rot: f.rot * rot }, h, r));
    }
    /// Something stuffed: a rounded box whose faces belly out. Large `k` makes it squarer.
    pub(super) fn soft(&mut self, c: Vec3, h: Vec3, rot: Quat, tone: Vec3, k: f32) {
        self.with(Mat::Cloth, tone, |g, f| {
            g.surface(24, 10, |u, v| {
                let (a, e) = (u * TAU, PI * (v - 0.5));
                let d = vec3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
                let s = d.abs();
                let len = (s.x.powf(k) + s.y.powf(k) + s.z.powf(k)).powf(1. / k).max(1e-4);
                f.p(c + rot * (d / len * h))
            })
        });
    }
    /// Smooth surface given by places on this piece, see `Buf::surface`.
    pub(super) fn with_surface(&mut self, m: Mat, tone: Vec3, cols: usize, rows: usize, p: impl Fn(f32, f32) -> Vec3) {
        self.with(m, tone, |g, f| g.surface(cols, rows, |u, v| f.p(p(u, v))));
    }
    pub(super) fn rod(&mut self, m: Mat, a: Vec3, c: Vec3, r: f32, tone: Vec3) {
        self.line(m, &[a, c], r, r, tone, 7);
    }
    pub(super) fn line(&mut self, m: Mat, pts: &[Vec3], r0: f32, r1: f32, tone: Vec3, sides: usize) {
        self.with(m, tone, |g, f| g.tube(&pts.iter().map(|p| f.p(*p)).collect::<Vec<_>>(), r0, r1, sides));
    }
    pub(super) fn lathe(&mut self, m: Mat, at: Vec3, profile: &[(f32, f32)], n: usize, tone: Vec3) {
        self.turned(m, at, Quat::IDENTITY, profile, n, tone);
    }
    pub(super) fn turned(&mut self, m: Mat, at: Vec3, rot: Quat, profile: &[(f32, f32)], n: usize, tone: Vec3) {
        self.with(m, tone, |g, f| g.lathe(Frame3 { at: f.p(at), rot: f.rot * rot }, profile, n, true));
    }
    /// Flat piece that faces `n`, given by its corners.
    pub(super) fn patch(&mut self, m: Mat, q: [Vec3; 4], n: Vec3, tone: Vec3) {
        self.with(m, tone, |g, f| {
            let (q, n) = (q.map(|p| f.p(p)), f.rot * n);
            g.quad(q, n, q.map(|p| super::super::shapes::box_uv(p, n, 4.)), [1.; 4]);
        });
    }
    /// Round flat piece with its centre at `c`.
    pub(super) fn disc(&mut self, m: Mat, c: Vec3, n: Vec3, r: f32, tone: Vec3) {
        let rot = Quat::from_rotation_arc(Y, n);
        self.turned(m, c, rot, &[(r, 0.), (0., 0.)], 20, tone);
    }
    pub(super) fn hull(&mut self, c: Vec3, h: Vec3) {
        let f = Frame3 { at: self.f.p(c), rot: self.f.rot };
        self.b.hull_at(f, h, Surface::Wood);
    }
    pub(super) fn light(&mut self, c: Vec3, color: Vec3, radius: f32) {
        let p = self.f.p(c);
        lamp(self.b, p, color, radius);
    }
}

pub(super) const GLOW: Vec3 = vec3(1.72, 1.13, 0.60);

/// Leg turned on a lathe, `h` tall.
fn leg(s: &mut Spot, at: Vec3, h: f32, r: f32, tone: Vec3) {
    s.lathe(Mat::Wood, at, &[(0., 0.), (r * 0.62, 0.), (r * 0.8, h * 0.08), (r * 0.55, h * 0.16), (r * 0.95, h * 0.62), (r * 0.7, h * 0.74), (r, h * 0.8), (r, h)], 9, tone);
}

/// Kitchen chair with a bent back and a cushion tied to its seat.
pub(super) fn chair(b: &mut Builder, at: Vec3, yaw: f32, wood: Vec3, pad: Vec3) {
    let mut s = spot(b, at, yaw);
    for (x, z) in [(-0.19, 0.18), (0.19, 0.18), (-0.17, -0.18), (0.17, -0.18)] {
        leg(&mut s, vec3(x, 0., z), 0.44, 0.026, wood);
    }
    for z in [0.18, -0.18] {
        s.rod(Mat::Wood, vec3(-0.18, 0.17, z), vec3(0.18, 0.17, z), 0.011, wood);
    }
    s.rod(Mat::Wood, vec3(0., 0.17, -0.18), vec3(0., 0.17, 0.18), 0.011, wood);
    s.bx(Mat::Wood, vec3(0., 0.455, 0.), vec3(0.235, 0.02, 0.23), wood * 1.05, 0.02);
    s.soft(vec3(0., 0.492, 0.01), vec3(0.205, 0.032, 0.2), Quat::IDENTITY, pad, 3.6);
    for x in [-1., 1.] {
        s.line(Mat::Wood, &[vec3(0.195 * x, 0.46, -0.19), vec3(0.2 * x, 0.72, -0.225), vec3(0.19 * x, 0.97, -0.29)], 0.019, 0.016, wood, 7);
    }
    for (y, z, w) in [(0.95, -0.283, 0.2), (0.69, -0.222, 0.19)] {
        let bow: Vec<Vec3> = (0..=6).map(|k| k as f32 / 3. - 1.).map(|t| vec3(t * w, y, z - 0.035 * (1. - t * t))).collect();
        s.line(Mat::Wood, &bow, 0.024, 0.024, wood, 7);
    }
    for k in -2..=2 {
        let t = k as f32 / 3.;
        let back = 0.035 * (1. - t * t);
        s.rod(Mat::Wood, vec3(t * 0.19, 0.69, -0.222 - back), vec3(t * 0.2, 0.95, -0.283 - back), 0.0085, wood);
    }
    s.hull(vec3(0., 0.235, 0.), vec3(0.22, 0.235, 0.22));
    s.hull(vec3(0., 0.77, -0.24), vec3(0.21, 0.21, 0.05));
}

pub(super) fn stool(b: &mut Builder, at: Vec3, yaw: f32, wood: Vec3, pad: Vec3) {
    let mut s = spot(b, at, yaw);
    for k in 0..4 {
        let d = yaw_dir(TAU * (k as f32 + 0.5) / 4.);
        s.line(Mat::Wood, &[d * 0.2, d * 0.145 + Y * 0.43], 0.013, 0.02, wood, 7);
    }
    s.lathe(Mat::Wood, Y * 0.42, &[(0., 0.), (0.175, 0.), (0.19, 0.02), (0.18, 0.04), (0., 0.045)], 18, wood);
    s.lathe(Mat::Cloth, Y * 0.455, &[(0.172, 0.), (0.185, 0.03), (0.155, 0.065), (0.08, 0.08), (0., 0.083)], 18, pad);
    s.hull(Y * 0.25, vec3(0.16, 0.25, 0.16));
}

/// Deep seat with rolled arms. `w` is half of its width between the arms, `seats` its cushions.
fn lounge(s: &mut Spot, w: f32, seats: usize, tone: Vec3, wood: Vec3) {
    let deep = 0.44;
    s.soft(vec3(0., 0.25, 0.), vec3(w + 0.14, 0.15, deep), Quat::IDENTITY, tone * 0.86, 9.);
    for (x, z) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)] {
        s.lathe(Mat::Wood, vec3(x * (w + 0.04), 0., z * (deep - 0.08)), &[(0., 0.), (0.022, 0.), (0.036, 0.06), (0.03, 0.14)], 8, wood);
    }
    // The back leans; its upper edge is rolled.
    s.soft(vec3(0., 0.6, -deep + 0.08), vec3(w + 0.1, 0.36, 0.13), Quat::from_rotation_x(-0.16), tone * 0.95, 7.);
    let roll: Vec<Vec3> = (0..=8).map(|k| k as f32 / 4. - 1.).map(|t| vec3(t * (w + 0.06), 0.945 + 0.03 * (1. - t * t), -deep)).collect();
    s.line(Mat::Cloth, &roll, 0.075, 0.075, tone, 12);
    for x in [-1., 1.] {
        s.soft(vec3(x * (w + 0.1), 0.4, 0.02), vec3(0.09, 0.24, deep), Quat::IDENTITY, tone, 8.);
        s.line(Mat::Cloth, &[vec3(x * (w + 0.11), 0.655, -deep + 0.04), vec3(x * (w + 0.11), 0.655, 0.2), vec3(x * (w + 0.11), 0.635, deep + 0.005)], 0.095, 0.095, tone * 1.05, 14);
        s.disc(Mat::Cloth, vec3(x * (w + 0.11), 0.635, deep + 0.008), Z, 0.094, tone * 0.8);
        s.turned(Mat::Gold, vec3(x * (w + 0.11), 0.635, deep + 0.006), Quat::from_rotation_x(FRAC_PI_2), &[(0.022, 0.), (0.016, 0.012), (0., 0.016)], 10, BRASS);
    }
    let each = w / seats as f32;
    for k in 0..seats {
        let x = each * (2 * k + 1) as f32 - w;
        s.soft(vec3(x, 0.455, 0.06), vec3(each - 0.006, 0.085, deep - 0.05), Quat::IDENTITY, tone * 1.06, 5.5);
        s.soft(vec3(x, 0.72, -deep + 0.245), vec3(each - 0.012, 0.215, 0.085), Quat::from_rotation_x(-0.19), tone * 1.1, 4.);
    }
    s.hull(vec3(0., 0.26, 0.), vec3(w + 0.17, 0.26, deep));
    s.hull(vec3(0., 0.74, -deep + 0.02), vec3(w + 0.17, 0.26, 0.11));
    for x in [-1., 1.] {
        s.hull(vec3(x * (w + 0.11), 0.6, 0.), vec3(0.085, 0.13, deep));
    }
}

pub(super) fn sofa(b: &mut Builder, at: Vec3, yaw: f32, tone: Vec3) {
    let mut s = spot(b, at, yaw);
    lounge(&mut s, 0.98, 2, tone, WALNUT);
    for (x, c, turn, r) in [(-0.76, SAFFRON, 0.22, 0.19), (-0.48, LINEN, -0.1, 0.17), (0.76, CLAY, -0.25, 0.19)] {
        s.soft(vec3(x, 0.72, 0.02), vec3(r, r, 0.07), Quat::from_rotation_y(turn) * Quat::from_rotation_x(-0.42) * Quat::from_rotation_z(turn), c, 3.);
    }
    // A knitted blanket thrown over one arm.
    let path = |v: f32| match v {
        v if v < 0.3 => vec2(0.93, 0.56 + 0.2 * (v / 0.3)),
        v if v < 0.5 => vec2(0.93 + 0.32 * ((v - 0.3) / 0.2), 0.76 + 0.02 * ((v - 0.3) * 5. * PI).sin()),
        v => vec2(1.25, 0.76 - 0.5 * ((v - 0.5) / 0.5)),
    };
    for (side, c) in [(0., ROSE), (0.006, ROSE * 0.95)] {
        let _ = side;
        s.with(Mat::Cloth, c, |g, f| {
            g.surface(10, 18, |u, v| {
                let q = path(if side == 0. { v } else { 1. - v });
                let out = if side == 0. { 0.012 } else { 0. };
                let wave = 0.012 * (u * 17. + v * 3.).sin();
                f.p(vec3(q.x + out * 0.7 + wave, q.y + out, 0.24 - 0.44 * if side == 0. { u } else { u } + 0.02 * (v * 9.).sin()))
            })
        });
    }
    for k in 0..11 {
        let z = 0.235 - 0.044 * k as f32;
        s.rod(Mat::Cloth, vec3(1.253, 0.262, z), vec3(1.262, 0.19, z + 0.006), 0.006, LINEN);
    }
}

pub(super) fn armchair(b: &mut Builder, at: Vec3, yaw: f32, tone: Vec3, pillow: Option<Vec3>) {
    let mut s = spot(b, at, yaw);
    lounge(&mut s, 0.34, 1, tone, WALNUT);
    if let Some(c) = pillow {
        s.soft(vec3(0.05, 0.71, 0.04), vec3(0.18, 0.17, 0.07), Quat::from_rotation_x(-0.4) * Quat::from_rotation_z(0.2), c, 3.);
    }
}

/// Low table on turned legs with a shelf below.
pub(super) fn low_table(b: &mut Builder, at: Vec3, yaw: f32, half: Vec2, wood: Vec3) {
    let mut s = spot(b, at, yaw);
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        leg(&mut s, vec3(x * (half.x - 0.07), 0., z * (half.y - 0.07)), 0.39, 0.032, wood);
    }
    s.bx(Mat::Wood, Y * 0.36, vec3(half.x - 0.05, 0.035, half.y - 0.05), wood * 0.85, 0.01);
    s.bx(Mat::Wood, Y * 0.415, vec3(half.x, 0.022, half.y), wood * 1.1, 0.016);
    s.bx(Mat::Wood, Y * 0.13, vec3(half.x - 0.09, 0.012, half.y - 0.09), wood, 0.01);
    s.hull(Y * 0.22, vec3(half.x, 0.22, half.y));
}

/// A rug with two borders, a field of lozenges and fringes at both ends. `tones`: field, border, lozenge, thread.
pub(super) fn rug(b: &mut Builder, at: Vec3, yaw: f32, half: Vec2, tones: [Vec3; 4]) {
    let mut s = spot(b, at, yaw);
    let [field, border, lozenge, thread] = tones;
    let flat = |s: &mut Spot, h: Vec2, y: f32, c: Vec3| {
        s.patch(Mat::Cloth, [vec3(-h.x, y, -h.y), vec3(h.x, y, -h.y), vec3(h.x, y, h.y), vec3(-h.x, y, h.y)], Y, c);
    };
    s.bx(Mat::Cloth, Y * 0.006, vec3(half.x, 0.008, half.y), border * 0.8, 0.006);
    for (inset, c, k) in [(0.03, border, 0.), (0.15, thread, 1.), (0.18, border * 0.82, 2.), (0.25, thread, 3.), (0.27, field, 4.)] {
        flat(&mut s, half - inset, 0.0165 + 0.0012 * k, c);
    }
    let inner = half - 0.34;
    let n = (inner / 0.3).round().max(Vec2::ONE);
    let step = inner / n;
    for i in 0..n.x as i32 * 2 - 1 {
        for j in 0..n.y as i32 * 2 - 1 {
            if (i + j) % 2 != 0 {
                continue;
            }
            let c = vec2((i + 1) as f32 * step.x - inner.x, (j + 1) as f32 * step.y - inner.y);
            for (k, c2, layer) in [(0.86, lozenge, 0.), (0.5, thread, 1.), (0.3, border, 2.)] {
                let y = 0.0225 + 0.0012 * layer;
                s.patch(Mat::Cloth, [vec3(c.x - step.x * k, y, c.y), vec3(c.x, y, c.y - step.y * k), vec3(c.x + step.x * k, y, c.y), vec3(c.x, y, c.y + step.y * k)], Y, c2);
            }
        }
    }
    let m = (half.y * 2. / 0.07) as usize;
    for side in [-1., 1.] {
        for k in 0..m {
            let z = (k as f32 + 0.5) / m as f32 * 2. * half.y - half.y;
            s.line(Mat::Cloth, &[vec3(side * half.x, 0.008, z), vec3(side * (half.x + 0.09), 0.005, z + 0.012 * ((k * 7) % 3) as f32 - 0.012)], 0.0065, 0.003, LINEN, 4);
        }
    }
}

/// Round rug of braided rings.
pub(super) fn round_rug(b: &mut Builder, at: Vec3, r: f32, tones: &[Vec3]) {
    let mut s = spot(b, at, 0.);
    let n = (r / 0.075) as usize;
    for k in 0..n {
        let a = r * (1. - k as f32 / n as f32);
        let w = r / n as f32;
        s.lathe(Mat::Cloth, Y * 0.001, &[(a, 0.), (a - w * 0.25, 0.014), (a - w * 0.75, 0.014), (a - w, 0.004)], 36, tones[k % tones.len()]);
    }
}

/// Books standing side by side from `from` along +X for `long` metres.
pub(super) fn books(s: &mut Spot, from: Vec3, long: f32, tall: f32, seed: i32) {
    let (mut x, mut k) = (0., 0);
    while x < long - 0.03 {
        let h = |i: i32| terrain::hash(seed, k, i);
        let w = (0.012 + 0.016 * h(1)).min((long - x) * 0.5);
        let t = tall * (0.72 + 0.26 * h(2)) * 0.5;
        let deep = 0.075 + 0.02 * h(3);
        let c = SPINES[(h(4) * 9.) as usize % 9];
        // Here and there one leans against its neighbour.
        let lean = if h(5) > 0.9 { 0.16 } else { 0. };
        let at = from + vec3(x + w + lean * t, t, -deep * 0.1);
        s.tilt(Mat::Cloth, at, vec3(w, t, deep), Quat::from_rotation_z(-lean), c * (0.85 + 0.2 * h(6)), 0.004);
        if h(7) > 0.45 {
            s.bx(Mat::Gold, at + vec3(0., t * 0.55, deep), vec3(w * 0.8, 0.004, 0.0025), BRASS, 0.);
        }
        x += 2. * w + 0.0025 + lean * 2. * t;
        k += 1;
    }
}

/// A few books lying on each other.
pub(super) fn pile(s: &mut Spot, at: Vec3, n: usize, seed: i32) {
    let mut y = 0.;
    for k in 0..n {
        let h = |i: i32| terrain::hash(seed, k as i32, i);
        let t = 0.011 + 0.012 * h(1);
        let c = SPINES[(h(2) * 9.) as usize % 9];
        let half = vec3(0.095 + 0.025 * h(3), t, 0.07 + 0.015 * h(4));
        let rot = Quat::from_rotation_y((h(5) - 0.5) * 0.9);
        s.tilt(Mat::Cloth, at + Y * (y + t), half, rot, c, 0.004);
        s.tilt(Mat::Cloth, at + Y * (y + t) + rot * vec3(0.004, 0., 0.003), vec3(half.x, t * 0.72, half.z), rot, CREAM, 0.);
        y += 2. * t + 0.001;
    }
}

pub(super) fn open_book(s: &mut Spot, at: Vec3, yaw: f32) {
    let rot = Quat::from_rotation_y(yaw);
    for x in [-1., 1.] {
        let q = rot * Quat::from_rotation_z(x * 0.14);
        s.tilt(Mat::Cloth, at + rot * vec3(x * 0.085, 0.014, 0.), vec3(0.085, 0.004, 0.118), q, PLUM, 0.);
        s.tilt(Mat::Cloth, at + rot * vec3(x * 0.082, 0.024, 0.), vec3(0.08, 0.007, 0.111), q, CREAM, 0.003);
        for k in 0..6 {
            s.tilt(Mat::Cloth, at + rot * vec3(x * 0.084, 0.0325, -0.07 + 0.026 * k as f32), vec3(0.055 - 0.012 * ((k * 5) % 3) as f32, 0.0012, 0.003), q, COVE, 0.);
        }
    }
}

/// Picture in a frame on a wall whose face looks along `n`. `k` chooses what is painted on it.
pub(super) fn picture(b: &mut Builder, at: Vec3, n: Vec3, half: Vec2, k: usize, frame: Vec3) {
    let mut s = spot(b, at, dir_yaw(n));
    let w = 0.022 + 0.014 * half.min_element();
    for x in [-1., 1.] {
        s.bx(Mat::Wood, vec3(x * (half.x + w), 0., 0.016), vec3(w, half.y + 2. * w, 0.02), frame, 0.008);
    }
    for y in [-1., 1.] {
        s.bx(Mat::Wood, vec3(0., y * (half.y + w), 0.016), vec3(half.x, w, 0.02), frame * 0.95, 0.008);
    }
    let at = |x: f32, y: f32, d: f32| vec3(x * half.x, y * half.y, 0.006 + d * 0.0016);
    let strip = |s: &mut Spot, lo: &[f32], d: f32, c: Vec3| {
        // Everything below a line drawn from left to right.
        for (i, y) in lo.windows(2).enumerate() {
            let (a, e) = (2. * i as f32 / (lo.len() - 1) as f32 - 1., 2. * (i + 1) as f32 / (lo.len() - 1) as f32 - 1.);
            s.patch(Mat::Cloth, [at(a, -1., d), at(e, -1., d), at(e, y[1], d), at(a, y[0], d)], Z, c);
        }
    };
    let (sky, far, near, sun) = match k % 6 {
        0 => (vec3(0.93, 0.72, 0.55), vec3(0.55, 0.42, 0.5), TEAL, SAFFRON),
        1 => (vec3(0.62, 0.79, 0.83), vec3(0.42, 0.6, 0.62), SAGE, CREAM),
        2 => (INK, BLUE, COVE, LIME),
        3 => (LIME, ROSE, CLAY, RED),
        4 => (vec3(0.82, 0.88, 0.8), SAGE, PINE, SAFFRON),
        _ => (LINEN, MINT, SEA, CLAY),
    };
    s.patch(Mat::Cloth, [at(-1., -1., 0.), at(1., -1., 0.), at(1., 1., 0.), at(-1., 1., 0.)], Z, sky);
    let r = half.min_element();
    s.disc(Mat::Cloth, at(if k % 2 == 0 { 0.35 } else { -0.3 }, 0.38, 1.), Z, r * 0.24, sun);
    match k % 3 {
        0 => {
            strip(&mut s, &[-0.1, 0.25, 0.05, 0.3, 0.02, 0.12], 2., far);
            strip(&mut s, &[-0.35, -0.2, -0.4, -0.3, -0.12, -0.3], 3., near);
            strip(&mut s, &[-0.72, -0.62, -0.7, -0.8, -0.66], 4., near * 0.7);
        }
        1 => {
            strip(&mut s, &[-0.15, -0.15], 2., far);
            for j in 0..4 {
                let y = -0.3 - 0.17 * j as f32;
                strip(&mut s, &[y, y + 0.05, y - 0.02, y + 0.04, y, y + 0.05, y], 3. + j as f32, near * (1. - 0.12 * j as f32));
            }
            // A boat under sail.
            s.patch(Mat::Cloth, [at(-0.02, -0.2, 8.), at(0.3, -0.2, 8.), at(0.02, 0.34, 8.), at(0., 0.34, 8.)], Z, CREAM);
            s.patch(Mat::Cloth, [at(-0.16, -0.23, 8.), at(0.28, -0.23, 8.), at(0.18, -0.34, 8.), at(-0.08, -0.34, 8.)], Z, sun);
        }
        _ => {
            strip(&mut s, &[-0.7, -0.66, -0.7], 2., far);
            for j in 0..5 {
                let x = -0.6 + 0.3 * j as f32;
                let top = -0.05 + 0.3 * ((j * 3) % 4) as f32 / 3.;
                s.patch(Mat::Cloth, [at(x - 0.015, -0.72, 3.), at(x + 0.015, -0.72, 3.), at(x + 0.03, top, 3.), at(x + 0.01, top, 3.)], Z, near);
                for (dx, dy) in [(-0.12, -0.18), (0.13, -0.3), (-0.1, -0.42)] {
                    s.patch(Mat::Cloth, [at(x + 0.01, top + dy - 0.06, 4.), at(x + dx, top + dy, 4.), at(x + dx * 1.3, top + dy + 0.12, 4.), at(x + 0.01, top + dy + 0.02, 4.)], Z, far);
                }
                s.disc(Mat::Cloth, at(x + 0.02, top, 5.), Z, r * 0.09, [sun, CLAY, RED][j % 3]);
            }
        }
    }
}

/// Lamp with a foot of glazed clay and a shade of linen.
pub(super) fn table_lamp(s: &mut Spot, at: Vec3, tall: f32, clay: Vec3) {
    let r = tall * 0.17;
    s.lathe(Mat::Marble, at, &[(0., 0.), (r * 0.8, 0.), (r, tall * 0.1), (r * 1.05, tall * 0.22), (r * 0.5, tall * 0.42), (r * 0.2, tall * 0.5), (0., tall * 0.5)], 14, clay);
    shade(s, at + Y * tall * 0.52, tall * 0.34, tall * 0.19, tall * 0.48);
}
/// Lamp shade around `at`, its lower edge; wide and narrow radius, height.
pub(super) fn shade(s: &mut Spot, at: Vec3, r: f32, top: f32, h: f32) {
    s.rod(Mat::Gold, at - Y * 0.03, at + Y * h * 0.9, 0.007, BRASS);
    s.lathe(Mat::Ember, at, &[(r, 0.), (top, h)], 18, vec3(1., 0.88, 0.68));
    s.lathe(Mat::Ember, at, &[(top * 0.985, h), (r * 0.985, 0.)], 18, vec3(1., 0.93, 0.78));
    for (y, r) in [(0., r), (h, top)] {
        s.lathe(Mat::Cloth, at + Y * y, &[(r + 0.002, -0.008), (r + 0.006, 0.), (r + 0.002, 0.008)], 18, CLAY);
    }
    // The light itself hangs further out: along a wall it would only bring out the grain.
    s.light(at + Y * (h * 0.3) + Z * 0.3, GLOW, 3.1);
}
/// Shade that she can switch on and off: `size` is its wide and narrow radius and its height, `group` its bit in `Visit::dark`, and `out`
/// where its light comes from, seen from the shade.
pub(super) fn switched(b: &mut Builder, h: &mut House, at: Vec3, size: [f32; 3], group: u8, out: Vec3) {
    let [r, top, tall] = size;
    for lit in [true, false] {
        let mut m = Model::new();
        let f = Frame3::at(Vec3::ZERO);
        let (mat, tone) = if lit { (Mat::Ember, vec3(1., 0.88, 0.68)) } else { (Mat::Cloth, LINEN) };
        let g = part(&mut m, mat, tone);
        g.lathe(f, &[(r, 0.), (top, tall)], 18, true);
        g.lathe(f, &[(top * 0.985, tall), (r * 0.985, 0.)], 18, true);
        let g = part(&mut m, Mat::Cloth, CLAY);
        for (y, r) in [(0., r), (tall, top)] {
            g.lathe(f, &[(r + 0.002, y - 0.008), (r + 0.006, y), (r + 0.002, y + 0.008)], 18, true);
        }
        h.put(b, m, at, if lit { Motion::Lit(group) } else { Motion::Dark(group) });
    }
    h.lamps.push((b.level.lamps.len(), group));
    lamp(b, at + Y * tall * 0.3 + out, GLOW * 1.15, 3.6);
}
pub(super) fn floor_lamp(b: &mut Builder, at: Vec3) {
    let mut s = spot(b, at, 0.);
    s.lathe(Mat::Gold, Vec3::ZERO, &[(0.15, 0.), (0.155, 0.02), (0.06, 0.045), (0.016, 0.07), (0.016, 1.38)], 16, BRASS);
    s.hull(Y * 0.8, vec3(0.06, 0.8, 0.06));
}
/// Arm with a small shade on a wall that looks along `n`.
pub(super) fn sconce(b: &mut Builder, at: Vec3, n: Vec3) {
    let mut s = spot(b, at, dir_yaw(n));
    s.turned(Mat::Gold, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), &[(0.055, 0.), (0.05, 0.015), (0.02, 0.025), (0., 0.03)], 14, BRASS);
    s.line(Mat::Gold, &[vec3(0., 0., 0.02), vec3(0., -0.05, 0.09), vec3(0., -0.02, 0.16), vec3(0., 0.06, 0.16)], 0.009, 0.009, BRASS, 7);
    shade(&mut s, vec3(0., 0.06, 0.16), 0.095, 0.055, 0.13);
}
/// Lantern with a pleated shade hanging from the ceiling, `drop` metres below `at`.
pub(super) fn pendant(b: &mut Builder, at: Vec3, drop: f32, r: f32, tone: Vec3) {
    let mut s = spot(b, at - Y * drop, 0.);
    s.rod(Mat::Trim, Y * r * 0.8, Y * drop, 0.008, INK);
    s.lathe(Mat::Trim, Y * (drop - 0.03), &[(0.06, 0.), (0.05, 0.03)], 12, INK);
    s.lathe(Mat::Trim, Vec3::ZERO, &[(r, 0.), (r * 1.02, r * 0.08), (r * 0.72, r * 0.5), (r * 0.22, r * 0.78), (0.03, r * 0.95)], 24, tone);
    s.lathe(Mat::Trim, Vec3::ZERO, &[(r * 0.2, r * 0.74), (r * 0.7, r * 0.47), (r * 0.99, 0.)], 24, CREAM);
    s.lathe(Mat::Ember, Y * r * 0.12, &[(0., -0.3 * r), (0.2 * r, -0.14 * r), (0.24 * r, 0.05 * r), (0.1 * r, 0.3 * r)], 12, CREAM);
    // Whoever jumps onto a table meets it with her head.
    s.hull(Y * r * 0.4, vec3(r * 0.8, r * 0.4, r * 0.8));
    s.light(-Y * 0.25, GLOW * 0.88, 4.4);
}

/// Plant in a pot. 0: broad leaves, 1: long arching ones, 2: hanging over the rim.
pub(super) fn plant(b: &mut Builder, at: Vec3, size: f32, kind: usize, pot: Vec3, seed: i32) {
    let mut s = spot(b, at, terrain::hash(seed, 1, 1) * TAU);
    let (r, h) = (0.17 * size, 0.27 * size);
    s.lathe(Mat::Plaster, Vec3::ZERO, &[(0., 0.), (r * 0.7, 0.), (r * 0.96, h * 0.75), (r * 1.1, h * 0.77), (r * 1.1, h), (r * 0.95, h), (r * 0.9, h * 0.86), (0., h * 0.86)], 18, pot);
    let n = [11, 15, 16][kind % 3];
    for k in 0..n {
        let h2 = |i: i32| terrain::hash(seed, k, 20 + i);
        let d = yaw_dir(k as f32 * 2.4 + h2(0));
        let side = Y.cross(d);
        let foot = Y * h * 0.85 + d * r * 0.3;
        let c = LEAF[(h2(1) * 3.) as usize % 3] * (0.9 + 0.2 * h2(2));
        let (long, up, wide) = match kind % 3 {
            0 => (size * (0.34 + 0.2 * h2(3)), size * (0.34 + 0.5 * h2(4)), size * 0.105),
            1 => (size * (0.3 + 0.25 * h2(3)), size * (0.5 + 0.3 * h2(4)), size * 0.032),
            _ => (size * (0.24 + 0.12 * h2(3)), -size * (0.25 + 0.45 * h2(4)), size * 0.05),
        };
        let spine = move |t: f32| match kind % 3 {
            0 => foot + d * long * t + Y * up * (1.9 * t - 0.95 * t * t),
            1 => foot + d * long * t * (0.35 + 0.65 * t) + Y * up * (2.1 * t - 1.25 * t * t),
            _ => foot + d * long * (t * 2.2).min(1.).powf(0.7) + Y * (0.1 * size * (t * PI).sin() + up * t * t),
        };
        let (from, cut) = if kind % 3 == 0 { (0.45, 1.) } else { (0.02, 1.) };
        if kind % 3 == 0 {
            s.line(Mat::Grass, &(0..=5).map(|i| spine(i as f32 * 0.1)).collect::<Vec<_>>(), 0.007 * size, 0.005 * size, c * 0.8, 5);
        }
        s.with(Mat::Grass, c, |g, f| {
            g.surface(4, 7, |u, v| {
                let t = from + (cut - from) * v;
                let x = (u - 0.5) * 2.;
                let w = wide * (v * PI).sin().max(0.).powf(0.7) * if kind % 3 == 2 { 0.7 + 0.3 * (v * 21.).cos() } else { 1. };
                f.p(spine(t) - side * (x * w) + Y * (x.abs() * w * 0.35))
            })
        });
    }
    s.hull(Y * h * 0.5, vec3(r, h * 0.5, r));
}

/// Cut flowers in a vase.
pub(super) fn bouquet(s: &mut Spot, at: Vec3, size: f32, vase: Vec3, petals: [Vec3; 3]) {
    let r = 0.055 * size;
    s.lathe(Mat::Marble, at, &[(0., 0.), (r * 0.7, 0.), (r * 1.15, 0.07 * size), (r * 0.62, 0.15 * size), (r * 0.8, 0.185 * size), (r * 0.66, 0.18 * size)], 14, vase);
    for k in 0..9 {
        let d = yaw_dir(k as f32 * 2.4);
        let out = 0.035 + 0.075 * ((k * 5) % 9) as f32 / 9.;
        let tip = at + (Y * (0.38 - 0.9 * out) + d * out) * size;
        s.line(Mat::Cloth, &[at + Y * 0.16 * size, at.lerp(tip, 0.6) + Y * 0.06 * size, tip], 0.0035 * size, 0.003 * size, LEAF[k % 3], 4);
        let q = Quat::from_rotation_arc(Y, (Y * 1.2 + d * (out * 9.)).normalize());
        let c = petals[k % 3];
        s.turned(Mat::Cloth, tip, q, &[(0., -0.012), (0.018, 0.), (0.037, 0.017), (0.034, 0.021), (0.01, 0.012), (0., 0.016)].map(|(a, b)| (a * size, b * size)), 9, c);
        s.turned(Mat::Cloth, tip, q, &[(0.011, 0.012), (0.008, 0.02), (0., 0.023)].map(|(a, b)| (a * size, b * size)), 7, SAFFRON);
    }
}

pub(super) fn mug(s: &mut Spot, at: Vec3, yaw: f32, tone: Vec3) {
    s.lathe(Mat::Marble, at, &[(0., 0.), (0.03, 0.), (0.037, 0.012), (0.039, 0.085), (0.034, 0.085), (0.033, 0.07), (0., 0.07)], 12, tone);
    let d = Quat::from_rotation_y(yaw) * X;
    s.line(Mat::Marble, &[at + d * 0.036 + Y * 0.068, at + d * 0.066 + Y * 0.06, at + d * 0.064 + Y * 0.03, at + d * 0.036 + Y * 0.02], 0.006, 0.006, tone, 6);
}
pub(super) fn bowl(s: &mut Spot, at: Vec3, r: f32, outside: Vec3, inside: Vec3) {
    s.lathe(Mat::Marble, at, &[(0., 0.), (r * 0.4, 0.), (r * 0.45, r * 0.1), (r * 0.85, r * 0.35), (r, r * 0.58)], 18, outside);
    s.lathe(Mat::Marble, at, &[(r, r * 0.58), (r * 0.94, r * 0.57), (r * 0.76, r * 0.32), (r * 0.3, r * 0.14), (0., r * 0.13)], 18, inside);
}
pub(super) fn plate(s: &mut Spot, at: Vec3, r: f32, tone: Vec3, rim: Vec3) {
    s.lathe(Mat::Marble, at, &[(0., 0.), (r * 0.6, 0.), (r, r * 0.13), (r * 0.985, r * 0.15), (r * 0.64, r * 0.06), (0., r * 0.05)], 20, tone);
    s.lathe(Mat::Marble, at + Y * 0.0015, &[(r * 0.97, r * 0.146), (r * 0.82, r * 0.11)], 20, rim);
}
pub(super) fn bottle(s: &mut Spot, at: Vec3, r: f32, h: f32, tone: Vec3) {
    s.lathe(Mat::Marble, at, &[(0., 0.), (r, 0.), (r, h * 0.55), (r * 0.8, h * 0.66), (r * 0.32, h * 0.76), (r * 0.32, h * 0.92)], 12, tone);
    s.lathe(Mat::Wood, at + Y * h * 0.9, &[(r * 0.26, 0.), (r * 0.3, h * 0.08), (0., h * 0.1)], 8, OAK);
}
pub(super) fn candle(s: &mut Spot, at: Vec3, h: f32) {
    s.lathe(Mat::Gold, at, &[(0., 0.), (0.045, 0.), (0.05, 0.012), (0.016, 0.016)], 12, BRASS);
    s.lathe(Mat::Marble, at + Y * 0.01, &[(0.014, 0.), (0.013, h), (0., h + 0.003)], 9, CREAM);
    s.lathe(Mat::Ember, at + Y * (h + 0.014), &[(0., 0.), (0.007, 0.012), (0.004, 0.03), (0., 0.045)], 7, SAFFRON);
}

/// Shallow basket woven in rings, with something round in it if wanted.
pub(super) fn basket(s: &mut Spot, at: Vec3, r: f32, h: f32, tone: Vec3) {
    let n = (h / 0.035).ceil() as usize;
    for k in 0..n {
        let t = k as f32 / (n - 1).max(1) as f32;
        let ro = r * (0.8 + 0.2 * (t * 1.9).sin().min(1.));
        let y = at + Y * (0.018 + t * (h - 0.03));
        s.lathe(Mat::Cloth, y, &[(ro - 0.012, -0.02), (ro + 0.006, 0.), (ro - 0.012, 0.02)], 16, tone * if k % 2 == 0 { 1. } else { 0.84 });
        s.lathe(Mat::Cloth, y, &[(ro - 0.013, 0.02), (ro - 0.022, 0.), (ro - 0.013, -0.02)], 16, tone * 0.66);
    }
    s.disc(Mat::Cloth, at + Y * 0.012, Y, r * 0.82, tone * 0.6);
}

/// Rolled or folded towel.
pub(super) fn towels(s: &mut Spot, at: Vec3, half: Vec3, tones: &[Vec3]) {
    for (k, c) in tones.iter().enumerate() {
        let y = half.y * (2 * k + 1) as f32;
        s.soft(at + Y * y, vec3(half.x, half.y, half.z), Quat::IDENTITY, *c, 6.);
        s.bx(Mat::Cloth, at + Y * y + Z * (half.z * 0.96), vec3(half.x * 0.95, half.y * 0.22, 0.006), *c * 0.78, 0.003);
    }
}
/// Towel over a rail from `a` to `c`; hangs `h` in front and two thirds of it behind.
pub(super) fn hung_towel(s: &mut Spot, at: Vec3, w: f32, h: f32, tone: Vec3, stripe: Vec3) {
    for (z, h, c) in [(0.022, h, tone), (-0.022, h * 0.7, tone * 0.9)] {
        s.soft(at + vec3(0., -h * 0.5, z), vec3(w * 0.5, h * 0.5, 0.012), Quat::IDENTITY, c, 14.);
    }
    s.line(Mat::Cloth, &[at - X * (w * 0.49), at + X * (w * 0.49)], 0.03, 0.03, tone, 10);
    for y in [0.12, 0.16] {
        s.bx(Mat::Cloth, at + vec3(0., -h + y, 0.033), vec3(w * 0.48, 0.01, 0.003), stripe, 0.);
    }
}

/// Curtain on a brass rod: two halves beside an opening that is `w` wide to each side of `top`, hanging `h` metres. `gather` is the part
/// of the opening that one half covers.
pub(super) fn curtains(b: &mut Builder, top: Vec3, n: Vec3, w: f32, h: f32, gather: f32, dye: Dye, free: f32) {
    let side = Y.cross(n);
    let (a, c) = (top - side * (w + 0.12), top + side * (w + 0.12));
    rod(b, Mat::Gold, a, c, 0.014, BRASS);
    for (p, d) in [(a, -side), (c, side)] {
        let g = b.buf(Mat::Gold, p);
        g.tint = BRASS;
        g.lathe(Frame3 { at: p, rot: Quat::from_rotation_arc(Y, d) }, &[(0.014, 0.), (0.03, 0.02), (0.033, 0.045), (0., 0.075)], 10, true);
        g.tint = Vec3::ONE;
        rod(b, Mat::Gold, p - d * 0.06, p - d * 0.06 - n * 0.11, 0.01, BRASS);
    }
    let wide = w * gather;
    for s in [-1., 1.] {
        let edge = top + side * (s * (w + 0.06));
        let inner = edge - side * (s * wide);
        let (l, r) = if s < 0. { (edge, inner) } else { (inner, edge) };
        b.curtain(l - Y * 0.02, r - Y * 0.02, n, h, dye, free);
        for k in 0..=(wide / 0.11) as i32 {
            hoop(b, l + side * (k as f32 * 0.11 + 0.01), side, 0.021, 0.0045, Mat::Gold, BRASS);
        }
    }
}

/// Chest of drawers: `half` of its size, rows and columns of drawers.
pub(super) fn drawers(b: &mut Builder, at: Vec3, yaw: f32, half: Vec3, rows: usize, cols: usize, body: Vec3, front: Vec3) {
    let mut s = spot(b, at, yaw);
    let foot = 0.09;
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            s.lathe(Mat::Wood, vec3(x * (half.x - 0.05), 0., z * (half.z - 0.05)), &[(0., 0.), (0.018, 0.), (0.032, 0.05), (0.028, foot)], 8, body * 0.8);
        }
    }
    let tall = half.y * 2. - foot - 0.035;
    s.bx(Mat::Wood, Y * (foot + tall * 0.5), vec3(half.x - 0.02, tall * 0.5, half.z - 0.02), body, 0.012);
    s.bx(Mat::Wood, Y * (half.y * 2. - 0.018), half.with_y(0.018) + vec3(0.012, 0., 0.012), body * 1.12, 0.012);
    let (w, h) = ((half.x * 2. - 0.1) / cols as f32, (tall - 0.05) / rows as f32);
    for i in 0..cols {
        for j in 0..rows {
            let c = vec3((i as f32 + 0.5) * w - half.x + 0.05, foot + 0.025 + (j as f32 + 0.5) * h, half.z - 0.015);
            s.bx(Mat::Wood, c, vec3(w * 0.5 - 0.012, h * 0.5 - 0.01, 0.014), front, 0.008);
            s.bx(Mat::Wood, c + Z * 0.008, vec3(w * 0.5 - 0.05, h * 0.5 - 0.042, 0.014), front * 1.07, 0.006);
            for x in if w > 0.6 { vec![-0.27, 0.27] } else { vec![0.] } {
                s.turned(Mat::Gold, c + vec3(x * w, 0., 0.02), Quat::from_rotation_x(FRAC_PI_2), &[(0.006, 0.), (0.007, 0.012), (0.017, 0.02), (0.014, 0.03), (0., 0.034)], 9, BRASS);
            }
        }
    }
    s.hull(Y * half.y, half);
}

/// Low shelf on the wall with iron hooks below if asked for.
pub(super) fn shelf(s: &mut Spot, at: Vec3, half: Vec2, tone: Vec3) {
    s.bx(Mat::Wood, at, vec3(half.x, 0.018, half.y), tone, 0.008);
    for x in [-0.72, 0.72] {
        s.line(Mat::Trim, &[at + vec3(half.x * x, -0.02, half.y * 0.8), at + vec3(half.x * x, -0.06, 0.), at + vec3(half.x * x, -0.19, -half.y + 0.012), at + vec3(half.x * x, -0.02, -half.y + 0.012)], 0.008, 0.008, INK, 6);
    }
}

/// Door leaf that stands open. `hinge` is at the floor, the leaf reaches `w` metres along +X of its yaw.
pub(super) fn leaf(b: &mut Builder, hinge: Vec3, yaw: f32, w: f32, h: f32, tone: Vec3, glazed: bool) {
    let mut s = spot(b, hinge, yaw);
    let c = vec3(w * 0.5, h * 0.5 + 0.01, 0.);
    for x in [0.05, w - 0.05] {
        s.bx(Mat::Wood, c.with_x(x), vec3(0.05, h * 0.5, 0.022), tone, 0.008);
    }
    let rails: &[f32] = if glazed { &[0.11, 0.62, h - 0.06] } else { &[0.11, 0.95, h - 0.07] };
    for (k, y) in rails.iter().enumerate() {
        s.bx(Mat::Wood, vec3(w * 0.5, *y, 0.), vec3(w * 0.5 - 0.09, if k == 0 { 0.1 } else { 0.06 }, 0.021), tone, 0.008);
    }
    let panel = |s: &mut Spot, lo: f32, hi: f32| {
        s.bx(Mat::Wood, vec3(w * 0.5, (lo + hi) * 0.5, 0.), vec3(w * 0.5 - 0.095, (hi - lo) * 0.5, 0.009), tone * 0.9, 0.);
        s.bx(Mat::Wood, vec3(w * 0.5, (lo + hi) * 0.5, 0.), vec3(w * 0.5 - 0.15, (hi - lo) * 0.5 - 0.06, 0.016), tone * 1.06, 0.008);
    };
    panel(&mut s, 0.2, rails[1] - 0.05);
    if glazed {
        for k in 1..4 {
            s.bx(Mat::Wood, vec3(w * 0.5, 0.68 + (h - 0.8) * k as f32 / 4., 0.), vec3(w * 0.5 - 0.09, 0.011, 0.012), tone, 0.004);
        }
        s.bx(Mat::Wood, vec3(w * 0.5, (0.68 + h - 0.12) * 0.5, 0.), vec3(0.011, (h - 0.8) * 0.5, 0.012), tone, 0.004);
    } else {
        panel(&mut s, rails[1] + 0.05, h - 0.12);
    }
    for z in [-1., 1.] {
        s.line(Mat::Gold, &[vec3(w - 0.05, 0.98, z * 0.02), vec3(w - 0.05, 0.98, z * 0.06), vec3(w - 0.15, 0.975, z * 0.062)], 0.009, 0.008, BRASS, 6);
    }
    for y in [0.25, h - 0.25] {
        s.rod(Mat::Gold, vec3(-0.006, y - 0.05, 0.), vec3(-0.006, y + 0.05, 0.), 0.012, BRASS);
    }
    s.hull(c, vec3(w * 0.5, h * 0.5, 0.03));
}
