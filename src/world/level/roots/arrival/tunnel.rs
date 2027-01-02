//! The painted tunnel: from the resting place on the wall down to the ledge behind the waterfall. No light but hers.
use super::{super::kit::*, crag::*, *};
use std::f32::consts::{FRAC_PI_2, PI};
use terrain::{hash, noise, smooth};

/// Floor at the upper mouth, in the hall, on the landing and at the lower mouth.
pub(super) const TOP: f32 = 51.4;
pub(super) const HALL: f32 = 47.4;
const LANDING: f32 = 42.95;
pub(super) const OUT: f32 = 38.5;
/// The upper mouth and the way out of it; the wall stands askew there.
pub(super) const MOUTH: Vec3 = vec3(-52.5, TOP, -126.3);
const ASKEW: f32 = 0.878;
/// Axis of the lower mouth.
pub(super) const EXIT: f32 = -19.85;
/// The hall with the niches: its middle and half its width.
pub(super) const MIDDLE: Vec3 = vec3(-49., HALL, -143.);
const HALF: f32 = 6.5;
/// The lower landing.
const TURN: Vec3 = vec3(EXIT, LANDING, -143.);
const WIDE: f32 = 1.6;

/// Cubs in their niches. Three have fallen to pieces, it seems.
pub(super) const CUBS: [(Vec2, f32, bool); 6] = [
    (vec2(-4., -1.), 0., false),
    (vec2(0., -1.), 0., true),
    (vec2(4., -1.), 0., false),
    (vec2(-4., 1.), PI, true),
    (vec2(0., 1.), PI, false),
    (vec2(4., 1.), PI, true),
];
pub(super) fn niche(k: usize) -> Vec3 {
    MIDDLE + vec3(CUBS[k].0.x, 0.55, CUBS[k].0.y * (HALF + 0.55))
}

/// Painted plaster: a red base with an ochre line, cream above it, and the bare rock where it has come off.
fn coat(floor: f32, high: f32) -> impl Fn(Vec3, Vec3) -> Vec3 {
    move |p, n| {
        let v = p.y - floor;
        let paint = if v < 0.85 { TERRACOTTA * 0.9 } else if v < 0.97 { OCHRE } else if v > high - 0.18 && v < high { TURQUOISE * 0.9 } else { LIMEWASH * 0.96 };
        let rock = land::lime(p, n.with_y(0.)) * vec3(0.72, 0.7, 0.68);
        let left = noise(p * vec3(0.5, 0.7, 0.5) + Vec3::splat(4.)) * 0.7 + noise(p * 1.7) * 0.3;
        let damp = smooth(0.7, 0., v + noise(p * 1.3) * 0.3);
        paint.lerp(rock, if v > high { 1. } else { smooth(0.12, 0.3, left) }).lerp(vec3(0.34, 0.4, 0.3), damp * 0.5)
    }
}

/// Passage along a line on its floor: upright painted walls and a rough vault.
fn passage(b: &mut Builder, line: &[Vec3], w: f32, high: f32) {
    let line = resample(line, 0.7);
    let ring = [(-1., -0.9), (-1., 0.), (-1., 0.42), (-1., 0.85), (-1., 0.97), (-1., 1.35), (-1., 1.75), (-1., 2.15), (-1., high - 1.3), (-1., high - 1.27), (-1., high - 1.1), (-0.96, high - 0.9), (-0.8, high - 0.42), (-0.44, high - 0.1), (0., high)];
    let ring: Vec<(f32, f32)> = ring.iter().copied().chain(ring[..ring.len() - 1].iter().rev().map(|(x, y)| (-x, *y))).collect();
    let mut rows = vec![];
    let on = |i: usize| (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).with_y(0.).normalize_or(Z);
    for (i, p) in line.iter().enumerate() {
        let side = on(i).cross(Y);
        rows.push(ring.iter().map(|(x, y)| {
            let q = *p + side * *x * w + Y * *y;
            let rough = if *y > high - 1. { 0.16 * noise(q * 1.3) + 0.06 * noise(q * 3.) } else { 0. };
            q + (side * *x + Y * 0.6) * rough
        }).collect::<Vec<_>>());
    }
    // The coat follows the floor, so it goes on in pieces.
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    let mut base = 0;
    skin(&mut g, &rows, |i, j| line[i] + Y * 1.5 - rows[i][j], |_, _| Vec3::ONE);
    for p in &line {
        let paint = coat(p.y, high - 1.1);
        for v in &mut g.verts[base..base + ring.len()] {
            let c = paint(v.pos.into(), v.normal.into());
            v.color = super::super::super::shapes::rgba(c, 0.);
        }
        base += ring.len();
    }
    b.buf(Mat::Plaster, line[line.len() / 2]).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Stone);
}

