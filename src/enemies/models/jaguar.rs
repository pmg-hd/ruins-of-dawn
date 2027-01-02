//! The Jaguar of the Well and its cubs: turquoise mosaic over pale stone, gold at every joint, spots of orange enamel in petals of
//! obsidian, and a garden that took root on its back. The living one that steps out of the stone is at the end.
use super::*;
use crate::enemies::{
    cat::{self, Build, FRONT, HIND, HOCK, NECK_LONG, TAIL_LONG, WRIST, piece::*},
    rig::Joint,
    sculpt::{Clay, Statue, curve, oval},
};

const PALE: Vec3 = Vec3::new(0.93, 0.87, 0.74);
const WARM: Vec3 = Vec3::new(0.80, 0.68, 0.53);
pub const GILT: Vec3 = Vec3::new(1.0, 0.74, 0.27);
pub const ENAMEL: Vec3 = Vec3::new(1.0, 0.47, 0.10);
const CORAL: Vec3 = Vec3::new(0.86, 0.17, 0.13);
pub const JET: Vec3 = Vec3::new(0.13, 0.13, 0.19);
const BONE: Vec3 = Vec3::new(0.99, 0.96, 0.86);
const BARK: Vec3 = Vec3::new(0.50, 0.34, 0.22);
const LEAF: Vec3 = Vec3::new(0.30, 0.62, 0.22);
pub const MINT: Vec3 = Vec3::new(0.42, 1.0, 0.72);

/// Pieces that only the idol has, after those of every cat.
pub mod extra {
    use crate::enemies::cat::piece::COUNT as CAT;
    /// The collar in the order in which the hook takes it apart: left, right, and the nape.
    pub const COLLAR: usize = CAT;
    pub const COLLARS: [usize; 3] = [COLLAR, COLLAR + 1, COLLAR + 2];
    pub const GEM: usize = CAT + 3;
    pub const HEART: usize = CAT + 4;
    /// Plates over the front paws, left and right. They crack when she parries.
    pub const PLATE: usize = CAT + 5;
    /// The garden over the shoulders and the one over the hips.
    pub const GARDEN: usize = CAT + 7;
    pub const COUNT: usize = CAT + 9;
}
use extra::{COLLAR, GARDEN, GEM, HEART, PLATE};

/// Places of the gem and the heart in the chest, and of the ring on the nape in the neck.
pub const GEM_AT: Vec3 = Vec3::new(0.0, -0.16, 1.02);
pub const HEART_AT: Vec3 = Vec3::new(0.0, -0.60, 0.12);
pub const RING_AT: Vec3 = Vec3::new(0.0, 0.62, 0.30);
/// The one on the left side of the collar.
pub const SIDE_RING_AT: Vec3 = Vec3::new(0.66, 0.04, 0.34);

/// What it is made of.
#[derive(Clone, Copy)]
pub struct Palette {
    pub stone: MatId,
    pub mosaic: MatId,
    pub gold: MatId,
    pub jet: MatId,
    /// Obsidian with an edge.
    pub glass: MatId,
    pub enamel: MatId,
    pub plant: MatId,
    pub water: MatId,
    plain: MatId,
    pub glow: [MatId; 2],
}
impl Palette {
    /// The one that stands for the others on a phone, where every draw counts, and those others. They only differ in their colours there.
    pub fn plain(&self) -> [MatId; 6] {
        [self.plain, self.stone, self.gold, self.jet, self.enamel, self.plant]
    }
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let grain = r.add_texture(gpu, &stone_texture());
        let tiles = r.add_texture(gpu, &mosaic_texture());
        let mut add = |base: Option<TexId>, shading: Shading, shade: Vec3, outline: f32| r.add_material(gpu, &Material { base, shade, shading, outline, ..Default::default() });
        let cool = vec3(0.60, 0.62, 0.84);
        Self {
            stone: add(Some(grain), Shading::Toon, cool, 0.0024),
            mosaic: add(Some(tiles), Shading::Toon, vec3(0.56, 0.62, 0.88), 0.0024),
            gold: add(None, Shading::Toon, vec3(0.86, 0.60, 0.46), 0.0018),
            jet: add(None, Shading::Toon, cool, 0.0),
            glass: add(None, Shading::Obsidian, cool, 0.0),
            enamel: add(None, Shading::Toon, vec3(0.80, 0.50, 0.60), 0.0),
            plant: add(None, Shading::Toon, vec3(0.56, 0.64, 0.70), 0.0016),
            plain: add(None, Shading::Toon, vec3(0.68, 0.62, 0.74), 0.0022),
            water: add(None, Shading::Toon, vec3(0.70, 0.88, 1.0), 0.0012),
            glow: [MINT, CRIMSON].map(|c| r.add_material(gpu, &Material { color: c.lerp(Vec3::ONE, 0.18).extend(1.0), emissive: c * 0.85, shading: Shading::Unlit, ..Default::default() })),
        }
    }
}

/// Small stones of every blue and green, cut to fit.
fn mosaic_texture() -> TextureData {
    const N: i32 = 14;
    texture(512, 512, true, |u, v| {
        let p = vec2(u, v) * N as f32;
        let cell = p.floor().as_ivec2();
        let (mut first, mut second, mut who, mut to) = (9.0f32, 9.0f32, 0u32, Vec2::ZERO);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = cell + glam::ivec2(dx, dy);
                let id = (c.y.rem_euclid(N) * N + c.x.rem_euclid(N)) as u32;
                let at = c.as_vec2() + vec2(0.5, 0.5) + vec2(hash(id * 3 + 1) - 0.5, hash(id * 3 + 2) - 0.5) * 0.62;
                let d = p.distance(at);
                if d < first {
                    (second, first, who, to) = (first, d, id, p - at);
                } else if d < second {
                    second = d;
                }
            }
        }
        let gap = second - first;
        let (pick, tone) = (hash(who * 7 + 5), 0.84 + 0.24 * hash(who * 7 + 6));
        let color = match pick {
            x if x < 0.48 => vec3(0.10, 0.66, 0.66),
            x if x < 0.70 => vec3(0.16, 0.76, 0.66),
            x if x < 0.84 => vec3(0.06, 0.47, 0.58),
            x if x < 0.95 => vec3(0.42, 0.86, 0.74),
            _ => vec3(0.05, 0.36, 0.34),
        };
        // Lit from one corner, as if every stone stood a little proud of the mortar.
        let rim = ((0.26 - gap) / 0.16).clamp(0.0, 1.0) * -to.normalize_or_zero().dot(vec2(0.6, -0.8)) * 0.24;
        let mortar = ((gap - 0.05) / 0.07).clamp(0.0, 1.0);
        let c = vec3(0.13, 0.19, 0.22).lerp(color * (tone + rim), mortar);
        c.min(Vec3::ONE).extend(1.0)
    })
}

// ---------- Shape ----------

