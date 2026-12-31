//! Four processional roads. Distances below are measured from the last
//! bend. The last guard post releases the short staircase for return trips.
use super::*;
use crate::world::{SpawnKind, Watch};

#[derive(Clone, Copy, PartialEq)]
enum District {
    Wadi,
    Lotus,
    Cistern,
    Pyramid,
}
use District::*;

enum Work {
    Steps(f32, f32, f32), // start, run, rise
    Arch(f32),            // grapple over a dry trench
    Causeway(f32),        // broken landings
    ScalesBridge(f32),
    Dive(f32), // submerged lintel
    Post(f32, u32, Flag),
    Refuge(f32),
}
use Work::*;

pub(super) fn build(b: &mut Builder) {
    // A previous edition's saves can already be on the far side.
    b.level.rules.joins.extend([
        (vec![WadiWon], SphinxWon),
        (vec![DartTwo], LotusWon),
        (vec![SouthLotus, NorthLotus], ZenithWon),
        (vec![Drain], BasinWon),
        (vec![Lid], TerraceWon),
        (vec![DartOne], SphinxWon),
        (vec![Shadow], ZenithWon),
        (vec![Lid], FloodWon),
        (vec![Oar], PyramidWon),
    ]);
    road(
        b,
        Wadi,
        vec3(-14., 0., 34.),
        3.,
        2.5,
        &[
            (-58., 34., &[Steps(10., 20., 6.)]),
            (-58., -76., &[Causeway(26.), Arch(75.)]),
            (-192., -76., &[Post(23., 1, WadiWon), Steps(58., 32., 12.), Causeway(98.)]),
            (-192., 58., &[Refuge(14.), Arch(40.), Steps(62., 48., -15.)]),
            (-11., 58., &[Causeway(25.), Arch(85.), Post(132., 3, SphinxWon)]),
        ],
    );
    road(
        b,
        Lotus,
        vec3(22.5, 3., 86.),
        2.5,
        2.5,
        &[
            (22.5, 124., &[Steps(7., 18., 7.)]),
            (-111., 124., &[Arch(23.), Steps(42., 26., 10.), Post(89., 5, LotusWon)]),
            (-111., 246., &[Causeway(18.), Refuge(57.), Steps(66., 26., 10.)]),
            (44.5, 246., &[Arch(24.), ScalesBridge(48.), Arch(103.), Refuge(135.)]),
            (44.5, 86., &[Steps(12., 40., -14.), Arch(69.), Steps(83., 20., -8.), Post(119., 7, ZenithWon)]),
        ],
    );
    road(
        b,
        Cistern,
        vec3(79.5, 0., 26.),
        2.5,
        2.,
        &[
            (79.5, -35., &[Dive(14.)]),
            (35., -35., &[Steps(11., 20., 5.)]),
            (35., -157., &[Arch(27.), Post(66., 9, BasinWon)]),
            (187., -157., &[Causeway(18.), Steps(54., 22., -5.), Refuge(86.), Dive(103.)]),
            (187., 43., &[Steps(14., 30., 11.), Arch(63.), Causeway(89.), Steps(140., 30., -11.)]),
            (85., 43., &[Dive(10.), Post(56., 11, FloodWon)]),
        ],
    );
    road(
        b,
        Pyramid,
        vec3(86., 3., 82.),
        2.,
        3.,
        &[
            (150., 82., &[Steps(10., 36., 12.)]),
            (150., 64., &[]),
            (270., 64., &[Causeway(16.), Post(67., 13, TerraceWon)]),
            (270., 230., &[Steps(11., 38., 15.), Arch(71.), Steps(94., 44., 16.)]),
            (110., 230., &[Refuge(13.), Causeway(29.), Arch(86.), Steps(101., 40., -18.)]),
            (110., 94., &[Steps(10., 46., -23.), Post(83., 15, PyramidWon)]),
            (86., 94., &[]),
        ],
    );
    // Broad stepped tomb under the summit walk. The terraces face the
    // afternoon sun and the gilded tip can be seen from the lower road.
    for i in 0..12 {
        let r = 64. - i as f32 * 4.9;
        let p = vec3(190., i as f32 * 6.5, 150.);
        b.show(if i == 11 { Mat::Gold } else { Mat::Stone }, p - vec3(r, 0.2, r), p + vec3(r, 6.5, r));
    }
    disk(b, vec3(190., 74., 160.3), Z, 3.);
    let crown = vec3(190., 78., 150.);
    b.buf(Mat::Gold, crown).lathe(Frame3::yaw(crown, PI / 4.), &[(14.2, 0.), (0., 14.)], 4, false);
}

