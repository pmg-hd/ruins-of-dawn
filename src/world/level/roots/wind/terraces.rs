//! The square at the foot and the three terraces: streets of weavers, mouths of stone that blow across them, two sails and what they drive.
use super::{super::super::{cloth::{Dye, INDIGO as BLUE, MADDER, SAFFRON, UNDYED}, heights, wares::Ware}, *};
use crate::world::{SpawnKind, Watch};
use std::f32::consts::{FRAC_PI_2, PI};
use terrain::hash;

/// Panels of a sail.
const PANELS: usize = 6;
/// Spar of a sail: its middle, which way it looks, how wide the cloth is and how high one panel.
const SAILS: [(Vec3, f32, f32, f32); 2] = [
    (vec3(-75.2, LOW + 7.2, 4.1), FRAC_PI_2, 6.2, 1.08),
    (vec3(-83.7, HIGH + 6.6, -33.3), 0., 6.4, 1.),
];
/// The knots that hold the furled sails.
const KNOTS: [Vec3; 2] = [vec3(-72.35, LOW + 4.1, 1.3), vec3(-86.6, HIGH + 2.9, -31.9)];
/// The lift that the first sail drives: middle of its floor when it is down.
const LIFT: Vec3 = vec3(-78.35, LOW + 0.16, 14.);
/// Edges of the gap in the second terrace and of the chasm in the third, from south to north.
const GAP: [f32; 2] = [5.2, -7.7];
const CHASM: [f32; 2] = [-13.4, -30.6];
/// Stair behind the gate of the bastion.
const STAIR_X: f32 = -84.3;
const STAIR: [f32; 2] = [-32.6, -43.4];

#[derive(Default)]
pub(super) struct Works {
    panels: [Piece; 2],
    rolls: [Piece; 2],
    lift: Piece,
}

pub(super) fn build(b: &mut Builder) -> Works {
    masonry(b);
    tally(b, "masonry");
    square(b);
    tally(b, "square");
    low(b);
    tally(b, "low");
    middle(b);
    tally(b, "middle");
    high(b);
    tally(b, "high");
    let panels = SAILS.map(|(_, _, w, h)| panel(b, w, h));
    let rolls = SAILS.map(|(_, _, w, _)| roll(b, w));
    for (k, key) in [Inlet, Outlet].into_iter().enumerate() {
        mast(b, k);
        b.level.marks.push(Mark {
            pos: KNOTS[k],
            radius: 0.35,
            how: How::Hook,
            needs: (k == 1).then_some(Inlet),
            sets: key,
            facing: if k == 0 { -Z } else { Z },
            hint: None,
        });
    }
    let lift = lift(b);
    chimes(b);
    Works { panels, rolls, lift }
}
/// How high the lift is: every gust takes it up, and it sinks when the sail falls slack.
fn lifted(t: f32, sail: f32) -> f32 {
    let u = (t + MOUTHS[2].phase).rem_euclid(CYCLE);
    (MIDDLE - LOW) * smooth(0.3, 2.9, u) * smooth(7., 4.6, u) * sail
}
impl Works {
    pub(super) fn pose(&self, sails: &[f32; 2], time: f32, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for (k, (at, yaw, _, high)) in SAILS.into_iter().enumerate() {
            let s = sails[k];
            let turn = Quat::from_rotation_y(yaw);
            let blow = if k == 0 { breath(time + MOUTHS[2].phase) } else { 0.55 + 0.25 * (time * 0.9).sin() };
            // Lies in folds on the spar and falls open, one fold after the other from above.
            let mut p = at - Y * 0.14;
            for n in 0..PANELS {
                let own = (s * 2. - n as f32 / PANELS as f32).clamp(0., 1.);
                let side = if n % 2 == 0 { 1. } else { -1. };
                let fold = (1.5 - 1.46 * own * own * (3. - 2. * own)) * side;
                let swell = s * blow * 0.5 * (0.5 - (n as f32 + 0.5) / PANELS as f32) * 1.2;
                let rot = turn * Quat::from_rotation_x(fold - swell);
                put(self.panels[k], p, rot);
                p -= rot * (Y * high);
                p -= Y * 0.035 * (1. - own);
            }
            put(self.rolls[k], p, turn);
        }
        put(self.lift, LIFT + Y * lifted(time, if sails[0] >= 1. { 1. } else { 0. }), Quat::IDENTITY);
    }
}
/// Shows what a sail has set going.
pub(super) fn reveal(k: usize, now: &mut Now) {
    match k {
        0 => now.look.show(vec3(-68.6, 28.4, 21.5), vec3(-78.4, 26., 10.), 3.4),
        1 => {
            now.ev.push(Event::Sfx(Sfx::DoorOpen, vec3(STAIR_X, MIDDLE + 1.5, STAIR[0])));
            now.look.show(vec3(-82.2, 32.6, -20.), vec3(-84.4, 32.5, -33.), 2.6);
        }
        _ => {
            now.ev.push(Event::Sfx(Sfx::BlockPush, vec3(TOWER.x, 40., TOWER.y)));
            now.look.show(vec3(-86., 47., -20.), vec3(-98.5, 46., 4.), 3.6);
        }
    }
}

