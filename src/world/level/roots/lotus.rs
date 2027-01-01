//! The last leg is a lift grown out of the well. The stalk remains in
//! its socket while the upper rings draw out, each taking the next up
//! with it. The leaves and the rider share its centre and vertical stroke.
use super::*;
use sculpture::{blade, oval};
use works::{Solid, solid_model};
const BUD: Vec3 = vec3(-90., 80., 259.878);
const PEACH: Vec3 = vec3(1., 0.422, 0.239);
const CORAL: Vec3 = vec3(0.851, 0.136, 0.1);
const VELLUM: Vec3 = vec3(0.991, 0.926, 0.642);
const JADE: Vec3 = vec3(0.094, 0.474, 0.409);
const ROOTS: usize = 8;
const BIRDS: usize = 14;
#[derive(Default)]
pub(super) struct Flower {
    seal: Solid,
    disk: Solid,
    top: [Solid; 3],
    stem: [usize; ROOTS],
    bird: usize,
    wing: usize,
    glow: usize,
    crown: usize,
}
fn socket(b: &mut Builder, w: &mut Flower) {
    let mut stone = Buf {
        tint: LIME,
        ..Default::default()
    };
    stone.lathe(
        Frame3::at(BUD),
        &[
            (1.623, -0.287),
            (1.664, 0.116),
            (1.322, 0.271),
            (0.691, 0.312),
            (0.481, 1.278),
            (0.647, 1.338),
            (0.879, 1.365),
            (0., 1.346),
        ],
        17,
        true,
    );
    cast(b, Mat::Marble, BUD, &stone);
    let mut metal = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for (h, r) in [(0.157, 1.516), (0.317, 0.716), (1.124, 0.529)] {
        ring(&mut metal, BUD + Y * h, Y, r, 0.08, 17)
    }
    for j in 0..9 {
        let v = Quat::from_rotation_y(TAU * j as f32 / 9.) * Z;
        blade(
            &mut metal,
            BUD + Y * 1.197 + v * 0.511,
            BUD + Y * 1.891 + v * 1.183,
            v,
            0.218,
            0.122,
        );
    }
    cast(b, Mat::Gold, BUD, &metal);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Gold, BRASS);
    ring(g, Vec3::ZERO, Z, 0.706, 0.108, 18);
    ring(g, Vec3::ZERO, Y, 0.486, 0.046, 15);
    for j in 0..7 {
        let a = TAU * j as f32 / 7.;
        let d = vec3(a.sin(), a.cos(), 0.);
        blade(g, d * 0.227, d * 0.941, -Z, 0.116, 0.158);
    }
    oval(
        part(&mut m, Mat::Glow, MINT),
        Vec3::ZERO,
        Vec3::splat(0.353),
        Quat::IDENTITY,
        12,
    );
    w.seal = solid_model(b, m);
    lamp(
        b,
        BUD + Y * 2.847 - Z * 0.355,
        vec3(1.361, 2.836, 1.932),
        5.871,
    );
}
fn floor(b: &mut Builder, w: &mut Flower) {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Trim, vec3(0.143, 0.314, 0.213));
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -2.513),
            (1.182, -2.446),
            (1.977, -1.976),
            (3.12, -0.711),
            (3.31, -0.218),
            (3.193, 0.049),
            (0., 0.046),
        ],
        32,
        true,
    );
    let g = part(&mut m, Mat::Gold, BRASS);
    for r in [0.519, 1.578, 2.457, 3.031] {
        ring(g, Y * 0.066, Y, r, 0.031, 28)
    }
    for j in 0..18 {
        let d = Quat::from_rotation_y(j as f32 * TAU / 18.) * X;
        blade(
            g,
            d * 0.537 + Y * 0.049,
            d * 2.997 + Y * 0.053,
            Y,
            0.192,
            0.043,
        );
        blade(
            g,
            d * 1.237 - Y * 2.591,
            d * 3.227 - Y * 0.372,
            d,
            0.334,
            0.175,
        );
    }
    w.disk = solid_model(b, m);
    let mut glow = Model::new();
    let g = part(&mut glow, Mat::Glow, LIME);
    ring(g, Y * 0.048, Y, 2.736, 0.053, 36);
    for j in 0..15 {
        let a = j as f32 * TAU / 15.;
        let d = vec3(a.sin(), 0., a.cos());
        blade(
            g,
            d * 2.071 + Y * 0.068,
            d * 2.642 + Y * 0.078,
            Y,
            0.094,
            0.066,
        );
    }
    w.glow = b.model(glow)
}
// Curved shell, rolled edges and raised midrib. The three whorls
// have different blades and unfold at different points on the ascent.
fn petal(b: &mut Builder, i: usize) -> Solid {
    let mut m = Model::new();
    let col = [VELLUM, PEACH, JADE][i];
    let length = [4.941, 6.721, 8.876][i];
    let width = [1.607, 2.38, 2.752][i];
    let point = |v: f32, a: f32| {
        let q = ((0.982 * v + 0.011) * PI).sin().powf(0.732);
        let r = q * (1.121 - v * 0.181);
        vec3(
            length * v,
            0.214 * v
                + v * v * (1.13 + 1.673 * v)
                + r * (a.cos() * 0.205 + a.sin().powi(2) * 0.696),
            width * a.sin() * r,
        )
    };
    let g = part(&mut m, Mat::Cloth, col);
    g.surface(14, 17, |u, v| point(v, u * TAU));
    let g = part(&mut m, Mat::Gold, if i == 2 { MINT } else { BRASS });
    for a in [-FRAC_PI_2, 0., FRAC_PI_2] {
        let path: Vec<_> = (0..=16).map(|k| point(k as f32 / 16., a)).collect();
        g.tube(&path, 0.099, 0.037, 7);
    }
    let g = part(&mut m, Mat::Cloth, [PEACH, CORAL, MOSS][i]);
    for s in [-1., 1.] {
        for j in 0..5 {
            let u = 0.071 + j as f32 * 0.141;
            let start = point(u, 0.);
            let tip = point(u + 0.213, s * 1.347);
            g.tube(
                &[start, point(u + 0.093, s * 0.591) + Y * 0.017, tip],
                0.093,
                0.031,
                6,
            )
        }
    }
    solid_model(b, m)
}

