//! Generated nature: floating islands, rocks, grass, flowers, trees, vines and waterfalls.
use super::{
    level::build::{Aabb, Area, Builder, Footprint, Mat, Model, buf},
    level::shapes::{Buf, box_uv},
    physics::Surface,
};
use crate::types::*;
use std::{collections::BTreeMap, f32::consts::TAU};

// ---------- Deterministic noise ----------
pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^= h >> 15;
    (h & 0xffffff) as f32 / 16777216.0
}
/// Value noise in -1..1.
pub fn noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (i.x as i32, i.y as i32, i.z as i32);
    let mut v = 0.0;
    for k in 0..8 {
        let (a, b, c) = (k & 1, k >> 1 & 1, k >> 2 & 1);
        let w = |on: i32, t: f32| if on == 1 { t } else { 1.0 - t };
        v += hash(x + a, y + b, z + c) * w(a, u.x) * w(b, u.y) * w(c, u.z);
    }
    v * 2.0 - 1.0
}
pub fn fbm(p: Vec3) -> f32 {
    noise(p) * 0.6 + noise(p * 2.1 + Vec3::splat(17.3)) * 0.27 + noise(p * 4.3 + Vec3::splat(5.1)) * 0.13
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Small deterministic random sequence.
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9e3779b9) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn dir(&mut self) -> Vec3 {
        let (y, a) = (self.range(-1.0, 1.0), self.range(0.0, TAU));
        let r = (1.0 - y * y).max(0.0).sqrt();
        vec3(a.cos() * r, y, a.sin() * r)
    }
}

// ---------- Islands ----------
/// Floating island: a chain of discs (centre with the height of the ground, radius) hanging in the sky.
#[derive(Clone, Debug)]
pub struct Island {
    pub discs: Vec<(Vec3, f32)>,
    /// Places with an exact height: (centre, radius, height).
    pub flats: Vec<(Vec2, f32, f32)>,
    /// Dirt paths: polyline and half width.
    pub paths: Vec<(Vec<Vec2>, f32)>,
    pub bumps: f32,
    pub depth: f32,
    pub seed: f32,
    /// Metres between grid points.
    pub step: f32,
    pub solid: bool,
    /// Density of the grass: 1 covers the ground.
    pub grass: f32,
    /// Patches of grass tall enough to hide in: (centre, radius).
    pub thickets: Vec<(Vec2, f32)>,
}
impl Default for Island {
    fn default() -> Self {
        Self { discs: vec![], flats: vec![], paths: vec![], bumps: 0.35, depth: 26.0, seed: 0.0, step: 1.0, solid: true, grass: 1.0, thickets: vec![] }
    }
}

struct Spine {
    at: Vec2,
    y: f32,
    dist: f32,
}

impl Island {
    /// Closest point of the chain, by distance to the rim.
    fn spine(&self, p: Vec2) -> Spine {
        let mut best = Spine { at: Vec2::ZERO, y: 0.0, dist: f32::MAX };
        let n = self.discs.len();
        for k in 0..n.max(2) - 1 {
            let (a, ra) = self.discs[k];
            let (b, rb) = self.discs[(k + 1).min(n - 1)];
            let (pa, pb) = (vec2(a.x, a.z), vec2(b.x, b.z));
            let d = pb - pa;
            let t = ((p - pa).dot(d) / d.length_squared().max(1e-4)).clamp(0.0, 1.0);
            let (at, radius) = (pa + d * t, ra + (rb - ra) * t);
            let dist = (p - at).length() - radius;
            if dist < best.dist {
                best = Spine { at, y: a.y + (b.y - a.y) * t, dist };
            }
        }
        best
    }
    /// Signed distance to the ragged rim, negative inside.
    pub fn sdf(&self, p: Vec2) -> f32 {
        let q = vec3(p.x, self.seed, p.y);
        self.spine(p).dist + fbm(q * 0.16) * 2.2 + noise(q * 0.7) * 0.4
    }
    pub fn height(&self, p: Vec2) -> f32 {
        let s = self.spine(p);
        let q = vec3(p.x, self.seed * 3.1, p.y);
        let mut y = s.y + fbm(q * 0.09) * self.bumps * 2.0 + noise(q * 0.33) * self.bumps * 0.35;
        for (c, r, fy) in &self.flats {
            let k = 1.0 - smooth(*r, r + 3.5, (p - *c).length());
            y += (fy - y) * k;
        }
        y
    }
    /// 1 in the middle of a path, 0 on the grass.
    pub fn path(&self, p: Vec2) -> f32 {
        let wobble = noise(vec3(p.x, self.seed + 9.0, p.y) * 0.9) * 0.35;
        self.paths.iter().fold(0.0f32, |m, (pts, w)| {
            let d = pts.windows(2).fold(f32::MAX, |d, s| d.min(segment_distance(p, s[0], s[1])));
            m.max(1.0 - smooth(w * 0.7, w * 1.25, d + wobble))
        })
    }
    fn ground_tint(&self, p: Vec2) -> Vec3 {
        let n = fbm(vec3(p.x, self.seed + 40.0, p.y) * 0.07) * 0.5 + 0.5;
        meadow(n)
    }

    pub fn build(&self, b: &mut Builder) {
        let mut top = Buf { uv_scale: 9.0, ..Default::default() };
        let mut side = Buf { uv_scale: 7.0, ..Default::default() };
        self.surface(&mut top, &mut side);
        if self.solid {
            b.mesh_hull(&top, Surface::Grass);
            b.mesh_hull(&side, Surface::Stone);
        }
        split_into_cells(b, Mat::Ground, &top);
        split_into_cells(b, Mat::Rock, &side);
    }

