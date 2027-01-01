//! Striking the hour transfers the weight between the two clock trains.
//! The open loft and the crenellated walk face the cut in the curtain.
use super::*;
use livery::*;
use towers::*;

fn works(b: &mut Builder) {
    let p = N + Z * 12.87;
    // A tapered housing continues up past the dial into the open gallery.
    let plinth = p + Z * 3.462;
    solid(
        b,
        Mat::Stone,
        plinth.with_y(18.7),
        vec3(6.927, 27.884, 4.136),
        IVORY,
    );
    for s in [-1., 1.] {
        let foot = N + vec3(s * 5.968, 0., 9.777);
        let q = foot + Y * 14.617;
        tube(b, foot - Y * 0.681, q, 0.079, Mat::Wood, BRASS);
        ring(b.buf(Mat::Gold, q), q, Z, 0.693, 0.127, 17);
        tube(b, q - Z * 0.239, q + Z * 3.49, 0.174, Mat::Trim, STORM);
        let wheel = foot + Y * 0.769;
        tube(
            b,
            wheel - Z * 0.073,
            wheel + Z * 0.106,
            0.501,
            Mat::Wood,
            STORM,
        );
        ring(b.buf(Mat::Trim, wheel), wheel, Z, 0.476, 0.111, 18);
        tube(
            b,
            wheel - Z * 0.176,
            wheel + Z * 2.81,
            0.146,
            Mat::Gold,
            IVORY,
        );
        let edge = foot + X * s * 0.852 + Z * 0.671;
        tube(
            b,
            edge - Y * 0.33,
            edge + Y * 15.94,
            0.507,
            Mat::StoneDeep,
            IVORY,
        );
        for j in 0..7 {
            let q = edge + Y * (4.139 + j as f32 * 1.173);
            tube(b, q, q + Y * 0.102, 0.623, Mat::Gold, IVORY);
        }
        // Extend the bell axle into its two supports.
        let bearing = foot + Y * 4.433 - X * s * 0.836 - Z * 0.407;
        tube(
            b,
            bearing - X * s * 0.291,
            bearing + X * s * 0.171,
            0.384,
            Mat::Trim,
            BRASS,
        );
        let base = plinth + X * 6.066 * s + Y * 15.182;
        bay(b, base, s * X, 8.43, 4.78, 8.823, 1.071);
        let a = N + vec3(s * 11.446, 0., 12.297);
        tower(b, a, 4.013, if s > 0. { 17.796 } else { 13.23 }, s > 0., 1);
        standard(b, a - Z * 4.291 + Y * 10.076, -Z, 1.533, 6.944, 1);
        let foot = N + vec3(s * 10.228, 0., -1.976);
        bed(b, foot, 1.684, 387 + s as i32);
        let staff = foot + Z * 1.872 + X * s * 1.197;
        tube(
            b,
            staff - Y * 0.131,
            staff + Y * 2.741,
            0.183,
            Mat::Wood,
            STORM,
        );
        pennon(b, staff + Y * 2.424, 5.507, WINE);
    }
    let gallery = plinth + Y * 14.967;
    solid(b, Mat::StoneDeep, gallery, vec3(7.961, 0.539, 5.298), STORM);
    for s in [-1., 1.] {
        let q = gallery + Z * s * 4.838;
        bay(b, q, s * Z, 12.693, 8.938, 9.929, 0.761);
        for j in [-1., 1.] {
            let foot = q + X * j * 5.781;
            tube(
                b,
                foot + Y * 0.126,
                foot - Y * 3.279 + Z * s * 0.518,
                0.789,
                Mat::StoneDeep,
                IVORY,
            );
            lantern(b, foot + Z * s * 0.791 - Y * 2.072, true);
        }
    }
    let r = gallery + Y * 10.216;
    spire(b, r, 7.386, 20.28, STORM);
    pennon(b, r + Y * 20.279, 5.842, WINE);
    let a = gallery + Y * 6.187;
    girder(b, a - X * 6.1, a + X * 6.1, 0.382, 0.416, Mat::Wood, IVORY);
    let mut master = Buf {
        tint: BRASS,
        ..Default::default()
    };
    master.lathe(
        Frame3::at(a),
        &[
            (0.4, 0.),
            (0.668, -0.471),
            (1.642, -1.046),
            (1.76, -2.909),
            (2.418, -4.3),
            (2.393, -4.623),
            (2.177, -4.612),
            (1.513, -2.967),
            (0., -1.467),
        ],
        24,
        false,
    );
    cast(b, Mat::Trim, a, &master);
    tube(b, a - Y * 4.983, a - Y * 1.7, 0.261, Mat::Wood, STORM);
    ball(b.buf(Mat::Gold, a), a - Y * 5.016, 0.409);
    lamp(
        b,
        a - Y * 3.464 - Z * 3.428,
        vec3(5.36, 2.241, 0.567),
        10.313,
    );
    let edge = N + vec3(12.916, 0., 3.973);
    bay(b, edge, X, 12.516, 8.078, 12.443, 1.496);
    ivy(
        b,
        edge + Y * 12.686 - X * 0.636 + Z * 3.648,
        -X,
        1.726,
        6.818,
    );
    for s in [-1., 1.] {
        let q = N + vec3(s * 8.568, 0., -4.529);
        solid(
            b,
            Mat::Stone,
            q + Y * 2.139,
            vec3(4.17, 2.293, 0.884),
            IVORY,
        );
        crenels(b, q + Y * 4.289, -Z, 8.094);
        brazier(b, q - X * s * 3.04 + Z * 2.42, true);
    }
}