/// The clay of each piece in the space of its joint, in the scale of the idol.
pub(super) fn clay(k: usize, b: &Build) -> Clay {
    let mut c = Clay::default();
    let (g, l) = (b.girth, b.leg);
    let r = |x: f32, y: f32, z: f32| vec3(x * g, y * g, z);
    match k {
        CHEST => {
            c.melt(0.24).ball(vec3(0.0, 0.03, -0.05), r(0.53, 0.63, 0.90)).ball(vec3(0.0, -0.08, 0.50), r(0.44, 0.50, 0.42)).ball(vec3(0.0, 0.43, 0.20), r(0.30, 0.28, 0.56));
            // Shoulder blades.
            c.melt(0.14).both(|c, s| {
                c.egg(vec3(0.33 * s, 0.24, 0.26), Quat::from_rotation_z(-0.24 * s) * Quat::from_rotation_x(0.30), r(0.20, 0.46, 0.30));
                c.egg(vec3(0.22 * s, -0.30, 0.66), Quat::IDENTITY, r(0.22, 0.26, 0.22));
            });
        }
        LOINS => {
            c.melt(0.2).ball(vec3(0.0, 0.05, 0.0), r(0.45, 0.50, 0.78)).ball(vec3(0.0, 0.36, 0.0), r(0.17, 0.18, 0.62));
        }
        HIPS => {
            c.melt(0.22).ball(vec3(0.0, 0.05, 0.05), r(0.42, 0.49, 0.66)).both(|c, s| {
                c.egg(vec3(0.20 * s, 0.05, -0.22), Quat::from_rotation_x(0.3), r(0.27, 0.45, 0.42));
            });
        }
        NECK => {
            c.melt(0.2).bone(vec3(0.0, -0.05, -0.22), vec3(0.0, 0.02, NECK_LONG - 0.02), 0.45 * g, 0.33 * g).ball(vec3(0.0, 0.20, 0.10), r(0.24, 0.26, 0.40));
        }
        HEAD => {
            c.melt(0.16).ball(vec3(0.0, 0.13, 0.20), vec3(0.37, 0.33, 0.40)).ball(vec3(0.0, 0.05, 0.60), vec3(0.205, 0.17, 0.32));
            c.both(|c, s| {
                // Cheekbones and the muscles that close the jaw.
                c.ball(vec3(0.25 * s, 0.0, 0.26), vec3(0.18, 0.24, 0.26));
            });
            c.melt(0.07).both(|c, s| {
                c.ball(vec3(0.105 * s, -0.035, 0.83), vec3(0.135, 0.115, 0.145));
                c.bone(vec3(0.07 * s, 0.30, 0.58), vec3(0.30 * s, 0.25, 0.40), 0.065, 0.075);
            });
            c.bone(vec3(0.0, 0.26, 0.46), vec3(0.0, 0.10, 0.90), 0.11, 0.075);
            c.melt(0.05).both(|c, s| {
                // Hollows of the eyes, and the ears.
                c.dig(vec3(0.20 * s, 0.155, 0.63), Quat::IDENTITY, vec3(0.11, 0.07, 0.09));
                c.egg(vec3(0.27 * s, 0.44, 0.10), Quat::from_rotation_z(-0.45 * s) * Quat::from_rotation_y(0.35 * s), vec3(0.145, 0.17, 0.075));
            });
            c.melt(0.03).both(|c, s| {
                c.dig(vec3(0.295 * s, 0.47, 0.18), Quat::from_rotation_z(-0.45 * s) * Quat::from_rotation_y(0.35 * s), vec3(0.085, 0.115, 0.07));
            });
            // The roof of the mouth.
            c.melt(0.04).dig(vec3(0.0, -0.24, 0.62), Quat::IDENTITY, vec3(0.20, 0.13, 0.42));
        }
        JAW => {
            c.melt(0.08).both(|c, s| {
                c.bone(vec3(0.19 * s, -0.04, 0.02), vec3(0.09 * s, -0.16, 0.50), 0.12, 0.085);
            });
            c.ball(vec3(0.0, -0.15, 0.50), vec3(0.135, 0.085, 0.13)).ball(vec3(0.0, -0.15, 0.24), vec3(0.17, 0.07, 0.30));
        }
        k if (TAIL..TAIL + TAILS).contains(&k) => {
            let n = k - TAIL;
            let (a, e) = ([0.155, 0.13, 0.12, 0.12][n], [0.13, 0.12, 0.12, 0.10][n]);
            c.bone(Vec3::Z * 0.02, vec3(0.0, 0.0, -TAIL_LONG[n]), a * g, e * g);
            if n == TAILS - 1 {
                c.melt(0.1).ball(vec3(0.0, 0.0, -TAIL_LONG[n] + 0.02), vec3(0.135, 0.135, 0.20) * g);
            }
        }
        k if k == UPPER || k == UPPER + 1 => {
            let s = cat::SIDES[k - UPPER];
            let e = -FRONT[0] * l;
            c.melt(0.16).bone(vec3(0.0, 0.06, 0.0), vec3(0.0, e * 0.55, 0.02), 0.27 * g, 0.20 * g).bone(vec3(0.0, e * 0.5, 0.0), vec3(0.0, e, 0.0), 0.19 * g, 0.16 * g);
            c.egg(vec3(0.05 * s, e * 0.38, -0.14), Quat::from_rotation_x(-0.15), vec3(0.16 * g, 0.33 * l, 0.17 * g));
            c.egg(vec3(0.07 * s, e * 0.16, 0.10), Quat::IDENTITY, vec3(0.18 * g, 0.27 * l, 0.18 * g));
        }
        k if k == FORE || k == FORE + 1 => {
            let e = -FRONT[1] * l;
            c.melt(0.14).bone(vec3(0.0, 0.0, 0.0), vec3(0.0, e, 0.0), 0.165 * g, 0.115 * g).egg(vec3(0.0, e * 0.28, 0.035), Quat::IDENTITY, vec3(0.175 * g, 0.28 * l, 0.17 * g));
            c.egg(vec3(0.0, e * 0.22, -0.07), Quat::IDENTITY, vec3(0.13 * g, 0.24 * l, 0.13 * g));
        }
        k if k == PAW || k == PAW + 1 => {
            let sole = -WRIST * l;
            c.melt(0.10).bone(Vec3::ZERO, vec3(0.0, sole + 0.13, 0.08), 0.13 * g, 0.13 * g);
            paw(&mut c, vec3(0.0, sole, 0.16), b.paw);
        }
        k if k == THIGH || k == THIGH + 1 => {
            let s = cat::SIDES[k - THIGH];
            let e = -HIND[0] * l;
            c.melt(0.18).bone(vec3(0.0, 0.04, 0.0), vec3(0.0, e * 0.6, 0.04), 0.30 * g, 0.22 * g).bone(vec3(0.0, e * 0.55, 0.03), vec3(0.0, e, 0.0), 0.20 * g, 0.165 * g);
            c.egg(vec3(0.05 * s, e * 0.34, -0.15), Quat::from_rotation_x(-0.12), vec3(0.19 * g, 0.42 * l, 0.25 * g));
            c.egg(vec3(0.07 * s, e * 0.30, 0.12), Quat::from_rotation_x(0.1), vec3(0.18 * g, 0.38 * l, 0.20 * g));
        }
        k if k == SHIN || k == SHIN + 1 => {
            let e = -HIND[1] * l;
            c.melt(0.14).bone(Vec3::ZERO, vec3(0.0, e, 0.0), 0.165 * g, 0.10 * g).egg(vec3(0.0, e * 0.30, -0.08), Quat::from_rotation_x(0.08), vec3(0.155 * g, 0.31 * l, 0.17 * g));
        }
        _ if k == FOOT || k == FOOT + 1 => {
            let to = -HOCK * l;
            c.melt(0.10).bone(Vec3::ZERO, to + vec3(0.0, 0.14, -0.06), 0.115 * g, 0.115 * g);
            paw(&mut c, to, b.paw * 0.94);
        }
        _ => {}
    }
    c
}

/// A broad paw with four round toes, standing on `sole`.
fn paw(c: &mut Clay, sole: Vec3, k: f32) {
    c.melt(0.09).ball(sole + vec3(0.0, 0.13, 0.02) * k, vec3(0.215, 0.135, 0.26) * k);
    c.melt(0.045);
    for (x, z, turn) in TOES {
        c.egg(sole + vec3(x, 0.095, z) * k, Quat::from_rotation_y(turn), vec3(0.078, 0.095, 0.145) * k);
    }
}
const TOES: [(f32, f32, f32); 4] = [(-0.17, 0.17, -0.25), (-0.06, 0.25, -0.08), (0.06, 0.25, 0.08), (0.17, 0.17, 0.25)];

// ---------- Finish ----------

struct Carver<'a> {
    p: &'a Palette,
    /// Size of the net and of the ornaments; the cubs are made of less.
    cell: f32,
    rich: bool,
}

