//! The upper terrace is a musical instrument. Water enters through
//! cut reeds on the west, taps the three skins and collects in the
//! bronze resonance chambers opposite the stone stopper.
use super::*;
use weave::{balustrade, bed, brace, ring, roof};
const OCHRE: Vec3 = vec3(1., 0.56, 0.14);
const CORAL: Vec3 = vec3(1., 0.27, 0.36);

fn pipe(b: &mut Builder, foot: Vec3, h: f32, r: f32, seed: i32) {
    let mut bamboo = Buf {
        tint: vec3(0.49, 0.86, 0.26).lerp(vec3(0.88, 0.97, 0.27), terrain::hash(11, seed, 8)),
        ..Default::default()
    };
    bamboo.lathe(
        Frame3::at(foot),
        &[
            (r * 1.21, -3.42),
            (r * 1.17, 0.38),
            (r, 1.42),
            (r * 0.98, h - 0.34),
            (r * 1.04, h - 0.07),
            (r * 0.81, h),
            (r * 0.79, h - 1.38),
            (0., h - 1.64),
        ],
        11,
        true,
    );
    for i in 0..=(h / 1.94) as i32 {
        let collar = foot + Y * (h - 0.3 - i as f32 * 1.94);
        bamboo.lathe(
            Frame3::at(collar),
            &[
                (r * 0.97, -0.21),
                (r * 1.11, -0.13),
                (r * 1.14, 0.031),
                (r * 0.94, 0.14),
            ],
            11,
            false,
        );
    }
    b.mesh_hull(&bamboo, Surface::Wood);
    b.buf(Mat::Wood, foot).append(&bamboo, Mat4::IDENTITY);
    for y in [1.28, h - 0.17] {
        let mut lip = Buf::default();
        lip.lathe(
            Frame3::at(foot + Y * y),
            &[
                (r * 0.97, -0.036),
                (r * 1.12, -0.04),
                (r * 1.15, 0.087),
                (r * 0.95, 0.132),
            ],
            12,
            false,
        );
        b.buf(Mat::Gold, foot).append(&lip, Mat4::IDENTITY);
    }
}

