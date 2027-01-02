//! Things that break: pots, crates, baskets, barrels, plants, lanterns. Each is modelled once per variant, whole and in the pieces it
//! falls into; `world::breakables` does the rest. `loose.rs` makes the ones that only move in the same way.
use super::{
    build::{Builder, Mat, Model, buf},
    shapes::{Buf, Frame3},
};
use crate::{
    types::*,
    world::{breakables::Breakable, physics::Surface, terrain::hash},
};
use std::{
    collections::{BTreeMap, HashMap},
    f32::consts::{PI, TAU},
};

/// What it is. The number chooses one of its variants; any number will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ware {
    /// Painted clay jar, up to her knee. Four shapes.
    Jar(u8),
    /// Storage jar for oil or grain, up to her chest: cover that does not last.
    Amphora(u8),
    /// Wooden crate, cover while it holds.
    Crate(u8),
    /// Basket with fruit that rolls away.
    Basket(u8),
    /// Cask with hoops, cover while it holds.
    Barrel(u8),
    /// Pot with a plant.
    Plant(u8),
    /// Small jar for a shelf or a wall. Three shapes.
    Urn(u8),
    /// Roof tiles, piled up.
    Tiles,
    /// For `Builder::hang`: a painted gourd and a paper lantern. They come down when they are hit.
    Gourd,
    Lantern(u8),
    // ---------- Loose things, see `loose.rs`. Jars, urns, baskets, barrels and lanterns can be loose as well. ----------
    /// Pail with a handle, of wood or of bronze.
    Bucket(u8),
    Stool(u8),
    Chair(u8),
    /// Small box that one hand can carry.
    Box(u8),
    /// Painted ball.
    Ball(u8),
    Melon(u8),
    /// The gourd, standing on the floor.
    Calabash,
    /// Two boards and an oar, to lean on a wall.
    Plank(u8),
    Skull,
    Bone,
    Helmet(u8),
    /// Round shield and bronze cog, each on its edge.
    Shield(u8),
    Cog(u8),
    /// Copper pot.
    Pan,
    Sack(u8),
    /// For `Builder::swing`: a small bell, and the board of a shop with a jar, a fish or the sun.
    Bell,
    Sign(u8),
    /// Trunk, head and limbs of `Builder::dummy`.
    Doll(u8),
    /// So many decimetres of chain and of rope.
    Chain(u8),
    Rope(u8),
}

/// What it does when it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Clay,
    Wood,
    Wicker,
    Paper,
    /// Flesh of a fruit.
    Pulp,
}

/// One piece of something broken, around its own centre.
#[derive(Clone, Debug)]
pub struct Piece {
    pub model: usize,
    /// Where it was while the thing was whole.
    pub at: Vec3,
    /// The way it is thinnest, and how far it reaches against it and along it: that is how it lies on the floor.
    pub flat: Vec3,
    pub low: [f32; 2],
    /// Rolls instead of lying flat.
    pub round: bool,
}

/// A variant, ready to be placed. `model` numbers are those of `Level::wares`.
#[derive(Clone, Debug)]
pub struct Make {
    pub stuff: Stuff,
    pub model: usize,
    pub pieces: Vec<Piece>,
    /// Half the size of what collides, which stands on the floor (or hangs from its top).
    pub half: Vec3,
    /// How it moves if it is placed loose.
    pub body: Option<super::loose::Body>,
}

/// Every variant that a level uses.
#[derive(Clone, Debug, Default)]
pub struct Wares {
    pub models: Vec<Model>,
    pub makes: BTreeMap<Ware, Make>,
}

impl Wares {
    pub fn add(&mut self, m: Model) -> usize {
        self.models.push(m);
        self.models.len() - 1
    }
    pub(super) fn make(&mut self, w: Ware) -> Make {
        if let Some(m) = self.makes.get(&w) {
            return m.clone();
        }
        let draft = draft(w);
        let mut whole = draft.core;
        // What its builder painted last must not colour the rest.
        whole.values_mut().for_each(|g| g.tint = Vec3::ONE);
        let mut pieces = vec![];
        for Part { model, round, shown } in draft.pieces {
            if model.values().all(Buf::is_empty) {
                continue;
            }
            if shown {
                for (mat, g) in &model {
                    buf(&mut whole, *mat).append(g, Mat4::IDENTITY);
                }
            }
            let (lo, hi) = bounds(&model);
            let at = (lo + hi) * 0.5;
            let mut own = Model::new();
            for (mat, g) in &model {
                let g2 = buf(&mut own, *mat);
                g2.append(g, Mat4::from_translation(-at));
            }
            join(&mut own);
            let (flat, low) = if round { (Vec3::Y, [(hi - lo).max_element() * 0.5; 2]) } else { thinnest(&own) };
            pieces.push(Piece { model: self.add(own), at, flat, low, round });
        }
        join(&mut whole);
        let make = Make { stuff: draft.stuff, model: self.add(whole), pieces, half: draft.half, body: super::loose::body(w) };
        self.makes.insert(w, make.clone());
        make
    }
}

impl Builder {
    /// Places something that breaks. `pos` is the middle of its foot. Crates, barrels and storage jars are high enough to hide behind.
    pub fn breakable(&mut self, ware: Ware, pos: Vec3, yaw: f32, scale: f32) -> usize {
        let make = self.level.wares.make(ware);
        let half = make.half * scale;
        let rot = Quat::from_rotation_y(yaw);
        let surface = if make.stuff == Stuff::Clay { Surface::Stone } else { Surface::Wood };
        let col = self.hull_at(Frame3 { at: pos + Vec3::Y * half.y, rot }, half, surface);
        if make.stuff != Stuff::Wood {
            self.level.slopes.push(col);
        }
        self.level.breakables.push(Breakable { ware, pos, rot, scale, col, half, drop: 0.0 });
        self.level.breakables.len() - 1
    }

    /// Hangs a gourd or a lantern from `anchor` on `drop` metres of cord. It swings in the wind, and a hit brings it down.
    pub fn hang(&mut self, ware: Ware, anchor: Vec3, drop: f32, scale: f32) -> usize {
        let make = self.level.wares.make(ware);
        let half = make.half * scale;
        let yaw = hash((anchor.x * 7.0) as i32, (anchor.z * 7.0) as i32, 3) * TAU;
        let rot = Quat::from_rotation_y(yaw);
        let col = self.hull_at(Frame3 { at: anchor - Vec3::Y * (drop + half.y), rot }, half, Surface::Wood);
        self.footprints.pop();
        self.level.slopes.push(col);
        self.level.breakables.push(Breakable { ware, pos: anchor, rot, scale, col, half, drop });
        self.bob(anchor, drop + half.y, 0.5, Some(self.level.breakables.len() - 1));
        self.level.breakables.len() - 1
    }

    /// Shelf of `w` metres on a wall with small urns, or roof tiles at one end. `at` is the middle of the board, on the wall.
    pub fn urn_shelf(&mut self, at: Vec3, normal: Vec3, w: f32, seed: i32) {
        const DEEP: f32 = 0.34;
        let side = Vec3::Y.cross(normal);
        let f = Frame3::yaw(at + normal * (DEEP * 0.5), dir_yaw(normal));
        self.show_at(Mat::Wood, f, vec3(w * 0.5, 0.028, DEEP * 0.5), vec3(1.0, 0.84, 0.7));
        self.hull_at(f, vec3(w * 0.5, 0.028, DEEP * 0.5), Surface::Wood);
        self.footprints.pop();
        for s in [-1.0, 1.0] {
            let p = at + side * (s * (w * 0.5 - 0.16));
            self.buf(Mat::Wood, at).tube(&[p - Vec3::Y * 0.3 + normal * 0.03, p + normal * (DEEP - 0.06) - Vec3::Y * 0.02], 0.024, 0.024, 6);
        }
        let n = ((w - 0.1) / 0.32) as i32;
        for k in 0..n {
            let h = |s: i32| hash(seed, k, s);
            let p = at + side * (((k as f32 + 0.5) / n as f32 - 0.5) * (w - 0.1) + (h(1) - 0.5) * 0.05) + normal * DEEP * 0.52 + Vec3::Y * 0.028;
            self.breakable(Ware::Urn((h(2) * 3.0) as u8), p, h(3) * TAU, 0.9 + 0.2 * h(4));
        }
    }
}

