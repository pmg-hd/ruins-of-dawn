//! Renders the level from free viewpoints, to judge the art without playing up to a place.
//!
//!     VIEWS="name:eye>target;name:eye>target>where_kaia_stands;..." VIEWS_OUT=dir cargo test views -- --ignored
//!
//! Every place is `x,y,z`. `name:cp3` stands at checkpoint 3 with the camera of the game instead. `VIEWS_BIG=1` renders at 1080p and
//! `VIEWS_NEST=1` puts the small animals of the level into their dens.
//! `VIEWS_INK=off,full` every picture once for each strength of the contours.
use crate::{
    audio::Audio,
    game::Game,
    gpu::Gpu,
    render::{Ink, Quality, Renderer},
    types::*,
    ui::Screen,
};

/// Hits whatever can be broken at a place, as a shot from there would.
fn smash(g: &mut Game, eye: Vec3, at: Vec3) {
    let mut ev = vec![Event::Burst(Burst::Impact, at, (eye - at).normalize_or(Vec3::Y))];
    for (kind, p) in g.world.smash(crate::world::breakables::Rush { feet: eye, ..Default::default() }, |_, _| None, &mut g.ph, &mut ev) {
        g.enemies.leave(kind, p);
    }
    // A loose thing gets the bullet itself.
    let way = (at - eye).normalize_or(Vec3::Z);
    let shot = crate::world::loose::Flight { from: eye, to: at + way * 0.4, push: 3.6 };
    g.world.stir(crate::world::breakables::Rush { feet: eye, ..Default::default() }, |_, _| None, &[shot], &mut ev);
    for e in &ev {
        if let Event::Burst(b, p, d) = e {
            g.particles.burst(*b, *p, *d);
        }
    }
}

fn point(s: &str) -> Vec3 {
    let mut n = s.split(',').map(|n| n.trim().parse::<f32>().expect("a number"));
    let mut next = || n.next().expect("three numbers");
    vec3(next(), next(), next())
}

