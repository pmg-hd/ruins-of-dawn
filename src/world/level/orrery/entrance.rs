//! The way in. She comes through the pilgrims' tunnel in the rim of the mountain: dark, with one painted sun that answers to her lamp, and
//! then the whole observatory at once over a meadow. The broken aqueduct leads across to the sundial.
use super::*;
use crate::world::{marks::{How, Mark}, terrain::Island};

pub(super) const START: Vec3 = vec3(-52., 12., -149.);
/// Where the tunnel opens.
const MOUTH: f32 = -124.;
const DOOR: f32 = -137.;
/// Walking line of the aqueduct.
const DUCT: f32 = 15.3;

/// The sun over the inner door.
pub(super) fn sun() -> Vec3 {
    vec3(-52., 15.35, DOOR - 0.35)
}

pub(super) fn build(b: &mut Builder) {
    tunnel(b);
    portal(b);
    garden(b);
    aqueduct(b);
}

fn tunnel(b: &mut Builder) {
    let (w, back) = (2.9, -157.);
    b.area = Area::Highlands;
    b.solid(Mat::PavingDeep, vec3(-52. - w, 10.6, back), vec3(-52. + w, 12., MOUTH + 5.2));
    for s in [-1., 1.] {
        b.solid(Mat::StoneDeep, vec3(-52. + s * w, 10.6, back), vec3(-52. + s * (w + 1.3), 17.6, MOUTH));
        // A worn kerb and a channel that still carries a thread of water.
        b.solid(Mat::Rock, vec3(-52. + s * (w - 0.5), 12., back), vec3(-52. + s * w, 12.24, MOUTH - 0.4));
    }
    b.solid(Mat::StoneDeep, vec3(-52. - w - 1.3, 16.8, back), vec3(-52. + w + 1.3, 18.2, MOUTH));
    b.solid(Mat::Rock, vec3(-52. - w, 11., back - 1.), vec3(-52. + w, 17., back));
    for k in 0..7 {
        let z = back + 2.4 + k as f32 * 4.6;
        let at = Frame3::at(vec3(-52., 14.1, z));
        let mut rib = Buf::default();
        rib.arch(at, 2. * w - 1.16, 0.62, 0.75, 0., PI);
        b.mesh_hull(&rib, Surface::Stone);
        b.buf(Mat::Stone, at.at).append(&rib, Mat4::IDENTITY);
        for s in [-1., 1.] {
            b.solid(Mat::Stone, vec3(-52. + s * (w - 0.58), 12., z - 0.37), vec3(-52. + s * w, 14.1, z + 0.37));
        }
    }
    // The roof fell in behind her: daylight, roots and the rope she came down on.
    let fall = vec3(-52., 12., back + 2.);
    for (k, (x, z, r)) in [(-1.7, -0.6, 1.5), (1.5, -0.9, 1.7), (0.1, -1.6, 2.1), (-2.2, 1.6, 0.8), (2.3, 1.9, 0.7)].into_iter().enumerate() {
        terrain::rock(b, fall + vec3(x, 0.3 * r, z), vec3(r, r * 0.95, r * 0.9), 60 + k as i32);
    }
    b.level.shafts.push((vec3(-52.8, 16.8, back + 2.6), vec3(-51.2, 12., back + 4.4), 1.1));
    b.level.lamps.push(PointLight { pos: vec3(-52., 15.4, back + 3.4), color: vec3(0.9, 0.95, 1.1), radius: 8. });
    terrain::fern(b, fall + vec3(-1.9, 0.1, 2.9), 0.8, 3);
    terrain::fern(b, fall + vec3(2., 0.1, 3.2), 0.62, 4);
    terrain::curtain(b, vec3(-54., 16.8, back + 3.1), vec3(-50., 16.8, back + 3.1), Z, 2.6, false, 11);

    // Inner door: two cheeks, a lintel with the sun, and a slab that rises into it.
    for s in [-1., 1.] {
        b.solid(Mat::Stone, vec3(-52. + s * 1.45, 12., DOOR - 0.3), vec3(-52. + s * w, 16.8, DOOR + 0.5));
    }
    b.solid(Mat::Stone, vec3(-53.45, 14.55, DOOR - 0.3), vec3(-50.55, 16.8, DOOR + 0.5));
    let mut slab = Model::new();
    buf(&mut slab, Mat::PavingDeep).bevel_box(Frame3::at(Vec3::ZERO), vec3(1.42, 1.28, 0.14), 0.03);
    for (r, w) in [(0.95, 0.05), (0.62, 0.035), (0.2, 0.05)] {
        buf(&mut slab, Mat::Gold).arch(Frame3::at(-Z * 0.15), 2. * r, w, 0.05, 0., TAU);
    }
    heights::moving(b, slab, vec3(-52., 13.28, DOOR + 0.1), vec3(1.42, 1.28, 0.14), Quat::IDENTITY, Y * 2.5, PilgrimGate);
    sunburst(b, sun(), -Z, 0.62);
    b.level.marks.push(Mark { pos: sun(), radius: 0.62, how: How::Lamp, needs: None, sets: PilgrimGate, facing: -Z, hint: Some("hint.orrery_lamp") });
    b.level.rules.joins.extend([(vec![DarkSun, DarkMoon, DarkStar], ObscuraOpen), (vec![VaneCord, VaneHook], GaleVane)]);
}

