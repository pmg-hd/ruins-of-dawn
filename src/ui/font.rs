//! Fonts rasterised once into a single atlas, together with the sprites the painter needs.
//! One texture means the whole interface is a single draw call.
use crate::{assets, i18n, types::*};
use std::collections::{BTreeSet, HashMap};

/// Smallest number of texels per virtual pixel: text stays sharp up to 1440p.
const MIN_DENSITY: f32 = 2.0;
const MAX_DENSITY: f32 = 3.0;
const ATLAS_WIDTH: u32 = 2048;
/// Empty texels around every sprite, so that filtering and mip maps never mix neighbours.
const PADDING: u32 = 4;
const SOFT_SIZE: u32 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// Titles and names.
    Display,
    /// Everything that has to be read.
    Sans,
}

/// Virtual sizes rasterised for each face. Text of any other size scales the next one up.
const DISPLAY_SIZES: [f32; 3] = [23.0, 34.0, 52.0];
const SANS_SIZES: [f32; 3] = [17.0, 21.0, 27.0];
/// Only the letters of the game title exist at this size.
const LOGO_SIZE: f32 = 132.0;

#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub uv_min: Vec2,
    pub uv_max: Vec2,
}
/// Quad of one character, in em units relative to the pen on the baseline (y down).
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub min: Vec2,
    pub size: Vec2,
    pub sprite: Sprite,
}
struct Raster {
    size: f32,
    glyphs: HashMap<char, Glyph>,
}
struct Typeface {
    font: fontdue::Font,
    advance: HashMap<char, f32>,
    /// Height of capitals, in em.
    cap: f32,
    rasters: Vec<Raster>,
}

pub struct Fonts {
    faces: [Typeface; 2],
    /// Fully opaque white, for solid shapes.
    pub white: Vec2,
    /// Radial falloff, for glows and shadows.
    pub soft: Sprite,
    /// One in-engine landscape per playable chapter, in Chapter::ALL order.
    pub pictures: [Sprite; crate::chapter::Chapter::ALL.len()],
    /// The travel desk and the in-flight pass share the very same texture.
    pub chart: Sprite,
    pub portrait: Sprite,
    pub grain: Sprite,
}

/// Every character the fonts provide: Latin-1 plus typographic punctuation.
fn charset() -> impl Iterator<Item = char> {
    ('!'..='~')
        .chain('\u{a1}'..='\u{ff}')
        .chain("–—‘’“”…•".chars())
        .filter(|c| *c != '\u{ad}')
}
/// Letters of the logo in every language.
fn logo_charset() -> BTreeSet<char> {
    i18n::Lang::ALL
        .into_iter()
        .flat_map(|l| {
            i18n::t_in(l, "game.title")
                .to_uppercase()
                .chars()
                .collect::<Vec<_>>()
        })
        .filter(|c| !c.is_whitespace())
        .collect()
}

struct Bitmap {
    w: u32,
    h: u32,
    alpha: Vec<u8>,
}
/// Origins of non-overlapping, padded atlas sprites.
struct Packed {
    height: u32,
    places: Vec<(u32, u32)>,
}
fn pack(bitmaps: &[Bitmap]) -> Packed {
    let mut order: Vec<usize> = (0..bitmaps.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(bitmaps[i].h));
    let mut places = vec![(0, 0); bitmaps.len()];
    // Test the left edge of each free span. A chart is much taller
    // than the landscape photos, so several can stack alongside it.
    let mut skyline = [PADDING; ATLAS_WIDTH as usize];
    let mut starts = vec![PADDING as usize];
    for i in order {
        let b = &bitmaps[i];
        let span = (b.w + PADDING) as usize;
        let (y, x) = starts
            .iter()
            .copied()
            .filter(|&x| x + span <= skyline.len())
            .map(|x| (*skyline[x..x + span].iter().max().unwrap(), x))
            .min()
            .expect("sprite wider than the font atlas");
        places[i] = (x as u32, y);
        skyline[x..x + span].fill(y + b.h + PADDING);
        starts.retain(|&left| left <= x || left > x + span);
        if x + span < skyline.len() {
            starts.push(x + span);
        }
    }
    Packed { height: skyline.into_iter().max().unwrap().next_power_of_two(), places }
}

