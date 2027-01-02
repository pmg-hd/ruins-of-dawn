//! The day watch used the west stair. The falconer crossed the well
//! directly, hanging from the bronze jesses and climbing the trellis.
//! Both paths can be reversed without unlocking the cable carriage.
use super::*;
use livery::{ivy, lantern, pennon, standard};
use masonry::{flight, ladder, plinth};
use towers::{bay, crenels, tower};

pub(super) const TURN: Vec3 = vec3(-6., 32.5, 96.5);
pub(super) const FOLD: Vec3 = vec3(-23., 32.5, 105.13);
pub(super) const CREST: Vec3 = vec3(-9.62, 41., 105.13);
const JESS: Vec3 = vec3(0., 32.5, 106.7);
const BOTTOM: f32 = 26.28;

// Gilded oak over an iron crossbar. The ring hangs from the bird's
// feet. The front silhouette is also the emblem on the upper grille.
fn merlin(b: &mut Builder, hook: Vec3) {
    let breast = hook + Y * 2.63;
    let mut bird = Buf {
        tint: IVORY,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let crown = breast + Y * 0.721 - Z * 0.561;
    let tail = breast + Z * 1.855 - Y * 0.513;
    let bill = crown - Z * 0.471;
    bird.tube(
        &[
            breast - Z * 0.412 + Y * 0.364,
            breast,
            breast + Z * 1.087 - Y * 0.537,
            tail,
        ],
        0.854,
        0.294,
        12,
    );
    // A rounded pommel closes the tail above the hook.
    ball(&mut bird, tail, 0.318);
    ball(&mut bird, crown, 0.621);
    gold.tube(
        &[
            bill,
            bill - Z * 0.375 - Y * 0.061,
            bill - Z * 0.463 - Y * 0.328,
        ],
        0.223,
        0.026,
        9,
    );
    for k in [-1., 1.] {
        let side = X * k;
        let eye = crown + side * 0.374 - Z * 0.451;
        ball(b.buf(Mat::Trim, crown), eye, 0.163);
        ball(b.buf(Mat::Ember, crown), eye - Z * 0.096, 0.084);
        gold.tube(
            &[
                eye - side * 0.138 + Y * 0.113 - Z * 0.125,
                eye + Y * 0.202 + side * 0.196 + Z * 0.062,
            ],
            0.064,
            0.117,
            8,
        );
        let start = breast + side * 0.562;
        let elbow = start + side * 1.778 + Y * 1.221;
        // Cap the open tips so the wings can also be used as a perch.
        let tip = elbow + side * 1.396 + Y * 0.314;
        ball(&mut bird, tip, 0.252);
        bird.tube(&[start, elbow, tip], 0.488, 0.244, 9);
        for i in 0..9 {
            let u = i as f32 / 8.;
            let a = start.lerp(elbow, u) + Z * 0.106 - Y * 0.061;
            let c = a + side * (0.824 + 1.306 * u) - Y * (1.068 - 1.673 * u) + Z * (1.631 - u);
            let mid = a.lerp(c, 0.64) - Y * 0.152;
            bird.tube(&[a, mid, c], 0.281, 0.031, 7);
            gold.tube(&[mid - Z * 0.113, c - Z * 0.062], 0.121, 0.024, 7);
        }
        let claw = hook + side * 0.198 + Y * 1.616;
        gold.tube(
            &[breast + side * 0.292, claw + side * 0.176 + Y * 0.346, claw],
            0.173,
            0.107,
            7,
        );
        for i in [-1., 0., 1.] {
            let p = claw + side * i * 0.103;
            gold.tube(
                &[p + Y * 0.074, p - Z * 0.189, p - Z * 0.146 - Y * 0.186],
                0.082,
                0.043,
                6,
            );
        }
    }
    cast(b, Mat::Gold, breast, &bird);
    // The gilding traces the sculpture. Only the oak under it is load bearing.
    b.buf(Mat::Trim, breast).append(&gold, Mat4::IDENTITY);
    let yoke = hook + Y * 1.633;
    girder(
        b,
        yoke - X * 4.352,
        yoke + X * 4.352,
        0.248,
        0.192,
        Mat::Wood,
        INK,
    );
    b.grapple_facing(hook, 5.5, yoke, Z);
    lamp(
        b,
        breast - Y * 0.617 - Z * 1.342,
        vec3(1.178, 0.74, 0.338),
        7.651,
    );
}

fn jesses(b: &mut Builder) {
    let near = JESS - Z * 5.2;
    let far = JESS + Z * 5.2;
    let well = JESS.with_y(BOTTOM);
    plinth(b, well, 4.373, 5.216, Mat::Stone);
    plinth(b, far + Z * 2.05, 4.291, 2.05, Mat::Paving);
    for (p, d) in [(near, Z), (far, -Z)] {
        ladder(b, p + d * 0.248, d, JESS.y - BOTTOM, 1.541);
    }
    b.leg(Move::Swing, near - Z * 0.34, far + Z * 0.34);
    let hook = JESS + Y * 7.7;
    merlin(b, hook);
    for k in [-1., 1.] {
        let post = hook + X * 4.137 * k;
        tube(
            b,
            post.with_y(BOTTOM - 0.157),
            post + Y * 3.44,
            0.341,
            Mat::Wood,
            IVORY,
        );
        for y in [-7.916, -3.87, 0.871, 2.09] {
            let q = post + Y * y;
            tube(b, q, q + Y * 0.167, 0.397, Mat::Trim, BRASS);
        }
        let tip = post + Y * 3.369;
        ball(b.buf(Mat::Gold, tip), tip, 0.398);
        girder(
            b,
            post - Y * 1.413,
            hook + Y * 1.638 + X * k * 1.922,
            0.187,
            0.214,
            Mat::Wood,
            STORM,
        );
        let p = far + X * 3.139 * k + Z * 3.64;
        tube(b, p - Y * 0.243, p + Y * 8.329, 0.511, Mat::Marble, IVORY);
        ivy(b, p + Y * 8.13 - Z * 0.48, -Z, 0.73, 1.993);
        lantern(b, p + Y * 2.831 - Z * 0.709, true);
    }
    // An exposed bay of a living trellis in the lower face of the arch.
    let trellis = vec3(0., 36.75, 115.764);
    solid(
        b,
        Mat::Wood,
        trellis + Z * 0.147,
        vec3(2.285, 4.266, 0.148),
        IVORY,
    );
    b.vines(trellis, -Z, 2.19, 4.25, true);
}

// The second flight rides across the face of the well. Below the
// fractured rampart there is a catch platform and a pair of iron ladders.
fn watch(b: &mut Builder) {
    let rampart = vec3(-7., 41., 105.05);
    let landing = vec3(-7., 41., 113.975);
    flight(b, FOLD, CREST, 6.98);
    slab(b, rampart, 2.62, 3.5, 0.761, Mat::PavingDeep);
    let alcove = rampart.with_y(32.5);
    plinth(b, alcove, 2.61, 3.55, Mat::Paving);
    // Look through the falconer's shelter at the far end of the first flight.
    bay(b, alcove - Z * 2.613, -Z, 4.883, 2.975, 7.87, 0.);
    bay(b, alcove + Z * 2.692, Z, 4.883, 3.091, 7.89, 1.219);
    let shade = alcove + Y * 4.13;
    solid(
        b,
        Mat::StoneDeep,
        shade - X * 2.207,
        vec3(0.289, 4.358, 3.049),
        IVORY,
    );
    livery::sconce(b, shade - X * 1.336, X, false);
    b.inscription(alcove - X * 1.87, X, "reading.eyrie");
    for i in [-1., 1.] {
        let side = alcove + Z * 0.091 + X * 2.383 * i;
        girder(
            b,
            side + Y * 7.433 - Z * 3.389,
            side + Y * 7.433 + Z * 3.389,
            0.306,
            0.338,
            Mat::Wood,
            STORM,
        );
    }
    plinth(b, landing, 2.62, 2.025, Mat::PavingDeep);
    let a = rampart + Z * 3.5;
    let c = landing - Z * 2.025;
    let nest = (a + c) * 0.5 - Y * 6.192;
    plinth(b, nest, 2.62, 1.721, Mat::Wood);
    for (p, d) in [(a, Z), (c, -Z)] {
        ladder(b, p + d * 0.223, d, 6.192, 1.273);
        for k in [-1., 1.] {
            let q = p + X * 2.301 * k - d * 0.436;
            tube(b, q - Y * 0.402, q + Y * 0.731, 0.189, Mat::Stone, IVORY);
            lantern(b, q + Y * 0.811, true);
        }
    }
    b.leg(Move::Jump, a - Z * 0.035, c + Z * 0.035);
    b.leg(Move::Walk, nest - X, nest + X);
    let step = vec3(-26.29, 32.5, 105.101);
    plinth(b, step, 3.29, 3.601, Mat::Paving);
    tower(b, step - X * 8.892 + Z * 8.88, 4.269, 16.212, true, 2);
    let side = step - X * 2.793;
    bay(b, side, X, 9.284, 4.897, 12.812, 1.123);
    ivy(b, side + Y * 10.863 - X * 0.787 + Z * 2.91, -X, 1.622, 8.64);
    let roof = step + Y * 10.729 - Z * 1.984;
    super::courts::roof(b, roof, Z, 4.146, 7.34, 3.61);
    let column = step + X * 2.697 + Y * 0.04 - Z * 3.686;
    tube(
        b,
        column - Y * 1.015,
        column + Y * 10.79,
        0.514,
        Mat::Marble,
        IVORY,
    );
    for h in [0.422, 7.82, 9.932] {
        let q = column + Y * h;
        tube(
            b,
            q - Y * 0.306,
            q + Y * 0.217,
            0.749,
            Mat::StoneDeep,
            IVORY,
        );
    }
    let veil = column + Y * 9.329 - Z * 0.623;
    standard(b, veil, -Z, 1.476, 6.321, 2);
    let q = step + Z * 3.213;
    crenels(b, q, Z, 6.57);
    pennon(b, roof + Y * 3.608 + Z * 6.626, 6.47, LAKE);
    // A narrow slit overlooking the blue stairs and a guard at the turn.
    let post = vec3(-15.84, 32.5, 97.17);
    bay(b, post, Z, 11.667, 7.43, 10.263, 1.212);
    // The parapet has a square drip course over the chamfer of the
    // arched wall. A landing at either end rests on a visible cap.
    solid(
        b,
        Mat::Stone,
        post + Y * 10.462,
        vec3(5.961, 0.181, 0.953),
        IVORY,
    );
    for i in [-1., 1.] {
        let bracket = post + Y * 5.64 + X * 4.461 * i + Z * 1.061;
        lantern(b, bracket, false);
    }
    let x = vec3(-25.961, 32.5, 99.745);
    let z = vec3(-11.411, 32.5, 99.745);
    b.sentry(SpawnKind::Sentinel, x, 213, Watch::Round(x, z));
    b.trigger(
        Aabb::around(vec3(-19., 33.4, 100.), vec3(11.392, 5.712, 9.344)),
        Action::Wake(213),
    );
}
pub(super) fn build(b: &mut Builder, inlet: Vec3) {
    flight(b, inlet, TURN, 6.98);
    plinth(b, vec3(-12.64, 32.5, 99.), 16.94, 2.5, Mat::Paving);
    // Leave enough space behind the launch for a wide view of the
    // suspended jesses. Any manual look input has priority over the drift.
    plinth(b, vec3(0.955, 32.5, 94.044), 3.062, 2.456, Mat::PavingDeep);
    crenels(b, vec3(0.955, 32.5, 91.853), -Z, 5.986);
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(-3.86, 32.26, 96.509),
        max: vec3(4.109, 35.162, 102.53),
        dir: vec3(0., 0.151, 1.),
        dist: 6.78,
        fov: 1.328,
    });
    watch(b);
    jesses(b);
}