impl Carver<'_> {
    /// A spot of the coat: orange enamel within petals of obsidian.
    fn rosette(&self, s: &mut Statue, c: &Clay, at: Vec3, up: Vec3, r: f32, seed: u32) {
        let h = |n: u32| hash(seed.wrapping_mul(17).wrapping_add(n));
        let at = c.land(at);
        if !self.rich {
            s.stud(c, at, up, &oval(r * 0.62, r * 0.50, 9, 0.0, seed), 0.030, self.p.jet, JET);
            return s.stud(c, at, up, &oval(r * 0.34, r * 0.27, 8, 0.0, seed + 1), 0.046, self.p.enamel, ENAMEL);
        }
        s.stud(c, at, up, &oval(r * 0.44, r * 0.36, 12, 0.0, seed), 0.030, self.p.enamel, ENAMEL.lerp(vec3(1.0, 0.62, 0.16), h(1) * 0.5));
        let n = c.normal(at);
        let y = (up - n * up.dot(n)).normalize_or(n.any_orthonormal_vector());
        let x = y.cross(n);
        let petals = if r > 0.17 { 6 } else { 5 };
        let start = h(2) * TAU;
        for k in 0..petals {
            let a = start + (k as f32 + 0.16 * (h(k + 5) - 0.5)) / petals as f32 * TAU;
            let out = x * a.sin() + y * a.cos();
            let wide = TAU / petals as f32 * r * 0.36;
            s.stud(c, at + out * r * 0.80, out, &oval(wide, r * 0.17, 10, 0.55, seed + k), 0.024, self.p.jet, JET);
        }
    }
    fn spot(&self, s: &mut Statue, c: &Clay, at: Vec3, up: Vec3, r: f32, seed: u32) {
        s.stud(c, at, up, &oval(r, r * (0.66 + 0.25 * hash(seed)), if self.rich { 10 } else { 7 }, 0.0, seed), 0.022, self.p.jet, JET);
    }
    fn band(&self, s: &mut Statue, c: &Clay, at: Vec3, axis: Vec3, width: f32) {
        s.girdle(c, at, axis, if self.rich { 30 } else { 14 }, width, width * 0.42, self.p.gold, GILT);
    }
    /// Mosaic above a line, pale stone below.
    fn coat(&self, s: &mut Statue, c: &Clay, edge: impl Fn(Vec3) -> f32) {
        let p = *self.p;
        s.skin(c, self.cell, 1.05, |at, n| {
            if edge(at) > 0.0 { (p.mosaic, Vec3::splat(0.90 + 0.10 * n.y)) } else { (p.stone, PALE.lerp(WARM, (0.25 - 0.5 * n.y).clamp(0.0, 0.6))) }
        });
    }
    /// Line of gold between the two, on both sides of the trunk.
    fn seam(&self, s: &mut Statue, c: &Clay, line: impl Fn(f32) -> f32, from: f32, to: f32) {
        let steps = if self.rich { 26 } else { 9 };
        for side in cat::SIDES {
            let path: Vec<Vec3> = (0..=steps).map(|k| {
                let z = from + (to - from) * k as f32 / steps as f32;
                c.cast(vec3(0.0, line(z), z), Vec3::X * side)
            }).collect();
            s.ridge(c, &path, 0.050, 0.026, false, self.p.gold, GILT);
        }
    }
    /// Rosettes around a trunk in staggered rows: places along Z, and angles from the top.
    fn spotted(&self, s: &mut Statue, c: &Clay, rows: &[(f32, f32, &[f32])], r: f32, seed: u32) {
        for (i, (z, y, angles)) in rows.iter().enumerate() {
            for (k, a) in angles.iter().enumerate() {
                for side in if *a == 0.0 { &cat::SIDES[..1] } else { &cat::SIDES[..] } {
                    let id = seed + (i * 20 + k * 2) as u32 + u32::from(*side < 0.0);
                    let j = vec3(0.0, hash(id * 3) - 0.5, hash(id * 3 + 1) - 0.5) * 0.07;
                    let at = c.cast(vec3(0.0, *y, *z), vec3(a.sin() * side, a.cos(), 0.0)) + j;
                    self.rosette(s, c, at, Vec3::Z, r * (0.9 + 0.22 * hash(id + 400)), id);
                }
            }
        }
    }

    fn piece(&self, k: usize, b: &Build) -> Statue {
        let p = *self.p;
        let c = clay(k, b);
        let mut s = Statue::default();
        let fine = if self.rich { 1.0 } else { 0.8 };
        match k {
            CHEST => {
                let line = |z: f32| -0.27 + 0.10 * (z * 4.2).sin();
                self.coat(&mut s, &c, |q| q.y - line(q.z));
                self.seam(&mut s, &c, line, -0.72, 0.62);
                let rows: &[(f32, f32, &[f32])] = &[(-0.56, 0.05, &[0.42, 1.12]), (-0.24, 0.05, &[0.86, 1.52]), (0.10, 0.1, &[0.50, 1.16]), (0.40, 0.1, &[0.88])];
                self.spotted(&mut s, &c, rows, 0.205, 100);
                // A row of jade down the spine.
                for n in 0..if self.rich { 8 } else { 3 } {
                    let z = -0.66 + n as f32 * if self.rich { 0.15 } else { 0.4 };
                    s.stud(&c, c.cast(Vec3::Z * z, Vec3::Y), Vec3::Z, &oval(0.052, 0.062, 8, 0.0, n), 0.045, p.gold, GILT);
                }
            }
            LOINS => {
                let line = |z: f32| -0.16 + 0.07 * (z * 4.2 + 1.0).sin();
                self.coat(&mut s, &c, |q| q.y - line(q.z));
                self.seam(&mut s, &c, line, -0.62, 0.62);
                let rows: &[(f32, f32, &[f32])] = &[(-0.34, 0.05, &[0.52, 1.20]), (0.0, 0.05, &[0.90]), (0.33, 0.05, &[0.46, 1.16])];
                self.spotted(&mut s, &c, rows, 0.19, 200);
            }
            HIPS => {
                let line = |z: f32| -0.20 + 0.06 * (z * 4.0).sin();
                self.coat(&mut s, &c, |q| q.y - line(q.z));
                let rows: &[(f32, f32, &[f32])] = &[(0.34, 0.05, &[0.80]), (0.02, 0.05, &[0.42, 1.10]), (-0.32, 0.05, &[0.62])];
                self.spotted(&mut s, &c, rows, 0.19, 300);
                self.band(&mut s, &c, cat::TAIL_AT + vec3(0.0, -0.06, 0.13), vec3(0.0, 0.55, -1.0), 0.07);
            }
            NECK => {
                self.coat(&mut s, &c, |q| q.y + 0.17);
                let rows: &[(f32, f32, &[f32])] = &[(0.02, 0.0, &[0.95]), (0.44, 0.0, &[0.48, 1.30])];
                self.spotted(&mut s, &c, rows, 0.125, 400);
            }
            HEAD => s = self.head(&c),
            JAW => {
                s.skin(&c, self.cell * 0.55, 0.9, |q, n| if n.y > 0.35 && q.y > -0.17 { (p.stone, vec3(0.62, 0.16, 0.18)) } else { (p.stone, PALE) });
                let mut f = Forge::default();
                f.pair(fang(0.17, 0.038), at(0.085, -0.10, 0.545) * turn(8.0, 0.0, 6.0), 0.004, tooth());
                for n in 0..4 {
                    f.pair(fang(0.055, 0.022), at(0.125 + n as f32 * 0.012, -0.10, 0.44 - n as f32 * 0.075), 0.002, tooth());
                }
                for n in [-0.045, -0.015, 0.015, 0.045] {
                    f.lit(fang(0.05, 0.016), at(n, -0.10, 0.585), 0.002, tooth());
                }
                s.add(&f.build(p.stone, p.glow[0]));
                // Plaited beard of gold.
                s.stud(&c, vec3(0.0, -0.25, 0.52), Vec3::Z, &oval(0.06, 0.075, 10, 0.0, 3), 0.045, p.gold, GILT);
            }
            k if (TAIL..TAIL + TAILS).contains(&k) => {
                let n = k - TAIL;
                let long = TAIL_LONG[n];
                let tip = n == TAILS - 1;
                s.skin(&c, self.cell * 0.72, 1.05, |q, m| {
                    if tip && q.z < -0.30 { (p.jet, JET) } else if m.y < -0.55 { (p.stone, PALE) } else { (p.mosaic, Vec3::splat(0.97)) }
                });
                self.band(&mut s, &c, Vec3::Z * -0.05, Vec3::Z, 0.075);
                if self.rich {
                    self.band(&mut s, &c, Vec3::Z * (0.045 - long * if tip { 0.58 } else { 1.0 }), Vec3::Z, 0.045);
                }
                for i in 0..3 {
                    for side in cat::SIDES {
                        let z = -long * (0.24 + 0.2 * i as f32);
                        if !tip || i == 0 {
                            self.spot(&mut s, &c, c.cast(Vec3::Z * z, vec3(side * 0.9, 0.55 - 0.3 * (i % 2) as f32, 0.0)), Vec3::Z, 0.062, (n * 9 + i) as u32);
                        }
                    }
                }
            }
            _ => self.limb(&mut s, &c, k, b, fine),
        }
        let scale = b.size * if matches!(k, HEAD | JAW) { b.head } else { 1.0 };
        s.scaled(scale)
    }

    fn limb(&self, s: &mut Statue, c: &Clay, k: usize, b: &Build, fine: f32) {
        let p = *self.p;
        let (base, kind) = match k {
            k if k < FORE => (UPPER, 0),
            k if k < PAW => (FORE, 1),
            k if k < THIGH => (PAW, 2),
            k if k < SHIN => (THIGH, 0),
            k if k < FOOT => (SHIN, 1),
            _ => (FOOT, 2),
        };
        let side = cat::SIDES[k - base];
        let front = k < THIGH;
        let long = b.leg * match base { UPPER => FRONT[0], FORE => FRONT[1], THIGH => HIND[0], _ => HIND[1] };
        let ball = |s: &mut Statue, at: Vec3, r: f32| {
            let mut c = Clay::default();
            c.ball(at, Vec3::splat(r));
            s.skin(&c, self.cell * 0.9, 1.0, |_, n| (p.gold, GILT * (0.90 + 0.12 * n.y)));
        };
        match kind {
            // Shoulder and thigh: the coat goes on, pale within.
            0 => {
                self.coat(s, c, |q| q.x * side + 0.11);
                let r = if front { 0.165 } else { 0.18 };
                let spots: &[(f32, f32)] = if front { &[(0.02, 0.35), (0.40, -0.25), (0.42, 0.75)] } else { &[(0.05, 0.45), (0.30, -0.35), (0.52, 0.45)] };
                for (i, (y, a)) in spots.iter().enumerate() {
                    let at = c.cast(vec3(0.0, -long * y, 0.0), vec3(a.cos() * side, 0.0, a.sin()));
                    self.rosette(s, c, at, Vec3::Y, r * (1.0 - 0.12 * i as f32), (k * 31 + i) as u32);
                }
                self.band(s, c, vec3(0.0, -long * 0.90, 0.0), Vec3::Y, 0.085);
                ball(s, vec3(0.0, -long, 0.0), if front { 0.172 } else { 0.178 } * b.girth);
            }
            1 => {
                self.coat(s, c, |q| q.x * side + 0.07);
                for i in 0..if self.rich { 7 } else { 3 } {
                    let u = (i as f32 + 0.6) / 7.0 / fine;
                    let a = 0.9 * if i % 2 == 0 { 1.0 } else { -0.6 } + 0.2 * (hash((k * 7 + i) as u32) - 0.5);
                    self.spot(s, c, c.cast(vec3(0.0, -long * (0.14 + 0.68 * u), 0.0), vec3(a.cos() * side, 0.0, a.sin())), Vec3::Y, 0.075 - 0.02 * u, (k * 13 + i) as u32);
                }
                self.band(s, c, vec3(0.0, -long * 0.13, 0.0), Vec3::Y, 0.07);
                if self.rich {
                    // Bracelets: gold, coral, gold.
                    self.band(s, c, vec3(0.0, -long * 0.80, 0.0), Vec3::Y, 0.05);
                    s.girdle(c, vec3(0.0, -long * 0.855, 0.0), Vec3::Y, 24, 0.055, 0.03, p.enamel, CORAL);
                }
                self.band(s, c, vec3(0.0, -long * 0.91, 0.0), Vec3::Y, 0.05);
                ball(s, vec3(0.0, -long, 0.0), if front { 0.132 } else { 0.122 } * b.girth);
            }
            _ => {
                let sole = if front { vec3(0.0, -WRIST * b.leg, 0.16) } else { -HOCK * b.leg };
                let size = if front { b.paw } else { b.paw * 0.94 };
                s.skin(c, self.cell * 0.72, 1.05, |q, n| {
                    let out = q - sole;
                    if out.y > 0.17 * size && n.y > -0.2 { (p.mosaic, Vec3::splat(0.96)) } else { (p.stone, PALE.lerp(WARM, (0.3 - out.y * 2.0).clamp(0.0, 0.5))) }
                });
                let mut f = Forge::default();
                for (x, z, a) in TOES {
                    let claw = Solid::blade(&[(-0.05, -0.030, 0.030, 0.021), (0.05, -0.030, 0.034, 0.019), (0.13, -0.052, 0.008, 0.012), (0.185, -0.085, -0.070, 0.004)]);
                    let m = Mat4::from_translation(sole + vec3(x, 0.10, z + 0.11) * size) * Mat4::from_rotation_y(a) * turn(104.0, 0.0, 0.0) * Mat4::from_scale(Vec3::splat(size));
                    f.lit(claw, m, 0.004, Paint::new(0.16, 0.17, 0.22).clean());
                }
                s.add(&f.build(p.stone, p.glow[0]));
                if self.rich {
                    for (x, z, _) in TOES {
                        s.stud(c, sole + vec3(x * 0.95, 0.24, z - 0.05) * size, Vec3::Z, &oval(0.030, 0.038, 8, 0.0, 1), 0.014, p.jet, JET);
                    }
                }
            }
        }
    }

    fn head(&self, c: &Clay) -> Statue {
        let p = *self.p;
        let mut s = Statue::default();
        // The mask: pale around mouth and eyes, mosaic above, dark within the ears.
        let pale = |q: Vec3| {
            let muzzle = (q.z - 0.62) * 2.2 - (q.y - 0.02) * 1.9;
            let cheek = -0.03 - q.y + 0.25 * (q.z - 0.2);
            muzzle.max(cheek)
        };
        s.skin(c, self.cell * 0.5, 0.80, |q, n| {
            if n.y < -0.25 && q.y < -0.08 && q.x.abs() < 0.17 && q.z > 0.2 { return (p.stone, vec3(0.50, 0.12, 0.15)) }
            if q.y > 0.37 && n.z > 0.35 && q.x.abs() > 0.2 { return (p.stone, vec3(0.93, 0.55, 0.45)) }
            if pale(q) > 0.0 { (p.stone, PALE) } else { (p.mosaic, Vec3::splat(0.98)) }
        });
        // Nose of obsidian with a bar of gold through it.
        let nose = [vec2(-0.085, 0.035), vec2(-0.045, 0.060), vec2(0.045, 0.060), vec2(0.085, 0.035), vec2(0.060, -0.020), vec2(0.018, -0.055), vec2(-0.018, -0.055), vec2(-0.060, -0.020)];
        s.stud(c, vec3(0.0, 0.085, 0.975), Vec3::Y, &nose, 0.035, p.jet, JET);
        let arch = |v: Vec3| c.land(v);
        for side in cat::SIDES {
            let m = |x: f32, y: f32, z: f32| vec3(x * side, y, z);
            // Brow that rolls up into a scroll, and the line from the eye to the mouth.
            let brow = curve(&[m(0.045, 0.20, 0.72), m(0.10, 0.285, 0.64), m(0.22, 0.30, 0.55), m(0.335, 0.235, 0.44), m(0.375, 0.14, 0.38), m(0.345, 0.075, 0.42), m(0.305, 0.105, 0.47)].map(arch), 5, false);
            s.ridge(c, &brow, 0.052, 0.030, false, p.gold, GILT);
            let tear = curve(&[m(0.115, 0.12, 0.74), m(0.150, 0.045, 0.76), m(0.215, -0.02, 0.70), m(0.29, -0.06, 0.56), m(0.33, -0.03, 0.40)].map(arch), 4, false);
            s.ridge(c, &tear, 0.040, 0.018, false, p.jet, JET);
            // Spots of the cheek and of the whiskers.
            for (i, (x, y, z, r)) in [(0.37, 0.22, 0.24, 0.05), (0.40, 0.02, 0.24, 0.055), (0.36, -0.13, 0.30, 0.045), (0.24, 0.39, 0.34, 0.040)].into_iter().enumerate() {
                self.spot(&mut s, c, m(x, y, z), Vec3::Z, r, i as u32 + 70);
            }
            if self.rich {
                for (x, y, z) in [(0.150, 0.015, 0.945), (0.195, -0.02, 0.89), (0.215, 0.025, 0.855), (0.235, -0.045, 0.83)] {
                    s.stud(c, m(x, y, z), Vec3::Y, &oval(0.013, 0.013, 6, 0.0, 1), 0.010, p.jet, JET);
                }
            }
            // Rim of the ear.
            let tilt = Quat::from_rotation_z(-0.45 * side) * Quat::from_rotation_y(0.35 * side);
            let rim: Vec<Vec3> = (0..11).map(|k| {
                let a = -1.9 + 3.8 * k as f32 / 10.0;
                c.land(m(0.27, 0.44, 0.10) + tilt * vec3(a.sin() * 0.135, a.cos() * 0.16, 0.055))
            }).collect();
            s.ridge(c, &rim, 0.040, 0.022, false, p.gold, GILT);
        }
        // The sun on its forehead: jade in gold, with rays.
        let brow = c.cast(vec3(0.0, 0.18, 0.25), vec3(0.0, 0.80, 0.55));
        s.stud(c, brow, Vec3::Z, &oval(0.085, 0.085, 14, 0.0, 5), 0.024, p.gold, GILT);
        s.stud(c, brow, Vec3::Z, &oval(0.052, 0.052, 12, 0.0, 6), 0.046, p.enamel, CORAL);
        for k in 0..if self.rich { 8 } else { 4 } {
            let a = k as f32 / if self.rich { 8.0 } else { 4.0 } * TAU + 0.39;
            let out = vec3(a.sin(), a.cos() * -0.45, a.cos() * 0.9);
            s.stud(c, brow + out * 0.135, out, &[vec2(-0.024, -0.035), vec2(0.024, -0.035), vec2(0.0, 0.048)], 0.018, p.gold, GILT);
        }
        let mut f = Forge::default();
        f.pair(fang(0.235, 0.046), at(0.098, -0.085, 0.885) * turn(188.0, 0.0, -5.0), 0.005, tooth());
        for n in 0..4 {
            f.pair(fang(0.06, 0.024), at(0.150 + n as f32 * 0.008, -0.095, 0.76 - n as f32 * 0.075) * turn(180.0, 0.0, 0.0), 0.002, tooth());
        }
        for n in [-0.045, -0.015, 0.015, 0.045] {
            f.lit(fang(0.05, 0.016), at(n, -0.095, 0.915) * turn(180.0, 0.0, 0.0), 0.002, tooth());
        }
        s.add(&f.build(p.stone, p.glow[0]));
        for side in cat::SIDES {
            let eye = vec3(0.195 * side, 0.158, 0.655);
            let out = Quat::from_rotation_y(0.50 * side) * Quat::from_rotation_x(-0.12);
            // Almond of gold around the light, with a slit of obsidian.
            let almond: Vec<Vec3> = (0..16).map(|k| {
                let a = k as f32 / 16.0 * TAU;
                eye + out * vec3(a.cos() * 0.098, a.sin() * 0.060 * (1.0 - 0.35 * a.cos().abs()) + 0.022 * a.cos() * side, -0.012)
            }).collect();
            let hoop: Vec<(Vec3, f32)> = almond.iter().chain(&almond[..1]).map(|q| (*q, 0.018)).collect();
            s.tube(&hoop, 6, p.gold, |_, _| GILT);
            let mut f = Forge::default();
            let m = Mat4::from_rotation_translation(out, eye);
            f.glow(Solid::gem(12, 0.062, 0.034, 0.03), m * Mat4::from_scale(vec3(1.42, 0.86, 1.0)) * turn(90.0, 0.0, 0.0), 0.008);
            f.lit(Solid::gem(6, 0.012, 0.045, 0.045), m * at(0.0, 0.0, 0.036), 0.002, Paint::new(0.05, 0.07, 0.10).clean());
            s.add(&f.build(p.stone, p.glow[0]));
        }
        s
    }
}

