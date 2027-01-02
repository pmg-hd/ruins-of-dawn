//! One valley holds the whole chapter. The rain comes down from the high
//! wood in the north, fills the lake behind the fig, and leaves through the
//! gorge and the fen on both sides of the first clearing. Every trail is a
//! stretch of open ground between banks too steep to hold on to, and below
//! every crossing there is water with a way back up.
use super::*;
use crate::world::level::shapes::box_uv;
use glam::Vec3Swizzles;
use std::collections::BTreeMap;
use terrain::{fbm, hash, noise, smooth};

/// Open ground between two places: x, height and z with the radius of both
/// ends, and how high its banks stand in parts of a full one.
#[derive(Clone, Copy)]
struct Way {
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
    bank: f32,
}
const fn way(a: Vec3, ra: f32, b: Vec3, rb: f32, bank: f32) -> Way {
    Way { a, b, ra, rb, bank }
}
const fn spot(a: Vec3, r: f32, bank: f32) -> Way {
    way(a, r, vec3(a.x, a.y, a.z + 0.01), r, bank)
}
/// Height of a full bank.
const BANK: f32 = 7.2;

const WAYS: [Way; 80] = [
    // The cave behind the fall, its pool and the fern gully.
    way(vec3(0., 9., -190.), 3.6, vec3(0., 9., -161.), 3.4, 1.),
    way(vec3(0., 8.9, -160.), 4., vec3(0., 5.4, -149.), 8.6, 1.3),
    way(vec3(0., 5.6, -147.), 8., vec3(-6., 7., -136.), 5.6, 1.2),
    way(vec3(-6., 7., -136.), 5.2, vec3(-16., 7.5, -122.), 5.6, 1.1),
    way(vec3(-16., 7.5, -122.), 5.6, vec3(-9., 8.2, -110.), 6.4, 1.1),
    way(vec3(-8., 14.4, -98.), 6., vec3(1., 14.4, -88.), 7.2, 0.5),
    way(vec3(3., 8.7, -76.), 5.2, vec3(1., 7.2, -62.), 6.4, 1.),
    // The trail to the first clearing.
    way(vec3(0., 7., -56.), 8.6, vec3(-7., 6.2, -36.), 7.2, 0.9),
    way(vec3(-7., 6.2, -36.), 6.8, vec3(-11., 8.1, -24.), 6.8, 0.9),
    way(vec3(-11., 8.1, -24.), 6.8, vec3(-4., 9.7, -14.), 8., 0.9),
    spot(B, 15.4, 0.8),
    way(vec3(0., 10., 12.), 7.4, vec3(0., 9.7, 25.), 6., 1.2),
    // West: the gorge between the clearing and the old weir.
    way(vec3(-13., 10., 0.), 5., vec3(-37., 10., 0.), 4.2, 0.9),
    way(vec3(-62.4, 13., 0.), 4., vec3(-82., 13., 0.), 6., 0.9),
    way(vec3(-50., 1.9, -50.), 7.6, vec3(-50., 2.3, 20.), 8.4, 1.15),
    way(vec3(-50., 2.3, 20.), 8.4, vec3(-47., 2.8, 92.), 7.4, 1.15),
    way(vec3(-47., 2.8, 92.), 7.4, vec3(-43., 3.1, 166.), 9., 1.3),
    way(vec3(-50., 2.9, 22.), 5., vec3(-38., 7.4, 34.), 4.4, 0.9),
    way(vec3(-38., 7.4, 34.), 4.4, vec3(-20., 10., 14.), 5.6, 0.8),
    spot(J, 14.4, 0.9),
    way(vec3(-96., 12.6, 11.), 6.4, vec3(-96., 14.6, 20.), 5., 1.7),
    way(vec3(-96., 16., 30.), 5., vec3(-96., 16., 41.), 6.4, 1.3),
    way(vec3(-96., 29., 54.), 5.4, vec3(-103., 29., 62.), 5.6, 0.55),
    way(vec3(-97., 15.7, 75.), 5.6, vec3(-94., 15.5, 84.), 9.6, 1.),
    spot(C, 12.6, 0.9),
    spot(vec3(-104., 19., 106.), 7.2, 1.7),
    way(vec3(-96., 18.6, 108.), 6.4, vec3(-96., 20.6, 114.), 5.4, 0.9),
    way(vec3(-96., 22., 134.), 5.4, vec3(-98., 22.6, 150.), 13., 0.9),
    way(vec3(-98., 22.6, 150.), 13., vec3(-104., 24.4, 170.), 8., 0.9),
    way(vec3(-104., 24.4, 170.), 8., vec3(-96., 25.8, 187.), 7.4, 0.9),
    way(L, 11.6, vec3(-75., 25.9, 200.), 5., 1.4),
    way(vec3(-64., 25.9, 200.), 5., vec3(-59., 25.8, 200.), 5.4, 1.3),
    // The lake behind the fig. Its sill is a root with one sunken arch.
    way(vec3(-57., 24., 200.), 5.2, vec3(-46., 15., 202.), 11., 1.),
    way(vec3(-46., 15., 202.), 11.5, vec3(-29., 15., 202.), 11., 1.),
    way(vec3(-29., 15., 202.), 10.5, vec3(-16., 23.4, 201.), 7., 1.),
    spot(vec3(0., 23.89, 201.), 14.4, 1.),
    // East: the fen, the drowned quarry and the spring.
    way(vec3(13., 10., 0.), 5., vec3(25., 9., -2.), 5., 0.9),
    way(vec3(25., 9., -2.), 5., vec3(37., 6.3, -4.), 9., 0.9),
    way(vec3(37., 6.1, -4.), 12., vec3(70., 6.1, -3.), 13., 1.05),
    way(vec3(70., 6.1, -3.), 11., vec3(82., 7.9, 0.), 7., 0.9),
    spot(K, 14., 0.9),
    way(vec3(96., 8., 12.), 6., vec3(96., 7.9, 20.), 5.2, 0.9),
    way(vec3(96., 7.9, 30.), 5.2, vec3(96., 8., 38.), 5.4, 0.9),
    way(vec3(96., 8., 62.), 5.4, vec3(102., 8.3, 73.), 11.4, 0.9),
    way(vec3(102., 8.3, 73.), 11., vec3(96., 8., 90.), 7.4, 0.9),
    spot(vec3(91., 8., 100.), 9.6, 0.9),
    spot(vec3(93., 8., 104.), 9.4, 0.9),
    spot(vec3(100., 8., 100.), 6.8, 0.9),
    spot(vec3(153.6, 7.6, 100.), 6., 2.),
    way(vec3(97., 20.5, 140.3), 3.4, vec3(111., 20.5, 140.3), 3.4, 0.9),
    spot(M, 13.8, 1.6),
    way(vec3(88., 20.5, 150.), 6.4, vec3(75., 23.1, 150.), 5., 1.),
    way(vec3(65., 23.9, 150.), 5., vec3(44., 24., 166.), 16., 0.9),
    way(vec3(44., 24., 166.), 15., vec3(25., 24., 190.), 7., 0.9),
    way(vec3(25., 24., 190.), 7., vec3(11., 23.9, 198.), 8., 0.9),
    // A dale of streams under the long basket line.
    way(vec3(19., 3.6, 26.), 5., vec3(20., 5.2, 110.), 5., 1.2),
    way(vec3(20., 5.2, 110.), 5., vec3(20., 8., 172.), 5.4, 1.2),
    way(vec3(19., 10., 17.6), 2.8, vec3(18.6, 10., 3.), 3.4, 0.9),
    way(vec3(18.6, 10., 3.), 3.4, vec3(11., 10., 1.), 4., 0.9),
    // Up the middle: the roots, the perch, the long bough.
    way(vec3(0., 21.3, 37.), 4.4, vec3(-7., 21.7, 50.), 6., 0.6),
    way(vec3(-7., 21.7, 50.), 6., vec3(3., 22.6, 66.), 6.6, 0.6),
    way(vec3(3., 22.6, 66.), 6.6, vec3(0., 25.7, 84.), 6.2, 0.6),
    spot(vec3(0., 26., 100.), 11.8, 0.6),
    way(vec3(0., 25.5, 109.), 5.6, vec3(0., 28.5, 117.), 4.8, 1.3),
    way(vec3(0., 30., 136.4), 4.4, vec3(0., 30., 146.), 4.6, 1.2),
    way(vec3(0., 22.4, 150.), 6.4, vec3(0., 22.4, 162.), 6.4, 1.),
    way(vec3(0., 33., 173.6), 4.4, vec3(0., 33., 182.), 3.8, 0.3),
    // The high wood, with the drum on one side and the organ on the other.
    way(vec3(0., 34.6, 234.), 4.6, vec3(-6., 35.3, 240.), 9.6, 0.5),
    way(vec3(-6., 35.3, 240.), 9.6, vec3(-5., 36.2, 257.), 8., 1.1),
    way(vec3(-5., 36.2, 257.), 8., vec3(0., 38.7, 272.), 6.4, 1.2),
    spot(vec3(0., 38.8, 290.), 12.8, 0.5),
    way(vec3(34., 40.6, 284.), 3.4, vec3(37., 40.6, 294.), 5., 0.8),
    spot(vec3(52., 45., 290.), 13.2, 0.5),
    way(vec3(52., 45., 297.), 7., vec3(52., 45., 300.), 6.4, 0.6),
    way(vec3(52., 44.7, 315.), 6., vec3(53., 44.7, 319.), 6., 1.4),
    way(vec3(48., 45., 278.), 5.4, vec3(48., 46.9, 270.), 5., 0.7),
    way(vec3(48., 47., 259.), 5., vec3(58., 47., 243.), 8., 0.5),
    way(vec3(58., 47., 243.), 8., vec3(80., 47., 224.), 8., 0.5),
    spot(NEST, 18.5, 0.95),
    way(vec3(92., 47., 190.), 5.6, vec3(92., 48.9, 173.), 4.4, 1.2),
];
/// Middle of the last clearing.
pub(super) const NEST: Vec3 = vec3(92., 47., 206.);

