//! Buildings are designed around their instruments. Openings and the
//! route share the wall mesh, including reveals and the inside of vaults.
use super::*;
mod lower;
mod upper;
pub(super) use upper::{lantern_walk, mirror_bench};

pub(super) fn lantern(b: &mut Builder, hook: Vec3, drop: f32, cold: bool) {
    let q = hook - Y * drop;
    let mount = Frame3::at(q);
    b.buf(Mat::Gold, q)
        .tube(&[hook, q + Y * 0.63], 0.042, 0.035, 7);
    b.buf(Mat::Gold, q).lathe(
        mount,
        &[
            (0., -0.85),
            (0.16, -0.62),
            (0.47, -0.42),
            (0.47, -0.32),
            (0., -0.32),
        ],
        8,
        false,
    );
    b.buf(Mat::Gold, q).lathe(
        mount,
        &[
            (0., 0.34),
            (0.57, 0.34),
            (0.44, 0.48),
            (0.14, 0.59),
            (0.055, 0.76),
            (0., 0.76),
        ],
        8,
        false,
    );
    b.buf(if cold { Mat::Glow } else { Mat::Ember }, q).lathe(
        mount,
        &[(0.29, -0.39), (0.36, -0.22), (0.36, 0.26), (0.28, 0.38)],
        8,
        false,
    );
    for i in 0..4 {
        let at = q + Quat::from_rotation_y(PI * i as f32 / 2.) * X * 0.37;
        b.buf(Mat::Gold, q)
            .tube(&[at - Y * 0.39, at + Y * 0.4], 0.05, 0.04, 6);
    }
    b.level.lamps.push(PointLight {
        pos: q - Y * 0.38,
        color: if cold {
            vec3(0.41, 1., 1.5)
        } else {
            vec3(1.9, 0.84, 0.29)
        },
        radius: 7.6,
    });
}

pub(super) fn bay(
    b: &mut Builder,
    foot: Vec3,
    outward: Vec3,
    width: f32,
    height: f32,
    gap: f32,
    sill: f32,
    spring: f32,
) {
    let yaw = dir_yaw(outward);
    let side = Y.cross(outward);
    let at = Frame3::yaw(foot, yaw);
    let mut wall = Buf {
        ground_shade: 0.38,
        uv_scale: 3.55,
        ..Default::default()
    };
    wall.arched_wall(at, width, height, 0.91, gap, sill, spring);
    b.mesh_hull(&wall, Surface::Stone);
    b.buf(Mat::Stone, foot).append(&wall, Mat4::IDENTITY);
    let arch = Frame3::yaw(foot + Y * spring, yaw);
    b.buf(Mat::PavingDeep, foot)
        .arch(arch, gap - 0.09, 0.49, 1.18, 0., PI);
    b.buf(Mat::Gold, foot)
        .arch(arch, gap + 0.39, 0.076, 1.52, 0., PI);
    for d in [-1., 1.] {
        let edge = foot + side * d * (gap * 0.5 + 0.17);
        b.show_at(
            Mat::PavingDeep,
            Frame3::yaw(edge + Y * (0.5 * spring), yaw),
            vec3(0.22, spring * 0.5, 0.55),
            Vec3::ONE,
        );
        for y in [0.23, spring - 0.16] {
            b.show_at(
                Mat::Marble,
                Frame3::yaw(edge + Y * y, yaw),
                vec3(0.33, 0.16, 0.68),
                Vec3::ONE,
            );
        }
    }
    if sill > 0. {
        let base = foot + Y * sill;
        for t in [-1., 1.] {
            super::super::town::pane(
                b,
                base - Y * 0.63 + outward * 0.18 * t,
                outward * t,
                gap + 0.91,
                super::super::town::Pane::GothicLit,
            );
        }
        b.solid_at(
            Mat::PavingDeep,
            Frame3::yaw(base + Y * (spring - sill + gap * 0.5) * 0.5, yaw),
            vec3(gap * 0.5, (spring - sill + gap * 0.5) * 0.5, 0.1),
        );
        b.show_at(
            Mat::Marble,
            Frame3::yaw(base, yaw),
            vec3(gap * 0.63, 0.17, 0.77),
            Vec3::ONE,
        );
        b.buf(Mat::Gold, foot)
            .tube(&[base, arch.at + Y * gap * 0.5], 0.09, 0.06, 8);
        ring(b, arch.at, side, Y, gap * 0.28, 0.066, Mat::Gold);
        b.level.lamps.push(PointLight {
            pos: arch.at - outward * 1.12 - Y * 0.86,
            color: vec3(1.31, 0.72, 0.24),
            radius: 7.,
        });
    }
}

