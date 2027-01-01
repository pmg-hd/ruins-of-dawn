//! The three spouts of the jaguar bath pick up in succession. The
//! curtains end at the current water level, including after a reload.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, lantern};
use sculpture::{blade, oval};
const JADE: Vec3 = vec3(0.109, 0.451, 0.384);
const INDIGO: Vec3 = vec3(0.106, 0.283, 0.542);
const OCHRE: Vec3 = vec3(0.96, 0.501, 0.096);
const MILK: Vec3 = vec3(0.981, 0.874, 0.652);
const DARK: Vec3 = vec3(0.152, 0.136, 0.077);
const SPOUTS: [Vec3; 3] = [
    vec3(-102.891, 82.397, 265.023),
    vec3(-102.744, 82.386, 273.971),
    vec3(-101.612, 84.129, 269.5),
];
const WIDTH: [f32; 3] = [1.641, 1.618, 2.831];

fn jaguar(b: &mut Builder) {
    let q = SPOUTS[2];
    let x = -Z;
    let eye = q - X * 1.348 + Y * 2.639;
    let mut stone = Buf {
        tint: OCHRE,
        ..Default::default()
    };
    let mut cream = Buf {
        tint: MILK,
        ..Default::default()
    };
    let mut onyx = Buf {
        tint: DARK,
        ..Default::default()
    };
    let mut bronze = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut glaze = Buf {
        tint: JADE,
        ..Default::default()
    };
    let shape = Quat::from_rotation_y(FRAC_PI_2);
    let head = eye - X * 2.146 + Y * 0.334;
    oval(&mut stone, head, vec3(3.366, 3.118, 2.469), shape, 21);
    // Paired fangs frame the watercourse through the open jaw.
    let throat = q - X * 1.076 + Y * 0.534;
    oval(&mut onyx, throat, vec3(1.863, 1.136, 0.64), shape, 15);
    let chin = q - X * 1.111 - Y * 0.437;
    oval(&mut stone, chin, vec3(2.136, 0.669, 1.474), shape, 17);
    oval(
        &mut cream,
        chin + X * 0.316 - Y * 0.155,
        vec3(1.941, 0.448, 1.263),
        shape,
        14,
    );
    let nose = eye - X * 0.523 + Y * 0.428;
    oval(&mut stone, nose, vec3(0.951, 1.423, 1.158), shape, 17);
    for s in [-1., 1.] {
        let v = x * s;
        let ear = head + Y * 2.327 + v * 2.489 - X * 0.171;
        let r = shape * Quat::from_rotation_z(-s * 0.401);
        oval(&mut stone, ear, vec3(0.883, 1.152, 0.683), r, 13);
        oval(&mut onyx, ear + X * 0.486, vec3(0.596, 0.851, 0.287), r, 10);
        oval(
            &mut bronze,
            ear + X * 0.629,
            vec3(0.403, 0.621, 0.214),
            r,
            10,
        );
        let cheek = eye + v * 1.937 - X * 0.819 - Y * 0.78;
        oval(&mut stone, cheek, vec3(1.274, 1.397, 1.031), shape, 15);
        let spot = eye + v * 1.341 - X * 0.029;
        let corner = spot + v * 0.953 + Y * 0.469 - X * 0.376;
        let brow = spot - v * 0.79 - Y * 0.347 + X * 0.323;
        blade(&mut onyx, brow, corner, X, 0.639, 0.428);
        let iris = spot + X * 0.416 + Y * 0.051;
        oval(&mut glaze, iris, vec3(0.429, 0.422, 0.166), shape, 12);
        oval(
            &mut bronze,
            iris + X * 0.119,
            vec3(0.327, 0.294, 0.137),
            shape,
            11,
        );
        oval(
            &mut onyx,
            iris + X * 0.223,
            vec3(0.111, 0.28, 0.108),
            shape,
            11,
        );
        oval(
            &mut cream,
            iris + X * 0.326 + Y * 0.139 + v * 0.09,
            Vec3::splat(0.073),
            shape,
            7,
        );
        let browline = [
            brow + Y * 0.613 + X * 0.163,
            iris + Y * 0.717,
            corner + Y * 0.519,
            corner + Y * 0.147 + v * 0.567 - X * 0.771,
        ];
        cream.tube(&browline, 0.247, 0.113, 10);
        let whisker = q + v * 0.923 + Y * 1.359 - X * 0.647;
        oval(&mut cream, whisker, vec3(0.862, 0.681, 1.084), shape, 15);
        let fang = whisker + v * 0.723 + X * 0.329;
        cream.tube(
            &[
                fang,
                fang - Y * 0.966 + X * 0.217,
                fang - Y * 1.622 + X * 0.024 - v * 0.226,
            ],
            0.294,
            0.016,
            11,
        );
        for j in 0..4 {
            let u = j as f32 - 1.5;
            oval(
                &mut onyx,
                whisker
                    + v * u * 0.261
                    + X * (1.064 - u.abs() * 0.044)
                    + Y * 0.093 * (2.13 * u).cos(),
                Vec3::splat(0.083),
                shape,
                8,
            );
            let gem = cheek + Y * u * 0.535 + X * 0.889 + v * (0.149 + 0.217 * (u * 1.65).sin());
            oval(&mut onyx, gem, vec3(0.279, 0.239, 0.143), shape, 9);
            if j % 2 == 0 {
                oval(&mut stone, gem + X * 0.111, Vec3::splat(0.091), shape, 7)
            }
        }
        for j in 0..4 {
            let k = j as f32;
            let point = ear + v * (1.073 + k * 0.329) + Y * (2.341 - k * 1.371);
            blade(
                &mut glaze,
                head + v * 1.974 - X * 0.817,
                point - X * 1.123,
                X,
                0.588,
                0.46,
            );
            blade(
                &mut bronze,
                ear - X * 0.639,
                point - X * 0.741,
                X,
                0.172,
                0.216,
            )
        }
        let temple = head + v * 2.819 - X * 0.118;
        ring(&mut bronze, temple - Y * 1.451, X, 0.746, 0.127, 15);
        oval(
            &mut glaze,
            temple - Y * 2.19,
            vec3(0.296, 0.406, 0.267),
            shape,
            9,
        );
    }
    let snout = q + Y * 1.94 + X * 0.17;
    oval(&mut onyx, snout, vec3(0.673, 0.362, 0.431), shape, 14);
    onyx.tube(
        &[snout, snout - Y * 0.648, snout - Y * 0.991 - X * 0.39],
        0.227,
        0.059,
        9,
    );
    let forehead = head + X * 1.783 + Y * 1.791;
    for j in -2..=2 {
        let a = forehead + x * j as f32 * 0.447 - X * (j as f32).abs() * 0.092;
        blade(
            &mut onyx,
            a - Y * 0.576,
            a + Y * 0.763 - X * 0.236,
            X,
            0.159,
            0.139,
        )
    }
    let crest = forehead + Y * 1.876 - X * 0.629;
    ring(&mut bronze, crest, X, 1.129, 0.167, 17);
    oval(&mut glaze, crest, vec3(1.137, 1.131, 0.478), shape, 18);
    mechanisms::glyph(&mut bronze, crest + X * 0.561, X, 0, 0.788);
    for j in -4..=4 {
        let d = Quat::from_rotation_x(j as f32 * 0.461) * Y;
        let end = crest + d * (3.051 - (j as f32 * 0.28).abs()) - X * 1.161;
        blade(
            if j % 2 == 0 { &mut bronze } else { &mut glaze },
            crest + d * 0.731 - X * 0.171,
            end,
            X,
            0.501,
            0.261,
        )
    }
    cast(b, Mat::Tiles, eye, &glaze);
    cast(b, Mat::Gold, eye, &bronze);
    cast(b, Mat::Stone, eye, &stone);
    cast(b, Mat::Trim, eye, &onyx);
    cast(b, Mat::Marble, eye, &cream);
    lamp(b, eye + X * 5.432, vec3(3.849, 2.883, 1.719), 11.786);
}

