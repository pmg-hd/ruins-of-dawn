//! Generated nature: pieces of land, rocks, grass, flowers, trees, vines and waterfalls.
use super::{
    level::build::{Aabb, Builder, Footprint, Mat, Model, buf},
    level::shapes::{Buf, box_uv},
    physics::Surface,
};
use crate::types::*;
use glam::{Mat2, Vec3Swizzles, Vec4Swizzles};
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
/// Piece of land: a chain of discs (centre with the height of the ground, radius) with grass up to its rim.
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
    /// Desert: sand, dry grass and palms.
    pub sand: bool,
}
impl Default for Island {
    fn default() -> Self {
        Self { discs: vec![], flats: vec![], paths: vec![], bumps: 0.35, depth: 26.0, seed: 0.0, step: 1.0, solid: true, grass: 1.0, thickets: vec![], sand: false }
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
    /// Colour of the bare ground.
    fn soil(&self, p: Vec2) -> Vec3 {
        if self.sand { dune(p) } else { turf(self.ground_tint(p)) }
    }
    /// Colour of what grows on it.
    fn ground_tint(&self, p: Vec2) -> Vec3 {
        if self.sand {
            return vec3(0.74, 0.72, 0.44).lerp(vec3(0.9, 0.78, 0.5), noise(vec3(p.x, 2.0, p.y) * 0.3) * 0.5 + 0.5);
        }
        let n = fbm(vec3(p.x, self.seed + 40.0, p.y) * 0.07) * 0.5 + 0.5;
        meadow(n)
    }

    pub fn build(&self, b: &mut Builder) {
        pave_over(b);
        let mut top = Buf { uv_scale: 9.0, ..Default::default() };
        let mut side = Buf { uv_scale: 7.0, ..Default::default() };
        self.surface(&mut top, &mut side);
        if self.solid {
            b.mesh_hull(&top, Surface::Grass);
            b.mesh_hull(&side, Surface::Stone);
        }
        split_into_cells(b, Mat::Ground, &top);
        split_into_cells(b, if self.sand { Mat::Ground } else { Mat::Rock }, &side);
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
        let grass = self.soil(p);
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
        let grass = self.soil(a) * 0.9;
        for k in 0..RINGS.len() - 1 {
            let (t0, t1) = (RINGS[k], RINGS[k + 1]);
            let p = [self.cliff_point(a, t0), self.cliff_point(a, t1), self.cliff_point(b, t1), self.cliff_point(b, t0)];
            let shade = |p: Vec3, t: f32| if k == 0 || self.sand { grass } else { strata(p) * Vec3::ONE.lerp(vec3(0.52, 0.62, 0.84), smooth(0.08, 1.0, t)) };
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
pub fn strata(p: Vec3) -> Vec3 {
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

/// Colour of the sand at a place.
pub fn dune(p: Vec2) -> Vec3 {
    let n = fbm(vec3(p.x, 60.0, p.y) * 0.05) * 0.5 + 0.5;
    vec3(0.87, 0.7, 0.47).lerp(vec3(0.97, 0.84, 0.62), n)
}
/// Colour of open grassland at a place.
pub fn sward(p: Vec2) -> Vec3 {
    turf(meadow(fbm(vec3(p.x, 40.0, p.y) * 0.07) * 0.5 + 0.5))
}

/// Ground below a lawn of colour `c`: halfway to the lush green of the blades, whose roots take the same colour. See `soil` in `mesh.wgsl`.
fn turf(c: Vec3) -> Vec3 {
    let pale = c.powf(2.2);
    pale.lerp((pale * 1.45).powf(2.2), 0.5).powf(1.0 / 2.2)
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    (p - a - d * ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)).length()
}

/// Hands each triangle to the chunk it belongs to.
pub fn split_into_cells(b: &mut Builder, mat: Mat, g: &Buf) {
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
            // Lower and thinner towards everything that ends the lawn.
            let trail = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|d| isle.path(p + d * TUFT * 0.5));
            let trail = trail.into_iter().fold(isle.path(p), f32::max);
            let beside = || b.footprints.iter().filter(|f| concerns(f, y));
            let room = beside().map(|f| gap(f, p).length()).fold(f32::MAX, f32::min);
            // Next to columns and rocks it stays high enough to read as grass, also in their shadow.
            let inside = smooth(-0.35, -2.0, isle.sdf(p)).min(1.0 - trail).min(0.5 + 0.5 * smooth(-0.4, 0.8, room));
            let tall = (0.72 + 0.72 * thick) * (0.42 + 0.58 * inside);
            let make_room = |xf: Mat4| beside().fold(xf, make_room);
            let xf = make_room(isle.rooted(p, y, h(3) * TAU, 0.75 + 0.25 * inside, tall));
            lawn.tufts.push(Tuft { xf, color: isle.ground_tint(p), kind: (h(4) * GRASS_KINDS as f32) as usize % GRASS_KINDS });
            let bloom = noise(vec3(p.x, isle.seed + 90.0, p.y) * 0.14);
            if bloom > 0.08 && h(5) < 0.5 {
                let k = hash((p.x / 8.0).floor() as i32, 3, (p.y / 8.0).floor() as i32);
                let kind = GRASS_KINDS + (k * FLOWER_KINDS as f32) as usize % FLOWER_KINDS;
                lawn.tufts.push(Tuft { xf: make_room(isle.rooted(p, y, h(6) * TAU, 1.0, 0.85 + 0.4 * thick)), color: Vec3::ONE, kind });
            }
        }
    }
    let area = b.area;
    b.level.lawns.extend(lawns.into_values().map(|mut l| {
        l.center = l.tufts.iter().map(|t| t.xf.w_axis.truncate()).sum::<Vec3>() / l.tufts.len() as f32;
        (area, l)
    }));
}

/// Grass at given places with the normal of the ground, for land that is no island.
pub fn sow(b: &mut Builder, spots: &[(Vec3, Vec3)]) {
    let mut lawns: BTreeMap<(i32, i32), Lawn> = BTreeMap::new();
    for (k, (p, n)) in spots.iter().enumerate() {
        if b.footprints.iter().any(|f| covers(f, p.xz(), p.y)) {
            continue;
        }
        let h = |s: i32| hash(k as i32, 77, s);
        let turn = Mat4::from_quat(Quat::from_rotation_y(h(1) * TAU));
        // Sheared rather than tilted: blades grow upwards on a slope too.
        let mut xf = turn * Mat4::from_scale(vec3(1.0, 0.65 + 0.5 * h(2), 1.0));
        for axis in [&mut xf.x_axis, &mut xf.z_axis] {
            let flat = axis.truncate();
            *axis = (flat - Vec3::Y * flat.dot(*n) / n.y.max(0.3)).extend(0.0);
        }
        xf.w_axis = p.extend(1.0);
        let xf = b.footprints.iter().filter(|f| concerns(f, p.y)).fold(xf, make_room);
        let lawn = lawns.entry(((p.x / LAWN).floor() as i32, (p.z / LAWN).floor() as i32)).or_default();
        lawn.tufts.push(Tuft { xf, color: meadow(fbm(vec3(p.x, 40.0, p.z) * 0.07) * 0.5 + 0.5), kind: (h(3) * GRASS_KINDS as f32) as usize % GRASS_KINDS });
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

/// Clumps of long blades with seed heads: `[near, far]` per kind. The far one keeps the first of both.
pub fn reed_models() -> Vec<[Model; 2]> {
    const BLADES: usize = 16;
    const EARS: usize = 5;
    let clump = |kind: usize, far: bool| {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Grass);
        let mut rng = Rng::new(kind as u32 * 53 + 11);
        for k in 0..BLADES {
            let (blade, shade) = long_blade(&mut rng);
            let late = if k < 9 { 0.0 } else { REEDS_LATE };
            if !far || late == 0.0 {
                blade.draw(g, if far { &[(0.45, 1.0)] } else { &[(0.2, 0.75), (0.5, 1.0), (0.8, 0.65)] }, |t| (reed_color(t) * shade, late));
            }
        }
        for k in 0..EARS {
            let late = if k < 3 { 0.0 } else { REEDS_LATE };
            ear(g, &mut rng, far, late);
        }
        m
    };
    (0..REED_KINDS).map(|k| [clump(k, false), clump(k, true)]).collect()
}

const REED_ROOT: Vec3 = vec3(0.3, 0.5, 0.36);
const REED_LEAF: Vec3 = vec3(0.47, 0.68, 0.4);
const REED_TIP: Vec3 = vec3(0.78, 0.82, 0.48);

fn reed_color(t: f32) -> Vec3 {
    if t < 0.45 { REED_ROOT.lerp(REED_LEAF, t / 0.45) } else { REED_LEAF.lerp(REED_TIP, (t - 0.45) / 0.55) }
}

/// Long arching blade and its brightness.
fn long_blade(rng: &mut Rng) -> (Blade, f32) {
    let base = scatter(rng, REED * 0.85);
    let out = yaw_dir(rng.range(0.0, TAU));
    let blade = Blade { base, out, tall: rng.range(0.95, 1.38), reach: rng.range(0.14, 0.55), width: rng.range(0.012, 0.019) };
    (blade, rng.range(0.92, 1.07))
}

/// Thin stalk with a nodding ear of grain.
fn ear(g: &mut Buf, rng: &mut Rng, far: bool, late: f32) {
    let base = scatter(rng, REED * 0.7);
    let out = yaw_dir(rng.range(0.0, TAU));
    let (h, lean, long) = (rng.range(1.18, 1.38), rng.range(0.1, 0.26), rng.range(0.28, 0.38));
    if far && late > 0.0 {
        return;
    }
    let neck = base + Vec3::Y * h + out * lean;
    let n = (Vec3::Y * 1.3 + out * 0.4).normalize();
    let side = vec3(-out.z, 0.0, out.x);
    let v = |g: &mut Buf, p: Vec3, c: Vec3, wind: f32| g.vert(p, n, [0.0, late], c, wind);
    let w = side * 0.006;
    let stalk = [(base - w, REED_ROOT, 0.0), (base + w, REED_ROOT, 0.0), (neck + w, REED_TIP, 0.9), (neck - w, REED_TIP, 0.9)];
    let stalk = stalk.map(|(p, c, wind)| v(g, p, c, wind));
    g.idx.extend([stalk[0], stalk[1], stalk[2], stalk[0], stalk[2], stalk[3]]);
    // Grains in pairs along the tip; from afar one spindle says the same.
    let along = (Vec3::Y + out * 0.8).normalize();
    let grain = |g: &mut Buf, root: Vec3, d: Vec3, w: f32, light: f32| {
        let (low, high) = (vec3(0.74, 0.64, 0.38), vec3(1.0, 0.9, 0.62));
        let x = d.cross(out + side * 0.6).normalize_or(side) * w;
        let q = [(root, 0.0), (root + d * 0.45 + x, 0.7), (root + d, 1.0), (root + d * 0.45 - x, 0.7)].map(|(p, k)| v(g, p, low.lerp(high, k * light), 0.95));
        g.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
    };
    if far {
        return grain(g, neck - along * long * 0.5, along * long * 1.15, 0.045, 1.0);
    }
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let lean = [1.0, -1.0, 0.0][k % 3] * (0.58 - 0.4 * t);
        let droop = out * 0.35 * t + Vec3::NEG_Y * 0.3 * t * t;
        grain(g, neck + along * long * (t * 0.8 - 0.45) + droop * 0.06, (along + side * lean + droop).normalize() * (0.125 - 0.035 * t), 0.016, 0.45 + 0.55 * t);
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

/// Lawns for phones with a small GPU, one per kind: half of the blades, broader and of a single triangle.
pub fn coarse_lawns() -> Vec<Model> {
    let make = |kind: usize| {
        let mut m = Model::new();
        lawn(buf(&mut m, Mat::Grass), &mut Rng::new(kind as u32 * 71 + 3), Growth::Coarse);
        m
    };
    (0..GRASS_KINDS).map(make).collect()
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
                lawn(g, &mut rng, if far { Growth::Far } else { Growth::Near });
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

/// Blade of grass that arches over: a point at the root, slender, with a soft tip.
struct Blade {
    base: Vec3,
    out: Vec3,
    tall: f32,
    /// How far the tip hangs out.
    reach: f32,
    /// Half of it, at the widest place.
    width: f32,
}
/// Marks the blades that only the near models have, added to `uv.y`. They sink into the ground before the far models take over:
/// see `blade` in `mesh.wgsl`.
const LAWN_LATE: f32 = 2.0;
const REEDS_LATE: f32 = 4.0;

impl Blade {
    fn at(&self, t: f32) -> Vec3 {
        let droop = 0.45 * self.reach * self.reach / self.tall;
        self.base + Vec3::Y * (self.tall * t - droop * t * t * t) + self.out * self.reach * t * t
    }
    /// `rows` lie between the root and the tip: (place, share of the width). `look` gives the colour and `uv.y` at every place.
    fn draw(&self, g: &mut Buf, rows: &[(f32, f32)], look: impl Fn(f32) -> (Vec3, f32)) {
        let side = vec3(-self.out.z, 0.0, self.out.x);
        let mut point = |t: f32, k: f32| {
            let (color, mark) = look(t);
            // Bent outwards, which makes a flat blade look round, but upright on the whole: the lawn is lit like the ground.
            g.vert(self.at(t) + side * self.width * k, (Vec3::Y + side * 0.6 * k.signum() * k.abs().ceil()).normalize(), [k.abs().ceil(), mark], color, t * t)
        };
        let root = point(0.0, 0.0);
        let pairs: Vec<[u32; 2]> = rows.iter().map(|(t, w)| [point(*t, -w), point(*t, *w)]).collect();
        let tip = point(1.0, 0.0);
        let (first, last) = (pairs[0], pairs[pairs.len() - 1]);
        g.idx.extend([root, first[1], first[0], last[0], last[1], tip]);
        for p in pairs.windows(2) {
            g.idx.extend([p[0][0], p[0][1], p[1][1], p[0][0], p[1][1], p[1][0]]);
        }
    }
    /// A single triangle.
    fn draw_plain(&self, g: &mut Buf, look: impl Fn(f32) -> (Vec3, f32)) {
        let side = vec3(-self.out.z, 0.0, self.out.x);
        let mut point = |t: f32, k: f32| {
            let (color, mark) = look(t);
            g.vert(self.at(t) + side * self.width * k, (Vec3::Y + side * 0.6 * k).normalize(), [k.abs(), mark], color, t * t)
        };
        let corners = [point(0.12, -1.0), point(0.12, 1.0), point(1.0, 0.0)];
        g.idx.extend(corners);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Growth {
    Near,
    Far,
    Coarse,
}

/// Clumps whose blades fan out from one root. The far model lacks the last blade of each, the coarse one half of them.
fn lawn(g: &mut Buf, rng: &mut Rng, version: Growth) {
    const CLUMPS: usize = 15;
    const FAN: usize = 4;
    for k in 0..CLUMPS {
        // A spiral covers the patch evenly.
        let place = yaw_dir(k as f32 * 2.39996 + rng.range(-0.4, 0.4)) * ((k as f32 + rng.unit()) / CLUMPS as f32).sqrt();
        let (root, turn, tall) = (place * TUFT * 0.62, rng.range(0.0, TAU), rng.range(0.3, 0.5));
        // A clump is a little more yellow or more blue than the next.
        let hue = Vec3::ONE.lerp(if rng.unit() < 0.5 { vec3(1.12, 1.03, 0.9) } else { vec3(0.9, 0.99, 1.1) }, rng.unit() * 0.6);
        for k in 0..FAN {
            let h = tall * rng.range(0.72, 1.15);
            let out = yaw_dir(turn + (k as f32 + rng.range(-0.3, 0.3)) / FAN as f32 * TAU);
            let blade = Blade { base: root + out * rng.range(0.01, 0.06), out, tall: h, reach: h * rng.range(0.25, 0.76), width: rng.range(0.010, 0.016) };
            let late = if k + 1 < FAN { 0.0 } else { LAWN_LATE };
            let skipped = match version {
                Growth::Near => false,
                Growth::Far => late > 0.0,
                Growth::Coarse => k % 2 == 1,
            };
            if skipped {
                continue;
            }
            // The ground colours the root; `soil` stays above zero, which tells grass from flowers.
            let look = |t: f32| (hue * (0.84 + 0.16 * t), ((1.0 - t) * (1.0 - t)).max(0.01) + late);
            match version {
                Growth::Near => blade.draw(g, &[(0.36, 1.0), (0.72, 0.72)], look),
                Growth::Far => blade.draw(g, &[(0.5, 1.0)], look),
                Growth::Coarse => Blade { width: blade.width * 1.5, ..blade }.draw_plain(g, look),
            }
        }
    }
}

/// Whether a footprint matters to plants that grow at height `y`.
fn concerns(f: &Footprint, y: f32) -> bool {
    f.y >= y - 1.6
}
fn covers(f: &Footprint, p: Vec2, y: f32) -> bool {
    // Along the sides of the footprint, so that its corners stay square.
    concerns(f, y) && (Mat2::from_angle(f.yaw) * gap(f, p)).abs().max_element() < 0.12
}
/// Way from the closest point of a footprint to `p`; zero inside.
fn gap(f: &Footprint, p: Vec2) -> Vec2 {
    let axes = Mat2::from_angle(-f.yaw);
    let q = axes.transpose() * (p - f.center);
    axes * (q - q.clamp(-f.half, f.half))
}
/// Presses a tuft flat against the wall or floor next to it, or down where it would stand inside, so that no blade grows through.
fn make_room(mut xf: Mat4, f: &Footprint) -> Mat4 {
    /// How far the foot of a column stands out from its footprint.
    const PLINTH: f32 = 0.25;
    /// From the middle of a tuft to its outermost root.
    const ROOTS: f32 = TUFT * 0.7;
    let away = gap(f, xf.w_axis.xz());
    let room = away.length() - PLINTH;
    if room <= 0.0 {
        xf.y_axis = Vec4::Y * 0.02;
        return xf;
    }
    let n = away.normalize();
    let m = Mat2::from_cols(xf.x_axis.xz(), xf.z_axis.xz());
    let excess = 1.0 - room.max(0.05) / ((m.transpose() * n).length() * ROOTS);
    if excess <= 0.0 {
        return xf;
    }
    let flat = Mat2::from_cols(Vec2::X - n * n.x * excess, Vec2::Y - n * n.y * excess);
    let r = m.inverse() * flat * m;
    xf * Mat4::from_cols(vec4(r.x_axis.x, 0.0, r.x_axis.y, 0.0), Vec4::Y, vec4(r.y_axis.x, 0.0, r.y_axis.y, 0.0), Vec4::W)
}
/// Does the same for the floors that were laid over a lawn after it had grown.
pub fn pave_over(b: &mut Builder) {
    for (_, lawn) in &mut b.level.lawns {
        let c = lawn.center;
        let near = |f: &&Footprint| (f.y - c.y).abs() < 3.0 && gap(f, c.xz()).length() < LAWN;
        let floors: Vec<&Footprint> = b.footprints.iter().filter(near).collect();
        for t in &mut lawn.tufts {
            let y = t.xf.w_axis.y;
            t.xf = floors.iter().filter(|f| (f.y - y).abs() < 1.0).fold(t.xf, |xf, f| make_room(xf, f));
        }
    }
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
        let l = g.vert(head + d(-0.42) * r * 0.95 + up * 0.02, up, [0.0; 2], color, 0.9);
        let t = g.vert(head + d(0.0) * r * 1.2 + up * 0.03, up, [0.0; 2], color, 0.9);
        let m = g.vert(head + d(0.42) * r * 0.95 + up * 0.02, up, [0.0; 2], color, 0.9);
        g.idx.extend([core, m, t, core, t, l]);
    }
}

// ---------- Rocks ----------
/// Boulder with softened facets. Returns the geometry so callers can also use it as collision.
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
    let round = |i: usize, j: usize| {
        if j == 0 || j == M {
            return Vec3::Y * if j == 0 { -1.0 } else { 1.0 };
        }
        (point(i, j + 1) - point(i, j - 1)).cross(point(i + 1, j) - point(i + N - 1, j)).normalize_or(Vec3::Y)
    };
    for j in 0..M {
        for i in 0..N {
            let soft = [round(i, j), round(i, j + 1), round(i + 1, j + 1), round(i + 1, j)];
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
                    let soft = (n * 0.2 + soft[k] * 0.8).normalize_or(n);
                    let moss = smooth(0.55, 0.9, soft.y) * smooth(0.5, 0.9, h);
                    g.vert(q[k], soft, box_uv(q[k], n, 7.0), c.lerp(vec3(0.68, 0.84, 0.5), moss * 0.7), 0.0)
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

// ---------- Desert ----------
/// Table mountain: sheer walls in bands of colour and a flat top, on a skirt of rubble.
pub fn mesa(b: &mut Builder, at: Vec3, r: f32, h: f32, seed: i32) {
    const SIDES: usize = 18;
    const RINGS: [(f32, f32); 9] = [(0.0, 1.75), (0.16, 1.36), (0.3, 1.1), (0.34, 1.02), (0.62, 0.97), (0.65, 0.9), (0.95, 0.86), (1.0, 0.82), (1.02, 0.0)];
    let point = |i: usize, k: usize| {
        let a = (i % SIDES) as f32 / SIDES as f32 * TAU;
        let d = vec3(a.cos(), 0.0, a.sin());
        let (y, wide) = RINGS[k];
        let rough = 1.0 + 0.3 * noise(d * 1.6 + Vec3::splat(seed as f32 * 2.3)) + 0.1 * noise(d * 5.0 + Vec3::splat(seed as f32 + y));
        at + d * r * wide * rough + Vec3::Y * h * y
    };
    let mut g = Buf { uv_scale: 7.0, ..Default::default() };
    for (k, i) in (0..RINGS.len() - 1).flat_map(|k| (0..SIDES).map(move |i| (k, i))) {
        let q = [point(i, k), point(i, k + 1), point(i + 1, k + 1), point(i + 1, k)];
        for t in [[0, 1, 2], [0, 2, 3]] {
            let n = (q[t[1]] - q[t[0]]).cross(q[t[2]] - q[t[0]]);
            if n.length_squared() < 1e-6 {
                continue;
            }
            let n = n.normalize();
            let ids = t.map(|c| {
                let band = ((q[c].y - at.y) * 0.32 + seed as f32).sin() * 0.5 + 0.5;
                let color = vec3(0.98, 0.82, 0.66).lerp(vec3(0.86, 0.6, 0.5), band * 0.8);
                g.vert(q[c], n, box_uv(q[c], n, 7.0), if k == 0 { dune(q[c].xz()) } else { color }, 0.0)
            });
            g.tri(ids[0], ids[1], ids[2]);
        }
    }
    b.buf(Mat::Rock, at).append(&g, Mat4::IDENTITY);
}

/// Palm: a bent trunk with rings and a crown of fronds. `h` is the height of the crown.
pub fn palm(b: &mut Builder, at: Vec3, h: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let lean = rng.dir();
    let bend = vec3(lean.x, 0.0, lean.z).normalize_or(Vec3::X) * h * rng.range(0.1, 0.24);
    let trunk = |t: f32| at + Vec3::Y * h * t + bend * t.max(0.0).powf(1.8);
    let r = 0.13 + h * 0.012;
    // Kaia reaches the palm crowns from the Court's upper walk.
    // Follow the lean of the trunk, including a cut end below the fronds.
    let reachable = b.level.chapter == crate::chapter::Chapter::Court;
    let mut mesh = Buf::default();
    let wood = if reachable { &mut mesh } else { b.buf(Mat::Wood, at) };
    wood.tint = vec3(0.98, 0.82, 0.66);
    let pts: Vec<(Vec3, f32)> = (0..=18)
        .map(|k| {
            let t = k as f32 / 18.0;
            (trunk(t * 1.03 - 0.03), r * (1.5 - 0.62 * t) * if k % 2 == 0 { 1.14 } else { 0.94 })
        })
        .collect();
    const SIDES: usize = 9;
    limb(wood, &pts, SIDES);
    wood.tint = Vec3::ONE;
    let top = trunk(1.0);
    if reachable {
        let rim = (mesh.verts.len() - (SIDES + 1)) as u32;
        let tip = mesh.vert(top + Vec3::Y * 0.035, Vec3::Y, [0.5; 2], Vec3::ONE, 0.);
        for i in 0..SIDES as u32 {
            mesh.tri(rim + i, rim + i + 1, tip);
        }
        b.mesh_hull(&mesh, Surface::Wood);
        b.buf(Mat::Wood, at).append(&mesh, Mat4::IDENTITY);
    }
    let g = b.buf(Mat::Grass, at);
    let fronds = 13;
    for k in 0..fronds {
        let a = k as f32 / fronds as f32 * TAU * 2.0 + rng.range(-0.2, 0.2);
        let d = vec3(a.cos(), 0.0, a.sin());
        let (len, rise) = (h * rng.range(0.42, 0.54), if k < fronds / 2 { rng.range(0.75, 1.1) } else { rng.range(0.1, 0.5) });
        let spine = |t: f32| top + d * len * t * (1.0 - 0.18 * t) + Vec3::Y * len * (rise * t - 1.25 * t * t);
        let side = Vec3::Y.cross(d);
        let green = vec3(0.3, 0.52, 0.32).lerp(vec3(0.62, 0.74, 0.36), rng.unit());
        const N: usize = 13;
        for i in 0..N {
            let t = 0.1 + 0.9 * i as f32 / N as f32;
            let (p, q) = (spine(t), spine((t + 0.1).min(1.04)));
            let wide = len * 0.27 * (t * 3.0).min(1.0) * (1.12 - t).sqrt();
            for s in [-1.0, 1.0] {
                let tip = q + side * s * wide - Vec3::Y * wide * 0.45 + (q - p).normalize_or(d) * wide * 0.5;
                let n = (side * s * 0.4 + Vec3::Y + d * 0.2).normalize();
                let c = |k: f32| green.lerp(vec3(0.88, 0.86, 0.5), k * 0.55 + t * 0.15);
                let ids = [g.vert(p, n, [0.0; 2], c(0.0), t * 0.5), g.vert(q, n, [0.0; 2], c(0.1), t * 0.5), g.vert(tip, n, [0.0; 2], c(1.0), t)];
                g.tri(ids[0], ids[1], ids[2]);
            }
        }
    }
    if !reachable {
        b.hull(at - vec3(r, 0.5, r), at + vec3(r, h, r), Surface::Wood);
    }
}

// ---------- Trees and vines ----------
/// Tree with round leafy canopies. `h` is the height of the lowest canopy.
pub fn tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32) {
    make_tree(b, at, h, spread, hue, seed, false);
}

/// Where the canopy can be reached from above, support feet on the real
/// branches and the flared trunk instead of an upright bounding box.
pub fn climbable_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32) {
    make_tree(b, at, h, spread, hue, seed, true);
}

fn make_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32, branches: bool) {
    let mut rng = Rng::new(seed);
    let bend = vec3(rng.range(-0.5, 0.5), 0.0, rng.range(-0.5, 0.5)) * h * 0.18;
    let trunk = |t: f32| at + Vec3::Y * h * t + bend * t.max(0.0).powf(1.6);
    let top = trunk(1.0);
    let r = 0.13 + h * 0.035;
    let mut mesh = Buf::default();
    let wood = if branches { &mut mesh } else { b.buf(Mat::Wood, at) };
    wood.tint = vec3(0.86, 0.76, 0.72);
    let flare = [(-0.14, 2.5), (-0.02, 2.0), (0.06, 1.42), (0.16, 1.14), (0.4, 0.95), (0.72, 0.78), (1.0, 0.62), (1.3, 0.3)];
    limb(wood, &flare.map(|(t, k)| (trunk(t), r * k)), 10);
    let mut masses = vec![(top + Vec3::Y * spread * 0.45, spread)];
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + rng.range(-0.4, 0.4);
        let d = vec3(a.cos(), rng.range(-0.1, 0.35), a.sin()) * spread * rng.range(0.75, 1.05);
        let c = top + d;
        // Leaves the trunk steeply and thick, then swings outwards.
        let (from, over) = (trunk(0.66), trunk(0.86) + d.with_y(0.0) * 0.32);
        let arc = |t: f32| from.lerp(over, t).lerp(over.lerp(c, t), t);
        limb(wood, &[(0.0, 0.66), (0.2, 0.5), (0.5, 0.36), (1.0, 0.16)].map(|(t, k)| (arc(t), r * k)), 6);
        masses.push((c, spread * rng.range(0.55, 0.75)));
    }
    wood.tint = Vec3::ONE;
    let leaves = b.buf(Mat::Leaf, at);
    let mid = top + Vec3::Y * spread * 0.3;
    for k in 0..masses.len() {
        canopy(leaves, &masses, k, f32::MIN, mid, spread * 1.7, hue, 1.0, &mut rng);
    }
    if branches {
        b.mesh_hull(&mesh, Surface::Wood);
        b.buf(Mat::Wood, at).append(&mesh, Mat4::IDENTITY);
    } else {
        b.hull(at - vec3(r, 0.5, r), at + vec3(r, h, r), Surface::Wood);
    }
}

/// The same tree for slopes that nobody reaches: no collision, and only a `share` of the leaves.
pub fn far_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, share: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let (top, r) = (at + Vec3::Y * h, 0.15 + h * 0.035);
    let tip=if b.level.chapter==crate::chapter::Chapter::Canopy {1.0} else {1.2};
    let wood = b.buf(Mat::Wood, at);
    wood.tint = vec3(0.86, 0.76, 0.72);
    limb(wood, &[(-0.1, 1.8), (0.12, 1.1), (tip, 0.5)].map(|(t, k)| (at + Vec3::Y * h * t, r * k)), 5);
    wood.tint = Vec3::ONE;
    let mut masses = vec![(top + Vec3::Y * spread * 0.45, spread)];
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + rng.range(-0.4, 0.4);
        masses.push((top + vec3(a.cos(), rng.range(-0.1, 0.35), a.sin()) * spread * rng.range(0.75, 1.0), spread * rng.range(0.6, 0.78)));
    }
    let leaves = b.buf(Mat::Leaf, at);
    for k in 0..masses.len() {
        canopy(leaves, &masses, k, f32::MIN, top + Vec3::Y * spread * 0.3, spread * 1.7, hue, share, &mut rng);
    }
}

/// Round limb through points with a radius each. Where it starts much thicker than it goes on, it spreads into roots.
fn limb(g: &mut Buf, pts: &[(Vec3, f32)], sides: usize) {
    let (base, w, last) = (g.verts.len() as u32, sides as u32 + 1, pts.len() - 1);
    let mut x = Vec3::X;
    let mut along = 0.0;
    for (k, (p, r)) in pts.iter().enumerate() {
        let ((p0, r0), (p1, r1)) = (pts[k.saturating_sub(1)], pts[(k + 1).min(last)]);
        let t = (p1 - p0).normalize_or(Vec3::Y);
        x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector());
        let y = t.cross(x);
        let slope = (r1 - r0) / (p1 - p0).length().max(1e-3);
        let lobes = smooth(1.2, 2.4, r / pts[last / 2].1) * 0.3;
        along += (*p - p0).length() * 0.5;
        for s in 0..=sides {
            let a = s as f32 / sides as f32 * TAU;
            let d = x * a.cos() + y * a.sin();
            g.vert(*p + d * *r * (1.0 + lobes * (a * 5.0).cos()), (d - t * slope).normalize(), [s as f32 / sides as f32, along], Vec3::ONE, 0.0);
        }
    }
    for i in (0..last as u32).flat_map(|k| (0..w - 1).map(move |s| base + k * w + s)) {
        g.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
    }
}

