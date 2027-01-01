//! The gilded reed boat. Its keel, the feet on the planks and the
//! open ribs of its sail all travel in the same moving frame.
use super::{
    carving::{PLUM, UMBER},
    *,
};
use crate::world::terrain::smooth;
pub(super) const DURATION: f32 = 11.86;
const DOCK: Vec3 = vec3(72., 7., 119.27);
const HINGE: Vec3 = vec3(0., 1.24, 0.98);
const LEAVES: usize = 8;
const STEP: f32 = 0.173;
const VERTICAL: f32 = 7.86;
pub(super) fn transform(t: f32) -> (Vec3, Quat) {
    let rise = smooth(0.79, 8.84, t);
    let sail = smooth(3.1, 12.84, t);
    let drift = (t - 4.26).max(0.);
    let pos = DOCK
        + vec3(
            0.69 * drift * drift + 1.82 * sail,
            47.7 * rise + 2.87 * sail,
            12.64 * sail,
        );
    let yaw = -0.34 * sail;
    let pitch = smooth(1.11, 4.38, t) * (0.117 * (1. - sail) + 0.026 * (t * 1.6).sin());
    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(pitch);
    (pos, rot)
}
#[cfg(test)]
fn passage(t: f32) -> Mat4 {
    let (pos, rot) = transform(t);
    Mat4::from_rotation_translation(rot, pos) * Mat4::from_translation(-DOCK)
}
pub(super) fn view(t: f32, still: bool) -> (Vec3, Vec3, f32) {
    let (pos, _) = transform(t);
    if still {
        return (pos + vec3(0., 5.6, -10.93), pos + Y * 3.67, 1.046);
    }
    let flight = smooth(3.14, 10.91, t);
    let approach = smooth(0., 3.42, t);
    let angle = -0.19 + 0.32 * approach - 0.66 * flight;
    let radius = 10.39 + 1.13 * approach + 14.83 * flight;
    let offset = vec3(
        radius * angle.sin(),
        4.81 + 0.91 * approach + 5.42 * flight,
        -radius * angle.cos(),
    );
    let focus = pos + Y * (2.18 + 1.47 * approach - 2.5 * flight) + X * 2.68 * flight;
    (pos + offset, focus, 1.036 - 0.139 * flight)
}
pub(super) fn rib(t: f32, k: usize) -> (Vec3, Quat) {
    let (p, rot) = transform(t);
    let j = k % LEAVES;
    let sign = if k >= LEAVES { 1. } else { -1. };
    let spread = smooth(0.11, 3.91, t);
    let phase = (j as f32 + 0.5) * (0.019 + spread * (STEP - 0.019));
    let q = Quat::from_rotation_z(-sign * phase);
    (
        p + rot * (HINGE + Z * (0.027 * (j as f32 - 4.) * (1. - spread))),
        rot * q,
    )
}

fn rib_model(i: usize) -> Model {
    let mut m = Model::new();
    let k = i % LEAVES;
    let style = [INK, JADE, SAND, CLAY, BRASS, LAPIS, PLUM, JADE][k];
    let length = VERTICAL * (1. - 0.0143 * k as f32);
    // Each wedge has a stiff luff and a belly. Both sides are finished
    // because the sail turns past the eye as the boat leaves the dock.
    let panel = |u: f32, v: f32| {
        let a = (u - 0.5) * STEP;
        let edge = 0.34 * (PI * u).sin();
        let span = 0.54 + (length - 0.54 - edge) * v;
        let puff = (0.12 + 0.24 * (PI * u).sin()) * (PI * v).sin();
        vec3(span * a.sin(), span * a.cos(), puff)
    };
    let g = buf(&mut m, Mat::Cloth);
    for (a, d, tone) in [
        (0., 0.27, BRASS),
        (0.27, 0.36, CLAY),
        (0.36, 0.423, SAND),
        (0.423, 0.82, style),
        (0.82, 0.88, BRASS),
        (0.88, 1., if k % 2 == 0 { LAPIS } else { JADE }),
    ] {
        g.tint = tone;
        g.surface(5, 4, |u, v| panel(u, a + (d - a) * v));
        g.surface(5, 4, |u, v| panel(1. - u, a + (d - a) * v) + Z * 0.019);
    }
    let pole: Vec<_> = (0..=12).map(|j| panel(0., j as f32 / 12.)).collect();
    buf(&mut m, Mat::Gold).tube(&pole, 0.073, 0.042, 6);
    let tip = *pole.last().unwrap();
    buf(&mut m, Mat::Ember).cylinder(Frame3::at(tip), 0.106, 0.053, 0.154, 9);
    let chevron = [panel(0.12, 0.7), panel(0.5, 0.78), panel(0.88, 0.7)];
    buf(&mut m, Mat::Gold).tube(&chevron.map(|v| v - Z * 0.041), 0.051, 0.051, 6);
    m
}

