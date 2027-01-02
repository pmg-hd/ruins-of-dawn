//! Bind group layouts, shader modules and the pipeline cache.
use super::{ink::{self, Way}, uniforms::{Globals, Instance, ParticleU, PostU, SkinU, UiU}};
use crate::{gpu::Gpu, types::*};
use std::{collections::{HashMap, HashSet}, sync::atomic::{AtomicUsize, Ordering::Relaxed}};
use wgpu::{BindingType, ShaderStages, vertex_attr_array};

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

macro_rules! shader {
    ($device:expr, $($file:literal),+) => {
        shader_module($device, concat!($($file, " "),+), concat!($(include_str!(concat!("shaders/", $file, ".wgsl"))),+))
    };
}

/// Like `create_shader_module`, but a mistake in the WGSL panics with its line and message.
fn shader_module(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
    // Tests can try other shaders without a build: `SHADERS=src/render/shaders`.
    #[cfg(test)]
    let fresh = std::env::var("SHADERS").ok().map(|dir| label.split_whitespace().map(|f| std::fs::read_to_string(format!("{dir}/{f}.wgsl")).expect("a shader")).collect::<String>());
    #[cfg(test)]
    let source = fresh.as_deref().unwrap_or(source);
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let source = wgpu::ShaderSource::Wgsl(source.into());
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source });
    if let Some(e) = pollster::block_on(scope.pop()) {
        let info = pollster::block_on(module.get_compilation_info());
        panic!("shader {label}: {e}\n{:#?}", info.messages);
    }
    module
}

pub struct Layouts {
    /// Camera, lights, shadow maps and shared noise.
    pub globals: wgpu::BindGroupLayout,
    /// Only the uniform block: for shadow passes, which render into the maps.
    pub globals_depth: wgpu::BindGroupLayout,
    pub material: wgpu::BindGroupLayout,
    pub skin: wgpu::BindGroupLayout,
    pub post: wgpu::BindGroupLayout,
    pub ui: wgpu::BindGroupLayout,
    pub ui_texture: wgpu::BindGroupLayout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    Opaque,
    Blend,
    Outline,
    Shadow,
    /// Lines of the face once more, faint and in front of the fringe.
    Veiled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cull {
    None,
    Back,
    /// Mirrored instances flip their winding.
    Front,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshKey {
    pub pass: Pass,
    pub skinned: bool,
    pub shading: u8,
    pub cutout: bool,
    /// Some of it may be missing: it dissolves or is close to the lens. Without this the GPU skips whatever lies behind.
    pub fades: bool,
    pub cull: Cull,
}

/// Fullscreen passes of `post.wgsl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PostPass {
    Bright,
    Down,
    Up,
    /// Also reads the shadow maps: group 0 holds the globals and group 1 the source.
    Shafts,
    Smooth,
    Occlude,
    Soften,
    Composite,
    Enlarge,
}

/// Samples, shadow taps, the bits of `lush`, simple, rich, format of the scene, way of the contours.
type SceneKey = (u32, u32, u32, bool, bool, wgpu::TextureFormat, Way);

/// The pipelines that depend on the antialiasing and on the shadows.
#[derive(Default)]
struct ScenePipelines {
    meshes: HashMap<MeshKey, wgpu::RenderPipeline>,
    sky: Option<wgpu::RenderPipeline>,
    particles: Option<wgpu::RenderPipeline>,
    ink: Option<wgpu::RenderPipeline>,
}

pub struct Pipelines {
    mesh_module: wgpu::ShaderModule,
    sky_module: wgpu::ShaderModule,
    particle_module: wgpu::ShaderModule,
    shafts_module: wgpu::ShaderModule,
    clouds_module: wgpu::ShaderModule,
    post_module: wgpu::ShaderModule,
    ui_module: wgpu::ShaderModule,
    static_layout: wgpu::PipelineLayout,
    skinned_layout: wgpu::PipelineLayout,
    static_depth_layout: wgpu::PipelineLayout,
    skinned_depth_layout: wgpu::PipelineLayout,
    scene_layout: wgpu::PipelineLayout,
    post_layout: wgpu::PipelineLayout,
    shafts_layout: wgpu::PipelineLayout,
    ui_layout: wgpu::PipelineLayout,
    /// Inputs of the contours and their pipeline layout, for pictures with one sample and with several.
    ink: [(wgpu::BindGroupLayout, wgpu::PipelineLayout); 2],
    pub hdr_format: wgpu::TextureFormat,
    samples: u32,
    shadow_taps: u32,
    lush: f32,
    simple: bool,
    rich: bool,
    way: Way,
    scene: ScenePipelines,
    /// Those of the settings used before: going back to them is immediate.
    unused: HashMap<SceneKey, ScenePipelines>,
    post: HashMap<PostPass, wgpu::RenderPipeline>,
    ui: Option<wgpu::RenderPipeline>,
    /// Format of the window the composite and UI pipelines were built for.
    target_format: wgpu::TextureFormat,
}

fn entry(binding: u32, visibility: ShaderStages, ty: BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }
}

