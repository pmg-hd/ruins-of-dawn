//! The tower of the winds: three drums with shelves that the wind pushes in and lets go, and on its head the fan, the horn and its shutters.
use super::{super::super::{cloth::{INDIGO as BLUE, MADDER, SAFFRON, UNDYED, VERDIGRIS}, heights}, *};
use std::f32::consts::PI;
use terrain::hash;

/// Of the three drums, from below. Each is `DRUM` high.
pub(super) const RADII: [f32; 3] = [7.4, 6., 4.7];
const DRUM: f32 = 8.;
/// Heights of the shelves above the foot of a drum. Its rim comes next.
const SHELVES: [f32; 3] = [2.7, 4.5, 6.3];
/// How far a shelf comes out, and half its size.
const OUT: f32 = 0.33;
const SHELF: Vec3 = vec3(0.78, 0.15, 0.35);
/// Seconds until the wind comes from the next corner. It stands on two faces at a time.
pub(super) const TURN: f32 = 6.;
/// North, east, south and west.
const FACES: [Vec3; 4] = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X];

/// The horn: where each of its mouths looks, as bearing from the north, and the emblem of the banner that moves out there.
const MOUTH: [f32; 3] = [0., 1.222, 2.758];
const RIGHT: [usize; 3] = [1, 2, 0];
/// Rings of the head: the shutters, and where she stands to turn them.
const LEAF_R: f32 = 2.45;
const STAND_R: f32 = 3.5;

/// Horizontal direction of a bearing.
pub(super) fn bearing(a: f32) -> Vec3 {
    vec3(a.sin(), 0., -a.cos())
}
fn middle(y: f32) -> Vec3 {
    vec3(TOWER.x, y, TOWER.y)
}
/// Where the wind at the tower blows to.
fn wind(t: f32) -> Vec3 {
    let q = (t / TURN).floor().rem_euclid(4.) as usize;
    -(FACES[q] + FACES[(q + 1) % 4]).normalize()
}
/// How long the wind has left face `k` alone, minus 12: below 0 it stands on it, above it does not.
fn rest(k: usize, t: f32) -> f32 {
    (t - (k as f32 - 1.) * TURN).rem_euclid(4. * TURN) - 2. * TURN
}
/// 0..1: how far the shelves of face `k` are out. They tremble before they are pushed in.
fn out(k: usize, t: f32) -> f32 {
    let s = rest(k, t);
    if s < 0. {
        smooth(0.55, 0., s + 2. * TURN)
    } else {
        let warn = smooth(2. * TURN - 1.4, 2. * TURN - 0.2, s);
        smooth(0., 0.7, s) * (1. - 0.16 * warn * (0.5 + 0.5 * (t * 46.).sin()))
    }
}
/// On the open walks of the tower the wind takes her along, except behind its back.
pub(super) fn gale(p: Vec3, t: f32, f: &Keys) -> Vec3 {
    let d = vec2(p.x, p.z) - TOWER;
    if !f.contains(&Duct) || p.y < 41. || p.y > HEAD - 1. || d.length() > 9. {
        return Vec3::ZERO;
    }
    let (w, n) = (wind(t), vec3(d.x, 0., d.y).normalize_or_zero());
    w * (8. * smooth(0.25, -0.2, n.dot(w)) * smooth(0., 0.6, t.rem_euclid(TURN)))
}
/// Cloth feels it all around the tower.
pub(super) fn gust(p: Vec3, t: f32, f: &Keys) -> Vec3 {
    let d = (vec2(p.x, p.z) - TOWER).length();
    if !f.contains(&Duct) || p.y < 33. || d > 24. {
        return Vec3::ZERO;
    }
    wind(t) * (5. * smooth(24., 12., d) * smooth(0., 0.8, t.rem_euclid(TURN)))
}
#[cfg(test)]
pub(super) fn lull(p: Vec3, t: f32) -> bool {
    let n = vec3(p.x - TOWER.x, 0., p.z - TOWER.y);
    let k = (0..4).max_by(|a, b| FACES[*a].dot(n).total_cmp(&FACES[*b].dot(n))).unwrap();
    (0.5..1.2).contains(&rest(k, t))
}

