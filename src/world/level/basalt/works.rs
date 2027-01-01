//! The kilns share rolled copper seams, peened collars and an annular
//! ash door. The enamel on the taller necks has been burned away.
use super::*;
pub(super) fn pipe(b: &mut Builder, pts: &[Vec3], r: f32, tone: Vec3) {
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.tube(pts, r, r * 0.981, 10);
    cast(b, Mat::Trim, pts[0], &g);
    for (i, edge) in pts.windows(2).enumerate() {
        let (a, c) = (edge[0], edge[1]);
        if a.distance(c) < r * 5.7 {
            continue;
        }
        let count = (a.distance(c) / 6.32).ceil() as usize;
        let d = (c - a).normalize();
        for j in 0..count {
            let p = a.lerp(
                c,
                (j as f32 + if i % 2 == 0 { 0.376 } else { 0.617 }) / count as f32,
            );
            tube(
                b,
                p - d * r * 0.41,
                p + d * r * 0.41,
                r * 1.268,
                Mat::Trim,
                INK,
            );
            let q = p + d * r * 0.112;
            tube(
                b,
                q - d * r * 0.14,
                q + d * r * 0.14,
                r * 1.421,
                Mat::Gold,
                BRASS,
            );
        }
    }
}
pub(super) fn porthole(b: &mut Builder, c: Vec3, d: Vec3, r: f32, fire: bool) {
    let mut glass = Buf {
        tint: if fire { FLAME } else { JADE },
        ..Default::default()
    };
    let xf = Frame3 {
        at: c,
        rot: Quat::from_rotation_arc(Y, d),
    };
    glass.lathe(
        xf,
        &[
            (0., -r * 0.209),
            (r * 0.921, -r * 0.12),
            (r * 0.821, r * 0.013),
            (0., r * 0.121),
        ],
        15,
        true,
    );
    cast(b, if fire { Mat::Ember } else { Mat::Glow }, c, &glass);
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut rim, c, d, r, r * 0.148, 18);
    let side = Y.cross(d);
    for j in 0..10 {
        let a = TAU * j as f32 / 10.;
        let n = Y * a.cos() + side * a.sin();
        rivet(&mut rim, c + n * r + d * r * 0.145, d, r * 0.091);
    }
    cast(b, Mat::Gold, c, &rim);
    for s in -1..=1 {
        let p = c + d * r * 0.145 + side * (s as f32 * r * 0.46);
        tube(
            b,
            p - Y * r * 0.941,
            p + Y * r * 0.941,
            r * 0.069,
            Mat::Trim,
            INK,
        );
    }
}
pub(super) fn lampstand(b: &mut Builder, p: Vec3, cool: bool) {
    let mut stem = Buf {
        tint: INK,
        ..Default::default()
    };
    stem.lathe(
        Frame3::yaw(p, 0.22),
        &[
            (0.51, -0.302),
            (0.524, 0.221),
            (0.319, 0.441),
            (0.208, 1.114),
            (0.481, 1.321),
            (0.424, 1.51),
            (0., 1.51),
        ],
        8,
        false,
    );
    cast(b, Mat::StoneDeep, p, &stem);
    let c = p + Y * 1.451;
    let mut glass = Buf {
        tint: if cool { JADE } else { SALT },
        ..Default::default()
    };
    glass.lathe(
        Frame3::at(c),
        &[(0.371, 0.), (0.448, 0.614), (0.327, 0.792), (0., 0.792)],
        7,
        false,
    );
    cast(b, if cool { Mat::Glow } else { Mat::Ember }, p, &glass);
    let mut cap = Buf {
        tint: BRASS,
        ..Default::default()
    };
    cap.lathe(
        Frame3::at(c),
        &[(0.53, 0.732), (0.484, 0.822), (0.129, 1.087), (0., 1.163)],
        7,
        false,
    );
    for j in 0..5 {
        let a = j as f32 * TAU / 5.;
        let d = vec3(a.sin(), 0., a.cos());
        cap.tube(&[c + d * 0.374, c + d * 0.456 + Y * 0.817], 0.047, 0.043, 6)
    }
    cast(b, Mat::Trim, p, &cap);
    lamp(
        b,
        c + Y * 0.424,
        if cool {
            vec3(0.159, 1.836, 2.417)
        } else {
            vec3(3.624, 1.421, 0.428)
        },
        6.773,
    );
}
pub(super) fn kiln(b: &mut Builder, p: Vec3, r: f32, h: f32, dye: Vec3) {
    let mut skin = Buf {
        tint: dye,
        ..Default::default()
    };
    let mid = h * 0.531;
    let profile = [
        (r * 1.096, -p.y - 18.6),
        (r * 1.097, 0.173),
        (r, 1.536),
        (r * 0.973, mid * 0.78),
        (r * 0.91, mid * 0.87),
        (r * 0.782, mid * 0.921),
        (r * 0.52, mid),
        (r * 0.38, mid + 0.847),
        (r * 0.283, h - 1.892),
        (r * 0.408, h - 1.587),
        (r * 0.407, h - 0.196),
        (r * 0.349, h),
        (r * 0.244, h),
        (r * 0.244, h - 1.937),
        (0., h - 1.937),
    ];
    skin.lathe(Frame3::at(p), &profile, 16, false);
    cast(b, Mat::Tiles, p, &skin);
    for (y, w, thick) in [
        (0.84, 1.08, 0.336),
        (mid * 0.67, 0.992, 0.291),
        (mid * 0.816, 0.963, 0.164),
        (mid + 0.924, 0.398, 0.122),
        (h - 1.392, 0.409, 0.18),
        (h - 0.417, 0.422, 0.104),
    ] {
        let mut band = Buf {
            tint: if thick > 0.235 { INK } else { BRASS },
            ..Default::default()
        };
        let q = p + Y * y;
        band.lathe(
            Frame3::at(q),
            &[
                (r * w - 0.16, -thick),
                (r * w + 0.174, -thick * 0.63),
                (r * w + 0.163, thick * 0.69),
                (r * w - 0.149, thick),
            ],
            16,
            false,
        );
        cast(b, Mat::Trim, q, &band);
    }
    for j in 0..8 {
        let a = (j as f32 + 0.5) * TAU / 8.;
        let d = vec3(a.sin(), 0., a.cos());
        let toe = p + d * r * 0.963;
        let mut mouth = Buf {
            tint: INK,
            ..Default::default()
        };
        let xf = Frame3::yaw(toe + Y * 1.73, a);
        mouth.bevel_box(xf, vec3(r * 0.218, 1.861, 0.398), 0.152);
        cast(b, Mat::Trim, toe, &mouth);
        if j % 2 == 0 {
            porthole(
                b,
                toe + d * 0.431 + Y * 2.316,
                d,
                (r * 0.158).min(0.883),
                true,
            );
        } else {
            for t in 0..3 {
                let q = toe + d * 0.406 + Y * (1.996 + 0.523 * t as f32);
                let dir = Y.cross(d);
                rod(
                    b,
                    Mat::Ember,
                    q - dir * r * 0.121,
                    q + dir * r * 0.121,
                    0.093,
                    SALT,
                );
            }
        }
        let foot = p + d * r * 0.963 + Y * mid * 0.811;
        let peak = p + d * r * 0.413 + Y * (mid + 0.92);
        tube(b, foot, peak, 0.126, Mat::Trim, BRASS);
        let lip = p + d * r * 0.381 + Y * (h - 0.921);
        tube(b, lip - Y * 0.342, lip + Y * 0.281, 0.18, Mat::Ember, SALT);
    }
    let fire = p + Y * (h - 0.874);
    tube(b, fire - Y * 0.243, fire, r * 0.244, Mat::Ember, FLAME);
    lamp(b, fire + Y, vec3(5.135, 1.512, 0.223), 10.436);
}

