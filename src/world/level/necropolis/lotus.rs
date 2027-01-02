//! Gardens of the long summer. The sentry can cross the pools on
//! the two little viaducts. A swimmer can go underneath to the cache.
use super::super::shapes::Buf;
use super::{carving::*, *};
use crate::world::terrain::hash;
use std::f32::consts::TAU;

pub(super) fn flower(b: &mut Builder, p: Vec3, axis: Vec3, r: f32, tone: Vec3) {
    // A rolled edge and a cupped underside. Point the seam towards the flower.
    let g = b.buf(Mat::Leaf, p);
    let first = g.verts.len();
    let side = axis.cross(Y);
    g.tint = vec3(0.42, 0.82, 0.47);
    g.surface(17, 4, |u, v| {
        let angle = u * 5.91 + 0.17;
        p + (axis * angle.cos() + side * angle.sin()) * (0.06 + v * 0.94) * r
            + Y * r * (0.039 * (angle * 4.).cos() * v + 0.09 * v * v)
    });
    g.tint = Vec3::ONE;
    crate::world::terrain::smooth_leaf(&mut g.verts[first..]);
    let heart = p + axis * 0.26 * r + Y * r * 0.18;
    let g = b.buf(Mat::Cloth, p);
    g.tint = vec3(0.16, 0.43, 0.23);
    g.lathe(
        Frame3::at(p),
        &[
            (0., -0.12 * r),
            (r * 0.79, -r * 0.061),
            (r * 0.89, r * 0.069),
            (0., r * 0.024),
        ],
        15,
        true,
    );
    g.tube(&[p - Y * 0.17 * r, heart], r * 0.16, r * 0.12, 7);
    g.tint = Vec3::ONE;
    for i in 0..12 {
        let a = TAU * (i as f32) * 0.41667;
        let x = yaw_dir(a);
        let d = Y.cross(x);
        let inside = i >= 7;
        let g = b.buf(Mat::Cloth, p);
        g.tint = tone.lerp(vec3(1., 0.89, 0.75), if inside { 0.21 } else { 0.49 });
        let petal = |u: f32, t: f32| {
            let w = u * 2. - 1.;
            let wide = (0.003 + (PI * t).sin().abs().powf(0.64)) * 0.17;
            let high = t * t * (if inside { 0.63 } else { 0.4 }) + w * w * wide * 0.74;
            heart
                + r * (d * w * wide + x * (0.019 + t * if inside { 0.28 } else { 0.59 }) + Y * high)
        };
        g.surface(4, 6, petal);
        g.tint = tone;
        g.surface(4, 5, |u, t| petal(1. - u, t) - Y * 0.016 * r);
        g.tint = Vec3::ONE;
    }
    stud(b, heart + Y * 0.09 * r, Y, 0.177 * r);
}

pub(super) fn reeds(b: &mut Builder, p: Vec3, height: f32, seed: i32) {
    let g = b.buf(Mat::Leaf, p);
    let first = g.verts.len();
    for i in 0..9 {
        let d = yaw_dir(hash(i, seed, 16) * TAU);
        let a = p + d * hash(i, seed, 1) * 0.72;
        let e = a + d * 0.42 + Y * (height + hash(i, seed, 3) * 1.02);
        g.tint = vec3(0.86, 0.91, 0.24);
        g.tube(&[a, a.lerp(e, 0.62) - d * 0.17, e], 0.061, 0.037, 5);
        g.tint = vec3(0.35, 0.81, 0.27);
        for j in 0..6 {
            let v = yaw_dir(j as f32 * 1.047);
            let t = Y.cross(v);
            let size = 0.37 + hash(i, j, seed) * 0.42;
            let q = e + v * size + Y * 0.33;
            let n = (Y * size - v * 0.33).normalize();
            g.quad(
                [e, q - t * 0.223, q + v * 0.16 - Y * 0.16, q + t * 0.223],
                n,
                [[0.5, 0.], [0., 0.83], [0.5, 1.], [1., 0.83]],
                [0.29, 0.84, 1., 0.89],
            );
        }
    }
    g.tint = Vec3::ONE;
    crate::world::terrain::smooth_leaf(&mut g.verts[first..]);
}

