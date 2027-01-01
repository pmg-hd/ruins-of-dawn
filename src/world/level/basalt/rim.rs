//! Inside the caldera the mouths of the old vents lean over the glass
//! road. Walkers can identify the high and low paths by their service
//! lines. Cold pipes feed the pans. Red pipes lead to the hammer.
use super::*;
use thicket::{bed, teeth};
use works::*;

fn horn(b: &mut Builder, at: Vec3, inwards: Vec3, h: f32, width: f32, shift: f32) {
    let side = Y.cross(inwards);
    for j in 0..7 {
        let a = shift + j as f32 * TAU / 7.;
        let foot = at + width * (inwards * a.sin() * 0.742 + side * a.cos() * 0.918);
        let point = |u: f32| {
            foot + Y * u * h * (0.826 + (a + 1.231).cos() * 0.219)
                + inwards * width * (u * u * 1.671 - u * 0.642)
                - side * width * u * (u * 0.43 + 0.11)
        };
        let path = [
            foot.with_y(-16.782),
            foot,
            point(0.293),
            point(0.641),
            point(0.871),
        ];
        let mut tooth = Buf {
            tint: FLINT.lerp(SALT, 0.481 + 0.267 * a.sin()),
            ..Default::default()
        };
        tooth.tube(&path, 0.826 * width, 0.462 * width, 6);
        tooth.tube(
            &[point(0.839), point(0.951), point(1.)],
            0.484 * width,
            0.036,
            6,
        );
        cast(
            b,
            if j % 3 != 0 { Mat::Rock } else { Mat::Pane },
            at,
            &tooth,
        );
        let mut seam = Buf {
            tint: BRASS,
            ..Default::default()
        };
        let edge = (inwards * a.sin() + side * a.cos()) * width;
        seam.tube(
            &[
                foot + edge * 0.743,
                point(0.38) + edge * 0.591,
                point(0.59) + edge * 0.539,
                point(0.84) + edge * 0.427,
            ],
            0.121,
            0.037,
            6,
        );
        cast(b, Mat::Ember, at, &seam);
    }
}
fn pulpit(b: &mut Builder, p: Vec3, sign: f32) {
    let mut screen = Buf {
        tint: INK,
        ..Default::default()
    };
    screen.lathe(
        Frame3::at(p),
        &[
            (2.445, -p.y - 16.572),
            (1.894, -3.457),
            (2.137, -1.283),
            (2.871, -0.423),
            (2.77, 0.079),
            (0., 0.083),
        ],
        12,
        false,
    );
    cast(b, Mat::StoneDeep, p, &screen);
    let mut rail = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let normal = |u: f32| vec3((u * PI).cos(), 0., sign * (u * PI).sin());
    let path = |y: f32| {
        (0..=17)
            .map(|j| p + Y * y + normal(j as f32 / 17.) * 2.492)
            .collect::<Vec<_>>()
    };
    for y in [0.476, 1.031] {
        rail.tube(&path(y), 0.073, 0.088, 8);
    }
    for j in 0..=8 {
        let q = p + normal(j as f32 / 8.) * 2.492;
        rail.tube(&[q, q + Y * 1.103], 0.117, 0.093, 8);
    }
    cast(b, Mat::Trim, p, &rail);
    let mut rim = Buf {
        tint: OXIDE,
        ..Default::default()
    };
    for y in [-0.413, -0.749] {
        ring(&mut rim, p + Y * y, Y, 2.752 + y * 0.165, 0.129, 20)
    }
    cast(b, Mat::Tiles, p, &rim);
    lampstand(b, p + Z * sign * 1.971 + Y * 0.057, false);
}
fn compass(b: &mut Builder) {
    let mut ray = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for j in 0..24 {
        let a = j as f32 * TAU / 24.;
        let d = vec3(a.sin(), 0., a.cos());
        let l = if j % 6 == 0 {
            3.937
        } else if j % 3 == 0 {
            3.176
        } else {
            2.767
        };
        ray.tube(&[B + d * 1.734, B + d * l], 0.073, 0.026, 6)
    }
    for r in [1.192, 1.498, 4.121] {
        ring(&mut ray, B, Y, r, 0.054, 37)
    }
    b.buf(Mat::Gold, B).append(&ray, Mat4::IDENTITY);
    for (z, c, cool) in [(-7.1, JADE, true), (7.27, OXIDE, false)] {
        let a = B + X * 6.167 + Z * z;
        let q = B + X * 22.553 + Z * z;
        for j in 0..6 {
            let u = a.lerp(q, j as f32 / 5.);
            let mut inlay = Buf {
                tint: c,
                ..Default::default()
            };
            if cool {
                // Split half circles mark the cold main.
                for n in [-1., 1.] {
                    let path: Vec<_> = (0..=10)
                        .map(|i| {
                            u + X * (i as f32 - 5.) * 0.125
                                + Z * (0.119 * (0.632 * i as f32).sin() + n * 0.199)
                        })
                        .collect();
                    inlay.tube(&path, 0.046, 0.046, 5);
                }
            } else {
                ring(&mut inlay, u, Y, 0.424, 0.052, 15);
                ring(&mut inlay, u, Y, 0.172, 0.043, 9);
            }
            b.buf(Mat::Tiles, u).append(&inlay, Mat4::IDENTITY);
        }
        for t in [10.948, 19.551] {
            lampstand(b, B + X * t + Z * (z - 2.116), cool)
        }
    }
}

