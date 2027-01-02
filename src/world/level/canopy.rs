//! La lluvia suspendida. Two independent feeder basins wrap around a
//! hollow fig. On the second visit the player climbs the moving leaves
//! through its heart and sees the same sites again from above.
use super::{
    build::*,
    craft::{
        flora::{orchid, tuft},
        pier, slab, stair, trunk,
    },
    heights::{self, Device},
    shapes::{Buf, Frame3},
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{SpawnKind, UseKind, Watch, physics::Surface, terrain},
};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BARK: Vec3 = vec3(0.72, 0.56, 0.48);
const A: Vec3 = vec3(0., 7., -52.);
const B: Vec3 = vec3(0., 10., 0.);
const J: Vec3 = vec3(-52., 13., 0.);
const C: Vec3 = vec3(-52., 19., 50.);
const L: Vec3 = vec3(-52., 26., 100.);
const K: Vec3 = vec3(52., 8., 0.);
const D: Vec3 = vec3(52., 8., 50.);
const M: Vec3 = vec3(52., 21., 100.);
const E: Vec3 = vec3(0., 24., 100.);
const N: Vec3 = vec3(0., 26., 50.);
const F: Vec3 = vec3(0., 33., 100.);
const O: Vec3 = vec3(0., 39., 150.);
const G: Vec3 = vec3(52., 45., 150.);
const H: Vec3 = vec3(52., 49., 100.);
const FLOWER: Vec3 = vec3(56., 49., 93.);

const STOPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, vec3(-0.39, 0., 0.92), None),
    (B, Z, None),
    (J, Vec3::NEG_X, None),
    (C, Vec3::NEG_X, Some(Weir)),
    (L, Z, Some(Tension)),
    (K, X, None),
    (D, X, Some(Sluice)),
    (M, X, Some(ScreenOff)),
    (E, Z, None),
    (N, Vec3::NEG_X, Some(Filled)),
    (F, Z, Some(Perch)),
    (O, Z, Some(Perch)),
    (G, Z, Some(Beat)),
    (H, Vec3::NEG_Z, Some(Pawl)),
];

mod cloudforest;
mod feeder;
mod fig;
mod forest;
mod grotto;
mod ground;
mod locks;
mod measures;
mod mill;
mod nursery;
mod orchid;
mod organ;
mod path;
mod petals;
mod returns;
mod rig;
mod springs;
mod staves;
mod swallow;
mod tackle;
#[cfg(test)]
mod tests;
mod weave;
pub(crate) use feeder::{Rain, objective};
pub(crate) use rig::Garden;

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Canopy,
        sky_top: vec3(0.11, 0.38, 0.57),
        sky_horizon: vec3(1., 0.91, 0.73),
        fog_color: vec3(0.53, 0.76, 0.69),
        fog_density: 0.0081,
        ambient: vec3(0.51, 0.65, 0.69),
        sun_dir: vec3(-0.57, -0.72, -0.43),
        sun_color: vec3(1., 0.86, 0.63),
        ..super::sky::outdoors()
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.canopy";
    b.level.rules.joins = vec![
        (vec![Weir], Trunk),
        (vec![Tension, ScreenOff, Cable, Reed, ForkSet], Filled),
        (vec![Perch, Beat, FarDrain, NearStop], Pawl),
    ];
    // The campaign stores these indices. Both branches can still reach
    // the other intake after a reload, from either order of discovery.
    for (p, d, key) in STOPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(8.01, 1.41, 8.01)), key);
    }
    // These three slots are part of saved runs and the gallery. The
    // supplies on the new side routes must come after them.
    b.item(Pickup::Secret, forest::MILL_SUN + Y * 0.67);
    b.item(Pickup::Secret, forest::VIOLET_SUN + Y * 0.67);
    b.item(Pickup::Medkit, K - Z * 4. + Y * 0.55);
    ground::build(b);
    grotto::build(b);
    springs::build(b);
    swallow::build(b);
    path::build(b);
    staves::build(b);
    feeder::controls(b);
    forest::build(b);
    mill::build(b);
    tackle::build(b);
    fig::build(b);
    cloudforest::build(b);
    organ::build(b);
    orchid::build(b);
    locks::build(b);
    b.level.garden = Some(rig::build(b));
    for (at, zone, kind) in [
        (J, 123, SpawnKind::Sentinel),
        (D, 127, SpawnKind::Sentinel),
        (M, 130, SpawnKind::Archer),
        (N, 133, SpawnKind::Archer),
    ] {
        let nest = at + X * 1.22 - Z * 4.3;
        b.sentry(
            kind,
            nest,
            zone,
            Watch::Round(nest, at + X * 1.22 + Z * 4.29),
        );
        b.trigger(Aabb::around(at, vec3(15., 4., 15.)), Action::Wake(zone));
    }
    b.item(Pickup::Medkit, vec3(94.304, 8.831, 80.362));
}

// Weather moves in world space. Crossing a cell boundary wraps just the
// drops at the far edge of the volume, preserving motion near the camera.
pub(super) fn rain(frame: &mut Frame, r: &Rain) {
    if let Some(t) = r.bloom {
        petals::pollen(frame, t);
    }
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
