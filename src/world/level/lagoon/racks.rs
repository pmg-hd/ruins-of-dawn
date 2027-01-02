//! Working quays. The fish porters can carry ice round the back of the
//! stalls. Higher up, the crews of the two boats share a rope loft.
use super::*;
use stone::*;
const CANVAS: Vec3 = vec3(0.821, 0.247, 0.151);
const OIL: Vec3 = vec3(0.123, 0.309, 0.317);
const LIME: Vec3 = vec3(0.852, 0.802, 0.673);

fn pile(b: &mut Builder, p: Vec3, h: f32) {
    let top = p + Y * h;
    beam(b, p.with_y(-13.19), top + Y * 0.047, 0.227, LIME);
    for y in [0.361, h - 0.416] {
        let q = p + Y * y;
        rod(b, Mat::Gold, q, q + Y * 0.185, 0.313, WHITE);
    }
    buoy(b, top + Y * 0.438, h > 3.);
}

fn load(b: &mut Builder, p: Vec3, d: Vec3, h: f32, n: usize) {
    let side = Y.cross(d);
    let frame = Frame3::yaw(p + Y * h * 0.5, dir_yaw(d));
    let half = vec3(1.365, h * 0.5, 0.697);
    b.hull_at(frame, half - vec3(0.051, 0., 0.038), Surface::Wood);
    b.show_at(Mat::Wood, frame, half, LIME);
    for s in [-1., 1.] {
        let left = p + side * 1.207 * s;
        b.show_at(
            Mat::Wood,
            Frame3::yaw(left + Y * (h * 0.5 + 0.014), dir_yaw(d)),
            vec3(0.109, h * 0.5 + 0.038, 0.744),
            OIL,
        );
        for y in [0.153, h - 0.163] {
            let corner = left + Y * y + d * 0.751;
            ball(b.buf(Mat::Gold, corner), corner, 0.055);
        }
    }
    for k in 1..n {
        let point = p + Y * (h * k as f32 / n as f32);
        b.show_at(
            Mat::Wood,
            Frame3::yaw(point, dir_yaw(d)),
            vec3(1.349, 0.037, 0.713),
            OIL,
        );
    }
    let mid = p + Y * h * 0.5 + d * 0.725;
    let badge = b.buf(Mat::Cloth, mid);
    badge.tint = CANVAS;
    badge.bevel_box(
        Frame3::yaw(mid, dir_yaw(d)),
        vec3(0.441, 0.289, 0.019),
        0.008,
    );
    badge.tint = Vec3::ONE;
    ring(b.buf(Mat::Marble, mid), mid + d * 0.029, d, 0.18, 0.033, 12);
}

// A missed step drops onto the harbour crew's staging. The only
// ladder faces the departure quay. The low landing is a caulker's
// float on two tarred pontoons, the upper ones hang from the piles.
fn staging(b: &mut Builder, lip: Vec3, d: Vec3, span: f32, bed: f32, float: bool) {
    let half = if float { 2.43 } else { 2.195 };
    let a = lip.with_y(bed);
    let c = a + d * span;
    let side = Y.cross(d);
    super::super::craft::sling(b, a - d * 0.14, c + d * 0.159, half);
    street::ladder(b, lip, d, lip.y - bed, 1.13);
    for k in [-1., 1.] {
        let edge = side * (half - 0.151) * k;
        if float {
            let keel = (a + c) * 0.5 + d * 1.203 * k - Y * 0.666;
            let left = keel - side * (half + 0.342);
            let right = keel + side * (half + 0.342);
            rod(b, Mat::Wood, left, right, 0.558, OIL);
            for s in [-1., 1.] {
                let p = keel + side * (half + 0.113) * s;
                ring(b.buf(Mat::Trim, p), p, side, 0.576, 0.071, 14);
            }
        }
        // Short oak cheeks keep the centre of the ladder clear and
        // hold the hauling rings well out of the arc of a jump.
        let sill = edge + Y * 0.152;
        beam(b, a + sill, c + sill, 0.168, if float { LIME } else { OIL });
        for (foot, bank) in [(a, -d), (c, d)] {
            let p = foot + edge + Y * 0.265;
            let eye = p.with_y(lip.y - 0.617) + bank * 0.341;
            ring(b.buf(Mat::Gold, eye), eye, side, 0.202, 0.052, 11);
            tube(b, p, eye, 0.073, Mat::Wood, OCHRE);
            for j in 0..3 {
                let q = p + Y * (j as f32 * 0.071);
                rod(b, Mat::Cloth, q, q + Y * 0.065, 0.107, CANVAS);
            }
        }
    }
}

