//! The train leaves with the player on the footplate. Rod travel comes
//! from distance rolled. The steam drifts from where the chimney was at
//! emission, so the plume trails the locomotive as it picks up speed.
use super::*;
use signs::STOP;
use smith::*;
pub(super) const TIME: f32 = 15.96;
pub(super) const TOP: f32 = 41.36;
const HUB: f32 = -1.319;
const DRIVER: f32 = 1.321;
const AXLES: [f32; 3] = [1.984, 5.031, 8.078];
const STACK: Vec3 = vec3(0., 5.908, 9.03);
const BRUNSWICK: Vec3 = vec3(0.055, 0.343, 0.329);
pub(super) struct Train {
    engine: usize,
    driver: usize,
    rod: usize,
    crosshead: usize,
    link: usize,
    pilot: usize,
    whistle: usize,
}

fn cab(m: &mut Model) {
    box_at(
        m,
        Mat::Wood,
        vec3(0., -0.31, 4.611),
        vec3(2.552, 0.31, 8.007),
        WHITE,
    );
    for k in [-1., 1.] {
        let side = X * k;
        box_at(
            m,
            Mat::Trim,
            side * 2.508 - Y * 0.321 + Z * 4.57,
            vec3(0.221, 0.224, 7.893),
            RED,
        );
        for z in [-3.12, 1.651] {
            let foot = side * 2.342 + Z * z;
            part(m, Mat::Gold, WHITE).tube(&[foot, foot + Y * 3.928], 0.126, 0.129, 12);
            for h in [0.341, 1.207, 3.721] {
                let q = foot + Y * h;
                part(m, Mat::Trim, IRON).tube(&[q - Y * 0.114, q + Y * 0.086], 0.187, 0.181, 10);
            }
        }
        for h in [0.169, 0.92, 1.32] {
            let q = side * 2.335 + Y * h;
            part(m, Mat::Gold, WHITE).tube(&[q - Z * 3.15, q + Z * 1.71], 0.076, 0.077, 9);
        }
        box_at(
            m,
            Mat::Trim,
            side * 2.32 + Y * 0.495 - Z * 0.638,
            vec3(0.053, 0.432, 2.357),
            BRUNSWICK,
        );
        for z in [-2.361, -1.26, 0., 1.296] {
            rivet(
                part(m, Mat::Gold, WHITE),
                side * 2.371 + Y * 0.478 + Z * z,
                side,
                0.106,
            );
        }
        for j in 0..4 {
            let q = side * 2.48 - Y * (0.491 + 0.446 * j as f32) - Z * 2.362;
            box_at(m, Mat::Trim, q, vec3(0.39, 0.102, 0.684), IRON);
        }
        for z in [-1.82, -2.9] {
            let q = side * 2.768 + Z * z;
            part(m, Mat::Gold, WHITE).tube(&[q - Y * 1.857, q - Y * 0.14], 0.069, 0.067, 9);
        }
        for x in [1.4, 2.16] {
            box_at(
                m,
                Mat::Wood,
                side * x + Y * 2.226 + Z * 1.761,
                vec3(0.074, 1.661, 0.119),
                WHITE,
            );
        }
        let q = side * 1.52 + Y * 2.97 + Z * 1.682;
        ring(part(m, Mat::Gold, WHITE), q, Z, 0.504, 0.078, 24);
        part(m, Mat::Pane, WHITE).tube(&[q, q + Z * 0.067], 0.426, 0.426, 18);
    }
    let mut roof = Buf {
        tint: BRUNSWICK,
        ..Default::default()
    };
    let curve = |u: f32| 0.59 * (1. - (u * 2. - 1.).powi(2));
    for y in [0., 0.193] {
        roof.surface(14, 2, |u, v| {
            vec3(
                (u - 0.5) * 5.96,
                3.81 + y + curve(u),
                (if y > 0. { 1. - v } else { v }) * 6.02 - 3.77,
            )
        });
    }
    buf(m, Mat::Trim).append(&roof, Mat4::IDENTITY);
    for z in [-3.75, -2.36, -1., 0.321, 2.233] {
        let bow: Vec<_> = (0..=16)
            .map(|i| {
                let u = i as f32 / 16.;
                vec3((u - 0.5) * 5.96, 4.017 + curve(u), z)
            })
            .collect();
        part(m, Mat::Gold, WHITE).tube(&bow, 0.112, 0.112, 8);
    }
    box_at(
        m,
        Mat::Trim,
        vec3(0., 1.099, 1.697),
        vec3(2.28, 1.112, 0.314),
        NIGHT,
    );
    // The overhanging brass cap also supports a jump from the handrail.
    box_at(
        m,
        Mat::Gold,
        vec3(0., 2.285, 1.761),
        vec3(2.319, 0.151, 0.485),
        WHITE,
    );
    for j in -1..=1 {
        let p = vec3(0.926 * j as f32, 1.695, 1.261);
        let g = part(m, Mat::Gold, WHITE);
        ring(g, p, Z, 0.341, 0.057, 20);
        let face = Frame3 {
            at: p - Z * 0.049,
            rot: Quat::from_rotation_x(PI * 0.5),
        };
        part(m, Mat::Marble, WHITE).lathe(
            face,
            &[(0., -0.01), (0.305, -0.01), (0.305, 0.003)],
            20,
            false,
        );
        for i in -5..=5 {
            let h = i as f32 * 0.429;
            let axis = X * h.sin() + Y * h.cos();
            let q = p - Z * 0.062;
            part(m, Mat::Trim, IRON).tube(&[q + axis * 0.229, q + axis * 0.278], 0.013, 0.016, 5);
        }
        let g = part(m, Mat::Gold, WHITE);
        g.tube(&[p, p + Z * 0.27], 0.298, 0.298, 18);
        part(m, Mat::Marble, WHITE).tube(&[p - Z * 0.045, p], 0.298, 0.298, 18);
        part(m, Mat::Trim, RED).tube(
            &[
                p - Z * 0.065,
                p - Z * 0.065 + X * 0.14 * j as f32 + Y * 0.177,
            ],
            0.04,
            0.02,
            7,
        );
    }
    ring(
        part(m, Mat::Trim, RED),
        vec3(-1.19, 1.151, 0.99),
        Z,
        0.443,
        0.084,
        18,
    );
    let lever = vec3(0.703, 1.359, 0.624);
    part(m, Mat::Gold, WHITE).tube(&[Z * 1.26, lever], 0.118, 0.092, 10);
    ball(part(m, Mat::Trim, RED), lever, 0.196);
    part(m, Mat::Ember, WHITE).tube(
        &[Y * 0.737 + Z * 1.21, Y * 0.737 + Z * 1.44],
        0.468,
        0.51,
        14,
    );
    for x in -2..=2 {
        let q = X * x as f32 * 0.16 + Y * 0.71 + Z * 1.19;
        part(m, Mat::Trim, IRON).tube(&[q - Y * 0.54, q + Y * 0.473], 0.043, 0.04, 7);
    }
}

