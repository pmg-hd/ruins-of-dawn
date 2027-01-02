//! What lies behind the hall of the roots, without a break: a dry gorge with an old aqueduct, the cistern beside it, and the hollow with the
//! tree that the city was built for. Two sluices, one high and one deep, fill the canal again and open the dam; the seed belongs at the tree.
use super::{
    abyss::round_pillar,
    build::{Aabb, Action, Area, Builder, Conduit, Encounter, Flag, Mat, Model, Move, PROUD, Power, buf},
    court::{bloom::{ALTAR, TREE, trunk}, creeper, sand_at},
    parts::AETHER,
    seals::{emblem, seal},
    shapes::{Buf, Frame3, box_uv},
    temple::{ceiling, pilaster, stone_gate},
};
use crate::{
    types::*,
    world::{
        SpawnKind, UseKind, Watch,
        physics::Surface,
        terrain::{self, dune, fbm, hash, noise, smooth},
    },
};
use glam::Vec3Swizzles;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

mod waterworks;

const PIT: f32 = -6.21;

/// Where the hall of the roots ends, where the dam stands, and the middle of the hollow.
pub const START: f32 = 85.0;
const DAM: (f32, f32) = (150.0, 152.0);
/// Hall of the cistern: its west wall is a front in the rock.
const FRONT: (f32, f32) = (17.0, 18.75);
const HALL: [f32; 4] = [18.75, 44.0, 89.0, 109.0];
const DOOR: f32 = 99.0;
/// Bottom of the dry canal, and the water that comes back to it.
const CANAL: f32 = -1.15;
/// Land that this file shapes; the dunes begin at its edge.
pub const LAND: (Vec2, Vec2) = (vec2(-78.0, 84.0), vec2(78.0, 264.0));

