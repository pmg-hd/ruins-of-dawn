//! Low-poly mesh forge: chamfered solids for guardians and weapons.
//!
//! Every solid is a closed polyhedron whose faces are inset by the chamfer. Face corners keep the face normal and the chamfer strips
//! interpolate between neighbours, so planes stay crisp, edges catch the light and the hull stays watertight for the outline pass.
use crate::types::*;
use std::{collections::HashMap, f32::consts::TAU};

/// Polygon mesh with outward counter-clockwise faces.
#[derive(Clone, Debug, Default)]
pub struct Solid {
    pub pts: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
}

impl Solid {
    /// Skins consecutive sections that share a point count, listed counter-clockwise when seen from the last section.
    pub fn tube(sections: &[Vec<Vec3>], closed: bool) -> Self {
        let n = sections.first().map_or(0, Vec::len);
        let count = sections.len();
        let pts = sections.iter().flatten().copied().collect();
        let mut faces = vec![];
        let links = if closed { count } else { count.saturating_sub(1) };
        for s in 0..links {
            let (a, b) = (s * n, (s + 1) % count * n);
            faces.extend((0..n).map(|k| vec![a + k, a + (k + 1) % n, b + (k + 1) % n, b + k]));
        }
        if !closed && count > 0 {
            faces.push((0..n).rev().collect());
            faces.push((0..n).map(|k| (count - 1) * n + k).collect());
        }
        Self { pts, faces }
    }

    /// Box centred at the origin whose top face is scaled by `top` (x, z).
    pub fn block(half: Vec3, top: Vec2) -> Self {
        let ring = |y: f32, s: Vec2| {
            [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, z)| vec3(x * half.x * s.x, y, z * half.z * s.y)).to_vec()
        };
        Self::tube(&[ring(-half.y, Vec2::ONE), ring(half.y, top)], false)
    }

    /// Stacked elliptic rings `(y, rx, rz)` from bottom to top; a zero radius would collapse, so tips keep a tiny ring.
    pub fn loft(sides: usize, rings: &[(f32, f32, f32)]) -> Self {
        let half_step = TAU / sides as f32 * 0.5;
        let section = |&(y, rx, rz): &(f32, f32, f32)| {
            let at = |k: usize| k as f32 / sides as f32 * TAU + half_step;
            (0..sides).map(|k| vec3(at(k).sin() * rx.max(0.004), y, at(k).cos() * rz.max(0.004))).collect()
        };
        Self::tube(&rings.iter().map(section).collect::<Vec<_>>(), false)
    }

    pub fn gem(sides: usize, radius: f32, up: f32, down: f32) -> Self {
        Self::loft(sides, &[(-down, 0.0, 0.0), (0.0, radius, radius), (up, 0.0, 0.0)])
    }

    /// Arc in the XY plane, from angle `a0` to `a1` (0 = +Y, clockwise seen from +Z). A full turn closes into a hoop.
    pub fn arc(radius: f32, width: f32, depth: f32, segments: usize, a0: f32, a1: f32) -> Self {
        let closed = (a1 - a0).abs() > TAU - 1e-3;
        let count = if closed { segments } else { segments + 1 };
        let section = |k: usize| {
            let a = a0 + (a1 - a0) * k as f32 / segments as f32;
            let out = vec3(a.sin(), a.cos(), 0.0);
            let (i, o, z) = (out * (radius - width * 0.5), out * (radius + width * 0.5), Vec3::Z * depth * 0.5);
            vec![i - z, o - z, o + z, i + z]
        };
        Self::tube(&(0..count).map(section).collect::<Vec<_>>(), closed)
    }

    /// Curved blade in the YZ plane. Stations are `(y, z_back, z_edge, half_thickness)`; the edge side is sharp.
    pub fn blade(stations: &[(f32, f32, f32, f32)]) -> Self {
        let section = |&(y, back, edge, th): &(f32, f32, f32, f32)| {
            vec![vec3(-th, y, back), vec3(-th * 0.15, y, edge), vec3(th * 0.15, y, edge), vec3(th, y, back)]
        };
        Self::tube(&stations.iter().map(section).collect::<Vec<_>>(), false)
    }

    /// Chipped, hand-carved irregularity: moves every corner by up to `amount`.
    pub fn rough(mut self, seed: u32, amount: f32) -> Self {
        for (k, p) in self.pts.iter_mut().enumerate() {
            let h = |axis: u32| hash(seed.wrapping_mul(977).wrapping_add(k as u32 * 3 + axis)) * 2.0 - 1.0;
            *p += vec3(h(0), h(1), h(2)) * amount;
        }
        self
    }
}

/// Deterministic 0..1 value for an integer.
pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 16)) >> 8) as f32 / 16_777_216.0
}