/// Share of a mass of leaves filled by its core.
const CORE: f32 = 0.66;
/// Masses of leaves are a little lower than wide.
const SQUAT: Vec3 = vec3(1.0, 0.84, 1.0);

/// One of the round masses (middle, radius) of a crown: a core in the deepest tone, which hides what lies behind it, with clusters
/// of leaves all around. All of it is lit as if the crown were one big sphere. Nothing grows below `floor`. A `share` below 1 makes do with
/// fewer and larger clusters.
#[allow(clippy::too_many_arguments)]
fn canopy(g: &mut Buf, masses: &[(Vec3, f32)], which: usize, floor: f32, mid: Vec3, reach: f32, hue: f32, share: f32, rng: &mut Rng) {
    let (c, r) = masses[which];
    let (low, high) = leaf_colors(hue);
    let normal = |d: Vec3, p: Vec3| (d + (p - mid).normalize_or(Vec3::Y) * 1.1 + Vec3::Y * 0.35).normalize();
    let color = |d: Vec3, p: Vec3| low.lerp(high, 0.12 + 0.88 * smooth(-0.75, 0.95, (p.y - mid.y) / reach + d.y * 0.35));
    core(g, if share < 1.0 { [6, 3] } else { [8, 5] }, |d| {
        let p = c + d * r * CORE * SQUAT;
        (p, normal(d, p), color(d, p) * 0.88)
    });
    let count = ((22.0 + r * r * 13.0) * share) as usize;
    for k in 0..count {
        // Even all around: a spiral from top to bottom.
        let (y, a) = (1.0 - 2.0 * (k as f32 + rng.unit()) / count as f32, k as f32 * 2.39996 + rng.range(-0.35, 0.35));
        let flat = (1.0 - y * y).max(0.0).sqrt();
        let d = vec3(a.cos() * flat, y, a.sin() * flat);
        // Some loose ones stick out and let the sky through.
        let (out, size) = if k % 4 == 0 { (rng.range(0.98, 1.08), rng.range(0.28, 0.36)) } else { (rng.range(0.74, 0.94), rng.range(0.38, 0.5)) };
        let p = c + d * r * out * SQUAT;
        let (n, tint) = ((normal(d, p) + rng.dir() * 0.15).normalize(), color(d, p) * rng.range(0.94, 1.05));
        let leaf = Cluster { at: p, n, size: r.sqrt() * size * share.powf(-0.4), spin: rng.unit(), kind: (rng.unit() * 4.0) as usize };
        let buried = masses.iter().any(|(q, s)| ((p - *q) / SQUAT).length() < s * CORE);
        if !buried && p.y > floor {
            leaf.draw(g, tint);
        }
    }
}

