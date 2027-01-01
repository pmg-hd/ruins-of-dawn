//! Leaving the lagoon. The same Aurora and skinned Kaia from the quay
//! travel together. Only the loose canvas, the swash and a flock offshore
//! belong exclusively to this shot. The water shader follows the keel.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use carver::{INK, MINT};
use std::f32::consts::TAU;
const Y: Vec3 = Vec3::Y;
const SAFFRON: Vec3 = vec3(1., 0.712, 0.243);
const BLUE: Vec3 = vec3(0.058, 0.304, 0.419);
use crate::anim::{WHEEL_HUB, WHEEL_RADIUS};
const HELM: Vec3 = vec3(2.684, DECK, 168.934);
pub(super) fn steering(t: f32) -> (Vec3, Quat, f32) {
    let turn = 0.128 * (1.379 * t).sin() + 0.071 * (0.542 * t).sin();
    (
        HELM + W * WHEEL_HUB.z,
        Quat::from_rotation_y(PI * 0.5),
        turn,
    )
}
pub(super) fn wheel(b: &mut Builder) {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Wood, VELLUM);
    ring(g, Vec3::ZERO, N, WHEEL_RADIUS, 0.047, 28);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        g.tube(
            &[Vec3::ZERO, vec3(a.cos(), a.sin(), 0.) * 0.634],
            0.031,
            0.043,
            8,
        )
    }
    let g = part(&mut m, Mat::Gold, BRASS);
    g.cylinder(
        Frame3 {
            at: S * 0.134,
            rot: Quat::from_rotation_arc(Y, N),
        },
        0.14,
        0.161,
        0.327,
        12,
    );
    ring(g, S * 0.043, N, WHEEL_RADIUS, 0.019, 28);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let axis = vec3(a.cos(), a.sin(), 0.);
        g.tube(&[axis * 0.594, axis * 0.648], 0.046, 0.056, 7);
        rivet(g, axis * 0.362 + S * 0.034, S, 0.033);
    }
    let hub = HELM + Y * WHEEL_HUB.y;
    moving(b, hub, Motion::Wheel, m);
    carver::block(
        b,
        Mat::Wood,
        HELM + E * 0.227 + Y * 0.584,
        vec3(0.149, 0.646, 0.164),
        IVORY,
    );
    carver::block(
        b,
        Mat::Trim,
        HELM + E * 0.218 + Y * 0.137,
        vec3(0.205, 0.158, 0.377),
        TEAL,
    );
    b.hull(
        hub - vec3(0.051, 0.514, 0.486),
        hub + vec3(0.084, 0.482, 0.483),
        Surface::Wood,
    );
    b.usable(UseKind::Port(Control::Sail), HELM - E * 0.367, W, false);
}
const VELLUM: Vec3 = vec3(1., 0.943, 0.804);
pub(super) const SECONDS: f32 = 8.79;

