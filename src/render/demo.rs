//! Offscreen demo scene to judge the look without the rest of the game:
//! `RENDER_DEMO=out.png cargo test --lib render::demo -- --nocapture`. Without the variable it is a plain smoke test.
//! `RENDER_VIEW` picks a camera of `view` and `RENDER_KAIA=yaw` replaces the mannequin with Kaia.
//! `RENDER_EYE=x,y,z,tx,ty,tz` shows the real level instead, from `x,y,z` towards `tx,ty,tz`.
use super::{Quality, Renderer};
use crate::{
    character::Kaia,
    gpu::Gpu,
    types::*,
    world::{World, physics::Physics},
};
use std::path::Path;

/// Small mesh builder for test geometry.
#[derive(Default)]
struct Builder(MeshData);

impl Builder {
    fn quad(&mut self, p: [Vec3; 4], colors: [[u8; 4]; 4]) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y).to_array();
        let base = self.0.verts.len() as u32;
        for (i, uv) in [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]].into_iter().enumerate() {
            self.0.verts.push(Vertex { pos: p[i].to_array(), normal: n, uv, color: colors[i] });
        }
        self.0.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }

    fn cuboid(&mut self, c: Vec3, h: Vec3, color: [u8; 4]) {
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let mut n = Vec3::ZERO;
                n[axis] = side;
                let u = if axis == 1 { Vec3::X } else { Vec3::Y };
                let (a, b) = (n.cross(u) * h, u * h);
                let o = c + n * h;
                self.quad([o + a - b, o - a - b, o - a + b, o + a + b], [color; 4]);
            }
        }
    }

    fn sphere(&mut self, c: Vec3, r: Vec3, color: [u8; 4]) {
        let (rings, segments) = (24u32, 32u32);
        let base = self.0.verts.len() as u32;
        for i in 0..=rings {
            for j in 0..=segments {
                let (a, b) = (i as f32 / rings as f32 * 3.14159, j as f32 / segments as f32 * 6.28318);
                let n = vec3(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
                let uv = [j as f32 / segments as f32, i as f32 / rings as f32];
                self.0.verts.push(Vertex { pos: (c + n * r).to_array(), normal: (n / r).normalize().to_array(), uv, color });
                if i < rings && j < segments {
                    let k = base + i * (segments + 1) + j;
                    self.0.indices.extend([k, k + 1, k + segments + 1, k + 1, k + segments + 2, k + segments + 1]);
                }
            }
        }
    }

    fn part(&mut self, mat: MatId) -> &mut Self {
        let start = self.0.parts.last().map_or(0, |p| p.start + p.count);
        self.0.parts.push(Part { start, count: self.0.indices.len() as u32 - start, mat });
        self
    }

    fn add(&mut self, gpu: &Gpu, r: &mut Renderer) -> MeshId { r.add_mesh(gpu, &std::mem::take(&mut self.0)) }
}

struct Demo {
    frame: Frame,
}

fn rand(i: u32) -> f32 { ((i.wrapping_mul(2654435761) ^ (i << 7)).wrapping_mul(1597334677) >> 8) as f32 / 16777216.0 }

impl Demo {
    fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let mut frame = Frame { time: 3.0, ..Default::default() };
        let mut b = Builder::default();
        let ground = r.add_material(gpu, &Material { color: vec4(0.49, 0.68, 0.34, 1.0), ..Default::default() });
        let stone = Material { color: vec4(0.80, 0.76, 0.68, 1.0), outline: 0.0016, ..Default::default() };
        let stone = r.add_material(gpu, &stone);
        let grass = Material { color: vec4(0.62, 0.80, 0.36, 1.0), shading: Shading::Foliage, double_sided: true, ..Default::default() };
        let grass = r.add_material(gpu, &grass);
        let water = r.add_material(gpu, &Material { color: vec4(0.2, 0.62, 0.78, 1.0), shading: Shading::Water, ..Default::default() });
        let person = |shading, color: Vec3, shade| Material { color: color.extend(1.0), shade, shading, outline: 0.0022, outline_color: vec3(0.35, 0.18, 0.2), ..Default::default() };
        let warm_shade = vec3(0.93, 0.72, 0.74);
        let skin = r.add_material(gpu, &person(Shading::Face, vec3(1.0, 0.89, 0.83), warm_shade));
        // Plain hair: no gleams, no wedges of shade and no strokes, see `tone_lock` in tools/kaia_hair.py.
        let plain = r.add_texture(gpu, &TextureData { w: 1, h: 1, rgba: vec![128, 255, 255, 255], srgb: false, repeat: false });
        let hair = Material { emissive_tex: Some(plain), ..person(Shading::Hair, vec3(0.86, 0.9, 0.97), vec3(0.66, 0.68, 0.88)) };
        let hair = r.add_material(gpu, &hair);
        let cloth = r.add_material(gpu, &person(Shading::Skin, vec3(0.22, 0.42, 0.78), vec3(0.6, 0.6, 0.82)));

