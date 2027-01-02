//! Anime renderer: sun shadows, cel shading, outlines, painted sky, water, grass, particles, bloom and UI.
//!
//! The sky panorama is painted on the first frame and whenever the sun moves. One frame is: shadow maps -> scene (opaque, outlines, sky, contours of the world, back-to-front transparents) -> light shafts -> bloom ->
//! composite -> UI. Colours in every public type are sRGB, see `uniforms`.
//!
//! Conventions for content authors:
//! - `Shading::Water`: vertex colour alpha adds foam (0 = open water, 255 = shore); depth foam is automatic near the player.
//! - `Shading::Foliage`: vertex colour alpha is the wind weight. Meshes smaller than ~1.6 m fade out with distance.
//! - `Material::shade` multiplies the base colour in shadow; the environment ambient tints it further.
#[cfg(test)]
mod demo;
mod balance;
mod detail;
mod ink;
pub mod light;
mod mirror;
mod movers;
mod noise;
mod pipelines;
mod scene;
mod stopwatch;
mod store;
mod targets;
mod tiers;
mod uniforms;
mod view;

pub use ink::Ink;
use std::time::Instant;
use crate::{gpu::Gpu, types::*};
use bytemuck::Pod;
use pipelines::{Layouts, Pass, Pipelines, PostPass};
use scene::{FaceView, Scene, Transparent};
use store::Store;
use targets::Targets;
use uniforms::*;
pub(crate) use uniforms::MAX_JOINTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    /// For phones with a single GPU core.
    Lowest,
    Low,
    Medium,
    High,
    /// For desktop cards with power to spare.
    Ultra,
}

/// What the player chose on top of the preset. `None` leaves it to the preset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tuning {
    /// Size of the rendered picture relative to the window. Lifts the preset's limit for dense screens too.
    pub scale: Option<f32>,
    pub shadows: Option<Quality>,
    /// Multisampling. Without it edges are smoothed afterwards, which is cheaper.
    pub antialiasing: Option<bool>,
    pub grass: Option<Quality>,
    pub water: Option<Quality>,
    /// Light shafts.
    pub shafts: Option<bool>,
    /// Drawn contours of the world.
    pub ink: Option<Ink>,
    /// How round columns, arches and pots are. The world makes its meshes for it, see `world::level::round`.
    pub geometry: Option<Quality>,
}

/// Detail of the meshes that a test was asked for with `GEOMETRY=low|medium|high|ultra`.
#[cfg(test)]
pub(crate) fn geometry_wanted() -> Option<Quality> {
    match std::env::var("GEOMETRY").as_deref() {
        Ok("low") => Some(Quality::Low),
        Ok("medium") => Some(Quality::Medium),
        Ok("high") => Some(Quality::High),
        Ok("ultra") => Some(Quality::Ultra),
        _ => None,
    }
}

/// What each quality level changes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    water: Quality,
    shadow_size: u32,
    shadow_taps: u32,
    render_scale: f32,
    /// Limit for the render height, so that very dense phone screens stay affordable.
    max_height: u32,
    samples: u32,
    bloom_levels: u32,
    shafts: bool,
    occlusion: bool,
    ink: Ink,
    /// Cheaper shaders, see `SIMPLE` in common.wgsl, and the last steps before the picture is enlarged to the screen.
    simple: bool,
    /// Detail that only desktop cards are asked for, see `RICH` in common.wgsl.
    rich: bool,
    /// Drops or flakes in the air at the height of a downpour.
    drops: usize,
    /// Things that darken the ground next to them.
    movers: usize,
    /// Loose things that may be on the move at once, see `world::loose`.
    loose: usize,
    /// Grass disappears beyond this many metres.
    grass_range: f32,
    /// How far the lawns keep all their blades, 1 = as made.
    lush: f32,
    /// Lamps that shine at the same time.
    lamps: usize,
    /// The far shadows are drawn again after this many frames; earlier when the player gets away from where they were made for.
    far_every: u32,
    /// By how many shadow texels the coarser versions of the meshes may be off, and the radius in texels of the smallest thing with a shadow.
    shadow_slack: f32,
    least_caster: f32,
    /// By how many pixels the coarser versions of the meshes may be off.
    slack: f32,
    /// Objects with a smaller radius / distance ratio are skipped.
    min_size: f32,
}

impl Settings {
    fn new(q: Quality, t: Tuning, msaa: bool, max_texture: u32) -> Self {
        let mut s = Self::preset(q);
        s.water = t.water.unwrap_or(q);
        if let Some(scale) = t.scale {
            (s.render_scale, s.max_height) = (scale.clamp(0.25, 2.0), max_texture);
        }
        if let Some(q) = t.shadows {
            let other = Self::preset(q);
            (s.shadow_size, s.shadow_taps) = (other.shadow_size, other.shadow_taps);
        }
        if let Some(q) = t.grass {
            s.grass_range = Self::preset(q).grass_range;
        }
        s.shafts = t.shafts.unwrap_or(s.shafts);
        s.ink = t.ink.unwrap_or(s.ink);
        s.samples = t.antialiasing.map_or(s.samples, |on| if on { 4 } else { 1 });
        s.shadow_size = s.shadow_size.min(max_texture);
        if !msaa {
            s.samples = 1;
        }
        s
    }

    fn preset(q: Quality) -> Self { tiers::preset(q) }
}

/// Panorama of the sky; edges stay sharp because it stores a distance-like field.
const CLOUDS_SIZE: (u32, u32) = (2048, 384);
const CLOUDS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Buffer that is rewritten every frame and grows on demand.
struct Stream {
    label: &'static str,
    usage: wgpu::BufferUsages,
    buffer: wgpu::Buffer,
}

impl Stream {
    fn new(gpu: &Gpu, label: &'static str, usage: wgpu::BufferUsages, size: usize) -> Self {
        Self { label, usage, buffer: Self::allocate(gpu, label, usage, size) }
    }

    fn allocate(gpu: &Gpu, label: &str, usage: wgpu::BufferUsages, size: usize) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: size.next_multiple_of(256) as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Returns true when the buffer was replaced, so bind groups that use it must be rebuilt.
    fn write<T: Pod>(&mut self, gpu: &Gpu, data: &[T]) -> bool {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let grows = bytes.len() as u64 > self.buffer.size();
        if grows {
            self.buffer = Self::allocate(gpu, self.label, self.usage, bytes.len() * 3 / 2);
        }
        if !bytes.is_empty() {
            gpu.queue.write_buffer(&self.buffer, 0, bytes);
        }
        grows
    }
}