pub(super) fn tooth() -> Paint {
    Paint::new(BONE.x, BONE.y, BONE.z).clean()
}
/// Curved tooth that grows up along +Y and leans towards -Z.
pub(super) fn fang(long: f32, r: f32) -> Solid {
    let rings: Vec<Vec<Vec3>> = [(-0.15f32, 1.0f32), (0.25, 0.92), (0.6, 0.62), (0.85, 0.32), (1.0, 0.06)].iter().map(|(u, k)| {
        (0..7).map(|i| {
            let a = i as f32 / 7.0 * TAU;
            vec3(a.sin() * r * k, u * long, a.cos() * r * k - u * u * long * 0.22)
        }).collect()
    }).collect();
    Solid::tube(&rings, false)
}

// ---------- Ornaments of the idol ----------

/// Where the collar lies on the neck: middle, axis and the angles between which each of its parts runs, 0 on the nape and positive to the left.
const COLLAR_AT: Vec3 = Vec3::new(0.0, 0.03, 0.30);
const COLLAR_TILT: Vec3 = Vec3::new(0.0, 0.30, 1.0);
fn collar_span(part: usize) -> (f32, f32) {
    [(0.92, PI), (-PI, -0.92), (-0.92, 0.92)][part]
}
fn around_neck(a: f32) -> Vec3 {
    Vec3::X * a.sin() + COLLAR_TILT.normalize().cross(Vec3::X) * a.cos()
}

