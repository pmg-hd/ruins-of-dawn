//! wgpu device + SDL3 surface. Also works without a window (screenshots and tests).
use std::path::Path;

pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
    pub size: (u32, u32),
    pub surface: Option<wgpu::Surface<'static>>,
    config: Option<wgpu::SurfaceConfiguration>,
    instance: wgpu::Instance,
}

impl Gpu {
    /// `window = None` creates a device without a surface.
    ///
    /// The window must outlive the `Gpu` (or call `drop_surface` first).
    pub fn new(window: Option<&sdl3::video::Window>, size: (u32, u32)) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = window.map(|w| Self::make_surface(&instance, w)).transpose()?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| format!("no compatible GPU: {e}"))?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ruins"),
            required_limits: limits,
            ..Default::default()
        }))
        .map_err(|e| format!("could not open the GPU: {e}"))?;
        let mut gpu = Self {
            adapter, device, queue, instance, surface,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            size: (size.0.max(1), size.1.max(1)),
            config: None,
        };
        gpu.configure()?;
        Ok(gpu)
    }

    fn make_surface(instance: &wgpu::Instance, w: &sdl3::video::Window) -> Result<wgpu::Surface<'static>, String> {
        unsafe {
            let target = wgpu::SurfaceTargetUnsafe::from_display_and_window(w, w).map_err(|e| e.to_string())?;
            instance.create_surface_unsafe(target).map_err(|e| e.to_string())
        }
    }

    fn configure(&mut self) -> Result<(), String> {
        let Some(surface) = &self.surface else { return Ok(()) };
        let caps = surface.get_capabilities(&self.adapter);
        let mut c = surface
            .get_default_config(&self.adapter, self.size.0, self.size.1)
            .ok_or("the surface is not supported by the GPU")?;
        c.format = caps.formats.iter().copied().find(|f| f.has_srgb_suffix()).unwrap_or(caps.formats[0]);
        c.present_mode = wgpu::PresentMode::AutoVsync;
        self.format = c.format;
        surface.configure(&self.device, &c);
        self.config = Some(c);
        Ok(())
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 { return }
        self.size = (w, h);
        if let (Some(s), Some(c)) = (&self.surface, &mut self.config) {
            c.width = w;
            c.height = h;
            s.configure(&self.device, c);
        }
    }

    /// Android destroys the native window when going to the background.
    pub fn drop_surface(&mut self) { self.surface = None; }

    pub fn recreate_surface(&mut self, w: &sdl3::video::Window) -> Result<(), String> {
        self.surface = None;
        self.surface = Some(Self::make_surface(&self.instance, w)?);
        self.configure()
    }

    /// `None` = skip this frame.
    pub fn acquire(&mut self) -> Option<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as T;
        match self.surface.as_ref()?.get_current_texture() {
            T::Success(t) => Some(t),
            T::Suboptimal(t) => { drop(t); self.resize(self.size.0, self.size.1); None }
            T::Outdated | T::Lost => { self.resize(self.size.0, self.size.1); None }
            _ => None,
        }
    }

    pub fn offscreen(&self) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: self.size.0, height: self.size.1, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    pub fn save_png(&self, tex: &wgpu::Texture, path: &Path) -> Result<(), String> {
        let (w, h) = (tex.width(), tex.height());
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"), size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            tex.size(),
        );
        self.queue.submit([enc.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = buf.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            let s = y * row as usize;
            px.extend_from_slice(&data[s..s + w as usize * 4]);
        }
        image::save_buffer(path, &px, w, h, image::ColorType::Rgba8).map_err(|e| e.to_string())
    }
}
