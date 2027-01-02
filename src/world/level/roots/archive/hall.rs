//! The hall of the archive: one room, three galleries high. Three names have to be found on the way up. Water wants light in the dark of an
//! alcove, the seed wants its cord cut, and the wind wants the chain of the shutters pulled.
use super::{court::{PANE, WINDOWS, hang, links, pour}, stone::*, *};
use crate::world::{marks::{How, Mark}, level::{cloth::{Dye, INDIGO, MADDER, SAFFRON, UNDYED, VERDIGRIS}, wares::Ware}, SpawnKind};

/// Foot of the ceiling.
const TOP: f32 = 49.2;
/// Edge of the western galleries, of the first eastern one and of the second one.
const WEST: f32 = -9.4;
const MID: f32 = -2.6;
const EAST: f32 = 9.3;
/// Middle of the lamp wheel, and its radius.
pub(super) const WHEEL: Vec3 = vec3(3.7, F2, 123.5);
const ROUND: f32 = 2.4;
const RAISED: f32 = 6.2;
/// Where the drawbridge turns.
const HINGE: Vec3 = vec3(MID, F1, 123.5);
/// The three names.
const WATER: Vec3 = vec3(-15.7, 32.2, 130.4);
const SEED: Vec3 = vec3(3.7, 43.3, 130.6);
const WIND: Vec3 = vec3(1., 42.4, 116.2);
/// The stone vessel below the spout of the hall.
const VESSEL: Vec3 = vec3(-6., 36.4, 132.9);
const SINKS: f32 = 10.6;
/// The cage of the lift.
const CAGE: Vec3 = vec3(11.1, F2, 111.);

#[derive(Default)]
pub(super) struct Hall {
    leaf: Piece,
    vessel: Piece,
    wheel: Piece,
    pod: Piece,
    ring: Piece,
    shutters: Piece,
    cap: Piece,
    links: Piece,
    strand: usize,
    rays: Piece,
}

/// Platform between the second and the third gallery. It goes when she stands on it, and comes when she waits at the other end.
#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Lift {
    t: f32,
    up: bool,
    on: bool,
    /// It has taken her once since she stepped on.
    ridden: bool,
    rest: f32,
}
impl Lift {
    pub(super) fn at(&self) -> f32 {
        ease(self.t)
    }
    pub(super) fn tick(&mut self, runs: bool, n: &mut Now) {
        let floor = F2 + (F3 - F2) * self.at();
        let d = n.player - CAGE.with_y(floor);
        let on = d.x.abs() < 1.9 && d.z.abs() < 2. && (-0.4..1.5).contains(&d.y);
        let moving = self.t != if self.up { 1. } else { 0. };
        self.rest = if on == self.on && !moving { self.rest + n.dt } else { 0. };
        self.ridden &= on;
        if !runs {
            self.on = on;
            return;
        }
        if on {
            if !moving && !self.ridden && self.rest > 0.7 {
                self.ridden = true;
                self.up = !self.up;
                n.ev.extend([Event::Sfx(Sfx::Lever, CAGE.with_y(floor)), Event::Rumble(0.2, 0.3)]);
            }
        } else if !moving && self.rest > 0.4 && n.player.distance(CAGE.with_y(n.player.y)) < 13. {
            let high = n.player.y > F3 - 1.;
            let low = (F2 - 1.5..F2 + 2.).contains(&n.player.y) && !(d.x.abs() < 2.4 && d.z.abs() < 2.6);
            if high && !self.up || low && self.up {
                self.up = high;
            }
        }
        self.on = on;
        let old = self.t;
        let goal = if self.up { 1. } else { 0. };
        self.t += (goal - self.t).clamp(-n.dt / 4.6, n.dt / 4.6);
        if self.t != old && self.t == goal {
            n.ev.extend([Event::Sfx(Sfx::HardLand, CAGE.with_y(F2 + (F3 - F2) * self.t)), Event::Rumble(0.2, 0.2)]);
        }
    }
}

pub(super) fn build(b: &mut Builder) -> Hall {
    b.shelter = 0.8;
    shell(b);
    galleries(b);
    way_up(b);
    names(b);
    furniture(b);
    life(b);
    guards(b);
    let works = works(b);
    dress(b);
    b.shelter = 0.;
    works
}

fn shell(b: &mut Builder) {
    let floor = Plan::rect(vec2(0., (NORTH + SOUTH) * 0.5), vec2(WIDE, (SOUTH - NORTH) * 0.5), 0.);
    let disc = Plan::disc(vec2(0., 117.), 4.2);
    pave(b, &floor, G, &Paving { size: 1.5, cut: vec![disc.clone()], ..Paving::new(Style::Ashlar, 0.2, Rim::Cut, 41) });
    pave(b, &disc, G, &Paving { sign: Motif::Spiral, ..Paving::new(Style::Radial, 0.15, Rim::Cut, 42) });
    // Where the rock begins behind the front.
    let foot = G - 1.;
    for s in [-1., 1.] {
        let far = s * (WIDE + 3.4);
        let (y0, y1, z0, z1) = (F1, 34.2, 128.6, 132.2);
        if s > 0. {
            b.solid(Mat::Stone, vec3(WIDE, foot, 126.), vec3(far, ROOF, SOUTH + 2.5));
            continue;
        }
        // The alcove of the first name.
        b.solid(Mat::Stone, vec3(-WIDE, foot, 126.), vec3(far, y0, SOUTH + 2.5));
        b.solid(Mat::Stone, vec3(-WIDE, y1, 126.), vec3(far, ROOF, SOUTH + 2.5));
        b.solid(Mat::Stone, vec3(-WIDE, y0, 126.), vec3(far, y1, z0));
        b.solid(Mat::Stone, vec3(-WIDE, y0, z1), vec3(far, y1, SOUTH + 2.5));
        b.solid(Mat::StoneDeep, vec3(-15.8, y0, z0), vec3(far, y1, z1));
    }
    // Southern wall, with the slot for the stone that closes the way to the well.
    b.solid(Mat::Stone, vec3(-WIDE, foot, SOUTH), vec3(WIDE, F3, SOUTH + 2.5));
    for (z0, z1) in [(SOUTH, SOUTH + 0.7), (SOUTH + 1.5, SOUTH + 2.5)] {
        b.solid(Mat::Stone, vec3(-WIDE, F3, z0), vec3(-DOOR, ROOF, z1));
        b.solid(Mat::Stone, vec3(DOOR, F3, z0), vec3(WIDE, ROOF, z1));
        b.solid(Mat::Stone, vec3(-DOOR, F3 + 3., z0), vec3(DOOR, ROOF, z1));
    }
    b.solid(Mat::StoneDeep, vec3(-DOOR, F3 - 0.6, SOUTH + 0.65), vec3(8., F3 - 0.02, SOUTH + 1.55));
    b.solid(Mat::Stone, vec3(-WIDE, F3, SOUTH + 0.7), vec3(-DOOR, ROOF, SOUTH + 1.5));
    // Ceiling, and the lantern in its middle.
    let (x, z0, z1) = (4., 113.6, 120.4);
    b.solid(Mat::Stone, vec3(-WIDE, TOP, NORTH), vec3(-x, ROOF, SOUTH));
    b.solid(Mat::Stone, vec3(x, TOP, NORTH), vec3(WIDE, ROOF, SOUTH));
    b.solid(Mat::Stone, vec3(-x, TOP, NORTH), vec3(x, ROOF, z0));
    b.solid(Mat::Stone, vec3(-x, TOP, z1), vec3(x, ROOF, SOUTH));
    for (sx, sz) in [(-1., -1.), (-1., 0.), (-1., 1.), (0., -1.), (0., 1.), (1., -1.), (1., 0.), (1., 1.)] {
        let p = vec3(sx * (x + 0.05), ROOF, 117. + sz * 3.45);
        b.solid(Mat::Stone, p - vec3(0.42, 0., 0.42), p + vec3(0.42, 2.9, 0.42));
    }
    let (y0, y1) = (ROOF + 2.9, ROOF + 3.6);
    let (ix, iz) = (2.3, 2.1);
    b.solid(Mat::Stone, vec3(-x - 0.7, y0, 112.9), vec3(-ix, y1, 121.1));
    b.solid(Mat::Stone, vec3(ix, y0, 112.9), vec3(x + 0.7, y1, 121.1));
    b.solid(Mat::Stone, vec3(-ix, y0, 112.9), vec3(ix, y1, 117. - iz));
    b.solid(Mat::Stone, vec3(-ix, y0, 117. + iz), vec3(ix, y1, 121.1));
    for k in 0..4 {
        let t = (k as f32 - 1.5) * 1.1;
        b.solid(Mat::Gold, vec3(t - 0.05, y0 + 0.3, 117. - iz), vec3(t + 0.05, y0 + 0.4, 117. + iz));
    }
    // Courses along the walls at the heights of the floors, pillars in the walls and pictures between them.
    for (y, c) in [(G, LIMEWASH * 0.9), (F1 + 3.9, TERRACOTTA), (F2 + 4.2, TURQUOISE * 0.9), (TOP - 0.55, LIMEWASH)] {
        for s in [-1., 1.] {
            course(b, vec3(s * WIDE, y, NORTH), vec3(s * WIDE, y, SOUTH), X * -s, 0.42, 0.16, c);
        }
        course(b, vec3(0.17 - WIDE, y, SOUTH), vec3(WIDE - 0.17, y, SOUTH), -Z, 0.42, 0.16, c);
        if y > G + 1. {
            course(b, vec3(0.17 - WIDE, y.min(PANE.1 - 0.5), NORTH), vec3(WIDE - 0.17, y.min(PANE.1 - 0.5), NORTH), Z, 0.42, 0.16, c);
        }
    }
    for (x, z) in [(-WIDE, 120.), (WIDE, 120.), (WIDE, 114.)] {
        let s = -x.signum();
        b.solid(Mat::Stone, vec3(x, G, z - 0.6), vec3(x + s * 0.3, TOP, z + 0.6));
    }
}
/// Half the width of the way to the well.
pub(super) const DOOR: f32 = 1.4;

