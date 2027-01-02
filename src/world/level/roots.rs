//! The City Under Roots: a city on the floor of a sinkhole. She climbs down to it from the forest on the rim, sets three streams running in
//! the three quarters of the city, opens the archive with them and leaves through the well, on the water that she has brought back.
//!
//! `land` is the one continuous ground that everything stands on. Every quarter is a `Part` in a file of its own: it says how the ground is
//! levelled for it, builds what stands there and keeps the state of its mechanisms.
use super::{
    build::*,
    heights::Device,
    shapes::Buf,
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{Pole, physics::Surface, terrain},
};
use Flag::*;
use std::{collections::BTreeSet, f32::consts::TAU};

pub(super) mod kit;
mod archive;
mod arrival;
mod city;
mod garden;
mod land;
mod street;
#[cfg(test)]
mod tests;
mod water;
mod wind;
pub use city::{City, Wards};
pub(crate) use city::{gale, gust, objective};
#[cfg(test)]
pub(crate) use city::lull;
#[cfg(test)]
pub(super) use city::locks;
pub(super) use city::hides;
#[allow(unused_imports, reason = "each part picks what it needs")]
use city::{Act, Now, Part, Piece};
#[allow(unused_imports, reason = "each part picks what it needs")]
use super::shapes::Frame3;
#[allow(unused_imports, reason = "each part picks what it needs")]
use land::{Cover::*, Cut, Pad, Quarter, Road, Shape2, disc, plot};

type Keys = BTreeSet<Flag>;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// Middle of the forum, where all ways meet.
const FORUM: Vec3 = vec3(0., 12., 0.);
/// Where she may wake up again. Every part keeps its own; the numbers run through the whole level and are what a save remembers. The first
/// fourteen stand where the old city had a stage of the same kind.
#[derive(Clone, Copy)]
struct Camp {
    id: u32,
    pos: Vec3,
    facing: Vec3,
    /// The deed that opens it.
    after: Option<Flag>,
}
const fn camp(id: u32, pos: Vec3, facing: Vec3, after: Option<Flag>) -> Camp {
    Camp { id, pos, facing, after }
}
/// Height of the floors on the rim.
const RIM_PATH: f32 = land::RIM;

/// The ground that several parts share. Later ones cut into earlier ones, so what a part levels for itself wins.
const CORE: Quarter = Quarter {
    pads: &[
        disc(0., -104., 16., 26., 9., Floor),
        disc(FORUM.x, FORUM.z, 26., 12., 10., Floor),
        disc(0., 80., 17., 24., 8., Floor),
    ],
    roads: &[
        // The Processional Way, and the stair to the archive.
        Road { pts: &[vec3(0., 26., -90.), vec3(0., 20., -62.), vec3(0., 12., -25.)], half: 7., soft: 9., cover: Floor },
        Road { pts: &[vec3(0., 12., 24.), vec3(0., 24., 62.)], half: 7., soft: 8., cover: Floor },
        // Lanes from the forum to the quarters.
        Road { pts: &[vec3(24., 12., -8.), vec3(44., 9., -14.), vec3(62., 5.5, -20.)], half: 3.4, soft: 7., cover: Earth },
        Road { pts: &[vec3(-24., 12., -10.), vec3(-44., 14., -18.), vec3(-60., 17., -24.)], half: 3.4, soft: 7., cover: Earth },
        Road { pts: &[vec3(18., 12., 18.), vec3(34., 14., 44.), vec3(46., 16., 64.)], half: 3., soft: 7., cover: Earth },
        Road { pts: &[vec3(-18., 12., 18.), vec3(-32., 13., 42.), vec3(-44., 14., 62.)], half: 3., soft: 7., cover: Earth },
    ],
    cuts: &[],
    holes: &[],
    mouths: &[],
    clear: &[],
};
const QUARTERS: [&Quarter; 7] = [
    &CORE,
    &arrival::Arrival::GROUND,
    &street::Street::GROUND,
    &water::Water::GROUND,
    &wind::Wind::GROUND,
    &garden::Garden::GROUND,
    &archive::Archive::GROUND,
];

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Roots,
        sky_top: vec3(0.12, 0.42, 0.68),
        sky_horizon: vec3(0.96, 0.93, 0.78),
        sun_dir: vec3(-0.46, -0.78, 0.42),
        sun_color: vec3(1.05, 0.9, 0.64),
        ambient: vec3(0.44, 0.6, 0.62),
        fog_color: vec3(0.5, 0.68, 0.66),
        fog_density: 0.0026,
        ..super::sky::outdoors()
    }
}
/// Light of the surroundings, by parts from north to south: the northern rim, nine fields of the basin, the well and the southern rim. The
/// painted tunnel and the hall of the archive are closed boxes among them.
pub(super) fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> crate::render::light::Room<'a>) -> Vec<crate::render::light::Room<'a>> {
    use crate::render::light::Room;
    const SIDE: f32 = 36.;
    let mut all = vec![room(false, vec3(-90., 62., -232.), vec3(90., 90., -134.))];
    for (from, to) in [(-134., -44.), (-44., 40.), (40., 124.)] {
        all.push(room(false, vec3(SIDE, -7., from), vec3(128., 62., to)));
        all.push(room(false, vec3(-128., 8., from), vec3(-SIDE, 62., to)));
        all.push(Room { wings: Some(SIDE), ..room(false, vec3(-SIDE - 2., 8., from), vec3(SIDE + 2., 62., to)) });
    }
    all.push(room(false, vec3(-26., 31., 124.), vec3(26., 78., 186.)));
    all.push(room(false, vec3(-60., 62., 186.), vec3(60., 90., 232.)));
    let air = [vec3(0.42, 0.56, 0.62), vec3(0.12, 0.17, 0.24)];
    for (lo, hi) in [(vec3(-65., 37.5, -150.5), vec3(-16.5, 55.5, -133.)), (vec3(-16.4, 23., 104.), vec3(16.4, 53.6, 138.5))] {
        all.push(Room { air, inner: true, ..room(true, lo, hi) });
    }
    all
}
/// Three surges with pauses between them. The renderer and a swimmer sample the same height, including after a reload.
pub(crate) fn water_offset(t: f32) -> f32 {
    (0..3)
        .map(|i| ((t - 2. * i as f32).clamp(0., 1.) - 1.) * 1.35)
        .sum()
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    #[cfg(test)]
    if std::env::var_os("ROOTS_KIT").is_some() {
        b.level.wards = Some(Wards::default());
        return kit::showcase(b);
    }
    b.level.rules.objective = "objective.roots";
    b.level.rules.joins = vec![(vec![WindPath, WheelPath, GardenRoot], ArchivePower), (vec![WindPath, WheelPath, GardenRoot], AllWards)];
    for c in city::camps() {
        b.checkpoint_after(c.pos, dir_yaw(c.facing), Aabb::around(c.pos, vec3(6., 2., 6.)), c.after);
    }
    // The first three things to find keep their numbers in old saves: both suns and the kit of the forum.
    b.item(Pickup::Secret, garden::SUN);
    b.item(Pickup::Secret, water::SUN);
    b.item(Pickup::Medkit, FORUM + vec3(-9., 0.55, 11.));
    land::build(b);
    let wards = city::build(b);
    b.level.wards = Some(wards);
    land::grow(b);
}