// ---------- Models ----------

pub(super) struct Draft {
    pub stuff: Stuff,
    /// Only there while it is whole.
    pub core: Model,
    pub pieces: Vec<Part>,
    pub half: Vec3,
}
pub(super) struct Part {
    pub model: Model,
    pub round: bool,
    /// Belongs to the whole thing as it is. Shards do not: the skin they were broken from is in `core`.
    pub shown: bool,
}
impl From<Model> for Part {
    fn from(model: Model) -> Self {
        Self { model, round: false, shown: true }
    }
}
/// The shards of a skin.
pub(super) fn shards(mat: Mat, g: &Buf, parts: usize, thick: f32, raw: Vec3) -> Vec<Part> {
    fracture(g, parts, thick, raw).into_iter().map(|g| Part { model: one(mat, g), round: false, shown: false }).collect()
}
pub(super) fn rolling(model: Model) -> Part {
    Part { model, round: true, shown: true }
}

pub(super) fn bounds(m: &Model) -> (Vec3, Vec3) {
    m.values().flat_map(|g| &g.verts).map(|v| Vec3::from(v.pos)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

/// Planks go with the clay: one material for the whole thing, whatever wood the level is built of.
fn join(m: &mut Model) {
    for g in m.values_mut() {
        g.verts.iter_mut().filter(|v| v.uv[0] < 6.0).for_each(|v| v.uv = [0.0; 2]);
    }
    if let Some(wood) = m.remove(&Mat::Wood) {
        buf(m, Mat::Ware).append(&wood, Mat4::IDENTITY);
    }
}

/// Direction in which something is thinnest, with its reach against it and along it.
fn thinnest(m: &Model) -> (Vec3, [f32; 2]) {
    const TRIES: usize = 96;
    let reach = |d: Vec3| m.values().flat_map(|g| &g.verts).map(|v| d.dot(v.pos.into())).fold((0.0f32, 0.0f32), |(lo, hi), x| (lo.min(x), hi.max(x)));
    let around = (0..TRIES).map(|k| {
        let y = (k as f32 + 0.5) / TRIES as f32;
        let (sn, cs) = (k as f32 * 2.399_963).sin_cos();
        vec3(sn * (1.0 - y * y).sqrt(), y, cs * (1.0 - y * y).sqrt())
    });
    let wide = |d: &Vec3| { let (lo, hi) = reach(*d); hi - lo };
    let d = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().chain(around).min_by(|a, b| wide(a).total_cmp(&wide(b))).unwrap_or(Vec3::Y);
    let (lo, hi) = reach(d);
    (d, [(-lo).max(0.004), hi.max(0.004)])
}

pub(super) const TERRACOTTA: Vec3 = vec3(0.80, 0.47, 0.32);
pub(super) const UMBER: Vec3 = vec3(0.62, 0.34, 0.24);
pub(super) const CREAM: Vec3 = vec3(0.95, 0.88, 0.74);
pub(super) const INDIGO: Vec3 = vec3(0.19, 0.27, 0.44);
pub(super) const OXBLOOD: Vec3 = vec3(0.56, 0.19, 0.17);
pub(super) const TEAL: Vec3 = vec3(0.20, 0.50, 0.50);
pub(super) const OCHRE: Vec3 = vec3(0.89, 0.64, 0.28);
pub(super) const SOOT: Vec3 = vec3(0.25, 0.19, 0.19);
pub(super) const IRON: Vec3 = vec3(0.31, 0.31, 0.36);
pub(super) const PLANK: Vec3 = vec3(0.80, 0.57, 0.37);
pub(super) const STRAW: Vec3 = vec3(0.86, 0.66, 0.38);

/// How a stretch of a pot is painted.
#[derive(Clone, Copy)]
enum Paint {
    Plain(Vec3),
    /// Teeth of the first colour on the second.
    Teeth(Vec3, Vec3),
    Checks(Vec3, Vec3),
}
use Paint::*;

/// A pot on the wheel: its outline from the foot up, its painted bands, and the lip.
struct Pot {
    /// Radius and height, rising.
    line: &'static [(f32, f32)],
    clay: Vec3,
    /// From, to and paint; the rest stays clay.
    bands: &'static [(f32, f32, Paint)],
    lip: f32,
    segs: usize,
}

impl Pot {
    fn height(&self) -> f32 {
        self.line[self.line.len() - 1].1
    }
    /// Radius at a height: a smooth curve through the points of the outline.
    fn radius(&self, y: f32) -> f32 {
        let l = self.line;
        let k = l.iter().rposition(|p| p.1 <= y).unwrap_or(0).min(l.len() - 2);
        let slope = |i: usize| {
            let (a, b) = (l[i.saturating_sub(1)], l[(i + 1).min(l.len() - 1)]);
            (b.0 - a.0) / (b.1 - a.1)
        };
        let (a, b) = (l[k], l[k + 1]);
        let h = b.1 - a.1;
        let t = ((y - a.1) / h).clamp(0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        a.0 * (2.0 * t3 - 3.0 * t2 + 1.0) + b.0 * (3.0 * t2 - 2.0 * t3) + h * (slope(k) * (t3 - 2.0 * t2 + t) + slope(k + 1) * (t3 - t2))
    }
    /// Place on the outside and its normal. `turn` counts segments.
    fn skin(&self, turn: f32, y: f32) -> (Vec3, Vec3) {
        let a = turn / self.segs as f32 * TAU;
        let (sn, cs) = a.sin_cos();
        let r = self.radius(y);
        let (lo, hi) = ((y - 0.01).max(0.0), (y + 0.01).min(self.height()));
        let lean = (self.radius(hi) - self.radius(lo)) / (hi - lo);
        (vec3(sn * r, y, cs * r), vec3(sn, -lean, cs).normalize())
    }
    fn throw(&self, g: &mut Buf) {
        let h = self.height();
        let paint = |y: f32| self.bands.iter().rev().find(|b| y > b.0 && y < b.1).map_or(Plain(self.clay), |b| b.2);
        // Rows end where the paint changes.
        let mut rows: Vec<f32> = self.bands.iter().flat_map(|b| [b.0, b.1]).chain([0.0, h]).collect();
        rows.sort_by(f32::total_cmp);
        rows.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        let rows: Vec<(f32, f32, Paint)> = rows.windows(2).flat_map(|w| {
            let paint = paint((w[0] + w[1]) * 0.5);
            let n = if matches!(paint, Plain(_)) { ((w[1] - w[0]) / (h * 0.085)).ceil().max(1.0) as usize } else { 1 };
            let step = (w[1] - w[0]) / n as f32;
            (0..n).map(move |k| (w[0] + step * k as f32, w[0] + step * (k + 1) as f32, paint))
        }).collect();
        let corner = |g: &mut Buf, turn: f32, y: f32, c: Vec3| {
            // Between two segments on their chord, so that the rows leave no gaps.
            let (p, n) = if turn.fract() == 0.0 {
                self.skin(turn, y)
            } else {
                let (a, b) = (self.skin(turn.floor(), y), self.skin(turn.ceil(), y));
                ((a.0 + b.0) * 0.5, (a.1 + b.1).normalize())
            };
            // Darker towards the foot, where it stands in its own shade.
            let shade = 0.8 + 0.2 * (y / h * 3.0).min(1.0);
            g.vert(p, n, [0.0; 2], c * shade, 0.0)
        };
        for (lo, hi, paint) in rows {
            match paint {
                Plain(c) => {
                    let row: Vec<[u32; 2]> = (0..=self.segs).map(|s| [lo, hi].map(|y| corner(g, s as f32, y, c))).collect();
                    for w in row.windows(2) {
                        g.tri(w[0][0], w[1][0], w[1][1]);
                        g.tri(w[0][0], w[1][1], w[0][1]);
                    }
                }
                Teeth(a, b) => {
                    for s in 0..self.segs {
                        let s = s as f32;
                        let up = [(s, lo), (s + 1.0, lo), (s + 0.5, hi)].map(|(t, y)| corner(g, t, y, a));
                        g.tri(up[0], up[1], up[2]);
                        // The top corner of a tooth splits the chord above: two halves on each side of it.
                        let left = [(s, lo), (s + 0.5, hi), (s, hi)].map(|(t, y)| corner(g, t, y, b));
                        g.tri(left[0], left[1], left[2]);
                        let right = [(s + 1.0, lo), (s + 1.0, hi), (s + 0.5, hi)].map(|(t, y)| corner(g, t, y, b));
                        g.tri(right[0], right[1], right[2]);
                    }
                }
                Checks(a, b) => {
                    for s in 0..self.segs {
                        let c = if s % 2 == 0 { a } else { b };
                        let s = s as f32;
                        let q = [(s, lo), (s + 1.0, lo), (s + 1.0, hi), (s, hi)].map(|(t, y)| corner(g, t, y, c));
                        g.tri(q[0], q[1], q[2]);
                        g.tri(q[0], q[2], q[3]);
                    }
                }
            }
        }
        // A rolled lip.
        let (r, l) = (self.radius(h), self.lip);
        g.tint = self.clay * 1.06;
        g.lathe(Frame3::at(Vec3::Y * h), &[(r, 0.0), (r + l, l * 0.35), (r + l * 1.1, l * 0.9), (r + l * 0.5, l * 1.35), (r - l * 0.3, l * 1.2), (r - l * 0.55, l * 0.5)], self.segs, true);
        g.tint = Vec3::ONE;
    }
    /// The dark inside, as far down as anybody can look.
    fn hollow(&self, g: &mut Buf) {
        let (h, l) = (self.height(), self.lip);
        let deep = h * 0.4;
        let wall = |d: f32| (self.radius(h - d) * 0.86, -d);
        g.tint = self.clay * 0.42;
        g.lathe(Frame3::at(Vec3::Y * h), &[(self.radius(h) - l * 0.55, l * 0.5), wall(deep * 0.2), wall(deep * 0.45), wall(deep * 0.7), wall(deep)], self.segs / 2, true);
        g.tint = self.clay * 0.2;
        g.lathe(Frame3::at(Vec3::Y * (h - deep)), &[(wall(deep).0, 0.0), (0.0, 0.0)], self.segs / 2, false);
        g.tint = Vec3::ONE;
    }
    /// The sun of the ruins, painted on its belly: a disc and its rays, `r` metres in all.
    fn sun(&self, g: &mut Buf, turn: f32, y: f32, r: f32, c: Vec3) {
        let at = |q: Vec2| {
            let p = y + q.y * r;
            let (p, n) = self.skin(turn + q.x * r / (self.radius(p) * TAU) * self.segs as f32, p);
            (p + n * 0.004, n)
        };
        let mut tri = |q: [Vec2; 3]| {
            let id = q.map(|q| {
                let (p, n) = at(q);
                g.vert(p, n, [0.0; 2], c, 0.0)
            });
            g.tri(id[0], id[1], id[2]);
        };
        const N: usize = 12;
        for k in 0..N {
            let dir = |x: f32| Vec2::from_angle(x / N as f32 * TAU);
            let k = k as f32;
            tri([Vec2::ZERO, dir(k) * 0.52, dir(k + 1.0) * 0.52]);
            tri([dir(k + 0.16) * 0.64, dir(k + 0.84) * 0.64, dir(k + 0.5) * if k as usize % 2 == 0 { 1.0 } else { 0.84 }]);
        }
    }
    /// Loop from the shoulder to the neck.
    fn handle(&self, g: &mut Buf, turn: f32, lo: f32, hi: f32, out: f32, thick: f32, c: Vec3) {
        let ((a, na), (b, nb)) = (self.skin(turn, lo), self.skin(turn, hi));
        let (pa, pb) = (a + na.with_y(0.0).normalize() * out, b + nb.with_y(0.0).normalize() * out + Vec3::Y * out * 0.3);
        let line: Vec<Vec3> = (0..=9).map(|k| {
            let t = k as f32 / 9.0;
            let s = 1.0 - t;
            a * (s * s * s) + pa * (3.0 * s * s * t) + pb * (3.0 * s * t * t) + b * (t * t * t)
        }).collect();
        g.tint = c;
        g.tube(&line, thick, thick * 0.85, 7);
        g.tint = Vec3::ONE;
    }
}

static JARS: [Pot; 4] = [
    // Round belly, short neck: suns.
    Pot {
        line: &[(0.13, 0.0), (0.22, 0.10), (0.275, 0.25), (0.245, 0.40), (0.15, 0.50), (0.125, 0.55), (0.15, 0.60)],
        clay: TERRACOTTA,
        bands: &[(0.035, 0.06, Plain(CREAM)), (0.13, 0.37, Plain(CREAM)), (0.37, 0.385, Plain(OXBLOOD)), (0.115, 0.13, Plain(OXBLOOD)), (0.395, 0.45, Teeth(INDIGO, TERRACOTTA)), (0.535, 0.56, Plain(INDIGO))],
        lip: 0.022,
        segs: 26,
    },
    // Tall and slim: teeth in indigo.
    Pot {
        line: &[(0.11, 0.0), (0.15, 0.12), (0.20, 0.34), (0.205, 0.48), (0.16, 0.62), (0.10, 0.70), (0.095, 0.76), (0.125, 0.82)],
        clay: CREAM,
        bands: &[(0.0, 0.07, Plain(UMBER)), (0.14, 0.16, Plain(INDIGO)), (0.20, 0.29, Teeth(INDIGO, CREAM)), (0.29, 0.31, Plain(INDIGO)), (0.34, 0.45, Plain(TEAL)), (0.48, 0.50, Plain(INDIGO)), (0.50, 0.59, Teeth(CREAM, INDIGO)), (0.72, 0.745, Plain(TEAL))],
        lip: 0.018,
        segs: 24,
    },
    // Wide and low: checks.
    Pot {
        line: &[(0.15, 0.0), (0.25, 0.08), (0.315, 0.20), (0.30, 0.30), (0.215, 0.38), (0.195, 0.415), (0.225, 0.45)],
        clay: UMBER,
        bands: &[(0.10, 0.118, Plain(CREAM)), (0.145, 0.185, Checks(CREAM, SOOT)), (0.185, 0.225, Checks(SOOT, CREAM)), (0.255, 0.273, Plain(CREAM)), (0.285, 0.34, Teeth(OCHRE, UMBER)), (0.395, 0.42, Plain(OCHRE))],
        lip: 0.024,
        segs: 28,
    },
    // Glazed halfway down.
    Pot {
        line: &[(0.12, 0.0), (0.175, 0.07), (0.235, 0.21), (0.245, 0.33), (0.20, 0.45), (0.165, 0.50), (0.185, 0.56)],
        clay: TERRACOTTA,
        bands: &[(0.26, 0.56, Plain(TEAL)), (0.20, 0.26, Teeth(TERRACOTTA, TEAL)), (0.36, 0.374, Plain(CREAM)), (0.39, 0.398, Plain(CREAM)), (0.49, 0.51, Plain(OCHRE)), (0.03, 0.045, Plain(UMBER))],
        lip: 0.022,
        segs: 26,
    },
];

static AMPHORAS: [Pot; 2] = [
    Pot {
        line: &[(0.20, 0.0), (0.27, 0.12), (0.385, 0.42), (0.425, 0.70), (0.36, 0.95), (0.23, 1.10), (0.195, 1.17), (0.23, 1.25)],
        clay: TERRACOTTA,
        bands: &[(0.10, 0.125, Plain(UMBER)), (0.40, 0.43, Plain(CREAM)), (0.445, 0.545, Teeth(CREAM, OXBLOOD)), (0.545, 0.56, Plain(CREAM)), (0.56, 0.84, Plain(OXBLOOD)), (0.84, 0.855, Plain(CREAM)), (0.855, 0.955, Teeth(OXBLOOD, CREAM)), (0.97, 0.995, Plain(CREAM)), (1.15, 1.18, Plain(OXBLOOD))],
        lip: 0.038,
        segs: 32,
    },
    Pot {
        line: &[(0.24, 0.0), (0.32, 0.10), (0.415, 0.34), (0.43, 0.58), (0.37, 0.80), (0.27, 0.93), (0.25, 0.98), (0.29, 1.04)],
        clay: OCHRE,
        bands: &[(0.0, 0.16, Plain(UMBER)), (0.16, 0.26, Teeth(UMBER, OCHRE)), (0.34, 0.365, Plain(INDIGO)), (0.38, 0.45, Checks(INDIGO, CREAM)), (0.45, 0.52, Checks(CREAM, INDIGO)), (0.535, 0.56, Plain(INDIGO)), (0.68, 0.78, Teeth(INDIGO, OCHRE)), (0.78, 0.80, Plain(INDIGO)), (0.95, 0.98, Plain(INDIGO))],
        lip: 0.042,
        segs: 32,
    },
];

static URNS: [Pot; 3] = [
    Pot {
        line: &[(0.055, 0.0), (0.092, 0.05), (0.11, 0.12), (0.085, 0.19), (0.05, 0.225), (0.045, 0.25), (0.065, 0.28)],
        clay: TERRACOTTA,
        bands: &[(0.055, 0.065, Plain(CREAM)), (0.085, 0.14, Teeth(CREAM, INDIGO)), (0.15, 0.16, Plain(CREAM)), (0.24, 0.255, Plain(INDIGO))],
        lip: 0.011,
        segs: 18,
    },
    Pot {
        line: &[(0.07, 0.0), (0.105, 0.04), (0.122, 0.09), (0.10, 0.15), (0.075, 0.175), (0.085, 0.20)],
        clay: CREAM,
        bands: &[(0.0, 0.03, Plain(OXBLOOD)), (0.055, 0.095, Checks(OXBLOOD, CREAM)), (0.12, 0.13, Plain(OXBLOOD)), (0.17, 0.185, Plain(OCHRE))],
        lip: 0.012,
        segs: 18,
    },
    Pot {
        line: &[(0.05, 0.0), (0.065, 0.06), (0.082, 0.15), (0.085, 0.22), (0.06, 0.28), (0.042, 0.31), (0.052, 0.34)],
        clay: TEAL,
        bands: &[(0.0, 0.04, Plain(UMBER)), (0.12, 0.13, Plain(CREAM)), (0.17, 0.18, Plain(CREAM)), (0.20, 0.25, Teeth(OCHRE, TEAL))],
        lip: 0.010,
        segs: 16,
    },
];

fn draft(w: Ware) -> Draft {
    let pick = |v: u8, n: usize| v as usize % n;
    match w {
        Ware::Jar(v) => {
            let k = pick(v, JARS.len());
            let pot = &JARS[k];
            pottery(pot, 11, 0.011, |g| {
                if k == 0 {
                    (0..3).for_each(|s| pot.sun(g, s as f32 * pot.segs as f32 / 3.0, 0.25, 0.1, OXBLOOD));
                }
                if k == 3 {
                    (0..2).for_each(|s| pot.handle(g, s as f32 * 13.0, 0.40, 0.535, 0.075, 0.017, TEAL));
                }
            })
        }
        Ware::Amphora(v) => {
            let k = pick(v, AMPHORAS.len());
            let pot = &AMPHORAS[k];
            pottery(pot, 15, 0.02, |g| {
                if k == 0 {
                    (0..4).for_each(|s| pot.sun(g, 4.0 + s as f32 * 8.0, 0.70, 0.125, CREAM));
                    (0..2).for_each(|s| pot.handle(g, s as f32 * 16.0, 0.93, 1.18, 0.15, 0.032, TERRACOTTA));
                } else {
                    (0..4).for_each(|s| pot.handle(g, s as f32 * 8.0, 0.60, 0.74, 0.1, 0.026, OCHRE));
                }
            })
        }
        Ware::Urn(v) => pottery(&URNS[pick(v, URNS.len())], 7, 0.007, |_| {}),
        Ware::Crate(v) => crate_of_planks(pick(v, 2)),
        Ware::Barrel(v) => barrel(pick(v, 2)),
        Ware::Basket(v) => basket(pick(v, 3)),
        Ware::Plant(v) => plant(pick(v, 2)),
        Ware::Tiles => tiles(),
        Ware::Gourd => gourd(),
        Ware::Lantern(v) => lantern(pick(v, 3)),
        Ware::Calabash => calabash(),
        _ => super::loose::draft(w),
    }
}

/// Outline of what comes from the wheel, from the foot up.
pub(super) fn outline(w: Ware) -> Option<&'static [(f32, f32)]> {
    Some(match w {
        Ware::Jar(v) => JARS[v as usize % JARS.len()].line,
        Ware::Urn(v) => URNS[v as usize % URNS.len()].line,
        Ware::Calabash => GOURD.line,
        _ => return None,
    })
}

fn pottery(pot: &Pot, parts: usize, thick: f32, more: impl FnOnce(&mut Buf)) -> Draft {
    let mut g = Buf::default();
    pot.throw(&mut g);
    more(&mut g);
    let h = pot.height() + pot.lip;
    let widest = pot.line.iter().fold(0.0f32, |r, p| r.max(p.0));
    let pieces = shards(Mat::Ware, &g, parts, thick, pot.clay * 0.72);
    pot.hollow(&mut g);
    Draft { stuff: Stuff::Clay, core: one(Mat::Ware, g), pieces, half: vec3(widest * 0.88, h * 0.5, widest * 0.88) }
}

pub(super) fn one(mat: Mat, g: Buf) -> Model {
    Model::from([(mat, g)])
}

/// Breaks a skin into pieces along its triangles, each around the nearest of some points scattered over it. They get the thickness and
/// the colour that the break shows.
fn fracture(g: &Buf, parts: usize, thick: f32, raw: Vec3) -> Vec<Buf> {
    let p = |i: u32| Vec3::from(g.verts[i as usize].pos);
    let middle = |t: &[u32]| (p(t[0]) + p(t[1]) + p(t[2])) / 3.0;
    let tris: Vec<&[u32]> = g.idx.chunks_exact(3).collect();
    // Each new point is the one farthest from all the others, give or take.
    let mut seeds = vec![middle(tris[0])];
    while seeds.len() < parts {
        let gap = |t: &&[u32]| {
            let m = middle(t);
            let near = seeds.iter().map(|s| s.distance(m)).fold(f32::MAX, f32::min);
            near * (0.75 + 0.5 * hash((m.x * 997.0) as i32, (m.y * 997.0) as i32, (m.z * 997.0) as i32))
        };
        let Some(t) = tris.iter().max_by(|a, b| gap(a).total_cmp(&gap(b))) else { break };
        let m = middle(t);
        seeds.push(m);
    }
    let owner = |t: &[u32]| {
        let m = middle(t);
        (0..seeds.len()).min_by(|a, b| seeds[*a].distance(m).total_cmp(&seeds[*b].distance(m))).unwrap_or(0)
    };
    let mut out = vec![Buf::default(); seeds.len()];
    let mut ids: Vec<HashMap<u32, u32>> = vec![HashMap::new(); seeds.len()];
    for t in tris {
        let k = owner(t);
        for i in t {
            let id = *ids[k].entry(*i).or_insert_with(|| {
                out[k].verts.push(g.verts[*i as usize]);
                out[k].verts.len() as u32 - 1
            });
            out[k].idx.push(id);
        }
    }
    out.iter_mut().for_each(|g| thicken(g, thick, raw));
    out.retain(|g| !g.is_empty());
    out
}

/// Gives a skin an inside and edges.
pub(super) fn thicken(g: &mut Buf, thick: f32, raw: Vec3) {
    let (verts, idx) = (g.verts.clone(), g.idx.clone());
    let base = verts.len() as u32;
    let inner = |v: &Vertex| Vec3::from(v.pos) - Vec3::from(v.normal) * thick;
    for v in &verts {
        g.vert(inner(v), -Vec3::from(v.normal), [0.0; 2], raw, 0.0);
    }
    // Edges that only one triangle has. The same place can have several vertices, one for each colour.
    let key = |i: u32| Vec3::from(verts[i as usize].pos).to_array().map(|x| (x * 8000.0).round() as i32);
    let mut edges: HashMap<_, (u32, u32, i32)> = HashMap::new();
    for t in idx.chunks_exact(3) {
        g.tri(base + t[0], base + t[2], base + t[1]);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(a), key(b));
            edges.entry((ka.min(kb), ka.max(kb))).or_insert((a, b, 0)).2 += 1;
        }
    }
    let mut rim: Vec<_> = edges.into_iter().filter(|(_, e)| e.2 == 1).collect();
    rim.sort_by_key(|(k, _)| *k);
    for (_, (a, b, _)) in rim {
        let (va, vb) = (verts[a as usize], verts[b as usize]);
        let (pa, pb) = (Vec3::from(va.pos), Vec3::from(vb.pos));
        let n = (pb - pa).cross(Vec3::from(va.normal)).normalize_or(Vec3::Y);
        let q = [pa, pb, inner(&vb), inner(&va)].map(|p| g.vert(p, n, [0.0; 2], raw * 1.25, 0.0));
        g.tri(q[0], q[2], q[1]);
        g.tri(q[0], q[3], q[2]);
    }
}

