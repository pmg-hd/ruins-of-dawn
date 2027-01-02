//! Finds the places where each animal belongs in the data of the level: flowers, bare ground, ruins, treetops, shade, water and lamps.
use super::{Breeze, Dice, gliders::Circle};
use crate::{
    chapter::Chapter,
    types::*,
    world::{
        level::{
            build::{Collider, Level, Mat, Move, Shape},
            shapes::rgba,
            sky,
        },
        physics::{Physics, Surface},
        terrain::plant_models,
    },
};
use glam::Vec3Swizzles;
use std::collections::HashSet;

/// Head of a flower.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bloom {
    at: Vec3,
    phase: f32,
}
impl Bloom {
    /// Where the wind and Kaia push it: the same as `sway` in `mesh.wgsl`.
    pub fn now(&self, t: f32, guest: Vec3, air: &Breeze) -> Vec3 {
        const WEIGHT: f32 = 0.9;
        let p = self.at;
        let q = p.xz() - air.way * 1.6;
        let gust = 0.55 + 0.27 * (q.x * 0.21 + q.y * 0.16).sin() + 0.18 * (q.x * 0.13 - q.y * 0.31 + 1.7).sin();
        let flutter = (p.x * 1.7 + p.z * 2.3 + t * 3.1 + self.phase * 6.28).sin();
        let flat = air.wind.with_y(0.0);
        let force = (flat.length() * 0.084).min(0.46);
        let lean = flat.normalize_or_zero() * force * gust;
        let tremble = flutter * (0.35 + 3.4 * force);
        let mut q = p + (lean + vec3(0.045 * tremble, -0.27 * force * gust, -0.035 * tremble)) * WEIGHT;
        let away = (p - guest).with_y(0.0);
        let d = away.length();
        let step = |a: f32, b: f32, x: f32| crate::world::terrain::smooth(a, b, x);
        let near = step(1.05, 0.25, d) * step(1.6, 0.8, (p.y - guest.y).abs()) * WEIGHT;
        q += away / d.max(0.05) * near * 0.42;
        q.y -= near * 0.22;
        q
    }
}

/// Points to stand on, close to each other.
#[derive(Clone, Debug, Default)]
pub struct Site {
    pub center: Vec3,
    /// Every spot belongs to one site only.
    pub spots: Vec<Vec3>,
    /// Built of pale stone, where light plumage does not show.
    pub pale: bool,
}
/// Block of stone in the sun.
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub at: Vec3,
    pub half: Vec3,
    pub rot: Quat,
}
/// Border between bare earth and thick grass.
#[derive(Clone, Debug, Default)]
pub struct Glade {
    pub open: Vec<Vec3>,
    pub cover: Vec<Vec3>,
    pub turf: Turf,
}
/// Meadow next to falling water.
#[derive(Clone, Copy, Debug)]
pub struct Shore {
    pub at: Vec3,
    pub water: Vec3,
}

#[derive(Default)]
pub struct Habitat {
    pub sites: Vec<Site>,
    pub patches: Vec<Vec<Bloom>>,
    pub stones: Vec<Stone>,
    pub glades: Vec<Glade>,
    pub shores: Vec<Shore>,
    /// Foot of each tree.
    pub shades: Vec<Vec3>,
    /// Lights inside the temple.
    pub lamps: Vec<Vec3>,
    /// The air around them, out of the way of what lies on the floor.
    pub halls: Vec<Vec3>,
    pub sky: Vec<Circle>,
}


/// Keeps what lies farther than `gap` from everything kept before.
fn apart<T>(list: impl IntoIterator<Item = T>, gap: f32, at: impl Fn(&T) -> Vec3) -> Vec<T> {
    let mut out: Vec<T> = vec![];
    for t in list {
        if out.iter().all(|o| at(o).distance(at(&t)) > gap) {
            out.push(t);
        }
    }
    out
}

/// Nothing was built on top: some grass is buried under the temple, and birds need a way in. From both ends, because a ray that starts inside of a
/// box does not see it.
pub fn open_air(ph: &Physics, p: Vec3) -> bool {
    let (low, high) = (p + Vec3::Y * 0.3, p + Vec3::Y * 14.0);
    ph.ray(high, Vec3::NEG_Y, 13.7).is_none() && ph.ray(low, Vec3::Y, 13.7).is_none()
}

