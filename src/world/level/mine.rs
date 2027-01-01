//! Copper works on a dry canyon cut through by a spring. The working
//! freight line, sorting sidings and departure line serve different trains.
use super::{
    build::*,
    craft::{pier, slab, stair},
    heights::{self, Device, lift},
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
type Keys = BTreeSet<Flag>;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const WHITE: Vec3 = vec3(1., 0.94, 0.81);
const COPPER: Vec3 = vec3(1., 0.527, 0.256);
const RED: Vec3 = vec3(0.851, 0.173, 0.074);
const TARNISH: Vec3 = vec3(0.066, 0.58, 0.535);
const NIGHT: Vec3 = vec3(0.102, 0.153, 0.221);
const HONEY: Vec3 = vec3(1., 0.646, 0.095);
const IRON: Vec3 = vec3(0.43, 0.464, 0.551);
const A: Vec3 = vec3(-67., 38., -62.);
const J: Vec3 = vec3(-67., 24., 0.);
const B: Vec3 = vec3(0., 24., 0.);
const K: Vec3 = vec3(0., 14., 62.);
const C: Vec3 = vec3(-68., 14., 62.);
const L: Vec3 = vec3(-68., 9., 123.);
const D: Vec3 = vec3(0., 18., 123.);
const M: Vec3 = vec3(65., 18., 123.);
const E: Vec3 = vec3(65., 25., 62.);
const N: Vec3 = vec3(0., 31., -62.);
const F: Vec3 = vec3(134., 16., -62.);
const G: Vec3 = vec3(134., 16., 0.);
const O: Vec3 = vec3(134., 38., 66.);
const H: Vec3 = vec3(134., 44., 128.);
const T: Vec3 = vec3(65., 25., 0.);
const CAMPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (J, Z, None),
    (B, X, Some(TipBridge)),
    (K, Z, Some(TipBridge)),
    (C, Vec3::NEG_X, Some(LampGrate)),
    (L, Z, Some(PumpDrain)),
    (D, X, Some(Ratchet)),
    (M, Z, Some(TipBridge)),
    (E, Vec3::NEG_Z, Some(TipBridge)),
    (N, X, Some(BellTest)),
    (F, Z, Some(Dispatch)),
    (G, Z, Some(LoadAshore)),
    (O, Z, Some(JawLift)),
    (H, Z, Some(SafetyCatch)),
];

mod camp;
mod codes;
mod engine;
mod foundry;
mod hoist;
mod joinery;
mod lifts;
mod machines;
mod pit;
mod platforms;
mod rolling;
mod siding;
mod signals;
mod signs;
mod smith;
mod station;
mod strata;
mod sump;
mod traffic;
mod tramway;
mod tunnels;
mod works;
pub use traffic::{Stock, Traffic};
pub(crate) use works::objective;
#[cfg(test)]
mod proofs;

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Mine,
        sky_top: vec3(0.094, 0.372, 0.615),
        sky_horizon: vec3(1., 0.713, 0.478),
        sun_dir: vec3(-0.518, -0.76, 0.366),
        sun_color: vec3(1., 0.758, 0.483),
        ambient: vec3(0.495, 0.461, 0.556),
        fog_color: vec3(0.765, 0.481, 0.394),
        fog_density: 0.0053,
        ..super::sky::outdoors()
    }
}
pub(crate) fn heading() -> Quat {
    Quat::from_rotation_y(dir_yaw(X))
}
pub(crate) fn brake_pos() -> Vec3 {
    X * 0.76 + Y * 0.24
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.mine";
    for (p, d, key) in CAMPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(8.01, 1.41, 8.01)), key);
    }
    strata::canyon(b);
    pit::build(b);
    siding::build(b);
    signals::build(b);
    platforms::build(b);
    // The two original secrets and first aid kit keep their save slots.
    b.item(Pickup::Medkit, K - Z * 6. + Y * 0.55);
    sump::build(b);
    station::build(b);
    joinery::build(b);
    tramway::build(b);
    rolling::railway(b);
    machines::build(b);
    hoist::build(b);
    tunnels::build(b);
    signs::controls(b);
    camp::build(b);
}
