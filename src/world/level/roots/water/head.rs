//! The tower at the head of the wheel. Above its roof three troughs hand the water on, if they point at each other. Each winch turns its own
//! trough and, by a belt, the next one: whoever follows the water from the flume downwards gets it to the aqueduct.
use super::*;

/// Floor of the roof, and the way it is laid out.
pub(super) const FLOOR: f32 = 28.;
pub(super) const TOWER: [f32; 4] = [93., 106., 9., 21.];
/// Bowls in the order of the water: place and height of the rim.
const BOWLS: [Vec3; 3] = [vec3(102.6, 31.3, 12.4), vec3(102.6, 30.7, 17.), vec3(98., 30.1, 17.)];
/// Headings of the troughs that hand the water on.
const RIGHT: [Vec3; 3] = [Z, Vec3::NEG_X, Vec3::NEG_X];
const ARM: f32 = 4.6;
/// Quarter turns that are missing at first.
pub(super) const START: [i32; 3] = [3, 1, 1];

/// Goes the short way round towards a heading in quarter turns.
pub(super) fn approach(a: f32, goal: f32, step: f32) -> f32 {
    let d = (goal - a + 2.).rem_euclid(4.) - 2.;
    if d.abs() <= step { goal } else { (a + d.signum() * step).rem_euclid(4.) }
}
/// Where the end of a trough is.
fn mouth(k: usize, arm: f32) -> (Vec3, Vec3) {
    let dir = Quat::from_rotation_y(arm * FRAC_PI_2) * RIGHT[k];
    (BOWLS[k] + dir * ARM, dir)
}
/// How many troughs the water runs through right now, without a gap.
pub(super) fn reached(s: &Water) -> usize {
    if s.spin < 0.9 { 0 } else { 1 + (0..2).take_while(|k| s.arms[*k].min(4. - s.arms[*k]) < 0.03).count() }
}
pub(super) fn solved(s: &Water) -> bool {
    reached(s) == 3 && s.arms[2].min(4. - s.arms[2]) < 0.01
}
pub(super) fn pour(s: &Water, f: &Keys, out: &mut [Option<Stream>]) {
    let _ = f;
    for (k, slot) in out.iter_mut().enumerate().take(reached(s)) {
        let (at, dir) = mouth(k, s.arms[k]);
        let on = s.arms[k].min(4. - s.arms[k]) < 0.03;
        let inside = at.x > TOWER[0] && at.x < TOWER[1] && at.z > TOWER[2] && at.z < TOWER[3];
        let drop = if on { if k == 2 { 1.7 } else { 0.9 } } else if inside { at.y - FLOOR - 0.1 } else { 24. };
        *slot = Some(Stream { top: at - Y * 0.12, out: dir, width: if drop > 9. { 0.8 } else { 0.75 }, drop, reach: if on { 0.25 } else { 0.9 }, flow: 1. });
    }
}

#[derive(Default)]
pub(super) struct Works {
    arms: [Piece; 3],
    water: Piece,
    bowls: [Piece; 3],
    handles: Piece,
    puddle: Piece,
}
impl Works {
    pub(super) fn pose(&self, s: &Water, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for k in 0..3 {
            let yaw = Quat::from_rotation_y(s.arms[k] * FRAC_PI_2 + dir_yaw(RIGHT[k]));
            put(self.arms[k], BOWLS[k], yaw);
            put(self.handles, winch(k) + Y * 1.05, Quat::from_rotation_y(s.arms[k] * PI));
        }
        for k in 0..reached(s) {
            let yaw = Quat::from_rotation_y(s.arms[k] * FRAC_PI_2 + dir_yaw(RIGHT[k]));
            put(self.water, BOWLS[k] - Y * 0.1, yaw);
            put(self.bowls[k], BOWLS[k] - Y * 0.1, Quat::IDENTITY);
            let (at, _) = mouth(k, s.arms[k]);
            if s.arms[k].min(4. - s.arms[k]) > 0.03 && at.x > TOWER[0] && at.x < TOWER[1] && at.z > TOWER[2] && at.z < TOWER[3] {
                put(self.puddle, at.with_y(FLOOR + 0.025), Quat::IDENTITY);
            }
        }
    }
}
/// Where the winch of a trough stands: next to its pillar.
fn winch(k: usize) -> Vec3 {
    (BOWLS[k] + [vec3(-1.9, 0., 0.5), vec3(1.5, 0., 1.5), vec3(-0.6, 0., 1.9)][k]).with_y(FLOOR)
}