// The curved hull starts at the keel and turns out to the gunwale.
// The same geometry supports walking around both ends at the mooring.
fn hull() -> Model {
    let mut m = Model::new();
    let curve = |s: f32, t: f32, d: f32| {
        let u = (s - 0.58).max(0.) / 0.42;
        let lip = u * u;
        let ends = 1. - s.powi(4) * 0.961;
        let z = ends * (0.261 + 1.371 * t.sqrt());
        vec3(
            d * s * (7.62 + 0.87 * t),
            -1.78 * (1. - t) + lip * (2.44 + 0.64 * d),
            z,
        )
    };
    let g = buf(&mut m, Mat::Wood);
    for d in [-1., 1.] {
        for k in [-1., 1.] {
            g.surface(24, 8, |u, v| {
                let s = if d * k > 0. { u } else { 1. - u };
                let p = curve(s, v, d);
                p.with_z(p.z * k)
            });
        }
        g.surface(24, 3, |u, v| {
            let s = if d > 0. { 1. - u } else { u };
            let p = curve(s, 1., d);
            p.with_z(p.z * (2. * v - 1.))
        });
    }
    // Raised planks stop short of the upturned part of the bow.
    for i in -9..=9 {
        let x = i as f32 * 0.491;
        let width = (1. - (x / 8.49).powi(4) * 0.96) * 1.62;
        g.bevel_box(
            Frame3::at(vec3(x, -0.023, 0.)),
            vec3(0.241, 0.049, width),
            0.014,
        );
    }
    let mast = vec3(0., 0., 0.95);
    g.tube(&[mast, mast + Y * 9.16], 0.19, 0.118, 11);
    g.bevel_box(
        Frame3::at(vec3(0., 0.54, 0.92)),
        vec3(0.88, 0.57, 0.43),
        0.16,
    );
    for d in [-1., 1.] {
        for k in [-1., 1.] {
            for i in 0..6 {
                let t = [0.24, 0.45, 0.63, 0.79, 0.9, 1.][i];
                let col = [UMBER, CLAY, BRASS, LAPIS, JADE, BRASS][i];
                let path: Vec<_> = (0..=24)
                    .map(|j| {
                        let a = curve(j as f32 / 24., t, d);
                        a.with_z(k * (a.z + 0.047))
                    })
                    .collect();
                let g = buf(&mut m, if i == 5 { Mat::Gold } else { Mat::Cloth });
                g.tint = col;
                g.tube(&path, 0.109, 0.119, 7);
            }
            for j in 1..=6 {
                let a = curve(j as f32 * 0.119, 0.6, d);
                let p = a.with_z(k * (a.z + 0.134));
                let side = Y.cross(Z * k);
                let g = buf(&mut m, Mat::Gold);
                g.tube(
                    &[
                        p - side * 0.29 + Y * 0.18,
                        p - Y * 0.19,
                        p + side * 0.29 + Y * 0.18,
                    ],
                    0.057,
                    0.067,
                    6,
                );
            }
        }
        let end = curve(1., 1., d).with_z(0.);
        let g = buf(&mut m, Mat::Gold);
        g.lathe(
            Frame3::at(end),
            &[
                (0.25, -0.59),
                (0.47, -0.16),
                (0.26, 0.22),
                (0.47, 0.51),
                (0., 0.57),
            ],
            12,
            true,
        );
        g.tube(
            &[
                end,
                end + Y * 0.73,
                end + Y * 0.86 - X * d * 0.67,
                end + Y * 0.39 - X * d * 0.72,
            ],
            0.19,
            0.136,
            9,
        );
        for t in [0.64, 0.89] {
            let tie = curve(t, 1., d).with_z(0.24);
            buf(&mut m, Mat::Wood).tube(&[tie, mast + Y * (8.34 + t)], 0.045, 0.038, 6);
        }
        let eye = vec3(d * 6.66, 0.43 + 0.14 * d, -1.23);
        let axis = Frame3 {
            at: eye,
            rot: Quat::from_rotation_x(-PI * 0.5),
        };
        buf(&mut m, Mat::Gold).cylinder(axis, 0.531, 0.482, 0.145, 16);
        buf(&mut m, Mat::Ember).cylinder(
            Frame3 {
                at: eye - Z * 0.134,
                ..axis
            },
            0.347,
            0.284,
            0.071,
            14,
        );
        let ink = buf(&mut m, Mat::Cloth);
        ink.tint = INK;
        ink.tube(
            &[
                eye - X * d * 0.78 - Z * 0.14,
                eye + Y * 0.51 - Z * 0.15,
                eye + X * d * 0.66 + Y * 0.6 - Z * 0.13,
            ],
            0.071,
            0.114,
            7,
        );
    }
    let axis = |at| Frame3 {
        at,
        rot: Quat::from_rotation_x(-PI * 0.5),
    };
    for (p, r) in [
        (HINGE - Z * 0.08 + Y * 1.13, 0.631),
        (mast + Y * 9.22, 0.54),
    ] {
        buf(&mut m, Mat::Gold).cylinder(axis(p), r, r * 0.88, 0.226, 21);
        buf(&mut m, Mat::Ember).cylinder(axis(p - Z * 0.214), r * 0.71, r * 0.64, 0.091, 22);
    }
    m
}
pub(super) fn moor(b: &mut Builder) {
    figure(b, hull(), DOCK, Motion::Barge);
    for i in 0..LEAVES * 2 {
        figure(b, rib_model(i), DOCK, Motion::Wing(i));
    }
    // The ship rests in the mouth of a high open portal. Its two towers
    // frame the hull until the camera clears their roof.
    for k in [-1., 1.] {
        let wall = vec3(72. + 9.72 * k, 7., 122.84);
        carving::pylon(b, wall, -Z, 14.27 - 0.91 * k, 3.69, 491);
        carving::obelisk(b, vec3(72. + 4.96 * k, 5., 111.71), 13.24, 0.94, -Z);
        sunrise::brazier(b, vec3(72. + 3.21 * k, 5., 110.71));
        carving::palm_tree(b, vec3(72. + 10.63 * k, 1., 102.61), 11.62, 5.04, 841);
        cliffs::rim(b, vec3(72. + 10.31 * k, 1., 103.2), 1.16, 311);
        let tower = vec3(72. + k * 9.95, 5., 99.77);
        art::standard(b, tower + Y * 10.63 - Z * 1.59, -Z, 6.23, 0.81, JADE);
    }
    carving::frieze(b, vec3(72., 10.41, 120.94), -Z, 12.11, 116);
}

