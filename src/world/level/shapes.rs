//! Geometry primitives. Everything writes into a `Buf`, in the space of the caller.
use crate::types::*;
use std::f32::consts::{PI, TAU};

/// Vertices and indices sharing one material, plus the "brush" used by the next shapes.
#[derive(Clone, Debug)]
pub struct Buf {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
    /// Multiplies the colour of everything drawn from now on.
    pub tint: Vec3,
    /// Extra darkening at the bottom of each solid, a cheap ambient occlusion.
    pub ground_shade: f32,
    /// Metres covered by one repeat of the texture.
    pub uv_scale: f32,
}

impl Default for Buf {
    fn default() -> Self {
        Self { verts: vec![], idx: vec![], tint: Vec3::ONE, ground_shade: 0.0, uv_scale: 4.0 }
    }
}

pub fn rgba(c: Vec3, wind: f32) -> [u8; 4] {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [q(c.x), q(c.y), q(c.z), q(wind)]
}

/// Texture coordinates projected along the dominant axis of `n`.
pub fn box_uv(p: Vec3, n: Vec3, scale: f32) -> [f32; 2] {
    let a = n.abs();
    let q = if a.y >= a.x && a.y >= a.z {
        vec2(p.x, p.z)
    } else if a.x >= a.z {
        vec2(p.z, -p.y)
    } else {
        vec2(p.x, -p.y)
    };
    (q / scale).to_array()
}

/// Local frame for shapes that are not axis aligned.
#[derive(Clone, Copy, Debug)]
pub struct Frame3 {
    pub at: Vec3,
    pub rot: Quat,
}
impl Frame3 {
    pub fn at(at: Vec3) -> Self {
        Self { at, rot: Quat::IDENTITY }
    }
    pub fn yaw(at: Vec3, yaw: f32) -> Self {
        Self { at, rot: Quat::from_rotation_y(yaw) }
    }
    pub fn p(&self, v: Vec3) -> Vec3 {
        self.at + self.rot * v
    }
}

impl Buf {
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    pub fn vert(&mut self, pos: Vec3, normal: Vec3, uv: [f32; 2], color: Vec3, wind: f32) -> u32 {
        self.verts.push(Vertex { pos: pos.to_array(), normal: normal.to_array(), uv, color: rgba(color * self.tint, wind) });
        self.verts.len() as u32 - 1
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend([a, b, c]);
    }

