//! Clothes are offsets on Kaia's own bind pose plus trim. An outfit with `garment` adds separate clothes
//! whose joints and springs go after hers. Base indices, joints and expression keys never move.
//! See tools/kaia_clothes.py and tools/kaia_parka.py.
use super::model::{Chain, Joint, Model, NamedPart};
use crate::{assets, types::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outfit {
    Expedition,
    Sport,
    #[default]
    Field,
    Winter,
    Casual,
    Dive,
    Reef,
    Track,
    Rain,
}

impl Outfit {
    pub const ALL: [Self; 9] = [
        Self::Field,
        Self::Expedition,
        Self::Sport,
        Self::Winter,
        Self::Casual,
        Self::Dive,
        Self::Reef,
        Self::Track,
        Self::Rain,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Expedition => "expedition",
            Self::Sport => "sport",
            Self::Field => "field",
            Self::Winter => "winter",
            Self::Casual => "casual",
            Self::Dive => "dive",
            Self::Reef => "reef",
            Self::Track => "track",
            Self::Rain => "rain",
        }
    }

    /// Cut and sewn on its own, with a sheet for the cloth and one for its relief.
    pub(super) fn garment(self) -> bool {
        self != Self::Expedition
    }

    pub(super) fn gear(self) -> &'static str {
        if matches!(self, Self::Dive | Self::Reef) { "wear/reef_gear" } else { "gear" }
    }

    pub(super) fn skin(self) -> &'static str {
        match self {
            Self::Casual | Self::Track => "wear/bare",
            Self::Winter => "wear/glove",
            Self::Dive | Self::Reef => "wear/diver",
            _ => "skin",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clothes {
    pub outfit: Outfit,
    pub hat: bool,
    /// Goes with any outfit.
    pub choker: bool,
}

impl Clothes {
    /// The shipped mesh, before any fitting. Not the same as the outfit she starts with.
    pub(super) const MODEL: Self = Self { outfit: Outfit::Expedition, hat: false, choker: false };

    /// `winter`, `winter+hat` or `dive+choker`, for the command line.
    pub fn from_key(key: &str) -> Option<Self> {
        let mut words = key.split('+');
        let name = words.next()?;
        let mut clothes = Self { outfit: Outfit::ALL.into_iter().find(|o| o.key() == name)?, ..Self::MODEL };
        for word in words {
            match word {
                "hat" if clothes.outfit == Outfit::Winter => clothes.hat = true,
                "choker" => clothes.choker = true,
                _ => return None,
            }
        }
        Some(clothes)
    }

    pub(super) fn apply(self, model: &mut Model) -> Option<()> {
        let base = model.verts.len();
        if self.outfit != Outfit::Expedition {
            self.dress(model, base)?;
        }
        if self.choker {
            // Last, over anything: its joints go after those of the clothes.
            Pattern(assets::load("kaia/wear/choker.fit")).apply(model, base, &vec![false; base], ("choker", super::choker::PREFIX))?;
        }
        Some(())
    }

    fn dress(self, model: &mut Model, base: usize) -> Option<()> {
        let mut changed = vec![false; base];
        let body = model.parts.iter().find(|p| p.material == "outfit")?;
        for &i in &model.indices[body.start as usize..(body.start + body.count) as usize] {
            if !std::mem::replace(&mut changed[i as usize], true) {
                // Bottom strip of the new atlas is reserved for hardware and seams.
                model.verts[i as usize].uv[1] *= 1536. / 1600.;
            }
        }
        let data = assets::load(&format!("kaia/wear/{}.fit", self.outfit.key()));
        Pattern(data).apply(model, base, &changed, CLOTH)?;
        if self.outfit == Outfit::Winter && self.hat {
            changed.fill(false);
            let hair = model.parts.iter().find(|p| p.material == "hair")?;
            for &i in &model.indices[hair.start as usize..(hair.start + hair.count) as usize] {
                changed[i as usize] = true;
            }
            Pattern(assets::load("kaia/wear/hat.fit")).apply(model, base, &changed, CLOTH)?;
        }
        Some(())
    }
}

/// Part of the model that a separate garment becomes, and what the names of its joints start with.
const CLOTH: (&str, &str) = ("garment", "cloth_");

struct Pattern<'a>(&'a [u8]);