/// Hole in a wall: middle along it, width, foot, head, and how deep; 0 leaves a doorway.
struct Gap(f32, f32, f32, f32, f32);
/// Wall of a room from `a` to `c`, seen from the left of that way.
fn panel(g: &mut Buf, a: Vec3, c: Vec3, high: f32, gaps: &[Gap], floor: f32) {
    let long = a.distance(c);
    let (on, out) = ((c - a) / long, ((c - a) / long).cross(Y) * -1.);
    let cuts = |lo: f32, hi: f32, step: f32, extra: Vec<f32>| {
        let mut v: Vec<f32> = extra.into_iter().chain([lo, hi]).filter(|x| *x >= lo && *x <= hi).collect();
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        v.windows(2).flat_map(|w| { let n = ((w[1] - w[0]) / step).ceil().max(1.) as i32; (0..n).map(|k| w[0] + (w[1] - w[0]) * k as f32 / n as f32).collect::<Vec<_>>() }).chain([hi]).collect::<Vec<f32>>()
    };
    let us = cuts(0., long, 0.6, gaps.iter().flat_map(|g| [g.0 - g.1 * 0.5, g.0 + g.1 * 0.5]).collect());
    let vs = cuts(0., high, 0.6, gaps.iter().flat_map(|g| [g.2, g.3]).chain([0.85, 0.97]).collect());
    let paint = coat(floor, high);
    let mut quad = |p: [Vec3; 4], n: Vec3| {
        let uv = p.map(|p| super::super::super::shapes::box_uv(p, n, 4.));
        let i = [0, 1, 2, 3].map(|k| g.vert(p[k], n, uv[k], paint(p[k], n), 0.));
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) > 0. { g.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]) } else { g.idx.extend([i[0], i[2], i[1], i[0], i[3], i[2]]) }
    };
    for u in us.windows(2) {
        for v in vs.windows(2) {
            let m = vec2((u[0] + u[1]) * 0.5, (v[0] + v[1]) * 0.5);
            let deep = gaps.iter().find(|g| (m.x - g.0).abs() < g.1 * 0.5 && m.y > g.2 && m.y < g.3).map(|g| g.4);
            if deep == Some(0.) { continue }
            let d = -out * deep.unwrap_or(0.);
            quad([(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])].map(|(u, v)| a + on * u + Y * v + d), out);
        }
    }
    for Gap(u, w, lo, hi, deep) in gaps.iter().filter(|g| g.4 > 0.) {
        let p = |x: f32, y: f32, z: f32| a + on * (u + x * w * 0.5) + Y * y - out * z;
        quad([p(-1., *lo, 0.), p(1., *lo, 0.), p(1., *lo, *deep), p(-1., *lo, *deep)], Y);
        quad([p(-1., *hi, 0.), p(1., *hi, 0.), p(1., *hi, *deep), p(-1., *hi, *deep)], -Y);
        for s in [-1., 1.] {
            quad([p(s, *lo, 0.), p(s, *hi, 0.), p(s, *hi, *deep), p(s, *lo, *deep)], -on * s);
        }
    }
}
/// Room with a stepped vault. Gaps are counted from the left end of each wall as she sees it from inside: south, west, north, east.
fn chamber(b: &mut Builder, lo: Vec3, hi: Vec3, high: f32, gaps: [&[Gap]; 4]) {
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    let p = |x: f32, z: f32| vec3(x, lo.y, z);
    // The room is always on the left.
    for (a, c, k) in [(p(lo.x, hi.z), p(hi.x, hi.z), 0), (p(lo.x, lo.z), p(lo.x, hi.z), 1), (p(hi.x, lo.z), p(lo.x, lo.z), 2), (p(hi.x, hi.z), p(hi.x, lo.z), 3)] {
        panel(&mut g, a, c, high, gaps[k], lo.y);
    }
    // Courses that step together until they meet the last slabs.
    let (c, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let steps = ((half.x.min(half.z) - 0.9) / 0.85).floor().max(1.) as i32;
    let rise = (hi.y - lo.y - high) / steps as f32;
    let shade = |p: Vec3, n: Vec3| land::lime(p, n.with_y(0.)) * vec3(0.8, 0.76, 0.7) * (0.92 + 0.12 * noise(p * 0.9));
    for k in 0..steps {
        let (h0, y) = (vec2(half.x, half.z) - Vec2::splat(0.85 * k as f32), lo.y + high + rise * k as f32);
        let h1 = h0 - Vec2::splat(0.85);
        for (n, t, a, along) in [(Z, X, h0.y, h0.x), (-Z, X, h0.y, h0.x), (X, Z, h0.x, h0.y), (-X, Z, h0.x, h0.y)] {
            let a1 = a - 0.85;
            let m = (along * 2. / 1.3).ceil() as i32;
            for i in 0..m {
                let (s0, s1) = (-along + 2. * along * i as f32 / m as f32, -along + 2. * along * (i + 1) as f32 / m as f32);
                let tone = 0.9 + 0.16 * hash(i, k, (a * 7. + n.x * 3. + n.z * 5.) as i32);
                let at = |s: f32, o: f32, y: f32| vec3(c.x, y, c.z) + n * o + t * s.clamp(-(along - (a - o)), along - (a - o));
                let low = [at(s0, a, y), at(s1, a, y), at(s1, a1, y), at(s0, a1, y)];
                let face = [at(s0, a1, y), at(s1, a1, y), at(s1, a1, y + rise), at(s0, a1, y + rise)];
                for (q, nn) in [(low, -Y), (face, -n)] {
                    let ids = q.map(|p| g.vert(p, nn, super::super::super::shapes::box_uv(p, nn, 4.), shade(p, nn) * tone, 0.));
                    if (q[1] - q[0]).cross(q[2] - q[0]).dot(nn) > 0. { g.idx.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]) } else { g.idx.extend([ids[0], ids[2], ids[1], ids[0], ids[3], ids[2]]) }
                }
            }
        }
        if k == steps - 1 {
            let y = y + rise;
            let q = [vec3(-h1.x, 0., -h1.y), vec3(h1.x, 0., -h1.y), vec3(h1.x, 0., h1.y), vec3(-h1.x, 0., h1.y)].map(|q| vec3(c.x, y, c.z) + q);
            fan(&mut g, &q, -Y, shade);
        }
    }
    b.buf(Mat::Plaster, c).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Stone);
}

