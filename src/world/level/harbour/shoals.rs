//! The diver's route. The first quay stores spare anchors just below the
//! loading deck. The two weirs at the tower use the same fan-shaped grills.
//! Keep the red tow line, the breathing lane and the ladder unobstructed.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use bells::{BRASS, IVORY, TEAL, WINE};
use carver::{HONEY, INK, MINT, PINK, arch, block};
const Y: Vec3 = Vec3::Y;
const BED_Y: f32 = -4.8;

/// Eelgrass, vase sponges, mussels and a fan of branches attached to
/// a single drowned block of the old quay. The soft growth yields to a swimmer.
fn bed(b: &mut Builder, foot: Vec3, k: i32) {
    let a = k as f32 * 1.718;
    let r = vec3(a.sin(), 0., a.cos());
    let t = Y.cross(r);
    let mut rock = Buf {
        tint: vec3(0.214, 0.389, 0.337),
        ..Default::default()
    };
    let mut growth = Buf::default();
    let mut shell = Buf::default();
    let at = foot + Y * 0.047;
    rock.lathe(
        Frame3::yaw(at, a),
        &[(0.951, -0.221), (0.746, 0.108), (0.582, 0.277), (0., 0.317)],
        8,
        false,
    );
    cast(b, Mat::StoneDeep, foot, &rock);
    for i in 0..14 {
        let ph = a + 2.352 * i as f32;
        let n = vec3(ph.sin(), 0., ph.cos());
        let base = at + n * (0.416 + 0.15 * (ph * 3.2).sin());
        let top = base + Y * (1.276 + 0.658 * (ph * 1.3).sin()) + n * 0.353 + E * 0.132;
        let u = Y.cross(n) * 0.078;
        growth.tint = if i % 3 == 0 {
            vec3(0.419, 0.647, 0.218)
        } else {
            MINT * 0.761
        };
        growth.surface(7, 6, |s, h| {
            let theta = s * 2. * PI + 1.38 * h;
            base.lerp(top, h)
                + E * (h * h * 7.8 + ph).sin() * 0.086
                + (u * theta.sin() + n * theta.cos() * 0.021) * (1.229 - h * h * 1.208)
        });
        shell.tint = if i % 3 == 0 { HONEY } else { INK };
        let p = at + n * 0.716 + Y * 0.133;
        shell.lathe(
            Frame3::yaw(p, ph),
            &[(0.108, -0.103), (0.086, 0.036), (0.033, 0.097), (0., 0.061)],
            7,
            false,
        );
    }
    let root = at - r * 0.157 + Y * 0.139;
    growth.tint = if k % 2 == 0 {
        PINK
    } else {
        vec3(0.964, 0.541, 0.213)
    };
    for i in -2..=2 {
        let h = i as f32;
        let q = root + t * (0.294 * h) + Y * (1.16 - 0.154 * h.abs()) + r * ((a + h).sin() * 0.204);
        let elbow = root.lerp(q, 0.49) - Y * 0.089;
        growth.tube(&[root, elbow, q], 0.041, 0.019, 6);
        for j in [0.231, 0.527, 0.82] {
            let p = elbow.lerp(q, j);
            let s = p + t * (if j < 0.729 { 0.133 } else { -0.095 }) + Y * 0.14;
            growth.tube(&[p, s, s + Y * 0.106 + r * 0.09], 0.029, 0.012, 5)
        }
    }
    for j in 0..4 {
        let i = j as f32;
        let p = at + r * 0.352 + t * (i * 0.218 - 0.316);
        let h = 0.592 + 0.195 * (a + i * 4.367).cos();
        growth.tint = PINK * (1. - 0.123 * i);
        growth.lathe(
            Frame3::yaw(p, a + i),
            &[
                (0.117, 0.071),
                (0.094, h * 0.61),
                (0.156, h),
                (0.116, h + 0.031),
                (0.054, h * 0.716),
                (0., h * 0.664),
            ],
            9,
            false,
        );
    }
    b.buf(Mat::Grass, foot).append(&growth, Mat4::IDENTITY);
    b.buf(Mat::Grass, foot).append(&shell, Mat4::IDENTITY);
}

