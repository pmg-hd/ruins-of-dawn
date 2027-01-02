//! Loads `assets/kit/kit.bin` (packed dungeon pieces) and turns every `Mat` into a renderer material.
use super::{
    level::{
        build::{Builder, Mat},
        shapes::{Buf, Frame3},
    },
    terrain::leaf_sheet,
};
use crate::{assets, chapter::Chapter, gpu::Gpu, render::Renderer, types::*};
use std::{collections::BTreeMap, sync::LazyLock};

mod enamel;
mod mill;

static PIECES: LazyLock<BTreeMap<String, Buf>> = LazyLock::new(|| {
    if !assets::exists("kit/kit.bin") {
        return BTreeMap::new();
    }
    unpack(assets::load("kit/kit.bin")).unwrap_or_else(|| panic!("corrupt kit/kit.bin"))
});

/// See `tools/build_kit.py` for the format.
fn unpack(data: &[u8]) -> Option<BTreeMap<String, Buf>> {
    let mut at = 0;
    let mut take = |n: usize| {
        let s = data.get(at..at + n)?;
        at += n;
        Some(s)
    };
    let mut out = BTreeMap::new();
    let count = u32::from_le_bytes(take(4)?.try_into().ok()?);
    for _ in 0..count {
        let name = take(32)?;
        let end = name.iter().position(|c| *c == 0)?;
        let name = std::str::from_utf8(&name[..end]).ok()?.to_owned();
        let head = take(8)?;
        let size = |k: usize| Some(u32::from_le_bytes(head.get(k..k + 4)?.try_into().ok()?) as usize);
        let (nv, ni) = (size(0)?, size(4)?);
        let mut g = Buf::default();
        for v in take(nv * 16)?.chunks_exact(16) {
            let short = |k: usize| i16::from_le_bytes([v[k], v[k + 1]]) as f32;
            let byte = |k: usize| v[k] as i8 as f32 / 127.0;
            let unit = |k: usize| u16::from_le_bytes([v[k], v[k + 1]]) as f32 / 65535.0;
            g.verts.push(Vertex {
                pos: [short(0) / 4096.0, short(2) / 4096.0, short(4) / 4096.0],
                normal: [byte(6), byte(7), byte(8)],
                uv: [unit(10), unit(12)],
                color: [255, 255, 255, 0],
            });
        }
        g.idx = take(ni * 2)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as u32).collect();
        out.insert(name, g);
    }
    Some(out)
}

pub fn piece(name: &str) -> Option<&'static Buf> {
    PIECES.get(name)
}

/// Corners of the box that contains a piece.
pub fn bounds(name: &str) -> Option<(Vec3, Vec3)> {
    let v = &piece(name)?.verts;
    Some(v.iter().map(|v| Vec3::from(v.pos)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p))))
}

/// Adds a decorative piece to the static geometry.
pub fn place(b: &mut Builder, name: &str, f: Frame3, scale: f32) {
    let Some(p) = piece(name) else { return };
    let mat = if b.area.indoors() { Mat::KitDeep } else { Mat::Kit };
    b.buf(mat, f.at).append(p, Mat4::from_scale_rotation_translation(Vec3::splat(scale), f.rot, f.at));
}

fn texture(gpu: &Gpu, r: &mut Renderer, path: &str, repeat: bool) -> Option<TexId> {
    if !assets::exists(path) {
        return None;
    }
    let img = image::load_from_memory(assets::load(path)).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(r.add_texture(gpu, &TextureData { w, h, rgba: img.into_raw(), srgb: true, repeat }))
}