/// A place cut into the ground: middle, half size, its floor, how wide its
/// sides are and how high its rim stands at least.
#[derive(Clone, Copy)]
struct Cut {
    c: Vec2,
    half: Vec2,
    floor: f32,
    side: f32,
    rim: f32,
}
const fn cut(x: f32, z: f32, hx: f32, hz: f32, floor: f32) -> Cut {
    Cut { c: vec2(x, z), half: vec2(hx, hz), floor, side: 1.3, rim: -99. }
}
const CUTS: [Cut; 37] = [
    // The head of the mill stair, and the cleft where its basket leaves.
    cut(-103.7, 90.4, 1., 1.6, 18.9),
    cut(-77.5, 92.5, 4.2, 4.5, 16.6),
    cut(-73., 86., 4., 5., 16.),
    cut(-69.5, 80., 4., 5., 15.4),
    // The sling below the drums.
    cut(13., 286.8, 2.4, 2.7, 32.6),
    // The baskets sink a little into their landings.
    cut(18., 187., 2.7, 2.7, 23.1),
    cut(15.1, 205., 2.7, 2.7, 23.1),
    cut(-79., 98., 3.6, 3.2, 18.1),
    cut(-24., 13., 2.8, 2.8, 9.5),
    // The notch where the long basket leaves the ferns.
    cut(18., 178.6, 4.4, 5.4, 17.),
    // The foot of two climbs.
    cut(-8.6, -104.8, 2.8, 1.5, 8.2),
    cut(2.4, -80., 2.8, 1.4, 8.6),
    // Headroom for the outside stair of the mill and for the net.
    cut(-103.7, 83.4, 3.6, 5., 15.),
    cut(0., 222.6, 5., 6.2, 26.),
    // Streams below the crossings, from side to side.
    cut(-3., -67.8, 15., 4.2, 3.4),
    cut(-96., 25.7, 13., 6., 8.2),
    cut(-96., 123.5, 13., 9.5, 13.8),
    cut(-69., 200., 5., 13., 18.6),
    cut(96., 25., 13., 5., -0.4),
    cut(96., 50., 14., 11.3, -0.6),
    cut(70., 150., 5., 13., 16.2),
    cut(0., 29.4, 11., 3.4, 9.2),
    cut(0., 126.7, 13., 9.3, 20.4),
    cut(21., 289., 9.4, 17., 29.2),
    cut(50.5, 265.4, 16.5, 5.6, 38.2),
    cut(53., 307.7, 13., 7.6, 35.2),
    cut(-94.5, 47.9, 7.4, 1.5, 15.6),
    cut(-99., 69., 6., 1.6, 15.2),
    // Rooms that were cut by hand.
    cut(-85.2, 90.5, 3.6, 3.2, 13.6),
    cut(-96.3, 83.5, 3., 2.2, 14.8),
    cut(-118., 101., 8., 9.4, 11.4),
    cut(34.4, 278.6, 7.2, 3.1, 33.9),
    cut(99., 166.4, 9., 3., 19.2),
    Cut { c: vec2(128., 100.), half: vec2(20.4, 16.6), floor: -1.6, side: 1.1, rim: 15.6 },
    Cut { c: vec2(128., 118.6), half: vec2(3.4, 3.6), floor: -1.6, side: 0.7, rim: 16. },
    Cut { c: vec2(128., 133.4), half: vec2(15.4, 11.6), floor: -1.6, side: 1.1, rim: 24.4 },
    cut(155., 100., 2., 8., 7.2),
];

