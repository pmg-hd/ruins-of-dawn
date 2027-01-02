//! Clay for bodies with muscles: round shapes that melt into each other, skinned with one smooth surface, and ornaments that follow it.
//!
//! A `Clay` is a distance field. `Statue` turns it into geometry: `skin` covers it with a fine even net whose corners lie exactly on the
//! surface, `stud` sets a domed stone into it and `ridge` lays a bead of metal along it, so nothing floats and nothing has corners.
use super::{forge::hash, rig::Joint};
use crate::types::*;
use std::{collections::HashMap, f32::consts::TAU};

#[derive(Clone, Copy, Debug)]
enum Form {
    /// Ellipsoid: centre, turn, half axes.
    Ball(Vec3, Quat, Vec3),
    /// Round cone between two balls.
    Bone(Vec3, Vec3, f32, f32),
}
#[derive(Clone, Copy, Debug)]
struct Blob {
    form: Form,
    melt: f32,
    dig: bool,
}

#[derive(Clone, Debug)]
pub struct Clay {
    blobs: Vec<Blob>,
    melt: f32,
}

impl Form {
    fn distance(&self, p: Vec3) -> f32 {
        match *self {
            Form::Ball(c, q, r) => {
                let p = q.inverse() * (p - c);
                let a = (p / r).length();
                let b = (p / (r * r)).length();
                if b < 1e-6 { -r.min_element() } else { a * (a - 1.0) / b }
            }
            Form::Bone(a, b, ra, rb) => {
                let axis = b - a;
                let t = ((p - a).dot(axis) / axis.length_squared().max(1e-9)).clamp(0.0, 1.0);
                // Eased, so that a limb swells and tapers instead of being a cone.
                p.distance(a + axis * t) - (ra + (rb - ra) * (t * t * (3.0 - 2.0 * t)))
            }
        }
    }
    fn bounds(&self) -> (Vec3, Vec3) {
        match *self {
            Form::Ball(c, _, r) => (c - Vec3::splat(r.max_element()), c + Vec3::splat(r.max_element())),
            Form::Bone(a, b, ra, rb) => ((a - ra).min(b - rb), (a + ra).max(b + rb)),
        }
    }
}

impl Default for Clay {
    fn default() -> Self {
        Self { blobs: vec![], melt: 0.1 }
    }
}

impl Clay {
    /// How softly the next shapes join what is already there, in metres.
    pub fn melt(&mut self, k: f32) -> &mut Self {
        self.melt = k;
        self
    }
    fn add(&mut self, form: Form, dig: bool) -> &mut Self {
        self.blobs.push(Blob { form, melt: self.melt.max(1e-4), dig });
        self
    }
    pub fn ball(&mut self, c: Vec3, r: Vec3) -> &mut Self {
        self.add(Form::Ball(c, Quat::IDENTITY, r), false)
    }
    pub fn egg(&mut self, c: Vec3, q: Quat, r: Vec3) -> &mut Self {
        self.add(Form::Ball(c, q, r), false)
    }
    pub fn bone(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32) -> &mut Self {
        self.add(Form::Bone(a, b, ra, rb), false)
    }
    /// Takes clay away.
    pub fn dig(&mut self, c: Vec3, q: Quat, r: Vec3) -> &mut Self {
        self.add(Form::Ball(c, q, r), true)
    }
    /// The same on both sides of the X = 0 plane.
    pub fn both(&mut self, build: impl Fn(&mut Self, f32)) -> &mut Self {
        build(self, 1.0);
        build(self, -1.0);
        self
    }
    /// Another lump of clay, moved and scaled.
    pub fn join(&mut self, other: &Clay, at: Joint, scale: f32) -> &mut Self {
        for b in &other.blobs {
            let form = match b.form {
                Form::Ball(c, q, r) => Form::Ball(at.point(c * scale), at.rot * q, r * scale),
                Form::Bone(a, e, ra, rb) => Form::Bone(at.point(a * scale), at.point(e * scale), ra * scale, rb * scale),
            };
            self.blobs.push(Blob { form, melt: (b.melt * scale).max(self.melt), dig: b.dig });
        }
        self
    }