// Stay in sight of the fish sign across the channel, but break the
// sentry's line of sight as soon as the submerged hull opens up.
fn porters(b: &mut Builder) {
    b.inscription(vec3(8.683, 2., -8.354), -Z, "reading.sea_ice");
    load(b, vec3(6.872, 2., -7.511), -Z, 2.13, 4);
    load(b, vec3(3.862, 2., -7.084), -Z, 1.693, 3);
    boats::cask(b, vec3(7.105, 2., -5.734), 0.708, 1.664, WHITE);
    let first = vec3(-4.568, 2.061, -9.848);
    let far = vec3(-13.519, 2.103, -9.824);
    let lip = vec3(-15.507, 5.554, -9.823);
    slab(b, first, 2.733, 2.286, 0.717, Mat::Wood);
    slab(b, far, 3.015, 2.313, 0.804, Mat::Wood);
    slab(
        b,
        vec3(-20.716, 5.554, -9.461),
        5.12,
        2.69,
        0.886,
        Mat::Wood,
    );
    street::ladder(b, lip, X, 3.452, 1.35);
    staging(b, vec3(-7.316, first.y, -10.019), -X, 3.203, -3.265, true);
    staging(b, vec3(-25.858, lip.y, -9.258), -X, 3.331, -0.661, false);
    for p in [
        first,
        far,
        vec3(-18.21, 5.554, -9.449),
        vec3(-24.75, 5.554, -9.449),
    ] {
        for side in [-1., 1.] {
            let q = p + Z * 2.021 * side;
            beam(b, q.with_y(-12.), q + Y * 0.458, 0.259, LIME);
            ring(b.buf(Mat::Gold, q), q + Y * 0.359, Y, 0.276, 0.041, 10);
        }
    }
    let hook = vec3(-17.83, 5.554, -7.441);
    let post = hook + Y * 4.826;
    pile(b, hook, 5.97);
    let end = post + X * 5.978;
    beam(b, post - X * 1.639, end, 0.181, COPPER);
    beam(b, post - Y * 2.637, post + X * 3.769, 0.248, LIME);
    ring(b.buf(Mat::Gold, end), end, Z, 0.649, 0.092, 19);
    chain(b, end, end - Y * 4.994);
    let flag = market::fish(1.045, OCHRE, true);
    market::motif(b, &flag, end - Y * 2.753, 0.12, false);
    b.item(Pickup::Medkit, vec3(-21.733, 6.093, -8.851));
    b.leg(
        Move::Jump,
        vec3(-7.127, first.y, -10.662),
        vec3(-10.676, far.y, -10.662),
    );
    b.leg(
        Move::Jump,
        vec3(-25.658, lip.y, -8.479),
        vec3(-29.134, 5.5, -8.479),
    );
}

// A narrow bleaching court instead of a pitched roof. A sailmaker
// could reach it from the loft, or drop straight onto the slipway.
// The gap drains into the small catch basin rather than the sea.
pub(super) const BLEACH: Vec3 = vec3(29., 8., 16.);

