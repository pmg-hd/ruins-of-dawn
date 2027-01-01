//! The divider is in a cool chamber under a greenhouse. The sloping
//! ribs run into an open spiral, leaving a gap to look back at both
//! branches and a second opening directly over the flower at the top.
use super::*;
use weave::{balustrade, bed, brace, ring};
const IRIS: Vec3 = vec3(0.81, 0.34, 0.97);
const LEMON: Vec3 = vec3(1., 0.78, 0.19);
const BLUSH: Vec3 = vec3(1., 0.26, 0.45);

fn sail(b: &mut Builder, at: Vec3, a: f32, span: f32, scale: f32, k: i32) {
    let path = |u: f32, v: f32| {
        let theta = a + span * (u - 0.5) + v * v * 0.58;
        let d = vec3(theta.cos(), 0., theta.sin());
        let bulge = (PI * u).sin();
        let h = 4.97 + 9.3 * v + 1.11 * bulge + v * 1.01 * (a * 4.).sin();
        let r = 10.7 - 6.69 * terrain::smooth(0.06, 1.16, v) + bulge * (v * PI).sin() * 0.83;
        at + scale * (d * r + Y * h)
    };
    let frond = b.buf(Mat::Cloth, at);
    frond.tint = vec3(0.28, 0.71, 0.51).lerp(vec3(0.67, 0.84, 0.19), terrain::hash(k, 83, 36));
    let first = frond.verts.len();
    frond.surface(12, 14, path);
    for (i, v) in frond.verts[first..].iter_mut().enumerate() {
        let fold = if (i % 13) % 3 == 0 { 1.16 } else { 0.84 };
        for c in &mut v.color[..3] {
            *c = (*c as f32 * fold * (0.67 + 0.33 * (i / 13) as f32 / 14.)) as u8;
        }
    }
    frond.tint = Vec3::ONE;
    for i in 0..=4 {
        let rib: Vec<_> = (0..=14)
            .map(|j| path(i as f32 / 4., j as f32 / 14.))
            .collect();
        let mat = if i == 0 || i == 4 {
            Mat::Gold
        } else {
            Mat::Wood
        };
        b.buf(mat, at)
            .tube(&rib, if i == 2 { 0.17 } else { 0.079 }, 0.063, 6);
    }
    let top: Vec<_> = (0..=12).map(|j| path(j as f32 / 12., 1.)).collect();
    b.buf(Mat::Trim, at).tube(&top, 0.108, 0.09, 7);
    let edge: Vec<_> = (0..=12).map(|j| path(j as f32 / 12., 0.)).collect();
    b.buf(Mat::Wood, at).tube(&edge, 0.14, 0.21, 7);
}

