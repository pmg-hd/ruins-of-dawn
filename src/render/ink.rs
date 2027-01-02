//! Drawn contours of the world, so that the levels belong to the same cartoon as the people in them.
//!
//! People and enemies carry a hull (`Pass::Outline`). The scenery gets its lines from the picture: while it is drawn, a second target
//! collects the direction of every surface and what kind of line it takes (`line_data` in `mesh.wgsl`). Two ways lead on from there:
//!
//! - **Early**, on desktops: `ink.wgsl` looks at depth and directions sample by sample and draws the lines over the opaque scene, before
//!   water, smoke and glass. That takes one more pass over the whole screen, and the depth has to leave the chip.
//! - **Late**, on phones of any preset: the second target also holds a coarse distance, and the last step of the picture (`fs_composite`)
//!   reads five of its pixels. No pass is interrupted, which is what costs time on their tiled GPUs.
use super::{Quality, Screen, Settings, pipelines::Pipelines, targets::Targets};
use crate::{gpu::Gpu, types::Camera};

/// How strongly the contours of the world are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ink {
    Off,
    /// Lighter lines, and only the plain corners inside a shape.
    Soft,
    #[default]
    Full,
}

impl Ink {
    /// What a preset brings along. Small phones have no time to spare for them.
    pub fn of(q: Quality) -> Self { if q > Quality::Low { Self::Full } else { Self::Off } }
}

/// Where the lines come from, see the module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    #[default]
    None,
    Early,
    Late,
}

/// Direction of the surface in rgb and the kind of its line in alpha; for `Way::Late` direction in rg, kind in b and distance in alpha.
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Height of the picture for which the widths in the shaders are given.
const REFERENCE: f32 = 1080.0;

/// The way for this device: reading single samples of the depth is for desktop drivers.
pub fn way(gpu: &Gpu, s: &Settings) -> Way {
    // Two targets of one pass that blend differently, which not every OpenGL ES can do.
    let able = gpu.adapter.get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::INDEPENDENT_BLEND);
    match s.ink {
        Ink::Off => Way::None,
        _ if !able => Way::None,
        _ if s.simple || cfg!(target_os = "android") || gpu.takes_turns() => Way::Late,
        _ => Way::Early,
    }
}

/// `ink` and `lens` of the `Post` uniform. Strength of silhouettes and of inner edges, width in reference pixels, the same for both ways;
/// then what turns reversed depth into distance: `near / (far - near)` and that times `far`, and the slopes of the view at the right and
/// upper border.
pub fn uniform(s: &Settings, way: Way, (width, height): (u32, u32), camera: &Camera) -> [[f32; 4]; 2] {
    let (outer, inner) = match (way, s.ink) {
        (Way::None, _) | (_, Ink::Off) => (0.0, 0.0),
        (_, Ink::Soft) => (0.55, 0.32),
        (_, Ink::Full) => (0.92, 0.80),
    };
    let base = camera.near / (camera.far - camera.near);
    let up = (camera.fov_y * 0.5).tan();
    [[outer, inner, height as f32 / REFERENCE, (way == Way::Late) as u8 as f32], [base, base * camera.far, up * width as f32 / height.max(1) as f32, up]]
}

/// What the early way reads: the finished opaque picture, the second target and the depth.
pub fn group(gpu: &Gpu, pipelines: &Pipelines, post: &wgpu::Buffer, t: &Targets) -> Option<wgpu::BindGroup> {
    let lines = t.lines.as_ref().filter(|_| t.way == Way::Early)?;
    // A picture with one sample is its own target and cannot be read while it is painted.
    let picture = if t.msaa.is_some() { &t.hdr } else { t.opaque.as_ref()? };
    use wgpu::BindingResource as R;
    Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ink"),
        layout: pipelines.ink_layout(t.msaa.is_some()),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: post.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: R::TextureView(picture) },
            wgpu::BindGroupEntry { binding: 2, resource: R::TextureView(lines) },
            wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(&t.depth) },
        ],
    }))
}

impl super::Renderer {
    /// Draws the lines over the opaque scene. `out`: also wanted as a plain texture, for the water to bend.
    pub(super) fn ink_pass(&self, enc: &mut wgpu::CommandEncoder, screen: &Screen, out: Option<&wgpu::TextureView>) {
        let (Some(group), Some(pipeline)) = (&screen.ink_group, self.pipelines.ink()) else { return };
        let view = screen.targets.msaa.as_ref().unwrap_or(&screen.targets.hdr);
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ink"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: out.filter(|_| screen.targets.msaa.is_some()),
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &screen.globals_group, &[]);
        pass.set_bind_group(1, group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render::{Tuning, tiers, view}, types::*};

    #[test]
    fn depth_gives_the_distance_back() {
        let camera = Camera { eye: Vec3::ZERO, target: Vec3::Z, ..Default::default() };
        let [_, lens] = uniform(&tiers::preset(Quality::High), Way::Early, (1920, 1080), &camera);
        for z in [0.2, 3.0, 40.0, 500.0] {
            let depth = view::view_proj(&camera, 0.0, 1.5).project_point3(Vec3::Z * z).z;
            assert!((lens[1] / (depth + lens[0]) / z - 1.0).abs() < 1e-3, "{z}");
        }
    }

    #[test]
    fn presets_and_choices_agree() {
        for q in [Quality::Lowest, Quality::Low, Quality::Medium, Quality::High, Quality::Ultra] {
            let s = |ink| Settings::new(q, Tuning { ink, ..Default::default() }, true, 8192);
            assert_eq!(s(None).ink, Ink::of(q));
            assert_eq!(s(None).ink == Ink::Off, q <= Quality::Low, "phones have to ask for it");
            for ink in [Ink::Off, Ink::Soft, Ink::Full] {
                assert_eq!(s(Some(ink)).ink, ink);
            }
        }
        let at = |ink, height| uniform(&Settings { ink, ..tiers::preset(Quality::High) }, Way::Early, (1920, height), &Camera::default())[0];
        let (soft, full) = (at(Ink::Soft, 1080), at(Ink::Full, 2160));
        assert!(0.0 < soft[1] && soft[1] < soft[0] && soft[0] < full[0] && soft[1] < full[1]);
        assert_eq!((soft[2], full[2]), (1.0, 2.0), "as wide on any screen");
        assert_eq!(at(Ink::Off, 1080)[..2], [0.0, 0.0]);
    }
}