/// The tree at the end of the wadi. Three smaller sprays grow out
/// around the main branch. Their overlap is shaded as a single bough.
pub fn crown(g: &mut Buf, at: Vec3, r: f32, hue: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let start = rng.unit() * std::f32::consts::TAU;
    let mut masses = [(at, r * 0.79); 4];
    for (i, p) in masses[1..].iter_mut().enumerate() {
        let (s, c) = (start + i as f32 * 2.09 + rng.range(-0.35, 0.35)).sin_cos();
        let lift = if i == 1 { rng.range(0.24, 0.42) } else { rng.range(-0.28, 0.07) };
        *p = (at + vec3(c * 0.67, lift, s * 0.67) * r, r * rng.range(0.43, 0.62));
    }
    for k in 0..masses.len() {
        canopy(g, &masses, k, f32::MIN, at, r * 1.38, hue, 0.6, &mut rng);
    }
}

/// Closed low ball. `at` gives position, normal and colour for a direction.
fn core(g: &mut Buf, [sides, rows]: [u32; 2], at: impl Fn(Vec3) -> (Vec3, Vec3, Vec3)) {
    let base = g.verts.len() as u32;
    for (j, i) in (0..=rows).flat_map(|j| (0..=sides).map(move |i| (j, i))) {
        let ((sb, cb), (sa, ca)) = ((j as f32 / rows as f32 * std::f32::consts::PI).sin_cos(), (i as f32 / sides as f32 * TAU).sin_cos());
        let (p, n, c) = at(vec3(ca * sb, -cb, sa * sb));
        // Beyond the sheet: part of a crown, see `mesh.wgsl`. The middle of a cluster is closed.
        g.vert(p, n, [1.25, 0.25], c, LEAF_WIND);
    }
    for (j, i) in (0..rows).flat_map(|j| (0..sides).map(move |i| (j, i))) {
        let q = base + j * (sides + 1) + i;
        if j > 0 {
            g.idx.extend([q, q + sides + 1, q + 1]);
        }
        if j + 1 < rows {
            g.idx.extend([q + 1, q + sides + 1, q + sides + 2]);
        }
    }
}