fn ease(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn place(t: f32) -> Vec3 {
    vec3(
        -6.42 + 1.35 * t + 0.106 * t * t,
        0.118 * (t * 2.428).sin(),
        212.704 + 1.782 * t + 0.256 * t * t,
    )
}
fn bearing(t: f32) -> Quat {
    let v = vec2(1.35 + 0.212 * t, 1.782 + 0.512 * t);
    Quat::from_rotation_y(-v.y.atan2(v.x))
}
pub(super) fn sail(t: f32) -> Mat4 {
    let roll = Quat::from_rotation_x(0.026 * (t * 1.637).sin())
        * Quat::from_rotation_z(0.014 * (t * 2.079).sin());
    Mat4::from_rotation_translation(bearing(t) * roll, place(t)) * Mat4::from_translation(-SHIP)
}
pub(super) fn view(t: f32, still: bool) -> (Vec3, Vec3, f32) {
    if still {
        return (
            vec3(26.38, 14.542, 184.129),
            vec3(1.627, 7.82, 227.411),
            0.841,
        );
    }
    let at = place(t);
    let rot = bearing(t);
    if t < 1.743 {
        let k = ease(t / 1.743);
        let eye = vec3(-2.163 - k * 0.326, 3.699 + k * 0.321, 4.848 + k * 0.566);
        (
            at + rot * eye,
            at + rot * vec3(-0.308 + k * 0.349, 3.068, 2.45),
            0.747,
        )
    } else {
        let k = ease((t - 1.743) / (SECONDS - 1.743));
        // Reveal the mountains beyond the bow as the camera falls behind.
        let eye = vec3(-9.842, 7.074, -26.354).lerp(vec3(-29.764, 15.228, -39.036), k);
        let target = vec3(0.664 + k * 1.53, 6.786 + k * 0.572, -1.426 + k * 1.521);
        (at + rot * eye, at + rot * target, 0.866 - k * 0.147)
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Part {
    Cloth(usize),
    Jib,
    Gangway,
    Gull(usize, i32),
    Surf(i32),
}
impl Part {
    pub(super) fn at(self, anchor: Vec3, t: f32) -> Mat4 {
        let mut p = anchor;
        let mut scale = Vec3::ONE;
        let mut rotation = Quat::IDENTITY;
        match self {
            Self::Cloth(k) => {
                let s = k as f32;
                let a = ease((t - 1.559 - (k % 2) as f32 * 0.193 - 0.124 * s) / 1.326);
                let pulse = (3.018 * t + s).sin();
                scale = vec3(0.116 + a * (0.894 + 0.082 * pulse), 0.022 + a * 0.985, 1.);
                rotation = Quat::from_rotation_z(0.017 * pulse * a);
            }
            Self::Gangway => {}
            Self::Jib => {
                let a = ease((t - 2.257) / 1.417);
                scale = vec3(
                    0.006 + 0.996 * a,
                    0.007 + 0.995 * a,
                    0.019 + a * (0.976 + 0.189 * (3.777 * t).sin()),
                );
            }
            Self::Gull(i, wing) => {
                let k = i as f32;
                let phase = t * 1.861 + k * 3.49;
                let j = t - 1.506 - 0.372 * k;
                let angle = 0.178 * phase.cos() + 0.164;
                p += vec3(
                    -15.736 + j * (5.738 - k * 0.263),
                    5.687 + k * 1.886 + phase.sin() * 0.685,
                    -8.837 - k * 1.513 + j * 0.879,
                );
                rotation = Quat::from_rotation_y(-angle)
                    * Quat::from_rotation_x(0.393 * (t * 1.58 + k).cos())
                    * Quat::from_rotation_z(0.108 * phase.cos());
                if wing != 0 {
                    let side = wing as f32;
                    let flap =
                        (t * 9.676 + k * 1.974).sin() * (0.46 + 0.457 * (phase * 0.747).cos());
                    p += rotation * (Y * 0.062 + N * side * 0.096);
                    rotation *= Quat::from_rotation_x(side * (flap - 0.14));
                }
            }
            Self::Surf(side) => {
                let n = side as f32;
                p += Y * (0.124 * (t * 4.15 + n).sin() - place(t).y)
                    + N * (n * 0.11 * (t * 3.6).cos());
                scale = vec3(1., 0.834 + 0.31 * (t * 6.438 + n).sin(), 1.);
            }
        }
        Mat4::from_scale_rotation_translation(scale, rotation, p)
    }
}

fn sheet(b: &mut Builder, mid: Vec3, w: f32, h: f32, k: usize) {
    let mut m = Model::new();
    let point = |u: f32, v: f32| {
        let t = u * 2. - 1.;
        let band = (PI * v).sin() * (1. - t * t * 0.811);
        vec3(
            band * 1.255 + v * 0.439 + 0.031 * (u * PI * 18.).cos(),
            -h * v + v * 0.516 * (1. - t * t),
            t * w * (1. - v * 0.112),
        )
    };
    let edge = if k < 2 { BLUE } else { TEAL };
    for j in 0..11 {
        let dye = match j {
            0 | 10 => edge,
            1 | 9 => IVORY,
            3 | 5 | 7 => vec3(1., 0.907, 0.715),
            _ => VELLUM,
        };
        let g = part(&mut m, Mat::Cloth, dye);
        g.surface(3, 11, |u, v| point((j as f32 + u) / 11., v));
        if j > 0 {
            let arr = (0..13)
                .map(|i| point(j as f32 / 11., i as f32 / 12.) + E * 0.011)
                .collect::<Vec<_>>();
            part(&mut m, Mat::Cloth, SAFFRON * 0.85).tube(&arr, 0.018, 0.018, 6)
        }
    }
    for v in [0.039, 0.918, 0.976] {
        let ends = (0..=28)
            .map(|i| point(i as f32 / 28., v))
            .collect::<Vec<_>>();
        part(&mut m, Mat::Cloth, if v > 0.96 { edge } else { SAFFRON }).tube(&ends, 0.042, 0.042, 6)
    }
    if k == 0 || k == 3 {
        // Both sides of the cloth carry the harbour sun.
        for sign in [-1., 1.] {
            let kx = if k == 0 { 0.089 } else { 0.116 };
            let at = |u: f32, v: f32| point(0.5 + kx * u, 0.517 - 0.184 * v) + E * sign * 0.052;
            let g = part(&mut m, Mat::Cloth, if k == 0 { BLUE } else { WINE });
            let circle = (0..=28)
                .map(|i| {
                    let t = TAU * i as f32 / 28.;
                    at(0.756 * t.cos(), 0.756 * t.sin())
                })
                .collect::<Vec<_>>();
            g.tube(&circle, 0.089, 0.089, 7);
            for j in 0..12 {
                let a = TAU * j as f32 / 12.;
                let r = if j % 2 == 0 { 1.664 } else { 1.342 };
                g.tube(
                    &[at(a.cos(), a.sin()), at(a.cos() * r, a.sin() * r)],
                    0.091,
                    0.026,
                    7,
                )
            }
        }
    }
    moving(b, mid, Motion::Offshore(Part::Cloth(k)), m)
}

fn jib(b: &mut Builder) {
    let p = SHIP + vec3(6.942, DECK + 11.953, 0.);
    let mut m = Model::new();
    for i in 0..10 {
        let g = part(
            &mut m,
            Mat::Cloth,
            if i == 0 || i == 9 { WINE } else { VELLUM },
        );
        g.surface(3, 14, |u, v| {
            let t = (u + i as f32) / 10.;
            vec3(
                (0.34 + t * 10.463) * v,
                -(7.873 + 1.975 * t) * v,
                -1.697 * (PI * v).sin() * (t * PI).sin() - 0.228 * v,
            )
        })
    }
    moving(b, p, Motion::Offshore(Part::Jib), m)
}

// Separate primaries twist from a common shoulder, even when the bird
// banks and glides. These seagulls never collide with the masts.
fn gulls(b: &mut Builder) {
    for i in 0..3 {
        let mut m = Model::new();
        let g = part(&mut m, Mat::Cloth, VELLUM);
        g.tube(
            &[W * 0.637, W * 0.196, E * 0.145, E * 0.265 + Y * 0.076],
            0.044,
            0.136,
            9,
        );
        let head = Y * 0.128 + E * 0.377;
        ball(g, head, 0.149);
        for s in [-1., 1.] {
            let eye = head + N * 0.135 * s + Y * 0.022;
            ball(part(&mut m, Mat::Cloth, INK), eye, 0.036);
            let a = W * 0.728 + N * s * 0.213;
            part(&mut m, Mat::Cloth, VELLUM).tube(&[W * 0.241, a], 0.078, 0.035, 6);
        }
        part(&mut m, Mat::Cloth, SAFFRON).tube(
            &[head + E * 0.101, head + E * 0.325],
            0.061,
            0.017,
            7,
        );
        moving(b, SHIP, Motion::Offshore(Part::Gull(i, 0)), m);
        for s in [-1, 1] {
            let dir = N * s as f32;
            let mut m = Model::new();
            let g = part(&mut m, Mat::Cloth, IVORY);
            let seam = |u: f32| dir * (0.539 + 0.077 * u) + E * (0.221 - 0.478 * u) + Y * 0.217;
            g.surface(6, 4, |u, v| (E * (0.212 - u * 0.494)).lerp(seam(u), v));
            g.surface(6, 4, |u, v| (E * (0.212 - u * 0.494)).lerp(seam(u), 1. - v));
            for j in 0..7 {
                let f = j as f32 / 6.;
                let a = seam(f);
                let tip =
                    dir * (1.592 - 0.623 * f) + W * (0.21 + 0.251 * f) - Y * (0.039 + 0.075 * f);
                let k = a.lerp(tip, 0.535) + Y * 0.041;
                part(&mut m, Mat::Cloth, VELLUM).tube(&[a - dir * 0.091, k], 0.091, 0.073, 7);
                part(&mut m, Mat::Cloth, if j < 3 { INK } else { IVORY }).tube(
                    &[k - dir * 0.031, tip],
                    0.073,
                    0.015,
                    7,
                )
            }
            let feathers = part(&mut m, Mat::Cloth, IVORY);
            for j in 0..5 {
                let start = E * (0.188 - 0.086 * j as f32);
                feathers.tube(
                    &[
                        start - Y * 0.021,
                        start + dir * 0.089,
                        seam(j as f32 * 0.236),
                    ],
                    0.077,
                    0.061,
                    6,
                )
            }
            moving(b, SHIP, Motion::Offshore(Part::Gull(i, s)), m);
        }
    }
}

fn swash(b: &mut Builder) {
    for side in [-1, 1] {
        let s = side as f32;
        let mut m = Model::new();
        for j in 0..4 {
            let p = j as f32;
            let g = part(
                &mut m,
                Mat::Cloth,
                if j % 2 == 0 {
                    IVORY
                } else {
                    vec3(0.584, 0.834, 0.977)
                },
            );
            let front = |u: f32| {
                let k = (u * 27.3 + p * 2.17).sin();
                vec3(
                    14.888 - 9.561 * u - p * 0.756,
                    (u * PI).sin() * (0.258 + 0.132 * k) - 0.087 + 0.063 * p,
                    s * (u * (3.273 - 0.791 * u) + p * (0.122 + u * 0.311) + 0.132 * k),
                )
            };
            g.surface(28, 3, |u, v| {
                front(u) + N * s * 0.379 * v - Y * (0.217 - 0.227 * (v * PI).sin())
            });
            for k in 0..7 {
                let u = 0.176 + 0.078 * k as f32;
                let a = front(u);
                ball(
                    g,
                    a + Y * (0.103 + 0.254 * ((k + j) as f32 * 1.913).sin().abs()),
                    0.041 + 0.031 * ((k + 2 * j) as f32).cos().abs(),
                )
            }
        }
        moving(b, SHIP + Y * WATER, Motion::Offshore(Part::Surf(side)), m);
    }
}

// The carved mouldings follow the same full lines as the original hull.
// They are also present while Kaia swims next to it or climbs aboard.
fn outfit(b: &mut Builder) {
    let deck = SHIP + Y * DECK;
    for s in [-1., 1.] {
        let n = N * s;
        let sheer = |t: f32, h: f32| {
            let k = t * 2. - 1.;
            let w = 3.8 * (1. - k.abs().powf(2.6)) * (0.857_f32).powf(0.45);
            deck + E * k * 14.996 + n * (w + 0.073) + Y * h
        };
        let mut g = Buf {
            tint: BRASS,
            ..Default::default()
        };
        for (y, r) in [(0.789, 0.076), (0.291, 0.064), (-0.108, 0.081)] {
            for (lo, hi) in [(0.027, 0.362), (0.515, 0.968)] {
                let path = (0..=30)
                    .map(|i| sheer(lo + (hi - lo) * (i as f32 / 30.), y))
                    .collect::<Vec<_>>();
                g.tube(&path, r, r, 7)
            }
        }
        for i in 1..19 {
            let t = 0.027 + i as f32 * 0.0497;
            if !(0.354..0.528).contains(&t) {
                let a = sheer(t, 0.197);
                g.tube(&[a - Y * 0.311, a + Y * 0.673], 0.063, 0.062, 7);
                rivet(&mut g, a + Y * 0.366, n, 0.113)
            }
        }
        b.buf(Mat::Gold, SHIP).append(&g, Mat4::IDENTITY);
        // Cabin fascia and gilt posts.
        let q = deck + W * 7.404 + n * 2.259;
        for x in [-2.182, 0., 2.18] {
            rod(b, Mat::Trim, q + E * x, q + E * x + Y * 2.546, 0.111, MINT)
        }
        for y in [0.254, 2.37] {
            rod(
                b,
                Mat::Gold,
                q + W * 2.267 + Y * y,
                q + E * 2.259 + Y * y,
                0.078,
                BRASS,
            )
        }
        let stay = deck + E * 6.675 + Y * 0.779 + n * 3.13;
        let rail = stay + n * 1.398 + Y * 0.312;
        for e in [-1.064, 1.537] {
            rod(b, Mat::Trim, stay + E * e, rail + E * e, 0.067, BRASS);
        }
        rod(b, Mat::Wood, rail - E * 1.094, rail + E * 1.547, 0.097, INK);
        let mast = deck + E * 6.607 + Y * 11.511;
        for i in 1..11 {
            let a = i as f32 * 0.067;
            let l = rail.lerp(mast, a);
            rod(
                b,
                Mat::Wood,
                l - E * 1.064 * (1. - a),
                l + E * 1.537 * (1. - a),
                0.035,
                INK,
            )
        }
        for e in [-1.064, 1.537] {
            rod(b, Mat::Wood, rail + E * e, mast, 0.048, INK)
        }
    }
    let bow = deck + E * 14.512 + Y * 1.121;
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    trim.tube(
        &[
            bow - E * 0.521 - Y * 0.945,
            bow,
            bow + E * 1.457 + Y * 0.22,
            bow + E * 1.861 + Y * 1.165,
            bow + E * 1.724 + Y * 1.662,
            bow + E * 2.136 + Y * 1.993,
        ],
        0.361,
        0.172,
        12,
    );
    let head = bow + vec3(2.13, 1.988, 0.);
    ball(&mut trim, head, 0.341);
    trim.tube(&[head, head + E * 1.137], 0.214, 0.021, 9);
    for s in [-1., 1.] {
        let n = N * s;
        for j in 0..5 {
            let t = j as f32 * 0.207;
            let p = bow + E * (1.289 - 0.84 * t) + n * 0.213;
            trim.tube(
                &[
                    p,
                    p + n * 0.581 + W * 0.469,
                    p + n * 0.946 + W * (0.591 - t * 0.306) + Y * (1.381 - 1.058 * t),
                ],
                0.186,
                0.034,
                7,
            )
        }
        trim.tint = INK;
        ball(&mut trim, head + n * 0.306 + Y * 0.047, 0.069);
        trim.tint = BRASS;
    }
    b.buf(Mat::Gold, SHIP).append(&trim, Mat4::IDENTITY);
    for (x, h) in [(-3.4, 15.), (6.6, 13.)] {
        let mast = deck + E * x;
        for y in [1.236, h * 0.501, h * 0.785, h - 0.954] {
            rod(
                b,
                Mat::Trim,
                mast + Y * y,
                mast + Y * (y + 0.226),
                0.254,
                MINT,
            )
        }
        let end = mast + Y * (h - 0.177);
        let mut tip = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ball(&mut tip, end, 0.229);
        b.buf(Mat::Gold, end).append(&tip, Mat4::IDENTITY);
        for side in [-1., 1.] {
            rod(
                b,
                Mat::Cloth,
                end - Y * 0.301,
                mast + Y * (0.49 * h) + N * side * 4.628,
                0.041,
                INK,
            );
        }
    }
    rod(
        b,
        Mat::Wood,
        deck + vec3(17.812, 2.253, 0.),
        deck + vec3(6.658, 12.136, 0.),
        0.054,
        INK,
    );
}

// The last light in Marenza. A low outcrop keeps the open water clear
// behind the rigging in the first shot, before the white cliffs appear.
fn light(b: &mut Builder) {
    b.area = Area::Vista;
    let c = vec3(-22.41, WATER - 0.71, 255.074);
    let mut rock = Buf {
        tint: vec3(0.374, 0.386, 0.523),
        ..Default::default()
    };
    rock.lathe(
        Frame3::at(c),
        &[
            (8.413, -4.122),
            (10.083, -0.023),
            (7.128, 2.271),
            (4.451, 4.31),
            (0., 4.347),
        ],
        13,
        false,
    );
    for j in 0..21 {
        let v = j as f32;
        let d = vec3((v * 2.383).cos(), 0., (v * 2.383).sin());
        let p = c + d * (6.823 + (v * 0.782).sin() * 4.466);
        let h = (v * 1.721).cos() * 1.273 + 2.715;
        rock.tint = if j % 3 == 1 { BLUE } else { INK };
        rock.lathe(
            Frame3::yaw(p, v),
            &[
                (3.267, -3.311),
                (2.971, h * 0.37),
                (2.027, h * 0.863),
                (1.528, h),
                (0., h),
            ],
            7,
            false,
        )
    }
    b.buf(Mat::Rock, c).append(&rock, Mat4::IDENTITY);
    let p = c + Y * 4.019;
    for j in 0..5 {
        let h = j as f32;
        let g = b.buf(Mat::Plaster, p);
        g.tint = if j % 2 == 0 { IVORY } else { WINE };
        let r = 2.949 - h * 0.257;
        g.cylinder(Frame3::at(p + Y * (h * 2.638)), r, r - 0.239, 2.646, 20);
        g.tint = Vec3::ONE;
        let q = p + Y * (h * 2.638 + 1.622) + E * r;
        rod(b, Mat::Trim, q - Y * 0.576, q + Y * 0.474, 0.231, INK)
    }
    let lantern = p + Y * 13.184;
    let mut copper = Buf {
        tint: MINT,
        ..Default::default()
    };
    copper.lathe(
        Frame3::at(lantern),
        &[
            (1.616, -0.446),
            (2.714, -0.028),
            (2.682, 0.451),
            (0., 0.441),
        ],
        19,
        true,
    );
    for i in 0..19 {
        let d = Quat::from_rotation_y(i as f32 * TAU / 19.) * E;
        let q = lantern + d * 2.532;
        copper.tube(&[q, q + Y * 1.325], 0.057, 0.071, 8);
        if i % 3 == 0 {
            let t = lantern + d * 1.47;
            copper.tube(&[t, t + Y * 3.497], 0.115, 0.106, 8)
        }
    }
    ring(&mut copper, lantern + Y * 1.331, Y, 2.515, 0.089, 19);
    copper.lathe(
        Frame3::at(lantern + Y * 3.217),
        &[
            (1.491, -0.189),
            (1.935, 0.213),
            (1.406, 0.583),
            (1.098, 0.961),
            (0.351, 1.492),
            (0.057, 2.74),
        ],
        18,
        true,
    );
    b.buf(Mat::Trim, p).append(&copper, Mat4::IDENTITY);
    let g = b.buf(Mat::Glow, p);
    g.tint = SAFFRON;
    g.cylinder(Frame3::at(lantern + Y * 0.316), 1.433, 1.359, 2.768, 18);
    g.tint = Vec3::ONE;
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Aurora;
    outfit(b);
    b.area = Area::Canvas;
    for (j, (x, h)) in [(SHIP.x - 3.4, 15.), (SHIP.x + 6.6, 13.)]
        .into_iter()
        .enumerate()
    {
        for (lo, (y, w, height)) in [(h * 0.5, 4.6, 3.993), (h * 0.8, 3.4, 3.67)]
            .into_iter()
            .enumerate()
        {
            let mid = vec3(x + 0.487, DECK - 0.311 + y, SHIP.z);
            sheet(b, mid, w, height, j * 2 + lo);
        }
    }
    // The broadside opening for the gangway closes before departure.
    for (lo, hi) in [(-4.1, -2.), (-2., 0.)] {
        let p = SHIP + E * ((lo + hi) * 0.5) + Y * (DECK + 0.426) + S * 3.336;
        let mut panel = Model::new();
        box_at(
            &mut panel,
            Mat::Wood,
            Vec3::ZERO,
            vec3((hi - lo) * 0.5 + 0.021, 0.452, 0.084),
            VELLUM,
        );
        part(&mut panel, Mat::Gold, BRASS).tube(
            &[W * 1.057 + Y * 0.457, E * 1.057 + Y * 0.457],
            0.099,
            0.099,
            9,
        );
        moving(b, p, Motion::Offshore(Part::Gangway), panel);
    }
    jib(b);
    swash(b);
    gulls(b);
    light(b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_helm_tracks_the_ship_and_the_sail_clears_the_deck() {
        let pt = SHIP + Y * DECK;
        for tick in 0..(SECONDS * 60.) as i32 {
            let t = tick as f32 / 60.;
            let xf = sail(t);
            assert!((xf.transform_point3(SHIP) - place(t)).length() < 0.001);
            assert!((xf.transform_point3(pt).y - DECK).abs() < 0.201);
            for still in [false, true] {
                let (eye, aim, fov) = view(t, still);
                assert!(eye.distance(aim) > 2.65 && eye.y > 2.61 && fov > 0.68);
            }
            for k in 0..4 {
                assert!(Part::Cloth(k).at(SHIP, t).determinant() > 0.);
            }
        }
    }
}