/// Seated cub of a jaguar, as high as her hip. It looks along +Z.
pub(super) fn cub(tint: Vec3) -> Buf {
    let mut g = Buf { uv_scale: 2., tint, ..Default::default() };
    let mut oval = |c: Vec3, r: Vec3, turn: Quat| {
        g.surface(14, 9, |u, v| {
            let (a, e) = (u * TAU, (v - 0.5) * PI);
            c + turn * (vec3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()) * r)
        });
    };
    let id = Quat::IDENTITY;
    oval(vec3(0., 0.3, -0.06), vec3(0.2, 0.3, 0.22), Quat::from_rotation_x(0.35));
    for s in [-1., 1.] {
        oval(vec3(0.16 * s, 0.14, -0.08), vec3(0.09, 0.16, 0.2), id);
        oval(vec3(0.17 * s, 0.05, 0.12), vec3(0.065, 0.05, 0.12), id);
        oval(vec3(0.085 * s, 0.24, 0.16), vec3(0.06, 0.24, 0.065), Quat::from_rotation_x(-0.12));
        oval(vec3(0.085 * s, 0.045, 0.24), vec3(0.07, 0.045, 0.1), id);
        oval(vec3(0.125 * s, 0.84, 0.06), vec3(0.05, 0.06, 0.03), id);
        // Brow and eye.
        oval(vec3(0.08 * s, 0.735, 0.25), vec3(0.045, 0.02, 0.035), Quat::from_rotation_z(0.3 * s));
        oval(vec3(0.055 * s, 0.625, 0.3), vec3(0.055, 0.045, 0.06), id);
    }
    oval(vec3(0., 0.69, 0.1), vec3(0.175, 0.165, 0.18), id);
    oval(vec3(0., 0.62, 0.25), vec3(0.085, 0.07, 0.1), id);
    oval(vec3(0., 0.665, 0.345), vec3(0.03, 0.022, 0.02), id);
    g.tint = Vec3::ONE;
    g
}

