//! Storm Peak: the shoulder of the mountain east of the broken roof, where the wind has had its way since the vane jammed. A garden in the
//! lee, a path around a buttress that has to be run between two gusts, a climb, a dark camera obscura, and the court of the winds on top.
//! Once the vane turns again the stair from there straight down to the garden opens.
use super::*;
use crate::world::{SpawnKind, marks::{How, Mark}, terrain::Island};

/// Garden in the lee.
pub(super) const TERRACE: Vec3 = vec3(78., 54., 108.);
/// Court of the winds.
pub(super) const ROSE: Vec3 = vec3(84., 62.5, 160.);
pub(super) const ROSE_RADIUS: f32 = 16.;
/// Waves of the fight on top.
const WAVES: [u32; 3] = [240, 241, 242];

/// Stones of the path: middle of the top, half size, and the sheltered place on it.
const SHELVES: [(Vec3, Vec2, Vec3); 4] = [
    (vec3(99.9, 54.4, 119.2), vec2(2.2, 2.3), vec3(99.9, 54.4, 120.3)),
    (vec3(107.4, 55., 120.1), vec2(2.2, 2.2), vec3(106.9, 55., 121.3)),
    (vec3(107.3, 55.6, 127.7), vec2(2.3, 2.2), vec3(106.2, 55.6, 127.7)),
    (vec3(106.9, 56.2, 135.1), vec2(2.4, 2.3), vec3(105.8, 56.2, 135.1)),
];
/// Seconds from one gust to the next, and how long it blows.
const CYCLE: f32 = 7.2;
const BLOWS: f32 = 3.1;

/// 0..1. A gust takes half a second to grow, and everything that flutters shows it coming.
pub(super) fn gust(t: f32) -> f32 {
    let u = t.rem_euclid(CYCLE);
    terrain::smooth(0., 0.55, u) * terrain::smooth(BLOWS, BLOWS - 0.7, u)
}
/// The wind splits on the buttress and spills over the path around it. Every stone of the path has a niche in the lee.
pub(super) fn gale(p: Vec3, t: f32) -> Vec3 {
    if !Aabb::new(vec3(95.2, 53.2, 113.), vec3(113., 60., 138.4)).has(p) {
        return Vec3::ZERO;
    }
    let lee = SHELVES.iter().map(|s| terrain::smooth(0.85, 1.6, p.distance(s.2))).fold(1., f32::min);
    let south = terrain::smooth(125., 122., p.z);
    let out = (X * (1. - south) - Z * south).normalize_or(X);
    out * (gust(t) * 9.5 * lee)
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    terrace(b);
    path(b);
    climb(b);
    hall(b);
    rose(b);
}

/// Wind sock: a pole with a streamer that shows what the air does.
fn sock(b: &mut Builder, foot: Vec3, h: f32) {
    let top = foot + Y * h;
    b.buf(Mat::Wood, foot).tube(&[foot - Y * 0.5, top], 0.11, 0.07, 8);
    b.buf(Mat::Gold, foot).lathe(Frame3::at(top), &[(0.13, 0.), (0.16, 0.1), (0., 0.34)], 8, false);
    b.hull(foot - vec3(0.1, 0.4, 0.1), foot + vec3(0.1, h, 0.1), Surface::Wood);
    let arm = top - Y * 0.14;
    b.buf(Mat::Wood, foot).tube(&[arm - X * 0.5, arm + X * 0.5], 0.045, 0.045, 6);
    b.banner(arm - Y * 0.02, Z, 0.72, 2.3);
}

