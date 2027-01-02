//! GPU copies of textures, materials and meshes.
use super::{
    detail::{self, Corner, Level},
    pipelines::Layouts,
    uniforms::{MaterialU, linear_to_srgb, srgb_to_linear},
};
use crate::{gpu::Gpu, types::*};
use std::collections::HashMap;
use wgpu::util::{BufferInitDescriptor, DeviceExt};

pub struct Texture {
    pub view: wgpu::TextureView,
    pub repeat: bool,
    /// Used by the UI pass.
    pub ui_group: wgpu::BindGroup,
}

pub struct GpuMaterial {
    pub group: wgpu::BindGroup,
    pub shading: Shading,
    pub alpha: Alpha,
    pub double_sided: bool,
    pub outline: bool,
    pub through_hair: bool,
}

impl GpuMaterial {
    /// Water always blends: its opacity depends on depth.
    pub fn blends(&self) -> bool {
        self.alpha == Alpha::Blend || self.shading == Shading::Water
    }
}

/// Bounding sphere in object space.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
}

impl Sphere {
    pub fn of(points: impl Iterator<Item = Vec3> + Clone) -> Self {
        let (lo, hi) = points
            .clone()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
        if lo.x > hi.x {
            return Self::default();
        }
        let center = (lo + hi) * 0.5;
        let radius = points.map(|p| p.distance_squared(center)).fold(0.0, f32::max).sqrt();
        Self { center, radius }
    }

    pub fn transform(&self, m: &Mat4) -> Self {
        let scale = m.x_axis.length().max(m.y_axis.length()).max(m.z_axis.length());
        Self { center: m.transform_point3(self.center), radius: self.radius * scale }
    }
}

fn half_extent(points: impl Iterator<Item = Vec3>) -> Vec3 {
    let (lo, hi) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
    ((hi - lo) * 0.5).max(Vec3::ZERO)
}

pub struct Mesh {
    pub verts: wgpu::Buffer,
    /// Smoothed normals (snorm8x4) for the outline hull, or else what `chamfers` found.
    pub smooth: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub levels: Vec<Level>,
    pub bounds: Sphere,
    /// See `Renderer::set_sparse`.
    pub sparse: Option<(usize, f32)>,
    /// The same for simple settings only.
    pub coarse: Option<(usize, f32)>,
    /// Half the size of its box, around the same centre.
    pub half: Vec3,
    pub has_opaque: bool,
    pub has_blend: bool,
    /// Every part is foliage: it can be thinned out with distance.
    pub foliage: bool,
    /// See `Renderer::mark_furniture`.
    pub furniture: bool,
}

pub struct SkinnedMesh {
    pub verts: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub levels: Vec<Level>,
    pub bounds: Sphere,
    pub half: Vec3,
    pub vertex_count: usize,
    pub face: Option<FaceAnchor>,
    pub morphs: Vec<Morph>,
    /// One blended copy per draw of this mesh in the same frame.
    pub morph_slots: Vec<MorphSlot>,
}

/// Bind-pose centre of the face and the joint that carries it.
#[derive(Clone, Copy, Debug)]
pub struct FaceAnchor {
    pub joint: usize,
    pub center: Vec3,
}

/// Blended position and normal offsets of one instance of a skinned mesh.
pub struct MorphSlot {
    pub buffer: wgpu::Buffer,
    weights: Vec<f32>,
    deltas: Vec<[f32; 6]>,
}

pub struct Store {
    pub textures: Vec<Texture>,
    pub materials: Vec<GpuMaterial>,
    pub meshes: Vec<Mesh>,
    pub skinned: Vec<SkinnedMesh>,
    pub white: Texture,
    black: Texture,
    samplers: Samplers,
}

struct Samplers {
    repeat: wgpu::Sampler,
    clamp: wgpu::Sampler,
}

