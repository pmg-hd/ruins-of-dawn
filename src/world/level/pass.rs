//! The Thawing Choir. The spring and the high arcade supply independent
//! pipes. The service ladder is optional even after a checkpoint restore.
use super::{build::*, heights::*, shapes::Frame3, town};
use crate::{
    chapter::Chapter,
    types::*,
    world::{SpawnKind, terrain},
};
use Flag::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(245., 3., -42.);
const B: Vec3 = vec3(230., 23., 110.);
const C: Vec3 = vec3(47., 31., 158.);
const D: Vec3 = vec3(460., 44., 115.);
const E: Vec3 = vec3(270., 62., 278.);
const F: Vec3 = vec3(304., 91., 405.);
const G: Vec3 = vec3(72., 53., 310.);
const H: Vec3 = vec3(545., 114., 390.);
const J: Vec3 = vec3(139., 11., -8.);
const K: Vec3 = vec3(75., 25., 81.);
const L: Vec3 = vec3(394., 32., -4.);
const M: Vec3 = vec3(149., 47., 243.);
const N: Vec3 = vec3(475., 58., 257.);
const O: Vec3 = vec3(441., 101., 380.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Pass,
        sky_top: vec3(0.08, 0.26, 0.57),
        sky_horizon: vec3(1., 0.83, 0.73),
        sun_dir: vec3(-0.47, -0.55, 0.69),
        sun_color: vec3(1., 0.81, 0.7),
        ambient: vec3(0.52, 0.64, 0.88),
        fog_color: vec3(0.73, 0.82, 0.95),
        fog_density: 0.0037,
        ..super::sky::outdoors()
    }
}