pub(super) fn build(b: &mut Builder) -> Works {
    body(b);
    gallery(b);
    roof(b);
    let mut w = Works::default();
    for (k, c) in BOWLS.into_iter().enumerate() {
        // Pillar, bowl and the gear below it.
        round_pillar(b, c.with_y(FLOOR), 0.34, c.y - FLOOR - 0.62, false, 80 + k as i32);
        let g = b.buf(Mat::Plaster, c);
        g.tint = [TERRACOTTA, TURQUOISE, OCHRE][k];
        let bowl = [(0.3, -0.62), (0.42, -0.6), (0.72, -0.42), (0.86, -0.14), (0.9, 0.), (0.8, 0.02), (0.74, -0.14), (0.5, -0.34), (0., -0.38)];
        g.lathe(Frame3::at(c), &bowl, 26, true);
        g.tint = Vec3::ONE;
        let mut hull = Buf::default();
        hull.cylinder(Frame3::at(c - Y * 0.62), 0.5, 0.9, 0.6, 12);
        b.mesh_hull(&hull, Surface::Stone);
        w.arms[k] = trough(b);
        let mut m = Model::new();
        disc_of_water(&mut m, 0.8);
        w.bowls[k] = Piece::shown(b, m);
        // The winch: a post with a bronze drum, and the belt up to its gear.
        let p = winch(k);
        b.column(p, 1., 0.24);
        b.usable(UseKind::Device(heights::Device { prompt: "prompt.troughs", needs: Some(Mill), sets: Some(HANDLES[k]) }), p + away(k) * 0.75, away(k), false);
        bar(b, Mat::Wood, p + Y * 1.35, vec3(c.x, c.y - 0.9, c.z), 0.1, 0.04, vec3(0.7, 0.5, 0.4), false);
        b.show_tinted(Mat::Trim, c - vec3(0.5, 1., 0.5), c - vec3(-0.5, 0.86, -0.5), BRONZE);
    }
    // Belts from gear to gear, under the troughs.
    for (a, c) in [(0, 1), (1, 2)] {
        let (a, c) = (BOWLS[a] - Y * 0.93, BOWLS[c] - Y * 0.93);
        let side = (c - a).cross(Y).normalize() * 0.42;
        for s in [-1., 1.] {
            b.buf(Mat::Wood, a).tube(&[a + side * s, c + side * s], 0.035, 0.035, 5);
        }
    }
    let mut m = Model::new();
    surface(&mut m, vec2(-0.3, 0.6), vec2(0.3, ARM), 0.2);
    w.water = Piece::shown(b, m);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Trim);
    g.tint = BRONZE;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., 0.), (0.3, 0.02), (0.34, 0.1), (0.3, 0.3), (0.12, 0.36), (0., 0.36)], 16, true);
    for k in 0..4 {
        let d = Quat::from_rotation_y(k as f32 * FRAC_PI_2) * X;
        g.tube(&[d * 0.25 + Y * 0.2, d * 0.78 + Y * 0.2], 0.04, 0.05, 6);
    }
    w.handles = Piece::shown(b, m);
    let mut m = Model::new();
    disc_of_water(&mut m, 1.1);
    w.puddle = Piece::shown(b, m);
    w
}
/// The side of a winch that is free.
fn away(k: usize) -> Vec3 {
    [Vec3::NEG_X, X, Z][k]
}
fn disc_of_water(m: &mut Model, r: f32) {
    let g = buf(m, Mat::Water);
    for k in 0..8 {
        let p = |i: i32| vec3(r * (i as f32 * TAU / 8.).sin(), 0., r * (i as f32 * TAU / 8.).cos());
        g.quad([Vec3::ZERO, p(k), p(k + 1), p(k + 1)], Y, [[0.3, 0.]; 4], [1.; 4]);
    }
}
/// A trough with its counterweight, along +Z from its pivot.
fn trough(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    let wood = vec3(1.1, 1.02, 0.94);
    part(&mut m, Mat::Wood, vec3(0., -0.25, 2.55), vec3(0.4, 0.06, 2.05), wood);
    for s in [-1., 1.] {
        part(&mut m, Mat::Wood, vec3(s * 0.36, -0.02, 2.55), vec3(0.045, 0.2, 2.05), wood);
    }
    for z in [0.7, 2.5, 4.45] {
        part(&mut m, Mat::Trim, vec3(0., -0.14, z), vec3(0.43, 0.2, 0.05), BRONZE);
    }
    let piece = Piece::solid(b, m, Surface::Wood);
    piece
}