impl Store {
    pub fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        let samplers = Samplers {
            repeat: sampler(gpu, wgpu::AddressMode::Repeat),
            clamp: sampler(gpu, wgpu::AddressMode::ClampToEdge),
        };
        let solid = |v: u8| TextureData { w: 1, h: 1, rgba: vec![v, v, v, 255], srgb: false, repeat: true };
        Self {
            white: upload_texture(gpu, layouts, &samplers, &solid(255)),
            black: upload_texture(gpu, layouts, &samplers, &solid(0)),
            samplers,
            textures: vec![],
            materials: vec![],
            meshes: vec![],
            skinned: vec![],
        }
    }

    pub fn add_texture(&mut self, gpu: &Gpu, layouts: &Layouts, t: &TextureData) -> TexId {
        self.textures.push(upload_texture(gpu, layouts, &self.samplers, t));
        TexId(self.textures.len() as u32 - 1)
    }

    pub fn texture(&self, id: Option<TexId>) -> Option<&Texture> {
        id.and_then(|id| self.textures.get(id.0 as usize))
    }

    pub fn add_material(&mut self, gpu: &Gpu, layouts: &Layouts, m: &Material) -> MatId {
        let uniform = gpu.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("material"),
            contents: bytemuck::bytes_of(&MaterialU::new(m)),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let base = self.texture(m.base).unwrap_or(&self.white);
        // Without a texture the emissive colour applies to the whole surface.
        let emissive = self.texture(m.emissive_tex).unwrap_or(if m.emissive == Vec3::ZERO { &self.black } else { &self.white });
        let smp = if base.repeat { &self.samplers.repeat } else { &self.samplers.clamp };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("material"),
            layout: &layouts.material,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&base.view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&emissive.view) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(smp) },
            ],
        });
        self.materials.push(GpuMaterial {
            group,
            shading: m.shading,
            alpha: m.alpha,
            double_sided: m.double_sided,
            outline: m.outline > 0.0,
            through_hair: m.through_hair,
        });
        MatId(self.materials.len() as u32 - 1)
    }

    pub fn add_mesh(&mut self, gpu: &Gpu, m: &MeshData) -> MeshId {
        let parts = self.valid_parts(&m.parts, m.indices.len());
        let mats = || parts.iter().map(|p| &self.materials[p.mat.0 as usize]);
        let mut indices = wound(&m.indices, |i| m.verts.get(i).map(|v| (v.pos.into(), v.normal.into())));
        let outlined = mats().any(|x| x.outline);
        let smooth = if outlined { smooth_normals(&m.verts) } else { chamfers(&m.verts, &m.indices) };
        let bounds = Sphere::of(m.verts.iter().map(|v| Vec3::from(v.pos)));
        let corner = |v: &Vertex| {
            let ([x, y, z], [r, g, b, _]) = (v.normal, v.color.map(|c| c as f32 / 255.0));
            Corner { pos: v.pos, look: [x, y, z, v.uv[0], v.uv[1], r, g, b] }
        };
        let corners: Vec<Corner> = m.verts.iter().map(corner).collect();
        // Rock and walls by what a pixel covers far away, small things by their size.
        let errors = if bounds.radius > 5.0 { [0.02, 0.06, 0.15, 0.4, 1.0] } else { [0.005, 0.015, 0.04, 0.1, 0.25].map(|k| k * bounds.radius) };
        let levels = detail::levels(&mut indices, &parts, &corners, &self.materials, &errors, &detail::SCENERY);
        let mesh = Mesh {
            levels,
            sparse: None,
            coarse: None,
            verts: vertex_buffer(gpu, bytemuck::cast_slice(&m.verts)),
            smooth: vertex_buffer(gpu, bytemuck::cast_slice(&smooth)),
            indices: index_buffer(gpu, &indices),
            bounds,
            half: half_extent(m.verts.iter().map(|v| v.pos.into())),
            has_opaque: mats().any(|x| !x.blends()),
            has_blend: mats().any(|x| x.blends()),
            foliage: !parts.is_empty() && mats().all(|x| x.shading == Shading::Foliage),
            furniture: false,
        };
        self.meshes.push(mesh);
        MeshId(self.meshes.len() as u32 - 1)
    }

    pub fn add_skinned(&mut self, gpu: &Gpu, m: &SkinnedMeshData) -> SkinId {
        let parts = self.valid_parts(&m.parts, m.indices.len());
        let face_indices = parts
            .iter()
            .filter(|p| self.materials[p.mat.0 as usize].shading == Shading::Face)
            .flat_map(|p| &m.indices[p.start as usize..(p.start + p.count) as usize]);
        let mut indices = wound(&m.indices, |i| m.verts.get(i).map(|v| (v.pos.into(), v.normal.into())));
        let face = face_anchor(face_indices.filter_map(|&i| m.verts.get(i as usize)));
        let corner = |v: &SkinVertex| {
            let [x, y, z] = v.normal;
            Corner { pos: v.pos, look: [x, y, z, v.uv[0], v.uv[1], 0.0, 0.0, 0.0] }
        };
        let corners: Vec<Corner> = m.verts.iter().map(corner).collect();
        self.skinned.push(SkinnedMesh {
            levels: detail::levels(&mut indices, &parts, &corners, &self.materials, &[0.002, 0.005, 0.012, 0.03], &detail::CHARACTER),
            verts: vertex_buffer(gpu, bytemuck::cast_slice(&m.verts)),
            indices: index_buffer(gpu, &indices),
            bounds: Sphere::of(m.verts.iter().map(|v| Vec3::from(v.pos))),
            half: half_extent(m.verts.iter().map(|v| v.pos.into())),
            vertex_count: m.verts.len(),
            morphs: m.morphs.clone(),
            morph_slots: vec![],
            face,
        });
        SkinId(self.skinned.len() as u32 - 1)
    }

    /// Drops parts with an unknown material or indices out of range instead of failing at draw time.
    fn valid_parts(&self, parts: &[Part], indices: usize) -> Vec<Part> {
        let ok = |p: &&Part| {
            p.count > 0 && (p.mat.0 as usize) < self.materials.len() && p.start as usize + p.count as usize <= indices
        };
        parts.iter().filter(ok).cloned().collect()
    }
}

