//! The Weight of Noon. The court reads a physical shadow even on devices
//! with shadow maps disabled. East is +X, north +Z. See the 03 survey.
mod art;
mod rites;
mod desert;
mod barque;
mod citadel;
mod eclipse;
mod caravan;
mod floodplain;
mod terraces;
mod lotus;
mod nilometer;
mod riggers;
mod ballast;
pub(crate) use ballast::block_dock;
mod idol;
mod cliffs;
mod carving;
mod crane;
mod sunrise;
mod saddle;
mod journey;
mod masonry;
mod route;
mod scales;
pub use scales::{Control, Figure, Scales};

use super::{
    build::{Aabb, Action, Area, BlockDef, Builder, Flag, Gate, Mat, Model, Move, buf},
    shapes::Frame3,
    sky,
    temple::BLOCK_HALF,
};
use crate::{
    chapter::Chapter,
    render::light::Room,
    types::*,
    world::{UseKind, World, physics::Surface, terrain::Island},
};
use Flag::*;
use masonry::*;
use scales::Motion;
use std::{collections::BTreeSet, f32::consts::PI};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const INK: Vec3 = vec3(0.13, 0.16, 0.27);
const LAPIS: Vec3 = vec3(0.11, 0.36, 0.58);
const JADE: Vec3 = vec3(0.09, 0.63, 0.62);
const CLAY: Vec3 = vec3(0.74, 0.24, 0.14);
const SAND: Vec3 = vec3(0.96, 0.70, 0.46);
const BRASS: Vec3 = vec3(1., 0.72, 0.28);

pub fn environment(p: Vec3) -> Environment {
    let indoor = (24.0..48.).contains(&p.x) && (24.0..48.).contains(&p.z);
    let mut env = Environment {
        chapter: Chapter::Necropolis,
        sky_top: vec3(0.09, 0.36, 0.66),
        sky_horizon: vec3(1., 0.85, 0.59),
        sun_dir: vec3(0.52, -0.83, -0.08),
        sun_color: vec3(1., 0.88, 0.68),
        ambient: vec3(0.61, 0.63, 0.82),
        fog_color: vec3(0.94, 0.72, 0.54),
        fog_density: 0.0042,
        ..sky::outdoors()
    };
    if indoor {
        env.indoor = 1.;
        env.ambient = vec3(0.52, 0.59, 0.82);
        env.fog_color = vec3(0.19, 0.22, 0.38);
    }
    env
}
pub fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let jade = vec3(0.36, 0.61, 0.79);
    vec![
        Room { sky: jade * 0.38, air: [jade, jade * 0.42], ends: [Vec3::ONE, Vec3::ONE], ..room(true, vec3(24., 0., 24.), vec3(48., 12., 48.)) },
        room(false, vec3(-15., -4., -8.), vec3(23., 26., 89.)),
        room(false, vec3(23., -4., 49.), vec3(54., 28., 89.)),
        room(false, vec3(49., -9., 22.), vec3(88., 19., 54.)),
        room(false, vec3(54., -4., 54.), vec3(88., 25., 122.)),
    ]
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Necropolis;
    b.level.rules.objective = "objective.wadi";
    route::approach(b);
    route::jackal(b);
    route::needle(b);
    route::balance(b);
    route::well(b);
    route::treasury(b);
    route::barge(b);
    art::procession(b);
    art::sanctum(b);
    art::bow(b);
    route::survey(b);
    journey::build(b);
    saddle::build(b);
    sunrise::build(b);
    cliffs::wadi(b);
    idol::court(b);
    terraces::build(b);
    floodplain::build(b);
    caravan::build(b);
    citadel::build(b);
    rites::sanctum(b);
    desert::dunes(b);
}