fn terrace(b: &mut Builder) {
    let deck = BLEACH + Y * 0.144;
    let rinse = vec3(30.012, 3.497, 22.081);
    slab(b, deck + Z * 0.303, 3.819, 5.15, 0.432, Mat::Paving);
    slab(b, rinse, 4.286, 2.849, 17.861, Mat::StoneDeep);
    let lip = vec3(30.173, deck.y, 21.519);
    street::ladder(b, lip, Z, deck.y - rinse.y, 1.314);
    street::ladder(b, vec3(27.988, 9.077, 24.594), -Z, 9.077 - rinse.y, 1.145);
    b.leg(Move::Jump, vec3(30.173, 9.077, 24.936), lip - Z * 0.167);
    b.leg(Move::Walk, rinse - X * 3.1, rinse + X * 3.38);

    // Copper gutter and the raised ends of the flagstones. Leave
    // the eastern bay open to the stairs. No invisible parapets.
    for k in [-1., 1.] {
        let p = deck + X * 3.517 * k;
        let out = p + Z * 3.996;
        let high = out + Y * 0.616;
        beam(b, out.with_y(-12.013), high, 0.206, WHITE);
        rod(
            b,
            Mat::Gold,
            high - Y * 0.394,
            high - Y * 0.128,
            0.255,
            WHITE,
        );
        let side = out - Y * 0.672;
        beam(b, side - Z * 1.347 - Y * 1.682, side, 0.131, OIL);
        let keel = p - Y * 0.307;
        rod(b, Mat::Trim, keel - Z * 4.852, keel + Z * 4.833, 0.137, OIL);
    }
    let dye = deck - X * 2.063 - Z * 2.883;
    let mast = dye + X * 4.739;
    for p in [dye, mast] {
        beam(b, p - Y * 1.218, p + Y * 5.984, 0.148, LIME);
        rod(b, Mat::Gold, p + Y * 5.342, p + Y * 5.711, 0.211, WHITE);
    }
    for j in 0..3 {
        let h = 4.253 + 0.612 * j as f32;
        rope(b, dye + Y * h, mast + Y * h, 0.193, 0.041);
        let p = dye + X * (0.777 + 1.473 * j as f32) + Y * (h - 0.133);
        let g = b.buf(Mat::Cloth, p);
        g.tint = [CANVAS, LIME, OIL][j];
        g.surface(5, 7, |u, v| {
            p + X * (u - 0.5) * 1.226 - Y * (v * 1.452) + Z * (0.12 * (PI * u).sin() + 0.37 * v * v)
        });
        g.tint = Vec3::ONE;
    }
    let coil = vec3(30.173, deck.y, 16.998);
    for (j, r) in [0.792, 0.943, 1.134].into_iter().enumerate() {
        ring(
            b.buf(Mat::Gold, coil),
            coil + Y * (0.069 + j as f32 * 0.014),
            Y,
            r,
            0.055,
            22,
        );
    }
    boats::cask(b, deck - X * 2.483 + Z * 1.096, 0.52, 1.251, OIL);
    boats::cask(b, deck - X * 1.211 + Z * 1.14, 0.559, 1.038, WHITE);
    lamp(
        b,
        dye + vec3(1.3, 1.8, 0.81),
        vec3(1.72, 0.781, 0.362),
        4.724,
    );
}

