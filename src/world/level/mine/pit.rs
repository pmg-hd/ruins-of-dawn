//! Surveyed stops and the two faces of the cutting. The turnouts on
//! the return routes join the same landings as the outbound paths.
use super::*;
use smith::*;

fn landing(b: &mut Builder, p: Vec3, w: f32, h: f32, mat: Mat) {
    if mat == Mat::Wood {
        joinery::boards(b, p);
    } else {
        slab(b, p, w, h, 1.276, mat);
    }
    if [C, K, E].contains(&p) {
        b.footprints.pop();
    }
    strata::bench(b, p, w, h);
    for s in [-1., 1.] {
        for (d, r, l) in [(Z * s, h, w), (X * s, w, h)] {
            let edge = p + d * (r - 0.383);
            let side = Y.cross(d);
            let f = Frame3::yaw(edge - Y * 0.72, dir_yaw(d));
            b.show_at(Mat::Trim, f, vec3(l - 0.38, 0.153, 0.206), IRON);
            for t in [-1., 1.] {
                let cap = edge + side * t * (l - 1.37);
                let at = Frame3::yaw(cap - Y * 0.011, dir_yaw(d));
                let g = b.buf(Mat::Gold, cap);
                g.bevel_box(at, vec3(0.77, 0.052, 0.319), 0.04);
                for i in [-1., 1.] {
                    rivet(g, cap + side * i * 0.57 + Y * 0.047, Y, 0.076);
                }
            }
        }
    }
    b.leg(Move::Walk, p - X * 2.43, p + X * 2.43);
}
pub(super) fn cradle(b: &mut Builder, p: Vec3, d: Vec3, width: f32) {
    let side = Y.cross(d);
    let head = p - Y * 0.813;
    girder(
        b,
        head - side * (width * 0.5 + 0.49),
        head + side * (width * 0.5 + 0.49),
        0.43,
        0.327,
        Mat::Wood,
        WHITE,
    );
    for s in [-1., 1.] {
        let q = head + side * s * (width * 0.5 - 0.27);
        let a = q.with_y(-15.) + side * s * 1.97;
        tube(b, a, q, 0.423, Mat::Wood, WHITE);
        girder(
            b,
            a.lerp(q, 0.77),
            head + side * s * 0.191,
            0.175,
            0.162,
            Mat::Trim,
            COPPER,
        );
        let foot = q + Y * 0.069;
        rod(
            b,
            Mat::Trim,
            foot - Y * 1.1,
            foot - Y * 0.71,
            0.454,
            TARNISH,
        );
    }
}
fn rise(b: &mut Builder, a: Vec3, c: Vec3, w: f32) {
    let d = (c - a).with_y(0.).normalize();
    let m = (a + c) * 0.5;
    stair(b, a, m - d * 3., w, Mat::Stone);
    landing(
        b,
        m,
        d.z.abs() * w * 0.61 + 3. * d.x.abs(),
        d.x.abs() * w * 0.61 + 3. * d.z.abs(),
        Mat::Stone,
    );
    stair(b, m + d * 3., c, w, Mat::Stone);
    for k in [-1., 1.] {
        let s = Y.cross(d) * k;
        for (q, r) in [(a, m - d * 3.), (m + d * 3., c)] {
            // A handrail must end *before* the branch it serves. Keep
            // the lower storey and the diagonal braces clear of the turn.
            let crossing = if q != a && a == B + Z * 13. && s.x < 0. {
                Some((0.454, 0.707))
            } else if q != a && a == M - Z * 13. && s.x > 0. {
                Some((0.219, 0.51))
            } else {
                None
            };
            let foot = q.lerp(r, if crossing.is_some() { 0.812 } else { 0.54 });
            let m = foot + s * (w * 0.5 + 0.416);
            tube(
                b,
                m.with_y(-15.),
                m + Y * 1.47,
                0.435,
                Mat::StoneDeep,
                WHITE,
            );
            let shift = s * (w * 0.5 + 0.14) + Y * 1.024;
            if let Some((from, to)) = crossing {
                for (edge, t) in [(q, from), (r, to)] {
                    let pin = q.lerp(r, t) + shift;
                    girder(b, edge + shift, pin, 0.12, 0.128, Mat::Wood, WHITE);
                    tube(b, pin - Y * 1.443, pin + Y * 0.246, 0.164, Mat::Trim, IRON);
                    ring(b.buf(Mat::Gold, pin), pin - Y * 0.213, Y, 0.172, 0.051, 12);
                }
            } else {
                girder(b, q + shift, r + shift, 0.12, 0.128, Mat::Wood, WHITE);
            }
            for x in [0.029, 0.954] {
                let c = q.lerp(r, x) + s * (w * 0.5 + 0.14);
                tube(b, c - Y * 1.33, c + Y * 1.18, 0.165, Mat::Trim, IRON);
            }
            if k > 0. {
                lamp_housing(b, m + Y * 1.93, q.y < 16.);
            }
        }
    }
}
pub(super) fn gate(b: &mut Builder, a: Vec3, c: Vec3, w: f32, f: Flag) {
    let d = (c - a).normalize();
    let side = Y.cross(d);
    // A low deck would let a clever jump reach the washery ladders
    // or the lower braces on the descending trestle. These two spans
    // rest overhead in their guide towers while the line is locked.
    let overhead = matches!(f, Dispatch | RailUp);
    let (travel, height) = if overhead { (-8., 9.73) } else { (8., 4.6) };
    super::super::craft::pier_at(b, a, c, w, Some((f, Y * travel)));
    for (p, s) in [(a, 1.), (c, -1.)] {
        let p = p - d * 0.27 * s;
        cradle(b, p, d, w);
        for k in [-1., 1.] {
            let q = p + side * k * (w * 0.5 + 0.364);
            let top = q + Y * height;
            girder(b, q - Y * 3.4, top, 0.24, 0.233, Mat::Trim, IRON);
            tube(b, top - Y * 0.427, top + Y * 0.23, 0.47, Mat::Gold, WHITE);
            let guide = q + d * s * 0.63 - side * k * 0.158;
            tube(
                b,
                guide - Y * if overhead { 0.82 } else { 8.79 },
                guide + Y * height,
                0.081,
                Mat::Wood,
                TARNISH,
            );
            girder(b, top, guide + Y * height, 0.144, 0.126, Mat::Trim, RED);
            if overhead {
                if s > 0. {
                    girder(
                        b,
                        top,
                        top + d * (a.distance(c) + 0.54),
                        0.267,
                        0.242,
                        Mat::Trim,
                        IRON,
                    );
                }
                girder(
                    b,
                    top - Y * 3.,
                    top + d * s * 2.98,
                    0.143,
                    0.15,
                    Mat::Trim,
                    RED,
                );
            }
            if s > 0. {
                lamp_housing(b, top + Y * 0.684, true);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    for (p, _, _) in CAMPS {
        let mat = if [A, D, E, N, F, H].contains(&p) {
            Mat::Wood
        } else {
            Mat::Paving
        };
        landing(b, p, 13., 13., mat);
    }
    // The great incline is split by the inspector's overlook.
    rise(b, A + Z * 13., J - Z * 13., 7.88);
    pier(b, J + X * 13., J + X * 25., 6.3, None);
    gate(b, J + X * 25., J + X * 40., 6.3, TipBridge);
    pier(b, J + X * 40., B - X * 13., 6.3, None);
    rise(b, B + Z * 13., K - Z * 13., 6.17);

    // The far lane can be explored before the lamproom. Its inspection
    // seal opens the shorter spillway back to the key, in either direction.
    let post = vec3(46., 25., 0.);
    stair(b, B + X * 13., vec3(24., 25., 0.), 6.27, Mat::Wood);
    pier(b, vec3(24., 25., 0.), post - X * 5., 6.27, None);
    cradle(b, vec3(24., 25., 0.), X, 6.27);
    cradle(b, vec3(36., 25., 0.), X, 6.27);
    landing(b, post, 5., 5., Mat::Paving);
    pier(b, post + X * 5., T - X * 5., 5.02, None);
    landing(b, T, 5., 5., Mat::Stone);
    let bend = post + Z * 62.;
    pier(b, post + Z * 5., post + Z * 24., 6.18, None);
    platforms::skips(b, post + Z * 24., 2, 5.72, 2.86);
    pier(b, post + Z * 32.78, bend - Z * 5., 6.18, None);
    for z in [10., 23.1, 37., 51.] {
        cradle(b, post + Z * z, Z, 6.18);
    }
    landing(b, bend, 5., 5., Mat::Paving);
    pier(b, bend + X * 5., E - X * 13., 6.19, None);
    stair(b, K + X * 13., bend - X * 16., 5.58, Mat::Stone);
    gate(b, bend - X * 16., bend - X * 5., 5.58, InspectMirror);
    rise(b, M - Z * 13., E + Z * 13., 5.96);

    // Jaw and pump returns arrive at different levels of the same cut.
    let low = C + Z * 29.;
    gate(b, C + Z * 13., low - Z * 4., 5.93, PumpDrain);
    landing(b, low, 4.62, 4., Mat::Stone);
    stair(b, low + Z * 4., L - Z * 13., 6.04, Mat::Wood);
    let bridge = L + X * 26.;
    gate(b, L + X * 13., bridge, 5.81, Ratchet);
    rise(b, bridge, D - X * 13., 5.86);
    gate(b, B - Z * 13., B - Z * 27., 6.27, BellTest);
    stair(b, B - Z * 27., N + Z * 13., 6.31, Mat::Stone);
    cradle(b, vec3(0., 27.5, -38.), Z, 6.31);

    gate(b, T + X * 5., T + X * 18., 5.92, JawLift);
    rise(b, T + X * 18., G - X * 13., 5.5);
    // The accumulator has its own stepped drain to the rear signals.
    let (u, v) = (O - X * 35., M + X * 34.);
    gate(b, O - X * 13., O - X * 26., 5.97, SafetyCatch);
    pier(b, O - X * 26., u + X * 4., 5.93, None);
    landing(b, u, 4., 4., Mat::Stone);
    rise(b, u + Z * 4., v - Z * 4., 5.49);
    landing(b, v, 4., 4., Mat::Stone);
    pier(b, v - X * 4., M + X * 13., 5.32, None);
    cradle(b, v - X * 12., X, 5.32);
}
