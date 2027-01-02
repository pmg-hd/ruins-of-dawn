//! The statue in the middle of the forum: three arms of stone rise from a basin and hold out their open palms. Each of them waits for one
//! of the streams of the city: water runs over the first, the second turns its sails, and in the third a bud opens.
use super::{*, plain::shade};

/// What wakes each palm, and the bearing it is held out to, in degrees.
pub(super) const STREAMS_OF: [Flag; 3] = [WheelPath, WindPath, GardenRoot];
const BEARINGS: [f32; 3] = [122., -118., 6.];
/// Radius of the inner and outer wall of the basin.
const BASIN: [f32; 2] = [5.3, 9.];
const LIME: Vec3 = vec3(1., 0.955, 0.87);
/// Middle of a palm: how far out and how high over the floor.
const REACH: f32 = 4.5;
const HIGH: f32 = 13.4;
const PETALS: usize = 7;

#[derive(Default)]
pub(in crate::world::level::roots) struct Works {
    /// Water in the basin, and in the palm.
    pool: Piece,
    cup: Piece,
    sails: Piece,
    bud: Piece,
    petal: Piece,
    bloom: Piece,
    sheet: usize,
}
#[derive(Default, Clone, Debug)]
pub(super) struct Palms {
    /// 0..1: how far each palm is awake.
    awake: [f32; 3],
    /// Water in the basin, 0..1, and the turn of the sails.
    fill: f32,
    turn: f32,
}