/// A board of its own shade, slightly out of true.
pub(super) fn board(g: &mut Buf, at: Vec3, half: Vec3, seed: i32, tone: Vec3) {
    let h = |s: i32| hash(seed, s, 211) - 0.5;
    g.tint = tone * (0.94 + 0.16 * h(1)) * vec3(1.0, 1.0 + 0.05 * h(2), 1.0 + 0.09 * h(3));
    let rot = Quat::from_euler(glam::EulerRot::XYZ, h(4) * 0.02, h(5) * 0.02, h(6) * 0.02);
    let first = g.verts.len();
    g.bevel_box(Frame3 { at: at + vec3(h(7), h(8), h(9)) * 0.006, rot }, half, 0.012);
    g.tint = Vec3::ONE;
    grain(g, first, if half.y >= half.max_element() { 1 } else if half.x >= half.z { 0 } else { 2 }, seed);
}

/// Lets the fibres of the vertices from `first` on run along an axis. The shader finds them by `uv.x`, which is never this large in clay.
pub(super) fn grain(g: &mut Buf, first: usize, axis: usize, seed: i32) {
    let own = 8.0 + 40.0 * hash(seed, axis as i32, 223);
    for v in &mut g.verts[first..] {
        v.uv = [own + v.pos[(axis + 1) % 3] + v.pos[(axis + 2) % 3], own + v.pos[axis]];
    }
}

