//! The well of the jaguar. A gallery winds down around it behind a wall with windows, so that she sees the ring and whoever sleeps in it from
//! every landing before she gets there. In the end the shaft fills up and carries her to the rim.
use super::{stone::*, *};
use crate::world::{level::{cloth::INDIGO, wares::Ware}, SpawnKind};

const C: Vec2 = vec2(land::WELL.x, land::WELL.z);
const LOW: f32 = land::WELL.y;
const R: f32 = land::WELL_RADIUS;
/// Everything around the shaft is laid out straight and then bent.
const WALL: Round = Round { at: C, r: R };
/// Length of one of the 36 parts of the wall, and the faces of the gallery behind it, seen from the face of the shaft.
const S: f32 = TAU * R / 36.;
const INNER: f32 = -0.8;
const OUTER: f32 = -4.1;
const DROPS: i32 = 9;
/// Height that the water reaches, just below the collar.
pub(super) const FULL: f32 = 63.8;
/// Half the width of the door to the ring and of its gate.
const GATE: (f32, f32) = (1.25, 2.9);

#[derive(Default)]
pub(super) struct Shaft {
    gate: Piece,
    water: Piece,
    strand: usize,
    pub(super) pool: Option<usize>,
}

/// Floor of a landing, 0 at the top.
fn landing(k: i32) -> f32 {
    F3 + (LOW - F3) * k as f32 / DROPS as f32
}
/// Floor at a distance along the wall.
fn floor(x: f32) -> f32 {
    let t = (x / S + 0.5).clamp(0., 18.99);
    let (k, u) = (t as i32, t.fract());
    if k % 2 == 0 { landing(k / 2) } else { landing(k / 2) + (landing(k / 2 + 1) - landing(k / 2)) * u }
}
/// A place in the gallery: how far along, and how far from the face of the shaft.
fn at(x: f32, z: f32) -> Vec3 {
    WALL.p(vec3(x, floor(x), z))
}
const LANE: f32 = -2.45;
pub(super) fn gate() -> Vec3 {
    vec3(C.x, LOW, C.y + R + 0.4)
}

pub(super) fn build(b: &mut Builder) -> Shaft {
    passage(b);
    gallery(b);
    shaft(b);
    ring(b);
    life(b);
    let gate = {
        let mut m = Model::new();
        let (w, h) = GATE;
        let g = buf(&mut m, Mat::Gold);
        g.tint = vec3(0.72, 0.6, 0.44);
        for k in 0..7 {
            let x = (k as f32 - 3.) * w / 3.2;
            g.bevel_box(Frame3::at(vec3(x, h * 0.5, 0.)), vec3(0.055, h * 0.5, 0.055), 0.015);
            g.lathe(Frame3::at(vec3(x, 0., 0.)), &[(0., -0.16), (0.08, 0.02), (0., 0.05)], 6, false);
        }
        for y in [0.4, 1.5, 2.6] {
            g.bevel_box(Frame3::at(vec3(0., y, 0.)), vec3(w, 0.08, 0.075), 0.02);
        }
        let shown = Some(b.model(m));
        let mut hull = Buf::default();
        hull.bevel_box(Frame3::at(Y * h * 0.5), vec3(w, h * 0.5, 0.1), 0.);
        Piece { model: shown, col: Some(b.mesh_hull(&hull, Surface::Stone)) }
    };
    // The sheet of water around its own middle, shallow along the wall.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Water);
    for (r0, r1, d0, d1) in [(0., 6., 5., 5.), (6., 12., 5., 4.), (12., R + 0.1, 4., 0.35)] {
        for k in 0..36 {
            let p = |k: i32, r: f32| yaw_dir(k as f32 / 36. * TAU) * r;
            g.quad([p(k, r0), p(k, r1), p(k + 1, r1), p(k + 1, r0)], Y, [[d0, 0.], [d1, 0.], [d1, 0.], [d0, 0.]], [1.; 4]);
        }
    }
    let water = Piece::shown(b, m);
    let pool = Some(b.level.pools.len());
    b.level.pools.push(Aabb::new(vec3(C.x - R - 0.2, LOW - 1., C.y - R - 0.2), vec3(C.x + R + 0.2, FULL, C.y + R + 0.2)));
    let strand = b.model(terrain::strand_model());
    Shaft { gate, water, strand, pool }
}