#[test]
#[ignore = "needs a GPU and the VIEWS variable"]
fn views() {
    let list = std::env::var("VIEWS").expect("VIEWS");
    let out = std::path::PathBuf::from(std::env::var("VIEWS_OUT").expect("VIEWS_OUT"));
    let postcard = std::env::var_os("POSTCARD").is_some();
    let size = if postcard { (480, 270) } else if std::env::var_os("VIEWS_BIG").is_some() { (1920, 1080) } else { (960, 540) };
    let gpu = Gpu::new(None, size).expect("a GPU");
    let quality = match std::env::var("VIEWS_QUALITY").as_deref() {
        Ok("lowest") => Quality::Lowest,
        Ok("low") => Quality::Low,
        Ok("medium") => Quality::Medium,
        Ok("ultra") => Quality::Ultra,
        _ => Quality::High,
    };
    let mut r = Renderer::new(&gpu, quality);
    r.measure = true;
    let inks: Vec<(String, Ink)> = std::env::var("VIEWS_INK").map_or(vec![], |v| {
        let strength = |v: &str| match v { "off" => Ink::Off, "soft" => Ink::Soft, _ => Ink::Full };
        v.split(',').map(|v| (format!(".{v}"), strength(v))).collect()
    });
    // `VIEWS_MSAA=off` smooths edges afterwards.
    r.tuning.antialiasing = std::env::var("VIEWS_MSAA").ok().map(|v| v != "off");
    // `GEOMETRY=low` shows how round things are without the finer meshes.
    r.tuning.geometry = crate::render::geometry_wanted();
    let mut g = Game::new(&gpu, &mut r, crate::chapter::tested());
    let mut audio = Audio::new(None);
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    g.ui.screen = Screen::Play;
    g.fit_clothes(&gpu, &mut r);
    // Everything achieved, to see what the places turn into.
    if std::env::var("VIEWS_DONE").is_ok() {
        use crate::world::level::build::Flag;
        g.world.state.flags.extend(Flag::ALL.into_iter().filter(|f| f.outlives_a_fall() || *f == Flag::RelicTaken));
    }
    // `VIEWS_FLAGS` names single deeds that are done, and the city stands as they left it.
    if let Ok(list) = std::env::var("VIEWS_FLAGS") {
        use crate::world::level::build::Flag;
        g.world.state.flags.extend(Flag::ALL.into_iter().filter(|f| list.split(',').any(|n| n.trim() == format!("{f:?}"))));
        g.world.state.city.reset(&g.world.state.flags);
    }
    if std::env::var_os("VIEWS_NEST").is_some() {
        use crate::{chapter::Chapter::*, enemies::Pocket};
        let pocket = match crate::chapter::tested() {
            Keep => Some(Pocket::cloister()),
            Lagoon => Some(Pocket::baths()),
            Orrery => Some(Pocket::fold()),
            Basalt => Some(Pocket::coast()),
            Mine => Some(Pocket::mine()),
            Necropolis => Some(Pocket::dunes(0)),
            _ => None,
        };
        g.enemies.restore_pocket(pocket);
    }
    // `VIEWS_TIME` is the hour of the level, which decides the weather, and `VIEWS_LAMP` turns her flashlight on.
    if let Some(t) = std::env::var("VIEWS_TIME").ok().and_then(|t| t.parse().ok()) {
        g.world.state.time = t;
    }
    for shot in list.split(';').filter(|s| !s.trim().is_empty()) {
        let (name, rest) = shot.split_once(':').expect("name:eye>target");
        let point_at = rest.trim().strip_prefix("cp").map(|c| c.parse().expect("a checkpoint"));
        let p: Vec<_> = if point_at.is_some() { vec![] } else { rest.split('>').map(point).collect() };
        let stand = p.get(2).copied();
        if let Some(c) = point_at {
            g.warp(c);
        }
        let mut wait = |g: &mut Game, steps: u32| {
            for _ in 0..steps {
                if point_at.is_none() {
                    g.player.respawn(stand.unwrap_or(p[0]), dir_yaw(p[1] - p[0]));
                }
                g.player.lamp = std::env::var_os("VIEWS_LAMP").is_some();
                g.update(crate::game::STEP + 1e-6, &Input::default(), &mut audio);
            }
        };
        wait(&mut g, 90);
        // `VIEWS_FILM` lists the steps at which more pictures of the same view are taken, `VIEWS_SMASH` what a shot hits before the first.
        let film: Vec<u32> = std::env::var("VIEWS_FILM").map(|s| s.split(',').map(|n| n.trim().parse().expect("a step")).collect()).unwrap_or(vec![0]);
        if let Ok(at) = std::env::var("VIEWS_SMASH") {
            let eye = g.cam.cam.eye;
            smash(&mut g, p.first().copied().unwrap_or(eye), point(&at));
        }
        let mut step = 0;
        for stop in film.iter().copied() {
            wait(&mut g, stop - step);
            step = stop;
            let name = if film.len() > 1 { format!("{}_{stop:04}", name.trim()) } else { name.trim().to_string() };
            if point_at.is_none() {
                g.cam.cam.eye = p[0];
                g.cam.cam.target = p[1];
            }
            let mut f = g.frame(size, &crate::input::TouchView::default(), Device::KeyboardMouse);
            if point_at.is_none() && stand.is_none() {
                f.skinned.clear();
            }
            f.ui = UiFrame::default();
            let plain = [(String::new(), Ink::of(quality))];
            for (suffix, ink) in if inks.is_empty() { &plain[..] } else { &inks } {
                r.tuning.ink = Some(*ink);
                r.render(&gpu, &view, &f);
                let file = format!("{name}{suffix}");
                if postcard {
                    let pixels = image::RgbaImage::from_raw(size.0, size.1, gpu.pixels(&tex).unwrap()).unwrap();
                    image::DynamicImage::ImageRgba8(pixels).into_rgb8().save(out.join(format!("{file}.jpg"))).unwrap();
                } else {
                    gpu.save_png(&tex, &out.join(format!("{file}.png"))).expect("a writable folder");
                }
            }
            let triangles: Vec<u32> = r.load.iter().map(|[_, n]| n.div_ceil(1000)).collect();
            println!("{name}: {} draws, {} lights, {} particles; thousands of triangles per pass: {triangles:?}", f.draws.len(), f.lamps.len() + f.lights.len(), f.particles.len());
        }
    }
}
