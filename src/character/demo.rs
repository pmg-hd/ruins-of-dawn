//! Portraits of Kaia with the real renderer, to judge model, materials and physics without the rest of the game:
//! `KAIA_DEMO=directory cargo test --lib character::demo`. Without the variable it is a plain smoke test.
//! `KAIA_SHOTS=face,back` picks some of the shots; `KAIA_LIGHT` is where the sun stands (degrees to her left, 180 = behind her),
//! `shade`, `temple` or `studio`. Set `KAIA_GEAR` to include the combat attachments,
//! and `KAIA_STIFF` to turn off the physics of her body.
//! `view0`, `view45`, ..., `view315` form a turnaround, and `head0` to `head315` one of her head. `neutral` through `determined` exercise the expression sheet.
use super::Kaia;
use crate::{anim::Animator, combat::Move};
use crate::{gpu::Gpu, render::{Quality, Renderer}, types::*};
use std::path::Path;

/// (name, eye, target, seconds of simulation before the shot, motion)
const SHOTS: &[(&str, Vec3, Vec3, f32, Motion)] = &[
    ("front", vec3(0.0, 1.05, 3.9), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("back", vec3(-1.0, 1.25, -3.8), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("side", vec3(3.9, 1.05, 0.4), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("quarter", vec3(2.0, 1.4, 3.2), vec3(0.0, 0.87, 0.0), 1.0, Motion::Stand),
    ("face", vec3(0.0, 1.56, 0.95), vec3(0.0, 1.535, 0.0), 1.0, Motion::Stand),
    ("face_side", vec3(0.62, 1.58, 0.75), vec3(0.0, 1.535, 0.0), 1.0, Motion::Stand),
    ("profile", vec3(0.97, 1.56, 0.05), vec3(0.0, 1.535, 0.03), 1.0, Motion::Stand),
    ("eyes", vec3(0.0, 1.55, 0.86), vec3(0.0, 1.54, 0.3), 1.0, Motion::Stand),
    ("shoulder", vec3(0.9, 1.75, 1.0), vec3(0.05, 1.34, 0.0), 1.0, Motion::Stand),
    ("throat", vec3(0.0, 1.50, 1.45), vec3(0.0, 1.385, 0.0), 1.0, Motion::Stand),
    ("throat_side", vec3(0.95, 1.56, 1.07), vec3(0.0, 1.385, 0.0), 1.0, Motion::Stand),
    ("throat_back", vec3(-0.5, 1.60, -1.40), vec3(0.0, 1.40, 0.0), 1.0, Motion::Stand),
    ("throat_run", vec3(0.55, 1.50, 1.35), vec3(0.0, 1.38, 0.05), 1.43, Motion::Run),
    ("throat_hang", vec3(0.75, 1.65, 1.2), vec3(0.0, 1.50, 0.0), 1.0, Motion::Play(MoveState::LedgeHang)),
    ("throat_kick", vec3(-1.3, 1.60, 1.9), vec3(0.0, 1.30, 0.1), 0.20, Motion::Play(MoveState::AirKick)),
    ("waist", vec3(1.0, 1.1, 1.5), vec3(0.0, 0.92, 0.0), 1.0, Motion::Stand),
    ("nape", vec3(-0.35, 1.85, -1.15), vec3(0.0, 1.48, 0.0), 1.0, Motion::Stand),
    ("boots", vec3(0.7, 0.6, 1.3), vec3(0.0, 0.24, 0.0), 1.0, Motion::Stand),
    ("run_back", vec3(-1.2, 1.5, -3.6), vec3(0.0, 0.9, 0.0), 1.52, Motion::Run),
    ("run_side", vec3(3.8, 1.2, 0.8), vec3(0.0, 0.87, 0.0), 1.36, Motion::Run),
    ("turn", vec3(0.6, 1.3, -3.8), vec3(0.0, 0.9, 0.0), 1.14, Motion::Turn),
    ("fall", vec3(2.6, 0.6, -2.8), vec3(0.0, 0.95, 0.0), 0.6, Motion::Fall),
    // Soft parts at their lowest after a landing, and on their way back up.
    ("land", vec3(1.25, 1.35, 1.75), vec3(0.0, 1.13, 0.0), 0.583, Motion::Land),
    ("land_side", vec3(2.2, 1.2, 0.15), vec3(0.0, 1.07, 0.0), 0.583, Motion::Land),
    ("land_up", vec3(2.2, 1.2, 0.15), vec3(0.0, 1.07, 0.0), 0.733, Motion::Land),
    ("land_back", vec3(0.95, 1.15, -1.95), vec3(0.0, 0.98, 0.0), 0.55, Motion::Land),
    ("bind", vec3(0.0, 1.2, 4.65), vec3(0.0, 0.90, 0.0), 1.0, Motion::Bind),
    ("idle", vec3(0.0, 1.15, 4.1), vec3(0.0, 0.9, 0.0), 1.85, Motion::Play(MoveState::Ground)),
    ("wade", vec3(0.0, 1.15, 4.1), vec3(0.0, 0.9, 0.0), 1.85, Motion::Play(MoveState::Ground)),
    ("wet", vec3(0.0, 1.15, 4.1), vec3(0.0, 0.9, 0.0), 1.85, Motion::Play(MoveState::Ground)),
    ("wet_back", vec3(0.0, 1.18, -4.1), vec3(0.0, 0.9, 0.0), 1.85, Motion::Play(MoveState::Ground)),
    ("wet_tail", vec3(-0.9, 1.5, -1.9), vec3(0.0, 1.38, -0.1), 1.85, Motion::Play(MoveState::Ground)),
    ("wet_run", vec3(-3.0, 1.4, -2.9), vec3(0.0, 0.89, 0.0), 1.4, Motion::Run),
    ("dry_tail", vec3(-0.9, 1.5, -1.9), vec3(0.0, 1.38, -0.1), 1.85, Motion::Play(MoveState::Ground)),
    ("idle_back", vec3(0.0, 1.18, -4.1), vec3(0.0, 0.9, 0.0), 1.85, Motion::Play(MoveState::Ground)),
    ("hang", vec3(2.4, 1.23, -3.9), vec3(0.0, 1.0, 0.0), 2.0, Motion::Play(MoveState::LedgeHang)),
    ("hang_front", vec3(1.1, 1.39, 2.45), vec3(0.0, 1.36, 0.0), 1.0, Motion::Play(MoveState::LedgeHang)),
    ("sprint", vec3(-3.0, 1.4, -2.9), vec3(0.0, 0.89, 0.0), 1.4, Motion::Run),
    ("aim", vec3(-1.7, 1.48, 1.45), vec3(0.0, 1.29, 0.0), 1.3, Motion::Aim),
    ("left", vec3(1.3, 1.07, 0.35), vec3(0.0, 0.88, 0.0), 1.0, Motion::Stand),
    ("right", vec3(-1.3, 1.07, 0.35), vec3(0.0, 0.88, 0.0), 1.0, Motion::Stand),
    ("chamber", vec3(-3.5, 1.25, 1.7), vec3(0.0, 0.88, 0.0), 0.14, Motion::Play(MoveState::Melee)),
    ("attack", vec3(-1.7, 1.17, 3.7), vec3(0.0, 0.88, 0.0), 0.24, Motion::Play(MoveState::Melee)),
    ("roundhouse", vec3(2.8, 1.26, 3.04), vec3(0.0, 0.88, 0.0), 0.23, Motion::Play(MoveState::Melee)),
    ("spin", vec3(-2.8, 1.26, 3.1), vec3(0.0, 0.88, 0.0), 0.40, Motion::Play(MoveState::Melee)),
    ("spin_side", vec3(3.9, 1.26, -0.5), vec3(0.0, 0.88, 0.0), 0.40, Motion::Play(MoveState::Melee)),
    ("spin_back", vec3(0.3, 1.26, -3.9), vec3(0.0, 0.88, 0.0), 0.40, Motion::Play(MoveState::Melee)),
    ("slide", vec3(-2.2, 1.51, 3.85), vec3(0.0, 0.44, 0.33), 0.24, Motion::Play(MoveState::Slide)),
    ("slide_side", vec3(6.2, 0.93, 0.09), vec3(0.0, 0.44, 0.14), 0.24, Motion::Play(MoveState::Slide)),
    ("guard", vec3(1.27, 1.56, 3.72), vec3(0.0, 0.85, 0.0), 0.16, Motion::Play(MoveState::Guard)),
    ("guard_side", vec3(3.90, 1.53, 0.4), vec3(0.0, 0.85, 0.0), 0.28, Motion::Play(MoveState::Guard)),
    ("counter", vec3(-2.74, 1.42, 3.25), vec3(0.0, 0.87, 0.30), 0.18, Motion::Play(MoveState::Melee)),
    ("counter_side", vec3(-4.55, 1.29, 0.0), vec3(0.0, 0.87, 0.21), 0.18, Motion::Play(MoveState::Melee)),
    ("air_kick", vec3(-3.25, 1.59, 3.47), vec3(0.0, 0.95, 0.28), 0.20, Motion::Play(MoveState::AirKick)),
    ("air_side", vec3(5.66, 1.10, 0.02), vec3(0.0, 0.95, 0.22), 0.20, Motion::Play(MoveState::AirKick)),
    ("victory", vec3(0.1, 1.66, 1.32), vec3(0.0, 1.51, 0.0), 3.6, Motion::Play(MoveState::Victory)),
    ("think_side", vec3(-1.45, 1.48, 0.21), vec3(0.0, 1.39, 0.0), 1.2, Motion::Play(MoveState::Ground)),
    ("think_alt", vec3(1.45, 1.48, 0.21), vec3(0.0, 1.39, 0.0), 2.2, Motion::Play(MoveState::Ground)),
];

#[derive(Clone, Copy, PartialEq)]
enum Motion {
    Stand,
    Expression,
    Run,
    Turn,
    Fall,
    /// From a jump, at half a second.
    Land,
    Bind,
    Aim,
    Play(MoveState),
    Blow(Move),
}

fn bone(name: &str) -> usize {
    BONE_NAMES.iter().position(|b| *b == name).unwrap()
}

fn pose(motion: Motion) -> Pose {
    let mut p = Pose::default();
    if motion == Motion::Bind { return p; }
    let mut set = |name: &str, x: f32, y: f32, z: f32| p.rot[bone(name)] = Quat::from_euler(glam::EulerRot::YXZ, y, x, z);
    set("leftUpperArm", 0.0, 0.0, -1.22);
    set("rightUpperArm", 0.0, 0.0, 1.22);
    set("leftLowerArm", 0.0, -0.25, 0.0);
    set("rightLowerArm", 0.0, 0.25, 0.0);
    match motion {
        Motion::Stand | Motion::Expression | Motion::Turn | Motion::Land => {
            set("rightUpperLeg", -0.06, 0.0, -0.05);
            set("leftUpperLeg", 0.04, 0.1, 0.05);
        }
        _ => unreachable!(),
    }
    p
}

/// Root transform; the camera follows the position.
fn root(motion: Motion, t: f32) -> (Vec3, Quat) {
    match motion {
        Motion::Stand | Motion::Expression | Motion::Bind | Motion::Play(_) | Motion::Blow(_) | Motion::Aim => (Vec3::ZERO, Quat::IDENTITY),
        Motion::Run => (vec3(0.0, 0.0, 6.0 * t), Quat::IDENTITY),
        Motion::Turn => (Vec3::ZERO, Quat::from_rotation_y(((t - 1.0) * 9.0).clamp(0.0, 3.1))),
        Motion::Land => (Vec3::Y * (3.0 - 6.0 * t).max(0.0), Quat::IDENTITY),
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

fn ground(gpu: &Gpu, r: &mut Renderer, studio: bool) -> MeshId {
    let color = if studio { vec4(0.95, 0.95, 1.0, 1.0) } else { vec4(0.55, 0.66, 0.45, 1.0) };
    let shading = if studio { Shading::Unlit } else { Shading::Toon };
    let mat = r.add_material(gpu, &Material { color, shading, double_sided: true, ..Default::default() });
    let corner = |x, y, z| Vertex { pos: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2], color: [255, 255, 255, 0] };
    let z = if studio { -2.5 } else { -60.0 };
    let mut verts = vec![corner(-60.0, 0.0, z), corner(-60.0, 0.0, 60.0), corner(60.0, 0.0, 60.0), corner(60.0, 0.0, z)];
    let mut indices = vec![0, 1, 2, 0, 2, 3];
    if studio {
        // A seamless backdrop that turns with the camera for side-by-side comparisons.
        let (mut a, mut b) = (0, 3);
        for k in 1..=13 {
            let theta = (k as f32 / 12.0).min(1.0) * std::f32::consts::FRAC_PI_2;
            let height = if k == 13 { 12.0 } else { 2.0 * (1.0 - theta.cos()) };
            let next = verts.len() as u32;
            verts.extend([-60.0, 60.0].map(|x| corner(x, height, z - 2.0 * theta.sin())));
            indices.extend([next, a, b, next, b, next + 1]);
            (a, b) = (next, next + 1);
        }
    }
    let parts = vec![Part { start: 0, count: indices.len() as u32, mat }];
    r.add_mesh(gpu, &MeshData { verts, indices, parts })
}

#[test]
fn renders_portraits() {
    let out = std::env::var("KAIA_DEMO").ok();
    let only = std::env::var("KAIA_SHOTS").unwrap_or_default();
    let sun = std::env::var("KAIA_LIGHT").unwrap_or_default();
    let studio = sun == "studio";
    let size = if out.is_none() { (64, 96) } else if studio { (1240, 1800) } else { (620, 900) };
    let Ok(gpu) = Gpu::new(None, size) else { return eprintln!("no GPU: skipped") };
    let mut r = Renderer::new(&gpu, Quality::High);
    let mut kaia = Kaia::new(&gpu, &mut r);
    if let Ok(name)=std::env::var("KAIA_FIT") {
        kaia.wear(&gpu, &mut r, super::Clothes::from_key(&name).expect("outfit key"));
    }
    kaia.soft_body(std::env::var_os("KAIA_STIFF").is_none());
    let floor = ground(&gpu, &mut r, studio);
    let mut gear = std::env::var_os("KAIA_GEAR").map(|_| crate::combat::Combat::new(&gpu, &mut r));
    let rest = Face::default();
    let expressions = [
        ("neutral", rest),
        ("smile", Face { fun: 0.85, ..rest }),
        ("wink", Face { fun: 0.75, wink: 1.0, ..rest }),
        ("blink", Face { blink: 1.0, ..rest }),
        ("surprise", Face { surprised: 0.9, mouth_o: 0.57, ..rest }),
        ("annoyed", Face { angry: 0.95, blink: 0.22, ..rest }),
        ("thoughtful", Face { thoughtful: 0.94, ..rest }),
        ("happy", Face { joy: 1.0, ..rest }),
        ("sad", Face { sorrow: 0.82, blink: 0.17, ..rest }),
        ("determined", Face { angry: 0.65, mouth_a: 0.92, ..rest }),
    ];
    let portraits = expressions.map(|(name, _)| if name == "thoughtful" {
        (name, vec3(-0.18, 1.57, 1.00), vec3(0.0, 1.51, 0.0), 2.15, Motion::Play(MoveState::Ground))
    } else {
        (name, vec3(-0.18, 1.57, 1.00), vec3(0.0, 1.545, 0.0), 1.0, Motion::Expression)
    });
    let views = ["view0", "view45", "view90", "view135", "view180", "view225", "view270", "view315"];
    let turnaround: Vec<_> = views.iter().enumerate().map(|(i, &name)| {
        let eye = yaw_dir(-(i as f32) * std::f32::consts::FRAC_PI_4) * 3.84 + Vec3::Y * 0.98;
        (name, eye, vec3(0.0, 0.875, 0.0), 1.0, Motion::Stand)
    }).collect();
    // The same views as art/kaia/head.png, from far away like a drawing.
    let heads = ["head0", "head45", "head90", "head135", "head180", "head225", "head270", "head315"];
    let heads: Vec<_> = heads.iter().zip(&turnaround).map(|(&name, v)| {
        (name, v.1.with_y(1.53) * vec3(1.5, 1.0, 1.5), vec3(0.0, 1.51, 0.0), 1.0, Motion::Stand)
    }).collect();
    // `KAIA_SHOTS=Jab_side2` is the third of five moments of a blow: before, on the way, contact, after and the end.
    let blows: Vec<(&'static str, Vec3, Vec3, f32, Motion)> = Move::ALL.iter().flat_map(|&m| {
        let b = m.blow();
        let hit = b.beats.first().copied().unwrap_or(b.chain * 0.5);
        let times = [hit * 0.45, hit * 0.8, hit, hit + (b.end - hit) * 0.35, b.end];
        [("side", vec3(4.4, 1.25, 0.9)), ("front", vec3(-1.3, 1.35, 4.3))].into_iter().flat_map(move |(side, eye)| {
            times.into_iter().enumerate().map(move |(k, t)| {
                let name: &'static str = Box::leak(format!("{m:?}_{side}{k}").into_boxed_str());
                (name, eye, vec3(0.0, 0.90, 0.25), t, Motion::Blow(m))
            })
        })
    }).collect();
    let shots = SHOTS.iter().chain(&portraits).chain(&turnaround).chain(&heads).chain(&blows);
    for &(name, eye, target, seconds, motion) in shots.take(if out.is_some() { usize::MAX } else { 1 }) {
        if !only.is_empty() && !only.split(',').any(|o| o == name) {
            continue;
        }
        kaia.reset_physics();
        kaia.look_at(None);
        let mut anim = Animator::new();
        let face = expressions.iter().find(|e| e.0 == name).map_or(rest, |e| e.1);
        if matches!(name, "thoughtful" | "think_side" | "think_alt") {
            anim.preview_thought(name == "think_alt");
        }
        let steps = (seconds * 60.0) as u32;
        for n in 0..=steps {
            let t = n as f32 / 60.0;
            let (pos, rot) = root(motion, t);
            let mut input = AnimInput { t, ..Default::default() };
            match motion {
                Motion::Run => { input.speed = 6.0; input.local_vel = vec2(0.0, 6.0); }
                Motion::Fall => { input.state = MoveState::Fall; input.vy = 6.0 - t * 18.0; }
                Motion::Aim => { input.aim = Some(vec3(-0.7, 1.45, 8.0)); input.look_at = input.aim; }
                Motion::Play(state) => {
                    input.state = state;
                    input.combo = match name { "roundhouse" => Move::Round, "counter" | "counter_side" => Move::Counter, "spin" | "spin_side" | "spin_back" => Move::Heel, _ => Move::Rise } as u8;
                    if state == MoveState::LedgeHang { input.hands = Some([vec3(0.2, 1.95, 0.34), vec3(-0.2, 1.95, 0.34)]); }
                }
                Motion::Blow(m) => {
                    // From the stance that the one before left her in.
                    input.state = if m.sweeping() { MoveState::AirKick } else { MoveState::Melee };
                    input.combo = m as u8;
                }
                _ => {
                    let mut p = pose(motion);
                    p.rot[bone("head")] = face.tilt();
                    kaia.update(1.0 / 60.0, pos, rot, &p, &face, vec3(1.2, 0.0, 0.4));
                    continue;
                }
            }
            anim.update(1.0 / 60.0, pos, rot, &input);
            kaia.hang_at(&input, rot);
            kaia.look_at(input.look_at);
            kaia.update(1.0 / 60.0, pos, rot, &anim.pose, &anim.face, vec3(1.2, 0.0, 0.4));
            if name.starts_with("wet") || name == "wade" {
                let surface = if name == "wade" { 0.89 } else { 1.8 };
                // Photograph her shortly after she steps out of the water.
                let water = (n + 20 < steps).then_some(|p: Vec3| if p.y <= surface { 1.0 } else { 0.0 });
                let _ = kaia.water(1.0 / 60.0, Vec3::X, water);
            }
        }
        let (pos, _) = root(motion, seconds);
        let mut frame = Frame { player_pos: pos, ..Default::default() };
        light(&mut frame, floor, &sun);
        frame.camera = Camera { eye: eye + pos, target: target + pos, fov_y: if name.starts_with("head") { 0.08 } else if target.y < 1.0 && target.y > 0.8 { 0.51 } else { 0.46 }, ..Default::default() };
        let backdrop = if studio {
            let yaw = eye.x.atan2(eye.z);
            frame.env.sun_dir = -(yaw_dir(yaw + 0.55) * 0.8 + Vec3::Y * 0.6);
            frame.env.fog_density = 0.0;
            Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), pos)
        } else { Mat4::IDENTITY };
        frame.draws.push(Draw::new(floor, backdrop));
        frame.skinned.push(kaia.draw(0.0));
        if let Some(combat) = &mut gear {
            combat.armed = anim.armed;
            combat.aim = (motion == Motion::Aim).then_some(vec3(-0.7, 1.45, 8.0));
            combat.draw(&kaia, &crate::player::Player::new(pos, 0.0), &mut frame);
        }
        let tex = gpu.offscreen();
        r.render(&gpu, &tex.create_view(&Default::default()), &frame);
        if let Some(dir) = &out {
            gpu.save_png(&tex, &Path::new(dir).join(format!("{name}.png"))).unwrap();
        }
    }
}

/// The game draws her before the saved clothes are known, and the wardrobe changes them at any time.
#[test]
fn clothes_put_on_later_are_drawn_whole() {
    let Ok(gpu) = Gpu::new(None, (64, 96)) else { return eprintln!("no GPU: skipped") };
    let mut r = Renderer::new(&gpu, Quality::Low);
    let mut kaia = Kaia::new(&gpu, &mut r);
    for name in ["expedition", "winter", "field", "reef", "expedition", "winter+hat"] {
        kaia.wear(&gpu, &mut r, super::Clothes::from_key(name).unwrap());
        kaia.update(1.0 / 60.0, Vec3::ZERO, Quat::IDENTITY, &Pose::default(), &Face::default(), Vec3::ZERO);
        let mut frame = Frame::default();
        frame.skinned.push(kaia.draw(0.0));
        r.render(&gpu, &gpu.offscreen().create_view(&Default::default()), &frame);
        assert!(r.can_draw(kaia.draw(0.0).mesh), "part of {name} is not drawn");
    }
}

#[test]
fn a_change_of_clothes_tells_when_joints_move() {
    use super::Outfit;
    let Ok(gpu) = Gpu::new(None, (64, 96)) else { return eprintln!("no GPU: skipped") };
    let mut r = Renderer::new(&gpu, Quality::High);
    let mut kaia = Kaia::new(&gpu, &mut r);
    let mut wear = |outfit, choker| kaia.wear(&gpu, &mut r, super::Clothes { outfit, hat: false, choker });
    assert!(!wear(Outfit::Expedition, false), "the same joints");
    assert!(wear(Outfit::Expedition, true), "the choker brings its own, in front of the glutes");
    assert!(!wear(Outfit::Expedition, true), "nothing to change");
    assert!(wear(Outfit::Expedition, false));
}

/// The launcher portrait on a transparent background: `KAIA_ICON=art/icon_kaia.png cargo test --lib photo_icon -- --ignored`.
#[test]
#[ignore = "writes the picture for the icons"]
fn photo_icon() {
    let out = std::env::var("KAIA_ICON").expect("KAIA_ICON: file to write");
    const SIDE: u32 = 1536;
    let gpu = Gpu::new(None, (2 * SIDE, 2 * SIDE)).expect("GPU");
    let mut r = Renderer::new(&gpu, Quality::High);
    let mut kaia = Kaia::new(&gpu, &mut r);
    kaia.wear(&gpu, &mut r, super::Clothes::default());
    // Half turned to the viewer, with the head a little to one side and a breeze in her hair.
    let yaw = 30f32.to_radians();
    let eye = yaw_dir(yaw) * 4.0 + Vec3::Y * 1.6;
    let target = Vec3::Y * 1.5 + yaw_dir(yaw + std::f32::consts::FRAC_PI_2) * 0.03;
    let mut p = pose(Motion::Stand);
    p.rot[bone("head")] = Quat::from_euler(glam::EulerRot::YXZ, 0.5, 0.02, 0.07);
    kaia.look_at(Some(eye));
    for _ in 0..90 { kaia.update(1.0 / 60.0, Vec3::ZERO, Quat::IDENTITY, &p, &Face { fun: 1.0, ..Default::default() }, vec3(1.3, 0.0, 0.2)); }
    // Her on two plain walls, and the walls alone: what shows through her is transparent.
    let walls = [0.0, 0.25].map(|x| {
        let mat = r.add_material(&gpu, &Material { color: vec4(x, x, x, 1.0), shading: Shading::Unlit, double_sided: true, ..Default::default() });
        let corner = |x, y| Vertex { pos: [x, y, -9.0], normal: [0.0, 0.0, 1.0], uv: [0.0; 2], color: [255, 255, 255, 0] };
        let verts = vec![corner(-20.0, -20.0), corner(20.0, -20.0), corner(20.0, 20.0), corner(-20.0, 20.0)];
        r.add_mesh(&gpu, &MeshData { verts, indices: vec![0, 1, 2, 0, 2, 3], parts: vec![Part { start: 0, count: 6, mat }] })
    });
    let mut shoot = |wall, her: bool| {
        let mut frame = Frame::default();
        frame.camera = Camera { eye, target, fov_y: 0.175, ..Default::default() };
        frame.env.sun_dir = -(yaw_dir(yaw - 0.9) * 0.8 + Vec3::Y * 0.6);
        frame.env.fog_density = 0.0;
        frame.draws.push(Draw::new(wall, Mat4::from_rotation_y(yaw)));
        if her { frame.skinned.push(kaia.draw(0.0)); }
        let tex = gpu.offscreen();
        r.render(&gpu, &tex.create_view(&Default::default()), &frame);
        gpu.pixels(&tex).unwrap()
    };
    let [dark, light, no_dark, no_light] = [(0, true), (1, true), (0, false), (1, false)].map(|(w, her)| shoot(walls[w], her));
    let mut big = image::RgbaImage::new(2 * SIDE, 2 * SIDE);
    for (i, px) in big.pixels_mut().enumerate() {
        let at = |v: &[u8]| [0, 1, 2].map(|c| v[4 * i + c] as f32);
        let (d, l, nd, nl) = (at(&dark), at(&light), at(&no_dark), at(&no_light));
        let through = (0..3).map(|c| (l[c] - d[c]) / (nl[c] - nd[c])).sum::<f32>() / 3.0;
        // Her glow and her shadow on the wall stay behind.
        *px = if through < 0.1 { image::Rgba([d[0] as u8, d[1] as u8, d[2] as u8, 255]) } else { image::Rgba([0; 4]) };
    }
    // Twice the size, so that the average of four gives a smooth edge.
    let small = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let px = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| big.get_pixel(2 * x + i, 2 * y + j).0);
        let solid = px.iter().filter(|p| p[3] > 0).count() as u32;
        let mean = |c: usize| (px.iter().map(|p| p[c] as u32).sum::<u32>() / solid.max(1)) as u8;
        image::Rgba([mean(0), mean(1), mean(2), (solid * 255 / 4) as u8])
    });
    small.save(out).unwrap();
}
