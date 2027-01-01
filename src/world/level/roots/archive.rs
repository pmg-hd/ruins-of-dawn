//! The drum has two locking dogs. A third feed does not hold the brake:
//! it turns on the armillary in the adjoining survey chamber.
use super::*;
use mechanisms::{carve, glyph};
use sculpture::{blade, oval};
use works::{Solid, solid_model};

const DRUM: Vec3 = vec3(0., 57.621, 204.397);
const AXIS: Vec3 = vec3(-17., 53.281, 219.816);
const TIDE: Vec3 = vec3(0.092, 0.464, 0.827);
const FIRE: Vec3 = vec3(0.995, 0.319, 0.051);
const MARKS: [Vec3; 3] = [SKY, MOSS, COPPER];

#[derive(Default)]
pub(super) struct Archive {
    globe: Solid,
    brake: Solid,
    dog: Solid,
    light: usize,
    small: usize,
    rays: usize,
    names: [Solid; 3],
}
fn port(i: usize) -> Vec3 {
    DRUM + X * (1. - i as f32) * 3.139 - Y * 3.726 - Z * 2.126
}
fn relief(b: &mut Builder, i: usize) {
    let mid = DIALS[i] + vec3(0., 3.648, 9.916);
    let color = MARKS[i];
    let mut stone = Buf {
        tint: vec3(0.869, 0.81, 0.593),
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut glaze = Buf {
        tint: color,
        ..Default::default()
    };
    tube(b, mid + Z * 0.197, mid + Z * 0.776, 3.027, Mat::Marble, INK);
    tube(b, mid, mid + Z * 0.269, 2.481, Mat::Cloth, color);
    for s in [-1., 1.] {
        tube(
            b,
            mid + Y * s * 2.141,
            mid + Y * s * 2.947,
            0.166,
            Mat::Gold,
            BRASS,
        );
    }
    ring(&mut gold, mid, Z, 2.952, 0.238, 25);
    ring(&mut gold, mid - Z * 0.117, Z, 2.354, 0.107, 23);
    let q = mid - Y * 3.626;
    solid(
        b,
        Mat::StoneDeep,
        q + Y * 0.319,
        vec3(4.531, 0.508, 1.379),
        MOSS,
    );
    tube(b, q + Y * 0.061, q + Y * 1.725, 1.662, Mat::Stone, LIME);
    for s in [-1., 1.] {
        let side = mid + X * s * 3.287;
        let root = side - Y * 2.97;
        let end = side + Y * (1.972 + i as f32 * 0.841);
        stone.tube(&[root, side + X * s * 0.899, end], 0.749, 0.433, 10);
        match i {
            0 => {
                let u = side + Y * 1.287;
                for j in 0..3 {
                    let v = u - Y * (1.327 * j as f32);
                    let r = X * s;
                    let a = v + r * 0.468 - Z * 0.537;
                    glaze.tube(
                        &[
                            a - Y * 1.138,
                            a + r * 0.953 - Y * 0.093,
                            a + r * 1.443 + Y * 0.783,
                            a + r * 0.882 + Y * 1.376,
                            a + r * 0.223 + Y * 0.962,
                        ],
                        0.246,
                        0.074,
                        8,
                    );
                    oval(
                        &mut gold,
                        a + r * 0.123 + Y * 0.648,
                        vec3(0.164, 0.249, 0.143),
                        Quat::IDENTITY,
                        8,
                    )
                }
            }
            1 => {
                let a = root - Z * 0.597;
                let v = end - Z * 0.381;
                gold.tube(&[a, side + X * s * 1.071 - Z * 0.566, v], 0.131, 0.223, 8);
                for j in 0..5 {
                    let k = a.lerp(v, j as f32 / 5.);
                    let e = k + X * s * (1.874 + j as f32 * 0.271) + Y * (j as f32 * 0.394 + 0.174);
                    blade(&mut glaze, k, e, -Z, 0.485, 0.332);
                }
            }
            _ => {
                let a = side - Y * 1.389 - Z * 0.366;
                for j in 0..7 {
                    let d = j as f32 / 6.;
                    let tip =
                        a + X * s * (0.452 + (1. - d).sqrt() * 2.982) + Y * (2.424 + d * 4.967);
                    blade(
                        if j % 2 == 0 { &mut stone } else { &mut glaze },
                        a,
                        tip,
                        -Z,
                        0.425,
                        0.226,
                    );
                }
            }
        }
    }
    // Repeat the *order* above each scene. The glyph itself is revealed
    // by a correct response, and the order can be re-read at the archive.
    for j in 0..=i {
        let a = mid + Y * 3.242 + X * (j as f32 - i as f32 * 0.5) * 0.677;
        gold.tube(&[a - Y * 0.609, a + Y * 0.712], 0.185, 0.128, 9);
    }
    cast(b, Mat::Marble, mid, &stone);
    cast(b, Mat::Gold, mid, &gold);
    cast(b, Mat::Cloth, mid, &glaze);
    lamp(
        b,
        mid + Y * 0.841 - Z * 2.996,
        vec3(2.584, 1.748, 0.811),
        6.671,
    )
}
fn panels(b: &mut Builder, w: &mut Archive) {
    for i in 0..3 {
        relief(b, i);
        w.names[i] = talisman::die(b, i);
        let q = port(i);
        let mut seal = Buf {
            tint: MARKS[i] * 0.612,
            ..Default::default()
        };
        seal.lathe(
            Frame3 {
                at: q,
                rot: Quat::from_rotation_x(FRAC_PI_2),
            },
            &[
                (0., -0.052),
                (1.163, -0.023),
                (1.246, 0.097),
                (1.19, 0.495),
                (0., 0.589),
            ],
            19,
            false,
        );
        cast(b, Mat::Cloth, q, &seal);
        carve(b, q - Z * 0.163, -Z, i, 0.826);
        // Visible numerals on the inked margin connect the frieze to
        // the individual landings. The order never depends on route.
        for j in 0..=i {
            let a = q + X * (j as f32 - i as f32 * 0.5) * 0.412 + Y * 1.653 - Z * 0.154;
            rod(b, Mat::Gold, a - Y * 0.242, a + Y * 0.279, 0.098, LIME)
        }
    }
    let mut m = Model::new();
    ring(
        part(&mut m, Mat::Glow, MINT),
        Vec3::ZERO,
        Z,
        1.177,
        0.088,
        18,
    );
    w.light = b.model(m);
}

fn brake(b: &mut Builder, w: &mut Archive) {
    let mut ink = Buf {
        tint: INK,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let heel = DRUM + X * s * 6.867;
        let q = heel.with_y(F.y);
        solid(b, Mat::Stone, q + Y * 5.817, vec3(1.627, 6.28, 1.653), LIME);
        solid(
            b,
            Mat::StoneDeep,
            q + Y * 1.922,
            vec3(2.035, 2.238, 2.076),
            MOSS,
        );
        for (j, h) in [4.448, 5.392, 6.375, 10.851, 11.778]
            .into_iter()
            .enumerate()
        {
            solid(
                b,
                if j % 2 == 0 {
                    Mat::StoneDeep
                } else {
                    Mat::Trim
                },
                q + Y * h,
                vec3(1.968, 0.396, 2.031),
                MOSS,
            )
        }
        let a = heel - Y * 0.126 - Z * 1.353;
        let c = heel + X * s * 5.63 - Z * 0.966;
        for i in [-1., 1.] {
            let shift = Y * i * 0.662 + Z * i * 0.247;
            ink.tube(
                &[
                    a + shift,
                    c + shift,
                    c + X * s * 2.341 + Y * 1.331 + shift,
                    c + X * s * 2.349 + Y * 4.614 + shift,
                ],
                0.218,
                0.293,
                9,
            );
        }
        let m = heel + X * s * 0.222 - Z * 1.777;
        ink.tube(&[m + Z * 0.384, m - Z * 0.311], 1.486, 1.516, 16);
        ring(&mut brass, m - Z * 0.317, Z, 1.517, 0.132, 17);
        ring(&mut brass, m - Z * 0.349, Z, 0.67, 0.184, 13);
        let bead = q + Y * 3.431 - Z * 1.883;
        oval(
            &mut brass,
            bead,
            vec3(0.742, 1.262, 0.79),
            Quat::IDENTITY,
            12,
        );
        lamp(
            b,
            bead - Z * 0.718 + Y * 0.346,
            vec3(3.856, 1.964, 0.821),
            6.815,
        );
        brass.tube(
            &[
                heel + Y * 2.296,
                DRUM + Y * 5.992,
                heel - X * s * 1.237 + Y * 1.814,
            ],
            0.373,
            0.313,
            11,
        );
    }
    cast(b, Mat::Trim, DRUM, &ink);
    cast(b, Mat::Gold, DRUM, &brass);
    solid(
        b,
        Mat::Trim,
        DRUM - Y * 3.78 - Z * 0.438,
        vec3(5.571, 1.986, 1.278),
        INK,
    );
    solid(
        b,
        Mat::Stone,
        DRUM + Z * 0.886,
        vec3(5.396, 3.459, 1.007),
        MOSS,
    );
    let mut m = Model::new();
    let g = part(&mut m, Mat::Trim, vec3(0.146, 0.411, 0.344));
    g.tube(&[Z * 0.374, -Z * 1.543], 3.127, 3.077, 23);
    let g = part(&mut m, Mat::Gold, BRASS);
    for (j, r) in [0.533, 1.331, 2.18, 2.981].into_iter().enumerate() {
        ring(g, -Z * 1.651, Z, r, 0.127 + j as f32 * 0.015, 26)
    }
    for k in 0..16 {
        let a = TAU * k as f32 / 16.;
        let d = vec3(a.sin(), a.cos(), 0.);
        let v = Quat::from_rotation_z(-a);
        g.bevel_box(
            Frame3 {
                at: d * 3.143 - Z * 0.874,
                rot: v,
            },
            vec3(0.264, 0.348, 0.619),
            0.062,
        );
        blade(
            g,
            d * 0.681 - Z * 1.705,
            d * 2.977 - Z * 1.664 + Z.cross(d) * 0.326,
            -Z,
            0.292,
            0.213,
        );
    }
    oval(g, -Z * 1.619, vec3(0.734, 0.742, 0.691), Quat::IDENTITY, 13);
    w.brake = solid_model(b, m);
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Trim,
        Vec3::ZERO,
        vec3(2.477, 0.457, 0.483),
        MOSS,
    );
    box_at(
        &mut m,
        Mat::Gold,
        -Z * 0.49,
        vec3(2.43, 0.171, 0.111),
        BRASS,
    );
    box_at(
        &mut m,
        Mat::Gold,
        -X * 2.298,
        vec3(0.227, 0.712, 0.621),
        LIME,
    );
    w.dog = solid_model(b, m)
}

