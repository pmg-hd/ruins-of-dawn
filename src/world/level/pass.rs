//! El coro del deshielo. Steam and wind climb opposite walls of a glacial
//! basin. Both wings can be solved first, and both leave a shortcut.
use super::{
    build::*,
    craft::{pier, slab, stair},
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
const RED: Vec3 = vec3(0.84, 0.19, 0.105);
const TEAL: Vec3 = vec3(0.12, 0.49, 0.53);
const CEDAR: Vec3 = vec3(0.57, 0.32, 0.21);
const BLUE: Vec3 = vec3(0.19, 0.27, 0.46);
const A: Vec3 = vec3(0., 5., -100.);
const J: Vec3 = vec3(0., 9., -54.);
const B: Vec3 = vec3(0., 14., 0.);
const K: Vec3 = vec3(-64., 17., 0.);
const C: Vec3 = vec3(-64., 21., 58.);
const M: Vec3 = vec3(-64., 29., 117.);
const L: Vec3 = vec3(64., 18., 0.);
const D: Vec3 = vec3(64., 24., 58.);
const N: Vec3 = vec3(64., 31., 117.);
const E: Vec3 = vec3(0., 32., 117.);
const F: Vec3 = vec3(0., 47., 174.);
const G: Vec3 = vec3(-55., 42., 174.);
const O: Vec3 = vec3(66., 55., 174.);
const H: Vec3 = vec3(66., 61., 236.);

// The order is part of the save format. A restarted upper camp cannot
// leave a visitor on the wrong side of a locked gate.
const STOPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (J, Z, None),
    (B, Z, Some(BellRope)),
    (K, Z, None),
    (C, Vec3::NEG_X, Some(Stove)),
    (M, Z, Some(Heat)),
    (L, Z, None),
    (D, Z, Some(Cloth)),
    (N, Z, Some(Vent)),
    (E, Z, None),
    (F, X, Some(Thaw)),
    (G, Vec3::NEG_X, Some(Thaw)),
    (O, Z, Some(WindDrive)),
    (H, Z, Some(BellStop)),
];

mod balance;
mod baths;
mod chapel;
mod chimes;
mod choir;
mod cloister;
mod cradle;
mod craftwork;
mod drives;
mod foundation;
mod gorge;
mod kiln;
mod loom;
mod mountain;
mod path;
mod rescue;
mod rig;
mod salt;
mod sentinel;
mod sluice;
mod storm;
mod stove;
#[cfg(test)]
mod tests;
mod wheel;
mod winches;
mod wings;
pub(crate) use choir::{Choir, objective};
pub(crate) use rig::Loft;
pub(super) use storm::{weather, wind};

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Pass,
        sky_top: vec3(0.055, 0.24, 0.51),
        sky_horizon: vec3(1., 0.807, 0.654),
        sun_dir: vec3(0.61, -0.72, -0.49),
        sun_color: vec3(1., 0.84, 0.67),
        ambient: vec3(0.54, 0.64, 0.88),
        fog_color: vec3(0.69, 0.804, 0.93),
        fog_density: 0.0057,
        ..super::sky::outdoors()
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.pass";
    b.level.rules.joins = vec![(vec![Heat, Vent, Trap, Flue, LowBaffle, HighBaffle], Thaw)];
    for (p, d, key) in STOPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(7.92, 1.34, 7.92)), key);
    }
    path::build(b);
    foundation::build(b);
    gorge::build(b);
    rescue::build(b);
    baths::build(b);
    salt::build(b);
    sluice::build(b);
    chapel::build(b);
    kiln::build(b);
    winches::build(b);
    cloister::build(b);
    mountain::build(b);
    choir::controls(b);
    cradle::build(b);
    wheel::build(b);
    b.level.loft = Some(rig::build(b));
    sentinel::build(b);
    b.item(Pickup::Secret, M + vec3(-19.5, 1.18, 0.));
    b.item(Pickup::Secret, G + vec3(-6.21, 0.67, 3.7));
    b.item(Pickup::Medkit, B + vec3(6.12, 0.51, 2.5));
    b.item(Pickup::Medkit, C + vec3(-4., 0.51, -4.9));
    b.item(Pickup::Medkit, E + vec3(-6., 0.53, -3.42));
}