fn slab(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.solid(Mat::Stone, lo, hi.with_y(hi.y - 0.14));
    b.solid(Mat::Paving, vec3(lo.x, hi.y - 0.14, lo.z), hi);
}
/// Stones that carry a gallery along one of its edges.
fn corbels(b: &mut Builder, a: Vec3, c: Vec3, wall: Vec3) {
    let n = (a.distance(c) / 2.4).round().max(1.) as i32;
    for k in 0..n {
        let p = a.lerp(c, (k as f32 + 0.5) / n as f32);
        for (deep, low, high) in [(1.5, 0.62, 0.95), (0.9, 0.95, 1.4)] {
            let (q, r) = (p + wall * 0.05 - Y * low, p - wall * deep - Y * high);
            let side = Y.cross(wall) * 0.2;
            b.solid(Mat::Stone, q - side, r + side);
        }
    }
}
fn galleries(b: &mut Builder) {
    let (n, s) = (NORTH, SOUTH);
    slab(b, vec3(-WIDE, F1 - 0.6, n), vec3(WEST, F1, s));
    slab(b, vec3(MID, F1 - 0.6, 121.), vec3(WIDE, F1, s));
    slab(b, vec3(-WIDE, F2 - 0.6, n), vec3(WEST, F2, s));
    slab(b, vec3(WEST, F2 - 0.6, n), vec3(9., F2, 113.));
    slab(b, vec3(9., F2 - 1., n), vec3(WIDE, F2 - 0.44, 113.));
    slab(b, vec3(EAST, F2 - 0.6, 122.5), vec3(WIDE, F2, s));
    slab(b, vec3(EAST, F3 - 0.6, 113.), vec3(WIDE, F3, s));
    slab(b, vec3(-WIDE, F3 - 0.6, 129.), vec3(EAST, F3, s));
    // Lip above the climb, in line with its courses.
    b.solid(Mat::Stone, vec3(EAST - 0.27, F2 - 0.34, 127.4), vec3(EAST, F2 - 0.03, 131.4));
    b.ledge(vec3(EAST - 0.3, F2, 127.5), vec3(EAST - 0.3, F2, 131.3), -X, true);
    // The old bridge of the second gallery, of which the middle is missing.
    slab(b, vec3(WEST, F2 - 0.6, 121.8), vec3(-1.9, F2, 125.2));
    for (k, x) in [-8.2, -6.9, -5.6, -4.3].into_iter().enumerate() {
        let low = [1.9, 1.25, 1.1, 1.3][k];
        b.solid(Mat::Stone, vec3(x - 0.65, F2 - low, 122.2), vec3(x + 0.65, F2 - 0.6, 124.8));
    }
    for (x, z, t) in [(-1.75, 122.4, 0.2), (-1.7, 124.3, -0.15), (9.1, 124.8, 0.12), (9.05, 123., -0.2)] {
        b.show_at(Mat::Stone, Frame3::yaw(vec3(x, F2 - 0.36, z), t), vec3(0.24, 0.2, 0.34), Vec3::ONE);
    }
    // Screen in front of the first eastern gallery. The drawbridge shuts its only door.
    let (z0, z1) = (122.05, 124.95);
    b.solid(Mat::Stone, vec3(MID, F1, 121.), vec3(-2., F2 - 0.6, z0));
    b.solid(Mat::Stone, vec3(MID, F1, z1), vec3(-2., F2 - 0.6, s));
    b.solid(Mat::Stone, vec3(MID, F1 + 3.4, z0), vec3(-2., F2 - 0.6, z1));
    b.solid(Mat::Stone, vec3(-3.3, G, 119.5), vec3(-1.3, F2 - 0.6, 121.1));
    for z in [126.6, 131.] {
        panel(b, vec3(-2., F1 + 2.5, z + 1.2), PI * 0.5, vec2(1.3, 1.6), Motif::Spiral, TURQUOISE);
    }
    // What the second gallery rests on, with the climb on its face.
    b.solid(Mat::Stone, vec3(EAST, F1, 127.4), vec3(WIDE, F2 - 0.6, s));
    for (x, z) in [(4.4, 122.2), (11.6, 122.2), (4.4, 131.), (11.6, 131.)] {
        round_pillar(b, vec3(x, G, z), 0.62, F1 - 0.6 - G, false, (x + z) as i32);
    }
    for (x, z) in [(-9.9, 112.4), (-9.9, 120.4), (-9.9, 133.)] {
        square_pillar(b, vec3(x, G, z), 0.8, F1 - 0.6 - G, 0., (z * 3.) as i32);
    }
    corbels(b, vec3(-WIDE, F2, n + 1.), vec3(-WIDE, F2, s - 1.), -X);
    corbels(b, vec3(-8., F2, n), vec3(8., F2, n), -Z);
    corbels(b, vec3(WIDE, F3, 114.), vec3(WIDE, F3, 128.), X);
    corbels(b, vec3(-11., F3, s), vec3(8., F3, s), Z);
    corbels(b, vec3(WIDE, F2, 122.8), vec3(WIDE, F2, 127.), X);
    let rail = |b: &mut Builder, a: Vec3, c: Vec3| balustrade(b, a, c, (a.x * 3. + a.y + a.z) as i32);
    let w = WEST - 0.25;
    rail(b, vec3(w, F1, 109.3), vec3(w, F1, 114.2));
    rail(b, vec3(w, F1, 118.9), vec3(w, F1, 121.9));
    rail(b, vec3(w, F1, 125.1), vec3(w, F1, 130.));
    rail(b, vec3(-1.1, F1, 121.3), vec3(8.8, F1, 121.3));
    rail(b, vec3(w, F2, 113.2), vec3(w, F2, 121.6));
    rail(b, vec3(w, F2, 125.4), vec3(w, F2, 135.6));
    rail(b, vec3(-9.2, F2, 112.75), vec3(8.8, F2, 112.75));
    rail(b, vec3(EAST + 0.3, F2, 122.8), vec3(WIDE - 0.2, F2, 122.8));
    rail(b, vec3(EAST + 0.25, F3, 113.3), vec3(EAST + 0.25, F3, 128.9));
    rail(b, vec3(-WIDE + 0.2, F3, 129.25), vec3(EAST, F3, 129.25));
}

