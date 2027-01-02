//! Houses, towers, gates and colonnades. Walls are 0.6 m thick, rooms are real, and a storey is `STOREY` high.
use super::{bond::*, figures::*, floors::{footprints, pave_into}, ornament::*, stairs::stairway_into, stones::*, walls::*, *};

/// From a floor to the next one.
pub(in crate::world::level) const STOREY: f32 = 3.6;
/// Height of the floor of a house over the ground outside.
pub(in crate::world::level) const DOORSTEP: f32 = 0.15;
/// Height of the parapet over a flat roof.
pub(in crate::world::level) const PARAPET: f32 = 0.45;
const THICK: f32 = 0.6;
/// Width of a stair at a house.
const STAIR: f32 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Side {
    /// Along the yaw of the house.
    Front,
    Right,
    Back,
    Left,
}
impl Side {
    /// Turn of this side from the front.
    fn turn(self) -> f32 {
        match self {
            Side::Front => 0.0,
            Side::Right => FRAC_PI_2,
            Side::Back => PI,
            Side::Left => -FRAC_PI_2,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Roof {
    /// Terrace with a parapet.
    Flat,
    /// The same with a pierced crest of stone.
    Comb,
    /// The roof and part of the highest storey have come down.
    Collapsed,
    /// Hipped roof of palm leaves.
    Thatch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world::level) enum Climb {
    None,
    /// Along the back wall, through a hatch, from each floor to the next, up to the second. The house is at least 8 m wide.
    Inside,
    /// Along one side from the ground to the first floor or roof. It takes 2.4 m beside the house and starts 9 m before its back corner.
    Outside(Side),
}
#[derive(Clone, Debug)]
pub(in crate::world::level) struct House {
    /// Middle of it, on the ground outside.
    pub at: Vec3,
    pub yaw: f32,
    /// Outer width (local X) and depth (local Z).
    pub size: Vec2,
    pub floors: i32,
    pub ruin: f32,
    pub roof: Roof,
    /// Side and place along it from its middle, to the right of whoever looks out.
    pub doors: Vec<(Side, f32)>,
    /// The same, with the storey (0 is the ground).
    pub windows: Vec<(Side, f32, i32)>,
    /// Doors of the upper storeys, for a balcony or a bridge in front of them, placed like the windows.
    pub gates: Vec<(Side, f32, i32)>,
    pub stairs: Climb,
    pub paint: Paintwork,
    /// Bench, hearth and shrine inside.
    pub furnished: bool,
    pub seed: i32,
}
impl House {
    /// House with a door in front and windows all around. Change its fields before building it.
    pub(in crate::world::level) fn new(at: Vec3, yaw: f32, size: Vec2, floors: i32, seed: i32) -> Self {
        let mut windows = vec![];
        for k in 0..floors {
            for side in [Side::Front, Side::Right, Side::Left] {
                let long = if side == Side::Front { size.x } else { size.y };
                let n = (long / 3.0).floor() as i32;
                for i in 0..n {
                    let x = (i as f32 + 0.5) * (long - 0.6) / n as f32 - (long - 0.6) * 0.5;
                    let door = k == 0 && side == Side::Front && x.abs() < 2.0;
                    if !door && h(seed * 7 + k, i, side as i32) < 0.7 {
                        windows.push((side, x, k));
                    }
                }
            }
        }
        let paint = [Paintwork::RED, Paintwork::BLUE, Paintwork::GOLD][seed.rem_euclid(3) as usize];
        Self { at, yaw, size, floors, ruin: 0.35, roof: Roof::Flat, doors: vec![(Side::Front, 0.0)], windows, gates: vec![], stairs: Climb::None, paint, furnished: true, seed }
    }
    /// Height of a floor, or of the roof.
    pub(in crate::world::level) fn level(&self, storey: i32) -> f32 {
        self.at.y + if storey == 0 { DOORSTEP } else { STOREY * storey as f32 }
    }
}
/// What a house gives back to whoever builds with it.
#[derive(Clone, Debug, Default)]
pub(in crate::world::level) struct Built {
    /// Middle of each door at its threshold; they look outwards along the yaw.
    pub doors: Vec<(Vec3, f32)>,
    /// Middle of each floor, and of the roof.
    pub floors: Vec<Vec3>,
    /// Foot and head of each stair.
    pub stairs: Vec<[Vec3; 2]>,
}

/// Bands of the walls of a building: battered foot, smooth body, moulding, frieze and cornice for each storey.
fn bands(y: f32, floors: i32, parapet: bool, back: f32) -> Vec<Band> {
    let mut v = vec![];
    let band = |y: [f32; 2], o: [f32; 2], course: f32, long: f32, tint: Vec3| Band { y, front: o, back: [back; 2], course, long, tint, rough: 0.75 };
    for k in 0..floors {
        let f = y + STOREY * k as f32;
        let low = if k == 0 {
            v.push(band([f - FOOTING * 0.7, f + 0.85], [0.26, 0.06], 0.46, 1.1, vec3(0.96, 0.95, 0.92)));
            f + 0.85
        } else {
            f
        };
        v.push(band([low, f + 2.76], [0.0; 2], 0.46, 0.95, Vec3::ONE));
        v.push(band([f + 2.76, f + 2.9], [0.09; 2], 0.14, 1.3, LIMEWASH));
        v.push(band([f + 2.9, f + 3.26], [0.01; 2], 0.36, 1.1, vec3(0.98, 0.94, 0.86)));
        v.push(band([f + 3.26, f + 3.42], [0.1, 0.16], 0.16, 1.2, Vec3::ONE));
        v.push(band([f + 3.42, f + STOREY], [0.26; 2], 0.18, 1.35, vec3(1.0, 0.985, 0.94)));
    }
    if parapet {
        let f = y + STOREY * floors as f32;
        v.push(Band { back: [-0.02; 2], ..band([f, f + PARAPET - 0.1], [0.14, 0.12], 0.35, 1.0, Vec3::ONE) });
        v.push(Band { back: [0.06; 2], ..band([f + PARAPET - 0.1, f + PARAPET], [0.2; 2], 0.1, 1.3, vec3(1.0, 0.985, 0.94)) });
    }
    v
}

/// Building on any closed line: walls with all their openings, plaster inside and outside, and the frieze.
#[allow(clippy::too_many_arguments)]
fn shell(w: &mut Work, line: &Line, y: f32, floors: i32, parapet: bool, top: Option<&dyn Fn(f32) -> f32>, openings: &[(Opening, i32)], gaps: &[Hole], paint: Paintwork, ruin: f32, seed: i32) {
    let age = Age { soil: y, moss: 0.9 };
    let bands = bands(y, floors, parapet, THICK);
    let mut holes: Vec<Hole> = openings.iter().map(|(o, k)| Hole { frame: 0.1, ..hole(o, y + STOREY * *k as f32) }).collect();
    holes = fitted(&bands, holes);
    holes.extend(gaps);
    let crest = y + STOREY * floors as f32;
    let bond = Bond { line, bands: &bands, top, holes: &holes, blind: false, cover: [None, None], age, seed };
    let stands = bond.skyline();
    let limit = |u: f32| if top.is_some() { stands(u) - 0.05 } else { crest };
    let long = line.len();
    let laps = |f: &dyn Fn(f32) -> f32, u: f32| [u - long, u, u + long].into_iter().map(f).fold(f32::MAX, f32::min);
    let clear = |u: f32, v: f32| holes.iter().map(|h| laps(&|u| outside(h, u, v), u)).fold(f32::MAX, f32::min) - 0.03;
    // Plaster only lies on the smooth body of each storey.
    let storey = |v: f32| ((v - y) / STOREY).floor().clamp(0.0, (floors - 1) as f32);
    let front = |u: f32, v: f32| {
        let f = y + STOREY * storey(v);
        let low = if f > y + 0.1 { f + 0.02 } else { y + 0.87 };
        let (p, _) = line.eval(u);
        paint.mask(up(p, v), seed as f32).min((v - low) * 2.0).min((f + 2.75 - v) * 2.0).min((limit(u) - v) * 2.0).min(clear(u, v) * 2.0)
    };
    let indoor = Paintwork { left: (paint.left + 0.32).min(1.0), ..paint };
    let back = |u: f32, v: f32| {
        let (p, n) = line.eval(u);
        indoor.mask(up(p - n * THICK, v), seed as f32 + 31.0).min((limit(u) - v) * 2.0).min(clear(u, v) * 2.0).min((v - y - 0.1) * 2.0)
    };
    Bond { cover: [Some(&front), Some(&back)], ..bond }.build(w);
    let face = |u: f32, v: f32, l: f32| {
        let (p, n) = line.eval(u);
        up(p + n * l, v)
    };
    let inner = |u: f32, v: f32, l: f32| {
        up(line.shift(u, -THICK) - line.eval(u).1 * l, v)
    };
    let us = grid(0.0, long, 0.45, &line.knots(0.0, long));
    for k in 0..floors {
        let f = y + STOREY * k as f32;
        let d = [f + paint.dado, f + paint.dado + 0.1];
        plaster(w, &face, &us, &grid(if k == 0 { f + 0.87 } else { f }, f + 2.76, 0.4, &d), &front, 0.026, &|_, v| if k == 0 && v < f + paint.dado { paint.base } else { paint.hue(v - f) }, age);
        // Inside there is a painted band at the height of the eyes.
        let m = [d[0], d[1], f + 1.72, f + 1.84, f + 2.3, f + 2.42];
        let hue = |_: f32, v: f32| match v - f {
            v if v < paint.dado => paint.base,
            v if v < paint.dado + 0.1 => paint.line,
            v if v > 1.72 && v < 1.84 || v > 2.3 && v < 2.42 => paint.base,
            v if v > 1.84 && v < 2.3 => BONE,
            _ => paint.wall,
        };
        plaster(w, &inner, &us, &grid(f + 0.1, f + STOREY - 0.1, 0.45, &m), &back, 0.026, &hue, Age { moss: 0.35, ..age });
        let waves = (long / 0.55).round() as i32;
        for i in 0..waves {
            let c = vec2((i as f32 + 0.5) * long / waves as f32, f + 2.07);
            let p = wave(c, 0.16, long / waves as f32);
            for p in p.windows(2).filter(|p| p.iter().all(|p| back(p.x, p.y) > 0.08)) {
                // Not in the corners, where the face is folded.
                if inner(p[0].x, p[0].y, 0.0).distance(inner(p[1].x, p[1].y, 0.0)) < p[0].distance(p[1]) * 0.8 {
                    continue;
                }
                let d = (p[1] - p[0]).normalize_or(Vec2::X);
                let s = d.perp() * 0.025;
                let q = [p[0] - s, p[1] + d * 0.02 - s, p[1] + d * 0.02 + s, p[0] + s].map(|p| inner(p.x, p.y, 0.045));
                let n = inner(c.x, c.y, 1.0) - inner(c.x, c.y, 0.0);
                let g = w.tinted(MASON, paint.base);
                quad(g, q, n.normalize());
                g.tint = Vec3::ONE;
            }
        }
        // Water runs around the house under the cornice.
        let runs = (long / 0.62).round() as i32;
        for i in 0..runs {
            let c = vec2((i as f32 + 0.5) * long / runs as f32, f + 3.08);
            if h(i, k, seed + 5) < 0.06 + ruin * 0.25 || limit(c.x) < f + 3.3 || clear(c.x, c.y) < 0.35 {
                continue;
            }
            let tint = if h(i / 3, k, seed + 6) < 0.25 { paint.base } else { vec3(1.0, 0.9, 0.74) };
            crease(w.buf(MASON), &|u, v, l| face(u, v, l + 0.01), &wave(c, 0.15, long / runs as f32), 0.055, 0.035, &|p| age.on(p, tint));
        }
    }
    for ((o, k), hole) in openings.iter().zip(&holes) {
        let (p, n) = line.eval(o.along);
        let f = Frame3::yaw(up(p, y + STOREY * *k as f32), dir_yaw(up(n, 0.0)));
        surround(w, f, o, hole, [-THICK - 0.05, 0.08], vec3(1.0, 0.97, 0.9), age);
    }
}
/// Floor between two storeys: boards or stones on beams. `shape` reaches into the walls; `beam` is the direction of the beams.
fn deck(w: &mut Work, shape: &Plan, y: f32, style: Style, ruin: f32, yaw: f32, seed: i32) {
    let p = Paving { ruin, turn: yaw, size: if style == Style::Planks { 0.28 } else { 0.85 }, ..Paving::new(style, ruin, Rim::Cut, seed) };
    let mut part = Work::default();
    pave_into(&mut part, shape, y, &p, 0.14);
    // The ceiling.
    let o = shape.outline();
    for t in ears(&o) {
        let t = [o[t[0]], o[t[2]], o[t[1]]];
        let n = if (t[1] - t[0]).perp_dot(t[2] - t[0]) < 0.0 { [t[0], t[2], t[1]] } else { t };
        for (g, c) in [(buf(&mut part.show, Mat::Wood), vec3(0.95, 0.84, 0.68)), (&mut part.hull, Vec3::ONE)] {
            let i = n.map(|q| g.vert(up(q, y - 0.14), -Vec3::Y, [q.dot(vec2(yaw.cos(), -yaw.sin())) * 0.5, q.dot(vec2(yaw.sin(), yaw.cos())) * 0.25], c, 0.0));
            g.idx.extend(i);
        }
    }
    w.timber.append(&part.hull, Mat4::IDENTITY);
    for (mat, g) in part.show {
        w.buf(mat).append(&g, Mat4::IDENTITY);
    }
}
fn beams(w: &mut Work, at: Vec2, y: f32, half: Vec2, yaw: f32, hatch: Option<[Vec2; 2]>, seed: i32) {
    let n = (half.x * 2.0 / 1.15).round() as i32;
    for k in 0..n {
        let x = -half.x + (k as f32 + 0.5) * half.x * 2.0 / n as f32;
        // Beams over a stair end at the hatch.
        let low = hatch.filter(|h| x > h[0].x - 0.15 && x < h[1].x + 0.15).map_or(-half.y, |h| h[1].y);
        let c = (low + half.y) * 0.5;
        let f = Frame3::yaw(up(at + turned_by(vec2(x, c), yaw), y - 0.14 - 0.1), yaw + (h(k, seed, 3) - 0.5) * 0.04);
        cube(w, Mat::Wood, f, vec3(0.1, 0.11, (half.y - low) * 0.5 + 0.2), 0.03, vec3(1.0, 0.9, 0.74) * (0.8 + 0.3 * h(k, seed, 4)));
    }
}

/// Builds a house and returns its doors, floors and stairs.
pub(in crate::world::level) fn house(b: &mut Builder, d: &House) -> Built {
    let mut w = Work::default();
    let mut built = Built::default();
    let (at, half, y) = (flat(d.at), d.size * 0.5, d.at.y);
    let line = Line::rect(at, half, d.yaw, 0.28);
    let side = |s: Side, x: f32, out: f32| {
        let t = s.turn();
        let reach = if matches!(s, Side::Front | Side::Back) { half.y } else { half.x };
        at + turned_by(turned_by(vec2(x, reach + out), t), d.yaw)
    };
    let mut openings = vec![];
    for (s, x) in &d.doors {
        let o = Opening { head: 2.3 + DOORSTEP, width: 1.4, ..Opening::door(line.near(side(*s, *x, 0.0))) };
        openings.push((Opening { head: 2.31, ..o }, 0));
        let yaw = d.yaw + s.turn();
        // Threshold, with a step in front of it.
        let t = h(d.seed, *x as i32, 8);
        let (p0, p1) = (-THICK, 0.34);
        cube(&mut w, MASON, Frame3::yaw(up(side(*s, *x, (p0 + p1) * 0.5), y + DOORSTEP - 0.15), yaw), vec3(0.695, 0.15, (p1 - p0) * 0.5 - 0.01), 0.03, stone_tone(t, 0.6));
        built.doors.push((up(side(*s, *x, 0.0), y + DOORSTEP), yaw));
    }
    let outside_stair = match d.stairs {
        Climb::Outside(s) => Some(s),
        _ => None,
    };
    for (s, x, k) in &d.windows {
        // Under a stair there is no window.
        if outside_stair == Some(*s) && *k == 0 {
            continue;
        }
        let o = Opening { width: 0.85, sill: 1.15, head: 2.25, ..Opening::window(line.near(side(*s, *x, 0.0))) };
        openings.push((o, *k));
    }
    for (s, x, k) in &d.gates {
        openings.push((Opening { width: 1.3, head: 2.31, ..Opening::door(line.near(side(*s, *x, 0.0))) }, *k));
        cube(&mut w, MASON, Frame3::yaw(up(side(*s, *x, -THICK * 0.5 + 0.06), d.level(*k) - 0.085), d.yaw + s.turn()), vec3(0.64, 0.105, THICK * 0.5 + 0.06), 0.02, LIMEWASH);
    }
    let crest = d.level(d.floors);
    let collapsed = d.roof == Roof::Collapsed;
    let mut gaps = vec![];
    if let Some(s) = outside_stair {
        // Way through the parapet, or a door into the first floor.
        let u = line.near(side(s, if s == Side::Left { -1.0 } else { 1.0 } * -(half.y - 1.15), 0.0));
        if d.floors == 1 {
            gaps.push(Hole { u: [u - 0.75, u + 0.75], y: [y + STOREY + 0.001, y + STOREY + PARAPET + 0.1], frame: -1.0 });
        } else {
            openings.push((Opening { width: 1.3, head: 2.31, ..Opening::door(u) }, 1));
        }
    }
    let broken = |u: f32| {
        let (p, _) = line.eval(u);
        let q = up(p, d.seed as f32 * 2.7);
        // It broke along a slope, from one corner to the other.
        let a = (d.seed as f32 * 2.4).sin_cos();
        let lean = (p - at).dot(vec2(a.0, a.1)) / half.length();
        let n = lean * 0.75 + terrain::noise(q * vec3(0.5, 1.0, 0.5)) * 0.4;
        let held = openings.iter().filter(|(_, k)| *k == d.floors - 1).map(|(o, _)| ((o.along - u).abs().min(line.len() - (o.along - u).abs()), o)).filter(|(x, o)| *x < o.width * 0.5 + 0.5).map(|(_, o)| crest - STOREY + o.head + LINTEL + 0.05).fold(0.0, f32::max);
        (crest - 2.7 * terrain::smooth(-0.5, 0.7, n)).max(held)
    };
    let top: &dyn Fn(f32) -> f32 = &broken;
    let parapet = matches!(d.roof, Roof::Flat | Roof::Comb);
    shell(&mut w, &line, y, d.floors, parapet, collapsed.then_some(top), &openings, &gaps, d.paint, d.ruin, d.seed);

    let inner = half - THICK;
    let (floor, reach) = (Plan::rect(at, inner, d.yaw), inner + 0.06);
    pave_into(&mut w, &floor, y + DOORSTEP, &Paving { size: 0.8, ..Paving::new(if d.seed % 2 == 0 { Style::Flagstone } else { Style::Ashlar }, d.ruin * 0.8, Rim::Cut, d.seed) }, 0.5);
    built.floors.push(d.at.with_y(y + DOORSTEP));
    // Notch along the back wall where the stair comes up.
    let run = (inner.x * 2.0 - 1.9).min(5.9);
    let inside = d.stairs == Climb::Inside;
    for k in 1..=d.floors {
        let roof = k == d.floors;
        if roof && matches!(d.roof, Roof::Thatch) {
            continue;
        }
        let y = d.level(k);
        // The stairs go up in turns, one way and then the other.
        let s = if k % 2 == 1 { 1.0 } else { -1.0 };
        let reach = if roof { inner } else { reach };
        let (x1, x0) = (inner.x - 0.95, inner.x - 0.95 - run);
        let place = |x: f32, z: f32| at + turned_by(vec2(x * s, z), d.yaw);
        let long = if k == 1 { STOREY - DOORSTEP } else { STOREY };
        // The second one runs back beside the first.
        let lane = -inner.y + STAIR * if k == 1 { 0.5 } else { 1.56 } + 0.01;
        let hatch = [vec2(x1 - run * (2.25 / long).min(1.0), -reach.y), vec2(x1, lane + STAIR * 0.5 + 0.05)];
        let climb = inside && k <= 2 && !(roof && collapsed);
        let style = if roof { Style::Ashlar } else if d.seed % 3 == 0 { Style::Flagstone } else { Style::Planks };
        let shape = if climb {
            stairway_into(&mut w, up(place(x0, lane), d.level(k - 1)), up(place(x1, lane), y), STAIR, &Stairs { ruin: d.ruin * 0.5, cheeks: [Cheek::Open; 2], foot: if k == 1 { 0.3 } else { 0.05 }, seed: d.seed + k });
            built.stairs.push([up(place(x0, lane), d.level(k - 1)), up(place(x1, lane), y)]);
            let p = [vec2(-reach.x, -reach.y), vec2(hatch[0].x, -reach.y), vec2(hatch[0].x, hatch[1].y), hatch[1], vec2(hatch[1].x, -reach.y), vec2(reach.x, -reach.y), reach, vec2(-reach.x, reach.y)];
            Plan::Poly(p.map(|p| place(p.x, p.y)).to_vec())
        } else if roof && collapsed {
            // A corner of the roof still hangs on.
            let c = |x: f32, z: f32| at + turned_by(vec2(x * reach.x, z * reach.y), d.yaw);
            let a = (d.seed as f32 * 2.4).sin_cos();
            let (sx, sz) = (-turned_by(vec2(a.0, a.1), -d.yaw).x.signum(), -turned_by(vec2(a.0, a.1), -d.yaw).y.signum());
            Plan::Poly(vec![c(sx, sz), c(sx, sz * 0.1), c(sx * 0.62, sz * 0.22), c(sx * 0.45, sz * 0.55), c(sx * 0.12, sz * 0.66), c(0.0, sz)])
        } else {
            Plan::rect(at, reach, d.yaw)
        };
        deck(&mut w, &shape, y, style, d.ruin * if roof { 1.0 } else { 0.5 }, d.yaw, d.seed + k);
        if !(roof && collapsed) {
            let cut = climb.then(|| if s > 0.0 { hatch } else { [vec2(-hatch[1].x, hatch[0].y), vec2(-hatch[0].x, hatch[1].y)] });
            beams(&mut w, at, y, inner, d.yaw, cut, d.seed + k);
        }
        built.floors.push(d.at.with_y(y));
    }
    if let Some(s) = outside_stair {
        let m = if s == Side::Left { -1.0 } else { 1.0 };
        // From the front towards the back corner.
        let on = |z: f32, x: f32| side(s, m * -z, x);
        let wide = CHEEK + STAIR;
        let (end, mid) = (half.y - 2.05, CHEEK + STAIR * 0.5);
        let start = end - stair_run(STOREY) * 0.86;
        let (foot, head) = (up(on(start, mid), y), up(on(end, mid), y + STOREY + 0.026));
        let cheeks = if m > 0.0 { [Cheek::Plain, Cheek::Volute] } else { [Cheek::Volute, Cheek::Plain] };
        stairway_into(&mut w, foot, head, STAIR, &Stairs { ruin: d.ruin, cheeks, foot: FOOTING, seed: d.seed });
        let rest = Plan::rect(on((end + half.y) * 0.5, (wide + CHEEK) * 0.5), vec2((half.y - end) * 0.5, (wide + CHEEK) * 0.5), d.yaw + s.turn());
        // A little over the cornice that it covers.
        platform_into(&mut w, &rest, y, y + STOREY + 0.026, &Paving { size: 0.8, ..Paving::new(Style::Ashlar, d.ruin, Rim::Cut, d.seed) });
        // Sill over the wall, between the stair and the floor.
        cube(&mut w, MASON, Frame3::yaw(up(on(half.y - 1.15, -THICK * 0.5), y + STOREY - 0.079), d.yaw + s.turn()), vec3(0.64, 0.105, THICK * 0.5), 0.02, LIMEWASH);
        built.stairs.push([foot, head]);
        b.footprints.push(Footprint { center: on((start + half.y) * 0.5, wide * 0.5), half: vec2(wide * 0.5 + 0.4, (half.y - start) * 0.5), yaw: d.yaw, y });
    }
    match d.roof {
        Roof::Comb => comb(&mut w, up(at - turned_by(vec2(0.0, half.y * 0.25), d.yaw), crest), d.yaw, half.x * 1.5, 2.7, d.paint, d.seed),
        Roof::Thatch => thatch(&mut w, up(at, crest - 0.02), d.yaw, half, d.ruin, d.seed),
        Roof::Collapsed => {
            let a = (d.seed as f32 * 2.4).sin_cos();
            let out = vec2(a.0, a.1);
            rubble_into(&mut w, up(at + out * inner.min_element() * 0.45, d.level(d.floors - 1)), inner.min_element() * 0.42, d.seed);
            rubble_into(&mut w, up(at + out * (half.min_element() + 1.3), y), 1.3, d.seed + 1);
            for k in 0..3 {
                let c = at + out * inner.min_element() * 0.3 + Vec2::from_angle(k as f32 * 2.1) * 0.7;
                let f = Frame3 { at: up(c, d.level(d.floors - 1) + 1.2 + 0.25 * k as f32), rot: Quat::from_rotation_y(k as f32 * 1.9 + d.seed as f32) * Quat::from_rotation_x(0.55 - 0.12 * k as f32) };
                cube(&mut w, Mat::Wood, f, vec3(0.1, 0.11, inner.min_element() * 0.8), 0.03, vec3(0.62, 0.5, 0.42));
            }
        }
        Roof::Flat => {}
    }
    if d.furnished {
        furnish(&mut w, b, d, inner);
    }
    b.footprints.extend(footprints(&Plan::rect(at, half + 0.3, d.yaw), y));
    w.done(b);
    built
}
/// Bench, hearth, mats and a shrine in the room on the ground floor.
fn furnish(w: &mut Work, b: &mut Builder, d: &House, inner: Vec2) {
    let y = d.at.y + DOORSTEP;
    let at = |x: f32, z: f32, h: f32| up(flat(d.at) + turned_by(vec2(x, z), d.yaw), y + h);
    let age = Age { soil: y - 0.3, moss: 0.5 };
    let free = |s: Side, x: f32| d.doors.iter().all(|(t, p)| *t != s || (p - x).abs() > 1.5);
    // Bench along the left wall, on carved feet.
    if free(Side::Left, 0.0) {
        let long = inner.y * 0.62;
        cube(w, MASON, Frame3::yaw(at(-inner.x + 0.3, 0.0, 0.42), d.yaw), vec3(0.3, 0.06, long), 0.02, LIMEWASH);
        for k in 0..3 {
            cube(w, MASON, Frame3::yaw(at(-inner.x + 0.28, (k as f32 - 1.0) * long * 0.82, 0.17), d.yaw), vec3(0.22, 0.2, 0.13), 0.03, age.on(at(0.0, 0.0, 0.1), d.paint.base));
        }
        let g = w.tinted(Mat::Cloth, TERRACOTTA);
        g.bevel_box(Frame3::yaw(at(-inner.x + 0.3, long * 0.4, 0.492), d.yaw), vec3(0.27, 0.014, long * 0.42), 0.01);
        g.tint = Vec3::ONE;
    }
    // Shrine at the right wall: a corbelled niche over an altar.
    if free(Side::Right, 0.0) {
        let f = Frame3::yaw(at(inner.x, 0.0, 0.0), d.yaw - FRAC_PI_2);
        cube(w, MASON, Frame3 { at: f.p(vec3(0.0, 0.42, 0.3)), ..f }, vec3(0.75, 0.44, 0.32), 0.035, age.on(f.at, LIMEWASH));
        cube(w, MASON, Frame3 { at: f.p(vec3(0.0, 0.9, 0.32)), ..f }, vec3(0.85, 0.05, 0.38), 0.02, LIMEWASH);
        let niche = Opening { along: 0.0, width: 0.95, sill: 0.975, head: 1.95, shape: Head::Corbel };
        surround(w, f, &niche, &hole(&niche, f.at.y), [-0.05, 0.24], Vec3::ONE, age);
        let map = |u: f32, v: f32, l: f32| f.p(vec3(u, v, 0.09 + l));
        sheet(w.buf(MASON), &map, [-0.5, 0.5, 0.96, 1.96], [1, 1], 0.0, &|_| d.paint.base * 0.9);
        relief(w, &map, [Motif::Hand, Motif::Spiral, Motif::Jaguar][d.seed.rem_euclid(3) as usize], vec2(0.0, 1.38), 0.32, 0.05, &|_| OCHRE);
        for s in [-1.0, 1.0f32] {
            let p = f.p(vec3(s * 0.62, 0.95, 0.42));
            w.buf(Mat::Gold).lathe(Frame3::at(p), &[(0.07, 0.0), (0.1, 0.04), (0.06, 0.05), (0.0, 0.05)], 14, true);
            w.buf(Mat::Plaster).cylinder(Frame3::at(p + Vec3::Y * 0.04), 0.035, 0.03, 0.16, 10);
            w.buf(Mat::Ember).lathe(Frame3::at(p + Vec3::Y * 0.2), &[(0.0, 0.0), (0.016, 0.02), (0.0, 0.07)], 8, true);
        }
        b.level.lamps.push(PointLight { pos: f.p(vec3(0.0, 1.25, 0.7)), color: vec3(0.8, 0.46, 0.22), radius: 5.0 });
    }
    // Hearth with a ring of stones, away from the stair along the back.
    let c = at(inner.x * 0.1, inner.y * 0.12, 0.0);
    for k in 0..10 {
        let a = k as f32 * TAU / 10.0;
        let f = Frame3::yaw(c + yaw_dir(a) * 0.48 + Vec3::Y * 0.06, a);
        cube(w, MASON, f, vec3(0.14, 0.1, 0.1), 0.035, vec3(0.72, 0.66, 0.6) * (0.8 + 0.3 * h(k, d.seed, 5)));
    }
    w.tinted(MASON, vec3(0.3, 0.27, 0.27)).lathe(Frame3::at(c), &[(0.42, 0.02), (0.2, 0.05), (0.0, 0.05)], 20, true);
    w.buf(MASON).tint = Vec3::ONE;
    for k in 0..5 {
        let d = yaw_dir(k as f32 * 1.26) * 0.26;
        let g = w.tinted(Mat::Wood, vec3(0.36, 0.27, 0.24));
        g.tube(&[c + d + Vec3::Y * 0.06, c - d * 0.2 + Vec3::Y * 0.2], 0.045, 0.03, 7);
        g.tint = Vec3::ONE;
    }
    b.level.fires.push(Fire { pos: c + Vec3::Y * 0.14, size: 0.55, color: vec3(1.0, 0.62, 0.28), light: 0.8 });
}

/// Crest of stone over a roof: a wall pierced by rows of small openings, with jaguars between them. Its foot is at `at`.
fn comb(w: &mut Work, at: Vec3, yaw: f32, long: f32, high: f32, paint: Paintwork, seed: i32) {
    let right = turned_by(Vec2::X, yaw);
    let c = flat(at);
    // Its front looks along the yaw.
    let line = Line::new(&[c + right * long * 0.5, c - right * long * 0.5], 0.0, false);
    let n = (long / 1.5).round() as i32;
    let mut holes = vec![];
    for (r, (y, tall)) in [(0.38, 1.0), (1.5, high - 1.9)].into_iter().enumerate() {
        for i in 0..n - 3 * r as i32 {
            let u = long * 0.5 + (i as f32 - (n - 1 - 3 * r as i32) as f32 * 0.5) * long / n as f32;
            holes.push(Hole { u: [u - 0.3 + 0.06 * r as f32, u + 0.3 - 0.06 * r as f32], y: [at.y + y, at.y + y + tall], frame: -1.0 });
        }
    }
    let t = 0.3;
    let band = |y: [f32; 2], o: f32, course: f32, tint: Vec3| Band { y: [at.y + y[0], at.y + y[1]], front: [o; 2], back: [o; 2], course, long: 0.85, tint, rough: 0.8 };
    let bands = [band([-0.1, 0.38], t + 0.08, 0.48, Vec3::ONE), band([0.38, 1.38], t, 0.34, paint.wall), band([1.38, 1.5], t + 0.07, 0.12, LIMEWASH), band([1.5, high - 0.4], t - 0.03, 0.34, paint.wall), band([high - 0.4, high - 0.18], t + 0.04, 0.22, LIMEWASH), band([high - 0.18, high], t + 0.1, 0.18, Vec3::ONE)];
    // Stepped at both ends.
    let steps = |u: f32| {
        let e = u.min(long - u);
        at.y + if e < 1.35 { 1.5 } else { high }
    };
    let age = Age { soil: at.y - 1.5, moss: 0.6 };
    Bond { line: &line, bands: &bands, top: Some(&steps), holes: &holes, blind: false, cover: [None, None], age, seed }.build(w);
    for s in [1.0, -1.0f32] {
        let map = |u: f32, v: f32, l: f32| {
            let (p, n) = line.eval(u);
            up(p + n * s * (t + l), at.y + v)
        };
        for i in 0..n - 1 {
            let u = long * 0.5 + (i as f32 - (n - 2) as f32 * 0.5) * long / n as f32;
            relief(w, &map, if i % 2 == 0 { Motif::Spiral } else { Motif::Leaf }, vec2(u, 0.88), 0.24, 0.05, &|p| age.on(p, paint.base));
        }
    }
}
/// Hipped roof of palm leaves in layers on a frame of poles. `at` is the middle of it at the height of the eaves, `half` half of what it
/// covers.
fn thatch(w: &mut Work, at: Vec3, yaw: f32, half: Vec2, ruin: f32, seed: i32) {
    let over = 0.55;
    let (x, z) = (half.x + over, half.y + over);
    let long = (x - z).max(0.0).max(x * 0.18);
    let rise = z.min(x) * 0.78;
    let f = Frame3::yaw(at, yaw);
    // The eaves as a closed line, and the ridge above it.
    let line = Line::rect(Vec2::ZERO, vec2(x, z), 0.0, 1.3);
    let all = line.len();
    let on = |u: f32, t: f32, l: f32| {
        let (p, n) = line.eval(u);
        let ridge = vec2(p.x.clamp(-long, long), 0.0);
        let bow = (t * PI).sin() * 0.05;
        let q = p.lerp(ridge, t) + n * l * 0.6;
        f.p(vec3(q.x, -0.38 + rise * (t - bow) + l * 0.8, q.y))
    };
    let n = (all / 0.3).round() as i32;
    let layers = 6;
    for r in 0..layers {
        let (t0, t1) = (r as f32 / layers as f32 - 0.045, ((r + 1) as f32 / layers as f32 + 0.03).min(1.0));
        let g = w.buf(MASON);
        for k in 0..n {
            let roll = |s: i32| h(k + seed * 17, r, s);
            if roll(1) < ruin * 0.07 {
                continue;
            }
            let (u0, u1) = (all * k as f32 / n as f32, all * (k + 1) as f32 / n as f32);
            let hang = 0.03 + 0.05 * roll(2);
            let low = [t0 - hang, t0 - hang * 0.5 - 0.05 * roll(3)];
            let tone = vec3(0.98, 0.8, 0.45).lerp(vec3(0.7, 0.62, 0.42), roll(4)) * (0.85 + 0.2 * roll(5));
            let mid = (u0 + u1) * 0.5;
            let p = [(u0, low[0], 0.1), (mid, low[1], 0.17), (u1, low[0], 0.1), (u1, t1, 0.0), (mid, t1, 0.05), (u0, t1, 0.0)];
            let n = {
                let (a, c) = (on(u1, t0, 0.0) - on(u0, t0, 0.0), on(mid, t1, 0.0) - on(mid, t0, 0.0));
                let n = a.cross(c).normalize_or(Vec3::Y);
                if n.y < 0.0 { -n } else { n }
            };
            let i = p.map(|(u, t, l)| g.vert(on(u, t, l), n, [u * 1.7, t * 2.2], tone * if t > t0 { 0.66 } else { 1.0 }, 0.0));
            for t in [[0, 1, 4], [0, 4, 5], [1, 2, 3], [1, 3, 4]] {
                let (a, c, d) = (i[t[0]], i[t[1]], i[t[2]]);
                let m = (Vec3::from(g.verts[c as usize].pos) - Vec3::from(g.verts[a as usize].pos)).cross(Vec3::from(g.verts[d as usize].pos) - Vec3::from(g.verts[a as usize].pos));
                g.idx.extend(if m.dot(n) < 0.0 { [a, d, c] } else { [a, c, d] });
            }
        }
    }
    let knots = line.knots(0.0, all);
    strip(&mut w.timber, &|u, t, l| on(u, t, l), &knots, [-0.06, 1.0], 0.1, &|_| Vec3::ONE);
    // Underside of leaves, and the poles that carry them.
    let under = |u: f32, t: f32, l: f32| on(u, t, -l);
    strip(w.buf(MASON), &under, &knots, [-0.05, 1.0], 0.03, &|_| vec3(0.62, 0.5, 0.33));
    strip(&mut w.timber, &under, &knots, [-0.06, 1.0], 0.03, &|_| Vec3::ONE);
    strip(&mut w.timber, &|u, v, l| on(u, -0.06, -0.03 + 0.13 * v) + Vec3::Y * 0.0 * l, &knots, [0.0, 1.0], 0.0, &|_| Vec3::ONE);
    let m = (all / 1.1).round() as i32;
    for k in 0..m {
        let u = all * k as f32 / m as f32;
        let g = w.tinted(MASON, vec3(0.62, 0.48, 0.34));
        g.tube(&[on(u, -0.02, -0.1), on(u, 0.97, -0.1)], 0.055, 0.045, 7);
        g.tint = Vec3::ONE;
    }
    let g = w.tinted(MASON, vec3(0.66, 0.5, 0.34));
    let top = rise - 0.28;
    g.tube(&[f.p(vec3(-long - 0.35, top, 0.0)), f.p(vec3(long + 0.35, top, 0.0))], 0.2, 0.2, 14);
    for k in 0..((long * 2.0) / 0.7) as i32 + 2 {
        let x = -long + k as f32 * 0.7;
        if x < long + 0.1 {
            ring(g, f.p(vec3(x, top, 0.0)), f.rot * Vec3::X, 0.21, 0.035);
        }
    }
    g.tint = Vec3::ONE;
}

/// Round tower. Its floors can be reached by a stair that winds up inside. `r` is its outer radius, from 3.2 m.
pub(in crate::world::level) fn round_tower(b: &mut Builder, at: Vec3, r: f32, floors: i32, door: f32, roof: Roof, ruin: f32, paint: Paintwork, seed: i32) -> Built {
    let mut w = Work::default();
    let mut built = Built::default();
    let (c, y) = (flat(at), at.y);
    let line = Line::ring(c, r);
    let crest = y + STOREY * floors as f32;
    let bearing = |a: f32| line.near(c + vec2(a.sin(), a.cos()) * r);
    let mut openings = vec![(Opening { head: 2.31, width: 1.3, ..Opening::door(bearing(door)) }, 0)];
    for k in 0..floors {
        for i in 0..4 {
            let a = door + i as f32 * FRAC_PI_2 + 0.5 * k as f32 + if k == 0 { 0.0 } else { 0.4 };
            if k > 0 || i > 0 {
                openings.push((Opening { width: 0.7, sill: 1.2, head: 2.25, ..Opening::window(bearing(a)) }, k));
            }
        }
    }
    let broken = |u: f32| {
        let (p, _) = line.eval(u);
        let n = (p - c).dot(Vec2::from_angle(seed as f32)) / r * 0.7 + terrain::noise(up(p, seed as f32) * 0.6) * 0.4;
        let held = openings.iter().filter(|(_, k)| *k == floors - 1).filter(|(o, _)| ((o.along - u).abs()).min(line.len() - (o.along - u).abs()) < o.width * 0.5 + 0.5).map(|(o, _)| crest - STOREY + o.head + LINTEL + 0.05).fold(0.0, f32::max);
        (crest - 2.8 * terrain::smooth(-0.4, 0.7, n)).max(held)
    };
    let top: &dyn Fn(f32) -> f32 = &broken;
    let collapsed = roof == Roof::Collapsed;
    shell(&mut w, &line, y, floors, matches!(roof, Roof::Flat | Roof::Comb), collapsed.then_some(top), &openings, &[], paint, ruin, seed);
    let t = c + vec2(door.sin(), door.cos()) * (r - 0.13);
    cube(&mut w, MASON, Frame3::yaw(up(t, y), door), vec3(0.645, 0.15, 0.47), 0.03, LIMEWASH);
    built.doors.push((up(c + vec2(door.sin(), door.cos()) * r, y + DOORSTEP), door));
    let inner = r - THICK;
    pave_into(&mut w, &Plan::disc(c, inner), y + DOORSTEP, &Paving { size: 0.75, ..Paving::new(Style::Radial, ruin * 0.6, Rim::Cut, seed) }, 0.5);
    built.floors.push(at.with_y(y + DOORSTEP));
    let wide = 1.1;
    let hole = inner - wide - 0.01;
    let edge = |top: bool| inner + if top { 0.0 } else { 0.06 };
    let mut a0 = door + 0.55;
    for k in 1..=floors {
        let top = k == floors;
        if top && matches!(roof, Roof::Thatch | Roof::Collapsed) {
            continue;
        }
        let y1 = y + STOREY * k as f32;
        let y0 = if k == 1 { y + DOORSTEP } else { y1 - STOREY };
        // It winds up along the wall, and starts beside the door.
        let mid = inner - wide * 0.5;
        let turn = ((y1 - y0) / 0.17 * 0.3 / mid).min(4.9);
        let d = Stairs { ruin: ruin * 0.5, cheeks: [Cheek::Open; 2], foot: if k == 1 { 0.3 } else { 0.05 }, seed: seed + k };
        let part = super::stairs::winding_into(c, [inner - wide, inner - 0.02], [y0, y1], [a0, a0 + turn], &d);
        w.hull.append(&part.hull, Mat4::IDENTITY);
        for (mat, g) in part.show {
            w.buf(mat).append(&g, Mat4::IDENTITY);
        }
        built.stairs.push([up(c + vec2(a0.sin(), a0.cos()) * mid, y0), up(c + vec2((a0 + turn).sin(), (a0 + turn).cos()) * mid, y1)]);
        // The floor is open over the upper part of the stair.
        let from = a0 + turn * (1.0 - 2.3 / (y1 - y0));
        let style = if top { Style::Flagstone } else { Style::Planks };
        let open = Plan::Sector { at: c, r0: hole, r1: edge(top), a0: a0 + turn, a1: from + TAU };
        let mut p = open.outline();
        // One area: the middle and what is left of the ring.
        let arc: Vec<Vec2> = (0..=10).map(|k| from + (a0 + turn - from) * k as f32 / 10.0).map(|a| c + vec2(a.sin(), a.cos()) * hole).collect();
        let outer: Vec<Vec2> = (0..=40).map(|k| a0 + turn + (from + TAU - a0 - turn) * k as f32 / 40.0).map(|a| c + vec2(a.sin(), a.cos()) * edge(top)).collect();
        p.clear();
        p.extend(outer);
        p.extend(arc);
        deck(&mut w, &Plan::Poly(p), y1, style, ruin * 0.5, door, seed + k);
        // A border of stones along the edge of the stair.
        let edge = Line::arc(c, hole, from, a0 + turn);
        let lip = |u: f32, v: f32, l: f32| up(edge.shift(u, -v), y1 + 0.024 + l);
        let m = (edge.len() / 0.7).round().max(2.0) as i32;
        for i in 0..m {
            let (u0, u1) = (edge.len() * i as f32 / m as f32, edge.len() * (i + 1) as f32 / m as f32);
            cushion(w.buf(MASON), &lip, [u0, u1, 0.0, 0.3], edge.cols(u0, u1).max(2), Cut::WALL, &|_| stone_tone(h(i, k, seed), 0.7));
        }
        built.floors.push(at.with_y(y1));
        // The next one starts where this one ends.
        a0 += turn + 0.4;
    }
    if roof == Roof::Thatch {
        thatch(&mut w, up(c, crest - 0.02), door, Vec2::splat(r - 0.1), ruin, seed);
    }
    b.footprints.extend(footprints(&Plan::disc(c, r + 0.3), y));
    w.done(b);
    // A light in each room, opposite the door.
    for k in 0..floors as usize {
        if let Some(f) = built.floors.get(k) {
            lantern(b, *f - yaw_dir(door) * hole * 0.5, door);
        }
    }
    built
}

/// Covered walk from `a` to `c`: pillars along the right of the way at the edge of its floor, and a flat roof on beams that reaches
/// `deep` metres to the left, to a wall or to a second row of pillars. Its floor is `y`, its roof `high` metres above it.
pub(in crate::world::level) fn colonnade(b: &mut Builder, a: Vec3, c: Vec3, deep: f32, high: f32, both: bool, round: bool, seed: i32) {
    let mut w = Work::default();
    let on = (flat(c) - flat(a)).normalize_or(Vec2::Y);
    let left = -on.perp();
    let long = flat(a).distance(flat(c));
    let n = (long / 3.3).round().max(1.0) as i32;
    let yaw = dir_yaw(up(on, 0.0));
    let under = high - 0.72;
    for row in 0..if both { 2 } else { 1 } {
        let side = left * (0.55 + (deep - 1.1) * row as f32);
        for k in 0..=n {
            let p = flat(a) + on * (0.6 + (long - 1.2) * k as f32 / n as f32) + side;
            if round {
                round_pillar_into(&mut w, up(p, a.y), 0.34, under, false, seed + k);
            } else {
                square_pillar_into(&mut w, up(p, a.y), 0.66, under, yaw, seed + k);
            }
        }
        // Stone beam over the pillars.
        for k in 0..n {
            let p = |k: i32| 0.6 + (long - 1.2) * k as f32 / n as f32 + if k == 0 { -0.45 } else if k == n { 0.45 } else { 0.0 };
            let (s0, s1) = (p(k), p(k + 1));
            let m = flat(a) + on * (s0 + s1) * 0.5 + side;
            cube(&mut w, MASON, Frame3::yaw(up(m, a.y + under + 0.18), yaw), vec3(0.3, 0.179, (s1 - s0) * 0.5 - 0.006), 0.03, stone_tone(h(k, seed, 3), 0.7));
        }
    }
    let half = vec2(deep * 0.5, long * 0.5);
    let mid = (flat(a) + flat(c)) * 0.5 + left * deep * 0.5;
    let m = (long / 1.0).round() as i32;
    for k in 0..m {
        let p = mid + on * ((k as f32 + 0.5) * long / m as f32 - half.y);
        cube(&mut w, Mat::Wood, Frame3::yaw(up(p, a.y + under + 0.45), yaw), vec3(half.x - 0.03, 0.092, 0.09), 0.025, vec3(1.0, 0.9, 0.74) * (0.8 + 0.25 * h(k, seed, 4)));
    }
    let y = a.y + high;
    let line = Line::rect(mid, half, yaw, 0.1);
    let band = |y: [f32; 2], o: [f32; 2], tint: Vec3| Band { y, front: o, back: [0.5; 2], course: 0.2, long: 1.3, tint, rough: 0.7 };
    Bond { line: &line, bands: &[band([y - 0.18, y], [0.12, 0.16], LIMEWASH)], top: None, holes: &[], blind: true, cover: [None, None], age: Age { soil: a.y, moss: 0.6 }, seed }.build(&mut w);
    let shape = Plan::rect(mid, half, yaw);
    sheet(w.buf(MASON), &|u, v, l| up(mid + turned_by(vec2(u, v), yaw), y - 0.17 - l), [-half.x - 0.1, half.x + 0.1, -half.y - 0.1, half.y + 0.1], [2, (long / 2.0) as usize + 1], 0.0, &|_| vec3(0.78, 0.7, 0.58));
    sheet(&mut w.hull, &|u, v, l| up(mid + turned_by(vec2(u, v), yaw), y - 0.17 - l), [-half.x - 0.12, half.x + 0.12, -half.y - 0.12, half.y + 0.12], [1, 1], 0.0, &|_| Vec3::ONE);
    pave_into(&mut w, &shape.shrunk(0.5), y, &Paving { size: 0.95, turn: yaw, ..Paving::new(Style::Ashlar, 0.3, Rim::Cut, seed) }, 0.17);
    w.done(b);
}

/// What a gate has to fill.
#[derive(Clone, Copy, Debug)]
pub(in crate::world::level) struct Portal {
    /// Middle of the threshold, half way through the passage.
    pub at: Vec3,
    pub yaw: f32,
    pub width: f32,
    pub head: f32,
    /// Length of the passage.
    pub deep: f32,
}
/// Gate house of the city: a stepped block with a corbelled passage through it, a jaguar mask over the portal, painted friezes, and a roof
/// comb. It is 13 m wide, 5 m deep and about 11 m high; the passage is 3.4 m wide and 5 m high.
pub(in crate::world::level) fn gate_house(b: &mut Builder, at: Vec3, yaw: f32, seed: i32) -> Portal {
    let mut w = Work::default();
    let (c, y) = (flat(at), at.y);
    let age = Age { soil: y, moss: 1.0 };
    let half = vec2(6.5, 2.5);
    let line = Line::rect(c, half, yaw, 0.7);
    let (width, head) = (3.4, 5.0);
    let portal = |s: f32| Opening { along: line.near(c + turned_by(vec2(0.0, half.y * s), yaw)), width, sill: 0.0, head, shape: Head::Corbel };
    let holes = [1.0, -1.0].map(|s| {
        let o = portal(s);
        Hole { frame: 0.32, ..hole(&o, y) }
    });
    let band = |y0: f32, y1: f32, o: [f32; 2], course: f32, long: f32, tint: Vec3| Band { y: [y + y0, y + y1], front: o, back: [0.9; 2], course, long, tint, rough: 0.8 };
    let white = Vec3::ONE;
    let bands = [
        band(-FOOTING, 1.5, [0.62, 0.3], 0.5, 1.3, vec3(0.96, 0.95, 0.92)),
        band(1.5, 1.72, [0.4, 0.4], 0.22, 1.5, white),
        band(1.72, 4.9, [0.14, 0.06], 0.52, 1.2, white),
        band(4.9, 5.15, [0.24; 2], 0.25, 1.4, LIMEWASH),
        band(5.15, 6.35, [0.05; 2], 0.6, 1.2, TERRACOTTA.lerp(LIMEWASH, 0.15)),
        band(6.35, 6.6, [0.24, 0.3], 0.25, 1.4, white),
        band(6.6, 6.9, [0.44; 2], 0.3, 1.6, vec3(1.0, 0.985, 0.94)),
    ];
    let holes = fitted(&bands, holes.to_vec());
    Bond { line: &line, bands: &bands, top: None, holes: &holes, blind: true, cover: [None, None], age, seed }.build(&mut w);
    let face = |u: f32, v: f32, l: f32| {
        let (p, n) = line.eval(u);
        up(p + n * (0.05 + l), y + v)
    };
    let top = y + 6.9;
    for s in [1.0, -1.0f32] {
        let o = portal(s);
        let f = Frame3::yaw(up(line.eval(o.along).0, y), yaw + if s > 0.0 { 0.0 } else { PI });
        surround(&mut w, f, &o, &holes[(s < 0.0) as usize], [-0.9, 0.3], vec3(1.0, 0.97, 0.9), age);
        // Mask over the portal, between two panels.
        let m = f.p(vec3(0.0, 6.35, 0.35));
        jaguar(&mut w, Frame3::yaw(m, dir_yaw(f.rot * Vec3::Z)), 0.92, Age { soil: y + 3.0, moss: 0.8 });
        for x in [-1.0, 1.0f32] {
            panel_into(&mut w, Frame3 { at: f.p(vec3(x * 4.5, 3.3, 0.1)), ..f }, vec2(0.95, 1.15), if x > 0.0 { Motif::Hand } else { Motif::Spiral }, TURQUOISE, age);
            // Banner rods of bronze.
            let g = w.buf(Mat::Gold);
            let p = |y: f32, z: f32| f.p(vec3(x * 2.75, y, z));
            g.tube(&[p(1.9, 0.5), p(6.2, 0.62)], 0.05, 0.05, 10);
            w.hull.tube(&[p(1.9, 0.5), p(6.2, 0.62)], 0.05, 0.05, 6);
            let g = w.buf(Mat::Gold);
            for y in [2.2, 5.9] {
                g.tube(&[p(y, 0.0), p(y, 0.56)], 0.04, 0.04, 8);
            }
        }
    }
    let long = line.len();
    let n = (long / 1.5).round() as i32;
    for i in 0..n {
        let u = (i as f32 + 0.5) * long / n as f32;
        let p = line.eval(u).0;
        if (turned_by(p - c, -yaw).x).abs() < 1.75 || h(i, seed, 4) < 0.07 {
            continue;
        }
        crease(w.buf(MASON), &face, &wave(vec2(u, 5.75), 0.42, long / n as f32), 0.13, 0.07, &|p| age.on(p, BONE));
    }
    // Inside of the passage: walls, a corbelled vault and a worn floor.
    let (a, deep) = (width * 0.5, half.y - 0.9);
    let tube = [vec2(a, -0.3), vec2(a, 2.9), vec2(a * 0.86, 3.5), vec2(a * 0.62, 4.1), vec2(a * 0.38, 4.6), vec2(a * 0.16, 5.0)];
    let f = Frame3::yaw(up(c, y), yaw);
    for s in [-1.0, 1.0f32] {
        for (k, q) in tube.windows(2).enumerate() {
            let (p0, p1) = (q[0], q[1]);
            let d = (p1 - p0).normalize();
            let map = |u: f32, v: f32, l: f32| f.p(vec3(s * (p0.x + d.x * v - d.y * l), p0.y + d.y * v + d.x * l, u));
            let tall = p0.distance(p1);
            let rows = (tall / 0.55).round().max(1.0) as i32;
            strip(&mut w.hull, &map, &[-deep - 0.05, deep + 0.05], [0.0, tall], 0.0, &|_| Vec3::ONE);
            strip(w.buf(MASON), &map, &[-deep - 0.05, deep + 0.05], [-0.05, tall + 0.05], -UNDER, &|p| age.on(p, BED));
            for r in 0..rows {
                let (v0, v1) = (tall * r as f32 / rows as f32, tall * (r + 1) as f32 / rows as f32);
                for i in 0..3 {
                    let e = |i: i32| -deep + 2.0 * deep * (i as f32 + if i == 0 || i == 3 { 0.0 } else { (h(i, r, k as i32 + seed) - 0.5) * 0.5 }) / 3.0;
                    let tone = stone_tone(h(i, r, k as i32 * 3 + seed), 0.8) * 0.94;
                    cushion(w.buf(MASON), &map, [e(i), e(i + 1), v0, v1], 1, Cut { lift: (h(i, r, 5) - 0.5) * 0.012, ..Cut::WALL }, &|p| age.on(p, tone));
                }
            }
        }
    }
    let lid = a * 0.16 + 0.02;
    cube(&mut w, MASON, Frame3 { at: f.p(vec3(0.0, 5.12, 0.0)), ..f }, vec3(lid + 0.05, 0.12, deep + 0.02), 0.02, LIMEWASH);
    // Roof, and the crest on it.
    pave_into(&mut w, &Plan::rect(c, half - 0.9, yaw), top, &Paving { size: 0.9, ..Paving::new(Style::Ashlar, 0.4, Rim::Cut, seed) }, 0.3);
    comb(&mut w, up(c, top), yaw, 9.0, 3.9, Paintwork::RED, seed);
    b.footprints.extend(footprints(&Plan::rect(c, half + 0.6, yaw), y));
    w.done(b);
    Portal { at, yaw, width, head, deep: half.y * 2.0 }
}
