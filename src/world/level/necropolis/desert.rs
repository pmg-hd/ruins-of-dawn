//! Continuous sand sea for the high viewpoint. The heights roll off
//! below the foundations in the inhabited part of the valley.
use super::super::shapes::{Buf, box_uv};
use super::*;
use crate::world::terrain::{dune, hash, mesa, noise, smooth};

pub(super) fn dunes(b: &mut Builder) {
    b.area = Area::Vista;
    let center = vec3(46., -10., 52.);
    let mut ground = Buf::default();
    for i in -54..=54 {
        for j in -54..=54 {
            let vertex = |x: f32, z: f32| {
                let p = center + vec3(x * 7.56, 0., z * 7.56);
                let slope = smooth(138., 275., p.distance(center));
                let f = noise(p * 0.026) * 7.01 + 1.26 * (p.x * 0.124 + p.z * 0.055).sin();
                let h = -10.21 + f + slope * (f * 1.18 + 7.16);
                p.with_y(h)
            };
            let p = vertex(i as f32, j as f32);
            let normal = (vertex(i as f32, j as f32 + 0.07) - p)
                .cross(vertex(i as f32 + 0.07, j as f32) - p)
                .normalize_or(Y);
            let color = dune(vec2(p.x, p.z)) * vec3(1.07, 0.86, 0.78);
            let id = ground.vert(p, normal, box_uv(p, normal, 9.13), color, 0.);
            if i > -54 && j > -54 {
                ground.tri(id - 110, id - 109, id);
                ground.tri(id - 110, id, id - 1);
            }
        }
    }
    b.buf(Mat::Ground, center).append(&ground, Mat4::IDENTITY);
    for i in 0..37 {
        let a = i as f32 * 2. * PI / 37.;
        let f = hash(i, 747, 73);
        let q = center + yaw_dir(a) * (272. + f * 76.);
        let r = 17. + hash(i, 149, 33) * 31.;
        let h = 27. + (a * 7.).sin() * 14. + f * 33.;
        mesa(b, q - Y * 5., r, h, i + 17);
        if i % 3 == 0 {
            mesa(b, q + X * r * 0.8 - Y * 7., r * 0.74, h * 0.64, 65 + i);
        }
    }
    // The gap behind the dock is the blind end of the same valley.
    for (i, (x, z, r, h)) in [
        (67.8, 140., 12., 27.3),
        (74.92, 148., 16., 36.61),
        (88., 136., 9.4, 23.5),
        (77., 163., 12., 31.4),
        (54., 192., 20., 47.5),
        (83., 213., 35., 42.31),
        (139., 185., 12., 37.7),
        (167., 186., 18., 34.1),
        (119., 190., 16., 39.1),
        (95., 199., 14., 34.3),
        (51., 221., 26., 54.1),
    ]
    .into_iter()
    .enumerate()
    {
        mesa(b, vec3(x, -14., z), r, h, 941 + i as i32);
        for j in 0..4 {
            let phase = j as f32 * 2.27 + i as f32;
            let q = vec3(
                x + r * 0.38 * phase.cos(),
                h - 16.1,
                z + r * 0.38 * phase.sin(),
            );
            crate::world::terrain::palm(
                b,
                q,
                6.27 + hash(i as i32, j, 421) * 8.13,
                891 + i as u32 * 7 + j as u32,
            );
        }
    }
}
