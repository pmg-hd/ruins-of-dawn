//! Boulders: the big facets stay, their edges are worn and their faces are no longer flat.
use super::*;
use crate::world::terrain::noise;

/// What `terrain::boulder` is made of: triangles that share no corners, and the places where they meet.
pub(super) const TRIANGLES: usize = 90;
const PLACES: usize = 47;
/// Share of `OUT` that goes into the round shape; the rest is for bumps.
const SWELL: f32 = 0.66;

impl Work<'_> {
    pub(super) fn stone(&mut self, t: usize) -> Option<usize> {
        if self.mat != Mat::Rock {
            return None;
        }
        let first = self.tri(t)?[0];
        let loose = (0..TRIANGLES).all(|k| self.tri(t + k).is_some_and(|f| f == [0, 1, 2].map(|c| first + (k * 3 + c) as u32)));
        if !loose {
            return None;
        }
        let corners: Vec<Point> = (0..TRIANGLES * 3).map(|k| self.point(first + k as u32)).collect();
        let (mut pos, mut normal, mut id) = (Vec::<Vec3>::with_capacity(PLACES), vec![Vec3::ZERO; PLACES], vec![]);
        for p in &corners {
            // The corners around a pole lie a hair apart.
            let i = pos.iter().position(|q| same(*q, p.pos)).unwrap_or(pos.len());
            if i == PLACES {
                return None;
            }
            if i == pos.len() {
                pos.push(p.pos);
            }
            normal[i] += p.normal;
            id.push(i);
        }
        if pos.len() != PLACES {
            return None;
        }
        normal.iter_mut().for_each(|n| *n = n.normalize_or(Vec3::Y));
        // Curved by its normals ("PN triangle").
        let side = |a: usize, b: usize| (pos[a] * 2.0 + pos[b] - normal[a] * (pos[b] - pos[a]).dot(normal[a])) / 3.0;
        let swell = |f: [usize; 3], w: Vec3| {
            let [a, b, c] = f;
            let edges = [side(a, b), side(b, a), side(b, c), side(c, b), side(c, a), side(a, c)];
            let corner = (pos[a] + pos[b] + pos[c]) / 3.0;
            let e = edges.iter().sum::<Vec3>() / 6.0;
            let heart = e + (e - corner) * 0.5;
            let Vec3 { x: u, y: v, z: w } = w;
            let p = pos[a] * u * u * u + pos[b] * v * v * v + pos[c] * w * w * w + heart * 6.0 * u * v * w
                + (edges[0] * u * u * v + edges[1] * u * v * v + edges[2] * v * v * w + edges[3] * v * w * w + edges[4] * w * w * u + edges[5] * w * u * u) * 3.0;
            p - (pos[a] * u + pos[b] * v + pos[c] * w)
        };
        let thirds = Vec3::splat(1.0 / 3.0);
        let faces: Vec<[usize; 3]> = id.chunks(3).map(|f| [f[0], f[1], f[2]]).collect();
        let most = faces.iter().map(|f| swell(*f, thirds).length().max(swell(*f, vec3(0.5, 0.5, 0.0)).length())).fold(1e-4, f32::max);
        let scale = (OUT * SWELL / most).min(1.0);
        let reach = pos.iter().map(|p| p.distance(pos[0])).fold(0.0, f32::max);
        // A stone to trip over needs fewer faces than one to climb.
        let k = if reach < 1.6 { (self.detail.rock - 1).max(2) } else { self.detail.rock };
        // Bumps as large as the new faces can show, and smaller on small stones.
        let wave = (reach * 0.16).clamp(0.12, 0.9);
        let bump = (OUT * (1.0 - SWELL)).min(reach * 0.006);
        let rough = |p: Vec3| noise(p / wave) * 0.7 + noise(p / wave * 2.3 + Vec3::splat(5.1)) * 0.3;
        // Edges are worked out once, or light would fall through between two faces.
        let mut seams: HashMap<[u32; 3], (Vec3, Vec3)> = HashMap::new();
        for (f, own) in faces.iter().zip(corners.chunks(3)) {
            let base = self.out.verts.len() as u32;
            for i in 0..=k {
                for j in 0..=k - i {
                    let w = vec3((k - i - j) as f32, i as f32, j as f32) / k as f32;
                    let flat = |v: [Vec3; 3]| v[0] * w.x + v[1] * w.y + v[2] * w.z;
                    let middle = flat(f.map(|c| pos[c]));
                    let fresh = || {
                        let n = flat(f.map(|c| normal[c])).normalize_or(Vec3::Y);
                        let p = middle + swell(*f, w) * scale;
                        let e = wave * 0.12;
                        let here = rough(middle);
                        let slope = vec3(rough(middle + Vec3::X * e), rough(middle + Vec3::Y * e), rough(middle + Vec3::Z * e)) - Vec3::splat(here);
                        let slope = slope / e * wave * 0.34;
                        // The corners stay where they are: other things may rest on them.
                        let bump = if i == k || j == k || i + j == 0 { 0.0 } else { bump };
                        (p + n * here.clamp(-1.0, 1.0) * bump, (n - (slope - n * slope.dot(n))).normalize_or(n))
                    };
                    // Two faces compute the same place in another order.
                    let spot = (middle * 2048.0).round().as_ivec3().to_array().map(|v| v as u32);
                    let (p, n) = if i * j * (k - i - j) == 0 { *seams.entry(spot).or_insert_with(fresh) } else { fresh() };
                    let mix = |v: [Vec4; 3]| v[0] * w.x + v[1] * w.y + v[2] * w.z;
                    let uv = mix([0, 1, 2].map(|c| own[c].uv.extend(0.0).extend(0.0)));
                    self.out.verts.push(Point { pos: p, normal: n, uv: vec2(uv.x, uv.y), color: mix([0, 1, 2].map(|c| own[c].color)) }.vertex());
                }
            }
            let row = |i: usize| (0..i).map(|r| k + 1 - r).sum::<usize>() as u32;
            for i in 0..k {
                for j in 0..k - i {
                    let (a, b) = (base + row(i) + j as u32, base + row(i + 1) + j as u32);
                    self.out.idx.extend([a, b, a + 1]);
                    if j + 1 < k - i {
                        self.out.idx.extend([b, b + 1, a + 1]);
                    }
                }
            }
        }
        Some(TRIANGLES)
    }
}
