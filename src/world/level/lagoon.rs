//! Casas de aire. The hull, baths, drowned school, customs and lock all
//! have their own beds. Dry landings keep the original saved camp order.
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
const COPPER: Vec3 = vec3(0.83, 0.42, 0.19);
const BLUE: Vec3 = vec3(0.04, 0.385, 0.54);
const SEA: Vec3 = vec3(0.082, 0.636, 0.643);
const OCHRE: Vec3 = vec3(0.94, 0.44, 0.15);
const WHITE: Vec3 = vec3(1., 0.938, 0.82);
const RED: Vec3 = vec3(0.83, 0.21, 0.115);
const DARK: Vec3 = vec3(0.19, 0.225, 0.28);
const A: Vec3 = vec3(10., 10., -74.);
const B: Vec3 = vec3(10., 2., 0.);
const J: Vec3 = vec3(-42., 5.5, 0.);
const C: Vec3 = vec3(-112., 5.5, 0.);
const K: Vec3 = vec3(-112., 16., 64.);
const D: Vec3 = vec3(-42., 16., 64.);
const L: Vec3 = vec3(59., 2., 0.);
const E: Vec3 = vec3(59., 2., 75.);
const M: Vec3 = vec3(24., 8., 137.);
const F: Vec3 = vec3(-42., 8., 137.);
const N: Vec3 = vec3(-113., 8., 137.);
const G: Vec3 = vec3(-113., 8., 207.);
const O: Vec3 = vec3(-42., 19., 207.);
const H: Vec3 = vec3(45., 27., 207.);
const STOPS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (B, Vec3::NEG_X, None),
    (J, Z, None),
    (C, Z, Some(JarVent)),
    (K, X, Some(BathShutter)),
    (D, Z, Some(Towline)),
    (L, Z, Some(Diversion)),
    (E, Z, Some(FerryRudder)),
    (M, Vec3::NEG_X, Some(SchoolBell)),
    (F, Z, Some(ReserveFeed)),
    (N, Z, Some(AirLock)),
    (G, Z, Some(TailPin)),
    (O, Z, Some(PearlWeight)),
    (H, Z, Some(BeaconLatch)),
];
type Keys = BTreeSet<Flag>;
mod airworks;
mod beacon;
mod blocks;
mod boats;
mod crew;
mod diving;
mod glass;
mod lock;
mod market;
mod port;
mod racks;
mod reef;
mod skyline;
mod station;
mod stone;
mod street;
#[cfg(test)]
mod tests;
mod tide;
mod whale;
pub(crate) use port::Port;
pub(crate) use tide::{Tide, objective};

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Lagoon,
        sky_top: vec3(0.067, 0.53, 0.861),
        sky_horizon: vec3(1., 0.877, 0.685),
        sun_dir: vec3(-0.57, -0.83, -0.23),
        sun_color: vec3(1., 0.872, 0.7),
        ambient: vec3(0.55, 0.7, 0.84),
        fog_color: vec3(0.477, 0.744, 0.815),
        fog_density: 0.0057,
        ..super::sky::outdoors()
    }
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.lagoon";
    for (p, d, key) in STOPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(8.04, 1.31, 8.04)), key);
    }
    street::build(b);
    diving::build(b);
    glass::build(b);
    airworks::build(b);
    racks::build(b);
    blocks::build(b);
    boats::build(b);
    skyline::build(b);
    reef::build(b);
    market::build(b);
    beacon::build(b);
    station::build(b);
    lock::build(b);
    tide::controls(b);
    b.level.shoal = Some(port::build(b));
    crew::build(b);
    for p in [
        B - X * 5.7 + Z * 2.1,
        K - X * 4.23 - Z * 5.4,
        E + X * 6.4 - Z * 3.,
        N + X * 4.22 + Z * 4.8,
    ] {
        b.item(Pickup::Medkit, p + Y * 0.54);
    }
}
