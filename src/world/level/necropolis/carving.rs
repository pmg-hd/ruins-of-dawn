//! Sandstone cut with a battered face. The builder works in the
//! local basis of the entrance, including relief on the sloping face.
use super::super::shapes::Buf;
use super::*;
use crate::world::terrain::{hash, rock};
use std::f32::consts::TAU;

pub(super) const TURQUOISE: Vec3 = vec3(0.13, 0.69, 0.67);
pub(super) const UMBER: Vec3 = vec3(0.59, 0.23, 0.11);
pub(super) const PLUM: Vec3 = vec3(0.42, 0.16, 0.21);

fn square(m: &mut Buf, v: [Vec3; 4], n: Vec3) {
    let w = v[1].distance(v[0]) * 0.29;
    let h = v[3].distance(v[0]) * 0.29;
    m.quad(
        v,
        n,
        [[0., 0.], [w, 0.], [w, h], [0., h]],
        [0.67, 0.68, 1., 1.],
    );
}

pub(super) fn batter(
    b: &mut Builder,
    p: Vec3,
    n: Vec3,
    base: Vec2,
    end: Vec2,
    h: f32,
    mat: Mat,
    tone: Vec3,
) {
    let s = Y.cross(n);
    let mut masonry = Buf {
        tint: tone,
        ..Default::default()
    };
    let corners = |origin: Vec3, size: Vec2| {
        let x = s * size.x;
        let z = n * size.y;
        [
            origin - x + z,
            origin + x + z,
            origin + x - z,
            origin - x - z,
        ]
    };
    let foot = corners(p, base);
    let top = corners(p + Y * h, end);
    for (i, d) in [n, s, -n, -s].into_iter().enumerate() {
        let j = (i + 1) % 4;
        let rise = (base - end)[if i % 2 == 0 { 1 } else { 0 }];
        square(
            &mut masonry,
            [foot[i], foot[j], top[j], top[i]],
            (d * h + Y * rise).normalize(),
        );
    }
    square(&mut masonry, top, Y);
    square(&mut masonry, foot, -Y);
    b.mesh_hull(&masonry, Surface::Stone);
    b.buf(mat, p).append(&masonry, Mat4::IDENTITY);
}

pub(super) fn stonework(
    b: &mut Builder,
    p: Vec3,
    n: Vec3,
    half: Vec3,
    bevel: f32,
    mat: Mat,
    color: Vec3,
) {
    let buf = b.buf(mat, p);
    buf.tint = color;
    buf.bevel_box(Frame3::yaw(p, dir_yaw(n)), half, bevel);
    buf.tint = Vec3::ONE;
}

pub(super) fn ring(b: &mut Builder, p: Vec3, n: Vec3, r: f32, size: f32, mat: Mat) {
    let axis = if n.y.abs() > 0.9 { X } else { Y };
    let side = axis.cross(n).normalize();
    let points: Vec<_> = (0..=32)
        .map(|i| {
            let a = TAU * i as f32 / 32.;
            p + (side * a.cos() + axis * a.sin()) * r
        })
        .collect();
    b.buf(mat, p).tube(&points, size, size, 7);
}

