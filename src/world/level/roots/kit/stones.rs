//! Laying stones. Walls, floors and steps of the lost city are made of single stones with a tone, a bevel and a joint of their own,
//! on a dark bed. What she touches is a smooth surface at the height of their faces.
use super::*;

/// From a place on a face, along it and up it in metres, and the distance out of it, to the world.
pub(super) type Map<'a> = &'a dyn Fn(f32, f32, f32) -> Vec3;
pub(super) type Paint<'a> = &'a dyn Fn(Vec3) -> Vec3;

/// How one stone is cut. `lift` is the height of its face over the surface, `sink` how deep its bevel goes below it.
#[derive(Clone, Copy)]
pub(super) struct Cut {
    pub joint: f32,
    pub bevel: f32,
    pub lift: f32,
    pub sink: f32,
    /// Slope of the face, and how the light takes it.
    pub tilt: Vec2,
}
impl Cut {
    pub(super) const WALL: Self = Self { joint: 0.022, bevel: 0.024, lift: 0.0, sink: 0.03, tilt: Vec2::ZERO };
    pub(super) const FLOOR: Self = Self { joint: 0.034, bevel: 0.026, lift: 0.0, sink: 0.036, tilt: Vec2::ZERO };
}

pub(super) fn h(a: i32, b: i32, c: i32) -> f32 {
    terrain::hash(a, b, c)
}
/// Chance that belongs to a place in the world.
pub(super) fn chance(p: Vec3, salt: i32) -> f32 {
    let q = (p * 16.0).round().as_ivec3();
    terrain::hash(q.x + salt * 131, q.y - salt * 17, q.z + salt * 53)
}
pub(super) fn mix(list: &[Vec3], t: f32) -> Vec3 {
    let x = t.clamp(0.0, 0.9999) * (list.len() - 1) as f32;
    list[x as usize].lerp(list[x as usize + 1], x.fract())
}

/// Age of a face: damp and moss towards the soil at `soil`, dark runs below its ledges, paler and warmer patches.
#[derive(Clone, Copy)]
pub(super) struct Age {
    pub soil: f32,
    pub moss: f32,
}
impl Age {
    pub(super) fn on(&self, p: Vec3, c: Vec3) -> Vec3 {
        let big = terrain::noise(p * 0.21 + Vec3::splat(3.7));
        let mut c = c * vec3(0.95, 0.94, 0.915).lerp(vec3(1.03, 1.0, 0.95), big * 0.5 + 0.5);
        let run = terrain::smooth(0.16, 0.72, terrain::noise(vec3(p.x * 1.5, p.y * 0.19, p.z * 1.5)));
        c *= Vec3::ONE.lerp(vec3(0.74, 0.77, 0.74), run * 0.75);
        let wander = terrain::noise(p * vec3(0.8, 0.5, 0.8)) * 0.62 + terrain::noise(p * 2.3) * 0.2;
        let damp = terrain::smooth(1.5, -0.1, p.y - self.soil + wander) * self.moss;
        let moss = vec3(0.47, 0.59, 0.29).lerp(vec3(0.36, 0.47, 0.35), terrain::noise(p * 1.7) * 0.5 + 0.5);
        c = c.lerp(moss * (0.55 + 0.55 * c.y), damp * 0.72);
        c
    }
}