    pub fn distance(&self, p: Vec3) -> f32 {
        let mut d = 1e3f32;
        for b in &self.blobs {
            let e = b.form.distance(p);
            let (k, near) = (b.melt, if b.dig { -e } else { e });
            // Polynomial smooth minimum; digging is the maximum with the negative.
            let (x, y) = if b.dig { (-d, -near) } else { (d, near) };
            let h = (k - (x - y).abs()).max(0.0) / k;
            let m = x.min(y) - h * h * k * 0.25;
            d = if b.dig { -m } else { m };
        }
        d
    }
    pub fn normal(&self, p: Vec3) -> Vec3 {
        const E: f32 = 0.002;
        let g = |v: Vec3| self.distance(p + v * E) - self.distance(p - v * E);
        vec3(g(Vec3::X), g(Vec3::Y), g(Vec3::Z)).normalize_or(Vec3::Y)
    }
    /// The closest place on the surface.
    pub fn land(&self, mut p: Vec3) -> Vec3 {
        for _ in 0..5 {
            let d = self.distance(p);
            if d.abs() < 1e-4 {
                break;
            }
            p -= self.normal(p) * d * 0.9;
        }
        p
    }
    /// Where a line from the inside leaves the clay for the last time.
    pub fn cast(&self, from: Vec3, dir: Vec3) -> Vec3 {
        let dir = dir.normalize_or(Vec3::Y);
        let mut t = 6.0;
        for _ in 0..60 {
            let d = self.distance(from + dir * t);
            if d < 1e-3 || t <= 0.0 {
                break;
            }
            t -= d * 0.8;
        }
        from + dir * t.max(0.0)
    }
    fn bounds(&self) -> (Vec3, Vec3) {
        let solid = self.blobs.iter().filter(|b| !b.dig);
        solid.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), b| {
            let (a, c) = b.form.bounds();
            (lo.min(a), hi.max(c))
        })
    }

    /// Even net over the whole surface: places, normals and triangles.
    pub fn net(&self, cell: f32) -> Net {
        let (lo, hi) = self.bounds();
        if lo.x > hi.x {
            return Net::default();
        }
        let lo = lo - cell * 2.3;
        let n = ((hi - lo) / cell).ceil().as_ivec3() + 3;
        let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
        let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * cell;
        let key = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
        // Far from the surface its neighbours cannot cross it either.
        let mut d = vec![0.0f32; nx * ny * nz];
        for z in 0..nz {
            for y in 0..ny {
                let mut skip = 0.0;
                for x in 0..nx {
                    let v = &mut d[key(x, y, z)];
                    if skip > cell * 2.0 {
                        skip -= cell;
                        *v = 1.0;
                        continue;
                    }
                    *v = self.distance(at(x, y, z));
                    skip = *v * 0.5;
                }
            }
        }
        let mut net = Net::default();
        let mut owner: HashMap<usize, u32> = HashMap::new();
        const EDGES: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let c: [f32; 8] = std::array::from_fn(|i| d[key(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2))]);
                    let inside = c.iter().filter(|v| **v < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let corner = |i: usize| vec3((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32);
                    let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                    for (a, b) in EDGES {
                        if (c[a] < 0.0) != (c[b] < 0.0) {
                            sum += corner(a).lerp(corner(b), c[a] / (c[a] - c[b]));
                            count += 1.0;
                        }
                    }
                    let p = self.land(at(x, y, z) + sum / count * cell);
                    owner.insert(key(x, y, z), net.at.len() as u32);
                    net.at.push(p);
                    net.normal.push(self.normal(p));
                }
            }
        }
        for z in 1..nz - 1 {
            for y in 1..ny - 1 {
                for x in 1..nx - 1 {
                    let here = d[key(x, y, z)] < 0.0;
                    let mut quad = |other: bool, cells: [usize; 4]| {
                        if here == other {
                            return;
                        }
                        let Some(q) = cells.iter().map(|k| owner.get(k).copied()).collect::<Option<Vec<_>>>() else { return };
                        let q = if here { [q[0], q[1], q[2], q[3]] } else { [q[3], q[2], q[1], q[0]] };
                        // The shorter diagonal keeps the net even.
                        let gap = |a: u32, b: u32| net.at[a as usize].distance_squared(net.at[b as usize]);
                        if gap(q[0], q[2]) < gap(q[1], q[3]) {
                            net.tris.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                        } else {
                            net.tris.extend([[q[1], q[2], q[3]], [q[1], q[3], q[0]]]);
                        }
                    };
                    quad(d[key(x + 1, y, z)] < 0.0, [key(x, y - 1, z - 1), key(x, y, z - 1), key(x, y, z), key(x, y - 1, z)]);
                    quad(d[key(x, y + 1, z)] < 0.0, [key(x - 1, y, z - 1), key(x - 1, y, z), key(x, y, z), key(x, y, z - 1)]);
                    quad(d[key(x, y, z + 1)] < 0.0, [key(x - 1, y - 1, z), key(x, y - 1, z), key(x, y, z), key(x - 1, y, z)]);
                }
            }
        }
        net
    }
}

