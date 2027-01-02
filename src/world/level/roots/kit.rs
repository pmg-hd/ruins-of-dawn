//! Architecture of the city under the roots: a people of water and trees who built in limestone, in terraces. Battered bases, recessed
//! panels, corbelled and round-cornered openings, thick cornices and roof combs, painted plaster that comes off, and the jungle on top.
//!
//! How to use it:
//! - Heights are absolute, yaws in radians (0 looks along +Z), plans are `Vec2` of x and z. The same call always gives the same stones.
//! - Everything brings its own collision, made from the same courses as what is drawn.
//! - A piece has to stand on something: bases and kerbs reach `FOOTING` below the floor they are given, so let the ground come up to
//!   6 cm under paving and up to the foot of a wall.
//! - Two floors at the same height must not overlap. `Paving::cut` and `Street::cut` take the area of the other one out.
#![allow(dead_code)]
use super::super::{
    build::*,
    shapes::{Buf, Frame3, box_uv},
};
use crate::{
    types::*,
    world::{physics::Surface, terrain},
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod bond;
mod figures;
mod floors;
mod houses;
mod jungle;
mod ornament;
mod stairs;
mod stones;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod town;
mod walls;

pub(in crate::world::level) use bond::Line;
pub(in crate::world::level) use figures::Motif;
pub(in crate::world::level) use floors::*;
pub(in crate::world::level) use houses::*;
pub(in crate::world::level) use jungle::*;
pub(in crate::world::level) use ornament::*;
pub(in crate::world::level) use stairs::*;
#[cfg(test)]
pub(in crate::world::level) use town::showcase;
pub(in crate::world::level) use walls::*;

/// Single stones: lime, without joints painted on it. Their joints are real.
const MASON: Mat = Mat::Plaster;
/// How far foundations reach below the floor.
pub(in crate::world::level) const FOOTING: f32 = 0.9;

// Paints of the city, over the lime.
pub(in crate::world::level) const LIMEWASH: Vec3 = vec3(1.0, 0.955, 0.86);
pub(in crate::world::level) const TERRACOTTA: Vec3 = vec3(0.86, 0.42, 0.28);
pub(in crate::world::level) const TURQUOISE: Vec3 = vec3(0.2, 0.67, 0.64);
pub(in crate::world::level) const OCHRE: Vec3 = vec3(0.97, 0.72, 0.33);
pub(in crate::world::level) const INDIGO: Vec3 = vec3(0.2, 0.33, 0.47);
pub(in crate::world::level) const BONE: Vec3 = vec3(1.0, 0.97, 0.89);
const EARTH: Vec3 = vec3(0.6, 0.47, 0.34);
const MOSSY: Vec3 = vec3(0.47, 0.58, 0.27);

fn flat(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}
fn up(p: Vec2, y: f32) -> Vec3 {
    vec3(p.x, y, p.y)
}