fn uniform<T>(dynamic: bool) -> BindingType {
    BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: dynamic,
        min_binding_size: wgpu::BufferSize::new(size_of::<T>() as u64),
    }
}

fn texture(sample_type: wgpu::TextureSampleType) -> BindingType {
    BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
}

const VOLUME: BindingType = BindingType::Texture { sample_type: COLOR, view_dimension: wgpu::TextureViewDimension::D3, multisampled: false };
const COLOR: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: true };
const RAW: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: false };
const LINEAR: BindingType = BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
const COMPARE: BindingType = BindingType::Sampler(wgpu::SamplerBindingType::Comparison);

impl Layouts {
    pub fn new(gpu: &Gpu) -> Self {
        let make = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
        };
        const FRAG: ShaderStages = ShaderStages::FRAGMENT;
        const BOTH: ShaderStages = ShaderStages::VERTEX_FRAGMENT;
        Self {
            globals: make(
                "globals",
                &[
                    entry(0, BOTH, uniform::<Globals>(false)),
                    entry(1, BOTH, texture(wgpu::TextureSampleType::Depth)),
                    entry(2, BOTH, COMPARE),
                    // The far map read as raw depth: GLSL cannot read a shadow sampler without comparing.
                    entry(3, FRAG, texture(RAW)),
                    entry(4, BOTH, texture(COLOR)),
                    entry(5, FRAG, texture(COLOR)),
                    entry(6, BOTH, LINEAR),
                    entry(7, FRAG, BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering)),
                    entry(8, BOTH, VOLUME),
                    entry(9, BOTH, VOLUME),
                    entry(10, BOTH, texture(wgpu::TextureSampleType::Depth)),
                    entry(11, FRAG, texture(COLOR)),
                ],
            ),
            globals_depth: make("globals depth", &[entry(0, BOTH, uniform::<Globals>(false))]),
            material: make(
                "material",
                &[
                    entry(0, BOTH, uniform::<super::uniforms::MaterialU>(false)),
                    entry(1, FRAG, texture(COLOR)),
                    entry(2, FRAG, texture(COLOR)),
                    entry(3, FRAG, LINEAR),
                ],
            ),
            skin: make("skin", &[entry(0, BOTH, uniform::<SkinU>(true))]),
            post: make(
                "post",
                &[
                    entry(0, FRAG, uniform::<PostU>(false)),
                    entry(1, FRAG, texture(COLOR)),
                    entry(2, FRAG, texture(COLOR)),
                    entry(3, FRAG, texture(COLOR)),
                    entry(4, FRAG, LINEAR),
                    entry(5, FRAG, texture(COLOR)),
                    entry(6, FRAG, texture(COLOR)),
                ],
            ),
            ui: make("ui", &[entry(0, BOTH, uniform::<UiU>(false))]),
            ui_texture: make("ui texture", &[entry(0, FRAG, texture(COLOR)), entry(1, FRAG, LINEAR)]),
        }
    }
}