/// A round timber that nobody walks through.
pub(super) fn beam(b: &mut Builder, from: Vec3, to: Vec3, r0: f32, r1: f32) {
    let mut wood = Buf::default();
    wood.tube(&[from, to], r0, r1, 8);
    b.mesh_hull(&wood, Surface::Wood);
    b.buf(Mat::Wood, to).append(&wood, Mat4::IDENTITY);
}

/// A sun cut into the wall and filled with gold leaf.
pub(super) fn sunburst(b: &mut Builder, at: Vec3, n: Vec3, r: f32) {
    let side = Y.cross(n);
    let g = b.buf(Mat::Gold, at);
    let face = Frame3 { at: at + n * 0.02, rot: Quat::from_rotation_arc(Y, n) };
    g.lathe(face, &[(r * 0.5, 0.), (r * 0.46, 0.05), (0., 0.07)], 20, false);
    for k in 0..16 {
        let a = k as f32 * TAU / 16.;
        let d = side * a.cos() + Y * a.sin();
        let w = n.cross(d) * r * 0.07;
        let (root, tip) = (at + n * 0.045 + d * r * 0.58, at + n * 0.03 + d * r * if k % 2 == 0 { 1.15 } else { 0.9 });
        g.quad([tip, tip, root + w, root - w], n, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    }
}

/// Front of the tunnel, cut into the cliff.
fn portal(b: &mut Builder) {
    let foot = vec3(-52., 11.2, MOUTH);
    let mut wall = Buf { uv_scale: 4.2, ground_shade: 0.3, ..Default::default() };
    wall.arched_wall(Frame3::at(foot), 25., 15.5, 3.2, 5.1, 0., 3.2);
    b.mesh_hull(&wall, Surface::Stone);
    b.buf(Mat::Stone, foot).append(&wall, Mat4::IDENTITY);
    let front = MOUTH + 1.6;
    for (w, thick, deep, mat) in [(5.2, 0.55, 0.5, Mat::Marble), (6.5, 0.16, 0.34, Mat::Gold)] {
        let f = Frame3::at(vec3(-52., 14.4, front));
        b.buf(mat, f.at).arch(f, w, thick, deep, 0., PI);
    }
    for s in [-1., 1.] {
        for x in [4.4, 9.6] {
            b.column(vec3(-52. + s * x, 11.6, front + 0.9), 9.2, 0.62);
        }
        b.solid(Mat::Marble, vec3(-52. + s * 3.6, 20.8, front), vec3(-52. + s * 10.6, 21.6, front + 1.9));
        terrain::curtain(b, vec3(-52. + s * 3.8, 20.9, front + 1.95), vec3(-52. + s * 10.4, 20.9, front + 1.95), Z, 4.2, true, 21 + s as u32);
        // The cliff on both sides of the front.
        for (k, (x, y, z, r)) in [(15.5, 15., -4., 6.4), (20., 11., 2., 5.6), (13.8, 24., -5., 5.), (24., 13., 8., 5.)].into_iter().enumerate() {
            terrain::rock(b, vec3(-52. + s * x, y, MOUTH + z), vec3(r, r * 1.5, r * 0.92), 80 + k as i32 * 3 + s as i32);
        }
    }
    b.show(Mat::Frieze, vec3(-63.4, 21.7, front - 0.06), vec3(-40.6, 22.6, front + 0.14));
    sunburst(b, vec3(-52., 19.4, front + 0.02), Z, 1.25);
}

fn garden(b: &mut Builder) {
    let isle = Island {
        discs: vec![(vec3(-52., 12., -109.), 13.5), (vec3(-61., 12.2, -102.), 9.), (vec3(-44., 12., -100.), 9.5), (vec3(-52., 11.8, -90.), 8.), (vec3(-52., 11.5, -81.), 6.2)],
        flats: vec![(vec2(-52., -119.5), 3.6, 12. - SUNK), (vec2(-52., -99.), 3., 12.), (vec2(-60.5, -106.), 2.8, 12.)],
        paths: vec![(vec![vec2(-52., -120.), vec2(-51.4, -112.), vec2(-52.6, -104.), vec2(-52., -98.)], 1.25), (vec![vec2(-52.4, -106.), vec2(-58., -106.)], 0.9)],
        bumps: 0.22,
        depth: 9.,
        seed: 17.,
        thickets: vec![(vec2(-44., -101.), 2.6)],
        ..Default::default()
    };
    // A spring in a stone basin, with irises around it.
    let pool = vec3(-60.5, 12., -106.);
    let mut rim = Buf::default();
    rim.lathe(Frame3::at(pool), &[(2.5, -0.5), (2.5, 0.46), (2.06, 0.5), (2., 0.06), (0., 0.06)], 20, false);
    b.mesh_hull(&rim, Surface::Stone);
    b.buf(Mat::Marble, pool).append(&rim, Mat4::IDENTITY);
    b.footprints.push(Footprint { center: vec2(pool.x, pool.z), half: Vec2::splat(2.3), yaw: 0., y: 12.5 });
    let mut water = Buf::default();
    water.cylinder(Frame3::at(pool + Y * 0.3), 2.02, 2.02, 0.05, 20);
    water.verts.iter_mut().for_each(|v| v.uv = [0.35, 0.]);
    b.buf(Mat::Water, pool).append(&water, Mat4::IDENTITY);
    let spout = pool - X * 2.2;
    b.solid_at(Mat::Stone, Frame3::at(spout - X * 0.5 + Y * 0.9), vec3(0.55, 1.5, 1.1));
    sunburst(b, spout + X * 0.06 + Y * 1.75, X, 0.42);
    terrain::waterfall(b, spout + X * 0.1 + Y * 1.25, X, 0.5, 0.93, 0.5);
    for k in 0..9 {
        let a = k as f32 * 0.72 + 0.5;
        terrain::irises(b, pool + vec3(a.cos(), 0., a.sin()) * (2.95 + 0.4 * terrain::hash(k, 3, 3)), 0.95, 40 + k as u32);
    }
    // Two cypresses frame the first view of the dome, and blossom leans in over the path.
    for (k, (x, z, h)) in [(-58.4, -117.6, 9.5), (-45.6, -117.6, 8.8), (-66., -99., 7.6), (-38.6, -104., 8.2), (-56.6, -90.6, 6.4), (-46.9, -84.4, 5.8)].into_iter().enumerate() {
        let at = vec2(x, z);
        let foot = vec3(x, isle.height(at), z);
        terrain::cypress(b, foot, h, 1., 300 + k as u32);
        b.hull(foot - vec3(0.16, 0.5, 0.16), foot + vec3(0.16, h * 0.86, 0.16), Surface::Wood);
    }
    for (x, z, h, r, hue, seed) in [(-65.4, -107.5, 6.4, 3.7, 0.05, 331), (-40., -110.5, 5.8, 3.4, 0.3, 334), (-37.6, -96.8, 5.2, 3., 0.86, 337)] {
        let at = vec2(x, z);
        terrain::tree(b, vec3(x, isle.height(at), z), h, r, hue, seed);
    }
    for k in 0..22 {
        let a = k as f32 * 2.399;
        let q = vec2(-52., -106.) + Vec2::from_angle(a) * (7. + 7.5 * terrain::hash(k, 2, 71));
        if isle.sdf(q) > -0.9 || isle.path(q) > 0.05 || (q - vec2(-60.5, -106.)).length() < 4. || (q.x + 52.).abs() < 2.6 {
            continue;
        }
        let at = vec3(q.x, isle.height(q), q.y);
        match k % 3 {
            0 => terrain::fern(b, at, 0.75, 350 + k as u32),
            1 => terrain::broad_herb(b, at, 0.6, 350 + k as u32),
            _ => terrain::bush(b, at, 0.62, terrain::hash(k, 5, 5) * 0.6, 350 + k as u32),
        }
    }
    super::super::cliffs::finish_island(b, &isle, 7);
    for (x, z) in [(-57.2, -113.), (-46.8, -113.)] {
        b.column(vec3(x, 11.6, z), 3.2, 0.42);
        b.banner(vec3(x, 14.2, z + 0.44), Z, 0.66, 1.9);
    }
    b.leg(Move::Walk, vec3(-52., 12., -121.), vec3(-52., 12., -99.));
    b.item(Pickup::Medkit, vec3(-62.9, 12.75, -99.4));
}

/// Three broken spans over the gully. The first is a climb, then a jump, then two bars of the masons' scaffold over the drop.
fn aqueduct(b: &mut Builder) {
    let x = -52.;
    for (k, (z0, z1, top)) in [(-97., -90.6, DUCT), (-87.4, -82.4, DUCT), (-71.8, -66.9, 13.9)].into_iter().enumerate() {
        b.solid(Mat::Stone, vec3(x - 1.6, top - 1.1, z0), vec3(x + 1.6, top - KERB, z1));
        b.show(Mat::Paving, vec3(x - 1.35, top - 0.07, z0 + 0.2), vec3(x + 1.35, top, z1 - 0.2));
        b.hull(vec3(x - 1.6, top - 1., z0), vec3(x + 1.6, top, z1), Surface::Stone);
        for z in [z0 + 0.75, z1 - 0.75] {
            let foot = if k < 2 { 9.5 } else { -4. };
            b.solid(Mat::Stone, vec3(x - 1.45, foot, z - 0.75), vec3(x + 1.45, top - 1.1, z + 0.75));
            b.show(Mat::Marble, vec3(x - 1.62, top - 1.5, z - 0.9), vec3(x + 1.62, top - 1.16, z + 0.9));
        }
        let f = Frame3::yaw(vec3(x, top - 3.2, (z0 + z1) * 0.5), PI * 0.5);
        let mut arch = Buf::default();
        arch.arch(f, z1 - z0 - 3., 0.55, 2.7, 0., PI);
        b.mesh_hull(&arch, Surface::Stone);
        b.buf(Mat::Stone, f.at).append(&arch, Mat4::IDENTITY);
        // The channel has worn lips, low enough to step over.
        for s in [-1., 1.] {
            b.show(Mat::Marble, vec3(x + s * 1.36, top - 0.02, z0 + 0.1), vec3(x + s * 1.62, top + 0.11, z1 - 0.1));
        }
        terrain::curtain(b, vec3(x - 1.66, top - 0.1, z0 + 0.3), vec3(x - 1.66, top - 0.1, z1 - 0.3), -X, 2.1, k == 1, 400 + k as u32);
        terrain::curtain(b, vec3(x + 1.66, top - 0.1, z0 + 0.3), vec3(x + 1.66, top - 0.1, z1 - 0.3), X, 1.7, k == 0, 410 + k as u32);
    }
    b.ledge(vec3(x - 1.6, DUCT, -97.), vec3(x + 1.6, DUCT, -97.), -Z, true);
    // A fallen stone to step on.
    b.solid(Mat::Stone, vec3(x - 1.3, 11.6, -99.2), vec3(x + 1.3, 12.2, -98.4));
    b.solid(Mat::Marble, vec3(x - 1.1, 11.6, -98.5), vec3(x + 1.1, 12.4, -97.05));
    b.leg(Move::Grab, vec3(x, 12.4, -97.6), vec3(x, DUCT, -97.));
    b.leg(Move::Walk, vec3(x, DUCT, -96.), vec3(x, DUCT, -91.2));
    b.leg(Move::Jump, vec3(x, DUCT, -90.7), vec3(x, DUCT, -87.3));
    b.leg(Move::Walk, vec3(x, DUCT, -86.8), vec3(x, DUCT, -83.));
    for (k, z) in [-79.05, -75.1].into_iter().enumerate() {
        let q = vec3(x, DUCT + 2.6 + 0.14 * k as f32, z);
        b.pole(q - X * 2., q + X * 2.);
        for s in [-1., 1.] {
            let post = q + X * s * 2.3;
            beam(b, post.with_y(-3.), post + Y * 1.9, 0.19, 0.15);
            b.buf(Mat::Wood, post).tube(&[q + X * s * 2., post], 0.09, 0.09, 6);
        }
        b.buf(Mat::Wood, q).tube(&[q - X * 2.7 + Y * 1.6, q + X * 2.7 + Y * 1.6], 0.14, 0.14, 8);
    }
    for s in [-1., 1.] {
        let side = vec3(x + 2.3 * s, DUCT + 4.1, -79.05);
        b.buf(Mat::Wood, side).tube(&[side - Z * 1.2, side + Z * 5.1], 0.11, 0.11, 7);
        beam(b, side - Y * 9., side + Z * 3.95 - Y * 5., 0.1, 0.1);
    }
    ridge::stair(b, vec3(x, 13.9, -66.9), vec3(x, 12., -62.9), 3.2);
}
