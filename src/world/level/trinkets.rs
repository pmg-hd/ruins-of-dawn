//! Small things that hang or lie about and move on their own: lanterns on their cords, wind chimes, curtains of reed and beads, loose
//! sheets of paper and leaves. Here they are built and placed; `world::dangle` moves them.
use super::{
    build::{Builder, Mat, Model, buf},
    shapes::{Buf, Frame3},
};
use crate::{types::*, world::terrain::hash};
use std::f32::consts::{PI, TAU};

/// Something heavy on a cord.
#[derive(Clone, Debug)]
pub struct Bob {
    pub anchor: Vec3,
    /// From the anchor to its middle.
    pub long: f32,
    /// How much of the wind it catches for its weight.
    pub catch: f32,
    /// 0..1: how much of the wind reaches the place.
    pub free: f32,
    pub what: Hung,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hung {
    /// Index in `Level::breakables`, which also draws it.
    Ware(usize),
    Chime,
}

/// Curtain of strands in a doorway.
#[derive(Clone, Debug)]
pub struct Curtain {
    /// Middle of the upper edge, and along it.
    pub top: Vec3,
    pub side: Vec3,
    pub strands: usize,
    pub long: f32,
    pub free: f32,
    pub seed: i32,
}
/// Metres from strand to strand.
pub const PITCH: f32 = 0.088;
impl Curtain {
    pub fn anchor(&self, k: usize) -> Vec3 {
        self.top + self.side * ((k as f32 - (self.strands - 1) as f32 * 0.5) * PITCH)
    }
}

/// Sheet of paper or leaf that lies here until something lifts it.
#[derive(Clone, Debug)]
pub struct Scrap {
    pub home: Vec3,
    pub model: usize,
    pub size: f32,
    pub free: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Trinkets {
    pub models: Vec<Model>,
    pub bobs: Vec<Bob>,
    pub curtains: Vec<Curtain>,
    pub scraps: Vec<Scrap>,
}

/// Places in `Trinkets::models`.
pub const CORD: usize = 0;
pub const CROWN: usize = 1;
pub const TUBE: usize = 2;
pub const CLAPPER: usize = 3;
pub const STRAND: usize = 4;
pub const STRANDS: usize = 3;
const PAPER: usize = STRAND + STRANDS;
const PAPERS: usize = 3;
const LEAF: usize = PAPER + PAPERS;
const LEAVES: usize = 2;

/// Tubes of a chime, metres from its axis, and how long the cord of its clapper is.
pub const TUBES: usize = 5;
pub const RING: f32 = 0.085;
pub const CLAP: f32 = 0.2;
/// Half of a strand, as modelled.
pub const HALF_STRAND: f32 = 1.0;
/// Length of tube `k`.
pub fn tube_long(k: usize) -> f32 {
    0.27 + 0.045 * [0.0, 3.0, 1.0, 4.0, 2.0][k % TUBES]
}

impl Trinkets {
    fn ready(&mut self) {
        if self.models.is_empty() {
            self.models = vec![cord(), crown(), tube(), clapper()];
            self.models.extend((0..STRANDS).map(strand));
            self.models.extend((0..PAPERS).map(paper));
            self.models.extend((0..LEAVES).map(leaf));
        }
    }
}

impl Builder {
    pub(super) fn bob(&mut self, anchor: Vec3, long: f32, catch: f32, ware: Option<usize>) {
        let free = self.free();
        self.level.trinkets.ready();
        self.level.trinkets.bobs.push(Bob { anchor, long, catch, free, what: ware.map_or(Hung::Chime, Hung::Ware) });
    }
    /// Wind chimes of bronze, `drop` metres below `anchor`. They need 0.9 m more.
    pub fn chimes(&mut self, anchor: Vec3, drop: f32) {
        self.bob(anchor, drop, 0.45, None);
    }
    /// Curtain of reeds and beads that parts when somebody walks through. `top` is the middle of the rod, `normal` the way out.
    pub fn bead_curtain(&mut self, top: Vec3, normal: Vec3, w: f32, long: f32, seed: i32) {
        let (free, side) = (self.free(), Vec3::Y.cross(normal));
        self.level.trinkets.ready();
        let strands = ((w - 0.06) / PITCH).floor() as usize + 1;
        self.level.trinkets.curtains.push(Curtain { top: top - Vec3::Y * 0.02, side, strands, long, free, seed });
        let g = self.buf(Mat::Wood, top);
        g.tint = vec3(0.72, 0.52, 0.42);
        g.tube(&[top - side * (w * 0.5 + 0.04), top + side * (w * 0.5 + 0.04)], 0.024, 0.024, 7);
        g.tint = Vec3::ONE;
    }
    /// Loose sheets and leaves on the floor around `at`.
    pub fn litter(&mut self, at: Vec3, radius: f32, papers: usize, leaves: usize, seed: i32) {
        let free = self.free();
        self.level.trinkets.ready();
        for k in 0..papers + leaves {
            let h = |s: i32| hash(seed, k as i32, s);
            let home = at + yaw_dir(h(1) * TAU) * (radius * h(2).sqrt());
            let (model, size) = if k < papers { (PAPER + k % PAPERS, 0.85 + 0.3 * h(3)) } else { (LEAF + k % LEAVES, 0.8 + 0.5 * h(3)) };
            self.level.trinkets.scraps.push(Scrap { home, model, size, free });
        }
    }
}

// ---------- Models: whatever hangs starts at the origin and goes down ----------

const BRONZE: Vec3 = vec3(0.96, 0.76, 0.42);
const CORD_TONE: Vec3 = vec3(0.62, 0.48, 0.33);

fn of(mat: Mat, f: impl FnOnce(&mut Buf)) -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, mat);
    f(g);
    g.tint = Vec3::ONE;
    g.verts.iter_mut().for_each(|v| v.uv = [0.0; 2]);
    m
}

