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
const A: Vec3 = vec3(0., 9., -178.);
const B: Vec3 = vec3(0., 10., 0.);
const J: Vec3 = vec3(-96., 13., 0.);
const C: Vec3 = vec3(-96., 19., 100.);
const L: Vec3 = vec3(-96., 26., 200.);
const K: Vec3 = vec3(96., 8., 0.);
const D: Vec3 = vec3(96., 8., 100.);
const M: Vec3 = vec3(96., 21., 150.);
const E: Vec3 = vec3(0., 24., 200.);
const N: Vec3 = vec3(0., 26., 100.);
const F: Vec3 = vec3(0., 33., 200.);
const O: Vec3 = vec3(0., 39., 290.);
const G: Vec3 = vec3(52., 45., 290.);
const H: Vec3 = vec3(96., 49., 150.);
/// Where the gully opens onto the trail.
const GLADE: Vec3 = vec3(0., 7., -52.);
const FLOWER: Vec3 = vec3(100., 49., 143.);

const STOPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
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

/// The cave and the gully follow each other. In the valley every stretch has
/// the two arms at the sides and the lake in the middle.
pub(super) fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> crate::render::light::Room<'a>) -> Vec<crate::render::light::Room<'a>> {
    let mut all = vec![
        room(false, vec3(-16., 3., -196.), vec3(16., 24., -157.)),
        room(false, vec3(-36., 0., -157.), vec3(36., 30., -24.)),
    ];
    for (from, to, low) in [(-24., 76., 0.), (76., 176., 0.), (176., 246., 8.)] {
        all.push(room(false, vec3(48., low, from), vec3(160., 62., to)));
        all.push(room(false, vec3(-132., low, from), vec3(-48., 62., to)));
        let middle = room(false, vec3(-50., low, from), vec3(50., 62., to));
        all.push(crate::render::light::Room { wings: Some(48.), ..middle });
    }
    all.push(room(false, vec3(-40., 18., 246.), vec3(100., 72., 336.)));
    all
}

/// Places to rest on the long way between two of the old works.
const TRAILS: [(Vec3, Vec3, Option<Flag>); 10] = [
    (vec3(0., 7., -55.), Z, None),
    (vec3(-96., 29., 55.), Z, Some(Weir)),
    (vec3(-96., 22., 138.5), Z, Some(Tension)),
    (vec3(97., 8.05, 64.5), Z, Some(Sluice)),
    (vec3(61., 24., 152.5), Vec3::NEG_X, Some(Reed)),
    (vec3(0., 21.35, 38.), Z, Some(Filled)),
    (vec3(0., 30., 141.), Z, Some(Perch)),
    (vec3(-4., 35.2, 238.5), Z, Some(Perch)),
    (vec3(49., 47., 256.), Z, Some(Pawl)),
    (vec3(80., 47., 223.), X, Some(Pawl)),
];

mod cloudforest;
mod feeder;
mod fig;
mod forest;
mod grotto;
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
mod valley;
mod weave;
mod wilds;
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
    // Later ones come after them, whatever their place on the way.
    for (p, d, key) in TRAILS {
        let p = valley::stand(vec2(p.x, p.z));
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(4.6, 1.8, 4.6)), key);
    }
    // These three slots are part of saved runs and the gallery. The
    // supplies on the new side routes must come after them.
    b.item(Pickup::Secret, forest::MILL_SUN + Y * 0.67);
    b.item(Pickup::Secret, forest::VIOLET_SUN + Y * 0.67);
    b.item(Pickup::Medkit, K - Z * 4. + Y * 0.55);
    valley::build(b);
    wilds::build(b);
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
    b.item(Pickup::Medkit, vec3(138.304, 8.831, 130.362));
    wilds::people(b);
}

// The rain itself belongs to `world::weather`.
pub(super) fn rain(frame: &mut Frame, r: &Rain) {
    if let Some(t) = r.bloom {
        petals::pollen(frame, t);
    }
}