    /// Flat quad, counter-clockwise when seen from the side `n` points to.
    pub fn quad(&mut self, p: [Vec3; 4], n: Vec3, uv: [[f32; 2]; 4], shade: [f32; 4]) {
        let i = std::array::from_fn::<u32, 4, _>(|k| self.vert(p[k], n, uv[k], Vec3::splat(shade[k]), 0.0));
        let flip = (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0.0;
        if flip {
            self.idx.extend([i[0], i[2], i[1], i[0], i[3], i[2]]);
        } else {
            self.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
        }
    }

    /// Smooth parametric surface over u, v in 0..1. Its front is the side where u runs right and v runs up.
    pub fn surface(&mut self, cols: usize, rows: usize, p: impl Fn(f32, f32) -> Vec3) {
        const E: f32 = 2e-3;
        let base = self.verts.len() as u32;
        for r in 0..=rows {
            for c in 0..=cols {
                let (u, v) = (c as f32 / cols as f32, r as f32 / rows as f32);
                let (du, dv) = (p(u + E, v) - p(u - E, v), p(u, (v + E).min(1.0)) - p(u, (v - E).max(0.0)));
                let n = du.cross(dv).normalize_or(Vec3::Y);
                let at = p(u, v);
                self.vert(at, n, box_uv(at, n, self.uv_scale), Vec3::ONE, 0.0);
            }
        }
        let w = cols as u32 + 1;
        for r in 0..rows as u32 {
            for c in 0..cols as u32 {
                let i = base + r * w + c;
                self.idx.extend([i, i + 1, i + w + 1, i, i + w + 1, i + w]);
            }
        }
    }

    /// Copies `other` transformed by `xf`.
    pub fn append(&mut self, other: &Buf, xf: Mat4) {
        let base = self.verts.len() as u32;
        let nm = glam::Mat3::from_mat4(xf).inverse().transpose();
        let tint = self.tint;
        self.verts.extend(other.verts.iter().map(|v| {
            let c = vec3(v.color[0] as f32, v.color[1] as f32, v.color[2] as f32) / 255.0 * tint;
            let mut color = rgba(c, 0.0);
            color[3] = v.color[3];
            Vertex { pos: xf.transform_point3(v.pos.into()).to_array(), normal: (nm * Vec3::from(v.normal)).normalize_or(Vec3::Y).to_array(), uv: v.uv, color }
        }));
        self.idx.extend(other.idx.iter().map(|i| i + base));
    }

    /// Box with chamfered edges; the chamfer interpolates normals, which reads as a painted edge highlight.
    pub fn bevel_box(&mut self, f: Frame3, half: Vec3, bevel: f32) {
        let b = bevel.min(half.min_element() * 0.6);
        let sign = |i: usize| vec3(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 });
        // One vertex per corner and axis: the faces keep exact normals.
        let mut id = [[0u32; 3]; 8];
        for (i, row) in id.iter_mut().enumerate() {
            let s = sign(i);
            let low = if s.y < 0.0 { 1.0 - self.ground_shade } else { 1.0 };
            for (axis, slot) in row.iter_mut().enumerate() {
                let mut local = s * (half - Vec3::splat(b));
                let mut n = Vec3::ZERO;
                local[axis] = s[axis] * half[axis];
                n[axis] = s[axis];
                let wn = f.rot * n;
                let uv = box_uv(local + f.rot.inverse() * f.at, n, self.uv_scale);
                *slot = self.vert(f.p(local), wn, uv, Vec3::splat(low), 0.0);
            }
        }
        let center = f.at;
        let face = |s: &mut Self, q: &[u32]| {
            let p = |i: u32| Vec3::from(s.verts[i as usize].pos);
            let mid = q.iter().map(|i| p(*i)).sum::<Vec3>() / q.len() as f32;
            let out = (p(q[1]) - p(q[0])).cross(p(q[2]) - p(q[0])).dot(mid - center) > 0.0;
            for k in 1..q.len() - 1 {
                if out {
                    s.idx.extend([q[0], q[k], q[k + 1]]);
                } else {
                    s.idx.extend([q[0], q[k + 1], q[k]]);
                }
            }
        };
        for axis in 0..3 {
            let (u, v) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
            for side in 0..2usize {
                let o = side << axis;
                face(self, &[id[o][axis], id[o | u][axis], id[o | u | v][axis], id[o | v][axis]]);
            }
            // Edges parallel to `axis`, between the faces of the other two axes.
            let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
            for k in 0..4usize {
                let o = (k & 1) * u + (k >> 1) * v;
                let e = o | (1 << axis);
                face(self, &[id[o][ua], id[e][ua], id[e][va], id[o][va]]);
            }
        }
        for c in id {
            face(self, &c);
        }
    }

    /// Revolves a profile of (radius, height) pairs. `smooth` shares normals along the profile.
    pub fn lathe(&mut self, f: Frame3, profile: &[(f32, f32)], segs: usize, smooth: bool) {
        self.lathe_arc(f, profile, segs, smooth, 0.0, TAU);
    }

    pub fn lathe_arc(&mut self, f: Frame3, profile: &[(f32, f32)], segs: usize, smooth: bool, from: f32, to: f32) {
        let slope = |a: (f32, f32), b: (f32, f32)| vec2(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::Y);
        let n = profile.len();
        let y_range = profile.iter().fold((f32::MAX, f32::MIN), |r, p| (r.0.min(p.1), r.1.max(p.1)));
        let rmax = profile.iter().fold(0.1f32, |r, p| r.max(p.0));
        let turns = ((rmax * (to - from)) / self.uv_scale).round().max(1.0);
        let mut arc = 0.0;
        for k in 0..n - 1 {
            let (a, b) = (profile[k], profile[k + 1]);
            let len = vec2(b.0 - a.0, b.1 - a.1).length();
            if len < 1e-4 {
                continue;
            }
            let own = slope(a, b);
            let (mut na, mut nb) = (own, own);
            if smooth {
                if k > 0 {
                    na = (own + slope(profile[k - 1], a)).normalize_or(own);
                }
                if k + 2 < n {
                    nb = (own + slope(b, profile[k + 2])).normalize_or(own);
                }
            }
            let base = self.verts.len() as u32;
            for s in 0..=segs {
                let t = s as f32 / segs as f32;
                let (sn, cs) = (from + (to - from) * t).sin_cos();
                for (q, nn, v) in [(a, na, arc), (b, nb, arc + len)] {
                    let pos = f.p(vec3(sn * q.0, q.1, cs * q.0));
                    let nor = f.rot * vec3(sn * nn.x, nn.y, cs * nn.x);
                    let h = (q.1 - y_range.0) / (y_range.1 - y_range.0).max(1e-3);
                    let shade = 1.0 - self.ground_shade * (1.0 - h) * (1.0 - h);
                    self.vert(pos, nor, [t * turns, -v / self.uv_scale], Vec3::splat(shade), 0.0);
                }
            }
            for s in 0..segs as u32 {
                let i = base + s * 2;
                self.idx.extend([i, i + 2, i + 1, i + 2, i + 3, i + 1]);
            }
            arc += len;
        }
    }