// ---------- Walls and floors ----------
fn masonry(b: &mut Builder) {
    let line = |p: &[Vec2]| Line::new(p, 0., false);
    let back = LOW_X - 9.3;
    // First terrace: front, and both ends above the ravines.
    terrace_wall(b, &line(&[vec2(back, SOUTH), vec2(LOW_X, SOUTH), vec2(LOW_X, NORTH), vec2(back, NORTH)]), SQUARE, LOW, 3);
    // Second: ends, the front, and the bastion at its north end that is as high as the third.
    terrace_wall(b, &line(&[vec2(HIGH_X, SOUTH), vec2(MIDDLE_X, SOUTH)]), 16., MIDDLE, 4);
    terrace_wall(b, &line(&[vec2(MIDDLE_X, SOUTH), vec2(MIDDLE_X, -32.)]), LOW, MIDDLE, 5);
    terrace_wall(b, &line(&[vec2(-79.5, -32.), vec2(-79.5, NORTH)]), LOW, HIGH, 6);
    terrace_wall(b, &line(&[vec2(-79.5, NORTH), vec2(-104., NORTH)]), 16.5, HIGH, 7);
    // Front of the bastion, with the stair behind a gate in its middle.
    wall(b, vec2(-79.55, -32.35), vec2(-88.1, -32.35), MIDDLE, HIGH, &Wall {
        top: Top::Coping,
        openings: vec![Opening { along: -STAIR_X - 79.55, width: 2.6, sill: 0., head: 3.4, shape: Head::Soft }],
        paint: Some(Paintwork { left: 0.4, ..Paintwork::RED }),
        seed: 8,
        ..Wall::default()
    });
    // Third: front in three stretches, since the second has slipped in the middle, and its south end.
    terrace_wall(b, &line(&[vec2(HIGH_X, SOUTH), vec2(HIGH_X, GAP[0])]), MIDDLE, HIGH, 9);
    terrace_wall(b, &line(&[vec2(HIGH_X, GAP[0]), vec2(HIGH_X, GAP[1])]), 24.5, HIGH, 10);
    terrace_wall(b, &line(&[vec2(HIGH_X, GAP[1]), vec2(HIGH_X, -32.)]), MIDDLE, HIGH, 11);
    terrace_wall(b, &line(&[vec2(BAY_X, SOUTH), vec2(HIGH_X, SOUTH)]), 16.5, HIGH, 12);
    // What holds the hill behind it.
    terrace_wall(b, &line(&[vec2(BAY_X, 19.), vec2(BAY_X, -12.), vec2(BACK_X, -12.), vec2(BACK_X, CHASM[0])]), HIGH, 38.8, 13);
    terrace_wall(b, &line(&[vec2(BACK_X, CHASM[0]), vec2(BACK_X, CHASM[1])]), MIDDLE, 38.8, 14);
    terrace_wall(b, &line(&[vec2(BACK_X, CHASM[1]), vec2(BACK_X, -41.), vec2(-101., NORTH)]), HIGH, 38.8, 15);
    // Parapets too high to look over where the ground falls deep.
    let parapet = |high: f32, seed| Wall { thick: 0.6, course: 0.42, plinth: false, top: Top::Coping, moss: 1., seed, batter: 0.02 * (high > 2.) as i32 as f32, ..Wall::default() };
    wall(b, vec2(HIGH_X + 0.1, 18.55), vec2(BAY_X, 18.55), HIGH, 36.4, &parapet(2.4, 16));
    wall(b, vec2(-101.5, -46.5), vec2(-79.7, -46.5), HIGH, 36.4, &parapet(2.4, 17));
    wall(b, vec2(-80.2, 18.55), vec2(-87.9, 18.55), MIDDLE, 30.1, &parapet(1.1, 18));
    wall(b, vec2(-71., 18.55), vec2(-79.6, 18.55), LOW, 24.1, &parapet(1.1, 19));
    wall(b, vec2(-79.3, -46.5), vec2(-71., -46.5), LOW, 24.1, &parapet(1.1, 20));
    // The gap and the chasm.
    terrace_wall(b, &line(&[vec2(-80.9, GAP[0]), vec2(-88., GAP[0])]), 24.5, MIDDLE, 21);
    terrace_wall(b, &line(&[vec2(-88., GAP[1]), vec2(-80.9, GAP[1])]), 24.5, MIDDLE, 22);
    terrace_wall(b, &line(&[vec2(-88.5, CHASM[0]), vec2(BACK_X, CHASM[0])]), MIDDLE, HIGH, 23);
    terrace_wall(b, &line(&[vec2(BACK_X, CHASM[1]), vec2(-88.5, CHASM[1])]), MIDDLE, HIGH, 24);
    // Inner face of what holds the chasm in front.
    wall(b, vec2(-88.75, CHASM[1]), vec2(-88.75, CHASM[0]), MIDDLE, HIGH + 0.02, &Wall { thick: 0.5, plinth: true, top: Top::Coping, seed: 25, ..Wall::default() });
    // Fronts of two houses on the edge of the second terrace: all that is left of them, and too high for the roofs below.
    wall(b, vec2(-80.55, 7.6), vec2(-80.55, GAP[0]), MIDDLE, 31.6, &Wall { thick: 0.85, paint: Some(Paintwork::BLUE), seed: 26, ..Wall::default() });
    wall(b, vec2(-80.55, GAP[0]), vec2(-80.55, GAP[1]), 24.5, 31.6, &Wall { thick: 0.85, paint: Some(Paintwork::BLUE), seed: 26, ..Wall::default() });
    wall(b, vec2(-80.55, GAP[1]), vec2(-80.55, -26.4), MIDDLE, 31.6, &Wall { thick: 0.85, paint: Some(Paintwork::GOLD), seed: 27, ..Wall::default() });
    // Floors.
    let cut = |style, seed, holes: Vec<Plan>| Paving { cut: holes, ..Paving::new(style, 0.42, Rim::Cut, seed) };
    let rect = |x0: f32, x1: f32, z0: f32, z1: f32| Plan::rect(vec2((x0 + x1) * 0.5, (z0 + z1) * 0.5), vec2((x1 - x0).abs(), (z1 - z0).abs()) * 0.5, 0.);
    let houses = vec![rect(-79.4, -73.4, -23.8, -16.2), rect(-79.4, -73.4, -7.8, -0.2)];
    pave(b, &rect(-79.95, -71.05, -46.45, 18.45), LOW, &cut(Style::Flagstone, 1, houses));
    pave(b, &rect(-87.95, -80.55, GAP[0] + 0.55, 18.45), MIDDLE, &cut(Style::Flagstone, 2, vec![]));
    pave(b, &rect(-87.95, -80.55, -31.95, GAP[1] - 0.55), MIDDLE, &cut(Style::Flagstone, 3, vec![]));
    for (x0, x1, z0, z1) in [(-88., STAIR_X - 1.45, -46.4, -32.7), (STAIR_X + 1.45, -80.05, -46.4, -32.7), (STAIR_X - 1.45, STAIR_X + 1.45, -46.4, STAIR[1]), (STAIR_X - 1.45, STAIR_X + 1.45, -35.2, -32.7)] {
        pave(b, &rect(x0, x1, z0, z1), HIGH, &cut(Style::Ashlar, 4, vec![]));
    }
    pave(b, &rect(-105.85, -88., -46.4, CHASM[1] - 0.55), HIGH, &cut(Style::Flagstone, 5, vec![]));
    pave(b, &rect(-109.95, -88.55, CHASM[0] + 0.55, 18.3), HIGH, &cut(Style::Flagstone, 6, vec![Plan::disc(TOWER, tower::RADII[0] - 0.4), rect(-112., -106.9, -14., -12.5)]));
    // The stair behind the gate, between walls that carry the floor above.
    stairway(b, vec3(STAIR_X, MIDDLE, STAIR[0] - 0.2), vec3(STAIR_X, HIGH, STAIR[1]), 2.6, &Stairs::new(Cheek::Open, 0.35, 5));
    for s in [-1., 1.] {
        let x = STAIR_X + s * 1.66;
        let (a, c) = (vec2(x, -32.7), vec2(x, STAIR[1]));
        let (a, c) = if s < 0. { (c, a) } else { (a, c) };
        wall(b, a, c, MIDDLE, HIGH - 0.02, &Wall { thick: 0.4, top: Top::Plain, paint: Some(Paintwork { left: 0.6, ..Paintwork::RED }), seed: 28, ..Wall::default() });
    }
    stone(b, Frame3::at(vec3(STAIR_X, HIGH - 0.24, -33.95)), vec3(1.5, 0.21, 1.28), vec3(0.96, 0.92, 0.84));
}