fn ink_inputs(device: &wgpu::Device, multisampled: bool) -> wgpu::BindGroupLayout {
    let read = |sample_type, multisampled| BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ink"),
        entries: &[
            entry(0, ShaderStages::FRAGMENT, uniform::<PostU>(false)),
            entry(1, ShaderStages::FRAGMENT, read(RAW, false)),
            entry(2, ShaderStages::FRAGMENT, read(RAW, multisampled)),
            entry(3, ShaderStages::FRAGMENT, read(wgpu::TextureSampleType::Depth, multisampled)),
        ],
    })
}

/// Depth is reversed in the scene passes, see `view::view_proj`.
const NEARER: wgpu::CompareFunction = wgpu::CompareFunction::GreaterEqual;

/// Color, stencil-free depth attachment state.
fn depth(write: bool, compare: wgpu::CompareFunction, bias: wgpu::DepthBiasState) -> Option<wgpu::DepthStencilState> {
    Some(wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(write),
        depth_compare: Some(compare),
        stencil: Default::default(),
        bias,
    })
}

struct Desc<'a> {
    label: &'a str,
    layout: &'a wgpu::PipelineLayout,
    module: &'a wgpu::ShaderModule,
    vs: &'a str,
    fs: Option<&'a str>,
    constants: &'a [(&'a str, f64)],
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    cull: Option<wgpu::Face>,
    depth: Option<wgpu::DepthStencilState>,
    samples: u32,
    targets: [Option<wgpu::ColorTargetState>; 2],
}

fn build(device: &wgpu::Device, d: Desc) -> wgpu::RenderPipeline {
    let compilation_options = wgpu::PipelineCompilationOptions { constants: d.constants, ..Default::default() };
    // Trailing holes do not count.
    let targets = &d.targets[..d.targets.iter().rposition(Option::is_some).map_or(0, |i| i + 1)];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(d.label),
        layout: Some(d.layout),
        vertex: wgpu::VertexState {
            module: d.module,
            entry_point: Some(d.vs),
            compilation_options: compilation_options.clone(),
            buffers: d.buffers,
        },
        primitive: wgpu::PrimitiveState { cull_mode: d.cull, ..Default::default() },
        depth_stencil: d.depth,
        multisample: wgpu::MultisampleState { count: d.samples, ..Default::default() },
        fragment: d.fs.map(|f| wgpu::FragmentState {
            module: d.module,
            entry_point: Some(f),
            compilation_options,
            targets,
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// `make` for every item, on several threads: drivers take their time to compile, and there are dozens of pipelines.
fn together<T: Sync, R: Send>(gpu: &Gpu, items: &[T], make: impl Fn(&T) -> R + Sync) -> Vec<R> {
    // One core stays free for the window.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let workers = cores.saturating_sub(1).clamp(1, 8).min(items.len());
    if workers < 2 || gpu.takes_turns() {
        return items.iter().map(make).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let turn = || Some(next.fetch_add(1, Relaxed)).filter(|i| *i < items.len());
        std::iter::from_fn(turn).map(|i| (i, make(&items[i]))).collect::<Vec<_>>()
    };
    let mut made: Vec<(usize, R)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..workers).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().expect("a pipeline")).collect()
    });
    made.sort_by_key(|(i, _)| *i);
    made.into_iter().map(|(_, r)| r).collect()
}

const PREMULTIPLIED: wgpu::BlendState = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;

