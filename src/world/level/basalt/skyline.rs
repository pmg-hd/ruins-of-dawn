//! Return to the strand on the two brake cables. The camera and the
//! character palette use precisely the translation of the lamp car.
use super::*;
use cycles::ease;
pub(super) const TIME: f32 = 15.141;
pub(super) const TOP: Vec3 = vec3(-117.972, 60., -60.);
const END: Vec3 = vec3(-48.005, 6.11, -143.56);
pub(super) const THROAT: Vec3 = vec3(-20., 8., 40.);
#[derive(Default)]
pub(super) struct Return {
    car: usize,
    lens: usize,
    rays: usize,
    flare: usize,
    spill: usize,
    crown: usize,
}
pub(super) fn offset(t: f32) -> Vec3 {
    (END - TOP) * ease((t - 1.513) / 11.382)
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let p = TOP + offset(t);
    let (eye, target, fov) = if reduced {
        let a = vec3(-10.35, 4.648, -16.243);
        (p + a, p + vec3(1.278, 2.237, 0.77), 0.882)
    } else if t < 2.723 {
        (
            p + vec3(-1.171 + t * 0.267, 2.022, -2.403),
            p + vec3(0.682, 1.319, 0.),
            0.952,
        )
    } else if t < 5.37 {
        (
            p + vec3(11.674, 3.761, 6.948 + 0.703 * t),
            p + vec3(1.153, 0.549, -0.941),
            0.912,
        )
    } else if t < 8.79 {
        (
            p + vec3(-16.068, 4.713, -20.832),
            p + vec3(10.731, 4.291, 11.921),
            0.924,
        )
    } else if t < 11.45 {
        (
            vec3(36.312, 50.699, -12.531)
                .lerp(vec3(16.213, 45.7, -18.718), ease((t - 8.79) / 2.66)),
            THROAT + Y * 21.347,
            0.947,
        )
    } else {
        let u = (t - 11.45).max(0.);
        (
            p + vec3(-8.918 - 1.728 * u, 2.398 + 1.721 * u, -8.497 - u * 2.215),
            p + vec3(4.137, 2.084 + 1.107 * u, 4.576),
            0.817,
        )
    };
    *c = Camera {
        eye,
        target,
        fov_y: fov,
        ..Default::default()
    };
}
impl Return {
    pub fn draw(&self, k: &Kiln, time: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        let t = k.depart.unwrap_or(0.);
        let p = TOP + offset(t);
        let id = Quat::IDENTITY;
        put(self.car, p, id);
        if !f.contains(&BlackLens) {
            put(
                self.lens,
                H + vec3(0., 1.762, -6.494),
                Quat::from_rotation_y(time * 1.134),
            )
        }
        if k.depart.is_none() {
            return;
        }
        let q = p + vec3(1.671, 1.937, 0.);
        put(self.lens, q, Quat::from_rotation_y(1.179 + 0.772 * t));
        let a = ease((t - 0.5) * 0.7);
        put(
            self.rays,
            q,
            Quat::from_rotation_y(1.032) * Quat::from_rotation_z(t * 0.412),
        );
        for j in 0..16 {
            let u = TAU * j as f32 / 16. + t * 0.891;
            put(
                self.flare,
                q + vec3(u.cos(), u.sin(), 0.646 * u.cos())
                    * a
                    * (0.841 + 0.312 * (t * 2.89).sin()),
                id,
            );
        }
        if t > 5.43 {
            for j in 0..74 {
                let f = j as f32;
                let spark = (t - 5.43 - 0.052 * f).max(0.);
                if spark <= 0. {
                    continue;
                }
                let angle = f * 2.42;
                let u = spark.rem_euclid(6.41);
                let d = vec3(angle.cos(), 0., angle.sin());
                let v = Y * (30.13 + f.sin() * 6.895) + d * (3.97 + 2.72 * f.cos());
                let delta = v - Y * 6.321 * u;
                let r = THROAT + delta * u;
                if r.y > THROAT.y {
                    put(
                        self.spill,
                        r,
                        Quat::from_rotation_arc(Y, (v - Y * 12.642 * u).normalize_or(Y)),
                    )
                }
            }
            for j in 0..29 {
                let n = j as f32;
                let a = n * 2.39996;
                let elapsed = t - 5.43 - n * 0.034;
                if elapsed < 0. {
                    continue;
                }
                let u = elapsed.rem_euclid(3.117 + n.sin() * 0.221);
                let d = vec3(a.sin(), 0., a.cos());
                let v = Y * (22.37 + 1.758 * n.sin() + 0.697 * (2.431 * n).sin())
                    + d * (2.324 + n.cos() * 1.266);
                let r = THROAT + (v - Y * 7.496 * u) * u;
                if r.y > THROAT.y {
                    let rot = Quat::from_rotation_y(a + t * 1.281)
                        * Quat::from_rotation_x((n + t * 2.447).sin() * 0.52);
                    put(self.crown, r, rot)
                }
            }
        }
    }
}
impl Kiln {
    pub(crate) fn lights(&self, all: &mut Vec<PointLight>) {
        if let Some(t) = self.depart {
            all.push(PointLight {
                pos: TOP + offset(t) + Y * 2.619,
                color: vec3(5.726, 2.782, 0.396),
                radius: 10.469,
            });
            if t > 5.43 {
                all.push(PointLight {
                    pos: THROAT + Y * 21.143,
                    color: vec3(7.412, 1.328, 0.132),
                    radius: 53.476,
                });
            }
        }
    }
}
fn car(b: &mut Builder, w: &mut Molds) {
    let mut m = Model::new();
    let mut hull = Buf::default();
    box_at(
        &mut m,
        Mat::Wood,
        -Y * 0.284,
        vec3(3.022, 0.284, 2.863),
        SALT,
    );
    hull.bevel_box(Frame3::at(-Y * 0.284), vec3(2.979, 0.284, 2.81), 0.);
    for k in [-1., 1.] {
        let edge = Z * 2.662 * k;
        let outside = edge + Z * (0.186 * k);
        for u in [-0.38, 0.039, 1.331] {
            box_at(
                &mut m,
                Mat::Trim,
                outside + Y * u,
                vec3(2.973, 0.067, 0.092),
                if u < 0. { INK } else { BRASS },
            );
        }
        let shield = outside + Y * 0.692;
        let steel = part(&mut m, Mat::Trim, BRASS);
        ring(steel, shield, Z, 0.531, 0.072, 20);
        for j in 0..12 {
            let a = j as f32 * PI / 6.;
            let n = vec3(a.cos(), a.sin(), 0.);
            steel.tube(&[shield + n * 0.187, shield + n * 0.539], 0.051, 0.048, 6);
        }
        ball(part(&mut m, Mat::Glow, JADE), shield + Z * 0.029 * k, 0.208);
        for s in [-1., 1.] {
            for j in 0..3 {
                let q = shield + X * s * (0.809 + j as f32 * 0.617);
                box_at(&mut m, Mat::Tiles, q, vec3(0.259, 0.484, 0.094), OXIDE);
                for v in [-1., 1.] {
                    rivet(
                        part(&mut m, Mat::Gold, SALT),
                        q + Y * 0.327 * v + Z * k * 0.094,
                        Z * k,
                        0.067,
                    )
                }
            }
            let rail = edge + X * s * 2.642;
            for y in [0.437, 1.074, 2.65] {
                let q = rail + Y * y;
                part(&mut m, Mat::Trim, INK).tube(&[q - Y * 0.133, q + Y * 0.147], 0.237, 0.249, 9);
            }
            part(&mut m, Mat::Trim, OXIDE).tube(
                &[
                    rail + Y * 1.658 - X * s * 1.716,
                    rail - X * s * 0.59 + Y * 2.193,
                    rail + Y * 2.967,
                ],
                0.103,
                0.111,
                7,
            );
        }
        box_at(
            &mut m,
            Mat::Trim,
            edge + Y * 0.748,
            vec3(2.938, 0.859, 0.123),
            FLINT,
        );
        hull.bevel_box(Frame3::at(edge + Y * 0.748), vec3(2.893, 0.841, 0.103), 0.);
        box_at(
            &mut m,
            Mat::Gold,
            edge + Y * 1.557,
            vec3(3.097, 0.116, 0.167),
            BRASS,
        );
        for s in [-1., 1.] {
            let p = edge + X * s * 2.64;
            part(&mut m, Mat::Trim, BRASS).tube(
                &[p - Y * 0.28, p + Y * 2.9, edge * 0.34 + Y * 5.187],
                0.136,
                0.188,
                9,
            );
            hull.tube(
                &[p - Y * 0.28, p + Y * 2.9, edge * 0.34 + Y * 5.187],
                0.136,
                0.188,
                9,
            );
        }
    }
    for i in -2..=2 {
        box_at(
            &mut m,
            Mat::Trim,
            X * i as f32 * 1.297 - Y * 0.623,
            vec3(0.148, 0.126, 2.879),
            INK,
        )
    }
    let hub = vec3(1.672, 1.651, 0.);
    for h in [-1.387, -1.097, -0.721, -0.521] {
        let p = hub + Y * h;
        ring(
            part(&mut m, Mat::Trim, BRASS),
            p,
            Y,
            0.312 - h * 0.137,
            0.051,
            16,
        );
    }
    for s in [-1., 1.] {
        let a = hub + Z * s * 0.742;
        part(&mut m, Mat::Trim, INK).tube(
            &[hub - Y * 1.43, a - Y * 0.708, a + Y * 0.189],
            0.132,
            0.073,
            8,
        );
    }
    part(&mut m, Mat::Trim, INK).tube(&[hub - Y * 1.893, hub], 0.539, 0.293, 12);
    hull.tube(&[hub - Y * 1.893, hub], 0.539, 0.293, 12);
    ring(
        part(&mut m, Mat::Gold, BRASS),
        hub + Y * 0.276,
        X,
        0.781,
        0.09,
        24,
    );
    ring(&mut hull, hub + Y * 0.276, X, 0.781, 0.09, 24);
    for s in [-1., 1.] {
        let a = Z * 0.913 * s + Y * 5.187;
        part(&mut m, Mat::Trim, INK).tube(&[a - X * 2.762, a + X * 2.762], 0.219, 0.224, 9);
    }
    let d = (END - TOP).with_y(0.).normalize();
    let side = Y.cross(d);
    for k in [-1., 1.] {
        let p = side * 0.912 * k + Y * 5.348;
        for tooth in [-1., 1.] {
            let q = p + side * 0.357 * tooth;
            ring(part(&mut m, Mat::Trim, INK), q, side, 0.491, 0.117, 14);
            ball(part(&mut m, Mat::Gold, BRASS), q, 0.182);
        }
        part(&mut m, Mat::Trim, FLINT).tube(&[p, Z * 0.938 * k + Y * 5.187], 0.216, 0.219, 8);
        part(&mut m, Mat::Trim, OXIDE).tube(&[p - side * 0.33, p + side * 0.33], 0.589, 0.589, 14);
        let cable = p - Y * 0.456;
        tube(
            b,
            TOP + cable - d * 3.87 + Y * 1.832,
            END + cable + d * 3.87 - Y * 1.832,
            0.115,
            Mat::Trim,
            BRASS,
        );
    }
    for (q, s) in [(TOP, -1.), (END, 1.)] {
        let beam = q + Y * (4.897 - s * 1.746) + d * s * 3.868;
        for k in [-1., 1.] {
            let p = beam + side * k * 8.34;
            tube(b, p.with_y(-16.), p + Y * 1.13, 0.496, Mat::Trim, FLINT);
            tube(b, p - Y * 1.434, p + Y * 0.618, 0.578, Mat::Trim, BRASS);
            tube(
                b,
                p - Y * 3.486,
                // A short knee at the lower station keeps the strut
                // too steep to walk up into the crosshead.
                beam + side * k * if s > 0. { 6.07 } else { 2.21 },
                0.226,
                Mat::Trim,
                OXIDE,
            );
        }
        girder(
            b,
            beam - side * 8.72,
            beam + side * 8.715,
            0.397,
            0.397,
            Mat::Trim,
            OXIDE,
        );
    }
    let mut parked = Buf::default();
    parked.append(&hull, Mat4::from_translation(TOP));
    b.mesh_hull(&parked, Surface::Wood);
    w.sky.car = b.model(m);
}

