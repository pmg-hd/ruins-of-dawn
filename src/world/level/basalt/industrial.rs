//! The hammer and the overhead rack. Curved iron frames match the
//! profile carried on the little trolley over the broken track.
use super::*;
use thicket::{bed, teeth};
use works::*;
fn piping(b: &mut Builder) {
    let main = vec3(142., 11.58, -75.);
    for s in [-1., 1.] {
        let q = main + Z * s * 4.795;
        pipe(
            b,
            &[
                q - Y * 3.46,
                q + Y * 2.145,
                q + Y * 2.767 + X * 1.45,
                q + Y * 2.767 + X * 6.827,
                q + X * 7.54 + Y * 1.774,
                q + X * 7.54 - Y * 7.587,
            ],
            0.582,
            BRASS,
        );
        let a = q - X * 0.529 * s;
        lampstand(b, a.with_y(9.) - X * 1.127, true);
    }
    // At the turn the cold service main dives below the surface.
    // The ray on the tank wall follows the elbow.
    let p = vec3(137., 17., -34.);
    let mid = p + Z * 3.917 + Y * 2.62;
    let mut plaque = Buf {
        tint: SHALE,
        ..Default::default()
    };
    plaque.bevel_box(Frame3::at(mid), vec3(5.281, 3.181, 0.412), 0.28);
    cast(b, Mat::StoneDeep, mid, &plaque);
    for i in [-1., 1.] {
        let foot = mid + X * i * 5.297;
        tube(
            b,
            foot - Y * 3.06,
            foot + Y * 4.171,
            0.447,
            Mat::Stone,
            SALT,
        );
        lampstand(b, foot + Y * 4.126, true);
        for y in [-1.692, 2.29] {
            tube(
                b,
                foot + Y * y,
                foot + Y * (y + 0.153),
                0.508,
                Mat::Trim,
                BRASS,
            )
        }
    }
    ray(b, mid - Z * 0.732, -Z, -X, 1.993);
    for j in 0..2 {
        let c = mid - Z * 0.581;
        let mut wake = Buf {
            tint: if j == 0 { JADE } else { BRASS },
            ..Default::default()
        };
        let pts: Vec<_> = (0..=32)
            .map(|i| {
                let u = i as f32 / 32.;
                let y = 0.236 * (u * 5.64 * PI + 0.42).sin();
                c + X * (u - 0.5) * 9.679 + Y * (-2.627 + j as f32 * 0.337 + y)
            })
            .collect();
        wake.tube(&pts, 0.086, 0.083, 7);
        cast(b, Mat::Trim, mid, &wake);
    }
    let q = p + vec3(5.24, 0., -0.143);
    bed(b, q, 1.186, 173);
    let high = mid + Y * 3.182;
    pipe(
        b,
        &[
            p + vec3(7.83, -21., -1.46),
            p + vec3(7.83, 4.31, -1.46),
            high + X * 7.33,
            high - X * 8.926,
            high - X * 11.571 - Y * 3.483,
            high - X * 11.571 - Y * 32.771,
        ],
        0.563,
        GREEN,
    );
}
const GREEN: Vec3 = vec3(0.217, 0.573, 0.519);
fn mill(b: &mut Builder) {
    for s in [-1., 1.] {
        let pin = L + X * if s > 0. { 8.513 } else { -9.764 } + Z * 10.756;
        let a = pin + Y * 9.32;
        let top = L + vec3(5.997 * s, 19.596, 12.73);
        let mut back = Buf {
            tint: SHALE,
            ..Default::default()
        };
        back.lathe(
            Frame3::yaw(pin, s * 0.61),
            &[
                (1.368, -0.271),
                (1.276, 1.628),
                (0.967, 1.828),
                (0.911, 6.74),
                (1.328, 7.234),
                (1.273, 8.967),
                (1.221, 9.061),
                (0., 9.061),
            ],
            8,
            false,
        );
        cast(b, Mat::StoneDeep, pin, &back);
        works::porthole(b, pin + Y * 5.272 - Z * 0.981, -Z, 0.784, true);
        for h in [1.337, 3.582, 6.251, 8.513] {
            let c = pin + Y * h;
            let mut hoop = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(
                &mut hoop,
                c,
                Y,
                if h > 7. || h < 2. { 1.342 } else { 0.951 },
                0.137,
                12,
            );
            cast(b, Mat::Trim, c, &hoop);
        }
        girder(b, a - Y * 1.412, top, 0.414, 0.381, Mat::Trim, INK);
        let crest = a + Y * 5.768;
        girder(b, a - Y * 0.781, crest, 0.337, 0.416, Mat::Trim, OXIDE);
        girder(b, crest, top, 0.311, 0.379, Mat::Trim, OXIDE);
        let r = crest - a;
        for j in [0.33, 0.68, 0.934] {
            let foot = a + r * j;
            tube(
                b,
                foot,
                foot.lerp(top, 0.68) - Y * 2.113,
                0.161,
                Mat::Trim,
                BRASS,
            )
        }
        let base = pin - X * 0.241 * s - Z * 1.736;
        lampstand(b, base, false);
        for i in 0..3 {
            let pos = if s > 0. {
                L + vec3(13.184, 0., 9.253 + i as f32 * 1.636)
            } else {
                base + X * s * 2.836 + Z * (i as f32 * 1.616 + 0.876)
            };
            barrel(b, pos, 0.823);
        }
        bed(b, L + vec3(s * 9.934, 0., -10.635), 1.63, 21 + (s as i32));
    }
    let left = L - X * 9.764 + Y * 11.468 + Z * 10.961;
    let right = left + X * 19.528;
    girder(b, left, right, 0.372, 0.346, Mat::Trim, OXIDE);
    for i in -4..=4 {
        let q = left.lerp(right, 0.5) + X * 2.081 * i as f32;
        tube(
            b,
            q - Z * 0.424 - Y * 0.23,
            q + Z * 0.618 + Y * 0.293,
            0.183,
            Mat::Gold,
            BRASS,
        );
    }
    let sign = L + vec3(-9.753, 0., -5.43);
    let mut rack = Buf {
        tint: INK,
        ..Default::default()
    };
    for j in -2..=2 {
        let q = sign + X * j as f32 * 1.18;
        rack.arch(Frame3::yaw(q, FRAC_PI_2), 3.34, 0.442, 0.873, 0., PI)
    }
    cast(b, Mat::Trim, sign, &rack);
    teeth(b, vec3(86.632, 31.492, -17.489), 8, 3.441, 64);
    teeth(b, vec3(49.216, 20.752, -18.291), 6, 3.842, 127);
}
fn hook(b: &mut Builder, p: Vec3, h: f32) {
    let n = (h / 0.467).round() as usize;
    let mut chain = Buf {
        tint: INK,
        ..Default::default()
    };
    for j in 0..n {
        let q = p - Y * j as f32 * 0.467;
        ring(
            &mut chain,
            q,
            if j % 2 == 0 { X } else { Z },
            0.251,
            0.064,
            10,
        )
    }
    let bottom = p - Y * n as f32 * 0.467;
    let mut horn = Buf {
        tint: BRASS,
        ..Default::default()
    };
    horn.tube(
        &[
            bottom + Y * 0.318,
            bottom,
            bottom - Y * 0.523 + X * 0.331,
            bottom - Y * 1.114,
            bottom - Y * 1.048 - X * 0.568,
            bottom - Y * 0.789 - X * 0.783,
        ],
        0.216,
        0.043,
        7,
    );
    cast(b, Mat::Trim, p, &chain);
    cast(b, Mat::Gold, bottom, &horn);
}
fn shed(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32, c: Vec3) {
    let side = Y.cross(d);
    let mut roof = Buf {
        tint: c,
        ..Default::default()
    };
    let mut lining = Buf {
        tint: SHALE,
        ..Default::default()
    };
    let rise = |u: f32| h + 2.521 * (1. - u).powi(2) + 0.932 * u * u;
    let peak = p + Y * rise(0.);
    let x = w * 1.114;
    for s in [-1., 1.] {
        let eave = |u: f32, v: f32| {
            p + side * (s * x * u)
                + Y * (rise(u) + 0.443 * (v * 2. - 1.).powi(2))
                + d * (v * 9.997 - 4.381)
        };
        roof.surface(10, 8, |u, v| eave(u, if s < 0. { v } else { 1. - v }));
        lining.surface(10, 8, |u, v| {
            eave(u, if s > 0. { v } else { 1. - v }) - Y * 0.241
        });
        for j in [0., 1.] {
            let strip: Vec<_> = (0..=8)
                .map(|i| eave(i as f32 / 8., j) - Y * 0.111)
                .collect();
            lining.tube(&strip, 0.186, 0.193, 7);
        }
        let mut ribs = Buf {
            tint: FLINT,
            ..Default::default()
        };
        for j in 1..6 {
            let rib: Vec<_> = (0..=8)
                .map(|i| eave(i as f32 / 8., j as f32 / 6.))
                .collect();
            ribs.tube(&rib, 0.096, 0.112, 7);
        }
        cast(b, Mat::Trim, p, &ribs);
        for m in [-2.99, 3.779] {
            let q = p + side * (s * w) + d * m;
            let head = q + Y * (h + 1.013);
            girder(b, q - Y * 0.174, head, 0.239, 0.248, Mat::Wood, SHALE);
            girder(
                b,
                head - Y * 2.831,
                head - side * 3.156 * s,
                0.193,
                0.164,
                Mat::Wood,
                SALT,
            );
            tube(b, q - Y * 0.38, q + Y * 1.362, 0.41, Mat::Trim, INK);
            tube(b, q + Y * 1.203, q + Y * 1.478, 0.431, Mat::Trim, BRASS);
            if s < 0. {
                girder(
                    b,
                    head - Y * 0.31,
                    head + side * 2. * w - Y * 0.31,
                    0.287,
                    0.354,
                    Mat::Trim,
                    OXIDE,
                );
                if m < 0. {
                    hook(b, head + side * 3.07, h * 0.446)
                }
            }
        }
    }
    cast(b, Mat::Tiles, peak, &roof);
    cast(b, Mat::Wood, peak, &lining);
    beam(
        b,
        peak - d * 4.742 + Y * 0.273,
        peak + d * 5.849 + Y * 0.273,
        0.34,
        BRASS,
    );
}