impl Pipelines {
    pub fn new(gpu: &Gpu, layouts: &Layouts, hdr_format: wgpu::TextureFormat) -> Self {
        let d = &gpu.device;
        let layout = |label, groups: &[Option<&wgpu::BindGroupLayout>]| {
            d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let Layouts { globals, globals_depth, material, skin, post, ui, ui_texture } = layouts;
        Self {
            mesh_module: shader!(d, "common", "lighting", "cloth", "mesh", "water"),
            sky_module: shader!(d, "common", "sky"),
            particle_module: shader!(d, "common", "lighting", "particles"),
            shafts_module: shader!(d, "common", "lighting", "shafts"),
            clouds_module: shader!(d, "common", "clouds"),
            post_module: shader!(d, "post", "occlusion"),
            ui_module: shader!(d, "ui"),
            static_layout: layout("static", &[Some(globals), Some(material)]),
            skinned_layout: layout("skinned", &[Some(globals), Some(material), Some(skin)]),
            static_depth_layout: layout("static depth", &[Some(globals_depth), Some(material)]),
            skinned_depth_layout: layout("skinned depth", &[Some(globals_depth), Some(material), Some(skin)]),
            scene_layout: layout("scene", &[Some(globals)]),
            post_layout: layout("post", &[Some(post)]),
            shafts_layout: layout("shafts", &[Some(globals), Some(post)]),
            ui_layout: layout("ui", &[Some(ui), Some(ui_texture)]),
            ink: [false, true].map(|many| {
                let inputs = ink_inputs(d, many);
                let layout = layout("ink", &[Some(globals), Some(&inputs)]);
                (inputs, layout)
            }),
            hdr_format,
            samples: 1,
            shadow_taps: 9,
            lush: 1.0,
            simple: false,
            rich: false,
            way: Way::None,
            scene: ScenePipelines::default(),
            unused: HashMap::new(),
            post: HashMap::new(),
            ui: None,
            target_format: gpu.format,
        }
    }

    /// Puts away the pipelines that no longer match; `ensure_*` builds what is missing. Returns true if the mesh ones changed.
    pub fn configure(&mut self, s: &super::Settings, hdr_format: wgpu::TextureFormat, way: Way, target_format: wgpu::TextureFormat) -> bool {
        let old = (self.samples, self.shadow_taps, self.lush.to_bits(), self.simple, self.rich, self.hdr_format, self.way);
        let new = (s.samples, s.shadow_taps, s.lush.to_bits(), s.simple, s.rich, hdr_format, way);
        let stale = old != new;
        if stale {
            let next = self.unused.remove(&new).unwrap_or_default();
            let last = std::mem::replace(&mut self.scene, next);
            self.unused.insert(old, last);
            (self.samples, self.shadow_taps, self.lush, self.simple, self.rich, self.way) = (s.samples, s.shadow_taps, s.lush, s.simple, s.rich, way);
        }
        if hdr_format != self.hdr_format {
            self.hdr_format = hdr_format;
            self.post.clear();
        }
        if target_format != self.target_format {
            self.target_format = target_format;
            self.post.clear();
            self.ui = None;
        }
        stale
    }

    pub fn ensure_fixed(&mut self, gpu: &Gpu) {
        if self.scene.sky.is_none() {
            self.scene.sky = Some(self.build_sky(gpu));
        }
        if self.scene.particles.is_none() {
            self.scene.particles = Some(self.build_particles(gpu));
        }
        if self.scene.ink.is_none() && self.way == Way::Early {
            self.scene.ink = Some(self.build_ink(gpu));
        }
        if self.ui.is_none() {
            self.ui = Some(self.build_ui(gpu));
        }
        let post = [PostPass::Bright, PostPass::Down, PostPass::Up, PostPass::Shafts, PostPass::Smooth, PostPass::Occlude, PostPass::Soften, PostPass::Composite, PostPass::Enlarge];
        let missing: Vec<PostPass> = post.into_iter().filter(|p| !self.post.contains_key(p)).collect();
        let built = together(gpu, &missing, |p| self.build_post(gpu, *p));
        self.post.extend(missing.into_iter().zip(built));
    }

    pub fn ensure_meshes(&mut self, gpu: &Gpu, keys: impl IntoIterator<Item = MeshKey>) {
        let missing: HashSet<MeshKey> = keys.into_iter().filter(|k| !self.scene.meshes.contains_key(k)).collect();
        let missing: Vec<MeshKey> = missing.into_iter().collect();
        let built = together(gpu, &missing, |k| self.build_mesh(gpu, *k));
        self.scene.meshes.extend(missing.into_iter().zip(built));
    }

    pub fn mesh(&self, key: &MeshKey) -> Option<&wgpu::RenderPipeline> { self.scene.meshes.get(key) }
    pub fn sky(&self) -> Option<&wgpu::RenderPipeline> { self.scene.sky.as_ref() }
    pub fn particles(&self) -> Option<&wgpu::RenderPipeline> { self.scene.particles.as_ref() }
    pub fn ink(&self) -> Option<&wgpu::RenderPipeline> { self.scene.ink.as_ref() }
    pub fn ink_layout(&self, many: bool) -> &wgpu::BindGroupLayout { &self.ink[many as usize].0 }
    pub fn ui(&self) -> Option<&wgpu::RenderPipeline> { self.ui.as_ref() }
    pub fn post(&self, pass: PostPass) -> Option<&wgpu::RenderPipeline> { self.post.get(&pass) }

    fn hdr_target(&self, blend: Option<wgpu::BlendState>) -> Option<wgpu::ColorTargetState> {
        // Alpha stores the view distance of opaque pixels: blended surfaces keep it.
        let write_mask = if blend.is_some() { wgpu::ColorWrites::COLOR } else { wgpu::ColorWrites::ALL };
        Some(wgpu::ColorTargetState { format: self.hdr_format, blend, write_mask })
    }

    /// The picture and, where the world has contours, what they are made from. `fills`: surfaces that stand for themselves.
    fn scene_targets(&self, blend: Option<wgpu::BlendState>, fills: bool) -> [Option<wgpu::ColorTargetState>; 2] {
        // What blends over the scene takes away the lines behind it, as far as it hides them. On desktops they are already drawn by then.
        let hides = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
        let (blend_lines, write_mask) = match (fills, self.way) {
            (true, _) if blend.is_none() => (None, wgpu::ColorWrites::ALL),
            (true, Way::Late) => (Some(wgpu::BlendState { color: hides, alpha: hides }), wgpu::ColorWrites::BLUE),
            _ => (None, wgpu::ColorWrites::empty()),
        };
        let lines = wgpu::ColorTargetState { format: ink::FORMAT, blend: blend_lines, write_mask };
        [self.hdr_target(blend), (self.way != Way::None).then_some(lines)]
    }

    fn build_mesh(&self, gpu: &Gpu, k: MeshKey) -> wgpu::RenderPipeline {
        let static_verts = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Unorm8x4];
        let smooth = vertex_attr_array![4 => Snorm8x4];
        let instance = vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4];
        let skinned_verts = vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint16x4, 4 => Float32x4, 5 => Float32x4];
        let morphs = vertex_attr_array![6 => Float32x3, 7 => Float32x3];
        let slot = |stride: usize, step_mode, attributes| {
            Some(wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode, attributes })
        };
        use wgpu::VertexStepMode::{Instance as PerInstance, Vertex as PerVertex};
        let static_buffers = [
            slot(size_of::<Vertex>(), PerVertex, &static_verts[..]),
            slot(4, PerVertex, &smooth),
            slot(size_of::<Instance>(), PerInstance, &instance),
        ];
        let skinned_buffers =
            [slot(size_of::<SkinVertex>(), PerVertex, &skinned_verts[..]), slot(24, PerVertex, &morphs)];
        let shadow = k.pass == Pass::Shadow;
        let vs = match (k.skinned, k.pass) {
            (false, Pass::Outline) => "vs_static_outline",
            (true, Pass::Outline) => "vs_skinned_outline",
            (false, Pass::Shadow) => "vs_static_shadow",
            (false, _) => "vs_static",
            (true, _) => "vs_skinned",
        };
        let lined = self.way != Way::None;
        let fs = match k.pass {
            Pass::Opaque | Pass::Blend | Pass::Veiled => Some(if lined { "fs_main_lined" } else { "fs_main" }),
            Pass::Outline => Some(if lined { "fs_outline_lined" } else { "fs_outline" }),
            Pass::Shadow => k.cutout.then_some("fs_shadow_cutout"),
        };
        let layout = match (k.skinned, shadow) {
            (false, false) => &self.static_layout,
            (true, false) => &self.skinned_layout,
            (false, true) => &self.static_depth_layout,
            (true, true) => &self.skinned_depth_layout,
        };
        let cull = match k.cull {
            Cull::None => None,
            Cull::Back => Some(wgpu::Face::Back),
            Cull::Front => Some(wgpu::Face::Front),
        };
        let bias = if shadow {
            wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 }
        } else {
            Default::default()
        };
        let blended = matches!(k.pass, Pass::Blend | Pass::Veiled);
        // Blades of grass: nothing of them is left to do per pixel.
        let painted = self.simple && k.pass == Pass::Opaque && k.shading == Shading::Foliage as u8 && !(k.cutout || k.fades || k.skinned);
        let constants = [
            ("SHADING", k.shading as f64),
            ("CUTOUT", k.cutout as u8 as f64),
            ("BLENDED", blended as u8 as f64),
            ("VEILED", (k.pass == Pass::Veiled) as u8 as f64),
            ("SHADOW_TAPS", self.shadow_taps as f64),
            ("SKINNED", k.skinned as u8 as f64),
            ("FADES", k.fades as u8 as f64),
            ("LUSH", self.lush as f64),
            ("SIMPLE", self.simple as u8 as f64),
            ("PAINTED", painted as u8 as f64),
            ("LATE_INK", (self.way == Way::Late) as u8 as f64),
            ("RICH", self.rich as u8 as f64),
        ];
        let desc = Desc {
            label: "mesh",
            layout,
            module: &self.mesh_module,
            vs,
            fs,
            constants: &constants,
            buffers: if k.skinned { &skinned_buffers } else { &static_buffers },
            cull,
            depth: depth(!blended, if shadow { wgpu::CompareFunction::LessEqual } else { NEARER }, bias),
            samples: if shadow { 1 } else { self.samples },
            targets: if shadow { [None, None] } else { self.scene_targets(blended.then_some(PREMULTIPLIED), true) },
        };
        build(&gpu.device, desc)
    }

    fn build_sky(&self, gpu: &Gpu) -> wgpu::RenderPipeline {
        build(
            &gpu.device,
            Desc {
                label: "sky",
                layout: &self.scene_layout,
                module: &self.sky_module,
                vs: "vs_sky",
                fs: Some("fs_sky"),
                constants: &[("SIMPLE", self.simple as u8 as f64), ("RICH", self.rich as u8 as f64)],
                buffers: &[],
                cull: None,
                depth: depth(false, NEARER, Default::default()),
                samples: self.samples,
                targets: self.scene_targets(None, false),
            },
        )
    }

    fn build_particles(&self, gpu: &Gpu) -> wgpu::RenderPipeline {
        let attributes = vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
        let buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<ParticleU>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attributes,
        })];
        build(
            &gpu.device,
            Desc {
                label: "particles",
                layout: &self.scene_layout,
                module: &self.particle_module,
                vs: "vs_particle",
                fs: Some("fs_particle"),
                constants: &[],
                buffers: &buffers,
                cull: None,
                depth: depth(false, NEARER, Default::default()),
                samples: self.samples,
                targets: self.scene_targets(Some(PREMULTIPLIED), false),
            },
        )
    }

    fn build_post(&self, gpu: &Gpu, pass: PostPass) -> wgpu::RenderPipeline {
        let (fs, format, blend) = match pass {
            PostPass::Bright => ("fs_bright", self.hdr_format, None),
            PostPass::Down => ("fs_down", self.hdr_format, None),
            PostPass::Up => ("fs_up", self.hdr_format, Some(ADDITIVE)),
            PostPass::Shafts => ("fs_shafts", self.hdr_format, None),
            PostPass::Smooth => ("fs_smooth", self.hdr_format, None),
            PostPass::Occlude => ("fs_occlude", self.hdr_format, None),
            PostPass::Soften => ("fs_soften", self.hdr_format, None),
            PostPass::Composite => ("fs_composite", self.target_format, None),
            PostPass::Enlarge => ("fs_enlarge", self.target_format, None),
        };
        let shafts = pass == PostPass::Shafts;
        build(
            &gpu.device,
            Desc {
                label: fs,
                layout: if shafts { &self.shafts_layout } else { &self.post_layout },
                module: if shafts { &self.shafts_module } else { &self.post_module },
                vs: "vs_fullscreen",
                fs: Some(fs),
                constants: &[],
                buffers: &[],
                cull: None,
                depth: None,
                samples: 1,
                targets: [Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL }), None],
            },
        )
    }

    /// Contours over the opaque scene, see `ink.rs`.
    fn build_ink(&self, gpu: &Gpu) -> wgpu::RenderPipeline {
        let many = self.samples > 1;
        let module = match many {
            true => shader!(&gpu.device, "common", "ink", "ink_many"),
            false => shader!(&gpu.device, "common", "ink", "ink_one"),
        };
        // Medium is for the graphics of a processor: half of the samples will do there.
        let looks = if !many { 1 } else if self.shadow_taps < 9 { 2 } else { 4 };
        build(
            &gpu.device,
            Desc {
                label: "ink",
                layout: &self.ink[many as usize].1,
                module: &module,
                vs: "vs_fullscreen",
                fs: Some("fs_ink"),
                constants: &[("LOOKS", looks as f64)],
                buffers: &[],
                cull: None,
                depth: None,
                samples: self.samples,
                targets: [self.hdr_target(Some(PREMULTIPLIED)), None],
            },
        )
    }

    /// Pipeline that paints the cloud panorama, needed only when the sun moves.
    pub fn build_clouds(&self, gpu: &Gpu, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
        build(
            &gpu.device,
            Desc {
                label: "clouds",
                layout: &self.scene_layout,
                module: &self.clouds_module,
                vs: "vs_clouds",
                fs: Some("fs_clouds"),
                constants: &[],
                buffers: &[],
                cull: None,
                depth: None,
                samples: 1,
                targets: [Some(format.into()), None],
            },
        )
    }

    fn build_ui(&self, gpu: &Gpu) -> wgpu::RenderPipeline {
        let attributes = vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4];
        let buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<UiVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
        })];
        build(
            &gpu.device,
            Desc {
                label: "ui",
                layout: &self.ui_layout,
                module: &self.ui_module,
                vs: "vs_ui",
                fs: Some("fs_ui"),
                constants: &[],
                buffers: &buffers,
                cull: None,
                depth: None,
                samples: 1,
                targets: [
                    Some(wgpu::ColorTargetState {
                        format: self.target_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    }),
                    None,
                ],
            },
        )
    }
}

const ADDITIVE: wgpu::BlendState = {
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: add, alpha: add }
};

#[cfg(test)]
mod tests {
    /// Joints that stay in the world while a block is pushed slide over its faces.
    #[test]
    fn patterns_go_where_the_thing_goes() {
        let code = include_str!("shaders/mesh.wgsl");
        let (_, rest) = code.split_once("fn surface(in: VsOut)").expect("surface");
        let (surface, _) = rest.split_once("\nfn ").expect("the next function");
        let still: Vec<&str> = surface.split("if SHADING == ").filter(|s| s.contains("in.world")).filter_map(|s| s.split([' ', ')']).next()).collect();
        // Lava flows through its bed, and a veil turns towards the eye.
        assert_eq!(still, ["MAGMA", "TIMBER"], "these shadings paint their pattern on the world");
        assert_eq!(surface.matches("in.world").count(), 2);
    }
}