impl SkinnedMesh {
    /// The parts of the original.
    pub fn parts(&self) -> &[Part] { &self.levels[0].parts }
    /// Makes sure slot `k` exists and holds the blend for `weights`; uploads only when they changed.
    pub fn blend_morphs(&mut self, gpu: &Gpu, k: usize, weights: &[f32]) {
        while self.morph_slots.len() <= k {
            let deltas = vec![[0.0; 6]; self.vertex_count.max(1)];
            let buffer = vertex_buffer(gpu, bytemuck::cast_slice(&deltas));
            self.morph_slots.push(MorphSlot { buffer, weights: vec![], deltas });
        }
        let slot = &mut self.morph_slots[k];
        let changed = |i: usize| {
            let old = slot.weights.get(i).copied().unwrap_or(0.0);
            (old - weights.get(i).copied().unwrap_or(0.0)).abs() > 1e-3
        };
        if !(0..self.morphs.len()).any(changed) {
            return;
        }
        let old = std::mem::replace(&mut slot.weights, weights.to_vec());
        let weight = |w: &[f32], i: usize| w.get(i).copied().unwrap_or(0.0);
        let (mut lo, mut hi) = (usize::MAX, 0);
        let touched = |i: usize| weight(&old, i) != 0.0 || weight(weights, i) != 0.0;
        for (_, m) in self.morphs.iter().enumerate().filter(|(i, _)| touched(*i)) {
            for v in m.deltas.iter().map(|d| d.0 as usize) {
                if let Some(d) = slot.deltas.get_mut(v) {
                    *d = [0.0; 6];
                    (lo, hi) = (lo.min(v), hi.max(v + 1));
                }
            }
        }
        for (i, m) in self.morphs.iter().enumerate() {
            let w = weight(weights, i);
            if w == 0.0 {
                continue;
            }
            for (v, p, n) in &m.deltas {
                if let Some(d) = slot.deltas.get_mut(*v as usize) {
                    for a in 0..3 {
                        d[a] += p[a] * w;
                        d[a + 3] += n[a] * w;
                    }
                }
            }
        }
        if lo < hi {
            gpu.queue.write_buffer(&slot.buffer, (lo * 24) as u64, bytemuck::cast_slice(&slot.deltas[lo..hi]));
        }
    }
}

