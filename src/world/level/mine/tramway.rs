//! Ore loading over the incline and separate passenger and freight bays.
//! The two silhouettes on the dispatch lintels show the route choice.
use super::*;
use smith::*;

fn tramway(b: &mut Builder) {
    // A pair of cable hoists suspended over the middle landing.
    let a = A + vec3(-6.571, 5.22, 12.068);
    let c = J + vec3(-6.571, 7.951, -11.721);
    for p in [a, c] {
        for s in [-1., 1.] {
            let q = p + X * 1.884 * s;
            girder(
                b,
                q.with_y(-13.64),
                q + Y * 0.712,
                0.269,
                0.304,
                Mat::Wood,
                WHITE,
            );
            girder(
                b,
                q - Y * 2.347,
                q - X * 1.692 * s,
                0.193,
                0.177,
                Mat::Trim,
                RED,
            );
            tube(b, q - Y * 0.485, q + Y * 0.04, 0.484, Mat::Trim, TARNISH);
        }
        girder(b, p - X * 2.51, p + X * 2.51, 0.372, 0.241, Mat::Trim, IRON);
        lamp_housing(b, p - X * 1.88 + Y * 1.101, false);
    }
    for k in [-1., 1.] {
        let rail = |t: f32| a.lerp(c, t) + X * 0.41 * k - Y * (3.07 * t * (1. - t));
        rope(b, rail(0.), rail(1.), 0.7675, 0.077);
    }
    for (i, t) in [0.142, 0.455, 0.817].into_iter().enumerate() {
        let joint = a.lerp(c, t) - Y * (3.07 * t * (1. - t));
        let p = joint - Y * 4.651;
        let mut tub = Buf {
            tint: if i == 1 { TARNISH } else { RED },
            ..Default::default()
        };
        tub.lathe(
            Frame3::at(p),
            &[
                (0., 0.),
                (0.774, 0.),
                (1.05, 0.296),
                (1.17, 1.627),
                (1.217, 1.81),
                (1.062, 1.81),
                (0.892, 0.29),
                (0., 0.242),
            ],
            14,
            true,
        );
        cast(b, Mat::Trim, p, &tub);
        let g = b.buf(Mat::Gold, p);
        for (h, r) in [(0.322, 1.041), (1.49, 1.16), (1.682, 1.217)] {
            ring(g, p + Y * h, Y, r, 0.073, 18);
        }
        for sign in [-1., 1.] {
            let ear = p + Y * 1.3 + X * 1.164 * sign;
            tube(b, ear, joint + X * 0.392 * sign, 0.074, Mat::Trim, IRON);
            tube(b, ear - X * 0.166, ear + X * 0.165, 0.202, Mat::Gold, WHITE);
        }
        tube(
            b,
            joint - X * 0.694,
            joint + X * 0.694,
            0.26,
            Mat::Trim,
            IRON,
        );
        if i != 1 {
            strata::geode(b, p + Y * 1.267, 0.986, 312 + i as i32, true);
        }
    }
}

fn loading(b: &mut Builder) {
    let left = L + Z * 1.329;
    let rear = L + Z * 12.782;
    let ridge = rear + Y * 10.626;
    // A saw-tooth shed over the traverser, open to the light at the top.
    for s in [-1., 1.] {
        let foot = left + X * s * 7.114;
        let hip = foot + Y * 5.648;
        let rearhip = rear + X * s * 7.114 + Y * 5.648;
        for p in [hip, rearhip] {
            girder(
                b,
                p - Y * 6.11,
                p + Y * 0.137,
                0.324,
                0.343,
                Mat::Wood,
                WHITE,
            );
            girder(
                b,
                p - Y * 2.437,
                p - X * s * 2.053,
                0.167,
                0.174,
                Mat::Trim,
                RED,
            );
            tube(b, p - Y * 4.16, p - Y * 3.81, 0.532, Mat::Trim, IRON);
        }
        lamp_housing(b, hip - Y * 1.679 - X * 0.695 * s, true);
        girder(
            b,
            hip - Z * 1.12,
            rearhip + Z * 0.937,
            0.297,
            0.252,
            Mat::Trim,
            TARNISH,
        );
        let roof = rearhip - X * 0.356 * s;
        let edge = ridge + X * s * 0.477;
        let length = rear.z - left.z;
        for i in 0..12 {
            let q = Z * (length * ((i as f32 + 0.5) / 12.) - 0.236);
            let mat = if i % 4 == 1 { Mat::Pane } else { Mat::Trim };
            let v = (edge - roof).normalize();
            let rot = Quat::from_mat3(&glam::Mat3::from_cols(Z, v.cross(Z), v));
            let f = Frame3 {
                at: (edge + roof) * 0.5 - q,
                rot,
            };
            let half = vec3(0.462, 0.101, edge.distance(roof) * 0.5);
            b.show_at(mat, f, half, if mat == Mat::Pane { WHITE } else { RED });
            b.hull_at(f, half - Vec3::splat(0.015), Surface::Stone);
        }
        for j in 0..4 {
            let strip = Z * (length * j as f32 / 3.);
            tube(
                b,
                roof - strip - Y * 0.283,
                edge - strip - Y * 0.283,
                0.147,
                Mat::Wood,
                WHITE,
            );
        }
        let stop = rearhip - Y * 1.97;
        tube(
            b,
            stop,
            stop + Z * 7.163 + Y * 5.317,
            0.773,
            Mat::Trim,
            IRON,
        );
    }
    girder(
        b,
        ridge + Z * 0.863,
        ridge - Z * 12.297,
        0.568,
        0.26,
        Mat::Wood,
        WHITE,
    );
    girder(
        b,
        left + vec3(-7.519, 5.711, 0.),
        left + vec3(7.519, 5.711, 0.),
        0.23,
        0.269,
        Mat::Wood,
        WHITE,
    );
    station::badge(b, left + Y * 6.893 - Z * 0.378, 1.204, -Z);
}