fn boiler(m: &mut Model) {
    let p = Y * 1.839;
    let g = part(m, Mat::Trim, BRUNSWICK);
    g.tube(&[p + Z * 1.93, p + Z * 9.82], 1.807, 1.628, 24);
    part(m, Mat::Trim, NIGHT).tube(&[p + Z * 9.28, p + Z * 11.73], 1.668, 1.68, 24);
    for (z, r) in [
        (2.42, 1.799),
        (3.64, 1.785),
        (5.87, 1.731),
        (7.026, 1.686),
        (9.28, 1.712),
        (11.69, 1.696),
    ] {
        ring(part(m, Mat::Gold, WHITE), p + Z * z, Z, r, 0.091, 32);
    }
    for s in [1., -1.] {
        let line = [
            vec3(s * 1.68, 0.76, 2.14),
            vec3(1.974 * s, 1.73, 2.733),
            vec3(s * 1.84, 1.81, 7.854),
            vec3(s * 1.63, 0.371, 9.579),
            vec3(s * 1.93, -0.91, 10.53),
        ];
        part(m, Mat::Gold, WHITE).tube(&line, 0.11, 0.11, 10);
        let barrel = vec3(s * 1.967, HUB, 10.583);
        part(m, Mat::Trim, BRUNSWICK).tube(
            &[barrel - Z * 1.106, barrel + Z * 1.102],
            0.52,
            0.54,
            14,
        );
        for k in [-1., 1.] {
            ring(
                part(m, Mat::Gold, WHITE),
                barrel + Z * k * 0.983,
                Z,
                0.541,
                0.072,
                16,
            );
        }
        let running = vec3(s * 2.066, 0.157, 6.998);
        box_at(m, Mat::Wood, running, vec3(0.476, 0.181, 5.06), WHITE);
        let q = vec3(s * 1.94, 0.716, 11.79);
        part(m, Mat::Trim, IRON).tube(&[q - Y * 0.33, q + Y * 0.46], 0.359, 0.359, 11);
        ball(part(m, Mat::Ember, WHITE), q + Z * 0.21, 0.327);
    }
    for (z, r) in [(4.17, 0.683), (6.216, 0.59)] {
        let g = part(m, Mat::Gold, WHITE);
        g.lathe(
            Frame3::at(Y * 3.284 + Z * z),
            &[
                (r * 1.12, 0.),
                (r * 1.22, 0.366),
                (r, 0.51),
                (r, 1.086),
                (r * 0.81, 1.298),
                (r * 0.41, 1.483),
                (0., 1.541),
            ],
            18,
            true,
        );
    }
    let g = part(m, Mat::Trim, NIGHT);
    g.lathe(
        Frame3::at(STACK),
        &[
            (0.847, -2.72),
            (0.671, -2.271),
            (0.516, -2.148),
            (0.561, -1.46),
            (1.21, -0.86),
            (1.264, -0.25),
            (1.002, -0.017),
            (0.85, 0.104),
            (0.754, -0.117),
            (0.391, -1.6),
        ],
        20,
        false,
    );
    for (r, h) in [
        (1.19, -0.248),
        (1.221, -0.86),
        (0.568, -1.567),
        (0.772, 0.053),
    ] {
        ring(part(m, Mat::Gold, WHITE), STACK + Y * h, Y, r, 0.079, 24);
    }
    // Tube sidewalls are open at both ends. Close the smokebox and
    // backhead, then give the valve faces and windows real end plates.
    for (z, r, c) in [(1.913, 1.807, NIGHT), (11.765, 1.679, BRUNSWICK)] {
        let face = Frame3 {
            at: p + Z * z,
            rot: Quat::from_rotation_x(PI * 0.5),
        };
        part(m, Mat::Trim, c).lathe(
            face,
            &[(0., -0.027), (r, -0.025), (r, 0.023), (0., 0.046)],
            24,
            false,
        );
    }
    let head = p + Z * 11.87;
    for r in [0.47, 1.204, 1.58] {
        ring(part(m, Mat::Gold, WHITE), head, Z, r, 0.071, 28);
    }
    for i in 0..16 {
        let q = radius(head, 1.386, i, 16);
        rivet(part(m, Mat::Gold, WHITE), q - Z * 0.131, Z, 0.121);
        let q = radius(head, 1.039, i, 16);
        part(m, Mat::Gold, WHITE).tube(&[head.lerp(q, 0.577), q], 0.088, 0.014, 7);
    }
    ball(part(m, Mat::Ember, WHITE), head, 0.422);
    let lip = vec3(0., -0.636, 12.13);
    box_at(m, Mat::Trim, lip, vec3(2.622, 0.33, 0.405), RED);
    for j in -6..=6 {
        let a = j as f32 / 6.;
        let q = lip + X * 2.408 * a;
        part(m, Mat::Trim, RED).tube(
            &[q, q - Y * 1.689 + Z * (2.146 - a.abs() * 1.309)],
            0.117,
            0.106,
            7,
        );
    }
    for s in [-1., 1.] {
        let q = lip - Y * 1.683;
        part(m, Mat::Gold, WHITE).tube(
            &[q + Z * 2.16, q + Z * 0.828 + X * s * 2.51],
            0.152,
            0.152,
            9,
        );
    }
}

