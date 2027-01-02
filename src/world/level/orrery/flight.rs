//! The projected bird is the pattern for a folding sailplane. The pilot
//! and the craft share one transform, just like the ship at Marenza.
use super::*;

const LAUNCH: Vec3 = vec3(139.25, 66., 52.);
const TIME: f32 = 10.5;
const BLUE: Vec3 = vec3(0.09, 0.38, 0.56);
const SAND: Vec3 = vec3(1., 0.83, 0.48);

pub(super) struct Glider {
    keel: usize,
    wings: [usize; 2],
    tips: [usize; 2],
    relic: usize,
}

/// Where the relic belongs on board, from the middle of the keel.
const CRADLE: Vec3 = vec3(1.98, 1.98, 0.);

fn spar(m: &mut Model, a: Vec3, c: Vec3, r: f32) {
    buf(m, Mat::Gold).tube(&[a, c], r, r * 0.65, 8);
}

fn feather(m: &mut Model, root: Vec3, end: Vec3, wide: f32, indigo: bool) {
    let d = (end - root).normalize();
    let w = Y.cross(d).normalize() * wide;
    let shoulder = root.lerp(end, 0.36);
    let g = buf(m, Mat::Cloth);
    g.tint = if indigo { BLUE } else { SAND };
    for sign in [-1., 1.] {
        let ridge = shoulder + Y * 0.14;
        let q = shoulder + w * sign;
        let n = (q - root).cross(end - ridge).normalize_or(Y);
        g.quad(
            [root, q, end, ridge],
            n * n.y.signum(),
            [[0.; 2]; 4],
            [0.54, 0.92, 0.98, 1.],
        );
    }
    spar(m, root, shoulder + Y * 0.145, 0.042);
    spar(m, shoulder + Y * 0.145, end, 0.029);
    for s in [-1., 1.] {
        let p = shoulder + w * s;
        spar(m, p, end, 0.022);
    }
}

// A cambered sail between each pair of battens. The outer sail folds at
// the elbow as one piece with its own set of articulated primary feathers.
fn sail(m: &mut Model, a: Vec3, c: Vec3, tip: bool) {
    let n = if tip { 6 } else { 7 };
    let point = |i: usize, v: f32| {
        let t = i as f32 / n as f32;
        let chord = if tip {
            2.21 - 1.96 * t * t
        } else {
            2.67 - 0.46 * t
        };
        let camber = (PI * v).sin() * 0.27 * (0.9 + 0.1 * (t * PI).sin());
        a.lerp(c, t) - X * (chord * v) + Y * (camber + 0.036)
    };
    for i in 0..n {
        for (j, (start, end)) in [
            (0., 0.12),
            (0.12, 0.39),
            (0.39, 0.72),
            (0.72, 0.83),
            (0.83, 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let q = [
                point(i, start),
                point(i + 1, start),
                point(i + 1, end),
                point(i, end),
            ];
            let normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Y);
            let g = buf(m, Mat::Cloth);
            g.tint = match j {
                0 | 3 => SAND,
                1 if i % 2 == 0 => vec3(0.21, 0.68, 0.74),
                1 => vec3(0.31, 0.79, 0.82),
                _ => BLUE * (1. + 0.18 * (i % 2) as f32),
            };
            g.quad(
                q,
                normal * normal.y.signum(),
                [[0., start], [1., start], [1., end], [0., end]],
                [0.92, 0.84, 0.91, 0.97],
            );
        }
        for u in [0.12, 0.78, 1.] {
            spar(m, point(i, u), point(i + 1, u), 0.033);
        }
    }
    for i in 0..=n {
        let rib = [0., 0.12, 0.39, 0.72, 1.].map(|v| point(i, v) + Y * 0.012);
        buf(m, Mat::Gold).tube(&rib, 0.053, 0.032, 8);
        let eye = point(i, 0.39);
        buf(m, Mat::Gold).lathe(
            Frame3::at(eye),
            &[(0., 0.), (0.15, 0.04), (0.112, 0.08), (0., 0.08)],
            8,
            false,
        );
    }
}
fn wing(sign: f32, tip: bool) -> Model {
    let mut m = Model::new();
    let span = if tip { 3.95 } else { 3.1 };
    let a = if tip { Vec3::ZERO } else { X * 1.13 };
    let c = Z * sign * span + if tip { -X * 0.95 } else { X * 1.38 };
    sail(&mut m, a, c, tip);
    spar(&mut m, a, c, 0.11);
    let n = if tip { 6 } else { 7 };
    for i in 0..n {
        let t = i as f32 / n as f32;
        let q = a.lerp(c, t) - Y * 0.16;
        let length = if tip { 2.9 - t * 2.25 } else { 3.6 - 0.54 * t };
        let end = q - X * length + Z * sign * (0.52 + 0.82 * t) + Y * (0.04 * t);
        feather(&mut m, q, end, if tip { 0.59 } else { 0.48 }, i % 3 == 0);
    }
    for t in [0.06, 0.55, 0.98] {
        let q = a.lerp(c, t);
        buf(&mut m, Mat::Glow).lathe(
            Frame3::at(q),
            &[(0., -0.18), (0.15, 0.), (0., 0.17)],
            8,
            false,
        );
    }
    m
}