fn way_up(b: &mut Builder) {
    // A cabinet has toppled against the next one, which still stands.
    let lean = (2.75f32 / 4.5).atan();
    cabinet(b, Frame3 { at: vec3(-6.6, G - 0.1, 110.1), rot: Quat::from_rotation_x(PI * 0.5 - lean) }, 1.7, 5.3, 3);
    for s in [0., PI] {
        cabinet(b, Frame3::yaw(vec3(-6.6, G, 116.5), PI * 0.5 + s), 3.2, 3.5, 4);
    }
    b.gems(vec3(-6.6, 24.6, 111.), vec3(-6.6, 26.4, 114.), 3, 0.);
    b.item(Pickup::Gem, vec3(-6.6, 28.2, 116.5));
    b.item(Pickup::Gem, vec3(-8.4, 30.6, 116.5));
    // Three courses on the face below the second gallery.
    let x = EAST - 0.3;
    for (y, z0, z1) in [(33.3, 132.4, 135.4), (35.1, 129.9, 133.1), (36.8, 127.7, 130.6)] {
        b.shelf(vec3(x, y, z0), vec3(x, y, z1), -X, false);
    }
    b.item(Pickup::Gem, vec3(8.5, 32.9, 134.));
    b.item(Pickup::Gem, vec3(8.5, 36.4, 130.2));
    b.item(Pickup::Gem, vec3(7.7, F2 + 1.3, 123.5));
    b.item(Pickup::Gem, vec3(-0.3, F2 + 1.3, 123.5));
}

/// Her way from the gate of the front to the stone door, for the survey of the route.
pub(super) fn way(b: &mut Builder) {
    use Move::*;
    b.start_route(vec3(0., G, 74.));
    for (how, x, y, z) in [
        (Walk, 0., G, 92.), (Walk, 0., G, 103.5), (Walk, 0., G, 111.), (Walk, -5., G, 110.6), (Walk, -6.6, G, 109.85),
        // Up the fallen cabinet and over to the first gallery.
        (Walk, -6.6, 24.88, 111.7), (Walk, -6.6, 26.4, 114.2), (Jump, -6.6, 27.5, 115.6), (Grab, WEST, F1, 116.5), (Mantle, WEST - 0.5, F1, 116.5),
        (Walk, -11., F1, 118.), (Walk, -11., F1, 130.4), (Walk, -11., F1, 123.5), (Walk, -1., F1, 123.5), (Walk, 0.6, F1, 129.6), (Walk, 8.2, F1, 133.8),
        (Grab, 9., 33.3, 133.8), (Shimmy, 9., 33.3, 132.7), (Hop, 9., 35.1, 132.7), (Shimmy, 9., 35.1, 130.3), (Hop, 9., 36.8, 130.3), (Shimmy, 9., 36.8, 128.2), (Hop, EAST - 0.3, F2, 128.2),
        (Mantle, EAST + 0.3, F2, 128.2), (Walk, 10.4, F2, 127.), (Walk, 9.6, F2, 123.6), (Jump, 5.8, F2, 123.5), (Walk, 1.7, F2, 123.5), (Jump, -2.2, F2, 123.5), (Walk, -11., F2, 123.5),
        (Walk, -11., F2, 117.9), (Walk, -10.8, F2, 111.2), (Walk, 8.4, F2, 111.2), (Ride, 11.1, F3, 111.2), (Walk, 11., F3, 114.), (Walk, 11., F3, 130.6), (Walk, 3.4, F3, 133.4),
        (Walk, 0., F3, 134.), (Walk, 0., F3, 143.),
    ] {
        b.go(how, vec3(x, y, z));
    }
}

fn names(b: &mut Builder) {
    let m = &mut b.level.marks;
    m.push(Mark { pos: WATER, radius: 1., how: How::Lamp, needs: Some(Brake), sets: Wave, facing: X, hint: None });
    m.push(Mark { pos: SEED, radius: 0.34, how: How::Shot, needs: Some(Wave), sets: LeafStone, facing: Vec3::ZERO, hint: None });
    m.push(Mark { pos: WIND, radius: 0.5, how: How::Hook, needs: Some(LeafStone), sets: NamesLift, facing: Vec3::ZERO, hint: None });
    // Its relief, and a thin stream of blue tiles in the floor that leads there.
    panel(b, WATER - X * 0.1, PI * 0.5, vec2(1.35, 1.35), Motif::Spiral, INDIGO);
    jaguar_head(b, vec3(VESSEL.x, 38.9, SOUTH), PI, 1.15);
    for k in 0..6 {
        let z = 112.5 + k as f32 * 3.1;
        let x = -12.1 + 0.35 * (k as f32 * 1.9).sin();
        b.show_at(Mat::Tiles, Frame3::yaw(vec3(x, F1 + 0.005, z), 0.1 * (k as f32 * 2.4).cos()), vec3(0.16, 0.012, 1.45), vec3(0.6, 0.9, 1.));
    }
    b.show_at(Mat::Tiles, Frame3::yaw(vec3(-13.3, F1 + 0.006, 130.4), PI * 0.5), vec3(0.16, 0.012, 1.3), vec3(0.6, 0.9, 1.));
    panel(b, vec3(3.7, 41.2, SOUTH), PI, vec2(1.5, 1.5), Motif::Leaf, TERRACOTTA);
    panel(b, vec3(-WIDE, 40.8, 123.5), PI * 0.5, vec2(1.7, 1.5), Motif::Spiral, OCHRE);
}