pub(super) fn build(b: &mut Builder) -> Train {
    let mut body = Model::new();
    cab(&mut body);
    // Axle boxes close the frame under the boiler, keeping a failed
    // boarding jump on the mail crane side of the running gear.
    for s in [-1., 1.] {
        let q = vec3(s * 1.112, -1.296, 6.981);
        box_at(&mut body, Mat::Trim, q, vec3(0.542, 0.741, 5.316), NIGHT);
        b.hull_at(
            Frame3::at(STOP + q),
            vec3(0.526, 0.718, 5.29),
            Surface::Stone,
        );
    }
    for z in [1.78, 5.27, 10.63] {
        let q = vec3(0., -1.194, z);
        box_at(&mut body, Mat::Trim, q, vec3(1.88, 0.673, 0.136), IRON);
        b.hull_at(
            Frame3::at(STOP + q),
            vec3(1.86, 0.657, 0.12),
            Surface::Stone,
        );
    }
    boiler(&mut body);
    // The cab remains the walkable floor while input is handed off to
    // the departure. The passenger gets the same transform as the train.
    let base = STOP + vec3(0., -0.31, 4.611);
    b.hull_at(Frame3::at(base), vec3(2.496, 0.31, 7.966), Surface::Wood);
    b.hull_at(
        Frame3::at(STOP + vec3(0., 1.181, 1.761)),
        vec3(2.261, 1.249, 0.396),
        Surface::Wood,
    );
    b.leg(Move::Walk, STOP - Z * 2.96, STOP - Z * 0.71);
    for s in [-1., 1.] {
        let q = STOP + X * 2.361 * s - Z * 0.734 + Y * 0.606;
        b.hull_at(Frame3::at(q), vec3(0.126, 0.69, 2.454), Surface::Wood);
    }
    let axle = |g: &mut Model, r: f32| {
        wheel(g, r, 0.117, 12, RED);
        for s in [-1., 1.] {
            ring(
                part(g, Mat::Trim, IRON),
                Z * 0.203 * s,
                Z,
                r - 0.056,
                0.089,
                28,
            );
        }
    };
    let mut driver = Model::new();
    axle(&mut driver, DRIVER);
    let mut pilot = Model::new();
    axle(&mut pilot, 0.724);
    let mut rod = Model::new();
    box_at(
        &mut rod,
        Mat::Trim,
        Vec3::ZERO,
        vec3(0.139, 0.116, 3.17),
        IRON,
    );
    for z in [-3.047, 0., 3.047] {
        let q = Z * z;
        part(&mut rod, Mat::Gold, WHITE).tube(&[q - X * 0.422, q + X * 0.204], 0.21, 0.21, 13);
    }
    let mut slide = Model::new();
    part(&mut slide, Mat::Gold, WHITE).tube(&[Vec3::ZERO, Z * 2.076], 0.119, 0.119, 10);
    box_at(&mut slide, Mat::Trim, Vec3::ZERO, Vec3::splat(0.227), IRON);
    let mut link = Model::new();
    box_at(
        &mut link,
        Mat::Gold,
        Vec3::ZERO,
        vec3(0.126, 0.105, 1.668),
        WHITE,
    );
    let mut whistle = Model::new();
    ball(part(&mut whistle, Mat::Ember, WHITE), Vec3::ZERO, 0.052);
    Train {
        engine: b.model(body),
        driver: b.model(driver),
        rod: b.model(rod),
        crosshead: b.model(slide),
        link: b.model(link),
        pilot: b.model(pilot),
        whistle: b.model(whistle),
    }
}