/// The way Kaia walks, as points one metre apart.
struct Route(Vec<Vec3>, Chapter);
impl Route {
    fn outdoors(&self, p: Vec3) -> bool {
        // The light changes some steps behind the door of the temple, and birds have no business in its porch.
        let porch = if self.1 == Chapter::Prologue { 8.0 } else { 0.0 };
        self.light(p + Vec3::Z * porch).indoor < 0.02
    }
    fn light(&self, p: Vec3) -> Environment {
        sky::environment(self.1, p)
    }
    fn new(level: &Level) -> Self {
        let legs = level.route.iter().filter(|l| l.how == Move::Walk);
        let steps = |a: Vec3, b: Vec3| (0..=(a.distance(b) as i32)).map(move |k| a + (b - a).normalize_or_zero() * k as f32);
        Self(legs.flat_map(|l| steps(l.from, l.to)).collect(), level.chapter)
    }
    fn near(&self, p: Vec3, reach: f32) -> bool {
        self.0.iter().any(|q| q.distance_squared(p) < reach * reach)
    }
}

/// Question for the visible geometry: how high does it reach at `at`, between `at.y + range.0` and `at.y + range.1`?
struct Probe {
    at: Vec3,
    range: (f32, f32),
    leaves: bool,
    /// Asked for this round of the great birds, not for a perch.
    round: Option<usize>,
    top: Option<Vec3>,
    /// What it is made of, and the upward part of the normal there.
    mat: Mat,
    flat: f32,
}
impl Probe {
    fn new(at: Vec3, range: (f32, f32), leaves: bool) -> Self {
        Self { at, range, leaves, round: None, top: None, mat: Mat::Stone, flat: 0.0 }
    }
}
/// Answers all the probes in one pass over the triangles.
fn sound(level: &Level, probes: &mut [Probe]) {
    let solid = |m: Mat| !matches!(m, Mat::Vine | Mat::Banner | Mat::Grass | Mat::Fall | Mat::Streak | Mat::Shaft | Mat::Mist | Mat::Water);
    probes.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    for (mat, g) in level.chunks.iter().flat_map(|c| &c.model).filter(|(m, _)| solid(**m)) {
        for t in g.idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(g.verts[i as usize].pos));
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            let from = probes.partition_point(|p| p.at.x < lo.x);
            for p in probes[from..].iter_mut().take_while(|p| p.at.x <= hi.x) {
                if p.at.z < lo.z || p.at.z > hi.z || (*mat == Mat::Leaf && !p.leaves) {
                    continue;
                }
                let n = (b - a).cross(c - a);
                let inside = |p0: Vec3, p1: Vec3| ((p1 - p0).cross(p.at - p0)).y * n.y.signum() >= 0.0;
                if n.y.abs() < 1e-7 || !(inside(a, b) && inside(b, c) && inside(c, a)) {
                    continue;
                }
                let y = a.y + ((a.x - p.at.x) * n.x + (a.z - p.at.z) * n.z) / n.y;
                if y > p.at.y + p.range.0 && y < p.at.y + p.range.1 && p.top.is_none_or(|t| y > t.y) {
                    (p.top, p.mat, p.flat) = (Some(p.at.with_y(y)), *mat, n.y.abs() / n.length());
                }
            }
        }
    }
}

/// Ground covered by grass, in cells.
#[derive(Clone, Debug, Default)]
pub struct Turf(HashSet<(i32, i32)>);
impl Turf {
    const CELL: f32 = 0.45;
    fn new(tufts: &[Vec3]) -> Self {
        Self(tufts.iter().map(|p| Self::cell(*p)).collect())
    }
    fn cell(p: Vec3) -> (i32, i32) {
        ((p.x / Self::CELL).floor() as i32, (p.z / Self::CELL).floor() as i32)
    }
    fn around(&self, p: Vec3, reach: i32) -> impl Iterator<Item = (i32, i32)> + '_ {
        let (x, z) = Self::cell(p);
        (-reach..=reach).flat_map(move |i| (-reach..=reach).map(move |j| (i, j))).filter(move |(i, j)| self.0.contains(&(x + i, z + j)))
    }
    pub fn bare(&self, p: Vec3) -> bool {
        self.around(p, 1).next().is_none()
    }
    /// Where the closest grass is, if it grows next to `p` but not on it.
    pub fn border(&self, p: Vec3) -> Option<Vec3> {
        let side: Vec3 = self.around(p, 2).map(|(i, j)| vec3(i as f32, 0.0, j as f32)).sum();
        (self.bare(p) && side != Vec3::ZERO).then(|| side.normalize())
    }
}
struct Lawns {
    turf: Turf,
    tufts: Vec<Vec3>,
}
impl Lawns {
    fn new(level: &Level) -> Self {
        let low = level.lawns.iter().flat_map(|(_, l)| &l.tufts).map(|t| t.xf.w_axis.truncate());
        let tufts: Vec<Vec3> = low.chain(level.thickets.iter().flat_map(|(_, t)| &t.reeds).map(|r| r.foot())).collect();
        Self { turf: Turf::new(&tufts), tufts }
    }
}

