//! Films the animals from close by, to judge shapes and movement:
//!
//!     FILM="birds 3 dist=1.2 start=60 every=4 count=12 kaia=0,0,20>0,0,0 speed=6" FILM_OUT=dir cargo test film -- --ignored
//!
//! The camera follows one animal: `birds`, `gliders`, `butterflies`, `insects`, `lizards` or `rabbits`, and its number. `kaia` is the way she goes from
//! the frame `start` on.
use super::Fauna;
use crate::{
    gpu::Gpu,
    render::{Quality, Renderer},
    types::*,
    world::{World, physics::Physics},
};

fn point(s: &str) -> Vec3 {
    let n: Vec<f32> = s.split(',').map(|n| n.parse().expect("a number")).collect();
    vec3(n[0], n[1], n[2])
}

fn subject(f: &Fauna, kind: &str, k: usize) -> Option<Vec3> {
    match kind {
        "birds" => f.flocks.birds().nth(k).map(|b| b.at + Vec3::Y * 0.07),
        "gliders" => f.gliders.get(k).and_then(|g| g.birds(f.time).next()).map(|b| b.0),
        "butterflies" => f.flutterers.all().nth(k).map(|b| b.at),
        "insects" => f.insects.all().nth(k),
        "lizards" => f.lizards.get(k).map(|l| l.at()),
        _ => f.rabbits.get(k).map(|r| r.at + Vec3::Y * 0.13),
    }
}

#[test]
#[ignore = "needs a GPU and the FILM variable"]
fn film() {
    let film = std::env::var("FILM").expect("FILM");
    let out = std::path::PathBuf::from(std::env::var("FILM_OUT").expect("FILM_OUT"));
    let mut words = film.split_whitespace();
    let (kind, k) = (words.next().expect("a kind"), words.next().and_then(|n| n.parse().ok()).expect("a number"));
    let word = |name: &str| film.split_whitespace().find_map(|w| w.strip_prefix(name)?.strip_prefix('='));
    let number = |name: &str, default: f32| word(name).map_or(default, |v| v.parse().expect("a number"));

    let size = (640, 400);
    let gpu = Gpu::new(None, size).expect("a GPU");
    let mut r = Renderer::new(&gpu, Quality::High);
    let mut ph = Physics::new();
    let mut w = World::new(&gpu, &mut r, &mut ph, crate::chapter::tested());
    let tex = gpu.offscreen();
    let view = tex.create_view(&Default::default());
    let (start, every, count) = (number("start", 0.0) as u32, number("every", 4.0) as u32, number("count", 12.0) as u32);
    let first = subject(&w.fauna, kind, k).expect("an animal");
    let way: Vec<Vec3> = word("kaia").map_or(vec![first + vec3(0.0, 0.0, 25.0)], |v| v.split('>').map(point).collect());
    let (from, to) = (way[0], way[way.len() - 1]);
    let (dist, angle) = (number("dist", 1.2), number("angle", 0.6));
    let mut eye = first + vec3(angle.sin(), 0.35, angle.cos()) * dist;
    let mut focus = first;
    for n in 0..start + every * count {
        let gone = (n.saturating_sub(start)) as f32 / 60.0 * number("speed", 0.0);
        let pos = from + (to - from).normalize_or_zero() * gone.min(from.distance(to));
        let vel = if n > start && gone < from.distance(to) { (to - from).normalize_or_zero() * number("speed", 0.0) } else { Vec3::ZERO };
        w.guest = Presence { pos, vel, crouching: word("crouch").is_some() };
        w.update(1.0 / 60.0, &mut ph, pos, 9, &mut vec![]);
        ph.step(1.0 / 60.0);
        let Some(p) = subject(&w.fauna, kind, k) else { continue };
        // Follows smoothly, so that the animal moves inside the picture.
        focus = focus.lerp(p, if n < start { 1.0 } else { 0.25 });
        let wish = focus + (eye - focus).normalize_or(Vec3::Z) * dist;
        eye = if n < start { p + vec3(angle.sin(), 0.35, angle.cos()) * dist } else { wish };
        if n >= start && (n - start) % every == 0 {
            let camera = Camera { eye, target: focus, fov_y: 0.8, near: 0.05, far: 600.0 };
            let mut f = Frame { time: n as f32 / 60.0, camera, env: w.env, player_pos: pos, ..Default::default() };
            w.draw(&mut f);
            r.render(&gpu, &view, &f);
            gpu.save_png(&tex, &out.join(format!("{kind}{k}_{:03}.png", (n - start) / every))).expect("a writable folder");
        }
    }
}