/// Short way from the highest gallery of the hall through the rock.
fn passage(b: &mut Builder) {
    let (z0, z1) = (SOUTH + 2.5, 144.55);
    b.solid(Mat::Paving, vec3(-1.5, F3 - 0.5, z0 - 1.), vec3(1.5, F3, z1));
    for s in [-1., 1.] {
        b.solid(Mat::Stone, vec3(s * 1.5, F3 - 0.5, z0), vec3(s * 2.7, F3 + 3.5, z1));
        course(b, vec3(s * 1.5, F3 + 2.5, z0), vec3(s * 1.5, F3 + 2.5, z1), X * -s, 0.3, 0.14, TERRACOTTA);
    }
    b.solid(Mat::Stone, vec3(-2.7, F3 + 3.1, z0), vec3(2.7, F3 + 4., z1));
    lantern(b, vec3(-1.05, F3, 140.), 0.4);
}

/// Parts of the gallery whose floor has fallen in, and how far down the rubble lies below the landing before it.
const FALLEN: [(i32, i32, f32); 2] = [(6, 6, 2.5), (12, 13, 3.9)];

fn gallery(b: &mut Builder) {
    let mut wall = sheet(Mat::Stone);
    let mut ground = sheet(Mat::Paving);
    let mut hull = Buf::default();
    let mut add = |into: &mut Buf, lo: Vec3, hi: Vec3, n: usize, shade: [f32; 2]| {
        bar(into, lo, hi, n, shade);
        bar(&mut hull, lo, hi, n, shade);
    };
    for i in 0..=18 {
        let (x0, x1) = ((i as f32 - 0.5) * S, (i as f32 + 0.5) * S);
        let (top, low) = (landing(i / 2), landing((i + 1) / 2));
        let fallen = FALLEN.iter().find(|(a, c, _)| (*a..=*c).contains(&i));
        if let Some((a, c, deep)) = fallen {
            let bed = landing(a / 2) - deep;
            add(&mut ground, vec3(x0, bed - 1., OUTER), vec3(x1, bed, INNER), 2, [0.5, 0.75]);
            // What is left of the floor at both ends.
            if i == *a {
                add(&mut ground, vec3(x0, bed, OUTER), vec3(x0 + 0.3, landing(a / 2), INNER), 1, [0.5, 1.]);
            }
            if i == *c {
                add(&mut ground, vec3(x1 - 0.3, bed, OUTER), vec3(x1, low, INNER), 1, [0.5, 1.]);
            }
        } else if i % 2 == 0 {
            add(&mut ground, vec3(x0, top - 1.2, OUTER), vec3(x1, top, INNER), 2, [0.6, 1.]);
        } else {
            for k in 0..9 {
                let t = |k: i32| x0 + S * k as f32 / 9.;
                let y = top + (low - top) * (k + 1) as f32 / 9.;
                add(&mut ground, vec3(t(k), low - 1.2, OUTER), vec3(t(k + 1), y, INNER), 1, [0.6, 1.]);
            }
        }
        // Outer wall, open towards the hall at the top.
        let bed = landing((i + 1) / 2 + i % 2).min(low) - 5.;
        if i > 0 {
            add(&mut wall, vec3(x0, bed, OUTER - 0.8), vec3(x1, top + 5.2, OUTER), 2, [0.55, 0.8]);
        } else {
            add(&mut wall, vec3(x0, top + 3.1, OUTER - 0.8), vec3(x1, top + 5.2, OUTER), 2, [0.55, 0.8]);
        }
        // Vault: it follows the floor in steps.
        add(&mut wall, vec3(x0, top + 3.3, OUTER), vec3(x1, top + 5.2, INNER), 2, [0.6, 0.7]);
    }
    let end = 18.5 * S;
    add(&mut wall, vec3(-0.5 * S - 0.6, F3 - 1.2, OUTER - 0.8), vec3(-0.5 * S, F3 + 4.6, INNER), 1, [0.6, 0.9]);
    add(&mut wall, vec3(end, LOW - 1.2, OUTER - 0.8), vec3(end + 0.6, LOW + 4.6, INNER), 1, [0.6, 0.9]);
    WALL.show(b, Mat::Stone, &wall);
    WALL.show(b, Mat::Paving, &ground);
    WALL.hull(b, &hull, Surface::Stone);

    // A bar across the second gap: what is left of the beams that carried the vault.
    let (x, y) = (12.55 * S, landing(6) + 2.6);
    b.pole(WALL.p(vec3(x, y, INNER)), WALL.p(vec3(x, y, OUTER)));
    for (a, c, deep) in FALLEN {
        let bed = landing(a / 2) - deep;
        let x = (a + c) as f32 * 0.5 * S;
        rubble(b, WALL.p(vec3(x, bed, LANE)), 1.1, a);
    }
    for k in [1, 3, 5, 7, 8] {
        lantern(b, at(k as f32 * 2. * S + 0.9, OUTER + 0.45), k as f32);
    }
    for (x, z, w) in [(2.2, -3.6, Ware::Jar(0)), (4.2, -3.6, Ware::Amphora(0)), (8.2, -3.6, Ware::Jar(1)), (10.3, -1.2, Ware::Urn(1)), (14.1, -3.6, Ware::Amphora(1)), (16.2, -3.6, Ware::Jar(2)), (17.7, -3.6, Ware::Jar(0)), (18.3, -3.55, Ware::Amphora(0))] {
        b.breakable(w, at(x * S, z), x, 1.);
    }
    b.item(Pickup::Medkit, at(18.2 * S, -3.3) + Y * 0.55);
    for (a, c) in [(1.6, 2.4), (3.6, 4.4), (9.6, 10.4), (15.6, 16.4)] {
        b.item(Pickup::Gem, at(a * S, LANE) + Y * 0.75);
        b.item(Pickup::Gem, at(c * S, LANE) + Y * 0.75);
    }
    b.item(Pickup::Gem, WALL.p(vec3(6. * S, landing(3) + 1.2, LANE)));
    b.item(Pickup::Gem, WALL.p(vec3(13. * S, landing(6) - 3.9 + 0.75, LANE)));
}