// Throats are also the emission points in air.rs.
pub(super) const FURNACES: [(Vec3, f32, f32, Vec3); 7] = [
    (vec3(-13.512, 13.643, -67.39), 5.414, 19.68, OXIDE),
    (vec3(21.306, 12.571, -84.342), 6.281, 24.57, FLINT),
    (vec3(56.172, 22.178, 17.459), 6.271, 31.97, OXIDE),
    (vec3(91.742, 19.615, 18.722), 4.427, 18.247, SHALE),
    (vec3(-0.41, 23.052, 93.461), 9.631, 45.73, OXIDE),
    (vec3(-19.014, 20.19, 83.874), 5.11, 24.361, JADE),
    (vec3(-77.971, 22.551, -14.688), 4.869, 17.91, BRASS),
];
pub(super) fn awning(b: &mut Builder, p: Vec3, d: Vec3, w: f32, l: f32, h: f32, c: Vec3) {
    let x = Y.cross(d);
    let at = |u: f32, v: f32| {
        p + x * ((2. * u - 1.) * w)
            + d * ((2. * v - 1.) * l)
            + Y * (h - 0.957 * (PI * u).sin() - 1.079 * v + 0.371 * (PI * v).sin())
    };
    for s in [0., 1.] {
        for end in [0., 1.] {
            let q = at(s, end);
            tube(
                b,
                q.with_y(p.y - 1.02),
                q + Y * 0.541,
                0.157,
                Mat::Wood,
                FLINT,
            );
            tube(
                b,
                q.with_y(p.y - 0.227),
                q.with_y(p.y + 0.51),
                0.253,
                Mat::Trim,
                BRASS,
            );
            tube(b, q - Y * 0.36, q + Y * 0.158, 0.187, Mat::Trim, OXIDE);
            beam(
                b,
                q - Y * 1.331,
                q + x * (1. - s * 2.) * 1.231 - Y * 0.404,
                0.104,
                SHALE,
            );
        }
        let rail: Vec<_> = (0..=10)
            .map(|i| at(s, i as f32 / 10.) - Y * 0.138)
            .collect();
        let mut ribs = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ribs.tube(&rail, 0.139, 0.139, 8);
        cast(b, Mat::Wood, rail[0], &ribs);
        rope(
            b,
            at(0., s) - Y * 0.106,
            at(1., s) - Y * 0.108,
            0.947,
            0.089,
        );
    }
    for j in 0..9 {
        let mut panel = Buf {
            tint: if j % 3 == 1 { SALT } else { c },
            ..Default::default()
        };
        let x = |u: f32| (u + j as f32) / 9.;
        panel.surface(3, 7, |u, v| at(x(u), v) - Y * (0.072 * (u * PI).sin()));
        for t in [0., 1.] {
            panel.surface(6, 2, |u, v| {
                at(x(u), t) - Y * (0.072 * (u * PI).sin() + v * (0.26 + 0.235 * (PI * u).sin()))
                    + d * (t - 0.5) * v * 0.143
            });
        }
        cast(b, Mat::Cloth, p, &panel);
    }
}
pub(super) fn barrel(b: &mut Builder, p: Vec3, r: f32) {
    let mut staves = Buf {
        tint: vec3(0.888, 0.663, 0.459),
        ..Default::default()
    };
    let scale = |profile: &[(f32, f32)]| {
        profile
            .iter()
            .map(|(x, y)| (*x * r, *y * r))
            .collect::<Vec<_>>()
    };
    let f = Frame3::yaw(p, 0.45);
    staves.lathe(
        f,
        &scale(&[
            (0.89, -0.074),
            (1., 1.142),
            (0.901, 2.325),
            (0.782, 2.328),
            (0.761, 2.21),
            (0., 2.212),
        ]),
        11,
        false,
    );
    cast(b, Mat::Wood, p, &staves);
    let mut hoops = Buf {
        tint: INK,
        ..Default::default()
    };
    for (y, w) in [(0.256, 0.966), (1.131, 1.061), (2.044, 0.974)] {
        hoops.lathe(
            f,
            &scale(&[
                (w - 0.09, y - 0.096),
                (w, y - 0.082),
                (w, y + 0.082),
                (w - 0.094, y + 0.091),
            ]),
            11,
            false,
        )
    }
    cast(b, Mat::Trim, p, &hoops);
    let mut lid = Buf {
        tint: SALT,
        ..Default::default()
    };
    rivet(&mut lid, p + vec3(0.325, 2.211, -0.272) * r, Y, r * 0.184);
    cast(b, Mat::Trim, p, &lid);
}