// ---------- The square at the foot ----------
fn square(b: &mut Builder) {
    let c = vec2(-63., -27.);
    pave(b, &Plan::disc(c, 7.2), SQUARE + 0.02, &Paving { sign: Motif::Spiral, ..Paving::new(Style::Radial, 0.45, Rim::Ragged, 31) });
    // House whose roof is the way up, its back against the terrace.
    house(b, &House { stairs: Climb::Inside, doors: vec![(Side::Front, 0.)], ..House::new(vec3(-66.6, SQUARE, -38.), FRAC_PI_2, vec2(9., 7.), 1, 3) });
    // Bars of an old awning along the wall: the quick way to the same roof.
    for (k, z) in [-20.6f32, -24.6, -28.8].into_iter().enumerate() {
        let y = SQUARE + 2.6 + k as f32 * 0.85;
        bar(b, vec3(-69.7, y, z), vec3(-67.2, y, z), SQUARE);
    }
    wake(b, vec3(-57., 10., -50.), vec3(-47., 24., 24.), 510);
    stalls(b);
    for (p, kind, z) in [
        (vec3(-64.5, SQUARE, -19.5), SpawnKind::Warrior, 510),
        (vec3(-59.5, SQUARE, -33.), SpawnKind::Warrior, 510),
        (vec3(-65.5, SQUARE, -30.5), SpawnKind::Warrior, 510),
    ] {
        b.sentry(kind, p, z, Watch::Round(p + vec3(0., 0., 2.6), p - vec3(0., 0., 2.6)));
    }
    b.sentry(SpawnKind::Archer, vec3(-72.4, LOW, -25.), 510, Watch::Post(vec3(-62., SQUARE, -20.), vec3(-62., SQUARE, -33.)));
}
/// Guardians on watch are on their feet as soon as she comes near.
fn wake(b: &mut Builder, lo: Vec3, hi: Vec3, zone: u32) {
    b.trigger(Aabb::new(lo, hi), Action::Wake(zone));
}
fn stalls(b: &mut Builder) {
    for (z, seed) in [(-9., 41), (-13.4, 42)] {
        let back = vec3(-69.9, SQUARE + 2.9, z);
        let dye = if seed == 41 { Dye::Stripes(MADDER, UNDYED, 7) } else { Dye::Stripes(BLUE, UNDYED, 7) };
        b.market_awning(back, X, 3.8, 2.5, 0.5, dye);
        b.awning_posts(back, X, 3.8, 2.5, 0.5, SQUARE);
        b.solid(Mat::Wood, vec3(-69.3, SQUARE, z - 1.3), vec3(-68.5, SQUARE + 0.86, z + 1.3));
        for k in 0..3 {
            let p = vec3(-68.9, SQUARE + 0.86, z - 0.9 + 0.9 * k as f32);
            b.breakable(if k == 1 { Ware::Basket(seed as u8) } else { Ware::Urn((seed + k) as u8) }, p, k as f32, 0.9);
        }
        b.breakable(Ware::Amphora(seed as u8), vec3(-67.6, SQUARE, z + 1.9), 0.4, 1.);
    }
    low_wall(b, vec2(-60.8, -21.6), vec2(-58.4, -23.), SQUARE, 1.05, 43);
    low_wall(b, vec2(-62.6, -35.2), vec2(-60.2, -34.4), SQUARE, 1.05, 44);
    b.breakable(Ware::Crate(1), vec3(-61.3, SQUARE, -18.6), 0.3, 1.);
    b.breakable(Ware::Crate(2), vec3(-60.3, SQUARE, -18.), 0.9, 0.9);
    b.breakable(Ware::Barrel(1), vec3(-66.9, SQUARE, -18.2), 0., 1.);
    b.item(Pickup::Medkit, vec3(-68.9, SQUARE + 0.6, -16.2));
}