/// Cabinet full of scrolls. `f` is the middle of its foot at the back, and it opens along Z.
pub(super) fn cabinet(b: &mut Builder, f: Frame3, w: f32, h: f32, seed: i32) {
    const DEEP: f32 = 0.62;
    let roll = |a: i32, s: i32| terrain::hash(a, seed * 7, s);
    let mut g = Buf { uv_scale: 2., tint: vec3(1., 0.94, 0.86), ..Default::default() };
    // Backs and boards are lighter, so that what lies on them can be seen.
    let mut pale = Buf { uv_scale: 2., tint: vec3(0.7, 0.47, 0.3), ..Default::default() };
    let x = w * 0.5;
    bar(&mut pale, vec3(0.04 - x, 0.02, 0.), vec3(x - 0.04, h - 0.04, 0.07), 1, [0.6, 0.7]);
    for s in [-1., 1.] {
        bar(&mut g, vec3(s * (x - 0.05) - 0.05, 0., 0.05), vec3(s * (x - 0.05) + 0.05, h - 0.03, DEEP), 1, [0.8, 1.]);
    }
    let rows = ((h - 0.25) / 0.52).round().max(1.) as i32;
    let cols = (w / 0.95).round().max(1.) as i32;
    let (pitch, wide) = ((h - 0.3) / rows as f32, (w - 0.2) / cols as f32);
    for r in 0..=rows {
        let y = 0.1 + r as f32 * pitch;
        let out: f32 = if r == rows { 0.07 } else { -0.03 };
        bar(if r == 0 || r == rows { &mut g } else { &mut pale }, vec3(-x - if out > 0. { out } else { -0.05 }, y - 0.04, 0.03), vec3(x + if out > 0. { out } else { -0.05 }, if r == rows { h } else { y + 0.02 }, DEEP + out), 1, [0.75, 1.]);
    }
    for c in 1..cols {
        let at = -x + 0.1 + c as f32 * wide;
        bar(&mut pale, vec3(at - 0.03, 0.1, 0.05), vec3(at + 0.03, h - 0.1, DEEP - 0.05), 1, [0.8, 0.95]);
    }
    let mut ends = Buf { uv_scale: 1., ..Default::default() };
    for r in 0..rows {
        for c in 0..cols {
            let n = r * 16 + c;
            let left = -x + 0.16 + c as f32 * wide;
            let count = (roll(n, 1) * 5.4) as i32;
            for k in 0..count {
                let rad = 0.075 + 0.05 * roll(n * 8 + k, 2);
                let at = vec3(left + 0.1 + k as f32 * 0.19 * (wide / 0.9), 0.12 + r as f32 * pitch + rad, 0.1);
                if at.x + rad > left + wide - 0.1 { break }
                ends.tint = [UNDYED, BONE, vec3(0.86, 0.72, 0.5), vec3(0.72, 0.4, 0.3)][(roll(n * 8 + k, 3) * 4.) as usize % 4];
                let long = 0.36 + 0.14 * roll(n * 8 + k, 4);
                let along = Frame3 { at, rot: Quat::from_rotation_x(PI * 0.5) };
                ends.lathe(along, &[(rad, 0.), (rad, long), (rad * 0.35, long - 0.03), (0., long + 0.02)], 7, false);
            }
        }
    }
    let xf = Mat4::from_rotation_translation(f.rot, f.at);
    b.buf(Mat::Wood, f.at).append(&g, xf);
    b.buf(Mat::Plaster, f.at).append(&pale, xf);
    b.buf(Mat::Plaster, f.at).append(&ends, xf);
    b.hull_at(Frame3 { at: f.p(vec3(0., h * 0.5, DEEP * 0.5)), rot: f.rot }, vec3(x, h * 0.5, DEEP * 0.5), Surface::Wood);
}
/// Long stone table with something to read on it.
fn table(b: &mut Builder, at: Vec3, yaw: f32, seed: i32) {
    let f = Frame3::yaw(at, yaw);
    b.solid_at(Mat::Plaster, Frame3 { at: f.p(Y * 0.92), ..f }, vec3(1.5, 0.1, 0.62));
    for s in [-1., 1.] {
        b.solid_at(Mat::Stone, Frame3 { at: f.p(vec3(s * 1.05, 0.41, 0.)), ..f }, vec3(0.2, 0.41, 0.46));
    }
    let h = |s: i32| terrain::hash(seed, s, 9);
    let g = b.buf(Mat::Plaster, at);
    for k in 0..3 {
        g.tint = [UNDYED, BONE, vec3(0.9, 0.8, 0.6)][k];
        let x = -0.9 + 0.8 * k as f32 + 0.2 * h(k as i32);
        let turn = Quat::from_rotation_y(yaw + h(k as i32 + 5) - 0.5);
        g.bevel_box(Frame3 { at: f.p(vec3(x, 1.03, 0.)), rot: turn }, vec3(0.24, 0.008, 0.3), 0.003);
        g.lathe(Frame3 { at: f.p(vec3(x, 1.07, 0.3)) - turn * X * 0.26, rot: turn * Quat::from_rotation_z(-PI * 0.5) }, &[(0., 0.), (0.05, 0.), (0.05, 0.52), (0., 0.52)], 9, false);
    }
    g.tint = Vec3::ONE;
}

fn furniture(b: &mut Builder) {
    let at = |x: f32, y: f32, z: f32, d: Vec3| Frame3::yaw(vec3(x, y, z), dir_yaw(d));
    let list: &[(Frame3, f32, f32)] = &[
        // Ground: along the western wall and below the eastern gallery. None stands where it would lead up to the east.
        (at(-WIDE, G, 112.6, X), 3., 3.4),
        (at(-WIDE, G, 116.4, X), 3., 3.4),
        (at(-WIDE, G, 123.2, X), 3., 3.4),
        (at(-WIDE, G, 128.6, X), 3.4, 3.4),
        (at(WIDE, G, 126.4, -X), 3.4, 3.2),
        (at(WIDE, G, 133., -X), 3.4, 3.2),
        // First gallery.
        (at(-WIDE, F1, 111.5, X), 3.2, 3.),
        (at(-WIDE, F1, 115.5, X), 3.2, 3.),
        (at(-WIDE, F1, 123.4, X), 3.2, 3.),
        (at(WIDE, F1, 124.4, -X), 3., 3.),
        (at(1.4, F1, SOUTH, -Z), 3.2, 3.),
        (at(5.2, F1, SOUTH, -Z), 3.2, 3.),
        // Second.
        (at(-WIDE, F2, 111.2, X), 3.2, 3.1),
        (at(-WIDE, F2, 115.6, X), 3.2, 3.1),
        (at(-WIDE, F2, 128.6, X), 3.2, 3.1),
        (at(-WIDE, F2, 132.4, X), 3.2, 3.1),
        (at(-5.9, F2, NORTH, Z), 3., 3.1),
        (at(5.9, F2, NORTH, Z), 3., 3.1),
        (at(WIDE, F2, 125.2, -X), 3., 3.),
        (at(WIDE, F2, 131.6, -X), 3.4, 3.),
        // Third.
        (at(-10.2, F3, SOUTH, -Z), 3.2, 2.5),
        (at(WIDE, F3, 117.4, -X), 3.2, 2.5),
        (at(WIDE, F3, 123.4, -X), 3.2, 2.5),
    ];
    for (k, (f, w, h)) in list.iter().enumerate() {
        cabinet(b, *f, *w, *h, 10 + k as i32);
    }
    table(b, vec3(5.6, G, 113.4), 0.1, 1);
    table(b, vec3(4., G, 127.6), PI * 0.5, 2);
    table(b, vec3(-3.4, G, 131.6), 0.3, 3);
    table(b, vec3(3., F1, 127.6), 0.2, 4);
    table(b, vec3(-4.5, F3, 132.4), 0., 5);
    for (x, z, y, yaw, m) in [(10.6, 117.2, G, -PI * 0.5, Motif::Jaguar), (-5.2, 134.9, G, PI, Motif::Spiral)] {
        stela(b, vec3(x, y, z), yaw, 3., 0., m, x as i32);
    }
}

