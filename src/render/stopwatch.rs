//! Time the GPU takes for a frame, where it can tell.
use crate::gpu::Gpu;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering::Relaxed},
};

/// Moments that are noted, in the order of the frame.
pub const START: u32 = 0;
pub const SHADOWS: u32 = 1;
pub const SCENE: u32 = 2;
pub const END: u32 = 3;
const COUNT: usize = 4;
const BYTES: u64 = COUNT as u64 * wgpu::QUERY_SIZE as u64;

pub struct Stopwatch {
    queries: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    readable: wgpu::Buffer,
    /// Nanoseconds of one tick.
    period: f32,
    /// The last measurement is on its way back; the next one waits for it.
    busy: bool,
    ready: Arc<AtomicBool>,
    /// Milliseconds of the shadows, of the scene and of everything after it. Smoothed.
    pub times: Option<[f32; 3]>,
}

impl Stopwatch {
    pub fn new(gpu: &Gpu) -> Option<Self> {
        if !gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let buffer = |label, usage| gpu.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: BYTES, usage, mapped_at_creation: false });
        use wgpu::BufferUsages as U;
        Some(Self {
            queries: gpu.device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("times"), ty: wgpu::QueryType::Timestamp, count: COUNT as u32 }),
            resolved: buffer("times", U::QUERY_RESOLVE | U::COPY_SRC),
            readable: buffer("times read back", U::COPY_DST | U::MAP_READ),
            period: gpu.queue.get_timestamp_period(),
            busy: false,
            ready: Arc::default(),
            times: None,
        })
    }

    /// Reads the last measurement if it has arrived. Returns whether this frame can be measured.
    pub fn start(&mut self) -> bool {
        if self.busy && self.ready.swap(false, Relaxed) {
            self.busy = false;
            if let Ok(bytes) = self.readable.slice(..).get_mapped_range() {
                let t: Vec<u64> = bytes.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().expect("8 bytes"))).collect();
                let new = [0, 1, 2].map(|i| t[i + 1].saturating_sub(t[i]) as f32 * self.period / 1e6);
                let old = self.times.unwrap_or(new);
                self.times = Some([0, 1, 2].map(|i| old[i] + (new[i] - old[i]) * 0.1));
            }
            self.readable.unmap();
        }
        !self.busy
    }

    /// The next times have nothing to do with the last ones.
    pub fn forget(&mut self) { self.times = None }

    /// Notes the moments when a pass begins and ends.
    pub fn stamps(&self, begin: Option<u32>, end: Option<u32>) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites { query_set: &self.queries, beginning_of_pass_write_index: begin, end_of_pass_write_index: end }
    }

    /// Ends a measured frame.
    pub fn resolve(&self, enc: &mut wgpu::CommandEncoder) {
        enc.resolve_query_set(&self.queries, 0..COUNT as u32, &self.resolved, 0);
        enc.copy_buffer_to_buffer(&self.resolved, 0, &self.readable, 0, BYTES);
    }

    /// After the frame was submitted.
    pub fn fetch(&mut self) {
        self.busy = true;
        let ready = self.ready.clone();
        // On failure nothing is measured any more, which harms nobody.
        self.readable.slice(..).map_async(wgpu::MapMode::Read, move |r| ready.store(r.is_ok(), Relaxed));
    }
}