fn terrace(b: &mut Builder) {
    ridge::walk(b, vec3(63.2, 53.96, 104.), vec3(72.4, 54.04, 105.6), 5.4, Mat::Paving);
    garden::arch(b, vec3(65.4, 54., 104.3), X, 5.4);
    // Nobody runs the car in this wind: its gate is tied to the vane on the peak.
    ridge::shutter(b, O - Z * 9., -Z, 6., GaleVane);
    b.stage = 11;
    let isle = Island {
        discs: vec![(vec3(77., 54., 108.), 9.), (vec3(86., 54., 114.), 8.)],
        flats: vec![(vec2(77., 108.), 5., 54.), (vec2(86., 120.), 4., 54. - SUNK), (vec2(91.5, 116.5), 3., 54. - SUNK)],
        paths: vec![(vec![vec2(71., 105.5), vec2(79., 109.), vec2(85., 115.), vec2(86., 121.)], 1.2), (vec![vec2(83., 113.), vec2(92., 116.5)], 1.)],
        bumps: 0.16,
        depth: 8.5,
        seed: 23.,
        thickets: vec![(vec2(80.5, 103.6), 2.2)],
        ..Default::default()
    };
    for (x, z, h) in [(73.6, 112.8, 7.2), (70.9, 109.2, 5.4), (90.4, 108.9, 6.2)] {
        let q = vec2(x, z);
        terrain::conifer(b, vec3(x, isle.height(q), z), h, 1., 520 + x as u32);
        b.hull(vec3(x - 0.18, 53.5, z - 0.18), vec3(x + 0.18, 53.5 + h * 0.86, z + 0.18), Surface::Wood);
    }
    terrain::rock(b, vec3(75.4, 54.3, 115.4), vec3(1.7, 1.5, 1.3), 31);
    terrain::rock(b, vec3(92.8, 54.2, 111.6), vec3(1.5, 1.8, 1.4), 32);
    for (k, q) in [(74.2, 103.4), (78.6, 114.4), (87.9, 108.4), (82.2, 106.6), (90.6, 120.)].into_iter().enumerate() {
        let at = vec2(q.0, q.1);
        if isle.sdf(at) < -0.8 {
            terrain::fern(b, vec3(at.x, isle.height(at), at.y), 0.6, 540 + k as u32);
        }
    }
    super::super::cliffs::finish_island(b, &isle, 6);
    sock(b, vec3(82.6, 54., 119.4), 5.2);
    sock(b, vec3(90.8, 54., 113.4), 4.6);
    // Landing where the path leaves the meadow.
    ridge::landing(b, vec3(93.2, 54., 117.4), 2.1, 2.3, Mat::Stone);
    b.checkpoint_after(TERRACE, 0.9, Aabb::around(TERRACE, vec3(8., 2., 7.)), None);
    b.item(Pickup::Medkit, vec3(73.2, 54.6, 105.9));
    b.leg(Move::Walk, vec3(72., 54., 105.6), vec3(77.4, 54., 108.));
    b.trigger(Aabb::around(TERRACE, vec3(8., 2., 7.)), Action::Say("say.orrery_storm"));
}