fn out(k: usize) -> Vec3 { yaw_dir(BEARINGS[k].to_radians()) }
fn palm(k: usize) -> Vec3 { FORUM + out(k) * REACH + Y * HIGH }
/// Frame of a hand: X to its side, Y out of the palm, Z along the fingers.
fn hand(k: usize) -> Frame3 {
    Frame3 { at: palm(k), rot: Quat::from_rotation_y(BEARINGS[k].to_radians()) * Quat::from_rotation_x(0.2) }
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn build(b: &mut Builder) -> Works {
    let y = FORUM.y;
    let weather = |p: Vec3| {
        let streak = terrain::smooth(0.1, 0.6, terrain::noise(vec3(p.x * 1.3, p.y * 0.16, p.z * 1.3)));
        let damp = terrain::smooth(3.2, 0., p.y - y + terrain::noise(p * 0.7));
        LIME.lerp(vec3(0.68, 0.72, 0.66), streak * 0.6).lerp(vec3(0.5, 0.6, 0.42), damp * 0.55)
    };
    // Basin: a wall around, a floor of turquoise, and the steps of the statue.
    let mut g = Buf::default();
    let f = Frame3::at(FORUM);
    let (near, far) = (BASIN[1] - 0.3, BASIN[1] + 0.3);
    let wall = [(far + 0.05, -0.4), (far + 0.05, 0.1), (far, 0.13), (far, 0.44), (far + 0.1, 0.49), (far + 0.1, 0.59), (far + 0.06, 0.62), (near - 0.06, 0.62), (near - 0.1, 0.59), (near - 0.1, 0.5), (near, 0.45), (near, -0.1)];
    g.lathe(f, &wall, 72, false);
    shade(&mut g, 0, &weather);
    for k in 0..48 {
        g.tint = if k % 2 == 0 { TURQUOISE } else { TERRACOTTA };
        let a = (k as f32 + 0.5) / 48. * TAU;
        g.bevel_box(Frame3::yaw(FORUM + yaw_dir(a) * (far + 0.005) + Y * 0.285, a), vec3(0.42, 0.1, 0.025), 0.01);
    }
    g.tint = vec3(0.3, 0.56, 0.55);
    g.lathe(f, &[(BASIN[1] - 0.2, 0.03), (BASIN[0] - 0.2, 0.03)], 64, false);
    g.tint = Vec3::ONE;
    for k in 0..26 {
        let a = k as f32 / 26. * TAU;
        let p: Vec<Vec3> = (0..=14).map(|i| {
            let t = i as f32 / 14.;
            FORUM + yaw_dir(a) * 7.1 + vec3((a + t * 8.5).sin(), 0., (a + t * 8.5).cos()) * (0.08 + 0.52 * t) + Y * 0.035
        }).collect();
        g.tint = if k % 2 == 0 { BONE } else { OCHRE };
        g.tube(&p, 0.03, 0.05, 4);
    }
    g.tint = Vec3::ONE;
    let steps = [(5.3, -0.3), (5.3, 0.5), (5.15, 0.56), (4.5, 0.56), (4.5, 1.02), (4.36, 1.08), (3.7, 1.08), (3.7, 1.54), (3.56, 1.6), (2.4, 1.6), (2.3, 2.1), (2.05, 2.3), (1.85, 4.6), (1.95, 4.8), (1.95, 5.2), (1.75, 5.4), (1.1, 5.75), (0., 5.95)];
    let first = g.verts.len();
    g.lathe(f, &steps, 60, false);
    shade(&mut g, first, &weather);
    let mut hull = Buf::default();
    hull.lathe(f, &[(BASIN[1], 0.03), (0.1, 0.03)], 40, false);
    hull.lathe(f, &steps, 28, false);
    hull.lathe(f, &wall, 40, false);
    b.buf(Mat::Plaster, FORUM).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&hull, Surface::Stone);
    // Bands of bronze and turquoise around the stem.
    for (r, h, mat, tint) in [(2.02, 2.75, Mat::Gold, vec3(0.9, 0.7, 0.4)), (1.98, 3.3, Mat::Plaster, TURQUOISE), (1.94, 3.85, Mat::Gold, vec3(0.9, 0.7, 0.4))] {
        let g = b.buf(mat, FORUM);
        g.tint = tint;
        g.lathe(f, &[(r - 0.1, h), (r + 0.06, h + 0.03), (r + 0.06, h + 0.3), (r - 0.1, h + 0.33)], 48, false);
        g.tint = Vec3::ONE;
    }
    (0..3).for_each(|k| arm(b, k, &weather));
    // What has taken root between the arms and hangs down over the stem.
    for k in 0..3 {
        let a = (BEARINGS[k] + 60.).to_radians();
        let p = FORUM + yaw_dir(a) * 1.25;
        terrain::fern(b, p + Y * 5.55, 1.1, 501 + k as u32);
        terrain::broad_herb(b, p * 0.5 + FORUM * 0.5 + Y * 5.8, 0.9, 505 + k as u32);
        let side = yaw_dir(a + FRAC_PI_2);
        lianas(b, p + yaw_dir(a) * 0.72 + side * 1. + Y * 5.3, p + yaw_dir(a) * 0.72 - side * 1. + Y * 5.3, 2.6, 510 + k as i32);
        let path = [FORUM + yaw_dir(a) * 1.1 + Y * 5.9, FORUM + yaw_dir(a + 0.1) * 2.05 + Y * 4.9, FORUM + yaw_dir(a + 0.5) * 2. + Y * 3.3, FORUM + yaw_dir(a + 0.65) * 2.4 + Y * 2., FORUM + yaw_dir(a + 0.9) * 3.5 + Y * 1.66, FORUM + yaw_dir(a + 1.05) * 4.45 + Y * 1.12];
        let n = path.len() as f32;
        let path: Vec<_> = path.into_iter().enumerate().map(|(i, p)| (p, 0.17 - 0.1 * i as f32 / n)).collect();
        limb(b.buf(Mat::Wood, FORUM), &curve(&path, 4), 8, &|_| vec3(0.72, 0.62, 0.48));
    }
    works(b)
}

