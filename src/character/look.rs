//! Materials of each named part of the model.
use crate::{assets, gpu::Gpu, render::Renderer, types::*};
use std::collections::HashMap;

/// Outline thickness in metres at 1 m.
const LINE: f32 = 0.0016;
const PLUM: Vec3 = vec3(0.16, 0.12, 0.26);
const LEATHER_SHADE: Vec3 = vec3(0.60, 0.50, 0.62);

struct Look {
    texture: Option<&'static str>,
    /// Shading data instead of colours: the shadow shape of the face, the ring of light on the hair.
    map: Option<&'static str>,
    material: Material,
}

fn look(part: &str) -> Look {
    let m = Material::default();
    let hair = Material { shading: Shading::Hair, color: vec4(1.06, 1.045, 1.0, 1.0), shade: vec3(0.95, 0.83, 0.71), outline_color: vec3(0.42, 0.24, 0.1), ..m.clone() };
    let eye = Material { shading: Shading::Eye, shade: vec3(0.8, 0.82, 0.92), ..m.clone() };
    let line = Material { shading: Shading::Eye, alpha: Alpha::Blend, double_sided: true, ..m.clone() };
    let cloth = Material { shading: Shading::Skin, shade: vec3(0.74, 0.65, 0.67), outline: LINE, outline_color: PLUM, ..m.clone() };
    let (texture, material) = match part {
        "skin" => ("skin", Material { shading: Shading::Skin, shade: vec3(0.90, 0.70, 0.70), outline: LINE, outline_color: vec3(0.45, 0.2, 0.24), ..m }),
        "face" => ("face", Material { shading: Shading::Face, shade: vec3(0.94, 0.77, 0.76), outline: LINE, outline_color: vec3(0.45, 0.2, 0.24), ..m }),
        "mouth" => ("mouth", eye),
        "eye_white" => ("eye_white", eye),
        "iris" => ("iris", Material { alpha: Alpha::Cutout, ..eye }),
        "eye_light" => ("eye_light", Material { emissive: Vec3::splat(0.4), ..line }),
        "eyeline" => ("eyeline", line),
        "lash" => ("lash", line),
        "brow" => ("brow", line),
        "hair" => ("hair", Material { double_sided: true, outline: LINE, ..hair }),
        "ribbon" => ("ribbon", Material { shade: vec3(0.58, 0.62, 0.86), double_sided: true, outline: LINE * 0.8, ..cloth }),
        "suit" => ("suit", Material { alpha: Alpha::Cutout, double_sided: true, ..cloth }),
        "boots" => ("boots", Material { double_sided: true, shade: LEATHER_SHADE, ..cloth }),
        "gear" => ("gear", Material { shade: LEATHER_SHADE, ..cloth }),
        "cloth" => ("cloth", cloth),
        "glow" => ("gear", Material { shading: Shading::Unlit, emissive: vec3(0.35, 0.9, 0.9), outline: LINE, ..m }),
        _ => return Look { texture: None, map: None, material: cloth },
    };
    let map = match part {
        "face" => Some("face_map"),
        "hair" => Some("hair_map"),
        _ => None,
    };
    Look { texture: Some(texture), map, material }
}

/// Registers materials, sharing the textures that several parts use.
#[derive(Default)]
pub struct Wardrobe {
    textures: HashMap<&'static str, TexId>,
}

impl Wardrobe {
    pub fn material(&mut self, gpu: &Gpu, r: &mut Renderer, part: &str) -> MatId {
        let Look { texture, map, mut material } = look(part);
        let mut load = |name| *self.textures.entry(name).or_insert_with(|| r.add_texture(gpu, &decode(name)));
        material.base = texture.map(&mut load);
        material.emissive_tex = map.map(&mut load);
        r.add_material(gpu, &material)
    }
}

/// The files are embedded, so a failure here is a packaging mistake; pink makes it obvious without stopping the game.
fn decode(name: &str) -> TextureData {
    let png = assets::load(&format!("kaia/{name}.png"));
    match image::load_from_memory(png) {
        Ok(i) => {
            let i = i.into_rgba8();
            // Straps wrap the gear texture several times around a limb.
            TextureData { w: i.width(), h: i.height(), rgba: i.into_raw(), srgb: !name.ends_with("_map"), repeat: name == "gear" }
        }
        Err(e) => {
            log::error!("kaia/{name}.png: {e}");
            TextureData { w: 1, h: 1, rgba: vec![255, 0, 255, 255], srgb: true, repeat: false }
        }
    }
}
