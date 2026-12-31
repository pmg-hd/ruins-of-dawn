//! Blender bakes (tools/build_wheels.py). Each corner stores xyz in 1/20000
//! radii, a signed unit normal and a material index. Local shaft is +Z.
use super::{
    build::*,
    shapes::{Buf, Frame3, box_uv},
};
use crate::types::*;
use std::f32::consts::TAU;

pub(super) const VALVE: &[u8] = include_bytes!("../../../assets/kit/valve.wheel");
pub(super) const MILL: &[u8] = include_bytes!("../../../assets/kit/mill.wheel");
pub(super) const FAN: &[u8] = include_bytes!("../../../assets/kit/fan.wheel");

pub(super) fn bake(data: &[u8], axis: Vec3, r: f32) -> Model {
    let mut m = Model::new();
    let rot = Quat::from_rotation_arc(Vec3::Z, axis);
    for face in data.chunks_exact(30) {
        let (mat, color) = match face[9] {
            0 => (Mat::Wood, vec3(0.87, 0.69, 0.5)),
            1 => (Mat::StoneDeep, vec3(0.39, 0.44, 0.48)),
            2 => (Mat::Marble, vec3(0.86, 0.47, 0.23)),
            _ => (Mat::Marble, vec3(0.25, 0.52, 0.47)),
        };
        let g = buf(&mut m, mat);
        let start = g.verts.len() as u32;
        for v in face.chunks_exact(10) {
            let read = |i: usize| i16::from_le_bytes([v[i], v[i + 1]]) as f32;
            let p = vec3(read(0), read(2), read(4)) * (r / 20000.);
            let n = vec3(v[6] as i8 as f32, v[7] as i8 as f32, v[8] as i8 as f32).normalize();
            g.vert(rot * p, rot * n, box_uv(p, n, g.uv_scale), color, 0.);
        }
        g.tri(start, start + 1, start + 2);
    }
    m
}

// Keep the apertures between spokes open. Do not put thousands of tiny
// bevels and fasteners into the narrow phase.
pub(super) fn proxy(axis: Vec3, r: f32, fan: bool) -> Buf {
    let mut g = Buf::default();
    let align = Quat::from_rotation_arc(Vec3::Z, axis);
    for i in 0..20 {
        let rot = align * Quat::from_rotation_z(i as f32 * TAU / 20.);
        let x = rot * Vec3::X * r;
        g.bevel_box(
            Frame3 { at: x * 0.91, rot },
            vec3(0.09, 0.145, 0.136) * r,
            0.,
        );
        if i % 2 == 0 {
            let half = if fan {
                vec3(0.36, 0.105, 0.074)
            } else {
                vec3(0.36, 0.048, 0.074)
            };
            g.bevel_box(Frame3 { at: x * 0.49, rot }, half * r, 0.);
            if !fan {
                g.bevel_box(
                    Frame3 { at: x * 0.99, rot },
                    vec3(0.082, 0.04, 0.26) * r,
                    0.,
                );
            }
        }
    }
    g.bevel_box(
        Frame3 {
            at: Vec3::ZERO,
            rot: align,
        },
        vec3(0.18, 0.18, 0.29) * r,
        0.,
    );
    g
}