fn growhouse(b: &mut Builder) {
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let side = X * s;
        for sign in [-1., 1.] {
            let d = Z * sign;
            let p = E + side * 7.72 + d * 6.36;
            let shoulder = p + Y * 5.39;
            let rim = F + side * 8.37 + d * 5.76;
            let bow = F + side * 9.26 + d * 5.18 + Y * 6.61;
            trunk(
                b,
                &[
                    p - Y * 4.87,
                    p + Y * 1.24,
                    shoulder - side * 0.38,
                    rim,
                    bow,
                    rim + Y * 9.24 - side * 2.1,
                ],
                0.83,
                0.47,
                BARK,
            );
            brace(
                b,
                shoulder - Y * 0.8,
                F + d * 5.6 + side * 1.26 - Y * 0.85,
                0.62,
            );
            brace(b, shoulder - Y * 1.37, F + side * 8.06 - Y * 0.94, 0.49);
            for h in [0.48, 1.14, 4.44, 5.06] {
                ring(b, p + Y * h - side * 0.07 * h, Y, 0.78, 0.069, Mat::Gold);
            }
            fig::pendant(b, shoulder - side * 0.61, 1.53, 0.76);
            let seat = F + side * 6.4 + d * 6.17;
            bed(b, seat, 1.32, IRIS, 21 + i as i32 * 19 + (sign + 1.) as i32);
            let circle = F + d * 6.37;
            let rim = seat - side * 0.32;
            balustrade(
                b,
                circle + d * 1.9 + side * 3.48,
                rim + d * 1.9,
                130 + i as i32,
            );
            let branch = F + d * 8.56 + side * 1.72 + Y * 9.76;
            trunk(
                b,
                &[bow, branch, branch - side * 3.42 - Y * 1.34],
                0.52,
                0.26,
                BARK,
            );
        }
        let edge = E + side * 9.7 + Z * 9.43;
        terrain::hanging_vines(
            b,
            edge + Y * 7.46,
            edge - side * 3.54 + Y * 7.49,
            -Z,
            2.66,
            331 + i as u32,
        );
        let p = F + side * 8.47;
        let hoop: Vec<_> = (0..=15)
            .map(|j| {
                let t = j as f32 / 15.;
                p + Z * (t - 0.5) * 11.7
                    + Y * (2.51 + 4.82 * (PI * t).sin())
                    + side * 2.08 * (PI * t).sin()
            })
            .collect();
        trunk(b, &hoop, 0.34, 0.32, BARK);
        terrain::hanging_vines(
            b,
            p + Y * 6.3 - Z * 3.41,
            p + Y * 6.28 + Z * 3.49,
            -side,
            2.62,
            621 + i as u32,
        );
        b.level.lamps.push(PointLight {
            pos: E + side * 5.83 + Y * 4.51 - Z * 2.17,
            color: vec3(0.92, 0.58, 0.39),
            radius: 7.33,
        });
    }
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        sail(b, F, a, 0.604, 1., i);
    }
    let roof = F + Y * 14.51;
    ring(b, roof, Y, 4.26, 0.19, Mat::Wood);
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        let pos = roof + 4.21 * vec3(a.cos(), 0., a.sin());
        fig::pendant(b, pos, 3.21 + 2.29 * (a * 3.).sin(), 0.57);
    }
    balustrade(b, F + X * 9.62 - Z * 5.11, F + X * 9.62 + Z * 5.28, 93);
    bed(b, F + X * 6.71, 1.62, LEMON, 116);
    let secret = forest::VIOLET_SUN;
    trunk(
        b,
        &[
            secret.with_y(-18.) - X * 3.5,
            secret - Y * 3.41,
            secret - X * 2.3 + Y * 1.9,
            secret + Y * 7.4,
        ],
        1.98,
        0.66,
        BARK,
    );
    tuft(b, secret - X * 1.42, 2.52, 137);
    orchid(b, secret + Z * 1.31, 2.23, IRIS, 521);
    fig::pendant(b, secret + Y * 7.4, 2.51, 0.74);
    b.level.lamps.push(PointLight {
        pos: secret + Y * 2.86,
        color: vec3(0.57, 0.27, 1.12),
        radius: 6.58,
    });
    // Marble troughs at the two sides of the gear. Water feeds the
    // outer spirals. The channel below the centre stays in plain view.
    for sign in [-1., 1.] {
        let d = X * sign;
        let wall = E + Z * 9.74;
        let sill = wall + d * 6.22;
        trunk(
            b,
            &[sill - Y * 2., sill + Y * 4.36, wall + Y * 7.14 + d * 7.21],
            0.56,
            0.38,
            BARK,
        );
        tuft(b, sill + Y * 6.73, 1.78, 322 + (sign + 1.) as i32);
        let spout = E + Z * 8.11 + d * 3.28 + Y * 6.46;
        ring(b, spout - Z * 0.33, Z, 0.38, 0.079, Mat::Gold);
    }
}

// Climbers form a lattice at the parapet of the flower shrine. The
// diamond openings look straight down into the kingfisher basin.
fn trellis(b: &mut Builder) {
    let corner = H + X * 10.19 - Z * 10.578;
    let back = corner + Z * 21.135;
    for (start, end, cells) in [
        (corner - X * 12.57, corner, 5),
        (corner, back, 8),
        (back, back - X * 8.44, 3),
    ] {
        let span = end - start;
        let foot = start + span * 0.5;
        let h = 3.69;
        let upright = Y * h;
        b.hull_at(
            Frame3::at(foot + upright * 0.5),
            span.abs() * 0.5 + vec3(0.122, h * 0.5, 0.122),
            Surface::Wood,
        );
        for y in [0.193, h - 0.136] {
            let p = start + Y * y;
            b.buf(Mat::Wood, p).tube(&[p, p + span], 0.133, 0.139, 9);
        }
        let step = span / cells as f32;
        for i in 0..cells {
            let a = start + step * i as f32;
            let c = a + step;
            let mid = a + (step + upright) * 0.5;
            b.buf(Mat::Wood, a)
                .tube(&[a - Y * 0.172, a + upright + Y * 0.157], 0.158, 0.118, 8);
            let g = b.buf(Mat::Trim, mid);
            g.tint = vec3(0.27, 0.59, 0.42);
            for s in [-1., 1.] {
                let center = mid + upright * s * 0.464;
                g.tube(
                    &[a + upright * 0.5, center, c + upright * 0.5],
                    0.065,
                    0.082,
                    7,
                );
            }
            g.tint = Vec3::ONE;
            let knot = a + upright * 0.5;
            b.buf(Mat::Gold, knot)
                .tube(&[knot - Y * 0.176, knot + Y * 0.156], 0.173, 0.193, 8);
            if i % 3 == 0 {
                let crown = a + upright;
                tuft(b, crown, 1.87, 3010 + i);
                orchid(b, crown + Y * 0.361, 1.32, BLUSH, 3129 + i);
                terrain::hanging_vines(
                    b,
                    crown,
                    crown + step * 0.897,
                    step.normalize().cross(Y),
                    1.204,
                    2328 + i as u32,
                );
            }
        }
    }
}