impl Habitat {
    pub fn find(level: &Level, ph: &Physics, dice: &mut Dice) -> Self {
        let route = Route::new(level);
        let lawns = Lawns::new(level);
        let mut probes = vec![];
        ground_spots(&route, &lawns.turf, ph, dice, &mut probes);
        tops(level, &route, &mut probes);
        let mut sky = circles(level, &route, dice);
        for (k, c) in sky.iter().enumerate() {
            probes.extend(c.ring().map(|p| Probe { round: Some(k), ..Probe::new(p, (-1e4, 1e4), true) }));
        }
        sound(level, &mut probes);
        for (k, top) in probes.iter().filter_map(|p| p.round.zip(p.top)) {
            sky[k].center.y = sky[k].center.y.max(top.y + 7.0);
        }
        let perches = probes.iter().filter(|p| p.round.is_none() && (p.leaves || p.flat > 0.72)).filter_map(|p| Some((p.top? - Vec3::Y * if p.leaves { 0.06 } else { 0.0 }, pale(p.mat))));
        let spots = perches.filter(|p| open_air(ph, p.0)).collect();
        let lamps = lamps(level, &route);
        Self {
            patches: patches(level, &route, ph),
            stones: stones(level, &route, ph),
            glades: glades(level, &route, &lawns, ph, dice),
            shores: shores(level, &route, &lawns),
            shades: apart(trees(level).map(|(foot, _)| foot).filter(|p| route.near(*p, 14.0) && (level.chapter != Chapter::Home || route.outdoors(*p))), 5.0, |p| *p),
            halls: lamps.iter().map(|p| hall(*p, ph)).collect(),
            lamps,
            sky,
            sites: sites(spots, dice),
        }
    }
}

/// Where people walk there is no grass, and small birds show.
fn ground_spots(route: &Route, turf: &Turf, ph: &Physics, dice: &mut Dice, out: &mut Vec<Probe>) {
    for p in route.0.iter().filter(|p| route.outdoors(**p)) {
        for _ in 0..3 {
            // A little to the side, where Kaia does not hide them from the camera.
            let (a, r) = (dice.around(), dice.range(1.0, 3.6));
            let q = *p + vec3(a.sin(), 0.0, a.cos()) * r;
            let Some(h) = ph.ray(q + Vec3::Y, Vec3::NEG_Y, 1.6) else { continue };
            if h.normal.y > 0.93 && turf.bare(q) {
                out.push(Probe::new(h.point, (-0.08, 0.1), false));
            }
        }
    }
}

fn trees(level: &Level) -> impl Iterator<Item = (Vec3, f32)> {
    level.colliders.iter().filter(|c| c.surface == Surface::Wood).filter_map(|c| match c.shape {
        Shape::Box { center, half, .. } if half.y > 0.8 => Some((center.with_y(center.y - half.y + 0.5), half.y * 2.0 - 0.5)),
        _ => None,
    })
}

/// Tops of columns, balustrades, ruins and trees.
fn tops(level: &Level, route: &Route, out: &mut Vec<Probe>) {
    let burning = |p: Vec3| level.fires.iter().any(|f| (f.pos - p).with_y(0.0).length() < 1.3);
    for c in level.colliders.iter().filter(|c| c.surface == Surface::Stone) {
        let Collider { shape: Shape::Box { center, half, rot }, .. } = c else { continue };
        let top = *center + *rot * (Vec3::Y * half.y);
        if half.x.min(half.z) > 1.1 || !route.outdoors(top) || burning(top) || !route.near(top, 13.0) {
            continue;
        }
        let along = |h: f32| {
            let n = ((h * 2.0 - 0.15) / 0.5).clamp(1.0, 9.0) as i32;
            (0..n).map(move |k| ((k as f32 + 0.5) / n as f32 - 0.5) * 2.0 * (h - 0.05).max(0.0))
        };
        for (x, z) in along(half.x).flat_map(|x| along(half.z).map(move |z| (x, z))) {
            out.push(Probe::new(top + *rot * vec3(x, 0.0, z), (-0.35, 0.95), false));
        }
    }
    for (foot, h) in trees(level).filter(|(foot, _)| route.outdoors(*foot) && route.near(*foot, 16.0)) {
        for d in [Vec3::ZERO, vec3(0.5, 0.0, 0.3), vec3(-0.4, 0.0, 0.5), vec3(0.1, 0.0, -0.6), vec3(-0.7, 0.0, -0.2)] {
            out.push(Probe::new(foot + d, (h, h * 3.0), true));
        }
    }
}