/// An old anchor wedged between the piles of the salt warehouse.
fn anchor(b: &mut Builder, c: Vec3) {
    let mut iron = Buf {
        tint: INK,
        ..Default::default()
    };
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let end = c + Y * 2.372 + N * 0.674;
    iron.tube(&[c - Y * 0.28, end], 0.158, 0.081, 9);
    iron.tube(
        &[end - Y * 0.227 - N * 0.721, end - Y * 0.227 + N * 0.762],
        0.067,
        0.097,
        9,
    );
    for s in [-1., 1.] {
        let tip = c + N * s * 1.144 + Y * 0.856;
        iron.tube(
            &[c, c + N * s * 0.615 + Y * 0.178, tip, tip + Y * 0.434],
            0.128,
            0.046,
            9,
        );
        rim.tube(
            &[tip - N * s * 0.245 - Y * 0.289, tip + Y * 0.428],
            0.239,
            0.019,
            6,
        );
    }
    for i in 0..3 {
        let p = c.lerp(end, 0.439 + 0.061 * i as f32);
        ring(&mut rim, p, (end - c).normalize(), 0.148, 0.058, 10);
    }
    ring(&mut rim, end + Y * 0.178, E, 0.227, 0.055, 13);
    cast(b, Mat::Trim, c, &iron);
    b.buf(Mat::Gold, c).append(&rim, Mat4::IDENTITY);
}
fn warehouse(b: &mut Builder) {
    b.area = Area::Store;
    for (k, (x, z)) in [
        (-23.91, 50.613),
        (-25.221, 55.433),
        (-28.32, 49.606),
        (-29.386, 56.303),
        (-33.627, 55.142),
        (-35.444, 55.609),
        (-39.417, 53.723),
        (-37.129, 61.423),
        (-32.615, 47.418),
    ]
    .into_iter()
    .enumerate()
    {
        bed(b, vec3(x, BED_Y, z), k as i32 + 11);
    }
    anchor(b, vec3(-37.63, -4.587, 54.514));
    // The missing infill exposes the load paths beneath the dry deck.
    for (x, z) in [(-32.038, 49.861), (-37.307, 52.719), (-40.988, 59.741)] {
        let p = vec3(x, BED_Y, z);
        let n = if z > 58. { E } else { N };
        let t = Y.cross(n);
        block(b, Mat::Wood, p + Y * 2.164, vec3(0.199, 2.237, 0.199), INK);
        for y in [0.61, 3.909] {
            block(b, Mat::Trim, p + Y * y, vec3(0.237, 0.116, 0.237), BRASS)
        }
        for s in [-1., 1.] {
            let q = p + Y * 4.299 + t * s * 1.586;
            girder(b, p + Y * 2.417, q, 0.098, 0.128, Mat::Wood, HONEY)
        }
    }
    lamp(
        b,
        vec3(-35.311, -2.955, 55.61),
        vec3(2.587, 1.238, 0.42),
        5.891,
    );
    lamp(
        b,
        vec3(-31.844, -3.212, 50.882),
        vec3(0.124, 2.286, 2.086),
        5.421,
    );
}

fn portal(b: &mut Builder, p: Vec3, n: Vec3) {
    let t = Y.cross(n);
    // The ochre draft marks repeat below the waterline, by the line
    // going through the submerged lock. Its full aperture is six metres.
    // The old passage has silted up to the top of the gate. The scallop
    // points down to the part of the arch still navigable underwater.
    let mut shell = Buf {
        tint: HONEY,
        ..Default::default()
    };
    let root = p + n * 0.146 - Y * 0.156;
    for j in -5..=5 {
        let a = j as f32 * 0.244;
        let ray = Y * a.cos() + t * a.sin();
        let base = root + ray * 0.071;
        let tip = root + ray * (1.162 + 0.286 * a.sin().abs());
        shell.tube(&[base, tip], 0.042, 0.106, 8);
        ball(&mut shell, tip, 0.128);
    }
    for j in 0..2 {
        let q = root + Y * (0.48 * j as f32 - 0.675) + n * 0.018;
        shell.tube(
            &[q - t * 0.511 + Y * 0.303, q, q + t * 0.511 + Y * 0.303],
            0.083,
            0.096,
            7,
        );
    }
    b.buf(Mat::Gold, p).append(&shell, Mat4::IDENTITY);
    let c = p - Y * 1.656;
    arch(b, c + n * 0.167, n, 3.124, 0.549, 0.428, IVORY);
    for s in [-1., 1.] {
        let a = c + t * s * 3.34 + n * 0.223;
        block(
            b,
            Mat::Stone,
            a - Y * 1.574,
            vec3(0.224, 1.634, 0.295),
            IVORY,
        );
        block(
            b,
            Mat::Marble,
            a + Y * 3.812,
            vec3(0.324, 3.874, 0.175),
            TEAL * 0.726,
        );
        for i in -5..=6 {
            let h = i as f32;
            let q = a + Y * (h * 0.477) + n * (if i <= 2 { 0.316 } else { 0.213 });
            painted(
                b,
                Mat::Trim,
                q,
                vec3(if i % 3 == 0 { 0.179 } else { 0.127 }, 0.064, 0.049),
                if i % 3 == 0 { BRASS } else { IVORY },
                0.012,
            )
        }
        let m = a + Y * 4.081;
        carver::sconce(b, m + n * 0.169, n, 0.997);
        let line = p + t * s * 2.192 + Y * 5.091 + n * 0.266;
        rod(
            b,
            Mat::Gold,
            line - t * 0.602,
            line + t * 0.585,
            0.052,
            BRASS,
        );
        let mut sail = Buf {
            tint: if s < 0. { TEAL } else { WINE },
            ..Default::default()
        };
        sail.surface(10, 5, |u, v| {
            line + t * ((u - 0.5) * 1.021)
                + n * ((u * 8. + v * 1.5).sin() * 0.076 + (1. - v) * 0.227)
                - Y * (1. - v) * (3.628 - (u - 0.5).abs() * 0.904)
        });
        b.buf(Mat::Cloth, line).append(&sail, Mat4::IDENTITY);
    }
}
fn weirs(b: &mut Builder) {
    b.area = Area::Town;
    for z in [94., 104.] {
        portal(b, vec3(26., 0., z), S);
        portal(b, vec3(26., 0., z + 2.), N)
    }
    for (i, (x, z)) in [
        (22.489, 92.529),
        (29.947, 96.623),
        (22.213, 97.538),
        (22.494, 102.778),
        (29.691, 103.083),
        (29.333, 108.111),
    ]
    .into_iter()
    .enumerate()
    {
        bed(b, vec3(x, BED_Y, z), i as i32 + 31)
    }
}
pub(super) fn build(b: &mut Builder) {
    warehouse(b);
    weirs(b);
}
