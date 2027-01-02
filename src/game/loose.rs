//! Looks at the loose things with her among them, to judge shapes, weight and movement:
//!
//!     LOOSE="all;run;kick;punch;shoot;blast" LOOSE_OUT=dir cargo test game::loose::film -- --ignored
//!
//! `all` draws every one of them from close by, the others film a few steps of what their name says.
use super::{Game, hunter::Orders, ring::Ring};
use crate::{
    chapter::Chapter,
    render::Quality,
    types::*,
    world::{
        breakables::Rush,
        level::build::{Builder, Level, Mat},
        level::shapes::{Buf, Frame3},
        level::wares::Ware,
        physics::Surface,
    },
};

const ALONG: [Ware; 30] = [
    Ware::Bucket(0), Ware::Bucket(1), Ware::Stool(0), Ware::Stool(1), Ware::Chair(0), Ware::Chair(1), Ware::Chair(2), Ware::Box(0), Ware::Box(1), Ware::Box(2),
    Ware::Ball(0), Ware::Ball(1), Ware::Ball(2), Ware::Melon(0), Ware::Melon(1), Ware::Calabash, Ware::Skull, Ware::Bone, Ware::Pan, Ware::Sack(0),
    Ware::Sack(1), Ware::Helmet(0), Ware::Helmet(1), Ware::Cog(0), Ware::Cog(1), Ware::Shield(0), Ware::Shield(1), Ware::Plank(0), Ware::Plank(1), Ware::Plank(2),
];

/// A paved yard with a wall at z = 9. She starts at z = -4 and looks at it.
fn yard(f: impl FnOnce(&mut Builder)) -> Level {
    let mut b = Builder::default();
    b.level.chapter = Chapter::Roots;
    b.solid_at(Mat::Paving, Frame3::at(-Vec3::Y * 0.5), vec3(24.0, 0.5, 24.0));
    b.solid_at(Mat::Stone, Frame3::at(vec3(0.0, 2.0, 9.5)), vec3(24.0, 2.0, 0.5));
    b.checkpoint(vec3(0.0, 0.0, -4.0), 0.0);
    f(&mut b);
    b.finish()
}
fn beam(b: &mut Builder, x: f32, z: f32, half: f32) {
    let mut g = Buf::default();
    for s in [-half, half] {
        g.tube(&[vec3(x + s, 0.0, z), vec3(x + s, 3.0, z)], 0.07, 0.07, 9);
    }
    g.tube(&[vec3(x - half - 0.2, 3.0, z), vec3(x + half + 0.2, 3.0, z)], 0.06, 0.06, 9);
    b.mesh_hull(&g, Surface::Wood);
    b.buf(Mat::Wood, Vec3::ZERO).append(&g, Mat4::IDENTITY);
}

