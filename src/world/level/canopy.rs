//! The two feeder branches can be set in either order. The lip may be
//! turned early. Restoring the second feeder then drops both return spans.
use super::{build::*, heights::*, shapes::Frame3};
use crate::{
    chapter::Chapter,
    types::*,
    world::{SpawnKind, terrain},
};
use Flag::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(120., 6., 0.);
const B: Vec3 = vec3(200., 10., 135.);
const C: Vec3 = vec3(40., 24., 220.);
const D: Vec3 = vec3(365., 4., 95.);
const E: Vec3 = vec3(210., 32., 310.);
const F: Vec3 = vec3(410., 46., 265.);
const G: Vec3 = vec3(410., 55., 410.);
const H: Vec3 = vec3(240., 61., 415.);
const J: Vec3 = vec3(55., 16., 100.);
const K: Vec3 = vec3(335., 8., 0.);
const L: Vec3 = vec3(70., 39., 355.);
const M: Vec3 = vec3(365., 22., 185.);
const N: Vec3 = vec3(280., 38., 205.);
const O: Vec3 = vec3(510., 50., 340.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Canopy,
        sky_top: vec3(0.16, 0.48, 0.63),
        sky_horizon: vec3(0.94, 0.93, 0.71),
        fog_color: vec3(0.57, 0.79, 0.73),
        fog_density: 0.006,
        ambient: vec3(0.56, 0.67, 0.68),
        ..super::sky::outdoors()
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.canopy";
    b.level.rules.joins = vec![
        (vec![Weir], Trunk),
        (vec![Sluice], Trunk),
        (vec![Tension, ScreenOff, Cable, Reed, ForkSet], Filled),
        (vec![Perch, Beat, FarDrain, NearStop], Pawl),
    ];
    for (i, (p, next)) in [
        (A, B),
        (B, J),
        (J, C),
        (C, L),
        (L, C),
        (K, D),
        (D, M),
        (M, E),
        (E, B),
        (N, F),
        (F, O),
        (O, G),
        (G, H),
        (H, E),
    ]
    .into_iter()
    .enumerate()
    {
        terrace(b, p, next - p, 100 + i as u32, p == K || p == D, true);
        if p == J || p == D {
            post(b, p, Z, SpawnKind::Sentinel, 121 + i as u32);
        }
    }
    // The hollow trunk passes above the low roads before bending south.
    let saddle = vec3(210., 31., -43.);
    b.solid(
        Mat::Wood,
        saddle - vec3(15.23, 1.6, 15.),
        saddle + vec3(15.23, 0., 15.),
    );

    road(b, C, saddle, Some(Trunk), 4., true);
    road(b, saddle, K, None, 0., true);
    for (a, c, lock) in [
        (A, B, None),
        (B, J, None),
        (J, C, None),
        (B, K, None),
        (K, D, None),
        (C, L, Some(Tension)),
        (L, E, Some(Cable)),
        (D, M, Some(ScreenOff)),
        (M, E, Some(Reed)),
        (E, B, Some(Filled)),
        (B, N, Some(Filled)),
        (N, F, Some(Perch)),
        (F, O, None),
        (O, G, Some(Beat)),
        (G, H, Some(Pawl)),
        (E, H, Some(BronzeSeed)),
    ] {
        road(b, a, c, lock, 0., true);
    }
    bypass(b, J, C, -23., 5., Mat::Wood);
    bypass(b, K, D, 24., -2., Mat::Rock);
    bath(b, D);
    for (p, dir, prompt, needs, sets) in [
        (J, -X, "prompt.weir", None, Weir),
        (K, X, "prompt.latch", None, Sluice),
        (C, X, "prompt.spool", Some(Weir), Tension),
        (D + X * 29., X, "prompt.screen", Some(Sluice), ScreenOff),
        (L, Z, "prompt.cable", Some(Tension), Cable),
        (M, X, "prompt.latch", Some(ScreenOff), Reed),
        (E, Z, "prompt.lip", None, ForkSet),
        (N, Z, "prompt.latch", Some(Filled), Perch),
        (O, X, "prompt.drum", Some(Perch), Beat),
        (G, Z, "prompt.drain_open", Some(Beat), FarDrain),
        (G, X, "prompt.drain_shut", Some(Beat), NearStop),
        (H, Z, "prompt.collect", Some(Pawl), BronzeSeed),
    ] {
        device(b, p + dir * 5., dir, prompt, needs, sets);
    }
    exit(b, H, BronzeSeed);
    b.item(Pickup::Secret, C - X * 13. + Y * 0.61);
    b.item(Pickup::Secret, F - X * 13. + Y * 0.61);
    b.item(Pickup::Medkit, K - Z * 4. + Y * 0.55);
    garden(b);
}