#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub color: Vec3,
    /// Brightness of the worn edges relative to the faces.
    pub edge: f32,
    /// Darkening towards the bottom of the solid.
    pub grime: f32,
    /// How much the faces that look up turn green.
    pub moss: f32,
}
impl Paint {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { color: Vec3::new(r, g, b), edge: 1.14, grime: 0.16, moss: 0.0 }
    }
    pub const fn mossy(self, moss: f32) -> Self {
        Self { moss, ..self }
    }
    pub const fn clean(self) -> Self {
        Self { edge: 1.06, grime: 0.04, ..self }
    }
}

/// Which material a solid ends up in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Lit,
    Glow,
}

const MOSS: Vec3 = Vec3::new(0.47, 0.60, 0.33);

/// Accumulates solids into one mesh with a lit and a glowing part.
#[derive(Default)]
pub struct Forge {
    verts: Vec<Vertex>,
    lit: Vec<u32>,
    glow: Vec<u32>,
}

impl Forge {
    pub fn lit(&mut self, s: Solid, xf: Mat4, chamfer: f32, paint: Paint) -> &mut Self {
        self.add(s, xf, chamfer, paint, Layer::Lit)
    }
    pub fn glow(&mut self, s: Solid, xf: Mat4, chamfer: f32) -> &mut Self {
        self.add(s, xf, chamfer, Paint { color: Vec3::ONE, edge: 1.0, grime: 0.0, moss: 0.0 }, Layer::Glow)
    }
    /// Same solid on both sides of the X = 0 plane.
    pub fn pair(&mut self, s: Solid, xf: Mat4, chamfer: f32, paint: Paint) -> &mut Self {
        let mirror = Mat4::from_scale(vec3(-1.0, 1.0, 1.0));
        self.lit(s.clone(), xf, chamfer, paint).lit(s, mirror * xf, chamfer, paint)
    }

    pub fn add(&mut self, mut s: Solid, xf: Mat4, chamfer: f32, paint: Paint, layer: Layer) -> &mut Self {
        for p in &mut s.pts {
            *p = xf.transform_point3(*p);
        }
        if xf.determinant() < 0.0 {
            s.faces.iter_mut().for_each(|f| f.reverse());
        }
        let normals: Vec<Vec3> = s.faces.iter().map(|f| face_normal(&s.pts, f)).collect();
        let facing = xf.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        let bounds = s.pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
        let tone = |f: usize, y: f32, edge: f32| {
            let height = (y - bounds.0) / (bounds.1 - bounds.0).max(1e-3);
            let shade = (0.95 + 0.1 * hash(f as u32 + self.verts.len() as u32)) * (1.0 - paint.grime * (1.0 - height)) * edge;
            if layer == Layer::Glow {
                // Unlit, so the facets of a crystal are painted: bright in front, deeper towards the sides.
                return paint.color * (0.62 + 0.38 * normals[f].dot(facing).abs().powi(2)) * (0.9 + 0.1 * hash(f as u32));
            }
            let moss = paint.moss * ((normals[f].y - 0.45) / 0.4).clamp(0.0, 1.0);
            (paint.color.lerp(MOSS, moss) * shade).min(Vec3::ONE)
        };

        // corner[(face, point)] -> inset position
        let mut corner = HashMap::new();
        for (f, loop_) in s.faces.iter().enumerate() {
            for k in 0..loop_.len() {
                corner.insert((f, loop_[k]), inset(&s.pts, loop_, k, chamfer));
            }
        }
        let mut owner = HashMap::new();
        for (f, l) in s.faces.iter().enumerate() {
            for k in 0..l.len() {
                owner.insert((l[k], l[(k + 1) % l.len()]), f);
            }
        }

        let mut polys: Vec<Vec<Vertex>> = vec![];
        let vertex = |f: usize, p: usize, edge: f32| {
            let pos: Vec3 = corner[&(f, p)];
            let c = tone(f, pos.y, edge);
            Vertex { pos: pos.into(), normal: normals[f].into(), uv: box_uv(pos, normals[f]), color: rgb8(c) }
        };
        for (f, l) in s.faces.iter().enumerate() {
            polys.push(l.iter().map(|&p| vertex(f, p, 1.0)).collect());
        }
        if chamfer > 0.0 {
            for (f, l) in s.faces.iter().enumerate() {
                for k in 0..l.len() {
                    let (u, v) = (l[k], l[(k + 1) % l.len()]);
                    if u < v && let Some(&g) = owner.get(&(v, u)) {
                        polys.push([(f, v), (f, u), (g, u), (g, v)].map(|(a, b)| vertex(a, b, paint.edge)).to_vec());
                    }
                }
            }
            for p in 0..s.pts.len() {
                polys.push(around(&s.faces, &owner, p).into_iter().map(|f| vertex(f, p, paint.edge)).collect());
            }
        }
        for poly in polys {
            self.fan(&poly, layer);
        }
        self
    }

    fn fan(&mut self, poly: &[Vertex], layer: Layer) {
        let base = self.verts.len() as u32;
        self.verts.extend_from_slice(poly);
        let out = if layer == Layer::Lit { &mut self.lit } else { &mut self.glow };
        for k in 1..poly.len().saturating_sub(1) as u32 {
            out.extend([base, base + k, base + k + 1]);
        }
    }