/// A small, deterministic alpha mask for the journal paper and leather.
/// The fine grain and occasional longer fibres cost a single textured quad.
fn paper_grain() -> Bitmap {
    let (w, h) = (144, 192);
    let mut seed = 0x7183_2ac9_u32;
    let mut noise = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 24) as u8
    };
    let mut alpha: Vec<_> = (0..w * h).map(|_| noise() / 2).collect();
    for _ in 0..180 {
        let start = (noise() as u32 * (h - 1) / 256) * w + noise() as u32 * (w - 9) / 256;
        for j in 0..(2 + noise() as u32 % 7) {
            let texel = &mut alpha[(start + j) as usize];
            *texel = texel.saturating_add(97);
        }
    }
    Bitmap { w, h, alpha }
}

fn soft_disc() -> Bitmap {
    let half = SOFT_SIZE as f32 / 2.0;
    let texel = |i: u32| {
        let p = vec2((i % SOFT_SIZE) as f32 + 0.5, (i / SOFT_SIZE) as f32 + 0.5) - half;
        let d = (p.length() / (half - 1.0)).min(1.0);
        // Gaussian, bent to reach zero exactly at the border.
        ((-4.0 * d * d).exp() * (1.0 - d.powi(4)) * 255.0).round() as u8
    };
    Bitmap {
        w: SOFT_SIZE,
        h: SOFT_SIZE,
        alpha: (0..SOFT_SIZE * SOFT_SIZE).map(texel).collect(),
    }
}

impl Typeface {
    fn load(asset: &str) -> Self {
        let font = fontdue::Font::from_bytes(assets::load(asset), fontdue::FontSettings::default())
            .unwrap_or_else(|e| panic!("bad font {asset}: {e}"));
        let em = |c| font.metrics(c, 1.0);
        Self {
            advance: charset()
                .chain([' '])
                .map(|c| (c, em(c).advance_width))
                .collect(),
            cap: em('H').bounds.height,
            rasters: vec![],
            font,
        }
    }
    /// Smallest raster that covers `size` and has the character.
    fn glyph(&self, c: char, size: f32) -> Option<&Glyph> {
        let fits = self
            .rasters
            .iter()
            .filter(|r| r.size >= size * 0.98)
            .find_map(|r| r.glyphs.get(&c));
        fits.or_else(|| self.rasters.iter().rev().find_map(|r| r.glyphs.get(&c)))
    }
}

impl Fonts {
    /// `max_texture` is the largest texture side the GPU accepts.
    pub fn new(window_height: u32, max_texture: u32) -> (Self, TextureData) {
        let mut density = (window_height as f32 / 720.0).clamp(MIN_DENSITY, MAX_DENSITY);
        loop {
            let (fonts, texture) = Self::rasterise(density);
            if texture.h <= max_texture.max(ATLAS_WIDTH) || density < 1.0 {
                return (fonts, texture);
            }
            density *= 0.8;
        }
    }