fn body(b: &mut Builder) {
    let [x0, x1, z0, z1] = TOWER;
    b.solid(Mat::Stone, vec3(x0, -5., z0), vec3(x1, FLOOR - 0.3, z1));
    // Corner piers, bands and blind arches. All of it lies closer to the wall than a foot is long.
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        b.show_tinted(Mat::Plaster, vec3(x - 0.07, -3., z - 0.07), vec3(x + 0.07, FLOOR - 0.5, z + 0.07), vec3(0.9, 0.86, 0.78));
    }
    for (y, h, mat, tint, out) in [
        (QUAY - 0.1, 0.5, Mat::Plaster, vec3(0.86, 0.84, 0.76), 0.09),
        (12.6, 0.55, Mat::Tiles, vec3(0.8, 0.95, 0.95), 0.05),
        (22.6, 0.55, Mat::Tiles, vec3(0.8, 0.95, 0.95), 0.05),
        (13.15, 0.18, Mat::Plaster, vec3(0.95, 0.9, 0.8), 0.08),
        (23.15, 0.18, Mat::Plaster, vec3(0.95, 0.9, 0.8), 0.08),
    ] {
        b.show_tinted(mat, vec3(x0 - out, y, z0 - out), vec3(x1 + out, y + h, z1 + out), tint);
    }
    let window = |b: &mut Builder, at: Vec3, out: Vec3, w: f32, h: f32| {
        let f = Frame3::yaw(at, dir_yaw(out));
        b.show_at(Mat::StoneDeep, f, vec3(w * 0.5, h * 0.5, 0.02), vec3(0.34, 0.36, 0.36));
        ring(b, Mat::Plaster, Frame3::yaw(at + Y * h * 0.5, dir_yaw(out)), w, 0.24, 0.08, vec3(0.95, 0.9, 0.8));
        b.show_at(Mat::StoneDeep, Frame3::yaw(at + Y * (h * 0.5 + w * 0.2), dir_yaw(out)), vec3(w * 0.36, w * 0.24, 0.018), vec3(0.34, 0.36, 0.36));
        for s in [-1., 1.] {
            b.show_at(Mat::Plaster, Frame3::yaw(f.p(vec3(s * (w * 0.5 + 0.13), 0., 0.)), dir_yaw(out)), vec3(0.13, h * 0.5, 0.07), vec3(0.95, 0.9, 0.8));
        }
    };
    for z in [12.2, 17.8] {
        window(b, vec3(x0, 9.4, z), Vec3::NEG_X, 1.2, 2.4);
        window(b, vec3(x1, 15.8, z), X, 1.2, 2.4);
    }
    for x in [95.6, 99.5, 103.4] {
        window(b, vec3(x, 9.4, z1), Z, 1.2, 2.4);
        window(b, vec3(x, 15.6, z1), Z, 1.2, 2.4);
        window(b, vec3(x, 15.2, z0), -Z, 1.1, 2.);
    }
}