pub(super) fn build(b: &mut Builder) -> Glider {
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.sky_depart",
            needs: Some(SkyOpen),
            sets: None,
        }),
        LAUNCH + X * 0.75,
        -X,
        false,
    );
    let mut keel = Model::new();
    let frame = Frame3 {
        at: Vec3::ZERO,
        rot: Quat::from_rotation_z(-PI / 2.),
    };
    let body = buf(&mut keel, Mat::Cloth);
    body.tint = BLUE;
    body.lathe(
        frame,
        &[
            (0., -3.7),
            (0.29, -2.8),
            (0.69, -1.4),
            (0.84, 0.22),
            (0.59, 1.74),
            (0., 2.4),
        ],
        16,
        true,
    );
    buf(&mut keel, Mat::Wood).bevel_box(Frame3::at(Y * 0.86), vec3(1.81, 0.13, 0.89), 0.09);
    for s in [-1., 1.] {
        for i in 0..3 {
            feather(
                &mut keel,
                vec3(-2.2, 0.12, s * 0.15),
                vec3(-5.4 + i as f32 * 0.42, 0.62, s * (0.5 + i as f32 * 0.58)),
                0.37,
                i == 1,
            );
        }
        let rail = Z * s * 0.84;
        buf(&mut keel, Mat::Gold).tube(
            &[
                rail - X * 1.79 + Y * 0.82,
                rail - X * 1.06 + Y * 1.47,
                rail + X * 0.92 + Y * 1.61,
                rail * 0.61 + X * 1.77 + Y * 1.29,
            ],
            0.071,
            0.094,
            9,
        );
        for x in [-1.12, -0.42, 0.46, 1.21] {
            spar(
                &mut keel,
                rail + X * x + Y * 1.52,
                rail * 0.89 + X * (x + 0.27) + Y * 0.67,
                0.07,
            );
        }
        let side = rail + Y * 0.93;
        spar(&mut keel, side - X * 1.86, side + X * 1.86, 0.085);
        buf(&mut keel, Mat::Gold).tube(
            &[
                rail * 0.63 - X * 0.82 - Y * 0.7,
                rail * 0.89 + X * 1.12,
                vec3(2.27, 1.22, s * 0.44),
            ],
            0.11,
            0.17,
            9,
        );
        for i in 0..4 {
            let q = vec3(2.4, 1.61 - i as f32 * 0.19, s * 0.37);
            feather(
                &mut keel,
                q,
                q + vec3(-0.95, -0.21 * i as f32, s * 0.34),
                0.19,
                i % 2 == 0,
            );
        }
    }
    let head = vec3(2.67, 1.54, 0.);
    buf(&mut keel, Mat::Gold).tube(
        &[
            vec3(1.29, 0., 0.),
            vec3(2.05, 0.51, 0.),
            vec3(2.28, 1.28, 0.),
            head,
        ],
        0.61,
        0.41,
        14,
    );
    buf(&mut keel, Mat::Gold).lathe(
        Frame3 { at: head, ..frame },
        &[
            (0., -0.71),
            (0.39, -0.5),
            (0.54, -0.12),
            (0.5, 0.21),
            (0.33, 0.56),
            (0., 0.68),
        ],
        14,
        true,
    );
    buf(&mut keel, Mat::PavingDeep).tube(
        &[
            head + X * 0.41,
            head + X * 0.91 - Y * 0.07,
            head + X * 1.02 - Y * 0.39,
        ],
        0.28,
        0.013,
        9,
    );
    for s in [-1., 1.] {
        let p = head + X * 0.14 + Z * s * 0.46 + Y * 0.056;
        let axis = Z * s;
        buf(&mut keel, Mat::PavingDeep).tube(
            &[p - axis * 0.13, p + axis * 0.064],
            0.245,
            0.192,
            12,
        );
        buf(&mut keel, Mat::Glow).tube(&[p + axis * 0.044, p + axis * 0.095], 0.123, 0.126, 10);
        let crest = p + Y * 0.23;
        buf(&mut keel, Mat::Gold).tube(
            &[
                crest + X * 0.29 - Y * 0.09,
                crest - X * 0.15,
                crest - X * 1.09 + Y * 0.44 - axis * 0.16,
            ],
            0.13,
            0.014,
            8,
        );
    }
    let wheel = vec3(1.34, 1.62, 0.);
    let rim: Vec<_> = (0..=30)
        .map(|i| {
            let t = i as f32 * TAU / 30.;
            wheel + Z * 0.49 * t.cos() + (Y + X * 0.57) * 0.37 * t.sin()
        })
        .collect();
    buf(&mut keel, Mat::Gold).tube(&rim, 0.079, 0.079, 8);
    spar(&mut keel, wheel - Y * 0.72, wheel, 0.14);
    for side in [-1., 1.] {
        spar(&mut keel, wheel, wheel + Z * 0.47 * side, 0.094);
    }
    for k in 0..5 {
        let q = vec3(-1.6 + 0.76 * k as f32, -0.2, 0.);
        buf(&mut keel, Mat::Gold).arch(
            Frame3 {
                at: q,
                rot: Quat::from_rotation_y(PI / 2.),
            },
            1.34,
            0.09,
            0.11,
            PI,
            TAU,
        );
    }
    // An empty cradle before the helm, as wide as the relic.
    for s in [-1., 1.] {
        buf(&mut keel, Mat::Gold).tube(
            &[CRADLE - Y * 0.62, CRADLE + Z * s * 0.3 - Y * 0.44, CRADLE + Z * s * 0.47 - Y * 0.1, CRADLE + Z * s * 0.44 + Y * 0.18],
            0.05,
            0.025,
            7,
        );
    }
    let mut relic = Model::new();
    for (mat, part) in dawn::astrolabe() {
        buf(&mut relic, mat).append(&part, Mat4::from_scale_rotation_translation(Vec3::splat(0.42), Quat::from_rotation_y(PI / 2.), Vec3::ZERO));
    }
    Glider {
        relic: b.model(relic),
        keel: b.model(keel),
        wings: [-1., 1.].map(|s| b.model(wing(s, false))),
        tips: [-1., 1.].map(|s| b.model(wing(s, true))),
    }
}