pub(super) fn wind(p: Vec3, t: f32) -> Vec3 {
    // Breaks in the parapet. The central hook and both landings are in the lee.
    let exposed = (p.x > 155. && p.x < 224. && p.z < 0.)
        || (p.x > 390. && ((15.0..43.).contains(&p.z) || (71.0..96.).contains(&p.z)))
        || (p.z > 350. && ((457.0..479.).contains(&p.x) || (507.0..527.).contains(&p.x)));
    let arcade = (D - L).with_y(0.).normalize();
    let sheltered = (p - L).dot(Y.cross(arcade)) < -6. && p.x > 390. && p.z < 96.;
    if !exposed || sheltered {
        return Vec3::ZERO;
    }
    let gust = ((t * 0.94).sin() * 2.4).clamp(0., 1.);
    if p.z > 350. {
        Z * gust * 9.
    } else {
        X * gust * 9.
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.pass";
    b.level.rules.joins = vec![(vec![Heat, Vent, Trap, Flue, LowBaffle, HighBaffle], Thaw)];
    for (i, (p, next)) in [
        (A, J),
        (J, B),
        (B, K),
        (K, C),
        (C, M),
        (M, E),
        (L, D),
        (D, N),
        (N, E),
        (E, F),
        (F, O),
        (G, B),
        (O, H),
        (H, O),
    ]
    .into_iter()
    .enumerate()
    {
        terrace(b, p, next - p, 200 + i as u32, p == K || p == L, false);
        if p == K || p == L {
            post(b, p, Z, SpawnKind::Sentinel, 150 + i as u32);
        }
    }
    for (a, c, lock) in [
        (A, J, None),
        (J, B, Some(BellRope)),
        (B, K, None),
        (K, C, Some(Stove)),
        (B, L, None),
        (L, D, Some(Cloth)),
        (C, M, Some(Heat)),
        (D, N, Some(Vent)),
        (M, E, Some(Trap)),
        (N, E, Some(Flue)),
        (C, B, Some(Heat)),
        (D, B, Some(Vent)),
        (E, F, Some(Thaw)),
        (F, G, None),
        (G, B, Some(Ladder)),
        (F, O, Some(WindDrive)),
        (O, H, Some(BellStop)),
    ] {
        road(b, a, c, lock, if a == G { 22. } else { 0. }, false);
    }
    bypass(b, B, K, -16., 3., Mat::Wood);
    bath(b, C);
    for (p, dir, prompt, needs, sets) in [
        (J, -X, "prompt.rope", None, BellRope),
        (K, -X, "prompt.stove", None, Stove),
        (L, X, "prompt.cloth", None, Cloth),
        (C - X * 29., -X, "prompt.heat", Some(Stove), Heat),
        (D, X, "prompt.vent", Some(Cloth), Vent),
        (M, Z, "prompt.trap", Some(Heat), Trap),
        (N, X, "prompt.flue", Some(Vent), Flue),
        (E, -Z, "prompt.baffle", Some(Trap), LowBaffle),
        (E - Z * 4., X, "prompt.baffle", Some(Flue), HighBaffle),
        (F, Z, "prompt.winddrive", Some(Thaw), WindDrive),
        (G, -X, "prompt.rung", None, Ladder),
        (O, Z, "prompt.bellstop", Some(WindDrive), BellStop),
        (H, Z, "prompt.collect", Some(BellStop), EngravedChime),
    ] {
        device(b, p + dir * 5., dir, prompt, needs, sets);
    }
    exit(b, H, EngravedChime);
    b.item(Pickup::Secret, M - X * 12. + Y * 0.58);
    b.item(Pickup::Secret, G + Z * 12. + Y * 0.58);
    b.item(Pickup::Medkit, B + Z * 6. + Y * 0.6);
    skyline(b);
}

fn skyline(b: &mut Builder) {
    // Snow shelves under the upper paths, exposing the gorge below the loft.
    for i in 0..55 {
        let p = vec3(
            terrain::hash(i, 2, 4) * 610. - 40.,
            -95.,
            terrain::hash(i, 1, 3) * 500. - 60.,
        );
        let rise = (p.z * 0.14).max(0.) + 85. + terrain::hash(i, 6, 0) * 22.;
        town::ice_peak(b, p, 58. + terrain::hash(i, 8, 5) * 67., rise, i + 75);
    }
    for i in 0..39 {
        let angle = i as f32 * std::f32::consts::TAU / 39.;
        let p = vec3(265., -52., 190.)
            + vec3(angle.cos(), 0., angle.sin()) * (435. + terrain::hash(i, 1, 7) * 98.);
        town::ice_peak(
            b,
            p,
            105. + terrain::hash(i, 3, 7) * 72.,
            176. + terrain::hash(i, 2, 7) * 198.,
            i + 18,
        );
    }
    for (i, p) in [A, B, C, D, E, F, G, H, J, K, L, M, N, O]
        .into_iter()
        .enumerate()
    {
        town::ice_peak(b, p.with_y(-58.), 52., p.y + 52., 30 + i as i32);
    }
    for (p, r, h) in [(J, 1., 6.), (O, 2., 10.), (H, 1.25, 8.)] {
        let head = p + Z * 8. + Y * h;
        for s in [-1., 1.] {
            b.column(head - Y * h + X * s * 4., h, 0.68);
        }
        b.buf(Mat::Wood, head)
            .tube(&[head - X * 5., head + X * 5.], 0.44, 0.44, 9);
        b.buf(Mat::Trim, head).lathe(
            Frame3::at(head),
            &[
                (r * 0.85, -r * 2.),
                (r, -r * 2.),
                (r * 0.65, -r * 1.33),
                (r * 0.52, -r * 0.55),
                (0.2, 0.),
                (0., 0.),
            ],
            24,
            false,
        );
        b.buf(Mat::Wood, head)
            .tube(&[head, head - Y * (h - 1.2)], 0.09, 0.09, 8);
    }
    // Windbreaks along the arcade. A sheltered snow shelf parallels the exposed span.
    let dir = (D - L).with_y(0.).normalize();
    let side = Y.cross(dir);
    let entry = L + dir * 39. + Y * 3.;
    let end = (L + D) * 0.5 - dir * 7. - Y * 0.25;
    // Branch at grade on both sides so neither approach cuts through
    // the main walkway or leaves a one-way step at the junction.
    let from = entry - side * 11.;
    let to = end - side * 11.;
    let shelf = from.lerp(to, 0.5);
    for (a, c) in [(entry, from), (from, shelf), (shelf, to), (to, end)] {
        span(b, a, c, 3.2, Mat::Marble, None);
    }
    for p in [shelf, entry, end] {
        let foot = p + side * 2.4;
        b.buf(Mat::Stone, p)
            .tube(&[foot - Y, foot + Y * 4.], 0.77, 0.62, 9);
    }
    for p in [B, K, L, D, G, N, F, H] {
        let roof = p + vec3(-7., 0., -7.);
        for x in [-3., 3.] {
            for z in [-3., 3.] {
                b.column(roof + vec3(x, 0., z), 6., 0.5);
            }
        }
        let c = vec2(roof.x, roof.z);
        town::roof(b, c - vec2(4., 4.), c + vec2(4., 4.), roof.y + 6., 1.2, 0.9);
    }
    for (p, flag) in [
        (K, Stove),
        (C - X * 29., Heat),
        (D, Vent),
        (M, Trap),
        (N, Flue),
        (E, HighBaffle),
        (E - X * 13., LowBaffle),
    ] {
        let bend = p + vec3(7., 2., 7.);
        let top = bend + Y * 8.;
        b.buf(Mat::Trim, bend).tube(
            &[bend - X * 4. - Y * 3., bend - X * 4., bend, top],
            0.76,
            0.76,
            12,
        );
        for i in [0., 1., 6.] {
            b.buf(Mat::Wood, bend).lathe(
                Frame3::at(bend + Y * i),
                &[(0.74, 0.), (0.88, 0.), (0.88, 0.3), (0.74, 0.3)],
                12,
                false,
            );
        }
        lift(b, top, vec3(1., 0.27, 1.), Mat::Marble, X * 2.4, flag);
    }
    let hearth = C - X * 35. - Z * 3.;
    b.buf(Mat::Stone, hearth).lathe(
        Frame3::at(hearth),
        &[
            (3., 0.),
            (2.7, 3.),
            (1.6, 5.),
            (1.4, 16.),
            (1.8, 16.3),
            (1.8, 17.),
            (1., 17.),
            (1., 13.),
        ],
        24,
        false,
    );
    for p in [A, J, L, D, O, H] {
        for i in 0..3 {
            let foot = p + vec3(8. + i as f32 * 2., 0., -5.);
            let high = foot + Y * (9. - i as f32 * 1.6);
            b.buf(Mat::Wood, foot).tube(&[foot, high], 0.13, 0.09, 8);
            b.show_tinted(
                Mat::Cloth,
                high - vec3(0., 1.3, 0.06),
                high + vec3(3.3, 0., 0.06),
                vec3(0.71, 0.16, 0.08),
            );
        }
    }
    // Steam engine above the open loft.
    let hub = E + Z * 9. + Y * 14.;
    for s in [-1., 1.] {
        b.column(hub + Z * s * 1.7 - Y * 14., 14., 0.86);
    }
    let mut wheel = Model::new();
    for i in 0..18 {
        let a = i as f32 * std::f32::consts::TAU / 18.;
        let rim = vec3(a.cos(), a.sin(), 0.) * 10.;
        buf(&mut wheel, Mat::Wood).tube(&[Vec3::ZERO, rim], 0.36, 0.23, 9);
        buf(&mut wheel, Mat::Trim).bevel_box(
            Frame3 {
                at: rim,
                rot: Quat::from_rotation_z(a),
            },
            vec3(0.61, 1.8, 1.1),
            0.05,
        );
    }
    buf(&mut wheel, Mat::Trim).tube(&[-Z * 2.5, Z * 2.5], 1.4, 1.4, 16);
    let model = b.model(wheel);
    b.level.flywheel = Some((model, hub));
    lift(
        b,
        hub - Y * 10.,
        vec3(5., 1.4, 1.35),
        Mat::Marble,
        -Y * 7.,
        Thaw,
    );
}

// Wind-driven flurries and pressure at the mouths of the two pipes.
pub(super) fn weather(f: &mut Frame, flags: &std::collections::BTreeSet<Flag>) {
    let eye = f.camera.eye;
    let gust = wind(eye, f.time);
    for i in 0..270 {
        let h = |k| terrain::hash(i, k, 97);
        let a = f.time * (0.27 + h(6)) + h(3) * 6.;
        let d = vec3(h(1), h(2), h(4)) * 32. - eye
            + vec3(a.sin() + f.time, -f.time * (0.7 + h(0)), a.cos())
            + gust * 0.17;
        let d = d - (d / 32.).round() * 32.;
        if d.length_squared() > 215. || d.length_squared() < 2. {
            continue;
        }
        f.particles.push(Particle {
            pos: eye + d,
            size: 0.05 + h(7) * 0.08,
            rot: a,
            color: vec4(0.93, 0.96, 1., 0.72),
            sprite: Sprite::Soft,
            additive: false,
            stretch: gust * 0.024,
        });
    }
    for (p, key) in [
        (C - X * 29., Heat),
        (D, Vent),
        (M, Trap),
        (N, Flue),
        (E, HighBaffle),
        (E - X * 13., LowBaffle),
    ] {
        if !flags.contains(&key) || p.distance(eye) > 95. {
            continue;
        }
        for i in 0..15 {
            let t = (f.time * 0.48 + i as f32 / 15.).fract();
            f.particles.push(Particle {
                pos: p + vec3(7. + t * t * 3., 10. + t * 7., 7.),
                size: 1. + 3. * t,
                rot: t * 2.,
                color: vec4(0.88, 0.92, 1., (1. - t) * 0.45),
                sprite: Sprite::Smoke,
                additive: false,
                stretch: Vec3::ZERO,
            });
        }
    }
}
