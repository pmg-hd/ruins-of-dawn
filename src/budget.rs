//! What a frame costs at the lowest quality, for phones with little power.
use crate::{audio::Audio, game::Game, gpu::Gpu, input::TouchView, render::{Ink, Quality, Renderer}, types::*, ui::Screen};
use std::time::Instant;

/// Prints for every checkpoint: milliseconds of a step, of building the frame and of recording it, then draw calls and triangles per pass.
/// Times only mean something in a release build: `cargo test --release budget -- --ignored --nocapture`.
#[test]
#[ignore = "prints a table"]
fn cost_of_every_checkpoint() {
    let size = (1612, 720);
    let gpu = Gpu::new(None, size).expect("a software renderer will do");
    let view = gpu.offscreen().create_view(&Default::default());
    let mut r = Renderer::new(&gpu, if std::env::var("HIGH").is_ok() { Quality::High } else if std::env::var("LOW").is_ok() { Quality::Low } else { Quality::Lowest });
    r.measure = true;
    // `INK=1` adds the contours of the world, which small phones have to ask for; `INK=0` takes them away.
    r.tuning.ink = std::env::var("INK").ok().map(|v| if v == "0" { Ink::Off } else { Ink::Full });
    r.tuning.geometry = crate::render::geometry_wanted();
    // Lets the resolution follow the load, which here is far too high for any.
    r.adaptive = std::env::var("ADAPT").is_ok();
    let t = Instant::now();
    let (mut g, mut audio) = (Game::new(&gpu, &mut r, crate::chapter::tested()), Audio::new(None));
    g.ui.screen = Screen::Play;
    g.fit_clothes(&gpu, &mut r);
    println!("loaded in {:.2} s", t.elapsed().as_secs_f32());
    println!("cp   step  frame record    gpu |  near shadows    far shadows          scene       outlines        scenery    transparent | lights");
    let only: Option<u32> = std::env::var("ONLY").ok().and_then(|v| v.parse().ok());
    for c in (0..g.world.checkpoints.len() as u32).filter(|c| only.is_none_or(|o| o == *c)) {
        g.warp(c);
        let stand = Input::default();
        let run = Input { mv: Vec2::Y, ..Default::default() };
        let (mut step, mut build, mut record, mut paint) = (vec![], vec![], vec![], vec![]);
        for n in 0..90 {
            let t = Instant::now();
            g.update(1.0 / 60.0 + 1e-6, if n < 40 { &run } else { &stand }, &mut audio);
            step.push(t.elapsed().as_secs_f32() * 1000.0);
            let t = Instant::now();
            let f = g.frame(size, &TouchView::default(), Device::Touch);
            build.push(t.elapsed().as_secs_f32() * 1000.0);
            if n % 10 != 9 { continue }
            let t = Instant::now();
            r.render(&gpu, &view, &f);
            record.push(t.elapsed().as_secs_f32() * 1000.0);
            let t = Instant::now();
            gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("done");
            paint.push(t.elapsed().as_secs_f32() * 1000.0);
            if n == 89 {
                let middle = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); v[v.len() / 2] };
                print!("{c:2} {:6.2} {:6.2} {:6.2} {:6.0} |", middle(&mut step), middle(&mut build), middle(&mut record), middle(&mut paint));
                r.load.iter().for_each(|[draws, triangles]| print!(" {draws:4} {triangles:8} "));
                println!("| {}", f.lamps.len() + f.lights.len());
            }
        }
    }
    println!("GPU by itself (shadows, scene, rest): {:.1?} ms", r.gpu_times());
    println!("resolution: {:?}", r.resolution());
}