fn floor(b: &mut Builder, a: Vec3, c: Vec3) {
    let (lo, hi) = (a.min(c), a.max(c));
    tile(b, (lo.x, hi.x), (lo.z, hi.z), a.y);
}

fn side_wall(b: &mut Builder, a: Vec3, c: Vec3, out: Vec3, top: f32, area: District) {
    let end = c + out * 1.2;
    let (lo, hi) = (a.min(end).with_y(-11.), a.max(end).with_y(top));
    let mat = match area {
        Wadi => Mat::Rock,
        Cistern => Mat::StoneDeep,
        _ => Mat::Stone,
    };
    // Open the summit wall onto the stepped tomb. Each narrow upright
    // is solid, with enough sky between the bars to see the terraces below.
    if area == Pyramid && a.z == 224. && out == -Z && (c.x - a.x).abs() > 100. {
        b.solid(mat, lo, hi.with_y(46.44));
        b.solid(mat, lo.with_y(50.82), hi);
        let count = ((hi.x - lo.x) / 0.54).ceil() as usize;
        for i in 0..count {
            let x = lo.x + (hi.x - lo.x) * (i as f32 + 0.5) / count as f32;
            let r = if i % 12 == 0 { 0.16 } else { 0.041 };
            b.solid(Mat::Gold, vec3(x - r, 46.38, 223.68), vec3(x + r, 50.86, 223.97));
        }
        return;
    }
    b.solid(mat, lo, hi);
    if area != Wadi {
        let edge = out.abs() * 0.075 - Y.cross(out).abs() * 0.16;
        let color = match area {
            Lotus => JADE,
            Pyramid => CLAY,
            _ => LAPIS,
        };
        tint(b, (lo + hi).with_y(2. * top - 1.6) * 0.5, ((hi - lo) * 0.5).with_y(0.3) + edge, color);
    }
}