/// One metre of it.
fn cord() -> Model {
    of(Mat::Ware, |g| {
        g.tint = CORD_TONE;
        g.tube(&[Vec3::ZERO, Vec3::NEG_Y], 0.007, 0.007, 5);
    })
}

/// Turned disc that the tubes hang from, with the three cords that meet above it.
fn crown() -> Model {
    of(Mat::Ware, |g| {
        g.tint = vec3(0.50, 0.30, 0.22);
        g.lathe(Frame3::at(Vec3::ZERO), &[(0.0, -0.022), (0.098, -0.022), (0.112, -0.010), (0.112, 0.004), (0.085, 0.016), (0.035, 0.024), (0.0, 0.026)], 18, true);
        g.tint = BRONZE;
        g.lathe(Frame3::at(Vec3::Y * 0.13), &[(0.0, -0.014), (0.014, 0.0), (0.0, 0.014)], 8, true);
        g.tint = CORD_TONE;
        for k in 0..3 {
            g.tube(&[yaw_dir(k as f32 / 3.0 * TAU) * 0.09 + Vec3::Y * 0.01, Vec3::Y * 0.13], 0.0045, 0.0045, 4);
        }
    })
}

/// One metre long: each is drawn as long as it has to be.
fn tube() -> Model {
    of(Mat::Ware, |g| {
        g.tint = BRONZE;
        g.lathe(Frame3::at(Vec3::NEG_Y), &[(0.008, 0.02), (0.008, 0.0), (0.0125, 0.0), (0.0125, 0.92), (0.0, 0.94)], 8, true);
        g.tint = CORD_TONE;
        g.tube(&[Vec3::ZERO, Vec3::NEG_Y * 0.07], 0.003, 0.003, 4);
    })
}

fn clapper() -> Model {
    let mut m = of(Mat::Ware, |g| {
        g.tint = CORD_TONE;
        g.tube(&[Vec3::ZERO, Vec3::NEG_Y * 0.62], 0.003, 0.003, 4);
        g.tint = vec3(0.58, 0.34, 0.24);
        g.lathe(Frame3::at(Vec3::NEG_Y * CLAP), &[(0.0, -0.016), (0.034, -0.012), (0.042, 0.0), (0.034, 0.012), (0.0, 0.016)], 12, true);
    });
    // The sail that the wind takes hold of.
    let g = buf(&mut m, Mat::Sail);
    for side in [1.0, -1.0] {
        let n = Vec3::Z * side;
        let p = |x: f32, y: f32| vec3(x, -0.72 + y, 0.0025 * side);
        let paint = [(super::cloth::MADDER, 0.10, -0.15), (super::cloth::UNDYED, 0.045, -0.02)];
        let (c, top, low) = paint[0];
        g.tint = c;
        let q = [p(0.0, top), p(0.062, 0.02), p(0.045, low), p(0.0, low + 0.045), p(-0.045, low), p(-0.062, 0.02)];
        let id = q.map(|p| g.vert(p, n, [0.0; 2], Vec3::ONE, 0.0));
        for (a, b, c) in [(0, 2, 1), (0, 3, 2), (0, 4, 3), (0, 5, 4)] {
            if side > 0.0 { g.tri(id[a], id[b], id[c]) } else { g.tri(id[a], id[c], id[b]) }
        }
        let (c, r, y) = paint[1];
        g.tint = c;
        for k in 0..8 {
            let d = |k: f32| { let d = Vec2::from_angle(k / 8.0 * TAU) * r * 0.62; p(d.x, y + d.y) + n * 0.0015 };
            let id = [p(0.0, y) + n * 0.0015, d(k as f32), d(k as f32 + 1.0)].map(|p| g.vert(p, n, [0.0; 2], Vec3::ONE, 0.0));
            if side > 0.0 { g.tri(id[0], id[1], id[2]) } else { g.tri(id[0], id[2], id[1]) }
        }
    }
    g.tint = Vec3::ONE;
    m
}