/// Water at rest: from, to, level, and whether she can swim in it.
const WATER: [(Vec2, Vec2, f32, bool); 18] = [
    (vec2(-12., -159.), vec2(12., -135.), 6.5, false),
    (vec2(-19., -74.), vec2(14., -61.), 5.1, true),
    (vec2(-62., -62.), vec2(-36., 178.), 4.5, true),
    (vec2(-111., 18.), vec2(-81., 32.), 10.5, true),
    (vec2(-128., 90.), vec2(-108., 112.), 12.9, false),
    (vec2(-111., 112.), vec2(-81., 135.), 15.9, true),
    (vec2(-76., 185.), vec2(-62., 215.), 20.7, true),
    (vec2(-60., 184.), vec2(-10., 220.), 21.6, true),
    (vec2(22., -22.), vec2(86., 16.), 6.9, true),
    (vec2(81., 18.), vec2(111., 32.), 2.4, true),
    (vec2(81., 36.), vec2(111., 64.), 2.7, true),
    (vec2(63., 135.), vec2(77., 165.), 18.4, true),
    (vec2(10., 18.), vec2(30., 100.), 5.1, false),
    (vec2(-15., 115.), vec2(15., 138.), 22.6, true),
    (vec2(10., 270.), vec2(32., 308.), 31.4, true),
    (vec2(32., 258.), vec2(69., 273.), 40.3, true),
    (vec2(38., 299.), vec2(68., 317.), 37.3, true),
    (vec2(86., 160.), vec2(111., 173.), 20.7, false),
];

/// Places that stay level: the mechanisms measure their own floors.
const LEVEL: [(Vec3, f32); 22] = [
    (vec3(0., 7., -55.), 3.),
    (vec3(-96., 29., 55.), 3.),
    (vec3(-96., 22., 138.5), 3.),
    (vec3(97., 8., 64.5), 3.),
    (vec3(61., 24., 152.5), 3.),
    (vec3(0., 21.3, 38.), 3.),
    (vec3(0., 30., 141.), 3.),
    (vec3(-4., 35.2, 238.5), 3.),
    (vec3(49., 47., 256.), 3.),
    (A, 5.),
    (B, 12.),
    (J, 12.),
    (C, 11.),
    (L, 11.),
    (K, 12.),
    (D, 10.),
    (M, 12.),
    (E, 13.),
    (N, 11.),
    (O, 12.),
    (G, 12.),
    (NEST, 13.),
];
/// Trodden lines. They bend with the land and fade at each end.
const TRAIL: [&[Vec2]; 12] = [
    &[vec2(0., -161.), vec2(-6., -136.), vec2(-16., -122.), vec2(-9., -107.)],
    &[vec2(-8., -98.), vec2(1., -88.)],
    &[vec2(3., -76.), vec2(0., -56.), vec2(-7., -36.), vec2(-11., -24.), vec2(-4., -14.), vec2(0., 0.), vec2(0., 14.)],
    &[vec2(-36., 0.), vec2(0., 0.), vec2(25., -2.)],
    &[vec2(-62., 0.), vec2(-96., 0.), vec2(-96., 12.)],
    &[vec2(-96., 32.), vec2(-96., 40.)],
    &[vec2(-96., 76.), vec2(-96., 108.)],
    &[vec2(-96., 136.), vec2(-98., 150.), vec2(-104., 170.), vec2(-96., 190.)],
    &[vec2(76., -3.), vec2(96., 0.), vec2(96., 20.)],
    &[vec2(96., 62.), vec2(102., 73.), vec2(96., 90.), vec2(96., 100.), vec2(106., 100.)],
    &[vec2(64., 150.), vec2(44., 166.), vec2(25., 190.), vec2(6., 199.)],
    &[vec2(48., 258.), vec2(58., 243.), vec2(80., 224.), vec2(92., 206.), vec2(92., 176.)],
];

