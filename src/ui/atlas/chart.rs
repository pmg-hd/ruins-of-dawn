//! The painted archipelago uses one normalized coordinate system for the
//! chart, its animated details, the hit targets and the passenger flight.
use super::super::paint::{Painter, Rect};
use crate::types::*;
use std::f32::consts::TAU;

const INK: Vec4 = vec4(0.035, 0.114, 0.14, 1.);
const GOLD: Vec4 = vec4(0.97, 0.72, 0.355, 1.);
const CREAM: Vec4 = vec4(1., 0.961, 0.81, 1.);
const SCARLET: Vec4 = vec4(0.83, 0.185, 0.09, 1.);

/// The chart also travels with the loading screen after the old scene drops.
pub(super) fn draw(p: &mut Painter, map: Rect) {
    p.sprite(map, p.fonts.chart, Vec4::ONE);
}

pub(super) fn desk(p: &mut Painter, map: Rect, viewport: Rect, time: f32) {
    draw(p, map);
    let unit = map.size() / vec2(1402., 1122.);
    let u = unit.min_element();
    let at = |x, y| map.min + vec2(x, y) * unit;
    let rose = at(1296., 1019.);
    if viewport.grow(-78. * u).contains(rose) {
        compass(p, rose, 68. * u, time);
    }

    // Calm water between the port, the falls and the trade islands.
    for (i, (x, y, r)) in [
        (118., 52., 76.),
        (750., 536., 101.),
        (829., 313., 72.),
        (466., 795., 65.),
        (1052., 340., 46.),
        (1224., 937., 44.),
        (67., 774., 35.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut c = at(x, y);
        for k in 0..8 {
            let phase = time * 1.87 + (k * 13 + i * 7) as f32 * 2.39;
            let f = (0.5 + 0.5 * phase.sin()).powi(3);
            let x = r * ((k * 3 + i) as f32 * 1.249).cos() + phase.cos() * 5.;
            let a = c + Vec2::X * x * u;
            let width = u * (6. + 16. * f);
            p.fading_line(
                a - Vec2::X * width,
                a + Vec2::X * width,
                (2.1 * u).max(0.78),
                CREAM.with_w(0.12 + f * 0.74),
            );
            c.y += 5.5 * u;
        }
    }

    // Aqueduct and falls. Each run starts and ends inside the white water.
    for (i, (x, y, h)) in [
        (181., 512., 42.),
        (215., 607., 44.),
        (253., 594., 33.),
        (780., 138., 42.),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..3 {
            let t = (time * 1.29 + 0.37 * k as f32 + 0.11 * i as f32).fract();
            let a = at(x + k as f32 * 4. - 4., y + t * h);
            let rise = Vec2::Y * 6. * u;
            p.fading_line(
                a - rise,
                a + rise,
                (3.5 * u).max(0.85),
                vec4(0.82, 1., 1., (t * TAU * 0.5).sin() * 0.77),
            );
        }
    }

    // Sun glints on the armillary and the dome of the old quay.
    for (i, (x, y)) in [
        (1199., 41.),
        (806., 669.),
        (809., 355.),
        (793., 126.),
        (144., 101.),
    ]
    .into_iter()
    .enumerate()
    {
        let f = (0.5 + 0.5 * (time * 1.48 + i as f32 * 3.91).cos()).powi(12);
        if f > 0.04 {
            let c = at(x, y);
            p.glow(c, Vec2::splat(29. * u), GOLD.with_w(0.63 * f));
            p.star(c, (4. + 11. * f) * u, time * 0.27, CREAM.with_w(f));
        }
    }
    let caldera = at(1248., 254.);
    p.glow(
        caldera,
        vec2(59., 28.) * u,
        vec4(1., 0.31, 0.038, 0.36 + 0.14 * (time * 3.8).cos()),
    );
    for i in 0..11 {
        let phase = (time * 0.39 + i as f32 * 0.58).fract();
        let dx = phase * (78. + (i as f32 * 1.6).sin() * 37.) + (time * 3. + i as f32).cos() * 5.;
        let at = caldera + vec2(dx, -phase * 72.) * u;
        p.disc(at, (1.3 + 1.3 * (1. - phase)) * u, GOLD.with_w(1. - phase));
    }

    // Tack in the channel above Marenza. A narrow wake and three gulls
    // keep moving at the same speed at any zoom.
    let sea = at(
        867. + 85. * (time * 0.16).sin(),
        273. + 4. * (time * 1.74).sin(),
    );
    cutter(p, sea, u, time);
    let flock = at(
        293. + 98. * (time * 0.186).sin(),
        66. + 21. * (time * 0.31).cos(),
    );
    for (i, (x, y, s)) in [(0., 0., 1.), (-28., -9., 0.8), (28., -14., 0.72)]
        .into_iter()
        .enumerate()
    {
        let c = flock + vec2(x, y + (time * 1.3 + i as f32).sin() * 7.) * u;
        let flap = (time * 5.5 + i as f32 * 1.74).cos();
        for side in [-1., 1.] {
            let wing = [
                c,
                c + vec2(5. * side, -4.8) * s * u,
                c + vec2(12. * side, -4.1 + flap * 4.7) * s * u,
            ];
            p.stroke(&wing, false, (2.6 * s * u).max(1.1), |_| CREAM.with_w(0.91));
        }
    }
}

fn cutter(p: &mut Painter, c: Vec2, u: f32, time: f32) {
    let tack = (time * 0.16).cos();
    let d = if tack >= 0. { 1. } else { -1. };
    let wind = (time * 2.7).sin() * 1.8;
    let at = |x, y| c + vec2(d * x, y) * u;
    for s in [-1., 1.] {
        p.fading_line(
            at(-6., 1.),
            at(-38. - 23. * tack.abs(), 1. + s * 6.),
            (2. * u).max(1.),
            CREAM.with_w(0.61),
        );
    }
    p.glow(c, vec2(32., 7.) * u, INK.with_w(0.9));
    p.fill(
        &[at(-23., -9.), at(27., -10.), at(15., 0.), at(-16., 0.)],
        INK,
    );
    p.line(at(-22., -8.), at(25., -9.), 2.7 * u, GOLD);
    p.line(at(-3., -40.), at(-3., -8.), 1.8 * u, INK);
    p.fill(
        &[at(-3., -40.), at(-20. + wind, -36.), at(-3., -33.)],
        SCARLET,
    );
    for s in [-1., 1.] {
        let end = if s > 0. { 22. } else { 16. };
        let a = at(-3. + s * 2., -11.);
        let b = at(-3. + s * 2., -28. - s * 6.);
        let t = at(-3. + s * end, -13.);
        p.fill(&[a, b, t], CREAM);
        p.stroke(&[a, b, t], true, 1.25 * u, |_| INK);
    }
}

/// Rose printed into the lower-right sea, with a floating magnetic needle.
/// Anchoring it to the paper lets it move out of view on zoom like the islands.
fn compass(p: &mut Painter, c: Vec2, r: f32, time: f32) {
    let brass = vec4(0.77, 0.475, 0.147, 1.);
    p.glow(
        c + vec2(0., 0.13) * r,
        Vec2::splat(1.55 * r),
        INK.with_w(0.86),
    );
    p.disc(c, r, INK.with_w(0.73));
    p.ring(c, r, 0.076 * r, brass);
    p.ring(c, r * 1.02, 0.028 * r, CREAM);
    p.ring(c, r * 0.77, 0.026 * r, GOLD);
    for i in 0..48 {
        let dir = Vec2::from_angle(TAU * i as f32 / 48.);
        let major = i % 3 == 0;
        let inner = if major { 0.78 } else { 0.864 };
        p.line(
            c + dir * inner * r,
            c + dir * 0.947 * r,
            r * if major { 0.044 } else { 0.021 },
            CREAM,
        );
    }
    for i in 0..8 {
        let dir = Vec2::from_angle(TAU * i as f32 / 8.);
        let extent = if i % 2 == 0 { 1.13 } else { 0.65 };
        let tip = c + dir * r * extent;
        let wing = dir.perp() * 0.147 * r;
        p.fill(&[c + wing, c, tip], brass);
        p.fill(&[c - wing, c, tip], CREAM);
    }
    let needle = Vec2::from_angle(-1.18 + 0.054 * (time * 1.26).sin() + 0.013 * (time * 2.9).cos());
    let base = needle.perp() * r * 0.12;
    for (sign, paint) in [(1., SCARLET), (-1., CREAM)] {
        let shape = [c + needle * r * sign * 0.89, c + base, c - base];
        p.fill(&shape, paint);
        p.stroke(&shape, true, 0.024 * r, |_| INK);
    }
    p.disc(c, 0.166 * r, INK);
    p.disc(c, 0.116 * r, GOLD);
    p.disc(c - Vec2::splat(r * 0.036), 0.047 * r, CREAM);
}