/// One of the three parts of the collar: left, right, nape.
fn collar(p: &Palette, part: usize) -> Statue {
    let mut s = Statue::default();
    let neck = clay(NECK, &cat::IDOL);
    let (c, tilt) = (COLLAR_AT, COLLAR_TILT);
    let (from, to) = collar_span(part);
    let band = |s: &mut Statue, c: Vec3, width: f32, lift: f32, mat: MatId, color: Vec3| {
        let steps = ((to - from) * 7.0) as usize;
        let path: Vec<Vec3> = (0..=steps).map(|k| neck.cast(c, around_neck(from + 0.012 + (to - from - 0.024) * k as f32 / steps as f32))).collect();
        s.ridge(&neck, &path, width, lift, false, mat, color);
    };
    band(&mut s, c, 0.17, 0.085, p.gold, GILT);
    band(&mut s, c + tilt * 0.10, 0.060, 0.060, p.enamel, CORAL);
    band(&mut s, c - tilt * 0.10, 0.060, 0.060, p.enamel, vec3(0.12, 0.62, 0.62));
    // Clasps where the parts meet, each with its rivet.
    for a in [from, to] {
        let inwards = if a == from { 0.10 } else { -0.10 };
        let out = around_neck(a + inwards);
        let at = neck.cast(c, out);
        let mut clasp = Clay::default();
        clasp.melt(0.03).egg(at + out * 0.05, Quat::from_rotation_arc(Vec3::Z, tilt.normalize()), vec3(0.075, 0.075, 0.15));
        s.skin(&clasp, 0.034, 1.0, |_, n| (p.gold, GILT * (0.86 + 0.12 * n.y)));
        let mut rivet = Clay::default();
        rivet.ball(at + out * 0.125, Vec3::splat(0.040));
        s.skin(&rivet, 0.024, 1.0, |_, _| (p.enamel, CORAL));
    }
    // Beads of jade and little bells all around the front.
    for k in 0..14 {
        let a = PI - (k as f32 - 6.5) / 13.0 * 3.6;
        let a = if a > PI { a - TAU } else { a };
        if !(from..to).contains(&a) {
            continue;
        }
        let out = around_neck(a);
        let at = neck.cast(c - tilt * 0.17, out) + out * 0.045;
        let mut bead = Clay::default();
        bead.ball(at, Vec3::splat(0.055));
        let jade = k % 2 == 0;
        s.skin(&bead, 0.032, 1.0, |_, _| if jade { (p.plant, vec3(0.24, 0.72, 0.50)) } else { (p.gold, GILT) });
    }
    // The ring for the chain that it has not worn for a thousand years.
    let (ring, out) = match part {
        2 => (RING_AT, Vec3::Y),
        k => (SIDE_RING_AT * vec3(cat::SIDES[k], 1.0, 1.0), Vec3::X * cat::SIDES[k]),
    };
    let base = ring - out * 0.20;
    let along = if part == 2 { Vec3::X } else { Vec3::Y };
    let hoop: Vec<(Vec3, f32)> = (0..=28).map(|k| {
        let a = k as f32 / 28.0 * TAU;
        (base + along * a.sin() * 0.235 + out * (0.215 - a.cos() * 0.235), 0.046)
    }).collect();
    s.tube(&hoop, 10, p.gold, |_, up| GILT * (0.93 + 0.1 * up));
    let mut knot = Clay::default();
    knot.melt(0.05).egg(base - out * 0.03, Quat::from_rotation_arc(Vec3::Y, out), vec3(0.13, 0.085, 0.13));
    s.skin(&knot, 0.03, 1.0, |_, n| (p.gold, GILT * (0.9 + 0.1 * n.y)));
    s
}

/// The stone under a part of the collar: dark, cracked, with the light of the well in the cracks and the stumps of the clasps.
fn scar(p: &Palette, part: usize) -> Statue {
    let mut s = Statue::default();
    let neck = clay(NECK, &cat::IDOL);
    let (c, tilt) = (COLLAR_AT, COLLAR_TILT);
    let (from, to) = collar_span(part);
    let at = |along: f32, a: f32| neck.cast(c + tilt * along, around_neck(a));
    let steps = ((to - from) * 7.0) as usize;
    let path: Vec<Vec3> = (0..=steps).map(|k| at(0.0, from + (to - from) * k as f32 / steps as f32)).collect();
    s.ridge(&neck, &path, 0.30, 0.012, false, p.jet, JET);
    // Cracks run along it and branch into the mosaic.
    let h = |n: u32| hash(part as u32 * 211 + n);
    let crooked: Vec<Vec3> = (0..=steps * 2).map(|k| at((h(k as u32) - 0.5) * 0.13, from + (to - from) * k as f32 / (steps * 2) as f32)).collect();
    s.ridge(&neck, &crooked, 0.050, 0.026, false, p.glow[0], Vec3::ONE);
    for n in 0..(steps / 2) as u32 {
        let a = from + (to - from) * (n as f32 + 0.5) / (steps / 2) as f32;
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let branch: Vec<Vec3> = (0..4).map(|k| at(side * (0.02 + 0.085 * k as f32), a + (h(n * 9 + k + 60) - 0.5) * 0.20)).collect();
        s.ridge(&neck, &branch, 0.034, 0.022, false, p.glow[0], Vec3::ONE);
    }
    // Torn gold at both ends.
    for (a, side) in [(from, 1.0), (to, -1.0)] {
        for n in 0..3 {
            let root = at((n as f32 - 1.0) * 0.065, a + side * 0.02);
            let out = neck.normal(root);
            let lean = (out * 1.2 + around_neck(a + side * 1.57) * 0.9).normalize();
            let tip = root + lean * (0.10 + 0.07 * h(n + 90));
            let mut shard = Clay::default();
            shard.melt(0.02).bone(root, tip, 0.040, 0.008);
            s.skin(&shard, 0.030, 1.0, |_, _| (p.gold, GILT * 0.86));
        }
    }
    s
}

