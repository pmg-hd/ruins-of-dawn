//! The rook's pins release the full, inhabited octagon. Its beacon and
//! the birds rising into the sun are visible from both outer wings.
use super::*;
pub(super) const DURATION: f32 = 14.21;
const BASE: Vec3 = vec3(0., 34.96, 0.);
pub(super) struct Lantern {
    house: usize,
    spark: usize,
    key: usize,
    rays: usize,
    star: usize,
    bird: usize,
    pennant: usize,
}
fn house(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Stone, IVORY);
    g.lathe(
        Frame3::yaw(Vec3::ZERO, PI / 8.),
        &[
            (0., 0.),
            (9.81, 0.),
            (9.98, 0.68),
            (8.93, 1.26),
            (8.93, 12.27),
            (10.24, 13.56),
            (10.24, 14.13),
            (0., 14.13),
        ],
        8,
        false,
    );
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        let d = vec3(a.sin(), 0., a.cos());
        let side = Y.cross(d);
        let pivot = d * 8.27;
        let g = part(&mut m, Mat::StoneDeep, INK);
        g.bevel_box(
            Frame3::yaw(pivot + Y * 7.16, a),
            vec3(2.84, 4.61, 0.142),
            0.08,
        );
        for j in -1..=1 {
            let at = pivot + side * j as f32 * 1.715 + d * 0.211;
            let lit = if i % 2 == 0 { Mat::Ember } else { Mat::Glow };
            let g = part(&mut m, lit, IVORY);
            g.bevel_box(
                Frame3::yaw(at + Y * 6.36, a),
                vec3(0.66, 3.27, 0.083),
                0.058,
            );
            g.tube(&[at + Y * 9.69, at + Y * 10.93], 0.687, 0.041, 8);
            for y in [3.82, 6.12, 8.33, 9.78] {
                part(&mut m, Mat::Gold, IVORY).bevel_box(
                    Frame3::yaw(at + Y * y + d * 0.157, a),
                    vec3(0.765, 0.106, 0.135),
                    0.047,
                );
            }
        }
        for k in [-1., 1.] {
            let q = pivot + side * k * 3.228;
            part(&mut m, Mat::Gold, IVORY).tube(
                &[
                    q + Y * 0.562,
                    q + Y * 13.17,
                    q + Y * 15.53 + d * 1.52,
                    q + Y * 19.63 + d * 1.52,
                ],
                0.551,
                0.133,
                8,
            );
            ball(
                part(&mut m, Mat::Gold, BRASS),
                q + Y * 19.63 + d * 1.52,
                0.392,
            );
        }
        let q = d * 7.21 + Y * 14.12;
        part(&mut m, Mat::Tiles, IVORY).lathe(
            Frame3::yaw(q, a),
            &[
                (2.767, -0.389),
                (2.77, 2.293),
                (2.992, 2.69),
                (2.481, 3.692),
                (1.945, 3.936),
                (0.076, 9.701),
            ],
            10,
            false,
        );
        ring(
            part(&mut m, Mat::Gold, IVORY),
            q + Y * 2.55,
            Y,
            2.96,
            0.21,
            12,
        );
    }
    let g = part(&mut m, Mat::Tiles, STORM);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (8.461, 14.09),
            (6.218, 18.63),
            (5.732, 18.923),
            (3.11, 24.124),
            (2.74, 25.248),
            (0.349, 32.737),
        ],
        16,
        false,
    );
    for (r, h) in [
        (9.58, 1.02),
        (10.05, 13.821),
        (5.951, 18.87),
        (3.022, 24.949),
    ] {
        ring(part(&mut m, Mat::Gold, IVORY), Y * h, Y, r, 0.209, 39);
    }
    b.model(m)
}
pub(super) fn build(b: &mut Builder) -> Lantern {
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = B + vec3(5.612 * x, 0., 5.612 * z);
            tube(
                b,
                p - Y * 0.677,
                p + Y * 10.711,
                1.286,
                Mat::StoneDeep,
                IVORY,
            );
            for y in [0.75, 1.32, 7.735, 9.47] {
                tube(b, p + Y * y, p + Y * (y + 0.351), 1.519, Mat::Marble, IVORY);
            }
        }
        for d in [X * x, Z * x] {
            masonry::arch(b, B + Y * 5.53 + d * 5.61, d, 5.59, 4.65, 0.812, IVORY);
        }
    }
    let mut sole = Buf {
        tint: IVORY,
        ..Default::default()
    };
    sole.lathe(
        Frame3::at(BASE),
        &[
            (0., -1.005),
            (8.979, -1.005),
            (10.258, -0.23),
            (10.241, 0.038),
            (0., 0.038),
        ],
        24,
        false,
    );
    cast(b, Mat::StoneDeep, BASE, &sole);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Ember, IVORY);
    ball(g, Vec3::ZERO, 1.719);
    for i in 0..20 {
        let a = TAU * i as f32 / 20.;
        let d = X * a.sin() + Y * a.cos();
        g.tube(
            &[d * 1.412, d * if i % 2 == 0 { 6.03 } else { 4.327 }],
            0.416,
            0.023,
            6,
        );
    }
    ring(g, Vec3::ZERO, Z, 3.16, 0.131, 44);
    let star = b.model(m);
    let mut m = Model::new();
    for s in [-1., 1.] {
        part(&mut m, Mat::Marble, IVORY).tube(
            &[
                Vec3::ZERO,
                X * s * 0.521 + Y * 0.31,
                X * s * 1.14 + Y * 0.114,
            ],
            0.172,
            0.019,
            7,
        );
    }
    part(&mut m, Mat::Trim, INK).tube(&[Z * 0.41, -Z * 0.42], 0.161, 0.13, 7);
    let bird = b.model(m);
    let mut m = Model::new();
    board::rook(&mut m, 0.992);
    let key = b.model(m);
    let mut m = Model::new();
    let g = part(&mut m, Mat::Ember, IVORY);
    ring(g, Vec3::ZERO, Y, 0.662, 0.052, 24);
    for j in 0..8 {
        let a = TAU * j as f32 / 8.;
        let d = vec3(a.sin(), 0., a.cos());
        g.tube(&[d * 0.537, d * 1.037], 0.053, 0.014, 5);
    }
    let rays = b.model(m);
    let mut m = Model::new();
    ball(part(&mut m, Mat::Glow, IVORY), Vec3::ZERO, 0.057);
    let spark = b.model(m);
    let mut m = Model::new();
    // The pennants unfold on battens rising out of the eight turrets.
    let fabric = |u: f32, v: f32| {
        let z = (u * 12.814 + v * 0.818).sin() * u * 0.832;
        let w = 1.194 - 0.579 * u;
        vec3(
            u * (6.73 + (2. * v - 1.).abs() * 1.023),
            (2. * v - 1.) * w - u * 0.367,
            z,
        )
    };
    part(&mut m, Mat::Cloth, WINE).surface(23, 5, fabric);
    let g = part(&mut m, Mat::Gold, BRASS);
    g.tube(&[-Y * 4.86, Y * 1.522], 0.161, 0.113, 7);
    ball(g, Y * 1.554, 0.246);
    for s in [0.03, 0.97] {
        let edge: Vec<_> = (0..=20).map(|j| fabric(j as f32 / 20., s)).collect();
        g.tube(&edge, 0.061, 0.037, 6);
    }
    Lantern {
        key,
        spark,
        rays,
        bird,
        star,
        house: house(b),
        pennant: b.model(m),
    }
}
fn ease(t: f32, a: f32, b: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
impl Lantern {
    pub fn draw(&self, c: &Clock, f: &Keys, t: f32, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let v = c.depart.unwrap_or(0.);
        if f.contains(&RookCrown) {
            let at = H + vec3(-8.491, 2.313, 0.);
            let rise = ease(v, 0.137, 1.249);
            let push = ease(v, 1.276, 2.014);
            let spin = Quat::from_rotation_y(rise * PI * 1.651 + push * PI * 0.35);
            let center = at + Y * (rise * 1.039 - push * 1.341);
            put(self.key, center, spin);
            if v > 0.142 {
                put(self.rays, center + Y * 0.057, spin);
                for i in 0..7 {
                    let a = TAU * (i as f32 / 7. + v * 0.44);
                    let q = vec3(a.sin() * 0.761, (a * 2.66).cos() * 0.586, a.cos() * 0.76);
                    put(
                        self.spark,
                        at + q * rise * 1.276 + Y * (rise * 1.269 + push * 1.683),
                        Quat::from_rotation_y(a),
                    );
                }
            }
        }
        let yaw = if f.contains(&RookCrown) {
            PI * 0.25
        } else {
            0.
        } + ease(v, 1.331, 8.724) * PI * 0.75;
        let q = Quat::from_rotation_y(yaw);
        put(self.house, BASE, q);
        let u = ease(v, 5.818, 9.21);
        if v > 5.818 {
            put(
                self.star,
                BASE + Y * (25.314 + u * 13.81),
                Quat::from_rotation_y(-0.61) * Quat::from_rotation_z(v * 0.26),
            );
        }
        for i in 0..8 {
            let a = i as f32 * PI / 4.;
            let p = BASE + q * (vec3(a.sin(), 0., a.cos()) * 7.21) + Y * 23.61;
            if u > 0.02 {
                put(
                    self.pennant,
                    p + Y * (u * 3.5 - 0.32),
                    Quat::from_rotation_y(t.sin() * 0.19 + 0.522)
                        * Quat::from_rotation_z((u - 1.) * 1.362),
                );
            }
        }
        for i in 0..21 {
            let s = i as f32;
            let a = t * 0.33 + s * 2.372;
            let p = if i < 4 {
                C + vec3(a.cos() * 16.2, 24. + a.sin() * 3.71, a.sin() * 13.4)
            } else {
                BASE + vec3(
                    a.cos() * (11.71 + 16. * u + s * 0.23),
                    11.7 + 0.38 * s + u * 28.42 + a.sin() * 3.4,
                    a.sin() * (13.4 + 24. * u),
                )
            };
            put(
                self.bird,
                p,
                Quat::from_rotation_y(-a) * Quat::from_rotation_z(0.33 * (a * 6.71).sin()),
            );
        }
    }
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let look = BASE + Y * 17.83;
    let (eye, target, fov_y) = if reduced {
        (BASE + vec3(47., 36., -61.), look, 0.893)
    } else if t < 2.35 {
        (
            H + vec3(-5.131 - ease(t, 0., 2.33) * 0.761, 2.974, -2.797),
            H + vec3(
                -8.31,
                1.74 + ease(t, 0.06, 1.27) * 0.873 - ease(t, 1.42, 2.287) * 0.472,
                0.,
            ),
            0.811,
        )
    } else if t < 7.87 {
        let a = 0.176 + (t - 2.35) * 0.159;
        (
            BASE + vec3(a.sin() * 49.61, 10.03 + t * 1.888, -a.cos() * 49.61),
            look,
            0.934,
        )
    } else {
        let u = ease(t, 7.87, DURATION);
        (
            BASE + vec3(31. + 54. * u, 41.67 + 44. * u, -38. - 90. * u),
            look + Y * (10.134 - 18. * u),
            0.812,
        )
    };
    *c = Camera {
        eye,
        target,
        fov_y,
        ..Default::default()
    };
}