fn stalk(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let r = 2.214 - i as f32 * 0.182;
    let g = part(&mut m, Mat::Trim, JADE);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (r, -8.013),
            (r * 0.969, -5.003),
            (r * 0.978, -2.234),
            (r + 0.063, -0.393),
            (r, 0.),
            (r - 0.086, -0.058),
        ],
        18,
        true,
    );
    let trim = part(&mut m, Mat::Gold, BRASS);
    for h in [-0.369, -0.758] {
        ring(trim, Y * h, Y, r + 0.072, 0.108, 19)
    }
    for j in 0..7 {
        let a = Quat::from_rotation_y(TAU * j as f32 / 7.) * Z;
        blade(trim, a * r - Y * 0.826, a * r - Y * 3.664, a, 0.262, 0.218);
        let tip = a * (r + 2.1) - Y * 1.113 + Y.cross(a) * 1.347;
        blade(trim, a * r - Y * 4.762, tip, a, 0.759, 0.44);
    }
    b.model(m)
}
fn flock(b: &mut Builder, w: &mut Flower) {
    let mut body = Model::new();
    let g = part(&mut body, Mat::Marble, VELLUM);
    oval(g, Vec3::ZERO, vec3(0.187, 0.221, 0.511), Quat::IDENTITY, 11);
    g.tube(
        &[Z * 0.304, Z * 0.583 + Y * 0.283, Z * 0.86 + Y * 0.265],
        0.153,
        0.083,
        8,
    );
    oval(
        g,
        Z * 0.899 + Y * 0.263,
        vec3(0.123, 0.146, 0.185),
        Quat::IDENTITY,
        9,
    );
    for s in [-1., 1.] {
        blade(g, -Z * 0.33, -Z * 1.106 + X * s * 0.314, Y, 0.146, 0.101);
    }
    let g = part(&mut body, Mat::Gold, BRASS);
    g.tube(
        &[Z * 0.961 + Y * 0.243, Z * 1.432 + Y * 0.179],
        0.072,
        0.02,
        7,
    );
    w.bird = b.model(body);
    let mut wing = Model::new();
    let g = part(&mut wing, Mat::Marble, VELLUM);
    blade(g, Vec3::ZERO, X * 1.497 - Z * 0.329, Y, 0.364, 0.171);
    for j in 0..7 {
        let u = j as f32 / 6.;
        let a = X * (0.124 + 0.858 * u);
        blade(
            g,
            a,
            a + X * (0.454 + 0.551 * u) - Z * (0.55 + 0.294 * u),
            Y,
            0.178,
            0.104,
        );
    }
    let g = part(&mut wing, Mat::Gold, BRASS);
    g.tube(
        &[
            Z * 0.118,
            X * 0.729 + Z * 0.267 + Y * 0.161,
            X * 1.371 - Z * 0.154,
        ],
        0.064,
        0.039,
        6,
    );
    w.wing = b.model(wing);
}
pub(super) fn build(b: &mut Builder, w: &mut Flower) {
    socket(b, w);
    floor(b, w);
    for i in 0..3 {
        w.top[i] = petal(b, i)
    }
    for i in 0..ROOTS {
        w.stem[i] = stalk(b, i)
    }
    flock(b, w);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Glow, LIME);
    ring(g, Vec3::ZERO, Y, 1.963, 0.136, 18);
    for i in 0..21 {
        let d = Quat::from_rotation_y(TAU * i as f32 / 21.) * X;
        blade(g, d * 1.927, d * 2.626 - Y * 0.39, d, 0.146, 0.143)
    }
    w.crown = b.model(m);
}
impl Flower {
    pub fn physical(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        if !f.contains(&CitySeal) {
            put(
                self.seal,
                BUD + Y * (2.426 + (t * 2.237).sin() * 0.121),
                Quat::from_rotation_y((t * 1.275).sin() * 0.683),
            );
        }
        let u = c.departed.unwrap_or(0.);
        let root = DAIS + well::offset(u);
        put(self.disk, root, Quat::IDENTITY);
        for (k, &m) in self.top.iter().enumerate() {
            let count = [9, 12, 13][k];
            let open = city::ease((u - 1.681 - (2 - k) as f32 * 0.562) / 3.619);
            for j in 0..count {
                let angle = TAU * (j as f32 + k as f32 * 0.337) / count as f32;
                let q = Quat::from_rotation_y(angle - FRAC_PI_2);
                let v = q * X;
                // The south side rests below the coping. It is safe to
                // cross the rim from either the steps or the ladder.
                let full = -0.216 - 0.105 * k as f32 + (0.08 * t + angle * 3.79).sin() * 0.071;
                let tilt = if v.z > 0.394 {
                    let base = 1.026 - k as f32 * 0.141;
                    base * (1. - open) + full * open
                } else {
                    // The lower whorl unfolds from underneath, after
                    // clearing the water. Never close across the lens.
                    let lift = city::ease((u - 2.222 - k as f32 * 0.071) / 2.366);
                    -1.782 * (1. - lift) + full * lift
                };
                let p = root + v * (2.74 - 0.198 * k as f32) - Y * (0.481 + k as f32 * 0.47);
                put(m, p, q * Quat::from_rotation_z(tilt));
            }
        }
    }
    pub fn draw(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        if !f.contains(&CitySeal) {
            return;
        }
        let u = c.departed.unwrap_or(0.);
        let root = DAIS + well::offset(u);
        put(self.glow, root, Quat::from_rotation_y(0.244 * t));
        if u <= 0. {
            return;
        }
        let height = well::offset(u).y;
        for (i, &stem) in self.stem.iter().enumerate() {
            let h = (height - (ROOTS - 1 - i) as f32 * 7.461).max(0.);
            if h > 0.031 {
                put(
                    stem,
                    DAIS + Y * (h - 0.266),
                    Quat::from_rotation_y(i as f32 * 0.921),
                )
            }
        }
        if u > 1.612 {
            put(
                self.crown,
                root - Y * 2.883,
                Quat::from_rotation_y(t * 0.568),
            )
        }
        for j in 0..BIRDS {
            // The lap through the roots ends in a climb through the canopy.
            let k = j as f32;
            let a = u * 0.584 + k * 2.399;
            let v = vec3(a.sin(), 0., a.cos());
            let spread = city::ease((u - 9.782) / 4.973);
            let rise = city::ease((u - 5.148 - 0.11 * k) / 4.718);
            if rise <= 0. {
                continue;
            }
            let delta = 2.161 + (k * 2.416).sin() * 3.446 + 0.314 * k;
            let wheel = DAIS + v * (12.386 + 4.213 * (k * 1.691).sin()) + Y * (height + delta);
            let exit = DAIS
                + vec3(
                    (k - 6.5) * 2.136,
                    61.889 + delta + 6.382 * spread,
                    15.674 + 10.673 * k.cos() + 12.733 * spread,
                );
            let p = (DAIS + v * 31.267 + Y * 4.581)
                .lerp(wheel, rise)
                .lerp(exit, spread);
            let face = Quat::from_rotation_y(a + FRAC_PI_2);
            let q = face.slerp(Quat::from_rotation_x(-0.121), spread)
                * Quat::from_rotation_x(-0.227 * (1. - spread));
            put(self.bird, p, q);
            let lift = (u * 6.787 + k * 1.368).sin() * 0.837;
            for s in [-1., 1.] {
                let turn = if s < 0. {
                    Quat::from_rotation_z(PI)
                } else {
                    Quat::IDENTITY
                };
                put(
                    self.wing,
                    p + q * (Y * 0.078 + X * 0.071 * s),
                    q * Quat::from_rotation_z(lift * s) * turn,
                )
            }
        }
    }
}
