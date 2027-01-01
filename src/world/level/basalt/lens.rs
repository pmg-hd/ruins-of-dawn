//! The brake drums turn the line towards a fan of black glass.
//! Taking the lens parts the two halves of the aperture.
use super::*;
use thicket::{bed, teeth};
use works::{lampstand, pipe, porthole};

fn winch(b: &mut Builder, at: Vec3, r: f32) {
    let mut g = Buf {
        tint: INK,
        ..Default::default()
    };
    let f = Frame3 {
        at,
        rot: Quat::from_rotation_x(FRAC_PI_2),
    };
    let profile = [
        (0., -1.081),
        (0.93 * r, -1.078),
        (r, -0.812),
        (r, -0.682),
        (0.754 * r, -0.529),
        (0.747 * r, 0.605),
        (r, 0.81),
        (r, 1.134),
        (0.81 * r, 1.286),
        (0., 1.296),
    ];
    g.lathe(f, &profile, 24, false);
    cast(b, Mat::Trim, at, &g);
    let mut wheel = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let mid = at + Z * s * 1.219;
        ring(&mut wheel, mid, Z, r * 0.848, r * 0.063, 26);
        ring(&mut wheel, mid, Z, r * 0.423, 0.087, 21);
        for j in 0..12 {
            let a = j as f32 * PI / 6.;
            let d = vec3(a.cos(), a.sin(), 0.);
            let n = mid + d * r * 0.799;
            wheel.tube(&[mid + Z * s * 0.176, n + Z * s * 0.091], 0.201, 0.102, 7);
            rivet(&mut wheel, n + Z * s * 0.163, Z * s, 0.079);
        }
    }
    let steps: Vec<_> = (0..=117)
        .map(|i| {
            let u = i as f32 / 117.;
            let a = u * TAU * 5.;
            at + vec3(r * 0.772 * a.cos(), r * 0.772 * a.sin(), 1.193 * u - 0.566)
        })
        .collect();
    wheel.tube(&steps, 0.108, 0.108, 8);
    cast(b, Mat::Gold, at, &wheel);
    for s in [-1., 1.] {
        let foot = at + X * r * 0.533 * s;
        tube(
            b,
            foot.with_y(O.y - 8.147),
            foot + Y * 0.661,
            0.572,
            Mat::StoneDeep,
            FLINT,
        );
        let q = foot.with_y(O.y);
        tube(b, q - Y * 0.633, q + Y * 0.524, 0.766, Mat::Tiles, OXIDE)
    }
    porthole(b, at - Z * 1.49, -Z, 0.973, false);
    tube(b, at - Z * 1.814, at + Z * 1.821, 0.489, Mat::Trim, INK)
}
fn cable_head(b: &mut Builder) {
    for s in [-1., 1.] {
        let upper = O + vec3(s * 10.803, 5.196, 10.464);
        winch(b, upper, 2.743);
        let base = O + vec3(s * 11.1, 0., -7.373);
        let top = base + Y * 11.068;
        let n = base.with_y(-16.481);
        pipe(
            b,
            &[n, top - Y * 0.971, top - X * s * 0.68, top - X * s * 11.1],
            0.594,
            INK,
        );
        pipe(
            b,
            &[
                base + X * 1.663 * s - Y * 2.183,
                top + X * 1.663 * s - Y * 3.283,
                top - X * s * 1.137,
            ],
            0.246,
            OXIDE,
        );
        let pos = upper + Y * 2.113;
        let eye = top - X * s * 0.604;
        for z in [-0.24, 0.238] {
            let wire = pos + Z * z;
            let mid = eye + Z * z;
            let peak = H + vec3(10.679 * s, 10.716, 9.491);
            tube(b, wire, mid, 0.093, Mat::Trim, BRASS);
            tube(b, mid, peak + Z * z, 0.091, Mat::Trim, SHALE);
        }
        for j in 0..3 {
            let q = base + Z * j as f32 * 1.582;
            if j == 0 {
                lampstand(b, q - X * s * 2.124, false)
            }
            works::barrel(b, q - X * s * 3.664, 0.671);
        }
        bed(b, O + vec3(s * 5.927, 0., -10.893), 0.942, 13);
    }
    let high = O + vec3(0., 11.067, -7.373);
    let mut grill = Buf {
        tint: BRASS,
        ..Default::default()
    };
    grill.arch(Frame3::at(high - Y * 4.792), 20.714, 0.574, 0.785, 0., PI);
    cast(b, Mat::Trim, high, &grill);
    teeth(b, O + vec3(16.872, 4.523, 11.683), 5, 3.142, 152);
    teeth(b, O + vec3(-20.231, 6.114, -13.611), 7, 3.271, 63);
}
fn iris(b: &mut Builder, p: Vec3, s: f32) {
    let mut wing = Model::new();
    for i in 0..8 {
        let n = i as f32;
        let a = 0.184 + n * 0.234;
        let d = vec3(a.sin() * s, a.cos(), 0.);
        let across = vec3(a.cos() * s, -a.sin(), 0.);
        let length = 5.527 + (n * 0.923).sin() * 0.672;
        let heel = d * 1.391;
        let ridge = Z * (0.431 + n * 0.047);
        let face = |u: f32, v: f32| {
            let w = (1. - v) * 0.497 + 1.429 * (v * PI).sin();
            heel + d * (v * length)
                + across * ((u - 0.5) * w - 0.579 * v * v)
                + ridge * (0.566 * (u * PI).sin() + v * 0.486)
        };
        let c = if i % 2 == 0 { SEA } else { JADE };
        let back = part(&mut wing, Mat::Pane, c);
        back.surface(4, 5, |u, v| face(if s > 0. { u } else { 1. - u }, v));
        back.surface(4, 5, |u, v| {
            face(if s < 0. { u } else { 1. - u }, v) - Z * 0.177
        });
        let frame = part(&mut wing, Mat::Gold, BRASS);
        for k in [0., 1.] {
            let pts: Vec<_> = (0..=6)
                .map(|j| face(k, j as f32 / 6.) - Z * 0.077)
                .collect();
            frame.tube(&pts, 0.129, 0.086, 8)
        }
        let seam: Vec<_> = (0..=6)
            .map(|j| face(0.5, 0.17 + 0.707 * j as f32 / 6.) + Z * 0.021)
            .collect();
        part(&mut wing, Mat::Glow, JADE).tube(&seam, 0.047, 0.026, 6);
        let gem = face(0.5, 0.816);
        ball(part(&mut wing, Mat::Ember, BRASS), gem, 0.151);
    }
    let arc: Vec<_> = (0..=18)
        .map(|i| {
            let a = 0.06 + 1.946 * i as f32 / 18.;
            vec3(a.sin() * s, a.cos(), 0.) * 1.547
        })
        .collect();
    let rail = part(&mut wing, Mat::Trim, BRASS);
    rail.tube(&arc, 0.321, 0.279, 9);
    let foot = X * s * 1.517;
    rail.tube(&[foot - Y * 2.501, foot + Y * 0.117], 0.311, 0.281, 9);
    let mut hull = Buf::default();
    for buf in wing.values() {
        hull.append(buf, Mat4::IDENTITY)
    }
    let col = b.mesh_hull(&hull, Surface::Stone);
    let model = b.model(wing);
    b.level.gates.push(Gate {
        model,
        col,
        pos: p,
        travel: X * s * 3.961,
        open_when: Some(BlackLens),
        shut_when: None,
        secs: 2.41,
    });
}