        // Shore: land slopes into the lake.
        let g = |x: f32, z: f32| vec3(x, if x > 6.0 { (6.0 - x) * 0.32 } else { 0.0 }, z);
        for i in -40..40 {
            for j in -40..40 {
                let (x, z) = (i as f32 * 2.0, j as f32 * 2.0);
                b.quad([g(x, z + 2.0), g(x + 2.0, z + 2.0), g(x + 2.0, z), g(x, z)], [[255, 255, 255, 0]; 4]);
            }
        }
        let land = b.part(ground).add(gpu, r);
        frame.draws.push(Draw::new(land, Mat4::IDENTITY));
        b.quad([vec3(6.0, 0.0, 80.0), vec3(80.0, 0.0, 80.0), vec3(80.0, 0.0, -80.0), vec3(6.0, 0.0, -80.0)], [[255, 255, 255, 0]; 4]);
        let lake = b.part(water).add(gpu, r);
        frame.draws.push(Draw::new(lake, Mat4::from_translation(Vec3::Y * -0.35)));

        b.cuboid(vec3(0.0, 0.25, 0.0), vec3(0.8, 0.25, 0.8), [255; 4]);
        b.cuboid(vec3(0.0, 2.2, 0.0), vec3(0.45, 1.8, 0.45), [255; 4]);
        b.cuboid(vec3(0.0, 4.2, 0.0), vec3(0.75, 0.25, 0.75), [255; 4]);
        let pillar = b.part(stone).add(gpu, r);
        for i in 0..6 {
            let at = vec3(-5.0 + (i % 2) as f32 * 7.0, 0.0, 5.0 + (i / 2) as f32 * 6.0);
            frame.draws.push(Draw::new(pillar, Mat4::from_translation(at)));
        }
        b.cuboid(Vec3::ZERO, vec3(4.6, 0.35, 0.8), [255; 4]);
        let lintel = b.part(stone).add(gpu, r);
        frame.draws.push(Draw::new(lintel, Mat4::from_translation(vec3(-1.5, 4.8, 5.0))));

        for i in 0..14 {
            let (a, h) = (rand(i) * 6.28, 0.28 + 0.25 * rand(i + 50));
            let (dir, side) = (vec3(a.cos(), 0.0, a.sin()), vec3(-a.sin(), 0.0, a.cos()) * 0.022);
            let base = vec3(rand(i + 100) - 0.5, 0.0, rand(i + 200) - 0.5) * 0.5;
            let tip = base + dir * 0.12 + Vec3::Y * h;
            let mid = base + dir * 0.03 + Vec3::Y * h * 0.55;
            let (low, middle, high) = ([170, 190, 150, 0], [225, 235, 205, 120], [255, 255, 225, 255]);
            b.quad([base - side, base + side, mid + side * 0.8, mid - side * 0.8], [low, low, middle, middle]);
            b.quad([mid - side * 0.8, mid + side * 0.8, tip, tip], [middle, middle, high, high]);
        }
        let tuft = b.part(grass).add(gpu, r);
        for i in 0..5200 {
            let at = vec3(rand(i) * 26.0 - 20.0, 0.0, rand(i + 9000) * 40.0 - 6.0);
            let turn = Quat::from_rotation_y(rand(i + 77) * 6.28);
            frame.draws.push(Draw::new(tuft, Mat4::from_scale_rotation_translation(Vec3::splat(0.8 + rand(i + 5) * 0.6), turn, at)));
        }
        frame.skinned.push(mannequin(gpu, r, skin, hair, cloth));
        frame.camera = Camera { eye: vec3(0.9, 1.9, -3.6), target: vec3(0.35, 1.35, 1.0), ..Default::default() };
        for (i, sprite) in [Sprite::Soft, Sprite::Spark, Sprite::Ring, Sprite::Leaf, Sprite::Smoke, Sprite::Star, Sprite::Beam].into_iter().enumerate() {
            let additive = !matches!(sprite, Sprite::Leaf | Sprite::Smoke);
            let color = if additive { vec4(0.4, 0.95, 1.0, 1.0) } else { vec4(0.62, 0.78, 0.35, 1.0) };
            let pos = vec3(1.3 - i as f32 * 0.1, 2.35 - i as f32 * 0.32, 0.3);
            let stretch = if sprite == Sprite::Beam { vec3(-1.0, 0.1, 0.6) } else { Vec3::ZERO };
            let size = if sprite == Sprite::Beam { 0.05 } else { 0.15 };
            frame.particles.push(Particle { pos, size, rot: 0.4, color, sprite, additive, stretch });
        }
        Self { frame }
    }
}