/// Buffers and bind groups rewritten every frame.
struct PerFrame {
    globals: Stream,
    /// For the sky: the light outdoors.
    backdrop_globals: Stream,
    cascade_globals: [Stream; CASCADES],
    cascade_groups: [wgpu::BindGroup; CASCADES],
    instances: Stream,
    particles: Stream,
    skins: Stream,
    skin_group: wgpu::BindGroup,
    skin_stride: usize,
    ui_vertices: Stream,
    ui_uniform: Stream,
    ui_group: wgpu::BindGroup,
    post: Stream,
}

impl PerFrame {
    fn new(gpu: &Gpu, layouts: &Layouts) -> Self {
        use wgpu::BufferUsages as U;
        let uniform = |label, size| Stream::new(gpu, label, U::UNIFORM, size);
        let cascade_globals = [0, 1].map(|_| uniform("cascade", size_of::<Globals>()));
        let align = gpu.device.limits().min_uniform_buffer_offset_alignment as usize;
        let skins = uniform("skins", size_of::<SkinU>());
        let ui_uniform = uniform("ui", size_of::<UiU>());
        Self {
            globals: uniform("globals", size_of::<Globals>()),
            backdrop_globals: uniform("backdrop", size_of::<Globals>()),
            cascade_groups: [0, 1].map(|i| buffer_group(gpu, &layouts.globals_depth, &cascade_globals[i].buffer, None)),
            cascade_globals,
            instances: Stream::new(gpu, "instances", U::VERTEX, 512 * size_of::<Instance>()),
            particles: Stream::new(gpu, "particles", U::VERTEX, 512 * size_of::<ParticleU>()),
            skin_group: buffer_group(gpu, &layouts.skin, &skins.buffer, Some(size_of::<SkinU>())),
            skins,
            skin_stride: size_of::<SkinU>().next_multiple_of(align),
            ui_vertices: Stream::new(gpu, "ui", U::VERTEX, 16384 * size_of::<UiVertex>()),
            ui_group: buffer_group(gpu, &layouts.ui, &ui_uniform.buffer, None),
            ui_uniform,
            post: uniform("post", size_of::<PostU>()),
        }
    }

    fn write_skins(&mut self, gpu: &Gpu, layouts: &Layouts, skins: &[SkinU]) {
        let mut bytes = vec![0u8; self.skin_stride * skins.len()];
        for (chunk, s) in bytes.chunks_mut(self.skin_stride).zip(skins) {
            chunk[..size_of::<SkinU>()].copy_from_slice(bytemuck::bytes_of(s));
        }
        if self.skins.write(gpu, &bytes) {
            self.skin_group = buffer_group(gpu, &layouts.skin, &self.skins.buffer, Some(size_of::<SkinU>()));
        }
    }
}

fn buffer_group(gpu: &Gpu, layout: &wgpu::BindGroupLayout, buffer: &wgpu::Buffer, window: Option<usize>) -> wgpu::BindGroup {
    let size = window.and_then(|w| wgpu::BufferSize::new(w as u64));
    let resource = wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset: 0, size });
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("uniforms"),
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource }],
    })
}

/// Target-dependent resources and the bind groups that read them.
struct Screen {
    mirror: Option<mirror::Target>,
    targets: Targets,
    globals_group: wgpu::BindGroup,
    water_group: Option<wgpu::BindGroup>,
    /// What the contours are drawn from on desktops.
    ink_group: Option<wgpu::BindGroup>,
    backdrop_group: wgpu::BindGroup,
    /// Reads the scene and writes the first bloom level.
    scene_group: wgpu::BindGroup,
    /// `bloom_groups[i]` reads bloom level `i`.
    bloom_groups: Vec<wgpu::BindGroup>,
    shafts_group: wgpu::BindGroup,
    occlusion_group: wgpu::BindGroup,
    composite_group: wgpu::BindGroup,
    finished_group: Option<wgpu::BindGroup>,
}

/// The far shadow map holds what hardly moves: it serves for several frames.
struct FarShadows {
    cascade: view::Cascade,
    sun: Vec3,
    /// Frames it was used for.
    age: u32,
}
impl FarShadows {
    fn serves(&self, wanted: &view::Cascade, sun: Vec3, most: u32) -> bool {
        self.age < most && self.sun.dot(sun) > 0.99999 && self.cascade.center.distance(wanted.center) < 0.2 * wanted.radius
    }
}

pub struct Renderer {
    /// May change at any time; takes effect on the next frame.
    pub quality: Quality,
    /// Like `quality`.
    pub tuning: Tuning,
    /// Contact shadows from the depth of the picture, on top of the light worked out for the scenery. `None` leaves it to the preset.
    pub occlusion: Option<bool>,
    /// Measures the time of the GPU, see `gpu_times`.
    pub measure: bool,
    stopwatch: Option<stopwatch::Stopwatch>,
    /// Low qualities change the resolution to keep the game fluid.
    pub adaptive: bool,
    balance: balance::Balance,
    last_frame: Option<Instant>,
    /// Formats of the scene: with the distance in alpha, and a smaller one if there is any.
    hdr: wgpu::TextureFormat,
    compact: Option<wgpu::TextureFormat>,
    layouts: Layouts,
    pipelines: Pipelines,
    store: Store,
    per_frame: PerFrame,
    screen: Option<Screen>,
    noise: TexId,
    rooms: light::Rooms,
    clouds: wgpu::TextureView,
    /// Sun direction the clouds were painted for.
    clouds_sun: Option<Vec3>,
    linear: wgpu::Sampler,
    repeat: wgpu::Sampler,
    nearest: wgpu::Sampler,
    compare: wgpu::Sampler,
    msaa: bool,
    far_shadows: Option<FarShadows>,
    /// How many static and skinned meshes already have their pipelines.
    warmed: (usize, usize),
    #[cfg(test)]
    pub load: [[u32; 2]; 5],
}

