//! The open-air sorting line above the aquifer. Tubs hung from the
//! travelling beam form a broken upper walk, with a return along the
//! ash floor below. Both walks feed the foot of the same incline.
use super::*;
use smith::*;

const OXIDE: Vec3 = vec3(0.657, 0.197, 0.098);
const ASH: Vec3 = vec3(0.283, 0.208, 0.199);
const LIME: Vec3 = vec3(0.977, 0.861, 0.612);
const SLATE: Vec3 = vec3(0.123, 0.194, 0.231);
const TRACK: f32 = -18.347;

// A cast iron suspension shoe, complete with tie rod and retaining
// bolts. The orange lining of the pan shows on the edge of each leap.
fn pan(b: &mut Builder, p: Vec3, length: f32, tooth: i32) {
    let top = p.with_y(34.613);
    let w = 2.54;
    slab(b, p, w, length, 0.583, Mat::Wood);
    let keel = p - Y * 1.268;
    solid(b, Mat::Trim, keel, vec3(2.157, 0.713, length - 0.228), ASH);
    for k in [-1., 1.] {
        let a = p + Z * (length - 0.221) * k;
        painted(
            b,
            Mat::Trim,
            a - Y * 0.258,
            vec3(w + 0.037, 0.123, 0.252),
            OXIDE,
            0.029,
        );
        for s in [-1., 1.] {
            let q = a + X * (w - 0.323) * s;
            let crown = q.with_y(top.y) - X * 0.783 * s;
            let foot = q - Y * 0.226;
            let heel = keel + X * 1.771 * s + Z * (length - 0.486) * k - Y * 0.619;
            let tip = crown + Z * k * 0.097;
            girder(b, foot, heel, 0.119, 0.098, Mat::Trim, COPPER);
            beam(b, foot, tip, 0.118, SLATE);
            if s > 0. {
                girder(b, heel, heel - X * 3.542, 0.146, 0.113, Mat::Wood, WHITE);
            }
            for y in [0.128, 1.221, 4.166] {
                let pin = foot.lerp(tip, (y + 0.226) / (tip.y - foot.y));
                rod(b, Mat::Gold, pin - Y * 0.093, pin + Y * 0.093, 0.151, WHITE);
            }
        }
        let end = top + Z * k * (length - 0.12);
        girder(
            b,
            end - X * 2.247,
            end + X * 2.247,
            0.176,
            0.192,
            Mat::Trim,
            IRON,
        );
        for i in 0..tooth {
            let bolt =
                a + Z * k * 0.249 + X * (i as f32 - (tooth - 1) as f32 * 0.5) * 0.28 - Y * 0.243;
            ball(b.buf(Mat::Gold, bolt), bolt, 0.069);
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    let start = vec3(TRACK, 24.016, 7.693);
    slab(b, start, 5.722, 4.656, 1.397, Mat::Paving);
    // The western cheek of the headframe hides the departure from
    // the guard. There is a band of daylight above the stock of ore.
    let stone = vec3(-11.581, 25.262, 5.896);
    solid(b, Mat::StoneDeep, stone, vec3(1.006, 1.439, 3.651), SLATE);
    for h in [-0.923, 0.87] {
        painted(
            b,
            Mat::Trim,
            stone + Y * h,
            vec3(1.077, 0.118, 3.689),
            OXIDE,
            0.084,
        );
    }
    let wheel = stone - X * 1.084 + Y * 0.162;
    ring(b.buf(Mat::Gold, wheel), wheel, X, 0.968, 0.067, 19);
    for j in 0..6 {
        let t = j as f32 * PI / 6.;
        let arm = (Z * t.cos() + Y * t.sin()) * 0.926;
        rod(b, Mat::Trim, wheel - arm, wheel + arm, 0.053, COPPER);
    }
    let tub = vec3(TRACK, 23.902, 18.821);
    pan(b, tub, 3.19, 1);
    let rack = vec3(TRACK, 23.241, 28.53);
    pan(b, rack, 3.534, 2);
    b.leg(Move::Jump, start + Z * 4.509, tub - Z * 3.041);
    b.leg(Move::Jump, tub + Z * 3.013, rack - Z * 3.401);
    let low = vec3(TRACK, 18.92, 20.978);
    slab(b, low, 4.177, 11.929, 1.352, Mat::StoneDeep);
    platforms::ladder(b, vec3(TRACK, 24.016, 12.438), Z, 5.096, 1.542);
    platforms::ladder(b, vec3(TRACK, 23.241, 24.909), -Z, 4.321, 1.437);
    b.leg(
        Move::Walk,
        low - X * 3.461 - Z * 6.402,
        low - X * 3.461 + Z * 5.57,
    );
    // The blocks supporting the drum leave an opening at knee height
    // in the centre. Turn the pins on its axle towards the upper lip.
    let hub = vec3(TRACK, 24.795, 29.463);
    beam(b, hub - X * 2.462, hub + X * 2.469, 0.214, SLATE);
    for j in 0..9 {
        let tie = hub + X * (j as f32 - 4.) * 0.326;
        ring(b.buf(Mat::Gold, tie), tie, X, 0.221, 0.039, 12);
    }
    for k in [-1., 1.] {
        let at = hub + X * 1.876 * k;
        solid(
            b,
            Mat::Trim,
            at - Y * 0.474,
            vec3(0.283, 1.267, 0.612),
            OXIDE,
        );
        let pin = at + X * k * 0.294;
        ring(b.buf(Mat::Gold, pin), pin, X, 0.529, 0.079, 16);
    }
    let bottom = vec3(TRACK, 16.351, 41.137);
    stair(b, rack + Z * 3.497, bottom, 4.159, Mat::Stone);
    slab(
        b,
        // Meet the west stringer only. Extending this landing through
        // the steps leaves a toe trap in the middle of the incline.
        vec3(-11.99, 16.351, 43.819),
        8.972,
        2.78,
        1.138,
        Mat::Stone,
    );
    // The staircase widens into a supported apron before the turn.
    // Give the camera room to clear the steep last tread.
    for x in [-19.733, -13.965, -6.107] {
        let seat = vec3(x, 15.265, 46.023);
        girder(
            b,
            seat.with_y(-15.148),
            seat,
            0.293,
            0.241,
            Mat::Wood,
            WHITE,
        );
        girder(
            b,
            seat - Y * 2.617,
            seat - Z * 3.736,
            0.146,
            0.194,
            Mat::Trim,
            OXIDE,
        );
    }
    // The second shelf sits under a natural arch, in shadow until
    // the last turn. Look across the sump on emerging from the chute.
    for k in [-1., 1.] {
        let a = start + X * (4.107 * k) - Z * 0.642;
        let c = rack + X * (3.451 * k) + Z * 2.938;
        for p in [a, c] {
            let tip = p.with_y(36.565);
            girder(b, tip, p.with_y(-15.136), 0.33, 0.311, Mat::Wood, WHITE);
            let l = p.with_y(28.953);
            lamp_housing(b, l - X * k * 0.475, k > 0.);
            let cap = tip - Y * 1.196 - X * 2.274 * k;
            girder(b, l - Y * 1.214, cap, 0.241, 0.191, Mat::Trim, OXIDE);
            if k > 0. {
                girder(
                    b,
                    tip - Y * 1.162,
                    tip - Y * 1.162 - X * 2. * (p.x - TRACK),
                    0.214,
                    0.173,
                    Mat::Trim,
                    IRON,
                );
            }
            for y in [0.609, 4.687, 10.17] {
                let head = p + Y * y;
                painted(b, Mat::Trim, head, vec3(0.414, 0.144, 0.394), COPPER, 0.044);
            }
        }
        let beam = vec3(TRACK + k * 1.435, 35.072, 18.557);
        girder(
            b,
            beam - Z * 12.771,
            beam + Z * 14.12,
            0.168,
            0.361,
            Mat::Trim,
            OXIDE,
        );
        let a = low + X * k * 3.822;
        for j in 0..5 {
            let p = a + Z * (j as f32 - 2.) * 5.616;
            girder(
                b,
                p.with_y(-16.),
                p + Y * 0.154,
                0.209,
                0.236,
                Mat::Wood,
                LIME,
            );
            if j < 4 {
                girder(
                    b,
                    p - Y * 5.739,
                    p + Z * 5.616 - Y * 0.839,
                    0.177,
                    0.183,
                    Mat::Trim,
                    SLATE,
                );
            }
        }
    }
}
