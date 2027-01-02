//! Render targets: shadow maps, HDR scene, bloom chain. Rebuilt when the window or the quality changes.
use super::{Settings, ink::{self, Way}, pipelines::DEPTH_FORMAT, uniforms::CASCADES};
use crate::gpu::Gpu;
use wgpu::{TextureFormat, TextureUsages};

pub struct Targets {
    key: (u32, u32, Settings),
    pub way: Way,
    /// Render size of the scene, before upscaling.
    pub size: (u32, u32),
    /// One for each cascade.
    pub shadows: [wgpu::TextureView; CASCADES],
    /// Multisampled colour, when MSAA is on.
    pub msaa: Option<wgpu::TextureView>,
    pub depth: wgpu::TextureView,
    /// Resolved scene: rgb = linear colour, a = distance to the camera.
    pub hdr: wgpu::TextureView,
    pub opaque: Option<wgpu::TextureView>,
    /// What the contours are made from, see `ink.rs`, with as many samples as the scene. The resolved one is for `Way::Late`.
    pub lines: Option<wgpu::TextureView>,
    pub plain_lines: Option<wgpu::TextureView>,
    pub shafts: wgpu::TextureView,
    pub smooth_shafts: wgpu::TextureView,
    /// Contact shadows: r = light that is left, g = distance to the camera.
    pub occlusion: wgpu::TextureView,
    pub soft_occlusion: wgpu::TextureView,
    pub bloom: Vec<wgpu::TextureView>,
    /// The finished picture before it is enlarged, for simple settings.
    pub finished: Option<wgpu::TextureView>,
}

pub fn texture(gpu: &Gpu, label: &str, size: (u32, u32), samples: u32, format: TextureFormat) -> wgpu::TextureView {
    target(gpu, label, size, samples, format, TextureUsages::empty())
}

fn target(gpu: &Gpu, label: &str, size: (u32, u32), samples: u32, format: TextureFormat, extra: TextureUsages) -> wgpu::TextureView {
    let usage = if samples > 1 && !extra.contains(TextureUsages::TEXTURE_BINDING) {
        TextureUsages::RENDER_ATTACHMENT
    } else {
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING
    };
    let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: usage | extra,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    t.create_view(&Default::default())
}

impl Targets {
    pub fn new(gpu: &Gpu, s: Settings, way: Way, hdr: TextureFormat) -> Self {
        let short_side = gpu.size.0.min(gpu.size.1).max(1) as f32;
        let scale = s.render_scale.min(s.max_height as f32 / short_side);
        let scaled = |v: u32| ((v as f32 * scale) as u32).max(1);
        let size = (scaled(gpu.size.0), scaled(gpu.size.1));
        let part = |k: u32| (size.0.div_ceil(k), size.1.div_ceil(k));
        // One black pixel stands in for an effect that is off.
        let shafts = if s.shafts { part(4) } else { (1, 1) };
        let occlusion = if s.occlusion { part(2) } else { (1, 1) };
        // A picture with one sample has to be copied to be read while something is painted over it.
        let (bends, copied) = (s.water >= super::Quality::High, way == Way::Early && s.samples == 1);
        let read_later = if way == Way::Early { TextureUsages::TEXTURE_BINDING } else { TextureUsages::empty() };
        Self {
            key: (gpu.size.0, gpu.size.1, s),
            way,
            size,
            shadows: std::array::from_fn(|_| texture(gpu, "shadow", (s.shadow_size, s.shadow_size), 1, DEPTH_FORMAT)),
            msaa: (s.samples > 1).then(|| texture(gpu, "msaa", size, s.samples, hdr)),
            depth: target(gpu, "depth", size, s.samples, DEPTH_FORMAT, read_later),
            lines: (way != Way::None).then(|| target(gpu, "lines", size, s.samples, ink::FORMAT, read_later)),
            plain_lines: (way == Way::Late && s.samples > 1).then(|| texture(gpu, "plain lines", size, 1, ink::FORMAT)),
            hdr: target(
                gpu,
                "hdr",
                size,
                1,
                hdr,
                if (bends || copied) && s.samples == 1 { TextureUsages::COPY_SRC } else { TextureUsages::empty() },
            ),
            opaque: (bends || copied).then(|| target(gpu, "refraction", size, 1, hdr, TextureUsages::COPY_DST)),
            shafts: texture(gpu, "shafts", shafts, 1, hdr),
            smooth_shafts: texture(gpu, "smooth shafts", shafts, 1, hdr),
            occlusion: texture(gpu, "occlusion", occlusion, 1, hdr),
            soft_occlusion: texture(gpu, "soft occlusion", occlusion, 1, hdr),
            bloom: (1..=s.bloom_levels).map(|i| texture(gpu, "bloom", part(if s.simple { 2 << i } else { 1 << i }), 1, hdr)).collect(),
            finished: (s.simple && size.1 < gpu.size.1).then(|| texture(gpu, "finished", size, 1, gpu.format)),
        }
    }

    pub fn matches(&self, gpu: &Gpu, s: &Settings) -> bool { self.key == (gpu.size.0, gpu.size.1, *s) }
}

/// Takes half the memory traffic, but has no room for the distance in alpha.
pub fn compact_format(gpu: &Gpu) -> Option<TextureFormat> {
    let format = TextureFormat::Rg11b10Ufloat;
    let features = gpu.adapter.get_texture_format_features(format);
    let usable = gpu.device.features().contains(wgpu::Features::RG11B10UFLOAT_RENDERABLE)
        && features.flags.contains(wgpu::TextureFormatFeatureFlags::BLENDABLE | wgpu::TextureFormatFeatureFlags::FILTERABLE);
    usable.then_some(format)
}

/// Best renderable format for the scene, and whether it supports 4x MSAA. Old phones may lack half floats.
pub fn pick_hdr_format(gpu: &Gpu) -> (TextureFormat, bool) {
    let supports = |f: TextureFormat| {
        let features = gpu.adapter.get_texture_format_features(f);
        let usable = features.allowed_usages.contains(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING)
            && features.flags.contains(wgpu::TextureFormatFeatureFlags::BLENDABLE);
        let msaa = features.flags.sample_count_supported(4)
            && features.flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
            && gpu.adapter.get_texture_format_features(DEPTH_FORMAT).flags.sample_count_supported(4);
        (usable, msaa)
    };
    match supports(TextureFormat::Rgba16Float) {
        (true, msaa) => (TextureFormat::Rgba16Float, msaa),
        _ => (TextureFormat::Rgba8Unorm, supports(TextureFormat::Rgba8Unorm).1),
    }
}