impl Pattern<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_at_checked(N)?;
        self.0 = b;
        a.try_into().ok()
    }
    fn count(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.bytes()?) as usize)
    }
    fn vec(&mut self, scale: f32) -> Option<Vec3> {
        let mut f = || Some(i16::from_le_bytes(self.bytes()?) as f32 / scale);
        Some(vec3(f()?, f()?, f()?))
    }

    fn apply(&mut self, m: &mut Model, base: usize, body: &[bool], (part, prefix): (&str, &str)) -> Option<()> {
        if self.bytes::<4>()? != *b"KAIF" {
            return None;
        }
        let version = self.count()?;
        if !(1..=2).contains(&version) || self.count()? != base {
            return None;
        }
        let (edits, extra, indices, runs) =
            (self.count()?, self.count()?, self.count()?, self.count()?);
        // Patterns count her own joints and then theirs, whatever else she wears.
        let bones = m.joints.iter().filter(|j| !j.name.starts_with(CLOTH.1)).count();
        let others = m.joints.len() - bones;
        let place = |j: usize| if j < bones { j } else { j + others };
        // Version 2 ends the index stream with a separate garment and may bring joints of its own.
        let joints = self.count()?;
        let garment = if version > 1 { self.count()? } else { 0 };
        if version > 1 {
            self.strands(m, prefix, place)?;
        }
        // A hat over the parka only knows her own joints.
        if joints != if version > 1 { m.joints.len() - others } else { bones }
            || garment > indices
            || !garment.is_multiple_of(3)
            || edits > base
            || extra > u16::MAX as usize
            || !indices.is_multiple_of(3)
            || indices > self.0.len() / 2
            || runs > m.indices.len()
        {
            return None;
        }
        for _ in 0..edits {
            let i = u16::from_le_bytes(self.bytes()?) as usize;
            if !*body.get(i)? {
                return None;
            }
            let v = m.verts.get_mut(i)?;
            v.pos = (Vec3::from(v.pos) + self.vec(100_000.)?).to_array();
            let n = self.vec(32767.)?;
            // Zero = unchanged. The normals of the hair measure a half where it lies sheltered.
            if n.length_squared() > 0.1 {
                v.normal = n.to_array();
                v.outline[..3].copy_from_slice(&v.normal);
            }
        }

        // Remove complete triangle runs within individual pieces. Keep the
        // original start of every other part for accessories like the hat.
        let mut hidden = vec![false; m.indices.len()];
        for _ in 0..runs {
            let start = self.count()?;
            let count = self.count()?;
            if !start.is_multiple_of(3) || !count.is_multiple_of(3) {
                return None;
            }
            hidden.get_mut(start..start.checked_add(count)?)?.fill(true);
        }
        for p in &mut m.parts {
            let a = p.start as usize;
            let b = a + p.count as usize;
            if !hidden[a..b].contains(&true) {
                continue;
            }
            if !matches!(p.material.as_str(), "gear" | "hair" | "elastic") && !(version > 1 && p.material == "outfit") {
                return None;
            }
            let mut at = a;
            for (i, &skip) in hidden[a..b].iter().enumerate() {
                if !skip {
                    m.indices[at] = m.indices[a + i];
                    at += 1;
                }
            }
            p.count = (at - a) as u32;
        }
        let first = m.verts.len() as u32;
        for _ in 0..extra {
            let pos = self.vec(10_000.)?.to_array();
            let normal = self.vec(32767.)?.try_normalize().unwrap_or(Vec3::Y);
            let uv = [
                u16::from_le_bytes(self.bytes()?) as f32 / 65535.,
                u16::from_le_bytes(self.bytes()?) as f32 / 65535.,
            ];
            let joints = self.bytes::<4>()?.map(|j| place(j as usize) as u16);
            let w = self.bytes::<4>()?.map(f32::from);
            let sum = w.iter().sum::<f32>();
            if sum <= 0. || joints.iter().any(|j| *j as usize >= m.joints.len()) {
                return None;
            }
            let weights = w.map(|w| w / sum);
            let outline = normal
                .extend(self.bytes::<1>()?[0] as f32 / 255.)
                .to_array();
            m.verts.push(SkinVertex {
                pos,
                normal: normal.to_array(),
                uv,
                joints,
                weights,
                outline,
            });
        }
        let start = m.indices.len() as u32;
        for _ in 0..indices {
            let i = u16::from_le_bytes(self.bytes()?) as usize;
            if i >= extra {
                return None;
            }
            m.indices.push(first + i as u32);
        }
        if !self.0.is_empty() {
            return None;
        }
        let hardware = (indices - garment) as u32;
        for (material, start, count) in [("outfit", start, hardware), (part, start + hardware, garment as u32)] {
            if count > 0 {
                m.parts.push(NamedPart { material: material.to_string(), start, count });
            }
        }
        Some(())
    }

    fn float(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.bytes()?)).filter(|f| f.is_finite())
    }

    fn point(&mut self) -> Option<Vec3> {
        Some(vec3(self.float()?, self.float()?, self.float()?))
    }

    /// Joints that only this garment has, and the springs that move them.
    fn strands(&mut self, m: &mut Model, prefix: &str, place: impl Fn(usize) -> usize) -> Option<()> {
        let (joints, chains) = (self.count()?, self.count()?);
        if joints + m.joints.len() > u8::MAX as usize || chains > joints {
            return None;
        }
        let own = m.joints.len();
        for i in 0..joints {
            let parent = place(self.bytes::<1>()?[0] as usize);
            if parent >= m.joints.len() {
                return None;
            }
            m.joints.push(Joint { name: format!("{prefix}{i}"), parent: Some(parent), pos: self.point()? });
        }
        for _ in 0..chains {
            let [count, sewn] = self.bytes::<2>()?;
            let joints: Vec<_> = self.0.split_at_checked(count as usize)?.0.iter().map(|&j| place(j as usize)).collect();
            self.0 = &self.0[count as usize..];
            if joints.is_empty() || joints.iter().any(|j| !(own..m.joints.len()).contains(j)) {
                return None;
            }
            let tip = self.point()?;
            let mut f = [0.; 7];
            for x in &mut f {
                *x = self.float()?;
            }
            let [stiffness, damping, gravity, radius, air, limit, carry] = f;
            m.chains.push(Chain { joints, tip, stiffness, damping, gravity, radius, air, limit, carry, sewn: sewn != 0 });
        }
        Some(())
    }
}

