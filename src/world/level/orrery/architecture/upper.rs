//! The high galleries have their own silhouettes against the cloud layer.
use super::*;

// Organ pipes, interlocking lights and a returning copper pipe. The inlay
// on the approach is the score. A hollow bezel is as important as a star.
pub(in crate::world::level::orrery) fn lantern_walk(b: &mut Builder, score: u8) {
    let apse = N + Z * 9.;
    let pavement = N - Z * 2.95;
    b.show_at(
        Mat::Tiles,
        Frame3::at(pavement - Y * 0.041),
        vec3(6.64, 0.077, 1.27),
        vec3(0.46, 0.72, 0.86),
    );
    for s in [-1., 1.] {
        let p = pavement + Z * 1.16 * s + Y * 0.065;
        b.buf(Mat::Gold, p)
            .tube(&[p - X * 6.73, p + X * 6.73], 0.054, 0.054, 8);
        let foot = N + X * s * 8.21 + Z * 2.46;
        let side = X * s;
        // Flared timber wing brackets support a wind scoop over the pipes.
        b.solid_at(
            Mat::Wood,
            Frame3::at(foot + Y * 4.26),
            vec3(0.34, 4.56, 0.42),
        );
        b.buf(Mat::Gold, foot).lathe(
            Frame3::at(foot),
            &[(0.68, -0.16), (0.62, 0.53), (0.45, 0.76), (0.49, 1.56)],
            10,
            false,
        );
        b.buf(Mat::Wood, foot).tube(
            &[
                foot + Y * 8.1 - Z * 1.9,
                apse + side * 8.26 + Y * 8.1 + Z * 2.71,
            ],
            0.38,
            0.29,
            8,
        );
        b.buf(Mat::Wood, foot)
            .tube(&[foot + Y * 5.31, foot + Y * 8.1 + Z * 3.03], 0.19, 0.29, 8);
        lantern(b, foot - Z * 1.69 + Y * 8.14, 3.32, false);
        b.banner(foot + Y * 7.61 - side * 0.15 - Z * 0.54, -Z, 1.62, 4.58);
        for k in 0..5 {
            let q = apse + side * (8.03 - 1.85 * k as f32) + Z * 1.45;
            let h = 8.73 + 1.42 * k as f32;
            b.buf(Mat::PavingDeep, q).lathe(
                Frame3::at(q),
                &[
                    (1., -3.),
                    (0.88, h - 2.),
                    (1.03, h - 1.89),
                    (0.94, h - 1.32),
                    (0.75, h - 1.19),
                    (0.75, h),
                    (0., h + 2.6),
                ],
                10,
                false,
            );
            b.buf(Mat::Gold, q).lathe(
                Frame3::at(q),
                &[
                    (0.95, h - 1.5),
                    (0.98, h - 1.36),
                    (0.83, h - 1.2),
                    (0.84, h - 0.11),
                    (1., h + 0.03),
                    (0.77, h + 0.2),
                ],
                10,
                false,
            );
            let pane = q - Z * 0.7;
            let light = if k % 2 == 0 { Mat::Glow } else { Mat::Ember };
            b.buf(light, q)
                .tube(&[pane + Y * 6.8, pane + Y * (h - 1.56)], 0.37, 0.29, 9);
        }
    }
    for idx in 0..5 {
        let u = idx as f32 - 2.;
        let q = apse + Y * 3.35 + X * (u * 3.);
        for sign in [-1., 1.] {
            let edge = q + X * sign * 1.26;
            b.buf(Mat::Gold, q).tube(
                &[
                    edge - Y * 2.45,
                    edge + Y * 1.46,
                    edge + Y * 2.32 - X * sign * 0.37,
                    q + Y * 2.85,
                ],
                0.112,
                0.112,
                9,
            );
            b.buf(Mat::Gold, q).tube(
                &[
                    q + X * sign * 0.11 + Y * 0.85,
                    q + X * sign * 0.42 + Y * 1.75,
                    q + Y * 2.64,
                ],
                0.057,
                0.069,
                7,
            );
        }
        let tile = pavement + X * (u * 2.59) + Y * 0.097;
        ring(b, tile, X, Z, 0.78, 0.075, Mat::Marble);
        ring(b, tile, X, Z, 0.64, 0.039, Mat::Gold);
        if score & (1 << idx) != 0 {
            for i in 0..8 {
                let a = i as f32 * PI * 0.25;
                let d = X * a.sin() + Z * a.cos();
                let len = if i % 2 == 0 { 0.66 } else { 0.42 };
                b.buf(Mat::Trim, tile)
                    .tube(&[tile, tile + len * d], 0.24, 0.012, 8);
            }
        }
    }
    let a = apse + Y * 3.35 - Z * 0.33;
    b.buf(Mat::Trim, a).tube(
        &[
            a - X * 6.84,
            a - X * 7.44,
            a - X * 7.44 + Y * 1.45,
            a - X * 6.16 + Y * 3.64,
            a + X * 6.16 + Y * 3.64,
            a + X * 7.44 + Y * 1.45,
            a + X * 7.44,
            a + X * 6.84,
        ],
        0.117,
        0.117,
        9,
    );
    let p = apse + Y * 3.35 - Z * 0.24;
    for idx in 0..4 {
        let q = p + X * (idx as f32 * 3. - 4.5);
        b.buf(Mat::Trim, q)
            .tube(&[q - X * 0.54, q + X * 0.54], 0.089, 0.089, 8);
    }
}