pub(super) fn garden(b: &mut Builder) {
    let (bed, water) = (4.73, 8.44);
    tile(b, (-41., -26.), (99., 124.), 9.);
    tile(b, (17., 30.), (99., 124.), 9.);
    tile(b, (-26., 17.), (107.87, 114.13), 9.);
    for (j, (lo, hi, dir)) in [(100.22, 107.87, -1.), (114.13, 122.78, 1.)]
        .into_iter()
        .enumerate()
    {
        let (border, lip) = if dir < 0. {
            ((99., lo), hi)
        } else {
            ((hi, 124.), lo)
        };
        if dir > 0. {
            tile(b, (-26., -0.75), border, 9.);
            tile(b, (4.75, 17.), border, 9.);
        } else {
            tile(b, (-26., 17.), border, 9.);
        }
        tile(b, (-26., 17.), (lo, hi), bed);
        b.water_rect(vec2(-26., lo), vec2(17., hi), water, water - bed);
        b.level
            .pools
            .push(Aabb::new(vec3(-26., bed - 0.14, lo), vec3(17., water, hi)));
        let mid = vec3(-12., 8.605, (hi + lo) * 0.5);
        let span = vec3(2.12, 0.395, (hi - lo) * 0.5);
        b.hull_at(Frame3::at(mid), span, Surface::Stone);
        b.buf(Mat::StoneDeep, mid)
            .bevel_box(Frame3::at(mid), span + X * 0.041, 0.);
        for x in [-13.67, -10.33] {
            stonework(
                b,
                vec3(x, 8.69, (lo + hi) * 0.5),
                Z,
                vec3(0.33, 0.37, (hi - lo) * 0.49),
                0.084,
                Mat::Marble,
                Vec3::ONE,
            );
        }
        let waterway = vec3(-4.5, 9.01, lip - dir * 0.18);
        rod(
            b,
            waterway - X * 21.46,
            waterway + X * 21.46,
            0.046,
            TURQUOISE,
        );
        for i in 0..12 {
            let seed = 161 + i + 74 * j as i32;
            let x = -24.78 + 3.57 * i as f32;
            if (x + 12.).abs() < 2.6 || x > 12. || (dir > 0. && (x - 2.).abs() < 3.) {
                continue;
            }
            let v = hash(7, i, seed);
            let at = vec3(x, water + 0.071, lip + dir * (1.66 + v * 4.29));
            let tone = if i % 3 == 0 {
                vec3(1., 0.25, 0.38)
            } else {
                vec3(0.71, 0.26, 0.92)
            };
            flower(b, at, yaw_dir(v * TAU), 0.87 + 0.65 * v, tone);
            if i % 2 == 0 {
                reeds(
                    b,
                    vec3(x, bed - 0.02, lip + dir * 6.95),
                    water - bed + 0.71,
                    seed,
                );
            }
            let rock = vec3(x + 1., bed, at.z + dir);
            reef(b, rock, vec3(0.77, 0.87 + v, 0.8), seed);
        }
        for x in [-21., -5.4, 10.27] {
            let p = vec3(x, bed, lip + dir * 5.97);
            fountain(b, p, water);
            lamp(
                b,
                p + Y * 3.26 - Z * dir * 1.93,
                vec3(0.13, 0.87, 1.25),
                6.72,
            );
        }
        for (i, x) in [-17.1, -2.14, 6., 14.82].into_iter().enumerate() {
            let y = if dir > 0. { 124.31 } else { 98.93 };
            let p = vec3(x, 9.1, y);
            palm_tree(b, p, 12.07 + 2.31 * (x * 0.46).cos(), 5.31, 619 + i as i32);
        }
        for k in [0., 1., 2.] {
            // Three shallow treads give the east bank a second exit.
            let a = vec3(16.43 - k * 1.13, 8.69 - k * 0.46, lip + dir * 3.64);
            let mid = Frame3::at(a - Y * 2.14);
            let half = vec3(0.571, 2.14, 1.91);
            b.hull_at(mid, half, Surface::Stone);
            b.buf(Mat::Stone, a)
                .bevel_box(mid, half + vec3(0.02, 0., 0.024 + k * 0.039), 0.012);
        }
        frieze(
            b,
            vec3(-4., 13.17, if dir > 0. { 123.97 } else { 99.03 }),
            -Z * dir,
            38.79,
            522,
        );
    }
    for (i, p) in [
        vec3(-37.61, 9., 116.34),
        vec3(-28.44, 9., 102.91),
        vec3(27., 9., 103.41),
        vec3(20.68, 9., 119.75),
    ]
    .into_iter()
    .enumerate()
    {
        palm_tree(b, p, 11.39 + 1.36 * i as f32, 6.61, 265 + i as i32);
        reef(b, p, vec3(2.23, 1.82, 2.33), 333 + i as i32);
        cliffs::rim(b, p, 1.73, 990 + i as i32);
    }
    pylon(b, vec3(-41.75, 9., 110.64), X, 14.12, 4.56, 447);
    for x in [-26.33, -9.69, 16.92] {
        for dir in [-1., 1.] {
            let p = vec3(x, 9., 111. + 2.79 * dir);
            sunrise::brazier(b, p);
        }
    }
}

fn fountain(b: &mut Builder, p: Vec3, water: f32) {
    let c = p.with_y(water);
    let mut g = Buf::default();
    g.lathe(
        Frame3::at(c),
        &[
            (0.77, -4.13),
            (0.63, -0.23),
            (0.44, 0.34),
            (0.32, 1.81),
            (0.64, 2.42),
            (1.52, 2.87),
            (1.57, 3.02),
            (1.42, 3.07),
            (0.61, 2.64),
            (0., 2.66),
        ],
        18,
        true,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Marble, p).append(&g, Mat4::IDENTITY);
    ring(b, c + Y * 2.29, Y, 0.59, 0.093, Mat::Gold);
    ring(b, c + Y * 2.93, Y, 1.56, 0.067, Mat::Gold);
    for i in 0..9 {
        let d = yaw_dir(TAU * i as f32 / 9.);
        let s = Y.cross(d);
        let fall = b.buf(Mat::Fall, c);
        // The surface flares as the sheet falls, separating into runnels.
        fall.surface(3, 6, |u, v| {
            let t = 1. - v;
            let x = 0.56 + (i as f32 * 2.1).sin() * 0.24;
            c + (d * (1.49 + t * x) + s * (u - 0.5) * (0.52 - 0.29 * t) + Y * (3.01 - 3.16 * t * t))
        });
    }
    flower(b, c + Y * 2.96, Z, 1.84, vec3(0.91, 0.19, 0.36));
}