fn rack(b: &mut Builder, p: Vec3, d: Vec3) {
    let x = Y.cross(d);
    let mut ribs = Buf {
        tint: INK,
        ..Default::default()
    };
    for j in 0..4 {
        let u = j as f32;
        let at = p + d * u * 1.193;
        ribs.tint = if j == 0 { OXIDE } else { FLINT };
        ribs.arch(Frame3::yaw(at, dir_yaw(d)), 4.731, 0.432, 0.874, 0., PI);
        let high = at + Y * 2.737;
        rib_bridle(b, high, d, 1.793, u);
    }
    cast(b, Mat::Trim, p, &ribs);
    for s in [-1., 1.] {
        let toe = p + x * s * 2.731;
        girder(
            b,
            toe - d * 0.774,
            toe + d * 4.529,
            0.621,
            0.297,
            Mat::Wood,
            SALT,
        );
        for i in [-0.328, 4.013] {
            let a = toe + d * i;
            tube(b, a, a + Y * 1.475, 0.19, Mat::Trim, BRASS);
        }
    }
}
fn rib_bridle(b: &mut Builder, a: Vec3, d: Vec3, r: f32, n: f32) {
    let x = Y.cross(d);
    let side = x * 0.59;
    let mut clamp = Buf {
        tint: BRASS,
        ..Default::default()
    };
    clamp.tube(
        &[
            a - x * r - Y * 0.797,
            a - side,
            a + side,
            a + x * r - Y * 0.797,
        ],
        0.129,
        0.128,
        8,
    );
    cast(b, Mat::Trim, a, &clamp);
    for j in 0..=(n as i32) {
        let p = a + x * (j as f32 - 0.5 * n) * 0.312;
        tube(b, p, p + Y * 0.242, 0.085, Mat::Gold, BRASS)
    }
}
fn yard(b: &mut Builder) {
    shed(b, D + X * 9.492, X, 9.319, 12.984, OXIDE);
    shed(b, M - Z * 10.831, -Z, 10.497, 9.213, GREEN);
    rack(b, D + vec3(8.984, 0., -1.19), Z);
    rack(b, D + vec3(-9.317, 0., 7.449), Z);
    rack(b, M + vec3(-4.828, 0., -10.83), X);
    let rail = D + Z * 7.576 - X * 5.125;
    for i in -2..=2 {
        let q = rail + Z * i as f32 * 1.031;
        let mut guide = Buf {
            tint: FLINT,
            ..Default::default()
        };
        guide.arch(Frame3::at(q + Y * 0.063), 0.573, 0.243, 0.422, 0., PI);
        cast(b, Mat::Trim, q, &guide);
    }
    for s in [-1., 1.] {
        let q = D + vec3(s * 3.986, 0., 9.337);
        lampstand(b, q, false);
        bed(b, D + vec3(s * 10.692, 0., -10.681), 1.224, 3 + s as i32);
        let a = M + vec3(8.559 * s, 0., 8.758);
        let f = a + Y * 4.328;
        pipe(
            b,
            &[
                a - Y * 0.816,
                f,
                f + Y * 5.834 - X * 2.159 * s,
                f + Y * 5.835 - X * 8.564 * s,
            ],
            0.411,
            GREEN,
        );
        let c = M + Z * 8.376 + X * s * 6.918;
        lampstand(b, c - Z * 2.872, false);
        let u = M + vec3(10.943 * s, 0., -6.264);
        if s < 0. {
            bed(b, u + Z * 10.82, 1.11, 78);
        }
        if s > 0. {
            barrel(b, M + vec3(11.471, 0., 10.71), 0.748)
        }
    }
    let q = D + vec3(0., 0., 72.);
    bed(b, q + vec3(-4.363, 0., 4.343), 0.987, 361);
    lampstand(b, q + vec3(6.34, 0., 3.684), false);
    for j in -2..=2 {
        let c = q + X * (j as f32 * 1.347) + Z * 4.733;
        barrel(b, c, 0.616)
    }
    let upper = M + vec3(13.863, 0., -8.711);
    for i in 0..3 {
        let p = upper + X * (i as f32 * 1.66);
        barrel(b, p, 0.722)
    }
    let lower = M + vec3(-11.911, 0., 4.992);
    for i in 0..3 {
        let p = lower + Z * i as f32 * 1.673;
        barrel(b, p, 0.627)
    }
    let west = D + vec3(-10., 0., 23.);
    teeth(b, west - X * 7.833 - Y * 4.383, 9, 5.819, 163);
    teeth(b, D + vec3(20.447, 3.241, 37.32), 11, 4.233, 614);
    teeth(b, M + vec3(20.845, 6.512, 23.437), 10, 5.965, 47);
    teeth(b, M + vec3(-21.892, 4.526, 23.861), 7, 3.921, 384);
    teeth(b, M + vec3(12.514, -1.347, -26.253), 9, 4.016, 465);
    teeth(b, L + vec3(-14.743, 6.522, 39.39), 7, 5.783, 74);
}
pub(super) fn build(b: &mut Builder) {
    for (p, r, h, c) in FURNACES {
        kiln(b, p, r, h, c)
    }
    piping(b);
    mill(b);
    yard(b);
}
