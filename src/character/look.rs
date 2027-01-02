//! Materials of each named part of the model.
use crate::{assets, gpu::Gpu, render::Renderer, types::*};
use std::collections::HashMap;

/// Outline thickness in metres at 1 m.
const LINE: f32 = 0.0016;
/// A single black texel: no cloth here.
const NOTHING: &str = "wear/none";
const NO_RELIEF: &str = "wear/none_map";
const UMBER: Vec3 = vec3(0.19, 0.11, 0.10);

struct Look {
    texture: Option<&'static str>,
    /// Shading data instead of colours: the shadow shape of the face; the shade, strokes and gleams of the hair.
    map: Option<&'static str>,
    material: Material,
}

fn look(part: &str) -> Look {
    let m = Material::default();
    let hair = Material { shading: Shading::Hair, shade: vec3(0.95, 0.83, 0.71), outline_color: vec3(0.30, 0.16, 0.075), ..m.clone() };
    let eye = Material { shading: Shading::Eye, shade: vec3(0.8, 0.82, 0.92), ..m.clone() };
    let line = Material { shading: Shading::Eye, alpha: Alpha::Blend, double_sided: true, ..m.clone() };
    let cloth = Material { shading: Shading::Outfit, shade: vec3(0.89, 0.71, 0.67), outline: LINE, outline_color: UMBER, ..m.clone() };
    let (texture, material) = match part {
        "skin" => ("skin", Material { outline_color: vec3(0.21, 0.09, 0.08), ..cloth }),
        // Small folds in the armpits turn inside out as she aims. Her skin shows there, not the line behind it.
        "outfit" => ("outfit", Material { double_sided: true, ..cloth }),
        "face" => ("face", Material { shading: Shading::Face, shade: vec3(0.94, 0.77, 0.76), outline: LINE, outline_color: vec3(0.21, 0.09, 0.08), ..m }),
        "mouth" => ("mouth", eye),
        "eye_white" => ("eye_white", eye),
        "iris" => ("iris", Material { alpha: Alpha::Cutout, ..eye }),
        "eye_light" => ("eye_light", Material { emissive: Vec3::splat(0.4), ..line }),
        "eyeline" => ("eyeline", line),
        "lash" => ("lash", line),
        "brow" => ("brow", Material { through_hair: true, ..line }),
        "hair" => ("hair", Material { double_sided: true, outline: 1.2 * LINE, ..hair }),
        "elastic" => return Look {
            texture: None, map: None,
            material: Material { shading: Shading::Skin, color: vec4(0.040, 0.028, 0.028, 1.0), double_sided: true, ..cloth },
        },
        "gear" => ("gear", cloth),
        // Separate clothes. Their sheets arrive with the outfit, see `Wardrobe::change`.
        "choker" => ("wear/choker", cloth),
        "garment" => (NOTHING, Material { double_sided: true, ..cloth }),
        _ => return Look { texture: None, map: None, material: cloth },
    };
    let map = match part {
        "face" => Some("face_map"),
        "hair" => Some("hair_map"),
        "garment" => Some(NO_RELIEF),
        _ => None,
    };
    Look { texture: Some(texture), map, material }
}

/// Registers materials, sharing the textures that several parts use.
#[derive(Default)]
pub struct Wardrobe {
    textures: HashMap<&'static str, TexId>,
    slots: HashMap<String, MatId>,
}

impl Wardrobe {
    pub fn material(&mut self, gpu: &Gpu, r: &mut Renderer, part: &str) -> MatId {
        if let Some(id)=self.slots.get(part) { return *id; }
        let Look { texture, map, mut material } = look(part);
        let mut load = |name| *self.textures.entry(name).or_insert_with(|| r.add_texture(gpu, &decode(name)));
        material.base = texture.map(&mut load);
        material.emissive_tex = map.map(&mut load);
        let id=r.add_material(gpu, &material);
        self.slots.insert(part.to_owned(),id);
        id
    }

    pub fn change(&self,gpu:&Gpu,r:&mut Renderer,old:super::Outfit,next:super::Outfit) {
        if old==next{return;}
        let replace=|r:&mut Renderer,part:&str,name:&str|{
            let mut m=look(part).material;
            m.base=Some(self.textures[part]);
            r.rebind(gpu,self.slots[part],&m,&[(self.textures[part],decode(name))]);
        };
        if old.garment() || next.garment() {
            // Colour and relief of the cloth, or a texel in their place to free the memory.
            let (cloth,relief)=if next.garment() {
                (format!("wear/{}_cloth",next.key()),format!("wear/{}_relief_map",next.key()))
            } else {(NOTHING.to_owned(),NO_RELIEF.to_owned())};
            let mut m=look("garment").material;
            let (base,map)=(self.textures[NOTHING],self.textures[NO_RELIEF]);
            (m.base,m.emissive_tex)=(Some(base),Some(map));
            r.rebind(gpu,self.slots["garment"],&m,&[(base,decode(&cloth)),(map,decode(&relief))]);
        }
        let name=match next {
            super::Outfit::Expedition => "outfit".to_owned(),
            _=> format!("wear/{}",next.key()),
        };
        replace(r,"outfit",&name);
        if old.gear()!=next.gear(){replace(r,"gear",next.gear());}
        if old.skin()!=next.skin(){replace(r,"skin",next.skin());}
    }
}

/// The files are embedded, so a failure here is a packaging mistake; pink makes it obvious without stopping the game.
fn decode(name: &str) -> TextureData {
    if matches!(name, NOTHING | NO_RELIEF) {
        return TextureData { w: 1, h: 1, rgba: vec![0, 0, 0, 255], srgb: name == NOTHING, repeat: false };
    }
    let png = assets::load(&format!("kaia/{name}.png"));
    match image::load_from_memory(png) {
        Ok(i) => {
            let i = i.into_rgba8();
            // Straps wrap the gear texture several times around a limb.
            let repeat = name == "gear" || name.ends_with("_gear");
            TextureData { w: i.width(), h: i.height(), rgba: i.into_raw(), srgb: !name.ends_with("_map"), repeat }
        }
        Err(e) => {
            log::error!("kaia/{name}.png: {e}");
            TextureData { w: 1, h: 1, rgba: vec![255, 0, 255, 255], srgb: true, repeat: false }
        }
    }
}