    /// Clips a grid against the rim, then hangs the cliff from the resulting outline.
    fn surface(&self, top: &mut Buf, side: &mut Buf) {
        let mut area = Aabb::EMPTY;
        for (c, r) in &self.discs {
            area.grow(*c + vec3(r + 4.0, 0.0, r + 4.0));
            area.grow(*c - vec3(r + 4.0, 0.0, r + 4.0));
        }
        let s = self.step;
        let (nx, nz) = (((area.hi.x - area.lo.x) / s) as i32 + 1, ((area.hi.z - area.lo.z) / s) as i32 + 1);
        let origin = vec2((area.lo.x / s).floor() * s, (area.lo.z / s).floor() * s);
        let at = |i: i32, j: i32| origin + vec2(i as f32, j as f32) * s;
        let w = (nx + 1) as usize;
        let field: Vec<f32> = (0..=nz).flat_map(|j| (0..=nx).map(move |i| (i, j))).map(|(i, j)| self.sdf(at(i, j))).collect();
        let sd = |i: i32, j: i32| field[j as usize * w + i as usize];
        for j in 0..nz {
            for i in 0..nx {
                let c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| (at(i, j), sd(i, j)));
                self.cell(top, side, c);
            }
        }
    }

    fn cell(&self, top: &mut Buf, side: &mut Buf, c: [(Vec2, f32); 4]) {
        // Polygon of the corners inside plus the crossings of the rim.
        let mut poly: Vec<(Vec2, bool)> = vec![];
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            if a.1 <= 0.0 {
                poly.push((a.0, false));
            }
            if (a.1 <= 0.0) != (b.1 <= 0.0) {
                poly.push((a.0.lerp(b.0, a.1 / (a.1 - b.1)), true));
            }
        }
        if poly.len() < 3 {
            return;
        }
        let ids: Vec<u32> = poly.iter().map(|(p, _)| self.ground_vertex(top, *p)).collect();
        for k in 1..ids.len() - 1 {
            top.tri(ids[0], ids[k], ids[k + 1]);
        }
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if a.1 && b.1 {
                self.cliff(side, a.0, b.0);
            }
        }
    }

    fn ground_vertex(&self, top: &mut Buf, p: Vec2) -> u32 {
        let e = 0.6;
        let h = |x: f32, z: f32| self.height(p + vec2(x, z));
        let n = vec3(h(-e, 0.0) - h(e, 0.0), 2.0 * e, h(0.0, -e) - h(0.0, e)).normalize();
        let grass = self.ground_tint(p);
        let c = grass.lerp(vec3(0.87, 0.77, 0.6), self.path(p) * 0.92);
        let pos = vec3(p.x, self.height(p), p.y);
        top.vert(pos, n, [p.x / 9.0, p.y / 9.0], c, 0.0)
    }

    /// Point of the cliff below rim point `p` at depth fraction `t`.
    fn cliff_point(&self, p: Vec2, t: f32) -> Vec3 {
        let s = self.spine(p);
        let deep = self.depth * (0.75 + 0.35 * noise(vec3(s.at.x, self.seed, s.at.y) * 0.13));
        let q = vec3(p.x, t * deep * 0.8 + self.seed, p.y);
        // Steep near the rim, then tapering towards the spine.
        let taper = smooth(0.12, 1.0, t).powf(0.8) * 0.94;
        let rough = if t > 0.0 { noise(q * 0.35) * 1.3 + noise(q * 1.1) * 0.45 } else { 0.0 };
        let dir = (p - s.at).normalize_or(Vec2::X);
        let xz = s.at + (p - s.at) * (1.0 - taper) + dir * rough * (1.0 - taper);
        vec3(xz.x, self.height(p) - t * deep, xz.y)
    }

    /// Softened normal of the cliff: facets stay visible without a jagged terminator.
    fn cliff_normal(&self, p: Vec2, t: f32, facet: Vec3) -> Vec3 {
        let s = self.spine(p);
        let out = (p - s.at).normalize_or(Vec2::X);
        let along = vec2(-out.y, out.x) * 1.2;
        let across = self.cliff_point(p + along, t) - self.cliff_point(p - along, t);
        let down = self.cliff_point(p, (t + 0.05).min(1.0)) - self.cliff_point(p, (t - 0.05).max(0.0));
        let n = across.cross(down).normalize_or(facet);
        let n = if n.dot(facet) < 0.0 { -n } else { n };
        (n * 0.7 + facet * 0.3).normalize_or(facet)
    }

    fn cliff(&self, side: &mut Buf, a: Vec2, b: Vec2) {
        const RINGS: [f32; 10] = [0.0, 0.012, 0.05, 0.1, 0.17, 0.27, 0.4, 0.56, 0.76, 1.0];
        let grass = self.ground_tint(a) * 0.9;
        for k in 0..RINGS.len() - 1 {
            let (t0, t1) = (RINGS[k], RINGS[k + 1]);
            let p = [self.cliff_point(a, t0), self.cliff_point(a, t1), self.cliff_point(b, t1), self.cliff_point(b, t0)];
            let shade = |p: Vec3, t: f32| if k == 0 { grass } else { strata(p) * Vec3::ONE.lerp(vec3(0.52, 0.62, 0.84), smooth(0.08, 1.0, t)) };
            for tri in [[0, 1, 2], [0, 2, 3]] {
                let n = (p[tri[1]] - p[tri[0]]).cross(p[tri[2]] - p[tri[0]]).normalize_or(Vec3::Y);
                let ids = tri.map(|i| {
                    let t = if i == 0 || i == 3 { t0 } else { t1 };
                    let rim = if i < 2 { a } else { b };
                    side.vert(p[i], self.cliff_normal(rim, t, n), box_uv(p[i], n, side.uv_scale), shade(p[i], t), 0.0)
                });
                side.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
}

/// Beds of the cliffs: wavy layers of cream, rose and slate.
fn strata(p: Vec3) -> Vec3 {
    let y = p.y * 0.17 + noise(p * 0.05) * 0.9 + noise(p * 0.19) * 0.3;
    let k = (y * TAU).sin() * 0.5 + 0.5;
    let warm = vec3(1.0, 0.96, 0.9).lerp(vec3(0.99, 0.89, 0.84), smooth(0.3, 0.7, noise(p * 0.03 + Vec3::splat(4.0)) * 0.5 + 0.5));
    warm.lerp(vec3(0.8, 0.84, 0.93), smooth(0.55, 0.95, k) * 0.75)
}

/// Grass colour ramp: teal in the hollows, warm lime on the rises.
fn meadow(n: f32) -> Vec3 {
    let (a, b, c) = (vec3(0.42, 0.63, 0.46), vec3(0.57, 0.73, 0.42), vec3(0.76, 0.82, 0.5));
    if n < 0.5 { a.lerp(b, smooth(0.15, 0.5, n)) } else { b.lerp(c, smooth(0.5, 0.85, n)) }
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    (p - a - d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)).length()
}

/// Hands each triangle to the chunk it belongs to.
fn split_into_cells(b: &mut Builder, mat: Mat, g: &Buf) {
    let mut cells: BTreeMap<(i32, i32), Buf> = BTreeMap::new();
    let mut maps: BTreeMap<(i32, i32), std::collections::HashMap<u32, u32>> = BTreeMap::new();
    for t in g.idx.chunks(3) {
        let c = Vec3::from(g.verts[t[0] as usize].pos);
        let key = ((c.x / 32.0).floor() as i32, (c.z / 32.0).floor() as i32);
        let (out, map) = (cells.entry(key).or_default(), maps.entry(key).or_default());
        for i in t {
            let id = *map.entry(*i).or_insert_with(|| {
                out.verts.push(g.verts[*i as usize]);
                out.verts.len() as u32 - 1
            });
            out.idx.push(id);
        }
    }
    for (k, g) in cells {
        b.buf(mat, vec3(k.0 as f32 * 32.0 + 1.0, 0.0, k.1 as f32 * 32.0 + 1.0)).append(&g, Mat4::IDENTITY);
    }
}

// ---------- Grass and flowers ----------
/// One instance of a tuft or flower patch, in sRGB until it reaches the renderer.
#[derive(Clone, Copy, Debug)]
pub struct Tuft {
    pub xf: Mat4,
    pub color: Vec3,
    pub kind: usize,
}
/// Square of ground whose plants are culled together.
#[derive(Clone, Debug, Default)]
pub struct Lawn {
    pub center: Vec3,
    pub tufts: Vec<Tuft>,
}
/// Kinds below this are grass, the rest are flowers.
pub const GRASS_KINDS: usize = 3;
pub const FLOWER_KINDS: usize = 4;
/// Metres covered by one tuft.
const TUFT: f32 = 1.15;
const LAWN: f32 = 12.0;

/// Covers an island with instanced tufts that follow the slope and the colour of the ground.
pub fn grow_grass(b: &mut Builder, isle: &Island) {
    let mut lawns: BTreeMap<(i32, i32), Lawn> = BTreeMap::new();
    let pitch = TUFT * 0.82 / isle.grass.max(0.05).sqrt();
    let mut area = Aabb::EMPTY;
    for (c, r) in &isle.discs {
        area.grow(*c + vec3(r + 3.0, 0.0, r + 3.0));
        area.grow(*c - vec3(r + 3.0, 0.0, r + 3.0));
    }
    let (nx, nz) = (((area.hi.x - area.lo.x) / pitch) as i32, ((area.hi.z - area.lo.z) / pitch) as i32);
    for j in 0..nz {
        for i in 0..nx {
            let h = |s: i32| hash(i, j, s + isle.seed as i32 * 7);
            let p = vec2(area.lo.x, area.lo.z) + vec2(i as f32 + h(1) * 0.8, j as f32 + h(2) * 0.8) * pitch;
            if isle.sdf(p) > -0.35 || isle.path(p) > 0.3 {
                continue;
            }
            let y = isle.height(p);
            if b.footprints.iter().any(|f| covers(f, p, y)) {
                continue;
            }
            let lawn = lawns.entry(((p.x / LAWN).floor() as i32, (p.y / LAWN).floor() as i32)).or_default();
            let thick = fbm(vec3(p.x, isle.seed + 70.0, p.y) * 0.11) * 0.5 + 0.5;
            let near_edge = smooth(-0.35, -2.0, isle.sdf(p)).min(1.0 - isle.path(p));
            let tall = (0.7 + 0.75 * thick) * (0.62 + 0.38 * near_edge);
            let xf = isle.rooted(p, y, h(3) * TAU, 1.0, tall);
            lawn.tufts.push(Tuft { xf, color: isle.ground_tint(p), kind: (h(4) * GRASS_KINDS as f32) as usize % GRASS_KINDS });
            let bloom = noise(vec3(p.x, isle.seed + 90.0, p.y) * 0.14);
            if bloom > 0.08 && h(5) < 0.5 {
                let k = hash((p.x / 8.0).floor() as i32, 3, (p.y / 8.0).floor() as i32);
                let kind = GRASS_KINDS + (k * FLOWER_KINDS as f32) as usize % FLOWER_KINDS;
                lawn.tufts.push(Tuft { xf: isle.rooted(p, y, h(6) * TAU, 1.0, 0.85 + 0.4 * thick), color: Vec3::ONE, kind });
            }
        }
    }
    let area = b.area;
    b.level.lawns.extend(lawns.into_values().map(|mut l| {
        l.center = l.tufts.iter().map(|t| t.xf.w_axis.truncate()).sum::<Vec3>() / l.tufts.len() as f32;
        (area, l)
    }));
}

// ---------- Tall grass ----------
/// One plant of tall grass.
#[derive(Clone, Copy, Debug)]
pub struct Reed {
    pub xf: Mat4,
    pub tint: Vec3,
    pub kind: usize,
}
impl Reed {
    pub fn foot(&self) -> Vec3 {
        self.xf.w_axis.truncate()
    }
}
/// Patch of grass tall enough to hide in. It hides as well as it is drawn: gaps and edges give less cover.
#[derive(Clone, Debug, Default)]
pub struct Thicket {
    pub center: Vec3,
    pub radius: f32,
    pub reeds: Vec<Reed>,
}
impl Thicket {
    pub fn near(&self, p: Vec3, gap: f32) -> bool {
        (p - self.center).with_y(0.0).length() < self.radius + gap && (p.y - self.center.y).abs() < 3.0
    }
    /// Plants around `p`: about 1 where they surround her, a half at the edge of a patch.
    pub fn density(&self, p: Vec3) -> f32 {
        if !self.near(p, AROUND) {
            return 0.0;
        }
        let weight = |r: &Reed| {
            let d = r.foot() - p;
            if d.y.abs() < 0.8 { 1.0 - smooth(AROUND * 0.6, AROUND, d.with_y(0.0).length()) } else { 0.0 }
        };
        self.reeds.iter().map(weight).sum::<f32>() / SURROUNDED
    }
}
pub const REED_KINDS: usize = 2;
/// Metres between plants.
const REED: f32 = 0.42;
/// Plants within this distance hide her.
const AROUND: f32 = 1.4;
/// Weight of the plants within `AROUND` in the middle of a patch.
const SURROUNDED: f32 = 22.5;
/// Ground left open around pickups and before the rim.
const CLEARANCE: f32 = 1.5;

/// Plants the patches of an island, away from paths, solid things, pickups and the rim.
pub fn grow_thickets(b: &mut Builder, isle: &Island) {
    let mut patches: Vec<Thicket> = isle.thickets.iter().map(|(c, r)| Thicket { center: vec3(c.x, isle.height(*c), c.y), radius: *r, reeds: vec![] }).collect();
    let mut planted = std::collections::HashSet::new();
    for (k, (c, r)) in isle.thickets.iter().enumerate() {
        let n = (r / REED) as i32 + 1;
        let (ci, cj) = ((c.x / REED).round() as i32, (c.y / REED).round() as i32);
        for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (ci + i, cj + j))) {
            let h = |s: i32| hash(i, j, s + 400 + isle.seed as i32 * 7);
            let p = vec2(i as f32 + h(1) * 0.7 - 0.35, j as f32 + h(2) * 0.7 - 0.35) * REED;
            let y = isle.height(p);
            let ragged = noise(vec3(p.x, isle.seed, p.y) * 0.9) * 0.4;
            let taken = b.level.items.iter().any(|i| vec2(i.pos.x - p.x, i.pos.z - p.y).length() < CLEARANCE);
            let bare = isle.sdf(p) > -CLEARANCE || isle.path(p) > 0.02 || taken || b.footprints.iter().any(|f| covers(f, p, y));
            if (p - *c).length() + ragged > *r || bare || !planted.insert((i, j)) {
                continue;
            }
            let tint = Vec3::splat(0.94 + 0.12 * h(5)) * vec3(0.96 + 0.08 * h(6), 1.0, 1.0);
            let kind = (h(4) * REED_KINDS as f32) as usize % REED_KINDS;
            // Lower at the edge, so that a patch reads as one rounded clump.
            let tall = (0.94 + 0.16 * h(7)) * (0.78 + 0.22 * smooth(0.0, 0.9, r - (p - *c).length() - ragged));
            patches[k].reeds.push(Reed { xf: isle.rooted(p, y, h(3) * TAU, 1.0, tall), tint, kind });
        }
    }
    let area = b.area;
    b.level.thickets.extend(patches.into_iter().map(|t| (area, t)));
}