impl Glider {
    pub(super) fn pose(&self, flight: &Flight, mut put: impl FnMut(usize, Vec3, Quat)) {
        let (p, q) = flight.transform();
        let open = terrain::smooth(0., 1.6, flight.seconds.unwrap_or_default());
        let body = p - q * Y * 0.99;
        put(self.keel, body, q);
        if flight.seconds.is_some() {
            put(self.relic, body + q * CRADLE, q);
        }
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let beat = flight.seconds.unwrap_or_default() * 3.1;
            let flap = 0.12 + 0.086 * beat.sin();
            let rot = q * Quat::from_rotation_x(-s * (0.84 * (1. - open) + flap * open));
            let root = body + q * vec3(0., 0.48, s * 0.75);
            let elbow = root + rot * vec3(1.38, 0., 3.1 * s);
            let tip = rot
                * Quat::from_rotation_x(
                    s * (2.33 * (1. - open) + 0.24 * (beat - 0.8).sin() * open),
                );
            put(self.wings[i], root, rot);
            put(self.tips[i], elbow, tip);
        }
    }
}

#[derive(Default, Clone, Debug)]
pub(super) struct Flight {
    pub seconds: Option<f32>,
}
impl Flight {
    pub fn tick(&mut self, dt: f32, events: &mut Vec<Event>) {
        if let Some(t) = &mut self.seconds {
            let last = *t;
            *t += dt;
            if last < 1.5 && *t >= 1.5 {
                events.push(Event::Sfx(Sfx::Relic, LAUNCH));
                events.push(Event::Rumble(0.35, 0.5));
            }
            if *t >= TIME {
                self.seconds = None;
                events.push(Event::RelicTaken);
            }
        }
    }
    fn transform(&self) -> (Vec3, Quat) {
        let t = self.seconds.unwrap_or_default();
        let d = (t - 1.35).max(0.);
        let glide = d * d / (d + 1.6);
        let pos = LAUNCH
            + vec3(
                glide * 14.,
                terrain::smooth(0.25, 2.9, t) * 4. + glide * 6.15 + 2.6 * (d * 0.91).sin(),
                glide * glide * 0.66,
            );
        let bank = Quat::from_rotation_y(-0.078 * glide)
            * Quat::from_rotation_x(-0.14 * terrain::smooth(3., 7., t));
        (pos, bank)
    }
    pub fn passage(&self) -> Option<Mat4> {
        self.seconds?;
        let (p, q) = self.transform();
        Some(Mat4::from_rotation_translation(q, p - q * LAUNCH))
    }
    pub fn view(&self, c: &mut Camera, reduced: bool) {
        let Some(t) = self.seconds else { return };
        let (p, q) = self.transform();
        // A rising profile, a glimpse back at the newly lit ridge, then
        // the wings against open sky. Keep a steady chase view on request.
        let pan = if reduced {
            0.
        } else {
            2.84 * terrain::smooth(1.05, 5.11, t) * (1. - terrain::smooth(5.61, 9.61, t))
        };
        let dist = if reduced {
            13.
        } else {
            11.4 + terrain::smooth(0., 5., t) * 5.4
        };
        c.eye = p + q * vec3(
            -dist * pan.cos(),
            if reduced {
                5.
            } else {
                5.6 + 3.4 * pan.sin() - terrain::smooth(7.6, 10.36, t) * 3.2
            },
            -dist * pan.sin(),
        );
        c.target = p
            + q * X * 1.4
            + Y * (terrain::smooth(7.51, 10.3, t) * if reduced { 0. } else { 1.94 });
        c.fov_y = 0.98;
    }
}
