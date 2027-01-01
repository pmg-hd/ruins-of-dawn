//! The west teaches the coat of arms in a shaded cloister. The east
//! makes a different silhouette with open trusses and a falconer's loft.
use super::*;
use livery::*;
use towers::*;
pub(super) fn roof(b: &mut Builder, p: Vec3, d: Vec3, w: f32, length: f32, h: f32) {
    let side = Y.cross(d);
    let ridge = p + Y * h;
    let e = d * length;
    let mut g = Buf::default();
    for s in [-1., 1.] {
        let foot = p + side * s * w;
        let axis = (ridge - foot).normalize();
        let normal = (side * s * h + Y * w).normalize();
        let panel = |g: &mut Buf, a: Vec3, c: Vec3, n: Vec3| {
            let u = a.distance(c) * 0.56;
            g.quad(
                [a - e, a + e, c + e, c - e],
                n,
                [[0., 0.], [0., length], [u, length], [u, 0.]],
                [1.; 4],
            );
        };
        panel(&mut g, foot, ridge, normal);
        panel(&mut g, foot - Y * 0.358, ridge - Y * 0.358, -normal);
        panel(&mut g, foot - Y * 0.359, foot, side * s);
        girder(b, foot - e, foot + e, 0.253, 0.247, Mat::Wood, STORM);
        let n = (length * 2. / 4.33).ceil().max(2.) as i32;
        for j in 0..=n {
            let at = d * (j as f32 * length * 2. / n as f32 - length);
            girder(
                b,
                foot + at - Y * 0.217,
                ridge + at - axis * 0.311 - Y * 0.217,
                0.149,
                0.218,
                Mat::Wood,
                IVORY,
            );
            if j == 0 || j == n {
                girder(
                    b,
                    foot + at + axis * 0.139 - Y * 0.681,
                    p + at - Y * 0.691,
                    0.164,
                    0.169,
                    Mat::Wood,
                    IVORY,
                );
                girder(
                    b,
                    foot.lerp(ridge, 0.51) + at - Y * 0.344,
                    p + at - Y * 0.684 + side * s * 0.142,
                    0.13,
                    0.154,
                    Mat::Wood,
                    IVORY,
                );
            }
        }
    }
    cast(b, Mat::Tiles, p, &g);
    tube(
        b,
        ridge - e - d * 0.25,
        ridge + e + d * 0.25,
        0.232,
        Mat::Gold,
        IVORY,
    );
}
fn post(b: &mut Builder, p: Vec3, h: f32) {
    solid(
        b,
        Mat::StoneDeep,
        p + Y * 0.62,
        vec3(0.563, 0.714, 0.539),
        IVORY,
    );
    let top = p + Y * h;
    girder(b, p + Y * 0.97, top, 0.217, 0.244, Mat::Wood, IVORY);
    for y in [1.27, h - 1.27, h - 0.911] {
        solid(b, Mat::Trim, p + Y * y, vec3(0.284, 0.114, 0.293), BRASS);
    }
    for s in [-1., 1.] {
        girder(
            b,
            top - Y * 2.146,
            top + X * s * 1.869,
            0.127,
            0.145,
            Mat::Wood,
            IVORY,
        );
    }
}
fn abbey(b: &mut Builder) {
    let p = K;
    for k in [-1., 1.] {
        let q = p + X * 11.593 * k;
        bay(b, q, k * X, 14.9, 8.32, 11.792, 0.);
        let h = q + Z * 9.96;
        tower(b, h, 3.574, 16.947, k < 0., 0);
        ivy(
            b,
            q + Y * 11.84 + Z * 5.851 - X * k * 0.76,
            -k * X,
            1.63,
            6.71,
        );
        let g = q - Z * 10.163;
        if k > 0. {
            tower(b, g, 3.211, 13.762, false, 0);
        } else {
            let v = g + X * 1.93;
            masonry::plinth(b, v + vec3(1., 0., -5.62), 4.478, 1.661, Mat::PavingDeep);
            bay(b, g, -X, 6.23, 2.66, 10.578, 1.61);
            solid(
                b,
                Mat::Stone,
                v + Y * 8.814 + Z * 0.687,
                vec3(3.62, 0.482, 3.85),
                IVORY,
            );
            for j in 0..4 {
                let p = v + vec3(0., 4.271, -1.224);
                let mut g = Buf {
                    tint: IVORY,
                    ..Default::default()
                };
                let r = 0.713 + 0.336 * j as f32;
                ring(&mut g, p, Z, r, 0.021, 12);
                for u in 0..(if j == 3 { 10 } else { 0 }) {
                    let a = u as f32 * TAU / 10.;
                    g.tube(
                        &[p, p + vec3(r * a.sin(), r * a.cos(), 0.)],
                        0.018,
                        0.016,
                        5,
                    );
                }
                b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
            }
        }
        let p = p + X * 7.81 * k + Z * 5.711;
        bed(b, p, 1.75, 904 + k as i32);
        standard(
            b,
            h - X * k * 3.806 + Y * 10.81 + Z * 0.23,
            -k * X,
            1.62,
            7.766,
            0,
        );
        let a = K + vec3(6.547 * k, 0., -10.65);
        brazier(b, a, false);
    }
    bay(b, p - Z * 12.86, Z, 16.43, 8.136, 10.936, 0.);
    roof(b, p + vec3(0., 11.707, -10.76), X, 3.674, 10.73, 3.721);
    for k in [-1., 1.] {
        let base = p + vec3(k * 5.88, 11.493, -9.04);
        pennon(b, base, 6.503, PINE);
        let line = p + vec3(k * 6.16, 6.951, -12.);
        standard(b, line, Z, 1.18, 4.466, 0);
    }
    let fin = K + Z * 13.64;
    solid(
        b,
        Mat::Stone,
        fin + Y * 6.971,
        vec3(8.711, 7.143, 0.811),
        IVORY,
    );
    roof(b, fin + Y * 13.917 - Z * 1.262, X, 3.652, 9.371, 4.047);
    let mut g = Buf {
        tint: BRASS,
        ..Default::default()
    };
    heraldry::crest(&mut g, Vec3::ZERO, 0, 1.836);
    b.buf(Mat::Gold, fin)
        .append(&g, Mat4::from_translation(fin + Y * 10.512 - Z));
}
fn mews(b: &mut Builder) {
    let p = M;
    roof(b, p + Y * 10.092 + Z * 7., Z, 10.671, 8.663, 4.991);
    for s in [-1., 1.] {
        let q = p + X * s * 8.93;
        for z in [-0.673, 6.417, 13.406] {
            post(b, q + Z * z, 10.689);
        }
        girder(
            b,
            q + Y * 10.22 - Z * 0.712,
            q + Y * 10.22 + Z * 13.492,
            0.349,
            0.297,
            Mat::Wood,
            IVORY,
        );
        let a = q + Y * 9.418 - Z * 1.337;
        standard(b, a, -Z, 1.455, 6.714, 1);
        let cage = p + X * s * 9.236 - Z * 10.41;
        tower(b, cage, 3.738, 9.797, s > 0., 1);
        for j in [-1., 1.] {
            let a = cage + Z * 3.715 + X * j * 1.17;
            girder(
                b,
                a + Y * 2.13,
                a + Z * 1.924 + Y * 2.323,
                0.091,
                0.094,
                Mat::Wood,
                IVORY,
            );
            lantern(b, a + Z * 1.881 + Y * 2.37, true);
        }
        bed(b, q + Z * 8.26 + X * 2.986 * s, 1.996, 702 + s as i32);
        let arm = q + Z * 11.34;
        tube(
            b,
            arm - Y * 1.623,
            arm + Y * 12.351,
            0.383,
            Mat::Wood,
            IVORY,
        );
        let high = arm + Y * 10.74;
        tube(
            b,
            high + X * 0.283 * s,
            high + X * 4.829 * s,
            0.21,
            Mat::Wood,
            IVORY,
        );
        girder(
            b,
            high - Y * 3.6,
            high + X * 3.521 * s,
            0.128,
            0.117,
            Mat::Wood,
            IVORY,
        );
        let chain = high + X * 4.3 * s;
        tube(b, chain, chain - Y * 4.873, 0.047, Mat::Trim, BRASS);
        lantern(b, chain - Y * 5.983, false);
    }
    for s in [-1., 1.] {
        let q = M + X * 3.529 * s + Y * 10.416;
        tube(b, q - Y * 0.045, q + Y * 3.23, 0.061, Mat::Trim, IVORY);
        tube(b, q, q - Y * 4.62, 0.051, Mat::Wood, IVORY);
        lantern(b, q - Y * 6.15, true);
    }
}
fn curtain(b: &mut Builder) {
    for k in [-1., 1.] {
        let a = vec3(68. * k, 32.6, -40.);
        tower(
            b,
            a + vec3(5.773 * k, 0., -5.3),
            4.96,
            16.621,
            k > 0.,
            if k > 0. { 1 } else { 0 },
        );
        for s in [-1., 1.] {
            let d = Z * s;
            let p = a + d * 2.987;
            for j in 0..4 {
                // The cut and the wall walk occupy the middle two bays.
                if j == 1 || j == 2 {
                    continue;
                }
                // Leave the mouths of the two return stairs open.
                let trim = if s > 0. && k > 0. {
                    if j == 0 { 3.35 } else { 2.17 }
                } else {
                    0.
                };
                let a =
                    p - X * k * (11.14 + j as f32 * 12.41 - trim * if j == 0 { 0.5 } else { -0.5 });
                crenels(b, a, d, 11.397 - trim);
                if j % 2 == 0 {
                    lantern(b, a + d * 0.153 + Y * 1.02, s < 0.);
                }
                if s > 0. {
                    let q = a - Z * 0.027;
                    let heel = q.with_y(-15.394);
                    let h = (q.y - heel.y) * 0.5;
                    solid(
                        b,
                        Mat::StoneDeep,
                        q - Y * (h + 0.745),
                        vec3(1.498, h, 1.415),
                        IVORY,
                    );
                    for m in [-1., 1.] {
                        girder(
                            b,
                            q - Y * 7.156,
                            q + X * m * 4.736 - Y * 1.325,
                            0.381,
                            0.27,
                            Mat::Stone,
                            IVORY,
                        );
                    }
                    let top = q + d * 1.79 - Y * 3.477;
                    standard(b, top, d, 1.251, 9.92, if k < 0. { 0 } else { 1 });
                }
            }
        }
        for s in [-1., 1.] {
            let p = vec3(k * 10.326, 32.6, s * 2.979 - 40.);
            solid(
                b,
                Mat::Wood,
                p + Y * 0.573,
                vec3(3.788, 0.686, 0.153),
                IVORY,
            );
            rope(
                b,
                p - X * 3.69 + Y * 1.871,
                p + X * 3.69 + Y * 1.83,
                0.492,
                0.062,
            );
            for j in [-1., 1.] {
                let u = p + X * j * 3.71;
                tube(b, u - Y * 0.224, u + Y * 2.131, 0.137, Mat::Wood, IVORY);
                ball(b.buf(Mat::Gold, u), u + Y * 2.145, 0.169);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    abbey(b);
    mews(b);
    curtain(b);
}
// The garden beds are part of the ground. Sow them before laying the
// paving, which reserves its whole footprint against stray vegetation.
pub(super) fn gardens(b: &mut Builder) {
    for p in [K - X * 5.772 - Z * 6.364, M + X * 5.42 - Z * 5.866] {
        let bank = terrain::Island {
            discs: vec![(p + Y * 0.158, 3.762)],
            thickets: vec![(vec2(p.x, p.z), 1.923)],
            bumps: 0.047,
            depth: 0.822,
            grass: 0.661,
            seed: if p.x < 0. { 796. } else { 797. },
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bank, 0);
    }
}