/// Half a strand: reeds and painted beads on a thread, `HALF_STRAND` long.
fn strand(v: usize) -> Model {
    use super::cloth::{INDIGO, MADDER, SAFFRON, UNDYED, VERDIGRIS};
    let beads = [[MADDER, SAFFRON], [VERDIGRIS, UNDYED], [INDIGO, MADDER]][v];
    of(Mat::Ware, |g| {
        const N: usize = 5;
        let step = HALF_STRAND / N as f32;
        for k in 0..N {
            let y = -step * k as f32;
            let reed = vec3(0.88, 0.70, 0.42) * (0.84 + 0.26 * hash(k as i32, v as i32, 51));
            g.tint = reed;
            let r = 0.0125;
            g.lathe(Frame3::at(Vec3::Y * (y - step + 0.05)), &[(0.005, 0.0), (r, 0.006), (r * 0.9, (step - 0.05) * 0.5), (r, step - 0.056), (0.005, step - 0.05)], 6, true);
            g.tint = beads[k % 2];
            g.lathe(Frame3::at(Vec3::Y * (y - step + 0.025)), &[(0.004, -0.024), (0.017, -0.013), (0.021, 0.0), (0.017, 0.013), (0.004, 0.024)], 7, true);
        }
    })
}

/// A sheet that has been folded once and curls at the corners, written on one side.
fn paper(v: usize) -> Model {
    let (w, h) = [(0.10, 0.145), (0.125, 0.125), (0.075, 0.17)][v];
    let tone = [vec3(0.98, 0.95, 0.85), vec3(0.95, 0.88, 0.72), vec3(0.97, 0.93, 0.88)][v];
    let bent = move |x: f32, z: f32| {
        let (a, b) = (x / w, z / h);
        0.012 * (1.0 - (b * 1.4).abs()).max(0.0) + 0.030 * (a * b).max(0.0).powf(1.5) + 0.016 * (-a * b * 0.9).max(0.0) + 0.006 * (a * 2.5 + v as f32).sin()
    };
    of(Mat::Sail, |g| {
        for side in [1.0, -1.0] {
            g.tint = if side > 0.0 { tone } else { tone * 0.93 };
            sheet(g, 6, 8, |u, t| {
                let (x, z) = ((u * 2.0 - 1.0) * w, (t * 2.0 - 1.0) * h);
                let p = |x: f32, z: f32| vec3(x, bent(x, z) + 0.0012 * side, z);
                let n = (p(x, z + 0.004) - p(x, z - 0.004)).cross(p(x + 0.004, z) - p(x - 0.004, z)).normalize() * side;
                (p(x, z), n)
            });
        }
        // Lines of writing with a seal.
        g.tint = vec3(0.26, 0.23, 0.32);
        let lines = 6;
        for k in 0..lines {
            let z = h * (-0.66 + 1.2 * k as f32 / lines as f32);
            let long = w * (0.55 + 0.25 * hash(k, v as i32, 61));
            for s in 0..5 {
                let x = |t: f32| -w * 0.76 + 2.0 * long * t;
                let (a, b) = (x(s as f32 / 5.0), x((s as f32 + 0.72) / 5.0));
                let id = [(a, z - 0.005), (b, z - 0.004), (b, z + 0.004), (a, z + 0.003)].map(|(x, z)| g.vert(vec3(x, bent(x, z) + 0.0035, z), Vec3::Y, [0.0; 2], Vec3::ONE, 0.0));
                g.tri(id[0], id[2], id[1]);
                g.tri(id[0], id[3], id[2]);
            }
        }
        g.tint = super::cloth::MADDER;
        for k in 0..6 {
            let d = |k: f32| { let d = Vec2::from_angle(k / 6.0 * TAU) * 0.017 + vec2(w * 0.6, h * 0.7); vec3(d.x, bent(d.x, d.y) + 0.004, d.y) };
            let mid = vec3(w * 0.6, bent(w * 0.6, h * 0.7) + 0.004, h * 0.7);
            let id = [mid, d(k as f32), d(k as f32 + 1.0)].map(|p| g.vert(p, Vec3::Y, [0.0; 2], Vec3::ONE, 0.0));
            g.tri(id[0], id[2], id[1]);
        }
    })
}