fn arm(b: &mut Builder, k: usize, weather: &dyn Fn(Vec3) -> Vec3) {
    let o = out(k);
    let on = |r: f32, h: f32| FORUM + o * r + Y * h;
    let f = hand(k);
    let mut g = Buf::default();
    let path = curve(&[(on(0.9, 1.5), 1.25), (on(1.5, 4.5), 1.08), (on(1.95, 7.4), 0.88), (on(2.6, 10.2), 0.66), (on(3.25, 12.2), 0.5), (f.p(vec3(0., -0.3, -1.)), 0.56)], 6);
    limb(&mut g, &path, 18, weather);
    // The palm: a shallow bowl, longer than wide.
    let bowl = [(0., -0.62), (0.5, -0.57), (0.9, -0.36), (1.1, -0.04), (1.08, 0.12), (0.94, 0.14), (0.72, 0.), (0.36, -0.1), (0., -0.12)];
    let mut cup = Buf::default();
    cup.lathe(Frame3::at(Vec3::ZERO), &bowl, 24, true);
    let first = g.verts.len();
    g.append(&cup, Mat4::from_rotation_translation(f.rot, f.at) * Mat4::from_scale(vec3(1.28, 1.1, 1.42)));
    shade(&mut g, first, weather);
    let finger = |g: &mut Buf, pts: [(f32, f32, f32, f32); 4]| {
        let p = curve(&pts.map(|(x, y, z, r)| (f.p(vec3(x, y, z)), r)), 4);
        limb(g, &p, 10, weather);
        let (end, r) = p[p.len() - 1];
        let first = g.verts.len();
        let mut tip = Buf::default();
        tip.lathe(Frame3::at(Vec3::ZERO), &[(0., -1.), (0.5, -0.87), (0.87, -0.5), (1., 0.), (0.87, 0.5), (0.5, 0.87), (0., 1.)], 12, true);
        g.append(&tip, Mat4::from_translation(end) * Mat4::from_scale(Vec3::splat(r)));
        shade(g, first, weather);
    };
    for (x, long, lift) in [(-0.98, 1.5, 0.85), (-0.34, 1.95, 1.), (0.34, 1.9, 1.02), (0.96, 1.35, 0.9)] {
        finger(&mut g, [(x * 0.9, -0.2, 0.9, 0.32), (x * 1.02, -0.02, 1.5, 0.3), (x * 1.06, 0.3 * lift, 1.5 + long * 0.55, 0.26), (x * 1.04, 0.95 * lift, 1.5 + long * 0.88, 0.2)]);
    }
    finger(&mut g, [(1.05, -0.3, -0.75, 0.36), (1.55, -0.02, -0.35, 0.33), (1.86, 0.42, 0.1, 0.28), (1.9, 0.95, 0.42, 0.21)]);
    b.buf(Mat::Plaster, f.at).append(&g, Mat4::IDENTITY);
    let col = b.mesh_hull(&g, Surface::Stone);
    b.level.slopes.push(col);
    // Bracelets in the colour of the stream.
    let tint = [TURQUOISE, OCHRE, vec3(0.5, 0.72, 0.36)][k];
    for (i, mat, tint) in [(22, Mat::Gold, vec3(0.95, 0.74, 0.42)), (23, Mat::Plaster, tint), (24, Mat::Gold, vec3(0.95, 0.74, 0.42)), (14, Mat::Plaster, tint)] {
        let ((p, r), (q, _)) = (path[i], path[i + 1]);
        let ring = Frame3 { at: p, rot: Quat::from_rotation_arc(Y, (q - p).normalize()) };
        let g = b.buf(mat, p);
        g.tint = tint;
        g.lathe(ring, &[(r - 0.05, -0.02), (r + 0.1, 0.), (r + 0.1, 0.24), (r - 0.05, 0.26)], 26, false);
        g.tint = Vec3::ONE;
    }
}

