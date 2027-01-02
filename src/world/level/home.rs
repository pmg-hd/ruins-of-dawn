//! Aethra · the house above the millstream. An optional afternoon between journeys.
use super::{
    build::{Aabb, Area, Builder, Mat, Model, Move},
    craft::fixtures::*,
    shapes::{Buf, Frame3},
};
use crate::world::{physics::Surface, terrain};
use joinery::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
mod gallery;
mod garden;
mod hall;
mod joinery;
mod orchard;
mod terraces;
pub(crate) use terraces::SEATS as LOUNGERS;
pub(super) mod villa;
mod vista;
mod waters;
pub(crate) use gallery::plinth;
mod library;
pub(crate) use library::{BOOK, WINDOW};
mod arbour;
mod bed;
mod curios;
mod gym;
mod pieces;
mod swallow;
mod yard;
pub(crate) use yard::{DUMMIES, Drill, EASEL, FINE, PAINTS, Stain};
pub(crate) use curios::sill;
mod range;
pub(crate) use gym::{GATES, NESTS, STAGES, START};
mod life;
mod river;
pub(crate) mod vault;
use life::*;
pub(crate) use life::{BAG, House, PANEL, RANGE, Visit};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
// Pigments of the house, from deep river shadow to painted mortar.
const PINE: Vec3 = vec3(0.106, 0.227, 0.219);
const INK: Vec3 = vec3(0.102, 0.135, 0.192);
const SEA: Vec3 = vec3(0.185, 0.527, 0.487);
const MINT: Vec3 = vec3(0.391, 0.768, 0.719);
const BLUE: Vec3 = vec3(0.145, 0.341, 0.508);
const RED: Vec3 = vec3(0.801, 0.289, 0.183);
const CLAY: Vec3 = vec3(0.936, 0.578, 0.341);
const LIME: Vec3 = vec3(0.977, 0.894, 0.731);
const CREAM: Vec3 = vec3(0.991, 0.968, 0.895);
const BARK: Vec3 = vec3(0.455, 0.293, 0.216);
const NUT: Vec3 = vec3(0.72, 0.438, 0.258);
const SAFFRON: Vec3 = vec3(1., 0.731, 0.251);
const BRASS: Vec3 = vec3(1., 0.921, 0.734);
const COVE: Vec3 = vec3(0.113, 0.235, 0.346);
const WALL: Vec3 = vec3(0.951, 0.799, 0.622);
const SHADE: Vec3 = vec3(0.603, 0.596, 0.583);

use crate::{render::light::Room, types::*};

/// Where she stands in front of her clothes.
pub(crate) const WARDROBE: Vec3 = vec3(-5.75, 0., 5.332);
/// Where her bed stands, and where its foot points.
const BED: (Vec3, f32) = (vec3(-4.95, 0., 8.36), PI);
pub(crate) const TABLE_LANDING: Vec3 = vec3(0., 0., -5.7);

#[cfg(test)]
pub(super) const INTERIORS: &[[f32; 6]] = &[
    [-7.6, 0., -9.6, 7.6, 8.4, 9.6],
    [-21.6, 0., -6.6, -8.4, 5.4, 6.6],
    [8.4, 0., -6.6, 19.6, 5.4, 6.6],
    [-2.2, -9.2, -6.6, 19.2, -2., 9.2],
    [26.4, -3.9, -4.1, 29.2, -1.2, 2.8],
];

pub(super) fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let [shaft, deep] = vault::SHELL;
    let cellar = |[lo, hi]: [Vec3; 2], air: Vec3| Room {
        lo,
        hi,
        inner: true,
        sky: air,
        ends: [air; 2],
        air: [air, air * 0.3],
        ..room(true, lo, hi)
    };
    vec![
        room(true, vec3(-8., -1., -10.), vec3(8., 10., 10.)),
        room(true, vec3(-22., -1., -7.), vec3(-8., 6., 7.)),
        room(true, vec3(8., -1., -7.), vec3(20., 6., 7.)),
        cellar(shaft, vec3(0.51, 0.45, 0.41)),
        cellar(deep, vec3(0.47, 0.64, 0.68)),
    ]
}

pub(super) fn environment(p: Vec3) -> Environment {
    let main = (8. - p.x.abs()).min(10. - p.z.abs()).min(9.6 - p.y);
    let wings = (p.x + 22.)
        .min(20. - p.x)
        .min(7. - p.z.abs())
        .min(5.8 - p.y);
    let inside = (0.5 + 0.29 * main.max(wings)).clamp(0., 1.);
    let k = inside * inside * (3. - 2. * inside);
    let day = Environment {
        chapter: crate::chapter::Chapter::Home,
        sun_dir: vec3(-0.57, -0.72, -0.39),
        sun_color: vec3(1.14, 0.966, 0.734) * (1. - 0.29 * k),
        ambient: vec3(0.496, 0.574, 0.716).lerp(vec3(0.381, 0.333, 0.312), k),
        sky_top: vec3(0.12, 0.379, 0.79),
        sky_horizon: vec3(0.937, 0.842, 0.741),
        fog_color: vec3(0.72, 0.795, 0.86),
        fog_density: 0.0062 - 0.0043 * k,
        indoor: k * 0.78,
    };
    let cistern = Environment {
        sun_color: vec3(0.05, 0.05, 0.05),
        ambient: vec3(0.41, 0.52, 0.58),
        fog_color: vec3(0.05, 0.17, 0.21),
        fog_density: 0.011,
        indoor: 0.88,
        ..day
    };
    super::sky::blend(&day, &cistern, vault::below(p))
}

pub(super) fn build(b: &mut Builder) {
    let mut home = House::default();
    b.area = Area::Highlands;
    garden::ground(b);
    villa::build(b);
    hall::build(b, &mut home);
    curios::build(b, &mut home);
    bed::place(b, &mut home, BED.0, BED.1);
    gallery::build(b, &mut home);
    library::build(b, &mut home);
    vault::build(b);
    waters::build(b, &mut home);
    gym::build(b, &mut home);
    arbour::yard(b);
    range::build(b, &mut home);
    home.kit = yard::build(b);
    river::build(b, &mut home);
    terraces::arrange(b);
    orchard::horizon(b);
    garden::plant(b, &mut home);
    b.level.house = Some(Box::new(home));
    b.checkpoint(TABLE_LANDING, 0.);
    b.start_route(TABLE_LANDING);
    b.go(Move::Walk, vec3(0., 0., -2.4));
}
