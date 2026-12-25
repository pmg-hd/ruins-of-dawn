//! Turns the draws of a `Frame` into culled, instanced and sorted batches.
use super::{
    Settings,
    pipelines::{Cull, MeshKey, Pass},
    store::{GpuMaterial, Mesh, Store},
    uniforms::*,
    view::{Cascade, Frustum},
};
use crate::types::*;
use std::ops::Range;

/// Consecutive instances of one mesh in the instance buffer.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    pub mesh: usize,
    pub instances: Range<u32>,
    pub mirrored: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Transparent {
    /// One part of one static instance.
    Mesh { batch: Batch, part: usize },
    /// Blended parts of `skinned[i]`.
    Skinned(usize),
    /// Run in the particle buffer.
    Particles(Range<u32>),
}

pub struct SkinnedItem {
    /// Index in `Frame::skinned`.
    pub source: usize,
    pub mesh: usize,
    /// Which morph slot of the mesh it uses.
    pub slot: usize,
    pub visible: bool,
}

#[derive(Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    pub particles: Vec<ParticleU>,
    pub opaque: Vec<Batch>,
    /// Distant scenery, drawn behind everything else.
    pub backdrop: Vec<Batch>,
    pub transparent: Vec<Transparent>,
    pub shadows: [Vec<Batch>; CASCADES],
    pub skinned: Vec<SkinnedItem>,
    pub skins: Vec<SkinU>,
}

/// Foliage smaller than this is grass: it fades out with distance and casts no shadow.
const GRASS_RADIUS: f32 = 1.6;

struct Item<'a> {
    draw: &'a Draw,
    mesh: usize,
    /// Vertical scale of distant grass.
    grow: f32,
}

impl Scene {
    pub fn build(f: &Frame, store: &Store, scenery: &[Draw], view_proj: &Mat4, cascades: &[Cascade; CASCADES], s: &Settings) -> Self {
        let mut scene = Scene::default();
        let frustum = Frustum::new(view_proj);
        let volumes: Vec<Frustum> = cascades.iter().map(|c| Frustum::new(&c.view_proj)).collect();
        let eye = f.camera.eye;
        let (mut seen, mut casters) = (vec![], [vec![], vec![]]);
        let mut blended: Vec<(f32, Transparent)> = vec![];

        for draw in &f.draws {
            let id = draw.mesh.0 as usize;
            let Some(mesh) = store.meshes.get(id).filter(|m| !m.parts.is_empty()) else { continue };
            let bounds = mesh.bounds.transform(&draw.xf);
            let distance = (bounds.center.distance(eye) - bounds.radius).max(0.0);
            let grass = mesh.foliage && bounds.radius < GRASS_RADIUS;
            if mesh.has_opaque && !grass && draw.dissolve < 0.6 {
                for (volume, list) in volumes.iter().zip(&mut casters) {
                    if volume.casts_into(&bounds) {
                        list.push(Item { draw, mesh: id, grow: 1.0 });
                    }
                }
            }
            let grow = if grass { 1.0 - smoothstep(s.grass_range * 0.7, s.grass_range, distance) } else { 1.0 };
            if grow <= 0.02 || bounds.radius < distance * s.min_size || !frustum.contains(&bounds) {
                continue;
            }
            if mesh.has_opaque {
                seen.push(Item { draw, mesh: id, grow });
            }
            if mesh.has_blend {
                scene.push_blended(&mut blended, draw, id, mesh, store, bounds.center.distance(eye), bounds.radius);
            }
        }
        if f.env.indoor < 0.999 {
            let visible = |d: &&Draw| store.meshes.get(d.mesh.0 as usize).is_some_and(|m| frustum.contains(&m.bounds.transform(&d.xf)));
            let items = scenery.iter().filter(visible).map(|draw| Item { draw, mesh: draw.mesh.0 as usize, grow: 1.0 });
            scene.backdrop = scene.push_batches(items.collect());
        }
        scene.opaque = scene.push_batches(seen);
        scene.shadows = casters.map(|list| scene.push_batches(list));
        scene.push_skinned(f, store, &frustum, &mut blended);
        scene.push_particles(f, &frustum, blended);
        scene
    }

    fn push_batches(&mut self, mut items: Vec<Item>) -> Vec<Batch> {
        let mirrored = |d: &Draw| d.xf.determinant() < 0.0;
        items.sort_by_key(|i| (i.mesh, mirrored(i.draw)));
        let mut batches: Vec<Batch> = vec![];
        for i in items {
            let n = self.instances.len() as u32;
            self.instances.push(instance(i.draw, i.grow));
            let flip = mirrored(i.draw);
            match batches.last_mut() {
                Some(b) if b.mesh == i.mesh && b.mirrored == flip => b.instances.end = n + 1,
                _ => batches.push(Batch { mesh: i.mesh, instances: n..n + 1, mirrored: flip }),
            }
        }
        batches
    }