/// Clumps of long blades with seed heads: `[near, far]` per kind.
pub fn reed_models() -> Vec<[Model; 2]> {
    let clump = |kind: usize, far: bool| {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Grass);
        let mut rng = Rng::new(kind as u32 * 53 + 11);
        let (blades, ears, fat) = if far { (7, 2, 2.3) } else { (17, 5, 1.0) };
        (0..blades).for_each(|_| long_blade(g, &mut rng, fat));
        (0..ears).for_each(|_| ear(g, &mut rng, fat));
        m
    };
    (0..REED_KINDS).map(|k| [clump(k, false), clump(k, true)]).collect()
}

const REED_ROOT: Vec3 = vec3(0.26, 0.46, 0.36);
const REED_LEAF: Vec3 = vec3(0.47, 0.68, 0.4);
const REED_TIP: Vec3 = vec3(0.78, 0.82, 0.48);

/// Long arching blade.
fn long_blade(g: &mut Buf, rng: &mut Rng, fat: f32) {
    let base = scatter(rng, REED * 0.85);
    let a = rng.range(0.0, TAU);
    let out = vec3(a.cos(), 0.0, a.sin());
    let side = vec3(-out.z, 0.0, out.x) * rng.range(0.014, 0.024) * fat;
    let (h, lean) = (rng.range(0.95, 1.38), rng.range(0.12, 0.5));
    let n = (Vec3::Y * 1.3 + out * 0.5).normalize();
    let shade = rng.range(0.9, 1.08);
    let at = |t: f32| base + Vec3::Y * h * (t - 0.12 * lean * t * t * t) + out * lean * t * t;
    let color = |t: f32| (if t < 0.45 { REED_ROOT.lerp(REED_LEAF, t / 0.45) } else { REED_LEAF.lerp(REED_TIP, (t - 0.45) / 0.55) }) * shade;
    let mut last = None;
    for (t, w) in [(0.0, 0.8), (0.35, 1.0), (0.7, 0.75)] {
        let row = [-w, w].map(|k| g.vert(at(t) + side * k, n, [0.0; 2], color(t), t * t));
        if let Some([a, b]) = last.replace(row) {
            g.idx.extend([a, b, row[1], a, row[1], row[0]]);
        }
    }
    let tip = g.vert(at(1.0), n, [0.0; 2], color(1.0), 1.0);
    if let Some([a, b]) = last {
        g.idx.extend([a, b, tip]);
    }
}