fn star(g: &mut Buf, p: Vec3, n: Vec3, r: f32) {
    let x = if n.y.abs() > 0.9 { X } else { Y.cross(n) };
    let y = n.cross(x);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let tip = p + (x * a.cos() + y * a.sin()) * r * if i % 2 == 0 { 1. } else { 0.72 };
        blade(g, p, tip, n, r * 0.161, r * 0.133)
    }
}
fn armillary(b: &mut Builder, w: &mut Archive) {
    let p = AXIS;
    tube(
        b,
        p.with_y(-31.108),
        p - Y * 5.357,
        3.588,
        Mat::StoneDeep,
        SHADE,
    );
    let mut base = Buf {
        tint: vec3(0.383, 0.614, 0.497),
        ..Default::default()
    };
    base.lathe(
        Frame3::at(p),
        &[
            (0., -5.691),
            (3.487, -5.653),
            (3.176, -4.471),
            (2.797, -4.351),
            (2.681, -3.437),
            (2.924, -3.372),
            (2.78, -3.113),
            (1.674, -3.221),
            (0., -3.18),
        ],
        24,
        true,
    );
    cast(b, Mat::Trim, p, &base);
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut gold, p - Y * 4.382, Y, 2.877, 0.118, 24);
    for s in [-1., 1.] {
        let v = X * s;
        let a = p + v * 3.867;
        let q = a - Y * 4.241 - v * 1.318;
        gold.tube(&[q, a - Y * 1.208, a, p + v * 3.057], 0.281, 0.186, 11);
        tube(b, a - v * 0.963, a + v * 0.563, 0.529, Mat::Gold, BRASS);
        ring(&mut gold, p + Y * s * 3.183, Y, 0.968, 0.097, 17);
        lamp(
            b,
            p + v * 3.641 - Z * 1.331 + Y * 1.378,
            vec3(1.913, 1.423, 0.618),
            5.841,
        );
    }
    ring(&mut gold, p, Z, 3.918, 0.194, 32);
    // A crown at the zenith and the blue hollow in front echo the
    // star and the wave on the moving sphere. Both are visible at once.
    let mut amber = Buf {
        tint: FIRE,
        ..Default::default()
    };
    let mut blue = Buf {
        tint: TIDE,
        ..Default::default()
    };
    let zenith = p + Y * 3.86;
    let prow = p - Z * 3.891;
    ring(&mut amber, zenith, Y, 1.267, 0.183, 21);
    for s in [-1., 1.] {
        let d = X * s;
        blade(
            &mut amber,
            zenith + d * 0.962,
            zenith + d * 1.526 + Y * 1.284,
            -Z,
            0.213,
            0.134,
        );
        let u = prow + d * 1.112;
        blue.tube(
            &[u, p + d * 2.78 - Z * 3.111, p + d * 3.921 - Z * 0.148],
            0.196,
            0.143,
            11,
        );
        for j in [0., 1.] {
            let q = prow - Y * 0.253 + d * (1.128 + j * 0.628);
            blade(
                &mut blue,
                q,
                q + d * 0.361 + Y * (0.838 + j * 0.45),
                -Z,
                0.244,
                0.186,
            );
        }
    }
    ring(&mut blue, prow, Z, 1.217, 0.176, 23);
    star(&mut amber, zenith + Y * 0.566 - Z * 0.439, -Z, 0.964);
    glyph(&mut blue, prow - Y * 1.489, -Z, 0, 0.874);
    cast(b, Mat::Gold, p, &gold);
    cast(b, Mat::Cloth, p, &blue);
    cast(b, Mat::Cloth, p, &amber);

    let mut m = Model::new();
    let g = part(&mut m, Mat::Trim, vec3(0.39, 0.646, 0.472));
    oval(g, Vec3::ZERO, Vec3::splat(1.189), Quat::IDENTITY, 16);
    for axis in [X, Y, Z] {
        ring(g, Vec3::ZERO, axis, 2.821, 0.137, 25);
        for s in [-1., 1.] {
            g.tube(&[axis * s, axis * s * 2.79], 0.091, 0.204, 9);
            ring(g, axis * s * 2.707, axis, 0.337, 0.104, 10);
        }
    }
    let g = part(&mut m, Mat::Gold, BRASS);
    for i in 0..4 {
        let d = Quat::from_rotation_y((i as f32 + 0.5) * PI / 4.) * X;
        ring(g, Vec3::ZERO, d, 2.623, 0.059, 22)
    }
    for i in [-1., 1.] {
        ring(g, Y * i * 1.447, Y, 2.346, 0.091, 23)
    }
    for (n, dye) in [(Y, FIRE), (-Z, TIDE)] {
        let face = n * 2.867;
        let g = part(&mut m, Mat::Cloth, dye);
        g.strut(&[face - n * 0.32, face], 0.834, 0.85, 17);
        if n == Y {
            for i in 0..8 {
                let v = Quat::from_rotation_y(i as f32 * TAU / 8.) * X;
                blade(
                    g,
                    face + v * 0.532,
                    face + v * 1.211 - Y * 0.34,
                    Y,
                    0.229,
                    0.128,
                );
            }
        }
        let ink = part(&mut m, Mat::Marble, LIME);
        if n == Y {
            star(ink, face + Y * 0.065, Y, 0.827)
        } else {
            glyph(ink, face - Z * 0.052, -Z, 0, 0.808)
        }
    }
    w.globe = solid_model(b, m);
    let mut m = Model::new();
    ring(
        part(&mut m, Mat::Glow, MINT),
        Vec3::ZERO,
        Z,
        1.193,
        0.063,
        18,
    );
    w.small = b.model(m);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Glow, LIME);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let v = vec3(a.sin(), a.cos(), 0.);
        g.tube(&[v * 3.896, v * 4.427], 0.104, 0.079, 8)
    }
    w.rays = b.model(m)
}