/// Around the buttress. Whoever is blown off lands on the ledge below, with ivy back to the start.
fn path(b: &mut Builder) {
    terrain::rock(b, vec3(97.6, 53.5, 130.6), vec3(7.6, 12., 8.6), 211);
    terrain::rock(b, vec3(99.4, 58., 126.5), vec3(4.3, 6.5, 4.6), 212);
    for (k, (p, half, calm)) in SHELVES.into_iter().enumerate() {
        ridge::plinth(b, p, half.x, half.y, Mat::Stone);
        let mut foot = Buf { uv_scale: 7., ..Default::default() };
        foot.append(&terrain::boulder(p - Y * 3.1, vec3(half.x * 1.02, 2.9, half.y * 1.02), 230 + k as i32), Mat4::IDENTITY);
        for v in &mut foot.verts {
            v.pos[1] = v.pos[1].min(p.y - 0.7);
        }
        b.buf(Mat::Rock, p).append(&foot, Mat4::IDENTITY);
        b.mesh_hull(&foot, Surface::Stone);
        // Two ribs of the rock hold the wind off.
        let inward = if k < 2 { Z } else { -X };
        let side = Y.cross(inward);
        for s in [-1., 1.] {
            let q = calm + inward * 0.35 + side * s * 1.02;
            b.solid_at(Mat::Rock, Frame3::yaw(q + Y * 0.95, dir_yaw(inward)), vec3(0.24, 1.05, 0.62));
        }
        b.show(Mat::Gold, calm - vec3(0.32, 0.02, 0.32), calm + vec3(0.32, 0.018, 0.32));
        if k < 3 {
            let pole = p - inward * (if k < 2 { half.y } else { half.x } - 0.3) + side * 1.7;
            sock(b, pole, 3.1);
        }
    }
    b.leg(Move::Jump, vec3(95., 54., 118.6), vec3(98., 54.4, 118.9));
    b.leg(Move::Jump, vec3(101.95, 54.4, 119.3), vec3(105.4, 55., 119.6));
    b.leg(Move::Jump, vec3(107.3, 55., 122.15), vec3(107.3, 55.6, 125.65));
    b.leg(Move::Jump, vec3(107.2, 55.6, 129.7), vec3(107.1, 56.2, 133.1));
    let low = Island {
        discs: vec![(vec3(98., 51.2, 116.4), 5.), (vec3(106., 51.2, 117.), 6.4), (vec3(109., 51.3, 125.), 6.4), (vec3(109., 51.4, 133.), 6.)],
        flats: vec![(vec2(96.6, 117.), 2.4, 51.2)],
        bumps: 0.3,
        depth: 8.,
        seed: 29.,
        ..Default::default()
    };
    net::climb(b, vec3(95.34, 54., 117.4), X, 2.8);
    // Something rattles in a cage under the path: the counterweight above it is out of reach, but not out of range.
    let cage = vec3(99.2, 51.2, 113.2);
    terrain::rock(b, cage + vec3(-0.2, 1.4, -2.9), vec3(3.4, 4.6, 2.3), 240);
    for s in [-1., 1.] {
        b.solid_at(Mat::Stone, Frame3::at(cage + vec3(s * 1.15, 1.1, -0.5)), vec3(0.3, 1.3, 1.05));
    }
    b.solid_at(Mat::Marble, Frame3::at(cage + vec3(0., 2.6, -0.5)), vec3(1.5, 0.22, 1.15));
    let mut grate = Model::new();
    for k in -3..=3 {
        buf(&mut grate, Mat::Gold).tube(&[vec3(k as f32 * 0.25, -1.1, 0.), vec3(k as f32 * 0.25, 1.1, 0.)], 0.04, 0.04, 6);
    }
    for y in [-1.05, 0., 1.05] {
        buf(&mut grate, Mat::Gold).tube(&[vec3(-0.84, y, 0.), vec3(0.84, y, 0.)], 0.05, 0.05, 6);
    }
    heights::moving(b, grate, cage + vec3(0., 1.12, 0.42), vec3(0.85, 1.14, 0.06), Quat::IDENTITY, -Y * 2.5, SunCradle);
    let wheel = cage + vec3(0., 6.3, 0.9);
    entrance::beam(b, wheel + vec3(0., 0.35, -3.4), wheel + Y * 0.35, 0.14, 0.1);
    b.buf(Mat::Gold, wheel).tube(&[wheel - X * 0.1, wheel + X * 0.1], 0.34, 0.34, 14);
    entrance::beam(b, wheel + Z * 0.33, cage + vec3(0., 2.3, 0.5), 0.02, 0.02);
    b.level.marks.push(Mark { pos: wheel, radius: 0.38, how: How::Shot, needs: None, sets: SunCradle, facing: Vec3::ZERO, hint: Some("hint.orrery_shoot") });
    b.item(Pickup::Secret, cage + vec3(0., 0.66, -0.4));
    super::super::cliffs::finish_island(b, &low, 5);
}

fn climb(b: &mut Builder) {
    // From the last stone up the ivy to a ledge, then bars over the cleft to the door of the hall.
    let top = 60.4;
    let block = |b: &mut Builder, mat, lo: Vec3, hi: Vec3| {
        // Nobody stands on the worn corners.
        let rim = vec3(0.07, 0., 0.07);
        b.show(mat, lo, hi);
        b.hull(lo + rim, hi - rim, Surface::Stone);
    };
    block(b, Mat::Stone, vec3(104.2, 55., 137.3), vec3(109.8, 56.2, 139.2));
    block(b, Mat::Rock, vec3(102.6, 49., 139.2), vec3(112.6, top - 0.06, 146.));
    b.solid(Mat::Paving, vec3(103., top - 0.3, 139.3), vec3(112.2, top, 145.8));
    net::climb(b, vec3(107., top, 139.1), -Z, 4.2);
    terrain::rock(b, vec3(100.4, 57., 142.6), vec3(3.4, 8.2, 4.6), 251);
    terrain::rock(b, vec3(114.6, 55., 142.4), vec3(3., 8.6, 4.4), 252);
    b.leg(Move::Walk, vec3(107., 56.2, 135.4), vec3(107., 56.2, 138.5));
    b.leg(Move::Vines, vec3(107., 56.2, 138.6), vec3(107., top, 139.6));
    let x = 109.;
    for k in 0..2 {
        let q = vec3(x, top + 2.6 + 0.14 * k as f32, 149.1 + 3.95 * k as f32);
        b.pole(q - X * 2., q + X * 2.);
        for s in [-1., 1.] {
            let post = q + X * s * 2.35;
            entrance::beam(b, post - Y * 16., post + Y * 1.7, 0.2, 0.14);
            b.buf(Mat::Wood, post).tube(&[q + X * s * 2., post], 0.09, 0.09, 6);
        }
        b.buf(Mat::Wood, q).tube(&[q - X * 2.6 + Y * 1.5, q + X * 2.6 + Y * 1.5], 0.13, 0.13, 8);
    }
    let net = vec3(x, 56.6, 146.1);
    net::sling(b, net, net + Z * 8.3, 2.7);
    net::climb(b, vec3(x, top, 146.), Z, top - net.y);
    // Porch of the hall.
    b.solid(Mat::Stone, vec3(105.6, 57., 154.7), vec3(112.4, 61., 155.8));
    b.show(Mat::Marble, vec3(105.5, 60.72, 154.6), vec3(112.5, 61.035, 155.1));
    b.item(Pickup::Medkit, vec3(104.4, top + 0.55, 144.6));
}