fn loft(b: &mut Builder) {
    terrace(b);
    let start = vec3(21.129, 9.063, 64.);
    slab(b, start, 2.239, 2.783, 0.863, Mat::Wood);
    let outer = vec3(31.878, 9.026, 60.67);
    slab(b, outer, 5.251, 6.19, 18.171, Mat::Stone);
    b.leg(Move::Jump, start + X * 2.066, vec3(26.748, 9.026, 64.));
    staging(b, start + X * 2.258, X, 3.272, 2.944, false);
    for z in [61.729, 66.443] {
        pile(b, vec3(22.261, 9.063, z), 4.229);
        pile(b, vec3(27.329, 9.026, z), 3.211);
    }
    let crane = vec3(30.173, 9.026, 49.465);
    street::tackle(b, crane, -Z);
    let q = vec3(30.173, 9.026, 39.849);
    slab(b, q, 5.217, 4.73, 17.42, Mat::StoneDeep);
    let nose = vec3(32.852, 9.077, 29.992);
    slab(b, nose, 6.373, 5.196, 23.731, Mat::Paving);
    // Crisscrossed shade boards meet a barrel vault over the sail loft.
    // The hanging sails are cut short above the path to the lower deck.
    let top = vec3(32.366, 18.663, 34.428);
    skyline::roof(b, top, X, 8.312, 11.31, 3.746, CANVAS, true);
    for (index, z) in [25.908, 34.743, 42.876].into_iter().enumerate() {
        let a = vec3(if index == 2 { 25.531 } else { 27.016 }, 9.077, z);
        let c = a.with_x(if index == 2 { 34.815 } else { 38.634 });
        beam(b, a.with_y(top.y), c.with_y(top.y), 0.248, WHITE);
        for foot in [a, c] {
            pile(b, foot, 9.923);
            let s = if foot == a { X } else { -X };
            let high = foot.with_y(top.y);
            beam(b, high - Y * 3.4, high + s * 2.77, 0.198, OIL);
            let point = high + s * 1.684;
            chain(b, point, point - Y * 3.647);
            buoy(b, point - Y * 4.081, true);
        }
        let cross = a.lerp(c, 0.5).with_y(top.y - 0.71);
        for i in -4..=4 {
            let start = cross + X * (i as f32 * 0.817);
            let depth = 2.01 + terrain::hash(i, 44, index as i32) * 1.9;
            let g = b.buf(Mat::Cloth, start);
            g.tint = if (i + index as i32) % 3 == 0 {
                OCHRE
            } else {
                SEA
            };
            g.surface(4, 6, |u, v| {
                start + X * ((u - 0.5) * 0.788) - Y * (v * depth)
                    + Z * ((u * PI).sin() * 0.13 + v * 0.44)
            });
            g.tint = Vec3::ONE;
            rod(b, Mat::Gold, start, start + Y * 0.79, 0.057, WHITE);
        }
        lamp(b, cross - Y * 4.31, vec3(1.702, 1.06, 0.61), 8.68);
    }
    // Straddle the belaying bar, or crouch below the reefed sail.
    let axle = vec3(30.414, 10.619, 32.962);
    for k in [-1., 1.] {
        let q = axle + X * 2.364 * k;
        solid(b, Mat::Stone, q, vec3(0.392, 1.911, 0.709), OIL);
        ring(b.buf(Mat::Gold, q), q + X * k * 0.419, X, 0.69, 0.091, 16);
        b.hull_at(
            Frame3::at(q + X * k * 0.287),
            vec3(0.271, 0.76, 0.73),
            Surface::Wood,
        );
    }
    beam(b, axle - X * 2.758, axle + X * 2.768, 0.236, WHITE);
    for k in -5..=5 {
        let p = axle + X * k as f32 * 0.347;
        ring(b.buf(Mat::Cloth, p), p, X, 0.226, 0.041, 12);
    }
    load(b, vec3(34.796, nose.y, 32.957), Z, 3.423, 5);
    boats::cask(b, vec3(36.861, nose.y, 32.629), 0.931, 1.758, WHITE);
    load(b, vec3(34.858, nose.y, 29.235), X, 1.769, 3);
    b.item(Pickup::Gem, vec3(30.173, 8.718, 16.998));
    // The high back of the sail loft is the school seawall. A jumper
    // on the slipway cannot fall into the class beyond the locked hull.
    for i in 0..6 {
        let z = 11.427 + i as f32 * 6.036;
        let p = vec3(39.925, 7.587, z);
        let h = if i == 0 { 5.74 } else { 8.618 };
        solid(b, Mat::StoneDeep, p, vec3(0.523, h, 3.018), OIL);
        let base = p - X * 0.581;
        for y in [4.627, 10.242, 14.894] {
            if y > p.y + h {
                continue;
            }
            let at = base.with_y(y);
            painted(b, Mat::Marble, at, vec3(0.106, 0.17, 2.989), LIME, 0.034);
        }
        let glass = base.with_y(if i == 0 { 7.2 } else { 12.543 });
        ring(b.buf(Mat::Trim, glass), glass, X, 1.476, 0.176, 20);
        ring(
            b.buf(Mat::Gold, glass),
            glass - X * 0.067,
            X,
            1.154,
            0.072,
            20,
        );
        for a in -2..=2 {
            let d = Y * a as f32 * 0.471;
            let t = (1.169f32.powi(2) - d.length_squared()).sqrt();
            rod(
                b,
                Mat::Wood,
                glass + d - Z * t,
                glass + d + Z * t,
                0.071,
                LIME,
            );
        }
        let support = base + Z * 3.194;
        beam(b, support.with_y(-10.), support + Y * h, 0.237, COPPER);
    }
    // The stepped slipway ends on the ferry side of the unlocked grill.
    stair(
        b,
        vec3(37.271, nose.y, 24.864),
        vec3(37.271, 2., 6.847),
        4.653,
        Mat::Wood,
    );
    slab(
        b,
        vec3(37.271, 2.053, 4.969),
        2.363,
        1.969,
        13.92,
        Mat::Stone,
    );
    for k in [-1., 1.] {
        let p = vec3(37.271 + 2.106 * k, 2., 6.213);
        beam(b, p.with_y(-13.), p + Y * 1.389, 0.197, OIL);
        ring(b.buf(Mat::Gold, p), p + Y * 1.147, Y, 0.218, 0.044, 10);
    }
}
pub(super) fn build(b: &mut Builder) {
    // The rear mooring allows a quiet approach around the amphorae.
    let rear = vec3(39.934, 8.043, 145.811);
    slab(b, rear, 4.085, 3.34, 15.776, Mat::Wood);
    slab(
        b,
        vec3(40.017, 8.086, 141.266),
        2.973,
        1.493,
        16.624,
        Mat::Wood,
    );
    for p in [rear + X * 3.427 + Z * 2.534, rear - X * 3.434 + Z * 2.497] {
        pile(b, p, 3.979);
    }
    load(b, vec3(35.04, 8., 142.319), X, 2.843, 4);
    porters(b);
    loft(b);
}