impl Renderer {
    pub fn new(gpu: &Gpu, quality: Quality) -> Self {
        let layouts = Layouts::new(gpu);
        let (hdr, msaa) = targets::pick_hdr_format(gpu);
        let filter = |mode, compare| {
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                compare,
                ..Default::default()
            })
        };
        let mut store = Store::new(gpu, &layouts);
        Self {
            quality,
            tuning: Tuning::default(),
            occlusion: None,
            measure: false,
            stopwatch: stopwatch::Stopwatch::new(gpu),
            adaptive: false,
            balance: Default::default(),
            last_frame: None,
            hdr,
            compact: targets::compact_format(gpu),
            pipelines: Pipelines::new(gpu, &layouts, hdr),
            per_frame: PerFrame::new(gpu, &layouts),
            noise: store.add_texture(gpu, &layouts, &noise::texture()),
            rooms: light::Rooms::none(gpu),
            clouds: targets::texture(gpu, "clouds", CLOUDS_SIZE, 1, CLOUDS_FORMAT),
            clouds_sun: None,
            store,
            screen: None,
            linear: filter(wgpu::AddressMode::ClampToEdge, None),
            repeat: filter(wgpu::AddressMode::Repeat, None),
            nearest: gpu.device.create_sampler(&Default::default()),
            compare: filter(wgpu::AddressMode::ClampToEdge, Some(wgpu::CompareFunction::LessEqual)),
            msaa,
            far_shadows: None,
            warmed: (0, 0),
            #[cfg(test)]
            load: Default::default(),
            layouts,
        }
    }

    pub fn add_texture(&mut self, gpu: &Gpu, t: &TextureData) -> TexId { self.store.add_texture(gpu, &self.layouts, t) }
    /// Textures must be added before the materials that use them.
    pub fn add_material(&mut self, gpu: &Gpu, m: &Material) -> MatId { self.store.add_material(gpu, &self.layouts, m) }
    /// Materials must be added before the meshes that use them.
    pub fn add_mesh(&mut self, gpu: &Gpu, m: &MeshData) -> MeshId { self.store.add_mesh(gpu, m) }
    pub fn add_skinned(&mut self, gpu: &Gpu, m: &SkinnedMeshData) -> SkinId { self.store.add_skinned(gpu, m) }
    /// The detail that meshes of the scenery should have.
    pub fn geometry(&self) -> Quality { self.tuning.geometry.unwrap_or(self.quality) }
    /// How many loose things may move at once.
    pub fn loose(&self) -> usize { Settings::preset(self.quality).loose }
    /// Another version of the same thing: it keeps its handle and how it was marked.
    pub fn replace_mesh(&mut self, gpu: &Gpu, id: MeshId, m: &MeshData) {
        self.add_mesh(gpu, m);
        let (Some(mut new), Some(slot)) = (self.store.meshes.pop(), self.store.meshes.get_mut(id.0 as usize)) else { return };
        (new.sparse, new.coarse, new.furniture) = (slot.sparse, slot.coarse, slot.furniture);
        *slot = new;
        // The far shadows were drawn with the old one.
        self.far_shadows = None;
    }
    /// How many meshes there are, and the triangles of all of them from nearby.
    #[cfg(test)]
    pub(crate) fn mesh_resources(&self) -> (usize, u32) {
        let triangles = |m: &store::Mesh| m.levels[0].parts.iter().map(|p| p.count / 3).sum::<u32>();
        (self.store.meshes.len(), self.store.meshes.iter().map(triangles).sum())
    }
    #[cfg(test)]
    pub(crate) fn skin_resources(&self) -> (usize,usize,usize) {
        (self.store.skinned.len(),self.store.textures.len(),self.store.materials.len())
    }

    /// Whether every part of a skinned mesh has the pipeline it is drawn with. A part without one is skipped.
    #[cfg(test)]
    pub(crate) fn can_draw(&self, id: SkinId) -> bool {
        self.store.skinned[id.0 as usize].parts().iter().all(|p| {
            let m = &self.store.materials[p.mat.0 as usize];
            [Pass::Opaque, Pass::Blend].into_iter().filter_map(|pass| scene::key(m, pass, true, false, false)).all(|k| self.pipelines.mesh(&k).is_some())
        })
    }

    /// Refresh an exclusive material slot and its map together. A bind
    /// group owns the old view until it too has been replaced.
    pub(crate) fn rebind(&mut self, gpu:&Gpu, mat:MatId, m:&Material, maps:&[(TexId,TextureData)]) {
        for (id,map) in maps {
            self.add_texture(gpu, map);
            self.store.textures[id.0 as usize] = self.store.textures.pop().unwrap();
        }
        self.add_material(gpu, m);
        self.store.materials[mat.0 as usize] = self.store.materials.pop().unwrap();
    }

    /// Preserve instance handles without retaining a GPU copy for every fit.
    pub(crate) fn replace_skin(&mut self,gpu:&Gpu,id:SkinId,m:&SkinnedMeshData) {
        self.add_skinned(gpu,m);
        self.store.skinned[id.0 as usize] = self.store.skinned.pop().unwrap();
        // Its materials may need pipelines that nothing else uses.
        self.warmed.1 = self.warmed.1.min(id.0 as usize);
    }

    /// Only a few things can have a contact shadow: these leave theirs to whoever fights and to what can be pushed.
    pub fn mark_furniture(&mut self, meshes: impl IntoIterator<Item = MeshId>) {
        meshes.into_iter().for_each(|m| self.store.meshes[m.0 as usize].furniture = true);
    }
    /// Lower qualities draw `sparse` in place of a tuft of grass that is farther than `from` metres times their `lush`. By then the blades
    /// it lacks have sunk into the ground, see `blade` in `mesh.wgsl`.
    pub fn set_sparse(&mut self, tuft: MeshId, sparse: MeshId, from: f32) { self.store.meshes[tuft.0 as usize].sparse = Some((sparse.0 as usize, from)); }
    /// Draws `coarse` in place of the far version of a tuft in the lowest qualities, see `set_sparse`.
    pub fn set_coarse(&mut self, tuft: MeshId, coarse: MeshId, from: f32) { self.store.meshes[tuft.0 as usize].coarse = Some((coarse.0 as usize, from)); }
    /// Ambient light of the scenery; until then it is the same everywhere.
    pub fn set_rooms(&mut self, rooms: light::Rooms) {
        self.rooms = rooms;
        // The bind groups hold the old textures.
        self.screen = None;
    }

    #[cfg(test)]
    pub fn resolution(&self) -> Option<(u32, u32)> { self.screen.as_ref().map(|s| s.targets.size) }
    /// Milliseconds the GPU spends on shadows, on the scene and on the rest, if it can tell.
    pub fn gpu_times(&self) -> Option<[f32; 3]> { self.stopwatch.as_ref().filter(|_| self.measure)?.times }

    /// `target` has `gpu.size` and `gpu.format`; both may change between frames.
    pub fn render(&mut self, gpu: &Gpu, target: &wgpu::TextureView, f: &Frame) {
        let mut settings = Settings::new(self.quality, self.tuning, self.msaa, gpu.device.limits().max_texture_dimension_2d);
        settings.occlusion = self.occlusion.unwrap_or(settings.occlusion);
        if self.adaptive && settings.simple && self.tuning.scale.is_none() {
            let dt = self.last_frame.replace(Instant::now()).map_or(0.0, |t| t.elapsed().as_secs_f32());
            if self.balance.update(dt, self.stopwatch.as_ref().and_then(|s| s.times).map(|t| t.iter().sum()))
                && let Some(s) = &mut self.stopwatch
            {
                s.forget();
            }
            let k = self.balance.scale();
            (settings.render_scale, settings.max_height) = (settings.render_scale * k, (settings.max_height as f32 * k) as u32);
        }
        // The distance is needed for some effects.
        if self.hdr != wgpu::TextureFormat::Rgba16Float && settings.water >= Quality::High {
            settings.water = Quality::Medium;
        }
        let plain = settings.water < Quality::High && settings.simple && settings.samples == 1 && !settings.shafts && !settings.occlusion;
        let hdr = self.compact.filter(|_| plain).unwrap_or(self.hdr);
        let way = ink::way(gpu, &settings);
        if self.pipelines.configure(&settings, hdr, way, gpu.format) {
            self.warmed = (0, 0);
        }
        self.pipelines.ensure_fixed(gpu);
        self.resize(gpu, settings, way);
        let Some(size) = self.screen.as_ref().map(|s| s.targets.size) else { return };

        let mut cascades = view::cascades(f, settings.shadow_size);
        let sun = view::to_sun(&f.env);
        let far_shadows = self.far_shadows.take().filter(|s| s.serves(&cascades[1], sun, settings.far_every));
        let fresh = far_shadows.is_none();
        let mut kept = far_shadows.unwrap_or(FarShadows { cascade: cascades[1], sun, age: 0 });
        kept.age += 1;
        cascades[1] = kept.cascade;
        self.far_shadows = Some(kept);
        let mut globals = view::globals(f, size, &cascades, &settings);
        globals.surround(&self.rooms.boxes, &movers::boxes(f, &self.store, settings.movers));
        let pixel = 2.0 * (f.camera.fov_y * 0.5).tan() / size.1 as f32;
        let mut scene = Scene::build(f, &self.store, &Mat4::from_cols_array_2d(&globals.view_proj), &cascades, fresh, &settings, pixel, None);
        self.prepare_pipelines(gpu, &scene);
        let reflected = f.mirror.and_then(|m| self.reflection(gpu, f, m, &globals, &cascades, &settings, &mut scene));
        #[cfg(test)]
        {
            self.load = self.count(&scene);
        }
        let outside = view::outside(&f.env, f.camera.eye);
        let lines = ink::uniform(&settings, way, size, &f.camera);
        self.upload(gpu, f, &scene, &globals, &outside, settings.samples == 1, lines);

        let timed = (self.measure || self.adaptive && settings.simple) && self.stopwatch.as_mut().is_some_and(|s| s.start());
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.paint_clouds(gpu, &mut enc, &outside);
        self.shadow_passes(&mut enc, &scene, fresh, timed);
        if let Some(image) = &reflected { self.mirror_pass(&mut enc, image); }
        self.scene_pass(&mut enc, &scene, timed, reflected.is_some());
        self.post_passes(&mut enc, &settings);
        self.final_pass(&mut enc, target, &f.ui, timed);
        let stopwatch = self.stopwatch.as_mut().filter(|_| timed);
        if let Some(s) = &stopwatch {
            s.resolve(&mut enc);
        }
        gpu.queue.submit([enc.finish()]);
        if let Some(s) = stopwatch {
            s.fetch();
        }
    }

    /// Draw calls and triangles of the last frame: shadows near and far, scene, outlines, transparent things.
    #[cfg(test)]
    fn count(&self, scene: &Scene) -> [[u32; 2]; 5] {
        let part = |p: &Part, kind, skinned, copies: u32| {
            let drawn = scene::key(&self.store.materials[p.mat.0 as usize], kind, skinned, false, true).is_some();
            if drawn { [1, p.count / 3 * copies] } else { [0, 0] }
        };
        let batches = |list: &[scene::Batch], kind| {
            let each = list.iter().flat_map(|b| self.store.meshes[b.mesh].levels[b.level].parts.iter().map(move |p| part(p, kind, false, b.instances.len() as u32)));
            each.collect::<Vec<_>>()
        };
        let skinned = |kind| {
            let drawn = scene.skinned.iter().filter(move |s| s.visible || kind == Pass::Shadow);
            drawn.flat_map(|s| self.store.skinned[s.mesh].levels[if kind == Pass::Shadow { s.shadow_level } else { s.level }].parts.iter().map(move |p| part(p, kind, true, 1))).collect::<Vec<_>>()
        };
        let sum = |a: Vec<[u32; 2]>, b: Vec<[u32; 2]>| a.into_iter().chain(b).fold([0, 0], |s, v| [s[0] + v[0], s[1] + v[1]]);
        let clear = scene.transparent.iter().map(|t| match t {
            Transparent::Mesh { batch, part: k } => part(&self.store.meshes[batch.mesh].parts()[*k], Pass::Blend, false, 1),
            Transparent::Particles(run) => [1, run.len() as u32 * 2],
            Transparent::Skinned(_) => [1, 0],
        });
        [
            sum(batches(&scene.shadows[0], Pass::Shadow), skinned(Pass::Shadow)),
            if scene.shadows[1].is_empty() { [0; 2] } else { sum(batches(&scene.shadows[1], Pass::Shadow), skinned(Pass::Shadow)) },
            sum(batches(&scene.opaque, Pass::Opaque), skinned(Pass::Opaque)),
            sum(batches(&scene.opaque, Pass::Outline), skinned(Pass::Outline)),
            sum(clear.collect(), vec![]),
        ]
    }

    fn resize(&mut self, gpu: &Gpu, settings: Settings, way: ink::Way) {
        if self.screen.as_ref().is_some_and(|s| s.targets.matches(gpu, &settings)) {
            return;
        }
        self.far_shadows = None;
        let targets = Targets::new(gpu, settings, way, self.pipelines.hdr_format);
        let post_with = |a: &wgpu::TextureView, b: &wgpu::TextureView, c: &wgpu::TextureView, d: &wgpu::TextureView, lines: &wgpu::TextureView| {
            use wgpu::BindingResource as R;
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("post"),
                layout: &self.layouts.post,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.per_frame.post.buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: R::TextureView(a) },
                    wgpu::BindGroupEntry { binding: 2, resource: R::TextureView(b) },
                    wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(c) },
                    wgpu::BindGroupEntry { binding: 4, resource: R::Sampler(&self.linear) },
                    wgpu::BindGroupEntry { binding: 5, resource: R::TextureView(d) },
                    wgpu::BindGroupEntry { binding: 6, resource: R::TextureView(lines) },
                ],
            })
        };
        // Unused inputs.
        let none = &self.store.white.view;
        let post = |a: &wgpu::TextureView, b: &wgpu::TextureView, c: &wgpu::TextureView, d: &wgpu::TextureView| post_with(a, b, c, d, none);
        let late_lines = targets.plain_lines.as_ref().or(targets.lines.as_ref().filter(|_| way == ink::Way::Late)).unwrap_or(none);
        let screen = Screen {
            mirror: None,
            globals_group: self.globals_group(gpu, &self.per_frame.globals, &targets.shadows, &self.clouds, none),
            water_group: targets.opaque.as_ref().map(|v| self.globals_group(gpu, &self.per_frame.globals, &targets.shadows, &self.clouds, v)),
            backdrop_group: self.globals_group(gpu, &self.per_frame.backdrop_globals, &targets.shadows, &self.clouds, none),
            scene_group: post(&targets.hdr, none, none, none),
            bloom_groups: targets.bloom.iter().map(|b| post(b, none, none, none)).collect(),
            shafts_group: post(&targets.shafts, none, none, none),
            occlusion_group: post(&targets.occlusion, none, none, none),
            finished_group: targets.finished.as_ref().map(|t| post(t, none, none, none)),
            composite_group: post_with(&targets.hdr, targets.bloom.first().unwrap_or(none), &targets.smooth_shafts, &targets.soft_occlusion, late_lines),
            ink_group: ink::group(gpu, &self.pipelines, &self.per_frame.post.buffer, &targets),
            targets,
        };
        self.screen = Some(screen);
    }

    fn globals_group(
        &self,
        gpu: &Gpu,
        uniforms: &Stream,
        [near, far]: &[wgpu::TextureView; CASCADES],
        clouds: &wgpu::TextureView,
        opaque: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        use wgpu::BindingResource as R;
        let noise = self.store.texture(Some(self.noise)).unwrap_or(&self.store.white);
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &self.layouts.globals,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniforms.buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: R::TextureView(near) },
                wgpu::BindGroupEntry { binding: 2, resource: R::Sampler(&self.compare) },
                wgpu::BindGroupEntry { binding: 3, resource: R::TextureView(far) },
                wgpu::BindGroupEntry { binding: 4, resource: R::TextureView(&noise.view) },
                wgpu::BindGroupEntry { binding: 5, resource: R::TextureView(clouds) },
                wgpu::BindGroupEntry { binding: 6, resource: R::Sampler(&self.repeat) },
                wgpu::BindGroupEntry { binding: 7, resource: R::Sampler(&self.nearest) },
                wgpu::BindGroupEntry { binding: 8, resource: R::TextureView(&self.rooms.color) },
                wgpu::BindGroupEntry { binding: 9, resource: R::TextureView(&self.rooms.from) },
                wgpu::BindGroupEntry { binding: 10, resource: R::TextureView(far) },
                wgpu::BindGroupEntry { binding: 11, resource: R::TextureView(opaque) },
            ],
        })
    }

    fn paint_clouds(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, env: &Environment) {
        let sun = view::to_sun(env);
        let moved = self.clouds_sun.is_none_or(|old| old.dot(sun) < 0.985);
        let Some(screen) = self.screen.as_ref().filter(|_| moved) else { return };
        // The panorama cannot be read while it is being painted.
        let group =
            self.globals_group(gpu, &self.per_frame.backdrop_globals, &screen.targets.shadows, &self.store.white.view, &self.store.white.view);
        let pipeline = self.pipelines.build_clouds(gpu, CLOUDS_FORMAT);
        let mut pass = color_pass(enc, &self.clouds, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT));
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.clouds_sun = Some(sun);
    }

    /// Builds the pipelines of every mesh added since the last call, so that nothing compiles in the middle of the game.
    fn prepare_pipelines(&mut self, gpu: &Gpu, scene: &Scene) {
        let (meshes, skinned) = (&self.store.meshes[self.warmed.0..], &self.store.skinned[self.warmed.1..]);
        let mut used: Vec<(MatId, bool, bool)> = meshes.iter().flat_map(|m| m.parts()).map(|p| (p.mat, false, false)).collect();
        used.extend(skinned.iter().flat_map(|m| m.parts()).map(|p| (p.mat, true, false)));
        self.warmed = (self.store.meshes.len(), self.store.skinned.len());
        // Mirrored instances are rare: their pipelines are built on demand.
        let batches = scene.opaque.iter().chain(scene.shadows.iter().flatten());
        let blended = scene.transparent.iter().filter_map(|t| if let Transparent::Mesh { batch, .. } = t { Some(batch) } else { None });
        for b in batches.chain(blended).filter(|b| b.mirrored) {
            used.extend(self.store.meshes[b.mesh].parts().iter().map(|p| (p.mat, false, true)));
        }
        used.sort_by_key(|(m, s, f)| (m.0, *s, *f));
        used.dedup();
        let mut keys = vec![];
        for (mat, skinned, mirrored) in used {
            let m = &self.store.materials[mat.0 as usize];
            let every = [Pass::Opaque, Pass::Blend, Pass::Veiled, Pass::Outline, Pass::Shadow].into_iter().flat_map(|p| [(p, false), (p, true)]);
            keys.extend(every.filter_map(|(pass, fades)| scene::key(m, pass, skinned, mirrored, fades)));
        }
        self.pipelines.ensure_meshes(gpu, keys);
    }

    #[allow(clippy::too_many_arguments)]
    fn upload(&mut self, gpu: &Gpu, f: &Frame, scene: &Scene, globals: &Globals, outside: &Environment, smooth_edges: bool, [ink, lens]: [[f32; 4]; 2]) {
        for item in &scene.skinned {
            self.store.skinned[item.mesh].blend_morphs(gpu, item.slot, &f.skinned[item.source].morphs);
        }
        let encode = if gpu.format.has_srgb_suffix() { 0.0 } else { 1.0 };
        let pf = &mut self.per_frame;
        pf.globals.write(gpu, &[*globals]);
        pf.backdrop_globals.write(gpu, &[globals.with(outside)]);
        for (stream, view_proj) in pf.cascade_globals.iter_mut().zip(globals.cascades) {
            stream.write(gpu, &[Globals { view_proj, ..*globals }]);
        }
        pf.instances.write(gpu, &scene.instances);
        pf.particles.write(gpu, &scene.particles);
        pf.write_skins(gpu, &self.layouts, &scene.skins);
        pf.ui_vertices.write(gpu, &f.ui.verts);
        pf.ui_uniform.write(gpu, &[ui_screen(gpu)]);
        pf.post.write(
            gpu,
            &[PostU {
                inv_view_proj: globals.inv_view_proj,
                eye: globals.eye,
                player: globals.player,
                fx: [f.hurt, f.slowmo, f.fade, 1.0],
                flags: [encode, 1.0, f.env.indoor, if smooth_edges { 1.0 } else { 0.0 }],
                ink,
                lens,
            }],
        );
    }

    /// `far`: also the far map.
    fn shadow_passes(&self, enc: &mut wgpu::CommandEncoder, scene: &Scene, far: bool, timed: bool) {
        let Some(screen) = &self.screen else { return };
        let count = if far { 2 } else { 1 };
        for (i, batches) in scene.shadows.iter().enumerate().take(count) {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(clear_depth(&screen.targets.shadows[i], 1.0, wgpu::StoreOp::Store)),
                timestamp_writes: self.stamps(timed, (i == 0).then_some(stopwatch::START), (i + 1 == count).then_some(stopwatch::SHADOWS)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.per_frame.cascade_groups[i], &[]);
            self.draw_batches(&mut pass, batches, Pass::Shadow);
            self.draw_skinned(&mut pass, scene, Pass::Shadow);
        }
    }

    fn stamps(&self, timed: bool, begin: Option<u32>, end: Option<u32>) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let noted = timed && (begin.is_some() || end.is_some());
        self.stopwatch.as_ref().filter(|_| noted).map(|s| s.stamps(begin, end))
    }

    fn scene_pass(&self, enc: &mut wgpu::CommandEncoder, scene: &Scene, timed: bool, reflected: bool) {
        let Some(screen) = &self.screen else { return };
        let t = &screen.targets;
        let (view, resolve_target) = match &t.msaa {
            Some(m) => (m, Some(&t.hdr)),
            None => (&t.hdr, None),
        };
        // Only the highest water setting needs to see the opaque colour and
        // distance. Keep tile memory local everywhere else, even indoors on High.
        let snapshot = t.opaque.as_ref().filter(|_| scene.transparent.iter().any(|item| {
            let Transparent::Mesh { batch, part } = item else { return false };
            let mat = self.store.meshes[batch.mesh].parts()[*part].mat;
            self.store.materials[mat.0 as usize].shading == Shading::Water
        }));
        // Contours go between the opaque scene and what blends over it.
        let inked = t.way == ink::Way::Early;
        let parts = inked || snapshot.is_some();
        // What they read is the resolved picture, and the water needs it with the lines on it.
        let first = if inked { resolve_target } else { resolve_target.map(|v| snapshot.unwrap_or(v)) };
        let store = if resolve_target.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store };
        let keep = |parts: bool| if parts { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard };
        // The target of the contours: kept for the next pass, or else resolved for the last step of the picture.
        let lines = |load, more: bool| {
            let resolve_target = t.plain_lines.as_ref().filter(|_| !more);
            let store = keep(more || resolve_target.is_none() && !inked);
            t.lines.as_ref().map(|view| wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: wgpu::Operations { load, store } })
        };
        let targets = 1 + t.lines.is_some() as usize;
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: first,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: if parts { wgpu::StoreOp::Store } else { store },
                },
            }), lines(wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), parts)][..targets],
            depth_stencil_attachment: Some(clear_depth(
                &t.depth,
                0.0,
                keep(parts),
            )),
            timestamp_writes: self.stamps(timed && !parts, None, Some(stopwatch::SCENE)),
            ..Default::default()
        });
        let opaque_group = screen.mirror.as_ref().filter(|_| reflected).map_or(&screen.globals_group, |m| &m.read);
        pass.set_bind_group(0, opaque_group, &[]);
        self.draw_skinned(&mut pass, scene, Pass::Opaque);
        self.draw_batches(&mut pass, &scene.opaque, Pass::Opaque);
        self.draw_skinned(&mut pass, scene, Pass::Outline);
        self.draw_batches(&mut pass, &scene.opaque, Pass::Outline);
        pass.set_bind_group(0, &screen.backdrop_group, &[]);
        if let Some(p) = self.pipelines.sky() {
            pass.set_pipeline(p);
            pass.draw(0..3, 0..1);
        }
        if parts {
            drop(pass);
            let copy = |enc: &mut wgpu::CommandEncoder| {
                if let Some(opaque) = t.opaque.as_ref().filter(|_| resolve_target.is_none()) {
                    enc.copy_texture_to_texture(t.hdr.texture().as_image_copy(), opaque.texture().as_image_copy(), t.hdr.texture().size());
                }
            };
            if inked {
                copy(enc);
                self.ink_pass(enc, screen, snapshot);
            }
            if snapshot.is_some() {
                copy(enc);
            }
            pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("transparent over water"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target,
                    depth_slice: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store },
                }), lines(wgpu::LoadOp::Load, false)][..targets],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: self.stamps(timed, None, Some(stopwatch::SCENE)),
                ..Default::default()
            });
            pass.set_bind_group(0, screen.water_group.as_ref().filter(|_| snapshot.is_some()).unwrap_or(&screen.globals_group), &[]);
        } else {
            pass.set_bind_group(0, &screen.globals_group, &[]);
        }
        for t in &scene.transparent {
            self.draw_transparent(&mut pass, scene, t);
        }
    }

    fn draw_transparent(&self, pass: &mut wgpu::RenderPass, scene: &Scene, t: &Transparent) {
        match t {
            Transparent::Mesh { batch, part } => {
                let mesh = &self.store.meshes[batch.mesh];
                self.bind_static(pass, mesh, batch);
                self.draw_part(pass, &mesh.parts()[*part], Pass::Blend, false, [batch.mirrored, batch.fades], 0..1);
            }
            Transparent::Skinned(i) => {
                self.draw_skinned_item(pass, scene, *i, Pass::Blend);
                if scene.skinned[*i].face == FaceView::Close {
                    self.draw_skinned_item(pass, scene, *i, Pass::Veiled);
                }
            }
            Transparent::Particles(run) => {
                if let Some(p) = self.pipelines.particles() {
                    let stride = size_of::<ParticleU>() as u64;
                    pass.set_pipeline(p);
                    pass.set_vertex_buffer(0, self.per_frame.particles.buffer.slice(run.start as u64 * stride..run.end as u64 * stride));
                    pass.draw(0..6, 0..run.len() as u32);
                }
            }
        }
    }

    fn draw_batches(&self, pass: &mut wgpu::RenderPass, batches: &[scene::Batch], kind: Pass) {
        for b in batches {
            let mesh = &self.store.meshes[b.mesh];
            // Most meshes have no outlines, and every call costs a phone some of its time.
            let takes_part = |p: &&Part| scene::key(&self.store.materials[p.mat.0 as usize], kind, false, b.mirrored, b.fades).is_some();
            let mut parts = mesh.levels[b.level].parts.iter().filter(takes_part).peekable();
            if parts.peek().is_some() {
                self.bind_static(pass, mesh, b);
            }
            for part in parts {
                self.draw_part(pass, part, kind, false, [b.mirrored, b.fades], 0..b.instances.len() as u32);
            }
        }
    }

    /// Offsets the instance buffer instead of using a base instance, which GLES 3.1 has to emulate.
    fn bind_static(&self, pass: &mut wgpu::RenderPass, mesh: &store::Mesh, b: &scene::Batch) {
        let stride = size_of::<Instance>() as u64;
        let range = b.instances.start as u64 * stride..b.instances.end as u64 * stride;
        pass.set_vertex_buffer(0, mesh.verts.slice(..));
        pass.set_vertex_buffer(1, mesh.smooth.slice(..));
        pass.set_vertex_buffer(2, self.per_frame.instances.buffer.slice(range));
        pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
    }

    fn draw_part(&self, pass: &mut wgpu::RenderPass, part: &Part, kind: Pass, skinned: bool, [mirrored, fades]: [bool; 2], instances: std::ops::Range<u32>) {
        let material = &self.store.materials[part.mat.0 as usize];
        let Some(pipeline) = scene::key(material, kind, skinned, mirrored, fades).and_then(|k| self.pipelines.mesh(&k)) else { return };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(1, &material.group, &[]);
        pass.draw_indexed(part.start..part.start + part.count, 0, instances);
    }

    fn draw_skinned(&self, pass: &mut wgpu::RenderPass, scene: &Scene, kind: Pass) {
        for i in 0..scene.skinned.len() {
            if scene.skinned[i].visible || kind == Pass::Shadow {
                self.draw_skinned_item(pass, scene, i, kind);
            }
        }
    }

    fn draw_skinned_item(&self, pass: &mut wgpu::RenderPass, scene: &Scene, i: usize, kind: Pass) {
        let item = &scene.skinned[i];
        let mesh = &self.store.skinned[item.mesh];
        let Some(slot) = mesh.morph_slots.get(item.slot) else { return };
        pass.set_vertex_buffer(0, mesh.verts.slice(..));
        pass.set_vertex_buffer(1, slot.buffer.slice(..));
        pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_bind_group(2, &self.per_frame.skin_group, &[(i * self.per_frame.skin_stride) as u32]);
        let shown = |p: &&Part| item.face != FaceView::Hidden || self.store.materials[p.mat.0 as usize].shading != Shading::Eye;
        let level = if kind == Pass::Shadow { item.shadow_level } else { item.level };
        for part in mesh.levels[level].parts.iter().filter(shown) {
            self.draw_part(pass, part, kind, true, [false, item.fades], 0..1);
        }
    }

    fn post_passes(&self, enc: &mut wgpu::CommandEncoder, settings: &Settings) {
        let Some(s) = &self.screen else { return };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        if settings.occlusion {
            self.fullscreen(enc, PostPass::Occlude, &s.scene_group, &s.targets.occlusion, clear);
            self.fullscreen(enc, PostPass::Soften, &s.occlusion_group, &s.targets.soft_occlusion, clear);
        }
        if settings.shafts {
            self.fullscreen(enc, PostPass::Shafts, &s.scene_group, &s.targets.shafts, clear);
            self.fullscreen(enc, PostPass::Smooth, &s.shafts_group, &s.targets.smooth_shafts, clear);
        }
        let bloom = &s.targets.bloom;
        for (i, level) in bloom.iter().enumerate() {
            let (pass, source) = if i == 0 { (PostPass::Bright, &s.scene_group) } else { (PostPass::Down, &s.bloom_groups[i - 1]) };
            self.fullscreen(enc, pass, source, level, clear);
        }
        for i in (1..bloom.len()).rev() {
            self.fullscreen(enc, PostPass::Up, &s.bloom_groups[i], &bloom[i - 1], wgpu::LoadOp::Load);
        }
        if let Some(finished) = &s.targets.finished {
            self.fullscreen(enc, PostPass::Composite, &s.composite_group, finished, clear);
        }
    }

    fn fullscreen(&self, enc: &mut wgpu::CommandEncoder, kind: PostPass, source: &wgpu::BindGroup, target: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) {
        let (Some(pipeline), Some(screen)) = (self.pipelines.post(kind), &self.screen) else { return };
        let mut pass = color_pass(enc, target, load);
        pass.set_pipeline(pipeline);
        if kind == PostPass::Shafts {
            pass.set_bind_group(0, &screen.globals_group, &[]);
            pass.set_bind_group(1, source, &[]);
        } else {
            pass.set_bind_group(0, source, &[]);
        }
        pass.draw(0..3, 0..1);
    }

    /// The picture and the interface in one go: on phones every pass over the whole screen costs time of its own.
    fn final_pass(&self, enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, ui: &UiFrame, timed: bool) {
        let mut pass = timed_pass(enc, target, wgpu::LoadOp::Clear(wgpu::Color::BLACK), self.stamps(timed, None, Some(stopwatch::END)));
        let Some(screen) = &self.screen else { return };
        let (kind, source) = match &screen.finished_group {
            Some(group) => (PostPass::Enlarge, group),
            None => (PostPass::Composite, &screen.composite_group),
        };
        if let Some(pipeline) = self.pipelines.post(kind) {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, source, &[]);
            pass.draw(0..3, 0..1);
        }
        let Some(pipeline) = self.pipelines.ui().filter(|_| !ui.verts.is_empty()) else { return };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.per_frame.ui_group, &[]);
        pass.set_vertex_buffer(0, self.per_frame.ui_vertices.buffer.slice(..));
        for b in &ui.batches {
            let end = b.start.saturating_add(b.count).min(ui.verts.len() as u32);
            if b.start < end {
                let texture = self.store.texture(b.tex).unwrap_or(&self.store.white);
                pass.set_bind_group(1, &texture.ui_group, &[]);
                pass.draw(b.start..end, 0..1);
            }
        }
    }
}

