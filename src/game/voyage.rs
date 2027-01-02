//! Repeatable controller runs through the complete game. No teleporting,
//! free healing, damage injection, forced targets or puzzle state edits.
use super::*;
use crate::render::Quality;
use std::{env, fs, path::PathBuf};

mod review;
mod reel;

// A route with alternatives can reuse whole stretches of normal inputs.
// Keep source line numbers so a failure still points at the command in
// the checked-in file, even on a second visit to the same landing.
fn itinerary(route: &str, suns: u32) -> Vec<(usize, &str)> {
    let mut paths = std::collections::BTreeMap::new();
    let mut parts = std::collections::BTreeMap::new();
    let mut here = None;
    for (line, raw) in route.lines().enumerate() {
        let mut words = raw.split('#').next().unwrap().split_whitespace();
        match words.next() {
            Some("tour") => {
                let name = words.next().expect("tour name");
                assert!(paths.insert(name, words.collect::<Vec<_>>()).is_none(), "duplicate tour {name}");
            }
            Some("part") => {
                let name = words.next().expect("part name");
                assert!(parts.insert(name, Vec::new()).is_none(), "duplicate part {name}");
                here = Some(name);
            }
            _ => if let Some(name) = here { parts.get_mut(name).unwrap().push((line, raw)); },
        }
    }
    if paths.is_empty() { return route.lines().enumerate().collect(); }
    let name = env::var("TOUR").unwrap_or_else(|_|suns.to_string());
    let order = paths.get(name.as_str()).unwrap_or_else(||panic!("unknown tour {name}"));
    let mut commands = vec![];
    for part in order {
        let block = parts.get(*part).unwrap_or_else(||panic!("missing part {part}"));
        commands.extend(block.iter().copied());
    }
    commands
}

#[test]
#[ignore = "full GPU and combat replay"]
fn bot_marenza_voyage() { voyage(Chapter::Harbour, "02"); }

