//! The swallows' circuit follows the old drying racks. Each turn has
//! a physical inlay. The lap clock adds a moving bird to just the next one.
use super::*;
pub(crate) const START: Vec3 = vec3(-26.83, 0.237, -5.535);
const RUN: f32 = START.x;
const SWING: f32 = -36.3;

#[derive(Clone, Copy)]
pub(crate) struct Landing {
    pub at: Vec3,
    pub zone: Vec3,
    pub dir: Vec3,
}

const fn point(x: f32, y: f32, z: f32, w: f32, d: f32, dir: Vec3) -> Landing {
    Landing {
        at: vec3(x, y, z),
        zone: vec3(w, 0.235, d),
        dir,
    }
}
pub(crate) const GATES: [Landing; 8] = [
    point(RUN, 0.727, -12.62, 1.971, 1.192, Vec3::NEG_Z),
    point(RUN, 0.727, -16.542, 2.017, 1.51, Vec3::NEG_X),
    point(-32.152, 2.965, -16.542, 1.742, 1.541, Vec3::NEG_X),
    point(SWING, 2.965, -15.377, 1.72, 2.446, Z),
    point(SWING, 3.143, -5.224, 2.179, 2.532, Z),
    point(SWING, 3.181, 10.677, 2.348, 2.764, Z),
    point(-29.21, 2.851, 17.596, 2.563, 2.241, Vec3::NEG_Z),
    point(RUN, 0., 0., 1.862, 1.649, Vec3::NEG_Z),
];
pub(crate) const STAGES: usize = GATES.len();
pub(crate) const NESTS: [Vec3; 6] = [
    vec3(23.67, 1.12, -3.498),
    vec3(12.5, -4.041, 22.),
    vec3(-6.926, 2.276, 24.571),
    vec3(-29.572, 3.529, 18.506),
    vec3(46.5, 0.61, 11.9),
    vec3(-12.741, 0.947, -25.243),
];
const SAKE: Vec3 = vec3(0.754, 0.174, 0.097);

fn arrows(b: &mut Builder, p: Vec3, dir: Vec3) {
    let side = Y.cross(dir);
    for n in [-1., 1.] {
        for (j, z) in [0., 0.409, 0.814].into_iter().enumerate() {
            let a = p + dir * (z - 0.378) + side * 1.039 * n + Y * 0.031;
            let d = dir * 0.248;
            let u = n * side * 0.219;
            let mut g = Buf {
                tint: if j == 2 { SAFFRON } else { LIME },
                ..Default::default()
            };
            g.quad(
                [a - u, a + d, a + u, a + d * 0.328],
                Y,
                [[0., 0.], [0.1, 0.1], [0.2, 0.], [0.1, 0.029]],
                [1.; 4],
            );
            b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY)
        }
    }
}
fn bell(b: &mut Builder, p: Vec3) {
    let f = p + Y * 1.714;
    block(b, Mat::Wood, p + Y * 0.941, vec3(0.147, 1.035, 0.157), PINE);
    trim(b, Mat::Wood, f + X * 0.272, vec3(0.546, 0.097, 0.14), SEA);
    let at = f + X * 0.512 - Y * 0.51;
    round(b, at - Y * 0.135, 0.216, 0.443, Surface::Wood);
    rod(b, Mat::Trim, at, at + Y * 0.498, 0.03, INK);
    turn(
        b,
        Mat::Gold,
        SAFFRON,
        at,
        &[
            (0., 0.),
            (0.247, -0.084),
            (0.221, -0.015),
            (0.147, 0.221),
            (0.081, 0.287),
            (0., 0.319),
        ],
        13,
    );
    hoop(b, at - Y * 0.098, Y, 0.229, 0.026, Mat::Gold, BRASS);
    stud(b, at - Y * 0.139, -Y, 0.065);
    stud(b, f + Z * 0.155, Z, 0.105);
}