/// Thin stalk with a nodding ear of grain.
fn ear(g: &mut Buf, rng: &mut Rng, fat: f32) {
    let base = scatter(rng, REED * 0.7);
    let a = rng.range(0.0, TAU);
    let out = vec3(a.cos(), 0.0, a.sin());
    let (h, lean) = (rng.range(1.18, 1.38), rng.range(0.1, 0.26));
    let neck = base + Vec3::Y * h + out * lean;
    let n = (Vec3::Y * 1.3 + out * 0.4).normalize();
    let side = vec3(-out.z, 0.0, out.x);
    let w = 0.007 * fat;
    let stalk = [
        g.vert(base - side * w, n, [0.0; 2], REED_ROOT, 0.0),
        g.vert(base + side * w, n, [0.0; 2], REED_ROOT, 0.0),
        g.vert(neck + side * w, n, [0.0; 2], REED_TIP, 0.9),
        g.vert(neck - side * w, n, [0.0; 2], REED_TIP, 0.9),
    ];
    g.idx.extend([stalk[0], stalk[1], stalk[2], stalk[0], stalk[2], stalk[3]]);
    // Grains in pairs along the tip; from afar one spindle says the same.
    let along = (Vec3::Y + out * 0.8).normalize();
    let long = rng.range(0.26, 0.36);
    let grain = |g: &mut Buf, root: Vec3, d: Vec3, w: f32, light: f32| {
        let (low, high) = (vec3(0.78, 0.63, 0.38), vec3(1.0, 0.9, 0.62));
        let x = d.cross(out + side * 0.6).normalize_or(side) * w;
        let v = [(root, 0.0), (root + d * 0.45 + x, 0.7), (root + d, 1.0), (root + d * 0.45 - x, 0.7)]
            .map(|(p, k)| g.vert(p, n, [0.0; 2], low.lerp(high, k * light), 0.95));
        g.idx.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
    };
    if fat > 1.0 {
        return grain(g, neck - along * long * 0.5, along * long, 0.03 * fat, 1.0);
    }
    for k in 0..9 {
        let t = k as f32 / 8.0;
        let lean = [1.0, -1.0, 0.0][k % 3] * (0.55 - 0.45 * t);
        let droop = out * 0.35 * t + Vec3::NEG_Y * 0.3 * t * t;
        grain(g, neck + along * long * (t * 0.8 - 0.45), (along + side * lean + droop).normalize() * 0.115, 0.017, 0.75 + 0.25 * t);
    }
}

