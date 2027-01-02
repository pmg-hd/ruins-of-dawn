//! The salt coast. A player can bring either water or iron to the yard
//! first. Three independent pours change the centre of the crater.
use super::{
    build::*,
    craft::{bits, fixtures::*, save, slab, stair},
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
    f32::consts::{FRAC_PI_2, PI, TAU},
};
type Keys = BTreeSet<Flag>;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const FLINT: Vec3 = vec3(0.316, 0.392, 0.535);
const SHALE: Vec3 = vec3(0.719, 0.784, 0.821);
const SALT: Vec3 = vec3(0.992, 0.936, 0.807);
const BRASS: Vec3 = vec3(1., 0.605, 0.221);
const FLAME: Vec3 = vec3(1., 0.292, 0.072);
const JADE: Vec3 = vec3(0.098, 0.779, 0.672);
const OXIDE: Vec3 = vec3(0.792, 0.176, 0.093);
const INK: Vec3 = vec3(0.092, 0.134, 0.221);
const SEA: Vec3 = vec3(0.126, 0.481, 0.825);
const A: Vec3 = vec3(-30., 6., -138.);
const J: Vec3 = vec3(0., 14., -75.);
const B: Vec3 = vec3(0., 24., 0.);
const K: Vec3 = vec3(68., 9., -75.);
const C: Vec3 = vec3(137., 9., -75.);
const L: Vec3 = vec3(68., 23., 0.);
const D: Vec3 = vec3(137., 38., 0.);
const M: Vec3 = vec3(91., 38., 72.);
const E: Vec3 = vec3(0., 24., 72.);
const N: Vec3 = vec3(-67., 24., 0.);
const F: Vec3 = vec3(-67., 36., 72.);
const G: Vec3 = vec3(-135., 44., 72.);
const O: Vec3 = vec3(-135., 52., 6.);
const H: Vec3 = vec3(-135., 60., -60.);
const PLATES: [Vec3; 3] = [vec3(0., 24., 52.), vec3(0., 24., 36.), vec3(0., 24., 20.)];
const CAMPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (J, Z, None),
    (B, Z, Some(Pumice)),
    (K, Z, Some(Pumice)),
    (C, Z, Some(SaltFlap)),
    (L, Z, Some(Pumice)),
    (D, Z, Some(HammerLock)),
    (M, Z, Some(RibReady)),
    (E, Z, Some(RibSocket)),
    (N, Z, Some(GlassCast)),
    (F, Vec3::NEG_X, Some(SprayShield)),
    (G, Z, Some(SprayShield)),
    (O, Z, Some(VentOpen)),
    (H, X, Some(ArrestCar)),
];
mod air;
mod apparatus;
mod bell;
mod blowhole;
mod comb;
mod controls;
mod cycles;
mod design;
mod dial;
mod docks;
mod foundry;
mod gauges;
mod industrial;
mod intakes;
mod kiln;
mod landscape;
mod lens;
#[cfg(test)]
mod proofs;
mod raised;
mod rim;
mod roads;
mod shelf;
mod shore;
mod siphons;
mod skyline;
mod thicket;
mod tidecut;
mod vents;
mod works;
pub use apparatus::Molds;
pub(crate) use cycles::objective;
pub(crate) use design::restore_casts;
pub use kiln::Kiln;
pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Basalt,
        sky_top: vec3(0.052, 0.235, 0.432),
        sky_horizon: vec3(0.945, 0.798, 0.618),
        sun_dir: vec3(-0.564, -0.621, 0.548),
        sun_color: vec3(1., 0.841, 0.667),
        ambient: vec3(0.527, 0.632, 0.795),
        fog_color: vec3(0.421, 0.561, 0.695),
        fog_density: 0.00417,
        ..super::sky::outdoors()
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.basalt";
    b.level
        .rules
        .joins
        .push((vec![RibCart, HeaderTank], RibReady));
    for (p, d, key) in CAMPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(8.01, 1.41, 8.01)), key);
        b.leg(Move::Walk, p - d * 2.02, p + d * 2.02);
    }
    // Keep both the order of the old beacons and their pickup indices.
    b.item(Pickup::Medkit, B + X * 5. + Y * 0.56);
    for (flag, p) in [
        (HeaderTank, C + vec3(7.72, 0.62, -15.81)),
        (SprayShield, F + vec3(10.68, -5.74, 18.76)),
    ] {
        b.level.item_locks.insert(b.level.items.len(), flag);
        b.item(Pickup::Secret, p);
    }
    shore::plants(b);
    shore::build(b);
    roads::low(b);
    intakes::build(b);
    roads::high(b);
    siphons::build(b);
    blowhole::build(b);
    landscape::build(b);
    industrial::build(b);
    docks::build(b);
    rim::build(b);
    tidecut::build(b);
    comb::build(b);
    lens::build(b);
    controls::build(b);
    let mut works = Molds::default();
    for build in [
        gauges::build,
        bell::build,
        raised::build,
        foundry::build,
        dial::build,
        vents::build,
        skyline::build,
    ] {
        build(b, &mut works);
    }
    b.level.molds = Some(works);
    for (id, p, kind) in [
        (221, vec3(-30., 14., -89.), SpawnKind::Archer),
        (222, K - Z * 4.96, SpawnKind::Sentinel),
        (223, C - X * 2.61 + Z * 4.76, SpawnKind::Archer),
        (224, D - Z * 3.42, SpawnKind::Sentinel),
        (225, M - Z * 4.78, SpawnKind::Archer),
        (226, F - Z * 3.7, SpawnKind::Sentinel),
        (227, G - X * 1.5 - Z * 4.66, SpawnKind::Archer),
    ] {
        let a = p - X * 4.08;
        let c = p + X * 4.08;
        b.sentry(kind, a, id, Watch::Round(a, c));
        b.trigger(Aabb::around(p, vec3(17., 3.66, 17.)), Action::Wake(id));
    }
    for p in [
        J - X * 6.94,
        K + X * 8.88,
        C + X * 8.63,
        M - X * 7.543,
        E + X * 7.36,
        F + X * 7.3,
        O - X * 8.84,
    ] {
        b.item(Pickup::Medkit, p + Y * 0.56);
    }
}
