//! Indigo awnings on the caravan terraces, reed-bound winches at
//! the suspended causeway and a crown of open lotus buds at the summit.
use super::super::shapes::Buf;
use super::{carving::*, *};
use crate::world::terrain::hash;
use std::f32::consts::TAU;

pub(super) fn shade(b: &mut Builder, p: Vec3, n: Vec3, h: f32, w: f32, d: f32, color: Vec3) {
    let s = Y.cross(n);
    let at = |u: f32, v: f32| {
        let sag = (u * PI).sin();
        p + s * ((u - 0.5) * w * 2.)
            + n * (v * d)
            + Y * (h + h * 0.164 * v - 0.86 * sag - (PI * v).sin() * (0.79 + 0.31 * sag)
                + 0.061 * (u * 63.8 + v * 2.).cos())
    };
    for sign in [-1., 1.] {
        let edge = (sign + 1.) * 0.5;
        let foot = p + s * w * sign;
        for z in [0., 1.] {
            let peak = at(edge, z);
            let mut post = Buf::default();
            post.tube(
                &[foot + n * z * d - Y * 0.24, peak + Y * 0.26],
                0.26,
                0.19,
                9,
            );
            b.mesh_hull(&post, Surface::Wood);
            b.buf(Mat::Wood, peak).append(&post, Mat4::IDENTITY);
            let axis = peak - foot - n * z * d;
            for t in [0.11, 0.87, 0.96] {
                let m = peak - axis * (1. - t);
                ring(b, m, Y, 0.267, 0.078, Mat::Gold);
            }
            stud(b, peak + Y * 0.19, Y, 0.27);
            rod(
                b,
                peak - Y * 2.04,
                peak - s * 2.07 * sign - Y * 0.18,
                0.136,
                UMBER,
            );
        }
        b.buf(Mat::Wood, p).tube(
            &[at(edge, 0.) - Y * 0.081, at(edge, 1.) - Y * 0.062],
            0.16,
            0.151,
            10,
        );
        let fringe = at(edge, 1.);
        art::standard(b, fringe - s * sign * 0.76, n, 3.41, 0.63, color);
    }
    for j in 0..9 {
        let f = |u: f32, v: f32| at((j as f32 + u) / 9., v);
        let g = b.buf(Mat::Cloth, p);
        g.tint = if j % 2 == 0 {
            color
        } else {
            color.lerp(SAND, 0.21)
        };
        g.surface(6, 7, f);
        g.tint = if j % 2 == 0 {
            color * 0.82
        } else {
            color.lerp(SAND, 0.4)
        };
        g.surface(6, 7, |u, v| f(1. - u, v) + Y * 0.04);
        g.tint = BRASS;
        g.surface(5, 2, |u, v| {
            f(u, 1.) + Y * (v - 1.) * (0.24 + (u * PI).sin() * 0.27)
        });
        g.tint = Vec3::ONE;
        let seam: Vec<_> = (0..=9).map(|k| f(0., k as f32 / 9.) - Y * 0.021).collect();
        b.buf(Mat::Gold, p).tube(&seam, 0.038, 0.034, 5);
    }
}

pub(super) fn papyrus(b: &mut Builder, p: Vec3, h: f32, r: f32, dye: Vec3) {
    let mut col = Buf::default();
    col.lathe(
        Frame3::at(p),
        &[
            (1.37 * r, -0.27),
            (1.31 * r, 0.62),
            (1.09 * r, 0.87),
            (0.79 * r, 1.14),
            (0.62 * r, h * 0.77),
            (1.4 * r, h - 0.39),
            (1.39 * r, h),
            (0., h),
        ],
        16,
        true,
    );
    b.mesh_hull(&col, Surface::Stone);
    b.buf(Mat::Marble, p).append(&col, Mat4::IDENTITY);
    for i in 0..12 {
        let d = yaw_dir(TAU * i as f32 / 12.);
        let g = b.buf(Mat::Cloth, p);
        g.tint = if i % 2 == 0 { dye } else { JADE };
        g.tube(
            &[
                p + Y * 0.94 + d * r * 0.88,
                p + Y * (h * 0.73) + d * r * 0.627,
                p + Y * (h - 0.44) + d * 1.34 * r,
            ],
            0.146 * r,
            0.271 * r,
            7,
        );
        g.tint = Vec3::ONE;
    }
    for (t, rad) in [
        (0.71, 1.23),
        (1.23, 0.91),
        (h * 0.76, 0.773),
        (h - 0.41, 1.49),
        (h - 0.18, 1.44),
    ] {
        ring(b, p + Y * t, Y, rad * r, 0.097 * r, Mat::Gold);
    }
}

fn winch(b: &mut Builder, p: Vec3, i: usize, tone: Vec3) {
    let mut wheel = Model::new();
    let ring: Vec<_> = (0..=28)
        .map(|k| {
            let a = TAU * k as f32 / 28.;
            Y * a.sin() + Z * a.cos()
        })
        .collect();
    buf(&mut wheel, Mat::Wood).tube(&ring, 0.188, 0.188, 9);
    for i in 0..10 {
        let t = TAU * i as f32 / 10.;
        let dir = Y * t.cos() + Z * t.sin();
        buf(&mut wheel, Mat::Gold).tube(&[Vec3::ZERO, dir * 1.36], 0.117, 0.086, 7);
        let frame = Frame3 {
            at: dir * 1.27,
            rot: Quat::from_rotation_x(t),
        };
        let q = buf(&mut wheel, Mat::Cloth);
        q.tint = tone;
        q.bevel_box(frame, vec3(0.24, 0.207, 0.14), 0.064);
    }
    buf(&mut wheel, Mat::Gold).tube(&[-X * 0.49, X * 0.51], 0.29, 0.29, 9);
    figure(b, wheel, p, Motion::Spool(i));
}

