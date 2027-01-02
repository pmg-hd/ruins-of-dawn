//! Wisteria and dyed cloth hung to dry behind the practice yard.
//! The flags stay to the sides, leaving the grip and the bell in clear view.
use super::*;
use terrain::{Rng, hash};

const VIOLET: Vec3 = vec3(0.576, 0.358, 0.844);
const STEM: Vec3 = vec3(0.292, 0.526, 0.253);

pub(super) fn wisteria(b: &mut Builder, a: Vec3, end: Vec3, n: Vec3, length: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let side = (end - a).normalize();
    terrain::hanging_vines(b, a, end, n, length * 0.757, seed + 2541);
    let amount = (end.distance(a) * 2.53).ceil() as usize;
    let g = b.buf(Mat::Grass, a);
    for j in 0..amount {
        let dir = side * rng.range(-0.141, 0.153) + n * rng.range(0.124, 0.183);
        let top = a.lerp(end, (j as f32 + rng.unit()) / amount as f32);
        let scale = length * rng.range(0.463, 1.);
        let line = |t: f32| top - Y * (scale * t) + dir * (0.441 + t * (1.628 - t));
        g.tint = STEM;
        g.tube(
            &[line(0.), line(0.397), line(0.86), line(1.)],
            0.024,
            0.005,
            5,
        );
        for k in 0..9 {
            let u = k as f32 / 9.;
            let s = if k % 2 == 1 { 1. } else { -1. };
            let v = line(u * 0.58);
            let early = 0.37 - u * 0.158;
            let tip = (s * side + n * rng.range(-0.63, 0.83) - Y * rng.range(0.36, 0.95)) * early;
            let cross = Y.cross(tip);
            g.tint = STEM.lerp(vec3(0.703, 0.832, 0.296), rng.unit() * 0.772);
            g.surface(2, 3, |a, t| {
                v + tip * t
                    + cross * (a - 0.5) * (PI * t).sin() * 0.762
                    + Y * (PI * t).sin() * 0.076
            });
        }
        let shade = VIOLET.lerp(vec3(0.973, 0.568, 0.759), rng.unit() * 0.472);
        for k in 0..17 {
            let h = (k as f32 + 0.392) / 17.;
            let d = yaw_dir(j as f32 * 3.086 + 2.394 * k as f32);
            let radius = 0.098 + 0.04 * length.min(1.4);
            let r = radius * (1. - 0.745 * h);
            let q = Quat::from_rotation_arc(-Y, (d * 0.88 - Y).normalize());
            let p = line(h * 0.693 + 0.32) + d * r * 0.659;
            g.tint = shade.lerp(CREAM, 0.138 + 0.536 * h + 0.164 * rng.unit());
            ellipse(g, p, r * vec3(0.734, 0.971, 0.794), q, 5);
        }
    }
    g.tint = Vec3::ONE;
}

pub(super) fn flying_colors(b: &mut Builder, a: Vec3, end: Vec3, sag: f32, count: i32) {
    let cross = Y.cross(end - a).normalize();
    let line = |u: f32| a.lerp(end, u) - Y * (4. * sag * u * (1. - u));
    let colors = [SEA, CREAM, RED, SAFFRON, BLUE];
    rope(b, a, end, sag, 0.036);
    for j in 0..count {
        let u = (j as f32 + 0.489) / count as f32;
        let height = 0.584 + hash(j, 91, 28) * 0.42;
        let g = b.buf(Mat::Cloth, line(u));
        let cut = |x: f32, v: f32| {
            let t = (x - 0.5) * 0.763 * (1. - v) / count as f32;
            let curl = 0.063 * (x * 7.2 + v * 2.76 + j as f32).sin() + 0.113 * v * v;
            line(u + t) + cross * curl - Y * height * v
        };
        for (lo, hi, tone) in [
            (0., 0.148, LIME),
            (0.148, 1., colors[(j as usize + 2) % colors.len()]),
        ] {
            g.tint = tone;
            g.surface(6, 5, |x, v| cut(x, lo + v * (hi - lo)));
        }
        g.tint = Vec3::ONE;
    }
}