fn rack(b: &mut Builder, x: f32, z: f32, y: f32, rx: f32, rz: f32, paint: Vec3) {
    let top = vec3(x, y, z);
    let rim = vec3(rx, 0., rz);
    arbour::edge(b, top, rx, rz, paint);
    floor(b, top - rim - Y * 0.349, top + rim, Mat::Wood, NUT);
    for e in [-1., 1.] {
        for (v, span, r) in [(X * e, Z * rz, rx), (Z * e, X * rx, rz)] {
            let edge = top + v * (r - 0.016);
            trim(
                b,
                Mat::Wood,
                edge - Y * 0.194,
                span * 0.982 + Y * 0.114 + v.abs() * 0.067,
                paint,
            );
            if y > 1.2 {
                trim(
                    b,
                    Mat::Gold,
                    edge - Y * 0.124 + v * 0.069,
                    span * 0.937 + Y * 0.019 + v.abs() * 0.018,
                    BRASS,
                )
            }
        }
        for j in [-1., 1.] {
            let q = top + vec3(e * (rx - 0.352), -y, j * (rz - 0.321));
            block(
                b,
                Mat::Wood,
                q + Y * (0.5 * y - 0.226),
                vec3(0.204, 0.5 * y + 0.013, 0.208),
                BARK,
            );
            block(
                b,
                Mat::Stone,
                q + Y * 0.061,
                vec3(0.319, 0.294, 0.311),
                LIME,
            );
            if y > 1.7 {
                let a = q + Y * (y - 0.372);
                for d in [X * e, Z * j] {
                    girder(
                        b,
                        a - d * 0.989,
                        a - Y * 1.026,
                        0.121,
                        0.108,
                        Mat::Wood,
                        paint,
                    );
                }
                trim(
                    b,
                    Mat::Wood,
                    a - Y * 1.197,
                    vec3(0.223, 0.114, 0.231),
                    paint,
                );
            }
        }
    }
}

fn low(b: &mut Builder) {
    let p = vec3(RUN, 0.727, -14.118);
    for side in [-1., 1.] {
        let q = p + X * (side * 1.815);
        block(b, Mat::Wood, q + Y * 0.822, vec3(0.175, 0.875, 0.407), SEA);
        for z in [-0.314, 0.314] {
            stud(b, q + Z * z * 1.28 + Y * 1.211, Z * z.signum(), 0.094)
        }
    }
    block(b, Mat::Wood, p + Y * 1.448, vec3(2.167, 0.154, 0.324), SAKE);
    trim(b, Mat::Trim, p + Y * 1.579, vec3(1.972, 0.061, 0.456), LIME);
    for i in -3..=3 {
        for a in [-1., 1.] {
            angled(
                b,
                Mat::Cloth,
                p + Z * 0.367 + X * (i as f32 * 0.419 + 0.092 * a) + Z * (0.014 * a) + Y * 1.437,
                vec3(0.117, 0.039, 0.021),
                Quat::from_rotation_z(a * 0.691),
                CREAM,
                0.007,
            )
        }
    }
}

fn uprights(b: &mut Builder, z: f32, top: f32, w: f32, arch: bool) {
    let center = vec3(SWING, top, z);
    for s in [-1., 1.] {
        let q = center + X * w * s;
        block(
            b,
            Mat::Wood,
            q - Y * top * 0.5,
            vec3(0.235, top * 0.5 + 0.137, 0.263),
            BARK,
        );
        block(
            b,
            Mat::Marble,
            q.with_y(0.419),
            vec3(0.393, 0.643, 0.481),
            LIME,
        );
        for y in [1.015, top - 1.416, top - 0.233] {
            trim(b, Mat::Trim, q.with_y(y), vec3(0.298, 0.102, 0.311), SEA);
            stud(b, q.with_y(y) - Z * 0.312, -Z, 0.069);
        }
        turn(
            b,
            Mat::Trim,
            SEA,
            q,
            &[(0.379, 0.104), (0.313, 0.226), (0.184, 0.371), (0., 0.801)],
            8,
        );
        for d in [-1., 1.] {
            let a = q.with_y(0.071) + Z * (1.706 * d);
            girder(b, a, q.with_y(2.908), 0.133, 0.149, Mat::Wood, SEA);
            block(b, Mat::Marble, a, vec3(0.273, 0.387, 0.291), LIME);
        }
        if arch {
            girder(
                b,
                q - Y * 1.959,
                q - X * s * 1.817,
                0.153,
                0.167,
                Mat::Wood,
                PINE,
            );
        }
    }
    if arch {
        block(
            b,
            Mat::Wood,
            center - Y * 0.213,
            vec3(w + 0.471, 0.249, 0.368),
            NUT,
        );
        trim(
            b,
            Mat::Wood,
            center + Y * 0.025,
            vec3(w + 0.589, 0.098, 0.421),
            SEA,
        );
    }
}

