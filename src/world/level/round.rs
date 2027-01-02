//! Rounder versions of whatever is meant to be round, for the eye only.
//!
//! The areas build columns, pots, ropes and arches with few sides, and the colliders are made of exactly those corners: replays and the
//! reach tests depend on every bit of them. So the triangles of a `Buf` stay the truth, and the renderer asks here for a finer copy when it
//! makes its meshes. Nobody has to declare anything. Rings, strips and voussoirs are recognised in the finished triangles and sampled
//! again on the curve through their corners, which keeps whatever a caller did to them after they were made: bends, tints, textures.
//!
//! What stays as it is: lathes with up to six sides (crystals, finials, bolts), squared rods, teeth of gears, walls and floors, and
//! everything so large and coarse that a round version would leave its collider, see `OUT` and `RIM`. What has no collider, like a
//! tower on the horizon or a cypress, may go further: `FREE`.
use super::{build::Mat, shapes::Buf};
use crate::{render::Quality, types::*};
use std::{borrow::Cow, collections::HashMap, f32::consts::{PI, TAU}};

mod rings;
mod rocks;
mod solids;
mod strips;
#[cfg(test)]
mod tests;

pub use solids::Solids;

/// How far the picture may stand out from the collider, in metres. Where nobody stands a bend and a ring may add up to twice as much.
pub const OUT: f32 = 0.03;
/// How far it may fall back behind the corners of the collider: where she can stand on top, and elsewhere.
pub const RIM: f32 = 0.022;
pub const BACK: f32 = 0.12;
/// How far the corners of something without a collider may fall back. More would leave what hangs on them in the air.
const FREE: f32 = 0.45;
/// And how far its sides may stand out.
const BULGE: f32 = 0.2;
/// How far the stones of an arch may bulge. Nobody stands on them, and the colliders of arches are boxes of their own.
const ARCH: f32 = 0.06;

/// How round is round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    /// Distance between a side and the true curve: metres, and share of the radius.
    off: f32,
    share: f32,
    /// Fewest sides of something as thick as an arm, and most sides of anything.
    sides: (usize, usize),
    /// Widest angle between two pieces of a bend.
    turn: f32,
    /// Pieces of one flute of a column.
    flute: usize,
    /// Pieces along the edge of a facet of a rock.
    rock: usize,
}

impl Detail {
    /// `None` draws the meshes as they were built.
    pub fn of(q: Quality) -> Option<Self> {
        match q {
            Quality::Lowest | Quality::Low => None,
            Quality::Medium => Some(Self { off: 0.006, share: 0.004, sides: (10, 48), turn: 0.5, flute: 4, rock: 2 }),
            Quality::High => Some(Self { off: 0.003, share: 0.0015, sides: (12, 96), turn: 0.35, flute: 6, rock: 3 }),
            Quality::Ultra => Some(Self { off: 0.0015, share: 0.0006, sides: (16, 96), turn: 0.22, flute: 8, rock: 4 }),
        }
    }
    fn tolerance(&self, r: f32) -> f32 {
        self.off + self.share * r
    }
    /// Sides of a whole circle.
    fn around(&self, r: f32) -> usize {
        let n = (PI / (1.0 - self.tolerance(r) / r.max(1e-4)).clamp(0.0, 1.0).acos()).ceil() as usize;
        // There are thousands of wires and ropes, and their edges are lost in the outline.
        match r {
            r if r < 0.03 => self.sides.0 / 2,
            r if r < 0.07 => self.sides.0 * 2 / 3,
            r if r < 0.15 => n.min(self.sides.0 * 5 / 6).max(self.sides.0 * 2 / 3),
            _ => n.clamp(self.sides.0, self.sides.1),
        }
    }
    /// Pieces of a bend that leaves its chord by `sag` and turns by `turn`.
    fn along(&self, sag: f32, turn: f32, r: f32) -> usize {
        let much = sag / (self.off * 2.0 + self.share * r);
        // The bends of a moulding are too small to count their angles.
        let n = much.sqrt().max(if much > 0.5 { turn / self.turn } else { 0.0 });
        (n.ceil() as usize).clamp(1, 12)
    }
}

/// Surfaces that are leaves, water or light have no sides to round off.
fn solid(mat: Mat) -> bool {
    !matches!(mat, Mat::Leaf | Mat::Vine | Mat::Grass | Mat::Banner | Mat::Sail | Mat::Fall | Mat::Streak | Mat::Shaft | Mat::Mist | Mat::Water)
}

/// The mesh to draw for `b`. Without `solids` everything counts as if it had a collider.
pub fn refine<'a>(mat: Mat, b: &'a Buf, detail: Option<&Detail>, solids: Option<&Solids>) -> Cow<'a, Buf> {
    match detail.filter(|_| solid(mat)) {
        Some(d) => Cow::Owned(Work::new(mat, b, d, solids).run()),
        None => Cow::Borrowed(b),
    }
}

fn at(v: &Vertex) -> Vec3 {
    v.pos.into()
}
fn same(a: Vec3, b: Vec3) -> bool {
    a.distance_squared(b) < 1e-8 * (1.0 + a.length_squared() * 1e-4)
}
fn key(p: Vec3) -> [u32; 3] {
    p.to_array().map(f32::to_bits)
}

