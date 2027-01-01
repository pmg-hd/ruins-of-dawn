//! Twelve cases, following the order of the profile's chapters. Objects
//! left where they were found are represented by rubbings and facsimiles.
use super::*;
use crate::chapter::Chapter;
use Chapter::*;
const ONYX: Vec3 = vec3(0.059, 0.064, 0.132);
const VELVET: Vec3 = vec3(0.429, 0.128, 0.194);

pub(crate) fn plinth(i: usize) -> Vec3 {
    let sign = if i < 6 { 1. } else { -1. };
    vec3(
        -15. + (2.5 - (i % 6) as f32) * 1.932 * sign,
        0.,
        sign * 4.255,
    )
}

fn page(m: &mut Model, c: Chapter) {
    let p = Y * 0.544;
    box_at(m, Mat::Wood, p, vec3(0.404, 0.518, 0.066), NUT);
    for a in [-1., 1.] {
        let end = p + Y * 0.51 * a;
        part(m, Mat::Gold, BRASS).tube(&[end - X * 0.429, end + X * 0.429], 0.048, 0.048, 12);
        box_at(
            m,
            Mat::Cloth,
            p + Z * 0.073 * a,
            vec3(0.354, 0.475, 0.015),
            CREAM,
        );
    }
    let face = p + Z * 0.099;
    let pen = part(m, Mat::Cloth, BLUE);
    for x in [-0.204, 0., 0.204] {
        pen.tube(
            &[face + X * x - Y * 0.409, face + X * x + Y * 0.401],
            0.006,
            0.006,
            4,
        );
        pen.tube(
            &[face - X * 0.293 + Y * x, face + X * 0.289 + Y * x],
            0.006,
            0.006,
            4,
        );
    }
    let q = face + Z * 0.017;
    match c {
        Harbour => {
            let g = part(m, Mat::Cloth, BARK);
            let points = [
                (-0.19, 0.413),
                (-0.096, 0.217),
                (-0.187, 0.168),
                (-0.261, 0.032),
                (-0.108, -0.124),
                (0.108, -0.043),
                (0.239, -0.154),
                (0.129, -0.319),
                (0.021, -0.383),
            ];
            g.tube(&points.map(|(x, y)| q + vec3(x, y, 0.)), 0.017, 0.017, 6);
            let wax = q - X * 0.201 - Y * 0.258;
            rivet(part(m, Mat::Cloth, RED), wax, Z, 0.091);
            for k in -1..=1 {
                box_at(
                    m,
                    Mat::Cloth,
                    face + X * 0.166 + Y * (0.31 + k as f32 * 0.047) + Z * 0.018,
                    vec3(0.101, 0.009, 0.012),
                    PINE,
                );
            }
        }
        Court => {
            let g = part(m, Mat::Cloth, PINE);
            for sign in [1., -1.] {
                let path = [
                    (0., -0.353),
                    (0.163, -0.186),
                    (0.219, 0.035),
                    (0.139, 0.195),
                    (0., 0.362),
                ];
                g.tube(
                    &path.map(|(x, y)| q + vec3(x * sign, y, 0.)),
                    0.023,
                    0.023,
                    7,
                );
                for k in 0..3 {
                    let p = q - Y * 0.205 + Y * (0.129 * k as f32);
                    g.tube(&[p, p + X * 0.137 * sign + Y * 0.135], 0.016, 0.011, 6)
                }
            }
            g.tube(&[q - Y * 0.337, q + Y * 0.319], 0.017, 0.012, 6);
        }
        _ => {
            ring(part(m, Mat::Trim, SEA), q, Z, 0.285, 0.018, 24);
            for k in 0..8 {
                let a = TAU * k as f32 / 8.;
                let d = vec3(a.sin(), a.cos(), 0.);
                part(m, Mat::Gold, SAFFRON).tube(&[q + d * 0.111, q + d * 0.245], 0.051, 0.006, 6);
            }
            rivet(part(m, Mat::Trim, MINT), q, Z, 0.127);
        }
    }
}
fn upright(m: &mut Model, mat: Mat, tone: Vec3, points: &[(f32, f32)]) {
    part(m, mat, tone).lathe(Frame3::at(Vec3::ZERO), points, 24, true);
}
fn relic(c: Chapter) -> Model {
    let mut m = Model::new();
    let p = Y * 0.501;
    match c {
        Prologue | Court | Harbour => page(&mut m, c),
        Necropolis => {
            let d = vec3(0.476, 0.879, 0.).normalize();
            part(&mut m, Mat::Gold, BRASS).tube(&[p - d * 0.628, p + d * 0.632], 0.031, 0.043, 10);
            part(&mut m, Mat::Trim, ONYX).lathe(
                Frame3 {
                    at: p + d * 0.044,
                    rot: Quat::from_rotation_arc(Y, d),
                },
                &[
                    (0.059, 0.),
                    (0.154, 0.188),
                    (0.193, 0.445),
                    (0.162, 0.603),
                    (0.027, 0.734),
                ],
                5,
                false,
            );
            for h in [0.186, 0.49] {
                ring(
                    part(&mut m, Mat::Trim, MINT),
                    p + d * h,
                    d,
                    if h < 0.21 { 0.147 } else { 0.187 },
                    0.013,
                    12,
                );
            }
            part(&mut m, Mat::Gold, BRASS).tube(
                &[p - d * 0.241 - Y * 0.283, p - d * 0.241],
                0.032,
                0.026,
                7,
            );
        }
        Canopy => {
            upright(
                &mut m,
                Mat::Gold,
                CLAY,
                &[
                    (0., 0.),
                    (0.228, 0.081),
                    (0.293, 0.302),
                    (0.233, 0.49),
                    (0.097, 0.693),
                    (0., 0.968),
                ],
            );
            for k in 0..7 {
                let d = yaw_dir(k as f32 * TAU / 7.);
                let s = Y.cross(d);
                part(&mut m, Mat::Trim, MINT).tube(
                    &[
                        Y * 0.089 + d * 0.185,
                        Y * 0.289 + d * 0.292 + s * 0.103,
                        Y * 0.591 + d * 0.202,
                        Y * 0.827 + d * 0.09 - s * 0.089,
                    ],
                    0.031,
                    0.011,
                    7,
                );
            }
        }
        Pass => {
            let g = part(&mut m, Mat::Trim, PINE);
            g.tube(
                &[
                    vec3(-0.348, 0., 0.),
                    vec3(-0.348, 0.878, 0.),
                    vec3(0., 1.121, 0.),
                    vec3(0.348, 0.878, 0.),
                    vec3(0.348, 0., 0.),
                ],
                0.034,
                0.034,
                8,
            );
            for (n, h) in [(-1., 0.197), (0., 0.078), (1., 0.273)] {
                let d = X * n * 0.19;
                part(&mut m, Mat::Gold, BRASS).tube(&[d + Y * h, d + Y * 0.919], 0.067, 0.048, 12);
                for j in 0..3 {
                    ring(
                        part(&mut m, Mat::Trim, SEA),
                        d + Y * (h + 0.071 + j as f32 * 0.159),
                        Y,
                        0.067,
                        0.016,
                        13,
                    )
                }
            }
        }
        Roots | Mine => {
            let (tone, handle) = if c == Roots {
                (BRASS, SEA)
            } else {
                (CLAY, VELVET)
            };
            upright(
                &mut m,
                Mat::Gold,
                tone,
                &[
                    (0., 0.),
                    (0.384, 0.025),
                    (0.391, 0.145),
                    (0.267, 0.211),
                    (0.211, 0.338),
                    (0., 0.35),
                ],
            );
            upright(
                &mut m,
                Mat::Trim,
                handle,
                &[
                    (0.176, 0.234),
                    (0.118, 0.512),
                    (0.219, 0.707),
                    (0.167, 0.818),
                    (0., 0.939),
                ],
            );
            for t in [0.345, 0.661] {
                ring(
                    part(&mut m, Mat::Gold, BRASS),
                    Y * t,
                    Y,
                    if t < 0.4 { 0.165 } else { 0.21 },
                    0.024,
                    16,
                )
            }
            if c == Roots {
                let tip = Y * 0.835;
                for n in [-1., 1.] {
                    part(&mut m, Mat::Gold, BRASS).tube(
                        &[
                            tip,
                            tip + X * (0.229 * n) + Y * 0.162,
                            tip + X * (0.247 * n) + Y * 0.276,
                        ],
                        0.045,
                        0.023,
                        8,
                    );
                }
            }
        }
        Keep => {
            upright(
                &mut m,
                Mat::Marble,
                CREAM,
                &[
                    (0., 0.),
                    (0.362, 0.019),
                    (0.374, 0.127),
                    (0.244, 0.176),
                    (0.218, 0.613),
                    (0.327, 0.749),
                    (0.32, 0.83),
                    (0., 0.83),
                ],
            );
            ring(
                part(&mut m, Mat::Gold, BRASS),
                Y * 0.664,
                Y,
                0.276,
                0.052,
                16,
            );
            for i in 0..6 {
                let a = TAU * i as f32 / 6.;
                part(&mut m, Mat::Marble, CREAM).bevel_box(
                    Frame3::yaw(Y * 0.869 + yaw_dir(a) * 0.242, a),
                    vec3(0.082, 0.11, 0.073),
                    0.013,
                )
            }
            for i in 0..4 {
                rivet(
                    part(&mut m, Mat::Trim, COVE),
                    Y * 0.496 + yaw_dir(i as f32 * FRAC_PI_2) * 0.22,
                    yaw_dir(i as f32 * FRAC_PI_2),
                    0.062,
                )
            }
        }
        Basalt | Orrery | Lagoon => {
            upright(
                &mut m,
                Mat::Gold,
                BRASS,
                &[(0., 0.), (0.255, 0.022), (0.197, 0.063), (0., 0.199)],
            );
            ring(
                part(&mut m, Mat::Trim, if c == Basalt { CLAY } else { SEA }),
                p,
                Z,
                0.414,
                0.035,
                32,
            );
            ring(part(&mut m, Mat::Gold, BRASS), p, Z, 0.377, 0.025, 32);
            let n = match c {
                Lagoon => 8,
                Orrery => 5,
                _ => 6,
            };
            if c != Orrery {
                ellipse(
                    part(&mut m, Mat::Trim, if c == Basalt { ONYX } else { CREAM }),
                    p,
                    vec3(0.379, 0.379, 0.145),
                    Quat::IDENTITY,
                    24,
                );
            }
            if c == Orrery {
                ring(
                    part(&mut m, Mat::Gold, BRASS),
                    p + Y * 0.488,
                    Z,
                    0.111,
                    0.027,
                    16,
                );
                ring(part(&mut m, Mat::Gold, BRASS), p, Z, 0.207, 0.031, 20);
            }
            for k in 0..n {
                let a = k as f32 * TAU / n as f32;
                let d = vec3(a.sin(), a.cos(), 0.);
                let center = if c == Orrery { p } else { p + Z * 0.153 };
                let line = if c == Basalt {
                    p + d * 0.293 + Z * 0.115
                } else {
                    center
                };
                let color = if k == 0 && c == Lagoon { RED } else { BRASS };
                part(&mut m, Mat::Trim, color).tube(
                    &[line, p + d * 0.38 + Z * 0.076],
                    0.036,
                    0.011,
                    7,
                );
            }
            rivet(part(&mut m, Mat::Gold, BRASS), p + Z * 0.142, Z, 0.069);
        }
        Home => unreachable!(),
    }
    m
}

