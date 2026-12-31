//! wgpu device + SDL3 surface. Also works without a window (screenshots and tests).
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

pub struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
    pub size: (u32, u32),
    /// Height of the tallest monitor the window may move to: text is made for that once.
    pub tallest: u32,
    pub surface: Option<wgpu::Surface<'static>>,
    config: Option<wgpu::SurfaceConfiguration>,
    instance: wgpu::Instance,
    vsync: bool,
    exhausted: Arc<AtomicBool>,
    lost: Arc<AtomicBool>,
    /// The surface does not quite fit the window any more.
    stale: bool,
    /// Frames in a row that the device refused.
    refused: u32,
}

/// Less than about 5 GB. Phones like that have a small GPU as well.
pub fn small_memory() -> bool { sdl3::cpuinfo::system_ram() < 5000 }

/// Waiting for the monitor never tears. Without waiting, a mode that replaces the waiting frame still serves where tearing is not offered.
fn present_mode(offered: &[wgpu::PresentMode], vsync: bool) -> wgpu::PresentMode {
    use wgpu::PresentMode::*;
    let wanted: &[_] = if vsync { &[Fifo] } else { &[Immediate, Mailbox] };
    // Every surface has this one.
    wanted.iter().copied().find(|m| offered.contains(m)).unwrap_or(Fifo)
}