fn furnace(b: &mut Builder) {
    for s in [-1., 1.] {
        let high = E + vec3(10.297 * s, 14.064, 4.128);
        let body = high.with_y(19.344);
        pipe(
            b,
            &[
                body - Y * 33.741,
                high - Y * 0.664,
                high - X * s * 0.971,
                high - X * 9.47 * s,
            ],
            0.638,
            OXIDE,
        );
        let q = high - Y * 2.812;
        girder(b, q, high - X * s * 4.21, 0.34, 0.376, Mat::Trim, BRASS);
        let a = E + X * s * 10.297;
        let lower = a - Z * 5.972;
        tube(
            b,
            lower - Y * 1.26,
            lower + Y * 11.639,
            0.392,
            Mat::Trim,
            INK,
        );
        girder(b, lower + Y * 11.232, high, 0.341, 0.39, Mat::Trim, OXIDE);
        girder(
            b,
            lower + Y * 8.108,
            lower + Z * 3.868 + Y * 12.38,
            0.161,
            0.208,
            Mat::Trim,
            BRASS,
        );
        for m in [0.24, 1.27, 7.85, 10.88] {
            let p = lower + Y * m;
            tube(b, p, p + Y * 0.21, 0.529, Mat::Gold, BRASS);
        }
        let spout = high - X * 2.456 * s - Z * 0.93;
        pipe(
            b,
            &[
                high - X * 2.456 * s,
                spout,
                spout - Y * 2.317,
                spout - Y * 4.424 + Z * 4.993,
            ],
            0.317,
            BRASS,
        );
        barrel(b, E + vec3(s * 12.318, 0., 7.472), 0.869);
        barrel(b, E + vec3(s * 10.487, 0., 8.463), 0.765);
        lampstand(b, E + vec3(s * 10.216, 0., 2.563), false);
    }
    let mut panels = Buf {
        tint: vec3(0.271, 0.561, 0.591),
        ..Default::default()
    };
    for sign in [-1., 1.] {
        for j in 0..4 {
            let at = |u: f32, v: f32| {
                E + vec3(
                    (v * 11.387 - 5.772) * sign + 5.817 * sign,
                    12.257 + 2.681 * (1. - v * v) + 0.082 * (PI * u).sin(),
                    2.762 * (j as f32 + u) - 5.985,
                )
            };
            panels.surface(6, 9, at);
            let pts: Vec<_> = (0..=8).map(|n| at(0., n as f32 / 8.) + Y * 0.036).collect();
            let mut g = Buf {
                tint: BRASS,
                ..Default::default()
            };
            g.tube(&pts, 0.124, 0.108, 7);
            cast(b, Mat::Trim, pts[0], &g);
        }
    }
    cast(b, Mat::Cloth, E, &panels);
    let crown = E + vec3(0., 14.986, 0.);
    tube(
        b,
        crown - Z * 6.316,
        crown + Z * 6.036,
        0.331,
        Mat::Trim,
        BRASS,
    );
}

