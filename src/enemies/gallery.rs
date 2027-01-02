//! Renders staged fights to judge the look without a level:
//! `GALLERY=out.png GALLERY_SCENE=lineup GALLERY_TIME=3.0 cargo test --lib enemies::gallery -- --nocapture`.
//! Without the variable it is a smoke test of the drawing code.
use super::{models::{crescent, disc, wave_ring}, *};
use crate::{
    anim::Animator, audio::Audio, camera::CameraRig, character::Kaia, combat::Combat, game::{Game, STEP, view_proj}, input::TouchView, particles::Particles, player::Player,
    render::Quality, ui::Screen, world::physics::Surface,
};
use std::{path::Path, time::Instant};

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
        "thug" => vec![at(SpawnKind::Thug, 0.0, 4.5)],
        "gunner" => vec![at(SpawnKind::Gunner, 0.0, 9.0)],
        "captain" => vec![at(SpawnKind::Captain, 0.0, 6.0)],
        "heel" => vec![at(SpawnKind::Hound, 0.0, 20.0)],
        "hound" => vec![at(SpawnKind::Hound, 0.0, 9.0)],
        "rounds" => [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Captain, SpawnKind::Hound].into_iter().enumerate().map(|(k, kind)| at(kind, -3.0, 2.0 + 2.0 * k as f32)).collect(),
        "raiders" => vec![at(SpawnKind::Thug, -1.6, 2.2), at(SpawnKind::Gunner, 1.6, 2.2), at(SpawnKind::Captain, 0.6, 3.4), at(SpawnKind::Hound, -0.6, 1.8)],
        "colossus" => vec![at(SpawnKind::Colossus, 0.0, 11.0)],
        "simurgh" => vec![Spawn { pos: vec3(0.0, 4.0, 9.0), ..at(SpawnKind::Simurgh, 0.0, 9.0) }],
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
    e.enlist(&gpu, &mut r, &cast(&scene));
    e.populate(&cast(&scene));
    if scene == "rounds" {
        e.watches = (0..4).map(|k| (k, Watch::Round(vec3(9.0, 0.0, 2.0 + k as f32 * 2.0), vec3(-9.0, 0.0, 2.0 + k as f32 * 2.0)))).collect();
        e.populate(&cast(&scene));
    }
    // A dog that turns around all the time, too far away to notice her: with `GALLERY_WAKE=99999`.
    if scene == "heel" {
        e.watches = vec![(0, Watch::Round(vec3(-1.6, 0.0, 20.0), vec3(1.6, 0.0, 21.0)))];
        e.populate(&cast(&scene));
    }
    let (mut combat, mut kaia, mut player) = (Combat::new(&gpu, &mut r), Kaia::new(&gpu, &mut r), Player::new(Vec3::ZERO, 0.0));
    if var("GALLERY_GUN").is_some() {
        player.arms = Arsenal { weapon: Weapon::Blunderbuss, ..Arsenal::won(12) };
    }
    let mut anim = Animator::new();
    // `GALLERY_GUN=1` gives her the blunderbuss, `GALLERY_PLAYER` = aim, fire, melee or rope drives Kaia without the controller.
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
        if n == number("GALLERY_KILL", -1.0) as i32 as u32 {
            ev.extend(e.targets().iter().map(|t| Event::HitEnemy { id: t.id, amount: 5000.0, at: t.pos, dir: Vec3::Z }));
        }
        e.simulate(STEP, player.pos, Some((Vec3::ZERO, 20.0)), &ph, &mut ev);
        stage(&act, n, &mut combat, &mut player, &mut e, &ph, &mut ev);
        anim.long_gun = combat.long(&player);
        anim.update(STEP, player.pos, player.rot(), &player.anim);
        combat.armed = anim.armed;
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

// ---------- Cost of the fight ----------