pub(super) fn bird(body: Vec3, tips: Vec3, mat: Mat) -> Model {
    let mut m = Model::new();
    let q = Quat::IDENTITY;
    ellipse(
        part(&mut m, mat, body),
        Vec3::ZERO,
        vec3(0.069, 0.077, 0.214),
        q,
        10,
    );
    ellipse(
        part(&mut m, mat, tips),
        Z * 0.152 + Y * 0.03,
        vec3(0.083, 0.086, 0.101),
        q,
        8,
    );
    part(&mut m, Mat::Gold, CLAY).tube(
        &[Z * 0.236 + Y * 0.023, Z * 0.317 + Y * 0.017],
        0.033,
        0.001,
        7,
    );
    for s in [-1., 1.] {
        let rim = vec3(0.289 * s, 0.132, 0.031);
        let g = part(&mut m, mat, body);
        g.tube(&[Z * 0.043, rim], 0.093, 0.07, 6);
        g.tube(&[rim, vec3(0.592 * s, 0.245, -0.263)], 0.073, 0.003, 5);
        g.tube(
            &[-Z * 0.118, vec3(0.127 * s, 0.076, -0.431)],
            0.057,
            0.004,
            5,
        );
        part(&mut m, mat, tips).tube(&[rim, vec3(0.521 * s, 0.256, -0.172)], 0.051, 0.006, 6);
    }
    m
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    floor(
        b,
        vec3(-28.873, -0.244, -8.897),
        vec3(-24.766, START.y, -3.536),
        Mat::Marble,
        LIME,
    );
    let p = START;
    for (r, w, c) in [
        (1.425, 0.037, SEA),
        (1.283, 0.066, BLUE),
        (0.743, 0.042, SAKE),
    ] {
        hoop(b, p + Y * 0.026, Y, r, w, Mat::Cloth, c);
    }
    arrows(b, START - Z * 2.246, -Z);
    bell(b, p - X * 2.132);
    rack(b, RUN, -14.861, 0.727, 2.135, 3.231, RED);
    low(b);
    rack(b, -34.483, -16.322, 2.965, 3.983, 1.908, SEA);
    b.ledge(
        vec3(-30.423, 2.916, -18.039),
        vec3(-30.423, 2.916, -14.613),
        X,
        true,
    );
    uprights(b, -11.974, 6.413, 2.212, false);
    b.pole(
        vec3(SWING - 2.158, 5.592, -11.974),
        vec3(SWING + 2.158, 5.592, -11.974),
    );
    rack(b, SWING, -5.186, 3.143, 2.197, 2.631, SAKE);
    uprights(b, 2.514, 12.758, 3.126, true);
    b.grapple(vec3(SWING, 10.843, 2.514), 5.5, vec3(SWING, 12.348, 2.514));
    rack(b, SWING, 10.752, 3.181, 2.433, 2.811, SEA);
    rack(b, -32.629, 17.349, 2.851, 5.932, 2.411, PINE);
    for k in 0..3 {
        let x = SWING + (k as f32 - 1.) * 0.735;
        floor(
            b,
            vec3(x - 0.303, 2.731, 13.432),
            vec3(x + 0.303, 3.052, 15.008),
            Mat::Wood,
            NUT,
        );
    }
    // The last oak allows a jump down or a short mantle from the lawn.
    rack(b, RUN, 10.346, 1.451, 1.861, 1.635, RED);
    floor(
        b,
        vec3(-28.897, -0.19, -2.216),
        vec3(-26., 0., 2.223),
        Mat::Paving,
        LIME,
    );
    for (i, g) in GATES.into_iter().enumerate() {
        arrows(b, g.at, g.dir);
        h.put(
            b,
            bird(SAFFRON, CREAM, Mat::Gold),
            g.at + Y * 1.482,
            Motion::Pennant(i),
        );
    }
    for j in 0..3 {
        h.put(
            b,
            bird(INK, RED, Mat::Trim),
            vec3(-31., 8.751, 14.58) + Y * (0.447 * j as f32),
            Motion::Swallow(0.939 * j as f32),
        )
    }
}
