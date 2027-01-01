//! Rust red beds split by faults. Each cut reaches the scree floor. A
//! vertical fault has a common displacement for every sediment layer.
use super::*;
use smith::*;
use terrain::hash;
const SHALE: Vec3 = vec3(0.524, 0.43, 0.56);
const LOAM: Vec3 = vec3(0.867, 0.634, 0.512);
const LIME: Vec3 = vec3(0.994, 0.88, 0.696);
const FORM: [(f32, f32, Vec3); 11] = [
    (0., 1.28, SHALE),
    (0.27, 1.12, SHALE),
    (0.31, 1.06, LOAM),
    (0.43, 1.09, LOAM),
    (0.54, 0.962, LIME),
    (0.564, 0.95, SHALE),
    (0.67, 0.935, LOAM),
    (0.803, 0.893, LOAM),
    (0.83, 0.817, LIME),
    (0.97, 0.856, LOAM),
    (1., 0.782, LIME),
];
fn bluff(b: &mut Builder, p: Vec3, rx: f32, rz: f32, seed: i32, kind: u8) {
    let far = kind >= 2;
    let bed = kind == 0;
    let n = if far { 12 } else { 20 };
    let mut g = Buf::default();
    let vertex = |i: usize, j: i32| {
        let j = j % n;
        let (t, s, _) = FORM[i];
        let a = j as f32 * TAU / n as f32;
        let (z, x) = a.sin_cos();
        let squircle = |q: f32| q.signum() * q.abs().powf(if bed { 0.37 } else { 0.694 });
        let noise = (hash(j, seed, 81) - 0.46) * 0.28 + (hash(j, i as i32, seed) - 0.5) * 0.086;
        let pinch = if bed {
            0.953 + (s - 0.781) * 0.58 + noise * 0.31
        } else {
            s + noise
        };
        let shoulder = hash(j, seed, 61) * (if bed { 0.12 } else { 3.69 })
            + (x * 0.54 - z * 0.87) * (if bed { 0.062 } else { 1.61 });
        vec3(
            p.x + rx * squircle(x) * pinch,
            -19. + (p.y + 19. + shoulder) * t,
            p.z + rz * squircle(z) * pinch,
        )
    };
    for i in 0..FORM.len() - 1 {
        for j in 0..n {
            let row = [
                vertex(i, j),
                vertex(i + 1, j),
                vertex(i + 1, j + 1),
                vertex(i, j + 1),
            ];
            let normal = (row[1] - row[0]).cross(row[3] - row[0]).normalize_or(Y);
            let tag = hash(j, seed, 992);
            let tone = FORM[i].2;
            g.tint = if i == 5 && tag > 0.53 {
                tone.lerp(TARNISH, 0.62)
            } else {
                tone
            } * (0.741 + tag * 0.38);
            g.quad(
                row,
                normal,
                row.map(|v| super::super::shapes::box_uv(v, normal, 6.15)),
                [0.63, 0.944, 0.897, 0.606],
            );
        }
    }
    for i in 0..n {
        let a = vertex(10, i + 1);
        let c = vertex(10, i);
        let normal = (a - p).cross(c - p).normalize_or(Y);
        g.tint = LIME;
        let [i0, i1, i2] =
            [p, a, c].map(|v| g.vert(v, normal, [v.x * 0.185, v.z * 0.185], WHITE, 0.));
        g.tri(i0, i1, i2);
    }
    if kind != 2 {
        b.mesh_hull(&g, Surface::Stone);
    }
    b.buf(Mat::Rock, p).append(&g, Mat4::IDENTITY);
}
pub(super) fn bench(b: &mut Builder, at: Vec3, x: f32, z: f32) {
    let seed = at.x as i32 * 119 + at.z as i32;
    bluff(b, at - Y * 0.917, x, z, seed, 0);
}
pub(super) fn geode(b: &mut Builder, p: Vec3, s: f32, seed: i32, green: bool) {
    let mut g = Buf::default();
    for i in 0..7 {
        let a = 2.399 * i as f32;
        let d = vec3(a.cos(), 0., a.sin());
        let r = (0.12 + hash(i, seed, 6) * 0.19) * s;
        let h = (0.67 + hash(i, seed, 79) * 1.77) * s;
        let at = p + d * 0.41 * s - Y * s * 0.128;
        let axis = (Y + d * hash(i, seed, 3) * 0.761).normalize();
        g.tint = if green {
            vec3(0.357, 0.948, 0.832)
        } else {
            vec3(1., 0.613, 0.195)
        } * (0.68 + hash(8, i, seed) * 0.35);
        g.lathe(
            Frame3 {
                at,
                rot: Quat::from_rotation_arc(Y, axis),
            },
            &[
                (r, 0.),
                (r * 0.941, h * 0.69),
                (r * 0.41, h * 0.92),
                (0., h),
            ],
            6,
            false,
        );
    }
    cast(b, Mat::Marble, p, &g);
    if s > 1.47 {
        lamp(
            b,
            p + Y * 1.69 * s,
            if green {
                vec3(0.115, 1.37, 1.65)
            } else {
                vec3(1.89, 0.67, 0.15)
            },
            s * 4.34,
        );
    }
}
pub(super) fn canyon(b: &mut Builder) {
    // A continuous low basin under the railway and salt galleries. The
    // tailings flow east, far below every survivable fall.
    b.show(
        Mat::Ground,
        vec3(-431., -22., -414.),
        vec3(489., -13.36, 511.),
    );
    for j in -3..=5 {
        let z = j as f32 * 53.;
        let point = |i: i32, k: f32| {
            vec3(
                31. + (i as f32 * 0.66).cos() * 10. + k * 23.,
                -12.38,
                i as f32 * 53.,
            )
        };
        let corners = [
            point(j + 1, -1.),
            point(j + 1, 1.),
            point(j, 1.),
            point(j, -1.),
        ];
        b.buf(Mat::Water, vec3(31., -12.38, z + 26.5))
            .quad(corners, Y, [[2.14, 0.]; 4], [1.; 4]);
    }
    for (i, (x, y, z, w, h)) in [
        (-95., 53., -66., 17., 38.),
        (-34., 46., -77., 18., 33.),
        (-46., 39., -39., 12., 17.),
        (-16., 42., -34., 11., 18.),
        (-98., 34., -4., 17., 39.),
        (-95., 44., 26., 21., 18.),
        (-70., 46., 31., 22., 19.),
        (-44.73, 41., 28.57, 14.24, 14.871),
        (-30.67, 36.39, 26., 4.718, 13.823),
        (23., 38., 29., 14., 21.),
        (62., 43., 33., 9., 16.),
        (86., 48., 24., 12.71, 17.14),
        (111., 44., 27., 9., 19.),
        (173.64, 42.63, 11., 11.78, 32.32),
        (12., 57., -95., 40., 16.),
        (49., 42., -31., 25., 15.),
        (97., 31., -39., 19., 12.),
        (139., 36., -96., 29., 15.),
        (181., 55., -47., 16., 38.),
        (-123., 39., 61., 12., 46.),
        (-107., 39., 93., 27., 16.),
        (-48., 37., 94., 14., 18.),
        (-22., 30., 96., 16., 17.),
        (17., 36., 98., 17., 15.),
        (47., 34., 99., 11., 14.),
        (91.91, 37., 105., 4.29, 13.69),
        (116., 47., 96., 7., 13.),
        (161., 62., 82., 15., 44.),
        (-94., 47., 135., 14., 27.),
        (-58., 40., 153., 44., 12.),
        (11., 39., 164., 51., 21.),
        (82., 51., 157., 33., 15.),
        (172., 61., 146., 16., 26.),
        (92., 43., -95., 28., 12.),
        (-27., 23., -17., 16., 9.),
        (-121., 40., 17., 17., 26.),
        (-42., 11., 129., 12., 4.),
        (21., 47., -14., 11., 9.),
    ]
    .into_iter()
    .enumerate()
    {
        bluff(b, vec3(x, y, z), w, h, 256 + i as i32, 1);
    }
    for (i, p) in [
        vec3(77., 58., 204.),
        vec3(188., 69., 191.),
        vec3(179., 49., 243.),
        vec3(61., 47., 273.),
        vec3(188., 82., 327.),
        vec3(85., 61., 338.),
        vec3(136., 91., 418.),
    ]
    .into_iter()
    .enumerate()
    {
        bluff(
            b,
            p,
            if i == 6 { 54. } else { 24. },
            39.,
            1057 + i as i32,
            3,
        );
    }
    for j in 0..41 {
        let a = j as f32 * TAU / 41.;
        let p = vec3(
            21. + a.cos() * 285.,
            54. + hash(j, 457, 84) * 79.,
            68. + a.sin() * 272.,
        );
        if p.z > 191. && (p.x - 134.).abs() < 108. {
            continue;
        }
        bluff(
            b,
            p,
            41. + hash(j, 2, 6) * 41.,
            41. + hash(j, 1021, 6) * 34.,
            j + 891,
            2,
        );
    }
}