fn flat(v: Vec3) -> Vec2 {
    v.xz()
}
impl Way {
    /// Metres beyond its rim, and the height of the ground beside it.
    fn at(&self, p: Vec2) -> (f32, f32) {
        let (a, d) = (flat(self.a), flat(self.b - self.a));
        let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
        (
            (p - a - d * t).length() - (self.ra + (self.rb - self.ra) * t),
            self.a.y + (self.b.y - self.a.y) * t,
        )
    }
}
impl Cut {
    fn sd(&self, p: Vec2) -> f32 {
        let d = (p - self.c).abs() - self.half;
        d.max(Vec2::ZERO).length() + d.max_element().min(0.)
    }
}

pub(super) struct Ground {
    /// Metres beyond the open ground.
    pub far: f32,
    pub y: f32,
}
pub(super) fn ground(p: Vec2) -> Ground {
    let rag = noise(vec3(p.x, 3., p.y) * 0.21) * 1.05 + noise(vec3(p.x, 8., p.y) * 0.57) * 0.35;
    let near = WAYS.iter().fold(f32::MAX, |m, w| m.min(w.at(p).0));
    let soft = 0.85 + 0.42 * near.clamp(0., 40.);
    let (mut sum, mut y, mut bank) = (0., 0., 0.);
    for w in &WAYS {
        let (d, h) = w.at(p);
        let k = (d - near + soft).powi(-4);
        sum += k;
        y += h * k;
        bank += w.bank * k;
    }
    (y, bank) = (y / sum, bank / sum);
    // The rim wanders, but never into the trail.
    let far = near + rag.max(-0.5) * smooth(-1.5, 1., near);
    let steep = BANK * bank;
    let wall = smooth(-0.1, 3.1, far) * steep * 0.86 + smooth(2.2, 7., far) * steep * 0.14;
    let wide = (far - 5.).max(0.);
    let hills = fbm(vec3(p.x, 11., p.y) * 0.028) * smooth(6., 34., far) * 11.
        + noise(vec3(p.x, 17., p.y) * 0.17) * smooth(3., 9., far) * 1.3;
    let calm = LEVEL
        .iter()
        .fold(1.0f32, |m, (c, r)| m.min(smooth(r * 0.86, r + 5., p.distance(flat(*c)))));
    let bumps = calm
        * (fbm(vec3(p.x, 29., p.y) * 0.11) * 0.52 + noise(vec3(p.x, 31., p.y) * 0.43) * 0.13);
    y += wall + wide.min(70.) * 0.19 + hills + bumps;
    // First every rim, then every hole: a room next door must not fill one in.
    let cuts: Vec<(Cut, f32)> = (CUTS.iter().map(|c| (*c, c.sd(p) + noise(vec3(p.x, 5., p.y) * 0.5) * 0.24)).filter(|(_, d)| *d < 16.)).collect();
    for (c, d) in &cuts {
        let high = y.max(c.rim.min(y + 30.) * smooth(-0.5, 3., near) + y * (1. - smooth(-0.5, 3., near)));
        y = high + (y - high) * smooth(4., 15., *d);
    }
    for (c, d) in &cuts {
        let bed = c.floor + fbm(vec3(p.x, 37., p.y) * 0.3) * 0.3;
        y = y.min(y + (bed - y) * (1. - smooth(-0.35, c.side, *d)));
    }
    Ground { far, y }
}
pub(super) fn height(p: Vec2) -> f32 {
    ground(p).y
}
/// Level of the water over a place, if there is any.
fn wet(p: Vec2) -> Option<f32> {
    let mut all = WATER.iter().filter(|(lo, hi, ..)| p.cmpge(*lo).all() && p.cmple(*hi).all());
    all.next().map(|w| w.2)
}
fn trail(p: Vec2) -> f32 {
    let q = p + vec2(noise(vec3(p.x, 51., p.y) * 0.2), noise(vec3(p.x, 53., p.y) * 0.2)) * 1.3;
    let near = TRAIL.iter().flat_map(|l| l.windows(2)).fold(f32::MAX, |m, s| {
        let d = s[1] - s[0];
        let t = ((q - s[0]).dot(d) / d.length_squared()).clamp(0., 1.);
        m.min((q - s[0] - d * t).length())
    });
    1. - smooth(0.7, 1.9, near)
}

const LO: Vec2 = vec2(-198., -258.);
const HI: Vec2 = vec2(228., 390.);
const STEP: f32 = 1.5;
/// Cells along the side of a block that is drawn as one where nobody walks.
const BLOCK: usize = 4;