/// Jewel of light in a gold sun, facing +Z.
fn jewel(p: &Palette, r: f32, rays: usize, glow: MatId) -> Statue {
    let mut s = Statue::default();
    let mut plate = Clay::default();
    plate.ball(Vec3::Z * -0.05, vec3(r * 1.42, r * 1.42, r * 0.42));
    s.skin(&plate, r * 0.16, 1.0, |q, _| (p.gold, GILT * if q.truncate().length() > r * 1.2 { 1.0 } else { 0.62 }));
    for k in 0..rays {
        let a = k as f32 / rays as f32 * TAU;
        let out = vec3(a.sin(), a.cos(), 0.0);
        let side = vec3(a.cos(), -a.sin(), 0.0);
        let long = r * if k % 2 == 0 { 2.15 } else { 1.85 };
        let wide = r * if k % 2 == 0 { 0.26 } else { 0.18 };
        let mut ray = Clay::default();
        ray.melt(0.02).bone(out * r * 1.15 + Vec3::Z * 0.02, out * long - Vec3::Z * 0.05, wide * 0.62, wide * 0.16);
        s.skin(&ray, r * 0.11, 1.0, |q, _| (if k % 2 == 0 { p.gold } else { p.enamel }, if k % 2 == 0 { GILT } else { CORAL } * (0.95 + 0.1 * side.dot(q).signum())));
    }
    let bead: Vec<(Vec3, f32)> = (0..=24).map(|k| {
        let a = k as f32 / 24.0 * TAU;
        (vec3(a.sin() * r * 1.05, a.cos() * r * 1.05, r * 0.28), r * 0.11)
    }).collect();
    s.tube(&bead, 7, p.enamel, |_, _| vec3(0.10, 0.52, 0.55));
    let mut f = Forge::default();
    f.glow(Solid::gem(12, r * 0.95, r * 0.62, r * 0.2), at(0.0, 0.0, r * 0.18) * turn(90.0, 0.0, 0.0), r * 0.07);
    s.add(&f.build(p.stone, glow));
    s
}

/// Armour of carved stone over the back of a front paw.
fn plate(p: &Palette, side: f32) -> Statue {
    let mut s = Statue::default();
    let mut c = Clay::default();
    let sole = vec3(0.0, -WRIST, 0.16);
    c.melt(0.06).egg(sole + vec3(0.0, 0.235, 0.02), Quat::from_rotation_x(0.30), vec3(0.235, 0.075, 0.27));
    c.egg(sole + vec3(0.0, 0.38, -0.10), Quat::from_rotation_x(1.05), vec3(0.17, 0.06, 0.20));
    s.skin(&c, 0.036, 0.7, |_, n| (p.stone, vec3(0.97, 0.60, 0.33) * (0.9 + 0.12 * n.y)));
    let face = sole + vec3(0.0, 0.34, 0.06);
    s.stud(&c, face, Vec3::Z, &oval(0.085, 0.085, 14, 0.0, 8), 0.022, p.gold, GILT);
    s.stud(&c, face, Vec3::Z, &oval(0.050, 0.050, 12, 0.0, 9), 0.042, p.enamel, vec3(0.08, 0.60, 0.62));
    let edge: Vec<Vec3> = (0..26).map(|k| {
        let a = k as f32 / 26.0 * TAU;
        c.land(sole + vec3(a.sin() * 0.205, 0.29 - 0.10 * a.cos(), 0.02 + a.cos() * 0.235))
    }).collect();
    s.ridge(&c, &edge, 0.045, 0.022, true, p.gold, GILT);
    for k in [-1.0f32, 1.0] {
        let scroll = curve(&[vec3(0.06 * k, 0.36, 0.16), vec3(0.13 * k, 0.32, 0.12), vec3(0.15 * k, 0.33, 0.0), vec3(0.09 * k, 0.37, -0.03)].map(|v| c.land(sole + v)), 4, false);
        s.ridge(&c, &scroll, 0.026, 0.016, false, p.jet, JET * (1.0 + 0.05 * side));
    }
    s
}

/// Roots that hold on to the clay, moss, ferns and orchids.
fn garden(p: &Palette, c: &Clay, hips: bool) -> Statue {
    let mut s = Statue::default();
    let salt = if hips { 900 } else { 500 };
    let h = |n: u32| hash(salt + n);
    // Moss cushions first: everything else grows out of them.
    let crest = |z: f32, a: f32| c.cast(vec3(0.0, 0.05, z), vec3(a.sin(), a.cos(), 0.0));
    let spots = if hips { 7 } else { 13 };
    for k in 0..spots {
        let (z, a) = if hips { (0.42 - 0.72 * h(k), (h(k + 20) - 0.5) * 1.3) } else { (0.52 - 1.15 * h(k), (h(k + 20) - 0.5) * 1.5) };
        let r = 0.10 + 0.12 * h(k + 40);
        s.stud(c, crest(z, a), Vec3::Z, &oval(r * 1.15, r, 11, 0.0, k), 0.05 + 0.03 * h(k + 60), p.plant, vec3(0.36, 0.58, 0.20).lerp(vec3(0.50, 0.68, 0.26), h(k + 80)));
    }
    let bark = |u: f32, up: f32| BARK.lerp(vec3(0.66, 0.48, 0.32), 0.5 + 0.5 * up) * (1.0 - 0.15 * u);
    for k in 0..if hips { 5 } else { 9 } {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let z0 = if hips { 0.30 - 0.16 * k as f32 } else { 0.50 - 0.13 * k as f32 };
        let reach = 1.0 + 0.9 * h(k * 3 + 100);
        let points: Vec<Vec3> = (0..7).map(|n| {
            let u = n as f32 / 6.0;
            let a = side * (-0.35 + (reach + 0.35) * u);
            let z = z0 + (h(k * 3 + 101) - 0.5) * 0.8 * u + 0.09 * (u * 7.0 + k as f32).sin();
            crest(z, a)
        }).collect();
        let path = curve(&points, 4, false);
        let count = path.len();
        let fat = 0.050 + 0.028 * h(k * 3 + 102);
        let tube: Vec<(Vec3, f32)> = path.iter().enumerate().map(|(i, q)| {
            let u = i as f32 / (count - 1) as f32;
            let r = fat * (1.0 - 0.80 * u);
            // Arches off the stone here and there.
            let off = r * 0.55 + 0.05 * (u * 9.0 + k as f32 * 2.0).sin().max(0.0);
            (*q + c.normal(*q) * off, r)
        }).collect();
        s.tube(&tube, 7, p.plant, bark);
    }
    // Ferns.
    for k in 0..if hips { 3 } else { 6 } {
        let at = crest(if hips { 0.25 - 0.3 * k as f32 } else { 0.45 - 0.20 * k as f32 }, (h(k + 200) - 0.5) * 1.2);
        for n in 0..6 {
            let a = n as f32 / 6.0 * TAU + h(k * 7 + n);
            let rot = Quat::from_rotation_y(a) * Quat::from_rotation_x(-0.95);
            let shade = 0.85 + 0.3 * h(k * 11 + n + 300);
            s.petal(Joint::new(at, rot), 0.38 + 0.22 * h(k + n + 320), 0.055, -1.3, 0.35, p.plant, |u, v| LEAF.lerp(vec3(0.58, 0.80, 0.28), u) * shade * (1.0 - 0.15 * v.abs()));
        }
    }
    // Orchids on bent stems.
    let colors = [vec3(0.98, 0.45, 0.72), vec3(1.0, 0.93, 0.95), vec3(0.78, 0.40, 0.92), vec3(1.0, 0.72, 0.30)];
    for k in 0..if hips { 6 } else { 13 } {
        let (z, a) = if hips { (0.36 - 0.66 * h(k + 400), (h(k + 420) - 0.5) * 1.5) } else { (0.56 - 1.15 * h(k + 400), (h(k + 420) - 0.5) * 1.9) };
        let foot = crest(z, a);
        let out = (c.normal(foot) + vec3(h(k + 440) - 0.5, 0.45, h(k + 460) - 0.5) * 0.9).normalize();
        let long = 0.20 + 0.22 * h(k + 480);
        let droop = vec3(out.x * 0.5, -0.15, out.z * 0.5) * long;
        let stem: Vec<(Vec3, f32)> = (0..6).map(|i| {
            let u = i as f32 / 5.0;
            (foot + out * long * u + droop * u * u, 0.012)
        }).collect();
        s.tube(&stem, 5, p.plant, |_, _| vec3(0.42, 0.62, 0.24));
        let tip = stem[5].0;
        let face = crate::enemies::rig::basis(vec3(0.0, 1.0, 0.0), (out * 1.2 + Vec3::Y * 0.1).with_y(0.25));
        let hue = colors[(h(k + 500) * 3.99) as usize];
        orchid(&mut s, p, Joint::new(tip, face), 0.10 + 0.045 * h(k + 520), hue);
        // Two broad leaves at the foot.
        for n in [0.0, 2.6] {
            let rot = Quat::from_rotation_y(h(k + 540) * TAU + n) * Quat::from_rotation_x(-0.5);
            s.petal(Joint::new(foot, rot), 0.24, 0.05, -0.9, 0.5, p.plant, |u, _| vec3(0.22, 0.52, 0.24) * (0.9 + 0.3 * u));
        }
    }
    s
}