/// Which emblem each shutter shows, and its turn on the way there.
#[derive(Clone, Debug)]
pub(super) struct Shutters {
    at: [usize; 3],
    turn: [f32; 3],
    beat: i32,
}
impl Default for Shutters {
    fn default() -> Self {
        let mut s = Self { at: [0; 3], turn: [0.; 3], beat: 0 };
        s.reset(false);
        s
    }
}
impl Shutters {
    pub(super) fn reset(&mut self, done: bool) {
        self.at = std::array::from_fn(|k| if done { RIGHT[k] } else { (RIGHT[k] + 1 + k % 2) % 3 });
        self.turn = self.at.map(|k| k as f32);
    }
    fn of(at: Vec3) -> usize {
        (0..3).min_by(|a, b| stand(*a).distance(at).total_cmp(&stand(*b).distance(at))).unwrap()
    }
    pub(super) fn free(&self, at: Vec3) -> bool {
        let k = Self::of(at);
        (self.turn[k] - self.at[k] as f32).abs() < 0.05
    }
    pub(super) fn turn(&mut self, a: &mut Act) -> bool {
        let k = Self::of(a.at);
        self.at[k] = (self.at[k] + 1) % 3;
        if self.at[k] == 0 {
            self.turn[k] -= 3.;
        }
        a.ev.push(Event::Sfx(Sfx::BlockPush, a.at));
        a.ev.push(Event::Rumble(0.12, 0.2));
        if self.at != RIGHT {
            return false;
        }
        a.look.show(vec3(-70., 47., 12.), vec3(-8., 14., -2.), 3.8);
        a.ev.push(Event::Burst(Burst::Leaves, middle(HEAD + 2.), Y));
        a.done()
    }
    /// With every turn of the wind the horn sounds as many of its mouths as stand right.
    pub(super) fn tick(&mut self, now: &mut Now) {
        for k in 0..3 {
            let d = self.at[k] as f32 - self.turn[k];
            self.turn[k] += d.clamp(-1.6 * now.dt, 1.6 * now.dt);
        }
        let beat = (now.time / TURN * 2.).floor() as i32;
        if beat != self.beat {
            self.beat = beat;
            let p = middle(HEAD + 1.5);
            if now.flags.contains(&Fan) && p.distance(now.player) < 9. {
                for (k, m) in MOUTH.iter().enumerate() {
                    if self.at[k] == RIGHT[k] {
                        now.ev.push(Event::Sfx(Sfx::Bell, p + bearing(*m) * 2.));
                        now.ev.push(Event::Burst(Burst::Leaves, p + bearing(*m) * 3.2, bearing(*m)));
                    }
                }
            }
        }
    }
}
fn stand(k: usize) -> Vec3 {
    middle(HEAD) + bearing(MOUTH[k]) * STAND_R
}

#[derive(Default)]
pub(super) struct Works {
    shelves: Vec<Piece>,
    shutter: [Piece; 3],
    banners: [Piece; 3],
}
/// Foot of the three posts in each of the places that the horn looks at, the way along them, and where their banners look.
fn yard(k: usize) -> (Vec3, Vec3, f32) {
    match k {
        0 => (vec3(-98.6, HIGH, -40.5), X, 0.),
        1 => (vec3(-74.2, LOW + 3.6, -4.), Z, PI * 1.5),
        _ => (vec3(-86., 0., 39.), X, PI),
    }
}
const SPREAD: f32 = 2.9;
const BANNER: Vec2 = vec2(1.15, 1.75);
fn top(k: usize, n: usize) -> Vec3 {
    let (at, along, _) = yard(k);
    let p = at + along * ((n as f32 - 1.) * SPREAD);
    let foot = if at.y == 0. { land::on_ground(p.x, p.z) } else { p };
    foot + Y * 5.2
}

pub(super) fn build(b: &mut Builder) -> Works {
    let mut works = Works::default();
    for (d, r) in RADII.into_iter().enumerate() {
        let y = HIGH + DRUM * d as f32;
        let paint = [Paintwork::RED, Paintwork::BLUE, Paintwork::GOLD][d];
        wall_along(b, &Line::ring(TOWER, r - 0.8), y, y + DRUM, &Wall { thick: 1.6, course: 0.62, paint: Some(Paintwork { left: 0.42, ..paint }), moss: 0.7, hollow: true, seed: 70 + d as i32, ..Wall::default() });
        // Dark slots that the shelves come out of.
        for n in FACES {
            let turn = dir_yaw(n);
            let wide = (SHELF.x + 0.09) / r;
            for h in SHELVES {
                let g = b.buf(Mat::Trim, middle(y + h) + n * r);
                g.tint = vec3(0.34, 0.3, 0.3);
                let low = y + h - 2. * SHELF.y - 0.08;
                g.lathe_arc(Frame3::at(middle(0.)), &[(r - 0.05, low), (r + 0.035, low), (r + 0.035, y + h + 0.08), (r - 0.05, y + h + 0.08)], 6, false, turn - wide, turn + wide);
                g.tint = Vec3::ONE;
            }
        }
    }
    let m = shelf_model();
    let model = b.model(m.clone());
    for _ in 0..RADII.len() * FACES.len() {
        let mut hull = Buf::default();
        for h in SHELVES {
            hull.bevel_box(Frame3::at(Y * (h - SHELF.y)), SHELF, 0.);
        }
        works.shelves.push(Piece { model: Some(model), col: Some(b.mesh_hull(&hull, Surface::Stone)) });
    }
    pave(b, &Plan::disc(TOWER, RADII[2] - 1.6), HEAD, &Paving { sign: Motif::Spiral, ..Paving::new(Style::Radial, 0.15, Rim::Cut, 75) });
    head(b, &mut works);
    yards(b, &mut works);
    works
}
fn shelf_model() -> Model {
    let mut m = Model::new();
    for h in SHELVES {
        buf(&mut m, Mat::Gold).bevel_box(Frame3::at(Y * (h - SHELF.y)), SHELF, 0.035);
        let g = buf(&mut m, Mat::Trim);
        for s in [-1., 0., 1.] {
            g.bevel_box(Frame3::at(vec3(s * 0.52, h - SHELF.y, SHELF.z)), vec3(0.16, 0.07, 0.03), 0.02);
        }
    }
    m
}

