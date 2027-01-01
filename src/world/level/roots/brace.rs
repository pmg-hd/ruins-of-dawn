//! Solid flashings and suspended cables.
//!
//! Every cross section inherits the previous frame. A fresh arbitrary
//! perpendicular at a bend could turn a rib inside out, leaving a ledge
//! on the back of a triangle that disappeared from the camera above.
use super::*;

pub(super) fn course(b: &mut Builder, mat: Mat, p: Vec3, h: Vec3, tone: Vec3) {
    // The two corner cuts combined must fit inside the collision inset.
    painted(b, mat, p, h, tone, 0.041);
    b.hull_at(Frame3::at(p), h - Vec3::splat(0.024), Surface::Stone);
}
impl Buf {
    pub(super) fn strut(&mut self, pts: &[Vec3], r0: f32, r1: f32, sides: usize) {
        let last = pts.len() - 1;
        let mut right = Vec3::ZERO;
        let mut directions = Vec::with_capacity(pts.len());
        for (j, &p) in pts.iter().enumerate() {
            let before = (p - pts[j.saturating_sub(1)]).normalize_or_zero();
            let after = (pts[(j + 1).min(last)] - p).normalize_or_zero();
            let forward = (before + after).normalize_or(before.normalize_or(Y));
            let side = (right - forward * forward.dot(right))
                .normalize_or(forward.any_orthonormal_vector());
            right = side;
            directions.push((side, forward.cross(side), forward));
        }
        let first = self.verts.len() as u32;
        let w = (sides + 1) as u32;
        for (k, &p) in pts.iter().enumerate() {
            let r = r0 + (r1 - r0) * k as f32 / last as f32;
            let (x, y, _) = directions[k];
            for i in 0..=sides {
                let a = i as f32 / sides as f32;
                let (s, c) = (a * TAU).sin_cos();
                let v = x * c + y * s;
                self.vert(p + v * r, v, [a, k as f32 * 0.3], Vec3::ONE, 0.);
            }
            if k > 0 {
                for i in 0..sides as u32 {
                    let a = first + w * (k as u32 - 1) + i;
                    self.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w])
                }
            }
        }
        for (j, s, r) in [(0, -1., r0), (last, 1., r1)] {
            let n = directions[j].2 * s;
            let q = pts[j];
            let centre = self.vert(q + n * r * 0.18, n, [0.5, 0.5], Vec3::ONE, 0.);
            let rim = centre + 1;
            for i in 0..sides {
                let t = self.verts[(first + j as u32 * w + i as u32) as usize].pos;
                let (sn, cs) = (TAU * i as f32 / sides as f32).sin_cos();
                self.vert(
                    Vec3::from(t),
                    n,
                    [0.5 + 0.5 * cs, 0.5 + 0.5 * sn],
                    Vec3::ONE,
                    0.,
                );
            }
            for i in 0..sides as u32 {
                let a = rim + i;
                let c = rim + (i + 1) % sides as u32;
                if j == 0 {
                    self.tri(centre, c, a)
                } else {
                    self.tri(centre, a, c)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_sections_keep_the_same_side_through_the_turn() {
        let mut g = Buf::default();
        g.strut(
            &[
                Vec3::ZERO,
                Y * 3. + X * 0.15,
                Y * 5. - X * 0.11 + Z * 0.07,
                Y * 8. + X * 0.4,
            ],
            0.19,
            0.09,
            9,
        );
        for a in g.idx.chunks_exact(3) {
            let [x, y, z] = [a[0], a[1], a[2]].map(|i| g.verts[i as usize]);
            let p = Vec3::from(x.pos);
            let n = (Vec3::from(y.pos) - p).cross(Vec3::from(z.pos) - p);
            let face = Vec3::from(x.normal) + Vec3::from(y.normal) + Vec3::from(z.normal);
            assert!(n.dot(face) > 0.);
        }
    }
}