fn road(b: &mut Builder, area: District, mut p: Vec3, entry: f32, exit: f32, plan: &[(f32, f32, &[Work])]) {
    for (i, &(x, z, works)) in plan.iter().enumerate() {
        let d = vec3(x - p.x, 0., z - p.z);
        let dir = d.normalize();
        let side = Y.cross(dir);
        let start = if i == 0 { 0. } else { 6. };
        let last = i + 1 == plan.len();
        let end = d.length() - if last { 0. } else { 6. };
        let high = works.iter().fold(p.y, |y, w| if let Steps(_, _, dy) = w { y + dy.max(0.) } else { y });
        let top = high + if area == Pyramid { 7. } else { 11.5 };
        for sign in [-1., 1.] {
            let n = side * sign;
            let rim = |b: &mut Builder, a: f32, c: f32| {
                let height = if area == Pyramid && n.dot(vec3(190., 0., 150.) - p) > 0. {
                    high + 5.4
                } else {
                    top
                };
                side_wall(
                    b,
                    p + dir * (a - 0.17) + n * 6.,
                    p + dir * (c + 0.17) + n * 6.,
                    n,
                    height + n.x.abs() * 0.19,
                    area,
                );
            };
            // Cut side courts into the rock. The second watch faces the
            // opposite way across the avenue from the first one.
            if let Some((a, zone)) = works.iter().find_map(|w| match w {
                Post(a, zone, _) => Some((*a, *zone)),
                _ => None,
            }) {
                let forward = zone % 4 == 1;
                let deep = forward == (sign > 0.);
                let width = if deep { 12.5 } else { 9. };
                let at = p + dir * (a + 1.);
                let y = works.iter().fold(p.y, |y, w| match w {
                    Steps(t, _, dy) if *t < a => y + dy,
                    _ => y,
                });
                rim(b, start, a + 1.);
                rim(b, a + 22., end);
                floor(b, (at + n * 6.).with_y(y), (at + n * width + dir * 21.).with_y(y));
                side_wall(b, at + n * width - dir * 0.18, at + n * width + dir * 21.18, n, y + 12.7, area);
                side_wall(b, at + n * 5.72, at + n * (width + 0.22), -dir, y + 10.2, area);
                side_wall(b, at + n * 5.72 + dir * 21., at + n * (width + 0.22) + dir * 21., dir, y + 10.2, area);
                let middle = (at + n * (width - 0.11) + dir * 10.5).with_y(y);
                if deep {
                    art::mural(b, middle + Y * 1.2, -n);
                    b.item(Pickup::Medkit, middle - n * 2. + Y * 0.55);
                } else {
                    disk(b, middle + Y * 5., -n, 2.);
                }
            } else {
                rim(b, start, end);
            }
            if i == 0 {
                side_wall(b, p + n * entry + dir * 0.12, p + n * 6.08 + dir * 0.12, dir, top - 0.24, area);
            }
            if last {
                side_wall(b, p + d + n * exit - dir * 0.12, p + d + n * 6.08 - dir * 0.12, -dir, top - 0.24, area);
            }
        }
        let mut cursor = start;
        let lane = |b: &mut Builder, p: Vec3, a: f32, c: f32| {
            if c > a {
                floor(b, p + dir * a - side * 6., p + dir * c + side * 6.);
            }
        };
        for work in works {
            let (a, len) = match *work {
                Steps(a, len, _) => (a, len),
                Arch(mid) => (mid - 5., 10.),
                ScalesBridge(a) | Causeway(a) => (a, 26.),
                Dive(a) => (a, 24.),
                Post(a, _, _) => (a, 26.),
                Refuge(a) => (a, 0.),
            };
            assert!(a >= cursor && a + len <= end, "road at {p}: {cursor}..{a}+{len}..{end}");
            lane(b, p, cursor, a);
            let at = p + dir * a;
            match *work {
                Steps(_, _, dy) => {
                    stair(b, at, at + dir * len + Y * dy, 12.);
                    p.y += dy;
                }
                Arch(_) => crossing(b, at, dir, side),
                Causeway(_) => broken(b, at, dir, side, area),
                ScalesBridge(_) => scales_bridge(b, at, dir, side),
                Dive(_) => siphon(b, at, dir, side),
                Post(_, zone, won) => {
                    lane(b, p, a, a + len);
                    if zone == 9 { b.footprints.pop(); }
                    guard(b, at, dir, side, zone, won);
                }
                Refuge(_) => camp(b, at, dir, None),
            }
            cursor = a + len;
        }
        lane(b, p, cursor, end);
        scenery(b, area, p + dir * start, dir, side, end - start, top, works, start);
        p += d;
        if !last {
            floor(b, p - vec3(6., 0., 6.), p + vec3(6., 0., 6.));
            let next = vec3(plan[i + 1].0 - x, 0., plan[i + 1].1 - z).normalize();
            for n in [dir, -next] {
                let across = Y.cross(n);
                side_wall(b, p + n * 6.07 - across * 6.14, p + n * 6.07 + across * 6.14, n, p.y + 10., area);
            }
            disk(b, p + dir * 5.88 + Y * 4., -dir, 1.35);
            b.gems(p + Y * 0.55, p + next * 5. + Y * 0.55, 3, 0.);
            b.leg(Move::Walk, p - dir * 3., p);
        }
    }
}

fn crossing(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3) {
    let mid = p + d * 5.;
    // Return steps occupy one bank only. A miss leaves the far wall 4m high.
    floor(b, p - s * 6. - Y * 4., p + d * 10. + s * 3. - Y * 4.);
    stair(b, p + s * 4.5, p + d * 7. + s * 4.5 - Y * 4., 3.);
    floor(b, p + d * 7. + s * 3. - Y * 4., p + d * 10. + s * 6. - Y * 4.);
    let anchor = mid + Y * 9.3;
    rod(b, anchor - s * 6., anchor + s * 6., 0.32, INK);
    b.grapple_facing(mid + Y * 7.7, 5.5, anchor, d);
    // A ledge between two crossings can only return to its own takeoff.
    b.leg(Move::Walk, p - d * 2., p - d * 0.3);
    b.leg(Move::Swing, p - d * 0.3, p + d * 10.4);
    for t in [0., 10.] {
        let at = p + d * t;
        stud(b, at - Y * 0.22, if t == 0. { d } else { -d }, 0.18);
    }
    b.item(Pickup::Gem, p + d * 8. + s * 4.5 - Y * 3.45);
}