fn head(b: &mut Builder, works: &mut Works) {
    let c = middle(HEAD);
    // Mast with the wheel of the winds. It is the landmark of the quarter.
    round_pillar(b, c, 0.5, 5.9, false, 76);
    stone(b, Frame3::at(c + Y * 6.3), vec3(0.7, 0.42, 0.5), vec3(0.97, 0.94, 0.86));
    beam(b, c + vec3(-1.3, 6.95, 0.), c + vec3(1.5, 6.95, 0.), 0.24);
    heights::wheel(b, c + vec3(1.75, 6.95, 0.), X, 3.5, Fan, true);
    let brake = bearing(3.93);
    heights::device(b, c + brake * 3.1, -brake, "prompt.sky_brake", None, Fan);
    // The horn: one body, three flaring mouths, each with a shutter that turns on a pin.
    let g = b.buf(Mat::Gold, c);
    g.lathe(Frame3::at(c), &[(0.95, 0.), (1.02, 0.12), (0.84, 0.3), (0.8, 1.1), (0.92, 1.5), (0.78, 1.9), (0.52, 2.1)], 28, true);
    b.hull_at(Frame3::at(c + Y), vec3(0.72, 1., 0.72), Surface::Stone);
    let shutter = shutter();
    for (k, a) in MOUTH.into_iter().enumerate() {
        let d = bearing(a);
        let f = Frame3 { at: c + Y * 1.05 + d * 0.7, rot: Quat::from_rotation_arc(Y, d) };
        let g = b.buf(Mat::Gold, c);
        g.lathe(f, &[(0.26, 0.), (0.27, 0.3), (0.36, 0.62), (0.56, 0.86), (0.6, 0.9), (0.55, 0.88), (0.3, 0.55), (0.18, 0.2), (0., 0.15)], 20, true);
        // Frame of the shutter.
        let p = c + d * LEAF_R;
        let g = b.buf(Mat::Gold, p);
        g.cylinder(Frame3::at(p), 0.5, 0.42, 0.16, 18);
        g.cylinder(Frame3::at(p + Y * 1.9), 0.42, 0.5, 0.12, 18);
        b.hull_at(Frame3 { at: p + Y * 1., rot: Quat::from_rotation_y(dir_yaw(d)) }, vec3(0.5, 1., 0.34), Surface::Wood);
        b.usable(UseKind::Device(heights::Device { prompt: "prompt.irisleaf", needs: Some(Fan), sets: Some(WindPath) }), stand(k), d, false);
        works.shutter[k] = Piece::shown(b, shutter.clone());
    }
}
/// Shutter with three faces, an emblem on each of them, around the middle of its pin.
fn shutter() -> Model {
    let mut m = Model::new();
    let r = 0.3;
    let w = r * 3f32.sqrt();
    for k in 0..3 {
        let turn = Quat::from_rotation_y(TAU * k as f32 / 3.);
        let f = Frame3 { at: turn * (Z * (r - 0.03)), rot: turn };
        let g = buf(&mut m, Mat::Wood);
        g.tint = vec3(0.66, 0.5, 0.4);
        g.bevel_box(f, vec3(w - 0.02, 0.84, 0.03), 0.01);
        g.tint = Vec3::ONE;
        emblem(&mut m, Frame3 { at: turn * (Z * (r + 0.012)), rot: turn }, vec2(w * 0.86, 0.74), k);
    }
    m
}
/// One of the three signs of the winds, painted on both sides of a cloth around `f`: stripes of water, bands of the evening, the sun.
fn emblem(m: &mut Model, f: Frame3, half: Vec2, kind: usize) {
    let g = buf(m, Mat::Cloth);
    let mut sheet = |c: Vec2, h: Vec2, z: f32, tint: Vec3| {
        g.tint = tint;
        g.bevel_box(Frame3 { at: f.p(vec3(c.x, c.y, 0.)), rot: f.rot }, vec3(h.x, h.y, z), 0.);
    };
    match kind {
        0 => (0..5).for_each(|k| sheet(vec2((k as f32 - 2.) * half.x * 0.4, 0.), vec2(half.x * 0.2, half.y), 0.006, if k % 2 == 0 { BLUE } else { UNDYED })),
        1 => (0..4).for_each(|k| sheet(vec2(0., (k as f32 - 1.5) * half.y * 0.5), vec2(half.x, half.y * 0.25), 0.006, if k % 2 == 0 { MADDER } else { SAFFRON })),
        _ => {
            sheet(Vec2::ZERO, half, 0.005, VERDIGRIS);
            let r = half.x * 0.44;
            for k in 0..4 {
                let rot = f.rot * Quat::from_rotation_z(PI * k as f32 / 4.);
                g.tint = UNDYED;
                g.bevel_box(Frame3 { at: f.at, rot }, vec3(r * 1.85, r * 0.13, 0.008), 0.);
            }
            g.tint = SAFFRON;
            g.cylinder(Frame3 { at: f.p(Z * -0.012), rot: f.rot * Quat::from_rotation_x(PI * 0.5) }, r, r, 0.024, 20);
        }
    }
    g.tint = Vec3::ONE;
}
fn banner(kind: usize) -> Model {
    let mut m = Model::new();
    emblem(&mut m, Frame3::at(-Y * (BANNER.y + 0.12)), BANNER, kind);
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.6, 0.44, 0.34);
    for y in [-0.1, -2. * BANNER.y - 0.14] {
        g.tube(&[vec3(-BANNER.x - 0.1, y, 0.), vec3(BANNER.x + 0.1, y, 0.)], 0.05, 0.05, 6);
    }
    m
}
/// Three posts in each of the three places. Only one of each three hangs free; stones hold the others.
fn yards(b: &mut Builder, works: &mut Works) {
    for k in 0..3 {
        let (_, along, yaw) = yard(k);
        let turn = Quat::from_rotation_y(yaw);
        for n in 0..3 {
            let p = top(k, n);
            let kind = (n + k) % 3;
            let out = turn * Z;
            beam(b, p - Y * 5.5 - out * 0.3, p + Y * 0.2 - out * 0.3, 0.1);
            beam(b, p - along * 1.35 - out * 0.14, p + along * 1.35 - out * 0.14, 0.055);
            let m = banner(kind);
            if kind == RIGHT[k] {
                works.banners[k] = Piece::shown(b, m);
                continue;
            }
            for (mat, g) in &m {
                b.buf(*mat, p).append(g, Mat4::from_rotation_translation(turn, p));
            }
            // Its weight.
            for s in [-0.8, 0.8] {
                let q = p + along * s - Y * (2. * BANNER.y + 0.14);
                b.buf(Mat::Wood, q).tube(&[q, q - Y * 0.3], 0.015, 0.015, 5);
                let g = b.buf(Mat::Plaster, q);
                g.bevel_box(Frame3::yaw(q - Y * 0.46, hash(k as i32, n as i32, 5) * 2.), vec3(0.17, 0.17, 0.17), 0.05);
            }
        }
    }
}
impl Works {
    pub(super) fn pose(&self, loose: f32, s: &Shutters, time: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for (i, piece) in self.shelves.iter().enumerate() {
            let (d, k) = (i / 4, i % 4);
            let far = RADII[d] + OUT - SHELF.z - (OUT + 0.05) * (1. - loose * out(k, time));
            put(*piece, middle(HIGH + DRUM * d as f32) + FACES[k] * far, Quat::from_rotation_y(dir_yaw(FACES[k])));
        }
        for k in 0..3 {
            let d = bearing(MOUTH[k]);
            let turn = Quat::from_rotation_y(dir_yaw(d) - TAU * s.turn[k] / 3.);
            put(self.shutter[k], middle(HEAD + 1.03) + d * LEAF_R, turn);
            let n = (RIGHT[k] + 3 - k) % 3;
            let yaw = yard(k).2;
            let sway = 0.42 + 0.3 * (time * 2.1 + k as f32).sin() + 0.09 * (time * 7.3).sin();
            put(self.banners[k], top(k, n), Quat::from_rotation_y(yaw + 0.1 * (time * 3.1).sin()) * Quat::from_rotation_x(-sway));
        }
    }
}
