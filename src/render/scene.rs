//! Turns the draws of a `Frame` into culled, instanced and sorted batches.
use super::{
    Settings, detail, movers,
    pipelines::{Cull, MeshKey, Pass},
    store::{FaceAnchor, GpuMaterial, Mesh, Store},
    uniforms::*,
    view::{Cascade, Frustum, to_sun},
};
use crate::types::*;
use std::{
    f32::consts::{FRAC_PI_2, PI},
    ops::Range,
};
use glam::Vec3Swizzles;

/// Consecutive instances of one mesh in the instance buffer.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    pub mesh: usize,
    /// Which version of the mesh, see `detail`.
    pub level: usize,
    pub instances: Range<u32>,
    pub mirrored: bool,
    /// See `MeshKey`.
    pub fades: bool,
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
    pub fades: bool,
    /// Versions of the mesh for the picture and for the shadow maps.
    pub level: usize,
    pub shadow_level: usize,
    pub face: FaceView,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FaceView {
    /// Seen from behind: eyes and mouth need no drawing.
    Hidden,
    Plain,
    /// Close and towards the camera: the brows show through the fringe.
    Close,
}

/// From the middle of the face to that of the head, in metres.
const HEAD: Vec3 = vec3(0.0, 0.02, -0.035);
/// How far from the camera the lines of the face still show through the hair, in metres.
const CLOSE_FACE: f32 = 6.0;

#[derive(Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    pub particles: Vec<ParticleU>,
    pub opaque: Vec<Batch>,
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
    level: usize,
    /// Vertical scale of distant grass.
    grow: f32,
    distance: f32,
}

impl Scene {
    /// `far_shadows`: whether the far map is drawn as well. `pixel`: metres that a pixel covers one metre away.
    #[allow(clippy::too_many_arguments)]
    pub fn build(f: &Frame, store: &Store, view_proj: &Mat4, cascades: &[Cascade; CASCADES], far_shadows: bool, s: &Settings, pixel: f32, reflection: Option<Vec3>) -> Self {
        let mut scene = Scene::default();
        let frustum = Frustum::new(view_proj);
        let volumes: Vec<Frustum> = cascades.iter().map(|c| Frustum::new(&c.view_proj)).collect();
        let eye = reflection.unwrap_or(f.camera.eye);
        let (mut seen, mut casters) = (vec![], [vec![], vec![]]);
        let mut blended: Vec<(f32, Transparent)> = vec![];
        let slack = |distance: f32| s.slack * pixel * distance;

        let coarse = |id: usize, distance: f32| match store.meshes[id].coarse {
            Some((coarse, from)) if s.simple && distance > from * s.lush => coarse,
            _ => id,
        };

        for draw in &f.draws {
            let id = draw.mesh.0 as usize;
            let Some(mesh) = store.meshes.get(id).filter(|m| !m.parts().is_empty()) else { continue };
            let bounds = mesh.bounds.transform(&draw.xf);
            // In metres of the mesh itself.
            let level = |error: f32| detail::pick(&mesh.levels, error * mesh.bounds.radius / bounds.radius.max(1e-6));
            // Pieces of the level are wide and flat: their box tells much better how close they are.
            let distance = match draw.xf == Mat4::IDENTITY {
                true => ((bounds.center - eye).abs() - mesh.half).max(Vec3::ZERO).length(),
                false => (bounds.center.distance(eye) - bounds.radius).max(0.0),
            };
            let grass = mesh.foliage && bounds.radius < GRASS_RADIUS;
            if reflection.is_none() && mesh.has_opaque && !grass && (draw.dissolve < 0.6 || draw.flash < -1.0) {
                for ((volume, cascade), list) in volumes.iter().zip(cascades).zip(&mut casters).take(if far_shadows { 2 } else { 1 }) {
                    // The filter swallows a shadow of a few texels anyway.
                    if bounds.radius > s.least_caster * cascade.texel && volume.casts_into(&bounds) {
                        list.push(Item { draw, mesh: id, level: level(s.shadow_slack * cascade.texel), grow: 1.0, distance });
                    }
                }
            }
            let grow = if grass { 1.0 - smoothstep(s.grass_range * 0.7, s.grass_range, distance) } else { 1.0 };
            if grow <= 0.02 || bounds.radius < distance * s.min_size || !frustum.contains(&bounds) {
                continue;
            }
            if mesh.has_opaque {
                let (mesh, level) = match mesh.sparse {
                    Some((sparse, from)) if distance > from * s.lush => (coarse(sparse, distance), 0),
                    _ => match coarse(id, distance) {
                        fine if fine == id => (id, level(slack(distance))),
                        // The plain stand-in may have fewer levels of its own.
                        plain => (plain, level(slack(distance)).min(store.meshes[plain].levels.len() - 1)),
                    },
                };
                seen.push(Item { draw, mesh, level, grow, distance });
            }
            if mesh.has_blend && reflection.is_none() {
                scene.push_blended(&mut blended, draw, id, mesh, store, bounds.center.distance(eye), bounds.radius);
            }
        }
        scene.opaque = scene.push_batches(seen);
        scene.shadows = casters.map(|list| scene.push_batches(list));
        scene.push_skinned(f, store, &frustum, to_sun(&f.env), &mut blended, &slack, s.shadow_slack * cascades[0].texel, eye);
        if reflection.is_none() {
            scene.push_particles(f, &frustum, blended);
            scene.push_weather(f, &frustum, s.drops);
        }
        scene
    }