pub(super) fn build(b: &mut Builder) {
    compass(b);
    // Looking down is optional. Only the two round lookouts lean the
    // camera out over the hot bed, and input cancels the hint.
    for s in [-1., 1.] {
        let p = B + Z * 12.23 + X * s * 8.542;
        b.level.camera_hints.push(crate::world::CameraHint {
            min: p - vec3(2.126, 0.427, 2.61),
            max: p + vec3(2.126, 1.384, 2.24),
            dir: vec3(-0.167 * s, -0.636, 1.),
            dist: 5.834,
            fov: 1.112,
        });
    }
    // At the main inlet the player can take in the arch, both sides
    // of the working quay and the vent on the first approach.
    b.level.camera_hints.push(crate::world::CameraHint {
        min: A + vec3(-2.161, -0.479, -2.389),
        max: A + vec3(2.161, 2.334, 6.352),
        dir: vec3(0., 0.073, 1.),
        dist: 6.394,
        fov: 1.139,
    });
    furnace(b);
    for s in [-1., 1.] {
        let p = B + Z * 11.762 + X * s * 8.538;
        let q = E - Z * 11.722 + X * s * 8.538;
        pulpit(b, p, 1.);
        pulpit(b, q, -1.);
        let low = vec3(7.471 * s, 13.423, 36.);
        pipe(
            b,
            &[
                p - Y * 3.501,
                p - Y * 10.641,
                low,
                q - Y * 10.561,
                q - Y * 3.312,
            ],
            0.654,
            OXIDE,
        );
        for (j, plate) in PLATES.into_iter().enumerate() {
            let a = plate + X * s * 5.788;
            let q = a + Y * (3.672 + 1.11 * (j as f32 - 1.).abs());
            let post = a.with_y(9.48);
            tube(b, post - Y * 15.862, q, 0.316, Mat::Trim, INK);
            tube(b, post, post + Y * 13.86, 0.763, Mat::Rock, FLINT);
            tube(b, q - Y * 2.491, q - Y * 2.163, 0.517, Mat::Gold, SALT);
            for n in 0..=j {
                let lamp = q - Y * (n as f32 * 0.658);
                tube(
                    b,
                    lamp - Y * 0.113,
                    lamp + Y * 0.323,
                    0.421,
                    Mat::Ember,
                    SALT,
                );
                tube(
                    b,
                    lamp + Y * 0.302,
                    lamp + Y * 0.417,
                    0.476,
                    Mat::Trim,
                    BRASS,
                )
            }
        }
        let a = B + vec3(9.893 * s, 0., 10.236);
        bed(b, a, 0.885, 188);
        lampstand(b, B + X * s * 4.733 + Z * 11.029, false);
        lampstand(b, E + X * s * 4.733 - Z * 11.029, false);
    }
    horn(b, vec3(-34.253, 5.091, 27.295), Z, 38.873, 5.76, 0.361);
    horn(b, vec3(19.87, 6.694, 32.725), -Z, 29.68, 4.587, 0.222);
    horn(b, vec3(-28.071, 6.12, 56.326), -X, 26.58, 4.931, 0.27);
    teeth(b, vec3(-13.42, 28.771, -29.84), 8, 4.627, 124);
    teeth(b, vec3(18.42, 22.581, -34.038), 4, 2.451, 724);
    teeth(b, vec3(16.02, 30.118, 92.203), 9, 4.927, 618);
    bed(b, B + vec3(-9.637, 0., -8.178), 1.467, 403);
    pipe(
        b,
        &[
            B + vec3(2.367, -41.41, -11.695),
            B + vec3(2.367, 1.62, -11.695),
            B + vec3(3.473, 5.821, -11.695),
            B + vec3(27.116, 5.821, -11.695),
            B + vec3(27.116, -12.51, -40.),
            B + vec3(27.116, -12.51, -68.61),
            B + vec3(27.116, -31.371, -68.61),
        ],
        0.458,
        JADE,
    );
    pipe(
        b,
        &[
            B + vec3(12.863, -31.691, 11.764),
            B + vec3(12.863, 1.386, 11.764),
            B + vec3(13.923, 2.331, 11.764),
            B + vec3(24.627, 2.331, 11.764),
            B + vec3(27.111, -6.881, 11.764),
            B + vec3(37.12, -6.881, 11.764),
            B + vec3(39.474, 2.163, 11.764),
            B + vec3(56.561, 2.163, 11.764),
        ],
        0.39,
        OXIDE,
    );
}
