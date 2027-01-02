//! Behind the west curtain of the cistern: a siphon, and a cave that never saw the sun until her lamp finds the one painted on its wall.
//! It can be dived to in either state of the pool.
use super::*;
use crate::world::marks::{How, Mark};

/// The pool of the cistern reaches this far into the passage.
pub(super) const SILL: f32 = 80.5;
/// Its own water stays when the cistern has run dry.
const LEVEL: f32 = 6.95;
const MID: f32 = -46.;

pub(super) fn sun() -> Vec3 {
    vec3(62.12, 10.35, MID)
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    let solid = |b: &mut Builder, mat, lo: (f32, f32, f32), hi: (f32, f32, f32)| {
        b.solid(mat, Vec3::from(lo), Vec3::from(hi));
    };
    // What sticks out of the hillside has worn corners that carry nobody.
    let block = |b: &mut Builder, mat, lo: (f32, f32, f32), hi: (f32, f32, f32), rim: (f32, f32, f32, f32)| {
        let (lo, hi) = (Vec3::from(lo), Vec3::from(hi));
        b.show(mat, lo, hi);
        b.hull(lo + vec3(rim.0, 0., rim.2), hi - vec3(rim.1, 0., rim.3), Surface::Stone);
    };
    // Floor of the siphon, and the beach that rises out of it.
    solid(b, Mat::Rock, (60., 2.6, MID - 5.), (84., 3.8, MID + 5.));
    ridge::stair(b, vec3(75., 3.8, MID), vec3(69., 7.2, MID), 7.7);
    solid(b, Mat::Rock, (59.6, 3., MID - 4.2), (69.1, 7.2, MID + 4.2));
    // The foundation of the cistern closes the shaft to the east.
    solid(b, Mat::StoneDeep, (83.95, 2.6, MID - 5.), (86., 6.6, MID + 5.));
    // Passage behind the curtain: low and narrow, then the cave opens on both sides.
    for s in [-1., 1.] {
        let z = |near: f32, far: f32| (MID + s * near, MID + s * far);
        let (a, c) = z(1.5, 2.8);
        solid(b, Mat::StoneDeep, (75.6, 3., a.min(c)), (83.4, 9.8, a.max(c)));
        let (a, c) = z(4., 5.4);
        solid(b, Mat::Rock, (59.8, 3., a.min(c)), (76.8, 13.9, a.max(c)));
        let (a, c) = z(2.7, 5.34);
        solid(b, Mat::Rock, (75.64, 3., a.min(c)), (76.9, 13.8, a.max(c)));
    }
    solid(b, Mat::StoneDeep, (SILL - 0.1, 9.14, MID - 2.72), (83.3, 10.1, MID + 2.72));
    block(b, Mat::StoneDeep, (75.72, 6.3, MID - 2.9), (SILL, 10.2, MID + 2.9), (0., 0.1, 0.1, 0.1));
    solid(b, Mat::Rock, (75.5, 10.04, MID - 5.2), (77.04, 13.7, MID + 5.2));
    block(b, Mat::Rock, (59.76, 12.6, MID - 5.46), (77.2, 14., MID + 5.46), (0.1, 0.1, 0.1, 0.1));
    // West end with a niche behind a grate.
    block(b, Mat::Rock, (59., 7., MID - 5.52), (62., 14.06, MID - 1.), (0.1, 0., 0.1, 0.));
    block(b, Mat::Rock, (59., 7., MID + 1.), (62., 14.06, MID + 5.52), (0.1, 0., 0., 0.1));
    solid(b, Mat::Rock, (59.04, 9.5, MID - 1.), (61.96, 13.94, MID + 1.));
    solid(b, Mat::Rock, (58.6, 7., MID - 1.2), (59.9, 9.7, MID + 1.2));
    b.level.pools.push(Aabb::new(vec3(61.5, 3., MID - 4.4), vec3(82.8, LEVEL, MID + 4.4)));
    for (x0, x1, half) in [(62., 75.7, 4.1), (SILL, 82.8, 1.55)] {
        b.water_rect(vec2(x0, MID - half), vec2(x1, MID + half), LEVEL, 3.);
    }
    // Dripstone, pale weed, and a few crystals that glow on their own.
    for k in 0..26 {
        let h = |s| terrain::hash(k, s, 619);
        let (x, z) = (62.8 + 12.2 * h(1), MID + (h(2) - 0.5) * 7.4);
        let long = 0.5 + 1.9 * h(3) * h(3);
        let top = vec3(x, 12.7, z);
        b.buf(Mat::Rock, top).tube(&[top, top - Y * long * 0.6, top - Y * long], 0.24 * (0.5 + h(4)), 0.02, 7);
        if k % 3 == 0 && (x - 72.).abs() > 4. && (z - MID).abs() > 2.2 {
            let foot = vec3(x, if x < 69. { 7.2 } else { 3.8 }, z);
            let mut drip = Buf::default();
            drip.tube(&[foot - Y * 0.1, foot + Y * (0.5 + 0.8 * h(5))], 0.3, 0.05, 7);
            b.mesh_hull(&drip, Surface::Stone);
            b.buf(Mat::Rock, foot).append(&drip, Mat4::IDENTITY);
        }
    }
    // Water has rounded the walls and worn the corners away.
    for k in 0..26 {
        let h = |s| terrain::hash(k, s, 733);
        let s = if k % 2 == 0 { 1. } else { -1. };
        let x = 62.4 + 13.2 * (k as f32 + h(0)) / 26.;
        let high = k % 4 >= 2;
        let (y, r) = if high { (11.6 + h(1), 1.5 + h(2)) } else { (if x < 69. { 7.1 } else { 4.6 } + 0.9 * h(1), 0.9 + 0.7 * h(2)) };
        let at = vec3(x, y, MID + s * (4.15 + 0.35 * h(3)));
        let size = vec3(r * 1.25, r, 0.75 + 0.35 * h(4));
        let g = terrain::boulder(at, size, 740 + k);
        b.mesh_hull(&g, Surface::Stone);
        b.buf(Mat::Rock, at).append(&g, Mat4::IDENTITY);
    }
    for (x, z, r) in [(64.2, MID - 3., 0.55), (67.8, MID + 3.1, 0.7), (73.9, MID - 3.2, 0.5)] {
        b.crystals(vec3(x, if x < 69. { 7.1 } else { 3.8 }, z), r, x as u32);
    }
    for (k, (x, z)) in [(65.3, MID + 3.3), (63.1, MID + 2.2), (66.6, MID - 3.3), (68.2, MID - 2.7)].into_iter().enumerate() {
        terrain::fern(b, vec3(x, 7.2, z), 0.5, 690 + k as u32);
    }
    entrance::sunburst(b, sun(), X, 0.6);
    b.level.marks.push(Mark { pos: sun() + X * 0.1, radius: 0.6, how: How::Lamp, needs: None, sets: GrottoLamp, facing: X, hint: Some("hint.orrery_lamp") });
    let mut grate = Model::new();
    for k in -3..=3 {
        buf(&mut grate, Mat::Gold).tube(&[vec3(0., -1.15, k as f32 * 0.28), vec3(0., 1.15, k as f32 * 0.28)], 0.045, 0.045, 6);
    }
    heights::moving(b, grate, vec3(61.8, 8.36, MID), vec3(0.06, 1.16, 1.), Quat::IDENTITY, Y * 2.3, GrottoLamp);
    b.item(Pickup::Secret, vec3(60.8, 7.95, MID));
    // The outside of it is mountain.
    for (k, (x, y, z, r)) in [(66., 5., MID - 7.6, 5.4), (74., 4., MID - 7., 4.8), (66., 6., MID + 5.4, 5.2), (75., 5., MID + 7.2, 4.6), (56.6, 6., MID, 4.4), (71., 13.4, MID, 4.2)].into_iter().enumerate() {
        // The third one leaves room for the crag of the stair next to it.
        let size = vec3(r, r * if k == 5 { 0.4 } else { 1.25 }, r * if k == 2 { 0.29 } else { 0.62 });
        let g = terrain::boulder(vec3(x, y, z), size, 700 + k as i32);
        b.mesh_hull(&g, Surface::Stone);
        b.buf(Mat::Rock, vec3(x, y, z)).append(&g, Mat4::IDENTITY);
    }
    b.area = Area::Highlands;
}