#[derive(Clone, Debug, Default)]
pub struct Net {
    pub at: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
}

/// A body under construction: geometry for several materials.
#[derive(Clone, Debug, Default)]
pub struct Statue {
    verts: Vec<Vertex>,
    layers: Vec<(MatId, Vec<u32>)>,
}

fn rgb8(c: Vec3) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [q(c.x), q(c.y), q(c.z), 0]
}
/// Axis that a place looks along, for textures without a layout of their own.
fn face_of(n: Vec3) -> u8 {
    let a = n.abs();
    if a.y > a.x && a.y > a.z { 0 } else if a.x > a.z { 1 } else { 2 }
}
fn wrap(p: Vec3, face: u8) -> Vec2 {
    match face {
        0 => vec2(p.x, p.z),
        1 => vec2(p.z, p.y),
        _ => vec2(p.x, p.y),
    }
}

impl Statue {
    fn layer(&mut self, mat: MatId) -> &mut Vec<u32> {
        if let Some(k) = self.layers.iter().position(|(m, _)| *m == mat) {
            return &mut self.layers[k].1;
        }
        self.layers.push((mat, vec![]));
        &mut self.layers.last_mut().expect("just added").1
    }
    fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2, color: Vec3) -> u32 {
        self.verts.push(Vertex { pos: p.into(), normal: n.into(), uv: uv.into(), color: rgb8(color) });
        self.verts.len() as u32 - 1
    }
    /// What a `Forge` made.
    pub fn add(&mut self, m: &MeshData) {
        let base = self.verts.len() as u32;
        self.verts.extend_from_slice(&m.verts);
        for p in &m.parts {
            self.layer(p.mat).extend(m.indices[p.start as usize..][..p.count as usize].iter().map(|i| i + base));
        }
    }
    pub fn is_empty(&self) -> bool {
        self.verts.is_empty()
    }
    pub fn scaled(mut self, k: f32) -> Self {
        self.verts.iter_mut().for_each(|v| v.pos = v.pos.map(|x| x * k));
        self
    }
    pub fn build(&self) -> MeshData {
        let mut m = MeshData { verts: self.verts.clone(), ..Default::default() };
        for (mat, idx) in self.layers.iter().filter(|(_, idx)| !idx.is_empty()) {
            m.parts.push(Part { start: m.indices.len() as u32, count: idx.len() as u32, mat: *mat });
            m.indices.extend_from_slice(idx);
        }
        m
    }

    /// Moves what wears one of these materials into the first of them, for settings where every draw counts.
    pub fn thrifty(mut self, alike: &[MatId]) -> Self {
        let Some(first) = alike.first() else { return self };
        let (some, mut rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.layers).into_iter().partition(|(m, _)| alike.contains(m));
        rest.push((*first, some.into_iter().flat_map(|(_, idx)| idx).collect()));
        self.layers = rest;
        self
    }

    /// Covers the clay. `paint` gives material and colour of a place from its position and normal; `weave` is the size of the textures.
    pub fn skin(&mut self, clay: &Clay, cell: f32, weave: f32, paint: impl Fn(Vec3, Vec3) -> (MatId, Vec3)) {
        let net = clay.net(cell);
        let mut made: HashMap<(u32, u32, u8), u32> = HashMap::new();
        for t in &net.tris {
            let mid = t.iter().map(|i| net.at[*i as usize]).sum::<Vec3>() / 3.0;
            let n = t.iter().map(|i| net.normal[*i as usize]).sum::<Vec3>().normalize_or(Vec3::Y);
            let (mat, _) = paint(mid, n);
            let face = face_of(n);
            let corner = t.map(|i| {
                *made.entry((i, mat.0, face)).or_insert_with(|| {
                    let (p, n) = (net.at[i as usize], net.normal[i as usize]);
                    self.verts.push(Vertex { pos: p.into(), normal: n.into(), uv: (wrap(p, face) / weave).into(), color: rgb8(paint(p, n).1) });
                    self.verts.len() as u32 - 1
                })
            });
            self.layer(mat).extend(corner);
        }
    }

    /// A domed stone set into the clay at the place closest to `at`. `outline` is its shape around that place, `up` the direction of its Y.
    pub fn stud(&mut self, clay: &Clay, at: Vec3, up: Vec3, outline: &[Vec2], lift: f32, mat: MatId, color: Vec3) {
        let c = clay.land(at);
        let n = clay.normal(c);
        let y = (up - n * up.dot(n)).normalize_or(n.any_orthonormal_vector());
        let x = y.cross(n);
        let spot = |v: Vec2| {
            let p = clay.land(c + x * v.x + y * v.y);
            (p, clay.normal(p))
        };
        let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        // Counterclockwise, whichever way it was drawn.
        let area: f32 = (0..outline.len()).map(|k| (outline[k] - middle).perp_dot(outline[(k + 1) % outline.len()] - middle)).sum();
        let outline: Vec<Vec2> = if area < 0.0 { outline.iter().rev().copied().collect() } else { outline.to_vec() };
        let (p, m) = spot(middle);
        let top = self.vertex(p + m * lift, m, Vec2::ZERO, color);
        let mut before: Vec<u32> = vec![];
        // Share of the way out, height, lean of the normal, brightness.
        for (ring, (out, high, lean, tone)) in [(0.62, 0.90, 0.28, 1.0), (0.90, 0.55, 0.9, 1.06), (1.0, -0.35, 1.9, 0.82)].into_iter().enumerate() {
            let now: Vec<u32> = outline.iter().map(|v| {
                let to = *v - middle;
                let (p, m) = spot(middle + to * out);
                let side = (x * to.x + y * to.y).normalize_or_zero();
                self.vertex(p + m * lift * high, (m + side * lean).normalize(), Vec2::splat(out), color * tone)
            }).collect();
            let count = now.len();
            let layer = self.layer(mat);
            for k in 0..count {
                let j = (k + 1) % count;
                if ring == 0 {
                    layer.extend([top, now[k], now[j]]);
                } else {
                    layer.extend([before[k], now[k], now[j], before[k], now[j], before[j]]);
                }
            }
            before = now;
        }
    }

    /// A round bead along a path over the clay.
    pub fn ridge(&mut self, clay: &Clay, path: &[Vec3], width: f32, lift: f32, closed: bool, mat: MatId, color: Vec3) {
        let count = path.len();
        if count < 2 {
            return;
        }
        // Profile: across, height.
        const PROFILE: [(f32, f32); 6] = [(-1.0, -0.4), (-0.86, 0.45), (-0.42, 0.93), (0.42, 0.93), (0.86, 0.45), (1.0, -0.4)];
        let rows: Vec<Vec<u32>> = (0..count).map(|k| {
            let (a, b) = if closed { (path[(k + count - 1) % count], path[(k + 1) % count]) } else { (path[k.saturating_sub(1)], path[(k + 1).min(count - 1)]) };
            let p = clay.land(path[k]);
            let n = clay.normal(p);
            let along = (b - a).normalize_or(Vec3::Z);
            let side = along.cross(n).normalize_or(n.any_orthonormal_vector());
            // Open ends run out.
            let thin = if closed { 1.0 } else { (k.min(count - 1 - k) as f32 / 2.0 + 0.25).min(1.0) };
            PROFILE.iter().map(|(across, high)| {
                let q = clay.land(p + side * across * width * 0.5 * thin);
                let m = clay.normal(q);
                let lean = (m * (0.25 + high.max(0.0)) + side * *across).normalize();
                self.vertex(q + m * lift * high, lean, vec2(k as f32, *across), color * (0.84 + 0.2 * high.max(0.0)))
            }).collect()
        }).collect();
        let layer = self.layer(mat);
        for k in 0..if closed { count } else { count - 1 } {
            let (a, b) = (&rows[k], &rows[(k + 1) % count]);
            for i in 0..PROFILE.len() - 1 {
                layer.extend([a[i], a[i + 1], b[i + 1], a[i], b[i + 1], b[i]]);
            }
        }
    }

    /// A ring around a limb or a trunk, in the plane through `c` across `axis`.
    pub fn girdle(&mut self, clay: &Clay, c: Vec3, axis: Vec3, steps: usize, width: f32, lift: f32, mat: MatId, color: Vec3) {
        let x = axis.normalize_or(Vec3::Y).any_orthonormal_vector();
        let y = axis.normalize_or(Vec3::Y).cross(x);
        let path: Vec<Vec3> = (0..steps).map(|k| {
            let a = k as f32 / steps as f32 * TAU;
            clay.cast(c, x * a.cos() + y * a.sin())
        }).collect();
        self.ridge(clay, &path, width, lift, true, mat, color);
    }

    /// A tube through the air: roots, stems, whiskers. Each point with its radius.
    pub fn tube(&mut self, path: &[(Vec3, f32)], sides: usize, mat: MatId, paint: impl Fn(f32, f32) -> Vec3) {
        let count = path.len();
        let mut frame = Vec3::Y;
        let rows: Vec<Vec<u32>> = (0..count).map(|k| {
            let along = (path[(k + 1).min(count - 1)].0 - path[k.saturating_sub(1)].0).normalize_or(Vec3::Y);
            let x = (frame - along * frame.dot(along)).normalize_or(along.any_orthonormal_vector());
            frame = x;
            let y = along.cross(x);
            (0..=sides).map(|i| {
                let a = i as f32 / sides as f32 * TAU;
                let out = x * a.cos() + y * a.sin();
                let (p, r) = path[k];
                self.vertex(p + out * r, out, vec2(i as f32 / sides as f32, k as f32 * 0.3), paint(k as f32 / (count - 1).max(1) as f32, out.y))
            }).collect()
        }).collect();
        let layer = self.layer(mat);
        for k in 0..count.saturating_sub(1) {
            for i in 0..sides {
                let (a, b) = (&rows[k], &rows[k + 1]);
                layer.extend([a[i], a[i + 1], b[i + 1], a[i], b[i + 1], b[i]]);
            }
        }
    }

    /// A petal or a leaf: a curved sheet with two sides. Starts at the joint, runs along its Z and bends by `curl` towards its Y.
    pub fn petal(&mut self, at: Joint, long: f32, wide: f32, curl: f32, cup: f32, mat: MatId, paint: impl Fn(f32, f32) -> Vec3) {
        const LONG: usize = 5;
        const ACROSS: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let point = |u: f32, v: f32| {
            let bend = curl * u;
            let breadth = wide * (u.powf(0.7) * (1.0 - u.powi(4)) * 1.35).max(0.02);
            vec3(v * breadth, long * u * bend.sin() + cup * wide * v * v * (u * 2.5).min(1.0), long * u * bend.cos())
        };
        for face in [1.0f32, -1.0] {
            let base = self.verts.len() as u32;
            for k in 0..=LONG {
                for v in ACROSS {
                    let u = k as f32 / LONG as f32;
                    let p = point(u, v);
                    let n = (point((u + 0.05).min(1.05), v) - point(u - 0.05, v)).cross(point(u, v + 0.1) - point(u, v - 0.1)).normalize_or(Vec3::Y) * face;
                    self.vertex(at.point(p + n * 0.0015), at.rot * n, vec2(u, v), paint(u, v));
                }
            }
            let w = ACROSS.len() as u32;
            let layer = self.layer(mat);
            for k in 0..LONG as u32 {
                for i in 0..w - 1 {
                    let q = [k * w + i, (k + 1) * w + i, (k + 1) * w + i + 1, k * w + i + 1].map(|n| n + base);
                    let q = if face > 0.0 { q } else { [q[3], q[2], q[1], q[0]] };
                    layer.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
        }
    }
}

/// Soft oval, or a bean with `bite` > 0.
pub fn oval(rx: f32, ry: f32, sides: usize, bite: f32, seed: u32) -> Vec<Vec2> {
    (0..sides).map(|k| {
        let a = k as f32 / sides as f32 * TAU;
        let wobble = 1.0 + 0.07 * (hash(seed.wrapping_mul(31).wrapping_add(k as u32)) - 0.5);
        let x = a.sin() * rx * wobble;
        // Drop the middle of the inner side.
        vec2(x, a.cos() * ry * wobble - bite * ry * (1.0 - (x / rx).powi(2)))
    }).collect()
}

/// Smooth curve through the points, `steps` pieces between each two.
pub fn curve(points: &[Vec3], steps: usize, closed: bool) -> Vec<Vec3> {
    let n = points.len() as i32;
    let get = |k: i32| points[if closed { k.rem_euclid(n) } else { k.clamp(0, n - 1) } as usize];
    let mut out = vec![];
    for k in 0..if closed { n } else { n - 1 } {
        let [a, b, c, d] = [get(k - 1), get(k), get(k + 1), get(k + 2)];
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            out.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t));
        }
    }
    if !closed {
        out.push(get(n - 1));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lump() -> Clay {
        let mut c = Clay::default();
        c.melt(0.2).ball(Vec3::ZERO, vec3(0.5, 0.4, 0.7)).bone(vec3(0.0, 0.2, 0.5), vec3(0.0, 0.6, 1.1), 0.25, 0.15);
        c.melt(0.05).dig(vec3(0.0, -0.1, 0.8), Quat::IDENTITY, vec3(0.2, 0.2, 0.2));
        c
    }

    #[test]
    fn a_net_is_closed_faces_outwards_and_lies_on_the_clay() {
        let clay = lump();
        let net = clay.net(0.05);
        assert!(net.tris.len() > 1000);
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        for t in &net.tris {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
        }
        assert!(edges.values().all(|n| *n == 0), "holes");
        let volume: f32 = net.tris.iter().map(|t| {
            let [a, b, c] = t.map(|i| net.at[i as usize]);
            a.dot(b.cross(c)) / 6.0
        }).sum();
        assert!(volume > 0.4, "inside out: {volume}");
        assert!(net.at.iter().all(|p| clay.distance(*p).abs() < 0.01), "off the clay");
    }

    #[test]
    fn ornaments_hug_the_surface_and_face_outwards() {
        let clay = lump();
        let mut s = Statue::default();
        s.stud(&clay, vec3(0.6, 0.1, 0.0), Vec3::Y, &oval(0.1, 0.07, 10, 0.3, 1), 0.02, MatId(0), Vec3::ONE);
        s.girdle(&clay, vec3(0.0, 0.0, -0.2), Vec3::Z, 24, 0.06, 0.02, MatId(1), Vec3::ONE);
        let m = s.build();
        assert_eq!(m.parts.len(), 2);
        for t in m.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.verts[i as usize].pos));
            assert!(clay.distance(a).abs() < 0.03);
            let n = Vec3::from(m.verts[t[0] as usize].normal);
            let face = (b - a).cross(c - a);
            assert!(face.length() < 1e-9 || face.normalize().dot(n) > -0.35, "{face} {n}");
        }
    }
}