/// Gallery on corbels where the wheel sets her down, and the way around the tower to its roof.
fn gallery(b: &mut Builder) {
    let [x0, x1, z0, z1] = TOWER;
    let y = 18.2;
    let balcony = |b: &mut Builder, lo: Vec2, hi: Vec2, y: f32, out: Vec3| {
        block(b, Mat::Plaster, vec3(lo.x, y - 0.3, lo.y), vec3(hi.x, y, hi.y), vec3(0.97, 0.95, 0.88));
        let (c, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        let along = Y.cross(out).abs();
        let n = ((half.x * 2. * along.x + half.y * 2. * along.z) / 1.7).round().max(2.) as i32;
        for k in 0..n {
            let u = ((k as f32 + 0.5) / n as f32 * 2. - 1.) * (half.x * along.x + half.y * along.z);
            let deep = half.x * out.x.abs() + half.y * out.z.abs();
            let p = vec3(c.x, 0., c.y) + along * u;
            b.show(Mat::Stone, (p - along * 0.17 - out * deep).with_y(y - 0.62), (p + along * 0.17 + out * deep * 0.72).with_y(y - 0.3));
            b.show(Mat::Stone, (p - along * 0.17 - out * deep).with_y(y - 0.98), (p + along * 0.17 + out * deep * 0.1).with_y(y - 0.62));
        }
    };
    // From the wheel around the corner.
    balcony(b, vec2(x0 - 1.3, z0 - 1.5), vec2(x1, z0), y, -Z);
    balcony(b, vec2(x0 - 1.3, z0), vec2(x0, z0 + 2.2), y, Vec3::NEG_X);
    // Hand over hand above the town to the balcony under the aqueduct.
    b.shelf(vec3(x0 - 0.3, 20.4, z0 + 0.7), vec3(x0 - 0.3, 20.4, z0 + 6.6), Vec3::NEG_X, false);
    balcony(b, vec2(x0 - 1.6, z0 + 5.5), vec2(x0, z0 + 8.8), 17.9, Vec3::NEG_X);
    // A bar that sticks out of the corner, and the balcony around it.
    let z = z0 + 10.6;
    b.pole(vec3(x0 - 1.9, 20.5, z), vec3(x0 + 0.02, 20.5, z));
    b.buf(Mat::Gold, vec3(x0, 20., z)).tube(&[vec3(x0 - 1.7, 20.5, z), vec3(x0, 19.3, z)], 0.045, 0.045, 6);
    balcony(b, vec2(x0 - 1.6, z1), vec2(x0 + 4.6, z1 + 3.), 18.9, Z);
    b.vines(vec3(x0 + 3.2, 24.1, z1), Z, 1.25, 3.9, true);
}

fn roof(b: &mut Builder) {
    let [x0, x1, z0, z1] = TOWER;
    block(b, Mat::Stone, vec3(x0 - 0.12, FLOOR - 0.45, z0 - 0.12), vec3(x1 + 0.12, FLOOR - 0.12, z1 + 0.12), Vec3::ONE);
    pave(b, &Plan::rect(vec2((x0 + x1) * 0.5, (z0 + z1) * 0.5), vec2((x1 - x0) * 0.5, (z1 - z0) * 0.5), 0.), FLOOR, &Paving { sign: Motif::Spiral, ..Paving::new(Style::Radial, 0.25, Rim::Cut, 91) });
    // Parapet with a gap above the vines and one towards the aqueduct.
    for (a, c) in [
        (vec3(x0 + 0.3, FLOOR, z1 - 0.25), vec3(x0 + 1.9, FLOOR, z1 - 0.25)),
        (vec3(x0 + 0.3, FLOOR, z0 + 0.25), vec3(x1 - 0.3, FLOOR, z0 + 0.25)),
        (vec3(x1 - 0.25, FLOOR, z0 + 0.6), vec3(x1 - 0.25, FLOOR, z1 - 0.6)),
        (vec3(x0 + 4.7, FLOOR, z1 - 0.25), vec3(x1 - 0.3, FLOOR, z1 - 0.25)),
        (vec3(x0 + 0.25, FLOOR, z0 + 0.6), vec3(x0 + 0.25, FLOOR, 15.1)),
        (vec3(x0 + 0.25, FLOOR, 18.9), vec3(x0 + 0.25, FLOOR, z1 - 0.3)),
    ] {
        balustrade(b, a, c, 17);
    }
}
