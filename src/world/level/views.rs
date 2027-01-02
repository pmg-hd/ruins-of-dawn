//! Renders the level from free viewpoints, to judge the art without playing up to a place.
//!
//!     VIEWS="name:eye>target;name:eye>target>where_kaia_stands;..." VIEWS_OUT=dir cargo test views -- --ignored
//!
//! Every place is `x,y,z`.
use crate::{
    audio::Audio,
    game::Game,
    gpu::Gpu,
    render::{Quality, Renderer},
    types::*,
    ui::Screen,
};

/// Hits whatever can be broken at a place, as a shot from there would.
fn smash(g: &mut Game, eye: Vec3, at: Vec3) {
    let mut ev = vec![Event::Burst(Burst::Impact, at, (eye - at).normalize_or(Vec3::Y))];
    for (kind, p) in g.world.smash(crate::world::breakables::Rush { feet: eye, ..Default::default() }, |_, _| None, &mut g.ph, &mut ev) {
        g.enemies.leave(kind, p);
    }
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
    let size = if postcard { (480, 270) } else { (960, 540) };
    let gpu = Gpu::new(None, size).expect("a GPU");
    let quality = match std::env::var("VIEWS_QUALITY").as_deref() {
        Ok("lowest") => Quality::Lowest,
        Ok("ultra") => Quality::Ultra,
        _ => Quality::High,
    };
    let mut r = Renderer::new(&gpu, quality);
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
    // `VIEWS_TIME` is the hour of the level, which decides the weather, and `VIEWS_LAMP` turns her flashlight on.
    if let Some(t) = std::env::var("VIEWS_TIME").ok().and_then(|t| t.parse().ok()) {
        g.world.state.time = t;
    }
    for shot in list.split(';').filter(|s| !s.trim().is_empty()) {
        let (name, rest) = shot.split_once(':').expect("name:eye>target");
        let p: Vec<_> = rest.split('>').map(point).collect();
        let (eye, target) = (p[0], p[1]);
        let stand = p.get(2).copied();
        for _ in 0..90 {
            g.player.respawn(stand.unwrap_or(eye), dir_yaw(target - eye));
            g.player.lamp = std::env::var_os("VIEWS_LAMP").is_some();
            g.update(crate::game::STEP + 1e-6, &Input::default(), &mut audio);
        }
        // `VIEWS_FILM` lists the steps at which more pictures of the same view are taken, `VIEWS_SMASH` what a shot hits before the first.
        let film: Vec<u32> = std::env::var("VIEWS_FILM").map(|s| s.split(',').map(|n| n.trim().parse().expect("a step")).collect()).unwrap_or(vec![0]);
        if let Ok(at) = std::env::var("VIEWS_SMASH") {
            smash(&mut g, eye, point(&at));
        }
        let mut step = 0;
        for stop in film.iter().copied() {
            for _ in step..stop {
                g.player.respawn(stand.unwrap_or(eye), dir_yaw(target - eye));
                g.update(crate::game::STEP + 1e-6, &Input::default(), &mut audio);
            }
            step = stop;
            let name = if film.len() > 1 { format!("{}_{stop:04}", name.trim()) } else { name.to_string() };
            g.cam.cam.eye = eye;
            g.cam.cam.target = target;
            let mut f = g.frame(size, &crate::input::TouchView::default(), Device::KeyboardMouse);
            if stand.is_none() {
                f.skinned.clear();
            }
            f.ui = UiFrame::default();
            r.render(&gpu, &view, &f);
            if postcard {
                let pixels = image::RgbaImage::from_raw(size.0, size.1, gpu.pixels(&tex).unwrap()).unwrap();
                image::DynamicImage::ImageRgba8(pixels).into_rgb8().save(out.join(format!("{}.jpg",name.trim()))).unwrap();
            } else {
                gpu.save_png(&tex, &out.join(format!("{}.png", name.trim()))).expect("a writable folder");
            }
            println!("{name}: {} draws, {} lights, {} particles", f.draws.len(), f.lights.len(), f.particles.len());
        }
    }
}