pub(super) fn pylon(b: &mut Builder, p: Vec3, n: Vec3, h: f32, w: f32, seed: i32) {
    let s = Y.cross(n);
    let depth = 2.16 + w * 0.14;
    let base = vec2(w, depth);
    let neck = vec2(w * 0.78, depth * 0.68);
    batter(
        b,
        p - Y * 0.14,
        n,
        base,
        neck,
        h + 0.14,
        Mat::Stone,
        vec3(1., 0.89, 0.77),
    );
    let low = p + Y * h;
    let wide = neck + vec2(0.68, 0.73);
    batter(
        b,
        low - Y * 0.19,
        n,
        neck + Vec2::splat(0.08),
        wide,
        1.42,
        Mat::Marble,
        Vec3::ONE,
    );
    for (y, size, mat, c) in [
        (-0.42, 0.21, Mat::Cloth, LAPIS),
        (-0.14, 0.07, Mat::Gold, BRASS),
        (1.03, 0.19, Mat::Cloth, JADE),
        (1.39, 0.17, Mat::Marble, Vec3::ONE),
    ] {
        let v = if y > 0. { wide } else { neck };
        stonework(
            b,
            low + Y * y,
            n,
            vec3(v.x + 0.11, size, v.y + 0.14),
            0.032,
            mat,
            c,
        );
    }
    let draw = |u: f32, v: f32| {
        p + Y * (h * v) + s * u * w * (1. - 0.21 * v) + n * (depth * (1. - 0.32 * v) + 0.068)
    };
    for sign in [-1., 1.] {
        let side = sign * 0.92;
        let from = draw(side, 0.018);
        let to = draw(side, 0.983);
        let mut rib = Buf::default();
        rib.tube(&[from, to], 0.194, 0.126, 8);
        b.mesh_hull(&rib, Surface::Stone);
        b.buf(Mat::Marble, p).append(&rib, Mat4::IDENTITY);
        for i in 0..3 {
            let t = 0.36 + 0.186 * i as f32;
            let q = draw(sign * 0.672, t);
            let color = [JADE, LAPIS, PLUM][(seed as usize + i) % 3];
            let r = w * 0.094;
            let top = q + Y * r * 1.96 - n * 0.057;
            let step = q - Y * r * 1.74 + n * 0.052;
            let g = b.buf(Mat::Cloth, q);
            g.tint = color;
            g.tube(&[top, q + s * r, step, q - s * r, top], 0.103, 0.093, 6);
            g.tint = Vec3::ONE;
            stud(b, q, n, r * 0.46);
        }
    }
    let motif = draw(0., 0.65) + n * 0.21;
    let r = w * 0.417;
    let normal = (n + Y * (depth * 0.32 / h)).normalize();
    ring(b, motif, normal, r, 0.15, Mat::Gold);
    ring(b, motif, normal, r * 0.79, 0.067, Mat::Trim);
    for i in -3..=3 {
        let ground = draw(0., 0.26) + n * 0.18;
        let width = i as f32 * 0.106;
        let tip = draw(width, 0.47 - (width * 0.69).abs()) + n * 0.15;
        let g = b.buf(Mat::Cloth, ground);
        g.tint = if i % 2 == 0 { JADE } else { LAPIS };
        g.tube(
            &[ground, ground.lerp(tip, 0.73) + s * width * w * 0.23, tip],
            0.161,
            0.236,
            7,
        );
        g.tint = Vec3::ONE;
        stud(b, tip, n, 0.17);
    }
    let shaft = draw(0., 0.55) + n * 0.32;
    let a = shaft + Y * r * 0.74;
    let m = b.buf(Mat::Cloth, a);
    m.tint = LAPIS;
    m.tube(
        &[
            shaft - s * r * 0.82,
            shaft + Y * r * 0.11,
            shaft + s * r * 0.82,
        ],
        0.21,
        0.19,
        8,
    );
    m.tint = Vec3::ONE;
    stud(b, motif, normal, r * 0.53);
}