    /// Mesh with `lit` first and `glow` after it; empty parts are skipped.
    pub fn build(&self, lit: MatId, glow: MatId) -> MeshData {
        let mut m = MeshData { verts: self.verts.clone(), ..Default::default() };
        for (idx, mat) in [(&self.lit, lit), (&self.glow, glow)] {
            if !idx.is_empty() {
                m.parts.push(Part { start: m.indices.len() as u32, count: idx.len() as u32, mat });
                m.indices.extend_from_slice(idx);
            }
        }
        m
    }
}

/// Newell's method: also right for the slightly warped quads that `rough` leaves.
fn face_normal(pts: &[Vec3], f: &[usize]) -> Vec3 {
    let n = f.len();
    (0..n).fold(Vec3::ZERO, |acc, k| acc + pts[f[k]].cross(pts[f[(k + 1) % n]])).normalize_or(Vec3::Y)
}

/// Moves corner `k` inside its face so it sits `d` away from both edges.
fn inset(pts: &[Vec3], f: &[usize], k: usize, d: f32) -> Vec3 {
    let n = f.len();
    let (prev, p, next) = (pts[f[(k + n - 1) % n]], pts[f[k]], pts[f[(k + 1) % n]]);
    let (a, b) = (prev - p, next - p);
    let sin = a.normalize_or_zero().cross(b.normalize_or_zero()).length().max(0.35);
    let d = (d / sin).min(a.length() * 0.42).min(b.length() * 0.42);
    p + (a.normalize_or_zero() + b.normalize_or_zero()) * d
}

/// Faces around a point, counter-clockwise from outside.
fn around(faces: &[Vec<usize>], owner: &HashMap<(usize, usize), usize>, p: usize) -> Vec<usize> {
    let Some(first) = faces.iter().position(|f| f.contains(&p)) else { return vec![] };
    let mut ring = vec![first];
    let mut f = first;
    while let Some(k) = faces[f].iter().position(|&q| q == p) {
        let next = faces[f][(k + 1) % faces[f].len()];
        match owner.get(&(next, p)) {
            Some(&g) if g != first && ring.len() < 16 => ring.push(g),
            _ => break,
        }
        f = ring[ring.len() - 1];
    }
    ring.reverse();
    ring
}

fn box_uv(p: Vec3, n: Vec3) -> [f32; 2] {
    let a = n.abs();
    let uv = if a.y > a.x && a.y > a.z { vec2(p.x, p.z) } else if a.x > a.z { vec2(p.z, p.y) } else { vec2(p.x, p.y) };
    (uv * 0.6).into()
}

fn rgb8(c: Vec3) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [q(c.x), q(c.y), q(c.z), 0]
}

pub fn at(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(vec3(x, y, z))
}
/// Rotation in degrees around X, Y, Z, applied in that order.
pub fn turn(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_rotation_z(z.to_radians()) * Mat4::from_rotation_y(y.to_radians()) * Mat4::from_rotation_x(x.to_radians())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(m: &MeshData) -> f32 {
        let p = |i: u32| Vec3::from(m.verts[i as usize].pos);
        m.indices.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0).sum()
    }
    /// Every edge must be used once in each direction, comparing by position.
    fn watertight(m: &MeshData) -> bool {
        let key = |i: u32| m.verts[i as usize].pos.map(|v| (v * 4096.0).round() as i64);
        let mut edges: HashMap<_, i32> = HashMap::new();
        for t in m.indices.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (key(a), key(b));
                if a != b {
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
        }
        edges.values().all(|n| *n == 0)
    }
    fn mesh(s: Solid, xf: Mat4) -> MeshData {
        let mut f = Forge::default();
        f.lit(s, xf, 0.02, Paint::new(0.5, 0.5, 0.5));
        f.build(MatId(0), MatId(1))
    }

    #[test]
    fn solids_are_closed_and_face_outwards() {
        let mirrored = Mat4::from_scale(vec3(-1.0, 1.0, 1.0));
        let blade = Solid::blade(&[(0.0, -0.1, 0.1, 0.03), (0.5, -0.05, 0.2, 0.03), (1.0, 0.1, 0.15, 0.01)]);
        for s in [Solid::block(vec3(0.5, 0.3, 0.4), vec2(0.7, 0.8)), Solid::loft(6, &[(0.0, 0.3, 0.3), (0.5, 0.4, 0.2), (0.8, 0.1, 0.1)]),
            Solid::gem(6, 0.3, 0.5, 0.4), Solid::arc(1.0, 0.2, 0.1, 12, 0.0, TAU), Solid::arc(1.0, 0.2, 0.1, 6, 0.3, 2.0), blade] {
            for xf in [Mat4::IDENTITY, mirrored] {
                let m = mesh(s.clone(), xf);
                assert!(watertight(&m));
                assert!(volume(&m) > 0.0, "inside out");
            }
        }
    }
}
