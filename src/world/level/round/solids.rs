//! Where the colliders of a level are. What has none around it may become as round as it likes.
use super::*;
use crate::world::level::build::{Collider, Shape};
use glam::IVec3;

/// Edge of a cell, in metres.
const CELL: f32 = 3.0;
/// Most cells for one of them.
const MOST: f32 = 200.0;
/// A surface this close to a collider belongs to it.
const NEAR: f32 = 0.35;
/// Share of the surface that has to be near one. The foot of everything stands on some ground.
const MUCH: f32 = 0.35;

enum Piece {
    Box(Vec3, Vec3, Quat),
    Face([Vec3; 3]),
}

#[derive(Default)]
pub struct Solids {
    pieces: Vec<Piece>,
    cells: HashMap<IVec3, Vec<u32>>,
    /// Floors and slopes that would fill too many cells, with the box around them.
    large: Vec<(u32, Vec3, Vec3)>,
}

impl Solids {
    pub fn of(colliders: &[Collider]) -> Self {
        let mut out = Self::default();
        for c in colliders {
            match &c.shape {
                Shape::Box { center, half, rot } => {
                    let reach = glam::Mat3::from_quat(*rot).abs() * *half;
                    out.add(Piece::Box(*center, *half, rot.conjugate()), *center - reach, *center + reach);
                }
                Shape::Mesh { verts, idx } => {
                    for t in idx.chunks_exact(3) {
                        let p = [t[0], t[1], t[2]].map(|i| verts[i as usize]);
                        out.add(Piece::Face(p), p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
                    }
                }
            }
        }
        out
    }

    fn add(&mut self, piece: Piece, lo: Vec3, hi: Vec3) {
        let id = self.pieces.len() as u32;
        self.pieces.push(piece);
        if ((hi - lo) / CELL + Vec3::ONE).element_product() > MOST {
            self.large.push((id, lo - NEAR, hi + NEAR));
            return;
        }
        let (lo, hi) = (((lo - NEAR) / CELL).floor().as_ivec3(), ((hi + NEAR) / CELL).floor().as_ivec3());
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    self.cells.entry(IVec3::new(x, y, z)).or_default().push(id);
                }
            }
        }
    }

    fn touches(&self, p: Vec3) -> bool {
        let here = self.cells.get(&(p / CELL).floor().as_ivec3());
        let large = self.large.iter().filter(|(_, lo, hi)| p.cmpge(*lo).all() && p.cmple(*hi).all()).map(|(i, ..)| i);
        here.into_iter().flatten().chain(large).any(|i| match &self.pieces[*i as usize] {
            Piece::Box(center, half, back) => {
                // Inside counts only near the surface.
                let d = (*back * (p - center)).abs() - half;
                d.max(Vec3::ZERO).length() < NEAR && d.max_element() > -NEAR
            }
            Piece::Face(t) => nearest(p, *t).distance(p) < NEAR,
        })
    }

    /// Whether a surface with these places on it has a collider of its own.
    pub(super) fn hold(&self, places: impl Iterator<Item = Vec3>) -> bool {
        let (mut all, mut near) = (0, 0);
        for p in places {
            all += 1;
            near += usize::from(self.touches(p));
        }
        near as f32 > all as f32 * MUCH
    }
}

/// The place on a triangle that is nearest to `p`.
pub(super) fn nearest(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    let (u, v, w) = (b - a, c - a, p - a);
    let n = u.cross(v);
    let size = n.length_squared();
    if size > 1e-12 {
        let (s, t) = (w.cross(v).dot(n) / size, u.cross(w).dot(n) / size);
        if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
            return a + u * s + v * t;
        }
    }
    let edge = |a: Vec3, b: Vec3| a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
    [edge(a, b), edge(b, c), edge(c, a)].into_iter().min_by(|x, y| x.distance_squared(p).total_cmp(&y.distance_squared(p))).unwrap_or(a)
}