impl Mesh {
    /// The parts of the original.
    pub fn parts(&self) -> &[Part] { &self.levels[0].parts }
}

fn vertex_buffer(gpu: &Gpu, data: &[u8]) -> wgpu::Buffer {
    // Zero-sized buffers cannot be bound.
    let contents = if data.is_empty() { &[0u8; 128][..] } else { data };
    let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
    gpu.device.create_buffer_init(&BufferInitDescriptor { label: Some("vertices"), contents, usage })
}

fn index_buffer(gpu: &Gpu, indices: &[u32]) -> wgpu::Buffer {
    let contents = if indices.is_empty() { &[0u32; 3][..] } else { indices };
    gpu.device.create_buffer_init(&BufferInitDescriptor {
        label: Some("indices"),
        contents: bytemuck::cast_slice(contents),
        usage: wgpu::BufferUsages::INDEX,
    })
}

/// Flips the triangles whose winding contradicts their normals, so culling and outlines work with any source.
/// `vertex` returns position and normal; triangles with a missing vertex collapse.
fn wound(indices: &[u32], vertex: impl Fn(usize) -> Option<(Vec3, Vec3)>) -> Vec<u32> {
    let mut out = Vec::with_capacity(indices.len());
    for t in indices.chunks_exact(3) {
        let [Some(a), Some(b), Some(c)] = [t[0], t[1], t[2]].map(|i| vertex(i as usize)) else {
            out.extend([0, 0, 0]);
            continue;
        };
        let front = (b.0 - a.0).cross(c.0 - a.0).dot(a.1 + b.1 + c.1) >= 0.0;
        out.extend(if front { [t[0], t[1], t[2]] } else { [t[0], t[2], t[1]] });
    }
    out
}

fn sampler(gpu: &Gpu, mode: wgpu::AddressMode) -> wgpu::Sampler {
    gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("material"),
        address_mode_u: mode,
        address_mode_v: mode,
        address_mode_w: mode,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 4,
        ..Default::default()
    })
}

fn upload_texture(gpu: &Gpu, layouts: &Layouts, samplers: &Samplers, t: &TextureData) -> Texture {
    let mut mips = mip_chain(t);
    // Phones with little memory swap it to their storage, and a small screen does not show the difference.
    let short_of_memory = cfg!(target_os = "android") && crate::gpu::small_memory();
    let limit = gpu.device.limits().max_texture_dimension_2d.min(if short_of_memory { 1024 } else { u32::MAX });
    while mips.len() > 1 && mips[0].0.max(mips[0].1) > limit {
        mips.remove(0);
    }
    let data: Vec<u8> = mips.iter().flat_map(|m| m.2.iter().copied()).collect();
    let format = if t.srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm };
    let texture = gpu.device.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: Some("texture"),
            size: wgpu::Extent3d { width: mips[0].0, height: mips[0].1, depth_or_array_layers: 1 },
            mip_level_count: mips.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        },
        wgpu::util::TextureDataOrder::MipMajor,
        &data,
    );
    let view = texture.create_view(&Default::default());
    let smp = if t.repeat { &samplers.repeat } else { &samplers.clamp };
    let ui_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ui texture"),
        layout: &layouts.ui_texture,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(smp) },
        ],
    });
    Texture { view, repeat: t.repeat, ui_group }
}

type Mip = (u32, u32, Vec<u8>);