/// One renderer material per `Mat`.
pub fn materials(gpu: &Gpu, r: &mut Renderer, chapter: Chapter) -> BTreeMap<Mat, MatId> {
    // Both places use glazed roof tiles, plaster and hand-painted timber.
    let port = matches!(chapter, Chapter::Harbour | Chapter::Home);
    let mut town = |n: &str, rep: bool| if port || chapter == Chapter::Orrery { texture(gpu, r, &format!("town/{n}"), rep) } else { None };
    let (plaster, tiles, panes, panes_glow) = (town("plaster.jpg", true), if port { town("tiles.jpg",true) } else { None }, town("panes.png", false), town("panes_glow.png", false));
    let tiles = if chapter == Chapter::Orrery { Some(enamel::glaze(gpu, r)) } else { tiles };
    let home = (chapter == Chapter::Home).then(|| (mill::terrazzo(gpu,r),mill::pine(gpu,r)));
    let mut tex = |n: &str, rep: bool| texture(gpu, r, &format!("kit/{n}"), rep);
    let stone = tex("stone.jpg", true);
    let paving = home.map(|v| v.0).or_else(|| tex("paving.jpg", true));
    let rock = tex("rock.jpg", true);
    let ground = tex("ground.jpg", true);
    let gold = tex("gold.jpg", true);
    let wood = home.map(|v| v.1).or_else(|| tex("wood.jpg", true));
    let kit = tex("kit_out.png", false);
    let kit_deep = tex("kit_deep.png", false);
    let mural = tex("mural.png", false);
    let mural_glow = tex("mural_glow.png", false);
    let banner = tex("banner.png", false);
    let fall = tex("fall.png", true);
    let ivy = tex("ivy.png", false);
    let shaft = tex("shaft.png", false);
    let mist = tex("mist.png", true);
    let streak = tex("streak.png", false);
    let frieze = tex("frieze.jpg", true);
    let leaf = Some(r.add_texture(gpu, &leaf_sheet()));
    let look = |m: Mat| -> Material {
        let base = Material::default();
        let aether = vec3(0.3, 0.95, 0.95);
        match m {
            Mat::Stone => Material { base: stone, color: vec4(0.9, 0.97, 0.95, 1.0), shade: vec3(0.58, 0.68, 0.86), ..base },
            // Takes the tone of `Stone` below, once the place has chosen it.
            Mat::Carved => Material { base: ground, ..base },
            Mat::StoneDeep => Material { base: stone, color: vec4(0.6, 0.71, 0.82, 1.0), shade: vec3(0.5, 0.57, 0.76), ..base },
            Mat::Paving => Material { base: paving, color: vec4(0.98, 0.98, 0.94, 1.0), shade: vec3(0.6, 0.68, 0.88), ..base },
            Mat::PavingDeep => Material { base: paving, color: vec4(0.64, 0.75, 0.84, 1.0), shade: vec3(0.5, 0.57, 0.76), ..base },
            Mat::Rock => Material { base: rock, color: vec4(0.95, 0.96, 0.98, 1.0), shade: vec3(0.56, 0.62, 0.86), ..base },
            Mat::Ground | Mat::Path => Material { base: ground, shade: vec3(0.5, 0.66, 0.72), ..base },
            Mat::Trim => Material { color: vec4(1.0, 0.97, 0.86, 1.0), emissive: vec3(0.52, 0.46, 0.3), shade: vec3(0.86, 0.8, 0.8), ..base },
            Mat::Marble => Material { base: ground, color: vec4(0.84, 0.9, 0.9, 1.0), shade: vec3(0.58, 0.68, 0.86), double_sided: true, ..base },
            Mat::Gold => Material { base: gold, color: vec4(1.0, 0.93, 0.76, 1.0), shade: vec3(0.76, 0.68, 0.7), emissive: vec3(0.05, 0.035, 0.01), ..base },
            Mat::Frieze => Material { base: frieze, shade: vec3(0.74, 0.62, 0.62), emissive: vec3(0.04, 0.03, 0.01), ..base },
            Mat::Wood => Material { base: wood, shade: vec3(0.55, 0.52, 0.72), ..base },
            Mat::Kit => Material { base: kit, color: vec4(0.88, 0.9, 0.9, 1.0), shade: vec3(0.6, 0.64, 0.84), double_sided: true, ..base },
            Mat::KitDeep => Material { base: kit_deep, double_sided: true, shade: vec3(0.48, 0.54, 0.84), ..base },
            Mat::Glow => Material { color: aether.extend(1.0), emissive: aether * 1.7, shading: Shading::Unlit, ..base },
            Mat::Ember => Material { color: vec4(1.0, 0.8, 0.45, 1.0), emissive: vec3(1.5, 0.8, 0.3), shading: Shading::Unlit, ..base },
            Mat::Mural => Material { base: mural, emissive_tex: mural_glow, emissive: vec3(1.5, 1.5, 1.5), ..base },
            Mat::Rune => Material { color: vec4(0.2, 0.32, 0.5, 1.0), emissive: vec3(0.0, 0.03, 0.05), ..base },
            Mat::Leaf => Material { base: leaf, shading: Shading::Foliage, alpha: Alpha::Cutout, double_sided: true, shade: vec3(0.46, 0.62, 0.74), ..base },
            Mat::Vine => Material { base: ivy, shading: Shading::Foliage, alpha: Alpha::Cutout, double_sided: true, shade: vec3(0.5, 0.64, 0.74), ..base },
            Mat::Banner => Material { base: banner, shading: Shading::Foliage, alpha: Alpha::Cutout, double_sided: true, shade: vec3(0.56, 0.6, 0.8), ..base },
            Mat::Grass => Material { shading: Shading::Foliage, double_sided: true, shade: vec3(0.5, 0.68, 0.72), ..base },
            Mat::Fall => Material { base: fall, color: vec4(0.86, 0.98, 1.0, 0.92), shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..base },
            Mat::Streak => {
                Material { base: streak, color: vec4(0.95, 1.0, 1.0, 0.8), shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..base }
            }
            Mat::Shaft => Material { base: shaft, color: vec4(0.8, 0.93, 1.0, 0.34), shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..base },
            Mat::Mist => Material { base: mist, color: vec4(0.24, 0.62, 0.8, 0.6), shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..base },
            Mat::Plaster => Material { base: plaster, shade: vec3(0.7, 0.6, 0.74), ..base },
            Mat::Tiles => Material { base: tiles, shade: vec3(0.68, 0.54, 0.7), ..base },
            Mat::Pane => Material { base: panes, emissive_tex: panes_glow, emissive: vec3(1.1, 1.1, 1.1), alpha: Alpha::Cutout, shade: vec3(0.68, 0.6, 0.76), ..base },
            Mat::Cloth => Material { double_sided: true, shade: vec3(0.7, 0.62, 0.76), ..base },
            // Each sheet has two sides of its own.
            Mat::Sail => Material { shading: Shading::Cloth, shade: vec3(0.72, 0.64, 0.78), ..base },
            Mat::Ware => Material { shading: Shading::Ware, shade: vec3(0.66, 0.56, 0.72), ..base },
            Mat::Magma => Material { shading: Shading::Magma, ..base },
            Mat::Silver => Material { shading: Shading::Mirror, ..base },
            Mat::Water => Material { color: vec4(0.2, 0.62, 0.74, 1.0), shading: Shading::Water, double_sided: true, ..base },
        }
    };
    let mut list: Vec<(Mat, Material)> = Mat::ALL.into_iter().map(|m| {
        let d = look(m);
        if chapter == Chapter::Home {
            match m {
                Mat::Wood => return (m,Material { shading:Shading::Timber, color:vec4(1.,0.968,0.929,1.), shade:vec3(0.713,0.757,0.837), ..d }),
                Mat::Ground => return (m,Material { color:vec4(0.723,0.889,0.534,1.), shade:vec3(0.653,0.728,0.745), ..d }),
                // Glazing for the aquarium. Its clear face catches blue sky above the fish.
                Mat::Pane => return (m,Material { color:vec4(0.236,0.811,0.909,0.155), double_sided:true, alpha:Alpha::Blend, ..Material::default() }),
                _ => {}
            }
        }
        if port {
            let (tone, shading) = match m {
                Mat::Stone => (vec3(0.946,0.883,0.767), Shading::Ashlar),
                Mat::StoneDeep => (vec3(0.542,0.686,0.744), Shading::Ashlar),
                Mat::Paving => (vec3(0.966,0.912,0.861), Shading::Inlay),
                Mat::PavingDeep => (vec3(0.564,0.642,0.725), Shading::Inlay),
                Mat::Rock => (vec3(0.862,0.828,0.777), Shading::Masonry),
                Mat::Plaster => (vec3(1.,0.952,0.905), Shading::Masonry),
                Mat::Wood => (vec3(0.966,0.827,0.684), Shading::Timber),
                Mat::Gold => return (m, Material { shading: Shading::Bronze,
                    color: vec4(0.997,0.864,0.571,1.), shade:vec3(0.7,0.494,0.326), ..Material::default() }),
                Mat::Trim => (vec3(0.919,0.903,0.853), Shading::Bronze),
                Mat::Tiles => (vec3(0.973,0.904,0.854), Shading::Glaze),
                Mat::Marble => (vec3(0.994,0.979,0.904), Shading::Alabaster),
                Mat::Cloth => (vec3(0.997,0.994,0.964), Shading::Weave),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive:d.emissive * 0.081, ..d });
        }
        if chapter == Chapter::Orrery {
            let (tone, shading) = match m {
                Mat::Stone => (vec3(0.94, 0.83, 0.68), Shading::Masonry),
                Mat::Paving => (vec3(0.96, 0.88, 0.76), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.55, 0.64, 0.7), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.48, 0.58, 0.64), Shading::Masonry),
                Mat::Tiles => (vec3(0.93, 0.98, 1.), Shading::Masonry),
                Mat::Marble | Mat::Rock | Mat::Plaster => (d.color.truncate(), Shading::Masonry),
                Mat::Gold => (vec3(0.98, 0.78, 0.55), Shading::Bronze),
                Mat::Trim => (vec3(0.99, 0.83, 0.5), Shading::Bronze),
                _ => return (m, d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.15, ..d });
        }
        if chapter == Chapter::Lagoon {
            if m == Mat::Pane {
                return (m, Material { color: vec4(0.32,0.47,0.51,1.), emissive:vec3(0.65,0.41,0.16), ..d });
            }
            let (tone, shading) = match m {
                Mat::Wood => (vec3(0.96,0.76,0.56), Shading::Timber),
                Mat::Stone => (vec3(0.94,0.85,0.71), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.37,0.49,0.52), Shading::Masonry),
                Mat::Paving => (vec3(0.93,0.801,0.66), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.52,0.57,0.58), Shading::Masonry),
                Mat::Plaster => (vec3(1.,0.927,0.824), Shading::Masonry),
                Mat::Rock => (vec3(0.58,0.63,0.62), Shading::Masonry),
                Mat::Ground => (vec3(0.93,0.83,0.64), Shading::Masonry),
                Mat::Tiles => (vec3(1.,0.94,0.83), Shading::Masonry),
                Mat::Marble => (vec3(0.99,1.,1.), Shading::Glaze),
                Mat::Gold => (vec3(1.,0.64,0.34), Shading::Bronze),
                Mat::Trim => (vec3(0.97,0.83,0.59), Shading::Bronze),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.13, ..d });
        }
        if chapter == Chapter::Roots {
            let (tone, shading) = match m {
                Mat::Rock => (vec3(0.824,0.826,0.752), Shading::Tufa),
                Mat::Stone => (vec3(0.974,0.861,0.651), Shading::Ashlar),
                Mat::StoneDeep => (vec3(0.528,0.692,0.684), Shading::Ashlar),
                Mat::Paving => (vec3(0.954,0.864,0.678), Shading::Inlay),
                Mat::PavingDeep => (vec3(0.548,0.697,0.695), Shading::Inlay),
                Mat::Tiles => (vec3(0.34,0.718,0.682), Shading::Glaze),
                Mat::Plaster => (vec3(0.853,0.792,0.668), Shading::Masonry),
                Mat::Wood => (vec3(0.793,0.557,0.338), Shading::Timber),
                Mat::Gold => return (m, Material { shading:Shading::Bronze, color:vec4(0.951,0.882,0.649,1.), shade:vec3(0.643,0.532,0.489), ..Material::default() }),
                Mat::Cloth => (vec3(0.987,0.977,0.968), Shading::Weave),
                // Bark of the great ceiba: pale and fibrous, painted by its vertices.
                Mat::KitDeep => return (m, Material { shading: Shading::Timber, color: vec4(0.93,0.868,0.752,1.), shade: vec3(0.62,0.58,0.7), ..Material::default() }),
                Mat::Trim => (vec3(0.949,0.862,0.758), Shading::Bronze),
                Mat::Marble => (vec3(0.928,0.988,0.957), Shading::Alabaster),
                Mat::Glow => return (m, Material { color:vec4(0.544,0.952,0.794,1.), emissive:vec3(0.156,0.528,0.431), ..d }),
                Mat::Ember => return (m, Material { color:vec4(1.,0.764,0.432,1.), emissive:vec3(0.618,0.261,0.047), ..d }),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive:d.emissive * 0.073, ..d });
        }
        if chapter == Chapter::Basalt {
            let (tone, shading) = match m {
                Mat::Pane => return (m, Material { shading: Shading::Obsidian, ..Material::default() }),
                Mat::Stone => (vec3(0.752,0.719,0.659), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.476,0.53,0.62), Shading::Basalt),
                Mat::Paving => (vec3(0.804,0.765,0.642), Shading::Ashlar),
                Mat::PavingDeep => (vec3(0.52,0.57,0.609), Shading::Ashlar),
                Mat::Wood => (vec3(0.824,0.473,0.28), Shading::Timber),
                Mat::Tiles => (vec3(1.0,0.772,0.622), Shading::Glaze),
                Mat::Rock => (vec3(0.429,0.49,0.625), Shading::Basalt),
                Mat::Gold => (vec3(0.981,0.72,0.342), Shading::Bronze),
                Mat::Trim => (vec3(0.941,0.87,0.79), Shading::Bronze),
                Mat::Marble => (vec3(0.938,0.993,0.98), Shading::Glaze),
                Mat::Glow => return (m, Material { color: vec4(0.27,0.879,0.818,1.), emissive: vec3(0.06,0.377,0.481), ..d }),
                Mat::Ember => return (m, Material { color: vec4(1.,0.691,0.375,1.), emissive: vec3(0.43,0.162,0.035), ..d }),
                _ => return (m, d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.04, ..d });
        }
        if chapter == Chapter::Keep {
            if m == Mat::Pane {
                return (m, Material { color: vec4(0.42,0.24,0.15,1.), emissive:vec3(0.72,0.32,0.079), ..d });
            }
            let (tone, shading) = match m {
                Mat::Wood => (vec3(0.772,0.526,0.449), Shading::Timber),
                Mat::Stone => (vec3(0.934,0.846,0.716), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.476,0.539,0.618), Shading::Ashlar),
                Mat::Tiles => (vec3(0.236,0.412,0.583), Shading::Slate),
                Mat::Paving => (vec3(0.773,0.742,0.718), Shading::Ashlar),
                Mat::PavingDeep => (vec3(0.48,0.471,0.537), Shading::Ashlar),
                Mat::Rock => (vec3(0.716,0.68,0.716), Shading::Masonry),
                Mat::Ground => (vec3(0.91,0.891,0.747), Shading::Masonry),
                Mat::Marble => (vec3(0.984,1.,1.), Shading::Masonry),
                Mat::Gold => (vec3(1.,0.789,0.376), Shading::Bronze),
                Mat::Trim => (vec3(0.99,0.949,0.91), Shading::Bronze),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.12, ..d });
        }
        if chapter == Chapter::Mine {
            if m == Mat::Pane {
                return (m, Material { color: vec4(0.42,0.24,0.15,1.), emissive:vec3(0.72,0.32,0.079), ..d });
            }
            let (tone, shading) = match m {
                Mat::Wood => (vec3(0.92,0.666,0.483), Shading::Timber),
                Mat::Stone => (vec3(0.908,0.76,0.657), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.421,0.45,0.573), Shading::Masonry),
                Mat::Paving => (vec3(0.815,0.719,0.643), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.48,0.471,0.537), Shading::Masonry),
                Mat::Rock => (vec3(0.953,0.697,0.563), Shading::Ore),
                Mat::Ground => (vec3(0.91,0.692,0.498), Shading::Ore),
                Mat::Marble => (vec3(0.984,1.,1.), Shading::Bronze),
                Mat::Gold => (vec3(1.,0.619,0.24), Shading::Bronze),
                Mat::Trim => (vec3(0.99,0.949,0.91), Shading::Bronze),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.12, ..d });
        }
        if chapter == Chapter::Pass {
            if m == Mat::Pane {
                return (m, Material { color: vec4(0.51,0.32,0.19,1.), emissive:vec3(0.81,0.36,0.09), ..d });
            }
            let (tone, shading) = match m {
                Mat::Wood => (vec3(1., 0.83, 0.69), Shading::Timber),
                Mat::Stone => (vec3(0.78, 0.80, 0.87), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.47, 0.56, 0.73), Shading::Masonry),
                Mat::Paving => (vec3(0.91, 0.84, 0.81), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.46, 0.49, 0.63), Shading::Masonry),
                Mat::Rock => (vec3(0.61, 0.68, 0.86), Shading::Masonry),
                Mat::Marble => (vec3(0.76,0.93,1.), Shading::Rime),
                Mat::Ground => (vec3(0.43,0.51,0.68), Shading::Rime),
                Mat::Grass => (vec3(0.68,0.76,0.85), Shading::Foliage),
                Mat::Plaster => (vec3(1., 0.94, 0.85), Shading::Masonry),
                Mat::Gold => (vec3(0.91, 0.55, 0.32), Shading::Bronze),
                Mat::Trim => (vec3(1., 0.83, 0.48), Shading::Bronze),
                _ => return (m,d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.13, ..d });
        }
        if chapter == Chapter::Canopy {
            let (tone, shading) = match m {
                Mat::Wood => (vec3(1., 0.92, 0.73), Shading::Timber),
                Mat::Stone => (vec3(0.76, 0.82, 0.66), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.49, 0.65, 0.57), Shading::Masonry),
                Mat::Rock => (vec3(0.68, 0.74, 0.67), Shading::Masonry),
                Mat::Paving => (vec3(0.9, 0.84, 0.64), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.32, 0.56, 0.53), Shading::Masonry),
                Mat::Gold => (vec3(0.86, 0.53, 0.32), Shading::Bronze),
                Mat::Trim => (vec3(1., 0.83, 0.56), Shading::Bronze),
                _ => return (m, d),
            };
            return (m, Material { shading, color: tone.extend(1.), emissive: d.emissive * 0.12, ..d });
        }
        if chapter == Chapter::Necropolis {
            let (tone, shading) = match m {
                Mat::Stone => (vec3(1., 0.80, 0.59), Shading::Masonry),
                Mat::Paving => (vec3(0.98, 0.89, 0.67), Shading::Masonry),
                Mat::PavingDeep => (vec3(0.72, 0.59, 0.49), Shading::Masonry),
                Mat::StoneDeep => (vec3(0.57, 0.54, 0.58), Shading::Masonry),
                Mat::Marble => (vec3(0.96, 0.89, 0.74), Shading::Masonry),
                Mat::Rock => (vec3(0.98, 0.62, 0.39), Shading::Masonry),
                Mat::Wood => (vec3(0.96, 0.74, 0.57), Shading::Timber),
                Mat::Gold | Mat::Trim => (vec3(1., 0.74, 0.37), Shading::Bronze),
                Mat::Water => return (m, Material { color: vec4(0.13, 0.61, 0.57, 1.), ..d }),
                _ => return (m, d),
            };
            return (m, Material { color: tone.extend(1.), shading, emissive: d.emissive * 0.096, ..d });
        }
        // Sandstone instead of the pale stone of the mountains.
        let (color, shade) = match m {
            // Pale stone of the coast in the evening sun.
            Mat::Stone if port => (vec3(1.0, 0.95, 0.88), vec3(0.7, 0.62, 0.78)),
            Mat::Paving if port => (vec3(0.94, 0.89, 0.84), vec3(0.68, 0.6, 0.78)),
            Mat::StoneDeep if port => (vec3(0.76, 0.68, 0.66), vec3(0.56, 0.5, 0.68)),
            Mat::PavingDeep if port => (vec3(0.8, 0.72, 0.68), vec3(0.56, 0.5, 0.68)),
            Mat::Water if port => (vec3(0.16, 0.56, 0.62), d.shade),
            _ if chapter != Chapter::Court => return (m, d),
            Mat::Stone => (vec3(1.0, 0.88, 0.7), vec3(0.74, 0.6, 0.68)),
            Mat::Paving => (vec3(1.0, 0.9, 0.74), vec3(0.76, 0.63, 0.7)),
            Mat::StoneDeep => (vec3(0.78, 0.66, 0.6), vec3(0.58, 0.48, 0.64)),
            Mat::PavingDeep => (vec3(0.84, 0.72, 0.62), vec3(0.58, 0.48, 0.64)),
            Mat::Rock => (vec3(1.0, 0.82, 0.64), vec3(0.72, 0.55, 0.62)),
            Mat::Marble => (vec3(0.98, 0.88, 0.74), vec3(0.74, 0.62, 0.7)),
            Mat::Ground => (vec3(1.0, 1.0, 1.0), vec3(0.8, 0.64, 0.66)),
            _ => return (m, d),
        };
        (m, Material { color: color.extend(1.0), shade, ..d })
    }).collect();
    let stone = list.iter().find(|(m, _)| *m == Mat::Stone).expect("stone").1.clone();
    for (_, d) in list.iter_mut().filter(|(m, _)| *m == Mat::Carved) {
        // The relief has a grain of its own. On top of it the flecks of the texture would look like concrete.
        *d = if stone.shading == Shading::Toon { Material { base: d.base, ..stone.clone() } } else { Material { base: None, shading: Shading::Masonry, ..stone.clone() } };
    }
    list.into_iter().map(|(m, d)| (m, r.add_material(gpu, &d))).collect()
}