// ---------- First terrace ----------
fn low(b: &mut Builder) {
    for (k, z) in [-20f32, -4.].into_iter().enumerate() {
        house(b, &House { furnished: k == 0, ..House::new(vec3(-76.3, LOW, z), FRAC_PI_2, vec2(8., 6.1), 1, 4 + k as i32) });
    }
    for m in &MOUTHS {
        jaguar_head(b, m.at + X * 0.1, FRAC_PI_2, 0.95);
    }
    // Step to the roofs, for who wants to run above the wind, and the bars between them.
    low_wall(b, vec2(-73.9, -24.6), vec2(-76.5, -24.6), LOW, 1.2, 46);
    for (k, z) in [-13.9f32, -10.4].into_iter().enumerate() {
        let y = LOW + 3.6 + 2.65 + 0.1 * k as f32;
        bar(b, vec3(-77.6, y, z), vec3(-75.1, y, z), LOW);
    }
    b.item(Pickup::Medkit, vec3(-76.5, LOW + 3.6 + 0.56, -2.));
    b.gems(vec3(-76.3, LOW + 3.6, -20.), vec3(-76.3, LOW + 3.6, -17.), 3, 0.);
    // What is left of the balustrade: nothing where the mouths blow.
    for (z0, z1) in [(-45.6f32, -41.6f32), (-24.4, -20.4), (-20., -15.8), (-8.4, -4.2), (-3.8, 0.4), (8., 12.4), (13., 18.)] {
        balustrade(b, vec3(-71.1, LOW, z1), vec3(-71.1, LOW, z0), z0 as i32);
    }
    for (p, kind) in [(vec3(-75.5, LOW, -36.), SpawnKind::Warrior), (vec3(-77.5, LOW, -42.5), SpawnKind::Warrior)] {
        b.sentry(kind, p, 511, Watch::Round(p + X * 2., p - X * 1.6));
    }
    wake(b, vec3(-72., 19.5, -47.), vec3(-61., 27., -15.), 511);
    b.breakable(Ware::Amphora(3), vec3(-78.6, LOW, -33.4), 0.2, 1.1);
    b.breakable(Ware::Amphora(2), vec3(-77.4, LOW, -32.9), 1.2, 1.);
    b.breakable(Ware::Crate(3), vec3(-72.2, LOW, -40.2), 0.2, 1.);
}