/// Puts Kaia, in a relaxed pose, where the mannequin was.
fn cast_kaia(gpu: &Gpu, r: &mut Renderer, frame: &mut Frame, yaw: f32) {
    let mut kaia = Kaia::new(gpu, r);
    let mut pose = Pose::default();
    let mut set = |bone: &str, q: Quat| {
        if let Some(i) = BONE_NAMES.iter().position(|n| *n == bone) {
            pose.rot[i] = q;
        }
    };
    set("leftUpperArm", Quat::from_rotation_z(-1.15));
    set("rightUpperArm", Quat::from_rotation_z(1.15));
    set("leftLowerArm", Quat::from_rotation_y(-0.35));
    set("rightLowerArm", Quat::from_rotation_y(0.35));
    set("chest", Quat::from_rotation_y(0.08));
    let face = Face { joy: 0.25, ..Default::default() };
    for _ in 0..90 {
        kaia.update(1.0 / 60.0, Vec3::ZERO, Quat::from_rotation_y(yaw), &pose, &face, vec3(0.6, 0.0, 0.3));
    }
    frame.skinned = vec![kaia.draw(0.0)];
}

/// The real level seen from `eye` towards `target`.
fn level(gpu: &Gpu, r: &mut Renderer, eye: Vec3, target: Vec3) -> Frame {
    let mut ph = Physics::new();
    let mut world = World::new(gpu, r, &mut ph, crate::chapter::tested());
    for _ in 0..30 {
        world.update(1.0 / 60.0, &mut ph, target, 0, &mut vec![]);
    }
    let camera = Camera { eye, target, ..Default::default() };
    let mut frame = Frame { time: 3.0, camera, env: world.env, player_pos: target, ..Default::default() };
    world.draw(&mut frame);
    frame
}

/// Named cameras for `RENDER_VIEW`.
fn view(name: &str, frame: &mut Frame, yaw: f32) {
    let camera = |eye: Vec3, target: Vec3, fov_y| Camera { eye, target, fov_y, ..Default::default() };
    frame.camera = match name {
        "sky" => camera(vec3(-30.0, 14.0, -20.0), vec3(-28.0, 17.0, -10.0), 1.0),
        "sun" => camera(vec3(-10.0, 3.0, 0.0), vec3(-10.0, 3.0, 0.0) + vec3(0.45, 0.5, -0.48), 1.1),
        "abyss" => camera(vec3(-30.0, 30.0, 100.0), vec3(-30.0, 24.0, 120.0), 1.0),
        "lake" => camera(vec3(3.0, 2.2, -4.0), vec3(12.0, 0.0, 4.0), 0.9),
        "face" => camera(vec3(0.62, 1.55, -1.1), vec3(0.0, 1.45, 0.0), 0.5),
        "kaia" => camera(vec3(0.5, 1.35, -2.6), vec3(0.1, 1.0, 0.0), 0.8),
        "portrait" => camera(yaw_dir(yaw + 0.3) * 0.95 + Vec3::Y * 1.52, Vec3::Y * 1.46, 0.5),
        "back" => camera(vec3(-0.6, 1.8, -3.0), vec3(0.0, 1.25, 1.0), 0.9),
        "effects" => {
            for (i, d) in frame.draws.iter_mut().filter(|d| d.mesh.0 > 4).take(6).enumerate() {
                d.dissolve = i as f32 * 0.16;
                d.flash = if i == 0 { 1.0 } else { 0.0 };
            }
            (frame.hurt, frame.slowmo, frame.fade) = (0.8, 0.6, 0.15);
            frame.camera
        }
        "indoor" => {
            frame.env = Environment { indoor: 1.0, ambient: vec3(0.34, 0.36, 0.52), fog_color: vec3(0.16, 0.2, 0.32), fog_density: 0.012, ..frame.env };
            frame.lights.push(PointLight { pos: vec3(-3.0, 1.6, 4.0), color: vec3(1.6, 0.9, 0.4), radius: 6.0 });
            frame.camera
        }
        _ => frame.camera,
    };
}

