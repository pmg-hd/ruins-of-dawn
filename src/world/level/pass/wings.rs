//! The strike breaks the ice around a great crane. The body, two
//! shoulders and two folding fans are distinct articulated models.
//! The camera stays on the pass. Kaia never leaves the bell platform.
use super::*;
use craftwork::{beam, circle, gold, rod};
use terrain::{hash, smooth};
pub(super) const DURATION: f32 = 13.76;
const CAST: Vec3 = vec3(66., 68.35, 241.73);
const EGG: Vec3 = vec3(66., 68., 275.);
const WHITE: Vec3 = vec3(1., 0.98, 0.91);
const INK: Vec3 = vec3(0.19, 0.24, 0.44);

pub(super) struct Spirit {
    body: usize,
    wing: [[usize; 2]; 2],
    shard: usize,
    hammer: usize,
    vane: usize,
}
fn plume(g: &mut Buf, root: Vec3, tip: Vec3, w: f32, c: Vec3) {
    let axis = tip - root;
    let cross = axis.cross(Y).normalize_or(Z);
    let at = |u: f32, v: f32| {
        let x = u * 2. - 1.;
        let swell = (PI * (0.024 + v * 0.962)).sin().powf(0.62);
        root + axis * v
            + cross * (w * swell * x)
            + Y * ((0.16 - 0.28 * x.abs()) * swell + 0.71 * v * v)
    };
    g.tint = c;
    g.surface(4, 9, at);
    g.surface(4, 9, |u, v| at(1. - u, v) - Y * (0.12 * (1. - v)));
    g.tint = Vec3::ONE;
}
fn plume_fan(k: f32, outer: bool) -> Model {
    let mut m = Model::new();
    let axis = X * k;
    let length = if outer { 6.37 } else { 6.81 };
    let root = buf(&mut m, Mat::Cloth);
    root.tint = WHITE;
    root.tube(
        &[Vec3::ZERO, axis * 2.51 + Y * 0.48, axis * length],
        if outer { 0.67 } else { 1.01 },
        if outer { 0.17 } else { 0.67 },
        11,
    );
    for i in 0..11 {
        let f = i as f32 / 10.;
        let start = axis * (length * (0.05 + f * 0.815)) + Y * (0.26 - (f - 0.5).abs() * 0.46);
        let tint = if outer {
            INK.lerp(TEAL, 0.47 * f)
        } else {
            vec3(0.78, 0.85, 0.95)
        };
        let tip = start
            + axis
                * if outer {
                    1.96 + f * 3.61
                } else {
                    0.66 + 0.73 * f
                }
            + Z * if outer {
                7.16 - 3.66 * f
            } else {
                5.31 + 1.37 * f
            };
        plume(root, start, tip, if outer { 0.72 } else { 0.56 }, tint);
        plume(
            root,
            start + Y * 0.28,
            start.lerp(tip, 0.63) + Y * 0.16,
            0.541,
            WHITE,
        );
    }
    let edge = buf(&mut m, Mat::Trim);
    edge.tube(
        &[
            -Z * 0.74,
            axis * length * 0.53 + Y * 0.34 - Z * 0.38,
            axis * length - Z * 0.044,
        ],
        0.14,
        0.038,
        7,
    );
    m
}
fn bird() -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    g.tint = WHITE;
    g.tube(&[-Z * 2.21, Vec3::ZERO, Z * 2.31, Z * 4.44], 1.57, 0.47, 16);
    g.tube(
        &[
            -Z * 1.19,
            -Z * 3.14 + Y * 0.69,
            -Z * 5.48 + Y * 2.3,
            -Z * 6.95 + Y * 2.62,
        ],
        1.13,
        0.48,
        12,
    );
    let head = vec3(0., 2.63, -7.31);
    g.tube(&[head + Z * 0.82, head, head - Z * 0.78], 0.86, 0.69, 13);
    g.tint = RED;
    g.tube(
        &[head + Z * 0.54 + Y * 0.54, head - Z * 0.41 + Y * 0.64],
        0.52,
        0.34,
        10,
    );
    g.tint = INK;
    g.tube(
        &[head - Z * 0.61, head - Z * 3.62 - Y * 0.54],
        0.41,
        0.032,
        7,
    );
    for sign in [-1., 1.] {
        let eye = head + X * 0.692 * sign - Z * 0.19;
        g.tube(
            &[eye - Z * 0.36, eye, eye + Z * 1.61 - Y * 0.31],
            0.226,
            0.029,
            7,
        );
        let start = Z * 3.26 + X * sign * 0.39;
        g.tube(
            &[start, start + Z * 3.13 + Y * 0.31, start + Z * 5.74],
            0.159,
            0.071,
            7,
        );
        for i in 0..5 {
            let f = i as f32 / 4.;
            plume(
                g,
                start + Y * f * 0.39,
                vec3(sign * (0.59 + f * 2.21), f * 0.49, 11.87 - 4.52 * f),
                0.47,
                if i == 0 { TEAL } else { WHITE },
            );
        }
    }
    for s in [-1., 1.] {
        let p = head + X * 0.762 * s - Z * 0.31;
        buf(&mut m, Mat::Ember).tube(&[p, p + X * s * 0.14], 0.151, 0.143, 9);
        let stripe = buf(&mut m, Mat::Trim);
        stripe.tube(
            &[
                head + X * s * 0.42 + Z * 0.71,
                head + X * s * 1.17 + Z * 1.43 + Y * 0.55,
                head + X * s * 1.69 + Z * 3.41 + Y * 1.38,
            ],
            0.19,
            0.018,
            8,
        );
    }
    circle(
        buf(&mut m, Mat::Gold),
        vec3(0., 0.51, -2.93),
        vec3(0., 0.4, -1.).normalize(),
        1.08,
        0.134,
        24,
    );
    m
}
fn flight(t: f32) -> (Vec3, Quat) {
    let h = smooth(2.79, 9.91, t);
    let turn = smooth(6.08, 13.78, t);
    let p = EGG
        + vec3(
            -39. * turn,
            11.71 + 25.4 * h + 1.27 * (t * 2.31).sin(),
            -12.42 * h - 36.58 * turn,
        );
    let heading =
        Quat::from_rotation_y(0.23 + 0.78 * turn) * Quat::from_rotation_z(0.052 + 0.28 * turn);
    (p, heading)
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let (p, _) = flight(t);
    let k = smooth(1.7, 5.64, t);
    let drift = smooth(6.41, 13.81, t);
    let rest = if reduced {
        vec3(11.74, 10.21, -15.12)
    } else {
        vec3(4.61, 2.46, -6.31)
    };
    c.eye = H
        + rest.lerp(vec3(18.52, 30., -3.17), if reduced { 0. } else { k })
        + vec3(2., 6., -4.78) * drift;
    c.target = (CAST - Y * 1.72).lerp(p, k);
    c.fov_y = if reduced { 1.01 } else { 1.17 - 0.08 * k };
}
// Stamped feathers follow the revolved bronze instead of lying on
// a flat card. Their pale tips catch the light before the mallet moves.
fn chasing(b: &mut Builder) {
    let r = |y: f32| {
        if y < -1.32 {
            2.46 + 0.41 * (-y - 1.32)
        } else {
            2.46 - (y + 1.32) * 0.164
        }
    };
    let at = |u: f32, y: f32, d: f32| CAST + yaw_dir(TAU * u) * (r(y) + d) + Y * y;
    let g = b.buf(Mat::Tiles, CAST);
    g.tint = TEAL;
    g.surface(48, 14, |u, v| at(u, v * 3.81 - 2.27, 0.));
    g.tint = Vec3::ONE;
    for y in [-2.29, -2.01, 1.34, 1.62] {
        circle(
            b.buf(Mat::Trim, CAST),
            CAST + Y * y,
            Y,
            r(y) + 0.011,
            0.089,
            48,
        );
    }
    for j in 0..16 {
        let centre = (j as f32 + 0.5) / 16.;
        let shell = |u: f32, v: f32| {
            let y = 0.91 - v * 2.61;
            let w = 0.026 * (v * PI).sin().abs().powf(0.67);
            at(centre + w * (u * 2. - 1.), y, 0.061 + 0.07 * (PI * u).sin())
        };
        let g = b.buf(Mat::Trim, CAST);
        g.tint = if j % 2 == 0 {
            vec3(0.96, 0.63, 0.31)
        } else {
            WHITE
        };
        g.surface(5, 12, shell);
        g.tint = Vec3::ONE;
        let spine: Vec<_> = (0..14)
            .map(|k| at(centre, 1.24 - k as f32 * 0.23, 0.161))
            .collect();
        b.buf(Mat::Gold, CAST).tube(&spine, 0.048, 0.081, 7);
        for s in [-1., 1.] {
            for n in 0..3 {
                let y = n as f32 * 0.46 - 1.24;
                rod(
                    b,
                    at(centre, y, 0.166),
                    at(centre + 0.016 * s, y + 0.39, 0.093),
                    0.047,
                    Mat::Wood,
                    RED,
                );
            }
        }
        let eye = at(centre, 0.72, 0.163);
        let out = yaw_dir(TAU * centre);
        b.buf(Mat::Ember, CAST)
            .tube(&[eye, eye + out * 0.13], 0.142, 0.009, 8);
    }
    for j in 0..24 {
        let d = yaw_dir(j as f32 * TAU / 24.);
        let q = CAST + d * 3.31 - Y * 3.19;
        gold(b, q - d * 0.069, q + d * 0.183, 0.111);
    }
}
pub(super) fn build(b: &mut Builder) -> Spirit {
    chasing(b);
    chimes::bronze(b.buf(Mat::Gold, CAST), CAST, 2.87);
    for s in [-1., 1.] {
        let post = CAST + X * 5.52 * s;
        beam(b, post - Y * 10., post + Y * 5., 0.93, RED);
        let base = post + Y * 3.72;
        beam(b, base - Y * 4., base - X * 2.88 * s, 0.55, TEAL);
        for h in [-6.5, -5.94, 3.62, 4.54] {
            let c = post + Y * h;
            gold(b, c - Y * 0.18, c + Y * 0.18, 1.05);
        }
        circle(
            b.buf(Mat::Trim, CAST),
            CAST + Y * (-2.47 + 0.28 * s),
            Y,
            2.81 - 0.42 * s,
            0.111,
            27,
        );
        craftwork::lantern(b, post + X * 1.43 * s + Y * 1.47, 1.12, true);
        rod(
            b,
            base + X * 1.43 * s,
            post + X * 1.43 * s + Y * 2.,
            0.093,
            Mat::Wood,
            CEDAR,
        );
    }
    beam(
        b,
        CAST + Y * 4. - X * 8.12,
        CAST + Y * 4. + X * 8.12,
        0.64,
        CEDAR,
    );
    craftwork::roof(b, CAST + Y * 5.1, 9.04, 5.82, 3.46, BLUE);
    let body = b.model(bird());
    let wing = [-1., 1.].map(|s| [false, true].map(|outer| b.model(plume_fan(s, outer))));
    let mut ice = Model::new();
    buf(&mut ice, Mat::Marble).lathe(
        Frame3::at(Vec3::ZERO),
        &[(1.8, -3.), (2.54, 6.), (1.47, 17.43), (0., 23.9)],
        6,
        false,
    );
    let shard = b.model(ice);
    let mut m = Model::new();
    buf(&mut m, Mat::Wood).tube(&[Y * 0.5, -Y * 4.29], 0.24, 0.31, 10);
    buf(&mut m, Mat::Trim).tube(&[-Y * 3.77, -Y * 4.91], 0.69, 0.71, 12);
    let hammer = b.model(m);
    let mut vane = Model::new();
    for i in -4..=4 {
        let a = vec3(i as f32 * 0.14, 0., 0.);
        buf(&mut vane, Mat::Marble).tube(
            &[
                a,
                a + Y * 1.71,
                a + Y * (2.8 + hash(i, 8, 99) * 2.36) + X * 0.39,
            ],
            0.51,
            0.021,
            6,
        );
    }
    let vane = b.model(vane);
    Spirit {
        body,
        wing,
        shard,
        hammer,
        vane,
    }
}
impl Spirit {
    pub(super) fn draw(&self, c: &Choir, _time: f32, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let t = c.strike.unwrap_or(if c.awake { DURATION } else { 0. });
        let swing = if t > 0. {
            (t * 4.09).sin() * 0.79 * (-t * 0.41).exp()
        } else {
            0.
        };
        put(self.hammer, CAST + Y * 1.01, Quat::from_rotation_z(swing));
        // The frozen plates attached to the choir break off as the engine thaws.
        for i in 0..16 {
            let fracture = smooth(i as f32 * 0.014, 0.76 + i as f32 * 0.014, c.thaw);
            let angle = i as f32 * TAU / 16.;
            let p =
                wheel::HUB + Quat::from_rotation_z(angle) * Y * (wheel::RADIUS - 0.86) - Z * 1.4;
            if fracture < 1. {
                put(
                    self.vane,
                    p - Y * 24. * fracture * fracture,
                    Quat::from_rotation_z(angle + fracture * 1.71),
                );
            }
        }
        for i in 0..19 {
            let a = i as f32 * TAU / 19.;
            let q = EGG + yaw_dir(a) * (13.98 + hash(i, 31, 27) * 1.19);
            let k = smooth(1.39 + 0.86 * hash(i, 1, 2), 5.01 + hash(i, 2, 28), t);
            put(
                self.shard,
                q + Y * (1.68 - 19.31 * k + hash(i, 33, 68) * 4.41),
                Quat::from_rotation_y(a) * Quat::from_rotation_x(-0.37 + 1.71 * k),
            );
        }
        if t < 2.1 || c.awake {
            return;
        }
        let (p, rot) = flight(t);
        put(self.body, p, rot);
        let f = smooth(2.1, 5.1, t);
        for (i, k) in [-1., 1.].into_iter().enumerate() {
            let shoulder = p + rot * vec3(k * 0.96, 0.4, -0.39);
            let beat = 0.33 + 0.411 * (t * 2.49).sin();
            let inner = rot * Quat::from_rotation_z(k * (beat * f + (1. - f) * 1.12));
            let wrist = shoulder + inner * X * k * 6.81;
            let outer = inner
                * Quat::from_rotation_z(k * (0.429 * (t * 2.49 - 1.16).sin() - 0.18))
                * Quat::from_rotation_y(-k * (1. - f) * 1.12);
            put(self.wing[i][0], shoulder, inner);
            put(self.wing[i][1], wrist, outer);
        }
    }
}
pub(super) fn flakes(f: &mut Frame, c: &Choir) {
    let (at, t) = if let Some(t) = c.strike {
        (EGG + Y * 11., t - 1.26)
    } else {
        (wheel::HUB, c.thaw * 4.26)
    };
    if !(0.0..4.21).contains(&t) {
        return;
    }
    for i in 0..132 {
        let a = hash(i, 7, 41) * TAU;
        let speed = 1.41 + hash(i, 1, 84) * 6.94;
        let direction = yaw_dir(a) * speed + Y * (hash(i, 4, 21) * 9.73);
        f.particles.push(Particle {
            pos: at + direction * t - Y * 3.38 * t * t,
            size: 0.14 + 0.43 * hash(i, 4, 72),
            rot: a + t * 1.71,
            color: vec4(0.67, 0.91, 1., 1. - smooth(2.1, 4.2, t)),
            sprite: Sprite::Soft,
            additive: true,
            stretch: direction * 0.03,
        });
    }
}