pub(super) fn build(b: &mut Builder, w: &mut Archive) {
    panels(b, w);
    brake(b, w);
    armillary(b, w)
}
fn globe(c: &City, f: &Keys) -> Quat {
    let r = puzzle::GlobePose::read(f).rotation();
    if let Some((Globe, i, t)) = c.start {
        return Quat::from_axis_angle([X, Y][i], (city::ease(t / 0.697) - 1.) * FRAC_PI_2) * r;
    }
    r
}
impl Archive {
    pub fn physical(&self, c: &City, _t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        let turns = if !f.contains(&Brake) {
            0.
        } else if let Some((Brake, _, u)) = c.start {
            city::ease(u / 1.612)
        } else {
            1.
        };
        put(
            self.brake,
            DRUM + Y * 1.724,
            Quat::from_rotation_z(PI * turns),
        );
        let n = c.hands.iter().copied().map(city::ease).sum::<f32>();
        for i in 0..2 {
            let v = if i == 0 { 1. } else { -1. };
            let d = (n - i as f32).clamp(0., 1.);
            let p = DRUM + X * v * (5.76 + 1.967 * d) + Y * 1.724 - Z * 1.126;
            put(self.dog, p, Quat::from_rotation_y(PI * i as f32))
        }
        for i in 0..3 {
            let (p, q) = talisman::turn(c, f, i);
            put(self.names[i], p, q)
        }
        put(self.globe, AXIS, globe(c, f))
    }
    pub fn draw(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for i in 0..3 {
            if f.contains(&puzzle::HANDS[i]) {
                put(self.light, port(i) - Z * 0.091, Quat::IDENTITY)
            }
        }
        if f.contains(&AllWards) {
            let r = globe(c, f);
            put(
                self.rays,
                AXIS - Z * 0.191,
                Quat::from_rotation_z(t * 0.317),
            );
            for n in [Y, -Z] {
                if n.dot(r * n) > 0.999 {
                    put(self.small, AXIS + n * 4.056, Quat::from_rotation_arc(Z, n))
                }
            }
        }
    }
}
