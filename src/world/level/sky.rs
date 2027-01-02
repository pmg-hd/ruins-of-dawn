//! Light, fog and wind for each part of the level.
use super::build::Flag;
use crate::{chapter::Chapter, types::*, world::weather::Sky};
use std::collections::BTreeSet;

pub(super) fn outdoors() -> Environment {
    Environment { fog_density: 0.0026, ..Default::default() }
}
/// Cool halls lit by windows and aether. The sky is the one that shows through their openings.
pub(super) fn temple() -> Environment {
    Environment {
        sun_dir: vec3(-0.5, -0.78, 0.36),
        sun_color: vec3(1.0, 0.93, 0.78),
        ambient: vec3(0.5, 0.56, 0.74),
        fog_color: vec3(0.16, 0.27, 0.4),
        fog_density: 0.007,
        indoor: 1.0,
        ..outdoors()
    }
}
fn abyss() -> Environment {
    Environment { sun_color: vec3(0.82, 0.95, 1.0), ambient: vec3(0.42, 0.54, 0.74), fog_color: vec3(0.08, 0.24, 0.34), fog_density: 0.01, ..temple() }
}
/// From here on the openings lead to the arena, where it is dawn.
fn shaft() -> Environment {
    let Environment { sky_top, sky_horizon, .. } = dawn();
    Environment {
        sky_top,
        sky_horizon,
        sun_dir: vec3(-0.08, -0.98, 0.12),
        sun_color: vec3(1.0, 0.95, 0.84),
        ambient: vec3(0.56, 0.58, 0.7),
        fog_color: vec3(0.26, 0.33, 0.42),
        ..temple()
    }
}
/// The sun is about to rise over the arena.
fn dawn() -> Environment {
    Environment {
        sun_dir: vec3(-0.6, -0.42, 0.5),
        sun_color: vec3(1.0, 0.84, 0.66),
        ambient: vec3(0.6, 0.6, 0.82),
        sky_top: vec3(0.22, 0.4, 0.78),
        sky_horizon: vec3(1.0, 0.82, 0.68),
        fog_color: vec3(0.96, 0.8, 0.74),
        fog_density: 0.003,
        ..outdoors()
    }
}
fn sanctuary() -> Environment {
    Environment {
        sun_dir: vec3(-0.1, -0.97, 0.2),
        sun_color: vec3(1.0, 0.86, 0.62),
        ambient: vec3(0.56, 0.54, 0.76),
        fog_color: vec3(0.42, 0.38, 0.5),
        ..shaft()
    }
}

/// (depth where it takes over, metres of transition, environment).
const STOPS: [(f32, f32, fn() -> Environment); 6] =
    [(-1e3, 1.0, outdoors), (199.0, 9.0, temple), (300.0, 8.0, abyss), (355.0, 6.0, shaft), (374.0, 9.0, dawn), (424.0, 7.0, sanctuary)];

pub fn environment(chapter: Chapter, p: Vec3) -> Environment {
    match chapter {
        Chapter::Canopy => return super::canopy::environment(),
        Chapter::Pass => return super::pass::environment(),
        Chapter::Roots => return super::roots::environment(),
        Chapter::Mine => return super::mine::environment(),
        Chapter::Keep => return super::keep::environment(),
        Chapter::Lagoon => return super::lagoon::environment(),
        Chapter::Orrery => return super::orrery::environment(p),
        Chapter::Basalt => return super::basalt::environment(),
        Chapter::Necropolis => return super::necropolis::environment(p),
        Chapter::Court => return super::court::environment(p),
        Chapter::Home => return super::home::environment(p),
        Chapter::Harbour => return super::harbour::environment(p),
        Chapter::Prologue => {}
    }
    let mut env = outdoors();
    for (start, span, make) in STOPS {
        let k = ((p.z - start) / span).clamp(0.0, 1.0);
        if k > 0.0 {
            env = blend(&env, &make(), k * k * (3.0 - 2.0 * k));
        }
    }
    env
}

pub fn blend(a: &Environment, b: &Environment, k: f32) -> Environment {
    let v = |x: Vec3, y: Vec3| x + (y - x) * k;
    let s = |x: f32, y: f32| x + (y - x) * k;
    Environment {
        sun_dir: v(a.sun_dir, b.sun_dir),
        sun_color: v(a.sun_color, b.sun_color),
        ambient: v(a.ambient, b.ambient),
        sky_top: v(a.sky_top, b.sky_top),
        sky_horizon: v(a.sky_horizon, b.sky_horizon),
        fog_color: v(a.fog_color, b.fog_color),
        fog_density: s(a.fog_density, b.fog_density),
        indoor: s(a.indoor, b.indoor),
        chapter: b.chapter,
    }
}

/// What the sky does at a place, if the level does not leave it to the forecast, and how much of it.
pub fn local(chapter: Chapter, p: Vec3, flags: &BTreeSet<Flag>) -> Option<(Sky, f32)> {
    match chapter {
        Chapter::Orrery => super::orrery::weather(p, flags),
        // The rain that the gardens held back comes down at last.
        Chapter::Canopy if flags.contains(&Flag::BronzeSeed) => Some((Sky { cloud: 0.5, rain: 0.8, storm: 0.3, ..Default::default() }, 0.8)),
        // The choir has called the spring: the last flakes fall in the sun.
        Chapter::Pass if flags.contains(&Flag::Thaw) => Some((Sky { cloud: 0.1, snow: 0.1, ..Default::default() }, 0.85)),
        _ => None,
    }
}

/// The air that moves hair, cloth and petals: the breeze of the weather, and whatever gale the level adds to it.
pub fn wind(chapter: Chapter, p: Vec3, time: f32, breeze: Vec3, flags: &BTreeSet<Flag>) -> Vec3 {
    match chapter {
        Chapter::Pass => super::pass::wind(p, time),
        Chapter::Orrery => breeze + super::orrery::gale(p, time, flags),
        Chapter::Roots => breeze + super::roots::gust(p, time, flags),
        _ => breeze,
    }
}
/// The part of it that pushes Kaia.
pub fn gale(chapter: Chapter, p: Vec3, time: f32, wind: Vec3, flags: &BTreeSet<Flag>) -> Vec3 {
    match chapter {
        Chapter::Pass => wind,
        Chapter::Orrery => super::orrery::gale(p, time, flags),
        Chapter::Roots => super::roots::gale(p, time, flags),
        _ => Vec3::ZERO,
    }
}

/// Nobody gets below this height unless something is wrong with the ground. Follows the lowest floor of each section.
pub fn kill_height(chapter: Chapter, p: Vec3) -> f32 {
    if matches!(chapter, Chapter::Canopy | Chapter::Pass) { return -12.; }
    if chapter == Chapter::Home { return -15.; }
    if chapter == Chapter::Roots { return -26.; }
    if chapter == Chapter::Mine { return -12.; }
    if chapter == Chapter::Keep { return -12.; }
    if chapter == Chapter::Lagoon { return -23.; }
    if chapter == Chapter::Orrery { return super::orrery::kill_height(p); }
    if chapter == Chapter::Basalt { return -12.; }
    if chapter == Chapter::Necropolis { return -14.; }
    if chapter.open() {
        return super::court::kill_height(p);
    }
    match p.z {
        z if z < 52.0 => -11.0,
        z if z < 100.0 => -4.0,
        z if z < 302.0 => 4.0,
        z if z < 379.0 => 8.0,
        _ => 28.0,
    }
}