/// A fluted bed and the five detents lie flush with each mirror's pivot.
/// The brazier feeds a separate recessed joint up to its source lens.
pub(in crate::world::level::orrery) fn mirror_bench(
    b: &mut Builder,
    mirror: Vec3,
    source: Vec3,
    i: usize,
) {
    let q = mirror - Y * 3.15;
    let d = (source - mirror).normalize();
    let side = Y.cross(d);
    for sign in [-1., 1.] {
        let start = q + sign * side * 0.22 + Y * 0.058;
        b.buf(Mat::Gold, q)
            .tube(&[start + d * 2.58, start + d * 8.74], 0.068, 0.068, 7);
    }
    for j in 0..8 {
        let t = j as f32;
        let a = q + Y * 0.037 + d * (3.31 + 0.73 * t);
        b.show_at(
            Mat::Tiles,
            Frame3::yaw(a, dir_yaw(d)),
            vec3(0.197, 0.029, 0.344),
            vec3(0.63, 0.89, 0.93),
        );
    }
    // The floor follows the limited arc of the mirror. The socket's
    // *shape*, visible on the brass catch, tells which end to light.
    let base = Frame3 {
        at: q + Y * 0.023,
        rot: Quat::from_rotation_x(PI / 2.),
    };
    b.buf(Mat::Tiles, q)
        .arch(base, 3.03, 1.39, 0.061, PI - 0.38, TAU + 0.38);
    for radius in [1.56, 2.87] {
        let arc: Vec<_> = (0..=38)
            .map(|i| {
                let t = -0.33 + (PI + 0.66) * i as f32 / 38.;
                q + radius * (X * t.cos() - Z * t.sin()) + Y * 0.101
            })
            .collect();
        b.buf(Mat::Gold, q).tube(&arc, 0.051, 0.04, 7);
    }
    for k in -2..=2 {
        let a = k as f32 * 0.39;
        let u = X * a.sin() - Z * a.cos();
        let mut gem = Buf::default();
        gem.tint = if k == 0 {
            vec3(1., 0.89, 0.53)
        } else {
            vec3(0.51, 0.84, 0.87)
        };
        gem.bevel_box(
            Frame3::yaw(q + Y * 0.114 + u * 2.25, -a + PI / 4.),
            vec3(0.22, 0.052, 0.22),
            0.031,
        );
        b.buf(Mat::Marble, q).append(&gem, Mat4::IDENTITY);
    }
    let at = if i == 0 { E } else { UPPER };
    for sign in [-1., 1.] {
        // The western booth's wind baffles and the larger court's
        // broken apse clear both the camera and the northern egress.
        let flank = if i == 0 {
            at + X * sign * 7.02 + Z * 9.43
        } else {
            at + X * sign * 5.84 + Z * 8.41
        };
        let face = Frame3::yaw(flank, sign * 0.31);
        let mut fin = Buf::default();
        fin.lathe(
            face,
            &[
                (1.08, -7.3),
                (1.17, -0.21),
                (1.05, 0.55),
                (0.78, 0.87),
                (0.64, 4.31),
                (0.92, 4.86),
                (0.81, 5.26),
                (0., 5.36),
            ],
            8,
            false,
        );
        b.mesh_hull(&fin, Surface::Stone);
        b.buf(Mat::PavingDeep, flank).append(&fin, Mat4::IDENTITY);
        let hook = flank + Y * 5.4;
        b.buf(Mat::Gold, flank).lathe(
            Frame3::at(hook),
            &[
                (0.91, -0.23),
                (0.94, 0.066),
                (0.42, 0.54),
                (0.18, 1.11),
                (0., 1.55),
            ],
            8,
            false,
        );
        let tip = hook - X * 1.61 * sign;
        b.buf(Mat::Gold, hook).tube(&[hook, tip], 0.141, 0.078, 8);
        lantern(b, tip, 2.04, i == 1);
        b.banner(hook - Y * 0.42 - Z * 0.917, -Z, 0.95, 2.8);
        let foot = flank - X * sign * 0.64;
        b.buf(Mat::Wood, flank)
            .tube(&[foot - Y * 0.34, q - Y * 0.31], 0.24, 0.31, 9);
    }
}