fn ramparts(b: &mut Builder) {
    for (k, p) in [(1., F), (-1., D)] {
        let edge = p - X * k * 12.871;
        let band = if k > 0. { WINE } else { PINE };
        let tone = if k > 0. { 1 } else { 0 };
        if k > 0. {
            // The falcon archer can see across the broken crenels.
            for d in [-7.413, 1.381, 7.656] {
                crenels(b, edge + Z * d, X, if d > 2. { 5.97 } else { 6.386 });
            }
            let flank = p - Z * 12.369 + X * 10.76;
            tower(b, flank, 4.172, 10.882, false, 1);
            standard(b, flank + Y * 8.736 + Z * 4.529, Z, 1.56, 6.244, 1);
            let hook = vec3(83.17, 32., 69.692);
            tube(
                b,
                hook - Y * 1.492,
                hook + Y * 9.68,
                0.243,
                Mat::Wood,
                STORM,
            );
            pennon(b, hook + Y * 8.463, 5.771, band);
            let u = vec3(105.326, 43.053, 69.391);
            let v = hook + Y * 9.614;
            rope(b, u, v, 2.834, 0.087);
        } else {
            // A sheltered ambulatory, damp on the side of the moat.
            for s in [-1., 1.] {
                let q = edge + Z * s * 5.37;
                bay(b, q, X, 10.529, 6.53, 11.654, 1.31);
                ivy(
                    b,
                    q - X * 0.764 + Y * 11.935 + Z * s * 2.476,
                    -X,
                    1.381,
                    9.27,
                );
                sconce(b, q - X * 1.168 + Z * s * 4.398 + Y * 2.728, -X, false);
            }
            courts::roof(b, edge - X * 0.54 + Y * 11.611, Z, 3.473, 10.733, 5.671);
            tower(b, p + X * 12.621 - Z * 12.246, 3.747, 15.742, true, 0);
            for s in [-1., 1.] {
                let lip = p - X * 12.326 + Z * s * 8.117;
                brazier(b, lip, false);
            }
        }
        for s in [-1., 1.] {
            let q = p - Z * 12.73 + X * s * 7.917;
            crenels(b, q, -Z, 7.652);
            let u = q + X * s * 1.081;
            pennon(b, u, 6.652, band);
        }
        let hip = if k > 0. {
            p + X * 9.14 + Z * 10.592
        } else {
            p - X * 10.315 + Z * 11.16
        };
        ivy(b, hip + Y * 8.143, -Z, 1.523, 5.26);
        let q = p - Z * 14.798;
        for s in [-1., 1.] {
            let u = q.with_y(q.y + if k > 0. { -0.94 } else { 0.143 }) + X * s * 3.95;
            tube(
                b,
                u.with_y(-14.5),
                u + Y * 5.378,
                0.445,
                Mat::StoneDeep,
                IVORY,
            );
            lantern(b, u + Y * 5.52, tone == 1);
        }
        // Thin spokes sunk into the paving mark each house's seal.
        let center = p + Z * 2.399;
        for r in [2.636, 2.937] {
            ring(b.buf(Mat::Gold, p), center - Y * 0.031, Y, r, 0.054, 23);
        }
        let mut g = Buf {
            tint: band,
            ..Default::default()
        };
        heraldry::crest(&mut g, Vec3::ZERO, tone, 1.783);
        b.buf(Mat::Trim, p).append(
            &g,
            Mat4::from_scale_rotation_translation(
                vec3(1., 1., 0.079),
                Quat::from_rotation_x(FRAC_PI_2),
                center + Y * 0.021,
            ),
        );
    }
}
pub(super) fn build(b: &mut Builder) {
    works(b);
    ramparts(b);
}