fn medallion(dir: Vec3) -> Model {
    let mut m = Model::new();
    ring(
        part(&mut m, Mat::Gold, BRASS),
        Vec3::ZERO,
        dir,
        0.094,
        0.015,
        12,
    );
    rivet(part(&mut m, Mat::Ember, SAFFRON), Vec3::ZERO, dir, 0.069);
    for i in 0..8 {
        let d = yaw_dir(i as f32 * TAU / 8.);
        let d = vec3(d.x, d.z, 0.);
        part(&mut m, Mat::Gold, BRASS).tube(&[d * 0.09, d * 0.146], 0.024, 0.005, 6);
    }
    m
}

fn cabinet(b: &mut Builder, h: &mut House, i: usize, c: Chapter) {
    let p = plinth(i);
    let n = -Z * p.z.signum();
    let mid = p + Y * 1.125;
    let blue = if i % 3 == 1 { SEA } else { COVE };
    block(b, Mat::Wood, p + Y * 0.491, vec3(0.787, 0.494, 0.617), PINE);
    block(
        b,
        Mat::Marble,
        p + Y * 1.012,
        vec3(0.85, 0.091, 0.686),
        LIME,
    );
    block(
        b,
        Mat::Marble,
        p + Y * 0.13,
        vec3(0.833, 0.137, 0.658),
        WALL,
    );
    trim(
        b,
        Mat::Wood,
        p + Y * 0.571 + n * 0.636,
        vec3(0.673, 0.24, 0.04),
        blue,
    );
    trim(
        b,
        Mat::Gold,
        p + Y * 0.873 + n * 0.624,
        vec3(0.74, 0.026, 0.038),
        BRASS,
    );
    let plaque = p + Y * 0.569 + n * 0.69;
    for j in 0..6 {
        let mut m = Model::new();
        ring(
            part(&mut m, Mat::Trim, BARK),
            Vec3::ZERO,
            n,
            0.093,
            0.014,
            12,
        );
        rivet(part(&mut m, Mat::Trim, INK), Vec3::ZERO, n, 0.077);
        h.put(b, m, plaque + n * 0.016, Motion::Socket(i, j));
        h.put(b, medallion(n), plaque + n * 0.039, Motion::Sun(i, j));
    }
    // Rests on the stone rim even when nothing has been recovered.
    turn(
        b,
        Mat::Cloth,
        blue,
        mid,
        &[(0.52, -0.03), (0.443, 0.084), (0., 0.085)],
        18,
    );
    hoop(b, mid + Y * 0.048, Y, 0.493, 0.033, Mat::Gold, BRASS);
    h.put(b, relic(c), mid + Y * 0.086, Motion::Trophy(i, dir_yaw(n)));
    // Inset niches protect the objects from direct sun.
    let q = p - n * 0.735;
    block(b, Mat::Wood, q + Y * 1.587, vec3(0.963, 1.571, 0.092), NUT);
    trim(
        b,
        Mat::Cloth,
        q + Y * 1.953 + n * 0.147,
        vec3(0.883, 1.095, 0.046),
        if i % 3 == 1 { VELVET } else { PINE },
    );
    hoop(
        b,
        q + Y * 1.912 + n * 0.219,
        n,
        0.779,
        0.021,
        Mat::Trim,
        SAFFRON,
    );
    let cap = q + Y * 3.169 + n * 0.537;
    block(b, Mat::Wood, cap, vec3(1.012, 0.096, 0.706), BARK);
    trim(
        b,
        Mat::Gold,
        cap + n * 0.706,
        vec3(0.954, 0.027, 0.035),
        BRASS,
    );
    trim(
        b,
        Mat::Ember,
        cap - Y * 0.142 + n * 0.376,
        vec3(0.423, 0.048, 0.076),
        CREAM,
    );
    if i % 2 == 0 {
        lamp(
            b,
            cap - Y * 0.643 + n * 0.946 - X * p.z.signum() * 0.961,
            vec3(1.847, 1.473, 0.947),
            3.92,
        );
    }
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    for (i, c) in Chapter::ALL.into_iter().enumerate() {
        cabinet(b, h, i, c)
    }
    for s in [-1., 1.] {
        let q = vec3(-15., 0., s * 4.778);
        // Continuous bookcases return to the wall. There is no empty lane behind them.
        block(
            b,
            Mat::Wood,
            q + Z * s * 0.971 + Y * 0.917,
            vec3(5.821, 0.957, 0.871),
            BARK,
        );
        for k in -3..=3 {
            let p = q + X * (k as f32) * 1.932;
            block(b, Mat::Wood, p + Y * 1.558, vec3(0.086, 1.583, 0.128), SEA);
            trim(
                b,
                Mat::Trim,
                p + Y * 2.944,
                vec3(0.147, 0.092, 0.217),
                BRASS,
            );
        }
        let p = vec3(-15., 0.026, s * 1.784);
        trim(b, Mat::Cloth, p, vec3(5.591, 0.017, 0.073), VELVET);
        for j in -4..=4 {
            let p = p + X * (j as f32 * 1.129);
            angled(
                b,
                Mat::Cloth,
                p + Y * 0.032,
                vec3(0.118, 0.009, 0.118),
                Quat::from_rotation_y(PI * 0.25),
                SAFFRON,
                0.006,
            );
        }
    }
    for x in [-19.138, -15., -10.977] {
        hanging_lamp(b, vec3(x, 3.819, 0.), 1.41, 0.311)
    }
}
