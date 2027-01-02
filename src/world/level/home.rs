//! Aethra · the house above the millstream. An optional afternoon between journeys.
use super::{
    build::{Aabb, Area, Builder, Mat, Model, Move},
    craft::fixtures::*,
    shapes::{Buf, Frame3},
};
use crate::world::{physics::Surface, terrain};
use joinery::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
mod annexe;
mod bath;
pub(crate) mod bedroom;
mod furniture;
mod gallery;
mod garden;
mod hall;
mod joinery;
mod kitchen;
mod masonry;
mod orchard;
mod parlour;
mod terraces;
pub(crate) use terraces::SEATS as LOUNGERS;
pub(super) mod villa;
mod vista;
mod waters;
pub(crate) use bath::{BASIN_SIDE, TUB_SIDE};
#[cfg(test)]
pub(crate) use bedroom::BED;
pub(crate) use bedroom::{LAMP as BED_LAMP, WARDROBE};
pub(crate) use gallery::plinth;
pub(crate) use kitchen::SINK_SIDE;
pub(crate) use parlour::{HEARTH, LAMP, RECORDS};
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

pub(crate) const TABLE_LANDING: Vec3 = vec3(0., 0., -5.7);

/// The rooms, in the order of `Area::Room`: hall, gallery, library, lobby, parlour and kitchen, bedroom, bathroom; each with the distance
/// from which its furniture shows through doors and windows, and the rooms that are seen from inside it.
struct Chamber {
    lo: Vec3,
    hi: Vec3,
    far: f32,
    sees: &'static [usize],
}
const fn chamber(lo: Vec3, hi: Vec3, far: f32, sees: &'static [usize]) -> Chamber {
    Chamber { lo, hi, far, sees }
}
const CHAMBERS: [Chamber; 7] = [
    chamber(vec3(-7.7, -0.5, -9.7), vec3(7.7, 11.5, 9.7), 34., &[0, 1, 2, 3, 4]),
    chamber(vec3(-21.7, -0.5, -6.7), vec3(-8.3, 7.8, 6.7), 15., &[0, 1, 2, 3, 4]),
    chamber(vec3(8.3, -0.5, -6.7), vec3(19.7, 7.8, 6.7), 15., &[0, 1, 2, 4]),
    chamber(vec3(8.3, -0.5, 7.3), vec3(10.9, 4.6, 9.65), 24., &[0, 1, 3, 4]),
    chamber(vec3(11.5, -0.5, 7.3), vec3(22.1, 4.3, 15.3), 34., &[0, 1, 2, 3, 4]),
    chamber(vec3(16., 4.3, 8.9), vec3(22.1, 9.3, 15.3), 28., &[5, 6]),
    chamber(vec3(11.5, 4.3, 7.3), vec3(15.85, 9.3, 15.3), 28., &[5, 6]),
];
/// Above the stair and on the landing.
const WELL: [Vec3; 2] = [vec3(14.7, 3.4, 7.2), vec3(22.1, 9., 8.7)];

fn within(p: Vec3, lo: Vec3, hi: Vec3) -> bool {
    p.cmpge(lo - 0.32).all() && p.cmple(hi + 0.32).all()
}
/// Whether the furniture of room `k` is worth drawing for an eye at `eye`.
pub(super) fn sees(k: usize, eye: Vec3) -> bool {
    let c = &CHAMBERS[k];
    if within(eye, c.lo, c.hi) {
        return true;
    }
    if within(eye, WELL[0], WELL[1]) {
        // Down the stair she looks through the lobby into the hall.
        return matches!(k, 0 | 3 | 4 | 5);
    }
    match CHAMBERS.iter().find(|c| within(eye, c.lo, c.hi)) {
        Some(from) => from.sees.contains(&k),
        None => (eye.clamp(c.lo, c.hi) - eye).length() < c.far,
    }
}
/// Whether something loose at `p` can be seen: whatever stands in one of her new rooms is drawn with their furniture.
pub(super) fn shows(p: Vec3, eye: Vec3) -> bool {
    let mut around = (4..CHAMBERS.len()).filter(|k| within(p, CHAMBERS[*k].lo, CHAMBERS[*k].hi)).peekable();
    around.peek().is_none() || around.any(|k| sees(k, eye))
}
/// Furniture throws shadows that matter only for somebody in the same room.
pub(super) fn shades(a: Area, eye: Vec3) -> bool {
    match a {
        Area::Room(k) => within(eye, CHAMBERS[k as usize].lo, CHAMBERS[k as usize].hi),
        _ => true,
    }
}

#[cfg(test)]
pub(super) const INTERIORS: &[[f32; 6]] = &[
    [-7.6, 0., -9.6, 7.6, 8.4, 9.6],
    [-21.6, 0., -6.6, -8.4, 5.4, 6.6],
    [8.4, 0., -6.6, 19.6, 5.4, 6.6],
    [8.4, 0., 7.4, 10.8, 3.4, 9.55],
    [11.6, 0., 7.4, 22., 7.2, 15.2],
    [-2.2, -9.2, -6.6, 19.2, -2., 9.2],
    [26.4, -3.9, -4.1, 29.2, -1.2, 2.8],
];

/// Places around the house that lie within the boxes of its rooms.
fn outdoors(p: Vec3) -> bool {
    let hall = p.x.abs() < 8.05 && p.z.abs() < 10.05 && p.y < 9.1 + 0.36 * (8. - p.x.abs());
    let wings = (-22.05..20.05).contains(&p.x) && p.z.abs() < 7.05 && p.y < 6.05 + 0.29 * (7. - p.z.abs());
    let lobby = (8. ..11.3).contains(&p.x) && (6.9..9.9).contains(&p.z) && p.y < 4.85 - 0.39 * (p.z - 7.3);
    let annexe = (annexe::W - 0.05..annexe::E + 0.05).contains(&p.x) && (6.95..annexe::N + 0.05).contains(&p.z) && p.y < annexe::rafters(p.z) + 0.15;
    !(hall || wings || lobby || annexe)
}