/// Everything that only moves or shows once a stream is awake.
fn works(b: &mut Builder) -> Works {
    let mut w = Works::default();
    let disc = |r0: f32, r1: f32, n: usize| {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Water);
        for k in 0..n {
            let a = [k, k + 1].map(|k| yaw_dir(k as f32 / n as f32 * TAU));
            g.quad([a[0] * r1, a[1] * r1, a[1] * r0, a[0] * r0], Y, [[0.4, 0.]; 4], [1.; 4]);
        }
        m
    };
    w.pool = Piece::shown(b, disc(BASIN[0] - 0.1, BASIN[1] - 0.2, 48));
    w.cup = Piece::shown(b, disc(0.01, 1.16, 24));
    // Sails of thin bronze and cloth around a mast.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Gold);
    g.tint = vec3(0.95, 0.76, 0.44);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.2, -0.05), (0.09, 0.12), (0.06, 1.9), (0.16, 2.), (0.1, 2.2), (0., 2.5)], 14, true);
    for h in [0.55, 1.65] {
        let hoop: Vec<Vec3> = (0..=30).map(|i| yaw_dir(i as f32 / 30. * TAU) * 1.02 + Y * h).collect();
        g.tube(&hoop, 0.03, 0.03, 6);
    }
    for k in 0..6 {
        let d = yaw_dir(k as f32 / 6. * TAU);
        for h in [0.55, 1.65] {
            g.tube(&[Y * h, d * 1.02 + Y * h], 0.022, 0.022, 5);
        }
    }
    g.tint = Vec3::ONE;
    for k in 0..6 {
        let a = k as f32 / 6. * TAU;
        let (d, s) = (yaw_dir(a), yaw_dir(a + FRAC_PI_2));
        let g = buf(&mut m, Mat::Cloth);
        g.tint = if k % 2 == 0 { silk::SAFFRON } else { silk::UNDYED };
        for side in [1., -1.] {
            g.surface(5, 6, |u, v| {
                let u = if side > 0. { u } else { 1. - u };
                let belly = (u * PI).sin() * (0.35 + 0.25 * (v * PI).sin());
                d * (0.12 + 0.88 * u) + s * (belly + side * 0.006) + Y * (0.57 + 1.06 * v)
            });
        }
        g.tint = Vec3::ONE;
    }
    w.sails = Piece::shown(b, m);
    // The bud, one petal around the origin, and the open flower.
    let petal = |m: &mut Model, rot: Quat, size: f32, tint: Vec3| {
        let g = buf(m, Mat::Plaster);
        for side in [1., -1.] {
            g.tint = if side > 0. { tint } else { tint * vec3(0.95, 0.78, 0.82) };
            g.surface(6, 8, |u, v| {
                let u = if side > 0. { u } else { 1. - u };
                let (x, wide) = (u * 2. - 1., (v.powf(0.7) * PI).sin().max(0.) * 0.5 + 0.06 * (1. - v));
                let z = (v * 2.2).sin() * 0.62 - x * x * 0.16;
                rot * (vec3(x * wide, v * 1.45, 0.14 + z + side * -0.008) * size)
            });
        }
        g.tint = Vec3::ONE;
    };
    let pink = vec3(1., 0.66, 0.68);
    let heart = |m: &mut Model| {
        let g = buf(m, Mat::Gold);
        g.tint = vec3(1., 0.84, 0.45);
        g.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.1), (0.3, -0.05), (0.34, 0.2), (0.22, 0.42), (0., 0.5)], 18, true);
        g.tint = Vec3::ONE;
    };
    let mut m = Model::new();
    petal(&mut m, Quat::IDENTITY, 1., pink);
    w.petal = Piece::shown(b, m);
    for (open, slot) in [(0., &mut w.bud), (1., &mut w.bloom)] {
        let mut m = Model::new();
        heart(&mut m);
        for k in 0..PETALS {
            petal(&mut m, petal_turn(k, open), 1., pink);
            if open > 0. {
                petal(&mut m, petal_turn(k, 0.55) * Quat::from_rotation_y(0.45), 0.72, vec3(1., 0.84, 0.74));
            }
        }
        *slot = Piece::shown(b, m);
    }
    w.sheet = b.model(sheet());
    w
}
fn petal_turn(k: usize, open: f32) -> Quat {
    Quat::from_rotation_y(k as f32 / PETALS as f32 * TAU) * Quat::from_rotation_x(-0.34 + 1.32 * open)
}
/// Falling water of one metre each way: out along X, down along Y, wide along Z.
fn sheet() -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Fall);
    let (rows, cols) = (14u32, 6u32);
    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        for c in 0..=cols {
            let u = c as f32 / cols as f32 - 0.5;
            let p = vec3(t.sqrt() * (1. - 1.2 * u * u), -t, u * (0.8 + 0.5 * t));
            let alpha = (1. - (u.abs() * 2.).powi(6)) * (1. - t * t * 0.7) * (t * 20. + 0.5).min(1.);
            g.vert(p, vec3(0.9, 0.3, u).normalize(), [u + 0.5, t * 0.5], vec3(0.62, 0.89, 0.98).lerp(Vec3::ONE, t), alpha);
        }
    }
    for r in 0..rows {
        for c in 0..cols {
            let i = r * (cols + 1) + c;
            g.idx.extend([i, i + 1, i + cols + 1, i + 1, i + cols + 2, i + cols + 1]);
        }
    }
    m
}