/// Ground she can walk on: from, to and width of each stretch.
const OPEN: [(Vec2, Vec2, f32); 7] = [
    (vec2(0.0, 78.0), vec2(0.0, 156.0), 10.5),
    (vec2(10.0, DOOR), vec2(15.0, DOOR), 4.6),
    // The wheel court left a narrow cut in the eastern shoulder.
    (vec2(11.35, 99.0), vec2(10.82, 116.8), 3.32),
    (vec2(8.0, 127.0), vec2(13.0, 127.0), 5.6),
    // Cut the counting niche out of the cliff above the vines.
    (vec2(-12.78, 104.76), vec2(-12.78, 107.83), 1.93),
    (vec2(-10.0, 124.0), vec2(-11.0, 130.0), 5.0),
    (vec2(0.0, 184.0), vec2(0.0, 188.0), 24.0),
];
fn beyond(p: Vec2) -> f32 {
    let d = OPEN.iter().fold(f32::MAX, |m, (a, b, w)| {
        let d = *b - *a;
        let t = ((p - *a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        m.min((p - *a - d * t).length() - w)
    });
    d + noise(vec3(p.x, 5.0, p.y) * 0.21) * 0.7
}
fn over_the_hall(p: Vec2) -> bool {
    p.x > FRONT.1 - 0.1 && p.x < HALL[1] + 1.6 && p.y > HALL[2] - 1.6 && p.y < HALL[3] + 1.6
}
pub fn height(p: Vec2) -> f32 {
    let d = beyond(p);
    let canal = (1.0 - smooth(1.9, 3.2, p.x.abs())) * smooth(91.6, 95.0, p.y) * (1.0 - smooth(143.6, 147.4, p.y));
    let floor = (fbm(vec3(p.x, 7.0, p.y) * 0.2) * 0.5 - 0.1).clamp(-0.1, 0.1) * smooth(2.4, 6.0, p.x.abs()) * smooth(87.0, 92.0, p.y) * smooth(1.0, 6.0, (p.y - DAM.0).abs() - 3.0);
    // A little lower than whatever is paved.
    let up = floor - 0.07 + CANAL * canal;
    if d <= 0.0 && !over_the_hall(p) {
        return up;
    }
    // Sheer up to the shoulders, in two steps like all the rock around here.
    let foot = d.clamp(0.0, 2.2) * 3.4 + (d - 3.4).clamp(0.0, 1.6) * 5.8;
    let rim = foot + smooth(5.0, 30.0, d) * 5.0 + fbm(vec3(p.x, 19.0, p.y) * 0.05) * smooth(5.0, 16.0, d) * 5.0;
    let rim = if over_the_hall(p) { rim.max(18.0) } else { rim };
    let edge = (p.x - LAND.0.x).min(LAND.1.x - p.x).min(LAND.1.y - p.y);
    let k = smooth(4.0, 26.0, edge);
    up + (super::court::dunes_at(p) - 0.35) * (1.0 - k) + rim * k
}

/// Lines of the grid: fine where she walks, wide behind it.
fn lines(from: f32, to: f32, fine: (f32, f32)) -> Vec<f32> {
    let mut v = vec![from];
    while let Some(x) = v.last().copied().filter(|x| *x < to - 0.01) {
        let step = if x < fine.0 - 0.01 { (fine.0 - x).min(5.0) } else if x < fine.1 - 0.01 { 1.25 } else { (to - x).min(5.0) };
        v.push(x + step);
    }
    v
}

pub fn build(b: &mut Builder) {
    land(b);
    b.area = Area::Wadi;
    gorge(b);
    aqueduct(b);
    b.area = Area::Cistern;
    cistern(b);
    b.area = Area::Wadi;
    waterworks::canal(b);
    dam(b);
    hollow(b);
}

fn land(b: &mut Builder) {
    let (xs, zs) = (lines(LAND.0.x, LAND.1.x, (-32.5, 32.5)), lines(LAND.0.y, LAND.1.y, (84.0, 219.0)));
    let at = |i: usize, j: usize| vec2(xs[i], zs[j]);
    let point = |i: usize, j: usize| {
        let p = at(i, j);
        let y = height(p);
        // The rock is broken, not smooth; what lies within reach stays put.
        let loose = smooth(2.5, 6.0, beyond(p)) * 0.6 * f32::from(!over_the_hall(p) && p.y > START + 2.0);
        let q = vec3(p.x, 0.0, p.y) * 0.9;
        vec3(p.x + noise(q) * loose, y, p.y + noise(q + Vec3::splat(5.0)) * loose)
    };
    let mut parts: BTreeMap<(Area, Mat), Buf> = BTreeMap::new();
    let mut hulls = [Buf::default(), Buf::default()];
    for (j, i) in (0..zs.len() - 1).flat_map(|j| (0..xs.len() - 1).map(move |i| (j, i))) {
        let mid = (at(i, j) + at(i + 1, j + 1)) * 0.5;
        // The front of the cistern stands here.
        let built = (FRONT.0 - 0.6..FRONT.1).contains(&mid.x) && (mid.y - DOOR).abs() < 6.4;
        if built {
            continue;
        }
        let far = beyond(mid);
        let area = if far > 3.0 { Area::Vista } else { Area::Wadi };
        let q = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)];
        let tris = if (q[0].y - q[2].y).abs() <= (q[1].y - q[3].y).abs() { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
        for t in tris {
            let p = t.map(|k| q[k]);
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
            let mat = if n.y > 0.7 { Mat::Ground } else { Mat::Rock };
            let g = parts.entry((area, mat)).or_insert_with(|| Buf { uv_scale: if mat == Mat::Ground { 9.0 } else { 7.0 }, ..Default::default() });
            let ids = p.map(|v| {
                // Bands of colour that run along the whole gorge.
                let band = (v.y * 1.1 + noise(v * 0.09) * 2.0).sin() * 0.5 + 0.5;
                let rock = vec3(1.0, 0.84, 0.68).lerp(vec3(0.88, 0.62, 0.5), band * 0.85);
                let dry = smooth(-0.35, -0.9, v.y);
                let c = if mat == Mat::Ground { dune(v.xz()).lerp(vec3(0.72, 0.58, 0.44), dry * 0.6) } else { rock };
                let uv = if mat == Mat::Ground { [v.x / 9.0, v.z / 9.0] } else { box_uv(v, n, 7.0) };
                g.vert(v, n, uv, c, 0.0)
            });
            g.tri(ids[0], ids[1], ids[2]);
            if far < 14.0 {
                let h = &mut hulls[(mat == Mat::Rock) as usize];
                let ids = p.map(|v| h.vert(v, n, [0.0; 2], Vec3::ONE, 0.0));
                h.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
    for (h, s) in hulls.iter().zip([Surface::Grass, Surface::Stone]) {
        let col = b.mesh_hull(h, s);
        b.level.slopes.push(col);
    }
    for ((area, mat), g) in parts {
        b.area = area;
        terrain::split_into_cells(b, mat, &g);
    }
    // Palms along the rim, where the last water is.
    b.area = Area::Vista;
    for k in 0..46 {
        let h = |s: i32| hash(k, 91, s);
        let p = vec2(if k % 2 == 0 { -1.0 } else { 1.0 } * (18.0 + h(1) * 20.0), 92.0 + h(2) * 130.0);
        let d = beyond(p);
        if (7.0..18.0).contains(&d) && !over_the_hall(p) {
            terrain::palm(b, vec3(p.x, height(p) - 0.2, p.y), 5.0 + h(3) * 3.0, 500 + k as u32);
            b.level.colliders.pop();
            b.footprints.pop();
        }
    }
}

/// The dry canal from the gate of the hall to the dam, and who walks beside it.
fn gorge(b: &mut Builder) {
    let start = vec3(0.0, 0.0, START + 3.4);
    b.floor(vec3(-3.6, -1.4, START - 0.2), vec3(3.6, 0.0, 91.2));
    let zone = Aabb::new(vec3(-9.0, -1.0, START + 0.6), vec3(9.0, 4.0, 91.0));
    b.checkpoint_after(start, 0.0, zone, Some(Flag::SeedTaken));
    b.trigger_after(zone, Action::Say("say.wadi_1"), Some(Flag::SeedTaken));
    b.near(vec3(0.0, CANAL, 104.0), 9.0, Action::Say("say.wadi_canal"));
    // Curbs of the canal, broken here and there.
    for (s, z0, z1) in [(-1.0, 92.0, 101.0), (-1.0, 106.0, 117.0), (-1.0, 133.0, 148.8), (1.0, 92.0, 95.0), (1.0, 104.0, 121.0), (1.0, 131.0, 141.0), (1.0, 145.0, 148.8)] {
        b.solid(Mat::Stone, vec3(s * 3.75 - 0.3, -0.9, z0), vec3(s * 3.75 + 0.3, 0.28, z1));
    }
    // Water, once both sluices are open.
    let mut wet = Model::new();
    let y = -0.3;
    let g = buf(&mut wet, Mat::Water);
    for k in 0..29 {
        let z = 91.0 + k as f32 * 2.0;
        for i in 0..6 {
            let x = -3.0 + i as f32;
            let q = [vec3(x, y, z + 2.0), vec3(x + 1.0, y, z + 2.0), vec3(x + 1.0, y, z), vec3(x, y, z)];
            g.quad(q, Vec3::Y, q.map(|p| [(y - height(p.xz())).max(0.0), 0.0]), [1.0; 4]);
        }
    }
    let models = [b.model(Model::new()), b.model(wet)];
    b.level.conduits.push(Conduit { models, at: vec3(0.0, y, 120.0), path: vec![], power: Power::Flag(Flag::Flow) });
    b.trigger_after(Aabb::new(vec3(-14.0, -3.0, START), vec3(HALL[1], 12.0, 149.0)), Action::Say("say.wadi_flow"), Some(Flag::Flow));

    b.stage = 1;
    b.sentry(SpawnKind::Sentinel, vec3(-6.0, 0.0, 112.0), 25, Watch::Round(vec3(-6.4, 0.0, 100.0), vec3(-6.0, 0.0, 116.0)));
    b.sentry(SpawnKind::Archer, vec3(6.4, 0.0, 138.0), 25, Watch::Round(vec3(6.4, 0.0, 134.0), vec3(6.0, 0.0, 145.0)));
    b.sentry(SpawnKind::Sentinel, vec3(-6.0, 0.0, 140.0), 25, Watch::Round(vec3(-6.0, 0.0, 134.0), vec3(-6.0, 0.0, 146.0)));
    b.trigger(Aabb::new(vec3(-14.0, -3.0, 94.0), vec3(14.0, 5.0, 148.0)), Action::Wake(25));

    for (x, z, r, seed) in [(-8.0, 95.0, 1.3, 601), (9.2, 109.6, 0.85, 602), (-8.2, 137.6, 1.3, 603), (8.2, 142.0, 1.3, 604), (9.2, 117.4, 0.8, 605)] {
        terrain::rock(b, vec3(x, 0.2, z), vec3(r * 1.2, r, r), seed);
    }
    b.broken_column(vec3(-5.4, -0.2, 93.4), 3.0, 0.5, 611);
    b.broken_column(vec3(5.6, -0.2, 93.4), 1.7, 0.5, 612);
    b.ruins(vec3(9.0, 0.0, 114.0), 1.0, 5, 613);
    b.crystals(vec3(-9.4, 0.0, 143.8), 1.1, 614);
    for (x, z, h) in [(8.4, 90.4, 5.2), (-8.6, 146.4, 6.0), (8.8, 146.6, 5.0), (-8.0, 98.0, 4.6)] {
        terrain::palm(b, vec3(x, -0.1, z), h, (z * 7.0) as u32);
    }
    b.gems(vec3(0.0, CANAL, 96.0), vec3(0.0, CANAL, 110.0), 6, 0.0);
    b.item(Pickup::Medkit, vec3(8.6, 0.6, 121.0));
}

/// The high sluice: up an old tower, along the wall and over the broken aqueduct.
fn aqueduct(b: &mut Builder) {
    const TOWER: f32 = 5.4;
    const TOP: f32 = 6.2;
    let (face, line) = (-8.8, 127.0);
    super::court::landing(b, vec3(-15.0, -1.0, 103.6), vec3(face, TOWER, 111.4));
    b.gold_band(vec3(face, 4.7, 103.7), vec3(face, 4.7, 111.3), Vec3::X, 0.4);
    b.vines(vec3(face, TOWER * 0.5, 107.0), Vec3::X, 1.5, TOWER * 0.5 - 0.05, true);
    b.ledge(vec3(face, TOWER, 105.0), vec3(face, TOWER, 109.0), Vec3::X, true);
    b.near(vec3(-11.0, TOWER, 107.0), 2.4, Action::Say("say.wadi_aqueduct"));
    let wall = -11.0;
    b.solid(Mat::Stone, vec3(-15.0, -1.0, 111.4), vec3(wall, 13.8, 123.0));
    b.gold_band(vec3(wall, 12.6, 111.5), vec3(wall, 12.6, 122.9), Vec3::X, 0.4);
    b.solid(Mat::Stone, vec3(-15.119, TOWER - 1.0, 103.0), vec3(wall - 0.6, 13.8, 104.0));
    let edge = wall + 0.3;
    let e = |z: f32, y: f32| vec3(edge, y, z);
    // The first one reaches back over the roof of the tower.
    b.solid(Mat::Stone, vec3(-15.0, TOWER, 108.6), vec3(wall, 13.8, 111.5));
    b.shelf(e(108.9, 7.9), e(114.4, 7.9), Vec3::X, false);
    b.shelf(e(116.0, 8.3), e(120.6, 8.3), Vec3::X, true);
    b.go(Move::Walk, vec3(0.0, CANAL, 101.0));
    b.go(Move::Walk, vec3(-8.0, 0.0, 107.0));
    b.go(Move::Vines, vec3(face, TOWER, 107.0));
    b.go(Move::Mantle, vec3(face - 0.45, TOWER, 107.0));
    b.go(Move::Walk, vec3(wall + 1.0, TOWER, 109.9));
    b.go(Move::Grab, e(109.9, 7.9));
    b.go(Move::Shimmy, e(114.2, 7.9));
    b.go(Move::Hop, e(116.2, 8.3));
    b.go(Move::Shimmy, e(120.2, 8.3));

    // First span, first gap, the pier in the middle.
    let span = |b: &mut Builder, x0: f32, x1: f32, legs: &[f32]| {
        super::court::landing(b, vec3(x0, TOP - 1.0, line - 2.2), vec3(x1, TOP, line + 2.2));
        b.gold_band(vec3(x0, TOP - 0.6, line - 2.2), vec3(x1, TOP - 0.6, line - 2.2), -Vec3::Z, 0.4);
        for x in legs {
            b.solid(Mat::Stone, vec3(x - 0.8, -1.9, line - 1.8), vec3(x + 0.8, TOP - 0.95, line + 1.8));
        }
    };
    super::court::landing(b, vec3(-15.0, -1.0, 118.8), vec3(wall + 2.6, TOP, line - 2.2));
    span(b, -15.0, -6.6, &[-7.6]);
    span(b, -3.9, -0.4, &[-2.9, -1.4]);
    b.go(Move::Drop, vec3(wall + 1.2, TOP, 120.2));
    b.go(Move::Walk, vec3(-9.0, TOP, line));
    b.go(Move::Walk, vec3(-6.9, TOP, line));
    b.go(Move::Jump, vec3(-3.5, TOP, line));
    b.go(Move::Walk, vec3(-0.8, TOP, line));

    // A stone arch over the canal holds the ring.
    let far = 10.5;
    let ring = vec3((far - 0.4) * 0.5, TOP + 7.7, line);
    let crown = ring.y + 2.2;
    for s in [-1.0, 1.0] {
        b.column(vec3(ring.x, -0.6, line + s * 4.2), crown + 0.6, 0.6);
    }
    b.solid(Mat::Stone, vec3(ring.x - 0.75, crown, line - 5.2), vec3(ring.x + 0.75, crown + 1.0, line + 5.2));
    b.grapple_facing(ring, 5.5, vec3(ring.x, crown + 0.1, line), Vec3::X);
    b.gems(vec3(1.6, TOP + 0.8, line), vec3(8.6, TOP + 0.8, line), 4, -0.35);
    b.leg(Move::Swing, vec3(-0.8, TOP, line), ring);
    b.go(Move::Swing, vec3(far + 0.8, TOP, line));
    super::court::landing(b, vec3(far, -1.0, line - 3.4), vec3(18.0, TOP, line + 3.4));
    let zone = Aabb::new(vec3(far, TOP - 0.5, line - 3.4), vec3(18.0, TOP + 2.0, line + 3.4));
    b.checkpoint_after(vec3(12.0, TOP, line), PI * 0.5, zone, None);
    super::court::reliefs::mill(b, vec3(17.281, TOP, line));
    seal(b, vec3(15.2, TOP, line), -Vec3::X, Flag::HighFlow, None);
    b.item(Pickup::Secret, vec3(-13.4, TOWER + 0.8, 105.4));
    b.prop("coins", vec3(-12.6, TOWER, 105.0), 0.5, 0.9);
    b.go(Move::Walk, vec3(14.0, TOP, line));
    // Down over two blocks.
    super::court::landing(b, vec3(8.2, -1.0, line + 3.4), vec3(12.6, 3.1, line + 6.6));
    b.go(Move::Walk, vec3(11.4, TOP, line + 2.9));
    b.go(Move::Drop, vec3(10.6, 3.1, line + 4.8));
    b.go(Move::Walk, vec3(9.0, 3.1, line + 5.0));
    b.go(Move::Drop, vec3(6.8, 0.0, line + 5.0));
}

/// The deep sluice: pillars over what is left of the water, a gallery and bars back to the loft over the entrance.
fn cistern(b: &mut Builder) {
    let [x0, x1, z0, z1] = HALL;
    let (top, stone) = (13.0, Mat::StoneDeep);
    // Of the doorway: the frame outside stands back a little.
    let (half, gap) = (1.8, 1.86);
    b.in_area(Area::Wadi, |b| {
        for (lo, hi) in [(DOOR - 6.6, DOOR - gap), (DOOR + gap, DOOR + 6.6)] {
            b.solid(Mat::Stone, vec3(FRONT.0, -1.0, lo), vec3(x0 - 0.3, 15.8, hi));
        }
        b.solid(Mat::Stone, vec3(FRONT.0, 7.282, DOOR - gap - 0.05), vec3(x0 - 0.3, 15.8, DOOR + gap + 0.05));
        for s in [-1.0, 1.0] {
            b.column(vec3(FRONT.0 - 0.9, -0.3, DOOR + s * 3.0), 7.4, 0.5);
            b.brazier(vec3(FRONT.0 - 1.6, -0.1, DOOR + s * 4.4), 1.2);
        }
        b.solid(Mat::Stone, vec3(FRONT.0 - 1.7, 7.2, DOOR - 4.0), vec3(FRONT.0 + 0.1, 8.0, DOOR + 4.0));
        // Its foot and its flanks close the gap to the rock.
        b.solid(Mat::Stone, vec3(16.0, -1.2, DOOR - 6.7), vec3(FRONT.0 + 0.05, -0.04, DOOR + 6.7));
        for s in [-1.0, 1.0] {
            let (a, c) = (DOOR + s * 4.9, DOOR + s * 6.7);
            b.solid(Mat::Stone, vec3(15.9, -1.2, a.min(c)), vec3(FRONT.0 + 0.05, 15.4, a.max(c)));
        }
        b.gold_band(vec3(FRONT.0, 13.4, DOOR - 4.8), vec3(FRONT.0, 13.4, DOOR + 4.8), -Vec3::X, 0.6);
        b.floor(vec3(14.6, -1.2, DOOR - 2.6), vec3(x0, 0.0, DOOR + 2.6));
    });
    let low = PIT - 0.6;
    b.solid(stone, vec3(x0 - 0.35, low, z0 - 1.0), vec3(x0, top + 0.2, DOOR - half));
    b.solid(stone, vec3(x0 - 0.35, low, DOOR + half), vec3(x0, top + 0.2, z1 + 1.0));
    b.solid(stone, vec3(x0 - 0.35, 7.216, DOOR - half - 0.05), vec3(x0, top + 0.2, DOOR + half + 0.05));
    b.solid(stone, vec3(x1, low, z0 - 1.0), vec3(x1 + 1.0, top + 0.2, z1 + 1.0));
    b.solid(stone, vec3(x0 - 0.3, low, z0 - 1.0), vec3(x1 + 1.0, top + 0.2, z0));
    b.solid(stone, vec3(x0 - 0.3, low, z1), vec3(x1 + 1.0, top + 0.2, z1 + 1.0));
    ceiling(b, vec3(x0 - 0.3, top, z0 - 0.5), vec3(x1 + 1.0, top + 0.8, z1 + 0.5));
    for (z, n) in [(z0, Vec3::Z), (z1, -Vec3::Z)] {
        b.gold_band(vec3(x0, 9.6, z), vec3(x1, 9.6, z), n, 0.5);
    }
    for (x, z, n) in [(27.0, z0, Vec3::Z), (33.4, z0, Vec3::Z), (31.0, z1, -Vec3::Z)] {
        b.mural(vec3(x, 5.0, z), n, vec2(1.8, 2.5), (x as usize) % 4);
    }
    sand_at(b, vec2(x0, z0), vec2(x1, z1), PIT);
    waterworks::basin(b);

    // Entrance, with the way out of the water.
    let bank = 23.0;
    b.floor(vec3(x0, PIT - 0.5, z0), vec3(bank, 0.0, z1));
    // At the ladder her hands catch the rungs instead of the stone.
    let ladder = waterworks::QUAY_LADDER;
    for (a, z) in [(z0 + 0.6, ladder - 0.81), (ladder + 0.81, 100.2)] {
        b.ledge(vec3(bank, 0.0, a), vec3(bank, 0.0, z), Vec3::X, true);
    }
    let zone = Aabb::new(vec3(x0, -1.0, z0), vec3(bank, 3.0, z1));
    b.checkpoint_after(vec3(20.6, 0.0, DOOR), PI * 0.5, zone, None);
    b.near(vec3(20.6, 0.0, DOOR), 2.4, Action::Say("say.cistern"));
    b.fire_bowl(vec3(20.0, 0.0, 91.0), 1.2, AETHER);
    let pillars = [(vec3(26.0, 0.0, 99.0), 1.2), (vec3(29.4, 0.4, 96.6), 1.2), (vec3(33.2, 0.8, 95.0), 1.2)];
    for (p, r) in pillars {
        round_pillar(b, p, r, PIT - 0.3);
    }
    round_pillar(b, vec3(31.4, 0.8, 91.2), 1.1, PIT - 0.3);
    // Sight the cache past the end pillar. The archer can see the
    // surface, but the vault continues below the eastern sill.
    let pocket = vec3(34.73, PIT + 0.971, 91.287);
    b.item(Pickup::Secret, pocket);
    waterworks::cache(b, pocket);
    // Eastern landing and the gallery over it.
    let (landing, gallery, west) = (1.2, 3.75, 36.2);
    b.floor(vec3(west, PIT - 0.5, z0), vec3(x1, landing, 97.0));
    super::court::reliefs::shell(b, vec3(west, 0.421, pocket.z), 0.764);
    super::court::reliefs::shell(b, vec3(west, -4.557, pocket.z), 0.971);
    waterworks::gallery(b, west, gallery);
    b.ledge(vec3(west + 0.5, gallery, 97.0), vec3(x1 - 0.5, gallery, 97.0), -Vec3::Z, true);
    b.gold_band(vec3(west, gallery - 0.6, 97.0), vec3(x1, gallery - 0.6, 97.0), -Vec3::Z, 0.35);
    b.item(Pickup::Medkit, vec3(42.6, landing + 0.6, 90.6));
    b.fire_bowl(vec3(42.8, gallery, 98.2), 1.2, AETHER);
    // The archer covers the stepping stones from solid ground. The
    // tunnel exits behind him on the other side of the drying screen.
    let post = vec3(40.928, landing, 91.381);
    let stones = Watch::Post(vec3(29.4, 0.4, 96.6), vec3(31.4, 0.8, 91.2));
    b.sentry(SpawnKind::Archer, post, 26, stones);
    b.stage = 1;
    b.trigger(Aabb::new(vec3(x0, -3.0, z0), vec3(x1, 9.0, z1)), Action::Wake(26));

    b.go(Move::Walk, vec3(7.6, 0.0, 128.6));
    b.go(Move::Walk, vec3(7.6, 0.0, 122.4));
    b.go(Move::Walk, vec3(5.4, 0.0, 104.0));
    // Step past the first awning post before turning into the hall.
    b.go(Move::Walk, vec3(8.46, 0.0, DOOR));
    b.go(Move::Walk, vec3(12.0, 0.0, DOOR));
    b.go(Move::Walk, vec3(22.4, 0.0, DOOR));
    let mut from = vec3(22.6, 0.0, DOOR);
    for (p, r) in pillars {
        let d = (p - from).with_y(0.0).normalize();
        b.go(Move::Walk, from);
        b.go(Move::Jump, p - d * 0.6);
        let next = pillars.iter().find(|q| q.0.x > p.x + 0.1).map_or(vec3(west + 1.0, landing, 94.6), |q| q.0);
        from = p + (next - p).with_y(0.0).normalize() * (r - 0.4);
    }
    b.go(Move::Walk, from);
    b.go(Move::Jump, vec3(west + 0.8, landing, 94.6));
    b.go(Move::Walk, vec3(38.6, landing, 96.0));
    b.go(Move::Grab, vec3(38.6, gallery, 97.0));
    b.go(Move::Mantle, vec3(38.6, gallery, 97.45));

    // Bars along the north wall, to the loft over the entrance.
    let line = 105.6;
    b.go(Move::Walk, vec3(37.0, gallery, line));
    for (x, y) in [(33.2, gallery + 2.6), (30.0, gallery + 2.75), (26.8, gallery + 2.9)] {
        for s in [-2.4, 2.4] {
            b.column(vec3(x, PIT - 0.3, line + s), y + 1.2 - PIT + 0.3, 0.34);
        }
        b.pole(vec3(x, y, line - 2.06), vec3(x, y, line + 2.06));
        b.go(Move::Pole, vec3(x, y, line));
    }
    let loft = gallery + 0.45;
    b.floor(vec3(x0, -0.5, 102.4), vec3(23.4, loft, z1));
    b.gold_band(vec3(23.4, loft - 0.5, 102.5), vec3(23.4, loft - 0.5, z1), Vec3::X, 0.35);
    b.go(Move::Pole, vec3(22.6, loft, line));
    super::court::reliefs::spring(b, vec3(x0, loft, line));
    seal(b, vec3(20.2, loft, line), Vec3::X, Flag::DeepFlow, None);
    b.go(Move::Walk, vec3(21.6, loft, line));
    // And down.
    super::court::landing(b, vec3(bank - 0.04, PIT - 0.5, 100.47), vec3(26.2, 2.0, z1));
    b.go(Move::Walk, vec3(23.0, loft, 104.4));
    b.go(Move::Drop, vec3(24.6, 2.0, 104.4));
    b.go(Move::Walk, vec3(24.4, 2.0, 101.6));
    b.go(Move::Walk, vec3(23.6, 2.0, 101.5));
    b.go(Move::Drop, vec3(21.6, 0.0, 101.4));
    b.go(Move::Walk, vec3(19.6, 0.0, DOOR));
    b.go(Move::Walk, vec3(12.0, 0.0, DOOR));
    b.go(Move::Walk, vec3(8.46, 0.0, DOOR));
    b.light_shaft(vec3(30.0, top, 93.0), vec3(28.6, PIT, 98.0), 3.0);
    b.light_shaft(vec3(40.4, top, 101.0), vec3(39.2, gallery, 103.6), 2.0);
    b.level.lamps.push(PointLight { pos: vec3(30.0, 5.0, 100.0), color: AETHER * 1.0, radius: 15.0 });
    pilaster(b, x1, -1.0, (gallery, 9.4), 100.0);
    pilaster(b, x1, -1.0, (gallery, 9.4), 107.0);
}

/// Wall across the gorge. Its gate opens for the water and for whoever brought it.
fn dam(b: &mut Builder) {
    let open = vec2(6.0, 7.4);
    b.portal_wall((-16.0, 16.0), (0.0, 19.0), DAM, open);
    b.floor(vec3(-5.0, -1.4, 148.6), vec3(5.0, 0.0, 155.0));
    stone_gate(b, vec3(0.0, 0.0, 151.0), open, Some(Flag::Flow), Some(Flag::TreeSealed));
    if let Some(g) = b.level.gates.last_mut() {
        g.shut_when = None;
    }
    for (x, flag) in [(-1.5, Flag::HighFlow), (1.5, Flag::DeepFlow)] {
        emblem(b, vec3(x, 10.6, DAM.0 - 0.32), flag);
    }
    b.show(Mat::Stone, vec3(-3.4, 9.0, DAM.0 - 0.5), vec3(3.4, 9.4, DAM.0 + 0.1));
    b.show(Mat::Stone, vec3(-3.0, 9.35, DAM.0 - 0.3), vec3(3.0, 11.9, DAM.0 + 0.1));
    b.gold_band(vec3(-16.0, 13.6, DAM.0), vec3(16.0, 13.6, DAM.0), -Vec3::Z, 0.6);
    for s in [-1.0, 1.0] {
        b.guardian(vec3(s * 6.4, 0.0, 148.4), PI, 1.2);
        b.fire_bowl(vec3(s * 4.2, 0.0, 149.3), 1.1, AETHER);
    }
    let zone = Aabb::new(vec3(-9.0, -2.0, 143.0), vec3(9.0, 3.0, 149.6));
    b.checkpoint_after(vec3(0.0, 0.0, 149.0), 0.0, zone, Some(Flag::Flow));
    b.near(vec3(0.0, 0.0, 146.0), 4.0, Action::Say("say.wadi_dam"));
    for p in [vec3(5.6, 0.0, 104.0), vec3(7.6, 0.0, 122.4), vec3(1.0, CANAL, 129.0), vec3(0.0, CANAL, 140.0), vec3(0.0, 0.0, 149.4), vec3(0.0, 0.0, 158.0)] {
        b.go(Move::Walk, p);
    }
}

/// Where the city began: a tree that has waited for years.
fn hollow(b: &mut Builder) {
    let altar = ALTAR;
    great_tree(b);
    // Paved ring around the altar.
    b.floor(vec3(-3.4, -1.2, altar.z - 3.4), vec3(3.4, 0.08, altar.z + 3.4));
    let f = Frame3::at(altar + Vec3::Y * 0.08);
    b.buf(Mat::Gold, altar).lathe(f, &[(3.0, PROUD), (2.7, PROUD)], 40, false);
    let stone = Mat::Stone;
    b.buf(stone, altar).lathe(f, &[(1.3, 0.0), (1.3, 0.16), (0.7, 0.3), (0.42, 0.7), (0.72, 0.86), (0.6, 0.92), (0.0, 0.8)], 24, false);
    b.buf(Mat::Gold, altar).lathe(f, &[(0.74, 0.82), (0.78, 0.88), (0.7, 0.94)], 24, true);
    b.hull(altar - vec3(0.7, 0.0, 0.7), altar + vec3(0.7, 1.0, 0.7), Surface::Stone);
    b.level.lamps.push(PointLight { pos: altar + Vec3::Y * 2.2, color: AETHER * 1.4, radius: 12.0 });
    b.usable(UseKind::Relic, altar + Vec3::Y * 0.08 - Vec3::Z, -Vec3::Z, false);
    for k in 0..9 {
        let a = (k as f32 / 9.0 * 1.5 + 0.25) * PI;
        let p = vec3(a.sin() * 18.5, -0.2, 184.0 - a.cos() * 18.5);
        b.broken_column(p, 2.2 + hash(k, 95, 1) * 3.4, 0.6, 640 + k);
    }
    for (x, z, h) in [(-17.0, 172.0, 6.0), (18.0, 176.0, 5.4), (-20.0, 192.0, 6.6), (19.4, 196.0, 6.0)] {
        terrain::palm(b, vec3(x, -0.1, z), h, (z * 3.0 + x) as u32);
    }
    b.item(Pickup::Medkit, vec3(-14.0, 0.6, 166.4));
    b.item(Pickup::Medkit, vec3(14.6, 0.6, 167.0));
    b.gems(vec3(-9.0, 0.0, 168.0), vec3(9.0, 0.0, 168.0), 7, 0.0);
    b.near(vec3(0.0, 0.0, 158.0), 4.0, Action::Say("say.tree"));

    let back = PI;
    for (kind, x, z, zone) in [
        (SpawnKind::Sentinel, -6.0, 180.0, 30),
        (SpawnKind::Sentinel, 6.0, 180.0, 30),
        (SpawnKind::Archer, -12.0, 186.0, 30),
        (SpawnKind::Archer, 12.0, 186.0, 30),
        (SpawnKind::Brute, 0.0, 183.0, 31),
        (SpawnKind::Sentinel, -9.0, 184.0, 31),
        (SpawnKind::Sentinel, 9.0, 184.0, 31),
    ] {
        b.spawn(kind, vec3(x, 0.0, z), back, zone);
    }
    let zone = Aabb::new(vec3(-20.0, -2.0, 164.0), vec3(20.0, 5.0, 194.0));
    b.level.encounters.push(Encounter { zone, waves: vec![30, 31], seals: Some(Flag::TreeSealed), won: Flag::TreeWon });
    let all = Aabb::new(vec3(-26.0, -2.0, 156.0), vec3(26.0, 6.0, 208.0));
    b.checkpoint_after(vec3(0.0, 0.0, 176.0), 0.0, Aabb::new(vec3(-12.0, -2.0, 166.0), vec3(12.0, 4.0, 194.0)), Some(Flag::TreeWon));
    b.trigger_after(all, Action::Say("say.tree_won"), Some(Flag::TreeWon));
    b.go(Move::Walk, vec3(0.0, 0.0, 176.0));
    b.go(Move::Walk, vec3(0.0, 0.08, 186.9));
}

/// Trunk like a tower with bare branches. The crown comes back when the seed is planted.
fn great_tree(b: &mut Builder) {
    let at = TREE;
    let bark = vec3(0.86, 0.78, 0.74);
    let h = |k: i32, s: i32| hash(k, 97, s);
    let mut g = Buf { tint: bark, ..Default::default() };
    let bend = trunk;
    // Several stems grown into one.
    for k in 0..7 {
        let turn = k as f32 / 7.0 * TAU;
        let pts: Vec<Vec3> = (0..=18)
            .map(|i| i as f32 / 18.0)
            .map(|t| {
                let a = turn + t * 1.5;
                let out = 1.75 * (1.0 - t * 0.62) + 3.4 * (1.0 - t * 7.0).max(0.0).powi(2);
                bend(t) + vec3(a.cos(), 0.0, a.sin()) * out
            })
            .collect();
        g.tube(&pts, 1.55, 0.5, 9);
    }
    let core: Vec<Vec3> = (0..=10).map(|i| bend(i as f32 / 10.0)).collect();
    g.tube(&core, 2.0, 0.7, 10);
    let mut tips = vec![];
    for k in 0..13 {
        let t = 0.5 + 0.5 * (k as f32 + 0.5) / 13.0;
        let a = k as f32 * 2.39996 + h(k, 1) * 0.5;
        let len = (15.0 - 8.0 * t) * (0.85 + h(k, 2) * 0.4);
        let d = vec3(a.cos(), 0.0, a.sin());
        let side = Vec3::Y.cross(d);
        let from = bend(t);
        let arm = |u: f32| from + d * len * u + Vec3::Y * len * (0.75 * u - 0.32 * u * u) + side * (u * 5.0 + h(k, 3) * TAU).sin() * 0.5 * u;
        let pts: Vec<Vec3> = (0..=9).map(|i| arm(i as f32 / 9.0)).collect();
        let r = 0.95 - 0.55 * t;
        g.tube(&pts, r, 0.12, 7);
        tips.push(arm(0.92));
        for j in 0..3 {
            let u = 0.4 + 0.2 * j as f32;
            let s = if (j + k) % 2 == 0 { 1.0 } else { -1.0 };
            let twig: Vec<Vec3> = (0..=5).map(|i| i as f32 / 5.0).map(|v| arm(u) + (d * 0.6 + side * s + Vec3::Y * 0.6) * len * 0.3 * v - Vec3::Y * v * v * 0.6).collect();
            g.tube(&twig, r * 0.4, 0.05, 5);
        }
    }
    // Roots that run out into the hollow.
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + 0.35;
        // None across the way to the altar.
        if a.sin() < -0.8 {
            continue;
        }
        let d = vec3(a.cos(), 0.0, a.sin());
        let len = 8.0 + h(k, 5) * 5.0;
        let pts: Vec<Vec3> = (0..=10).map(|i| i as f32 / 10.0).map(|u| at + d * (2.2 + len * u) + Vec3::Y.cross(d) * (u * 6.0 + h(k, 6) * 6.0).sin() * 1.1 * u + Vec3::Y * (1.5 * (1.0 - u).powi(2) - 0.35)).collect();
        g.tube(&pts, 1.0, 0.28, 8);
    }
    g.tint = Vec3::ONE;
    b.buf(Mat::Wood, at).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Wood);
    let mut crown = |tip, lift, radius, hue, seed| {
        let mut leaves = Model::new();
        terrain::crown(buf(&mut leaves, Mat::Leaf), Vec3::Y * lift, radius, hue, seed);
        let id = b.model(leaves);
        b.level.tree_crowns.push((id, tip));
    };
    for (k, tip) in tips.iter().enumerate() {
        crown(*tip, 0.6, 3.3 + h(k as i32, 7) * 1.2, 0.35 + h(k as i32, 8) * 0.4, 700 + k as u32);
    }
    crown(bend(1.0), 1.6, 4.6, 0.5, 699);
    creeper(b, vec3(-15.0, 13.0, DAM.1), Vec3::Z, 0.4, 88);
}