#[test]
#[ignore = "GPU replay of the scales and return via the upper gallery"]
fn bot_noon_voyage() { voyage(Chapter::Necropolis, "03"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_canopy_voyage() { voyage(Chapter::Canopy, "01"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_pass_voyage() { voyage(Chapter::Pass, "04"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_roots_voyage() { voyage(Chapter::Roots, "10"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_mine_voyage() { voyage(Chapter::Mine, "06"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_keep_voyage() { voyage(Chapter::Keep, "07"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_lagoon_voyage() { voyage(Chapter::Lagoon, "05"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_orrery_voyage() { voyage(Chapter::Orrery, "09"); }

#[test]
#[ignore = "controller replay through both branches"]
fn bot_basalt_voyage() { voyage(Chapter::Basalt, "08"); }

#[test]
#[ignore = "requires an offscreen GPU and a controller route"]
fn bot_home_voyage() { voyage(Chapter::Home, "home"); }

#[test]
#[ignore = "both orders of the sluices, from the porch to the great tree"]
fn bot_court_voyage() { voyage(Chapter::Court, "court"); }

fn voyage(chapter:Chapter, sheet:&str) {
    let size = if env::var_os("VOYAGE_CLIPS").is_some() { (1280,720) } else { (960,540) };
    let gpu = Gpu::new(None, size).expect("offscreen GPU");
    let mut renderer = Renderer::new(&gpu, if env::var_os("LOW").is_some() { Quality::Lowest } else { Quality::High });
    renderer.tuning.water = match env::var("WATER").as_deref() {
        Ok("lowest") => Some(Quality::Lowest),
        Ok("low") => Some(Quality::Low),
        Ok("medium") => Some(Quality::Medium),
        Ok("high") => Some(Quality::High),
        Ok("ultra") => Some(Quality::Ultra),
        _ => None,
    };
    if let Ok(lang) = env::var("PLAY_LANG") {
        crate::i18n::set(crate::i18n::Lang::from_code(&lang).unwrap());
    }
    let mut g = Game::new(&gpu, &mut renderer, chapter);
    let meter = env::var_os("METER").is_some();
    renderer.measure = meter;
    let mut audio = Audio::new(None);
    if chapter == Chapter::Home {
        let profile = env::var("ALBUM").unwrap_or_else(|_| "empty".into());
        g.ui.adopt(super::home::tests::sample(&profile));
        g.arrive(Trip::Home);
    } else {
        g.ui.return_to_map(Run::default(), true);
        let run = g.ui.settings().departure(chapter, true).unwrap();
        g.arrive(Trip::Expedition { run: Box::new(run), fresh: true });
    }
    if let Ok(key)=env::var("KAIA_FIT") {
        let mut s=g.ui.settings().clone();
        s.session_only=true;
        s.clothes=crate::character::Clothes::from_key(&key).unwrap();
        g.ui.adopt(s);
    }
    g.fit_clothes(&gpu,&mut renderer);
    let before = g.ui.settings().clone();
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let path = env::var("ROUTE").unwrap_or_else(|_| format!("docs/campaign/routes/{sheet}.txt"));
    let route = fs::read_to_string(path).unwrap();
    let out = env::var_os("SHOTS").map(PathBuf::from);
    if let Some(dir) = &out {
        fs::create_dir_all(dir).unwrap();
    }
    let device = match env::var("PAD").as_deref() {
        Ok("touch") => Device::Touch,
        Ok("full") => {
            let mut s = g.ui.settings().clone();
            s.touch = TouchLayout::Full;
            s.session_only = true;
            g.ui.adopt(s);
            Device::Touch
        }
        Ok("pad") => Device::Gamepad,
        _ => Device::KeyboardMouse,
    };
    if env::var_os("REDUCED").is_some() {
        let mut s = g.ui.settings().clone();
        s.reduced_motion = true;
        s.session_only = true;
        g.ui.adopt(s);
    }
    let mut held = Input::default();
    let mut frame = 0;
    let mut air = 1.0_f32;
    let mut log = String::new();
    let mut last = None;
    // Show the contextual controls that would be offered at each marker.
    // Bindings and finger gestures are exercised separately in the phone tests.
    let mut thumbs = crate::ui::thumbs::Thumbs::default();
    let mut review = review::Review::new(&env::var("STRIPS").unwrap_or_default());
    let mut reel = reel::Reel::open(out.as_deref(), sheet, size);
    let mut shot = |g: &mut Game, tick: u32, name: Option<&str>| {
        let Some(dir) = &out else { return };
        if device == Device::Touch && name.is_none() {
            thumbs.update(STEP, g.situation().as_ref());
        }
        let sample = review.due(tick, name, size);
        let record = reel.as_mut().is_some_and(|r| r.due(tick, name));
        if !sample && !record && name.is_none() {
            return;
        }
        let touch = TouchView {
            active: device == Device::Touch,
            height_px: size.1,
            layout: thumbs.layout(),
            buttons: thumbs.buttons(),
            near: thumbs.near(),
            ..Default::default()
        };
        g.fit_clothes(&gpu, &mut renderer);
        let f = g.frame(size, &touch, device);
        if let Some(name) = name {
            let cam = &f.camera;
            println!("shot {name} frame {tick} eye {:.2} target {:.2} fov {:.2}", cam.eye, cam.target, cam.fov_y);
        }
        renderer.render(&gpu, &view, &f);
        if meter && let Some(label) = name {
            // Warm the pipelines, then isolate a static frame. Do not
            // include readback, PNG compression or the solver in the time.
            let drain = || gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("frame");
            drain();
            let mut times = [0.; 7];
            for dt in &mut times {
                let now = std::time::Instant::now();
                renderer.render(&gpu, &view, &f);
                drain();
                *dt = now.elapsed().as_secs_f32() * 1000.;
            }
            times.sort_by(f32::total_cmp);
            let draws: u32 = renderer.load.iter().map(|v| v[0] as u32).sum();
            let tris: u32 = renderer.load.iter().map(|v| v[1] as u32).sum();
            println!("meter {label} {:?} median {:.2} ms, {draws} draws, {tris} tris, {} lights", renderer.resolution(), times[3], f.lamps.len() + f.lights.len());
        }
        let pixels = gpu.pixels(&tex).unwrap();
        if record { reel.as_mut().unwrap().send(&pixels); }
        let picture = image::RgbaImage::from_raw(size.0, size.1, pixels).unwrap();
        if let Some(label) = name {
            picture.save(dir.join(format!("{label}.png"))).unwrap();
        }
        if sample {
            review.add(dir, tick, &picture);
        }
    };
    let suns: u32 = env::var("SUNS").unwrap_or_else(|_| "0".into()).parse().unwrap();
    assert!(suns <= g.world.secrets());
    // `WARP=checkpoint:Flag,Flag` starts a trial of a part of a route from there.
    let warp = env::var("WARP").ok();
    if let Some((id, deeds)) = warp.as_deref().and_then(|w| w.split_once(':')) {
        let id = id.parse().unwrap();
        let deeds: Vec<_> = crate::world::level::build::Flag::ALL.into_iter().filter(|f| deeds.split(',').any(|d| d == format!("{f:?}") || d == "all" && *f <= crate::world::level::build::Flag::Astrolabe && *f >= crate::world::level::build::Flag::TransitStep)).collect();
        g.world.restore_deeds(id, &deeds, &mut g.ph);
        g.warp(id);
    }
    let mut skip = false;
    let mut quiet: Option<(u32, bool)> = None;
    for (line, raw) in itinerary(&route, suns) {
        let text = raw.split('#').next().unwrap().trim();
        if text.is_empty() {
            continue;
        }
        let mut words = text.split_whitespace();
        let op = words.next().unwrap();
        if op == "miss" {
            skip = env::var_os("MISS").is_none();
            continue;
        }
        if op == "regular" {
            skip = env::var_os("MISS").is_some();
            continue;
        }
        if op == "pocket" {
            skip = env::var_os("VISIT_SHED").is_none();
            continue;
        }
        if op == "branch" {
            skip = !words.next().unwrap().contains(&suns.to_string());
            continue;
        }
        if skip {
            continue;
        }
        if op == "quiet" {
            // Assert every frame of the bypass, even if a distant patrol
            // would have lost Kaia again by the next checkpoint.
            let zone = words.next().unwrap();
            if zone == "end" {
                let (_, awake) = quiet.take().expect("no patrol under observation");
                assert!(awake, "stealth path missed the patrol at line {}", line+1);
            } else {
                assert!(quiet.replace((zone.parse::<u32>().unwrap(), false)).is_none());
            }
            continue;
        }
        if op == "prompt" {
            assert_eq!(g.player.prompt, words.next(), "line {}", line+1);
            continue;
        }
        if op == "landed" {
            let height = words.next().unwrap().parse::<f32>().unwrap();
            assert!(g.player.on_ground() && (g.player.pos.y - height).abs() < 0.14,
                "expected a landing at {height} on line {}, got {:?} at {:.2}", line + 1, g.player.state, g.player.pos);
            continue;
        }
        if op == "shot" {
            let name = words.next().unwrap();
            shot(&mut g, frame, Some(name));
            continue;
        }
        if op == "bridge" {
            let mut gone = false;
            let visible = |g: &Game| g.ph.ray(vec3(-28.5, 5.55, 111.95), -Vec3::Y, 1.1).is_some();
            for _ in 0..640 {
                if !visible(&g) {
                    gone = true;
                }
                if gone && visible(&g) {
                    break;
                }
                held = Input::default();
                g.update(STEP, &held, &mut audio);
                frame += 1;
                shot(&mut g, frame, None);
            }
            assert!(gone && visible(&g));
            continue;
        }
        if op == "absent" {
            let name = words.next().unwrap();
            assert!(!g.world.deeds().iter().any(|f| format!("{f:?}") == name), "unexpected {name}");
            continue;
        }
        if op == "home" {
            assert_eq!(chapter,Chapter::Home);
            let v=&g.world.home;
            let s=&g.ui.settings().home;
            let check=words.next().unwrap();
            let value=words.next().unwrap_or("1").parse::<usize>().unwrap();
            let actual=match check{
                "targets"=>s.targets as usize,
                "bag"=>s.punches as usize,
                "page"=>s.bookmark as usize,
                // Only the empty album, which has no first journey, gets a note instead.
                "map"=>usize::from(if g.ui.settings().passport.unlocked() { g.ui.screen==Screen::Levels }
                    else { g.ui.house.note.is_some_and(|(k,_)|k=="home.none") }),
                "feed"=>usize::from(v.food>0.),
                "sill"=>match g.ui.house.panel{
                    Some(crate::ui::home::Panel::Sill(k))=>k,
                    _=>panic!("the windowsill is closed"),
                },
                "piece"=>v.inspect.unwrap(),
                "shelf"=>usize::from(v.shelf>=1.),
                "found"=>s.curios.count_ones() as usize,
                "stage"=>v.gate,
                // Nobody should ever have to wait for the swallow.
                "led"=>usize::from(v.guide.late.1<0.5),
                "record"=>usize::from(s.flight_ticks.is_some()),
                "painted"=>usize::from(s.paint_ticks.is_some()),
                "splashes"=>v.drill.hits as usize,
                // In bed: lying on her back or front, the naps of this visit, and what the next expedition gets out of them.
                "abed"=>g.player.resting().map_or(0, |r| if r.front { 2 } else { 1 }),
                "naps"=>v.hour as usize,
                "rested"=>usize::from(s.rested),
                "dark"=>v.dark as usize,
                "taps"=>v.taps as usize,
                "cold"=>usize::from(v.cold),
                "song"=>usize::from(v.record),
                "lounge"=>usize::from(g.player.state==MoveState::Lounge),
                "volley"=>usize::from(v.ball.tapped),
                "ground"=>usize::from(g.player.on_ground() && g.player.pos.y> -0.18),
                "swim"=>usize::from(g.player.state==MoveState::Swim),
                _=>panic!("unknown home check {check}")
            };
            assert_eq!(actual,value,"{}",text);
            continue;
        }
        if op == "check" {
            let name = words.next().unwrap();
            assert!(g.world.deeds().iter().any(|f| format!("{f:?}") == name), "missing {name}");
            continue;
        }
        if op == "put" {
            let v: Vec<f32> = words.map(|w| w.parse().unwrap()).collect();
            let yaw = v.get(3).copied().unwrap_or(0.).to_radians();
            g.player.respawn(vec3(v[0], v[1], v[2]), yaw);
            (g.cam.yaw, held) = (yaw, Input::default());
            continue;
        }
        if op == "suns" {
            assert_eq!(g.player.secrets, words.next().unwrap().parse::<u32>().unwrap());
            continue;
        }
        let mut num = || words.next().unwrap().parse::<f32>().unwrap();
        let timed = matches!(op, "wait" | "fight" | "use" | "face" | "hold" | "rest" | "mark");
        let max = if timed { num() as usize } else { 650 };
        // The routes were timed in the vest. Slower clothes need a longer hold on a vine, and drift further at the end of a dive.
        let kit = Kit::of(g.ui.settings().clothes);
        let max = if op == "hold" && matches!(g.player.state, MoveState::WallClimb) { (max as f32 / g.player.comfort.climb().min(1.0)).ceil() as usize } else { max };
        let stop = if op == "dive" && kit.swim != 1.0 { 0.26 } else { 0.18 };
        let target = if matches!(op, "wait" | "fight" | "use" | "rest" | "mark") { Vec3::ZERO } else { vec3(num(), 0., num()) };
        let buttons: Vec<_> = words.collect();
        let has = |s: &str| buttons.contains(&s);
        assert!(timed || matches!(op, "go" | "jump" | "dive" | "swing" | "bars"), "unknown route command {text}");
        let victory = if matches!(op, "fight" | "mark") {
            crate::world::level::build::Flag::ALL.into_iter().find(|f| has(&format!("{f:?}")))
        } else { None };
        // `mark n Flag`: answers a mark with what it asks for, a shot, the hook or the lamp.
        let mark = (op == "mark").then(|| {
            let flag = victory.expect("a flag to set");
            *g.world.marks().iter().find(|m| m.sets == flag).expect("a mark that sets it")
        });
        let mut marker = buttons.iter().find_map(|s| s.strip_prefix('@')).map(|m| {
            let (n, label) = m.split_once('=').expect("@tick=marker");
            (n.parse::<usize>().expect("marker tick"), label)
        });
        let here = g.player.pos;
        let mut hooked = false;
        let mut shafts = 0;
        let mut swinging = 0;
        let required = if op == "bars" {
            buttons.first().unwrap().parse::<u32>().unwrap()
        } else { 0 };
        let mut done = false;
        let mut fired = 0;
        let mut clear_for = 0;
        let began = g.player.pos;
        for n in 0..max {
            let p = &g.player;
            let rel = (target - p.pos).with_y(0.);
            let dir = rel.normalize_or_zero();
            let gap = rel.length();
            if has("lull") && g.world.lull(g.player.pos) {
                done = true;
                break;
            }
            let swing = op == "swing";
            let near = gap < if swing || op == "jump" { 0.38 } else { stop };
            if !timed && near && (op == "go" || op == "dive" || p.on_ground() && n > 10) {
                done = true;
                break;
            }
            let mut wish = if near || timed && !matches!(op, "hold") { Vec3::ZERO } else { dir * (gap * 0.8).min(1.) };
            let mut face = if !timed || matches!(op, "face" | "hold") { dir } else { Vec3::ZERO };
            // Hanging on a ledge, face the wall while steering along it.
            if has("west") { face = Vec3::NEG_X; }
            if has("east") { face = Vec3::X; }
            let mut jump = op == "jump" && n < 32;
            if op == "bars" {
                if p.state == MoveState::PoleSwing {
                    if swinging == 0 { shafts += 1; }
                    swinging += 1;
                } else {
                    swinging = 0;
                }
                jump = n < 9 || swinging == 22;
            }
            let mut grapple = false;
            if swing {
                if n < 12 {
                    jump = true;
                }
                if n == 12 {
                    grapple = true;
                }
                if p.state == MoveState::GrappleSwing {
                    hooked = true;
                    if p.vel.dot(dir) < 0. {
                        wish = -dir;
                    }
                    jump = gap < if has("late") { 3.6 } else { 5.45 } && p.vel.y > 0.2 && p.vel.dot(dir) > 3.;
                }
            }
            let mut fire = false;
            let mut lamp = false;
            let mut sight = None;
            if let Some(m) = mark {
                use crate::world::marks::How;
                if g.world.achieved(m.sets) {
                    done = true;
                    break;
                }
                lamp = m.how == How::Lamp && !p.lamp;
                sight = Some(m.pos);
                let off = (g.cam.cam.target - g.cam.cam.eye).angle_between(m.pos - g.cam.cam.eye);
                fire = m.how == How::Shot && off < 0.05;
                grapple = m.how == How::Hook && g.combat.hook.is_some_and(|h| h.distance(m.pos) < 0.2) && n % 20 == 0;
            }
            let mut leave = op == "go" && p.state == MoveState::Cover && n % 30 == 9;
            let mut guard = false;
            let mut strike = false;
            if op == "fight" {
                if let Some(won) = victory
                    && g.world.achieved(won)
                {
                    done = true;
                    break;
                }
                if has("boss") {
                    if g.world.achieved(crate::world::level::build::Flag::ShipReady) {
                        done = true;
                        break;
                    }
                    // Respond to the same shield cue and focus meter as the HUD.
                    guard = g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < crate::player::PARRY * 0.8);
                }
                let nearest = g
                    .enemies
                    .targets()
                    .into_iter()
                    .filter(|t| {
                        let d = t.pos - p.chest();
                        // From behind cover she rises or leans out to see them.
                        let eye = if p.state == MoveState::Cover { g.cam.cam.eye } else { p.chest() };
                        let sight = t.pos - eye;
                        d.length() < 26. && g.ph.ray(eye, sight, sight.length() - 0.2).is_none()
                    })
                    .min_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
                // `zone=251,252`: until nobody of these is left. She looks for whoever keeps out of sight.
                if let Some(list) = buttons.iter().find_map(|s| s.strip_prefix("zone=")) {
                    let ours = |g: &&crate::enemies::guardian::Guardian| !matches!(g.mode, crate::enemies::guardian::Mode::Dying | crate::enemies::guardian::Mode::Gone | crate::enemies::guardian::Mode::Flee) && list.split(',').any(|z| z.parse() == Ok(g.zone));
                    let left = g.enemies.guardians.iter().filter(ours).min_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
                    let Some(_) = left else {
                        done = true;
                        break;
                    };
                    guard = g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < crate::player::PARRY * 0.8);
                    strike = g.combat.can_burst(p.state) || g.combat.counter > 0.;
                }
                // A guard can stagger Kaia just as she starts a climb. Wait for a
                // short clear opening instead of relying on one exact combat tick.
                if has("clear") {
                    let close = nearest.as_ref().is_some_and(|t| t.pos.distance_squared(p.pos) < 36.);
                    clear_for = if close || !p.on_ground() { 0 } else { clear_for + 1 };
                    if clear_for >= 30 && n >= 120 {
                        done = true;
                        break;
                    }
                }
                // Nobody stands there and takes it in a long fight.
                if has("rout") || has("parry") {
                    guard = g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < crate::player::PARRY * 0.8);
                }
                if has("circle") {
                    // Around the place where the fight began, so that the heavy ones have to come after her.
                    let out = (p.pos - began).with_y(0.);
                    wish = (Vec3::Y.cross(out.normalize_or(Vec3::X)) - out.normalize_or_zero() * (out.length() - 5.) * 0.4).normalize_or_zero();
                }
                // Until nobody is after her any more, and nobody else shows.
                if has("rout") {
                    clear_for = if g.enemies.in_combat() || nearest.is_some() { 0 } else { clear_for + 1 };
                    if clear_for >= 40 {
                        done = true;
                        break;
                    }
                }
                if let Some(b) = g.enemies.bird.as_ref().filter(|b| b.fighting()) {
                    // What the hints of the fight teach: out of the circles, light against the dark, hook into the loose plate.
                    let away = b.strokes.iter().map(|(at, _)| (p.pos - *at).with_y(0.)).filter(|d| d.length() < 4.2).fold(Vec3::ZERO, |s, d| s + d.normalize_or(Vec3::X) * (4.4 - d.length()));
                    let (centre, _) = (g.world.boss_center, 0);
                    let out = (p.pos - centre).with_y(0.);
                    let around = Vec3::Y.cross(out.normalize_or(Vec3::X));
                    wish = if away != Vec3::ZERO { away.normalize() } else if g.enemies.grapple_anchor().is_some() { Vec3::ZERO } else { (around - out.normalize_or_zero() * (out.length() - 9.) * 0.3).normalize_or_zero() };
                    lamp = !p.lamp;
                    grapple = g.enemies.grapple_anchor().is_some() && n % 20 == 0;
                    sight = Some(b.pos);
                }
                if has("horde") {
                    // Against many: keep moving around the middle of the place, parry what comes and spend the focus as soon as it is full.
                    guard = g.enemies.incoming(&g.ph).is_some_and(|(_, left)| left < crate::player::PARRY * 0.8);
                    let (centre, ring) = if chapter == Chapter::Orrery { (crate::world::level::orrery::rose(), 7.5) } else if g.enemies.boss().is_some() { (g.world.boss_center, 9.) } else { (here, 4.) };
                    let out = (p.pos - centre).with_y(0.);
                    wish = (Vec3::Y.cross(out.normalize_or(Vec3::X)) - out.normalize_or_zero() * (out.length() - ring) * 0.4).normalize_or_zero();
                    // A giant on its knees: the rope opens the loose plate.
                    if chapter == Chapter::Canopy && g.enemies.grapple_anchor().is_some() {
                        (wish, grapple) = (Vec3::ZERO, n % 20 == 0);
                    }
                }
                // Nobody in sight: she looks for the next one that is after her.
                if nearest.is_none() && (has("horde") || buttons.iter().any(|s| s.starts_with("zone="))) && g.enemies.boss().is_none() {
                    let list = buttons.iter().find_map(|s| s.strip_prefix("zone="));
                    use crate::enemies::guardian::Mode as Is;
                    let wanted = |k: &&crate::enemies::guardian::Guardian| list.map_or(k.awake(), |l| !matches!(k.mode, Is::Dying | Is::Gone | Is::Flee) && l.split(',').any(|z| z.parse() == Ok(k.zone)));
                    let rest = g.enemies.guardians.iter().filter(wanted).min_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
                    if let Some(k) = rest {
                        wish = (k.pos - p.pos).with_y(0.).normalize_or_zero();
                        face = wish;
                        leave = p.state == MoveState::Cover && n % 20 == 0;
                        // Around what stands in the way.
                        if p.vel.length() < 0.6 { jump = n % 90 == 0; wish = (wish + Vec3::Y.cross(wish) * (if n / 120 % 2 == 0 { 1.4 } else { -1.4 })).normalize_or_zero(); }
                    }
                }
                if let Some(o) = super::hunter::hunt(&g, n, super::hunter::Skill::ALL) {
                    // The company of the buried city has its own answers.
                    (wish, sight, jump) = (o.wish, o.sight, o.jump);
                    (fire, guard, strike, lamp, grapple) = (o.fire, o.guard, o.melee, o.lamp, o.grapple);
                    fired += 1;
                } else if let Some(t) = nearest {
                    face = (t.pos - p.pos).with_y(0.).normalize_or_zero();
                    fire = !guard;
                    strike = (has("boss") || has("horde")) && fire && (g.combat.can_burst(p.state) || g.combat.counter > 0.);
                    fired += 1;
                }
            }
            let (mut hurry, mut roll) = (false, false);
            if let Some(b) = g.enemies.boss.as_ref().filter(|b| op == "fight" && has("horde") && b.fighting()) {
                // What its moves teach: stay at arm's length and a half, run while the arm is up, jump the sweep.
                use crate::enemies::colossus::{DOUBLE_WINDUP, Mode, SLAM_WINDUP, SWEEP_WINDUP};
                let off = (p.pos - b.pos).with_y(0.);
                let out = off.normalize_or(Vec3::X);
                let home = (p.pos - g.world.boss_center).with_y(0.);
                let windup = matches!(b.mode, Mode::Slam(_) | Mode::Double | Mode::Boulders | Mode::Sweep(_));
                let ring = home.normalize_or(out);
                wish = (Vec3::Y.cross(ring) * if windup { 1.5 } else { 0.9 } - ring * (home.length() - 7.5) * 0.5 + out * if off.length() < 5. { 1.2 } else { 0. }).normalize_or_zero();
                hurry = windup;
                roll = match b.mode {
                    Mode::Slam(_) => (SLAM_WINDUP - 0.2..SLAM_WINDUP).contains(&b.t),
                    Mode::Double => (DOUBLE_WINDUP - 0.2..DOUBLE_WINDUP).contains(&b.t),
                    _ => false,
                };
                jump = matches!(b.mode, Mode::Sweep(_)) && (SWEEP_WINDUP - 0.12..SWEEP_WINDUP + 0.2).contains(&b.t);
                guard = false;
                fire = !windup && g.combat.heat < 0.85;
                let weak = g.enemies.targets().into_iter().filter(|t| t.boss).min_by(|a, b| a.radius.total_cmp(&b.radius));
                sight = Some(weak.map_or(b.pos + Vec3::Y * 2.5, |t| t.pos));
                if g.enemies.grapple_anchor().is_some() {
                    (wish, grapple, fire, hurry) = (Vec3::ZERO, n % 20 == 0, false, false);
                }
            }
            if op == "fight" && has("horde") && chapter == Chapter::Canopy {
                // Shots find nobody through a wall at that distance: she closes in, but not into arm's reach.
                if g.enemies.boss().is_none() && let Some(at) = sight.or_else(|| fire.then_some(p.pos + face * 15.)) {
                    let far = (at - p.pos).with_y(0.);
                    let near = g.enemies.guardians.iter().filter(|k| k.awake()).map(|k| k.pos.distance(p.pos)).fold(f32::MAX, f32::min);
                    if near > 9. { wish = (wish + far.normalize_or_zero() * 1.3).normalize_or_zero(); }
                }
                // Hurt and without supplies: the nearest box that is still there.
                if p.hp < 0.55 && p.medkits == 0 {
                    let boxes = g.world.medkits().into_iter().filter(|i| i.distance(p.pos) < 30.);
                    if let Some(i) = boxes.min_by(|a, b| a.distance_squared(p.pos).total_cmp(&b.distance_squared(p.pos))) {
                        wish = (i - p.pos).with_y(0.).normalize_or_zero();
                        if p.vel.length() < 0.6 { jump = n % 60 == 0; wish = (wish + Vec3::Y.cross(wish) * (if n / 90 % 2 == 0 { 1.4 } else { -1.4 })).normalize_or_zero(); }
                        leave |= p.state == MoveState::Cover && n % 20 == 0;
                    }
                }
            }
            let cam = yaw_dir(g.cam.yaw);
            let mv = vec2(wish.dot(cam.cross(Vec3::Y)), wish.dot(cam));
            let kicks = has("kick");
            let bull=if chapter==Chapter::Home{
                strike=has("punch") && n==0;
                buttons.iter().find_map(|s|s.strip_prefix("aim=")).map(|j|{
                    let k=j.parse::<usize>().unwrap();
                    crate::world::level::home::RANGE[k]
                })
            }else{None};
            let look = if let Some(bull)=bull{
                // Use the view and the player's normal turn inputs. Hit detection
                // still comes from a muzzle trace against the physical target.
                let d=(bull-g.cam.cam.eye).normalize();
                let aim=(g.cam.cam.target-g.cam.cam.eye).normalize();
                let a=d.dot(cam.cross(Vec3::Y)).atan2(d.dot(cam));
                fire=n>23 && aim.dot(d)>0.99962 && has("fire");
                vec2(a.clamp(-0.085,0.085),(d.y.asin()-aim.y.asin()).clamp(-0.048,0.048))
            }else if let Some(at) = sight {
                let d = (at - g.cam.cam.eye).normalize();
                let aim = (g.cam.cam.target - g.cam.cam.eye).normalize();
                let a = d.dot(cam.cross(Vec3::Y)).atan2(d.dot(cam));
                vec2(a.clamp(-0.085, 0.085), (d.y.asin() - aim.y.asin()).clamp(-0.048, 0.048))
            }else if face.length() > 0.01 {
                let yaw = face.dot(cam.cross(Vec3::Y)).atan2(face.dot(cam));
                vec2(yaw.clamp(-0.085, 0.085), 0.)
            } else {
                Vec2::ZERO
            };
            let (low, wet) = (op == "dive" || has("dive"), p.state == MoveState::Swim);
            let btn = |on: bool, old: Btn| Btn { held: on, pressed: on && !old.held, released: !on && old.held };
            let i = Input {
                mv,
                look,
                device,
                guard: btn(guard, held.guard),
                melee: btn(strike && !kicks, held.melee),
                kick: btn(strike && kicks, held.kick),
                fire: btn(fire, held.fire),
                lamp: btn(lamp || op == "wait" && n == 0 && has("lamp"), held.lamp),
                aim: btn(fire || bull.is_some(), held.aim),
                heal: btn(p.hp < 0.58 && p.medkits > 0 && frame % 65 == 0, held.heal),
                interact: btn(op == "use" && n == 0 || leave, held.interact),
                nav: if chapter == Chapter::Home && n==0 {
                    vec2((has("right") as i8 - has("left") as i8) as f32,(has("up") as i8 -has("down") as i8)as f32)
                }else{Vec2::ZERO},
                back:btn(chapter == Chapter::Home && has("back") && n==0,held.back),
                confirm:btn(chapter == Chapter::Home && has("ok") && n==0,held.confirm),
                jump: btn(jump || has("jump"), held.jump),
                grapple: btn(grapple, held.grapple),
                // `dive` keeps her low: under water with the slide key, on dry land by crouching.
                crouch: btn(has("crouch") || low && !wet || op == "fight" && g.player.state == MoveState::LedgeHang && n % 30 == 9, held.crouch),
                slide: btn(low && wet || has("lower") && n == 0, held.slide),
                sprint: btn(has("sprint") || hurry, held.sprint),
                dodge: btn(roll, held.dodge),
                ..Default::default()
            };
            g.update(STEP, &i, &mut audio);
            if let Some((zone, awake)) = &mut quiet {
                *awake |= g.enemies.on_watch(*zone);
                assert_eq!(g.enemies.standing(&[*zone]), 0, "patrol {} spotted Kaia on line {} at {:.2}", zone, line+1, g.player.pos);
            }
            held = i;
            frame += 1;
            shot(&mut g, frame, None);
            if let Some((tick, name)) = marker && n + 1 == tick {
                shot(&mut g, frame, Some(name));
                marker = None;
            }
            air = air.min(g.player.air);
            if last != Some(g.player.state) {
                use std::fmt::Write;
                writeln!(log, "{frame} {:?} {:.2}", g.player.state, g.player.pos).unwrap();
                last = Some(g.player.state);
            }
            if g.player.hp <= 0. || g.ui.screen == Screen::Levels {
                break;
            }
        }
        println!(
            "{frame:5} line {:3} {text:24} {:?} {:.2} hp {:.2} kits {} cp {} kills {} air {:.2} prompt {:?}",
            line + 1,
            g.player.state,
            g.player.pos,
            g.player.hp,
            g.player.medkits,
            g.checkpoint,
            g.stats.kills,
            g.player.air,
            g.player.prompt
        );
        assert!(marker.is_none(), "late marker in {text}");
        if op == "fight" {
            println!("fired {fired} boss {:?} left {:?}", g.enemies.boss(), g.enemies.targets());
        }
        if (!timed || victory.is_some() || has("clear") || buttons.iter().any(|s| s.starts_with("zone=")) || has("boss") || has("lull")) && !done || op == "swing" && !hooked || shafts != required || g.player.hp <= 0. {
            shot(&mut g, frame, Some("failure"));
            println!("{}", log.lines().rev().take(16).collect::<Vec<_>>().join("\n"));
            if env::var_os("SOFT").is_none() { panic!("failed at line {}: {text}", line + 1); }
        }
    }
    assert!(quiet.is_none(), "unfinished stealth check");
    review.finish(out.as_deref());
    if let Some(reel) = reel { reel.finish(); }
    println!("finished at {frame} frames, {:.1} s, {:.1} s longest dive, {:?}, {:?}", g.stats.seconds, 32. * (1. - air), g.stats, g.world.deeds());
    if warp.is_some() {
        return;
    }
    if chapter == Chapter::Home {
        assert_eq!(g.ui.screen, Screen::Play);
        assert_eq!(g.stats.seconds, 0.);
        super::home::tests::unchanged(&before, g.ui.settings());
        return
    }
    assert_eq!(g.ui.screen, Screen::Levels);
    assert_eq!(g.player.secrets, suns);
    assert!(g.ui.settings().passport.cleared(chapter));
    if chapter == Chapter::Harbour {assert!(g.player.arms.blunderbuss);}
    if chapter == Chapter::Necropolis {assert!(g.world.achieved(crate::world::level::build::Flag::OarRested));}
}