/// The face of the shaft from the ring up to the rim, with a window on each landing.
fn shaft(b: &mut Builder) {
    let mut wall = sheet(Mat::Stone);
    wall.ground_shade = 0.;
    let mut hull = Buf::default();
    let foot = LOW - 1.;
    let crest = 63.3;
    for i in 0..36 {
        let (x0, x1) = ((i as f32 - 0.5) * S, (i as f32 + 0.5) * S);
        let mut add = |y0: f32, y1: f32| {
            bar(&mut wall, vec3(x0, y0, INNER), vec3(x1, y1, 0.), 2, [0.5 + 0.5 * (y0 - LOW) / 32., 0.5 + 0.5 * (y1 - LOW) / 32.]);
            bar(&mut hull, vec3(x0, y0, INNER), vec3(x1, y1, 0.), 2, [1.; 2]);
        };
        let window = i <= 14 && i % 2 == 0;
        let (sill, high) = match i {
            18 => (LOW, 3.6),
            _ if window => (landing(i / 2), 3.2),
            _ => {
                add(foot, crest);
                continue;
            }
        };
        add(foot, sill);
        add(sill + high, crest);
        let (ow, low, spring) = if i == 18 { (GATE.0 * 2., 0., 2.1) } else { (1.9, 0.95, 1.9) };
        let f = Frame3::at(vec3(i as f32 * S, sill, INNER * 0.5));
        for g in [&mut wall, &mut hull] {
            g.arched_wall(f, S, high, -INNER, ow, low, spring);
        }
        // Two columns in the window. Nobody fits between them.
        if window {
            for s in [-0.33, 0.33] {
                let p = WALL.p(vec3(i as f32 * S + s, sill + low, INNER * 0.5));
                b.buf(Mat::Plaster, p).lathe(Frame3::at(p), &[(0.16, 0.), (0.16, 0.08), (0.1, 0.16), (0.085, 1.45), (0.14, 1.56), (0.14, 1.8), (0., 1.8)], 12, false);
                b.hull_at(Frame3 { at: p + Y * 0.9, rot: Quat::IDENTITY }, vec3(0.1, 0.9, 0.1), Surface::Stone);
            }
            course_round(b, i as f32 * S, 1.25, sill + 0.72, 0.22, 0.16);
        }
    }
    WALL.show(b, Mat::Stone, &wall);
    WALL.hull(b, &hull, Surface::Stone);
    // Bands of pale plaster that run around it, and the collar on the rim.
    for (y, high, deep, tint) in [(38.6, 0.5, 0.16, TERRACOTTA), (50.4, 0.7, 0.3, LIMEWASH), (51.1, 0.3, 0.16, TERRACOTTA), (58.4, 0.5, 0.22, LIMEWASH * 0.94)] {
        let c = vec3(C.x, y, C.y);
        let g = b.buf(Mat::Plaster, c);
        g.tint = tint;
        g.lathe(Frame3::at(c), &[(R + 0.02, high), (R - deep, high - 0.06), (R - deep, 0.08), (R + 0.02, 0.)], 72, false);
        g.tint = Vec3::ONE;
    }
    let c = vec3(C.x, 64., C.y);
    let collar = [(21.9, -0.8), (21.8, -0.06), (21.7, 0.), (R - 0.24, 0.), (R - 0.3, -0.06), (R - 0.3, -0.5), (R + 0.02, -0.75)];
    let mut g = sheet(Mat::Plaster);
    g.tint = LIMEWASH;
    g.lathe(Frame3::at(c), &collar, 72, false);
    b.buf(Mat::Plaster, c).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Stone);
    // Its stones: joints between them, a band of blue and every fourth one painted.
    let g = b.buf(Mat::Tiles, c);
    for k in 0..90 {
        let p = |k: i32, r: f32| c + Y * 0.028 + yaw_dir(k as f32 / 90. * TAU) * r;
        g.quad([p(k, 18.15), p(k, 18.75), p(k + 1, 18.75), p(k + 1, 18.15)], Y, [[k as f32, 0.], [k as f32, 0.6], [k as f32 + 1.2, 0.6], [k as f32 + 1.2, 0.]], [1.; 4]);
    }
    for k in 0..44 {
        let h = |s: i32| terrain::hash(k, s, 3301);
        let a = (k as f32 + 0.25 * (h(0) - 0.5)) / 44. * TAU;
        let half = TAU / 88. - 0.0035;
        let tint = match (h(1) * 7.) as i32 { 0 => TERRACOTTA * 1.1, 1 => vec3(0.66, 0.74, 0.58), _ => LIMEWASH * (0.72 + 0.26 * h(2)) };
        let g = b.buf(Mat::Paving, c);
        g.tint = tint;
        let (r0, r1, y) = (18.85, 21.62 - 0.1 * h(3), 0.03 + 0.014 * h(4));
        g.surface(3, 1, |u, v| {
            let d = yaw_dir(a + half * (1. - 2. * u));
            c + d * (r0 + (r1 - r0) * v) + Y * y
        });
        g.tint = Vec3::ONE;
    }
}
/// Pale stone that runs along the bent wall for `half` metres to both sides.
fn course_round(b: &mut Builder, x: f32, half: f32, y: f32, high: f32, deep: f32) {
    let mut g = sheet(Mat::Plaster);
    g.tint = LIMEWASH;
    bar(&mut g, vec3(x - half, y, -0.1), vec3(x + half, y + high, deep), 2, [0.8, 1.]);
    WALL.show(b, Mat::Plaster, &g);
}