/// Box-filtered mips in linear light. Colour is weighted by alpha so cutouts do not get dark fringes.
fn mip_chain(t: &TextureData) -> Vec<Mip> {
    let expected = t.w as usize * t.h as usize * 4;
    if expected == 0 || t.rgba.len() < expected {
        log::warn!("invalid texture data: {}x{} with {} bytes", t.w, t.h, t.rgba.len());
        return vec![(1, 1, vec![255, 0, 255, 255])];
    }
    let decode: Vec<f32> = (0..256).map(|i| i as f32 / 255.0).map(|c| if t.srgb { srgb_to_linear(c) } else { c }).collect();
    let encode: Vec<u8> = (0..4096)
        .map(|i| i as f32 / 4095.0)
        .map(|c| ((if t.srgb { linear_to_srgb(c) } else { c }) * 255.0 + 0.5) as u8)
        .collect();
    let mut mips = vec![(t.w, t.h, t.rgba[..expected].to_vec())];
    loop {
        let (w, h, src) = &mips[mips.len() - 1];
        if *w <= 1 && *h <= 1 {
            return mips;
        }
        let next = half_size(*w as usize, *h as usize, src, &decode, &encode);
        mips.push(next);
    }
}

fn half_size(w: usize, h: usize, src: &[u8], decode: &[f32], encode: &[u8]) -> Mip {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        for x in 0..nw {
            let (mut rgb, mut plain, mut alpha) = ([0.0f32; 3], [0.0f32; 3], 0.0f32);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let i = ((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 4;
                let a = src[i + 3] as f32;
                alpha += a;
                for c in 0..3 {
                    let v = decode[src[i + c] as usize];
                    rgb[c] += v * a;
                    plain[c] += v;
                }
            }
            for c in 0..3 {
                let v = if alpha > 0.0 { rgb[c] / alpha } else { plain[c] * 0.25 };
                out.push(encode[(v * 4095.0 + 0.5) as usize]);
            }
            out.push((alpha * 0.25 + 0.5) as u8);
        }
    }
    (nw as u32, nh as u32, out)
}

fn corner_key(v: &Vertex) -> [i32; 3] { v.pos.map(|c| (c * 2048.0).round() as i32) }

/// Counts each direction once: a face split in many triangles must not outweigh the others.
fn add_direction(normals: &mut Vec<Vec3>, v: &Vertex) {
    let n = Vec3::from(v.normal).normalize_or_zero();
    if !normals.iter().any(|m| m.dot(n) > 0.99) {
        normals.push(n);
    }
}

/// Averages the normals of coincident vertices so that hard edges do not split the outline hull.
/// Marks in w where the faces of a block meet over a narrow chamfer whose normals run from one face to the other. The contours of the
/// world draw the edge in its middle. Columns and ropes turn in every strip and have no flat neighbours, so they are not meant.
pub fn chamfers(verts: &[Vertex], indices: &[u32]) -> Vec<[i8; 4]> {
    let normal = |i: u32| verts.get(i as usize).map_or(Vec3::ZERO, |v| v.normal.into());
    let mut seen = vec![0u8; verts.len()];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [normal(t[0]), normal(t[1]), normal(t[2])];
        let least = a.dot(b).min(b.dot(c)).min(c.dot(a));
        let mark = if least > 0.999 { 1 } else if least < 0.55 { 2 } else { continue };
        for i in t {
            if let Some(s) = seen.get_mut(*i as usize) {
                *s |= mark;
            }
        }
    }
    seen.into_iter().map(|s| [0, 0, 0, if s == 3 { 127 } else { 0 }]).collect()
}

fn smooth_normals(verts: &[Vertex]) -> Vec<[i8; 4]> {
    let mut sums: HashMap<[i32; 3], Vec<Vec3>> = HashMap::new();
    for v in verts {
        add_direction(sums.entry(corner_key(v)).or_default(), v);
    }
    let average = |v: &Vertex| sums[&corner_key(v)].iter().sum::<Vec3>().normalize_or(Vec3::from(v.normal));
    verts.iter().map(|v| (average(v) * 127.0).extend(0.0).to_array().map(|c| c as i8)).collect()
}