/// A field of coloured plaster in a wall, with a pale border. `at` is the middle of its lower edge, and it has come off at the rim.
fn field(b: &mut Builder, at: Vec3, out: Vec3, half: f32, high: f32, tint: Vec3) {
    let f = Frame3::yaw(at, dir_yaw(out));
    let side = f.rot * X;
    b.show_at(Mat::Plaster, Frame3 { at: at + Y * (high * 0.5) + out * 0.02, ..f }, vec3(half, high * 0.5, 0.03), tint);
    for (s, y, hx, hy) in [(0., 0.16, half, 0.05), (0., high - 0.16, half, 0.05), (half - 0.16, high * 0.5, 0.05, high * 0.5 - 0.21), (0.16 - half, high * 0.5, 0.05, high * 0.5 - 0.21)] {
        b.show_at(Mat::Plaster, Frame3 { at: at + side * s + Y * y + out * 0.05, ..f }, vec3(hx, hy, 0.03), LIMEWASH);
    }
}
fn dress(b: &mut Builder) {
    // Painted walls: red below, ochre above, blue where the water has its name.
    let (red, gold, blue) = (TERRACOTTA * 0.92, OCHRE * 0.9, INDIGO * 1.5);
    for (z, half) in [(114.5, 4.6), (124.4, 3.4), (132.2, 3.5)] {
        field(b, vec3(-WIDE, F1 + 4.5, z), X, half, 2.4, if z > 126. { blue } else { gold });
    }
    for (z, half) in [(114.5, 4.6), (128.4, 6.9)] {
        field(b, vec3(-WIDE, F2 + 4.9, z), X, half, 2.6, red);
    }
    for (z, half) in [(117., 2.2), (123.8, 2.6)] {
        field(b, vec3(WIDE, F2 + 4.9, z), -X, half, 2.4, gold);
        field(b, vec3(WIDE, G + 3.6, z), -X, half, 2.1, red);
    }
    field(b, vec3(WIDE, F1 + 4.5, 124.), -X, 2.7, 2.4, red);
    for (x, half, y, high, c) in [(-8.2, 3., F2 + 0.3, 3.6, red), (3.7, 4.9, F1 + 4.5, 3.5, red), (-6., 1.6, F1 + 4.5, 2.4, blue)] {
        field(b, vec3(x, y, SOUTH), -Z, half, high, c);
    }
    for s in [-1., 1.] {
        field(b, vec3(s * 7.9, G + 0.9, NORTH), Z, 3.4, 4.6, red);
        mural(b, vec3(s * 7.9, G + 3.2, NORTH + 0.06), 0., vec2(1.9, 1.9), if s < 0. { Motif::Hand } else { Motif::Jaguar }, [LIMEWASH, INDIGO, OCHRE], 0.75);
    }
    mural(b, vec3(3.7, F2 + 3.2, SOUTH - 0.02), PI, vec2(5., 2.9), Motif::Leaf, [OCHRE, VERDIGRIS, TERRACOTTA], 0.5);
    // Beams under the ceiling, and rafters under the galleries.
    let beam = |b: &mut Builder, c: Vec3, half: Vec3| {
        b.show_tinted(Mat::Wood, c - half, c + half, Vec3::ONE);
        b.hull(c - half, c + half, Surface::Wood);
    };
    for z in [110.6, 122.2, 125.4, 128.6, 131.8, 135.] {
        beam(b, vec3(0., TOP - 0.2, z), vec3(WIDE, 0.24, 0.2));
    }
    for s in [-1., 1.] {
        beam(b, vec3(s * 4.4, TOP - 0.5, 122.5), vec3(0.22, 0.22, 13.5));
    }
    for z in [123.4, 125.8, 128.2, 130.6, 133.] {
        beam(b, vec3(3.6, F1 - 0.72, z), vec3(5.8, 0.13, 0.12));
    }
    // A loft in the western gallery with a ladder: a place to read, and what its reader has left.
    let (y, x, z0, z1) = (F2 + 4.2, -11.35, 112.6, 118.1);
    for k in 0..6 {
        let z = z0 + (k as f32 + 0.5) * (z1 - z0) / 6.;
        b.show_tinted(Mat::Wood, vec3(-WIDE, y - 0.1, z - 0.45), vec3(x, y, z + 0.45), Vec3::splat(0.86 + 0.14 * terrain::hash(k, 4, 44)));
    }
    b.hull(vec3(-WIDE, y - 0.1, z0), vec3(x, y, z1), Surface::Wood);
    for z in [z0 + 0.3, (z0 + z1) * 0.5 - 0.6, z1 - 0.2] {
        beam(b, vec3(-12.2, y - 0.22, z), vec3(0.8, 0.12, 0.1));
        b.buf(Mat::Wood, vec3(x, y, z)).tube(&[vec3(-WIDE, y - 1.3, z), vec3(x - 0.25, y - 0.3, z)], 0.07, 0.07, 7);
    }
    let (lx, lz) = (x + 0.12, 117.3);
    b.level.walls.push(crate::world::ClimbWall { center: vec3(lx + 0.03, (F2 + y) * 0.5, lz), normal: X, half_w: 0.3, half_h: (y - F2) * 0.5, top_exit: true });
    b.hull(vec3(x - 0.05, F2, lz - 0.38), vec3(lx + 0.03, y, lz + 0.38), Surface::Wood);
    let g = b.buf(Mat::Wood, vec3(lx, y, lz));
    for s in [-0.34, 0.34] {
        g.tube(&[vec3(lx + 0.02, F2, lz + s), vec3(lx, y + 0.9, lz + s)], 0.045, 0.04, 8);
    }
    for k in 0..11 {
        let p = vec3(lx, F2 + 0.35 + k as f32 * 0.37, lz);
        g.tube(&[p - Z * 0.36, p + Z * 0.36], 0.028, 0.028, 7);
    }
    b.item(Pickup::Medkit, vec3(-12.3, y + 0.55, 113.4));
    b.gems(vec3(-12.3, y, 114.4), vec3(-12.3, y, 116.), 3, 0.);
    b.urn_shelf(vec3(-WIDE, y + 1.1, 115.2), X, 2., 6);
    b.litter(vec3(-12.2, y + 0.02, 114.6), 0.7, 4, 0, 7);
    // The sun finds its way in through the lantern of the roof.
    b.light_shaft(vec3(0.6, ROOF + 2.6, 116.6), vec3(-10.6, 31., 126.8), 2.6);
    b.light_shaft(vec3(-0.9, ROOF + 2.6, 117.6), vec3(-11.9, 31., 127.4), 1.7);
    b.prayer_strips(vec3(-9.2, F3 - 0.3, 129.), vec3(EAST, F3 - 0.3, 118.2), 1.6, 5);
}