pub(super) fn build(b: &mut Builder) {
    let roofline = O + Z * 3. + Y * 15.41;
    roof(b, roofline, X, 12.04, 9.14, vec3(0.22, 0.53, 0.43));
    for (i, k) in [-1., 1.].into_iter().enumerate() {
        let side = X * k;
        let heel = O + side * 8.61;
        let bottom = heel.with_y(-17.) + side * 9.11;
        let joint = heel - Y * 9.3;
        let bough = heel + Z * 6.37 + Y * 12.42;
        let head = roofline + side * 6.98;
        trunk(
            b,
            &[
                bottom,
                joint - side * 3.1 + Z * 4.,
                joint,
                heel + Z * 6.39,
                bough,
                head,
            ],
            1.81,
            0.78,
            BARK,
        );
        brace(b, joint, heel - Z * 9.27 - Y * 0.63, 1.32);
        brace(b, heel + Z * 6.37 + Y * 8.42, roofline - Y * 0.61, 0.71);
        let post = heel - Z * 5.78;
        trunk(
            b,
            &[post - Y * 4.39, post, post + Y * 9.9, head],
            0.92,
            0.56,
            BARK,
        );
        let arch = O + side * 6.41 + Y * 8.83;
        trunk(
            b,
            &[post + Y * 5., arch - Z * 5., arch, arch + Z * 7., head],
            0.59,
            0.31,
            BARK,
        );
        terrain::hanging_vines(b, arch - Z * 4., arch + Z * 6., -side, 2.82, 841 + i as u32);
        for j in 0..5 {
            let a = O + side * (5.8 + j as f32 * 0.87) + Z * (8.7 - (j as f32 * 0.65).sin() * 0.86);
            pipe(b, a, 10.7 - j as f32 * 1.01 + k * 0.87, 0.41, 321 + j);
        }
        for j in 0..4 {
            let q = post + side * 1.22 - Z * (j as f32 * 0.88);
            pipe(b, q, 4.51 + 0.74 * j as f32, 0.39, 49 + j);
        }
        bed(b, O + side * 6.39 - Z * 7.37, 1.23, OCHRE, 106 + i as i32);
        balustrade(
            b,
            O + side * 3.01 - Z * 9.97,
            O + side * 9.78 - Z * 9.97,
            251 + i as i32,
        );
        // The packing sling returns to the east lip. Give the ladder
        // a full landing and keep the rail on the blind side of the fig.
        let rail = heel + side * 1.25 + Z * if k > 0. { 0.067 } else { -3.72 };
        balustrade(b, rail - Z * 0.82, rail + Z * 0.82, 254 + i as i32);
        for j in 0..2 {
            fig::pendant(b, arch + Z * j as f32 * 4., 2.36 + j as f32 * 1.45, 0.56);
        }
        let stream = O + side * 5.14 + Y * 10.48 + Z * 9.31;
        b.buf(Mat::Gold, stream).tube(
            &[bough, stream + Y * 0.91, stream, stream + Z],
            0.32,
            0.39,
            9,
        );
        terrain::waterfall(b, stream + Z * 0.81, Z, 0.82, 61.19, 2.13);
        let p = G + X * 10.25 + Z * k * 6.04;
        let anchor = p - Y * 6.9;
        let top = p + Y * (11.42 + 1.4 * k);
        trunk(
            b,
            &[
                p.with_y(-16.) + side * 5.41,
                anchor,
                p,
                top,
                top + Z * 5.7 * k + X * 4.38,
            ],
            1.41,
            0.78,
            BARK,
        );
        terrain::far_tree(
            b,
            top + Z * 4.87 * k + X * 4.2,
            9.05,
            8.55,
            0.38,
            0.36,
            653 + i as u32,
        );
        let shoulder = G - X * 8.88 + Z * k * 7.71;
        trunk(
            b,
            &[
                shoulder.with_y(-17.) - X * 7.,
                shoulder - Y * 13.,
                shoulder,
                shoulder + Y * 9.79 - X * 1.87,
            ],
            1.38,
            0.71,
            BARK,
        );
        // Steep fork under each bank of pipes. A crossing brace here
        // made a walkable ramp that pinched against the underside.
        trunk(
            b,
            &[
                shoulder - Y * 11.31,
                G - X * 2.938 + Z * k * 3.872 - Y * 0.66,
            ],
            1.07,
            0.642,
            BARK,
        );
        brace(b, anchor, G - X * 1.77 + Z * k * 8.36 - Y * 0.79, 0.91);
        bed(b, shoulder + X * 1.76, 1.24, CORAL, 315 + i as i32);
        for j in 0..3 {
            let stem = G + X * (8. + 0.13 * j as f32) + Z * k * (4.86 + 1.52 * j as f32);
            pipe(b, stem, 4.96 + 0.84 * j as f32 + 0.53 * k, 0.66, 918 + j);
        }
        let angle = G + Y * 7.64 - X * 10.41 + Z * 7.61 * k;
        trunk(
            b,
            &[angle, angle + X * 9.8 + Y * 4.68, top],
            0.76,
            0.51,
            BARK,
        );
        terrain::hanging_vines(
            b,
            angle + X * 1.32 + Y * 0.68,
            angle + X * 8.41 + Y * 3.88,
            Z * k,
            3.67,
            455 + i as u32,
        );
        fig::pendant(b, angle + X * 8.49 + Y * 3.96, 3.12, 0.97);
    }
    for i in -2..=2 {
        let at = G + X * 9.32 + Z * i as f32 * 1.59;
        let h = 10.24 - 1.28 * (i as f32).abs();
        pipe(b, at, h, 0.72, 581 + i);
        let mouth = at + Y * (h - 1.42);
        let f = Frame3 {
            at: mouth - X * 0.47,
            rot: Quat::from_rotation_arc(Y, -X),
        };
        b.buf(Mat::Gold, at).lathe(
            f,
            &[
                (0.32, -0.21),
                (0.27, 0.36),
                (0.58, 1.04),
                (0.46, 1.13),
                (0.16, 0.42),
                (0., 0.38),
            ],
            14,
            true,
        );
        ring(b, mouth - X * 1.51, X, 0.54, 0.067, Mat::Trim);
    }
    // Sump in the floor. A bronze runner leads the eye to the
    // opposite shore without blocking the line along the push rail.
    let start = G + X * 4. - Z * 4.24;
    ring(b, start + Y * 0.037, Y, 1.47, 0.058, Mat::Gold);
    for k in [-1., 1.] {
        let p = G + Z * 7.68;
        let line = [
            start + X * 1.3 * k,
            G + X * (1.14 * k) - Z * 1.72,
            G + Z * 3.49 + X * 1.93 * k,
            p + X * 0.83 * k,
        ];
        b.buf(Mat::Gold, start).tube(&line, 0.049, 0.089, 7);
    }
    balustrade(b, G + X * 11.53 - Z * 9.72, G + X * 11.53 + Z * 9.72, 117);
    balustrade(b, G + X * 0.24 - Z * 9.65, G + X * 10.63 - Z * 9.65, 179);
    b.level.lamps.push(PointLight {
        pos: O + Z * 4.32 + Y * 4.75,
        color: vec3(0.94, 0.61, 0.37),
        radius: 11.41,
    });
}