// Staggered remnants of the funeral way. The low sand bed leads back
// under the first jump, to a flight cut into the right bank.
fn broken(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3, area: District) {
    floor(b, p - s * 6. - Y * 4., p + d * 26. + s * 6. - Y * 4.);
    stair(b, p + s * 4.7, p + d * 7. + s * 4.7 - Y * 4., 2.6);
    for (a, c, l, r) in [(2.6, 9., -5., 1.), (11.6, 17., -1., 5.), (19.6, 23.4, -4., 1.)] {
        let height = match area {
            Lotus => {
                if a < 10. {
                    0.45
                } else if a < 18. {
                    0.9
                } else {
                    0.48
                }
            }
            Pyramid => {
                if a < 10. {
                    -0.36
                } else if a < 18. {
                    -0.81
                } else {
                    -0.41
                }
            }
            _ => 0.,
        };
        let u = p + d * a + s * l + Y * height;
        let v = p + d * c + s * r + Y * height;
        b.solid(Mat::Marble, u.min(v) - Y * 4.1, u.max(v));
        let m = (u + v) * 0.5;
        let half = (u - v).abs() * 0.5;
        tint(b, m - Y * 0.35, half + vec3(0.053, 0.085, 0.053), LAPIS);
        b.item(Pickup::Gem, m + Y * 0.55);
    }
}

fn siphon(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3) {
    let a = p - s * 6.;
    let c = p + d * 24. + s * 6.;
    let lo = a.min(c) - Y * 6.7;
    let hi = a.max(c) - Y * 0.38;
    floor(b, a - Y * 6.7, c - Y * 6.7);
    b.water_rect(vec2(lo.x, lo.z), vec2(hi.x, hi.z), hi.y, 6.32);
    b.level.pools.push(Aabb::new(lo - Y * 0.15, hi));
    for t in [6., 17.] {
        let at = p + d * t;
        let half = s.abs() * 6. + d.abs() * 0.75;
        b.solid(Mat::StoneDeep, at - half - Y * 2.95, at + half + Y * 9.);
        disk(b, at - d * 0.82 + Y * 1.6, -d, 1.15);
        tint(b, at - d * 0.78 - Y * 2.85, s.abs() * 4. + d.abs() * 0.11 + Y * 0.12, JADE);
        lamp(b, at - d - Y * 4.3, vec3(0.46, 2., 2.6), 7.);
        b.item(Pickup::Gem, at - Y * 5.);
    }
    for sign in [-1., 1.] {
        let q = p + d * 12. + s * sign * 4.;
        palm(b, q - Y * 6.7, 14.);
    }
    b.level.shafts.push((p + d * 9. + Y * 9., p + d * 12. - Y * 5., 2.6));
}

// Both lily pads lock down. Each carries its own half of the bridge,
// with a permanent low path to the stairs if Kaia tests one alone.
pub(super) const PADS: [Vec3; 2] = [vec3(-67., 30., 242.4), vec3(-67., 30., 249.6)];
// J releases the lintel, K seats both halves of the socket, N and the
// terrace each lower the return stair from its far side. Save names remain
// stable, including the old combat unlocks.
pub(super) const TREADLES: [(Vec3, Flag); 5] = [
    (PADS[0], SouthLotus), (PADS[1], NorthLotus),
    (vec3(-93., 6., -79.6), WadiWon),
    (vec3(119., 0., 46.6), FloodWon),
    (vec3(113.6, 5., 136.), PyramidWon),
];
pub(super) const WEIGHTS: [Flag; 2] = [SouthLotus, NorthLotus];
fn scales_bridge(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3) {
    floor(b, p - s * 6. - Y * 4., p + d * 26. + s * 6. - Y * 4.);
    stair(b, p + s * 4.7, p + d * 7. + s * 4.7 - Y * 4., 2.6);
    for (i, flag) in WEIGHTS.into_iter().enumerate() {
        let pad = PADS[i];
        let color = if i == 0 { JADE } else { CLAY };
        let half = vec3(1.36, 0.1, 1.3);
        slab(b, pad + Y * 0.08, half, -Y * 0.15, flag);
        let edge = pad + X * 3.8;
        for k in 0..=i {
            stud(b, edge + Y * 0.023 + Z * (k as f32 - 0.5 * i as f32) * 0.54, Y, 0.21);
        }
        tint(b, pad + X * 2.43 + Y * 0.021, vec3(1.04, 0.02, 0.09), color);
        let mid = p + d * (6.5 + 13. * i as f32);
        let top = mid + Y * 8.7;
        rod(b, top - s * 6., top + s * 6., 0.23, color);
        for sign in [-1., 1.] {
            let at = top + s * sign * 2.15;
            rod(b, at, at - Y * 12.6, 0.087, color);
            b.hull(at - vec3(0.09, 12.6, 0.09), at + vec3(0.09, 0., 0.09), Surface::Wood);
        }
        disk(b, top - d * 0.31, -d, 0.86);
        slab(b, mid - Y * 4.3, vec3(6.40, 0.31, 2.45), Y * 3.99, flag);
    }
}