fn ui_screen(gpu: &Gpu) -> UiU {
    let aspect = gpu.size.0 as f32 / gpu.size.1.max(1) as f32;
    let encode = if gpu.format.has_srgb_suffix() { 0.0 } else { 1.0 };
    UiU { scale: [2.0 / (720.0 * aspect), -2.0 / 720.0, encode, 0.0] }
}

/// Only the single-texture UI pass survives a change of scene. Its bind group
/// retains the font atlas without retaining any of the previous level's assets.
pub(crate) struct AtlasPass {
    pipeline: wgpu::RenderPipeline,
    texture: wgpu::BindGroup,
    group: wgpu::BindGroup,
    uniform: Stream,
    vertices: Stream,
}

impl Renderer {
    pub(crate) fn into_atlas(self, id: TexId) -> Option<AtlasPass> {
        Some(AtlasPass {
            pipeline: self.pipelines.ui()?.clone(),
            texture: self.store.texture(Some(id))?.ui_group.clone(),
            group: self.per_frame.ui_group,
            uniform: self.per_frame.ui_uniform,
            vertices: self.per_frame.ui_vertices,
        })
    }
}

impl AtlasPass {
    pub(crate) fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, frame: &UiFrame) {
        self.vertices.write(gpu, &frame.verts);
        self.uniform.write(gpu, &[ui_screen(gpu)]);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = color_pass(&mut enc, target, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(1, &self.texture, &[]);
            pass.set_vertex_buffer(0, self.vertices.buffer.slice(..));
            pass.draw(0..frame.verts.len() as u32, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// The loading UI works after the entire scene renderer has been dropped.
/// Set FLIGHT_OUT to keep the offscreen GPU picture.
#[test]
fn expedition_flight_on_gpu() {
    use crate::{ui::Ui, chapter::Chapter};
    let Ok(gpu) = Gpu::new(None, (1280, 720)) else { return eprintln!("no GPU: skipped") };
    let mut renderer = Renderer::new(&gpu, Quality::Low);
    renderer.pipelines.ensure_fixed(&gpu);
    let ui = Ui::new(&gpu, &mut renderer);
    let mut flight = renderer.into_atlas(ui.atlas_texture()).expect("map resources");
    let texture = gpu.offscreen();
    let target = texture.create_view(&Default::default());
    for (to, seconds, ready) in [(Chapter::Prologue, 0.22, true), (Chapter::Court, 5., false),
        (Chapter::Court, 5., true), (Chapter::Harbour, 1.35, true)] {
        let frame = ui.flight_frame(gpu.size, to, seconds, ready);
        assert_eq!(frame.batches.len(), 1);
        assert!(frame.verts.iter().all(|v| Vec2::from(v.pos).is_finite()));
        flight.draw(&gpu, &target, &frame);
    }
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("flight pass");
    if let Some(path) = std::env::var_os("FLIGHT_OUT") {
        gpu.save_png(&texture, std::path::Path::new(&path)).expect("flight picture");
    }
}

fn color_pass<'a>(enc: &'a mut wgpu::CommandEncoder, view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> wgpu::RenderPass<'a> {
    timed_pass(enc, view, load, None)
}

fn timed_pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("fullscreen"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
        })],
        timestamp_writes,
        ..Default::default()
    })
}

