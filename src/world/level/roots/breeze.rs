//! The weathervanes, kites and five stopped pipes share a district,
//! but the clues are motion, pressure and shape, in that order.
use super::*;
use controls::COLOURS;
use sculpture::{blade, oval};
use works::{Solid, solid_model};

#[derive(Default)]
pub(super) struct Air {
    sails: [Solid; 5],
    shutters: Solid,
    drafts: usize,
    fan: Solid,
    reeds: [Solid; 5],
    matched: usize,
}
fn peg(i: usize) -> Vec3 {
    K + vec3((i as f32 - 2.) * 3.06, 2.534, 7.994)
}
fn kite(b: &mut Builder, i: usize) -> Solid {
    let p = peg(i);
    let mut m = Model::new();
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    tube(b, p - Y * 2.675, p, 0.16, Mat::Wood, INK);
    tube(
        b,
        p - Y * 1.467,
        p - Y * 0.139,
        0.247,
        Mat::Cloth,
        COLOURS[i],
    );
    ring(&mut brass, p, Z, 0.261, 0.087, 12);
    cast(b, Mat::Gold, p, &brass);
    // The stick and leader share their origin at the brass eye.
    let at = Y * 6.616;
    let body = part(&mut m, Mat::Wood, BRASS);
    body.tube(
        &[Vec3::ZERO, at - Y * 0.773 - Z * 0.472, at],
        0.049,
        0.058,
        7,
    );
    body.tube(&[at - Y * 2.138, at + Y * 1.749], 0.071, 0.042, 7);
    body.tube(
        &[at - X * 1.456, at - Z * 0.173, at + X * 1.466],
        0.051,
        0.046,
        7,
    );
    let color = [
        vec3(0.098, 0.247, 0.816),
        vec3(0.989, 0.471, 0.061),
        MINT,
        COPPER,
        vec3(0.953, 0.835, 0.669),
    ][i];
    for s in [-1., 1.] {
        let tip = at + X * 1.517 * s;
        let sail = part(&mut m, Mat::Cloth, color);
        blade(sail, at - X * 0.337 * s, tip + Y * 0.079, -Z, 0.746, 0.208);
        blade(
            sail,
            at - Y * 2.132 + X * 0.234 * s,
            at + Y * 1.711,
            -Z,
            0.781,
            0.191,
        );
        let inner = part(&mut m, Mat::Cloth, LIME);
        blade(
            inner,
            at + Y * 1.267 - Z * 0.216,
            tip - Y * 0.207 - Z * 0.093,
            -Z,
            0.23,
            0.08,
        );
        let tail = part(&mut m, Mat::Cloth, if i % 2 == 0 { COPPER } else { MINT });
        let a = at + X * s * 0.312 - Y * 1.612;
        tail.tube(
            &[
                a,
                a - Y * 0.563 + X * 0.315 * s + Z * 0.139,
                a - Y * 1.219 + Z * 0.327 + X * 0.529 * s,
                a - Y * 1.639 + Z * 1.112 + X * 0.423 * s,
            ],
            0.128,
            0.04,
            7,
        );
        for j in [0.489, 0.965, 1.37] {
            let q = a + X * s * j * 0.432 + Z * j * 0.374 - Y * j;
            blade(tail, q, q + X * 0.371 * s - Y * 0.252, -Z, 0.103, 0.076)
        }
    }
    let coin = part(&mut m, Mat::Gold, INK);
    let q = at + Y * 0.203 - Z * 0.326;
    coin.tube(&[q, q + Z * 0.117], 0.532, 0.544, 14);
    let chalk = part(&mut m, Mat::Cloth, LIME);
    for j in 0..=i {
        let a = q + X * (j as f32 - i as f32 * 0.5) * 0.157 - Z * 0.024;
        chalk.tube(&[a - Y * 0.265, a + Y * 0.267], 0.049, 0.043, 7)
    }
    solid_model(b, m)
}
fn bell(p: Vec3, i: usize) -> Vec3 {
    p + vec3((i as f32 - 1.) * 3.06, 4.731, 8.26)
}
fn bells(b: &mut Builder, w: &mut Air) {
    for place in [D, HIGH] {
        let mid = bell(place, 1);
        for s in [-1., 1.] {
            let p = mid + X * s * 4.879;
            tube(b, p - Y * 4.903, p + Y * 1.921, 0.598, Mat::Marble, LIME);
            tube(b, p - Y * 4.742, p - Y * 3.673, 0.812, Mat::Trim, INK);
            tube(b, p - Y * 1.257, p + Y * 0.818, 0.703, Mat::Tiles, MINT);
        }
        girder(
            b,
            mid - X * 5.757 + Y * 1.838,
            mid + X * 5.757 + Y * 1.838,
            0.876,
            0.367,
            Mat::Wood,
            BRASS,
        );
        let chimney = mid + Z * 3.473;
        for i in 0..3 {
            let p = bell(place, i);
            let vent = chimney + X * (i as f32 - 1.) * 3.06;
            let mut pipe = Buf {
                tint: vec3(0.292, 0.422, 0.377),
                ..Default::default()
            };
            pipe.tube(
                &[
                    p + Z * 0.163,
                    vent - Z * 0.837,
                    vent + Y * 0.896,
                    vent + Y * 5.877,
                    vent + Y * 6.662 + Z * 0.848,
                    vent + Y * 6.662 + Z * 2.43,
                ],
                1.32,
                0.623,
                14,
            );
            cast(b, Mat::Trim, p, &pipe);
            let mut g = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(&mut g, p, Z, 1.312, 0.128, 22);
            ring(&mut g, p + Z * 1.774, Z, 1.183, 0.129, 16);
            ring(&mut g, vent + Y * 4.73, Y, 0.859, 0.147, 17);
            cast(b, Mat::Gold, p, &g);
            tube(b, p + Z * 0.219, p + Z * 0.104, 1.227, Mat::Cloth, INK);
            tube(
                b,
                p - Y * 1.672,
                p - Y * 1.121,
                0.314,
                Mat::Cloth,
                COLOURS[i],
            );
            lamp(
                b,
                p - Y * 0.632 - Z * 1.228,
                vec3(0.904, 0.781, 0.387),
                3.17,
            );
        }
    }
    let mut m = Model::new();
    let g = part(&mut m, Mat::Marble, vec3(0.796, 0.568, 0.224));
    for j in 0..5 {
        let v = Quat::from_rotation_z(j as f32 * TAU / 5.) * Y;
        blade(
            g,
            Vec3::ZERO,
            v * 1.203 + Z.cross(v) * 0.243,
            -Z,
            0.302,
            0.221,
        );
    }
    oval(
        part(&mut m, Mat::Trim, INK),
        -Z * 0.176,
        Vec3::splat(0.317),
        Quat::IDENTITY,
        10,
    );
    w.shutters = solid_model(b, m);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Glow, MINT);
    for s in [-1., 1.] {
        let a = X * 0.562 * s;
        g.tube(
            &[a + Y * 0.614, a + X * s * 0.186 - Y * 0.083, a - Y * 0.743],
            0.076,
            0.049,
            7,
        );
    }
    w.drafts = b.model(m);
}