struct Grid {
    nx: usize,
    nz: usize,
    y: Vec<f32>,
    far: Vec<f32>,
    rough: Vec<bool>,
}
impl Grid {
    fn new() -> Self {
        let n = ((HI - LO) / STEP).as_ivec2();
        let (nx, nz) = (n.x as usize + 1, n.y as usize + 1);
        let at = |i: usize, j: usize| LO + vec2(i as f32, j as f32) * STEP;
        let all: Vec<_> = (0..nx * nz).map(|k| ground(at(k % nx, k / nx))).collect();
        let (bx, bz) = (nx / BLOCK, nz / BLOCK);
        let rough = (0..bx * bz)
            .map(|k| {
                let (i, j) = (k % bx * BLOCK, k / bx * BLOCK);
                (0..=BLOCK).all(|v| (0..=BLOCK).all(|u| all[(j + v) * nx + i + u].far > 8.5))
                    && CUTS.iter().all(|c| c.sd(at(i + BLOCK / 2, j + BLOCK / 2)) > 7.)
            })
            .collect();
        let mut g = Self {
            nx,
            nz,
            y: all.iter().map(|g| g.y).collect(),
            far: all.iter().map(|g| g.far).collect(),
            rough,
        };
        // Fine cells follow the straight edge of a rough neighbour.
        let source = g.y.clone();
        for k in 0..bx * bz {
            if !g.rough[k] {
                continue;
            }
            let (i, j) = (k % bx * BLOCK, k / bx * BLOCK);
            let corner = |u: usize, v: usize| source[(j + v) * nx + i + u];
            for s in 1..BLOCK {
                let t = s as f32 / BLOCK as f32;
                for e in [0, BLOCK] {
                    g.y[(j + e) * nx + i + s] = corner(0, e) * (1. - t) + corner(BLOCK, e) * t;
                    g.y[(j + s) * nx + i + e] = corner(e, 0) * (1. - t) + corner(e, BLOCK) * t;
                }
            }
        }
        g
    }
    fn point(&self, i: usize, j: usize) -> Vec3 {
        let k = j * self.nx + i;
        let p = vec3(LO.x + i as f32 * STEP, self.y[k], LO.y + j as f32 * STEP);
        // The banks are rock: their facets wander. The trail stays put.
        let loose = smooth(1.1, 2.6, self.far[k]) * 0.62;
        let q = vec3(p.x, 0., p.z) * 0.63;
        p + vec3(noise(q), noise(q + Vec3::splat(9.)) * 0.9, noise(q + Vec3::splat(5.))) * loose
    }
    fn normal(&self, i: usize, j: usize, r: usize) -> Vec3 {
        let (i0, i1) = (i.saturating_sub(r), (i + r).min(self.nx - 1));
        let (j0, j1) = (j.saturating_sub(r), (j + r).min(self.nz - 1));
        let x = self.point(i1, j) - self.point(i0, j);
        let z = self.point(i, j1) - self.point(i, j0);
        z.cross(x).normalize_or(Y)
    }
}

fn grid() -> &'static Grid {
    static GRID: std::sync::OnceLock<Grid> = std::sync::OnceLock::new();
    GRID.get_or_init(Grid::new)
}
/// The ground as it was built, with its facets. Good for whoever stands on it.
pub(super) fn stand(p: Vec2) -> Vec3 {
    let g = grid();
    let at = (p - LO) / STEP;
    let (i, j) = (at.x.floor() as usize, at.y.floor() as usize);
    let (x, z) = (at.x.fract(), at.y.fract());
    let q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| g.point(i, j).y);
    let y = if (q[0] - q[2]).abs() <= (q[1] - q[3]).abs() {
        if z > x { q[0] + (q[1] - q[0]) * z + (q[2] - q[1]) * x } else { q[0] + (q[3] - q[0]) * x + (q[2] - q[3]) * z }
    } else if x + z < 1. {
        q[0] + (q[3] - q[0]) * x + (q[1] - q[0]) * z
    } else {
        q[2] + (q[1] - q[2]) * (1. - x) + (q[3] - q[2]) * (1. - z)
    };
    vec3(p.x, y, p.y)
}

/// Stands of grass to hide in, each beside something that is watched.
const REEDS: [(Vec2, f32); 7] = [
    (vec2(-9.4, -36.), 1.9),
    (vec2(83.4, -3.4), 2.),
    (vec2(105.4, 79.4), 2.),
    (vec2(-98., 166.), 1.8),
    (vec2(-107.4, 156.4), 2.),
    (vec2(33.4, 169.6), 2.3),
    (vec2(63.8, 242.), 2.2),
];
pub(super) fn reeds(b: &mut Builder) {
    for (k, (c, r)) in REEDS.into_iter().enumerate() {
        let mut t = terrain::Thicket { center: stand(c), radius: r, reeds: vec![] };
        let n = (r / 0.42) as i32 + 1;
        for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))) {
            let h = |s: i32| hash(i + 40 * k as i32, j, s + 480);
            let p = c + vec2(i as f32 + h(1) * 0.7 - 0.35, j as f32 + h(2) * 0.7 - 0.35) * 0.42;
            let in_the_way = b.footprints.iter().any(|f| (p - f.center).abs().cmple(f.half + 0.3).all())
                || b.level.items.iter().any(|i| i.pos.xz().distance(p) < 1.5);
            if p.distance(c) + 0.3 * h(8) > r || in_the_way {
                continue;
            }
            let tall = 0.84 + 0.24 * h(7);
            let xf = Mat4::from_scale_rotation_translation(vec3(1., tall, 1.), Quat::from_rotation_y(h(3) * TAU), stand(p));
            t.reeds.push(terrain::Reed { xf, tint: Vec3::splat(0.9 + 0.12 * h(5)), kind: (h(4) * 1.99) as usize });
        }
        b.level.thickets.push((b.area, t));
    }
}