/// Front of a mouth in the rock: a stepped block with a corbelled doorway through it.
fn front(b: &mut Builder, at: Vec3, yaw: f32, half: f32, width: f32, head: f32, top: f32, thick: f32, seed: i32) {
    let side = yaw_dir(yaw).cross(Y);
    let (a, c) = (at + side * half, at - side * half);
    let (a, c) = (vec2(a.x, a.z), vec2(c.x, c.z));
    let long = a.distance(c);
    let gate = |h: f32| Opening { along: long * 0.5, width, sill: 0., head: h, shape: Head::Corbel };
    wall(b, a, c, at.y, at.y + top, &Wall { thick, course: 0.56, batter: 0.05, openings: vec![gate(head)], seed, moss: 1., ..Wall::default() });
}

pub(super) fn build(b: &mut Builder) {
    let n = yaw_dir(ASKEW);
    // ---------- The upper mouth ----------
    front(b, MOUTH + n * 0.1, ASKEW, 4.2, 2.2, 2.9, 5.2, 2.2, 31);
    let side = n.cross(Y);
    jaguar_head(b, MOUTH + n * 1.35 + Y * 4.15, ASKEW, 0.55);
    for s in [-1., 1.] {
        kit_lamp(b, MOUTH + n * 2.3 + side * s * 2.6);
    }
    // Down through the rock, and around into the hall.
    let at = |d: f32, y: f32| (MOUTH - n * d).with_y(y);
    let run = stair_run(TOP - HALL);
    let (head, foot) = (at(2.2, TOP), at(2.2 + run, HALL));
    // Two wide bends to the right, so that the walls never fold.
    const ROUND: f32 = 3.2;
    let inner = at(2.7 + run, HALL) + n.cross(Y) * -ROUND;
    let about = |c: Vec3, t: f32| c + vec3(-t.cos(), 0., -t.sin()) * ROUND;
    let first = -ASKEW;
    let mut curve = vec![foot];
    curve.extend((0..=5).map(|k| about(inner, first * (1. - k as f32 / 5.))));
    let second = vec3(inner.x, HALL, MIDDLE.z + ROUND);
    curve.extend((0..=8).map(|k| about(second, FRAC_PI_2 * k as f32 / 8.)));
    curve.push(vec3(MIDDLE.x - HALF, HALL, MIDDLE.z));
    let mut line = vec![at(0.9, TOP), head];
    line.extend(&curve);
    passage(b, &line, 1.3, 3.9);
    plate(b, &[at(0.9, TOP), head], 1.35);
    stairway(b, head, foot, 2.6, &Stairs::new(Cheek::Open, 0.35, 3));
    plate(b, &curve, 1.35);

    // ---------- The hall of the cubs ----------
    b.area = Area::Clearing;
    let (lo, hi) = (MIDDLE - vec3(HALF, 0., HALF), MIDDLE + vec3(HALF, 7.2, HALF));
    let niches = || [HALF - 4., HALF, HALF + 4.].map(|u| Gap(u, 1.5, 0.55, 3.2, 1.15));
    let door = |w: f32| [Gap(HALF, w, 0., 2.75, 0.)];
    chamber(b, lo, hi, 4.3, [&niches(), &door(2.6), &niches(), &door(WIDE * 2.)]);
    b.show_tinted(Mat::Stone, MIDDLE - vec3(HALF + 0.3, 0.4, HALF + 0.3), MIDDLE + vec3(HALF + 0.3, -0.06, HALF + 0.3), vec3(0.5, 0.46, 0.4));
    pave(b, &Plan::rect(vec2(MIDDLE.x, MIDDLE.z), Vec2::splat(HALF), 0.), HALL, &Paving { sign: Motif::Jaguar, ..Paving::new(Style::Ashlar, 0.3, Rim::Cut, 12) });
    // Lintels over the doors, and the frames around them hide where passage and hall meet.
    for (x, w, d) in [(lo.x, 1.3, X), (hi.x, WIDE, -X)] {
        for z in [-1., 1.] {
            b.solid(Mat::Stone, vec3(x, HALL - 0.1, MIDDLE.z + z * w - 0.02 * z), vec3(x, HALL + 2.9, MIDDLE.z + z * (w + 0.42)) + d * 0.22);
        }
        b.solid(Mat::Stone, vec3(x, HALL + 2.72, MIDDLE.z - w - 0.62), vec3(x, HALL + 3.3, MIDDLE.z + w + 0.62) + d * 0.3);
    }
    let pale = vec3(0.86, 0.82, 0.72);
    for (k, (_, yaw, alive)) in CUBS.iter().enumerate() {
        if !alive {
            let xf = Mat4::from_scale_rotation_translation(Vec3::splat(1.15), Quat::from_rotation_y(*yaw + 0.16 * (k as f32 - 2.)), niche(k));
            b.buf(Mat::Marble, niche(k)).append(&cub(pale), xf);
        }
    }
    let zone = Aabb::new(MIDDLE - vec3(HALF - 1.4, 0.5, HALF), MIDDLE + vec3(HALF, 3., HALF));
    b.trigger(zone, Action::Wake(CUBS_ZONE));
    for (k, (p, yaw, _)) in CUBS.iter().enumerate().filter(|c| c.1.2) {
        b.spawn(crate::world::SpawnKind::Cub, niche(k) + Y * 0.02 - Z * p.y * 0.12, *yaw, CUBS_ZONE);
    }

    // ---------- The gallery, the stair and the way out ----------
    let run = stair_run(HALL - LANDING);
    let (head, foot) = (vec3(TURN.x - 2.35 - 0.6 - run, HALL, TURN.z), vec3(TURN.x - 2.35 - 0.6, LANDING, TURN.z));
    let (a, c) = (vec3(hi.x, HALL, TURN.z), vec3(TURN.x - 2.35, LANDING, TURN.z));
    passage(b, &[a, head, foot, c], WIDE, 4.);
    plate(b, &[a, head], WIDE + 0.05);
    stairway(b, head, foot, WIDE * 2., &Stairs::new(Cheek::Open, 0.4, 5));
    plate(b, &[foot, c], WIDE + 0.05);
    b.area = Area::Cliffs;
    let (lo, hi) = (TURN - vec3(2.35, 0., 2.35), TURN + vec3(2.35, 4.6, 2.35));
    chamber(b, lo, hi, 3.4, [&[Gap(2.35, 2.6, 0., 2.8, 0.)], &[Gap(2.35, WIDE * 2., 0., 2.9, 0.)], &[Gap(2.35, 1.5, 0.55, 2.45, 1.)], &[]]);
    b.show_tinted(Mat::Stone, TURN - vec3(2.6, 0.4, 2.6), TURN + vec3(2.6, -0.06, 2.6), vec3(0.5, 0.46, 0.4));
    pave(b, &Plan::rect(vec2(TURN.x, TURN.z), Vec2::splat(2.35), 0.), LANDING, &Paving::new(Style::Ashlar, 0.35, Rim::Cut, 14));
    let run = stair_run(LANDING - OUT);
    let (head, foot) = (vec3(EXIT, LANDING, hi.z + 0.25), vec3(EXIT, OUT, hi.z + 0.25 + run));
    passage(b, &[vec3(EXIT, LANDING, hi.z), head, foot, vec3(EXIT, OUT, -130.2)], 1.3, 3.9);
    plate(b, &[vec3(EXIT, LANDING, hi.z), head], 1.35);
    stairway(b, head, foot, 2.6, &Stairs::new(Cheek::Open, 0.4, 6));
    plate(b, &[foot, vec3(EXIT, OUT, -129.6)], 1.35);
    front(b, vec3(EXIT, OUT, -130.1), 0., 3.2, 2.2, 2.75, 4.9, 1.8, 33);

    // ---------- The paintings ----------
    b.area = Area::Clearing;
    let paints = [[INDIGO, TURQUOISE, BONE], [OCHRE, BONE, TERRACOTTA], [TERRACOTTA, OCHRE, BONE], [LIMEWASH, TERRACOTTA, INDIGO]];
    let signs = [Motif::Spiral, Motif::Leaf, Motif::Hand, Motif::Jaguar];
    for k in 0..3 {
        // On the left and on the right in turn, so that she looks from one to the next.
        for s in [-1., 1.] {
            let x = a.x + 2. + k as f32 * 3. + if s > 0. { 1.5 } else { 0. };
            let i = (k * 2 + usize::from(s > 0.)) % 4;
            mural(b, vec3(x, HALL + 1.62, TURN.z + s * (WIDE - 0.01)), if s > 0. { PI } else { 0. }, vec2(1.35, 0.62), signs[i], paints[i], 0.86);
        }
    }
    b.area = Area::Cliffs;
    for (k, s) in [(1, -1.), (3, 1.)] {
        let p = at(3.2 + k as f32 * 2., 0.);
        let y = TOP - (1. + k as f32 * 2.) * 0.17 / 0.36;
        mural(b, (p + side * s * 1.29).with_y(y + 1.75), ASKEW + s * FRAC_PI_2, vec2(0.95, 0.5), signs[k], paints[k], 0.8);
    }
    mural(b, vec3(TURN.x + 2.34, LANDING + 1.85, TURN.z), -FRAC_PI_2, vec2(1.9, 0.95), Motif::Jaguar, paints[2], 0.92);

    b.go(Move::Walk, MOUTH + n * 2.);
    b.go(Move::Walk, at(1.6, TOP));
    b.go(Move::Walk, at(2.9 + stair_run(TOP - HALL), HALL));
    for p in [about(inner, 0.) - Z * 1.6, about(second, 0.8), vec3(MIDDLE.x - HALF - 1., HALL, -143.), MIDDLE, vec3(-41., HALL, -143.), TURN, vec3(EXIT, OUT, -131.)] {
        b.go(Move::Walk, p);
    }
}

/// Stone floor along a line with level ends.
fn plate(b: &mut Builder, line: &[Vec3], w: f32) {
    let line = resample(line, 0.9);
    let on = |i: usize| (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).with_y(0.).normalize_or(Z);
    let rows: Vec<Vec<Vec3>> = line.iter().enumerate().map(|(i, p)| [-1., -0.5, 0., 0.5, 1.].map(|x| *p + Y * 0.025 + on(i).cross(Y) * x * w).to_vec()).collect();
    let mut g = Buf { uv_scale: 3., ..Default::default() };
    skin(&mut g, &rows, |_, _| Y, |p, _| vec3(0.8, 0.74, 0.62) * (0.9 + 0.16 * noise(p * 1.1)));
    b.buf(Mat::Paving, line[line.len() / 2]).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Stone);
}
fn kit_lamp(b: &mut Builder, at: Vec3) {
    brazier(b, at, 0.95);
}