/// Vertex with room for arithmetic.
#[derive(Clone, Copy, Debug)]
struct Point {
    pos: Vec3,
    normal: Vec3,
    uv: Vec2,
    color: Vec4,
}
impl Point {
    fn of(v: &Vertex) -> Self {
        Self { pos: v.pos.into(), normal: v.normal.into(), uv: v.uv.into(), color: Vec4::from(v.color.map(|c| c as f32)) }
    }
    fn mix(self, o: Self, t: f32) -> Self {
        Self { pos: self.pos.lerp(o.pos, t), normal: self.normal.lerp(o.normal, t), uv: self.uv.lerp(o.uv, t), color: self.color.lerp(o.color, t) }
    }
    fn vertex(self) -> Vertex {
        Vertex {
            pos: self.pos.to_array(),
            normal: self.normal.normalize_or(Vec3::Y).to_array(),
            uv: self.uv.to_array(),
            color: self.color.to_array().map(|c| (c + 0.5).clamp(0.0, 255.0) as u8),
        }
    }
}

/// The circle (or ellipse) through three corners that follow each other at an angle of `h`, `t` past the middle one. Exact for both, and for
/// whatever goes linearly with them.
fn arc<T>(before: T, here: T, after: T, h: f32, t: f32) -> T
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>,
{
    let b = (here * 2.0 - before - after) * (0.5 / (1.0 - h.cos()));
    here + b * (t.cos() - 1.0) + (after - before) * (t.sin() * 0.5 / h.sin())
}

struct Work<'a> {
    mat: Mat,
    src: &'a Buf,
    detail: &'a Detail,
    solids: Option<&'a Solids>,
    out: Buf,
    /// New place of every old vertex that is still in use.
    moved: Vec<u32>,
    /// What became of every piece: old triangles, new ones.
    #[cfg(test)]
    log: Vec<[usize; 4]>,
    /// Whether the last of them was a tube that had to be unwrung, which its collider is not.
    #[cfg(test)]
    wrung: Vec<usize>,
    #[cfg(test)]
    free: Vec<usize>,
    /// The new corners of the rings at the ends of what was rounded, for the lids on them.
    rims: HashMap<[u32; 3], Vec<Vec3>>,
}

impl<'a> Work<'a> {
    fn new(mat: Mat, src: &'a Buf, detail: &'a Detail, solids: Option<&'a Solids>) -> Self {
        let out = Buf { verts: Vec::with_capacity(src.verts.len() * 2), idx: Vec::with_capacity(src.idx.len() * 2), ..Default::default() };
        Self {
            mat,
            src,
            detail,
            solids,
            out,
            moved: vec![u32::MAX; src.verts.len()],
            rims: HashMap::new(),
            #[cfg(test)]
            log: vec![],
            #[cfg(test)]
            wrung: vec![],
            #[cfg(test)]
            free: vec![],
        }
    }

    fn run(mut self) -> Buf {
        self.work();
        self.out
    }
    fn work(&mut self) {
        let end = self.src.idx.len() / 3;
        let mut t = 0;
        while t < end {
            let n = self.grid(t).or_else(|| self.lid(t)).or_else(|| self.voussoir(t)).or_else(|| self.facets(t)).or_else(|| self.stone(t));
            let n = n.unwrap_or_else(|| {
                self.keep(t, 1);
                1
            });
            #[cfg(test)]
            self.watch(t, n);
            t += n;
        }
    }

    #[cfg(test)]
    fn watch(&mut self, t: usize, n: usize) {
        let from = self.log.last().map_or(0, |l| l[2] + l[3]);
        self.log.push([t, n, from, self.out.idx.len() / 3 - from]);
    }

    fn tri(&self, t: usize) -> Option<[u32; 3]> {
        let t = self.src.idx.get(t * 3..t * 3 + 3)?;
        Some([t[0], t[1], t[2]])
    }
    fn pos(&self, i: u32) -> Vec3 {
        at(&self.src.verts[i as usize])
    }
    fn point(&self, i: u32) -> Point {
        Point::of(&self.src.verts[i as usize])
    }

    /// Copies `n` triangles as they are.
    fn keep(&mut self, t: usize, n: usize) {
        for &i in &self.src.idx[t * 3..(t + n) * 3] {
            let slot = &mut self.moved[i as usize];
            if *slot == u32::MAX {
                *slot = self.out.verts.len() as u32;
                self.out.verts.push(self.src.verts[i as usize]);
            }
            self.out.idx.push(*slot);
        }
    }

    /// Adds rows of equal length as one smooth sheet. `flip` turns its front to the other side.
    fn sheet(&mut self, rows: &[Vec<Point>], flip: bool) {
        let base = self.out.verts.len() as u32;
        let w = rows[0].len() as u32;
        self.out.verts.extend(rows.iter().flatten().map(|p| p.vertex()));
        for r in 0..rows.len() as u32 - 1 {
            for c in 0..w - 1 {
                let i = base + r * w + c;
                // Nothing of a pole or a closed end.
                let [a, b, c, d] = [i, i + 1, i + w, i + w + 1];
                let p = [a, b, c, d].map(|k| self.out.verts[k as usize].pos);
                for (t, thin) in [([a, b, c], p[0] == p[1] || p[0] == p[2] || p[1] == p[2]), ([b, d, c], p[1] == p[3] || p[3] == p[2] || p[1] == p[2])] {
                    if !thin {
                        self.out.idx.extend(if flip { [t[0], t[2], t[1]] } else { t });
                    }
                }
            }
        }
    }
}
