//! A small collection that belongs only to this house. A found object moves
//! from its hiding place to the same recess in the window on every visit.
use super::*;
const FLAX: Vec3 = vec3(0.913, 0.681, 0.363);
const TEAL: Vec3 = vec3(0.088, 0.494, 0.518);

pub(crate) fn sill(k: usize) -> Vec3 {
    vec3(4.286 + k as f32 * 0.621, 1.451, 9.243)
}

fn leaf(g: &mut Buf, p: Vec3, up: Vec3, side: Vec3) {
    for n in [-1., 1.] {
        let normal = up.cross(side).normalize() * n;
        let front = p + normal * 0.004;
        let points = [front - up, front + side, front + up, front - side];
        g.quad(
            points,
            normal,
            [[0., 0.], [0.27, 0.14], [0.55, 0.], [0.21, 0.41]],
            [0.82, 1., 0.94, 0.7],
        )
    }
}
fn tiny(k: usize) -> Model {
    let mut m = Model::new();
    let o = Vec3::ZERO;
    match k {
        0 => {
            let g = part(&mut m, Mat::Wood, BARK);
            ellipse(g, -Y * 0.089, vec3(0.253, 0.079, 0.109), Quat::IDENTITY, 9);
            g.bevel_box(Frame3::at(-Y * 0.051), vec3(0.207, 0.025, 0.092), 0.013);
            g.tube(&[-Y * 0.06, Y * 0.249], 0.013, 0.009, 7);
            for d in [-Z, Z] {
                for (s, tone) in [(-1., RED), (1., CREAM)] {
                    let p = d * 0.013 + X * s * 0.024;
                    let g = part(&mut m, Mat::Cloth, tone);
                    let a = p + Y * (if s < 0. { 0.144 } else { 0.231 });
                    g.quad(
                        [a, p, p + X * s * 0.161, a],
                        d,
                        [[0., 0.], [0.13, 0.21], [0.25, 0.12], [0., 0.]],
                        [1., 0.84, 1., 1.],
                    );
                }
            }
        }
        1 => {
            let g = part(&mut m, Mat::Trim, TEAL);
            let q = Quat::from_rotation_z(0.472);
            g.lathe(
                Frame3 { at: o, rot: q },
                &[
                    (0., -0.217),
                    (0.126, -0.132),
                    (0.172, 0.013),
                    (0.127, 0.087),
                    (0., 0.227),
                ],
                6,
                false,
            );
            ring(part(&mut m, Mat::Gold, BRASS), o, q * Y, 0.172, 0.016, 10);
            for d in [-Z, Z] {
                ellipse(
                    part(&mut m, Mat::Glow, MINT),
                    q * vec3(0., 0.053, d.z * 0.151),
                    vec3(0.039, 0.036, 0.021),
                    q,
                    6,
                );
            }
        }
        2 => {
            let g = part(&mut m, Mat::Gold, FLAX);
            let f = Frame3 {
                at: o,
                rot: Quat::from_rotation_x(FRAC_PI_2),
            };
            g.cylinder(f, 0.171, 0.171, 0.077, 18);
            for d in [Z, -Z] {
                let p = d * 0.036;
                ring(g, p, Z, 0.167, 0.021, 18);
                ring(g, p, Z, 0.112, 0.014, 16);
                for s in [-1., 1.] {
                    for t in [-1., 1.] {
                        ball(g, p + X * s * 0.044 + Y * t * 0.044, 0.028);
                    }
                }
            }
            for d in [Z, -Z] {
                for s in [-1., 1.] {
                    let p = d * 0.076 + X * s * 0.044;
                    part(&mut m, Mat::Cloth, BLUE).tube(
                        &[p - Y * 0.063, p + Y * 0.063],
                        0.014,
                        0.014,
                        6,
                    );
                }
            }
        }
        3 => {
            m = gym::bird(INK, RED, Mat::Trim);
            for (_, g) in &mut m {
                for v in &mut g.verts {
                    v.pos = (Vec3::from(v.pos) * 0.452).into();
                }
            }
            ring(
                part(&mut m, Mat::Gold, BRASS),
                Y * 0.011,
                Z,
                0.201,
                0.015,
                13,
            )
        }
        4 => {
            let a = Quat::from_rotation_z(-0.288);
            for (d, tone) in [(1., SAFFRON), (-1., RED)] {
                let x = a * X * (0.174 * d);
                let y = a * Y * 0.213;
                for z in [-Z, Z] {
                    let g = part(&mut m, Mat::Cloth, tone);
                    let at = Y * 0.071 + z * 0.015;
                    g.quad(
                        [at + y, at + x, at - y, at + y],
                        z,
                        [[0., 0.], [0.16, 0.2], [0.03, 0.45], [0., 0.]],
                        [1., 0.91, 0.747, 1.],
                    )
                }
            }
            let g = part(&mut m, Mat::Wood, BARK);
            for z in [-Z, Z] {
                let p = Y * 0.071 + z * 0.024;
                g.tube(&[p - a * Y * 0.225, p + a * Y * 0.226], 0.013, 0.009, 6);
                g.tube(&[p - a * X * 0.177, p + a * X * 0.177], 0.011, 0.009, 6);
            }
            g.tube(
                &[
                    vec3(-0.033, -0.11, 0.),
                    vec3(0.076, -0.198, 0.),
                    vec3(0.187, -0.191, 0.),
                ],
                0.008,
                0.008,
                5,
            );
        }
        _ => {
            let g = part(&mut m, Mat::Cloth, SEA);
            g.tube(&[vec3(-0.071, -0.198, 0.), Y * 0.111], 0.017, 0.013, 6);
            leaf(
                g,
                vec3(0.037, -0.071, 0.),
                X * 0.098 + Y * 0.054,
                Y * 0.044 - X * 0.037,
            );
            for j in 0..7 {
                let q = Quat::from_rotation_z(TAU * j as f32 / 7.);
                ellipse(
                    part(&mut m, Mat::Cloth, if j % 2 == 0 { CREAM } else { SAFFRON }),
                    Y * 0.091 + q * Y * 0.101,
                    vec3(0.046, 0.072, 0.036),
                    q,
                    8,
                );
            }
            ball(part(&mut m, Mat::Trim, RED), Y * 0.089, 0.076);
        }
    }
    m
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    let p = vec3(5.838, 0., 9.292);
    let bench = vec3(23.657, 0., -3.685);
    block(
        b,
        Mat::Wood,
        bench + Y * 0.614,
        vec3(1.454, 0.097, 0.501),
        NUT,
    );
    for d in [-1., 1.] {
        let end = bench + X * (1.146 * d);
        block(
            b,
            Mat::Wood,
            end + Y * 0.287,
            vec3(0.105, 0.288, 0.431),
            SEA,
        );
        stud(b, end + Z * 0.441 + Y * 0.386, Z, 0.052)
    }
    block(b, Mat::Wood, p + Y * 0.568, vec3(1.874, 0.597, 0.337), PINE);
    block(
        b,
        Mat::Marble,
        p + Y * 1.117,
        vec3(1.918, 0.077, 0.426),
        LIME,
    );
    for (k, at) in NESTS.into_iter().enumerate() {
        let rest = sill(k);
        let rise = [0.065, 0.013, 0.059, 0.122, 0.04, 0.032][k];
        let q = rest.with_y(0.582) - Z * 0.361;
        trim(b, Mat::Wood, q, vec3(0.259, 0.431, 0.063), SEA);
        stud(b, q + Y * 0.277 - Z * 0.065, -Z, 0.035);
        turn(
            b,
            Mat::Wood,
            BARK,
            rest,
            &[(0., -0.272), (0.274, -0.261), (0.249, -0.227), (0., -0.219)],
            13,
        );
        hoop(b, rest - Y * 0.226, Y, 0.238, 0.014, Mat::Gold, FLAX);
        h.pair(b, tiny(k), at, rest - Y * rise, k);
        // A small travelling light under the object, visible even in shade.
        let mut ringlet = Model::new();
        ring(
            part(&mut ringlet, Mat::Gold, BRASS),
            Vec3::ZERO,
            Y,
            0.304,
            0.015,
            16,
        );
        for j in 0..6 {
            let p = yaw_dir(TAU * j as f32 / 6.) * 0.312;
            ball(part(&mut ringlet, Mat::Glow, CREAM), p, 0.026);
        }
        h.put(b, ringlet, at - Y * 0.288, Motion::Keepsake(k));
    }
    lamp(
        b,
        p + Y * 1.973 - Z * 1.174,
        vec3(2.089, 1.591, 0.932),
        3.21,
    );
}
