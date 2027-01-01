//! The City Under Roots. The three hands report power delivered to the
//! archive, independently of the local drives and of the brake itself.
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
use glam::Mat3;
use std::{
    collections::BTreeSet,
    f32::consts::{FRAC_PI_2, PI, TAU},
};
type Keys = BTreeSet<Flag>;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const LIME: Vec3 = vec3(0.971, 0.913, 0.736);
const MOSS: Vec3 = vec3(0.383, 0.635, 0.427);
const MINT: Vec3 = vec3(0.157, 0.811, 0.702);
const SKY: Vec3 = vec3(0.175, 0.496, 0.884);
const COPPER: Vec3 = vec3(0.912, 0.351, 0.177);
const BRASS: Vec3 = vec3(0.983, 0.662, 0.243);
const INK: Vec3 = vec3(0.083, 0.181, 0.187);
const SHADE: Vec3 = vec3(0.408, 0.554, 0.517);
const A: Vec3 = vec3(0., 31., -80.);
const B: Vec3 = vec3(0., 20., 0.);
const J: Vec3 = vec3(67., 11., -43.);
const C: Vec3 = vec3(126., 5., 4.);
const M: Vec3 = vec3(126., 26., 67.);
const K: Vec3 = vec3(-67., 27., -43.);
const D: Vec3 = vec3(-126., 39., 4.);
const N: Vec3 = vec3(-126., 54., 67.);
const L: Vec3 = vec3(0., 32., 67.);
const E: Vec3 = vec3(0., 44., 132.);
const F: Vec3 = vec3(0., 48., 196.);
const G: Vec3 = vec3(53., 66., 255.);
const O: Vec3 = vec3(-18., 74., 255.);
const H: Vec3 = vec3(-90., 80., 255.);
// Bulkhead controls, the hanging stalls, the crown of the wind tower
// and the three landings of the inscription are distinct places.
const PORT: Vec3 = vec3(137., 5., 1.);
const HIGH: Vec3 = vec3(-143., 45., 11.);
const FAN: Vec3 = vec3(-143., 45., 43.);
const BASKETS: Vec3 = vec3(11., 44., 125.);
const MAPROOM: Vec3 = vec3(-17., 48., 211.);
const DIALS: [Vec3; 3] = [vec3(0., 52., 235.), vec3(43., 59., 230.), G];
const LID: Vec3 = vec3(-39., 78., 267.);
const DAIS: Vec3 = vec3(-90., 80., 282.);
const CAMPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (B, Z, None),
    (J, Z, None),
    (C, Z, Some(CanalPaddle)),
    (M, Z, Some(Mill)),
    (K, Z, None),
    (D, Z, Some(Duct)),
    (N, Z, Some(Fan)),
    (L, Z, None),
    (E, Z, Some(Vine)),
    (F, Z, None),
    (G, Z, Some(Brake)),
    (O, Z, Some(NamesLift)),
    (H, Vec3::NEG_X, Some(WellCap)),
];
mod archive;
mod brace;
mod breeze;
mod cable;
mod channels;
mod city;
mod controls;
mod counterweight;
mod court;
mod district;
mod forecourt;
mod gallery;
mod grove;
mod houses;
mod jets;
mod land;
mod lotus;
mod market;
mod mechanisms;
mod mill;
mod mouths;
mod nursery;
mod ovens;
#[cfg(test)]
mod proofs;
mod puzzle;
mod rigging;
mod rootside;
mod scriptorium;
mod sculpture;
mod sea;
mod song;
mod spire;
mod steps;
mod sunken;
mod talisman;
mod trellis;
mod well;
mod works;
pub use city::City;
pub(crate) use city::objective;
pub use works::Wards;
pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Roots,
        sky_top: vec3(0.101, 0.505, 0.641),
        sky_horizon: vec3(0.993, 0.934, 0.726),
        sun_dir: vec3(-0.422, -0.831, 0.372),
        sun_color: vec3(1., 0.854, 0.602),
        ambient: vec3(0.446, 0.649, 0.651),
        fog_color: vec3(0.224, 0.495, 0.503),
        fog_density: 0.0057,
        ..super::sky::outdoors()
    }
}
// Three surges with pauses between them. The renderer and swimmer
// sample the same height, including after a reload.
pub(crate) fn water_offset(t: f32) -> f32 {
    (0..3)
        .map(|i| ((t - 2. * i as f32).clamp(0., 1.) - 1.) * 1.35)
        .sum()
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.roots";
    b.level.rules.joins = vec![
        (vec![Mill], Service),
        (vec![Fan], Service),
        (vec![GardenRoot], Service),
        (vec![WheelPath, WindPath], ArchivePower),
        (vec![WheelPath, GardenRoot], ArchivePower),
        (vec![WindPath, GardenRoot], ArchivePower),
        (vec![WindPath, WheelPath, GardenRoot], AllWards),
    ];

    for (p, d, after) in CAMPS {
        b.checkpoint_after(
            p,
            dir_yaw(d),
            Aabb::around(p, vec3(8.01, 1.41, 8.01)),
            after,
        );
        b.leg(Move::Walk, p - d * 2.02, p + d * 2.02);
    }
    // The globe, the pocket behind the well and the forum medicine retain
    // their first three pickup indices, even if the wards are visited late.
    for (flag, p) in [
        (Globe, MAPROOM - X * 18.11 + Y * 0.63),
        (CitySeal, H + vec3(-43.24, 0., 14.509) + Y * 0.63),
    ] {
        b.level.item_locks.insert(b.level.items.len(), flag);
        b.item(Pickup::Secret, p);
    }
    b.item(Pickup::Medkit, B - X * 6. + Y * 0.55);
    land::floor(b);
    court::build(b);
    district::build(b);
    rootside::build(b);
    sea::build(b);
    spire::build(b);
    gallery::build(b);
    well::build(b);
    cable::build(b);
    controls::build(b);
    let mut wards = Wards::default();
    works::build(b, &mut wards);
    b.level.wards = Some(wards);
    land::build(b);
    sunken::build(b);
    talisman::build(b);
    scriptorium::build(b);
    trellis::build(b);
    song::build(b);
    market::build(b);
    mill::build(b);
    ovens::build(b);
    forecourt::build(b);
    houses::build(b);
    grove::build(b);
    let a = B + X * 8. - Z * 6.;
    b.sentry(SpawnKind::Sentinel, a, 180, Watch::Round(a, a - X * 7.));
    b.trigger_after(
        Aabb::around(B, vec3(17., 4., 17.)),
        Action::Wake(180),
        Some(Service),
    );
    for (id, p, kind) in [
        (181, A + Z * 11. + X * 5.427, SpawnKind::Archer),
        (182, J - Z * 2.51, SpawnKind::Archer),
        (183, K + Z * 1.7, SpawnKind::Sentinel),
        (184, M - X * 4.7, SpawnKind::Sentinel),
        (185, N + X * 3.9, SpawnKind::Archer),
        (186, F - Z * 4.8, SpawnKind::Sentinel),
        (187, O - Z * 3.37, SpawnKind::Archer),
    ] {
        let a = p - X * 4.28;
        b.sentry(kind, a, id, Watch::Round(a, p + X * 4.28));
        b.trigger(
            Aabb::around(p, vec3(15., 3.57, if id == 181 { 7.138 } else { 14. })),
            Action::Wake(id),
        );
    }
    for p in [
        L - X * 6.3,
        J + X * 7.7,
        K - X * 7.7,
        M - X * 6.8,
        N + X * 7.7,
        F + X * 7.7,
        O - X * 7.8,
    ] {
        b.item(Pickup::Medkit, p + Y * 0.556)
    }
}