/// What is being built: its parts by material, and what she can touch of it.
#[derive(Default)]
pub(super) struct Work {
    pub show: Model,
    pub hull: Buf,
    pub timber: Buf,
}
impl Work {
    pub(super) fn buf(&mut self, mat: Mat) -> &mut Buf {
        buf(&mut self.show, mat)
    }
    pub(super) fn tinted(&mut self, mat: Mat, tint: Vec3) -> &mut Buf {
        let g = self.buf(mat);
        g.tint = tint;
        g
    }
    /// Puts it into the level, cut up where it is larger than a chunk.
    pub(super) fn done(mut self, b: &mut Builder) {
        self.show.values_mut().chain([&mut self.hull, &mut self.timber]).for_each(whole);
        for (mat, g) in self.show.into_iter().filter(|(_, g)| !g.is_empty()) {
            let (lo, hi) = bounds(&g);
            if (hi - lo).with_y(0.0).max_element() > 26.0 {
                terrain::split_into_cells(b, mat, &g);
            } else {
                b.buf(mat, (lo + hi) * 0.5).append(&g, Mat4::IDENTITY);
            }
        }
        for (g, surface) in [(self.hull, Surface::Stone), (self.timber, Surface::Wood)] {
            if !g.is_empty() {
                b.mesh_hull(&g, surface);
            }
        }
    }
}
/// Drops triangles without an area: the poles of turned pieces, and corners where stones meet in a point. Where stones reach into the
/// sharp side of a corner, what is folded over goes as well.
fn whole(g: &mut Buf) {
    let p = |i: u32| Vec3::from(g.verts[i as usize].pos);
    let n = |i: u32| Vec3::from(g.verts[i as usize].normal);
    let idx: Vec<u32> = g
        .idx
        .chunks_exact(3)
        .filter(|t| {
            let face = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
            face.length() > 1e-6 && t.iter().any(|i| n(*i).dot(face) > -0.3 * face.length())
        })
        .flatten()
        .copied()
        .collect();
    g.idx = idx;
}
pub(super) fn bounds(g: &Buf) -> (Vec3, Vec3) {
    g.verts.iter().map(|v| Vec3::from(v.pos)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

/// Quad facing `n`, without a care for the order of its corners around it.
pub(super) fn quad(g: &mut Buf, p: [Vec3; 4], n: Vec3) {
    let s = g.uv_scale;
    g.quad(p, n, p.map(|p| box_uv(p, n, s)), [1.0; 4]);
}
fn basis(at: Map, u: f32, v: f32) -> (Vec3, Vec3, Vec3) {
    const E: f32 = 0.02;
    let o = at(u, v, 0.0);
    let n = (at(u, v, 0.5) - o).normalize_or(Vec3::Y);
    let x = (at(u + E, v, 0.0) - at(u - E, v, 0.0)).normalize_or(Vec3::X);
    let y = (at(u, v + E, 0.0) - at(u, v - E, 0.0)).normalize_or(Vec3::Z);
    (x, y, n)
}

/// Plain sheet over part of a face, `lift` out of it.
pub(super) fn sheet(g: &mut Buf, at: Map, [u0, u1, v0, v1]: [f32; 4], [cols, rows]: [usize; 2], lift: f32, paint: Paint) {
    let base = g.verts.len() as u32;
    let scale = g.uv_scale;
    let mut flip = false;
    for r in 0..=rows {
        for c in 0..=cols {
            let (u, v) = (u0 + (u1 - u0) * c as f32 / cols as f32, v0 + (v1 - v0) * r as f32 / rows as f32);
            let (x, y, n) = basis(at, u, v);
            flip = x.cross(y).dot(n) < 0.0;
            let p = at(u, v, lift);
            g.vert(p, n, box_uv(p, n, scale), paint(p), 0.0);
        }
    }
    let w = cols as u32 + 1;
    for (r, c) in (0..rows as u32).flat_map(|r| (0..cols as u32).map(move |c| (r, c))) {
        let i = base + r * w + c;
        if flip {
            g.idx.extend([i, i + w + 1, i + 1, i, i + w, i + w + 1]);
        } else {
            g.idx.extend([i, i + 1, i + w + 1, i, i + w + 1, i + w]);
        }
    }
}

/// Square stone over part of a face: 10 triangles, and 6 more for each further column along a bend.
pub(super) fn cushion(g: &mut Buf, at: Map, [u0, u1, v0, v1]: [f32; 4], cols: usize, cut: Cut, paint: Paint) {
    let j = cut.joint * 0.5;
    let (a, c, d, e) = (u0 + j, u1 - j, v0 + j, v1 - j);
    if c - a < 0.035 || e - d < 0.035 {
        return;
    }
    let bv = cut.bevel.min((c - a).min(e - d) * 0.3);
    let (um, vm) = ((a + c) * 0.5, (d + e) * 0.5);
    let rise = |u: f32, v: f32| cut.lift + cut.tilt.x * (u - um) + cut.tilt.y * (v - vm);
    let (_, y, n) = basis(at, um, vm);
    // Along its whole length: it may reach into the sharp side of a corner.
    let x = at(c, vm, 0.0) - at(a, vm, 0.0);
    if x.length() < 0.03 {
        return;
    }
    let x = x.normalize();
    let flip = x.cross(y).dot(n) < 0.0;
    let base = g.verts.len() as u32;
    let scale = g.uv_scale;
    for k in 0..=cols {
        let t = k as f32 / cols as f32;
        let (uf, ut) = (a + (c - a) * t, a + bv + (c - a - 2.0 * bv) * t);
        let (x, y, n) = if cols > 1 { basis(at, ut, vm) } else { (x, y, n) };
        let end = if k == 0 { -1.0 } else if k == cols { 1.0 } else { 0.0 };
        let face = (n + (x * cut.tilt.x + y * cut.tilt.y) * -2.0).normalize();
        for (u, v, up) in [(uf, d, -1.0), (ut, d + bv, 0.0), (ut, e - bv, 0.0), (uf, e, 1.0f32)] {
            if up == 0.0 {
                let p = at(u, v, rise(u, v));
                g.vert(p, face, box_uv(p, n, scale), paint(p), 0.0);
            } else {
                let p = at(u, v, -cut.sink);
                let m = (n * 0.55 + y * up * 0.8 + x * end * 0.8).normalize();
                g.vert(p, m, box_uv(p, n, scale), paint(p) * JOINT, 0.0);
            }
        }
    }
    let mut four = |i: [u32; 4]| {
        if flip {
            g.idx.extend([i[0], i[2], i[1], i[0], i[3], i[2]]);
        } else {
            g.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
        }
    };
    for k in 0..cols as u32 {
        let (l, r) = (base + k * 4, base + k * 4 + 4);
        for s in 0..3 {
            four([l + s, r + s, r + s + 1, l + s + 1]);
        }
    }
    let r = base + cols as u32 * 4;
    four([base + 3, base, base + 1, base + 2]);
    four([r, r + 3, r + 2, r + 1]);
}
/// Shade of the foot of a stone. In the coarser versions of a mesh the stone shrinks to a plain sheet between the corners of its foot: they
/// have to be nearly as light as its face, and to lie over the bed. Otherwise a wall turns black where she sees it from afar.
const JOINT: Vec3 = vec3(0.86, 0.83, 0.78);
/// The bed below the stones, which shows in the joints.
pub(super) const BED: Vec3 = vec3(0.47, 0.41, 0.32);
/// How deep it lies.
pub(super) const UNDER: f32 = 0.034;

// ---------- Polygons ----------
pub(super) fn area(p: &[Vec2]) -> f32 {
    (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>() * 0.5
}
pub(super) fn middle(p: &[Vec2]) -> Vec2 {
    p.iter().sum::<Vec2>() / p.len().max(1) as f32
}
/// The part of a convex polygon where `depth` is positive.
pub(super) fn clip(p: &[Vec2], depth: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
    let d: Vec<f32> = p.iter().map(|p| depth(*p)).collect();
    if d.iter().all(|d| *d >= 0.0) {
        return p.to_vec();
    }
    let mut out = vec![];
    for i in 0..p.len() {
        let k = (i + 1) % p.len();
        if d[i] >= 0.0 {
            out.push(p[i]);
        }
        if (d[i] >= 0.0) != (d[k] >= 0.0) {
            out.push(p[i].lerp(p[k], d[i] / (d[i] - d[k])));
        }
    }
    out
}
/// Joins corners that lie closer together than `least`.
fn simple(p: &[Vec2], least: f32) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = vec![];
    for q in p {
        if out.last().is_none_or(|l| l.distance(*q) > least) {
            out.push(*q);
        }
    }
    while out.len() > 1 && out[0].distance(*out.last().unwrap()) <= least {
        out.pop();
    }
    out
}
/// Moves every side inwards by `d`. Corners stay where they are in the list.
pub(super) fn inset(p: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, c) = ((p[i] - p[(i + n - 1) % n]).normalize_or(Vec2::X).perp(), (p[(i + 1) % n] - p[i]).normalize_or(Vec2::X).perp());
            p[i] + (a + c) / (1.0 + a.dot(c)).max(0.3) * d
        })
        .collect()
}