/// Ball-headed figure: enough to judge face, hair and cloth shading.
fn mannequin(gpu: &Gpu, r: &mut Renderer, skin: MatId, hair: MatId, cloth: MatId) -> SkinnedDraw {
    let mut b = Builder::default();
    b.sphere(vec3(0.0, 1.5, 0.0), vec3(0.10, 0.13, 0.11), [255; 4]);
    b.part(skin);
    b.sphere(vec3(0.0, 1.55, -0.035), vec3(0.125, 0.14, 0.125), [255; 4]);
    for i in 0..5 {
        b.sphere(vec3(-0.08 + i as f32 * 0.04, 1.3, -0.12), vec3(0.03, 0.3, 0.03), [255; 4]);
    }
    b.part(hair);
    b.sphere(vec3(0.0, 1.05, 0.0), vec3(0.16, 0.3, 0.12), [255; 4]);
    for x in [-1.0, 1.0] {
        b.sphere(vec3(x * 0.08, 0.45, 0.0), vec3(0.075, 0.46, 0.085), [255; 4]);
        b.sphere(vec3(x * 0.24, 1.08, 0.0), vec3(0.045, 0.3, 0.05), [255; 4]);
    }
    b.part(cloth);
    let rigid = |v: &Vertex| SkinVertex {
        pos: v.pos,
        normal: v.normal,
        uv: v.uv,
        joints: [0; 4],
        weights: [1.0, 0.0, 0.0, 0.0],
        outline: [v.normal[0], v.normal[1], v.normal[2], 1.0],
    };
    let smile = Morph { name: "chin".into(), deltas: vec![(700, [0.0, -0.02, 0.0], [0.0; 3])] };
    let data = SkinnedMeshData { verts: b.0.verts.iter().map(rigid).collect(), indices: b.0.indices, parts: b.0.parts, morphs: vec![smile], joints: 1 };
    let mesh = r.add_skinned(gpu, &data);
    let yaw = 2.6;
    SkinnedDraw {
        atlas: vec4(1., 1., 0., 0.),
        mesh,
        palette: vec![Mat4::from_rotation_y(yaw)],
        morphs: vec![0.5],
        head_fwd: yaw_dir(yaw),
        flash: 0.0,
        dissolve: 0.0,
        wet: None,
    }
}

#[test]
fn renders_demo_scene() {
    let out = std::env::var("RENDER_DEMO").ok();
    let size = if out.is_some() { (960, 540) } else { (160, 90) };
    let Ok(mut gpu) = Gpu::new(None, size) else { return eprintln!("no GPU: skipped") };
    let quality = match std::env::var("RENDER_QUALITY").as_deref() {
        Ok("lowest") => Quality::Lowest,
        Ok("low") => Quality::Low,
        Ok("medium") => Quality::Medium,
        Ok("ultra") => Quality::Ultra,
        _ => Quality::High,
    };
    let mut r = Renderer::new(&gpu, quality);
    let mut demo = Demo::new(&gpu, &mut r);
    let start = std::time::Instant::now();
    if let Some(path) = out {
        let name = std::env::var("RENDER_VIEW").unwrap_or_default();
        let yaw = std::env::var("RENDER_KAIA").ok().and_then(|v| v.parse().ok());
        view(&name, &mut demo.frame, yaw.unwrap_or(2.6));
        if let Ok(points) = std::env::var("RENDER_EYE") {
            let v: Vec<f32> = points.split(',').filter_map(|n| n.trim().parse().ok()).collect();
            demo.frame = level(&gpu, &mut r, Vec3::from_slice(&v[..3]), Vec3::from_slice(&v[3..6]));
        }
        if let Some(yaw) = yaw {
            demo.frame.particles.clear();
            cast_kaia(&gpu, &mut r, &mut demo.frame, yaw);
        }
        let tex = gpu.offscreen();
        let target = tex.create_view(&Default::default());
        r.render(&gpu, &target, &demo.frame);
        gpu.save_png(&tex, Path::new(&path)).unwrap();
        println!("first frame in {:?}", start.elapsed());
        let start = std::time::Instant::now();
        r.render(&gpu, &target, &demo.frame);
        gpu.save_png(&tex, Path::new(&path)).unwrap();
        return println!("rendered in {:?}", start.elapsed());
    }
    // Quality, size and environment may change between frames.
    for (quality, size) in [(Quality::High, size), (Quality::Low, (97, 53)), (Quality::Lowest, (97, 53)), (Quality::Medium, (64, 120))] {
        r.quality = quality;
        gpu.resize(size.0, size.1);
        demo.frame.env.indoor = 1.0 - demo.frame.env.indoor;
        let tex = gpu.offscreen();
        r.render(&gpu, &tex.create_view(&Default::default()), &demo.frame);
    }
}