// ---------- Second terrace ----------
fn middle(b: &mut Builder) {
    // Over the gap: a cornice of the wall with a stub to rest on, or the bars of a house that fell.
    let (y, [south, north]) = (MIDDLE + 2.25, GAP);
    b.shelf(vec3(HIGH_X, y, south + 0.9), vec3(HIGH_X, y, -0.3), X, false);
    b.shelf(vec3(HIGH_X, y, -1.9), vec3(HIGH_X, y, north - 0.9), X, false);
    stone(b, Frame3::at(vec3(HIGH_X + 0.62, MIDDLE - 0.3, -1.1)), vec3(0.75, 0.3, 0.95), vec3(0.97, 0.94, 0.87));
    for (k, z) in [2f32, -1.6, -5.].into_iter().enumerate() {
        let y = MIDDLE + 2.65 + 0.12 * k as f32;
        bar(b, vec3(-85., y, z), vec3(-82.3, y, z), 24.5);
    }
    b.vines(vec3(-85.6, 26.9, south - 0.32), -Z, 1.1, 2.2, true);
    b.vines(vec3(-85.6, 26.9, north + 0.32), Z, 1.1, 2.2, true);
    b.breakable(Ware::Amphora(1), vec3(-81.9, 24.5, -6.4), 0., 1.);
    b.breakable(Ware::Jar(1), vec3(-82.9, 24.5, -6.7), 0., 1.);
    b.item(Pickup::Medkit, vec3(-81.9, 25., 3.9));
    for p in [vec3(-84.5, MIDDLE, 9.), vec3(-85.5, MIDDLE, 14.5)] {
        b.sentry(SpawnKind::Warrior, p, 512, Watch::Round(p + Z * 2., p - Z * 1.6));
    }
    for (p, kind) in [(vec3(-82.8, MIDDLE, -21.), SpawnKind::Warrior), (vec3(-86., MIDDLE, -25.6), SpawnKind::Warrior), (vec3(-83.4, MIDDLE, -27.6), SpawnKind::Brute)] {
        b.sentry(kind, p, 513, Watch::Round(p + Z * 2., p - Z * 2.));
    }
    wake(b, vec3(-80., 22.5, 6.), vec3(-70., 29., 19.), 512);
    wake(b, vec3(-88., 28.5, 5.5), vec3(-80., 33., 18.), 513);
    for (z0, z1) in [(7.8f32, 12.2f32), (15.8, 18.2)] {
        balustrade(b, vec3(-80.55, MIDDLE, z1), vec3(-80.55, MIDDLE, z0), z0 as i32);
    }
    low_wall(b, vec2(-83.4, -13.), vec2(-81.6, -13.), MIDDLE, 1.05, 51);
    low_wall(b, vec2(-87.2, -22.4), vec2(-85., -22.4), MIDDLE, 1.05, 52);
    low_wall(b, vec2(-84.2, 11.6), vec2(-82.2, 11.6), MIDDLE, 1.05, 53);
    // The gate that the second sail hauls up.
    let mut m = Model::new();
    grille(&mut m, 1.28, 1.72);
    heights::moving(b, m, vec3(STAIR_X, MIDDLE + 1.72, -32.3), vec3(1.28, 1.72, 0.09), Quat::IDENTITY, Y * 3.3, Outlet);
}
/// Grating of dark wood with studs of bronze, around its middle.
pub(super) fn grille(m: &mut Model, w: f32, h: f32) {
    let g = buf(m, Mat::Wood);
    g.tint = vec3(0.62, 0.46, 0.38);
    let n = (w / 0.24).round() as i32;
    for k in -n..=n {
        g.bevel_box(Frame3::at(X * (k as f32 * w / (n as f32 + 0.3))), vec3(0.055, h, 0.05), 0.012);
    }
    let rows = (h / 0.45).round() as i32;
    for k in -rows..=rows {
        let y = k as f32 * (h - 0.1) / rows as f32;
        g.bevel_box(Frame3::at(vec3(0., y, 0.05)), vec3(w, 0.06, 0.035), 0.012);
    }
    g.tint = Vec3::ONE;
    let g = buf(m, Mat::Gold);
    for k in -rows..=rows {
        for s in [-0.66, 0., 0.66] {
            g.bevel_box(Frame3::at(vec3(w * s, k as f32 * (h - 0.1) / rows as f32, 0.1)), vec3(0.045, 0.045, 0.03), 0.02);
        }
    }
}

