//! The turning keep. The table in the postern and the royal game in
//! the rookery bracket two interlocking circuits above a tidal well.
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
const IVORY: Vec3 = vec3(1., 0.967, 0.84);
const BRASS: Vec3 = vec3(1., 0.662, 0.172);
const INK: Vec3 = vec3(0.113, 0.176, 0.282);
const PINE: Vec3 = vec3(0.047, 0.474, 0.466);
const LAKE: Vec3 = vec3(0.111, 0.383, 0.858);
const WINE: Vec3 = vec3(0.864, 0.093, 0.161);
const STORM: Vec3 = vec3(0.316, 0.412, 0.557);
const A: Vec3 = vec3(0., 9., -137.);
const J: Vec3 = vec3(0., 19., -75.);
const B: Vec3 = vec3(0., 24., 0.);
const K: Vec3 = vec3(-68., 24., 0.);
const C: Vec3 = vec3(-124., 31., 0.);
const L: Vec3 = vec3(-124., 16., 62.);
const D: Vec3 = vec3(-48., 14., 62.);
const M: Vec3 = vec3(68., 24., 0.);
const E: Vec3 = vec3(124., 20., 0.);
const N: Vec3 = vec3(124., 32., 62.);
const F: Vec3 = vec3(48., 34., 62.);
const G: Vec3 = vec3(0., 24., 65.);
const O: Vec3 = vec3(0., 41., 128.);
const H: Vec3 = vec3(-61., 49., 128.);
const CAMPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, vec3(-0.264, 0., 1.), None),
    (J, Z, None),
    (B, Vec3::NEG_X, Some(GuardSeat)),
    (K, Z, Some(GuardSeat)),
    (C, Z, Some(StagPanel)),
    (L, X, Some(ChoirStep)),
    (D, Z, Some(ShieldCrypt)),
    (M, Z, Some(GuardSeat)),
    (E, Z, Some(BoarScreen)),
    (N, Z, Some(SpearRack)),
    (F, Z, Some(Belfry)),
    (G, Z, Some(BothWings)),
    (O, Z, Some(BenchTwo)),
    (H, Z, Some(FalconPerch)),
];

mod armory;
mod belfry;
mod board;
mod chapel;
mod clock;
mod court;
mod courts;
mod crown;
mod crypt;
mod drum;
mod eyrie;
mod falcon;
mod forge;
mod gatehouse;
mod glasshouse;
mod heraldry;
mod lion;
mod livery;
mod masonry;
mod mews;
mod procession;
#[cfg(test)]
mod proofs;
mod rookery;
mod shore;
mod signals;
mod towers;
mod wards;
mod winch;
mod windward;
pub use clock::Clock;
pub(crate) use clock::objective;
pub use drum::Drum;
#[cfg(test)]
pub(crate) use drum::deck;
pub(crate) use drum::{bearing, turn};
pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Keep,
        sky_top: vec3(0.098, 0.269, 0.527),
        sky_horizon: vec3(1., 0.773, 0.602),
        sun_dir: vec3(-0.581, -0.651, 0.49),
        sun_color: vec3(1., 0.825, 0.641),
        ambient: vec3(0.519, 0.565, 0.73),
        fog_color: vec3(0.644, 0.679, 0.812),
        fog_density: 0.00443,
        ..super::sky::outdoors()
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.keep";
    b.level.rules.joins.extend([
        (vec![WestHalf, EastHalf], BothWings),
        (vec![WestHalf], LinkWings),
        (vec![EastHalf], LinkWings),
    ]);
    for (p, d, key) in CAMPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(8.01, 1.41, 8.01)), key);
        b.leg(Move::Walk, p - d * 2.1, p + d * 2.1);
    }
    // Keep the existing collectible indices and the original eastern guard.
    for (key, at) in [
        (ChoirStep, C + vec3(-15.97, 0.69, -7.42)),
        (DeckEast, vec3(-8.66, 18.23, -13.67)),
    ] {
        b.level.item_locks.insert(b.level.items.len(), key);
        b.item(Pickup::Secret, at);
    }
    b.item(Pickup::Medkit, N - X * 6.32 + Y * 0.55);
    courts::gardens(b);
    shore::build(b);
    wards::approach(b);
    wards::wings(b);
    crypt::build(b);
    armory::build(b);
    forge::build(b);
    wards::high(b);
    gatehouse::build(b);
    chapel::build(b);
    courts::build(b);
    lion::build(b);
    belfry::build(b);
    rookery::build(b);
    court::fit(b);
    let drum = drum::build(b);
    b.level.drum = Some(drum);
    for (p, k, id, shift) in [
        (vec3(0., 19., -103.4), SpawnKind::Archer, 204, 0.58),
        (K, SpawnKind::Sentinel, 205, -2.9),
        (L, SpawnKind::Archer, 206, 3.91),
        (E, SpawnKind::Sentinel, 207, -3.14),
        (F, SpawnKind::Archer, 208, -0.86),
        (G, SpawnKind::Sentinel, 209, -5.37),
    ] {
        let a = p + vec3(4.84, 0., shift);
        let c = p + vec3(-4.84, 0., shift);
        b.sentry(k, a, id, Watch::Round(a, c));
        b.trigger(Aabb::around(p, vec3(16., 3.17, 16.)), Action::Wake(id));
    }
    for p in [
        J - X * 8.4,
        L - X * 6.,
        M + X * 7.62,
        F + X * 6.,
        O - X * 6.,
    ] {
        b.item(Pickup::Medkit, p + Y * 0.59);
    }
    mews::build(b);
}