/// Grid of places with their normals, which also tell its front.
fn sheet(g: &mut Buf, cols: u32, rows: u32, f: impl Fn(f32, f32) -> (Vec3, Vec3)) {
    let at = |r: u32, c: u32| f(c as f32 / cols as f32, r as f32 / rows as f32);
    let ids: Vec<u32> = (0..(rows + 1) * (cols + 1)).map(|k| {
        let (p, n) = at(k / (cols + 1), k % (cols + 1));
        g.vert(p, n, [0.0; 2], Vec3::ONE, 0.0)
    }).collect();
    let ((a, n), (b, _), (c, _)) = (at(rows / 2, cols / 2), at(rows / 2, cols / 2 + 1), at(rows / 2 + 1, cols / 2));
    let front = (b - a).cross(c - a).dot(n) > 0.0;
    for k in (0..rows * (cols + 1)).filter(|k| k % (cols + 1) < cols) {
        let q = [k, k + 1, k + cols + 2, k + cols + 1].map(|i| ids[i as usize]);
        if front { g.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) } else { g.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]) }
    }
}

/// Dry leaf, folded along its rib.
fn leaf(v: usize) -> Model {
    let c = [vec3(0.84, 0.48, 0.20), vec3(0.76, 0.62, 0.25)][v];
    let (long, wide) = [(0.085, 0.034), (0.07, 0.042)][v];
    of(Mat::Sail, |g| {
        for side in [1.0, -1.0] {
            g.tint = if side > 0.0 { c } else { c.lerp(vec3(0.9, 0.8, 0.6), 0.25) };
            sheet(g, 4, 6, |u, t| {
                let p = |u: f32, t: f32| {
                    let w = wide * (PI * t.clamp(0.0, 1.0)).sin().powf(0.75) * (1.15 - 0.3 * t);
                    let x = (u * 2.0 - 1.0) * w;
                    vec3(x, x.abs() * 0.5 + 0.022 * (t * 2.0 - 1.0).powi(2) + 0.001 * side, (t * 2.0 - 1.0) * long)
                };
                let t = t.clamp(0.02, 0.98);
                let n = (p(u, t + 0.01) - p(u, t - 0.01)).cross(p(u + 0.02, t) - p(u - 0.02, t)).normalize_or(Vec3::Y);
                (p(u, t), n * side)
            });
        }
        g.tint = c * 0.6;
        g.tube(&[vec3(0.0, 0.012, -long * 1.35), vec3(0.0, 0.006, -long * 0.6)], 0.0025, 0.002, 4);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_small_and_sound() {
        let mut t = Trinkets::default();
        t.ready();
        assert_eq!(t.models.len(), LEAF + LEAVES);
        for (k, m) in t.models.iter().enumerate() {
            let tris: usize = m.values().map(|g| g.idx.len() / 3).sum();
            assert!((8..900).contains(&tris), "model {k}: {tris} triangles");
            for v in m.values().flat_map(|g| &g.verts) {
                assert!(v.pos.iter().all(|x| x.is_finite()) && (Vec3::from(v.normal).length() - 1.0).abs() < 0.01, "model {k}");
            }
            // Instanced cloth must not take its place in the wind from the shader.
            assert!(m.get(&Mat::Sail).is_none_or(|g| g.verts.iter().all(|v| v.uv == [0.0; 2] && v.color[3] == 0)), "model {k}");
        }
    }

    #[test]
    fn a_curtain_fills_its_doorway() {
        let mut b = Builder::default();
        b.bead_curtain(vec3(1.0, 2.3, 4.0), Vec3::Z, 1.5, 2.0, 1);
        let c = &b.level.trinkets.curtains[0];
        let wide = c.anchor(c.strands - 1).distance(c.anchor(0));
        assert!((1.35..1.5).contains(&wide), "{wide}");
        assert!((c.anchor(0) + c.anchor(c.strands - 1)).distance(c.top * 2.0) < 1e-4);
    }
}