/// The house is three rooms wide, so that its depth falls into stretches with one room in the middle and one on each side.
pub(super) fn rooms<'a>(room: impl Fn(bool, Vec3, Vec3) -> Room<'a>) -> Vec<Room<'a>> {
    let inner = |lo: Vec3, hi: Vec3| Room {
        outdoors: Some(outdoors),
        sky: vec3(4.8, 4.6, 4.3),
        ends: [vec3(5.0, 4.8, 4.3); 2],
        air: [vec3(1.7, 1.45, 1.15), vec3(1.33, 1.13, 0.90)],
        ..room(true, lo, hi)
    };
    let open = |lo: Vec3, hi: Vec3| room(false, lo, hi);
    let hall = |start: f32, wings: f32| Room { start: Some(start), wings: Some(wings), ..inner(vec3(-8.35, -0.5, -8.), vec3(8.35, 12.2, 8.)) };
    // The windows are small beside the grid of this box, so each lets in more.
    let annexe = || Room { sky: vec3(6.0, 6.0, 5.9), ends: [vec3(6.0, 6.0, 5.9); 2], air: [vec3(1.55, 1.48, 1.25), vec3(1.30, 1.24, 1.05)], ..inner(vec3(8., -0.4, 8.6), vec3(23.1, 9.8, 14.)) };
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
        open(vec3(-26., -1.5, -36.), vec3(26., 13., -10.)),
        // Library, gallery and hall.
        inner(vec3(7.7, -0.5, -7.3), vec3(20.4, 8.4, 7.3)),
        inner(vec3(-22.4, -0.5, -7.3), vec3(-7.7, 8.4, 7.3)),
        hall(-10., 8.),
        // The living rooms, the yard behind the gallery, and the hall once more.
        annexe(),
        open(vec3(-26., -1.5, 7.), vec3(-7., 13., 34.)),
        hall(7., 8.),
        // Between the living rooms and the yard now lies the terrace with its pool.
        annexe(),
        open(vec3(-26., -1.5, 7.), vec3(-7., 13., 34.)),
        Room { wings: Some(10.9), ..open(vec3(-12., -4.5, 10.), vec3(12., 12., 34.)) },
        open(vec3(-26., -4.5, annexe::N), vec3(26., 12., 37.)),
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
    let annexe = (p.x - annexe::W).min(annexe::E - p.x).min(p.z - annexe::S).min(annexe::N - p.z).min(annexe::rafters(p.z) - p.y);
    let lobby = (p.x - 7.).min(12. - p.x).min(p.z - 6.).min(9.85 - p.z).min(4.2 - p.y);
    let within = |d: f32| {
        let t = (0.5 + 0.29 * d).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let k = within(main.max(wings).max(annexe).max(lobby));
    // Her rooms have pale walls and big windows for their size. Most of that is in the light of the rooms: this also falls on her.
    let halls = vec3(0.50, 0.46, 0.40).lerp(vec3(0.61, 0.58, 0.515), within(annexe.max(lobby)));
    let day = Environment {
        chapter: crate::chapter::Chapter::Home,
        sun_dir: vec3(-0.57, -0.72, -0.39),
        sun_color: vec3(1.14, 0.966, 0.734) * (1. - 0.29 * k),
        ambient: vec3(0.496, 0.574, 0.716).lerp(halls, k),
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

/// Paint hides the joints and the grain of the wood below it. Such faces show one clean spot of the palest board in the picture of pine.
fn painted_smooth(v: &mut Vertex) {
    let [r, g, b, _] = v.color.map(i32::from);
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let bare = r == most && (most - least) * 6 > most;
    if !bare && least < 255 {
        v.uv = [0.844 + v.uv[0] * 0.003, 0.26 + v.uv[1] * 0.02];
    }
}

pub(super) fn build(b: &mut Builder) {
    let mut home = House::default();
    b.area = Area::Highlands;
    garden::ground(b);
    villa::build(b);
    annexe::build(b);
    b.area = Area::Room(0);
    hall::build(b, &mut home);
    curios::build(b, &mut home);
    b.area = Area::Room(1);
    gallery::build(b, &mut home);
    b.area = Area::Room(2);
    library::build(b, &mut home);
    parlour::build(b, &mut home);
    kitchen::build(b, &mut home);
    bedroom::build(b, &mut home);
    bath::build(b, &mut home);
    b.revise(Mat::Wood, painted_smooth);
    b.area = Area::Highlands;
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

#[test]
fn no_room_looks_bare_from_the_next_one() {
    // Hall, lobby and parlour lie below her on the stair; the gallery looks through the hall at her front rooms.
    let stair = vec3(17.3, 3.5, 8.);
    assert!([0, 3, 4, 5].iter().all(|k| sees(*k, stair)), "down the stair");
    assert!([3, 4].iter().all(|k| sees(*k, vec3(-12., 1.7, 0.))), "from the gallery");
    // From the terrace and the far side of the pool.
    assert!((3..=6).all(|k| sees(k, vec3(3., 2.4, 20.))), "from the pool");
    // Loose things are drawn with the room that they lie in, and all others always.
    let (fox, upstairs, hall) = (vec3(17.4, 5.2, 11.6), vec3(19., 6., 12.), vec3(0., 1.7, 0.));
    assert!(shows(fox, upstairs) && !shows(fox, hall) && shows(vec3(0., 1., 30.), hall));
}