/// Walls of the camera obscura: where its three pictures hide.
pub(super) fn pictures() -> [(Flag, Vec3, Vec3); 3] {
    [(DarkSun, vec3(113.2, 65., 170.45), -Z), (DarkMoon, vec3(119.45, 64.4, 161.4), -X), (DarkStar, vec3(115.2, 66., 156.55), Z)]
}

fn hall(b: &mut Builder) {
    let (lo, hi) = (vec3(104., 61., 156.), vec3(120., 69., 171.));
    b.solid(Mat::PavingDeep, vec3(lo.x - 0.4, 56., lo.z - 0.2), vec3(hi.x + 0.5, 61., hi.z + 0.5));
    // South wall with the door she comes in by, west wall with the one that the pictures open.
    for (a, c) in [
        (vec3(lo.x - 0.6, 61., lo.z - 0.5), vec3(107.5, 69., lo.z + 0.5)),
        (vec3(110.5, 61., lo.z - 0.5), vec3(hi.x + 0.6, 69., lo.z + 0.5)),
        (vec3(107.5, 64.4, lo.z - 0.5), vec3(110.5, 69., lo.z + 0.5)),
        (vec3(lo.x - 0.6, 61., hi.z - 0.5), vec3(hi.x + 0.6, 69., hi.z + 0.5)),
        (vec3(hi.x - 0.5, 61., lo.z), vec3(hi.x + 0.53, 69., hi.z)),
        (vec3(lo.x - 0.53, 61., lo.z), vec3(lo.x + 0.5, 69., 158.4)),
        (vec3(lo.x - 0.53, 61., 161.6), vec3(lo.x + 0.5, 69., hi.z)),
        (vec3(lo.x - 0.53, 64.5, 158.4), vec3(lo.x + 0.5, 69., 161.6)),
        (vec3(lo.x - 0.7, 68.4, lo.z - 0.6), vec3(hi.x + 0.7, 69.3, hi.z + 0.6)),
    ] {
        b.solid(Mat::StoneDeep, a, c);
    }
    for (p, d, w) in [(vec3(109., 61., lo.z - 0.52), Z, 3.1), (vec3(lo.x - 0.62, 61., 160.), X, 3.3)] {
        let f = Frame3::yaw(p + Y * 3.38, dir_yaw(d));
        b.buf(Mat::Marble, p).arch(f, w, 0.42, 0.3, 0., PI);
        b.buf(Mat::Gold, p).arch(Frame3 { at: f.at + Y * 0.03, ..f }, w + 0.86, 0.1, 0.24, 0., PI);
    }
    // Dome with its pinhole. The image of the sky falls on a marble table.
    let mid = vec3(112., 69.3, 163.5);
    let mut dome = Buf { tint: vec3(0.5, 0.78, 0.95), uv_scale: 4., ..Default::default() };
    let profile: Vec<_> = (0..=10).map(|k| { let a = k as f32 / 10. * PI * 0.5; (7.3 * a.cos(), 5.6 * a.sin()) }).collect();
    dome.lathe(Frame3::at(mid), &profile, 24, true);
    b.buf(Mat::Tiles, mid).append(&dome, Mat4::IDENTITY);
    b.buf(Mat::Gold, mid).lathe(Frame3::at(mid + Y * 5.5), &[(0.8, 0.), (0.5, 0.5), (0.16, 1.1), (0., 2.4)], 10, false);
    ring(b, mid, X, Z, 7.35, 0.2, Mat::Gold);
    for k in 0..8 {
        let a = k as f32 * PI * 0.25;
        let ribs: Vec<_> = profile.iter().map(|&(r, h)| mid + vec3(a.cos(), 0., a.sin()) * (r + 0.03) + Y * h).collect();
        b.buf(Mat::Gold, mid).tube(&ribs, 0.09, 0.05, 6);
    }
    let table = vec3(112., 61., 163.5);
    let mut disc = Buf::default();
    disc.lathe(Frame3::at(table), &[(0.9, 0.), (0.55, 0.16), (0.5, 0.72), (1.7, 0.84), (1.72, 0.97), (0., 0.95)], 24, false);
    b.mesh_hull(&disc, Surface::Stone);
    b.buf(Mat::Marble, table).append(&disc, Mat4::IDENTITY);
    ring(b, table + Y * 0.98, X, Z, 1.5, 0.03, Mat::Gold);
    ring(b, table + Y * 0.98, X, Z, 0.8, 0.02, Mat::Gold);
    b.level.shafts.push((vec3(112., 68.3, 163.5), vec3(112., 62., 163.5), 0.4));
    b.level.lamps.push(PointLight { pos: table + Y * 1.9, color: vec3(0.5, 0.72, 1.1), radius: 4.2 });
    for (x, z) in [(106.3, 158.2), (117.7, 158.2), (106.3, 168.8), (117.7, 168.8)] {
        b.column(vec3(x, 61., z), 7.4, 0.5);
    }
    // Shelves, rolled charts and a fallen armillary: somebody worked here.
    for (x, z) in [(109.4, 169.9), (116.8, 169.9)] {
        b.solid(Mat::Wood, vec3(x - 1.1, 61., z - 0.35), vec3(x + 1.1, 63.1, z + 0.5));
        for k in 0..7 {
            let q = vec3(x - 0.85 + k as f32 * 0.28, 63.16, z - 0.1 + 0.2 * terrain::hash(k, 2, x as i32));
            b.buf(Mat::Marble, q).tube(&[q - Z * 0.24, q + Z * 0.24], 0.07, 0.07, 7);
        }
    }
    let globe = vec3(117.4, 61.9, 165.2);
    for (u, v) in [(X, Y), (Z, Y), ((X + Z).normalize(), Y)] {
        ring(b, globe, u, v, 0.86, 0.035, Mat::Gold);
    }
    let mut ball = Buf::default();
    ball.tint = vec3(0.34, 0.5, 0.8);
    ball.lathe(Frame3::at(globe), &(0..=8).map(|k| { let a = (k as f32 / 8. - 0.5) * PI; (0.66 * a.cos(), 0.66 * a.sin()) }).collect::<Vec<_>>(), 16, true);
    b.mesh_hull(&ball, Surface::Metal);
    b.buf(Mat::Tiles, globe).append(&ball, Mat4::IDENTITY);
    for (k, (flag, at, n)) in pictures().into_iter().enumerate() {
        // Engraved so finely that only light along the wall brings it out.
        b.show_at(Mat::Marble, Frame3::yaw(at + n * 0.01, dir_yaw(n)), vec3(1.25, 1.25, 0.05), vec3(0.52, 0.6, 0.8));
        b.show_at(Mat::Gold, Frame3::yaw(at - Y * 1.32 + n * 0.03, dir_yaw(n)), vec3(1.25, 0.05, 0.05), Vec3::ONE);
        b.level.marks.push(Mark { pos: at + n * 0.08, radius: 0.9, how: How::Lamp, needs: None, sets: flag, facing: n, hint: (k == 0).then_some("hint.orrery_dark") });
    }
    let mut leaf = Model::new();
    buf(&mut leaf, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), vec3(0.16, 1.76, 1.62), 0.03);
    for y in [-1.3, 0., 1.3] {
        buf(&mut leaf, Mat::Gold).bevel_box(Frame3::at(Y * y), vec3(0.19, 0.08, 1.6), 0.02);
    }
    heights::moving(b, leaf, vec3(lo.x, 62.76, 160.), vec3(0.16, 1.76, 1.62), Quat::IDENTITY, Y * 3.55, ObscuraOpen);
    b.checkpoint_after(vec3(109., 61., 158.2), 0., Aabb::around(vec3(109., 61., 158.2), vec3(2.4, 1.6, 1.8)), None);
    b.leg(Move::Walk, vec3(109., 61., 155.4), vec3(109., 61., 160.4));
    ridge::stair(b, vec3(103.5, 61., 160.), vec3(99.4, 62.5, 160.), 4.2);
    banisters(b, vec3(103.5, 61., 160.), vec3(99.4, 62.5, 160.), 4.2);
}