pub(super) fn build(b: &mut Builder) {
    // A winding stair lost in the hanging gardens. Leave the throat
    // clear and anchor the textiles on the facing walls.
    for (f, h) in [(0., 6.), (5., 8.63), (10., 11.36)] {
        for k in [-1., 1.] {
            let c = vec3(-31. + 5.64 * k, 15.76 + h, 130. + 1.36 * f);
            art::standard(
                b,
                c,
                -X * k,
                6.24 - f * 0.17,
                1.04,
                if k > 0. { JADE } else { LAPIS },
            );
        }
    }
    cliffs::arch(b, vec3(-31., 21., 149.), -Z, 7.23, 0.91, 611);
    // The upper courtyard.
    let p = vec3(-28., 21., 177.);
    pylon(b, p, -Z, 16.14, 5.26, 377);
    let urn = vec3(-28., 21., 171.13);
    batter(
        b,
        urn - Y * 0.13,
        -Z,
        vec2(3.07, 2.65),
        vec2(2.28, 1.98),
        2.91,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    lotus::flower(b, urn + Y * 2.86, -Z, 4.16, vec3(0.68, 0.22, 0.82));
    ring(b, urn + Y * 0.09, Y, 4.15, 0.091, Mat::Gold);
    for k in [-1., 1.] {
        let canopy = vec3(if k > 0. { -13.6 } else { -38.01 }, 21., 165.4);
        let n = if k > 0. { -Z } else { X };
        shade(
            b,
            canopy,
            n,
            6.52,
            4.37,
            8.32,
            if k > 0. { PLUM } else { LAPIS },
        );
        for i in 0..2 {
            let t = if i == 0 { -1. } else { 1. };
            let loc = vec3(-27.74 + 12.84 * k, 21., 174.36) + X * (3.7 * t);
            let id = 347 + (12. * k + 4. * t) as i32;
            palm_tree(b, loc, 14.71 + k * 2.27, 5.96, id);
            cliffs::rim(b, loc, 1.41, id);
            reef(b, loc, vec3(1.77, 1.49, 1.67), id + 3);
        }
        let c = vec3(-5.28, 21., 163. + 7.17 * k);
        papyrus(b, c, 11.38, 1.18, if k > 0. { CLAY } else { TURQUOISE });
        let receiver = vec3(25.17, 21., c.z);
        papyrus(b, receiver, 9.72, 1.04, if k > 0. { CLAY } else { JADE });
    }
    // Trace each colour from its marker through a pivot and cable to the
    // drum supported by the high crossbeam.
    for (i, at) in journey::PADS.into_iter().enumerate() {
        let k = if i == 0 { -1. } else { 1. };
        let color = if i == 0 { JADE } else { CLAY };
        let post = vec3(-5.28, 28.72, 163. + 5.96 * k);
        let top = vec3(3.5 + i as f32 * 13., 29.7, 163.);
        for sign in [-1., 1.] {
            let foot = vec3(top.x, 17.03, 163. + 5.72 * sign);
            papyrus(b, foot, 12.76, 0.87, color);
            winch(b, foot + Y * 12.42 - Z * sign * 1.56 - X * 0.45, i, color);
        }
        rod(
            b,
            at + Y * 0.061 + X * 1.87,
            post.with_y(at.y + 0.061),
            0.071,
            color,
        );
        rod(b, post, top + Z * 4.23 * k + Y * 0.65, 0.084, BRASS);
        ring(b, at + Y * 0.026, Y, 2.04, 0.083, Mat::Trim);
        stonework(
            b,
            top + Y * 0.57,
            X,
            vec3(6.19, 0.29, 0.36),
            0.095,
            Mat::Wood,
            Vec3::ONE,
        );
        for j in 0..=i {
            stud(
                b,
                top - X * 0.48 + Z * (2.94 * k + j as f32 * 0.48 * k) + Y * 0.57,
                -X,
                0.184,
            );
        }
    }
    // A lotus court with a green awning marks the landing across the divide.
    shade(b, vec3(51.43, 21., 163.), -X, 7.44, 6.91, 10.94, JADE);
    for (i, (x, z)) in [
        (31., 151.),
        (29., 175.),
        (48., 173.),
        (53., 148.),
        (39.6, 123.12),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 21., z);
        let seed = 779 + 7 * i as i32;
        reef(b, p, vec3(2.26, 1.83, 2.34), seed);
        palm_tree(b, p, 13.76 + hash(i as i32, 35, 1) * 4.14, 6.47, seed);
        cliffs::rim(b, p + X, 1.51, seed);
    }
    frieze(b, vec3(54.91, 27.13, 161.), -X, 33.31, 681);
    frieze(b, vec3(39., 26.08, 179.88), -Z, 29.63, 140);
    obelisk(b, vec3(52.42, 21., 162.85), 14.71, 1.47, -X);
    cliffs::arch(b, vec3(44.5, 21., 131.), Z, 9.7, 1.01, 427);
    for k in [-1., 1.] {
        let p = vec3(44.5 + k * 5.28, 8., 91.42);
        papyrus(b, p, 13.64, 1.12, JADE);
        cliffs::rim(b, p, 1.41, 371);
        let n = -X * k;
        cliffs::strata(
            b,
            vec3(44.5 + k * 6., 6.1, 103.51),
            n,
            34.15,
            21.86,
            1.16,
            779 + (8. * k) as i32,
        );
        art::standard(b, vec3(44.5 + k * 4.31, 26.11, 99.), n, 8.14, 1.76, PLUM);
        let c = vec3(44.5 + 5.64 * k, 26.06, 118.41);
        frieze(b, c, n, 12.17, 649);
    }
}