impl Island {
    /// Placement that shears a flat patch so that it lies on the slope.
    fn rooted(&self, p: Vec2, y: f32, turn: f32, wide: f32, tall: f32) -> Mat4 {
        let e = 0.5;
        let dx = (self.height(p + Vec2::X * e) - self.height(p - Vec2::X * e)) / (2.0 * e);
        let dz = (self.height(p + Vec2::Y * e) - self.height(p - Vec2::Y * e)) / (2.0 * e);
        let shear = Mat4::from_cols(vec4(1.0, dx, 0.0, 0.0), Vec4::Y, vec4(0.0, dz, 1.0, 0.0), Vec4::W);
        Mat4::from_translation(vec3(p.x, y - 0.03, p.y)) * shear * Mat4::from_rotation_y(turn) * Mat4::from_scale(vec3(wide, tall, wide))
    }
}

/// Meshes shared by every tuft: `[near, far]` per kind. Grass vertices hold a grey ramp; the ground tints them.
pub fn plant_models() -> Vec<[Model; 2]> {
    let mut out = vec![];
    for kind in 0..GRASS_KINDS + FLOWER_KINDS {
        let make = |far: bool| {
            let mut m = Model::new();
            let g = buf(&mut m, Mat::Grass);
            let mut rng = Rng::new(kind as u32 * 71 + 3);
            if kind < GRASS_KINDS {
                let (n, fat) = if far { (22, 1.9) } else { (58, 1.0) };
                (0..n).for_each(|_| blade(g, &mut rng, fat));
            } else {
                (0..if far { 4 } else { 7 }).for_each(|_| flower(g, kind - GRASS_KINDS, &mut rng));
            }
            m
        };
        out.push([make(false), make(true)]);
    }
    out
}

fn scatter(rng: &mut Rng, r: f32) -> Vec3 {
    let (a, d) = (rng.range(0.0, TAU), rng.unit().sqrt() * r);
    vec3(a.cos() * d, 0.0, a.sin() * d)
}

/// Curved blade, dark at the root and bright at the tip.
fn blade(g: &mut Buf, rng: &mut Rng, fat: f32) {
    let base = scatter(rng, TUFT * 0.62);
    let a = rng.range(0.0, TAU);
    let out = vec3(a.cos(), 0.0, a.sin());
    let h = 0.42 * rng.range(0.55, 1.2);
    let lean = out * h * rng.range(0.2, 0.7);
    let side = vec3(-out.z, 0.0, out.x) * rng.range(0.017, 0.03) * fat;
    let n = (Vec3::Y * 1.6 + out * 0.35).normalize();
    let shade = rng.range(0.92, 1.06);
    let grey = |v: f32| Vec3::splat(v * shade);
    let mid = base + lean * 0.35 + Vec3::Y * h * 0.6;
    let v = [
        g.vert(base - side, n, [0.0, 1.0], grey(0.72), 0.0),
        g.vert(base + side, n, [1.0, 1.0], grey(0.72), 0.0),
        g.vert(mid - side * 0.8, n, [0.0, 0.4], grey(0.82), 0.4),
        g.vert(mid + side * 0.8, n, [1.0, 0.4], grey(0.82), 0.4),
        g.vert(base + lean + Vec3::Y * h, n, [0.5, 0.0], grey(0.95), 1.0),
    ];
    g.idx.extend([v[0], v[1], v[3], v[0], v[3], v[2], v[2], v[3], v[4]]);
}