    pub fn cylinder(&mut self, f: Frame3, r0: f32, r1: f32, h: f32, segs: usize) {
        self.lathe(f, &[(0.0, 0.0), (r0, 0.0), (r1, h), (0.0, h)], segs, false);
    }

    /// Fluted column with plinth and capital; `h` is the total height.
    pub fn column(&mut self, base: Vec3, h: f32, r: f32) {
        let f = Frame3::at(base);
        let (foot, cap) = (r * 0.9, r * 1.1);
        self.bevel_box(Frame3::at(base + Vec3::Y * foot * 0.25), vec3(r * 1.45, foot * 0.25, r * 1.45), 0.05);
        self.lathe(f, &[(r * 1.35, foot * 0.5), (r * 1.38, foot * 0.75), (r * 1.12, foot)], 18, true);
        self.flutes(f, r, foot, h - cap);
        let y = h - cap;
        self.lathe(f, &[(r * 0.9, y), (r * 1.08, y + cap * 0.12), (r * 0.95, y + cap * 0.24)], 18, true);
        self.lathe(f, &[(r * 0.92, y + cap * 0.24), (r * 1.1, y + cap * 0.5), (r * 1.5, y + cap * 0.72)], 18, true);
        self.bevel_box(Frame3::at(base + Vec3::Y * (h - cap * 0.14)), vec3(r * 1.6, cap * 0.14, r * 1.6), 0.04);
    }

    fn flutes(&mut self, f: Frame3, r: f32, y0: f32, y1: f32) {
        const N: usize = 14;
        let rings = [(y0, 1.0), (y0 + (y1 - y0) * 0.45, 0.98), (y1, 0.86)];
        let base = self.verts.len() as u32;
        for (y, k) in rings {
            let shade = 1.0 - self.ground_shade * (1.0 - (y - y0) / (y1 - y0).max(0.1));
            for s in 0..=N * 2 {
                let a = s as f32 / (N * 2) as f32 * TAU;
                let rr = r * k * if s % 2 == 0 { 1.0 } else { 0.9 };
                let (sn, cs) = a.sin_cos();
                let dark = if s % 2 == 0 { 1.0 } else { 0.86 };
                let uv = [s as f32 / (N * 2) as f32 * 2.0, -y / self.uv_scale];
                self.vert(f.p(vec3(sn * rr, y, cs * rr)), f.rot * vec3(sn, 0.0, cs), uv, Vec3::splat(shade * dark), 0.0);
            }
        }
        let w = (N * 2 + 1) as u32;
        for ring in 0..rings.len() as u32 - 1 {
            for s in 0..w - 1 {
                let i = base + ring * w + s;
                self.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
            }
        }
    }