fn pale(m: Mat) -> bool {
    !matches!(m, Mat::Leaf | Mat::Ground | Mat::Path | Mat::Rock | Mat::Wood)
}

/// Groups the spots; the high ones come first, so that ruins and columns end up in the middle of their site.
fn sites(spots: Vec<(Vec3, bool)>, dice: &mut Dice) -> Vec<Site> {
    const REACH: f32 = 3.4;
    let ground = |p: Vec3| spots.iter().filter(|q| (q.0 - p).with_y(0.0).length() < 3.0).map(|q| q.0.y).fold(f32::MAX, f32::min);
    let mut order: Vec<(bool, usize)> = spots.iter().enumerate().map(|(k, p)| (!p.1 || p.0.y - ground(p.0) < 0.4, k)).collect();
    order.sort();
    let mut spots = apart(order.into_iter().map(|(_, k)| spots[k]), 0.36, |p| p.0);
    let centers = apart(spots.iter().map(|p| p.0), 6.0, |p| *p);
    for k in (1..spots.len()).rev() {
        spots.swap(k, dice.index(k + 1));
    }
    let mut groups: Vec<Vec<(Vec3, bool)>> = vec![vec![]; centers.len()];
    for s in spots {
        let fits = |c: &Vec3| (s.0 - *c).with_y(0.0).length() < REACH && (s.0.y - c.y).abs() < 4.0;
        let nearest = (0..centers.len()).filter(|k| fits(&centers[*k])).min_by(|a, b| centers[*a].distance(s.0).total_cmp(&centers[*b].distance(s.0)));
        if let Some(group) = nearest.map(|k| &mut groups[k]).filter(|g| g.len() < 14) {
            group.push(s);
        }
    }
    let site = |(center, g): (Vec3, Vec<(Vec3, bool)>)| Site {
        center,
        pale: g.iter().filter(|p| p.1).count() * 2 > g.len(),
        spots: g.into_iter().map(|p| p.0).collect(),
    };
    centers.into_iter().zip(groups).filter(|(_, g)| g.len() >= 5).map(site).collect()
}

fn patches(level: &Level, route: &Route, ph: &Physics) -> Vec<Vec<Bloom>> {
    // The middle of a flower has a colour of its own, and the distant version of each plant has the first flowers of the detailed one.
    let core = rgba(vec3(1.0, 0.8, 0.35), 0.9);
    let heads: Vec<Vec<Vec3>> =
        plant_models().iter().map(|[_, far]| far.values().flat_map(|g| &g.verts).filter(|v| v.color == core).map(|v| v.pos.into()).collect()).collect();
    let blooms = |l: &crate::world::terrain::Lawn| -> Vec<Bloom> {
        let all = l.tufts.iter().flat_map(|t| {
            let root = t.xf.w_axis;
            let phase = (root.x * 0.731 + root.z * 1.273).fract().abs();
            heads[t.kind].iter().map(move |h| Bloom { at: t.xf.transform_point3(*h), phase })
        });
        let all: Vec<Bloom> = all.filter(|b| open_air(ph, b.at)).collect();
        let every = all.len().div_ceil(28).max(1);
        all.into_iter().step_by(every).collect()
    };
    level.lawns.iter().filter(|(_, l)| route.near(l.center, 14.0)).map(|(_, l)| blooms(l)).filter(|b| b.len() >= 8).collect()
}

fn stones(level: &Level, route: &Route, ph: &Physics) -> Vec<Stone> {
    let list = level.colliders.iter().filter(|c| c.surface == Surface::Stone).filter_map(|c| match c.shape {
        Shape::Box { center, half, rot } if half.x.max(half.z) < 0.8 && half.x.min(half.z) > 0.24 && half.y < 0.5 => Some(Stone { at: center, half, rot }),
        _ => None,
    });
    let warm = |s: &Stone| {
        let top = s.at + s.rot * (Vec3::Y * s.half.y);
        let open = ph.ray(top + Vec3::Y * 1.5, Vec3::NEG_Y, 3.0).is_some_and(|h| (h.point.y - top.y).abs() < 0.03);
        open && route.outdoors(top) && route.near(top, 10.0) && ph.ray(top + Vec3::Y * 0.05, -route.light(top).sun_dir, 80.0).is_none()
    };
    apart(list.filter(warm), 5.0, |s| s.at)
}