fn life(b: &mut Builder) {
    for (w, x, y, z) in [
        (Ware::Jar(0), 2.9, G, 110.2), (Ware::Jar(2), 3.7, G, 110.), (Ware::Amphora(0), -3.6, G, 110.1), (Ware::Urn(1), 9., G, 110.6), (Ware::Amphora(1), 11.8, G, 110.4),
        (Ware::Jar(1), 11.9, G, 111.8), (Ware::Crate(0), 11.4, G, 121.), (Ware::Basket(0), 10.2, G, 120.8), (Ware::Amphora(0), -4.4, G, 118.9), (Ware::Jar(3), -4.5, G, 120.),
        (Ware::Amphora(1), 7.4, G, 131.6), (Ware::Jar(0), 8.4, G, 132.), (Ware::Barrel(0), 1., G, 134.9), (Ware::Jar(1), 2.1, G, 135.), (Ware::Crate(1), -8.1, G, 134.8),
        (Ware::Jar(2), -11.9, F1, 120.9), (Ware::Urn(0), -12.1, F1, 113.5), (Ware::Jar(3), -12., F1, 134.9), (Ware::Amphora(0), -11., F1, 135.), (Ware::Plant(0), -14.9, F1, 129.1),
        (Ware::Amphora(0), 0.3, F1, 125.9), (Ware::Jar(1), 0.2, F1, 127.), (Ware::Crate(0), 6.9, F1, 126.1), (Ware::Jar(0), 7.9, F1, 126.1), (Ware::Basket(2), -1.3, F1, 134.6),
        (Ware::Jar(2), 10.2, F2, 135.1), (Ware::Urn(2), 11.1, F2, 135.2), (Ware::Jar(0), -12.1, F2, 120.9), (Ware::Amphora(1), -12., F2, 135.), (Ware::Plant(1), -2.4, F2, 109.8),
        (Ware::Plant(0), 2.4, F2, 109.8), (Ware::Jar(3), 8.2, F2, 112.1), (Ware::Jar(1), 12.2, F3, 120.4), (Ware::Urn(0), 12.3, F3, 126.3), (Ware::Plant(1), -12.1, F3, 130.3),
        (Ware::Amphora(0), 7.6, F3, 135.1), (Ware::Jar(2), 8.5, F3, 135.2),
    ] {
        b.breakable(w, vec3(x, y, z), x * 2.3 + z, 1.);
    }
    b.item(Pickup::Medkit, vec3(-11.2, F1 + 0.55, 110.2));
    b.item(Pickup::Medkit, vec3(-10.4, F3 + 0.55, 130.8));
    b.gems(vec3(-11.6, F2, 134.), vec3(-11.6, F2, 130.), 3, 0.);
    b.gems(vec3(-7., F2, 111.4), vec3(4., F2, 111.4), 5, 0.);
    b.gems(vec3(11.2, F3, 116.), vec3(11.2, F3, 126.), 4, 0.);
    // Long scrolls from the edges of the galleries.
    for (x, z, y, d, l, dye) in [
        (WEST + 0.1, 128.8, F2 - 0.7, X, 5.2, Dye::Bands(UNDYED, MADDER)),
        (WEST + 0.1, 117.4, F2 - 0.7, X, 4.2, Dye::Sun(INDIGO, UNDYED)),
        (EAST - 0.1, 117.8, F3 - 0.7, -X, 9., Dye::Bands(VERDIGRIS, UNDYED)),
        (EAST - 0.1, 121.2, F3 - 0.7, -X, 7.4, Dye::Sun(MADDER, SAFFRON)),
        (-6.2, 113.1, F2 - 0.7, Z, 5., Dye::Bands(INDIGO, UNDYED)),
        (6.2, 113.1, F2 - 0.7, Z, 6.4, Dye::Bands(MADDER, UNDYED)),
    ] {
        b.scroll(vec3(x, y, z), d, 1.5, l, dye);
    }
    b.bead_curtain(vec3(-WIDE + 0.05, 34.1, 130.4), X, 3.4, 2.3, 8);
    for (x, z, y, drop, k) in [(-6., 112., TOP, 6.4, 0), (6.4, 118.4, TOP, 11., 1), (-7.4, 120., TOP, 8.6, 2), (1.4, 126.6, F3 + 3., 5., 0), (7.4, 126.2, F2 + 11., 15., 1), (-6.2, 130.6, F3 - 0.6, 5.2, 2)] {
        b.hang(Ware::Lantern(k), vec3(x, y.min(TOP), z), drop, 1.5);
    }
    for (x, z, y, p) in [(0., 112.4, G, 7), (7., 117., G, 5), (-4., 126., G, 6), (-11., 118., F1, 5), (4.2, 130., F1, 6), (-10.8, 122., F2, 5), (0., 132., F3, 5)] {
        b.litter(vec3(x, y + 0.02, z), 2.4, p, 1, (x + z) as i32);
    }
    brazier(b, vec3(-3.2, G, 112.2), 1.2);
    brazier(b, vec3(8.6, G, 115.8), 1.2);
    lantern(b, vec3(-10., F1, 126.4), 0.3);
    lantern(b, vec3(8.4, F1, 122.2), 0.3);
    lantern(b, vec3(-10., F2, 120.9), 0.3);
    lantern(b, vec3(4.9, F3, 130.3), 0.3);
    let lamp = |pos, radius| PointLight { pos, color: vec3(0.95, 0.66, 0.36), radius };
    b.level.lamps.extend([lamp(vec3(-11., F1 + 3.2, 117.), 9.), lamp(vec3(3., F1 + 3.4, 129.), 10.), lamp(vec3(0., F3 + 2.4, 131.), 11.), lamp(vec3(0., G + 5., 117.), 13.), lamp(vec3(7., G + 4., 128.), 10.), lamp(vec3(7., F2 + 3., 128.), 10.), lamp(vec3(-7., F2 + 4., 116.), 11.)]);
}

fn guards(b: &mut Builder) {
    // Idols of clay that stand among the shelves until she is well inside.
    for (kind, x, z, zone) in [
        (SpawnKind::Cub, -3.6, 124.4, ZONES[1]),
        (SpawnKind::Cub, 7.6, 123.8, ZONES[1]),
        (SpawnKind::Warrior, 1.6, 129.4, ZONES[1]),
        (SpawnKind::Warrior, -3.6, 128.6, ZONES[2]),
        (SpawnKind::Warrior, 7.8, 128.8, ZONES[2]),
        (SpawnKind::Cub, 2.2, 132.6, ZONES[2]),
    ] {
        b.spawn(kind, vec3(x, G, z), PI, zone);
    }
    b.level.encounters.push(Encounter { zone: Aabb::new(vec3(-WIDE, G - 1., 113.4), vec3(WIDE, G + 3., SOUTH)), waves: vec![ZONES[1], ZONES[2]], seals: None, won: Sleeve });
    // The reading room over it: an archer at the far end, and two who keep her off.
    for (kind, x, z) in [(SpawnKind::Archer, 7., 132.6), (SpawnKind::Warrior, 1.2, 131.4), (SpawnKind::Cub, 6.4, 125.)] {
        b.spawn(kind, vec3(x, F1, z), dir_yaw(vec3(-2. - x, 0., 123.5 - z)), ZONES[3]);
    }
    b.level.encounters.push(Encounter { zone: Aabb::new(vec3(-1.4, F1 - 0.5, 121.), vec3(WIDE, F1 + 3., SOUTH)), waves: vec![ZONES[3]], seals: None, won: Globe });
}