    fn rasterise(density: f32) -> (Self, TextureData) {
        let mut faces = [
            Typeface::load("ui/dawn-display.ttf"),
            Typeface::load("ui/dawn-sans.ttf"),
        ];
        let mut bitmaps = vec![
            Bitmap {
                w: 8,
                h: 8,
                alpha: vec![255; 64],
            },
            soft_disc(),
        ];
        let mut origins = vec![];
        let mut add = |face: usize, size: f32, c: char, faces: &[Typeface; 2]| {
            let (m, alpha) = faces[face].font.rasterize(c, size * density);
            let em = size * density;
            let min = vec2(m.xmin as f32, -(m.ymin as f32) - m.height as f32) / em;
            origins.push((
                face,
                size,
                c,
                min,
                vec2(m.width as f32, m.height as f32) / em,
            ));
            bitmaps.push(Bitmap {
                w: m.width as u32,
                h: m.height as u32,
                alpha,
            });
        };
        for c in charset() {
            DISPLAY_SIZES.iter().for_each(|s| add(0, *s, c, &faces));
            SANS_SIZES.iter().for_each(|s| add(1, *s, c, &faces));
        }
        logo_charset()
            .into_iter()
            .for_each(|c| add(0, LOGO_SIZE, c, &faces));

        // At 720p–1440p keep the whole interface in one 2048² texture.
        // Higher densities already need a taller atlas, so use the source art.
        let illustration = |file: &str, width: u32| {
            let bytes = assets::load(&format!("ui/atlas/{file}"));
            let img = image::load_from_memory(bytes).expect("embedded atlas illustration").to_rgba8();
            if density > MIN_DENSITY || img.width() <= width {
                img
            } else {
                let height = (img.height() * width + img.width() / 2) / img.width();
                image::imageops::resize(&img, width, height, image::imageops::FilterType::Triangle)
            }
        };
        let grain = bitmaps.len();
        bitmaps.push(paper_grain());
        let first_picture = bitmaps.len();
        let pictures = crate::chapter::Chapter::ALL.map(|chapter| {
            use crate::chapter::Chapter;
            let file = match chapter {
                Chapter::Home => unreachable!("home is outside the atlas"),
                Chapter::Canopy => "canopy.jpg",
                Chapter::Pass => "pass.jpg",
                Chapter::Roots => "roots.jpg",
                Chapter::Mine => "mine.jpg",
                Chapter::Keep => "keep.jpg",
                Chapter::Lagoon => "lagoon.jpg",
                Chapter::Orrery => "orrery.jpg",
                Chapter::Basalt => "basalt.jpg",
                Chapter::Prologue => "prologue.jpg",
                Chapter::Court => "court.jpg",
                Chapter::Harbour => "harbour.jpg",
                Chapter::Necropolis => "necropolis.jpg",
            };
            illustration(file, 352)
        });
        let mut pictures = Vec::from(pictures);
        let face_index = first_picture + pictures.len();
        pictures.push(illustration("kaia.png", 144));
        let chart_index = face_index + 1;
        pictures.push(illustration("archipelago.png", 1024));
        bitmaps.extend(pictures.iter().map(|picture| Bitmap {
            w: picture.width(),
            h: picture.height(),
            alpha: vec![],
        }));
        let packed = pack(&bitmaps);
        let atlas_size = vec2(ATLAS_WIDTH as f32, packed.height as f32);
        let sprite = |i: usize| {
            let (x, y) = packed.places[i];
            let min = vec2(x as f32, y as f32);
            let size = vec2(bitmaps[i].w as f32, bitmaps[i].h as f32);
            Sprite {
                uv_min: min / atlas_size,
                uv_max: (min + size) / atlas_size,
            }
        };
        for (face, sizes) in [(0, &DISPLAY_SIZES[..]), (1, &SANS_SIZES[..])] {
            let logo = (face == 0).then_some(LOGO_SIZE);
            let rasters = sizes.iter().copied().chain(logo);
            faces[face].rasters = rasters
                .map(|size| Raster {
                    size,
                    glyphs: HashMap::new(),
                })
                .collect();
        }
        for (n, (face, size, c, min, extent)) in origins.into_iter().enumerate() {
            let glyph = Glyph {
                min,
                size: extent,
                sprite: sprite(n + 2),
            };
            if let Some(r) = faces[face].rasters.iter_mut().find(|r| r.size == size) {
                r.glyphs.insert(c, glyph);
            }
        }
        let white = sprite(0);
        let fonts = Self {
            faces,
            white: (white.uv_min + white.uv_max) * 0.5,
            soft: sprite(1),
            pictures: std::array::from_fn(|i| sprite(first_picture + i)),
            chart: sprite(chart_index),
            portrait: sprite(face_index),
            grain: sprite(grain),
        };
        let mut texture = compose(&bitmaps[..first_picture], &packed);
        for (picture, &(x, y)) in pictures.iter().zip(&packed.places[first_picture..]) {
            let stride = picture.width() as usize * 4;
            for (row, bytes) in picture.as_raw().chunks_exact(stride).enumerate() {
                let start = ((y as usize + row) * ATLAS_WIDTH as usize + x as usize) * 4;
                texture.rgba[start..start + stride].copy_from_slice(bytes);
            }
        }
        (fonts, texture)
    }

