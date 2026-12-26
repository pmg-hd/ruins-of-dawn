//! Portraits of Kaia with the real renderer, to judge model, materials and physics without the rest of the game:
//! `KAIA_DEMO=directory cargo test --lib character::demo`. Without the variable it is a plain smoke test.
//! `KAIA_SHOTS=face,back` picks some of the shots; `KAIA_LIGHT` is where the sun stands (degrees to her left, 180 = behind her),
//! `shade` or `temple`.
use super::Kaia;
use crate::{gpu::Gpu, render::{Quality, Renderer}, types::*};
use std::path::Path;

/// (name, eye, target, seconds of simulation before the shot, motion)
const SHOTS: [(&str, Vec3, Vec3, f32, Motion); 16] = [
    ("front", vec3(0.0, 1.05, 3.9), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("back", vec3(-1.0, 1.25, -3.8), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("side", vec3(3.9, 1.05, 0.4), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("quarter", vec3(2.0, 1.4, 3.2), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("face", vec3(0.0, 1.56, 0.95), vec3(0.0, 1.535, 0.0), 1.0, Motion::Stand),
    ("face_side", vec3(0.62, 1.58, 0.75), vec3(0.0, 1.535, 0.0), 1.0, Motion::Stand),
    ("eyes", vec3(0.0, 1.55, 0.86), vec3(0.0, 1.54, 0.3), 1.0, Motion::Stand),
    ("smile", vec3(-0.3, 1.56, 0.95), vec3(0.0, 1.535, 0.0), 1.0, Motion::Smile),
    ("shoulder", vec3(0.9, 1.75, 1.0), vec3(0.05, 1.34, 0.0), 1.0, Motion::Stand),
    ("waist", vec3(1.0, 1.1, 1.5), vec3(0.0, 0.92, 0.0), 1.0, Motion::Stand),
    ("nape", vec3(-0.35, 1.85, -1.15), vec3(0.0, 1.48, 0.0), 1.0, Motion::Stand),
    ("boots", vec3(0.7, 0.6, 1.3), vec3(0.0, 0.24, 0.0), 1.0, Motion::Stand),
    ("run_back", vec3(-1.2, 1.5, -3.6), vec3(0.0, 0.9, 0.0), 1.52, Motion::Run),
    ("run_side", vec3(3.8, 1.2, 0.8), vec3(0.0, 0.87, 0.0), 1.36, Motion::Run),
    ("turn", vec3(0.6, 1.3, -3.8), vec3(0.0, 0.9, 0.0), 1.14, Motion::Turn),
    ("fall", vec3(2.6, 0.6, -2.8), vec3(0.0, 0.95, 0.0), 0.6, Motion::Fall),
];

#[derive(Clone, Copy, PartialEq)]
enum Motion {
    Stand,
    Smile,
    Run,
    Turn,
    Fall,
}

fn bone(name: &str) -> usize {
    BONE_NAMES.iter().position(|b| *b == name).unwrap()
}

fn pose(motion: Motion, t: f32) -> Pose {
    let mut p = Pose::default();
    let mut set = |name: &str, x: f32, y: f32, z: f32| p.rot[bone(name)] = Quat::from_euler(glam::EulerRot::YXZ, y, x, z);
    set("leftUpperArm", 0.0, 0.0, -1.22);
    set("rightUpperArm", 0.0, 0.0, 1.22);
    set("leftLowerArm", 0.0, -0.25, 0.0);
    set("rightLowerArm", 0.0, 0.25, 0.0);
    match motion {
        Motion::Stand | Motion::Smile | Motion::Turn => {
            set("rightUpperLeg", -0.06, 0.0, -0.05);
            set("leftUpperLeg", 0.04, 0.1, 0.05);
        }
        Motion::Run => {
            let s = (t * 11.0).sin();
            set("spine", 0.16, 0.0, 0.0);
            set("leftUpperLeg", -0.9 * s, 0.0, 0.0);
            set("rightUpperLeg", 0.9 * s, 0.0, 0.0);
            set("leftLowerLeg", 0.6 + 0.5 * s, 0.0, 0.0);
            set("rightLowerLeg", 0.6 - 0.5 * s, 0.0, 0.0);
            set("leftUpperArm", 0.7 * s, 0.0, -1.15);
            set("rightUpperArm", -0.7 * s, 0.0, 1.15);
            set("leftLowerArm", 0.0, -1.3, 0.0);
            set("rightLowerArm", 0.0, 1.3, 0.0);
        }
        Motion::Fall => {
            set("spine", 0.2, 0.0, 0.0);
            set("leftUpperLeg", -0.7, 0.0, 0.0);
            set("leftLowerLeg", 1.1, 0.0, 0.0);
            set("rightLowerLeg", 0.5, 0.0, 0.0);
            set("leftUpperArm", 0.0, 0.0, 0.3);
            set("rightUpperArm", 0.0, 0.0, -0.1);
        }
    }
    p
}

/// Root transform; the camera follows the position.
fn root(motion: Motion, t: f32) -> (Vec3, Quat) {
    match motion {
        Motion::Stand | Motion::Smile => (Vec3::ZERO, Quat::IDENTITY),
        Motion::Run => (vec3(0.0, 0.0, 6.0 * t), Quat::IDENTITY),
        Motion::Turn => (Vec3::ZERO, Quat::from_rotation_y(((t - 1.0) * 9.0).clamp(0.0, 3.1))),
        Motion::Fall => (vec3(0.0, 6.0 * t - 9.0 * t * t + 4.0, 3.0 * t), Quat::IDENTITY),
    }
}

/// Sun, sky and lamps around her. In the shade a canopy hangs over her.
fn light(frame: &mut Frame, canopy: MeshId, name: &str) {
    let overhead = Draw::new(canopy, Mat4::from_translation(vec3(0.0, 7.0, frame.player_pos.z)));
    match name {
        "shade" => frame.draws.push(overhead),
        "temple" => {
            frame.env = crate::world::level::sky::environment(Default::default(), vec3(0.0, 20.0, 240.0));
            frame.draws.push(overhead);
            for x in [-3.2, 3.2] {
                let pos = frame.player_pos + vec3(x, 1.4, 1.6);
                frame.lights.push(PointLight { pos, color: vec3(1.0, 0.7, 0.4) * 1.05, radius: 8.0 });
            }
        }
        _ => {
            let azimuth = name.parse::<f32>().unwrap_or(34.0).to_radians();
            frame.env.sun_dir = -(yaw_dir(azimuth) * 0.8 + Vec3::Y * 0.6);
        }
    }
}

fn ground(gpu: &Gpu, r: &mut Renderer) -> MeshId {
    let mat = r.add_material(gpu, &Material { color: vec4(0.55, 0.66, 0.45, 1.0), double_sided: true, ..Default::default() });
    let corner = |x: f32, z: f32| Vertex { pos: [x * 60.0, 0.0, z * 60.0], normal: [0.0, 1.0, 0.0], uv: [0.0; 2], color: [255, 255, 255, 0] };
    let verts = vec![corner(-1.0, -1.0), corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0)];
    r.add_mesh(gpu, &MeshData { verts, indices: vec![0, 1, 2, 0, 2, 3], parts: vec![Part { start: 0, count: 6, mat }] })
}

#[test]
fn renders_portraits() {
    let out = std::env::var("KAIA_DEMO").ok();
    let only = std::env::var("KAIA_SHOTS").unwrap_or_default();
    let sun = std::env::var("KAIA_LIGHT").unwrap_or_default();
    let size = if out.is_some() { (620, 900) } else { (64, 96) };
    let Ok(gpu) = Gpu::new(None, size) else { return eprintln!("no GPU: skipped") };
    let mut r = Renderer::new(&gpu, Quality::High);
    let mut kaia = Kaia::new(&gpu, &mut r);
    let floor = ground(&gpu, &mut r);
    let count = if out.is_some() { SHOTS.len() } else { 1 };
    for (name, eye, target, seconds, motion) in SHOTS.into_iter().take(count) {
        if !only.is_empty() && !only.split(',').any(|o| o == name) {
            continue;
        }
        kaia.reset_physics();
        let smile = Face { fun: 0.8, mouth_a: 0.25, ..Default::default() };
        let face = if motion == Motion::Smile { smile } else { Face::default() };
        let steps = (seconds * 60.0) as u32;
        for n in 0..=steps {
            let t = n as f32 / 60.0;
            let (pos, rot) = root(motion, t);
            kaia.update(1.0 / 60.0, pos, rot, &pose(motion, t), &face, vec3(1.2, 0.0, 0.4));
        }
        let (pos, _) = root(motion, seconds);
        let mut frame = Frame { player_pos: pos, ..Default::default() };
        light(&mut frame, floor, &sun);
        frame.camera = Camera { eye: eye + pos, target: target + pos, fov_y: 0.46, ..Default::default() };
        frame.draws.push(Draw::new(floor, Mat4::IDENTITY));
        frame.skinned.push(kaia.draw(0.0));
        let tex = gpu.offscreen();
        r.render(&gpu, &tex.create_view(&Default::default()), &frame);
        if let Some(dir) = &out {
            gpu.save_png(&tex, &Path::new(dir).join(format!("{name}.png"))).unwrap();
        }
    }
}