const LEAF_WIND: f32 = 0.35;
/// Cards on top of a crown stand up when they turn to the viewer. They are stored this share of their size higher, and the shader takes
/// it off again, so that the birds find their perch on top of the leaves and not between them.
const RISE: f32 = 0.4;
/// Square card with a cluster of leaves.
struct Cluster {
    at: Vec3,
    /// Of the crown at this place, and of the card before the shader turns it to the viewer.
    n: Vec3,
    /// Half the side, in metres.
    size: f32,
    /// Turns around `n`.
    spin: f32,
    /// Cell of the sheet.
    kind: usize,
}
impl Cluster {
    /// The shader needs the middle of the card at each corner. It finds it from the normal and from `uv`: the whole part, less 2, is the
    /// corner in the sheet of 2 x 2 cells, and the rest is half of `size` and `spin`. See `turn_card` in `mesh.wgsl`.
    fn draw(&self, g: &mut Buf, color: Vec3) {
        let (x, y) = self.n.any_orthonormal_pair();
        let turn = Vec2::from_angle(self.spin * TAU) * self.size;
        let at = self.at + Vec3::Y * (RISE * self.size * self.n.y.max(0.0));
        let [a, b, c, d] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v): (f32, f32)| {
            let k = turn.rotate(vec2(u, v) * 2.0 - 1.0);
            let cell = vec2((self.kind % 2) as f32, (self.kind / 2) as f32);
            let uv = Vec2::splat(2.0) + cell * 2.0 + vec2(u, v) + vec2(self.size * 0.5, self.spin).min(Vec2::splat(0.999));
            g.vert(at + x * k.x + y * k.y, self.n, uv.to_array(), color, LEAF_WIND)
        });
        g.idx.extend([a, b, c, a, c, d]);
    }
}