pub(super) fn build(b: &mut Builder) {
    let old = b.area;
    let g = grid();
    land(b, g);
    water(b);
    b.area = Area::Vista;
    woods(b);
    b.area = old;
    falls(b);
}

fn land(b: &mut Builder, g: &Grid) {
    let mut parts: BTreeMap<Mat, Buf> = BTreeMap::new();
    let mut hulls = [Buf::default(), Buf::default(), Buf::default()];
    let bx = g.nx / BLOCK;
    let mut cell = |i: usize, j: usize, n: usize| {
        let ids = [(i, j), (i, j + n), (i + n, j + n), (i + n, j)];
        let q = ids.map(|(i, j)| g.point(i, j));
        let split = (q[0].y - q[2].y).abs() <= (q[1].y - q[3].y).abs();
        let tris = if split { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
        for t in tris {
            let p = t.map(|k: usize| q[k]);
            let face = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Y);
            let mid = (p[0] + p[1] + p[2]) / 3.;
            let far = g.far[ids[t[0]].1 * g.nx + ids[t[0]].0];
            let mat = if face.y > 0.72 { Mat::Ground } else { Mat::Rock };
            let m = parts.entry(mat).or_insert_with(|| Buf {
                uv_scale: if mat == Mat::Ground { 9. } else { 7. },
                ..Default::default()
            });
            let out = t.map(|k| {
                let v = q[k];
                let smooth_n = g.normal(ids[k].0, ids[k].1, n);
                let normal = smooth_n.lerp(face, smooth(0.95, 0.6, face.y) * 0.5).normalize_or(face);
                let uv = if mat == Mat::Ground { [v.x / 9., v.z / 9.] } else { box_uv(v, face, 7.) };
                m.vert(v, normal, uv, tone(v, normal, mat), 0.)
            });
            m.tri(out[0], out[1], out[2]);
            let wet = wet(mid.xz()).is_some_and(|w| mid.y < w);
            let h = &mut hulls[if wet { 2 } else { (mat == Mat::Rock || far > 3.) as usize }];
            let out = p.map(|v| h.vert(v, face, [0.; 2], Vec3::ONE, 0.));
            h.tri(out[0], out[1], out[2]);
        }
    };
    for (k, rough) in g.rough.iter().enumerate() {
        let (i, j) = (k % bx * BLOCK, k / bx * BLOCK);
        if *rough {
            cell(i, j, BLOCK);
        } else {
            (0..BLOCK * BLOCK).for_each(|c| cell(i + c % BLOCK, j + c / BLOCK, 1));
        }
    }
    for (h, s) in hulls.iter().zip([Surface::Grass, Surface::Stone, Surface::Water]) {
        let col = b.mesh_hull(h, s);
        b.level.slopes.push(col);
    }
    for (mat, g) in parts {
        terrain::split_into_cells(b, mat, &g);
    }
}

/// Leaf litter in the shade, moss on the shoulders of the rock, dark wet
/// stone above the water and pale gravel along its edge.
fn tone(v: Vec3, n: Vec3, mat: Mat) -> Vec3 {
    let p = v.xz();
    let patch = fbm(vec3(p.x, 61., p.y) * 0.09) * 0.5 + 0.5;
    let above = wet(p).map_or(9., |w| v.y - w);
    if mat == Mat::Ground {
        let c = terrain::sward(p) * vec3(0.86, 0.98, 0.84);
        // No sun in the cave: only trodden earth.
        let c = c.lerp(vec3(0.33, 0.31, 0.3), smooth(-154., -161., p.y));
        let c = c.lerp(vec3(0.5, 0.41, 0.3), smooth(0.6, 0.86, patch) * 0.55);
        let c = c.lerp(vec3(0.62, 0.52, 0.39), trail(p) * 0.82);
        let shore = (1. - smooth(0.05, 0.7, above)) * smooth(-2.6, -0.2, above);
        let c = c.lerp(vec3(0.74, 0.7, 0.57), shore * 0.8);
        return c.lerp(vec3(0.3, 0.42, 0.36), 1. - smooth(-2.8, -0.6, above));
    }
    let c = terrain::strata(v) * vec3(0.78, 0.84, 0.8);
    let moss = smooth(0.2, 0.68, n.y + (patch - 0.5) * 0.7);
    let c = c.lerp(vec3(0.42, 0.63, 0.33), moss * 0.82);
    c * (1. - 0.34 * (1. - smooth(0., 1.3, above)))
}