fn rose(b: &mut Builder) {
    let p = ROSE;
    let mut floor = Buf::default();
    floor.lathe(Frame3::yaw(p, PI / 12.), &[(ROSE_RADIUS * 0.94, -5.), (ROSE_RADIUS, -0.7), (ROSE_RADIUS, 0.), (0., 0.)], 24, false);
    b.mesh_hull(&floor, Surface::Stone);
    b.buf(Mat::Paving, p).append(&floor, Mat4::IDENTITY);
    b.footprints.push(Footprint { center: vec2(p.x, p.z), half: Vec2::splat(2.), yaw: 0., y: p.y });
    garden::crag(b, p - Y * 1.2, ROSE_RADIUS * 0.96, 4.);
    for (r, w) in [(15.4, 0.06), (11.2, 0.05), (4.1, 0.06)] {
        ring(b, p + Y * 0.02, X, Z, r, w, Mat::Gold);
    }
    // Thirty-two winds on the floor.
    let mut star = Buf::default();
    for k in 0..32 {
        let a = k as f32 * TAU / 32.;
        let d = vec3(a.sin(), 0., a.cos());
        let long = if k % 8 == 0 { 10.8 } else if k % 4 == 0 { 8.8 } else if k % 2 == 0 { 6.8 } else { 5.2 };
        for s in [-1., 1.] {
            let shoulder = d * 3.9 + Y.cross(d) * s * if k % 4 == 0 { 0.52 } else { 0.3 };
            let q = [d * 2.6, shoulder, d * long, d * 4.].map(|v| p + v + Y * 0.022);
            star.tint = if s > 0. { vec3(0.95, 0.74, 0.42) } else { vec3(0.2, 0.44, 0.66) };
            let q = if s > 0. { q } else { [q[0], q[3], q[2], q[1]] };
            star.quad(q, Y, q.map(|v| [v.x * 0.4, v.z * 0.4]), [0.9, 1., 1., 0.92]);
        }
    }
    b.buf(Mat::Marble, p).append(&star, Mat4::IDENTITY);
    // Parapet with the eight named winds. Open towards the hall and the stair.
    for k in 0..24 {
        let a = (k as f32 + 0.5) * TAU / 24.;
        let d = vec3(a.sin(), 0., a.cos());
        let way_in = d.x > 0.95 || d.z < -0.95;
        if !way_in {
            b.solid_at(Mat::Stone, Frame3::yaw(p + d * (ROSE_RADIUS - 0.51) + Y * 0.42, a), vec3(2.08, 0.5, 0.3));
            b.show_at(Mat::Marble, Frame3::yaw(p + d * (ROSE_RADIUS - 0.51) + Y * 0.98, a), vec3(2.12, 0.08, 0.4), Vec3::ONE);
        }
    }
    for k in 0..8 {
        let a = (k as f32 + 0.5) * PI * 0.25;
        let d = vec3(a.sin(), 0., a.cos());
        let q = p + d * 11.6;
        b.solid_at(Mat::Stone, Frame3::yaw(q + Y * 0.3, a), vec3(0.85, 0.36, 0.85));
        b.column(q + Y * 0.6, 4.4, 0.52);
        b.show_at(Mat::Gold, Frame3::yaw(q + Y * 5.15, a), vec3(0.3, 0.2, 0.3), Vec3::ONE);
        b.banner(q - d * 0.56 + Y * 4.5, -d, 0.8, 2.5);
        let bed = p + d * 14.1;
        for s in [-1., 0., 1.] {
            let at = bed + Y.cross(d) * s * 1.5;
            match (k + (s + 1.) as usize) % 3 {
                0 => terrain::bush(b, at, 0.66, 0.1 * k as f32, 560 + k as u32 * 3),
                1 => terrain::fern(b, at, 0.7, 560 + k as u32 * 3 + s as u32),
                _ => terrain::irises(b, at, 0.8, 560 + k as u32 * 3),
            }
        }
    }
    vane(b);
    for (wave, list) in WAVES.into_iter().zip([
        &[(SpawnKind::Sentinel, 40.), (SpawnKind::Sentinel, 130.), (SpawnKind::Sentinel, 220.), (SpawnKind::Sentinel, 310.)][..],
        &[(SpawnKind::Sentinel, 20.), (SpawnKind::Sentinel, 200.), (SpawnKind::Archer, 110.), (SpawnKind::Archer, 290.), (SpawnKind::Sentinel, 330.)],
        &[(SpawnKind::Brute, 250.), (SpawnKind::Sentinel, 60.), (SpawnKind::Sentinel, 160.), (SpawnKind::Archer, 30.), (SpawnKind::Archer, 210.)],
    ]) {
        for &(kind, turn) in list {
            let d = yaw_dir(f32::to_radians(turn));
            b.spawn(kind, p + d * 8.6, dir_yaw(-d), wave);
        }
    }
    b.level.encounters.push(Encounter { zone: Aabb::new(p + vec3(-12., -1., -12.), p + vec3(12., 6., 12.)), waves: WAVES.to_vec(), seals: None, won: RoseWon });
    b.checkpoint_after(p + X * 8., -PI * 0.5, Aabb::around(p, vec3(14., 2., 14.)), Some(RoseWon));
    for s in [-1., 1.] {
        b.item(Pickup::Medkit, p + vec3(-9.5, 0.55, 9.5 * s));
    }
    // Straight down to the garden, once the wind lets go of the shutter.
    let (foot, head) = (vec3(86., 54., 122.4), vec3(86., 62.5, 144.4));
    ridge::stair(b, foot, head, 4.6);
    banisters(b, foot, head, 4.6);
    ridge::shutter(b, foot - Z * 1.2, Z, 4.6, GaleVane);
    b.trigger_after(Aabb::around(p, vec3(16., 4., 16.)), Action::Say("say.orrery_calm"), Some(GaleVane));
}