fn covers(f: &Footprint, p: Vec2, y: f32) -> bool {
    if (f.y - y).abs() > 1.6 && f.y < y {
        return false;
    }
    let (s, c) = f.yaw.sin_cos();
    let d = p - f.center;
    let local = vec2(d.x * c - d.y * s, d.x * s + d.y * c).abs();
    local.x < f.half.x + 0.12 && local.y < f.half.y + 0.12
}

fn flower(g: &mut Buf, kind: usize, rng: &mut Rng) {
    let at = scatter(rng, TUFT * 0.7);
    let h = rng.range(0.42, 0.66);
    const PETALS: [Vec3; 4] = [vec3(1.0, 0.98, 0.93), vec3(1.0, 0.86, 0.4), vec3(0.55, 0.66, 1.0), vec3(1.0, 0.64, 0.74)];
    let lean = vec3(rng.range(-0.1, 0.1), 0.0, rng.range(-0.1, 0.1));
    let head = at + lean + Vec3::Y * h;
    let s = vec3(0.012, 0.0, 0.0);
    let green = vec3(0.42, 0.68, 0.34);
    let st = [g.vert(at - s, Vec3::Y, [0.0; 2], green, 0.0), g.vert(at + s, Vec3::Y, [0.0; 2], green, 0.0), g.vert(head, Vec3::Y, [0.0; 2], green, 0.9)];
    g.tri(st[0], st[1], st[2]);
    let color = PETALS[kind.min(3)];
    let (r, turn) = (rng.range(0.055, 0.085), rng.range(0.0, TAU));
    let up = (Vec3::Y + lean * 2.0).normalize();
    let x = up.any_orthonormal_vector();
    let y = up.cross(x);
    let core = g.vert(head + up * 0.012, up, [0.0; 2], vec3(1.0, 0.8, 0.35), 0.9);
    for k in 0..5 {
        let d = |t: f32| {
            let a = turn + (k as f32 + t) / 5.0 * TAU;
            x * a.cos() + y * a.sin()
        };
        let l = g.vert(head + d(-0.38) * r * 0.75 + up * 0.02, up, [0.0; 2], color, 0.9);
        let t = g.vert(head + d(0.0) * r * 1.25 + up * 0.035, up, [0.0; 2], color, 0.9);
        let m = g.vert(head + d(0.38) * r * 0.75 + up * 0.02, up, [0.0; 2], color, 0.9);
        g.idx.extend([core, m, t, core, t, l]);
    }
}

// ---------- Rocks ----------
/// Faceted boulder. Returns the geometry so callers can also use it as collision.
pub fn boulder(center: Vec3, size: Vec3, seed: i32) -> Buf {
    let mut g = Buf { uv_scale: 7.0, ..Default::default() };
    const N: usize = 9;
    const M: usize = 6;
    let point = |i: usize, j: usize| {
        let (a, b) = ((i % N) as f32 / N as f32 * TAU, (j as f32 / M as f32 - 0.5) * std::f32::consts::PI);
        let d = vec3(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
        let jag = 1.0 + 0.32 * noise(d * 1.7 + Vec3::splat(seed as f32 * 3.7)) + 0.12 * noise(d * 4.0 + Vec3::splat(seed as f32));
        // Squash the poles so boulders look like slabs broken from the cliff.
        let d = vec3(d.x, d.y.signum() * d.y.abs().powf(0.75), d.z);
        center + d * jag * size
    };
    for j in 0..M {
        for i in 0..N {
            let q = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)];
            for t in [[0, 1, 2], [0, 2, 3]] {
                let n = (q[t[1]] - q[t[0]]).cross(q[t[2]] - q[t[0]]);
                if n.length_squared() < 1e-8 {
                    continue;
                }
                let n = n.normalize();
                let ids = t.map(|k| {
                    let h = ((q[k].y - center.y) / size.y * 0.5 + 0.5).clamp(0.0, 1.0);
                    let c = vec3(0.7, 0.76, 0.86).lerp(Vec3::ONE, h) * strata(q[k]);
                    let moss = smooth(0.55, 0.9, n.y) * smooth(0.5, 0.9, h);
                    g.vert(q[k], n, box_uv(q[k], n, 7.0), c.lerp(vec3(0.68, 0.84, 0.5), moss * 0.7), 0.0)
                });
                g.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
    g
}
pub fn rock(b: &mut Builder, center: Vec3, size: Vec3, seed: i32) {
    let g = boulder(center, size, seed);
    b.buf(Mat::Rock, center).append(&g, Mat4::IDENTITY);
    b.mesh_hull(&g, Surface::Stone);
    b.footprints.push(Footprint { center: vec2(center.x, center.z), half: vec2(size.x, size.z) * 0.8, yaw: 0.0, y: center.y });
}

// ---------- Trees and vines ----------
/// Tree with round leafy canopies. `h` is the height of the lowest canopy.
pub fn tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let bend = vec3(rng.range(-0.5, 0.5), 0.0, rng.range(-0.5, 0.5)) * h * 0.18;
    let top = at + bend + Vec3::Y * h;
    let knee = at + bend * 0.15 + Vec3::Y * h * 0.5;
    let r = 0.13 + h * 0.035;
    let wood = b.buf(Mat::Wood, at);
    wood.tint = vec3(0.86, 0.76, 0.72);
    wood.tube(&[at - Vec3::Y * 0.4, at + Vec3::Y * 0.35, knee, top], r * 1.5, r * 0.6, 9);
    let mut blobs = vec![(top + Vec3::Y * spread * 0.45, spread)];
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + rng.range(-0.4, 0.4);
        let d = vec3(a.cos(), rng.range(-0.1, 0.35), a.sin()) * spread * rng.range(0.75, 1.05);
        let c = top + d;
        b.buf(Mat::Wood, at).tube(&[knee.lerp(top, 0.55), top.lerp(c, 0.5) - Vec3::Y * 0.2, c], r * 0.5, r * 0.15, 6);
        blobs.push((c, spread * rng.range(0.55, 0.75)));
    }
    b.buf(Mat::Wood, at).tint = Vec3::ONE;
    let leaves = b.buf(Mat::Leaf, at);
    let mid = top + Vec3::Y * spread * 0.3;
    for (c, r) in blobs {
        canopy(leaves, c, r, mid, spread * 1.7, hue, &mut rng);
    }
    b.hull(at - vec3(r, 0.5, r), at + vec3(r, h, r), Surface::Wood);
}