impl Gpu {
    /// `window = None` creates a device without a surface.
    ///
    /// The window must outlive the `Gpu` (or call `drop_surface` first).
    pub fn new(window: Option<&sdl3::video::Window>, size: (u32, u32)) -> Result<Self, String> {
        let any = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
        // Asking every driver interface there is takes seconds on some PCs. Vulkan alone will do, unless it only offers the processor.
        // Not on Android: a window that has been given to one of them is not free at once for the next.
        let quick = wgpu::InstanceDescriptor { backends: any.backends & wgpu::Backends::VULKAN, ..wgpu::InstanceDescriptor::new_without_display_handle_from_env() };
        let real = |a: &wgpu::Adapter| a.get_info().device_type != wgpu::DeviceType::Cpu;
        let shortcut = if cfg!(target_os = "android") { None } else { Self::find(quick, window).ok().filter(|f| real(&f.2)) };
        let (instance, surface, adapter) = shortcut.map_or_else(|| Self::find(any, window), Ok)?;
        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ruins"),
            required_limits: limits,
            // To tell the player where the time goes, and a smaller format for the picture.
            required_features: adapter.features() & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::RG11B10UFLOAT_RENDERABLE),
            ..Default::default()
        }))
        .map_err(|e| format!("{}\n{e}", crate::i18n::t("ui.error.gpu_open")))?;
        let exhausted = Arc::new(AtomicBool::new(false));
        let lost = Arc::new(AtomicBool::new(false));
        if window.is_some() {
            // By default wgpu panics, which would close the game over a single bad frame.
            let flag = exhausted.clone();
            device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
                if matches!(e, wgpu::Error::OutOfMemory { .. }) { flag.store(true, Relaxed) }
                sdl3::log::log(&format!("GPU: {e}"))
            }));
            let flag = lost.clone();
            device.set_device_lost_callback(move |why, msg| {
                // Also called at the end of every device, when nobody asks any more.
                if !flag.swap(true, Relaxed) && why != wgpu::DeviceLostReason::Destroyed { sdl3::log::log(&format!("GPU lost: {msg}")) }
            });
        }
        let mut gpu = Self {
            adapter, device, queue, instance, surface,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            size: (size.0.max(1), size.1.max(1)),
            tallest: 0,
            config: None,
            vsync: true,
            exhausted,
            lost,
            stale: false,
            refused: 0,
        };
        gpu.configure()?;
        Ok(gpu)
    }

    fn find(d: wgpu::InstanceDescriptor, window: Option<&sdl3::video::Window>) -> Result<(wgpu::Instance, Option<wgpu::Surface<'static>>, wgpu::Adapter), String> {
        let instance = wgpu::Instance::new(d);
        let surface = window.map(|w| Self::make_surface(&instance, w)).transpose()?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| format!("{}\n{e}", crate::i18n::t("ui.error.gpu_missing")))?;
        Ok((instance, surface, adapter))
    }

    /// OpenGL has one context, and a thread that waits long for it gives up: there everything happens in turn.
    pub fn takes_turns(&self) -> bool { self.adapter.get_info().backend == wgpu::Backend::Gl }

    /// The same device without the window, for another thread.
    pub fn sibling(&self) -> Self {
        Self {
            adapter: self.adapter.clone(), device: self.device.clone(), queue: self.queue.clone(), instance: self.instance.clone(),
            surface: None, config: None, format: self.format, size: self.size, tallest: self.tallest, vsync: self.vsync,
            exhausted: self.exhausted.clone(), lost: self.lost.clone(), stale: false, refused: 0,
        }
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
            .ok_or_else(|| crate::i18n::t("ui.error.gpu_surface"))?;
        c.format = caps.formats.iter().copied().find(|f| f.has_srgb_suffix()).unwrap_or(c.format);
        c.present_mode = present_mode(&caps.present_modes, self.vsync);
        self.format = c.format;
        self.config = Some(c);
        self.apply_config()
    }

    fn apply_config(&self) -> Result<(), String> {
        let (Some(surface), Some(c)) = (&self.surface, &self.config) else { return Ok(()) };
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&self.device, c);
        pollster::block_on(scope.pop()).map_or(Ok(()), |e| Err(e.to_string()))
    }

    pub fn set_vsync(&mut self, on: bool) {
        if self.vsync == on { return }
        self.vsync = on;
        if self.configure().is_err() { self.surface = None }
        if let Some(c) = &self.config { sdl3::log::log(&format!("vertical sync {on}: {:?}", c.present_mode)) }
    }

    /// Memory ran out since the last call.
    pub fn exhausted(&self) -> bool { self.exhausted.swap(false, Relaxed) }

    /// The driver gave up on this device, as after a crash of its own. Only a new `Gpu` helps.
    pub fn lost(&self) -> bool { self.lost.load(Relaxed) || self.refused > 5 }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 { return }
        self.size = (w, h);
        if let Some(c) = &mut self.config { (c.width, c.height) = (w, h) }
        self.renew()
    }

    /// Configures the surface again. One that cannot be configured is gone: `restore_surface` makes another.
    fn renew(&mut self) {
        if let Err(e) = self.apply_config() {
            sdl3::log::log(&format!("the surface is gone: {e}"));
            self.surface = None;
        }
    }

    /// Android destroys the native window when going to the background.
    pub fn drop_surface(&mut self) { self.surface = None; }

    /// Makes a new surface if the last one is gone. Fails while Android has no window for the game: try again later.
    pub fn restore_surface(&mut self, w: &sdl3::video::Window) -> Result<(), String> {
        if self.surface.is_some() { return Ok(()) }
        self.surface = Some(Self::make_surface(&self.instance, w)?);
        self.configure().inspect_err(|_| self.surface = None)
    }

    /// `None` = skip this frame.
    pub fn acquire(&mut self) -> Option<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as T;
        let next = self.surface.as_ref()?.get_current_texture();
        self.refused = if matches!(next, T::Validation) { self.refused + 1 } else { 0 };
        match next {
            T::Success(t) => Some(t),
            // Still good for this frame. Giving it back unused is what drivers are least prepared for.
            T::Suboptimal(t) => { self.stale = true; Some(t) }
            T::Outdated => { self.renew(); None }
            T::Lost => { self.surface = None; None }
            _ => None,
        }
    }

    pub fn present(&mut self, t: wgpu::SurfaceTexture) {
        self.queue.present(t);
        if std::mem::take(&mut self.stale) { self.renew() }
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
        let px = self.pixels(tex)?;
        image::save_buffer(path, &px, tex.width(), tex.height(), image::ColorType::Rgba8).map_err(|e| e.to_string())
    }

    /// Tightly packed RGBA rows from an offscreen target, without the GPU's row padding.
    pub(crate) fn pixels(&self, tex: &wgpu::Texture) -> Result<Vec<u8>, String> {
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
        Ok(px)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::PresentMode::*;

    #[test]
    fn missing_present_modes_fall_back() {
        let all = [Fifo, FifoRelaxed, Immediate, Mailbox];
        assert_eq!(present_mode(&all, true), Fifo);
        assert_eq!(present_mode(&all, false), Immediate);
        assert_eq!(present_mode(&[Fifo, Mailbox], false), Mailbox);
        assert_eq!(present_mode(&[Fifo], false), Fifo);
    }
}