pub(super) fn pollen(f: &mut Frame, t: f32) {
    use crate::world::terrain::hash;
    if t < 1.31 {
        return;
    }
    for j in 0..197 {
        let a = hash(j, 630, 5);
        let age = (t + a * 3.34).rem_euclid(3.34);
        if age > t - 1.31 {
            continue;
        }
        let (p, q) = transform(t - age);
        let x = hash(j, 245, 8) * 13.62 - 6.81;
        let z = if j % 2 == 0 { -1. } else { 1. };
        let pos = p + q * vec3(
            x - 1.14 * age,
            -0.73 - age * (0.74 + hash(j, 4, 2)),
            z * (1.17 + age * 1.46),
        );
        f.particles.push(Particle {
            pos,
            size: 0.042 + a * 0.12,
            rot: a * PI,
            color: vec4(1., 0.83, 0.31, 1. - age / 3.34),
            sprite: Sprite::Soft,
            additive: true,
            stretch: Vec3::ZERO,
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_hub_sails_with_the_player() {
        for n in 0..720 {
            let t = n as f32 / 60.;
            let xf = passage(t);
            for j in [0, LEAVES * 2 - 1] {
                let (p, q) = rib(t, j);
                assert!(p.distance(xf.transform_point3(DOCK + HINGE)) < 0.14);
                assert!(q.is_normalized());
            }
            for mode in [true, false] {
                let (eye, focus, fov) = view(t, mode);
                assert!(eye.distance(focus) > 9. && fov.is_finite());
                assert!(eye.distance(xf.transform_point3(DOCK + Y)) < 34.);
            }
        }
        assert_eq!(passage(0.), Mat4::IDENTITY);
        assert!(transform(DURATION).0.y > 54.);
    }
}