/// Stone with any convex outline, counter-clockwise: n - 2 + 2 n triangles.
pub(super) fn slab(g: &mut Buf, at: Map, poly: &[Vec2], cut: Cut, paint: Paint) {
    let poly = simple(poly, 0.07);
    if poly.len() < 3 || area(&poly) < 0.012 {
        return;
    }
    let foot = inset(&poly, cut.joint * 0.5);
    let size = area(&foot);
    if size < 0.006 {
        return;
    }
    let bevel = cut.bevel.min(size.sqrt() * 0.16);
    let top = inset(&foot, bevel);
    if area(&top) < size * 0.2 {
        return;
    }
    let c = middle(&foot);
    let (x, y, n) = basis(at, c.x, c.y);
    let flip = x.cross(y).dot(n) < 0.0;
    let face = (n - (x * cut.tilt.x + y * cut.tilt.y) * 2.0).normalize();
    let base = g.verts.len() as u32;
    let scale = g.uv_scale;
    let k = poly.len() as u32;
    for q in &top {
        let p = at(q.x, q.y, cut.lift + cut.tilt.dot(*q - c));
        g.vert(p, face, box_uv(p, n, scale), paint(p), 0.0);
    }
    for (f, t) in foot.iter().zip(&top) {
        let p = at(f.x, f.y, -cut.sink);
        let o = (*f - *t).normalize_or_zero();
        g.vert(p, (n * 0.55 + (x * o.x + y * o.y) * 0.83).normalize(), box_uv(p, n, scale), paint(p) * JOINT, 0.0);
    }
    let mut tri = |a: u32, b: u32, c: u32| g.idx.extend(if flip { [a, c, b] } else { [a, b, c] }.map(|i| i + base));
    for i in 1..k - 1 {
        tri(0, i, i + 1);
    }
    for i in 0..k {
        let j = (i + 1) % k;
        tri(k + i, k + j, j);
        tri(k + i, j, i);
    }
}