/// The beanie comes in a file of its own, but borrows the colours along the edge of the winter atlas. After a change to the coat both have to
/// be shipped together, or its wool points at someone else's swatch. Free places there have the look of bare skin.
#[test]
fn the_beanie_finds_its_wool_in_the_winter_atlas() {
    let original = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
    let dressed = |hat| {
        let mut m = original.clone();
        Clothes { outfit: Outfit::Winter, hat, choker: false }.apply(&mut m).unwrap();
        m.verts
    };
    let (coat, all) = (dressed(false).len(), dressed(true));
    assert!(all.len() > coat + 1000);
    let atlas = image::load_from_memory(assets::load("kaia/wear/winter.png")).unwrap().to_rgba8();
    let mut green = 0;
    for v in &all[coat..] {
        let at = |u: f32, n: u32| ((u * n as f32) as u32).min(n - 1);
        let [r, g, b, a] = atlas.get_pixel(at(v.uv[0], atlas.width()), at(v.uv[1], atlas.height())).0;
        assert!(a < 255, "{r} {g} {b} is no wool");
        green += (g > r && r > b) as usize;
    }
    assert!(green * 10 > (all.len() - coat) * 9, "{green} of {}", all.len() - coat);
}

#[test]
fn every_fit_keeps_the_explorer() {
    let original = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
    let bytes = |m: &Model| bytemuck::cast_slice::<_, u8>(&m.verts).to_vec();
    for outfit in Outfit::ALL {
        let gear = assets::load(&format!("kaia/{}.png", outfit.gear()));
        assert!(gear.starts_with(b"\x89PNG"));
        for hat in [false, true] {
            let mut m = original.clone();
            Clothes { outfit, hat, choker: false }
                .apply(&mut m)
                .expect("shipped fitting");
            if outfit == Outfit::Expedition {
                assert_eq!(m.indices, original.indices);
                assert!(bytes(&m) == bytes(&original));
            } else {
                assert!(m.verts.len() > original.verts.len());
                let image = assets::load(&format!("kaia/wear/{}.png", outfit.key()));
                assert!(image.starts_with(b"\x89PNG"));
            }
            assert_eq!(m.parts.iter().any(|p| p.material == CLOTH.0 && p.count > 0), outfit.garment());
            if outfit.garment() {
                for suffix in ["cloth", "relief_map"] {
                    let sheet = assets::load(&format!("kaia/wear/{}_{suffix}.png", outfit.key()));
                    assert!(sheet.starts_with(b"\x89PNG"));
                }
            }
            for (u, v) in original.verts.iter().zip(&m.verts) {
                assert_eq!(u.joints, v.joints);
                assert_eq!(u.weights, v.weights);
            }
            for (a, b) in original.parts.iter().zip(&m.parts) {
                let tucked = hat && outfit == Outfit::Winter && a.material == "hair";
                if a.material != "outfit" && !tucked {
                    for &i in &original.indices[a.start as usize..(a.start + a.count) as usize] {
                        let id = i as usize;
                        assert_eq!(
                            bytemuck::bytes_of(&original.verts[id]),
                            bytemuck::bytes_of(&m.verts[id])
                        );
                    }
                }
                if a.material == "outfit" && outfit.garment() {
                    // Her body ends where the clothes begin.
                    assert!(b.count < a.count);
                } else if !matches!(a.material.as_str(), "gear" | "elastic" | "hair") {
                    assert_eq!(a.count, b.count);
                }
                if a.material == "elastic" {
                    assert_eq!(b.count == 0, outfit == Outfit::Winter && hat);
                }
                if a.material == "hair" {
                    let has_tail = m.indices[b.start as usize..(b.start + b.count) as usize]
                        .iter()
                        .any(|i| {
                            m.joints[m.verts[*i as usize].joints[0] as usize]
                                .name
                                .starts_with("pony")
                        });
                    assert_eq!(has_tail, !(outfit == Outfit::Winter && hat));
                }
            }
            for v in &m.verts[original.verts.len()..] {
                assert!(v.joints.iter().all(|j| (*j as usize) < m.joints.len()));
                assert!((v.weights.iter().sum::<f32>() - 1.).abs() < 0.001);
                assert!(v.uv.iter().all(|u| (0.0..=1.0).contains(u)));
                assert!(v.pos[1] >= -0.001 && v.pos[1] < 1.8);
            }
            assert!(m.indices.iter().all(|i| (*i as usize) < m.verts.len()));
            // The choker only adds to it.
            let mut full = original.clone();
            Clothes { outfit, hat, choker: true }.apply(&mut full).expect("choker over any outfit");
            assert_eq!(bytes(&full)[..bytes(&m).len()], bytes(&m)[..]);
            assert_eq!(full.indices[..m.indices.len()], m.indices[..]);
            assert_eq!((full.parts.len(), full.parts.last().unwrap().material.as_str()), (m.parts.len() + 1, "choker"));
            let own = m.joints.len()..full.joints.len();
            assert!(own.len() == 18 && full.joints[own.clone()].iter().all(|j| j.name.starts_with("choker_")));
            assert!(full.verts[m.verts.len()..].iter().all(|v| v.joints.iter().zip(&v.weights).all(|(&j, &w)| w == 0.0 || own.contains(&(j as usize)))));
            for (m, most) in [(&m, 50_500), (&full, 53_000)] {
                let drawn: u32 = m.parts.iter().map(|p| p.count / 3).sum();
                assert!(drawn < most, "{outfit:?}: {drawn} triangles");
            }
        }
    }
}

#[test]
fn she_starts_in_the_vest_over_the_unfitted_model() {
    // `Kaia::new` holds the bare model. If it claimed to wear the default, `wear` would skip the vest.
    assert_eq!(Clothes::default().outfit, Outfit::Field);
    assert_ne!(Clothes::default(), Clothes::MODEL);
    let original = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
    let mut m = original.clone();
    Clothes::MODEL.apply(&mut m).unwrap();
    assert_eq!(m.verts.len(), original.verts.len());
}

#[test]
fn a_damaged_or_obsolete_pattern_fails_closed() {
    let file = assets::load("kaia/wear/winter.fit");
    let original = Model::parse(assets::load("kaia/kaia.bin")).unwrap();
    for n in [0, 9, 31, 32, file.len() / 2, file.len() - 1] {
        assert!(
            Pattern(&file[..n])
                .apply(
                    &mut original.clone(),
                    original.verts.len(),
                    &vec![true; original.verts.len()],
                    CLOTH
                )
                .is_none()
        );
    }
    assert!(Pattern(file).apply(&mut original.clone(), 1, &[], CLOTH).is_none());
}