    /// Half ring of stones spanning `w` along local X, `thick` tall and `depth` along local Z. The origin is the
    /// centre of the span, at springing height.
    pub fn arch(&mut self, f: Frame3, w: f32, thick: f32, depth: f32, from: f32, to: f32) {
        let (r0, r1, hz) = (w * 0.5, w * 0.5 + thick, depth * 0.5);
        let segs = ((r1 * (to - from) / 0.9).ceil() as usize).max(4);
        let dir = |a: f32| vec3(-a.cos(), a.sin(), 0.0);
        for s in 0..segs {
            let gap = 0.012;
            let step = (to - from) / segs as f32;
            let (a, b) = (from + step * (s as f32 + gap), from + step * (s as f32 + 1.0 - gap));
            let grow = if s % 2 == 0 { 0.05 } else { 0.0 };
            let (da, db) = (dir(a), dir(b));
            let z = hz + grow;
            let c = |d: Vec3, r: f32, z: f32| f.p(d * r + Vec3::Z * z);
            let ro = r1 + grow;
            let up = f.rot * ((da + db) * 0.5).normalize();
            let sc = self.uv_scale;
            let uv = |p: Vec3, n: Vec3| box_uv(p, n, sc);
            let q = |s: &mut Self, p: [Vec3; 4], n: Vec3| s.quad(p, n, p.map(|p| uv(p, n)), [1.0, 1.0, 1.0, 1.0]);
            q(self, [c(da, r0, z), c(db, r0, z), c(db, ro, z), c(da, ro, z)], f.rot * Vec3::Z);
            q(self, [c(da, r0, -z), c(db, r0, -z), c(db, ro, -z), c(da, ro, -z)], f.rot * -Vec3::Z);
            q(self, [c(da, ro, z), c(db, ro, z), c(db, ro, -z), c(da, ro, -z)], up);
            q(self, [c(da, r0, z), c(db, r0, z), c(db, r0, -z), c(da, r0, -z)], -up);
            for (d, n) in [(da, -1.0), (db, 1.0)] {
                let t = f.rot * vec3(d.y, -d.x, 0.0) * -n;
                q(self, [c(d, r0, z), c(d, ro, z), c(d, ro, -z), c(d, r0, -z)], -t);
            }
        }
    }

    /// Wall slab with a round-topped opening: spans `w` x `h`, the opening is `ow` wide and springs at `spring`.
    /// Local frame: X along the wall, Y up from the floor, Z through it.
    pub fn arched_wall(&mut self, f: Frame3, w: f32, h: f32, depth: f32, ow: f32, sill: f32, spring: f32) {
        const N: usize = 12;
        let (r, hz) = (ow * 0.5, depth * 0.5);
        let rim: Vec<Vec2> = (0..=N)
            .map(|k| {
                let a = PI * k as f32 / N as f32;
                vec2(-a.cos() * r, spring + a.sin() * r)
            })
            .collect();
        for side in [1.0, -1.0] {
            let n = f.rot * Vec3::Z * side;
            let poly = |s: &mut Self, q: [Vec2; 4]| {
                let shade = q.map(|v| 1.0 - s.ground_shade * (1.0 - v.y / h).clamp(0.0, 1.0));
                let uv = q.map(|v| box_uv(v.extend(0.0) + f.rot.inverse() * f.at, Vec3::Z, s.uv_scale));
                s.quad(q.map(|v| f.p(v.extend(hz * side))), n, uv, shade);
            };
            let x = w * 0.5;
            // Split where the pieces of the middle meet: along edges that do not match, light gets through.
            for (a, b, y) in [(-x, -r, rim[0].y), (r, x, rim[N].y)] {
                for (y0, y1) in [(0.0, sill), (sill, y), (y, h)].into_iter().filter(|(y0, y1)| y1 > y0) {
                    poly(self, [vec2(a, y0), vec2(b, y0), vec2(b, y1), vec2(a, y1)]);
                }
            }
            if sill > 0.0 {
                poly(self, [vec2(-r, 0.0), vec2(r, 0.0), vec2(r, sill), vec2(-r, sill)]);
            }
            for k in 0..N {
                let (a, b) = (rim[k], rim[k + 1]);
                poly(self, [a, b, vec2(b.x, h), vec2(a.x, h)]);
            }
        }
        // Ends and top, for the walls that stand alone.
        let (x, scale) = (w * 0.5, self.uv_scale);
        for (a, b, n) in [(vec2(x, 0.0), vec2(x, h), Vec3::X), (vec2(-x, h), vec2(-x, 0.0), -Vec3::X), (vec2(x, h), vec2(-x, h), Vec3::Y)] {
            let p = [a.extend(-hz), a.extend(hz), b.extend(hz), b.extend(-hz)];
            let shade = p.map(|v| 1.0 - self.ground_shade * (1.0 - v.y / h));
            self.quad(p.map(|v| f.p(v)), f.rot * n, p.map(|v| box_uv(v + f.rot.inverse() * f.at, n, scale)), shade);
        }
        // Reveal: the inner faces of the opening.
        let mut path = vec![vec2(-r, sill)];
        path.extend(&rim);
        path.push(vec2(r, sill));
        if sill > 0.0 {
            path.push(vec2(-r, sill));
        }
        let mid = vec2(0.0, spring);
        for q in path.windows(2) {
            let (a, b) = (q[0], q[1]);
            if (b - a).length() < 1e-3 {
                continue;
            }
            let t = (b - a).normalize();
            let mut n = vec2(t.y, -t.x);
            if n.dot(mid - (a + b) * 0.5) < 0.0 {
                n = -n;
            }
            let p = [a.extend(-hz), b.extend(-hz), b.extend(hz), a.extend(hz)];
            let uv = p.map(|v| [(v.x + v.y) / self.uv_scale, v.z / self.uv_scale]);
            self.quad(p.map(|v| f.p(v)), f.rot * n.extend(0.0), uv, [0.9, 0.9, 1.0, 1.0]);
        }
    }