/// Centre of the face-shaded vertices, and the joint that drives most of them.
fn face_anchor<'a>(verts: impl Iterator<Item = &'a SkinVertex>) -> Option<FaceAnchor> {
    let mut weight: HashMap<u16, f32> = HashMap::new();
    let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for v in verts {
        lo = lo.min(v.pos.into());
        hi = hi.max(v.pos.into());
        for (j, w) in v.joints.iter().zip(v.weights) {
            *weight.entry(*j).or_default() += w;
        }
    }
    let (joint, _) = weight.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    Some(FaceAnchor { joint: joint as usize, center: (lo + hi) * 0.5 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mips_reach_one_pixel_and_ignore_transparent_colour() {
        let mut rgba = vec![255, 0, 0, 255];
        rgba.extend([0, 255, 0, 0].repeat(7));
        let mips = mip_chain(&TextureData { w: 4, h: 2, rgba, srgb: true, repeat: false });
        assert_eq!(mips.iter().map(|m| (m.0, m.1)).collect::<Vec<_>>(), [(4, 2), (2, 1), (1, 1)]);
        assert_eq!(mips[1].2[..4], [255, 0, 0, 64]);
    }

    #[test]
    fn inverted_triangles_are_flipped() {
        let p = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let facing = |n: Vec3| wound(&[0, 1, 2], |i| p.get(i).map(|p| (*p, n)));
        assert_eq!((facing(Vec3::Z), facing(-Vec3::Z)), (vec![0, 1, 2], vec![0, 2, 1]));
        assert_eq!(wound(&[0, 1, 9], |i| p.get(i).map(|p| (*p, Vec3::Z))), [0, 0, 0]);
    }

    #[test]
    fn only_the_chamfers_of_blocks_are_marked() {
        let v = |x: f32, y: f32, n: Vec3| Vertex { pos: [x, y, 0.0], normal: n.to_array(), ..Default::default() };
        // A face, the strip that leads round the corner and the next face. The strip shares its corners with both.
        let strip = |ahead: Vec3| {
            let verts: Vec<Vertex> = [(0.0, Vec3::Z), (1.0, Vec3::Z), (1.1, ahead), (2.1, ahead)].iter().flat_map(|(x, n)| [v(*x, 0.0, *n), v(*x, 1.0, *n)]).collect();
            let indices: Vec<u32> = (0..3u32).flat_map(|k| [0, 2, 1, 1, 2, 3].map(|i| i + 2 * k)).collect();
            chamfers(&verts, &indices).iter().map(|c| c[3]).collect::<Vec<_>>()
        };
        assert_eq!(strip(Vec3::X), [0, 0, 127, 127, 127, 127, 0, 0]);
        assert_eq!(strip(vec3(0.4, 0.0, 1.0).normalize()), [0; 8], "a slight bend");
        // A column of eight sides: every strip turns.
        let ring: Vec<Vertex> = (0..=8).flat_map(|k| { let a = k as f32 * 0.785; [0.0, 1.0].map(|y| v(a, y, vec3(a.cos(), 0.0, a.sin()))) }).collect();
        let sides: Vec<u32> = (0..8u32).flat_map(|k| [0, 2, 1, 1, 2, 3].map(|i| i + 2 * k)).collect();
        assert!(chamfers(&ring, &sides).iter().all(|c| c[3] == 0));
    }

    #[test]
    fn cube_corner_normals_point_outwards() {
        let v = |n: [f32; 3]| Vertex { pos: [1.0; 3], normal: n, ..Default::default() };
        let out = smooth_normals(&[v([1.0, 0.0, 0.0]), v([0.0, 1.0, 0.0]), v([0.0, 0.0, 1.0]), v([0.0, 0.0, 1.0])]);
        assert_eq!(out[0], [73, 73, 73, 0]);
    }
}