fn iris(b: &mut Builder) {
    let rise = 9.8;
    let center = M + Y * rise;
    let radius = 10.35;
    let w = 2. * radius * (PI / 8.).tan();
    for i in 0..8 {
        let a = PI * i as f32 / 4.;
        let d = vec3(a.sin(), 0., a.cos());
        let foot = M + d * radius;
        match i {
            0 => {
                b.solid_at(
                    Mat::StoneDeep,
                    Frame3::at(foot + Y * 4.67),
                    vec3(w * 0.5, 5.13, 0.4),
                );
            }
            4 | 5 | 6 => bay(
                b,
                foot - Y * 0.36,
                d,
                w + 0.42,
                rise + 0.313 - 0.029 * i as f32,
                6.64,
                0.,
                4.48,
            ),
            _ => bay(
                b,
                foot - Y * 0.36,
                d,
                w + 0.42,
                rise + 0.36,
                4.02,
                1.66,
                5.73,
            ),
        }
        let corner = center + d * radius - Y.cross(d) * w * 0.5;
        let dir = (corner - center).normalize();
        b.show_at(
            Mat::Frieze,
            Frame3::yaw(foot + Y * 9.13, a),
            vec3(w * 0.464, 0.36, 0.71),
            Vec3::ONE,
        );
        // Ribbed, open lantern above the circular well. The reversed
        // profile gives the inside of the tiled roof a finished soffit.
        let path = [
            (11.24, 0.),
            (10.3, 1.12),
            (7.8, 3.04),
            (4.4, 4.3),
            (2.95, 4.4),
        ];
        let rib: Vec<_> = path
            .iter()
            .map(|(r, h)| center + dir * *r + Y * *h)
            .collect();
        b.buf(Mat::Wood, corner).tube(&rib, 0.26, 0.19, 9);
        if matches!(i, 2 | 4 | 7) {
            lantern(b, corner - dir * 1.7 - Y * 0.05, 5.9, i == 4);
        }
    }
    let roof = Frame3::yaw(center, PI / 8.);
    b.buf(Mat::Tiles, center).lathe(
        roof,
        &[
            (12.08, 0.),
            (11.5, 0.21),
            (10.54, 1.32),
            (7.95, 3.23),
            (4.48, 4.54),
            (2.95, 4.7),
        ],
        8,
        false,
    );
    b.buf(Mat::Plaster, center).lathe(
        roof,
        &[
            (2.95, 4.45),
            (4.4, 4.35),
            (7.8, 3.09),
            (10.3, 1.17),
            (11.24, 0.),
        ],
        8,
        false,
    );
    for (h, r) in [(0., 12.08), (4.47, 3.07), (4.81, 3.18)] {
        b.buf(Mat::Gold, center).lathe(
            roof,
            &[
                (r - 0.52, h - 0.14),
                (r, h - 0.09),
                (r, h + 0.1),
                (r - 0.48, h + 0.15),
            ],
            8,
            false,
        );
    }
    b.hull_at(
        Frame3::at(M + Z * 9.46 + Y * 3.94),
        vec3(5.14, 4.02, 0.67),
        Surface::Stone,
    );
    b.show_at(
        Mat::PavingDeep,
        Frame3::at(M + Z * 9.14 + Y * 0.67),
        vec3(5.15, 0.69, 0.39),
        Vec3::ONE,
    );
    let dial = M + Y * 4. + Z * 9.;
    let back = Frame3 {
        at: dial + Z * 0.25,
        rot: Quat::from_rotation_arc(Y, -Z),
    };
    b.buf(Mat::PavingDeep, M)
        .cylinder(back, 3.8, 3.71, 0.11, 48);
    for i in 0..24 {
        let a = i as f32 * PI / 12.;
        let d = vec3(a.cos(), a.sin(), 0.);
        b.buf(Mat::Gold, M).tube(
            &[
                dial + d * 3.58,
                dial + d * if i % 3 == 0 { 4.02 } else { 3.74 },
            ],
            0.09,
            0.028,
            7,
        );
    }
    b.buf(Mat::Gold, M).cylinder(
        Frame3 {
            at: dial + Z * 0.22,
            rot: back.rot,
        },
        0.45,
        0.26,
        0.51,
        16,
    );
    for sign in [-1., 1.] {
        let at = dial + X * sign * 4.58;
        b.show_at(
            Mat::PavingDeep,
            Frame3::at(at),
            vec3(0.42, 4.09, 0.49),
            Vec3::ONE,
        );
        b.banner(at - Z * 0.56 + Y * 3.52, -Z, 1.12, 4.01);
    }
}