fn garden(b: &mut Builder) {
    // The same stepped catch basin below the entry trough and at the stair.
    for p in [A - X * 7., B - X * 8. + Z * 7., E + X * 7. + Z * 6.] {
        b.buf(Mat::Stone, p).lathe(
            Frame3::at(p),
            &[
                (2., -0.4),
                (2.2, 0.6),
                (3., 0.9),
                (3., 1.6),
                (2.6, 1.6),
                (1.9, 0.7),
                (0., 0.7),
            ],
            24,
            false,
        );
        for i in 0..10 {
            let a = i as f32 * 0.53;
            let step = p + vec3(a.cos() * 3.5, 6. + i as f32 * 0.28, a.sin() * 3.5);
            lift(b, step, vec3(1.1, 0.15, 1.1), Mat::Wood, -Y * 5.8, Filled);
        }
        b.buf(Mat::Wood, p)
            .tube(&[p + Y * 7., p + Y * 9. - X * 13.], 0.53, 0.74, 12);
    }
    // Split fig over the hanging garden, with the mill race below.
    let crown = B + vec3(-22., -36., 29.);
    for s in [-1., 1.] {
        let fork = crown + X * 12. * s + Y * 81.;
        b.buf(Mat::Wood, crown).tube(
            &[crown, crown + Y * 43., fork, fork + Y * 14. - X * s * 8.],
            7.,
            3.,
            14,
        );
        terrain::tree(b, fork, 20., 14., 0.3, if s < 0. { 81 } else { 82 });
    }
    for (p, d, w) in [
        (A - X * 7. + Y * 7., -X, 1.3),
        (C + X * 10. + Y * 11., -X, 2.6),
        (N - Z * 16., -Z, 6.),
    ] {
        terrain::waterfall(b, p, d, w, p.y + 14., 1.6);
    }
    let axle = C + X * 8. + Y * 6.;
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        let spoke = vec3(0., a.cos(), a.sin());
        let rim = axle + spoke * 5.5;
        b.buf(Mat::Wood, axle).tube(&[axle, rim], 0.21, 0.18, 9);
        b.buf(Mat::Wood, rim).bevel_box(
            Frame3 {
                at: rim,
                rot: Quat::from_rotation_x(a),
            },
            vec3(2., 0.2, 1.4),
            0.08,
        );
    }
    b.buf(Mat::Trim, axle)
        .tube(&[axle - X * 2., axle + X * 3.], 0.65, 0.65, 12);
    for (p, k) in [
        (J, Weir),
        (K, Sluice),
        (D + X * 29., ScreenOff),
        (M, Reed),
        (N, Perch),
    ] {
        let q = p + X * 7. + Z * 3.;
        lift(b, q + Y * 1.2, vec3(0.42, 1.23, 2.7), Mat::Wood, Y * 3., k);
    }
    for (p, k) in [
        (G + Z * 8., FarDrain),
        (G + X * 8., NearStop),
        (O + X * 8., Beat),
    ] {
        for i in 0..5 {
            let foot = p + vec3(-0.83, 0., 0.83) * i as f32;
            let h = 6. + i as f32;
            b.buf(Mat::Wood, p)
                .tube(&[foot + Y * 2., foot + Y * h], 0.51, 0.44, 12);
            lift(
                b,
                foot + Y * 1.94,
                vec3(0.53, 0.13, 0.53),
                Mat::Trim,
                -Y * 1.4,
                k,
            );
        }
    }
    for (i, p) in [C, L, F, O, G, H].into_iter().enumerate() {
        for s in [-1., 1.] {
            let at = p + vec3(s * 8., -1., 9.);
            terrain::tree(b, at, 16., 8., 0.29, 800 + i as u32);
            b.buf(Mat::Wood, p)
                .tube(&[at, at + Y * 10., p + Z * 9. + Y * 14.], 2., 0.65, 9);
        }
    }
    b.water_rect(vec2(-300., -260.), vec2(810., 720.), -14., 5.);
    for i in 0..170 {
        let p = vec3(
            terrain::hash(i, 2, 8) * 690. - 80.,
            -25.,
            terrain::hash(i, 6, 9) * 590. - 80.,
        );
        if b.level
            .route
            .iter()
            .all(|l| p.with_y(l.from.y).distance((l.from + l.to) * 0.5) > 22.)
            && b.level
                .checkpoints
                .iter()
                .all(|c| p.with_y(c.pos.y).distance(c.pos) > 31.)
        {
            terrain::tree(
                b,
                p,
                38. + terrain::hash(i, 9, 0) * 42.,
                13.,
                0.24,
                i as u32 + 531,
            );
        }
    }
}

// Weather moves in world space. Crossing a cell boundary wraps just the
// drops at the far edge of the volume, preserving motion near the camera.
pub(super) fn rain(frame: &mut Frame) {
    let eye = frame.camera.eye;
    let span = vec3(26., 18., 26.);
    for i in 0..380 {
        let h = |k| terrain::hash(i, k, 81);
        let drift = vec3(1., -13. - 4. * h(3), 0.4);
        let pos = vec3(h(0), h(1), h(2)) * span + drift * frame.time;
        let d = pos - eye;
        let d = d - (d / span).round() * span;
        if d.length_squared() < 2. {
            continue;
        }
        frame.particles.push(Particle {
            pos: eye + d,
            size: 0.027,
            rot: 0.,
            color: vec4(0.79, 0.9, 1., 0.39),
            sprite: Sprite::Soft,
            additive: false,
            stretch: drift * 0.035,
        });
    }
}