/// Triangles that fill any simple outline, counter-clockwise.
pub(super) fn ears(p: &[Vec2]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = vec![];
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (p[left[(i + n - 1) % n]], p[left[i]], p[left[(i + 1) % n]]);
            (b - a).perp_dot(c - b) > 1e-7
                && left.iter().all(|&k| {
                    let q = p[k];
                    q == a || q == b || q == c || (b - a).perp_dot(q - a) < 0.0 || (c - b).perp_dot(q - b) < 0.0 || (a - c).perp_dot(q - c) < 0.0
                })
        });
        let i = ear.unwrap_or(0);
        out.push([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    if left.len() == 3 {
        out.push([left[0], left[1], left[2]]);
    }
    out
}

/// Cells around scattered points, about `size` across: crazy paving.
pub(super) fn cells(lo: Vec2, hi: Vec2, size: f32, loose: f32, seed: i32) -> Vec<Vec<Vec2>> {
    let (nx, ny) = (((hi.x - lo.x) / size).ceil() as i32 + 1, ((hi.y - lo.y) / (size * 0.88)).ceil() as i32 + 1);
    let site = |i: i32, j: i32| {
        let odd = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
        let (a, b) = (h(i, j, seed * 7 + 1) - 0.5, h(i, j, seed * 7 + 2) - 0.5);
        lo + vec2(i as f32 + odd + a * loose, (j as f32 + b * loose) * 0.88) * size
    };
    let mut out = vec![];
    for (j, i) in (-1..=ny).flat_map(|j| (-1..=nx).map(move |i| (j, i))) {
        let c = site(i, j);
        let w = size * 1.5;
        let mut p = vec![c + vec2(-w, -w), c + vec2(w, -w), c + vec2(w, w), c + vec2(-w, w)];
        for (dj, di) in (-2..=2).flat_map(|j| (-2..=2).map(move |i| (j, i))).filter(|k| *k != (0, 0)) {
            let o = site(i + di, j + dj);
            let (m, d) = ((c + o) * 0.5, (c - o).normalize_or(Vec2::X));
            p = clip(&p, |q| (q - m).dot(d));
        }
        if p.len() >= 3 {
            out.push(p);
        }
    }
    out
}

// ---------- Blocks ----------
/// Cut stone with a convex outline in the XY plane of `f`, counter-clockwise, from `z0` to `z1`; its front and back are bevelled.
pub(super) fn block(w: &mut Work, mat: Mat, f: Frame3, poly: &[Vec2], [z0, z1]: [f32; 2], bevel: f32, paint: Paint) {
    let g = w.buf(mat);
    prism(g, f, poly, [z0, z1], bevel, paint);
    prism(&mut w.hull, f, poly, [z0, z1], 0.0, &|_| Vec3::ONE);
}
pub(super) fn prism(g: &mut Buf, f: Frame3, poly: &[Vec2], [z0, z1]: [f32; 2], bevel: f32, paint: Paint) {
    let n = poly.len();
    let scale = g.uv_scale;
    let bv = bevel.min((z1 - z0) * 0.3);
    let inner = if bv > 0.0 { inset(poly, bv) } else { poly.to_vec() };
    let local = f.rot.inverse() * f.at;
    for (side, z, rim) in [(1.0, z1, z1 - bv), (-1.0, z0, z0 + bv)] {
        let base = g.verts.len() as u32;
        let nor = f.rot * Vec3::Z * side;
        for q in &inner {
            let p = f.p(q.extend(z));
            g.vert(p, nor, box_uv(q.extend(z) + local, Vec3::Z, scale), paint(p), 0.0);
        }
        for i in 1..n as u32 - 1 {
            g.idx.extend(if side > 0.0 { [base, base + i, base + i + 1] } else { [base, base + i + 1, base + i] });
        }
        if bv <= 0.0 {
            continue;
        }
        for i in 0..n {
            let k = (i + 1) % n;
            let out = f.rot * -(poly[k] - poly[i]).normalize_or(Vec2::X).perp().extend(0.0);
            let p = [inner[i].extend(z), inner[k].extend(z), poly[k].extend(rim), poly[i].extend(rim)];
            let m = (out + nor * 0.7).normalize();
            let i = [0, 1, 2, 3].map(|k| {
                let q = f.p(p[k]);
                g.vert(q, [nor, nor, m, m][k], box_uv(p[k] + local, Vec3::Z, scale), paint(q), 0.0)
            });
            g.idx.extend(if side < 0.0 { [i[0], i[1], i[2], i[0], i[2], i[3]] } else { [i[0], i[2], i[1], i[0], i[3], i[2]] });
        }
    }
    for i in 0..n {
        let k = (i + 1) % n;
        let out = -(poly[k] - poly[i]).normalize_or(Vec2::X).perp();
        if poly[k].distance(poly[i]) < 1e-3 {
            continue;
        }
        let q = [poly[i].extend(z0 + bv), poly[k].extend(z0 + bv), poly[k].extend(z1 - bv), poly[i].extend(z1 - bv)];
        let nor = f.rot * out.extend(0.0);
        let base = g.verts.len() as u32;
        for q in q {
            let p = f.p(q);
            g.vert(p, nor, box_uv(q + local, out.extend(0.0), scale), paint(p), 0.0);
        }
        g.idx.extend([0, 1, 2, 0, 2, 3].map(|k| k + base));
    }
}
/// Square block with bevelled edges that she can touch.
pub(super) fn cube(w: &mut Work, mat: Mat, f: Frame3, half: Vec3, bevel: f32, tint: Vec3) {
    let g = w.tinted(mat, tint);
    g.bevel_box(f, half, bevel);
    g.tint = Vec3::ONE;
    let hull = if mat == Mat::Wood { &mut w.timber } else { &mut w.hull };
    let c = |x: f32, y: f32| vec2(x * half.x, y * half.y);
    prism(hull, f, &[c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)], [-half.z, half.z], 0.0, &|_| Vec3::ONE);
}
/// Turned stone or metal that she can touch.
pub(super) fn turned(w: &mut Work, mat: Mat, f: Frame3, profile: &[(f32, f32)], segs: usize, smooth: bool, tint: Vec3) {
    let g = w.tinted(mat, tint);
    g.lathe(f, profile, segs, smooth);
    g.tint = Vec3::ONE;
    w.hull.lathe(f, profile, segs.min(24), false);
}
/// Round limb through points with a radius each, without twists.
pub(super) fn limb(g: &mut Buf, pts: &[(Vec3, f32)], sides: usize, furrow: f32, paint: Paint) {
    let (base, w, last) = (g.verts.len() as u32, sides as u32 + 1, pts.len() - 1);
    let mut x = Vec3::X;
    let mut along = 0.0;
    for (k, (p, r)) in pts.iter().enumerate() {
        let ((p0, r0), (p1, r1)) = (pts[k.saturating_sub(1)], pts[(k + 1).min(last)]);
        let t = (p1 - p0).normalize_or(Vec3::Y);
        x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector());
        let y = t.cross(x);
        let slope = ((r1 - r0) / (p1 - p0).length().max(1e-3)).clamp(-1.0, 1.0);
        along += (*p - pts[k.saturating_sub(1)].0).length() * 0.5;
        for s in 0..=sides {
            let a = (s % sides) as f32 / sides as f32 * TAU;
            let cut = (a * 5.0 + along * 0.9).cos() * 0.6 + (a * 3.0 - along * 1.7).cos() * 0.4;
            let d = x * a.cos() + y * a.sin();
            let q = *p + d * *r * (1.0 + furrow * cut);
            g.vert(q, (d - t * slope).normalize(), [s as f32 / sides as f32, along], paint(q) * (1.0 + 1.6 * furrow * cut), 0.0);
        }
    }
    for i in (0..last as u32).flat_map(|k| (0..w - 1).map(move |s| base + k * w + s)) {
        g.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
    }
}