// The old aqueduct has a bronze relief of a ray at each bend. Its
// wings turn down over the intake and lie flat along the level run.
pub(super) fn ray(b: &mut Builder, p: Vec3, face: Vec3, nose: Vec3, r: f32) {
    let x = face.cross(nose);
    let at = |u: f32, v: f32, w: f32| p + (x * u + nose * v + face * w) * r;
    let mut relief = Buf {
        tint: vec3(0.134, 0.592, 0.65),
        ..Default::default()
    };
    let mut fillet = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let wing = |u: f32, v: f32| {
            let hump = (PI * u).sin();
            let leading = 0.549 - u * u * 0.623;
            at(
                s * (0.043 + u * 1.196),
                leading - v * (1.014 * (1. - u) + 0.183 + 0.193 * hump),
                0.067 + 0.168 * hump + 0.113 * (PI * v).sin(),
            )
        };
        relief.surface(8, 5, |u, v| wing(if s > 0. { u } else { 1. - u }, v));
        relief.surface(8, 5, |u, v| {
            wing(if s < 0. { u } else { 1. - u }, v) - face * r * 0.137
        });
        for end in [0., 1.] {
            let lip: Vec<_> = (0..=12)
                .map(|i| wing(i as f32 / 12., end) - face * 0.046 * r)
                .collect();
            fillet.tube(&lip, 0.083 * r, 0.056 * r, 7);
        }
        for j in 1..=3 {
            let u = 0.178 * j as f32;
            let mid: Vec<_> = (0..=5)
                .map(|k| wing(u, k as f32 * 0.16 + 0.096) + face * 0.016 * r)
                .collect();
            fillet.tube(&mid, 0.027 * r, 0.016 * r, 6)
        }
        let eye = at(s * 0.174, 0.374, 0.241);
        ball(&mut fillet, eye, 0.131 * r);
        ball(b.buf(Mat::Glow, eye), eye + face * r * 0.082, 0.086 * r);
    }
    relief.tube(
        &[
            at(0., 0.747, 0.134),
            at(0., 0.423, 0.213),
            at(0., -0.469, 0.135),
            at(-0.138, -0.894, 0.098),
            at(0.097, -1.571, 0.064),
        ],
        0.238 * r,
        0.027 * r,
        9,
    );
    cast(b, Mat::Trim, p, &fillet);
    cast(b, Mat::Marble, p, &relief);
    tube(
        b,
        p - face * 0.792,
        p + face * 0.144,
        r * 0.241,
        Mat::Trim,
        INK,
    );
}