pub(super) fn build(b: &mut Builder, w: &mut Molds) {
    car(b, w);
    let p = H - Z * 6.494;
    let mut stone = Buf {
        tint: SALT,
        ..Default::default()
    };
    stone.lathe(
        Frame3::at(p),
        &[
            (1.261, -0.311),
            (1.152, 0.237),
            (0.447, 0.916),
            (0.914, 1.026),
            (0.902, 1.157),
            (0., 1.166),
        ],
        9,
        false,
    );
    cast(b, Mat::Marble, p, &stone);
    lamp(b, p + Y * 3.06, vec3(0.327, 3.59, 4.894), 7.416);
    let mut lens = Model::new();
    part(&mut lens, Mat::Pane, INK).lathe(
        Frame3 {
            at: Vec3::ZERO,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        },
        &[
            (0., -0.248),
            (0.444, -0.129),
            (0.553, 0.),
            (0.421, 0.107),
            (0., 0.23),
        ],
        18,
        true,
    );
    ring(
        part(&mut lens, Mat::Gold, BRASS),
        Vec3::ZERO,
        Z,
        0.541,
        0.064,
        21,
    );
    ring(
        part(&mut lens, Mat::Glow, JADE),
        -Z * 0.157,
        Z,
        0.428,
        0.028,
        19,
    );
    w.sky.lens = b.model(lens);
    let mut rays = Model::new();
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let d = vec3(a.cos(), a.sin(), 0.);
        part(&mut rays, Mat::Ember, BRASS).tube(
            &[d * 0.531, d * if i % 2 == 0 { 1.007 } else { 1.592 }],
            0.117,
            0.014,
            6,
        );
    }
    w.sky.rays = b.model(rays);
    let mut flare = Model::new();
    ball(part(&mut flare, Mat::Glow, SALT), Vec3::ZERO, 0.089);
    w.sky.flare = b.model(flare);
    let mut spill = Model::new();
    part(&mut spill, Mat::Ember, SALT).lathe(
        Frame3::at(Vec3::ZERO),
        &[(0.051, -2.674), (0.338, -0.372), (0.292, 0.381), (0., 0.64)],
        7,
        false,
    );
    w.sky.spill = b.model(spill);
    let mut plume = Model::new();
    // Ragged, incandescent knots with skins of cooling dark glass.
    // They lose height under gravity and sink back into the vent.
    let xf = Frame3::at(Vec3::ZERO);
    part(&mut plume, Mat::Magma, FLAME).lathe(
        xf,
        &[
            (0., -4.932),
            (1.412, -2.479),
            (2.019, -1.056),
            (1.838, 0.702),
            (1.127, 1.461),
            (0., 1.712),
        ],
        8,
        false,
    );
    for i in 0..5 {
        let a = i as f32 * 2.135;
        let d = vec3(a.cos(), 0., a.sin());
        let q = d * (1.674 + 0.193 * a.sin()) + Y * a.cos();
        part(
            &mut plume,
            Mat::Ember,
            if i % 2 == 0 { SALT } else { BRASS },
        )
        .tube(
            &[
                q - Y * 2.729 - d * 0.372,
                q - Y * 0.647,
                q + Y * 0.318,
                q + Y * 0.743 - d * 0.136,
            ],
            0.318,
            0.139,
            7,
        );
    }
    w.sky.crown = b.model(plume);
}