/// Area of a convex polygon in clip space that ends up on the screen, in screens.
fn on_screen(mut poly: Vec<Vec4>) -> f32 {
    let planes = [Vec4::Z, vec4(1.0, 0.0, 0.0, 1.0), vec4(-1.0, 0.0, 0.0, 1.0), vec4(0.0, 1.0, 0.0, 1.0), vec4(0.0, -1.0, 0.0, 1.0)];
    for n in planes {
        let mut kept = vec![];
        for (i, &a) in poly.iter().enumerate() {
            let b = poly[(i + 1) % poly.len()];
            let (da, db) = (a.dot(n), b.dot(n));
            if da >= 0.0 {
                kept.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                kept.push(a.lerp(b, da / (da - db)));
            }
        }
        poly = kept;
    }
    let p: Vec<Vec2> = poly.iter().map(|c| c.truncate().truncate() / c.w).collect();
    (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>().abs() / 8.0
}

/// Corners of a particle, as the shader places them.
fn corners(p: &Particle, eye: Vec3, right: Vec3, up: Vec3) -> [Vec3; 4] {
    let (x, y) = if p.stretch == Vec3::ZERO {
        ((right * p.rot.cos() + up * p.rot.sin()) * p.size, (up * p.rot.cos() - right * p.rot.sin()) * p.size)
    } else {
        (p.stretch.cross(eye - p.pos).normalize_or_zero() * p.size, p.stretch * 0.5)
    };
    let c = p.pos + p.stretch * 0.5;
    [c - x - y, c + x - y, c + x + y, c - x + y]
}

/// Screens covered by blended surfaces: `[particles, biggest particle, markers and waves]`. Each one costs a pass over all its pixels.
fn overdraw(f: &Frame, m: &Models) -> [f32; 3] {
    let clip = view_proj(&f.camera, 16.0 / 9.0);
    let eye = f.camera.eye;
    let ahead = (f.camera.target - eye).normalize();
    let right = ahead.cross(Vec3::Y).normalize();
    let quads = f.particles.iter().map(|p| on_screen(corners(p, eye, right, right.cross(ahead)).map(|c| clip * c.extend(1.0)).to_vec()));
    let (sum, biggest) = quads.fold((0.0, 0.0f32), |(sum, big), q| (sum + q, big.max(q)));
    let half = std::f32::consts::PI;
    let sheets = [(m.disc, disc(half, MatId(0))), (m.sector, disc(colossus::SWEEP_HALF, MatId(0))), (m.wave, wave_ring(MatId(0))), (m.cut, crescent(MatId(0)))];
    let area = |d: &Draw, g: &MeshData| -> f32 {
        let to = clip * d.xf;
        let corner = |i: &u32| to * Vec3::from(g.verts[*i as usize].pos).extend(1.0);
        g.indices.chunks(3).map(|t| on_screen(t.iter().map(corner).collect())).sum()
    };
    let flat = f.draws.iter().flat_map(|d| sheets.iter().filter(|s| s.0 == d.mesh).map(|s| area(d, &s.1))).sum();
    [sum, biggest, flat]
}

/// Fights the Colossus in the real arena: circles it at that distance, aims and fires, dodges, and opens the plates.
fn fight(g: &mut Game, reach: f32, mut each: impl FnMut(&mut Game, u32, f32, &str) -> bool) {
    let mut audio = Audio::new(None);
    g.ui.screen = Screen::Play;
    let gate = g.world.checkpoints.iter().find(|c| (379.0..382.0).contains(&c.pos.z)).expect("the gate of the arena").id;
    g.warp(gate);
    for n in 0..20000 {
        let state = g.enemies.boss.as_ref().map(|b| (b.phase, b.mode, b.pos));
        let on = |held: bool| Btn { held, pressed: held && n % 24 == 1, released: false };
        let mut i = Input::default();
        let mut name = "over".to_owned();
        if let Some((phase, mode, pos)) = state {
            name = format!("{phase} {mode:?}").split('(').next().unwrap_or_default().to_owned();
            let round = pos + yaw_dir(n as f32 * 0.004) * reach - g.world.boss_center;
            let way = steer::flat(g.world.boss_center + round.clamp_length_max(16.0) - g.player.pos).clamp_length_max(1.0);
            let ahead = yaw_dir(g.cam.yaw);
            i.mv = vec2(way.dot(ahead.cross(Vec3::Y)), way.dot(ahead));
            if mode == colossus::Mode::Dormant {
                i.mv = Vec2::Y;
            } else if mode != colossus::Mode::Gone {
                i.aim = on(true);
                i.fire = on(g.combat.heat < 0.9);
                i.grapple = on(g.combat.prompt.is_some());
                i.dodge = Btn { held: false, pressed: n % 97 == 0, released: false };
            }
        }
        g.player.hp = 1.0;
        let t = Instant::now();
        g.update(STEP + 1e-6, &i, &mut audio);
        if !each(g, n, t.elapsed().as_secs_f32() * 1000.0, &name) {
            return;
        }
    }
}

/// Buffers and textures that exist, without the short-lived ones that carry uploads.
fn resources(gpu: &Gpu) -> usize {
    let report = gpu.device.generate_allocator_report();
    report.map_or(0, |r| r.allocations.iter().filter(|a| !a.name.contains("internal")).count())
}

/// One attack or pause of the boss, with the worst it asked of a single frame.
#[derive(Default)]
struct Stage {
    name: String,
    frame: u32,
    /// Milliseconds: a step of the game, building its frame, handing it to the renderer.
    time: [f32; 3],
    /// Screens: particles, the biggest of them, markers and waves.
    fill: [f32; 3],
    draws: usize,
    lights: usize,
    particles: usize,
    /// Buffers and textures on the graphics card.
    resources: usize,
    /// Fewest new moments that any second ending here showed. The eye takes this for the frame rate, however fast the machine is.
    pace: u32,
    frames: u32,
}

/// `FIGHT_GAP=2,5`: distances to the boss. `FIGHT_RUNS`: a fight is the same every time, and the fastest run has the least noise of the machine.
/// `FIGHT_FILM=from-to-every` with `FIGHT_OUT=folder`: pictures of those frames.
#[test]
#[ignore = "takes minutes"]
fn cost_of_the_fight() {
    for gap in var("FIGHT_GAP").as_deref().unwrap_or("2,5").split(',').filter_map(|v| v.parse().ok()) {
        cost_at(gap);
    }
}

fn cost_at(gap: f32) {
    let film: Vec<u32> = var("FIGHT_FILM").unwrap_or_default().split('-').filter_map(|v| v.parse().ok()).collect();
    let size = if film.is_empty() { (160, 90) } else { (854, 480) };
    let gpu = Gpu::new(None, size).expect("a software renderer will do");
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let mut times: Vec<[f32; 3]> = vec![];
    let mut stages: Vec<Stage> = vec![];
    for run in 0..number("FIGHT_RUNS", 1.0) as u32 {
        let mut r = Renderer::new(&gpu, Quality::High);
        let mut g = Game::new(&gpu, &mut r, crate::chapter::tested());
        let (mut over, mut fresh, mut moments) = (0, 0, std::collections::VecDeque::new());
        fight(&mut g, gap, |g, n, sim, name| {
            let t = Instant::now();
            let f = g.frame(size, &TouchView::default(), Device::KeyboardMouse);
            let build = t.elapsed().as_secs_f32() * 1000.0;
            // Software rendering is slow: the start of every stage matters most, that is where something new would appear.
            fresh = if stages.last().is_none_or(|s| s.name != name) { 0 } else { fresh + 1 };
            let mut render = 0.0;
            if run == 0 && film.is_empty() && (fresh < 3 || n % 60 == 0) {
                let t = Instant::now();
                r.render(&gpu, &view, &f);
                render = t.elapsed().as_secs_f32() * 1000.0;
                gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("done");
            }
            if run == 0 {
                times.push([sim, build, render]);
                if fresh == 0 {
                    stages.push(Stage { name: name.to_owned(), frame: n, pace: 60, ..Default::default() });
                }
                let s = stages.last_mut().expect("just added");
                let fill = overdraw(&f, &g.enemies.models);
                if let ([from, to, every], Some(out)) = (film.as_slice(), var("FIGHT_OUT"))
                    && (*from..=*to).contains(&n)
                    && (n - from).is_multiple_of(*every)
                {
                    r.render(&gpu, &view, &f);
                    gpu.save_png(&tex, &Path::new(&out).join(format!("{n:05}.png"))).expect("save");
                }
                s.fill = std::array::from_fn(|k| s.fill[k].max(fill[k]));
                (s.draws, s.lights, s.particles) = (s.draws.max(f.draws.len()), s.lights.max(f.lights.len()), s.particles.max(f.particles.len()));
                moments.push_back(f.time);
                if moments.len() > 60 {
                    let shown = moments.iter().zip(moments.iter().skip(1)).filter(|(a, b)| a != b).count() as u32;
                    s.pace = s.pace.min(shown);
                    moments.pop_front();
                }
                s.resources = resources(&gpu);
                s.frames += 1;
            } else if let Some(t) = times.get_mut(n as usize) {
                *t = [t[0].min(sim), t[1].min(build), t[2].min(render)];
            }
            over += u32::from(name == "over" || name.ends_with("Gone"));
            over < 240
        });
    }
    println!("at {gap} m\nstage            from  sim ms build ms render ms | screens: particles biggest sheets | draws lights particles | resources moments/s");
    let mut before = 0;
    for s in &mut stages {
        for t in &times[s.frame as usize..][..s.frames as usize] {
            s.time = std::array::from_fn(|k| s.time[k].max(t[k]));
        }
        let [a, b, c] = s.time;
        let [p, big, sheets] = s.fill;
        println!("{:14} {:6} {a:7.2} {b:8.2} {c:9.2} | {p:18.2} {big:7.2} {:6.2} | {:5} {:6} {:9} | {:9} {:9}", s.name, s.frame, sheets.abs(), s.draws, s.lights, s.particles, s.resources, s.pace);
        let who = &s.name;
        assert!(p < 3.3 && sheets.abs() < 1.6 && big < 0.3, "{who} hides the fight: {p:.1} + {sheets:.1} screens, biggest {big:.1}");
        assert!(s.particles < 800 && s.draws < 550 && s.lights <= 16, "{who} is too much");
        assert!(s.pace > 55, "{who} moves only {} times a second", s.pace);
        // A film draws its first picture late.
        assert!(s.frame == 0 || !film.is_empty() || s.resources == before, "{who} makes something new: {before} -> {}", s.resources);
        before = s.resources;
    }
}

/// Pose review under the same evening light and against the same buildings
/// as the encounters. Only this gallery stages poses. The voyage plays them.
#[test]
#[ignore = "writes character sheets"]
fn marenza_crew() {
    use bodies::Attack;
    use guardian::Mode;
    use crate::chapter::Chapter;
    let out = std::path::PathBuf::from(var("PORTRAITS").unwrap_or_else(|| "target/marenza/portraits".into()));
    std::fs::create_dir_all(&out).unwrap();
    let gpu = Gpu::new(None, (720, 720)).unwrap();
    let mut r = Renderer::new(&gpu, if var("LOW").is_some() { Quality::Lowest } else { Quality::High });
    let mut ph = Physics::new();
    let w = World::new(&gpu, &mut r, &mut ph, Chapter::Harbour);
    ph.step(STEP);
    let mut crew = Crew::default();
    crew.enlist(&gpu, &mut r, &w.spawns);
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    for (k, kind) in
        [SpawnKind::Thug, SpawnKind::Gunner, SpawnKind::Captain, SpawnKind::Hound, SpawnKind::Hound, SpawnKind::Hound].into_iter().enumerate()
    {
        let dog = kind == SpawnKind::Hound;
        let port = if dog { [2, 3, 31][k - 3] } else { 2 };
        let pos = if k == 2 || k == 5 { vec3(2., 0., 139.) } else { vec3(4., 0., 43.) };
        let mut guard = Guardian::new((1 + k as u32) * ID_STEP, kind, port, pos, 0.);
        guard.attack = match kind {
            SpawnKind::Thug => Attack::Swipe,
            SpawnKind::Gunner => Attack::Bolt,
            _ => Attack::Lunge,
        };
        guard.aim = pos + vec3(0., 1.35, 6.);
        let t = guard.timing();
        for (mode, seconds, side) in [
            (Mode::Hunt, 0.8, "front"),
            (Mode::Hunt, 0.8, "rear"),
            (Mode::Windup, t.windup * 0.83, "side"),
            (Mode::Strike, t.active * 0.5, "strike"),
            (Mode::Recover, 0.12, "recover"),
        ] {
            guard.mode = mode;
            for i in 0..(seconds / STEP).ceil() as usize {
                guard.t = i as f32 * STEP;
                crew.follow(STEP, std::slice::from_ref(&guard), guard.aim, &ph);
            }
            let target = pos + Vec3::Y * if dog { if mode == Mode::Strike { 0.95 } else { 0.58 } } else { 0.96 };
            let angle = match side {
                "front" => 0.34,
                "side" => 1.44,
                "rear" => 3.42,
                "strike" => -1.26,
                _ => -0.5,
            };
            let eye = target + yaw_dir(angle) * if dog { 2.25 } else { 3.38 } + Vec3::Y * 0.26;
            let camera = Camera { eye, target, fov_y: 0.77, ..CameraRig::new(0.).cam };
            let mut f = Frame { time: seconds, camera, env: crate::world::level::harbour::environment(eye), ..Default::default() };
            w.draw(&mut f);
            crew.draw(&guard, &mut f);
            assert_eq!(f.skinned.len(), 1);
            r.render(&gpu, &view, &f);
            gpu.save_png(&tex, &out.join(format!("{kind:?}-{port}-{side}.png"))).unwrap();
        }
    }
}