    /// Tube along a polyline, for vines, ropes and roots.
    pub fn tube(&mut self, pts: &[Vec3], r0: f32, r1: f32, sides: usize) {
        let base = self.verts.len() as u32;
        let n = pts.len();
        // A ring ends as it began, and its sides do not swap over on the way.
        let closed = n > 2 && pts[0].distance(pts[n - 1]) < 1e-3;
        let mut last = Vec3::ZERO;
        for (k, p) in pts.iter().enumerate() {
            let along = if closed && (k == 0 || k == n - 1) { pts[1] - pts[n - 2] } else { pts[(k + 1).min(n - 1)] - pts[k.saturating_sub(1)] };
            let t = along.normalize_or(Vec3::Y);
            let mut x = t.any_orthonormal_vector();
            if x.dot(last) < 0.0 {
                x = -x;
            }
            last = x;
            let y = t.cross(x);
            let r = r0 + (r1 - r0) * k as f32 / (n - 1) as f32;
            for s in 0..=sides {
                let (sn, cs) = (s as f32 / sides as f32 * TAU).sin_cos();
                let d = x * cs + y * sn;
                self.vert(*p + d * r, d, [s as f32 / sides as f32, k as f32 * 0.3], Vec3::ONE, 0.0);
            }
        }
        let w = sides as u32 + 1;
        for k in 0..n as u32 - 1 {
            for s in 0..sides as u32 {
                let i = base + k * w + s;
                self.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Signed volume: positive when every face winds outwards.
    fn volume(b: &Buf) -> f32 {
        let p = |i: u32| Vec3::from(b.verts[i as usize].pos);
        b.idx.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0).sum()
    }

    fn normals_agree(b: &Buf) {
        for t in b.idx.chunks(3) {
            let v = |i: usize| b.verts[t[i] as usize];
            let p = |i: usize| Vec3::from(v(i).pos);
            let g = (p(1) - p(0)).cross(p(2) - p(0));
            let n: Vec3 = (0..3).map(|i| Vec3::from(v(i).normal)).sum();
            assert!(g.length() < 1e-5 || g.normalize().dot(n.normalize_or(g)) > -0.05, "{g} {n}");
        }
    }

    #[test]
    fn shapes_wind_outwards() {
        let mut b = Buf::default();
        b.bevel_box(Frame3::yaw(vec3(3.0, 1.0, -2.0), 0.7), vec3(1.0, 2.0, 0.5), 0.1);
        assert!(volume(&b) > 7.0 && volume(&b) < 8.0, "{}", volume(&b));
        normals_agree(&b);
        let mut b = Buf::default();
        b.cylinder(Frame3::at(Vec3::ZERO), 1.0, 1.0, 2.0, 32);
        assert!((volume(&b) - TAU).abs() < 0.2, "{}", volume(&b));
        normals_agree(&b);
        let mut b = Buf::default();
        b.column(Vec3::ZERO, 5.0, 0.5);
        b.arch(Frame3::at(Vec3::ZERO), 4.0, 0.6, 1.0, 0.0, PI);
        b.tube(&[Vec3::ZERO, Vec3::Y, vec3(0.5, 2.0, 0.0)], 0.1, 0.1, 6);
        b.arched_wall(Frame3::at(Vec3::ZERO), 6.0, 6.0, 1.0, 3.0, 0.5, 2.5);
        normals_agree(&b);
    }
}