pub(super) fn obelisk(b: &mut Builder, p: Vec3, h: f32, r: f32, n: Vec3) {
    batter(
        b,
        p - Y * 1.3,
        n,
        Vec2::splat(r * 1.39),
        Vec2::splat(r * 1.17),
        2.4,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    batter(
        b,
        p + Y * 0.92,
        n,
        Vec2::splat(r),
        Vec2::splat(r * 0.58),
        h,
        Mat::Marble,
        vec3(1., 0.88, 0.69),
    );
    let top = p + Y * (h + 0.91);
    batter(
        b,
        top,
        n,
        Vec2::splat(r * 0.61),
        Vec2::splat(0.017),
        r * 2.03,
        Mat::Gold,
        Vec3::ONE,
    );
    for k in 0..5 {
        let l = 0.31 + k as f32 * 0.122;
        let at = p + Y * (l * h + 0.92) + n * r * (1.11 - 0.42 * l);
        let side = Y.cross(n);
        let head = at + Y * 0.52;
        let tone = if k % 2 == 0 { LAPIS } else { JADE };
        rod(
            b,
            at - Y * (h * 0.103 - 0.52).clamp(0.29, 0.78),
            head,
            0.112,
            tone,
        );
        rod(b, at - side * r * 0.39, at + side * r * 0.39, 0.093, tone);
        ring(b, head, n, r * 0.21, 0.071, Mat::Gold);
    }
}

pub(super) fn palm_tree(b: &mut Builder, p: Vec3, h: f32, r: f32, seed: i32) {
    let q = p - Y * 0.48;
    let side = yaw_dir(seed as f32 * 1.233);
    let centre = |t: f32| q + Y * h * t + side * (0.109 * h * t * t);
    let trunk: Vec<_> = (0..=8).map(|i| centre(i as f32 / 8.)).collect();
    let mut wood = Buf {
        tint: vec3(0.89, 0.74, 0.56),
        ..Default::default()
    };
    wood.tube(&trunk, 0.47, 0.26, 9);
    for i in 1..15 {
        let h = i as f32 / 15.;
        wood.lathe(
            Frame3::at(centre(h)),
            &[
                (0.27, -0.13),
                (0.53 - h * 0.17, -0.023),
                (0.36 - h * 0.14, 0.17),
            ],
            9,
            false,
        );
    }
    b.mesh_hull(&wood, Surface::Wood);
    b.buf(Mat::Wood, p).append(&wood, Mat4::IDENTITY);
    let top = centre(1.);
    for i in 0..14 {
        let d = yaw_dir(i as f32 * 2.39996 + seed as f32);
        let side = Y.cross(d);
        let long = r * (0.61 + 0.42 * hash(i, seed, 2));
        let droop = 1.84 - 1.43 * hash(seed, i, 3);
        let branch = |t: f32| top + (d * t + Y * (t * 1.18 - droop * t * t)) * long;
        let line: Vec<_> = (0..=8).map(|k| branch(k as f32 / 8.)).collect();
        let g = b.buf(Mat::Grass, p);
        g.tint = vec3(0.17, 0.38, 0.19).lerp(vec3(0.68, 0.77, 0.21), hash(i, seed, 8));
        let first = g.verts.len();
        g.tube(&line, 0.088, 0.023, 5);
        for sign in [-1., 1.] {
            for j in 1..12 {
                let t = j as f32 / 13.;
                let v = branch(t);
                let width = long * (0.162 - 0.084 * t);
                let tip = v + (side * sign + d * 0.77 - Y * (0.74 + t * 0.54)) * width;
                g.surface(1, 2, |a, l| {
                    v.lerp(tip, l)
                        + d * (a - 0.5) * (1.14 - l) * width * 0.54
                        + Y * width * l * (1. - l)
                });
            }
        }
        for v in &mut g.verts[first..] {
            v.uv = [0.; 2];
        }
        g.tint = Vec3::ONE;
    }
}

pub(super) fn reef(b: &mut Builder, p: Vec3, r: Vec3, seed: i32) {
    rock(b, p, r, seed);
    for i in 0..3 {
        let a = yaw_dir(hash(i, seed, 13) * TAU);
        let u = hash(i, seed, 7);
        rock(
            b,
            p + a * r * 0.92 - Y * r.y * 0.184,
            r * (0.29 + 0.27 * u),
            seed + 9 + i,
        );
    }
}

// Recessed strips with individual faience teeth catch the side light.
pub(super) fn frieze(b: &mut Builder, p: Vec3, n: Vec3, length: f32, seed: i32) {
    let side = Y.cross(n);
    let count = (length / 1.16) as i32;
    stonework(
        b,
        p,
        n,
        vec3(length * 0.5, 0.62, 0.184),
        0.081,
        Mat::Cloth,
        LAPIS,
    );
    for i in 0..count {
        let dx = ((i as f32 + 0.5) / count as f32 - 0.5) * length;
        if hash(i, seed, 73) > 0.956 {
            continue;
        }
        let at = p + side * dx + n * 0.215;
        stonework(
            b,
            at,
            n,
            vec3(0.43, 0.44, 0.132),
            0.041,
            Mat::Cloth,
            [JADE, CLAY, INK][i as usize % 3],
        );
        let tip = at + n * 0.16;
        rod(
            b,
            tip - side * 0.22 - Y * 0.18,
            tip + Y * 0.21,
            0.043,
            BRASS,
        );
        rod(
            b,
            tip + side * 0.22 - Y * 0.18,
            tip + Y * 0.21,
            0.043,
            BRASS,
        );
    }
}
