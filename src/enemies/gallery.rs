//! Renders staged fights to judge the look without a level:
//! `GALLERY=out.png GALLERY_SCENE=lineup GALLERY_TIME=3.0 cargo test --lib enemies::gallery -- --nocapture`.
//! Without the variable it is a smoke test of the drawing code.
use super::*;
use crate::{
    anim::Animator, camera::CameraRig, character::Kaia, combat::Combat, game::STEP, particles::Particles, player::Player, render::Quality, world::physics::Surface,
};
use std::path::Path;

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
fn number(name: &str, default: f32) -> f32 {
    var(name).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn floor(gpu: &Gpu, r: &mut Renderer) -> MeshId {
    let mat = r.add_material(gpu, &Material { color: vec4(0.72, 0.70, 0.62, 1.0), ..Default::default() });
    let mut m = MeshData::default();
    for x in -10..10i32 {
        for z in -10..10i32 {
            let base = m.verts.len() as u32;
            let c = if (x + z) % 2 == 0 { 235 } else { 215 };
            for (dx, dz) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                let pos = [(x + dx) as f32 * 3.0, 0.0, (z + dz) as f32 * 3.0];
                m.verts.push(Vertex { pos, normal: [0.0, 1.0, 0.0], uv: [dx as f32, dz as f32], color: [c, c, c, 0] });
            }
            m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    r.add_mesh(gpu, &m)
}

fn cast(scene: &str) -> Vec<Spawn> {
    let at = |kind, x, z| Spawn { kind, pos: vec3(x, 0.0, z), yaw: std::f32::consts::PI, zone: 1 };
    match scene {
        "sentinel" => vec![at(SpawnKind::Sentinel, 0.0, 5.0)],
        "archer" => vec![at(SpawnKind::Archer, 0.0, 9.0)],
        "brute" => vec![at(SpawnKind::Brute, 0.0, 6.0)],
        "colossus" => vec![at(SpawnKind::Colossus, 0.0, 11.0)],
        _ => vec![at(SpawnKind::Sentinel, 3.0, 5.0), at(SpawnKind::Archer, 0.0, 9.0), at(SpawnKind::Brute, -3.0, 7.0)],
    }
}

/// From phase 3 on, tears the plates open; `GALLERY_PHASE=4` also destroys the heart.
fn finish(e: &mut Enemies, phase: u8, ph: &Physics, ev: &mut Vec<Event>) {
    let Some((mode, t)) = e.boss.as_ref().map(|b| (b.mode, b.t)) else { return };
    if phase >= 3 && mode == colossus::Mode::Overload && t > 1.6 {
        e.yank(ph, ev);
    }
    if phase >= 4 && mode == colossus::Mode::Exposed && t > 1.2 {
        ev.extend(e.targets().iter().map(|t| Event::HitEnemy { id: t.id, amount: 5000.0, at: t.pos, dir: Vec3::Z }));
    }
}

/// Feeds scripted input to `Combat` and copies the result into the animation, as `Player` does.
fn stage(act: &str, n: u32, c: &mut Combat, p: &mut Player, e: &mut Enemies, ph: &Physics, ev: &mut Vec<Event>) {
    let on = |held: bool| Btn { held, pressed: held && n % 24 == 1, released: false };
    let i = Input { aim: on(matches!(act, "aim" | "fire")), fire: on(act == "fire"), melee: on(act == "melee"), ..Default::default() };
    let cam = Camera { eye: p.pos + vec3(-0.5, 1.6, -3.0), target: p.pos + vec3(0.0, 1.4, 3.0), ..Default::default() };
    c.update(STEP, &i, p, &cam, e, ph, ev);
    p.rope = (act == "rope" && n > 5).then_some(vec3(0.0, 7.0, 5.0));
    let t = if p.anim.state == p.state { p.anim.t + STEP } else { 0.0 };
    p.anim = AnimInput { state: p.state, t, aim: c.aim, look_at: c.aim, combo: p.anim.combo, fired: c.fired, ..Default::default() };
}

#[test]
fn renders_a_fight() {
    let Ok(gpu) = Gpu::new(None, (960, 540)) else { return };
    let mut r = Renderer::new(&gpu, Quality::High);
    let ground = floor(&gpu, &mut r);
    let mut ph = Physics::new();
    ph.add_box(vec3(0.0, -1.0, 0.0), vec3(30.0, 1.0, 30.0), Quat::IDENTITY, Surface::Stone);
    ph.step(STEP);
    let scene = var("GALLERY_SCENE").unwrap_or_default();
    let mut e = Enemies::new(&gpu, &mut r);
    e.populate(&cast(&scene));
    let (mut combat, mut kaia, mut player) = (Combat::new(&gpu, &mut r), Kaia::new(&gpu, &mut r), Player::new(Vec3::ZERO, 0.0));
    let mut anim = Animator::new();
    // `GALLERY_PLAYER` = aim, fire, melee or rope drives Kaia without the controller.
    let act = var("GALLERY_PLAYER").unwrap_or_default();
    let mut sparks = Particles::default();

    let steps = (number("GALLERY_TIME", 0.5) / STEP) as u32;
    let every = number("GALLERY_EVERY", 0.0) as u32;
    let wake = number("GALLERY_WAKE", 0.0) as u32;
    let shot = var("GALLERY");
    let mut hits = vec![];
    let phase = number("GALLERY_PHASE", 1.0) as u8;
    for n in 0..=steps {
        let mut ev = if n == wake { vec![Event::Trigger(1)] } else { vec![] };
        if e.boss.as_ref().is_some_and(|b| b.phase < phase && b.mode == colossus::Mode::Stalk) {
            for t in e.targets() {
                ev.push(Event::HitEnemy { id: t.id, amount: 5000.0, at: t.pos, dir: Vec3::Z });
            }
        }
        finish(&mut e, phase, &ph, &mut ev);
        e.simulate(STEP, player.pos, Some((Vec3::ZERO, 20.0)), &ph, &mut ev);
        stage(&act, n, &mut combat, &mut player, &mut e, &ph, &mut ev);
        anim.update(STEP, player.pos, player.rot(), &player.anim);
        kaia.update(STEP, player.pos, player.rot(), &anim.pose, &anim.face, Vec3::ZERO);
        sparks.update(STEP);
        for x in &ev {
            match x {
                Event::Burst(b, p, d) => sparks.burst(*b, *p, *d),
                Event::HurtPlayer { .. } => hits.push(n),
                _ => {}
            }
        }
        let last = n == steps;
        if let Some(path) = shot.as_deref().map(Path::new).filter(|_| last || every > 0 && n % every == 0) {
            let mut f = Frame { time: n as f32 * STEP, ..Default::default() };
            let rig = CameraRig::new(0.0);
            let (eye, target) = (vec3(number("EX", 1.2), number("EY", 2.0), number("EZ", -3.6)), vec3(number("TX", 0.0), number("TY", 1.4), number("TZ", 5.0)));
            f.camera = Camera { eye, target, fov_y: number("FOV", 0.9), ..rig.cam };
            f.draws.push(Draw::new(ground, Mat4::IDENTITY));
            e.draw(&mut f);
            combat.draw(&kaia, &player, &mut f);
            f.skinned.push(kaia.draw(0.0));
            sparks.draw(&mut f);
            let tex = gpu.offscreen();
            r.render(&gpu, &tex.create_view(&Default::default()), &f);
            let name = if last { path.to_owned() } else { path.with_file_name(format!("{}_{n:04}.png", path.file_stem().unwrap_or_default().to_string_lossy())) };
            gpu.save_png(&tex, &name).expect("save");
        }
    }
    if shot.is_some() {
        println!("hits at {hits:?}, boss {:?}", e.boss());
    }
    let mut f = Frame::default();
    e.draw(&mut f);
    combat.draw(&kaia, &player, &mut f);
    assert!(f.draws.len() >= 4, "at least the pistols and the grapple");
}