/// Shell of leaf cards lit as if it were one big sphere.
fn canopy(g: &mut Buf, c: Vec3, r: f32, mid: Vec3, reach: f32, hue: f32, rng: &mut Rng) {
    let count = (34.0 + r * r * 26.0) as usize;
    let (low, high) = leaf_colors(hue);
    for _ in 0..count {
        let d = rng.dir();
        let p = c + d * r * rng.range(0.62, 0.98) * vec3(1.0, 0.84, 1.0);
        let n = (d + (p - mid).normalize_or(Vec3::Y) * 1.1 + Vec3::Y * 0.35).normalize();
        let lift = smooth(-0.75, 0.95, (p.y - mid.y) / reach + d.y * 0.35);
        let color = low.lerp(high, lift) * rng.range(0.93, 1.05);
        let facing = (d + rng.dir() * 0.55).normalize();
        let x = facing.any_orthonormal_vector();
        let (s, co) = rng.range(0.0, TAU).sin_cos();
        let y = facing.cross(x);
        let (x, y) = (x * co + y * s, y * co - x * s);
        let size = r.sqrt() * rng.range(0.42, 0.62);
        let uv = (rng.unit() * 4.0).floor();
        let (u0, v0) = ((uv % 2.0) * 0.5, (uv / 2.0).floor() * 0.5);
        let corner = |g: &mut Buf, a: f32, b: f32| {
            let uv = [u0 + (a * 0.5 + 0.5) * 0.5, v0 + (b * 0.5 + 0.5) * 0.5];
            g.vert(p + (x * a + y * b) * size, n, uv, color, 0.35)
        };
        let q = [corner(g, -1.0, -1.0), corner(g, 1.0, -1.0), corner(g, 1.0, 1.0), corner(g, -1.0, 1.0)];
        g.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
    }
}
fn leaf_colors(hue: f32) -> (Vec3, Vec3) {
    // 0 = green, 1 = golden, 2 = blossom.
    let set =
        [(vec3(0.18, 0.46, 0.4), vec3(0.68, 0.86, 0.36)), (vec3(0.68, 0.42, 0.26), vec3(1.0, 0.86, 0.42)), (vec3(0.66, 0.4, 0.62), vec3(1.0, 0.82, 0.86))];
    let k = (hue.clamp(0.0, 1.999)) as usize;
    let t = hue.clamp(0.0, 2.0) - k as f32;
    (set[k].0.lerp(set[k + 1].0, t), set[k].1.lerp(set[k + 1].1, t))
}

/// Low round shrub.
pub fn bush(b: &mut Builder, at: Vec3, r: f32, hue: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let g = b.buf(Mat::Leaf, at);
    canopy(g, at + Vec3::Y * r * 0.45, r, at, r * 1.3, hue, &mut rng);
}

/// Stems and leaves over the climbable rectangle, readable from a distance.
pub fn vine_curtain(g: &mut Buf, center: Vec3, normal: Vec3, half_w: f32, half_h: f32) {
    let mut rng = Rng::new((center.x * 13.0 + center.z * 7.0 + center.y) as i32 as u32);
    let side = Vec3::Y.cross(normal);
    let stems = ((half_w * 2.0 / 0.34) as usize).max(3);
    for k in 0..stems {
        let x0 = -half_w + (k as f32 + 0.5) / stems as f32 * half_w * 2.0;
        let phase = rng.range(0.0, TAU);
        let foot = half_h * rng.range(0.86, 1.0);
        let steps = (half_h * 2.0 / 0.45) as usize;
        let at = |t: f32| {
            let y = half_h - (half_h + foot) * t;
            center + side * (x0 + (y * 1.3 + phase).sin() * 0.14) + Vec3::Y * y + normal * 0.05
        };
        g.tint = vec3(0.6, 0.62, 0.42);
        let pts: Vec<Vec3> = (0..=steps).map(|s| at(s as f32 / steps as f32)).collect();
        // The stem samples the opaque corner of the leaf sheet.
        let first = g.verts.len();
        g.tube(&pts, 0.045, 0.03, 5);
        g.verts[first..].iter_mut().for_each(|v| v.uv = [0.25, 0.25]);
        g.tint = Vec3::ONE;
        for s in 0..steps * 4 {
            let t = (s as f32 + rng.unit()) / (steps * 4) as f32;
            let p = at(t) + side * rng.range(-0.16, 0.16) + normal * rng.range(0.02, 0.14);
            leaf_card(g, p, normal, rng.range(0.16, 0.27), t, &mut rng);
        }
    }
}
fn leaf_card(g: &mut Buf, p: Vec3, normal: Vec3, size: f32, t: f32, rng: &mut Rng) {
    let n = (normal + rng.dir() * 0.45).normalize();
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    let (s, c) = rng.range(0.0, TAU).sin_cos();
    let (x, y) = (x * c + y * s, y * c - x * s);
    let color = vec3(0.72, 0.9, 0.42).lerp(vec3(0.34, 0.66, 0.4), t) * rng.range(0.9, 1.06);
    let k = (rng.unit() * 4.0).floor();
    let (u0, v0) = ((k % 2.0) * 0.5, (k / 2.0).floor() * 0.5);
    let ids = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(a, b): (f32, f32)| g.vert(p + (x * a + y * b) * size, n, [u0 + (a * 0.25 + 0.25), v0 + (b * 0.25 + 0.25)], color, 0.12));
    g.idx.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
}