fn guard(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3, zone: u32, won: Flag) {
    camp(b, p - d * 4., d, None);
    b.item(Pickup::Medkit, p - d * 2. + Y * 0.6);
    let gate = p + d * 25.;
    for sign in [-1., 1.] {
        let a = gate + s * sign * 2.5 - d * 0.8;
        let c = gate + s * sign * 6. + d * 0.8;
        b.solid(Mat::Stone, a.min(c) - Y * 0.4, a.max(c) + Y * 10.);
        palm(b, gate + s * sign * 3.4 - d * 1.6, 8.);
        let wing = if (zone % 4 == 1) == (sign > 0.) { 1. } else { -1. };
        let cover = p + d * (7. + wing * 2.5) + s * sign * (3.4 + wing * 0.6);
        match zone {
            1 | 3 => {
                let rock = cover.with_y(p.y);
                let h = if zone == 1 { 1.35 } else { 3.1 + wing };
                let mut g = super::super::shapes::Buf::default();
                g.lathe(Frame3::at(rock), &[(1.5, 0.), (1.3, h * 0.73), (0.9, h), (0., h)], 7, false);
                b.mesh_hull(&g, Surface::Stone);
                b.buf(Mat::Rock, rock).append(&g, Mat4::IDENTITY);
            }
            5 | 7 => {
                for k in 0..if zone == 5 { 3 } else { 2 } {
                    let foot = cover + d * (k as f32 * 5.) + s * sign * (k as f32 * 1.6);
                    palm(b, foot, if zone == 5 { 11. } else { 5. + 3. * k as f32 });
                }
            }
            9 if sign > 0. => {},
            9 | 11 => {
                let half = s.abs() * 1.55 + d.abs() * 0.8;
                b.solid(Mat::StoneDeep, cover - half, cover + half + Y * 1.23);
                let c = cover + Y * 1.3;
                tint(b, c, half + Y * 0.07, JADE);
                lamp(b, c + Y * 0.25, vec3(0.26, 1.8, 2.2), 5.);
                if zone == 11 {
                    palm(b, p + s * sign * 5. + d * 15., 9.);
                }
            }
            _ => {
                let height = if zone == 15 { 8. } else { 3. };
                b.solid(Mat::Marble, cover - vec3(0.74, 0., 0.74), cover + vec3(0.74, height, 0.74));
                b.buf(Mat::Gold, cover)
                    .lathe(Frame3::yaw(cover + Y * height, PI / 4.), &[(1.04, 0.), (0., 1.44)], 4, false);
                disk(b, cover - d * 0.79 + Y * 2., -d, 0.53);
            }
        }
    }
    door(b, gate, d.z != 0., 5., 7., won);
    disk(b, gate + Y * 8.4 - d * 0.92, -d, 1.3);
    if let Some(&(pad, _)) = TREADLES.iter().find(|(_, flag)| *flag == won) {
        debug_assert!((pad.y - p.y).abs() < 0.01);
        slab(b, pad + Y * 0.08, vec3(1.36, 0.1, 1.3), -Y * 0.15, won);
        let axle = pad + Y * 7.;
        rod(b, pad + s * 1.55, axle + s * 1.55, 0.074, INK);
        rod(b, axle + s * 1.55, gate + Y * 7., 0.075, INK);
    }
    // Dry coping or cover under the papyrus. The sentry can be avoided,
    // and neither it nor the optional court encounter powers a gate.
    if zone == 9 {
        for k in 0..3 {
            let at=p+d*(5.+6.*k as f32)+s*3.25;
            let bed=Island { discs:vec![(at+Y*0.16,3.45)], thickets:vec![(vec2(at.x,at.z),2.1)],
                bumps:0.05, depth:0.7, grass:0.65, seed:26.+k as f32 * 3.,..Default::default() };
            super::super::cliffs::finish_island(b,&bed,0);
        }
        let a=p+d*17.-s*2.;
        b.sentry(SpawnKind::Sentinel,a,zone,Watch::Round(a,p+d*8.-s*2.));
        b.trigger(Aabb::new(p-s*6.-Y,p+s*6.+d*24.+Y*7.), Action::Wake(zone));
    }
}