pub(super) fn nail(m: &mut Model, at: Vec3, out: Vec3) {
    let g = buf(m, Mat::Ware);
    g.tint = IRON;
    g.lathe(Frame3 { at, rot: Quat::from_rotation_arc(Vec3::Y, out) }, &[(0.017, 0.0), (0.013, 0.008), (0.0, 0.011)], 6, true);
    g.tint = Vec3::ONE;
}

const CRATE: f32 = 0.48;
fn crate_of_planks(v: usize) -> Draft {
    let (w, h) = (CRATE, 0.96);
    let mut core = Model::new();
    let g = buf(&mut core, Mat::Wood);
    g.tint = PLANK * 0.3;
    g.bevel_box(Frame3::at(Vec3::Y * h * 0.5), vec3(w - 0.045, h * 0.5 - 0.035, w - 0.045), 0.01);
    let mut pieces = vec![];
    // Posts at the corners stand out a little.
    for k in 0..4 {
        let (x, z) = ([-1.0, 1.0][k & 1], [-1.0, 1.0][k >> 1]);
        let mut m = Model::new();
        board(buf(&mut m, Mat::Wood), vec3(x * (w - 0.045), h * 0.5, z * (w - 0.045)), vec3(0.055, h * 0.5, 0.055), k as i32, PLANK * 0.86);
        if v == 1 {
            for y in [0.07, h - 0.07] {
                let g = buf(&mut m, Mat::Ware);
                g.tint = IRON;
                g.bevel_box(Frame3::at(vec3(x * (w - 0.05), y, z * (w - 0.05))), vec3(0.068, 0.045, 0.068), 0.012);
                g.tint = Vec3::ONE;
                nail(&mut m, vec3(x * (w + 0.018), y, z * (w - 0.05)), Vec3::X * x);
                nail(&mut m, vec3(x * (w - 0.05), y, z * (w + 0.018)), Vec3::Z * z);
            }
        }
        pieces.push(m.into());
    }
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * PI * 0.5);
        let place = |m: &mut Model, mut tmp: Buf, mat: Mat| {
            let g = buf(m, mat);
            g.append(&std::mem::take(&mut tmp), Mat4::from_quat(turn));
        };
        const N: i32 = 4;
        for k in 0..N {
            let y = h * (k as f32 + 0.5) / N as f32;
            let mut m = Model::new();
            let mut g = Buf { uv_scale: 4.0, ..Default::default() };
            board(&mut g, vec3(0.0, y, w - 0.036), vec3(w - 0.1, h * 0.5 / N as f32 - 0.008, 0.02), side * 10 + k + 20, PLANK);
            place(&mut m, g, Mat::Wood);
            if k == 1 {
                // The brace goes with one of them.
                let mut g = Buf { uv_scale: 4.0, ..Default::default() };
                let dirs: &[f32] = if v == 0 { if side % 2 == 0 { &[1.0] } else { &[-1.0] } } else { &[1.0, -1.0] };
                // The second one crosses over the first. Neither lies in a plane with the posts.
                let front = |n: usize| w + 0.002 + n as f32 * 0.016;
                for (n, d) in dirs.iter().enumerate() {
                    let long = vec2(w - 0.13, h * 0.5 - 0.07);
                    g.tint = PLANK * 0.8;
                    let rot = Quat::from_rotation_z(long.y.atan2(long.x) * d);
                    let mut plank = Buf::default();
                    plank.bevel_box(Frame3::at(Vec3::ZERO), vec3(long.length(), 0.055, 0.014), 0.01);
                    grain(&mut plank, 0, 0, side * 7 + n as i32);
                    g.append(&plank, Mat4::from_rotation_translation(rot, vec3(0.0, h * 0.5, front(n) - 0.014)));
                    g.tint = Vec3::ONE;
                }
                place(&mut m, g, Mat::Wood);
                let mut nails = Model::new();
                for (n, d) in dirs.iter().enumerate() {
                    for s in [-0.86, 0.86] {
                        nail(&mut nails, vec3((w - 0.13) * s, h * 0.5 + (h * 0.5 - 0.07) * s * d, front(n)), Vec3::Z);
                    }
                }
                place(&mut m, nails.remove(&Mat::Ware).unwrap_or_default(), Mat::Ware);
            }
            pieces.push(m.into());
        }
    }
    for k in 0..3 {
        let mut m = Model::new();
        let d = (w - 0.03) * 2.0 / 3.0;
        board(buf(&mut m, Mat::Wood), vec3((k as f32 - 1.0) * d, h - 0.012, 0.0), vec3(d * 0.5 - 0.006, 0.02, w - 0.035), 60 + k, PLANK * 1.04);
        for z in [-1.0, 1.0] {
            nail(&mut m, vec3((k as f32 - 1.0) * d, h + 0.008, z * (w - 0.1)), Vec3::Y);
        }
        pieces.push(m.into());
    }
    Draft { stuff: Stuff::Wood, core, pieces, half: vec3(w, (h + 0.008) * 0.5, w) }
}