impl Palms {
    pub(super) fn new(f: &Keys) -> Self {
        let awake = STREAMS_OF.map(|k| f32::from(u8::from(f.contains(&k))));
        Self { awake, fill: f32::from(u8::from(awake != [0.; 3])), turn: 0. }
    }
    pub(super) fn tick(&mut self, now: &mut Now) {
        // They wake when she is there to see it.
        let here = flat(now.player - FORUM).length() < 42.;
        for k in 0..3 {
            if here && self.awake[k] < 1. && now.flags.contains(&STREAMS_OF[k]) {
                if self.awake[k] == 0. {
                    now.ev.push(Event::Sfx([Sfx::Checkpoint, Sfx::Chime, Sfx::Relic][k], palm(k)));
                    now.ev.push(Event::Burst([Burst::Splash, Burst::Glint, Burst::Leaves][k], palm(k) + Y, Y));
                    now.ev.push(Event::Rumble(0.18, 0.5));
                }
                self.awake[k] = (self.awake[k] + now.dt / 3.2).min(1.);
            }
        }
        if self.awake.iter().any(|a| *a > 0.5) {
            self.fill = (self.fill + now.dt / 9.).min(1.);
        }
        self.turn = (self.turn + now.dt * 1.5 * self.awake[1]) % TAU;
    }
    pub(super) fn pose(&self, w: &Works, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        if self.fill > 0. {
            put(w.pool, FORUM + Y * (0.04 + 0.4 * ease(self.fill)), Quat::IDENTITY);
        }
        if self.awake[0] > 0. {
            let f = hand(0);
            put(w.cup, f.p(Y * (-0.1 + 0.16 * ease(self.awake[0]))), Quat::IDENTITY);
        }
        // Asleep the sails lie low in the hand.
        let rise = ease(self.awake[1]);
        put(w.sails, hand(1).p(Y * (-0.1 + 0.5 * rise)), Quat::from_rotation_x(0.16 * (1. - rise)) * Quat::from_rotation_y(self.turn + 0.3));
        let (at, open) = (hand(2).p(Y * 0.02), ease(self.awake[2]));
        match open {
            0. => put(w.bud, at, Quat::IDENTITY),
            1. => put(w.bloom, at, Quat::IDENTITY),
            _ => (0..PETALS).for_each(|k| put(w.petal, at, petal_turn(k, open))),
        }
    }
    pub(super) fn lights(&self, all: &mut Vec<PointLight>) {
        for (k, color) in [vec3(0.35, 0.85, 1.), vec3(1., 0.82, 0.42), vec3(1., 0.6, 0.66)].into_iter().enumerate() {
            if self.awake[k] > 0. {
                all.push(PointLight { pos: palm(k) + Y * 1.3, color: color * 1.5 * self.awake[k], radius: 9. });
            }
        }
    }
    pub(super) fn falls(&self, w: &Works, time: f32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
        let flow = ease(self.awake[0] * 1.6 - 0.6);
        if flow <= 0. { return }
        let o = out(0);
        let f = hand(0);
        let level = FORUM.y + 0.04 + 0.4 * ease(self.fill);
        // Between the fingers.
        for (x, width) in [(-0.66, 0.34), (0., 0.4), (0.66, 0.34)] {
            let top = f.p(vec3(x, 0.1, 1.45));
            let drop = (top.y - level) * ease(flow * 1.4);
            let (reach, width) = (1.15 + 0.04 * (time * 3.1 + x * 5.).sin(), width * flow);
            let turn = Quat::from_rotation_y(dir_yaw(o) - FRAC_PI_2);
            emit(w.sheet, Mat4::from_scale_rotation_translation(vec3(reach, drop, width), turn, top), terrain::Waterfall { top, out: o, width, drop, reach });
        }
    }
}