fn scenery(b: &mut Builder, area: District, p: Vec3, d: Vec3, s: Vec3, len: f32, top: f32, works: &[Work], start: f32) {
    let count = (len / 10.) as usize;
    for k in 0..count {
        let q = p + d * ((k as f32 + 0.5) * len / count as f32);
        let offset = (q - p).dot(d) + start;
        if works.iter().any(|w| matches!(w,Post(a,_,_) if (offset-a-11.).abs()<14.)) {
            continue;
        }
        for sign in [-1., 1.] {
            let n = s * sign;
            let at = q + n * 5.96;
            let wave = (at.x * 0.09 + at.z * 0.17).sin();
            match area {
                Wadi => {
                    // Recess the cliffs along the stair and around the
                    // broken piers. The return path runs at bed height.
                    let bank = works.iter().any(|work| match work {
                        Arch(mid) => sign > 0. && (offset - mid).abs() < 11.,
                        Causeway(a) => (offset - a - 13.).abs() < 19.,
                        _ => false,
                    });
                    let setback = if bank {3.96} else {1.2 + 0.8 * wave};
                    let base = at + n * setback - Y * (at.y + 7.);
                    let h = top + 10. + wave * 3.;
                    let mut rock = super::super::shapes::Buf::default();
                    rock.lathe(
                        Frame3::at(base),
                        &[(4., 0.), (3.6, h * 0.56), (3.8, h * 0.6), (2.7, h * 0.93), (2.3, h), (0., h)],
                        8,
                        false,
                    );
                    let id = b.mesh_hull(&rock, Surface::Stone);
                    b.level.slopes.push(id);
                    b.buf(Mat::Rock, base).append(&rock, Mat4::IDENTITY);
                }
                Lotus => {
                    palm(b, at.with_y(-7.), top + 8.);
                    let stripe = at - n * 0.73;
                    for h in [top - 5., top - 9., top - 13., top - 17.] {
                        let g = b.buf(Mat::Gold, stripe);
                        g.cylinder(Frame3::at(at.with_y(h)), 0.72, 0.72, 0.14, 16);
                    }
                }
                Cistern => {
                    for y in [top - 4., top - 3.4] {
                        tint(b, at.with_y(y), d.abs() * 3.8 + n.abs() * 0.1 + Y * 0.11, JADE);
                    }
                    if k % 2 == 0 {
                        stud(b, at.with_y(top - 5.4), -n, 0.54);
                    }
                }
                Pyramid => {
                    let rim = if n.dot(vec3(190., 0., 150.) - q) > 0. { top - 1.6 } else { top };
                    let apex = at.with_y(rim);
                    b.buf(Mat::Gold, apex)
                        .lathe(Frame3::yaw(apex, PI / 4.), &[(0.93, -0.5), (0.85, 1.), (0., 3. + wave)], 4, false);
                    if at.z > 223.9 && at.z < 224.1 && n == -Z {
                        continue;
                    }
                    for j in 0..4 {
                        tint(
                            b,
                            apex - Y * (1.6 + j as f32 * 0.36),
                            d.abs() * (1.5 - j as f32 * 0.26) + n.abs() * 0.1 + Y * 0.105,
                            BRASS,
                        );
                    }
                }
            }
        }
        if area == Lotus || area == Cistern && k % 3 != 1 {
            let half = s.abs() * 6.1 + d.abs() * if area == Lotus { 0.83 } else { 4.8 };
            let beam = q.with_y(top - 0.35);
            b.solid(Mat::StoneDeep, beam - half, beam + half + Y * 0.85);
            if area == Lotus {
                disk(b, beam - d * 0.91, -d, 0.92);
            }
        }
    }
}