fn lens_house(b: &mut Builder) {
    let focus = H + vec3(0., 2.418, -9.858);
    for s in [-1., 1.] {
        iris(b, focus, s);
        let peg = H + vec3(s * 10.679, 10.716, 9.491);
        let foot = peg.with_y(H.y);
        let mut needle = Buf {
            tint: FLINT,
            ..Default::default()
        };
        needle.lathe(
            Frame3::yaw(foot, s * 0.227),
            &[
                (1.367, -0.673),
                (1.174, 1.196),
                (0.81, 1.328),
                (0.491, 9.427),
                (0.71, 10.017),
                (0.656, 11.437),
                (0., 12.778),
            ],
            7,
            false,
        );
        cast(b, Mat::StoneDeep, foot, &needle);
        for h in [1.194, 8.357, 9.783, 10.836] {
            let q = foot + Y * h;
            tube(
                b,
                q,
                q + Y * 0.171,
                if h < 2. { 1.278 } else { 0.754 },
                Mat::Gold,
                BRASS,
            );
        }
        let crest = focus + X * s * 11.979;
        pipe(
            b,
            &[
                peg,
                peg - Z * 6.739,
                crest + Y * 8.298,
                crest + Y * 6.581,
                crest.with_y(H.y - 6.162),
            ],
            0.294,
            BRASS,
        );
        let block = crest.with_y(H.y + 0.606);
        solid(b, Mat::StoneDeep, block, vec3(0.816, 0.789, 1.462), SHALE);
        lampstand(b, block + Y * 0.721, true);
        bed(b, H + vec3(s * 9.427, 0., -5.384), 1.182, 34 + s as i32);
        bed(b, H + vec3(s * 9.071, 0., 6.428), 1.336, 38 + s as i32);
        lampstand(b, H + vec3(s * 3.866, 0., -6.476), false);
        lampstand(b, H + vec3(s * 5.472, 0., 10.687), true);
        let q = H + X * s * 4.361 + Z * 5.683;
        for j in 0..4 {
            let t = q + X * s * 1.402 * j as f32;
            let mut crown = Buf {
                tint: if j % 2 == 0 { SEA } else { JADE },
                ..Default::default()
            };
            crown.tube(
                &[
                    t - Y * 0.138,
                    t + Y * 0.616,
                    t + X * s * 0.456 + Y * (1.911 + j as f32 * 0.743),
                ],
                0.642,
                0.074,
                6,
            );
            cast(b, Mat::Pane, t, &crown);
        }
    }
    let bed = H - Z * 9.786;
    for u in [-0.419, 0.418] {
        let q = bed + Z * u + Y * 0.197;
        solid(b, Mat::Trim, q, vec3(9.837, 0.274, 0.187), INK);
        tube(
            b,
            q + Y * 0.245 - X * 10.486,
            q + Y * 0.245 + X * 10.486,
            0.136,
            Mat::Gold,
            BRASS,
        )
    }
    let altar = H - Z * 6.493;
    let mut compass = Buf {
        tint: SALT,
        ..Default::default()
    };
    for r in [1.482, 2.516, 2.714] {
        ring(&mut compass, altar, Y, r, 0.041, 36)
    }
    for j in 0..16 {
        let a = j as f32 * TAU / 16.;
        let d = vec3(a.cos(), 0., a.sin());
        compass.tube(&[altar + d * 1.481, altar + d * 2.463], 0.067, 0.016, 6);
    }
    b.buf(Mat::Gold, altar).append(&compass, Mat4::IDENTITY);
    lamp(b, altar + Y * 3.878 + Z, vec3(2.127, 1.372, 0.418), 8.043);
    teeth(b, H + vec3(-19.471, 7.235, 3.621), 7, 3.309, 149);
    teeth(b, H + vec3(-15.216, 0.359, 24.878), 6, 4.438, 71);
    teeth(b, H + vec3(16.272, -8.235, 23.479), 7, 3.619, 681);
    for (i, (x, y, z, r)) in [
        (14.593, -10.419, 7.725, 3.674),
        (13.686, -7.431, -9.672, 3.827),
        (17.741, -14.236, 11.523, 4.572),
        (9.327, -6.883, -15.834, 3.891),
        (1.474, -3.619, -15.918, 4.016),
    ]
    .into_iter()
    .enumerate()
    {
        let p = H + vec3(x, y, z);
        thicket::teeth(b, p, 5, r, i as i32 + 72)
    }
    let side = H + X * 13.531 - Y * 2.634;
    for z in [-7.817, -4.572, 4.321, 7.863] {
        let p = side + Z * z;
        girder(
            b,
            p + X * 0.328,
            p.with_y(-16.671) - X * 1.772,
            0.922,
            1.438,
            Mat::StoneDeep,
            FLINT,
        );
        tube(b, p - Y * 2.468, p + Y * 1.347, 1.186, Mat::Trim, INK);
        tube(b, p - Y * 1.357, p - Y * 0.856, 1.312, Mat::Trim, BRASS);
    }
    b.level.camera_hints.push(crate::world::CameraHint {
        min: H + vec3(-4.4, -0.39, -5.836),
        max: H + vec3(4.4, 2.617, 9.983),
        dir: vec3(0., 0.062, -1.),
        dist: 6.639,
        fov: 1.11,
    });
}
pub(super) fn build(b: &mut Builder) {
    cable_head(b);
    lens_house(b);
}