    fn face(&self, f: Face) -> &Typeface {
        &self.faces[f as usize]
    }
    /// Characters without a glyph fall back to `?` so that they are noticed but never fatal.
    pub fn glyph(&self, face: Face, size: f32, c: char) -> Option<&Glyph> {
        if c.is_whitespace() {
            return None;
        }
        self.face(face)
            .glyph(c, size)
            .or_else(|| self.face(face).glyph('?', size))
    }
    /// Pen movement from `c` to `next`, in em.
    pub fn advance(&self, face: Face, c: char, next: Option<char>) -> f32 {
        let f = self.face(face);
        let c = if c == '\u{a0}' { ' ' } else { c };
        if c == '\u{2003}' {
            return 1.0;
        }
        let base = f
            .advance
            .get(&c)
            .or_else(|| f.advance.get(&'?'))
            .copied()
            .unwrap_or(0.5);
        base + next
            .and_then(|n| f.font.horizontal_kern(c, n, 1.0))
            .unwrap_or(0.0)
    }
    /// Height of capital letters, in em.
    pub fn cap_height(&self, face: Face) -> f32 {
        self.face(face).cap
    }
}

fn compose(bitmaps: &[Bitmap], packed: &Packed) -> TextureData {
    let mut rgba = [255, 255, 255, 0].repeat((ATLAS_WIDTH * packed.height) as usize);
    for (b, &(x, y)) in bitmaps.iter().zip(&packed.places) {
        for row in 0..b.h {
            for col in 0..b.w {
                let i = ((y + row) * ATLAS_WIDTH + x + col) as usize * 4;
                rgba[i + 3] = b.alpha[(row * b.w + col) as usize];
            }
        }
    }
    TextureData {
        w: ATLAS_WIDTH,
        h: packed.height,
        rgba,
        srgb: true,
        repeat: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_latin_1_and_fits_in_a_small_texture() {
        let (fonts, texture) = Fonts::new(1080, 4096);
        for c in "ÁÉÍÓÚÜÑáéíóúüñ¿¡«»°ªº·…–—’".chars() {
            for face in [Face::Display, Face::Sans] {
                assert!(
                    fonts.face(face).glyph(c, 20.0).is_some(),
                    "{face:?} lacks {c}"
                );
            }
        }
        assert!(texture.h <= 2048, "atlas is {}x{}", texture.w, texture.h);
        let pixels = |s: Sprite| (s.uv_max.x - s.uv_min.x) * texture.w as f32;
        assert!(pixels(fonts.chart) >= 1024.);
        assert!(fonts.pictures.iter().all(|&s| pixels(s) >= 352.));
    }

    #[test]
    fn kerning_is_available() {
        let (fonts, _) = Fonts::new(720, 4096);
        for face in [Face::Display, Face::Sans] {
            assert!(
                fonts.advance(face, 'A', Some('V')) < fonts.advance(face, 'A', None) - 0.01,
                "{face:?}"
            );
        }
    }

    #[test]
    fn cap_heights_are_sane() {
        let (fonts, _) = Fonts::new(720, 4096);
        for face in [Face::Display, Face::Sans] {
            assert!(
                (0.6..0.8).contains(&fonts.cap_height(face)),
                "{face:?}: {}",
                fonts.cap_height(face)
            );
        }
    }

    #[test]
    fn packed_sprites_do_not_overlap() {
        let sizes = (0..300u32).map(|i| (5 + i * 37 % 90, 5 + i * 53 % 110));
        let bitmaps: Vec<_> = sizes
            .map(|(w, h)| Bitmap {
                w,
                h,
                alpha: vec![],
            })
            .collect();
        let packed = pack(&bitmaps);
        for (i, a) in bitmaps.iter().enumerate() {
            let (ax, ay) = packed.places[i];
            assert!(ax + a.w <= ATLAS_WIDTH && ay + a.h <= packed.height);
            for (j, b) in bitmaps.iter().enumerate().skip(i + 1) {
                let (bx, by) = packed.places[j];
                assert!(ax + a.w <= bx || bx + b.w <= ax || ay + a.h <= by || by + b.h <= ay);
            }
        }
    }
}