/// More of them for each wave, so that there is a crowd to fight with fists and feet. They come after everybody else in the level: saves
/// remember the fallen by their place in the list.
pub(super) fn reinforce(b: &mut Builder) {
    for (wave, turns) in WAVES.into_iter().zip([[85., 265.], [65., 245.], [110., 310.]]) {
        for turn in turns {
            let d = yaw_dir(f32::to_radians(turn));
            b.spawn(SpawnKind::Sentinel, ROSE + d * 9.6, dir_yaw(-d), wave);
        }
    }
}

/// The great vane. A clamp on a cord and a seized brake hold it: one is shot off, the other torn out with the hook.
fn vane(b: &mut Builder) {
    let p = ROSE;
    let mut drum = Buf::default();
    drum.lathe(Frame3::at(p), &[(1.9, 0.), (1.9, 0.5), (1.5, 0.62), (1.4, 1.15), (0., 1.15)], 16, false);
    b.mesh_hull(&drum, Surface::Stone);
    b.buf(Mat::Marble, p).append(&drum, Mat4::IDENTITY);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.;
        let d = vec3(a.sin(), 0., a.cos());
        entrance::beam(b, p + d * 1.15 + Y * 1.1, p + d * 0.34 + Y * 8., 0.14, 0.1);
    }
    b.buf(Mat::Gold, p).tube(&[p + Y * 1.1, p + Y * 9.1], 0.11, 0.09, 10);
    b.hull(p + vec3(-0.1, 1.1, -0.1), p + vec3(0.1, 9.1, 0.1), Surface::Metal);
    for h in [3.4, 5.9, 7.9] {
        ring(b, p + Y * h, X, Z, 1.02 - 0.09 * h, 0.05, Mat::Gold);
    }
    let mut arrow = Model::new();
    let g = buf(&mut arrow, Mat::Gold);
    g.tube(&[-Z * 3.1, Z * 3.3], 0.09, 0.07, 8);
    g.lathe(Frame3 { at: Z * 3.2, rot: Quat::from_rotation_arc(Y, Z) }, &[(0.34, 0.), (0.1, 0.5), (0., 0.95)], 4, false);
    g.cylinder(Frame3::at(-Y * 0.3), 0.24, 0.24, 0.6, 12);
    // A bird for its tail: the guest of the last court, seen for the first time.
    for s in [-1., 1.] {
        let c = buf(&mut arrow, Mat::Cloth);
        c.tint = vec3(0.16, 0.45, 0.62);
        let q = [vec3(0.04 * s, 0., -1.6), vec3(0.04 * s, 1.25, -3.4), vec3(0.04 * s, 0.2, -2.9), vec3(0.04 * s, -0.5, -3.3)];
        c.quad(if s > 0. { q } else { [q[0], q[3], q[2], q[1]] }, X * s, [[0.; 2]; 4], [1., 0.9, 0.95, 0.8]);
    }
    let hub = p + Y * 8.7;
    let mut core = Buf::default();
    core.cylinder(Frame3::at(-Y * 0.3), 0.24, 0.24, 0.6, 8);
    let (col, model) = (b.mesh_hull(&core, Surface::Stone), b.model(arrow));
    b.level.rotors.push(heights::Rotor { col, model, hub, axis: Y, drive: GaleVane, speed: 0.5 });
    // Clamp and its weight.
    let arm = p + Y * 7.4;
    b.buf(Mat::Wood, arm).tube(&[arm, arm + X * 2.3], 0.1, 0.08, 7);
    let knot = arm + X * 2.3 - Y * 0.5;
    b.buf(Mat::Cloth, knot).tube(&[arm + X * 2.3, knot], 0.03, 0.03, 5);
    let mut weight = Model::new();
    buf(&mut weight, Mat::Gold).lathe(Frame3::at(Vec3::ZERO), &[(0., -0.5), (0.36, -0.34), (0.42, 0.2), (0.14, 0.5), (0., 0.56)], 12, false);
    heights::moving(b, weight, knot - Y * 0.85, vec3(0.34, 0.45, 0.34), Quat::IDENTITY, -Y * 5.25, VaneCord);
    b.level.marks.push(Mark { pos: knot - Y * 0.1, radius: 0.34, how: How::Shot, needs: Some(RoseWon), sets: VaneCord, facing: Vec3::ZERO, hint: Some("hint.orrery_cord") });
    // Brake lever with the ring for the hook.
    let pivot = p + Y * 6.3;
    let mut lever = Model::new();
    buf(&mut lever, Mat::Wood).tube(&[X * 2.1, Vec3::ZERO], 0.11, 0.09, 7);
    buf(&mut lever, Mat::Gold).arch(Frame3::at(-Y * 0.3), 0.5, 0.07, 0.08, 0., TAU);
    heights::moving(b, lever, pivot - X * 2.3, vec3(0.2, 0.2, 0.2), Quat::IDENTITY, vec3(-0.35, -1.3, 0.), VaneHook);
    b.level.marks.push(Mark { pos: pivot - X * 2.3 - Y * 0.3, radius: 0.36, how: How::Hook, needs: Some(RoseWon), sets: VaneHook, facing: Vec3::ZERO, hint: Some("hint.orrery_brake") });
}