    #[allow(clippy::too_many_arguments)]
    fn push_blended(&mut self, out: &mut Vec<(f32, Transparent)>, d: &Draw, id: usize, mesh: &Mesh, store: &Store, distance: f32, radius: f32) {
        let n = self.instances.len() as u32;
        self.instances.push(instance(d, 1.0));
        let batch = Batch { mesh: id, instances: n..n + 1, mirrored: d.xf.determinant() < 0.0 };
        for (part, p) in mesh.parts.iter().enumerate() {
            let m = &store.materials[p.mat.0 as usize];
            if m.blends() {
                // Water spreads far beyond its centre and everything floats above it.
                let key = if m.shading == Shading::Water { distance + radius } else { distance };
                out.push((key, Transparent::Mesh { batch: batch.clone(), part }));
            }
        }
    }

    fn push_skinned(&mut self, f: &Frame, store: &Store, frustum: &Frustum, blended: &mut Vec<(f32, Transparent)>) {
        for (source, d) in f.skinned.iter().enumerate() {
            let id = d.mesh.0 as usize;
            let Some(mesh) = store.skinned.get(id).filter(|m| !m.parts.is_empty()) else { continue };
            let Some(root) = d.palette.first() else { continue };
            if d.palette.len() > MAX_JOINTS {
                log::warn!("skinned mesh with {} joints: only {MAX_JOINTS} are supported", d.palette.len());
            }
            let mut bounds = mesh.bounds.transform(root);
            bounds.radius *= 1.6;
            let item = SkinnedItem {
                source,
                mesh: id,
                slot: self.skinned.iter().filter(|s| s.mesh == id).count(),
                visible: frustum.contains(&bounds),
            };
            if item.visible && mesh.parts.iter().any(|p| store.materials[p.mat.0 as usize].blends()) {
                let distance = bounds.center.distance(f.camera.eye);
                blended.push((distance, Transparent::Skinned(self.skinned.len())));
            }
            self.skins.push(skin(d, mesh.face));
            self.skinned.push(item);
        }
    }

    /// Merges particles and blended meshes into one back-to-front list.
    fn push_particles(&mut self, f: &Frame, frustum: &Frustum, blended: Vec<(f32, Transparent)>) {
        let eye = f.camera.eye;
        let visible = |p: &&Particle| {
            let reach = p.size + p.stretch.length();
            p.color.w > 0.002 && p.size > 0.0 && frustum.contains(&super::store::Sphere { center: p.pos, radius: reach })
        };
        let mut particles: Vec<(f32, &Particle)> = f
            .particles
            .iter()
            .filter(visible)
            .map(|p| ((p.pos + p.stretch * 0.5).distance(eye), p))
            .collect();
        particles.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut blended = blended;
        blended.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut blended = blended.into_iter().peekable();
        for (distance, p) in particles {
            while let Some((_, t)) = blended.next_if(|(d, _)| *d >= distance) {
                self.transparent.push(t);
            }
            let n = self.particles.len() as u32;
            self.particles.push(particle(p));
            match self.transparent.last_mut() {
                Some(Transparent::Particles(run)) => run.end = n + 1,
                _ => self.transparent.push(Transparent::Particles(n..n + 1)),
            }
        }
        self.transparent.extend(blended.map(|(_, t)| t));
    }
}

/// Pipeline for one part, or `None` when the material does not take part in that pass.
pub fn key(m: &GpuMaterial, pass: Pass, skinned: bool, mirrored: bool) -> Option<MeshKey> {
    let takes_part = match pass {
        Pass::Opaque | Pass::Shadow => !m.blends(),
        Pass::Blend => m.blends(),
        Pass::Outline => m.outline && !m.blends(),
    };
    let outline = pass == Pass::Outline;
    let cull = match (m.double_sided && !outline, mirrored != outline) {
        (true, _) => Cull::None,
        (_, true) => Cull::Front,
        (_, false) => Cull::Back,
    };
    takes_part.then_some(MeshKey { pass, skinned, shading: m.shading as u8, cutout: m.alpha == Alpha::Cutout, cull })
}

fn instance(d: &Draw, grow: f32) -> Instance {
    let xf = if grow < 1.0 { d.xf * Mat4::from_scale(vec3(1.0, grow, 1.0)) } else { d.xf };
    let p = d.xf.w_axis;
    let phase = (p.x * 0.731 + p.z * 1.273).fract().abs();
    Instance {
        rows: rows(&xf),
        tint: lin(d.tint.truncate()).extend(d.tint.w).to_array(),
        fx: [d.flash, d.dissolve, phase, 0.0],
    }
}

fn skin(d: &SkinnedDraw, face: Option<super::store::FaceAnchor>) -> SkinU {
    let mut u = SkinU {
        head_fwd: d.head_fwd.normalize_or(Vec3::Z).extend(d.flash).to_array(),
        face_center: [0.0; 4],
        joints: [rows(&Mat4::IDENTITY); MAX_JOINTS],
    };
    for (out, m) in u.joints.iter_mut().zip(&d.palette) {
        *out = rows(m);
    }
    if let Some((a, m)) = face.and_then(|a| d.palette.get(a.joint).map(|m| (a, m))) {
        u.face_center = m.transform_point3(a.center).extend(1.0).to_array();
    }
    u
}

fn particle(p: &Particle) -> ParticleU {
    ParticleU {
        pos: p.pos.extend(p.size).to_array(),
        stretch: p.stretch.extend(p.rot).to_array(),
        color: lin(p.color.truncate()).extend(p.color.w).to_array(),
        kind: [p.sprite as u8 as f32, p.additive as u8 as f32, 0.0, 0.0],
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