fn rotor() -> Vec3 {
    FAN + vec3(0., 6.81, 7.82)
}
fn turbine(b: &mut Builder, w: &mut Air) {
    let p = rotor();
    let mut wheel = Model::new();
    let mut cage = Buf {
        tint: vec3(0.729, 0.542, 0.247),
        ..Default::default()
    };
    for z in [-0.991, 0.65] {
        ring(&mut cage, p + Z * z, Z, 5.407, 0.296, 36);
        ring(&mut cage, p + Z * z, Z, 5.937, 0.16, 36);
    }
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let d = vec3(a.sin(), a.cos(), 0.);
        let q = p + d * 5.674;
        cage.tube(&[q + Z * 0.692, q - Z * 1.179], 0.254, 0.197, 7);
    }
    cast(b, Mat::Gold, p, &cage);
    let mut piping = Buf {
        tint: INK,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let start = p + X * s * 5.783 + Z * 0.267;
        let base = start.with_y(FAN.y - 0.364);
        tube(b, base, start, 0.585, Mat::Stone, LIME);
        tube(b, base, base + Y * 1.178, 0.971, Mat::Trim, MOSS);
        let a = p + Z * 1.295 + X * s * 4.173;
        piping.tube(
            &[
                a - Y * 6.821,
                a + Y * 2.548,
                a + Y * 3.718 - X * 1.123 * s,
                a + Y * 3.718 - X * 4.192 * s,
            ],
            0.752,
            0.458,
            12,
        );
        lamp(
            b,
            start - X * s * 2.427 - Z * 2.281,
            vec3(1.741, 1.563, 0.978),
            7.367,
        );
    }
    cast(b, Mat::Trim, p, &piping);
    let mut blade_frame = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for i in 0..7 {
        let a = i as f32 * TAU / 7.;
        let d = vec3(a.sin(), a.cos(), 0.);
        let side = Z.cross(d);
        let g = part(
            &mut wheel,
            Mat::Cloth,
            if i == 0 {
                BRASS
            } else {
                vec3(0.091, 0.434, 0.461)
            },
        );
        blade(
            g,
            d * 0.692 - side * 0.485,
            d * 4.816 + side * 1.312,
            -Z,
            1.073,
            0.496,
        );
        blade_frame.tube(
            &[
                d * 0.72 - side * 0.448 - Z * 0.199,
                d * 3.624 - Z * 0.477 + side * 0.709,
                d * 4.879 + side * 1.27,
            ],
            0.146,
            0.081,
            8,
        );
    }
    ring(&mut blade_frame, Vec3::ZERO, Z, 1.32, 0.123, 19);
    oval(
        &mut blade_frame,
        -Z * 0.521,
        vec3(1.211, 1.211, 0.813),
        Quat::IDENTITY,
        17,
    );
    blade_frame.tube(&[Vec3::ZERO, Z * 1.37], 0.972, 0.908, 16);
    let stem = part(&mut wheel, Mat::Gold, BRASS);
    stem.append(&blade_frame, Mat4::IDENTITY);
    w.fan = solid_model(b, wheel)
}
const SPACE: f32 = 3.06;
fn seat(i: usize) -> Vec3 {
    N + vec3((i as f32 - 2.) * SPACE, 1.841, 10.437)
}
fn length(i: usize) -> f32 {
    2.974 + i as f32 * 1.437
}
fn organ(b: &mut Builder, w: &mut Air) {
    let q = seat(2);
    let mut white = Buf {
        tint: LIME,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut jade = Buf {
        tint: vec3(0.134, 0.481, 0.417),
        ..Default::default()
    };
    // There is a carved profile for each pipe on the dark wall behind.
    // Identify them by size or by counting the bands and tooth marks.
    solid(
        b,
        Mat::StoneDeep,
        q + vec3(0., 4.529, 2.192),
        vec3(8.072, 6.553, 0.543),
        INK,
    );
    solid(b, Mat::Wood, q - Y * 1.169, vec3(8.088, 0.842, 1.559), MOSS);
    for s in [-1., 1.] {
        let p = q + X * s * 8.119;
        tube(b, p - Y * 1.996, p + Y * 10.947, 0.595, Mat::Stone, BRASS);
        tube(b, p + Y * 10.317, p + Y * 11.389, 0.918, Mat::Trim, BRASS);
        oval(
            &mut white,
            p + Y * 11.379,
            vec3(1.174, 1.517, 1.138),
            Quat::IDENTITY,
            14,
        );
        for j in 0..3 {
            let root = p + X * s * (0.928 + j as f32 * 0.813) + Z * 1.321;
            let a = root + Y * (9.11 - j as f32 * 2.641);
            jade.tube(&[root - Y * 1.978, a], 0.56, 0.369, 11);
            ring(&mut gold, a, Y, 0.435, 0.091, 13);
        }
    }
    for (i, k) in puzzle::REEDS.into_iter().enumerate() {
        let p = seat(i);
        let h = length(k);
        let a = p + Z * 1.372;
        gold.tube(
            &[
                a - X * 1.113,
                a - X * 1.113 + Y * (h - 0.633),
                a - X * 1.386 + Y * (h + 0.076),
                a + X * 1.386 + Y * (h + 0.076),
                a + X * 1.113 + Y * (h - 0.633),
                a + X * 1.113,
            ],
            0.113,
            0.107,
            8,
        );
        tube(b, p - Y * 0.417, p - Y * 0.187, 0.681, Mat::Gold, BRASS);
        let face = p - Y * 1.117 - Z * 1.702;
        tube(b, face + Z * 0.241, face, 0.62, Mat::Cloth, COLOURS[k]);
        ring(&mut gold, face, Z, 0.671, 0.079, 13);
        for j in 0..=k {
            let a = face + X * (j as f32 - k as f32 * 0.5) * 0.181 - Z * 0.041;
            white.tube(&[a - Y * 0.302, a + Y * 0.303], 0.061, 0.054, 7)
        }
        if i % 2 == 0 {
            lamp(
                b,
                p + Y * 6.171 - Z * 1.78,
                vec3(1.746, 1.627, 0.786),
                6.788,
            )
        }
    }
    cast(b, Mat::Gold, q, &gold);
    cast(b, Mat::Trim, q, &jade);
    cast(b, Mat::Marble, q, &white);
    for (i, reed) in w.reeds.iter_mut().enumerate() {
        let h = length(i);
        let mut m = Model::new();
        let g = part(&mut m, Mat::Trim, vec3(0.856, 0.689, 0.351));
        g.lathe(
            Frame3::at(Vec3::ZERO),
            &[
                (0., -0.114),
                (0.449, -0.123),
                (0.724, 0.747),
                (0.766, h - 0.846),
                (1.043, h),
                (0.932, h - 0.041),
                (0.611, h - 0.807),
                (0., h - 0.927),
            ],
            18,
            true,
        );
        let rim = part(&mut m, Mat::Gold, LIME);
        ring(rim, Y * h, Y, 1.008, 0.067, 17);
        ring(rim, Y * 0.619, Y, 0.709, 0.083, 15);
        for j in 0..=i {
            ring(rim, Y * (h - 0.781 - j as f32 * 0.237), Y, 0.778, 0.083, 16)
        }
        box_at(
            &mut m,
            Mat::Cloth,
            -Z * 0.764 + Y * 1.264,
            vec3(0.421, 0.246, 0.079),
            INK,
        );
        let enamel = part(&mut m, Mat::Cloth, COLOURS[i]);
        ring(enamel, Y * (h - 0.184), Y, 0.931, 0.167, 18);
        ring(enamel, Y * 1.804, Y, 0.787, 0.14, 18);
        *reed = solid_model(b, m)
    }
    let mut v = Model::new();
    ring(
        part(&mut v, Mat::Glow, MINT),
        Vec3::ZERO,
        Z,
        0.724,
        0.093,
        16,
    );
    w.matched = b.model(v)
}
pub(super) fn build(b: &mut Builder, w: &mut Air) {
    for i in 0..5 {
        w.sails[i] = kite(b, i)
    }
    bells(b, w);
    turbine(b, w);
    organ(b, w);
}

// Neighbours change places on an oval rail. At half travel one pipe
// has moved out in front, so the two pieces cannot pass through each other.
fn pipe_at(c: &City, j: usize) -> Vec3 {
    let p = seat(j);
    if let Some((WindPath, i, t)) = c.start
        && (j == i || j == i + 1)
        && t < 0.681
    {
        let v = city::ease(t / 0.681) * PI;
        let sign = if j == i { 1. } else { -1. };
        return p + X * (1. + v.cos()) * sign * SPACE * 0.5 - Z * (1.327 + 1.27 * sign) * v.sin()
            + Y * (0.321 * v.sin());
    }
    p
}
impl Air {
    pub fn physical(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        for (i, &sail) in self.sails.iter().enumerate() {
            let tied = match i {
                1 | 3 => !f.contains(&puzzle::SLACK[(i - 1) / 2]) && !f.contains(&Duct),
                _ => false,
            };
            let lift = if tied {
                0.
            } else if let Some((Duct, j, u)) = c.start
                && i == j
            {
                city::ease(u / 1.381)
            } else {
                1.
            };
            let v = t * (1.431 + i as f32 * 0.088) + i as f32 * 2.741;
            let pitch = 1.158 + (0.296 + 0.117 * v.cos() - 1.158) * lift;
            let rot = Quat::from_rotation_z(0.161 * v.sin() * lift)
                * Quat::from_rotation_x(pitch)
                * Quat::from_rotation_y(0.241 * lift * (v * 1.38).sin());
            put(sail, peg(i), rot)
        }
        for (place, n, key) in [(D, 2, Inlet), (HIGH, 0, Outlet)] {
            for i in 0..3 {
                let a = if n == i || f.contains(&key) {
                    t * 4.619
                } else {
                    0.382
                };
                put(self.shutters, bell(place, i), Quat::from_rotation_z(a))
            }
        }
        let a = if f.contains(&Fan) {
            1.147
        } else if f.contains(&Outlet) {
            0.347
        } else {
            0.
        };
        put(self.fan, rotor(), Quat::from_rotation_z(a * t));
        for (j, i) in puzzle::pipes(f).into_iter().enumerate() {
            put(self.reeds[i], pipe_at(c, j), Quat::IDENTITY);
        }
    }
    pub fn draw(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (p, n, key) in [(D, 2, Inlet), (HIGH, 0, Outlet)] {
            for i in 0..3 {
                if i != n && !f.contains(&key) {
                    continue;
                }
                let u = (t * 1.271 + i as f32 * 0.577).fract();
                let q = bell(p, i) - Z * (0.496 + u * 1.972);
                put(self.drafts, q, Quat::from_rotation_z(u * 1.617))
            }
        }
        for (i, k) in puzzle::pipes(f).into_iter().enumerate() {
            if puzzle::REEDS[i] == k && pipe_at(c, i).distance(seat(i)) < 0.101 {
                put(
                    self.matched,
                    seat(i) - Y * 1.117 - Z * 1.773,
                    Quat::IDENTITY,
                );
            }
        }
    }
}
