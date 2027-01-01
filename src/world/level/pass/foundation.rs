//! A stair sits between two spandrels. A hoisted span has a timber
//! cage below the deck, a sheave above each corner and a clear maw
//! across the full width when it is down.
use super::*;
use craftwork::{circle, gold, rod};

pub(super) fn footing(b: &mut Builder, p: Vec3, w: f32, d: f32, bevel: f32) {
    // The octagonal court and the layered stone behind its beams share
    // a battered wall. Quoins and buttresses carry the weight to bedrock.
    let k = bevel * 0.86;
    let w = w * 0.909;
    let d = d * 0.909;
    let points = [
        (-w, -d + k),
        (-w, d - k),
        (-w + k, d),
        (w - k, d),
        (w, d - k),
        (w, -d + k),
        (w - k, -d),
        (-w + k, -d),
    ]
    .map(|(x, z)| vec3(x, 0., z));
    for i in 0..points.len() {
        let a = points[i];
        let c = points[(i + 1) % 8];
        let n = (c - a).cross(Y).normalize();
        let span = a.distance(c);
        let heel = p - Y * (p.y + 32.);
        let ledge = p - Y * 0.91;
        let shade = if i % 2 == 0 {
            vec3(0.81, 0.93, 0.91)
        } else {
            vec3(0.84, 0.74, 0.67)
        };
        let g = b.buf(Mat::StoneDeep, p);
        g.tint = shade;
        g.surface(2, 4, |u, v| {
            heel.lerp(ledge, v) + a.lerp(c, u) * (1.34 - 0.34 * v)
        });
        g.tint = Vec3::ONE;
        if i % 2 == 1 {
            let toe = ledge + a.lerp(c, 0.5);
            let low = toe - Y * 16.38 + n * 0.28;
            rod(b, low, toe, 0.71, Mat::Rock, vec3(0.91, 0.82, 0.81));
            rod(b, toe - Y * 9.1, toe + n * 1.31, 0.34, Mat::Wood, RED);
        } else {
            for k in [-1., 1.] {
                let edge = ledge + (a + c) * 0.5 + (c - a) * 0.33 * k;
                let joint = edge - Y * 5.1;
                rod(b, joint, edge + n * 0.79, 0.37, Mat::Wood, CEDAR);
                let slant = edge + (c - a).normalize() * k * 1.24 + n * 0.63;
                rod(b, joint, slant, 0.239, Mat::Wood, RED);
                gold(b, slant - Y * 0.21, slant + Y * 0.12, 0.34);
            }
            let band = ledge - Y * 2.92 + n * 0.34;
            rod(b, band + a, band + c, 0.26, Mat::Wood, TEAL);
            if span > 12. && !(p == C && i == 0) {
                let edge = band + (a + c) * 0.5 + n * 0.21 - Y * 3.92;
                circle(b.buf(Mat::Trim, edge), edge, n, 1.56, 0.17, 24);
                circle(b.buf(Mat::Wood, edge), edge, n, 2.016, 0.33, 24);
                for j in 0..8 {
                    let end = Quat::from_axis_angle(n, j as f32 * PI / 4.) * Y;
                    gold(b, edge + end * 0.77, edge + end * 1.69, 0.103);
                }
            }
        }
    }
}
fn support(b: &mut Builder, a: Vec3, c: Vec3, w: f32, loft: bool) {
    let length = a.distance(c);
    let side = Y.cross(c - a).normalize();
    let floor = if loft { 1.31 } else { 1.76 };
    for k in [-1., 1.] {
        let d = side * k;
        let offset = d * (0.5 * w - 0.34);
        let beam = |v: f32| a.lerp(c, v) + offset - Y * floor;
        let rail = |v: f32| beam(v) + Y * 0.62;
        let arc = |v: f32| beam(v) - Y * ((v - 0.5) * (v - 0.5) * length * 1.74 + 0.31);
        let section = |g: &mut Buf| {
            g.surface(17, 2, |u, v| {
                let t = if k < 0. { u } else { 1. - u };
                arc(t).lerp(rail(t), v)
            })
        };
        if !loft {
            section(b.buf(Mat::StoneDeep, a));
        }
        rod(b, rail(0.), rail(1.), 0.34, Mat::Wood, CEDAR);
        let curve: Vec<_> = (0..=18).map(|i| arc(i as f32 / 18.)).collect();
        b.buf(if loft { Mat::Wood } else { Mat::Stone }, a)
            .tube(&curve, 0.49, 0.42, 9);
        for i in 0..9 {
            let q = i as f32 / 8.;
            let end = rail(q);
            let foot = arc(q);
            if loft {
                rod(b, foot, end, 0.21, Mat::Wood, RED);
                if i > 0 {
                    rod(b, foot, rail(q - 0.125), 0.137, Mat::Wood, TEAL);
                }
            } else {
                let t0 = (q - 0.023).max(0.);
                let t1 = (q + 0.023).min(1.);
                rod(
                    b,
                    arc(t0) + d * 0.29,
                    arc(t1) + d * 0.29,
                    0.321,
                    Mat::Trim,
                    Vec3::ONE,
                );
            }
        }
    }
}
fn cage(b: &mut Builder, a: Vec3, z: Vec3, w: f32, accent: Vec3) {
    let d = (z - a).normalize();
    let side = Y.cross(d);
    for k in [-1., 1.] {
        let out = side * k * (0.5 * w + 0.41);
        for (floor, sign) in [(a, -1.), (z, 1.)] {
            // Recess the uphill pair of the loom hoist before the
            // lateral walkway, so the sheltered exit stays open.
            let setback = if a == L + Z * 13. && sign > 0. {
                -1.73
            } else {
                0.31
            };
            let heel = floor + out + d * setback * sign;
            let head = heel + Y * 4.87;
            // Painted posts sit outside the gap. A wide horizontal cap, here,
            // would make it possible to cross a closed hoist along the top.
            craftwork::beam(b, heel - Y * 24., head, 0.235, accent);
            for h in [-6.48, -3.71, -0.54, 2.79, 4.57] {
                let q = heel + Y * h;
                gold(b, q - Y * 0.091, q + Y * 0.143, 0.296);
            }
            let axle = head - Y * 0.473 - d * sign * 0.47;
            rod(b, axle, head - Y * 0.47, 0.19, Mat::Wood, CEDAR);
            circle(b.buf(Mat::Gold, head), axle, side, 0.51, 0.134, 15);
            let line = axle - d * 0.48 * sign;
            craftwork::beam(b, line, line - Y * 13.7, 0.059, CEDAR);
            let q = heel - Y * 8.91;
            rod(
                b,
                q,
                heel + d * sign * 3.83 - Y * 4.83,
                0.307,
                Mat::Wood,
                CEDAR,
            );
        }
        rod(
            b,
            a + out - Y * 9.04,
            z + out - Y * 9.04,
            0.38,
            Mat::Wood,
            accent,
        );
    }
}
pub(super) fn build(b: &mut Builder) {
    let a = vec3(-64., 35., 154.);
    let c = G - Z * 10. - X * 1.93;
    let s = Y.cross(c - a).normalize() * 2.41;
    b.buf(Mat::Wood, a)
        .surface(2, 8, |u, v| a.lerp(c, v) + s * (1. - 2. * u) - Y * 0.37);
    for (a, c, w, loft) in [
        (A + Z * 11.7, J - Z * 22.81, 7.38, false),
        (J + Z * 11.62, vec3(0., 14., -32.), 6.91, false),
        (B - X * 14.31, K + X * 13.28, 4.92, true),
        (B + X * 14.61, L - X * 14.79, 5.36, true),
        (B + Z * 12.81, vec3(0., 17., 49.), 5.68, false),
        (K + Z * 12.65, C - Z * 35., 6.17, true),
        (C + Z * 11.61, M - Z * 31., 5.92, false),
        (D + Z * 22., N - Z * 24., 5.2, false),
        (F - X * 13.71, G + X * 9.81, 4.63, true),
        (O + Z * 24., H - Z * 21.65, 6.08, false),
        (L + Z * 23., D - Z * 21.65, 5.12, true),
        (vec3(-64., 35., 154.), G - Z * 9.93 - X * 1.93, 4.68, true),
    ] {
        support(b, a, c, w, loft);
    }
    for k in [-1., 1.] {
        let t = vec3(0., 17., 58.);
        let upper = if k < 0. { C } else { D };
        support(
            b,
            t + X * 9.46 * k,
            t.with_y(upper.y) + X * 35. * k,
            5.36,
            true,
        );
        support(b, E + X * 15.72 * k, E + X * 30. * k, 5.47, false);
    }
    for (a, d, len, w, dye) in [
        (vec3(0., 14., -32.), Z, 12., 5.67, RED),
        (vec3(-64., 21., 23.), Z, 12., 5.23, RED),
        (vec3(64., 18., 13.), Z, 10., 5.21, TEAL),
        (vec3(-64., 29., 86.), Z, 11., 5.06, RED),
        (vec3(64., 24., 70.), Z, 10., 4.9, TEAL),
        (vec3(-35., 21., 58.), -X, 11., 5., RED),
        (vec3(35., 24., 58.), X, 11., 5., TEAL),
        (vec3(-30., 32., 117.), -X, 11., 5.12, RED),
        (vec3(30., 32., 117.), X, 11., 5.12, TEAL),
        (vec3(-6.4, 40.8, 142.6), Z, 11., 5.08, BLUE),
        (vec3(-64., 35., 142.), Z, 12., 4.26, RED),
        (vec3(66., 55., 187.), Z, 11., 5.84, RED),
    ] {
        cage(b, a, a + d * len, w, dye);
    }
}