/// Five petals and a lip, looking along +Z.
fn orchid(s: &mut Statue, p: &Palette, at: Joint, r: f32, hue: Vec3) {
    for (k, (a, wide, long)) in [(0.0f32, 0.34, 1.0), (1.18, 0.52, 1.02), (-1.18, 0.52, 1.02), (2.35, 0.32, 0.95), (-2.35, 0.32, 0.95)].into_iter().enumerate() {
        // Petals lie in the plane that the flower looks along.
        let rot = at.rot * Quat::from_rotation_z(-a) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2 + 0.28);
        let lift = at.rot * Vec3::Z * 0.004 * k as f32;
        s.petal(Joint::new(at.pos + lift, rot), r * long, r * wide, -0.5, 0.2, p.plant, |u, v| hue.lerp(Vec3::ONE, 0.45 * (1.0 - u) + 0.12 * v.abs()));
    }
    let lip = at.rot * Quat::from_rotation_x(0.75);
    s.petal(Joint::new(at.pos + at.rot * Vec3::Z * 0.01, lip), r * 0.62, r * 0.26, 0.9, 0.9, p.plant, |u, _| vec3(0.85, 0.16, 0.42).lerp(vec3(1.0, 0.82, 0.25), 1.0 - u));
}

/// A spring at its highest, one metre wide and two high: a stem that opens into lobes and throws drops.
fn spout(p: &Palette, seed: u32) -> Statue {
    let h = |k: u32| hash(seed * 101 + k);
    let mut c = Clay::default();
    c.melt(0.10).bone(Vec3::Y * -0.15, Vec3::Y * 0.55, 0.36, 0.24).bone(Vec3::Y * 0.5, vec3(h(1) - 0.5, 7.4, h(2) - 0.5) * 0.2, 0.25, 0.20);
    let top = vec3(h(1) - 0.5, 7.4, h(2) - 0.5) * 0.2;
    c.melt(0.07);
    for k in 0..6 {
        let a = (k as f32 + 0.7 * h(k + 10)) / 6.0 * TAU;
        let out = yaw_dir(a);
        let (reach, high) = (0.20 + 0.16 * h(k + 20), 0.16 + 0.46 * h(k + 30));
        // Up, over and down again.
        let bend = top + out * reach * 0.6 + Vec3::Y * high;
        c.bone(top - Vec3::Y * 0.25, bend, 0.16, 0.085).bone(bend, top + out * reach * 1.15 + Vec3::Y * (high + 0.02), 0.085, 0.045);
        // Where it breaks through the floor.
        let foot = yaw_dir(a + 0.5) * (0.36 + 0.14 * h(k + 40));
        c.ball(foot, vec3(0.19, 0.13 + 0.16 * h(k + 50), 0.19));
    }
    c.melt(0.01);
    for k in 0..11 {
        let at = top + yaw_dir(h(k + 60) * TAU) * (0.26 + 0.38 * h(k + 70)) + Vec3::Y * (0.95 * h(k + 80) - 0.30);
        let r = 0.028 + 0.040 * h(k + 90);
        c.ball(at, vec3(r, r * 1.35, r));
    }
    let mut s = Statue::default();
    s.skin(&c, 0.058, 1.0, |q, n| {
        // Streaks that wind up the stem, foam where it breaks.
        let a = q.x.atan2(q.z) + q.y * 1.3;
        let streak = ((a * 4.0).sin() * 0.5 + 0.5).powi(3) * 0.45;
        let foam = crate::enemies::rig::smooth((q.y - 1.15) / 0.5).max(crate::enemies::rig::smooth((0.28 - q.y) / 0.3)).max(streak);
        (p.water, vec3(0.30, 0.76, 0.95).lerp(vec3(0.97, 1.0, 1.0), foam) * (0.94 + 0.08 * n.y))
    });
    s
}

/// A body as the renderer holds it: nothing where the kind has no such piece.
pub type Parts = Vec<Option<Piece>>;

/// `build` makes it in full or, for phones, of fewer pieces; those have plain colours in one material, too.
pub(super) fn fire(gpu: &Gpu, r: &mut Renderer, p: &Palette, build: impl Fn(&Palette, bool) -> Statue) -> Option<Piece> {
    let calm = build(p, true);
    if calm.is_empty() {
        return None;
    }
    let mut add = |m: MeshData| {
        // Only the light changes with its mood.
        let mut angry = m.clone();
        let mut lit = false;
        for part in &mut angry.parts {
            if part.mat == p.glow[0] {
                (part.mat, lit) = (p.glow[1], true);
            }
        }
        let first = r.add_mesh(gpu, &m);
        [first, if lit { r.add_mesh(gpu, &angry) } else { first }]
    };
    let (fine, coarse) = (add(calm.build()), add(build(p, false).thrifty(&p.plain()).build()));
    (0..2).for_each(|k| r.set_coarse(fine[k], coarse[k], 0.0));
    Some(fine)
}

pub(super) fn idol(gpu: &Gpu, r: &mut Renderer, p: &Palette) -> Parts {
    let (carver, plain) = (Carver { p, cell: 0.062, rich: true }, Carver { p, cell: 0.10, rich: false });
    let mut v: Parts = (0..cat::piece::COUNT).map(|k| fire(gpu, r, p, |_, rich| if rich { &carver } else { &plain }.piece(k, &cat::IDOL))).collect();
    v.resize(extra::COUNT, None);
    for k in 0..3 {
        v[COLLAR + k] = fire(gpu, r, p, |p, _| collar(p, k));
    }
    v[GEM] = fire(gpu, r, p, |p, rich| jewel(p, 0.17, if rich { 12 } else { 8 }, p.glow[0]));
    v[HEART] = fire(gpu, r, p, |p, rich| jewel(p, 0.27, if rich { 16 } else { 8 }, p.glow[0]));
    for k in 0..2 {
        v[PLATE + k] = fire(gpu, r, p, |p, _| plate(p, cat::SIDES[k]));
    }
    v[GARDEN] = fire(gpu, r, p, |p, _| garden(p, &clay(CHEST, &cat::IDOL), false));
    v[GARDEN + 1] = fire(gpu, r, p, |p, _| garden(p, &clay(HIPS, &cat::IDOL), true));
    v
}

pub(super) fn cub(gpu: &Gpu, r: &mut Renderer, p: &Palette) -> Parts {
    let carver = Carver { p, cell: 0.105, rich: false };
    (0..cat::piece::COUNT).map(|k| fire(gpu, r, p, |_, _| carver.piece(k, &cat::CUB))).collect()
}

// ---------- The living one ----------

/// Distance at which a spot has turned into plain fur, in metres.
const SPOT: f32 = 0.052;

/// Fur: across from the middle of a rosette to the plain coat, down from the back to the belly. The last rows are plain colours.
fn fur_texture() -> TextureData {
    texture(128, 128, false, |u, v| {
        if v > 0.93 { return vec4(0.16, 0.10, 0.10, 1.0) }
        let gold = vec3(0.97, 0.62, 0.20).lerp(vec3(1.0, 0.94, 0.80), ((v - 0.34) / 0.34).clamp(0.0, 1.0));
        let ring = ((u - 0.34) / 0.10).clamp(0.0, 1.0) * (1.0 - ((u - 0.72) / 0.10).clamp(0.0, 1.0));
        let heart = 1.0 - ((u - 0.06) / 0.05).clamp(0.0, 1.0);
        let inside = gold * if u < 0.55 { vec3(0.90, 0.80, 0.66) } else { Vec3::ONE };
        inside.lerp(vec3(0.17, 0.10, 0.09), ring.max(heart * 0.9)).extend(1.0)
    })
}