// ---------- Third terrace ----------
/// Stumps of the colonnade that stood in the chasm.
const STUMPS: [Vec2; 4] = [vec2(-96.4, -27.2), vec2(-97.2, -23.7), vec2(-96.2, -20.3), vec2(-96.9, -16.8)];
fn high(b: &mut Builder) {
    for (k, p) in STUMPS.into_iter().enumerate() {
        round_pillar(b, vec3(p.x, MIDDLE, p.y), 0.62, HIGH - MIDDLE + 0.1 * (k % 2) as f32, false, 60 + k as i32);
    }
    // Two that are higher give shelter from the mouths.
    for (x, z) in [(-102.3, -24.), (-91.5, -27.4)] {
        round_pillar(b, vec3(x, MIDDLE, z), 0.62, 7.4, true, x as i32);
    }
    fallen_pillar(b, vec3(-92., MIDDLE - 0.05, -18.), 0.5, 0.55, 5, 62);
    rubble(b, vec3(-100.5, MIDDLE - 0.05, -17.5), 1.8, 63);
    b.vines(vec3(-102.6, 31.45, CHASM[1] + 0.32), Z, 1.3, 2.4, true);
    b.vines(vec3(-91.6, 31.45, CHASM[0] - 0.32), -Z, 1.3, 2.4, true);
    for p in [vec3(-94., MIDDLE, -23.), vec3(-99.5, MIDDLE, -20.), vec3(-103., MIDDLE, -16.)] {
        b.spawn(SpawnKind::Cub, p, 0., 514);
    }
    b.trigger(Aabb::new(vec3(-106., 28., -30.4), vec3(-89., 31.2, -13.6)), Action::Wake(514));
    for (p, kind) in [(vec3(-95., HIGH, -8.), SpawnKind::Warrior), (vec3(-101., HIGH, -6.5), SpawnKind::Warrior), (vec3(-91., HIGH, -5.), SpawnKind::Warrior)] {
        b.sentry(kind, p, 515, Watch::Round(p + X * 2., p - X * 2.));
    }
    wake(b, vec3(-106., 33.5, -47.), vec3(-88., 38., -31.), 515);
    b.sentry(SpawnKind::Brute, vec3(-104.5, HIGH, -8.), 515, Watch::Post(vec3(-97., HIGH, -14.), vec3(-92., HIGH, -14.)));
    low_wall(b, vec2(-97.4, -10.6), vec2(-94.6, -10.6), HIGH, 1.05, 64);
    low_wall(b, vec2(-91.4, -9.), vec2(-89.6, -9.8), HIGH, 1.05, 65);
    for (z0, z1) in [(-12., -6.), (-5.6, 0.4), (0.8, 6.8), (7.2, 13.2)] {
        balustrade(b, vec3(-88.7, HIGH, z1), vec3(-88.7, HIGH, z0), z0 as i32);
    }
    b.item(Pickup::Medkit, vec3(-108., HIGH + 0.56, 16.));
}