fn ring(b: &mut Builder) {
    let all = Plan::disc(C, R);
    pave(b, &all, LOW, &Paving { sign: Motif::Jaguar, size: 2.2, ..Paving::new(Style::Radial, 0.25, Rim::Cut, 77) });
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(land::WELL), &[(R + 0.3, -1.), (R + 0.3, -0.005), (0., -0.005)], 48, false);
    b.mesh_hull(&hull, Surface::Stone);
    // A channel runs along the foot of the wall, and four more lead to it from the middle. All of them lie level with the floor.
    let c = land::WELL;
    for (mat, lift, rings) in [(Mat::Tiles, 0.028, vec![(16.3, 17.05), (5.2, 5.7)]), (Mat::Water, 0.056, vec![(16.4, 16.95), (5.28, 5.62)]), (Mat::Gold, 0.052, vec![(16.2, 16.3), (5.7, 5.78), (5.12, 5.2), (11.9, 12.02)])] {
        let g = b.buf(mat, c);
        for (r0, r1) in rings {
            for k in 0..72 {
                let p = |k: i32, r: f32| c + Y * lift + yaw_dir(k as f32 / 72. * TAU) * r;
                let uv = if mat == Mat::Water { [[0.16, 0.]; 4] } else { [[k as f32 * 0.4, 0.], [k as f32 * 0.4, 0.3], [k as f32 * 0.4 + 0.4, 0.3], [k as f32 * 0.4 + 0.4, 0.]] };
                g.quad([p(k, r0), p(k, r1), p(k + 1, r1), p(k + 1, r0)], Y, uv, [1.; 4]);
            }
        }
        if mat == Mat::Gold { continue }
        let w = if mat == Mat::Water { 0.17 } else { 0.25 };
        for k in 0..4 {
            let d = yaw_dir(k as f32 * PI * 0.5);
            let s = Y.cross(d) * w;
            let uv = if mat == Mat::Water { [[0.16, 0.]; 4] } else { [[0., 0.], [4., 0.], [4., 0.2], [0., 0.2]] };
            g.quad([c + d * 5.7 - s + Y * lift, c + d * 16.3 - s + Y * lift, c + d * 16.3 + s + Y * lift, c + d * 5.7 + s + Y * lift], Y, uv, [1.; 4]);
        }
    }
    // The altar with the seal, below the face of the jaguar.
    jaguar_head(b, vec3(C.x, LOW + 4.6, C.y - R - 0.05), 0., 2.);
    super::super::super::heights::device(b, vec3(0., LOW, 151.6), -Z, "prompt.collect", Some(JaguarFallen), CitySeal);
    b.level.boss = (land::WELL, R - 0.7);
    b.level.pillars = (0..4).map(|k| land::WELL + yaw_dir((k as f32 + 0.5) / 4. * TAU) * 9.6).collect();
    b.spawn(SpawnKind::Jaguar, vec3(0., LOW, 159.), 0., ZONES[4]);
    let zone = Aabb::new(vec3(-12., LOW - 1., 153.), vec3(12., LOW + 5., 178.4));
    b.level.encounters.push(Encounter { zone, waves: vec![ZONES[4]], seals: Some(JaguarSealed), won: JaguarFallen });
}