/// Hanging greenery along an edge.
pub fn hanging_vines(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3, len: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let n = ((c - a).length() / 0.22) as usize + 1;
    let g = b.buf(Mat::Vine, (a + c) * 0.5);
    for k in 0..n {
        let top = a.lerp(c, (k as f32 + rng.unit()) / n as f32) + normal * 0.06;
        let l = len * rng.range(0.25, 1.0);
        let leaves = (l / 0.13) as usize + 1;
        for s in 0..leaves {
            let t = s as f32 / leaves as f32;
            let p = top - Vec3::Y * l * t + normal * rng.range(0.0, 0.08);
            leaf_card(g, p, normal, rng.range(0.1, 0.2) * (1.0 - t * 0.5), t * 0.8, &mut rng);
        }
    }
}

// ---------- Water ----------
#[derive(Clone, Copy, Debug)]
pub struct Waterfall {
    /// Lip over which the water pours.
    pub top: Vec3,
    pub out: Vec3,
    pub width: f32,
    pub drop: f32,
}
impl Waterfall {
    /// Point of the sheet: `u` across in -0.5..0.5, `t` from the lip to the bottom in 0..1.
    pub fn point(&self, u: f32, t: f32) -> Vec3 {
        let side = Vec3::Y.cross(self.out);
        let fall = (t * 1.12 - 0.12).max(0.0);
        let ahead = (t * 9.0).min(1.0) * 1.6 + fall.sqrt() * 1.8 - 1.2 + (1.0 - 4.0 * u * u) * 0.4;
        self.top + side * u * self.width * (1.0 + t * 0.25) + self.out * ahead - Vec3::Y * fall * self.drop
    }
}

/// Sheet of falling water starting at the lip `top`, pouring along `out`. The moving strands are drawn every frame.
pub fn waterfall(b: &mut Builder, top: Vec3, out: Vec3, width: f32, drop: f32) {
    let w = Waterfall { top, out, width, drop };
    b.level.waterfalls.push(w);
    let side = Vec3::Y.cross(out);
    let g = b.buf(Mat::Fall, top);
    const ROWS: usize = 18;
    const COLS: usize = 10;
    let base = g.verts.len() as u32;
    let repeats = (width / 3.0).round().max(1.0);
    for r in 0..=ROWS {
        let t = r as f32 / ROWS as f32;
        for c in 0..=COLS {
            let u = c as f32 / COLS as f32 - 0.5;
            let n = (out + Vec3::Y * 0.3 + side * u * 0.9).normalize();
            // Ragged at the sides, dissolving into spray at the bottom.
            let alpha = (1.0 - (u.abs() * 2.0).powi(6)) * (1.0 - t).powf(0.55) * (t * 30.0 + 0.4).min(1.0);
            let color = vec3(0.6, 0.88, 0.98).lerp(Vec3::ONE, (0.25 + t).min(1.0));
            g.vert(w.point(u, t), n, [(u + 0.5) * repeats, t * drop / 26.0], color, alpha);
        }
    }
    let stride = COLS as u32 + 1;
    for r in 0..ROWS as u32 {
        for c in 0..COLS as u32 {
            let i = base + r * stride + c;
            g.idx.extend([i, i + stride, i + 1, i + 1, i + stride, i + stride + 1]);
        }
    }
}

/// White strand, 1 m wide and tall, hanging from the origin and facing +Z.
pub fn strand_model() -> Model {
    let mut m = Model::new();
    let p = [vec3(-0.5, -1.0, 0.0), vec3(0.5, -1.0, 0.0), vec3(0.5, 0.0, 0.0), vec3(-0.5, 0.0, 0.0)];
    buf(&mut m, Mat::Streak).quad(p, Vec3::Z, [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], [1.0; 4]);
    m
}

/// Island that only decorates the horizon.
pub fn far_island(b: &mut Builder, at: Vec3, r: f32, trees: u32, seed: u32) {
    let isle = Island {
        discs: vec![(at, r), (at + vec3(r * 0.7, r * 0.05, r * 0.3), r * 0.7)],
        bumps: r * 0.06,
        depth: r * 1.7,
        seed: seed as f32,
        step: (r / 9.0).max(1.0),
        solid: false,
        grass: 0.0,
        ..Default::default()
    };
    let area = std::mem::replace(&mut b.area, Area::Vista);
    isle.build(b);
    let mut rng = Rng::new(seed);
    for k in 0..trees {
        let a = rng.range(0.0, TAU);
        let p = vec2(at.x, at.z) + vec2(a.cos(), a.sin()) * r * rng.range(0.1, 0.72);
        tree(b, vec3(p.x, isle.height(p), p.y), rng.range(2.0, 3.4), rng.range(1.7, 2.6), rng.range(0.0, 0.5), seed * 31 + k);
        b.level.colliders.pop();
        b.footprints.pop();
    }
    b.area = area;
}

/// Model made of a single boulder, for loose props.
pub fn boulder_model(size: Vec3, seed: i32) -> Model {
    let mut m = Model::new();
    *buf(&mut m, Mat::Rock) = boulder(Vec3::ZERO, size, seed);
    m
}
