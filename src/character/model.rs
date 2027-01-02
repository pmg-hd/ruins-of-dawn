//! Reader for `kaia.bin`, written by `tools/build_kaia.py`. Joints have no rest rotation, so an inverse bind is a translation.
use crate::types::*;

const MAGIC: &[u8] = b"KAIA";
const VERSION: u32 = 4;

#[derive(Clone, Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    /// Rest position in model space.
    pub pos: Vec3,
}

/// A strand of hair or a strip of cloth. Lengths in metres, time in seconds.
#[derive(Clone, Debug)]
pub struct Chain {
    pub joints: Vec<usize>,
    /// Rest position of the loose end, past the last joint.
    pub tip: Vec3,
    /// Pull towards the rest shape, 1/s².
    pub stiffness: f32,
    /// Share of the velocity lost per second, as an exponential rate.
    pub damping: f32,
    pub gravity: f32,
    pub radius: f32,
    /// How strongly the air drags it, 1/s.
    pub air: f32,
    /// Largest bend of one joint, in radians.
    pub limit: f32,
    /// Share of the way she travels that it follows rigidly. At 0 a run would blow it flat; at 1 it would look frozen.
    pub carry: f32,
    /// Sewn to the previous chain, as neighbouring strips of the same cloth.
    pub sewn: bool,
}

/// Capsule fixed to a joint; the ends are in model space at rest.
#[derive(Clone, Debug)]
pub struct Collider {
    pub joint: usize,
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct NamedPart {
    pub material: String,
    pub start: u32,
    pub count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    pub joints: Vec<Joint>,
    pub verts: Vec<SkinVertex>,
    pub indices: Vec<u32>,
    pub parts: Vec<NamedPart>,
    pub morphs: Vec<Morph>,
    pub chains: Vec<Chain>,
    pub colliders: Vec<Collider>,
}

impl Model {
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let mut r = Reader { data };
        if r.take(4)? != MAGIC {
            return Err("not a character file".into());
        }
        let version = r.u32()?;
        if version != VERSION {
            return Err(format!("character file version {version}, expected {VERSION}"));
        }
        let mut counts = [0usize; 7];
        for c in &mut counts {
            *c = r.u32()? as usize;
        }
        let [joints, verts, indices, parts, morphs, chains, colliders] = counts;
        let model = Self {
            joints: r.list(joints, Reader::joint)?,
            verts: r.list(verts, Reader::vertex)?,
            indices: r.list(indices, Reader::u32)?,
            parts: r.list(parts, Reader::part)?,
            morphs: r.list(morphs, Reader::morph)?,
            chains: r.list(chains, Reader::chain)?,
            colliders: r.list(colliders, Reader::collider)?,
        };
        model.check()?;
        Ok(model)
    }

    pub fn joint(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|j| j.name == name)
    }

    /// Every index is validated here, so the rest of the code can index freely.
    fn check(&self) -> Result<(), String> {
        let (joints, verts) = (self.joints.len(), self.verts.len());
        let ordered = self.joints.iter().enumerate().all(|(i, j)| j.parent.is_none_or(|p| p < i));
        let skinned = self.verts.iter().all(|v| v.joints.iter().all(|&j| (j as usize) < joints));
        let indexed = self.indices.iter().all(|&i| (i as usize) < verts);
        let parts = self.parts.iter().all(|p| p.start as usize + p.count as usize <= self.indices.len());
        let morphs = self.morphs.iter().flat_map(|m| &m.deltas).all(|d| (d.0 as usize) < verts);
        let first_loose = self.chains.first().is_none_or(|c| !c.sewn);
        let chains = first_loose && self.chains.iter().all(|c| !c.joints.is_empty() && c.joints.iter().all(|&j| j < joints && self.joints[j].parent.is_some()));
        let colliders = self.colliders.iter().all(|c| c.joint < joints);
        if ordered && skinned && indexed && parts && morphs && chains && colliders {
            Ok(())
        } else {
            Err("character file with indices out of range".into())
        }
    }
}

struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let (head, tail) = self.data.split_at_checked(n).ok_or("truncated character file")?;
        self.data = tail;
        Ok(head)
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        self.take(N)?.try_into().map_err(|_| "truncated character file".to_string())
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.bytes::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.bytes()?))
    }
    fn i16(&mut self) -> Result<i16, String> {
        Ok(i16::from_le_bytes(self.bytes()?))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }
    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.bytes()?))
    }
    fn floats<const N: usize>(&mut self) -> Result<[f32; N], String> {
        let mut v = [0.0; N];
        for x in &mut v {
            *x = self.f32()?;
        }
        Ok(v)
    }
    fn vec3(&mut self) -> Result<Vec3, String> {
        Ok(self.floats::<3>()?.into())
    }
    fn unit(&mut self) -> Result<[f32; 3], String> {
        let mut v = [0.0; 3];
        for x in &mut v {
            *x = self.i16()? as f32 / 32767.0;
        }
        Ok(v)
    }
    fn fraction(&mut self) -> Result<f32, String> {
        Ok(self.u16()? as f32 / 65535.0)
    }
    fn text(&mut self) -> Result<String, String> {
        let n = self.u8()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "bad text in character file".into())
    }
    fn list<T>(&mut self, n: usize, item: impl Fn(&mut Self) -> Result<T, String>) -> Result<Vec<T>, String> {
        (0..n).map(|_| item(self)).collect()
    }

    fn joint(&mut self) -> Result<Joint, String> {
        Ok(Joint { name: self.text()?, parent: usize::try_from(self.i16()?).ok(), pos: self.vec3()? })
    }
    fn vertex(&mut self) -> Result<SkinVertex, String> {
        let (pos, normal, uv) = (self.floats()?, self.unit()?, self.floats()?);
        let joints = self.bytes::<4>()?.map(u16::from);
        let mut weights = [0.0; 4];
        for w in &mut weights {
            *w = self.fraction()?;
        }
        let ([x, y, z], width) = (self.unit()?, self.fraction()?);
        Ok(SkinVertex { pos, normal, uv, joints, weights, outline: [x, y, z, width] })
    }
    fn part(&mut self) -> Result<NamedPart, String> {
        Ok(NamedPart { material: self.text()?, start: self.u32()?, count: self.u32()? })
    }
    fn morph(&mut self) -> Result<Morph, String> {
        let name = self.text()?;
        let n = self.u32()? as usize;
        Ok(Morph { name, deltas: self.list(n, |r| Ok((r.u32()?, r.floats()?, r.floats()?)))? })
    }
    fn chain(&mut self) -> Result<Chain, String> {
        let n = self.u8()? as usize;
        let joints = self.list(n, |r| Ok(r.u8()? as usize))?;
        let tip = self.vec3()?;
        let [stiffness, damping, gravity, radius, air, limit, carry] = self.floats()?;
        let sewn = self.u8()? != 0;
        Ok(Chain { joints, tip, stiffness, damping, gravity, radius, air, limit, carry, sewn })
    }
    fn collider(&mut self) -> Result<Collider, String> {
        Ok(Collider { joint: self.u8()? as usize, a: self.vec3()?, b: self.vec3()?, radius: self.f32()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kaia() -> Model {
        Model::parse(crate::assets::load("kaia/kaia.bin")).unwrap()
    }

    #[test]
    fn loads_the_shipped_model() {
        let m = kaia();
        assert!(m.verts.len() > 10_000 && m.joints.len() <= 200);
        assert_eq!(m.parts.iter().map(|p| p.count as usize).sum::<usize>(), m.indices.len());
        for v in &m.verts {
            assert!((v.weights.iter().sum::<f32>() - 1.0).abs() < 1e-3);
            assert!(v.pos.iter().all(|x| x.abs() < 2.5));
        }
        // The length of the normals of the hair tells the shader how sheltered a lock lies, from a half to one.
        let (mut low, mut high) = (1.0f32, 0.0f32);
        for p in &m.parts {
            for &i in &m.indices[p.start as usize..(p.start + p.count) as usize] {
                let length = Vec3::from(m.verts[i as usize].normal).length();
                if p.material == "hair" {
                    assert!((0.49..1.01).contains(&length), "a normal of the hair measures {length}");
                    (low, high) = (low.min(length), high.max(length));
                } else {
                    assert!((length - 1.0).abs() < 1e-2, "a normal of {} measures {length}", p.material);
                }
            }
        }
        assert!(low < 0.6 && high > 0.95, "the hair lost its shelter: {low}..{high}");
    }

    #[test]
    fn alternate_outfits_can_keep_the_face_and_the_shared_rig() {
        let m = kaia();
        let mut owner = vec![None; m.verts.len()];
        for p in &m.parts {
            for &v in &m.indices[p.start as usize..(p.start + p.count) as usize] {
                let material = p.material.as_str();
                assert_eq!(*owner[v as usize].get_or_insert(material), material, "shared vertex {v}");
            }
        }
        let clothing = ["outfit", "gear", "hair", "elastic"];
        for part in clothing {
            assert!(owner.contains(&Some(part)), "missing part {part}");
        }
        for morph in &m.morphs {
            for &(id, by, _) in &morph.deltas {
                // Written this way, it also refuses what is not a number.
                assert!(by.iter().all(|d| d.abs() < 0.05), "{} sends vertex {id} away", morph.name);
                let part = owner[id as usize].expect("shape must refer to a drawn vertex");
                assert!(!clothing.contains(&part), "{} depends on {part}", morph.name);
            }
        }
    }

    #[test]
    fn the_reduced_outfit_is_bound_to_the_secondary_joints() {
        let m = kaia();
        // Keep the whole character within the previous 38k triangle budget.
        assert!(m.indices.len() <= 38_000 * 3);
        let outfit = m.parts.iter().find(|p| p.material == "outfit").unwrap();
        let mut dressed = vec![false; m.verts.len()];
        for &i in &m.indices[outfit.start as usize..(outfit.start + outfit.count) as usize] {
            dressed[i as usize] = true;
        }
        for name in ["leftBust", "rightBust"] {
            let j = m.joint(name).unwrap();
            let attached = m.verts.iter().zip(&dressed).filter(|(v, used)| {
                **used && v.joints.iter().zip(v.weights).any(|(&bone, w)| bone as usize == j && w > 0.5)
            }).count();
            assert!(attached > 100, "only {attached} vertices on {name}");
            assert!(m.chains.iter().any(|c| c.joints == [j] && c.air == 0.0));
        }
        let tails: Vec<_> = m.chains.iter().filter(|c| m.joints[c.joints[0]].name.starts_with("pony")).collect();
        assert_eq!(tails.len(), 3);
        assert!(tails.iter().all(|c| c.joints.len() >= 8) && tails[1..].iter().all(|c| c.sewn));
    }

    #[test]
    fn stands_on_the_ground_facing_forward() {
        let m = kaia();
        let low = m.verts.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
        assert!(low.abs() < 0.01, "soles at {low}");
        let at = |n: &str| m.joints[m.joint(n).unwrap()].pos;
        assert!(at("leftHand").x > 0.3 && at("rightHand").x < -0.3, "left is +X when facing +Z");
        assert!(at("leftToes").z > at("leftFoot").z);
    }

    #[test]
    fn has_every_humanoid_bone() {
        let m = kaia();
        for n in BONE_NAMES {
            assert!(m.joint(n).is_some(), "missing {n}");
        }
    }

    #[test]
    fn rejects_damaged_files() {
        let data = crate::assets::load("kaia/kaia.bin");
        assert!(Model::parse(b"nope").is_err());
        assert!(Model::parse(&data[..data.len() / 2]).is_err());
        let mut old = data[..64].to_vec();
        old[4] = 99;
        assert!(Model::parse(&old).unwrap_err().contains("version"));
    }
}