/// Plays `steps` steps and takes a picture at those of `at`, from `eye` or from her own camera.
fn reel(name: &str, level: Level, view: Option<(Vec3, Vec3)>, at: &[usize], mut order: impl FnMut(&mut Game, usize) -> Orders) {
    let out = std::path::PathBuf::from(std::env::var("LOOSE_OUT").expect("LOOSE_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    const SIZE: (u32, u32) = (960, 540);
    let mut ring = Ring::new(level, SIZE, Quality::High);
    let tex = ring.gpu.offscreen();
    for _ in 0..60 {
        ring.play(Orders::default());
    }
    for n in 0..=at.iter().copied().max().unwrap_or(0) {
        if at.contains(&n) {
            let own = ring.g.cam.cam;
            if let Some((eye, target)) = view {
                (ring.g.cam.cam.eye, ring.g.cam.cam.target) = (eye, target);
            }
            let mut f = ring.g.frame(SIZE, &crate::input::TouchView::default(), Device::Gamepad);
            f.ui = UiFrame::default();
            ring.r.render(&ring.gpu, &tex.create_view(&Default::default()), &f);
            ring.gpu.save_png(&tex, &out.join(format!("{name}_{n:03}.png"))).unwrap();
            ring.g.cam.cam = own;
        }
        let o = order(&mut ring.g, n);
        ring.play(o);
    }
}

#[test]
#[ignore = "writes pictures"]
fn film() {
    let wanted = std::env::var("LOOSE").unwrap_or_else(|_| "all;run;kick;punch;shoot;blast".into());
    let near = |b: &mut Builder| {
        for (w, x, z) in [(Ware::Stool(0), -0.5, 0.0), (Ware::Bucket(0), 0.35, 0.1), (Ware::Ball(0), 0.0, 1.0), (Ware::Box(0), -0.3, 2.0), (Ware::Chair(0), 0.4, 2.6), (Ware::Urn(0), -0.1, 3.4), (Ware::Melon(0), 0.5, 3.6)] {
            b.loose(w, vec3(x, 0.0, z), x * 3.0, 1.0);
        }
    };
    for name in wanted.split(';') {
        match name {
            "all" => {
                for (row, set) in ALONG.chunks(5).enumerate() {
                    let level = yard(|b| {
                        for (k, w) in set.iter().enumerate() {
                            let p = vec3((k as f32 - 2.0) * -0.85, 0.0, 0.0);
                            if matches!(w, Ware::Plank(_) | Ware::Shield(_)) { b.lean(*w, p.with_z(9.0), Vec3::NEG_Z, 1.0) } else { b.loose(*w, p, PI + 0.35, 1.0) };
                        }
                    });
                    let z = if row == 5 { 8.5 } else { 0.0 };
                    reel(&format!("all{row}"), level, Some((vec3(0.0, 1.25, z - 3.1), vec3(0.0, 0.36, z))), &[0], |g, _| {
                        g.player.pos.x = 9.0;
                        Orders::default()
                    });
                }
                let level = yard(|b| {
                    beam(b, 0.0, 0.0, 2.7);
                    for k in 0..3 {
                        b.swing(Ware::Sign(k), vec3(k as f32 * 0.85 - 2.2, 3.0, 0.0), 0.5, PI, 1.0);
                    }
                    b.swing(Ware::Bell, vec3(0.35, 3.0, 0.0), 0.6, PI, 1.0);
                    b.dummy(vec3(1.2, 3.0, 0.0), 1.25, PI);
                    b.dummy_at_rest(vec3(2.2, 0.0, 0.3), PI);
                });
                reel("all6", level, Some((vec3(0.2, 1.7, -4.4), vec3(0.0, 1.55, 0.0))), &[0], |g, _| {
                    g.player.pos.x = 9.0;
                    Orders::default()
                });
            }
            "run" => reel("run", yard(near), Some((vec3(-4.6, 1.9, 1.2), vec3(0.0, 0.5, 1.8))), &[30, 42, 54, 66, 78, 90, 110, 160], |_, _| Orders { wish: Vec3::Z, ..Default::default() }),
            "kick" | "punch" => {
                let kick = name == "kick";
                let level = yard(|b| {
                    b.loose(Ware::Bucket(0), vec3(-0.15, 0.0, -3.1), 0.3, 1.0);
                    b.loose(Ware::Stool(1), vec3(0.35, 0.0, -3.0), 0.3, 1.0);
                    b.loose(Ware::Calabash, vec3(0.05, 0.0, -2.6), 0.3, 1.0);
                });
                reel(name, level, Some((vec3(-4.2, 1.6, -3.4), vec3(0.0, 0.7, -1.9))), &[0, 10, 18, 26, 34, 42, 54, 70, 90, 140], move |_, n| Orders {
                    melee: if kick { n % 24 < 4 && n < 90 } else { n < 4 },
                    ..Default::default()
                });
            }
            "shoot" => {
                let level = yard(|b| {
                    beam(b, 0.0, 1.0, 1.4);
                    b.dummy(vec3(-0.6, 3.0, 1.0), 1.25, PI);
                    b.swing(Ware::Sign(0), vec3(0.7, 3.0, 1.0), 0.5, PI, 1.0);
                    b.loose(Ware::Bucket(1), vec3(0.6, 0.0, 1.3), 0.3, 1.0);
                    b.lean(Ware::Plank(0), vec3(1.8, 0.0, 9.0), Vec3::NEG_Z, 1.0);
                });
                let marks = [vec3(-0.4, 1.5, 1.0), vec3(0.55, 2.3, 1.0), vec3(0.65, 0.2, 1.3)];
                reel("shoot", level, Some((vec3(1.6, 1.7, -2.9), vec3(0.0, 1.1, 1.4))), &[0, 24, 30, 36, 44, 52, 62, 72, 84, 110, 130, 150], move |_, n| Orders {
                    sight: Some(marks[(n / 50).min(2)]),
                    fire: n % 50 > 16,
                    ..Default::default()
                });
            }
            "blast" => reel("blast", yard(near), Some((vec3(-5.6, 2.6, -0.6), vec3(0.0, 0.8, 2.2))), &[0, 3, 8, 14, 22, 32, 46, 64, 100, 180], |g, n| {
                if n == 1 {
                    let mut ev = vec![Event::Burst(Burst::Explosion, vec3(0.1, 0.1, 1.5), Vec3::Y)];
                    g.world.stir(Rush { feet: g.player.pos, ..Default::default() }, |_, _| None, &[], &mut ev);
                    g.particles.burst(Burst::Explosion, vec3(0.1, 0.1, 1.5), Vec3::Y);
                }
                Orders::default()
            }),
            _ => panic!("no scene {name}"),
        }
    }
}
const PI: f32 = std::f32::consts::PI;
