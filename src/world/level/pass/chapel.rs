//! Cedar cloister and the settlement cut into the windward cliffs.
use super::*;
use craftwork::{beam, circle, gold, lantern, rod, roof};
use terrain::hash;

fn prayers(b: &mut Builder, left: Vec3, right: Vec3, dip: f32, seed: i32) {
    let dir = (right - left).normalize();
    let n = dir.cross(Y).normalize_or(Z);
    let at = |t: f32| left.lerp(right, t) - Y * (dip * (4. * t * (1. - t)));
    let line: Vec<_> = (0..25).map(|j| at(j as f32 / 24.)).collect();
    b.buf(Mat::Wood, left).tube(&line, 0.038, 0.036, 6);
    let colors = [
        RED,
        BLUE,
        TEAL,
        vec3(0.94, 0.57, 0.09),
        vec3(0.95, 0.89, 0.74),
    ];
    let steps = (left.distance(right) / 1.42) as i32;
    for i in 0..steps {
        let color = colors[(i as usize + seed as usize) % colors.len()];
        let h = 1.12 + 0.89 * hash(i, 3, seed);
        let strip = |u: f32, v: f32| {
            at((i as f32 + 0.052 + u * 0.812) / steps as f32) - Y * h * v
                + n * v * (0.41 + 0.31 * (u * 6.47 + v * 1.73 + i as f32).sin())
                + X * 0.31 * v
        };
        let g = b.buf(Mat::Cloth, left);
        g.tint = color;
        g.surface(5, 5, strip);
        g.tint = Vec3::ONE;
        let centre = strip(0.5, 0.4);
        let shape = |j: usize| [Y, dir, -Y, -dir, Y][j] * if j % 2 == 0 { 0.26 } else { 0.16 };
        let motif = [0, 1, 2, 3, 4].map(|j| centre + shape(j) - n * 0.16);
        b.buf(Mat::Trim, centre).tube(&motif, 0.038, 0.034, 5);
    }
}
fn hall(b: &mut Builder, p: Vec3, w: f32, d: f32, h: f32, paint: Vec3, tier: bool) {
    let floor = p - Y * 3.56;
    let head = p + Y * h;
    b.show_tinted(
        Mat::Plaster,
        floor - X * w - Z * d,
        head + X * w + Z * d,
        vec3(0.95, 0.86, 0.79),
    );
    // Dry-stone courses widen into the uneven rock below the town.
    let ankle = p.with_y(-36.);
    for k in [-1., 1.] {
        for (s, n, l, r) in [(X, Z * k, w, d), (Z, X * k, d, w)] {
            let g = b.buf(Mat::Rock, floor);
            g.tint = vec3(0.78, 0.87, 0.94);
            g.surface(8, 11, |u, v| {
                let t = if s.cross(Y).dot(n) > 0. { u } else { 1. - u };
                let lip = n * (r + 0.2) + s * (l + 0.2) * (t * 2. - 1.);
                ankle.lerp(floor + Y * 1.37, v) + lip * (1. + 0.33 * (1. - v))
            });
            g.tint = Vec3::ONE;
            let rail = p + n * (r + 0.53) - Y * 2.63;
            rod(
                b,
                rail - s * (l + 0.43),
                rail + s * (l + 0.43),
                0.241,
                Mat::Wood,
                CEDAR,
            );
            for j in -2..=2 {
                let toe = rail + s * (j as f32 * l * 0.415);
                let low = toe - Y * 8.3;
                rod(b, low, toe + n * 0.41, 0.38, Mat::StoneDeep, Vec3::ONE);
                rod(
                    b,
                    toe - Y * 1.45,
                    toe + n * 0.43 + Y * 2.17,
                    0.19,
                    Mat::Wood,
                    RED,
                );
            }
        }
    }
    for y in [-0.48, h - 1.63, h - 0.36] {
        let c = p + Y * y;
        b.show_at(
            Mat::Wood,
            Frame3::at(c),
            vec3(w + 0.28, 0.41, d + 0.28),
            paint,
        );
    }
    for k in [-1., 1.] {
        for (s, n, len, gap) in [(X, Z * k, w, d), (Z, X * k, d, w)] {
            let pane = p + n * (gap + 0.08) + Y * (h * 0.42);
            let count = (len / 1.63) as i32;
            let near = |point: Vec3, half: Vec3, tint: Vec3, mat: Mat, b: &mut Builder| {
                b.show_at(mat, Frame3::yaw(point, dir_yaw(n)), half, tint);
            };
            let shutter = if hash(w as i32, h as i32, p.x as i32) > 0.54 {
                RED
            } else {
                TEAL
            };
            // Half-lap the lintels at the corners of the building.
            let lap = if s == Z { 0.079 } else { 0. };
            let upper = pane + Y * (1.73 + lap);
            let sill = pane - Y * (1.7 + lap);
            near(
                upper + n * 0.39,
                vec3(len + 0.31, 0.21, 0.68),
                shutter,
                Mat::Wood,
                b,
            );
            near(
                sill + n * 0.32,
                vec3(len + 0.51, 0.14, 0.63),
                CEDAR,
                Mat::Wood,
                b,
            );
            for i in -count + 1..count {
                let point = pane + s * (1.59 * i as f32);
                let id = (p.x + p.z) as i32;
                let lit = hash(i, id, p.y as i32) > 0.31;
                near(point, vec3(0.76, 1.62, 0.21), CEDAR, Mat::Wood, b);
                if lit {
                    near(
                        point + n * 0.24,
                        vec3(0.56, 1.38, 0.061),
                        Vec3::ONE,
                        Mat::Pane,
                        b,
                    );
                    near(
                        point + n * 0.37,
                        vec3(0.044, 1.39, 0.079),
                        CEDAR,
                        Mat::Wood,
                        b,
                    );
                    for y in [-0.39, 0.41, 1.04] {
                        near(
                            point + n * 0.42 + Y * y,
                            vec3(0.58, 0.057, 0.073),
                            CEDAR,
                            Mat::Wood,
                            b,
                        );
                    }
                } else {
                    near(
                        point + n * 0.25,
                        vec3(0.58, 1.38, 0.09),
                        shutter,
                        Mat::Wood,
                        b,
                    );
                    for y in [-0.94, 0.81] {
                        near(
                            point + n * 0.36 + Y * y,
                            vec3(0.66, 0.072, 0.11),
                            Vec3::ONE,
                            Mat::Gold,
                            b,
                        );
                    }
                }
                if i % 3 == 0 {
                    let foot = pane + s * (1.59 * i as f32 + 0.78) + n * 0.41;
                    near(foot - Y * 4., vec3(0.15, 8., 0.13), RED, Mat::Wood, b);
                    let y = p.y + h * 0.42 - 1.69;
                    let toe = foot.with_y(y) - Y * 1.38;
                    rod(b, toe, foot.with_y(y) + n * 0.57, 0.214, Mat::Wood, paint);
                    if i % 2 == 0 {
                        let q = upper + s * (1.59 * i as f32 + 0.78) + n * 1.28;
                        rod(b, q, q - Y * 0.79, 0.041, Mat::Trim, Vec3::ONE);
                        lantern(b, q - Y * 1.11, 0.64, false);
                    }
                }
            }
            for z in -1..=0 {
                let scale = hash(p.x as i32, z, count);
                let q = pane + n * 0.09 - Y * (5. + 1.82 * z as f32);
                near(
                    q,
                    vec3(len * 0.981, 0.62, 0.23),
                    vec3(0.69, 0.68, 0.67) * (0.89 + scale * 0.21),
                    Mat::StoneDeep,
                    b,
                );
            }
        }
    }
    roof(b, head + Y * 0.39, w + 2.1, d + 2.06, 3.93, paint);
    if tier {
        let c = head + Y * 4.36;
        b.show_at(
            Mat::Wood,
            Frame3::at(c),
            vec3(w * 0.66, 3.29, d * 0.64),
            RED,
        );
        roof(
            b,
            c + Y * 3.01,
            w * 0.82 + 1.17,
            d * 0.77 + 1.58,
            4.21,
            TEAL,
        );
    }
}
fn gate(b: &mut Builder, c: Vec3, w: f32, height: f32, color: Vec3) {
    let top = c + Y * height;
    for k in [-1., 1.] {
        let a = c + X * k * w;
        let head = a + Y * height;
        beam(b, a - Y * 11., head + Y * 0.57, 0.59, RED);
        for h in [0.38, 1.12, height - 1.67, height - 0.44] {
            let q = a + Y * h;
            gold(b, q, q + Y * 0.23, 0.69);
        }
        for s in [-1., 1.] {
            beam(b, head - Y * 2.37, head + X * s * 2.08, 0.33, color);
            let out = head + Z * s * 2.4 - X * k * 0.64;
            beam(b, head, out, 0.24, RED);
            rod(b, out, out - Y * 1.93, 0.071, Mat::Wood, CEDAR);
            lantern(b, out - Y * 2.07, 0.81, s < 0.);
        }
    }
    beam(b, top - X * (w + 2.12), top + X * (w + 2.12), 0.42, RED);
    roof(b, top + Y * 0.58, w + 2.77, 4.13, 2.67, color);
    let sigil = top - Y * 1.21 - Z * 0.22;
    circle(b.buf(Mat::Gold, sigil), sigil, Z, 1.12, 0.157, 24);
    for i in 0..8 {
        let spoke = Quat::from_rotation_z(i as f32 * PI / 4.) * Y;
        gold(b, sigil + spoke * 0.51, sigil + spoke * 1.29, 0.114);
    }
    b.buf(Mat::Ember, sigil)
        .tube(&[sigil - Z * 0.36, sigil + Z * 0.14], 0.434, 0.441, 12);
}
pub(super) fn build(b: &mut Builder) {
    gate(b, A + Z * 8.21, 5.61, 8.14, BLUE);
    gate(b, B - Z * 9.26, 5.12, 8.93, TEAL);
    gate(b, F - Z * 7.11, 6.67, 9.12, RED);
    for (i, (x, y, z, w, d, h, paint, tier)) in [
        (-22.96, 9., -42., 6.14, 9., 8.21, TEAL, true),
        (23., 4., -51., 7.24, 6.48, 8.21, RED, false),
        (-22., 10., -23., 9., 7.82, 8.65, BLUE, true),
        (24., 9., -16., 7., 7., 9.14, RED, false),
        (-66., 23., -45., 9.34, 6.12, 10.21, RED, false),
        (-85.53, 22., 4., 5.41, 11.42, 8.32, TEAL, true),
        (87., 21., -6., 5.91, 12.11, 9.71, BLUE, true),
        (40., 11., -24., 6.87, 6.84, 9.7, TEAL, false),
        (-96., 26., 118.76, 5.32, 7.72, 11.37, RED, true),
        (89., 24., 122., 10., 7., 15.23, BLUE, false),
        (24., 37., 152., 6.78, 8.23, 9.35, RED, true),
        (-25., 30.21, 136.17, 6.72, 10.82, 10.58, BLUE, false),
        (-60., 36., 196., 9., 4.66, 10.14, RED, false),
        (39., 43., 194., 8.24, 5.17, 11.88, TEAL, true),
    ]
    .into_iter()
    .enumerate()
    {
        hall(b, vec3(x, y, z), w, d, h, paint, tier);
        if i == 0 {
            prayers(b, vec3(x, y + h + 4.3, z), vec3(22., 14.32, -52.), 3.73, 66);
        }
    }
    for (i, (p, q, h)) in [
        (A + vec3(-8.91, 9., -0.21), A + vec3(8.23, 7.81, 3.64), 2.26),
        (vec3(-21., 28., -16.), vec3(24., 20., -16.), 5.13),
        (vec3(-85.7, 36.9, -6.4), vec3(-31., 33.41, -16.9), 4.71),
        (vec3(84., 37., -8.), vec3(43., 22., -17.), 3.63),
        (vec3(-26., 46.74, 128.), vec3(23., 54.41, 154.), 4.71),
        (vec3(43., 61., 187.), vec3(74., 66., 189.), 4.14),
    ]
    .into_iter()
    .enumerate()
    {
        prayers(b, p, q, h, 31 + i as i32);
        if i == 0 {
            for v in [p, q] {
                beam(b, v.with_y(3.), v + Y * 0.46, 0.128, CEDAR);
            }
        }
    }
    for i in 0..5 {
        let c = vec3(0., 17., 26.4 + 4.86 * i as f32);
        for k in [-1., 1.] {
            let root = c + X * 3.18 * k;
            beam(b, root - Y * 21., root + Y * 6.42, 0.29, RED);
            beam(
                b,
                root + Y * 4.,
                root + Y * 6.17 - X * k * 1.81,
                0.182,
                BLUE,
            );
            lantern(b, root + Y * 4.21 - X * 0.38 * k, 0.56, i % 2 == 0);
        }
    }
}