fn bay(b: &mut Builder, q: Vec3, cart: bool) {
    let span = if cart { 3.918 } else { 2.853 };
    let top = q + Y * 6.051;
    for s in [-1., 1.] {
        let a = top + Z * span * s;
        girder(
            b,
            a - Y * 6.467,
            a + Y * 0.654,
            0.271,
            0.241,
            Mat::Wood,
            WHITE,
        );
        tube(b, a - Y * 5.985, a - Y * 4.673, 0.437, Mat::Trim, TARNISH);
        girder(
            b,
            a - Y * 2.122,
            a - Z * s * 2.134,
            0.211,
            0.193,
            Mat::Trim,
            IRON,
        );
        lamp_housing(b, a + Y * 1.081, !cart);
        let post = a - Y * 3.176;
        let start = post - X * 0.525;
        tube(b, post, start, 0.112, Mat::Gold, WHITE);
        lamp_housing(b, start, !cart);
    }
    girder(
        b,
        top - Z * (span + 0.765),
        top + Z * (span + 0.765),
        0.321,
        0.286,
        Mat::Trim,
        if cart { RED } else { TARNISH },
    );
    // Leave room for the default camera below the roofline. Both
    // pictograms fit to either side of the hint at the fork.
    let p = top - X * 0.141 - Y * 1.927;
    for s in [-1., 1.] {
        let at = top + Z * s * 0.716;
        tube(b, at, at - Y * 0.846, 0.074, Mat::Gold, WHITE);
    }
    tube(b, p + X * 0.19, p - X * 0.236, 1.388, Mat::Trim, NIGHT);
    let medallion = p - X * 0.263;
    let g = b.buf(Mat::Gold, p);
    ring(g, medallion, X, 1.271, 0.093, 24);
    if cart {
        for s in [-1., 1.] {
            let a = medallion + Z * 0.489 * s - Y * 0.54;
            ring(g, a, X, 0.229, 0.087, 14);
            g.tube(
                &[a + Y * 0.197, medallion + Z * 0.82 * s + Y * 0.499],
                0.097,
                0.098,
                6,
            );
        }
        for (y, z) in [(0.481, 0.898), (0.065, 0.627), (-0.289, 0.621)] {
            let v = medallion + Y * y;
            g.tube(&[v - Z * z, v + Z * z], 0.073, 0.073, 7);
        }
    } else {
        ball(g, medallion + Y * 0.762, 0.181);
        for k in [-1., 1.] {
            g.tube(
                &[
                    medallion + Y * 0.424,
                    medallion - Y * 0.091,
                    medallion + Z * k * 0.509 - Y * 0.772,
                ],
                0.144,
                0.121,
                8,
            );
            g.tube(
                &[
                    medallion + Y * 0.326,
                    medallion + Z * k * 0.553 + Y * (0.162 + 0.269 * k),
                ],
                0.119,
                0.104,
                7,
            );
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    tramway(b);
    loading(b);
    bay(b, N + X * 11.26, true);
    bay(b, N + vec3(11.26, 0., -10.16), false);
}