const CASK: f32 = 0.98;
fn cask(y: f32) -> f32 {
    0.305 + 0.072 * (PI * (y / CASK)).sin()
}
fn barrel(v: usize) -> Draft {
    const STAVES: usize = 14;
    const ROWS: usize = 6;
    let tone = [PLANK * vec3(0.94, 0.9, 0.86), PLANK * vec3(0.80, 0.70, 0.66)][v];
    let mut core = Model::new();
    let g = buf(&mut core, Mat::Wood);
    g.tint = tone * 0.25;
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.27, 0.02), (0.335, CASK * 0.5), (0.27, CASK - 0.07)], 14, true);
    let mut pieces = vec![];
    for s in 0..STAVES {
        let mut g = Buf { uv_scale: 1.0, ..Default::default() };
        g.tint = tone * (0.86 + 0.24 * hash(s as i32, v as i32, 91));
        // Its edges go in a little, and each board shows.
        let edges = [(0.0, -0.011), (0.14, 0.0), (0.5, 0.004), (0.86, 0.0), (1.0, -0.011)];
        let base = g.verts.len() as u32;
        for r in 0..=ROWS {
            let y = CASK * r as f32 / ROWS as f32;
            for (u, dent) in edges {
                let a = (s as f32 + 0.006 + 0.988 * u) / STAVES as f32 * TAU;
                let (sn, cs) = a.sin_cos();
                let lean = (cask((y + 0.01).min(CASK)) - cask((y - 0.01).max(0.0))) / 0.02;
                let n = Quat::from_rotation_y(if dent < -0.005 { (u - 0.5) * 0.9 } else { 0.0 }) * vec3(sn, -lean, cs).normalize();
                let r = cask(y) + dent;
                g.vert(vec3(sn * r, y, cs * r), n, [8.0 + (s * 5) as f32 * 0.37 + u * 0.16, y + s as f32 * 0.7], Vec3::splat(0.84 + 0.16 * (y * 5.0).min(1.0)), 0.0);
            }
        }
        for r in 0..ROWS as u32 {
            for c in 0..edges.len() as u32 - 1 {
                let (i, w) = (base + r * edges.len() as u32 + c, edges.len() as u32);
                g.idx.extend([i, i + 1, i + w + 1, i, i + w + 1, i + w]);
            }
        }
        thicken(&mut g, 0.022, tone * 0.7);
        pieces.push(one(Mat::Wood, g).into());
    }
    // Hoops: two near each end.
    for (y, w) in [(0.10, 0.03), (0.30, 0.024), (CASK - 0.30, 0.024), (CASK - 0.10, 0.03)] {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Ware);
        g.tint = if v == 0 { IRON } else { vec3(0.74, 0.55, 0.32) };
        let r = |d: f32| cask(y + d) + 0.014;
        g.lathe(Frame3::at(Vec3::Y * y), &[(r(-w) - 0.016, -w), (r(-w), -w + 0.004), (r(w), w - 0.004), (r(w) - 0.016, w), (r(-w) - 0.016, -w)], 28, false);
        g.tint = Vec3::ONE;
        for k in 0..2 {
            let a = k as f32 * 0.16 + y * 9.0;
            nail(&mut m, vec3(a.sin(), 0.0, a.cos()) * r(0.0) + Vec3::Y * y, vec3(a.sin(), 0.0, a.cos()));
        }
        pieces.push(m.into());
    }
    let lid = |y: f32, up: f32| {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Wood);
        for k in -2..3 {
            let x = k as f32 * 0.112;
            let z = (0.283f32.powi(2) - (x.abs() + 0.05).powi(2)).max(0.004).sqrt();
            board(g, vec3(x, y, 0.0), vec3(0.054, 0.014, z), 70 + k, tone * 0.95);
        }
        if up > 0.0 {
            let g = buf(&mut m, Mat::Ware);
            g.tint = UMBER;
            g.cylinder(Frame3::at(vec3(0.1, y + 0.012, 0.06)), 0.034, 0.028, 0.03, 10);
            g.tint = Vec3::ONE;
        }
        m
    };
    pieces.push(lid(CASK - 0.035, 1.0).into());
    Draft { stuff: Stuff::Wood, core, pieces, half: vec3(0.33, CASK * 0.5, 0.33) }
}