// ---------- Sails ----------
/// One panel of a sail, hanging down from the origin, with the batten at its lower edge.
fn panel(b: &mut Builder, w: f32, h: f32) -> Piece {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Cloth);
    let strips = 9;
    for side in [1f32, -1.] {
        for k in 0..strips {
            let (u0, u1) = (k as f32 / strips as f32, (k as f32 + 1.) / strips as f32);
            g.tint = if k % 2 == 0 { MADDER } else { UNDYED };
            g.surface(2, 3, |u, v| {
                let u = u0 + (u1 - u0) * u;
                let x = (u - 0.5) * w * side;
                let belly = 0.16 * (PI * v).sin() * (PI * u).sin().powf(0.4);
                vec3(x, -v * h, belly + side * 0.004)
            });
        }
    }
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.8, 0.62, 0.48);
    g.tube(&[vec3(-w * 0.5 - 0.1, -h, 0.), vec3(w * 0.5 + 0.1, -h, 0.)], 0.04, 0.04, 6);
    Piece::shown(b, m)
}
/// Spar at the foot of the sail.
fn roll(b: &mut Builder, w: f32) -> Piece {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.74, 0.56, 0.44);
    g.tube(&[vec3(-w * 0.5 - 0.15, -0.05, 0.), vec3(w * 0.5 + 0.15, -0.05, 0.)], 0.085, 0.085, 8);
    Piece::shown(b, m)
}
/// The two masts and the yard, and the red knot that the hook can pull.
fn mast(b: &mut Builder, k: usize) {
    let (at, yaw, w, _) = SAILS[k];
    let side = Quat::from_rotation_y(yaw) * X;
    let foot = if k == 0 { LOW } else { HIGH };
    for s in [-1., 1.] {
        let p = at + side * (s * (w * 0.5 + 0.34));
        beam(b, p.with_y(foot - 0.3), p + Y * 0.7, 0.14);
        let g = b.buf(Mat::Gold, p);
        g.lathe(Frame3::at(p + Y * 0.7), &[(0.2, 0.), (0.24, 0.08), (0.1, 0.16), (0.15, 0.3), (0., 0.5)], 10, true);
    }
    let (a, c) = (at - side * (w * 0.5 + 0.7), at + side * (w * 0.5 + 0.7));
    beam(b, a + Y * 0.02, c + Y * 0.02, 0.1);
    // The cord that holds it furled: from the masthead over the knot to a cleat.
    let head = if k == 0 { at - side * (w * 0.5 + 0.34) * -1. } else { at - side * (w * 0.5 + 0.34) };
    let cleat = if k == 0 { vec3(-71.75, LOW, 2.3) } else { vec3(-85.3, MIDDLE, -29.2) };
    stone(b, Frame3::at(cleat + Y * 0.3), vec3(0.2, 0.34, 0.2), vec3(0.95, 0.9, 0.82));
    let g = b.buf(Mat::Wood, KNOTS[k]);
    g.tint = vec3(0.86, 0.72, 0.5);
    g.tube(&[head + Y * 0.4, KNOTS[k], cleat + Y * 0.62], 0.03, 0.03, 6);
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Gold, KNOTS[k]);
    g.tube(&[KNOTS[k] - side * 0.14, KNOTS[k] + side * 0.14], 0.12, 0.12, 10);
    let g = b.buf(Mat::Cloth, KNOTS[k]);
    g.tint = MADDER;
    g.lathe(Frame3 { at: KNOTS[k], rot: Quat::from_rotation_x(PI) }, &[(0., -0.2), (0.17, -0.08), (0.19, 0.04), (0.1, 0.16), (0.14, 0.3), (0.2, 0.85), (0., 0.86)], 9, true);
    g.tint = Vec3::ONE;
}
/// The lift: a case of planks that rises out of its kerb beside the wall.
fn lift(b: &mut Builder) -> Piece {
    let mut m = Model::new();
    let (h, deep) = (1.2, MIDDLE - LOW);
    let g = buf(&mut m, Mat::Wood);
    g.tint = vec3(0.86, 0.7, 0.55);
    for k in 0..6 {
        g.bevel_box(Frame3::at(vec3(-h + h / 6. + k as f32 * h / 3., -0.07, 0.)), vec3(h / 6. - 0.012, 0.07, h), 0.02);
    }
    g.tint = vec3(0.62, 0.46, 0.38);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1f32, 1f32)] {
        g.bevel_box(Frame3::at(vec3(x * (h - 0.14), -deep * 0.5 - 0.2, z * (h - 0.14))), vec3(0.09, deep * 0.5 + 0.1, 0.09), 0.02);
    }
    for k in 0..5 {
        let y = -0.35 - k as f32 * deep / 4.6;
        for s in [-1., 1.] {
            g.bevel_box(Frame3::at(vec3(0., y, s * (h - 0.1))), vec3(h - 0.1, 0.07, 0.04), 0.015);
            g.bevel_box(Frame3::at(vec3(s * (h - 0.1), y, 0.)), vec3(0.04, 0.07, h - 0.1), 0.015);
        }
    }
    g.tint = Vec3::ONE;
    let g = buf(&mut m, Mat::Cloth);
    g.tint = SAFFRON;
    g.bevel_box(Frame3::at(vec3(0., -deep * 0.5 - 0.3, 0.)), vec3(h - 0.16, deep * 0.5 + 0.1, h - 0.16), 0.02);
    g.tint = Vec3::ONE;
    let mut hull = Buf::default();
    hull.bevel_box(Frame3::at(vec3(0., -deep * 0.5 - 0.1, 0.)), vec3(h, deep * 0.5 + 0.1, h), 0.);
    let col = b.mesh_hull(&hull, Surface::Wood);
    let model = b.model(m);
    // Kerb around it, and the two rails it runs on.
    for (p, half) in [(vec3(0., 0., 1.42), vec3(1.6, 0.14, 0.18)), (vec3(0., 0., -1.42), vec3(1.6, 0.14, 0.18))] {
        stone(b, Frame3::at(LIFT.with_y(LOW) + p), half, vec3(0.95, 0.92, 0.85));
    }
    for s in [-1., 1.] {
        let p = LIFT + vec3(-1.34, 0., s * 1.5);
        beam(b, p.with_y(LOW - 0.2), p.with_y(MIDDLE + 3.2), 0.12);
    }
    beam(b, vec3(LIFT.x - 1.34, MIDDLE + 3.1, LIFT.z - 1.9), vec3(LIFT.x - 1.34, MIDDLE + 3.1, LIFT.z + 1.9), 0.12);
    Piece { model: Some(model), col: Some(col) }
}
fn chimes(b: &mut Builder) {
    for m in &MOUTHS {
        for s in [-1., 1.] {
            b.chimes(m.at + vec3(0.5, 1.9, s * 2.6), 0.5);
        }
    }
}
/// The wind of the mouths: streaks and leaves that it takes along.
pub(super) fn air(frame: &mut Frame, f: &Keys) {
    let t = frame.time;
    for (n, m) in MOUTHS.iter().enumerate().filter(|(_, m)| m.open(f) && m.at.distance(frame.camera.eye) < 46.) {
        for k in 0..22 {
            let h = |s: i32| hash(k, n as i32, s);
            let life = (t * (0.75 + 0.5 * h(1)) + h(2)).fract();
            let force = breath(t - life * 0.7 + m.phase);
            if force < 0.05 {
                continue;
            }
            let spread = 0.35 + 0.65 * life;
            let p = m.at + vec3(life * m.long, (h(3) - 0.62) * 2.6 * spread, (h(4) - 0.5) * 2. * m.half * spread);
            let leaf = k % 3 == 0;
            let alpha = force * (life * 8.).min(1.) * (1. - life) * if leaf { 1. } else { 0.5 };
            frame.particles.push(Particle {
                pos: p + Y * (t * 6. + h(5) * TAU).sin() * 0.12,
                size: if leaf { 0.07 } else { 0.035 },
                rot: t * 7. + h(6) * TAU,
                color: if leaf { vec3(0.86, 0.72, 0.3) } else { vec3(0.95, 1., 1.) }.extend(alpha),
                sprite: if leaf { Sprite::Leaf } else { Sprite::Soft },
                additive: !leaf,
                stretch: if leaf { Vec3::ZERO } else { X * 1.3 },
            });
        }
    }
}