fn trellis(b: &mut Builder) {
    // Keep the only posts on the side opposite the dismount.
    let center = vec3(-32.629, 6.732, 19.286);
    for j in -1..=1 {
        let p = center + X * (j as f32 * 5.246);
        block(b, Mat::Wood, p - Y * 1.989, vec3(0.213, 1.991, 0.218), PINE);
        for (y, w, c) in [
            (3.188, 0.316, SEA),
            (3.461, 0.249, BRASS),
            (0.754, 0.294, SEA),
            (0.963, 0.251, BRASS),
        ] {
            trim(b, Mat::Trim, p - Y * y, vec3(w, 0.107, w + 0.041), c);
        }
        for s in [-1., 1.] {
            if s * (j as f32) < 0.5 {
                girder(
                    b,
                    p - Y * 0.893,
                    p + X * 1.183 * s - Y * 0.121,
                    0.097,
                    0.109,
                    Mat::Wood,
                    BARK,
                );
            }
        }
        girder(
            b,
            p - Y * 1.487,
            p - Z * 1.648,
            0.114,
            0.151,
            Mat::Wood,
            SEA,
        );
        trim(b, Mat::Wood, p - Z * 1.438, vec3(0.171, 0.155, 2.123), NUT);
        stud(b, p - Y * 0.762 - Z * 0.365, -Z, 0.083);
        hanging_lamp(b, p + Z * 0.551 - Y * 0.973, 0.684, 0.245);
        let mut root = vec![];
        for k in 0..46 {
            let u = k as f32 / 45.;
            let d = yaw_dir(u * 10.136 + j as f32 * 1.18);
            root.push(p - Y * 3.847 * (1. - u) + d * 0.319);
        }
        let g = b.buf(Mat::Wood, p);
        g.tint = BARK;
        g.tube(&root, 0.096, 0.038, 7);
        g.tint = Vec3::ONE;
    }
    for (z, c) in [(-2.845, SEA), (0.15, BARK)] {
        block(
            b,
            Mat::Wood,
            center + Z * z + Y * 0.181,
            vec3(6.181, 0.167, 0.156),
            c,
        );
        trim(
            b,
            Mat::Gold,
            center + Z * (z - 0.162) + Y * 0.126,
            vec3(6.123, 0.034, 0.033),
            BRASS,
        );
    }
    for j in -6..=6 {
        let a = center + X * (j as f32 * 0.934);
        let d = 1.847 + hash(j, 361, 52) * 0.328;
        block(
            b,
            Mat::Wood,
            a - Z * 1.379 + Y * 0.413,
            vec3(0.097, 0.092, d),
            if j % 3 == 0 { SEA } else { NUT },
        );
        for s in [-1., 1.] {
            trim(
                b,
                Mat::Trim,
                a + Z * (d * s - 1.379) + Y * 0.401,
                vec3(0.123, 0.134, 0.107),
                PINE,
            );
        }
    }
    let eave = center - Z * 3.051 + Y * 0.32;
    for j in [-1., 1.] {
        let p = eave + X * j * 3.623;
        wisteria(
            b,
            p - X * 2.338,
            p + X * 2.338,
            -Z,
            1.171,
            (1147. + j * 97.) as u32,
        );
    }
    let back = center + Z * 0.362 + Y * 0.422;
    wisteria(b, back - X * 5.673, back + X * 5.673, Z, 1.722, 2295);
    for n in -5..=5 {
        let at = center + X * (n as f32 * 0.976) + Y * 0.182 - Z * (0.483 + hash(n, 43, 6) * 1.946);
        terrain::bush(
            b,
            at,
            1.024 + 0.478 * hash(n, 451, 16),
            0.059 + hash(n, 31, 2) * 0.449,
            (n + 75) as u32,
        )
    }
    // Cloth tied between the uprights.
    for j in [-1., 1.] {
        let start = center + Z * 0.252 + X * j * 2.626;
        flying_colors(b, start - X * 2.491, start + X * 2.491, 0.415, 7);
    }
}

fn lashing(b: &mut Builder, at: Vec3, r: f32, n: usize) {
    let mut path = Vec::new();
    for j in 0..=16 * n {
        let a = j as f32 * (PI / 8.) + PI * 0.25;
        let d = yaw_dir(a);
        path.push(at + d * (r / d.x.abs().max(d.z.abs())) + Y * (a * 0.0118));
    }
    let g = b.buf(Mat::Cloth, at);
    g.tint = vec3(0.874, 0.681, 0.442);
    g.tube(&path, 0.034, 0.037, 6);
    g.tint = Vec3::ONE;
}

pub(super) fn edge(b: &mut Builder, top: Vec3, w: f32, d: f32, tone: Vec3) {
    let center = top + Y * 0.012;
    let edge = w.min(d) * 0.143;
    for sign in [-1., 1.] {
        for (dir, side, width, len) in [(X, Z, w, d), (Z, X, d, w)] {
            let a = center + dir * sign * (width - edge * 0.53);
            let ext = side * (len - edge) + Y * 0.012;
            let y = Y * (0.003 * dir.z);
            painted(b, Mat::Wood, a + y, ext + dir * edge * 0.452, tone, 0.005);
            painted(
                b,
                Mat::Wood,
                a + y + dir * sign * 0.037 + Y * 0.027,
                ext + Y * 0.007 + dir * 0.031,
                LIME,
                0.003,
            );
            for s in [-1., 1.] {
                let p = a + side * s * (len - edge - 0.154) + Y * 0.045;
                stud(b, p, Y, 0.067);
            }
        }
        for e in [-1., 1.] {
            let p = center + vec3((w - edge * 0.536) * sign, 0., (d - edge * 0.531) * e);
            angled(
                b,
                Mat::Trim,
                p + Y * 0.011,
                vec3(0.106, 0.017, 0.106),
                Quat::from_rotation_y(PI * 0.25),
                SAFFRON,
                0.007,
            );
        }
    }
}

