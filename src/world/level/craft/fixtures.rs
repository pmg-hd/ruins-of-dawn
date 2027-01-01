//! Tinted joinery, light fittings and bent metal shared by coastal and inland works.
use super::*;
use std::f32::consts::{PI, TAU};
pub(in crate::world::level) fn lamp(b: &mut Builder, p: Vec3, color: Vec3, radius: f32) {
    b.level.lamps.push(PointLight {
        pos: p,
        color,
        radius,
    });
}
pub(in crate::world::level) fn painted(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, c: Vec3, r: f32) {
    let g = b.buf(m, p);
    g.tint = c;
    g.bevel_box(Frame3::at(p), h, r);
    g.tint = Vec3::ONE;
}
pub(in crate::world::level) fn solid(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, c: Vec3) {
    b.show_at(m, Frame3::at(p), h, c);
    b.hull_at(
        Frame3::at(p),
        h - Vec3::splat(0.024),
        if m == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}
pub(in crate::world::level) fn rod(b: &mut Builder, m: Mat, a: Vec3, c: Vec3, r: f32, tone: Vec3) {
    let g = b.buf(m, a);
    g.tint = tone;
    g.tube(&[a, c], r, r, 8);
    g.tint = Vec3::ONE;
}
pub(in crate::world::level) fn beam(b: &mut Builder, a: Vec3, c: Vec3, r: f32, tone: Vec3) {
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.tube(&[a, c], r, r, 8);
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Wood, a).append(&g, Mat4::IDENTITY);
}
pub(in crate::world::level) fn ring(
    g: &mut Buf,
    center: Vec3,
    n: Vec3,
    r: f32,
    w: f32,
    count: usize,
) {
    let side = if n.y.abs() > 0.97 {
        X
    } else {
        Y.cross(n).normalize()
    };
    let up = n.cross(side);
    let path: Vec<_> = (0..=count)
        .map(|i| {
            let a = i as f32 * TAU / count as f32;
            center + (side * a.cos() + up * a.sin()) * r
        })
        .collect();
    g.tube(&path, w, w, 7);
}

pub(in crate::world::level) fn ball(g: &mut Buf, p: Vec3, r: f32) {
    let form: Vec<_> = (0..=8)
        .map(|i| {
            let a = (i as f32 * 0.125 - 0.5) * PI;
            (a.cos().max(0.) * r, a.sin() * r)
        })
        .collect();
    g.lathe(Frame3::at(p), &form, 12, true);
}

pub(in crate::world::level) fn rope(b: &mut Builder, a: Vec3, c: Vec3, sag: f32, r: f32) {
    let path: Vec<_> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.;
            a.lerp(c, t) - Y * 4. * t * (1. - t) * sag
        })
        .collect();
    let mut g = Buf {
        tint: vec3(0.62, 0.39, 0.22),
        ..Default::default()
    };
    g.tube(&path, r, r, 7);
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Cloth, a).append(&g, Mat4::IDENTITY);
}

pub(in crate::world::level) fn part(m: &mut Model, mat: Mat, c: Vec3) -> &mut Buf {
    let g = buf(m, mat);
    g.tint = c;
    g
}
pub(in crate::world::level) fn rivet(g: &mut Buf, at: Vec3, normal: Vec3, r: f32) {
    g.tube(
        &[at - normal * 0.031, at + normal * r * 0.64],
        r,
        r * 0.77,
        7,
    );
}
pub(in crate::world::level) fn box_at(m: &mut Model, mat: Mat, at: Vec3, h: Vec3, c: Vec3) {
    part(m, mat, c).bevel_box(Frame3::at(at), h, 0.024_f32.min(h.min_element() * 0.48));
}
pub(in crate::world::level) fn girder(
    b: &mut Builder,
    a: Vec3,
    c: Vec3,
    w: f32,
    h: f32,
    mat: Mat,
    tone: Vec3,
) {
    let dir = (c - a).normalize();
    let rot = Quat::from_rotation_arc(Z, dir);
    let f = Frame3 {
        at: (a + c) * 0.5,
        rot,
    };
    let half = vec3(w, h, a.distance(c) * 0.5);
    let g = b.buf(mat, f.at);
    g.tint = tone;
    g.bevel_box(f, half, 0.018);
    g.tint = Vec3::ONE;
    b.hull_at(
        f,
        half - Vec3::splat(0.019),
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}
pub(in crate::world::level) fn cast(b: &mut Builder, mat: Mat, at: Vec3, g: &Buf) {
    b.mesh_hull(
        g,
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
    b.buf(mat, at).append(g, Mat4::IDENTITY);
}
pub(in crate::world::level) fn tube(
    b: &mut Builder,
    a: Vec3,
    c: Vec3,
    r: f32,
    mat: Mat,
    tone: Vec3,
) {
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.tube(&[a, c], r, r, 10);
    cast(b, mat, a, &g);
}