    /// Batches come front to back, so that the depth test spares the shading of what lies behind.
    fn push_batches(&mut self, mut items: Vec<Item>) -> Vec<Batch> {
        let mirrored = |d: &Draw| d.xf.determinant() < 0.0;
        let fades = |d: &Draw| d.dissolve > 0.0;
        items.sort_by_key(|i| (i.mesh, i.level, mirrored(i.draw), fades(i.draw)));
        let mut batches: Vec<(f32, Batch)> = vec![];
        for i in items {
            let n = self.instances.len() as u32;
            self.instances.push(instance(i.draw, i.grow));
            let (flip, gone) = (mirrored(i.draw), fades(i.draw));
            match batches.last_mut() {
                Some((near, b)) if (b.mesh, b.level) == (i.mesh, i.level) && (b.mirrored, b.fades) == (flip, gone) => {
                    b.instances.end = n + 1;
                    *near = near.min(i.distance);
                }
                _ => batches.push((i.distance, Batch { mesh: i.mesh, level: i.level, instances: n..n + 1, mirrored: flip, fades: gone })),
            }
        }
        batches.sort_by(|a, b| a.0.total_cmp(&b.0));
        batches.into_iter().map(|(_, b)| b).collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn push_blended(&mut self, out: &mut Vec<(f32, Transparent)>, d: &Draw, id: usize, mesh: &Mesh, store: &Store, distance: f32, radius: f32) {
        let n = self.instances.len() as u32;
        self.instances.push(instance(d, 1.0));
        let batch = Batch { mesh: id, level: 0, instances: n..n + 1, mirrored: d.xf.determinant() < 0.0, fades: true };
        for (part, p) in mesh.parts().iter().enumerate() {
            let m = &store.materials[p.mat.0 as usize];
            if m.blends() {
                // Water spreads far beyond its centre and everything floats above it.
                let key = if m.shading == Shading::Water { distance + radius } else { distance };
                out.push((key, Transparent::Mesh { batch: batch.clone(), part }));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_skinned(&mut self, f: &Frame, store: &Store, frustum: &Frustum, sun: Vec3, blended: &mut Vec<(f32, Transparent)>, slack: &impl Fn(f32) -> f32, texel: f32, eye: Vec3) {
        // The layers of the clothes lie close to each other: beyond this they show through, however few pixels there are.
        let worn = |distance: f32| (0.5 * slack(distance)).min(0.0007 * distance);
        for (source, d) in f.skinned.iter().enumerate() {
            let id = d.mesh.0 as usize;
            let Some(mesh) = store.skinned.get(id).filter(|m| !m.parts().is_empty()) else { continue };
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
                // See `near_fade` in `mesh.wgsl`.
                fades: d.dissolve > 0.0 || bounds.center.distance(eye) < bounds.radius + 0.9,
                level: detail::pick(&mesh.levels, worn(root.transform_point3(mesh.bounds.center).distance(eye) - 0.6)),
                shadow_level: detail::pick(&mesh.levels, texel),
                face: face_view(d, mesh.face, eye),
            };
            if item.visible && mesh.parts().iter().any(|p| store.materials[p.mat.0 as usize].blends()) {
                let distance = bounds.center.distance(f.camera.eye);
                blended.push((distance, Transparent::Skinned(self.skinned.len())));
            }
            self.skins.push(skin(d, mesh.face, sun));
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

impl Scene {
    /// What falls from the sky, straight from the time: nothing has to remember single drops. It comes last and unsorted, since all of it
    /// is thin and looks alike. `most`: how many a downpour has on this quality level.
    fn push_weather(&mut self, f: &Frame, frustum: &Frustum, most: usize) {
        use crate::world::terrain::hash;
        let (air, eye) = (&f.air, f.camera.eye);
        let (first, moment) = (self.particles.len(), f.time - air.time);
        let drift = air.drift + air.wind.xz() * moment;
        let light = f.env.ambient.element_sum() / 3.0 * 0.75 + f.env.sun_color.element_sum() / 3.0 * 0.3;
        let dry = 1.0 - f.immersion;
        // Everything lives in a box around the eye and comes in again on the other side.
        let wrap = |p: Vec3, size: Vec3| {
            let d = p - eye;
            eye + d - (d / size).round() * size
        };
        let open = |p: Vec3| air.roofs.top(p).is_none_or(|y| p.y > y);
        let mut add = |pos: Vec3, size: f32, stretch: Vec3, rot: f32, color: Vec4, sprite: Sprite, flat: bool| {
            let reach = size + stretch.length();
            if color.w > 0.004 && frustum.contains(&super::store::Sphere { center: pos, radius: reach }) {
                let mut u = particle(&Particle { pos, size, color, stretch, rot, sprite, additive: false });
                u.kind[2] = flat as u8 as f32;
                self.particles.push(u);
            }
        };
        let rain = air.sky.rain * dry;
        for i in 0..(most as f32 * rain) as i32 {
            let h = |k: i32| hash(i, k, 611);
            // A drop is heavier than the air that carries it.
            let fall = vec3(0.0, -8.6 - 2.4 * h(4), 0.0);
            let size = vec3(26.0, 18.0, 26.0);
            let way = vec3(drift.x * 0.62, fall.y * f.time, drift.y * 0.62);
            let p = wrap(vec3(h(1), h(2), h(3)) * size + way, size);
            let near = p.distance(eye);
            if open(p) && near > 0.9 {
                let streak = (fall + air.wind * 0.62) * (0.034 + 0.016 * h(5));
                let shade = vec3(0.86, 0.93, 1.0) * light.min(1.05);
                add(p, 0.006 + near * 0.0006, streak, 0.0, shade.extend((0.16 + 0.2 * h(6)) * smoothstep(13.5, 9.0, near)), Sprite::Spark, false);
            }
        }
        // Where they land: a ring that widens on the floor.
        for i in 0..(most as f32 * rain * 0.16) as i32 {
            let life = 0.34;
            let beat = f.time / life + hash(i, 1, 612);
            let (n, age) = (beat.floor() as i32, beat.fract());
            let h = |k: i32| hash(i, n, k + 613);
            let at = vec3(f.player_pos.x + (h(1) - 0.5) * 20.0, 0.0, f.player_pos.z + (h(2) - 0.5) * 20.0);
            if let Some(y) = air.roofs.top(at).filter(|y| (y - eye.y).abs() < 9.0) {
                let shade = vec3(0.88, 0.95, 1.0) * light.min(1.05);
                add(at.with_y(y + 0.02), 0.02 + 0.1 * age * (0.6 + 0.8 * h(3)), Vec3::ZERO, 0.0, shade.extend(0.42 * (1.0 - age)), Sprite::Ring, true);
            }
        }
        let snow = air.sky.snow * dry;
        for i in 0..(most as f32 * snow * 0.8) as i32 {
            let h = |k: i32| hash(i, k, 617);
            let size = vec3(24.0, 16.0, 24.0);
            let turn = f.time * (0.7 + h(4)) + h(5) * 2.0 * PI;
            let sway = vec3(turn.cos(), 0.0, (turn * 0.83).sin()) * 0.28;
            let p = wrap(vec3(h(1), h(2), h(3)) * size + vec3(drift.x, -(0.9 + 0.7 * h(6)) * f.time, drift.y) + sway, size);
            let near = p.distance(eye);
            if open(p) && near > 0.7 {
                add(p, 0.012 + 0.016 * h(7), Vec3::ZERO, 0.0, (Vec3::ONE * light.min(1.1)).extend(0.85 * smoothstep(12.0, 8.0, near)), Sprite::Soft, false);
            }
        }
        // Sand and ash run with the wind, low over the ground and in streaks where it is strong.
        let haze = air.haze * dry * (1.0 - f.env.indoor);
        for i in 0..(most as f32 * 0.5 * haze) as i32 {
            let h = |k: i32| hash(i, k, 623);
            let size = vec3(22.0, 9.0, 22.0);
            let pace = 1.5 + 2.2 * air.haze;
            let way = vec3(drift.x * pace, -0.25 * f.time + 0.2 * (f.time * (0.6 + h(4)) + h(5) * 6.0).sin(), drift.y * pace);
            let p = wrap(vec3(h(1), h(2), h(3)) * size + way, size);
            let near = p.distance(eye);
            if open(p) && near > 0.8 {
                let tint = air.dust * (0.75 + 0.4 * h(6)) * light.min(1.05);
                add(p, 0.007 + 0.009 * h(7), air.wind * pace * 0.022, 0.0, tint.extend(0.5 * smoothstep(10.5, 7.0, near)), Sprite::Soft, false);
            }
        }
        // Leaves and petals ride on the gusts.
        let blown = smoothstep(1.1, 3.4, air.wind.length()) * dry * (1.0 - f.env.indoor);
        for i in 0..(air.litter.w * (most as f32).sqrt() * 1.1 * blown) as i32 {
            let h = |k: i32| hash(i, k, 619);
            let size = vec3(34.0, 11.0, 34.0);
            let turn = f.time * (1.1 + 1.6 * h(4)) + h(5) * 2.0 * PI;
            let swirl = vec3(turn.sin(), 0.5 * (turn * 1.3).cos(), (turn * 0.9).cos()) * 0.5;
            let p = wrap(vec3(h(1), h(2), h(3)) * size + vec3(drift.x, -0.45 * f.time, drift.y) * (0.8 + 0.3 * h(6)) + swirl, size);
            let near = p.distance(eye);
            if open(p) && near > 1.2 {
                let tint = air.litter.truncate() * (0.8 + 0.35 * h(7));
                // Turning over, it shows its edge now and then.
                let side = 0.035 * (0.35 + 0.65 * (turn * 1.9).sin().abs());
                add(p, side + 0.02 * h(8), Vec3::ZERO, turn * 1.4, tint.extend(smoothstep(16.5, 11.0, near) * blown), Sprite::Leaf, false);
            }
        }
        if self.particles.len() > first {
            self.transparent.push(Transparent::Particles(first as u32..self.particles.len() as u32));
        }
    }
}

/// Pipeline for one part, or `None` when the material does not take part in that pass.
pub fn key(m: &GpuMaterial, pass: Pass, skinned: bool, mirrored: bool, fades: bool) -> Option<MeshKey> {
    let takes_part = match pass {
        Pass::Opaque => !m.blends(),
        // Eyes sit inside the head.
        Pass::Shadow => !m.blends() && m.shading != Shading::Eye,
        Pass::Blend => m.blends(),
        Pass::Veiled => m.through_hair,
        Pass::Outline => m.outline && !m.blends(),
    };
    let outline = pass == Pass::Outline;
    let cull = match (m.double_sided && !outline && pass != Pass::Veiled, mirrored != outline) {
        (true, _) => Cull::None,
        (_, true) => Cull::Front,
        (_, false) => Cull::Back,
    };
    takes_part.then_some(MeshKey { pass, skinned, shading: m.shading as u8, cutout: m.alpha == Alpha::Cutout, fades: fades && pass != Pass::Shadow, cull })
}

fn instance(d: &Draw, grow: f32) -> Instance {
    let xf = if grow < 1.0 { d.xf * Mat4::from_scale(vec3(1.0, grow, 1.0)) } else { d.xf };
    let p = d.xf.w_axis;
    let phase = (p.x * 0.731 + p.z * 1.273).fract().abs();
    Instance {
        rows: rows(&xf),
        tint: lin(d.tint.truncate()).extend(d.tint.w).to_array(),
        fx: [d.flash, d.dissolve, phase, movers::moves(d) as u8 as f32],
    }
}

fn face_view(d: &SkinnedDraw, face: Option<FaceAnchor>, eye: Vec3) -> FaceView {
    let Some(center) = face.and_then(|a| Some(d.palette.get(a.joint)?.transform_point3(a.center))) else { return FaceView::Plain };
    let to_eye = eye - center;
    match (to_eye.normalize_or_zero().dot(d.head_fwd.normalize_or_zero()), to_eye.length()) {
        (facing, _) if facing < -0.35 => FaceView::Hidden,
        (facing, distance) if facing > 0.1 && distance < CLOSE_FACE => FaceView::Close,
        _ => FaceView::Plain,
    }
}

/// The shadow of the fringe grows down to this height of the sun, see `SkinU::face_sun`. Higher ones would drop it over the eyes.
const FRINGE_REACH: f32 = 0.42;

/// See `SkinU::face_sun`; `sun` is the direction towards it in the space of the head: x = left, y = up, z = forward.
fn face_sun(sun: Vec3) -> Vec3 {
    // Light from above reaches the face like light from the front.
    let turn = sun.x.abs().atan2(sun.z + 0.35 * sun.y.max(0.0));
    let height = sun.y.clamp(0.0, 1.0).asin() / FRAC_PI_2;
    vec3(if sun.x >= 0.0 { 1.0 } else { 0.0 }, turn / PI, height.min(FRINGE_REACH))
}

fn skin(d: &SkinnedDraw, face: Option<FaceAnchor>, sun: Vec3) -> SkinU {
    let mut u = SkinU {
        face_sun: [1.0, 0.0, 1.0, d.flash],
        head: [0.0, 0.0, 0.0, d.dissolve],
        joints: [rows(&Mat4::IDENTITY); MAX_JOINTS],
        atlas: d.atlas.to_array(),
        wet: d.wet.as_deref().copied().unwrap_or_default(),
    };
    for (out, m) in u.joints.iter_mut().zip(&d.palette) {
        *out = rows(m);
    }
    if let Some((a, m)) = face.and_then(|a| d.palette.get(a.joint).map(|m| (a, m))) {
        u.head = m.transform_point3(a.center + HEAD).extend(d.dissolve).to_array();
        u.face_sun = face_sun(m.transpose().transform_vector3(sun)).extend(d.flash).to_array();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_knows_where_the_sun_is() {
        let [front, left, behind] = [Vec3::Z, Vec3::X, -Vec3::Z].map(face_sun);
        assert!(front.y < 0.01 && (left.y - 0.5).abs() < 0.01 && behind.y > 0.99);
        assert!(left.x == 1.0 && face_sun(-Vec3::X).x == 0.0);
        assert!(front.z == 0.0 && face_sun(Vec3::Y).z == FRINGE_REACH && face_sun(Vec3::Y).y < 0.01);
    }
}