/// Ball with a dimple and a stalk.
pub(super) fn fruit(at: Vec3, r: f32, tall: f32, c: Vec3, lean: f32) -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Ware);
    let f = Frame3 { at, rot: Quat::from_euler(glam::EulerRot::YXZ, lean * 9.0, lean, lean * 0.7) };
    let line: Vec<(f32, f32)> = (0..=6).map(|k| {
        let a = PI * k as f32 / 6.0;
        (a.sin() * r, -a.cos() * r * tall - if k == 6 { 0.14 * r } else { 0.0 })
    }).collect();
    g.tint = c;
    g.ground_shade = 0.16;
    g.lathe(f, &line, 10, true);
    g.ground_shade = 0.0;
    g.tint = vec3(0.42, 0.34, 0.18);
    g.tube(&[f.p(Vec3::Y * r * tall * 0.8), f.p(vec3(0.1, tall * 1.2, 0.05) * r)], r * 0.07, r * 0.05, 5);
    g.tint = Vec3::ONE;
    m
}

fn basket(v: usize) -> Draft {
    const SEGS: usize = 24;
    const ROWS: usize = 9;
    let h = 0.33;
    let wide = |y: f32| 0.215 + 0.075 * (y / h).powf(0.8);
    let mut g = Buf::default();
    // Every strand goes over one stake and under the next.
    let corner = |r: usize, s: usize| {
        let (y, a) = (h * r as f32 / ROWS as f32, s as f32 / SEGS as f32 * TAU);
        vec3(a.sin(), 0.0, a.cos()) * wide(y) + Vec3::Y * y
    };
    for r in 0..ROWS {
        for s in 0..SEGS {
            let over = (r + s) % 2 == 0;
            let q = [corner(r, s), corner(r, s + 1), corner(r + 1, s + 1), corner(r + 1, s)];
            let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
            let n = (mid.with_y(0.0)).normalize();
            let c = STRAW * if over { 1.05 } else { 0.72 } * (0.9 + 0.2 * hash(r as i32, if over { s as i32 } else { -1 }, 17));
            let top = g.vert(mid + n * if over { 0.02 } else { 0.004 }, n, [0.0; 2], c * 1.06, 0.0);
            let rim = q.map(|p| g.vert(p, (n + (p - mid).normalize() * 0.8).normalize(), [0.0; 2], c * 0.74, 0.0));
            (0..4).for_each(|k| g.tri(top, rim[k], rim[(k + 1) % 4]));
        }
    }
    let mut pieces = shards(Mat::Ware, &g, 7, 0.01, STRAW * 0.55);
    let mut core = one(Mat::Ware, g);
    // A twisted rim and two handles.
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Ware);
    for (k, c) in [(0.0, STRAW), (PI, vec3(0.62, 0.36, 0.22))] {
        let line: Vec<Vec3> = (0..=60).map(|i| {
            let a = i as f32 / 60.0 * TAU;
            let w = a * 15.0 + k;
            let d = vec3(a.sin(), 0.0, a.cos());
            d * (wide(h) + w.cos() * 0.013) + Vec3::Y * (h + w.sin() * 0.013)
        }).collect();
        g.tint = c;
        g.tube(&line, 0.016, 0.016, 4);
    }
    g.tint = STRAW * 0.85;
    for s in [-1.0, 1.0] {
        let line: Vec<Vec3> = (0..=8).map(|i| {
            let a = PI * i as f32 / 8.0;
            vec3(s * (wide(h) + 0.01 + 0.03 * a.sin()), h + a.sin() * 0.1, a.cos() * 0.1)
        }).collect();
        g.tube(&line, 0.013, 0.013, 6);
    }
    g.tint = Vec3::ONE;
    pieces.push(m.into());
    let g = buf(&mut core, Mat::Ware);
    g.tint = STRAW * 0.4;
    g.lathe(Frame3::at(Vec3::Y * (h * 0.62)), &[(wide(h * 0.62) - 0.01, 0.0), (0.0, 0.0)], 14, false);
    g.tint = Vec3::ONE;
    // Oranges, aubergines or melons and limes.
    let (r, tall, colours): (f32, f32, [Vec3; 3]) = [
        (0.078, 0.94, [vec3(0.97, 0.56, 0.14), vec3(0.99, 0.66, 0.20), vec3(0.93, 0.47, 0.13)]),
        (0.072, 1.12, [vec3(0.82, 0.16, 0.16), vec3(0.90, 0.30, 0.18), vec3(0.72, 0.13, 0.19)]),
        (0.081, 1.05, [vec3(0.62, 0.74, 0.24), vec3(0.93, 0.80, 0.30), vec3(0.48, 0.64, 0.24)]),
    ][v];
    for k in 0..9 {
        let (ring, n) = if k < 6 { (0.155, 6.0) } else { (0.07, 3.0) };
        let a = k as f32 / n * TAU + if k < 6 { 0.0 } else { 0.4 };
        let at = vec3(a.sin() * ring, h * 0.66 + r * tall + if k < 6 { 0.0 } else { 0.105 }, a.cos() * ring);
        pieces.push(rolling(fruit(at, r * (0.92 + 0.16 * hash(k, v as i32, 7)), tall, colours[k as usize % 3], 0.5 * (hash(k, v as i32, 8) - 0.5))));
    }
    Draft { stuff: Stuff::Wicker, core, pieces, half: vec3(0.255, 0.2, 0.255) }
}