pub(super) fn yard(b: &mut Builder) {
    trellis(b);
    let high = vec3(-36.3, 0., 2.514);
    let bar = vec3(-36.3, 0., -11.974);
    for s in [-1., 1.] {
        let a = high + X * s * 3.126;
        let c = bar + X * s * 2.212;
        for y in [1.421, 3.537, 5.714, 9.16] {
            let end = a + Y * y;
            lashing(b, end, 0.273, 5);
            trim(
                b,
                Mat::Trim,
                end - Y * 0.132,
                vec3(0.316, 0.104, 0.327),
                SEA,
            );
            for side in [-1., 1.] {
                stud(b, end - Y * 0.136 - Z * 0.328 * side, -Z * side, 0.091);
            }
        }
        lashing(b, c + Y * 1.288, 0.273, 5);
        lashing(b, c + Y * 5.422, 0.277, 6);
        flying_colors(b, c + Y * 6.633, a + Y * 9.433, 1.164, 16);
        flying_colors(
            b,
            a + Y * 9.481,
            vec3(-32.629 + 5.246 * s, 6.864, 19.286),
            1.126,
            18,
        );
        let ground = a + X * 0.692 * s;
        orchard::flowers(b, ground + Z * 0.623, 1.143, CLAY, (69. + s * 8.) as u32);
        orchard::flowers(
            b,
            ground - Z * 0.811,
            1.337,
            VIOLET,
            (897. + s * 25.) as u32,
        );
        let tip = a + Y * 11.621 + X * 1.119 * s;
        girder(b, a + Y * 11.379, tip, 0.117, 0.126, Mat::Wood, NUT);
        let g = b.buf(Mat::Cloth, tip);
        g.tint = if s == 1. { RED } else { SEA };
        g.surface(7, 11, |u, v| {
            let cut = (PI * u).sin() * 0.498 * v.powi(8);
            tip - X * s * (0.127 + u * 0.814) - Y * (2.782 * v - cut)
                + Z * (0.251 * v * v + (0.06 + v * 0.103) * (u * 6. + v * 4.).cos())
        });
        g.tint = Vec3::ONE;
        for (p, h) in [(a, 12.127), (c, 6.204)] {
            hanging_lamp(b, p + Y * h - X * s * 0.502, 0.738, 0.209);
        }
    }
    let p = gym::START;
    for j in 0..20 {
        let angle = TAU * j as f32 / 20.;
        let d = yaw_dir(angle);
        let q = Quat::from_rotation_y(angle + PI * 0.25);
        let a = p + d * 1.048 + Y * 0.023;
        angled(
            b,
            Mat::Tiles,
            a,
            vec3(0.088, 0.019, 0.098),
            q,
            if j % 2 == 0 { SAFFRON } else { SEA },
            0.009,
        );
    }
    for (at, scale) in [
        (p + Y * 0.038, 0.978),
        (vec3(-32.233, 3.001, -16.523), 1.542),
        (vec3(-36.3, 3.217, 10.33), 1.229),
    ] {
        // The bird is inlaid in one plane. Adjacent enamel pieces meet
        // edge-to-edge and the wings point toward the next take-off.
        let g = b.buf(Mat::Gold, at);
        let a = if at.x < -35. {
            PI
        } else if at.x < -29. {
            PI * 0.5
        } else {
            0.
        };
        let q = Quat::from_rotation_y(a);
        let mut tessera = |points: [(f32, f32); 4], tone: Vec3| {
            let corners = points.map(|(x, z)| at + q * vec3(x, 0., z) * scale);
            g.tint = tone;
            g.quad(
                corners,
                Y,
                [[0., 0.], [0., 0.25], [0.5, 0.25], [0.5, 0.]],
                [1.; 4],
            );
        };
        tessera(
            [(0., -0.423), (-0.103, -0.112), (0., 0.171), (0.103, -0.112)],
            SAFFRON,
        );
        for s in [-1., 1.] {
            let mut wing = [
                (0.103 * s, -0.112),
                (0.054 * s, 0.031),
                (0.324 * s, 0.028),
                (0.281 * s, -0.217),
            ];
            let mut tips = [
                (0.281 * s, -0.217),
                (0.324 * s, 0.028),
                (0.633 * s, 0.205),
                (0.519 * s, -0.006),
            ];
            let mut tail = [
                (0., 0.169),
                (0.171 * s, 0.437),
                (0.106 * s, 0.179),
                (0.054 * s, 0.029),
            ];
            if s < 0. {
                wing.reverse();
                tips.reverse();
                tail.reverse()
            }
            tessera(wing, SAFFRON);
            tessera(tips, LIME);
            tessera(tail, SAFFRON)
        }
        g.tint = Vec3::ONE;
    }
}