fn shrine(b: &mut Builder) {
    trellis(b);
    for s in [-1., 1.] {
        let side = X * s;
        let rear = M + side * 7.9 - Z * 7.89;
        let fore = M + side * 7.62 + Z * 7.94;
        let a = H + side * 8.43 - Z * 7.69;
        let c = H + side * 8.03 + Z * 8.11;
        let crown = a + Y * 7.14 + side * 1.23;
        trunk(
            b,
            &[
                rear.with_y(-16.),
                rear,
                rear + Y * 10. - Z * 2.3,
                a - Y * 7.34 + side * 0.43,
                a,
                crown,
                crown + Y * 2. + Z * 11.13,
            ],
            1.45,
            0.61,
            BARK,
        );
        trunk(
            b,
            &[
                fore.with_y(-15.),
                fore,
                fore + side * 1.62 + Y * 7.8,
                c - Y * 6.37 - side * 1.99,
                c,
                c + Y * 3.47 + side * 1.11,
                crown + Y * 2. + Z * 11.13,
            ],
            1.34,
            0.48,
            BARK,
        );
        for foot in [rear, fore] {
            brace(b, foot + Y * 12.63, H + (foot - M) * 0.32 - Y * 1.23, 1.12);
        }
        bed(
            b,
            H + side * 6.84 - Z * 2.18,
            1.37,
            BLUSH,
            352 + (s + 1.) as i32,
        );
        bed(
            b,
            H + side * 7.85 + Z * 1.51,
            0.95,
            LEMON,
            868 + (s + 1.) as i32,
        );
        let well = H - X * 1.94 - Z * 4.86;
        let arch = well + side * 2.51 - Z * 1.93;
        let head = well + Y * 5.91 - Z * 1.81;
        trunk(
            b,
            &[
                arch - Y * 4.3,
                arch,
                arch + Y * 2.4 + side * 0.72,
                head + side * 1.68,
                head,
            ],
            0.44,
            0.29,
            BARK,
        );
        let light = arch + Y * 5.391;
        fig::pendant(b, light, 1.26, 0.57);
        balustrade(
            b,
            a + side * 0.82 + Z * 0.61,
            a + side * 0.82 + Z * 6.19,
            162,
        );
        for i in 0..6 {
            if i < 5 && s > 0. {
                continue;
            }
            let q =
                H + side * (4.12 + terrain::hash(1, 6, i) * 0.84) - Z * (7.51 - i as f32 * 1.01);
            tuft(
                b,
                q - Y * 0.04,
                1.36 + 0.57 * terrain::hash(5, i, 29),
                232 + i,
            );
            if i % 2 == 0 {
                orchid(b, q, 1.24, BLUSH, 830 + i);
            }
        }
        terrain::hanging_vines(
            b,
            a - Z * 2.18 - Y * 0.22,
            a - Z * 2.18 - Y * 0.43 - side * 7.3,
            -Z,
            7.19,
            517 + (s + 1.) as u32,
        );
    }
    // A sunburst of inlaid timber leads to the bronze cradle.
    let seat = H - Z * 4.86;
    for i in 0..14 {
        let a = TAU * i as f32 / 14.;
        let d = vec3(a.cos(), 0., a.sin());
        let tip = seat + d * (2.92 + 0.46 * (i % 2) as f32);
        b.buf(Mat::Gold, seat)
            .tube(&[seat + d * 1.38, tip], 0.038, 0.081, 6);
    }
    for (p, r) in [(seat, 1.4), (seat, 2.73), (FLOWER, 2.48)] {
        ring(b, p + Y * 0.026, Y, r, 0.067, Mat::Gold);
    }
    let plume = H - X * 1.94 - Z * 6.72 + Y * 6.14;
    ring(b, plume - Y * 1.33, Z, 1.22, 0.129, Mat::Trim);
    tuft(b, plume, 2.57, 744);
    orchid(b, plume, 2.03, LEMON, 820);
    b.level.lamps.push(PointLight {
        pos: H + Y * 4.27 - Z * 4.61,
        color: vec3(1.21, 0.78, 0.34),
        radius: 8.71,
    });
}

pub(super) fn build(b: &mut Builder) {
    growhouse(b);
    shrine(b);
}