fn works(b: &mut Builder) -> Hall {
    // Drawbridge, drawn as it lies: from the hinge towards the west.
    let long = MID - WEST;
    let mut m = Model::new();
    for k in 0..8 {
        let x = -(k as f32 + 0.5) * long / 8.;
        let g = buf(&mut m, Mat::Wood);
        g.tint = Vec3::splat(0.86 + 0.14 * terrain::hash(k, 3, 71));
        g.bevel_box(Frame3::at(vec3(x, -0.11, 0.)), vec3(long / 16. - 0.012, 0.11, 1.4), 0.03);
    }
    for z in [-1.05, 1.05] {
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(vec3(-long * 0.5, -0.32, z)), vec3(long * 0.5 - 0.05, 0.11, 0.13), 0.03);
        buf(&mut m, Mat::Gold).lathe(Frame3 { at: vec3(0., -0.16, z - 0.16), rot: Quat::from_rotation_x(PI * 0.5) }, &[(0., 0.), (0.15, 0.), (0.15, 0.32), (0., 0.32)], 12, false);
    }
    let leaf = Piece::solid(b, m, Surface::Wood);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Plaster);
    g.tint = vec3(0.84, 0.78, 0.68);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.9), (0.5, -0.85), (1., -0.45), (1.2, 0.15), (1.25, 0.6), (1.1, 0.6), (1., 0.1), (0., -0.35)], 30, false);
    let g = buf(&mut m, Mat::Gold);
    g.lathe(Frame3::at(Vec3::ZERO), &[(1.2, 0.18), (1.28, 0.22), (1.28, 0.34), (1.21, 0.38)], 30, false);
    for k in 0..3 {
        let d = yaw_dir(k as f32 * TAU / 3.);
        g.tube(&[d * 1.2 + Y * 0.55, Y * 2.1], 0.03, 0.03, 6);
    }
    buf(&mut m, Mat::Water).lathe(Frame3::at(Vec3::ZERO), &[(1.08, 0.42), (0., 0.42)], 24, true);
    let vessel = Piece::solid(b, m, Surface::Stone);
    // Ring of lamps with a floor of planks. Four chains meet above her head.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    for k in 0..12 {
        let x = -ROUND + (k as f32 + 0.5) * ROUND / 6.;
        let z = (ROUND * ROUND - x * x).sqrt() - 0.05;
        g.tint = Vec3::splat(0.84 + 0.16 * terrain::hash(k, 9, 3));
        g.bevel_box(Frame3::at(vec3(x, -0.07, 0.)), vec3(ROUND / 12. - 0.01, 0.07, z), 0.02);
    }
    let g = buf(&mut m, Mat::Gold);
    g.tint = vec3(0.9, 0.74, 0.5);
    g.lathe(Frame3::at(Vec3::ZERO), &[(ROUND - 0.16, -0.3), (ROUND, -0.34), (ROUND + 0.06, -0.17), (ROUND, 0.03), (ROUND - 0.16, 0.03)], 40, false);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.5), (0.3, -0.42), (0.36, -0.15), (0., -0.14)], 20, false);
    for k in 0..8 {
        let d = yaw_dir((k as f32 + 0.5) * TAU / 8.);
        g.tube(&[d * 0.3 - Y * 0.24, d * (ROUND - 0.1) - Y * 0.24], 0.06, 0.06, 7);
    }
    for k in 0..8 {
        let p = yaw_dir(k as f32 * TAU / 8.) * (ROUND + 0.05) - Y * 0.5;
        buf(&mut m, Mat::Gold).lathe(Frame3::at(p), &[(0., -0.12), (0.13, -0.08), (0.17, 0.04), (0.13, 0.04), (0., 0.)], 12, false);
        buf(&mut m, Mat::Ember).lathe(Frame3::at(p), &[(0.12, 0.03), (0.09, 0.16), (0., 0.25)], 9, true);
    }
    let mut hull = Buf::default();
    hull.lathe(Frame3::at(Vec3::ZERO), &[(0., -0.34), (ROUND, -0.34), (ROUND, 0.), (0., 0.)], 40, false);
    for k in 0..4 {
        let d = yaw_dir((k as f32 + 0.5) * PI * 0.5);
        buf(&mut m, Mat::Gold).tube(&[d * (ROUND - 0.06), Y * 5.4], 0.035, 0.035, 6);
    }
    let wheel = Piece { col: Some(b.mesh_hull(&hull, Surface::Wood)), model: Some(b.model(m)) };
    // The pod that holds the wheel up, with the relief of a sprout.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Plaster);
    g.tint = vec3(0.78, 0.46, 0.32);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0., -1.2), (0.28, -1.1), (0.66, -0.66), (0.8, -0.1), (0.68, 0.42), (0.34, 0.82), (0.12, 1.02), (0., 1.05)], 24, true);
    let g = buf(&mut m, Mat::Leaf);
    g.tint = vec3(0.5, 0.72, 0.36);
    for k in 0..5 {
        let a = k as f32 * TAU / 5.;
        let (d, s) = (yaw_dir(a), yaw_dir(a + PI * 0.5));
        g.quad([Y * 0.95 - s * 0.05, d * 0.5 + Y * 1.02 - s * 0.22, d * 0.95 + Y * 0.62, d * 0.5 + Y * 1.02 + s * 0.22], (Y + d * 0.4).normalize(), [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [0.8, 1., 1., 1.]);
    }
    for k in 0..7 {
        let a = k as f32 * TAU / 7.;
        let p: Vec<Vec3> = [(-0.62, 0.69), (-0.1, 0.815), (0.4, 0.7), (0.78, 0.38)].iter().map(|(y, r)| yaw_dir(a) * *r + Y * *y).collect();
        let g = buf(&mut m, Mat::Plaster);
        g.tint = vec3(0.9, 0.66, 0.4);
        g.tube(&p, 0.035, 0.03, 6);
    }
    let pod = Piece::shown(b, m);
    // Ring at the end of the chain of the shutters.
    let mut m = Model::new();
    let circle: Vec<Vec3> = (0..=24).map(|k| k as f32 / 24. * TAU).map(|a| vec3(a.cos() * 0.44, a.sin() * 0.44, 0.)).collect();
    buf(&mut m, Mat::Gold).tube(&circle, 0.07, 0.07, 9);
    buf(&mut m, Mat::Gold).lathe(Frame3::at(Y * 0.5), &[(0., -0.1), (0.13, -0.06), (0.13, 0.08), (0., 0.12)], 12, false);
    let ring = Piece::shown(b, m);
    // Five shutters on one rail.
    let (w, sill, head) = PANE;
    let mut m = Model::new();
    for x in WINDOWS {
        let g = buf(&mut m, Mat::Wood);
        for k in 0..6 {
            let y = sill - 0.1 + (k as f32 + 0.5) * (head - sill + 0.2) / 6.;
            g.tint = Vec3::splat(0.72 + 0.2 * terrain::hash(k, x as i32, 31));
            g.bevel_box(Frame3::at(vec3(x, y, 0.)), vec3(w + 0.06, (head - sill + 0.2) / 12. - 0.012, 0.06), 0.02);
        }
        for s in [-0.7, 0.7] {
            buf(&mut m, Mat::Gold).bevel_box(Frame3::at(vec3(x + s, (sill + head) * 0.5, 0.05)), vec3(0.07, (head - sill) * 0.5, 0.04), 0.015);
        }
    }
    buf(&mut m, Mat::Gold).bevel_box(Frame3::at(vec3(0., head + 0.24, 0.02)), vec3(9.2, 0.07, 0.06), 0.02);
    let shutters = Piece::shown(b, m);
    // The round stone in the southern wall.
    let mut m = Model::new();
    let lying = Frame3 { at: Vec3::ZERO, rot: Quat::from_rotation_x(PI * 0.5) };
    let g = buf(&mut m, Mat::Plaster);
    g.tint = vec3(0.86, 0.8, 0.7);
    g.lathe(lying, &[(0., -0.3), (2.2, -0.3), (2.3, -0.2), (2.3, 0.2), (2.2, 0.3), (0., 0.3)], 44, false);
    let g = buf(&mut m, Mat::Gold);
    for r in [0.55, 1.25, 1.95] {
        g.lathe(lying, &[(r - 0.08, -0.3), (r - 0.06, -0.345), (r + 0.06, -0.345), (r + 0.08, -0.3)], 40, false);
    }
    let cap = Piece::solid(b, m, Surface::Stone);
    let links = Piece::shown(b, links(0.045));
    // What the sun does as soon as the shutters are out of the way.
    let mut m = Model::new();
    let way = vec3(-0.46, -0.78, 0.42) / 0.78;
    for x in WINDOWS {
        for (dx, dy) in [(-0.4, 0.), (0.4, 1.4), (0., -1.5)] {
            let top = vec3(x + dx, 45.6 + dy, NORTH - 0.1);
            let g = buf(&mut m, Mat::Shaft);
            for (side, w) in [(X, 1.), (vec3(0., 0.55, 1.).normalize(), 1.1)] {
                let end = top + way * 20.;
                g.quad([top - side * w, top + side * w, end + side * w * 1.25, end - side * w * 1.25], side.cross(way).normalize(), [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
            }
        }
    }
    let rays = Piece::shown(b, m);
    let strand = b.model(terrain::strand_model());
    // The lift, its posts and its wheel.
    let mut m = Model::new();
    for k in 0..7 {
        let x = -1.75 + (k as f32 + 0.5) * 0.5;
        let g = buf(&mut m, Mat::Wood);
        g.tint = Vec3::splat(0.84 + 0.16 * terrain::hash(k, 2, 13));
        g.bevel_box(Frame3::at(vec3(x, -0.1, 0.)), vec3(0.242, 0.1, 1.85), 0.025);
    }
    for z in [-1.6, 1.6] {
        buf(&mut m, Mat::Gold).bevel_box(Frame3::at(vec3(0., -0.28, z)), vec3(1.78, 0.09, 0.12), 0.02);
    }
    for (x, z) in [(-1.7, -1.8), (1.7, -1.8), (-1.7, 1.8), (1.7, 1.8)] {
        buf(&mut m, Mat::Gold).tube(&[vec3(x, 0., z), vec3(x, 1., z)], 0.05, 0.05, 8);
    }
    let mut hull = Buf::default();
    hull.bevel_box(Frame3::at(-Y * 0.18), vec3(1.77, 0.18, 1.86), 0.);
    let col = b.mesh_hull(&hull, Surface::Wood);
    let model = b.model(m);
    b.level.movers.push(Mover { requires: Some(NamesLift), model, col, a: CAGE, b: CAGE.with_y(F3), period: 12., phase: 0. });
    for (x, z) in [(9.05, 109.3), (9.05, 112.8)] {
        b.solid(Mat::Wood, vec3(x - 0.1, F2, z - 0.1), vec3(x + 0.1, TOP, z + 0.1));
    }
    b.buf(Mat::Wood, CAGE).tube(&[vec3(9., 48.6, 111.), vec3(WIDE, 48.6, 111.)], 0.14, 0.14, 10);
    super::super::super::heights::device(b, vec3(3.4, F3, 133.9), Z, "prompt.cap", Some(NamesLift), WellCap);
    Hall { leaf, vessel, wheel, pod, ring, shutters, cap, links, strand, rays }
}

pub(super) fn pose(h: &Hall, s: &Archive, time: f32, _f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
    // First the vessel fills, then it sinks and lets the leaf down.
    let k = ease((s.bridge - 0.3) / 0.7);
    let fall = k * k;
    put(h.leaf, HINGE, Quat::from_rotation_z(-PI * 0.5 * (1. - fall)));
    let y = VESSEL.y - SINKS * k;
    put(h.vessel, VESSEL.with_y(y), Quat::IDENTITY);
    hang(h.links, vec3(VESSEL.x, F3 - 0.7, VESSEL.z), y + 2.1, put);
    let k = ease((s.wheel - 0.25) / 0.75);
    let y = F2 + RAISED * (1. - k);
    put(h.wheel, WHEEL.with_y(y), Quat::from_rotation_y(0.3 * (1. - k)));
    hang(h.links, WHEEL.with_y(TOP), y + 5.4, put);
    // The pod drops as soon as its cord is cut, and bursts on the floor below.
    let drop = (s.wheel * 3.4).powi(2) * 8.;
    let pod = SEED.y - 1.7 - drop;
    if s.wheel < 1. && pod > F1 + 1. {
        put(h.pod, SEED.with_y(pod), Quat::from_rotation_y(time * 0.15 * (1. - s.wheel)));
    }
    let pulled = ease((s.shutters * 4.).min(1.)) - ease((s.shutters - 0.6) / 0.4);
    let ring = WIND - Y * (0.9 * pulled);
    put(h.ring, ring, Quat::from_rotation_y((time * 0.6).sin() * 0.12));
    hang(h.links, WIND.with_y(TOP), ring.y + 0.6, put);
    put(h.shutters, vec3(2.05 * ease((s.shutters - 0.15) / 0.85), 0., NORTH + 0.13), Quat::IDENTITY);
    if s.shutters > 0.75 {
        put(h.rays, Vec3::ZERO, Quat::IDENTITY);
    }
    let way = 4.6 * ease(s.cap);
    put(h.cap, vec3(way, F3 + 1.6, SOUTH + 1.1), Quat::from_rotation_z(-way / 2.3));
}
pub(super) fn falls(h: &Hall, s: &Archive, time: f32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    if s.bridge > 0.02 {
        let k = ease((s.bridge - 0.3) / 0.7);
        let top = vec3(VESSEL.x, 38.5, SOUTH - 1.75);
        pour(h.strand, top, -Z, 0.5, top.y - (VESSEL.y - SINKS * k) - 0.4, 1.5, time, 6, emit);
    }
}
pub(super) fn lights(s: &Archive, all: &mut Vec<PointLight>, _f: &Keys) {
    let k = ease((s.wheel - 0.25) / 0.75);
    all.push(PointLight { pos: WHEEL.with_y(F2 + RAISED * (1. - k) - 0.4), color: vec3(1., 0.72, 0.4), radius: 11. });
    if s.shutters > 0.2 {
        all.push(PointLight { pos: vec3(-4., 30., 119.), color: vec3(1., 0.9, 0.66) * s.shutters, radius: 15. });
    }
}
/// Beams of the sun through the open windows, with the dust that the wind stirs up.
pub(super) fn air(s: &Archive, frame: &mut Frame, _f: &Keys) {
    let eye = frame.camera.eye;
    if eye.z < 100. || eye.z > 148. || eye.y > 52. {
        return;
    }
    let mut glow = |pos: Vec3, size: f32, color: Vec4| frame.particles.push(Particle { pos, size, rot: 0., color, sprite: Sprite::Soft, additive: true, stretch: Vec3::ZERO });
    // The dark alcove shows that something is there.
    if s.bridge <= 0. {
        let t = frame.time;
        for i in 0..5 {
            let h = |k: i32| terrain::hash(i, 41, k);
            let life = (t * 0.16 + h(1)).fract();
            let p = WATER + vec3(0.25 + 0.5 * h(2), (h(3) - 0.5) * 1.8 + life * 0.3, (h(4) - 0.5) * 2.);
            glow(p, 0.07, vec4(0.35, 0.8, 1., 0.5 * (life * PI).sin()));
        }
    }
}