pub(super) fn travel(t: f32) -> f32 {
    let x = (t - 1.18).max(0.);
    if x < 6. {
        1.126 * x * x
    } else {
        1.126 * 36. + 13.512 * (x - 6.)
    }
}
pub(super) fn passage(t: f32) -> Mat4 {
    Mat4::from_translation(Z * travel(t))
}
impl Train {
    pub(super) fn draw(&self, t: f32, time: f32, mut put: impl FnMut(usize, Vec3, Quat)) {
        let dist = travel(t);
        let p = STOP + Z * dist;
        put(self.engine, p, Quat::IDENTITY);
        for k in [-1., 1.] {
            let line = p + X * 1.915 * k + Y * HUB;
            let phase = dist / DRIVER + PI * k * 0.25;
            let turn = Quat::from_rotation_x(phase);
            let q = Quat::from_rotation_y(PI * 0.5);
            for z in AXLES {
                put(self.driver, line + Z * z, turn * q);
            }
            for z in [-1.791, 10.431] {
                put(
                    self.pilot,
                    line + Z * z - Y * (DRIVER - 0.724),
                    Quat::from_rotation_x(dist / 0.724) * q,
                );
            }
            let pin = turn * Y * 0.737;
            let crank = line + X * k * 0.314 + Z * AXLES[1] + pin;
            put(self.rod, crank, Quat::IDENTITY);
            let end = crank + X * (k * 0.211);
            let length = (3.336f32.powi(2) - pin.y.powi(2)).sqrt();
            let slide = end - Y * pin.y + Z * length;
            put(self.crosshead, slide, Quat::IDENTITY);
            put(
                self.link,
                (slide + end) * 0.5,
                Quat::from_rotation_arc(Z, (slide - end).normalize()),
            );
        }
        if t > 1.2 {
            for i in 0..21 {
                let k = i as f32;
                let a = (time * 1.38 + k * 0.136).fract();
                put(
                    self.whistle,
                    p + vec3(
                        2.52 * k.sin().signum(),
                        -2.11 + (1. - a) * a * 3.631,
                        6.489 + (k * 1.46).sin() * 2.73 - a * 5.14,
                    ),
                    Quat::IDENTITY,
                );
            }
        }
    }
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let p = STOP + Z * travel(t);
    let (eye, center, fov) = if reduced {
        let u = ((t - 8.) / 5.71).clamp(0., 1.);
        let shift = vec3(-17.8, 7.81, 16.82).lerp(vec3(-3.1, 5., -28.), u * u * (3. - 2. * u));
        (p + shift, p + vec3(0., 1.14, 4.), 0.887)
    } else if t < 2.56 {
        (
            p + vec3(1.592, 1.972, -2.437 - 0.583 * t),
            p + vec3(0.1, 1.215, 0.393),
            0.95,
        )
    } else if t < 5.71 {
        (
            p + vec3(-7.11, 0.195, 7.61 + (t - 2.56) * 0.906),
            p + vec3(0., -0.309, 5.1),
            0.921,
        )
    } else if t < 9.32 {
        (
            p + vec3(10.19 + 1.586 * (t - 5.71), 5.23, 24.469),
            p + vec3(0., 1.1, 6.73),
            0.846,
        )
    } else {
        let delta = t - 9.32;
        (
            p + vec3(
                1.506 + 0.529 * delta,
                1.975 + 0.622 * delta,
                -6.879 - 3.928 * delta,
            ),
            p + vec3(0., 1.359, 0.517 + 1.533 * delta),
            0.814,
        )
    };
    *c = Camera {
        eye,
        target: center,
        fov_y: fov,
        ..Default::default()
    };
}
// Rate in world seconds. Each puff starts at the chimney's old
// position. The changing speed of the train stretches the plume.
impl Traffic {
    pub(crate) fn exhaust(&self, time: f32, f: &mut Frame) {
        let t = self.works.depart.unwrap_or(0.);
        let p = STOP + Z * travel(t);
        if f.camera.eye.distance_squared(p) > 196. * 196. {
            return;
        }
        let hash = terrain::hash;
        for i in 0..80 {
            let age = (time * 0.293 + i as f32 / 80.).fract();
            let sec = age / 0.293;
            let past = STOP + STACK + Z * travel(t - sec);
            let flutter = hash(i, 618, 12);
            let swash = vec3(
                flutter - 0.5,
                hash(i, 189, 77) - 0.5,
                hash(i, 914, 45) - 0.5,
            );
            let center = past
                + vec3(0.55 * sec * sec, 0.27 + 3.89 * sec, -0.76 * sec)
                + swash * (0.32 + age * 3.16);
            let steam = 0.69 + 0.31 * ((time - sec) * 11.76).sin();
            let density = (1. - age).powi(2) * 0.93 * steam;
            let tint =
                vec3(0.11, 0.093, 0.129).lerp(vec3(0.697, 0.632, 0.587), (age * 1.27).min(1.));
            f.particles.push(Particle {
                pos: center,
                size: 0.678 + age * (4.11 + flutter * 1.67),
                rot: i as f32 * 1.77 + sec * 0.7,
                color: tint.extend(density),
                sprite: Sprite::Smoke,
                additive: false,
                stretch: Vec3::ZERO,
            });
        }
        for side in [-1., 1.] {
            let strength = 0.54 + 0.42 * (time * 7.2 + side * PI * 0.5).cos();
            for i in 0..14 {
                let f0 = hash(i, 66, 13);
                let k = (time * 1.127 + i as f32 / 14.).fract();
                let prev = STOP + Z * travel(t - k * 0.886);
                let pos = prev
                    + vec3(
                        (2.25 + 2.17 * k) * side,
                        HUB - 0.372 + k * (0.89 + f0),
                        10.73 - 3.41 * k,
                    );
                let opacity = if t < 1.1 { 0.156 } else { 0.68 };
                f.particles.push(Particle {
                    pos,
                    size: 0.21 + k * 1.415,
                    rot: f0 * TAU + time,
                    color: vec4(0.89, 0.95, 1., opacity * strength * (1. - k)),
                    sprite: Sprite::Smoke,
                    additive: false,
                    stretch: Vec3::ZERO,
                });
            }
        }
        f.lights.push(PointLight {
            pos: p + Y * 1.283 - Z * 0.433,
            color: vec3(1.31, 0.566, 0.18) * (0.91 + 0.08 * (time * 7.38).cos()),
            radius: 4.2,
        });
    }
}