fn clear_depth(view: &wgpu::TextureView, far: f32, store: wgpu::StoreOp) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(far), store }),
        stencil_ops: None,
    }
}

#[test]
#[ignore = "switch water quality on a live offscreen device"]
fn water_can_change_without_reloading_the_chapter() {
    use crate::{chapter::Chapter, game::Game, input::TouchView};
    use Quality::*;
    let gpu = Gpu::new(None, (640, 360)).expect("offscreen GPU");
    let mut r = Renderer::new(&gpu, Lowest);
    let mut game = Game::new(&gpu, &mut r, Chapter::Harbour);
    game.warp(3);
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    for preset in [Lowest, High] {
        r.quality = preset;
        for water in [Lowest, High, Medium, Low, High, Lowest] {
            r.tuning.water = Some(water);
            let f = game.frame(gpu.size, &TouchView::default(), Device::KeyboardMouse);
            r.render(&gpu, &view, &f);
            gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("water pass");
            let s = r.screen.as_ref().unwrap();
            let snapshot = water == High && r.hdr == wgpu::TextureFormat::Rgba16Float;
            assert_eq!(s.targets.opaque.is_some(), snapshot);
            assert_eq!(s.water_group.is_some(), snapshot);
        }
    }
}

#[test]
#[ignore = "switch the contours of the world on a live offscreen device"]
fn contours_can_change_without_reloading_the_chapter() {
    use crate::{chapter::Chapter, game::Game, input::TouchView};
    let gpu = Gpu::new(None, (640, 360)).expect("offscreen GPU");
    let mut r = Renderer::new(&gpu, Quality::Lowest);
    let mut game = Game::new(&gpu, &mut r, Chapter::Harbour);
    game.ui.screen = crate::ui::Screen::Play;
    game.warp(3);
    // Until the level has faded in.
    let mut audio = crate::audio::Audio::new(None);
    for _ in 0..90 {
        game.update(crate::game::STEP + 1e-6, &Default::default(), &mut audio);
    }
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let mut f = game.frame(gpu.size, &TouchView::default(), Device::KeyboardMouse);
    f.ui = Default::default();
    for preset in [Quality::Lowest, Quality::High] {
        r.quality = preset;
        for (smooth, water) in [(true, Quality::High), (false, Quality::High), (false, Quality::Low)] {
            (r.tuning.antialiasing, r.tuning.water) = (Some(smooth), Some(water));
            let mut pictures = vec![];
            for ink in [Ink::Off, Ink::Soft, Ink::Full, Ink::Off] {
                r.tuning.ink = Some(ink);
                r.render(&gpu, &view, &f);
                let t = &r.screen.as_ref().unwrap().targets;
                assert_eq!(t.lines.is_some(), ink != Ink::Off);
                pictures.push(gpu.pixels(&tex).expect("a picture").iter().map(|b| *b as u64).sum::<u64>());
            }
            let [off, soft, full, again] = pictures[..] else { unreachable!() };
            assert!(full < soft && soft < off, "{preset:?}: {pictures:?}");
            assert!(off.abs_diff(again) < (off - soft) / 4, "{preset:?}: {pictures:?}");
        }
    }
}