/// The body that the stone kept: one skin over all its parts.
#[derive(Clone)]
pub struct Living {
    pub mesh: SkinId,
    rest: Vec<Mat4>,
}
impl Living {
    fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let b = cat::LIVING;
        let root = Joint::default();
        let bind = cat::pose(&b, &cat::Carriage { root, paws: b.stand(root), look: vec3(0.0, 0.74, 9.0), heed: 1.0, neck: 0.28, jaw: 0.55, ..Default::default() });
        let scale = |k: usize| b.size * if matches!(k, HEAD | JAW) { b.head } else { 1.0 };
        let clays: Vec<Clay> = (0..COUNT).map(|k| clay(k, &b)).collect();
        let mut body = Clay::default();
        body.melt(0.012);
        // The jaw goes last, or the hollow of the mouth would take it away.
        for k in (0..COUNT).filter(|k| *k != JAW).chain([JAW]) {
            body.join(&clays[k], bind[k], scale(k));
        }
        let net = body.net(0.0185);
        // Spots in rows all over the coat.
        let mut spots: Vec<Vec3> = vec![];
        for (k, p) in net.at.iter().enumerate() {
            let q = *p + vec3(hash(k as u32 * 3) - 0.5, hash(k as u32 * 3 + 1) - 0.5, hash(k as u32 * 3 + 2) - 0.5) * 0.02;
            let limb = p.y < 0.34;
            if spots.iter().all(|s| s.distance(q) > if limb { SPOT * 1.35 } else { SPOT * 1.95 }) {
                spots.push(q);
            }
        }
        let head = bind[HEAD];
        let uv = |p: Vec3, n: Vec3| {
            let q = head.rot.inverse() * (p - head.pos) / scale(HEAD);
            let near = spots.iter().map(|s| s.distance(p)).fold(9.0, f32::min);
            let small = if p.y < 0.34 || q.z > -0.1 && q.length() < 1.2 { 0.62 } else { 1.0 };
            let mut u = (near / (SPOT * small)).clamp(0.0, 0.98);
            let mut pale = 0.30 - 0.34 * n.y + (0.46 - p.y).max(0.0) * 0.25;
            if q.length() < 1.3 && q.z > 0.0 {
                // Muzzle, chin and the rings around the eyes are white; nose and lips are dark.
                pale = pale.max((q.z - 0.62) * 2.5 - (q.y - 0.02) * 2.0).min(0.9);
                if q.z > 0.55 { u = 0.98 }
                if q.z > 0.90 && (0.03..0.15).contains(&q.y) && q.x.abs() < 0.10 { pale = 1.0 }
            }
            vec2(u, if pale >= 1.0 { 0.97 } else { pale.clamp(0.02, 0.90) })
        };
        let mut verts: Vec<SkinVertex> = net.at.iter().zip(&net.normal).map(|(p, n)| {
            let mut w: Vec<(f32, usize)> = (0..COUNT).map(|k| {
                let q = bind[k].rot.inverse() * (*p - bind[k].pos) / scale(k);
                let d = (clays[k].distance(q) * scale(k)).max(0.0) + 0.006;
                (d.powi(-3), k)
            }).collect();
            w.sort_by(|a, b| b.0.total_cmp(&a.0));
            let sum: f32 = w[..4].iter().map(|x| x.0).sum();
            SkinVertex {
                pos: (*p).into(), normal: (*n).into(), uv: uv(*p, *n).into(), joints: std::array::from_fn(|k| w[k].1 as u16), weights: std::array::from_fn(|k| w[k].0 / sum),
                outline: n.extend(1.0).into(),
            }
        }).collect();
        let mut indices: Vec<u32> = net.tris.iter().flatten().copied().collect();
        let fur_count = indices.len() as u32;
        // Eyes: amber with a round pupil, on the bone of the head.
        let mut ball = |at: Vec3, r: f32, out: Vec3, spot: Vec2| {
            let base = verts.len() as u32;
            const N: u32 = 10;
            for y in 0..=N / 2 {
                for x in 0..=N {
                    let (a, e) = (x as f32 / N as f32 * TAU, y as f32 / (N / 2) as f32 * PI * 0.5);
                    let (i, j) = (out.any_orthonormal_vector(), out.cross(out.any_orthonormal_vector()));
                    let n = out * e.cos() + (i * a.cos() + j * a.sin()) * e.sin();
                    let p = head.point((at + n * r) * scale(HEAD));
                    verts.push(SkinVertex { pos: p.into(), normal: (head.rot * n).into(), uv: spot.into(), joints: [HEAD as u16, 0, 0, 0], weights: [1.0, 0.0, 0.0, 0.0], outline: [0.0; 4] });
                }
            }
            for y in 0..N / 2 {
                for x in 0..N {
                    let a = base + y * (N + 1) + x;
                    indices.extend([a, a + N + 1, a + N + 2, a, a + N + 2, a + 1]);
                }
            }
        };
        for side in cat::SIDES {
            let (at, out) = (vec3(0.185 * side, 0.155, 0.60), vec3(0.50 * side, 0.10, 1.0).normalize());
            ball(at, 0.075, out, vec2(0.5, 0.0));
        }
        for side in cat::SIDES {
            let (at, out) = (vec3(0.185 * side, 0.155, 0.60), vec3(0.50 * side, 0.10, 1.0).normalize());
            ball(at + out * 0.050, 0.034, out, vec2(0.5, 0.0));
        }
        // Five rows of ten, two triangles each, for both eyes.
        let iris = fur_count + 2 * 5 * 10 * 6;
        let fur = r.add_texture(gpu, &fur_texture());
        let skin = r.add_material(gpu, &Material { base: Some(fur), shade: vec3(0.72, 0.58, 0.66), outline: 0.0018, outline_color: vec3(0.22, 0.12, 0.10), ..Default::default() });
        let amber = r.add_material(gpu, &Material { color: vec4(0.75, 0.95, 0.35, 1.0), emissive: vec3(0.22, 0.30, 0.08), shading: Shading::Unlit, ..Default::default() });
        let dark = r.add_material(gpu, &Material { color: vec4(0.06, 0.05, 0.06, 1.0), shading: Shading::Unlit, ..Default::default() });
        let parts = vec![Part { start: 0, count: fur_count, mat: skin }, Part { start: fur_count, count: iris - fur_count, mat: amber }, Part { start: iris, count: indices.len() as u32 - iris, mat: dark }];
        let mesh = r.add_skinned(gpu, &SkinnedMeshData { verts, indices, parts, morphs: vec![], joints: COUNT });
        Self { mesh, rest: bind.iter().map(|j| j.mat().inverse()).collect() }
    }
    pub fn draw(&self, pose: &[Joint], presence: f32, f: &mut Frame) {
        f.skinned.push(SkinnedDraw {
            atlas: vec4(1.0, 1.0, 0.0, 0.0), mesh: self.mesh, palette: pose.iter().zip(&self.rest).map(|(j, b)| j.mat() * *b).collect(), morphs: vec![],
            head_fwd: pose.get(HEAD).map_or(Vec3::Z, |j| j.rot * Vec3::Z), flash: 0.0, dissolve: 1.0 - presence, wet: None,
        });
    }
}

/// The bodies of the buried city. They are only made for the levels where somebody wears them.
#[derive(Default)]
pub struct Beasts {
    pub idol: Parts,
    /// What is left on its neck where each part of the collar was.
    pub scars: Parts,
    /// What is left in the hand of a warrior.
    pub stubs: Parts,
    pub cub: Parts,
    pub warriors: [Parts; 2],
    pub living: Option<Living>,
    pub pillars: crate::enemies::pillar::Pillars,
    /// Water that breaks out of the floor.
    pub spouts: Vec<MeshId>,
}
impl Beasts {
    /// Makes those that are called for and not here yet. Whoever calls the jaguar gets its cubs too.
    pub fn load(&mut self, gpu: &Gpu, r: &mut Renderer, idol_too: bool, cubs: bool, warriors: bool) {
        let (idol_too, cubs) = (idol_too && self.idol.is_empty(), (cubs || idol_too) && self.cub.is_empty());
        let warriors = warriors && self.warriors[0].is_empty();
        if !(idol_too || cubs || warriors) {
            return;
        }
        let p = Palette::new(gpu, r);
        if idol_too {
            self.idol = idol(gpu, r, &p);
            self.scars = (0..3).map(|k| fire(gpu, r, &p, |p, _| scar(p, k))).collect();
            self.living = Some(Living::new(gpu, r));
            self.pillars.load(gpu, r);
            self.spouts = (0..3).map(|k| r.add_mesh(gpu, &spout(&p, k).build())).collect();
        }
        if cubs {
            self.cub = cub(gpu, r, &p);
        }
        if warriors {
            self.warriors = super::warrior::warriors(gpu, r, &p);
            self.stubs = [false, true].into_iter().map(|eagle| super::warrior::stub(gpu, r, &p, eagle)).collect();
        }
    }
}
