//! A windward square has split streamers and brass fire baskets. The
//! same colours and beasts return on the long standards in the cloisters.
use super::super::craft::flora::{orchid, tuft};
use super::*;
pub(super) fn lantern(b: &mut Builder, p: Vec3, hot: bool) {
    let mut g = Buf {
        tint: STORM,
        ..Default::default()
    };
    g.lathe(
        Frame3::at(p),
        &[
            (0.462, -0.31),
            (0.589, -0.13),
            (0.566, -0.041),
            (0.326, 0.098),
            (0.313, 0.992),
            (0.527, 1.11),
            (0.226, 1.42),
            (0., 1.62),
        ],
        8,
        false,
    );
    cast(b, Mat::Trim, p, &g);
    let g = b.buf(if hot { Mat::Ember } else { Mat::Glow }, p);
    g.lathe(
        Frame3::at(p),
        &[(0.372, -0.01), (0.414, 0.99), (0., 1.01)],
        8,
        false,
    );
    for i in 0..6 {
        let d = vec3((i as f32 * PI / 3.).sin(), 0., (i as f32 * PI / 3.).cos());
        rod(
            b,
            Mat::Gold,
            p + d * 0.439,
            p + d * 0.487 + Y * 1.097,
            0.047,
            IVORY,
        );
    }
    ball(b.buf(Mat::Gold, p), p + Y * 1.53, 0.146);
    lamp(
        b,
        p + Y * 0.669,
        if hot {
            vec3(4.21, 1.977, 0.583)
        } else {
            vec3(0.221, 2.76, 3.261)
        },
        7.57,
    );
}
pub(super) fn sconce(b: &mut Builder, p: Vec3, d: Vec3, hot: bool) {
    let seat = p - Y * 0.221;
    let root = seat - d * 0.972;
    girder(b, seat + d * 0.108, root, 0.227, 0.122, Mat::Wood, STORM);
    rod(b, Mat::Gold, root - Y * 0.963, seat, 0.104, IVORY);
    rod(b, Mat::Trim, root - Y * 0.973, root + Y * 0.272, 0.132, INK);
    lantern(b, p, hot);
}
pub(super) fn brazier(b: &mut Builder, p: Vec3, hot: bool) {
    let mut g = Buf::default();
    g.lathe(
        Frame3::at(p),
        &[
            (0.853, -0.2),
            (0.849, 0.211),
            (0.621, 0.348),
            (0.484, 1.42),
            (0.711, 1.571),
            (0.754, 1.812),
            (0., 1.813),
        ],
        8,
        false,
    );
    cast(b, Mat::StoneDeep, p, &g);
    for y in [0.294, 1.522] {
        ring(b.buf(Mat::Gold, p), p + Y * y, Y, 0.637, 0.073, 11);
    }
    lantern(b, p + Y * 1.977, hot);
}
// Split hem and embroidered edge follow the creases of the cloth.
pub(super) fn standard(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32, i: usize) {
    let side = Y.cross(d);
    let face = |u: f32, v: f32| {
        let x = 2. * u - 1.;
        let cut = (0.91 + 0.09 * (2.7 * x).cos()) * v;
        let z = 0.171 * (x * 9.33 + v * 2.3).sin() + 0.198 * v * x + v * v * 0.331;
        p + side * x * w - Y * h * cut + d * z
    };
    let mut g = Buf {
        tint: [PINE, WINE, LAKE][i],
        ..Default::default()
    };
    g.surface(16, 10, face);
    b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for j in [0.056, 0.944] {
        let edge: Vec<_> = (0..=11)
            .map(|k| face(j, k as f32 / 11.) + d * 0.084)
            .collect();
        trim.tube(&edge, 0.048, 0.059, 6);
    }
    for v in [0.11, 0.932] {
        let edge: Vec<_> = (0..=16)
            .map(|k| face(k as f32 / 16., v) + d * 0.097)
            .collect();
        trim.tube(&edge, 0.071, 0.048, 6);
    }
    b.buf(Mat::Gold, p).append(&trim, Mat4::IDENTITY);
    let mut mark = Buf {
        tint: IVORY,
        ..Default::default()
    };
    heraldry::crest(&mut mark, Vec3::ZERO, i, w * 0.739);
    b.buf(Mat::Marble, p).append(
        &mark,
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(dir_yaw(-d)),
            p - Y * h * 0.45 + d * 0.341,
        ),
    );
    tube(
        b,
        p - side * (w + 0.48),
        p + side * (w + 0.48),
        0.131,
        Mat::Gold,
        IVORY,
    );
    for s in [-1., 1.] {
        let a = p + side * s * (w + 0.42);
        ball(b.buf(Mat::Gold, p), a, 0.211);
        rod(b, Mat::Wood, a, a - d * 1.141 - Y * 0.372, 0.116, IVORY);
    }
}
pub(super) fn pennon(b: &mut Builder, p: Vec3, h: f32, c: Vec3) {
    tube(b, p - Y * 0.53, p + Y * h, 0.115, Mat::Wood, IVORY);
    let mast = p + Y * h;
    ball(b.buf(Mat::Gold, p), mast, 0.22);
    let mut g = Buf {
        tint: c,
        ..Default::default()
    };
    g.surface(13, 2, |u, v| {
        let w = (1. - u * 0.71) * (0.98 + 0.072 * (u * 21.7).cos());
        mast + vec3(
            u * (4.69 + (2. * v - 1.).abs() * 0.78),
            v * w * 1.72 - 2.98 + 0.536 * (u * 7.48).sin() + u * 1.044,
            0.416 * (u * 11.56).sin(),
        )
    });
    b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
}
pub(super) fn bed(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    let mut g = Buf {
        tint: vec3(0.791, 0.944, 0.576),
        ..Default::default()
    };
    g.lathe(
        Frame3::at(p),
        &[
            (r * 1.12, -0.381),
            (r, 0.172),
            (r * 0.82, 0.318),
            (r * 0.72, 0.367),
            (0., 0.61),
        ],
        11,
        true,
    );
    cast(b, Mat::Ground, p, &g);
    for j in 0..12 {
        let h = terrain::hash(j, 3, seed);
        let a = j as f32 * 2.39996;
        let d = vec3(a.sin(), 0., a.cos());
        let q = p + d * (r * (0.33 + h * 0.544)) + Y * (0.431 - h * 0.24);
        tuft(b, q, r * (0.091 + 0.36 * h), seed + j);
        if j % 2 == 0 {
            orchid(
                b,
                q + Y * 0.26,
                0.633 + h * 0.351,
                if j % 3 == 0 { WINE } else { IVORY },
                seed + j,
            );
        }
    }
}
pub(super) fn ivy(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32) {
    let side = Y.cross(d);
    let mut g = Buf::default();
    for i in -3..=3 {
        let r = terrain::hash(i, p.z as i32, p.x as i32);
        let t = p + side * w * (i as f32 * 0.286 + r * 0.067);
        let n = (h * (0.34 + 0.61 * r) / 0.219) as i32;
        let q = |j: f32| {
            t - Y * j * 0.222
                + side * (j * 0.53 + r * 7.).sin() * 0.186
                + d * (0.062 + 0.053 * (j * 0.423).cos())
        };
        for j in 0..n {
            let f = j as f32;
            let a = q(f);
            let b = q(f + 1.);
            g.tint = vec3(0.219, 0.412, 0.079);
            g.tube(&[a, b], 0.037, 0.023, 4);
            let s = if j % 2 == 0 { -1. } else { 1. };
            let k = terrain::hash(i, j, p.y as i32);
            let tip = a + side * s * (0.123 + 0.257 * k) - Y * (0.193 + 0.234 * r)
                + d * (0.072 + 0.099 * k);
            let rib = a.lerp(tip, 0.479) + d * 0.074;
            let v = (side * s * 0.117 + Y * 0.138) * (0.771 + k * 0.533);
            g.tint = vec3(0.163 + 0.243 * k, 0.316 + 0.433 * r, 0.061 + 0.183 * k);
            g.quad(
                [a, rib + v, tip, rib - v],
                d,
                [[0., 0.]; 4],
                [0.46, 0.891, 1., 0.665],
            );
        }
    }
    b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
}
