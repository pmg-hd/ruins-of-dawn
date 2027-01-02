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
    world::{physics::Surface, terrain},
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
pub(crate) use city::objective;
#[allow(unused_imports, reason = "each part picks what it needs")]
use city::{Act, Now, Part, Piece};
#[allow(unused_imports, reason = "each part picks what it needs")]
use land::{Cover::*, Cut, Pad, Quarter, Road, Shape2, disc, plot};

type Keys = BTreeSet<Flag>;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// Middle of the forum, where all ways meet.
const FORUM: Vec3 = vec3(0., 12., 0.);
/// Where she may wake up again, in the order of the saved numbers: place, heading and the deed that opens it.
/// The first fourteen stand where the old city had a stage of the same kind.
const CAMPS: [(Vec3, Vec3, Option<Flag>); 17] = [
    // The forest path on the rim.
    (vec3(24., RIM_PATH, -190.), Z, None),
    (vec3(0., 12., -20.), Z, None),
    // Water quarter: its market, the mill, the head of the wheel.
    (vec3(44., 9., -14.), X, None),
    (vec3(84., 5.5, -34.), X, Some(CanalPaddle)),
    (vec3(98., 30., 14.), Vec3::NEG_Z, Some(Mill)),
    // Wind quarter: the foot of the terraces, half way up, the head of the tower.
    (vec3(-42., 14., -18.), Vec3::NEG_X, None),
    (vec3(-88., 34., -34.), Vec3::NEG_X, Some(Duct)),
    (vec3(-98., 58., 4.), X, Some(Fan)),
    // Garden: the meadow and the crown of the ceiba.
    (vec3(44., 16., 62.), X, None),
    (garden::CROWN, Vec3::NEG_X, Some(Vine)),
    // Archive: the forecourt, the galleries, the top, the well.
    (vec3(0., 24., 74.), Z, None),
    (vec3(0., 24., 109.), Z, Some(Brake)),
    (vec3(0., 46., 126.), Z, Some(NamesLift)),
    (vec3(0., 34., 151.), Z, Some(WellCap)),
    // The gate of the city and the ball court.
    (vec3(0., 26., -106.), Z, None),
    (vec3(-44., 14., 62.), Vec3::NEG_X, None),
    (vec3(0., RIM_PATH, 192.), Z, Some(CitySeal)),
];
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

pub(super) fn sees_cave(eye: Vec3) -> bool {
    garden::sees_cave(eye)
}
/// Daylight, and the dark of the places below the ground.
pub(super) fn environment(p: Vec3) -> Environment {
    let day = daylight();
    let k = garden::dark(p);
    if k <= 0. {
        return day;
    }
    // Through whatever opening is left the sky stays as bright as it is.
    let night = Environment { ambient: vec3(0.1, 0.135, 0.17), sun_color: vec3(0.04, 0.045, 0.05), fog_color: vec3(0.02, 0.035, 0.04), fog_density: 0.016, indoor: 1., ..day };
    super::sky::blend(&day, &night, k)
}
fn daylight() -> Environment {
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
/// Light of the surroundings, by parts: the rim, nine fields of the basin, and the places with a roof or a shaft of their own.
pub(super) fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> crate::render::light::Room<'a>) -> Vec<crate::render::light::Room<'a>> {
    use crate::render::light::Room;
    let dusk = [vec3(0.42, 0.56, 0.62), vec3(0.12, 0.17, 0.24)];
    let mut list = vec![
        Room { air: dusk, ..room(true, vec3(-66., 28., -152.), vec3(-4., 52., -131.)) },
        Room { air: dusk, ..room(true, vec3(-14., 23., 104.), vec3(14., 52., 134.)) },
        room(false, vec3(-18., 31., 148.), vec3(18., 64., 184.)),
        room(false, vec3(-60., 62., 184.), vec3(60., 90., 232.)),
        room(false, vec3(-90., 62., -232.), vec3(90., 90., -134.)),
    ];
    for (x0, x1) in [(-128., -36.), (-36., 36.), (36., 128.)] {
        for (z0, z1) in [(-134., -44.), (-44., 40.), (40., 124.)] {
            let low = if x0 > 30. { 1. } else { 8. };
            list.push(room(false, vec3(x0, low, z0), vec3(x1, 62., z1)));
        }
    }
    list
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
    for (p, d, after) in CAMPS {
        b.checkpoint_after(p, dir_yaw(d), Aabb::around(p, vec3(6., 2., 6.)), after);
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
