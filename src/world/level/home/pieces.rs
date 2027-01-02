//! What Blender made for the house: loungers, the swallow, the painters and what to hide behind. See `tools/build_home.py`.
use super::*;
use crate::{assets, world::level::{build::tile, shapes::box_uv}};
use std::{collections::BTreeMap, sync::LazyLock};

static ALL: LazyLock<BTreeMap<String, Model>> =
    LazyLock::new(|| unpack(assets::load("home/pieces.bin")).expect("home/pieces.bin is damaged"));

pub(super) fn unpack(data: &[u8]) -> Option<BTreeMap<String, Model>> {
    let mut rest = data.strip_prefix(b"RDH1")?;
    let mut take = |n: usize| {
        let (a, b) = rest.split_at_checked(n)?;
        rest = b;
        Some(a)
    };
    let size = |b: &[u8]| Some(u32::from_le_bytes(b.try_into().ok()?) as usize);
    let text = |b: &[u8]| Some(std::str::from_utf8(b).ok()?.trim_end_matches('\0').to_string());
    let mut out: BTreeMap<String, Model> = BTreeMap::new();
    for _ in 0..size(take(4)?)? {
        let (name, mat) = (text(take(24)?)?, text(take(8)?)?);
        let (nv, ni) = (size(take(4)?)?, size(take(4)?)?);
        let mat = match mat.as_str() {
            "Wood" => Mat::Wood,
            "Gold" => Mat::Gold,
            "Cloth" => Mat::Cloth,
            "Trim" => Mat::Trim,
            "Ember" => Mat::Ember,
            _ => return None,
        };
        let mut g = Buf::default();
        for v in take(nv * 16)?.as_chunks::<16>().0 {
            let p = [0, 2, 4].map(|k| i16::from_le_bytes([v[k], v[k + 1]]) as f32 / 4096.);
            let n = [8, 9, 10].map(|k| v[k] as i8 as f32 / 127.);
            g.verts.push(Vertex {
                pos: p,
                normal: n,
                uv: box_uv(p.into(), n.into(), tile(mat)),
                color: [v[12], v[13], v[14], 0],
            });
        }
        g.idx = take(ni * 2)?
            .as_chunks::<2>().0
            .iter()
            .map(|c| u16::from_le_bytes(*c) as u32)
            .collect();
        out.entry(name).or_default().insert(mat, g);
    }
    rest.is_empty().then_some(out)
}

pub(super) fn model(name: &str) -> Model {
    ALL.get(name).unwrap_or_else(|| panic!("no piece {name}")).clone()
}

/// Becomes part of the scenery. What stops her is up to the caller.
pub(super) fn place(b: &mut Builder, name: &str, at: Vec3, yaw: f32) {
    for (mat, g) in &ALL[name] {
        b.buf(*mat, at).append(g, Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at));
    }
}

/// The same with a box around it: `half` of its size, standing on the ground.
pub(super) fn solid(b: &mut Builder, name: &str, at: Vec3, yaw: f32, half: Vec3) {
    place(b, name, at, yaw);
    b.hull_at(Frame3::yaw(at + Y * half.y, yaw), half, Surface::Wood);
}
