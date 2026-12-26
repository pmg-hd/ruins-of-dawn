//! What the window shows while the game loads on another thread. Loading must not keep the window waiting: the system would take the game for
//! dead and offer to close it.
use crate::gpu::Gpu;
use std::{sync::atomic::{AtomicU32, Ordering::Relaxed}, time::Instant};

/// How far loading has come, in thousandths.
static DONE: AtomicU32 = AtomicU32::new(0);

/// Tells how much of the way lies behind: a rough guess, 0 to 1.
pub fn reached(part: f32) { DONE.store((part * 1000.0) as u32, Relaxed) }

pub struct Splash {
    pipeline: wgpu::RenderPipeline,
    look: wgpu::Buffer,
    group: wgpu::BindGroup,
    start: Instant,
    last: f32,
    shown: f32,
}

impl Splash {
    pub fn new(gpu: &Gpu) -> Self {
        let d = &gpu.device;
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("loading"),
            source: wgpu::ShaderSource::Wgsl(include_str!("render/shaders/loading.wgsl").into()),
        });
        let pipeline = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("loading"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_loading"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_loading"),
                compilation_options: Default::default(),
                targets: &[Some(gpu.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let look = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("loading"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("loading"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: look.as_entire_binding() }],
        });
        reached(0.0);
        Self { pipeline, look, group, start: Instant::now(), last: 0.0, shown: 0.0 }
    }

    pub fn draw(&mut self, gpu: &Gpu, view: &wgpu::TextureView) {
        let time = self.start.elapsed().as_secs_f32();
        let dt = time - std::mem::replace(&mut self.last, time);
        // The stages come in leaps, the ring closes smoothly.
        self.shown += (DONE.load(Relaxed) as f32 / 1000.0 - self.shown) * (1.0 - (-dt * 4.0).exp());
        let look = [gpu.size.0 as f32, gpu.size.1 as f32, time, self.shown];
        gpu.queue.write_buffer(&self.look, 0, bytemuck::cast_slice(&look));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `LOADING_OUT=file.png` keeps the picture.
    #[test]
    fn the_ring_closes() {
        let Ok(gpu) = Gpu::new(None, (320, 180)) else { return eprintln!("no GPU: skipped") };
        let mut s = Splash::new(&gpu);
        s.shown = 0.6;
        let tex = gpu.offscreen();
        s.draw(&gpu, &tex.create_view(&Default::default()));
        let path = std::env::var_os("LOADING_OUT").map_or(std::env::temp_dir().join("ruins_loading.png"), Into::into);
        gpu.save_png(&tex, &path).expect("a picture");
        let img = image::open(&path).expect("a picture").to_rgb8();
        let red = |x: u32, y: u32| (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| (x, y))).map(|(x, y)| img.get_pixel(x, y)[0]).max().unwrap_or(0);
        assert!(red(160, 90) > 200, "the star");
        assert!(red(178, 90) > 150 && red(142, 90) < red(178, 90), "the ring: right {} left {}", red(178, 90), red(142, 90));
        assert!(red(20, 20) < 40, "the night");
    }
}