fn water(b: &mut Builder) {
    for (lo, hi, y, deep) in WATER {
        const SIZE: f32 = 1.5;
        let n = ((hi - lo) / SIZE).as_ivec2();
        let mut all: BTreeMap<(i32, i32), Buf> = BTreeMap::new();
        for k in 0..n.x * n.y {
            let c = lo + (vec2((k % n.x) as f32, (k / n.x) as f32) + 0.5) * SIZE;
            let depth = |x: f32, z: f32| y - height(c + vec2(x, z) * SIZE);
            let under = [(0., 0.), (0.8, 0.8), (-0.8, 0.8), (0.8, -0.8), (-0.8, -0.8)];
            if !under.iter().any(|(x, z)| depth(*x, *z) > 0.) {
                continue;
            }
            let q = [(-0.5, 0.5), (0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)];
            let uv = q.map(|(x, z)| [depth(x, z), 0.]);
            let q = q.map(|(x, z)| vec3(c.x + x * SIZE, y, c.y + z * SIZE));
            let key = ((c.x / 32.).floor() as i32, (c.y / 32.).floor() as i32);
            all.entry(key).or_default().quad(q, Y, uv, [1.; 4]);
        }
        for (k, g) in all {
            let at = vec3(k.0 as f32 * 32. + 1., y, k.1 as f32 * 32. + 1.);
            b.buf(Mat::Water, at).append(&g, Mat4::IDENTITY);
        }
        if deep {
            b.level.pools.push(Aabb::new(vec3(lo.x, y - 12., lo.y), vec3(hi.x, y, hi.y)));
        }
    }
}

/// Clear sky over the basket lines and the long views.
const LINES: [(Vec3, Vec3, f32); 5] = [
    (vec3(-79., 19., 98.), vec3(-24., 10.4, 13.), 8.),
    (vec3(18., 24., 187.), vec3(18., 16., 11.), 8.),
    (vec3(0., 14., -88.), vec3(0., 20., 30.), 7.),
    (vec3(-37., 10., 0.), vec3(-62., 13., 0.), 9.),
    (vec3(82.75, 49., 155.), vec3(15., 24., 205.), 8.),
];
fn room(p: Vec2) -> f32 {
    LINES.iter().fold(f32::MAX, |m, (a, c, r)| {
        let d = flat(*c - *a);
        let t = ((p - flat(*a)).dot(d) / d.length_squared()).clamp(0., 1.);
        m.min((p - flat(*a) - d * t).length() - r)
    })
}

/// Crowns on the banks and the ridges. They close over the gullies and
/// stand back from every line where something hangs or flies.
fn woods(b: &mut Builder) {
    let pitch = 8.2;
    let n = ((HI - LO) / pitch).as_ivec2();
    for k in 0..n.x * n.y {
        let (i, j) = (k % n.x, k / n.x);
        let h = |s: i32| hash(i, j, 400 + s);
        let p = LO + (vec2(i as f32, j as f32) + vec2(h(1), h(2)) * 0.8) * pitch;
        let g = ground(p);
        if !(3.4..64.).contains(&g.far) || h(3) < 0.16 + g.far * 0.0078 || wet(p).is_some_and(|w| g.y < w) {
            continue;
        }
        let steep = (height(p + Vec2::X) - g.y).abs().max((height(p + Vec2::Y) - g.y).abs());
        if steep > 1.7 || CUTS.iter().any(|c| c.sd(p) < 4.5) {
            continue;
        }
        let tall = 7. + 11. * h(4) + 9. * smooth(10., 30., g.far) * h(5);
        let wide = (3. + 2.9 * h(6)).min((g.far + 1.2) * 0.9).min(room(p) * 0.6);
        if wide < 2. {
            continue;
        }
        let share = if g.far < 12. { 0.3 } else { 0.15 };
        let hue = if h(7) < 0.05 { 1.9 } else { 0.05 + h(8) * 0.4 };
        terrain::far_tree(b, vec3(p.x, g.y - 0.4, p.y), tall, wide, hue, share, 9000 + k as u32);
    }
}

/// Ferns and broad leaves at the foot of the banks, rushes by the water and
/// grass wherever feet have not worn it away.
fn undergrowth(b: &mut Builder) {
    let mut spots = vec![];
    let n = ((HI - LO) / 1.12).as_ivec2();
    let blocked = |b: &Builder, p: Vec2, y: f32, r: f32| {
        b.footprints.iter().any(|f| (f.y - y).abs() < 2. && (p - f.center).abs().cmple(f.half + r).all())
    };
    for k in 0..n.x * n.y {
        let (i, j) = (k % n.x, k / n.x);
        let h = |s: i32| hash(i, j, 50 + s);
        let p = LO + (vec2(i as f32, j as f32) + vec2(h(1), h(2)) * 0.9) * 1.12;
        let g = ground(p);
        if g.far > 9. {
            continue;
        }
        let over = wet(p).map_or(9., |w| g.y - w);
        let e = 0.5;
        let d = |x: f32, z: f32| height(p + vec2(x, z));
        let slope = vec3(d(-e, 0.) - d(e, 0.), 2. * e, d(0., -e) - d(0., e)).normalize();
        let at = vec3(p.x, g.y, p.y);
        let calm = LEVEL.iter().all(|(c, r)| p.distance(flat(*c)) > *r * 0.96);
        if (-0.5..0.35).contains(&over) {
            if h(3) < 0.05 && slope.y > 0.7 {
                terrain::irises(b, at, 0.75 + 0.45 * h(4), k as u32);
            }
            continue;
        }
        if over < 0.35 || slope.y < 0.74 {
            continue;
        }
        let side = smooth(-3.4, -0.6, g.far);
        if calm && side > 0.2 && h(5) < 0.045 * side && !blocked(b, p, g.y, 0.9) && REEDS.iter().all(|(c, r)| c.distance(p) > r + 0.6) {
            match (h(6) * 6.) as i32 {
                0..=2 => terrain::fern(b, at - Y * 0.06, 0.7 + 0.7 * h(7), k as u32),
                3 | 4 => terrain::broad_herb(b, at - Y * 0.05, 0.6 + 0.5 * h(7), k as u32),
                _ => terrain::bush(b, at, 0.5 + 0.5 * h(7), h(8) * 0.5, k as u32),
            }
        }
        if g.far < 4. && p.y > -157. && trail(p) < 0.45 && h(9) > 0.16 && !blocked(b, p, g.y, 0.05) {
            spots.push((at, slope));
        }
    }
    terrain::sow(b, &spots);
}