// The pipe organ's air intake straddles the gap. The bridge moves
// independently inside its truss. Fans flare up towards the open nave.
pub(super) fn wind_gallery(b: &mut Builder, u: Vec3, v: Vec3) {
    for (base, out, h) in [(u, -Z, 7.46), (v, Z, 8.68)] {
        let pier = base + out * 1.85 - Y * 1.11;
        let socket = pier - Y * 12.;
        b.buf(Mat::StoneDeep, pier).lathe(
            Frame3::yaw(pier, PI / 8.),
            &[
                (3.86, -pier.y - 18.),
                (1.64, -13.),
                (1.66, -4.32),
                (2.52, -2.3),
                (2.51, -0.57),
                (2.85, -0.39),
                (2.85, 0.),
            ],
            8,
            false,
        );
        b.buf(Mat::Gold, pier).lathe(
            Frame3::at(pier),
            &[(1.76, -4.28), (2.01, -3.63), (1.91, -3.54)],
            12,
            false,
        );
        let peak = base + Y * h;
        for s in [-1., 1.] {
            let side = X * s;
            let foot = base + side * 4.03;
            let head = foot + Y * (h - 2.26);
            let shoulder = foot - Y * 1.16;
            b.buf(Mat::Wood, foot)
                .tube(&[socket, shoulder, head, peak], 0.47, 0.29, 9);
            b.buf(Mat::Gold, foot).tube(
                &[pier + out * -0.14, shoulder, shoulder + Y * 0.85],
                0.22,
                0.19,
                8,
            );
            b.buf(Mat::Tiles, foot).lathe(
                Frame3::at(foot),
                &[(0.59, -1.), (0.58, 0.72), (0.36, 1.06)],
                10,
                false,
            );
            b.hull_at(
                Frame3::at(foot + Y * 2.19),
                vec3(0.39, 3.04, 0.39),
                Surface::Wood,
            );
            let fan = foot + Y * 0.49;
            for i in 0..5 {
                let k = i as f32;
                let tip = head + side * k * 0.55 + Y * (2.17 - 0.12 * k * k);
                let root = fan + side * (0.09 * k);
                let collar = tip.lerp(root, 0.076);
                b.buf(Mat::Gold, foot).tube(&[root, tip], 0.084, 0.24, 8);
                b.buf(Mat::PavingDeep, foot)
                    .tube(&[collar, tip + Y * 0.17], 0.31, 0.18, 8);
                b.buf(Mat::Trim, foot)
                    .tube(&[tip, tip + Y * 0.81], 0.15, 0.018, 7);
            }
            for d in [-0.26, 0.26] {
                let at = foot + out * d;
                b.buf(Mat::Gold, at).tube(
                    &[
                        at + Y * 2.6,
                        at + Y * (h - 3.) - side * 1.05,
                        peak + out * d - Y * 0.47,
                    ],
                    0.105,
                    0.081,
                    8,
                );
            }
        }
        b.buf(Mat::Trim, base)
            .tube(&[peak - Y * 0.41, peak + Y * 1.74], 0.32, 0.027, 9);
    }
    for sign in [-1., 1.] {
        let d = X * sign;
        let a = u + d * 4.03 + Y * 5.2;
        let c = v + d * 4.03 + Y * 6.42;
        let bend = a.lerp(c, 0.5) - Y * 1.24;
        b.buf(Mat::Wood, a).tube(&[a, bend, c], 0.27, 0.24, 9);
        for (k, hook) in [a.lerp(bend, 0.46), bend, bend.lerp(c, 0.54)]
            .into_iter()
            .enumerate()
        {
            lantern(b, hook, if k == 1 { 2.27 } else { 1.76 }, k == 1);
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    lower::build(b);
    iris(b);
}