/// Clusters of rounded leaves around a closed middle, 2 x 2 of them, almost white: every crown brings its own colours.
pub fn leaf_sheet() -> TextureData {
    const CELL: usize = 192;
    const SIDE: usize = CELL * 2;
    let mut rng = Rng::new(77);
    let mut px = vec![vec4(0.86, 0.88, 0.85, 0.0); SIDE * SIDE];
    for cell in 0..4 {
        // The outer leaves lie below the inner ones.
        for (count, dist) in [(15, 0.36), (13, 0.27), (10, 0.17), (6, 0.07), (2, 0.01)] {
            let turn = rng.range(0.0, TAU);
            for k in 0..count {
                let a = turn + (k as f32 + rng.range(-0.3, 0.3)) / count as f32 * TAU;
                let at = Vec2::splat(0.5) + Vec2::from_angle(a) * dist * rng.range(0.85, 1.0);
                let axis = Vec2::from_angle(a + rng.range(-0.5, 0.5));
                let long = rng.range(0.095, 0.12);
                let tone = rng.range(0.8, 1.0);
                let reach = |v: f32| ((v - long) * CELL as f32).max(0.0) as usize..(((v + long) * CELL as f32) as usize + 2).min(CELL);
                for (i, j) in reach(at.y).flat_map(|j| reach(at.x).map(move |i| (i, j))) {
                    let p = vec2(i as f32 + 0.5, j as f32 + 0.5) / CELL as f32 - at;
                    let (u, v) = (p.dot(axis) / long, p.perp_dot(axis) / long);
                    let half = 0.66 * (1.0 - u * u).max(0.0).powf(0.6) * (1.0 - 0.2 * u);
                    let cover = ((half - v.abs()) * long * CELL as f32 + 0.5).clamp(0.0, 1.0) * (u.abs() < 1.0) as u8 as f32;
                    // Lighter towards the tip, and one half a little darker than the other.
                    let light = tone * (0.93 + 0.07 * u) * if v > 0.0 { 1.0 } else { 0.955 };
                    let out = &mut px[(cell / 2 * CELL + j) * SIDE + cell % 2 * CELL + i];
                    *out = out.truncate().lerp(vec3(light, light * 1.01, light * 0.97), cover).extend(out.w.max(cover));
                }
            }
        }
    }
    let rgba = px.iter().flat_map(|p| p.to_array().map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect();
    TextureData { w: SIDE as u32, h: SIDE as u32, rgba, srgb: true, repeat: false }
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
    canopy(g, &[(at + Vec3::Y * r * 0.45, r)], 0, at.y + r * 0.1, at, r * 1.3, hue, 1.0, &mut rng);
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
    /// Vertical and horizontal travel from the lip to the pool.
    pub drop: f32,
    pub reach: f32,
}
impl Waterfall {
    // The transparent mesh extends below the waterline so it can fade out.
    const EXTEND: f32 = 1.5;

    pub fn time_at_drop(&self, below: f32) -> f32 {
        ((below / (self.drop * Self::EXTEND) + 0.12) / 1.12).clamp(0.0, 1.0)
    }

    pub fn impact(&self, u: f32) -> Vec3 {
        self.point(u, self.time_at_drop(self.drop))
    }

    /// Point of the sheet: `u` across in -0.5..0.5, `t` from the lip to the bottom in 0..1.
    pub fn point(&self, u: f32, t: f32) -> Vec3 {
        let side = Vec3::Y.cross(self.out);
        let fall = (t * 1.12 - 0.12).max(0.0) * Self::EXTEND;
        // After leaving the lip, horizontal distance grows with time and
        // vertical distance with its square. The middle leads the edges.
        let lip = (t * 9.0).min(1.0) * 1.6 - 0.8;
        let ahead = lip + fall.sqrt() * (self.reach - 0.8) - 1.6 * u * u;
        self.top + side * u * self.width * (1.0 + t * 0.25) + self.out * ahead - Vec3::Y * fall * self.drop
    }
}

/// Sheet of falling water starting at the lip `top`, pouring along `out`. The moving strands are drawn every frame.
pub fn waterfall(b: &mut Builder, top: Vec3, out: Vec3, width: f32, drop: f32, reach: f32) {
    let w = Waterfall { top, out, width, drop, reach };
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
            let alpha = (1.0 - (u.abs() * 2.0).powi(6)) * (1.0 - t).powf(0.4) * (t * 30.0 + 0.4).min(1.0);
            let color = vec3(0.6, 0.88, 0.98).lerp(Vec3::ONE, (0.25 + t).min(1.0));
            g.vert(w.point(u, t), n, [(u + 0.5) * repeats, t * drop * Waterfall::EXTEND / 26.0], color, alpha);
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

/// Pillar of rock with trees on top and on its shoulders.
pub fn peak(b: &mut Builder, at: Vec3, r: f32, h: f32, seed: i32) {
    let hash = |s: i32| hash(seed, 64, s);
    let parts = [(Vec3::ZERO, 1.0, 1.0), (vec3(r * 0.9, 0.0, -r * 0.3), 0.62, 0.66), (vec3(-r * 0.7, 0.0, r * 0.6), 0.7, 0.5)];
    for (k, (shift, wide, tall)) in parts.into_iter().enumerate() {
        let (r, h) = (r * wide, h * tall);
        let g = boulder(at + shift, vec3(r, h, r), seed + k as i32 * 7);
        let top = g.verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
        b.buf(Mat::Rock, at).append(&g, Mat4::IDENTITY);
        for i in 0..5 - k as i32 {
            let a = i as f32 * 2.4 + hash(k as i32) * TAU;
            let out = r * if i == 0 { 0.0 } else { 0.42 };
            let p = at + shift + vec3(a.cos() * out, top - 1.0 - out * 0.5, a.sin() * out);
            far_tree(b, p, 3.0, r * 0.3 + hash(i + 9) * 1.4, hash(i + 20) * 0.2, 0.1, (seed * 13 + i + k as i32 * 5) as u32);
        }
    }
}

/// Model made of a single boulder, for loose props.
pub fn boulder_model(size: Vec3, seed: i32) -> Model {
    let mut m = Model::new();
    *buf(&mut m, Mat::Rock) = boulder(Vec3::ZERO, size, seed);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Heights of the upward faces of `mats` above and below a place, by cells of 1 m.
    struct Floors(std::collections::HashMap<(i32, i32), Vec<[Vec3; 3]>>);
    impl Floors {
        fn new(level: &crate::world::level::build::Level, mats: &[Mat]) -> Self {
            let mut cells: std::collections::HashMap<_, Vec<_>> = Default::default();
            for (_, g) in level.chunks.iter().flat_map(|c| &c.model).filter(|(m, _)| mats.contains(m)) {
                for t in g.idx.chunks_exact(3) {
                    let t = [t[0], t[1], t[2]].map(|i| Vec3::from(g.verts[i as usize].pos));
                    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                    if n.y.abs() > 0.8 {
                        let (lo, hi) = (t[0].min(t[1]).min(t[2]).floor(), t[0].max(t[1]).max(t[2]).floor());
                        for (x, z) in (lo.x as i32..=hi.x as i32).flat_map(|x| (lo.z as i32..=hi.z as i32).map(move |z| (x, z))) {
                            cells.entry((x, z)).or_default().push(t);
                        }
                    }
                }
            }
            Self(cells)
        }
        fn at(&self, p: Vec3) -> impl Iterator<Item = f32> {
            let cell = self.0.get(&(p.x.floor() as i32, p.z.floor() as i32));
            cell.into_iter().flatten().filter_map(move |[a, b, c]| {
                let n = (b - a).cross(c - a);
                let inside = |p0: Vec3, p1: Vec3| (p1 - p0).cross(p - p0).y * n.y.signum() >= 0.0;
                (inside(*a, *b) && inside(*b, *c) && inside(*c, *a)).then(|| a.y + ((a.x - p.x) * n.x + (a.z - p.z) * n.z) / n.y)
            })
        }
    }

    /// The renderer takes larger foliage for trees: it would cast shadows and never fade, see `GRASS_RADIUS` in render/scene.rs.
    #[test]
    fn tufts_are_small_enough_to_count_as_grass() {
        let radius = |m: &Model| {
            let p = || m.values().flat_map(|g| &g.verts).map(|v| Vec3::from(v.pos));
            let mid = p().fold(Vec3::MAX, Vec3::min).midpoint(p().fold(Vec3::MIN, Vec3::max));
            p().map(|q| q.distance(mid)).fold(0.0, f32::max)
        };
        let radii: Vec<f32> = plant_models().iter().map(|[near, _]| radius(near)).collect();
        for t in crate::world::level::build(Default::default()).lawns.iter().flat_map(|(_, l)| &l.tufts) {
            let r = radii[t.kind] * t.xf.x_axis.length().max(t.xf.y_axis.length()).max(t.xf.z_axis.length());
            assert!(r < 1.6, "the tuft at {} reaches {r} m", t.xf.w_axis);
        }
    }

    #[test]
    fn the_shader_knows_the_numbers_of_the_plants() {
        let number = |code: &str, name: &str| -> f32 {
            let (_, rest) = code.split_once(name).unwrap_or_else(|| panic!("no {name}"));
            rest.split_once("= ").and_then(|(_, n)| n.split(';').next()?.parse().ok()).unwrap_or_else(|| panic!("{name} has no value"))
        };
        let shader = include_str!("../render/shaders/mesh.wgsl");
        assert_eq!(number(shader, "const RISE"), RISE);
        // The extra blades have to be in the ground before the distant models, which lack them, take over.
        assert_eq!(number(shader, "const LAWN_GONE"), number(include_str!("level/scene.rs"), "const THIN: f32") - 1.0);
        assert_eq!(number(shader, "const REEDS_GONE"), number(include_str!("level/cover.rs"), "const THIN: f32") - 1.0);
    }

    #[test]
    fn no_blade_grows_through_a_floor() {
        let level = crate::world::level::build(Default::default());
        let floors = Floors::new(&level, &[Mat::Paving, Mat::Stone, Mat::Marble, Mat::Gold]);
        let ground = Floors::new(&level, &[Mat::Ground]);
        let models = plant_models();
        let (mut blades, mut bad) = (0, vec![]);
        for t in level.lawns.iter().flat_map(|(_, l)| &l.tufts).filter(|t| t.kind < GRASS_KINDS) {
            for blade in models[t.kind][0][&Mat::Grass].verts.chunks_exact(6) {
                blades += 1;
                let at = |i: usize| t.xf.transform_point3(blade[i].pos.into());
                let line = [at(0), at(1).midpoint(at(2)), at(3).midpoint(at(4)), at(5)];
                let through = line.windows(2).any(|s| {
                    (0..8).map(|k| s[0].lerp(s[1], (k as f32 + 0.5) / 8.0)).any(|p| {
                        let soil = ground.at(p).fold(f32::MIN, f32::max);
                        floors.at(p).any(|y| y > soil && y > line[0].y && y < p.y && p.y - y < 0.05)
                    })
                });
                if through {
                    bad.push(line[0]);
                }
            }
        }
        assert!(bad.is_empty(), "{} of {blades} blades stand in floors: {bad:.1?}", bad.len());
    }
}