/// Vines over the banks, and stones that came down from them.
pub(super) fn dress(b: &mut Builder) {
    undergrowth(b);
    // Nobody finds a stone under their feet.
    let taken: Vec<Vec2> = (b.level.checkpoints.iter().map(|c| c.pos.xz()))
        .chain(b.level.spawns.iter().map(|s| s.pos.xz()))
        .chain(b.level.items.iter().map(|i| i.pos.xz()))
        .chain(b.level.usables.iter().map(|u| u.pos.xz()))
        .chain(b.level.watches.iter().flat_map(|(_, w)| if let Watch::Round(a, b) = w { vec![a.xz(), b.xz(), ((*a + *b) / 2.).xz()] } else { vec![] }))
        .collect();
    let pitch = 3.1;
    let n = ((HI - LO) / pitch).as_ivec2();
    let mut kept: Vec<Vec2> = vec![];
    for k in 0..n.x * n.y {
        let (i, j) = (k % n.x, k / n.x);
        let h = |s: i32| hash(i, j, 700 + s);
        let p = LO + (vec2(i as f32, j as f32) + vec2(h(1), h(2)) * 0.9) * pitch;
        let g = ground(p);
        if g.far > 4. || g.far < 0.2 {
            continue;
        }
        let d = |x: f32, z: f32| ground(p + vec2(x, z)).far;
        let out = -vec2(d(0.8, 0.) - d(-0.8, 0.), d(0., 0.8) - d(0., -0.8)).normalize_or(Vec2::X);
        let out = vec3(out.x, 0., out.y);
        if g.far < 1. {
            if h(3) < 0.3 && wet(p).is_none_or(|w| g.y > w - 0.6) {
                let r = 0.35 + 0.75 * h(4);
                let q = vec3(p.x, g.y, p.y) - out * r * 0.5;
                let near = taken.iter().any(|t| t.distance(p) < 2.6) || b.footprints.iter().any(|f| (p - f.center).abs().cmple(f.half + 0.8).all());
                if near || CUTS.iter().any(|c| c.sd(p) < 2.) {
                    continue;
                }
                // Part of the hillside: nothing her hands could use as a first rung.
                let g = terrain::boulder(q, vec3(r, r * 0.72, r * 0.9), k);
                b.buf(Mat::Rock, q).append(&g, Mat4::IDENTITY);
                let col = b.mesh_hull(&g, Surface::Stone);
                b.level.slopes.push(col);
            }
            continue;
        }
        if !(2.2..3.6).contains(&g.far) || h(5) < 0.3 || kept.iter().any(|q| q.distance(p) < 4.6) {
            continue;
        }
        let low = height(p + vec2(out.x, out.z) * (g.far + 0.4));
        let long = g.y - low;
        if long < 2.6 || CUTS.iter().any(|c| c.sd(p).abs() < 1.6) {
            continue;
        }
        kept.push(p);
        let side = Y.cross(out);
        let at = vec3(p.x, g.y + 0.25, p.y) + out * 0.5;
        terrain::curtain(b, at - side * 1.5, at + side * 1.5, (out + Y * 0.25).normalize(), (long * 0.72).min(5.2), h(6) < 0.25, 7300 + k as u32);
    }
}

/// Where the rain comes over the rocks: a place on the water, the way to
/// the cliff, how high it falls and how wide.
const FALLS: [(Vec2, Vec2, f32, f32); 15] = [
    (vec2(-43., 168.), vec2(0., 1.), 14., 3.4),
    (vec2(20., 174.), vec2(0., 1.), 12., 1.7),
    (vec2(100., 166.), vec2(0., 1.), 24., 2.6),
    (vec2(109., 166.), vec2(0.3, 1.), 22., 1.3),
    (vec2(-96., 25.), vec2(-1., 0.), 9., 1.9),
    (vec2(-96., 123.), vec2(-1., 0.), 10., 2.4),
    (vec2(-69., 200.), vec2(0., 1.), 9., 2.),
    (vec2(96., 25.), vec2(1., 0.), 9., 1.9),
    (vec2(96., 50.), vec2(1., 0.), 11., 3.),
    (vec2(70., 150.), vec2(0., -1.), 11., 2.),
    (vec2(55., 6.), vec2(0., 1.), 7., 1.8),
    (vec2(0., 126.), vec2(1., 0.), 10., 2.),
    (vec2(21., 289.), vec2(0., 1.), 13., 2.6),
    (vec2(48., 265.), vec2(-1., 0.), 9., 2.),
    (vec2(-3., -68.), vec2(1., 0.), 7., 1.5),
];
fn falls(b: &mut Builder) {
    for (from, dir, up, w) in FALLS {
        let dir = dir.normalize();
        let y = wet(from).unwrap_or(height(from));
        let (mut p, mut shore) = (from, from);
        for _ in 0..160 {
            let h = height(p);
            if h >= y + up {
                break;
            }
            if h < y - 0.05 {
                shore = p;
            }
            p += dir * 0.3;
        }
        let top = height(p).min(y + up) + 0.25;
        let out = -vec3(dir.x, 0., dir.y);
        terrain::waterfall(b, vec3(p.x, top, p.y) + out * 0.2, out, w, top - y, p.distance(shore) + 0.9);
    }
}