/// Leaf that rises from `at` towards `dir` and bends over. Its weight in the wind grows towards the tip.
fn leaf(g: &mut Buf, at: Vec3, dir: Vec3, long: f32, wide: f32, droop: f32, c: Vec3) {
    const N: usize = 6;
    let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
    let mid = |t: f32| at + dir * (long * t) - Vec3::Y * (droop * long * t * t);
    let w = |t: f32| wide * (t * PI).sin().max(0.0).powf(0.7) * (1.1 - 0.5 * t) + 0.004;
    let base = g.verts.len() as u32;
    for k in 0..=N {
        let t = k as f32 / N as f32;
        let along = (mid(t + 0.02) - mid(t - 0.02)).normalize();
        let n = along.cross(side).normalize() * -1.0;
        let n = if n.y < 0.0 { -n } else { n };
        for (s, up) in [(-1.0, 0.0), (0.0, -0.18), (1.0, 0.0)] {
            let tone = c * (0.72 + 0.4 * t) * if s == 0.0 { 0.86 } else { 1.0 };
            g.vert(mid(t) + side * (s * w(t)) + n * (up * w(t)), (n - side * (s * 0.45)).normalize(), [0.0; 2], tone, 0.05 + 0.5 * t * t);
        }
    }
    for k in 0..N as u32 {
        for c in 0..2 {
            let i = base + k * 3 + c;
            g.idx.extend([i, i + 1, i + 4, i, i + 4, i + 3]);
        }
    }
}

static PLANTERS: [Pot; 2] = [
    Pot {
        line: &[(0.15, 0.0), (0.18, 0.10), (0.215, 0.24), (0.235, 0.34)],
        clay: TERRACOTTA,
        bands: &[(0.17, 0.225, Teeth(CREAM, TERRACOTTA)), (0.225, 0.235, Plain(CREAM)), (0.145, 0.16, Plain(CREAM))],
        lip: 0.034,
        segs: 22,
    },
    Pot {
        line: &[(0.14, 0.0), (0.21, 0.08), (0.245, 0.20), (0.225, 0.31)],
        clay: TEAL,
        bands: &[(0.0, 0.05, Plain(UMBER)), (0.11, 0.125, Plain(CREAM)), (0.15, 0.21, Checks(CREAM, INDIGO)), (0.235, 0.25, Plain(CREAM))],
        lip: 0.03,
        segs: 22,
    },
];

fn plant(v: usize) -> Draft {
    let pot = &PLANTERS[v];
    let mut d = pottery(pot, 9, 0.014, |_| {});
    let h = pot.height();
    let r = pot.radius(h);
    // The clod keeps its shape when the pot goes.
    let mut soil = Model::new();
    let g = buf(&mut soil, Mat::Ware);
    g.tint = vec3(0.34, 0.24, 0.19);
    g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, 0.06), (r * 0.62, 0.06), (r * 0.86, h * 0.6), (r * 0.9, h - 0.035), (r * 0.5, h + 0.012), (0.0, h + 0.022)], 12, true);
    g.tint = Vec3::ONE;
    let g = buf(&mut soil, Mat::Grass);
    let h1 = |k: i32, s: i32| hash(k, s, 301 + v as i32);
    if v == 0 {
        // Broad arching leaves.
        for k in 0..17 {
            let a = k as f32 * 2.399;
            let up = 1.9 - 1.5 * (k as f32 / 17.0);
            let dir = vec3(a.sin(), up, a.cos()).normalize();
            let c = vec3(0.24, 0.50, 0.25).lerp(vec3(0.45, 0.66, 0.28), h1(k, 1));
            leaf(g, vec3(a.sin() * 0.05, h, a.cos() * 0.05), dir, 0.46 + 0.2 * h1(k, 2), 0.05 + 0.018 * h1(k, 3), 0.42 + 0.3 * h1(k, 4), c);
        }
    } else {
        // A low bush in flower.
        for k in 0..26 {
            let a = k as f32 * 2.399;
            let up = 2.2 - 2.0 * (k as f32 / 26.0);
            let dir = vec3(a.sin(), up, a.cos()).normalize();
            let c = vec3(0.26, 0.47, 0.27).lerp(vec3(0.42, 0.62, 0.32), h1(k, 1));
            leaf(g, vec3(a.sin() * 0.1, h, a.cos() * 0.1), dir, 0.27 + 0.09 * h1(k, 2), 0.045, 0.3, c);
            if k % 2 == 0 {
                let at = vec3(a.sin() * 0.1, h, a.cos() * 0.1) + dir * (0.3 + 0.1 * h1(k, 5));
                let c = vec3(0.90, 0.26, 0.30).lerp(vec3(0.98, 0.55, 0.50), h1(k, 6));
                for p in 0..5 {
                    let b = p as f32 / 5.0 * TAU + h1(k, 7);
                    let d = (vec3(b.sin(), 0.75, b.cos()) + dir * 0.5).normalize();
                    leaf(g, at, d, 0.062, 0.024, 0.5, c * 1.1);
                }
            }
        }
    }
    d.pieces.push(soil.into());
    d
}

/// Curved roof tiles in a pile.
fn tiles() -> Draft {
    let (long, r) = (0.21, 0.115);
    let mut pieces = vec![];
    for k in 0..10 {
        let (column, row) = (k % 2, k / 2);
        let h = |s: i32| hash(k, s, 401) - 0.5;
        let mut g = Buf::default();
        let tone = TERRACOTTA.lerp([OXBLOOD, OCHRE, UMBER][k as usize % 3], 0.1 + 0.3 * (h(1) + 0.5));
        let base = 0;
        for z in 0..=1 {
            for c in 0..=8 {
                let a = (c as f32 / 8.0 - 0.5) * 2.5;
                let w = r * (1.0 - 0.1 * z as f32);
                g.vert(vec3(a.sin() * w, a.cos() * w - r * 0.315, (z as f32 - 0.5) * 2.0 * long), vec3(a.sin(), a.cos(), 0.0), [0.0; 2], tone * (0.9 + 0.1 * a.cos()), 0.0);
            }
        }
        for c in 0..8 {
            let i = base + c;
            g.idx.extend([i, i + 9, i + 10, i, i + 10, i + 1]);
        }
        thicken(&mut g, 0.016, tone * 0.78);
        let xf = Mat4::from_rotation_translation(
            Quat::from_rotation_y(h(2) * 0.16) * Quat::from_rotation_z(h(3) * 0.05),
            vec3((column as f32 - 0.5) * 0.245 + h(4) * 0.02, 0.004 + row as f32 * 0.047, h(5) * 0.05),
        );
        let mut out = Buf::default();
        out.append(&g, xf);
        pieces.push(one(Mat::Ware, out).into());
    }
    Draft { stuff: Stuff::Clay, core: Model::new(), pieces, half: vec3(0.235, 0.145, 0.21) }
}