pub(super) fn pose(w: &Shaft, s: &Archive, _time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    put(w.gate, vec3(C.x, LOW + 3.3 * (1. - ease(s.gate)), C.y + R + 0.4), Quat::IDENTITY);
    if s.flood > 0.005 {
        put(w.water, vec3(C.x, s.level(), C.y), Quat::IDENTITY);
    }
}
/// The three streams come out of the wall above the ring, and much more of them once the seal is taken.
const SPRINGS: [f32; 3] = [-5.5, 7.5, 24.5];
const SPRING: f32 = 41.2;
pub(super) fn falls(w: &Shaft, s: &Archive, time: f32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    if s.water <= 0. {
        return;
    }
    let more = (s.flood * 8.).min(1.);
    let surface = if s.flood > 0.005 { s.level() } else { LOW };
    for i in SPRINGS {
        let out = WALL.inward(i * S);
        let top = WALL.p(vec3(i * S, SPRING, 1.15));
        if top.y > surface + 0.6 {
            super::court::pour(w.strand, top, out, 0.5 + 1.3 * more, (top.y - surface) * s.water.max(0.2), 0.5 + 1.6 * more, time, 7, emit);
        }
    }
}
/// What grows and hangs in the shaft. Nothing of it stands where she fights.
fn life(b: &mut Builder) {
    for (k, i) in SPRINGS.into_iter().enumerate() {
        jaguar_head(b, WALL.p(vec3(i * S, SPRING + 0.4, -0.05)), dir_yaw(WALL.inward(i * S)), 0.85);
        let _ = k;
    }
    // Roots that have found their way down from the rim, and lianas between them.
    for (k, i) in [3.4f32, 10.6, 15.3, 21.5, 27.2, 33.].into_iter().enumerate() {
        let h = |s: i32| terrain::hash(k as i32, s, 313) - 0.5;
        let end = if k % 2 == 0 { 44. } else { 51. };
        let n = 7;
        for (off, thick, more) in [(0., 0.3, 0.), (0.7, 0.16, 4.), (-0.6, 0.12, 7.)] {
            let path: Vec<Vec3> = [WALL.p(vec3((i + off * 0.5) * S, 63.75, -5.6)), WALL.p(vec3((i + off * 0.45) * S, 64.05, -4.3)), WALL.p(vec3((i + off * 0.2) * S, 64.1, -0.6))].into_iter()
                .chain((0..=n).map(|j| {
                    let t = j as f32 / n as f32;
                    WALL.p(vec3((i + off * (0.15 + 0.5 * t) + h(j) * 0.35) * S, 63.9 + (end + more - 63.9) * t, 0.36 - 0.22 * t))
                }))
                .collect();
            roots(b, &path, thick, 70 + k as i32 * 3 + (off * 3.) as i32);
        }
        let (a, c) = (WALL.p(vec3((i + 1.) * S, 63.5, 0.3)), WALL.p(vec3((i + 1.9) * S, 63.5, 0.3)));
        lianas(b, a, c, 6. + 7. * (h(9) + 0.5), 80 + k as i32);
    }
    for k in 0..30 {
        let h = |s: i32| terrain::hash(k, s, 517);
        // Not in front of the door.
        let i = k as f32 * 1.2 + h(1) * 0.6;
        if (i - 18.).abs() < 1.6 { continue }
        let p = WALL.p(vec3(i * S, LOW, 0.32 + 0.1 * h(2)));
        if h(3) < 0.55 { terrain::fern(b, p, 0.45 + 0.35 * h(4), 900 + k as u32) } else { terrain::broad_herb(b, p, 0.4 + 0.3 * h(4), 930 + k as u32) }
    }
    for (k, (i, y)) in [(1., 50.9), (6., 50.9), (12., 50.9), (19., 50.9), (29., 50.9), (23., 58.8), (9., 58.8), (33., 58.8)].into_iter().enumerate() {
        let (a, c) = (WALL.p(vec3(i * S, y, 0.16)), WALL.p(vec3((i + 1.2) * S, y, 0.16)));
        ledge_garden(b, a, c, WALL.inward((i + 0.6) * S), 1.4, k % 2 == 0, 500 + k as i32);
    }
    // The story of the well on the walls of its landings.
    for (k, sign) in [(1, Motif::Leaf), (2, Motif::Spiral), (4, Motif::Hand), (5, Motif::Jaguar), (7, Motif::Spiral), (8, Motif::Jaguar)] {
        let x = k as f32 * 2. * S;
        mural(b, WALL.p(vec3(x, landing(k) + 1.75, OUTER + 0.07)), dir_yaw(WALL.inward(x)), vec2(1.25, 1.1), sign, [TERRACOTTA, LIMEWASH, INDIGO], 0.7);
        b.litter(at(x, LANE), 1.1, 2, 3, 600 + k);
    }
    let lamp = |pos, radius, color| PointLight { pos, color, radius };
    b.level.lamps.extend([lamp(vec3(0., LOW + 6., 152.), 12., vec3(0.5, 0.8, 0.7)), lamp(vec3(0., LOW + 5., 180.), 9., vec3(0.9, 0.62, 0.36))]);
    for k in 1..=8 {
        b.level.lamps.push(lamp(at(k as f32 * 2. * S, LANE) + Y * 2.3, 6., vec3(0.8, 0.56, 0.32)));
    }
}
pub(super) fn air(_s: &Archive, _frame: &mut Frame, _f: &Keys) {}

/// Her way through the gallery, for the survey of the route.
pub(super) fn way(b: &mut Builder) {
    use Move::*;
    let p = |x: f32| at(x * S, LANE);
    b.go(Walk, p(0.));
    for i in 1..=5 {
        b.go(Walk, p(i as f32));
    }
    b.go(Walk, p(5.4));
    b.go(Jump, p(6.7));
    for i in 7..=11 {
        b.go(Walk, p(i as f32));
    }
    b.go(Walk, p(11.4));
    b.go(Pole, p(13.5));
    for i in 14..=18 {
        b.go(Walk, p(i as f32));
    }
    // The gate is down once she has the seal, so the next stretch begins behind it.
    b.start_route(vec3(0., LOW, 181.5));
    b.go(Walk, vec3(0., LOW, 153.));
    b.go(Ride, vec3(0., 64., 185.));
}
