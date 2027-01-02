//! Portraits of the bodies of the buried city, to judge them without a fight:
//! `STUDIO=folder cargo test --lib enemies::studio -- --ignored --nocapture`. `STUDIO_ONLY=idol` leaves the rest out.
use super::{cat::{self, Carriage, piece::*}, jaguar::{self, Mode as Act}, models::jaguar::{Beasts, GEM_AT, HEART_AT, Parts, extra}, rig::Joint, *};
use crate::{camera::CameraRig, game::STEP, render::Quality, world::physics::Surface};
use std::path::PathBuf;

pub(super) fn floor(gpu: &Gpu, r: &mut Renderer) -> MeshId {
    let mat = r.add_material(gpu, &Material { color: vec4(0.66, 0.64, 0.55, 1.0), ..Default::default() });
    let mut m = MeshData::default();
    for x in -14..14i32 {
        for z in -14..14i32 {
            let base = m.verts.len() as u32;
            let c = if (x + z) % 2 == 0 { 235 } else { 215 };
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                m.verts.push(Vertex { pos: [(x + dx) as f32 * 1.5, 0.0, (z + dz) as f32 * 1.5], normal: [0.0, 1.0, 0.0], uv: [0.0; 2], color: [c, c, c, 0] });
            }
            m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    r.add_mesh(gpu, &m)
}

pub(super) fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn show(parts: &Parts, joints: &[Joint], mood: usize, f: &mut Frame) {
    for (k, p) in parts.iter().enumerate() {
        if let (Some(p), Some(j)) = (p, joints.get(k)) {
            f.draws.push(Draw::new(p[mood], j.mat()));
        }
    }
}

fn adorned(j: &[Joint]) -> Vec<Joint> {
    let mut v = j.to_vec();
    v.resize(extra::COUNT, Joint::default());
    extra::COLLARS.into_iter().for_each(|k| v[k] = j[NECK]);
    v[extra::GEM] = j[CHEST].child(GEM_AT, Quat::from_rotation_x(0.12));
    v[extra::HEART] = j[CHEST].child(HEART_AT, Quat::from_rotation_x(1.5));
    (v[extra::PLATE], v[extra::PLATE + 1]) = (j[PAW], j[PAW + 1]);
    (v[extra::GARDEN], v[extra::GARDEN + 1]) = (j[CHEST], j[HIPS]);
    v
}

#[test]
#[ignore = "writes pictures"]
fn portraits() {
    let out = PathBuf::from(var("STUDIO").unwrap_or_else(|| "target/studio".into()));
    std::fs::create_dir_all(&out).unwrap();
    let gpu = Gpu::new(None, (1280, 800)).unwrap();
    let mut r = Renderer::new(&gpu, if var("LOW").is_some() { Quality::Lowest } else { Quality::High });
    let ground = floor(&gpu, &mut r);
    let t = std::time::Instant::now();
    let mut b = Beasts::default();
    b.load(&gpu, &mut r, true, true, true);
    println!("made in {:?}", t.elapsed());
    let tex = gpu.offscreen();
    let only = var("STUDIO_ONLY").unwrap_or_default();
    let views = [("front", 0.35f32, 0.12f32), ("side", 1.45, 0.10), ("rear", 2.75, 0.35), ("top", 0.9, 0.75), ("face", 0.18, 0.05)];
    for (name, build, parts) in [("idol", cat::IDOL, &b.idol), ("cub", cat::CUB, &b.cub)] {
        if !only.is_empty() && only != name {
            continue;
        }
        let root = Joint::default();
        let c = Carriage { root, paws: build.stand(root), look: vec3(0.0, 2.0, 12.0), heed: 1.0, jaw: 0.35, tail: vec3(0.0, 0.1, 0.44), ..Default::default() };
        let mut j = cat::pose(&build, &c);
        if name == "idol" {
            j = adorned(&j);
        }
        for (view, yaw, high) in views {
            let s = build.size;
            let (target, far) = if view == "face" { (j[HEAD].point(vec3(0.0, 0.0, 0.45) * s * build.head), 3.3 * s) } else { (vec3(0.0, 1.45, 0.2) * s, 8.6 * s) };
            let eye = target + (yaw_dir(yaw) + Vec3::Y * high).normalize() * far;
            let mut f = Frame { time: 1.0, camera: Camera { eye, target, fov_y: 0.72, ..CameraRig::new(0.0).cam }, ..Default::default() };
            f.env.sun_dir = vec3(-0.5, -0.72, -0.5).normalize();
            f.draws.push(Draw::new(ground, Mat4::IDENTITY));
            show(parts, &j, 0, &mut f);
            r.render(&gpu, &tex.create_view(&Default::default()), &f);
            gpu.save_png(&tex, &out.join(format!("{name}_{view}.png"))).unwrap();
        }
    }
}

/// A stage with a floor, a light and whoever plays, without a level.
struct Stage {
    gpu: Gpu,
    r: Renderer,
    ground: MeshId,
    e: Enemies,
    ph: Physics,
    player: Vec3,
    out: PathBuf,
    time: f32,
}
impl Stage {
    fn new(spawns: &[Spawn], pillars: &[Vec3]) -> Self {
        let out = PathBuf::from(var("STUDIO").unwrap_or_else(|| "target/studio".into()));
        std::fs::create_dir_all(&out).unwrap();
        let gpu = Gpu::new(None, (1280, 800)).unwrap();
        let mut r = Renderer::new(&gpu, if var("LOW").is_some() { Quality::Lowest } else { Quality::High });
        let ground = floor(&gpu, &mut r);
        let mut e = Enemies::new(&gpu, &mut r);
        e.enlist(&gpu, &mut r, spawns);
        e.pillars = pillars.to_vec();
        e.populate(spawns);
        let mut ph = Physics::new();
        ph.add_box(vec3(0.0, -1.0, 0.0), vec3(30.0, 1.0, 30.0), Quat::IDENTITY, Surface::Stone);
        ph.step(STEP);
        Self { gpu, r, ground, e, ph, player: vec3(0.0, 0.0, -4.0), out, time: 0.0 }
    }
    fn step(&mut self, mut ev: Vec<Event>) {
        self.time += STEP;
        self.e.simulate(STEP, self.player, Some((Vec3::ZERO, 20.0)), &self.ph, &mut ev);
    }
    fn run(&mut self, seconds: f32) {
        (0..(seconds / STEP) as u32).for_each(|_| self.step(vec![]));
    }
    fn shot(&mut self, name: &str, target: Vec3, yaw: f32, high: f32, far: f32) {
        let eye = target + (yaw_dir(yaw) + Vec3::Y * high).normalize() * far;
        let mut f = Frame { time: self.time, camera: Camera { eye, target, fov_y: 0.80, ..CameraRig::new(0.0).cam }, ..Default::default() };
        f.env.sun_dir = vec3(-0.5, -0.72, -0.5).normalize();
        let dim = 1.0 - 0.88 * self.e.gloom();
        (f.env.sun_color, f.env.ambient) = (f.env.sun_color * dim, f.env.ambient * dim);
        f.draws.push(Draw { tint: Vec3::splat(dim).extend(1.0), ..Draw::new(self.ground, Mat4::IDENTITY) });
        self.e.draw(&mut f);
        // Where she stands.
        f.particles.push(Particle { pos: self.player, size: 0.25, rot: 0.0, color: vec4(0.3, 0.5, 1.0, 0.9), sprite: Sprite::Beam, additive: false, stretch: Vec3::Y * 1.7 });
        let tex = self.gpu.offscreen();
        self.r.render(&self.gpu, &tex.create_view(&Default::default()), &f);
        self.gpu.save_png(&tex, &self.out.join(format!("{name}.png"))).unwrap();
    }
}

/// Every act of the jaguar at the moments that matter.
#[test]
#[ignore = "writes pictures"]
fn acts() {
    let pillars = [vec3(-6.5, 0.0, -5.5), vec3(-8.0, 0.0, 5.0)];
    let mut s = Stage::new(&[Spawn { kind: SpawnKind::Jaguar, pos: vec3(0.0, 0.0, 3.0), yaw: std::f32::consts::PI, zone: 1 }], &pillars);
    let only = var("STUDIO_ONLY").unwrap_or_default();
    s.shot("act_00_asleep", vec3(0.0, 1.2, 2.0), 2.5, 0.35, 9.5);
    s.shot("pillar", pillars[0] + Vec3::Y * 2.6, 0.5, 0.1, 8.5);
    s.step(vec![Event::Trigger(1)]);
    s.run(2.4);
    s.shot("act_01_roar", vec3(0.0, 1.8, 2.0), 2.5, 0.12, 9.0);
    s.run(2.2);
    let set = [
        ("prowl", 1, Act::Prowl, vec3(0.0, 0.0, 4.0), &[1.0f32][..]),
        ("pounce", 1, Act::Pounce, vec3(0.0, 0.0, 4.5), &[0.5, 1.05, 1.5]),
        ("claws", 1, Act::Claws, vec3(0.0, 0.0, -0.4), &[0.55, 0.80]),
        ("tail", 1, Act::Tail, vec3(0.0, 0.0, 4.0), &[0.55, 0.88]),
        ("down", 1, Act::Down, vec3(0.0, 0.0, 0.5), &[1.4]),
        ("surge", 2, Act::Surge, vec3(0.0, 0.0, 5.0), &[0.9, 1.55, 1.95]),
        ("brace", 2, Act::Brace, vec3(0.0, 0.0, 6.0), &[1.0]),
        ("charge", 2, Act::Charge, vec3(0.0, 0.0, 8.0), &[0.35]),
        ("hide", 3, Act::Hide, vec3(0.0, 0.0, 12.0), &[2.0]),
        ("reared", 3, Act::Reared, vec3(0.0, 0.0, 1.5), &[1.2]),
        ("dying", 3, Act::Dying, vec3(0.0, 0.0, 2.0), &[1.0, 2.7, 3.75, 5.3, 7.4, 9.0]),
    ];
    for (n, (name, phase, act, at, times)) in set.into_iter().enumerate() {
        if !only.is_empty() && !only.split(',').any(|o| o == name) {
            continue;
        }
        let player = s.player;
        let b = s.e.jaguar.as_mut().unwrap();
        (b.pos, b.yaw, b.phase, b.mode, b.t) = (at, if act == Act::Tail { 0.0 } else { dir_yaw(player - at) }, phase, Act::Prowl, -9.0);
        // Settle there first.
        b.settle();
        let b = s.e.jaguar.as_mut().unwrap();
        (b.mode, b.t) = (act, 0.0);
        if act == Act::Brace || act == Act::Pounce { b.aim_at(player) }
        let mut before = 0.0;
        for (k, t) in times.iter().enumerate() {
            s.run(t - before);
            before = *t;
            let b = s.e.jaguar.as_ref().unwrap();
            let (pos, far) = b.spirit.as_ref().map_or((b.pos + Vec3::Y * 1.3, 9.5), |x| (x.pos + Vec3::Y * 0.5, 4.2));
            let side = if matches!(act, Act::Surge | Act::Brace | Act::Charge) { (2.2, 0.55) } else { (2.25, 0.22) };
            s.shot(&format!("act_{:02}_{name}_{k}", n + 2), pos, side.0, side.1, far);
        }
    }
    assert!(s.e.jaguar.as_ref().unwrap().rig.len() == extra::COUNT && jaguar::CHUNKS > 0);
}

/// A pillar from the blow to the dust.
#[test]
#[ignore = "writes pictures"]
fn ruin() {
    let pillar = vec3(0.0, 0.0, -1.5);
    let mut s = Stage::new(&[Spawn { kind: SpawnKind::Jaguar, pos: vec3(0.0, 0.0, 8.0), yaw: std::f32::consts::PI, zone: 1 }], &[pillar]);
    s.step(vec![Event::Trigger(1)]);
    s.run(4.6);
    let player = s.player;
    let b = s.e.jaguar.as_mut().unwrap();
    (b.pos, b.yaw, b.phase, b.mode, b.t) = (vec3(0.0, 0.0, 9.0), std::f32::consts::PI, 2, Act::Brace, 0.0);
    b.settle();
    b.aim_at(player);
    for _ in 0..600 {
        if s.e.rubble() != 0 {
            break;
        }
        s.step(vec![]);
    }
    assert_eq!(s.e.rubble(), 1, "it missed the pillar");
    let mut before = 0.0;
    for (k, t) in [0.05f32, 0.4, 0.8, 1.3, 2.4, 4.2, 6.0].into_iter().enumerate() {
        s.run(t - before);
        before = t;
        s.shot(&format!("ruin_{k}"), pillar + Vec3::Y * 1.4, 2.0, 0.30, 11.5);
    }
}

/// Cubs and warriors, at rest and at work.
#[test]
#[ignore = "writes pictures"]
fn company() {
    let cast = [(SpawnKind::Warrior, -1.2), (SpawnKind::Warrior, 1.2), (SpawnKind::Cub, -2.9), (SpawnKind::Cub, 2.9)];
    let spawns: Vec<Spawn> = cast.iter().map(|(kind, x)| Spawn { kind: *kind, pos: vec3(*x, 0.0, 0.0), yaw: std::f32::consts::PI, zone: 1 }).collect();
    let mut s = Stage::new(&spawns, &[]);
    s.player = vec3(0.0, 0.0, -14.0);
    s.shot("pack_00_asleep", vec3(0.0, 0.8, 0.0), std::f32::consts::PI, 0.2, 6.5);
    s.step(vec![Event::Trigger(1)]);
    s.run(1.3);
    for (view, yaw, high) in [("front", 3.0f32, 0.12f32), ("side", 1.7, 0.1), ("rear", 0.2, 0.25)] {
        s.shot(&format!("pack_01_{view}"), vec3(0.0, 1.0, s.e.guardians[0].pos.z), yaw, high, 6.0);
    }
    for (n, name) in [(0, "jaguar"), (1, "eagle"), (2, "cub")] {
        let g = &s.e.guardians[n];
        let (at, yaw) = (g.pos, g.yaw);
        let (up, far) = if n == 2 { (0.5, 1.9) } else { (1.25, 2.9) };
        s.shot(&format!("pack_02_{name}_front"), at + Vec3::Y * up, yaw + 0.45, 0.05, far);
        s.shot(&format!("pack_02_{name}_back"), at + Vec3::Y * up, yaw + 2.6, 0.2, far);
    }
    s.player = vec3(0.0, 0.0, -1.5);
    for k in 0..8 {
        s.run(0.45);
        s.shot(&format!("pack_03_fight_{k}"), vec3(0.0, 0.9, 0.0), 2.3, 0.45, 8.0);
    }
}
