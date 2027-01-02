//! Raised culms are the counterweights of the two grapple walks.
//! A closed entrance covers the line of sight to the ring, even if
//! someone jumps from the top of the stair with the bridge down.
use super::*;
use weave::{brace, ring};

fn curtain(b: &mut Builder, at: Vec3, key: Flag) {
    let mut m = Model::new();
    let bars = buf(&mut m, Mat::Wood);
    for i in -9..=9 {
        let p = X * i as f32 * 0.446;
        bars.tint = vec3(0.53, 0.82, 0.41).lerp(vec3(0.92, 0.82, 0.42), terrain::hash(i, 8, 11));
        bars.tube(&[p - Y * 2.97, p + Y * 3.04], 0.237, 0.22, 9);
        for j in -1..=1 {
            let q = p + Y * (j as f32 * 1.97);
            bars.tube(&[q, q + Y * 0.12], 0.264, 0.265, 9);
        }
    }
    for sign in [-1., 1.] {
        let p = Y * 2.18 * sign;
        buf(&mut m, Mat::Gold).tube(&[p - X * 4.23, p + X * 4.23], 0.29, 0.29, 9);
        for level in 0..=2 {
            let q = Y * (-0.83 + level as f32 * 0.61) - Z * 0.27;
            buf(&mut m, Mat::Trim).tube(&[q + X * 1.72 * sign, q + Y * 0.84], 0.069, 0.091, 6);
        }
    }
    heights::moving(
        b,
        m,
        at + Y * 2.32,
        vec3(4.18, 2.89, 0.23),
        Quat::IDENTITY,
        Y * 6.14,
        key,
    );
    for k in [-1., 1.] {
        let side = X * k;
        let base = at + side * 4.41;
        let top = base + Y * 12.61;
        let knee = base - Y * 6.47;
        trunk(
            b,
            &[
                base.with_y(-16.) + side * 3.66,
                knee,
                base,
                top,
                top + side * 3.98 + Y * 4.21,
            ],
            0.82,
            0.48,
            BARK,
        );
        // Only for the eye: a solid strut would be a stair up the face.
        b.buf(Mat::Wood, knee).tube(&[knee, at + side * 1.74 - Y * 0.74 - Z * 3.2], 0.3, 0.2, 8);
        for h in [0., 3.13, 11.76] {
            ring(b, base + Y * h, Y, 0.63, 0.075, Mat::Gold);
        }
        let q = top + X * 0.12;
        fig::pendant(b, q - Z * 0.86, 2.24, 0.74);
        terrain::hanging_vines(
            b,
            base + Y * 10.54 - Z * 0.81,
            base - side * 1.27 + Y * 11.29 - Z * 0.8,
            -Z,
            1.79,
            388 + u32::from(k > 0.),
        );
        let upper = top + Y * 3.67 + side * 3.71;
        terrain::far_tree(
            b,
            upper - Y * 1.1,
            7.34,
            8.27,
            0.17,
            0.36,
            767 + u32::from(k > 0.),
        );
    }
    let p = at + Y * 12.;
    trunk(
        b,
        &[
            p - X * 5.78 + Y * 1.22,
            p - X * 3.1,
            p + X * 3.12,
            p + X * 5.71 + Y,
        ],
        0.49,
        0.42,
        BARK,
    );
}

pub(super) fn build(b: &mut Builder) {
    curtain(b, C + Z * 13.81 + Y * 3., Tension);
    curtain(b, N + Z * 16.73 + Y * 4., Perch);

    for (i, (at, d, len, width)) in [
        (J + Y * 3. + Z * 20., Z, 10., 5.31),
        (K + Z * 19.98, Z, 10.04, 5.52),
        (C + Z * 14. + Y * 3., Z, 9., 5.07),
        (D + Z * 18. + Y * 6.44, Z, 8.57, 5.02),
        (L + X * 22., X, 10., 4.87),
        (M - X * 21. + Y * 3., -X, 10., 5.4),
        (N + Z * 17.08 + Y * 4., Z, 8.85, 5.21),
        (O + X * 21. + Y * 2., X, 10., 4.51),
        (G - Z * 19. - X * 4. + Y * 2., -Z, 11.2, 4.26),
    ]
    .into_iter()
    .enumerate()
    {
        let side = Y.cross(d);
        let offset = width * 0.5 + 0.8;
        let center = at + d * len * 0.5;
        for s in [-1., 1.] {
            let out = side * s;
            if i == 4 || i == 5 {
                // The lower race must remain open below the raised walk.
                // Cross-bracing here would become a stair to the far bank.
                for p in [at - d * 2.18, at + d * (len + 2.08)] {
                    let peg = p + out * offset;
                    trunk(
                        b,
                        &[peg.with_y(-16.) + out * 7.14, peg - Y * 8.11, peg + Y * 1.2],
                        1.04,
                        0.39,
                        BARK,
                    );
                    tuft(b, peg + Y * 0.88, 1.47, 575 + i as i32);
                    // Only for the eye: a solid one is a stair up the lintel.
                    b.buf(Mat::Wood, peg).tube(&[peg - Y * 5.62, p + out * 1.37 - Y * 0.64], 0.44, 0.27, 9);
                }
                continue;
            }
            let low = center + out * (offset + 1.38) - Y * 14.67;
            let a = at + out * offset - d * 1.7 - Y * 1.6;
            let c = at + out * offset + d * (len + 1.64) - Y * 1.51;
            let bottom = low.with_y(-16.) + out * (0.8 + i as f32 % 2. * 1.68);
            trunk(b, &[bottom, low - Y * 2., low], 1.08, 0.67, BARK);
            brace(b, low, a, 0.71);
            b.buf(Mat::Wood, low).tube(&[low, c], 0.6, 0.38, 9);
            let shelf = at + out * (offset + 0.16) - d * 1.23;
            for end in [shelf, shelf + d * (len + 2.47)] {
                let pivot = end - d * 0.36;
                trunk(
                    b,
                    &[pivot - Y * 3.71, pivot, pivot + Y * 0.93],
                    0.49,
                    0.34,
                    BARK,
                );
                tuft(b, pivot + Y * 0.62, 1.53, 84 + i as i32);
            }
            // A pair of guides runs down to the retracted float.
            for u in [0.18, 0.82] {
                let p = at + out * (offset - 0.26) + d * len * u;
                let rail = p - Y * 10.34;
                trunk(b, &[low, rail, p + Y * 0.03], 0.37, 0.13, BARK);
            }
        }
    }
}