/// Where the earth is bare next to thick grass, in the open.
fn glades(level: &Level, route: &Route, lawns: &Lawns, ph: &Physics, dice: &mut Dice) -> Vec<Glade> {
    let mut edge = vec![];
    for p in route.0.iter().filter(|p| route.outdoors(**p)) {
        for _ in 0..6 {
            let (a, r) = (dice.around(), dice.range(1.0, 7.0));
            let q = *p + vec3(a.sin(), 0.0, a.cos()) * r;
            let Some(h) = lawns.turf.border(q).and_then(|_| ph.ray(q + Vec3::Y * 1.5, Vec3::NEG_Y, 3.0)) else { continue };
            if h.surface == Surface::Grass && h.normal.y > 0.9 && open_air(ph, h.point) {
                edge.push(h.point);
            }
        }
    }
    let around = |list: &[Vec3], middle: Vec3, from: f32, to: f32| -> Vec<Vec3> {
        list.iter().copied().filter(|p| (from..to).contains(&p.distance(middle)) && (p.y - middle.y).abs() < 1.4).collect()
    };
    let glade = |middle: &Vec3| {
        let (open, near) = (apart([*middle].into_iter().chain(around(&edge, *middle, 0.0, 5.0)), 0.7, |p| *p), around(&lawns.tufts, *middle, 0.0, 13.0));
        let cover: Vec<Vec3> = near.iter().copied().filter(|p| p.distance(*middle) > 4.0).collect();
        (open.len() >= 4 && cover.len() > 160).then(|| (cover.len(), Glade { open, cover, turf: Turf::new(&near) }))
    };
    // Not where Kaia appears: it would flee at once.
    let quiet = |p: &Vec3| level.checkpoints.iter().all(|c| c.pos.distance(*p) > 8.0);
    let mut list: Vec<(usize, Glade)> = apart(edge.iter().copied().filter(quiet), 3.0, |p| *p).iter().filter_map(glade).collect();
    list.sort_by_key(|g| std::cmp::Reverse(g.0));
    let mut list = apart(list.into_iter().map(|g| g.1), 17.0, |g| g.open[0]);
    list.truncate(5);
    for g in &mut list {
        let every = g.cover.len().div_ceil(60);
        g.cover = g.cover.iter().copied().step_by(every).filter(|p| open_air(ph, *p)).collect();
    }
    list.retain(|g| !g.cover.is_empty());
    list
}

fn shores(level: &Level, route: &Route, lawns: &Lawns) -> Vec<Shore> {
    let near: Vec<Vec3> = lawns.tufts.iter().step_by(5).copied().filter(|t| route.near(*t, 12.0)).collect();
    let mut list: Vec<(f32, Shore)> = vec![];
    for w in &level.waterfalls {
        let foot = |t: &Vec3| w.point(0.0, 0.3).with_y(t.y);
        let Some(at) = near.iter().copied().min_by(|a, b| a.distance(foot(a)).total_cmp(&b.distance(foot(b)))) else { continue };
        list.push((at.distance(foot(&at)), Shore { at, water: foot(&at) }));
    }
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    apart(list.into_iter().filter(|s| s.0 < 45.0).map(|s| s.1), 9.0, |s| s.at)
}

fn lamps(level: &Level, route: &Route) -> Vec<Vec3> {
    let all = level.lamps.iter().map(|l| l.pos).chain(level.fires.iter().map(|f| f.pos + Vec3::Y * 0.6));
    // In Kaia's house they live in the cistern, not in her rooms.
    let wild = |p: &Vec3| level.chapter != Chapter::Home || p.y < -1.0;
    apart(all.filter(|p| wild(p) && route.light(*p).indoor > 0.7 && route.near(*p, 9.0)), 9.5, |p| *p)
}

/// Middle of a swarm that strays 1.5 m up and down.
fn hall(lamp: Vec3, ph: &Physics) -> Vec3 {
    let floor = ph.ray(lamp, Vec3::NEG_Y, 12.0).map_or(lamp.y, |h| h.point.y);
    lamp.with_y(lamp.y.max(floor + 2.8))
}

/// Rounds over the void: around the waterfalls, and now and then on the open side.
fn circles(level: &Level, route: &Route, dice: &mut Dice) -> Vec<Circle> {
    let falls = level.waterfalls.iter().map(|w| w.top + w.out * 20.0 + Vec3::Y * 4.0);
    let open = route.0.iter().filter(|p| route.outdoors(**p)).step_by(45).enumerate().map(|(k, p)| *p + vec3(if k % 3 == 2 { -44.0 } else { 40.0 }, 11.0, 14.0));
    let visible = |p: &Vec3| p.z < 225.0 || p.z > 372.0;
    apart(open.chain(falls).filter(visible), 34.0, |p| *p).into_iter().map(|c| Circle::new(c, dice)).collect()
}