/// Walls along both sides of a stair, as high as her hips: a blow on the steps does not throw her off the mountain.
pub(super) fn banisters(b: &mut Builder, from: Vec3, to: Vec3, w: f32) {
    let along = (to - from).normalize();
    let side = Y.cross(along.with_y(0.).normalize());
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, along.cross(side), along));
    let half = (to - from).length() * 0.5;
    for s in [-1., 1.] {
        let at = (from + to) * 0.5 + side * s * (w * 0.5 + 0.2) + Y * 0.3;
        b.solid_at(Mat::Stone, Frame3 { at, rot }, vec3(0.22, 0.72, half));
        b.show_at(Mat::Marble, Frame3 { at: at + Y * 0.76, rot }, vec3(0.3, 0.07, half + 0.05), Vec3::ONE);
        for end in [from, to] {
            let post = end + side * s * (w * 0.5 + 0.2);
            let newel = Frame3::yaw(post + Y * 0.45, dir_yaw(along.with_y(0.)));
            b.show_at(Mat::Stone, newel, vec3(0.34, 0.95, 0.34), Vec3::ONE);
            b.hull_at(newel, vec3(0.27, 0.95, 0.27), Surface::Stone);
            b.show_at(Mat::Gold, Frame3::yaw(post + Y * 1.46, dir_yaw(along.with_y(0.))), vec3(0.2, 0.1, 0.2), Vec3::ONE);
        }
    }
}