fn serpent(b: &mut Builder, at: Vec3, s: f32) {
    let x = Z * s;
    let mut body = Buf {
        tint: JADE,
        ..Default::default()
    };
    let mut orange = Buf {
        tint: HEAT,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut ivory = Buf {
        tint: MILK,
        ..Default::default()
    };
    let curve = [
        at - X * 5.272 - Y * 1.733 + x * 1.262,
        at - X * 4.242 + Y * 6.654 + x * 1.636,
        at - X * 2.817 + Y * 5.078 + x * 0.559,
        at - X * 2.054 + Y * 2.487,
        at - X * 0.771 + Y * 1.043,
    ];
    body.tube(&curve, 1.052, 0.698, 11);
    let jaw = at - X * 0.712;
    oval(
        &mut body,
        jaw - Y * 0.272,
        vec3(1.093, 0.426, 1.216),
        Quat::IDENTITY,
        15,
    );
    oval(
        &mut body,
        jaw + Y * 1.153,
        vec3(1.422, 0.746, 1.301),
        Quat::IDENTITY,
        15,
    );
    for j in 0..6 {
        let a = j as f32 / 5.;
        let end = curve[1] + Y * (1.382 - a * 2.974) + x * (1.461 + a * 1.622);
        let q = curve[1].lerp(curve[2], a);
        let root = q + X * 0.321;
        blade(&mut orange, root, end, X, 0.577, 0.384);
        blade(&mut gold, root + X * 0.31, end + X * 0.334, X, 0.177, 0.21)
    }
    for dir in [-1., 1.] {
        let v = x * dir;
        let eye = jaw + Y * 1.699 + v * 0.82 + X * 0.657;
        oval(
            &mut orange,
            eye,
            vec3(0.354, 0.416, 0.387),
            Quat::IDENTITY,
            10,
        );
        oval(
            &mut gold,
            eye + X * 0.287,
            vec3(0.132, 0.264, 0.193),
            Quat::IDENTITY,
            8,
        );
        let tusk = jaw + v * 0.928 + Y * 0.887 + X * 0.717;
        ivory.tube(
            &[
                tusk,
                tusk - Y * 0.521 + v * 0.081,
                tusk - Y * 1.007 - X * 0.163,
            ],
            0.193,
            0.017,
            9,
        );
        let brow = eye - X * 0.293;
        blade(
            &mut gold,
            brow - v * 0.514,
            brow + v * 0.793 + Y * 0.697,
            X,
            0.183,
            0.326,
        )
    }
    let cap = at - X * 3.814 + Y * 5.692 + x * 2.086;
    let arch = cap.with_y(80.17);
    tube(b, arch - Y * 2.384, cap, 0.789, Mat::Stone, LIGHT);
    for t in [0.246, 0.367, 0.948] {
        ring(&mut gold, arch.lerp(cap, t), Y, 0.829, 0.114, 13)
    }
    spray(b, cap, 1.382, 526 + s as i32);
    fallvine(b, cap + X * 0.981, 3.648 + 0.891 * s, X, 361 + s as i32);
    let arm = cap + X * 1.913 - Y * 1.77;
    girder(
        b,
        arm - X * 2.836,
        arm + X * 0.569,
        0.21,
        0.152,
        Mat::Wood,
        BRASS,
    );
    lantern(b, arm - Y * 1.998, 2.057, true);
    cast(b, Mat::Tiles, jaw, &body);
    cast(b, Mat::Marble, jaw, &ivory);
    cast(b, Mat::Cloth, jaw, &orange);
    cast(b, Mat::Gold, jaw, &gold)
}

fn crest(b: &mut Builder) {
    // The old sanctuary rests on the arch over the submerged street.
    let p = vec3(-108.469, 82.481, 269.5);
    solid(b, Mat::StoneDeep, p, vec3(3.967, 0.387, 7.967), LIGHT);
    solid(
        b,
        Mat::Tiles,
        p + Y * 0.481,
        vec3(4.216, 0.226, 7.841),
        JADE,
    );
    let turn = p - X * 1.818 + Y * 6.71;
    tube(b, turn - Y * 6.571, turn, 1.935, Mat::Stone, DEEP);
    for s in [-1., 1.] {
        let foot = p + Z * 4.987 * s - X * 2.756;
        let post = foot + Y * (6.483 + 0.791 * s);
        let mut root = Buf {
            tint: vec3(0.428, 0.283, 0.184),
            ..Default::default()
        };
        root.tube(
            &[
                foot - Y * 1.231,
                post - Y * 3.844 + Z * 1.291 * s,
                post,
                post + Y * 2.38 - X * 1.813,
                turn + Y * 2.48 - X * 2.166,
            ],
            1.331,
            0.479,
            10,
        );
        root.tube(
            &[
                post - Y * 2.176,
                turn - Y * 0.627,
                turn + X * 2.469 + Y * 2.355,
            ],
            0.912,
            0.53,
            9,
        );
        cast(b, Mat::Wood, post, &root);
        spray(b, post, 1.891, 149 + s as i32);
        fallvine(b, post + X * 1.177, 3.729, -X, 178 + s as i32);
        spray(b, foot + Z * 1.77 * s, 1.388, 97 + s as i32);
    }
    houses::roof(b, turn - X * 0.971 + Y * 2.834, X, 6.437, 2.787, INDIGO)
}

#[derive(Default)]
pub(super) struct Fountain {
    sheet: usize,
}

pub(super) fn build(b: &mut Builder, w: &mut Fountain) {
    crest(b);
    jaguar(b);
    for (q, s) in [(SPOUTS[0], -1.), (SPOUTS[1], 1.)] {
        serpent(b, q, s)
    }
    let mut m = Model::new();
    let g = part(&mut m, Mat::Fall, Vec3::ONE);
    // Unit sheet with a short level lip, diving in a parabola under
    // gravity. Scaling the arc every frame keeps the spray on the pool.
    let n = 12;
    let h = 19;
    for k in 0..=h {
        let v = k as f32 / h as f32;
        let t = (v - 0.185) * 1.341;
        for j in 0..=n {
            let u = j as f32 / n as f32 - 0.5;
            let p = vec3(t - u * u * 0.147, -t.max(0.).powi(2), u * (1. + 0.193 * v));
            let norm = vec3(2. * v, 0.712, u * 0.61).normalize();
            let alpha = (1. - (2. * u).powi(6)) * (1. - v.powi(6)) * (v * 12.).min(1.);
            g.vert(
                p,
                norm,
                [u + 0.5, v * 0.57],
                vec3(0.728, 0.923, 1.).lerp(Vec3::ONE, v),
                alpha,
            );
            if j < n && k < h {
                let i = k * (n + 1) + j;
                g.idx
                    .extend([i, i + 1, i + n + 1, i + n + 1, i + 1, i + n + 2]);
            }
        }
    }
    w.sheet = b.model(m);
}

fn curtains(rise: f32, time: f32, mut emit: impl FnMut(Mat4, terrain::Waterfall)) {
    let surface = well::HIGH + water_offset(rise);
    for (j, p) in SPOUTS.into_iter().enumerate() {
        let u = rise - 2. * j as f32;
        if u <= 0. {
            continue;
        }
        let flow = city::ease(u / 0.342);
        let depth = p.y - surface;
        let head = 0.81 + 0.074 * (time * 4.113 + j as f32 * 1.937).sin();
        let pressure = head + 0.517 * (1. - city::ease((u - 0.911) / 0.749));
        let width = WIDTH[j] * flow.sqrt().max(0.001) * pressure;
        let reach = (depth * 0.621).sqrt() * pressure;
        let stretch = vec3(reach, depth, width);
        emit(
            Mat4::from_scale_rotation_translation(stretch, Quat::IDENTITY, p),
            terrain::Waterfall {
                top: p,
                out: X,
                width,
                drop: depth,
                reach,
            },
        );
    }
}
impl Fountain {
    pub(super) fn flow(
        &self,
        rise: f32,
        time: f32,
        mut emit: impl FnMut(usize, Mat4, terrain::Waterfall),
    ) {
        curtains(rise, time, |xf, w| emit(self.sheet, xf, w))
    }
}

#[cfg(test)]
#[test]
fn the_three_spouts_open_in_turn_and_follow_the_waterline() {
    for i in 0..=360 {
        let tick = i as f32 / 60.;
        let mut n = 0;
        curtains(tick, tick, |xf, w| {
            let end = xf.transform_point3(vec3(1., -1., 0.));
            assert!((end.y - well::HIGH - water_offset(tick)).abs() < 0.0001);
            assert!(end.distance(w.impact(0.)) < 0.001);
            assert!(xf.determinant() > 0.);
            n += 1;
        });
        assert_eq!(
            n,
            usize::from(i > 0) + usize::from(i > 120) + usize::from(i > 240)
        )
    }
}