/// Moves a model whose origin is its foot so that its top is at the origin.
fn hung(mut d: Draft, h: f32) -> Draft {
    for g in d.pieces.iter_mut().flat_map(|p| p.model.values_mut()).chain(d.core.values_mut()) {
        g.verts.iter_mut().for_each(|v| v.pos[1] -= h);
    }
    d
}

static GOURD: Pot = Pot {
    line: &[(0.02, 0.0), (0.105, 0.03), (0.155, 0.12), (0.14, 0.21), (0.075, 0.28), (0.07, 0.31), (0.092, 0.36), (0.075, 0.42), (0.028, 0.46), (0.02, 0.50)],
    clay: vec3(0.86, 0.62, 0.30),
    bands: &[(0.085, 0.10, Plain(OXBLOOD)), (0.10, 0.16, Teeth(OXBLOOD, CREAM)), (0.16, 0.175, Plain(OXBLOOD)), (0.335, 0.35, Plain(TEAL)), (0.365, 0.38, Plain(TEAL))],
    lip: 0.006,
    segs: 18,
};

fn gourd() -> Draft {
    hung(calabash(), 0.50)
}
fn calabash() -> Draft {
    let mut d = pottery(&GOURD, 8, 0.009, |_| {});
    // Seeds.
    for k in 0..6 {
        let a = k as f32 * 2.4;
        d.pieces.push(Part { shown: false, ..rolling(fruit(vec3(a.sin() * 0.05, 0.1 + 0.02 * k as f32, a.cos() * 0.05), 0.02, 1.3, CREAM, 0.3)) });
    }
    d.half = vec3(0.14, 0.25, 0.14);
    d
}

/// Lantern of oiled paper over hoops of cane.
fn lantern(v: usize) -> Draft {
    let (h, belly, ground, ink) = [(0.40, 0.20, vec3(0.96, 0.44, 0.27), CREAM), (0.52, 0.145, CREAM, OXBLOOD), (0.34, 0.23, vec3(0.98, 0.76, 0.38), TEAL)][v];
    const SEGS: usize = 20;
    const RIBS: usize = 8;
    let wide = |t: f32| (0.42 + 0.58 * (PI * t).sin().max(0.0).powf(0.62)) * belly;
    let mut g = Buf::default();
    for r in 0..RIBS {
        let t = |k: usize| (r as f32 + k as f32 / 2.0) / RIBS as f32;
        let c = if r == 0 || r == RIBS - 1 { ink } else { ground };
        // The paper sinks in between the hoops.
        let rows: Vec<Vec<u32>> = (0..3).map(|k| (0..=SEGS).map(|s| {
            let a = s as f32 / SEGS as f32 * TAU;
            let d = vec3(a.sin(), 0.0, a.cos());
            let w = wide(t(k)) - if k == 1 { 0.007 } else { 0.0 };
            let n = (d + Vec3::Y * ((t(k) - 0.5) * 1.5 + (1.0 - k as f32) * -0.35)).normalize();
            g.vert(d * w + Vec3::Y * t(k) * h, n, [0.0; 2], c * if k == 1 { 1.0 } else { 0.9 }, 0.0)
        }).collect()).collect();
        for w in rows.windows(2) {
            for s in 0..SEGS {
                g.tri(w[0][s], w[0][s + 1], w[1][s + 1]);
                g.tri(w[0][s], w[1][s + 1], w[1][s]);
            }
        }
    }
    let mut pieces = shards(Mat::Sail, &g, 8, 0.003, ground * 0.9);
    let mut core = one(Mat::Sail, g);
    // Hoops and the two caps of dark wood, with a tassel below.
    for (y, up) in [(0.0, -1.0), (h, 1.0)] {
        let mut m = Model::new();
        let g = buf(&mut m, Mat::Ware);
        g.tint = SOOT;
        let r = wide(y / h);
        g.lathe(Frame3::at(Vec3::Y * y), &[(r + 0.008, -0.014), (r + 0.012, 0.0), (r + 0.008, 0.014), (r * 0.55, 0.02 * up + 0.004), (r * 0.55, 0.02 * up - 0.004), (r + 0.008, -0.014)], SEGS, false);
        if up > 0.0 {
            g.tube(&[vec3(-r, h, 0.0), vec3(0.0, h + 0.075, 0.0), vec3(r, h, 0.0)], 0.006, 0.006, 5);
        } else {
            g.tint = ink * vec3(0.9, 0.8, 0.8);
            g.lathe(Frame3::at(Vec3::Y * -0.16), &[(0.0, 0.0), (0.021, 0.0), (0.015, 0.09), (0.02, 0.10), (0.014, 0.125), (0.004, 0.14), (0.004, 0.17)], 8, true);
        }
        g.tint = Vec3::ONE;
        pieces.push(m.into());
    }
    // The flame burns inside, in its little dish.
    buf(&mut core, Mat::Ember).lathe(Frame3::at(Vec3::Y * 0.05), &[(0.0, 0.0), (0.022, 0.03), (0.016, 0.07), (0.0, 0.12)], 8, true);
    let d = Draft { stuff: Stuff::Paper, core, pieces, half: vec3(belly * 0.85, (h + 0.06) * 0.5, belly * 0.85) };
    hung(d, h + 0.075)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Ware> {
        let many = |f: fn(u8) -> Ware, n: u8| (0..n).map(f);
        many(Ware::Jar, 4)
            .chain(many(Ware::Amphora, 2))
            .chain(many(Ware::Urn, 3))
            .chain(many(Ware::Crate, 2))
            .chain(many(Ware::Basket, 3))
            .chain(many(Ware::Barrel, 2))
            .chain(many(Ware::Plant, 2))
            .chain(many(Ware::Lantern, 3))
            .chain([Ware::Tiles, Ware::Gourd])
            .collect()
    }

    #[test]
    fn every_ware_falls_into_a_handful_of_pieces_of_itself() {
        let mut w = Wares::default();
        for ware in all() {
            let make = w.make(ware);
            assert!((6..=24).contains(&make.pieces.len()), "{ware:?}: {} pieces", make.pieces.len());
            let (lo, hi) = bounds(&w.models[make.model]);
            for p in &make.pieces {
                assert!(p.at.cmpge(lo - 0.01).all() && p.at.cmple(hi + 0.01).all(), "{ware:?}: a piece outside");
                let (a, b) = bounds(&w.models[p.model]);
                assert!((a + b).length() < 1e-3, "{ware:?}: a piece off its centre");
                assert!((b - a).length() < (hi - lo).length() * 1.01);
            }
            let finite = |v: &Vertex| v.pos.iter().chain(&v.normal).all(|x| x.is_finite()) && (Vec3::from(v.normal).length() - 1.0).abs() < 0.01;
            assert!(w.models[make.model].values().flat_map(|g| &g.verts).all(finite), "{ware:?}");
            let count: usize = w.models[make.model].values().map(|g| g.idx.len() / 3).sum();
            assert!(count < 3600, "{ware:?} has {count} triangles");
            // What collides is no larger than what shows.
            assert!(make.half.x * 2.0 <= hi.x - lo.x + 0.02, "{ware:?}");
        }
        let n = w.models.len();
        w.make(Ware::Jar(0));
        assert_eq!(w.models.len(), n, "a variant is made once");
        assert_eq!(w.make(Ware::Jar(4)).pieces.len(), w.make(Ware::Jar(0)).pieces.len());
    }

    #[test]
    fn what_should_hide_her_is_high_enough() {
        let mut w = Wares::default();
        for ware in [Ware::Crate(0), Ware::Crate(1), Ware::Barrel(0), Ware::Barrel(1), Ware::Amphora(0), Ware::Amphora(1)] {
            let half = w.make(ware).half;
            assert!(half.y * 2.0 >= 0.9 && half.x >= 0.28, "{ware:?}: {half}");
        }
    }
}
