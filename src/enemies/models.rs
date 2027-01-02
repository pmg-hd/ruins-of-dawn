//! Geometry and materials of the guardians: carved stone, gold trims and glowing cores, all generated.
use super::{bodies, colossus::{SWEEP_HALF, piece as big}, forge::{Forge, Layer, Paint, Solid, at, hash, turn}};
use crate::{gpu::Gpu, render::Renderer, types::*};
use std::f32::consts::{PI, TAU};

mod canopy;
mod mantis;
mod desert;
mod orrery;
mod snow;
mod tide;
mod mine;
mod keep;
mod basalt;
mod roots;
mod simurgh;
pub mod jaguar;
mod warrior;

const IVORY: Paint = Paint::new(0.90, 0.86, 0.77);
const SAND: Paint = Paint::new(0.80, 0.74, 0.63);
const SLATE: Paint = Paint::new(0.55, 0.62, 0.70);
const DARK: Paint = Paint::new(0.33, 0.36, 0.45);
const CLAY: Paint = Paint::new(0.62, 0.55, 0.50);
const GOLD: Paint = Paint::new(0.93, 0.71, 0.33).clean();

pub const TURQUOISE: Vec3 = Vec3::new(0.25, 0.95, 0.92);
pub const CRIMSON: Vec3 = Vec3::new(1.0, 0.22, 0.26);

/// One body piece with its two moods: `[calm, angry]` only differ in the colour of the glow.
pub type Piece = [MeshId; 2];

#[derive(Default)]
pub struct Models {
    pub sentinel: Vec<Piece>,
    pub wardens: [Vec<Piece>; 2],
    pub beetles: [Vec<Piece>; 2],
    pub frost: [Vec<Piece>; 2],
    pub river_masks: [Vec<Piece>; 2],
    pub glassmakers: [Vec<Piece>; 2],
    pub castellans: [Vec<Piece>; 2],
    pub miners: [Vec<Piece>; 2],
    pub shells: [Vec<Piece>; 2],
    pub masks: [Vec<Piece>; 2],
    pub archer: Vec<Piece>,
    pub brute: Vec<Piece>,
    pub colossus: Vec<Piece>,
    pub simurgh: Vec<Piece>,
    pub mantis: Vec<Piece>,
    /// What is left where each chest plate of the colossus was: left, right.
    pub gashes: Vec<Piece>,
    /// The same for the armour of the Simurgh, in the order of `simurgh::piece::ARMOUR`.
    pub raw: Vec<Piece>,
    /// What is left on the arm of a brute without its shield.
    pub strap: Piece,
    pub boulder: MeshId,
    pub bolt: MeshId,
    pub disc: MeshId,
    pub sector: MeshId,
    pub wave: MeshId,
    /// Trail of a cut: flat arc around +Y, front at +Z.
    pub cut: MeshId,
    /// Mark over the head, filled little by little, facing +Z.
    pub doubt: Vec<MeshId>,
    pub alarm: MeshId,
}

struct Kiln<'a> {
    gpu: &'a Gpu,
    r: &'a mut Renderer,
    stone: MatId,
    glow: [MatId; 2],
}
impl Kiln<'_> {
    fn piece(&mut self, build: impl Fn(&mut Forge)) -> Piece {
        let mut f = Forge::default();
        build(&mut f);
        self.glow.map(|g| self.r.add_mesh(self.gpu, &f.build(self.stone, g)))
    }
    fn mirrored(&mut self, build: impl Fn(&mut Forge, f32)) -> [Piece; 2] {
        [1.0, -1.0].map(|s| self.piece(|f| build(f, s)))
    }
}

impl Models {
    pub fn new(gpu: &Gpu, r: &mut Renderer) -> Self {
        let tex = r.add_texture(gpu, &stone_texture());
        let stone = r.add_material(gpu, &Material { base: Some(tex), shade: vec3(0.60, 0.62, 0.84), outline: 0.0022, ..Default::default() });
        let glow = [TURQUOISE, CRIMSON].map(|c| {
            r.add_material(gpu, &Material { color: c.lerp(Vec3::ONE, 0.18).extend(1.0), emissive: c * 0.85, shading: Shading::Unlit, ..Default::default() })
        });
        let mut k = Kiln { gpu, r, stone, glow };
        let boulder = k.piece(boulder)[0];
        let bolt = k.piece(|f| {
            f.glow(Solid::gem(5, 0.09, 0.42, 0.16), turn(90.0, 0.0, 0.0), 0.012);
        })[1];
        let (sentinel, archer, brute, colossus) = (sentinel(&mut k), archer(&mut k), brute(&mut k), colossus(&mut k));
        let simurgh = simurgh::simurgh(&mut k);
        let mantis = mantis::mantis(&mut k);
        let (gashes, raw) = (k.mirrored(gash).to_vec(), simurgh::raw(&mut k));
        let strap = k.piece(strap);
        let wardens = orrery::wardens(&mut k, &sentinel, &archer);
        let beetles = canopy::beetles(&mut k, &sentinel, &archer);
        let frost = snow::sentries(&mut k, &sentinel, &archer);
        let river_masks = roots::sentries(&mut k, &sentinel, &archer);
        let glassmakers = basalt::sentries(&mut k, &sentinel, &archer);
        let castellans = keep::sentries(&mut k, &sentinel, &archer);
        let miners = mine::sentries(&mut k, &sentinel, &archer);
        let shells = tide::sentries(&mut k, &sentinel, &archer);
        let masks = desert::guardians(&mut k, &sentinel, &archer);
        let marker = fx_material(gpu, r, &marker_texture(), vec3(1.0, 0.30, 0.22));
        let wall = fx_material(gpu, r, &wave_texture(), vec3(1.0, 0.62, 0.34));
        let blade = fx_material(gpu, r, &slash_texture(), vec3(1.0, 0.42, 0.40));
        let plain = r.add_material(gpu, &Material { shading: Shading::Unlit, double_sided: true, ..Default::default() });
        Self {
            doubt: (0..=MARK_STEPS).map(|k| r.add_mesh(gpu, &doubt(k as f32 / MARK_STEPS as f32, plain))).collect(),
            alarm: r.add_mesh(gpu, &alarm(plain)),
            sentinel, wardens, beetles, masks, frost, shells, castellans, glassmakers, river_masks, miners, archer, brute, colossus, simurgh, mantis, gashes, raw, strap, boulder, bolt,
            disc: r.add_mesh(gpu, &disc(PI, marker)),
            sector: r.add_mesh(gpu, &disc(SWEEP_HALF, marker)),
            wave: r.add_mesh(gpu, &wave_ring(wall)),
            cut: r.add_mesh(gpu, &crescent(blade)),
        }
    }
}

fn fx_material(gpu: &Gpu, r: &mut Renderer, t: &TextureData, color: Vec3) -> MatId {
    let tex = r.add_texture(gpu, t);
    r.add_material(gpu, &Material {
        base: Some(tex), color: color.extend(1.0), emissive: color * 0.5, shading: Shading::Unlit, alpha: Alpha::Blend, double_sided: true, ..Default::default()
    })
}

// ---------- Guardians ----------

/// Round core set in a gold ring, facing +Z.
fn core(f: &mut Forge, xf: Mat4, r: f32) {
    f.lit(Solid::arc(r * 1.32, r * 0.42, r * 0.5, 10, 0.0, TAU), xf, r * 0.09, GOLD);
    f.glow(Solid::gem(8, r, r * 0.55, r * 0.3), xf * turn(90.0, 0.0, 0.0), r * 0.08);
}

fn sentinel(k: &mut Kiln) -> Vec<Piece> {
    use bodies::sentinel::*;
    let mut v = vec![Piece::default(); COUNT];
    v[TORSO] = k.piece(|f| {
        f.lit(Solid::loft(6, &[(-0.30, 0.17, 0.13), (-0.02, 0.29, 0.20), (0.20, 0.37, 0.22), (0.27, 0.27, 0.17)]).rough(3, 0.008), Mat4::IDENTITY, 0.018, IVORY);
        f.lit(Solid::loft(6, &[(0.24, 0.24, 0.16), (0.33, 0.19, 0.14)]), Mat4::IDENTITY, 0.012, GOLD);
        f.pair(Solid::block(vec3(0.05, 0.17, 0.03), vec2(1.5, 1.0)), at(0.19, 0.03, 0.17) * turn(-12.0, 24.0, -10.0), 0.012, SLATE);
        core(f, at(0.0, 0.05, 0.2) * turn(-10.0, 0.0, 0.0), 0.085);
        f.glow(Solid::block(vec3(0.012, 0.09, 0.012), Vec2::ONE), at(0.0, -0.17, 0.165) * turn(18.0, 0.0, 0.0), 0.004);
    });
    v[WAIST] = k.piece(|f| {
        f.lit(Solid::loft(6, &[(-0.09, 0.12, 0.11), (0.02, 0.19, 0.16), (0.09, 0.15, 0.13)]).rough(5, 0.006), Mat4::IDENTITY, 0.014, SLATE);
        f.lit(Solid::loft(6, &[(-0.01, 0.198, 0.168), (0.03, 0.198, 0.168)]), Mat4::IDENTITY, 0.008, GOLD);
    });
    v[HIP] = k.piece(|f| {
        f.lit(Solid::loft(5, &[(-0.08, 0.07, 0.07), (0.03, 0.14, 0.13), (0.08, 0.10, 0.09)]).rough(7, 0.006), Mat4::IDENTITY, 0.012, IVORY);
    });
    v[TAIL] = k.piece(|f| {
        f.lit(Solid::gem(5, 0.1, 0.07, 0.26), Mat4::IDENTITY, 0.012, SLATE);
        f.glow(Solid::loft(5, &[(-0.004, 0.106, 0.106), (0.016, 0.104, 0.104)]), Mat4::IDENTITY, 0.004);
    });
    v[HEAD] = k.piece(|f| {
        f.lit(Solid::block(vec3(0.115, 0.15, 0.13), vec2(0.72, 0.8)), at(0.0, 0.03, -0.01), 0.02, SLATE);
        // Long mask with a brow ridge, a single slit eye and a swept crest.
        f.lit(Solid::loft(4, &[(-0.22, 0.03, 0.02), (-0.04, 0.13, 0.05), (0.12, 0.15, 0.055), (0.19, 0.09, 0.04)]), at(0.0, 0.0, 0.13) * turn(0.0, 0.0, 0.0), 0.014, IVORY);
        f.lit(Solid::block(vec3(0.115, 0.016, 0.03), vec2(0.9, 0.7)), at(0.0, 0.075, 0.17), 0.007, GOLD);
        f.glow(Solid::block(vec3(0.075, 0.014, 0.02), Vec2::ONE), at(0.0, 0.035, 0.165), 0.005);
        f.lit(Solid::blade(&[(0.0, -0.12, 0.16, 0.022), (0.14, -0.2, 0.06, 0.02), (0.3, -0.34, -0.2, 0.01)]), at(0.0, 0.16, 0.02), 0.006, GOLD);
        f.pair(Solid::blade(&[(0.0, -0.05, 0.05, 0.015), (0.14, -0.08, 0.0, 0.012), (0.24, -0.13, -0.09, 0.006)]), at(0.12, 0.06, 0.02) * turn(-20.0, 0.0, -38.0), 0.005, SLATE);
    });
    let pauldron = k.mirrored(|f, s| {
        f.lit(Solid::loft(5, &[(-0.10, 0.10, 0.12), (0.0, 0.16, 0.17), (0.10, 0.12, 0.13), (0.15, 0.05, 0.06)]).rough(11, 0.006), turn(0.0, 0.0, -18.0 * s), 0.016, IVORY);
        f.lit(Solid::loft(5, &[(-0.125, 0.12, 0.14), (-0.085, 0.14, 0.155)]), turn(0.0, 0.0, -18.0 * s), 0.008, GOLD);
        f.lit(Solid::blade(&[(0.0, -0.05, 0.05, 0.018), (0.16, -0.05, 0.0, 0.008)]), at(0.08 * s, 0.1, 0.0) * turn(0.0, 0.0, -50.0 * s), 0.005, GOLD);
    });
    let upper = k.mirrored(|f, _| {
        f.lit(Solid::loft(5, &[(-0.13, 0.05, 0.055), (0.05, 0.075, 0.08), (0.12, 0.05, 0.05)]), Mat4::IDENTITY, 0.012, SLATE);
    });
    let fore = k.mirrored(|f, s| {
        f.lit(Solid::loft(6, &[(-0.16, 0.06, 0.065), (0.06, 0.092, 0.1), (0.16, 0.06, 0.065)]), Mat4::IDENTITY, 0.012, IVORY);
        f.lit(Solid::loft(6, &[(-0.17, 0.068, 0.073), (-0.135, 0.072, 0.077)]), Mat4::IDENTITY, 0.006, GOLD);
        f.glow(Solid::block(vec3(0.008, 0.07, 0.012), Vec2::ONE), at(0.085 * s, 0.02, 0.0) * turn(0.0, 0.0, 6.0 * s), 0.003);
        f.lit(Solid::block(vec3(0.06, 0.055, 0.065), vec2(0.9, 0.9)), at(0.0, -0.25, 0.0), 0.016, DARK);
    });
    for s in 0..2 {
        (v[PAULDRON + s], v[UPPER + s], v[FORE + s]) = (pauldron[s], upper[s], fore[s]);
    }
    v[BLADE] = k.piece(|f| {
        f.lit(Solid::loft(6, &[(-0.16, 0.022, 0.028), (0.1, 0.022, 0.028)]), Mat4::IDENTITY, 0.005, DARK);
        f.lit(Solid::gem(6, 0.04, 0.03, 0.05), at(0.0, -0.17, 0.0), 0.006, GOLD);
        f.lit(Solid::block(vec3(0.035, 0.025, 0.12), vec2(0.8, 0.8)), at(0.0, 0.12, 0.02), 0.01, GOLD);
        let edge = [(0.14, -0.05, 0.07, 0.022), (0.42, -0.03, 0.10, 0.02), (0.68, 0.0, 0.19, 0.018), (0.9, 0.06, 0.27, 0.015), (1.12, 0.22, 0.29, 0.006)];
        f.lit(Solid::blade(&edge), Mat4::IDENTITY, 0.007, IVORY.clean());
        f.glow(Solid::blade(&[(0.18, -0.02, 0.012, 0.027), (0.5, 0.0, 0.03, 0.024), (0.86, 0.08, 0.11, 0.019)]), Mat4::IDENTITY, 0.002);
    });
    v
}

fn archer(k: &mut Kiln) -> Vec<Piece> {
    use bodies::archer::*;
    let mut v = vec![Piece::default(); COUNT];
    v[TORSO] = k.piece(|f| {
        f.lit(Solid::loft(6, &[(-0.34, 0.07, 0.07), (-0.06, 0.18, 0.14), (0.18, 0.27, 0.16), (0.25, 0.15, 0.11)]).rough(23, 0.006), Mat4::IDENTITY, 0.016, SLATE);
        f.lit(Solid::loft(6, &[(0.22, 0.16, 0.12), (0.32, 0.11, 0.09)]), Mat4::IDENTITY, 0.01, GOLD);
        f.pair(Solid::blade(&[(-0.24, -0.04, 0.04, 0.014), (0.0, -0.05, 0.07, 0.016), (0.2, -0.04, 0.04, 0.01)]), at(0.13, 0.03, 0.13) * turn(0.0, 60.0, -14.0), 0.005, IVORY);
        core(f, at(0.0, 0.06, 0.15) * turn(-8.0, 0.0, 0.0), 0.065);
    });
    v[WAIST] = k.piece(|f| {
        f.lit(Solid::loft(5, &[(-0.09, 0.05, 0.05), (0.03, 0.12, 0.11), (0.08, 0.08, 0.08)]), Mat4::IDENTITY, 0.012, IVORY);
        f.lit(Solid::loft(5, &[(0.015, 0.128, 0.118), (0.045, 0.128, 0.118)]), Mat4::IDENTITY, 0.006, GOLD);
    });
    v[TAIL] = k.piece(|f| {
        f.lit(Solid::gem(5, 0.09, 0.16, 0.42), Mat4::IDENTITY, 0.012, SLATE);
        f.glow(Solid::loft(5, &[(-0.006, 0.096, 0.096), (0.014, 0.094, 0.094)]), Mat4::IDENTITY, 0.004);
    });
    v[HEAD] = k.piece(|f| {
        f.lit(Solid::loft(5, &[(-0.15, 0.05, 0.06), (0.02, 0.115, 0.13), (0.13, 0.08, 0.1), (0.2, 0.03, 0.04)]), Mat4::IDENTITY, 0.014, IVORY);
        f.glow(Solid::gem(4, 0.034, 0.05, 0.05), at(0.0, 0.03, 0.115), 0.005);
        f.lit(Solid::blade(&[(0.0, -0.09, 0.06, 0.018), (0.26, -0.12, 0.0, 0.014), (0.52, -0.2, -0.14, 0.005)]), at(0.0, 0.12, 0.0), 0.005, GOLD);
        f.pair(Solid::blade(&[(0.0, -0.05, 0.04, 0.014), (0.2, -0.12, -0.02, 0.011), (0.4, -0.26, -0.2, 0.004)]), at(0.1, 0.04, -0.02) * turn(-28.0, 0.0, -30.0), 0.005, SLATE);
    });
    let pauldron = k.mirrored(|f, s| {
        let tilt = turn(0.0, 0.0, -64.0 * s);
        f.lit(Solid::blade(&[(-0.1, -0.09, 0.08, 0.03), (0.1, -0.12, 0.08, 0.035), (0.34, -0.14, -0.06, 0.01)]), at(0.0, 0.02, 0.0) * tilt, 0.01, IVORY);
        f.lit(Solid::blade(&[(-0.06, -0.06, 0.05, 0.03), (0.1, -0.09, 0.03, 0.025), (0.24, -0.12, -0.07, 0.01)]), at(0.02 * s, -0.08, 0.0) * tilt, 0.008, GOLD);
    });
    let fore = k.mirrored(|f, _| {
        f.lit(Solid::loft(5, &[(-0.17, 0.035, 0.04), (0.05, 0.062, 0.068), (0.15, 0.035, 0.035)]), Mat4::IDENTITY, 0.01, SLATE);
        f.lit(Solid::loft(5, &[(-0.13, 0.046, 0.05), (-0.09, 0.054, 0.058)]), Mat4::IDENTITY, 0.005, GOLD);
        f.lit(Solid::block(vec3(0.035, 0.045, 0.04), vec2(0.8, 0.8)), at(0.0, -0.22, 0.0), 0.01, DARK);
    });
    let limb = k.mirrored(|f, _| {
        f.lit(Solid::blade(&[(-0.26, -0.03, 0.05, 0.022), (-0.02, 0.0, 0.12, 0.026), (0.26, -0.05, 0.06, 0.02), (0.52, -0.24, -0.17, 0.006)]), Mat4::IDENTITY, 0.007, IVORY.clean());
        f.lit(Solid::blade(&[(-0.24, -0.02, 0.055, 0.03), (-0.14, -0.015, 0.09, 0.031)]), Mat4::IDENTITY, 0.006, GOLD);
        f.glow(Solid::blade(&[(-0.08, 0.02, 0.05, 0.029), (0.14, 0.0, 0.035, 0.026), (0.34, -0.07, -0.04, 0.018)]), Mat4::IDENTITY, 0.002);
    });
    for s in 0..2 {
        (v[PAULDRON + s], v[FORE + s], v[LIMB + s]) = (pauldron[s], fore[s], limb[s]);
    }
    v[HALO] = k.piece(|f| {
        for n in 0..3 {
            let a = n as f32 * TAU / 3.0;
            f.lit(Solid::arc(0.46, 0.05, 0.035, 7, a + 0.22, a + TAU / 3.0 - 0.22), Mat4::IDENTITY, 0.008, GOLD);
            f.glow(Solid::gem(4, 0.035, 0.09, 0.05), Mat4::from_rotation_z(-a) * at(0.0, 0.46, 0.0), 0.005);
        }
    });
    v
}

fn brute(k: &mut Kiln) -> Vec<Piece> {
    use bodies::brute::*;
    let mut v = vec![Piece::default(); COUNT];
    let moss = CLAY.mossy(0.7);
    v[TORSO] = k.piece(|f| {
        f.lit(Solid::loft(8, &[(-0.42, 0.42, 0.36), (-0.05, 0.70, 0.52), (0.30, 0.74, 0.50), (0.52, 0.42, 0.32)]).rough(41, 0.02), Mat4::IDENTITY, 0.045, moss);
        f.lit(Solid::loft(8, &[(-0.10, 0.725, 0.54), (0.0, 0.745, 0.55)]), Mat4::IDENTITY, 0.016, GOLD);
        f.pair(Solid::block(vec3(0.16, 0.2, 0.05), vec2(1.2, 1.0)).rough(42, 0.01), at(0.24, 0.2, 0.48) * turn(-10.0, 16.0, 0.0), 0.025, SAND);
        for (x, y, h) in [(0.0, 0.18, 0.13), (0.0, -0.16, 0.05)] {
            f.glow(Solid::block(vec3(0.022, h, 0.02), Vec2::ONE), at(x, y, 0.51), 0.006);
        }
        // Weak core on the back.
        core(f, at(0.0, 0.14, -0.5) * turn(0.0, 180.0, 0.0), 0.2);
    });
    v[BELLY] = k.piece(|f| {
        f.lit(Solid::loft(7, &[(-0.16, 0.24, 0.22), (0.02, 0.36, 0.31), (0.16, 0.28, 0.25)]).rough(43, 0.014), Mat4::IDENTITY, 0.03, SLATE);
    });
    v[PELVIS] = k.piece(|f| {
        f.lit(Solid::loft(6, &[(-0.2, 0.2, 0.2), (0.0, 0.42, 0.33), (0.14, 0.36, 0.28)]).rough(44, 0.014), Mat4::IDENTITY, 0.035, moss);
        f.lit(Solid::block(vec3(0.12, 0.2, 0.035), vec2(1.3, 1.0)), at(0.0, -0.12, 0.31) * turn(-8.0, 0.0, 0.0), 0.02, GOLD);
    });
    v[HEAD] = k.piece(|f| {
        f.lit(Solid::block(vec3(0.17, 0.13, 0.17), vec2(0.75, 0.8)).rough(45, 0.01), Mat4::IDENTITY, 0.03, SAND);
        f.lit(Solid::block(vec3(0.18, 0.035, 0.06), vec2(0.9, 0.6)), at(0.0, 0.06, 0.16), 0.014, GOLD);
        for s in [-1.0, 1.0] {
            f.glow(Solid::block(vec3(0.035, 0.016, 0.02), Vec2::ONE), at(0.07 * s, 0.0, 0.17) * turn(0.0, 0.0, 14.0 * s), 0.005);
        }
        f.lit(Solid::block(vec3(0.12, 0.05, 0.08), vec2(1.15, 1.0)), at(0.0, -0.12, 0.1), 0.018, SLATE);
    });
    let pauldron = k.mirrored(|f, s| {
        f.lit(Solid::loft(6, &[(-0.2, 0.24, 0.27), (0.02, 0.36, 0.36), (0.2, 0.24, 0.26), (0.27, 0.08, 0.1)]).rough(46, 0.016), turn(0.0, 0.0, -14.0 * s), 0.04, moss);
        f.lit(Solid::loft(6, &[(-0.24, 0.27, 0.3), (-0.16, 0.31, 0.33)]), turn(0.0, 0.0, -14.0 * s), 0.014, GOLD);
    });
    let upper = k.mirrored(|f, _| {
        f.lit(Solid::loft(6, &[(-0.22, 0.13, 0.13), (0.08, 0.19, 0.19), (0.2, 0.12, 0.12)]).rough(47, 0.01), Mat4::IDENTITY, 0.028, SLATE);
    });
    let fore = k.mirrored(|f, s| {
        f.lit(Solid::loft(6, &[(-0.25, 0.24, 0.24), (0.02, 0.22, 0.22), (0.22, 0.13, 0.13)]).rough(48, 0.012), Mat4::IDENTITY, 0.03, CLAY);
        f.lit(Solid::loft(6, &[(-0.27, 0.255, 0.255), (-0.18, 0.25, 0.25)]), Mat4::IDENTITY, 0.012, GOLD);
        f.glow(Solid::block(vec3(0.016, 0.1, 0.02), Vec2::ONE), at(0.195 * s, 0.03, 0.0) * turn(0.0, 0.0, -8.0 * s), 0.005);
    });
    let fist = k.mirrored(|f, s| {
        fist(f, s, 0.27, SAND, 0.03);
    });
    let foot = k.mirrored(|f, _| {
        f.lit(Solid::block(vec3(0.26, 0.24, 0.36), vec2(0.62, 0.58)).rough(49, 0.016), at(0.0, 0.0, 0.06), 0.035, moss);
        f.lit(Solid::block(vec3(0.27, 0.05, 0.37), vec2(0.94, 0.94)), at(0.0, -0.2, 0.06), 0.016, DARK);
    });
    for s in 0..2 {
        (v[PAULDRON + s], v[UPPER + s], v[FORE + s], v[FIST + s], v[FOOT + s]) = (pauldron[s], upper[s], fore[s], fist[s], foot[s]);
    }
    v[SHIELD] = k.piece(shield);
    v
}

/// Tall slab with a gold rim, carved rays and a central boss. Faces +Z.
fn shield(f: &mut Forge) {
    let face = turn(90.0, 0.0, 0.0);
    f.lit(Solid::loft(6, &[(-0.07, 0.62, 0.98), (0.03, 0.66, 1.02), (0.1, 0.52, 0.84)]).rough(51, 0.012), face, 0.03, SAND.mossy(0.4));
    f.lit(Solid::loft(6, &[(-0.02, 0.70, 1.07), (0.035, 0.70, 1.07)]), face, 0.014, GOLD);
    f.lit(Solid::loft(8, &[(0.06, 0.24, 0.24), (0.2, 0.13, 0.13)]), face, 0.02, GOLD);
    f.glow(Solid::gem(8, 0.1, 0.08, 0.02), at(0.0, 0.0, 0.2) * face, 0.01);
    for n in 0..6 {
        let a = Mat4::from_rotation_z(n as f32 * TAU / 6.0);
        f.lit(Solid::block(vec3(0.03, 0.13, 0.02), vec2(0.4, 1.0)), a * at(0.0, 0.42, 0.1), 0.008, SLATE);
    }
}

/// Fist with three knuckle slabs and a thumb. The wrist is at +Y.
fn fist(f: &mut Forge, side: f32, r: f32, paint: Paint, chamfer: f32) {
    f.lit(Solid::block(vec3(r, r * 0.95, r * 0.9), vec2(0.72, 0.72)).rough(61, r * 0.04), Mat4::IDENTITY, chamfer, paint);
    for n in -1..=1 {
        let x = n as f32 * r * 0.62;
        f.lit(Solid::block(vec3(r * 0.27, r * 0.62, r * 0.26), vec2(1.0, 0.8)).rough((64 + n) as u32, r * 0.03), at(x, -r * 0.35, r * 0.95), chamfer * 0.8, paint);
        f.lit(Solid::block(vec3(r * 0.24, r * 0.3, r * 0.34), vec2(0.9, 0.9)), at(x, -r * 0.98, r * 0.4), chamfer * 0.7, SLATE);
    }
    f.lit(Solid::block(vec3(r * 0.24, r * 0.55, r * 0.28), vec2(0.8, 0.8)), at(-side * r * 1.12, -r * 0.2, r * 0.45) * turn(0.0, 0.0, side * 12.0), chamfer * 0.8, paint);
    f.lit(Solid::loft(6, &[(r * 0.88, r * 0.7, r * 0.7), (r * 1.12, r * 0.66, r * 0.66)]), Mat4::IDENTITY, chamfer * 0.5, GOLD);
}

fn colossus(k: &mut Kiln) -> Vec<Piece> {
    use big::*;
    let mut v = vec![Piece::default(); COUNT];
    let stone = SAND.mossy(0.85);
    let dark = SLATE.mossy(0.5);
    v[PELVIS] = k.piece(|f| {
        f.lit(Solid::loft(7, &[(-0.55, 0.55, 0.5), (-0.05, 1.12, 0.85), (0.35, 0.95, 0.72)]).rough(71, 0.05), Mat4::IDENTITY, 0.09, dark);
        f.lit(Solid::loft(7, &[(-0.02, 1.18, 0.90), (0.16, 1.12, 0.86)]), Mat4::IDENTITY, 0.035, GOLD);
        f.lit(Solid::block(vec3(0.36, 0.62, 0.09), vec2(1.35, 1.0)), at(0.0, -0.45, 0.78) * turn(-8.0, 0.0, 0.0), 0.05, stone);
        f.glow(Solid::block(vec3(0.05, 0.34, 0.05), Vec2::ONE), at(0.0, -0.42, 0.86) * turn(-8.0, 0.0, 0.0), 0.014);
    });
    v[SPINE] = k.piece(|f| {
        f.lit(Solid::loft(8, &[(-0.95, 0.72, 0.52), (-0.25, 1.35, 0.72), (0.65, 1.62, 0.78), (1.12, 0.95, 0.55)]).rough(73, 0.06), at(0.0, 0.1, -0.12), 0.1, stone);
        f.lit(Solid::loft(8, &[(0.98, 1.12, 0.66), (1.18, 0.98, 0.6)]), at(0.0, 0.06, -0.12), 0.04, GOLD);
        f.lit(Solid::arc(0.62, 0.22, 0.24, 14, 0.0, TAU), at(0.0, 0.22, 0.5), 0.035, GOLD);
        for (x, y, z, w, h) in [(0.0, 1.0, -0.72, 0.34, 0.34), (0.0, 0.35, -0.86, 0.42, 0.36), (0.0, -0.35, -0.72, 0.34, 0.34)] {
            f.lit(Solid::block(vec3(w, h, 0.2), vec2(0.7, 0.8)).rough(74, 0.03), at(x, y, z), 0.05, dark);
        }
    });
    let plate = k.mirrored(|f, s| breastplate(f, s, stone));
    v[HEART] = k.piece(|f| {
        f.glow(Solid::gem(8, 0.42, 0.34, 0.2), turn(90.0, 0.0, 0.0), 0.05);
        f.glow(Solid::gem(4, 0.2, 0.62, 0.62), Mat4::IDENTITY, 0.03);
    });
    v[HEAD] = k.piece(|f| {
        f.lit(Solid::block(vec3(0.42, 0.42, 0.42), vec2(0.72, 0.8)).rough(77, 0.02), at(0.0, 0.05, -0.05), 0.06, dark);
        // Ancient king's mask: brow, long cheeks, beard and crown.
        f.lit(Solid::loft(4, &[(-0.62, 0.12, 0.07), (-0.2, 0.42, 0.16), (0.28, 0.50, 0.18), (0.44, 0.34, 0.12)]), at(0.0, 0.0, 0.38), 0.045, IVORY.mossy(0.4));
        f.lit(Solid::block(vec3(0.40, 0.055, 0.09), vec2(0.9, 0.7)), at(0.0, 0.17, 0.52), 0.02, GOLD);
        f.lit(Solid::block(vec3(0.055, 0.2, 0.08), vec2(0.7, 0.6)), at(0.0, -0.05, 0.54), 0.02, GOLD);
        for s in [-1.0, 1.0] {
            f.glow(Solid::block(vec3(0.10, 0.038, 0.04), Vec2::ONE), at(0.2 * s, 0.05, 0.5) * turn(0.0, 0.0, 12.0 * s), 0.012);
        }
        f.lit(Solid::block(vec3(0.11, 0.26, 0.08), vec2(1.5, 1.2)), at(0.0, -0.66, 0.4) * turn(-6.0, 0.0, 0.0), 0.03, GOLD);
        for (x, h) in [(0.0, 0.52), (0.26, 0.4), (-0.26, 0.4), (0.46, 0.26), (-0.46, 0.26)] {
            let fin = Solid::blade(&[(0.0, -0.1, 0.12, 0.09), (h * 0.6, -0.12, 0.08, 0.08), (h, -0.18, -0.12, 0.02)]);
            f.lit(fin, at(x, 0.4 - x.abs() * 0.25, 0.22) * turn(0.0, 0.0, -x * 60.0), 0.02, GOLD);
        }
    });
    v[HALO] = k.piece(|f| {
        for n in 0..4 {
            let a = n as f32 * TAU / 4.0;
            f.lit(Solid::arc(1.55, 0.2, 0.14, 8, a + 0.14, a + TAU / 4.0 - 0.14), Mat4::IDENTITY, 0.03, IVORY.mossy(0.3));
            f.lit(Solid::arc(1.36, 0.07, 0.10, 8, a + 0.2, a + TAU / 4.0 - 0.2), Mat4::IDENTITY, 0.015, GOLD);
            f.glow(Solid::gem(4, 0.11, 0.3, 0.2), Mat4::from_rotation_z(-a) * at(0.0, 1.55, 0.0), 0.02);
        }
    });
    let pauldron = k.mirrored(|f, s| {
        let tilt = turn(0.0, 0.0, -12.0 * s);
        f.lit(Solid::loft(6, &[(-0.42, 0.55, 0.6), (0.02, 0.86, 0.88), (0.42, 0.62, 0.62), (0.58, 0.2, 0.2)]).rough(79, 0.045), tilt, 0.09, stone);
        f.lit(Solid::loft(6, &[(-0.5, 0.62, 0.67), (-0.34, 0.68, 0.73)]), tilt, 0.035, GOLD);
        f.lit(Solid::arc(0.36, 0.13, 0.16, 10, 0.0, TAU), at(0.1 * s, 0.02, 0.80), 0.025, GOLD);
        f.lit(Solid::blade(&[(0.0, -0.2, 0.2, 0.09), (0.4, -0.16, 0.06, 0.05), (0.7, -0.2, -0.14, 0.015)]), at(0.42 * s, 0.4, 0.0) * turn(0.0, 0.0, -38.0 * s), 0.02, dark);
    });
    let upper = k.mirrored(|f, s| {
        f.lit(Solid::loft(6, &[(-0.55, 0.30, 0.30), (0.12, 0.44, 0.44), (0.5, 0.28, 0.28)]).rough(81, 0.03), Mat4::IDENTITY, 0.07, dark);
        f.lit(Solid::loft(6, &[(0.05, 0.455, 0.455), (0.2, 0.45, 0.45)]), Mat4::IDENTITY, 0.025, GOLD);
        f.glow(Solid::block(vec3(0.03, 0.16, 0.04), Vec2::ONE), at(0.35 * s, -0.24, 0.0) * turn(0.0, 0.0, 8.0 * s), 0.01);
    });
    let fore = k.mirrored(|f, s| {
        f.lit(Solid::loft(7, &[(-0.62, 0.56, 0.56), (0.05, 0.52, 0.52), (0.55, 0.3, 0.3)]).rough(83, 0.035), Mat4::IDENTITY, 0.08, stone);
        f.lit(Solid::loft(7, &[(-0.7, 0.60, 0.60), (-0.48, 0.60, 0.60)]), Mat4::IDENTITY, 0.03, GOLD);
        for y in [-0.25, 0.0, 0.25] {
            f.glow(Solid::block(vec3(0.05, 0.04, 0.12), Vec2::ONE), at((0.51 - y * 0.12) * s, y, 0.0), 0.01);
        }
    });
    let hand = k.mirrored(|f, s| fist(f, s, 0.72, stone, 0.075));
    let thigh = k.mirrored(|f, _| {
        f.lit(Solid::loft(6, &[(-0.42, 0.36, 0.38), (0.1, 0.55, 0.55), (0.42, 0.4, 0.4)]).rough(85, 0.03), Mat4::IDENTITY, 0.07, dark);
        f.lit(Solid::block(vec3(0.3, 0.3, 0.12), vec2(0.8, 1.0)), at(0.0, 0.0, 0.5), 0.04, GOLD);
    });
    let foot = k.mirrored(|f, s| {
        f.lit(Solid::block(vec3(0.66, 0.5, 0.82), vec2(0.62, 0.55)).rough(87, 0.03), at(0.0, 0.0, 0.1), 0.08, stone);
        f.lit(Solid::block(vec3(0.70, 0.11, 0.88), vec2(0.95, 0.95)), at(0.0, -0.4, 0.1), 0.035, dark);
        f.lit(Solid::loft(6, &[(0.42, 0.45, 0.5), (0.56, 0.42, 0.46)]), Mat4::IDENTITY, 0.02, GOLD);
        f.lit(Solid::loft(6, &[(0.62, 0.30, 0.32), (0.86, 0.40, 0.42), (1.02, 0.30, 0.32)]).rough(88, 0.02), Mat4::IDENTITY, 0.05, dark);
        f.glow(Solid::block(vec3(0.04, 0.16, 0.05), Vec2::ONE), at(0.02 * s, 0.05, 0.76) * turn(-30.0, 0.0, 0.0), 0.01);
    });
    let weak = k.piece(|f| {
        f.glow(Solid::gem(8, 0.33, 0.24, 0.14), turn(90.0, 0.0, 0.0), 0.035);
        f.lit(Solid::arc(0.36, 0.05, 0.12, 8, 0.0, TAU), Mat4::IDENTITY, 0.012, DARK);
    });
    let wrist = k.piece(|f| {
        f.glow(Solid::loft(8, &[(-0.16, 0.34, 0.34), (0.0, 0.44, 0.44), (0.16, 0.34, 0.34)]), Mat4::IDENTITY, 0.04);
    });
    for s in 0..2 {
        (v[PLATE + s], v[PAULDRON + s], v[UPPER + s], v[FORE + s]) = (plate[s], pauldron[s], upper[s], fore[s]);
        (v[HAND + s], v[THIGH + s], v[FOOT + s], v[WRIST + s]) = (hand[s], thigh[s], foot[s], wrist);
    }
    v[CORE] = weak;
    v[CORE + 1] = weak;
    v[CORE + 2] = weak;
    v
}

/// Half of the chest armour: three overlapping feathers around half a sun disc. `s` = side; the seam is towards -X * s.
fn breastplate(f: &mut Forge, s: f32, stone: Paint) {
    for (n, (y, w, lean)) in [(0.40, 0.66, 20.0), (0.06, 0.58, 6.0), (-0.26, 0.44, -10.0)].into_iter().enumerate() {
        let xf = at(0.08 * s, y, 0.05 * (2.0 - n as f32)) * turn(-6.0, 14.0 * s, lean * s);
        f.lit(Solid::block(vec3(w, 0.21, 0.11), vec2(1.12, 0.7)).rough(75 + n as u32, 0.018), xf, 0.05, stone);
        f.lit(Solid::block(vec3(w * 1.02, 0.035, 0.12), vec2(1.0, 0.85)), xf * at(0.0, -0.19, 0.01), 0.014, GOLD);
        f.glow(Solid::block(vec3(w * 0.42, 0.018, 0.02), Vec2::ONE), xf * at(0.22 * s, 0.02, 0.11), 0.006);
    }
    let (from, to) = if s > 0.0 { (0.06, PI - 0.06) } else { (PI + 0.06, TAU - 0.06) };
    let sun = at(-0.54 * s, 0.06, 0.27);
    f.lit(Solid::arc(0.36, 0.10, 0.12, 8, from, to), sun, 0.022, GOLD);
    f.lit(Solid::arc(0.17, 0.17, 0.08, 6, from, to), sun, 0.018, SLATE);
    // The ring by which it was once lifted into place.
    let ring = Mat4::from_translation(crate::enemies::colossus::RING_AT * vec3(s, 1.0, 1.0));
    f.lit(Solid::arc(0.17, 0.055, 0.060, 14, 0.0, TAU), ring * turn(-14.0, 0.0, 0.0), 0.014, GOLD);
    f.lit(Solid::block(vec3(0.085, 0.060, 0.14), vec2(0.8, 0.9)), ring * at(0.0, 0.17, -0.09), 0.018, SLATE);
    for (x, y) in [(0.44, 0.42), (-0.30, 0.50), (0.40, -0.02), (0.20, -0.36)] {
        f.lit(Solid::gem(7, 0.045, 0.04, 0.02), at(x * s, y, 0.17) * turn(84.0, 0.0, 0.0), 0.008, GOLD);
    }
    for n in 0..4 {
        let a = from + (to - from) * (n as f32 + 0.5) / 4.0;
        f.lit(Solid::block(vec3(0.045, 0.10, 0.04), vec2(0.25, 0.8)), sun * Mat4::from_rotation_z(-a) * at(0.0, 0.50, 0.0), 0.012, GOLD);
    }
}

/// Tongues of torn metal around a hole that faces +Z: middle, half size, and how many.
fn torn_rim(f: &mut Forge, xf: Mat4, half: Vec2, count: u32, size: f32, seed: u32, paint: impl Fn(u32) -> Paint) {
    for n in 0..count {
        let h = |k: u32| hash(seed.wrapping_mul(97) + n * 7 + k);
        let a = (n as f32 + 0.7 * (h(0) - 0.5)) / count as f32 * TAU;
        let long = size * (0.55 + 0.75 * h(1));
        let wide = size * (0.34 + 0.22 * h(2));
        let tongue = Solid::blade(&[(-0.10 * size, -wide, wide, size * 0.13), (long * 0.45, -wide * 0.75, wide * 0.55, size * 0.11), (long, -wide * 0.15 + 0.3 * size * (h(3) - 0.5), wide * 0.05 + 0.3 * size * (h(3) - 0.5), size * 0.03)]);
        // Bent outwards, the way the plate went.
        let place = Mat4::from_rotation_z(-a) * at(0.0, 0.0, 0.0);
        let root = vec3(a.sin() * half.x, a.cos() * half.y, 0.0);
        f.lit(tongue, xf * Mat4::from_translation(root) * place * turn(38.0 + 42.0 * h(4), 0.0, 0.0) * turn(0.0, 90.0, 0.0), size * 0.05, paint(n));
    }
}

/// The chest of the colossus where a plate was torn off: a hollow with burning veins, its torn rim and the holes of the rivets.
fn gash(f: &mut Forge, s: f32) {
    const SOOT: Paint = Paint::new(0.17, 0.15, 0.20);
    const RAW: Paint = Paint::new(0.99, 0.80, 0.46).clean();
    let xf = at(0.60 * s, 0.24, 0.60) * turn(-4.0, 20.0 * s, 0.0);
    f.lit(Solid::loft(9, &[(-0.10, 0.50, 0.46), (0.02, 0.56, 0.52), (0.05, 0.50, 0.46)]).rough(301, 0.035), xf * turn(90.0, 0.0, 0.0), 0.02, SOOT);
    torn_rim(f, xf * at(0.0, 0.0, 0.03), vec2(0.55, 0.51), 13, 0.30, 31, |n| if n % 3 == 0 { RAW } else if n % 3 == 1 { GOLD } else { SAND });
    // Veins that run from the heart to the rim.
    for (n, (a, long)) in [(68.0, 0.86), (98.0, 0.74), (128.0, 0.66), (42.0, 0.62)].into_iter().enumerate() {
        let root = xf * at(-0.46 * s, 0.0, 0.07) * turn(0.0, 0.0, -a * s);
        let half = long * 0.5;
        f.glow(Solid::block(vec3(0.045 - 0.006 * n as f32, half * 0.5, 0.030), vec2(0.7, 1.0)), root * at(0.0, half * 0.55, 0.0), 0.010);
        f.glow(Solid::block(vec3(0.030, half * 0.42, 0.026), vec2(0.25, 0.8)), root * at(0.0, half * 1.05, 0.0) * turn(0.0, 0.0, (18.0 - 12.0 * n as f32) * s) * at(0.0, half * 0.34, 0.0), 0.008);
    }
    for (x, y) in [(0.34, 0.30), (0.40, -0.22), (0.02, 0.38), (0.06, -0.36)] {
        f.lit(Solid::gem(6, 0.055, 0.05, 0.02), xf * at(x * s, y, 0.06) * turn(90.0, 0.0, 0.0), 0.008, DARK);
    }
}

/// The bands that held the shield of a brute, and a corner of it.
fn strap(f: &mut Forge) {
    f.lit(Solid::block(vec3(0.16, 0.05, 0.06), Vec2::ONE), at(0.0, 0.18, -0.06), 0.014, DARK);
    f.lit(Solid::block(vec3(0.16, 0.05, 0.06), Vec2::ONE), at(0.0, -0.14, -0.06), 0.014, DARK);
    f.lit(Solid::loft(5, &[(-0.05, 0.20, 0.27), (0.03, 0.22, 0.30)]).rough(311, 0.03), turn(90.0, 0.0, 0.0), 0.016, SAND.mossy(0.4));
    torn_rim(f, at(0.0, 0.02, 0.0), vec2(0.17, 0.24), 8, 0.20, 33, |n| if n % 2 == 0 { GOLD } else { SAND });
    f.glow(Solid::block(vec3(0.016, 0.16, 0.020), vec2(0.4, 1.0)), at(0.02, 0.0, 0.055) * turn(0.0, 0.0, 24.0), 0.006);
}

fn boulder(f: &mut Forge) {
    let rings = [(-0.95, 0.35, 0.35), (-0.45, 0.88, 0.88), (0.25, 0.98, 0.98), (0.75, 0.62, 0.62), (0.98, 0.2, 0.2)];
    f.lit(Solid::loft(7, &rings).rough(91, 0.09), Mat4::IDENTITY, 0.07, CLAY.mossy(0.3));
    f.lit(Solid::loft(7, &[(-0.12, 0.99, 0.99), (0.06, 1.02, 1.02)]).rough(92, 0.03), turn(12.0, 0.0, 8.0), 0.02, SLATE);
    for (x, y) in [(0.0, 0.0), (120.0, 25.0), (240.0, -20.0)] {
        f.add(Solid::block(vec3(0.05, 0.24, 0.06), Vec2::ONE), turn(y, x, 0.0) * at(0.0, 0.1, 0.93), 0.014, IVORY, Layer::Glow);
    }
}

// ---------- Effects ----------

/// Flat fan on the ground: `u` runs along the radius, `v` along the angle. `half` = half angle around +Z.
pub(super) fn disc(half: f32, mat: MatId) -> MeshData {
    let n = 40u32;
    let mut m = MeshData::default();
    for k in 0..=n {
        let a = -half + 2.0 * half * k as f32 / n as f32;
        for r in [0.0, 1.0] {
            let pos = yaw_dir(a) * r;
            m.verts.push(Vertex { pos: pos.into(), normal: [0.0, 1.0, 0.0], uv: [r, a / TAU * 24.0], color: [255, 255, 255, 0] });
        }
    }
    for k in 0..n {
        let i = k * 2;
        m.indices.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    m
}

/// Low wall of dust and light that expands with the shockwave: unit radius. It stays under the camera, which it would blind for some frames.
pub(super) fn wave_ring(mat: MatId) -> MeshData {
    let n = 56u32;
    let mut m = MeshData::default();
    for k in 0..=n {
        let a = k as f32 / n as f32 * TAU;
        let d = yaw_dir(a);
        let u = a / TAU * 14.0;
        for (r, y, v) in [(0.86, 0.02, 0.95), (1.0, 0.02, 0.0), (1.04, 0.62, 1.0)] {
            m.verts.push(Vertex { pos: (d * r + Vec3::Y * y).into(), normal: d.into(), uv: [u, v], color: [255, 255, 255, 0] });
        }
    }
    for k in 0..n {
        let i = k * 3;
        for (a, b) in [(0, 1), (1, 2)] {
            m.indices.extend([i + a, i + b, i + b + 3, i + a, i + b + 3, i + a + 3]);
        }
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    m
}

const MARK_STEPS: usize = 16;

/// Flat figures one in front of the other, one unit tall.
#[derive(Default)]
struct Card(MeshData);
impl Card {
    /// Shape symmetric around X = 0, given from the bottom up as (height, half width).
    fn figure(&mut self, z: f32, color: Vec3, rows: &[(f32, f32)]) {
        let base = self.0.verts.len() as u32;
        let [r, g, b] = color.to_array().map(|c| (c * 255.0) as u8);
        for &(y, w) in rows {
            self.0.verts.extend([-w, w].map(|x| Vertex { pos: [x, y, z], normal: [0.0, 0.0, 1.0], uv: [0.0; 2], color: [r, g, b, 0] }));
        }
        for k in 0..rows.len() as u32 - 1 {
            let i = base + k * 2;
            self.0.indices.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
        }
    }
    /// Diamond of that size, filled up to the height `top`.
    fn diamond(&mut self, z: f32, color: Vec3, size: f32, top: f32) {
        const BELT: (f32, f32) = (0.08, 0.32);
        let rim = |y: f32| if y < BELT.0 { (y + 0.5) / (BELT.0 + 0.5) * BELT.1 } else { (0.5 - y) / (0.5 - BELT.0) * BELT.1 };
        let mut rows = vec![(-0.5, 0.0)];
        if top > BELT.0 {
            rows.push(BELT);
        }
        rows.push((top, rim(top)));
        rows.iter_mut().for_each(|(y, w)| (*y, *w) = (*y * size, *w * size));
        self.figure(z, color, &rows);
    }
    fn build(mut self, mat: MatId) -> MeshData {
        self.0.parts.push(Part { start: 0, count: self.0.indices.len() as u32, mat });
        self.0
    }
}
const INK: Vec3 = vec3(0.09, 0.11, 0.2);
const AMBER: Vec3 = vec3(1.0, 0.72, 0.16);

fn doubt(level: f32, mat: MatId) -> MeshData {
    let mut c = Card::default();
    c.diamond(0.0, AMBER.lerp(Vec3::ONE, 0.35), 1.12, 0.5);
    c.diamond(0.01, INK, 0.97, 0.5);
    if level > 0.0 {
        c.diamond(0.02, AMBER, 0.8, level - 0.5);
    }
    c.build(mat)
}
fn alarm(mat: MatId) -> MeshData {
    let mut c = Card::default();
    c.diamond(0.0, Vec3::ONE, 1.14, 0.5);
    c.diamond(0.01, vec3(0.93, 0.1, 0.14), 1.0, 0.5);
    c.figure(0.02, Vec3::ONE, &[(-0.05, 0.035), (0.26, 0.065)]);
    c.figure(0.02, Vec3::ONE, &[(-0.19, 0.04), (-0.11, 0.04)]);
    c.build(mat)
}

fn texture(w: u32, h: u32, repeat: bool, f: impl Fn(f32, f32) -> Vec4) -> TextureData {
    let px = |i: u32| f((i % w) as f32 / w as f32, (i / w) as f32 / h as f32).clamp(Vec4::ZERO, Vec4::ONE);
    let rgba = (0..w * h).flat_map(|i| px(i).to_array().map(|v| (v * 255.0).round() as u8)).collect();
    TextureData { w, h, rgba, srgb: true, repeat }
}

/// Smooth tileable value noise with `n` cells per side.
fn noise(u: f32, v: f32, n: u32, seed: u32) -> f32 {
    let (x, y) = (u * n as f32, v * n as f32);
    let (ix, iy) = (x as u32, y as u32);
    let (fx, fy) = (ease(x.fract()), ease(y.fract()));
    let c = |a: u32, b: u32| hash(((ix + a) % n) * 57 + ((iy + b) % n) * 131 + seed * 7919);
    let row = |b: u32| c(0, b) + (c(1, b) - c(0, b)) * fx;
    row(0) + (row(1) - row(0)) * fy
}

/// Hand-painted stone: broad flat washes, a few brush streaks and thin cracks. Nearly white, the vertex colour gives the hue.
fn stone_texture() -> TextureData {
    texture(256, 256, true, |u, v| {
        let wash = noise(u, v, 5, 1) * 0.6 + noise(u, v, 11, 2) * 0.4;
        let steps = ((wash * 4.0).floor() + ((wash * 4.0).fract() * 5.0 - 2.0).clamp(0.0, 1.0)) / 4.0;
        let streak = noise(u, v, 28, 3) * noise((u * 3.0).fract(), v, 6, 4);
        let vein = (noise(u, v, 6, 5) - 0.5).abs() + (noise(u, v, 19, 6) - 0.5) * 0.06;
        let crack = 1.0 - ((0.012 - vein) / 0.012).clamp(0.0, 1.0) * 0.28;
        let tone = (0.86 + 0.13 * steps + 0.07 * (streak - 0.25)) * crack;
        vec4(tone, tone * 0.995, tone * (0.97 + 0.04 * steps), 1.0)
    })
}

/// `u` = distance to the centre: faint fill, rays and a crisp rim.
fn marker_texture() -> TextureData {
    texture(128, 64, true, |u, v| {
        let rim = ((u - 0.9) / 0.03).clamp(0.0, 1.0) * (1.0 - ((u - 0.985) / 0.012).clamp(0.0, 1.0));
        let inner = (1.0 - ((u - 0.8).abs() / 0.012).min(1.0)) * 0.8;
        let ray = if v > 0.42 && v < 0.58 && u > 0.55 { (u - 0.55) * 1.2 } else { 0.0 };
        let fill = 0.10 + 0.30 * u * u;
        let a = if u > 0.995 { 0.0 } else { rim.max(inner).max(fill + ray) };
        vec4(1.0, 0.9 - 0.2 * (1.0 - rim), 0.85 - 0.3 * (1.0 - rim), a)
    })
}

/// `v` = 0 at the floor, 1 at the ragged top.
fn wave_texture() -> TextureData {
    texture(64, 64, true, |u, v| {
        let ragged = 0.35 + 0.65 * noise(u, 0.0, 8, 9);
        let a = (1.0 - v / ragged).clamp(0.0, 1.0);
        let hot = (1.0 - v * 5.0).clamp(0.0, 1.0);
        vec4(1.0, 0.8 + 0.2 * hot, 0.6 + 0.4 * hot, a.powf(1.2) * 0.9)
    })
}

/// Flat crescent in the XZ plane: `u` = across, `v` = along the sweep.
pub fn crescent(mat: MatId) -> MeshData {
    let n = 24u32;
    let mut m = MeshData::default();
    for k in 0..=n {
        let v = k as f32 / n as f32;
        let d = yaw_dir(-1.25 + 2.5 * v);
        for (r, u) in [(0.52, 0.0), (1.0, 1.0)] {
            m.verts.push(Vertex { pos: (d * r).into(), normal: [0.0, 1.0, 0.0], uv: [u, v], color: [255, 255, 255, 0] });
        }
    }
    for k in 0..n {
        let i = k * 2;
        m.indices.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
    }
    m.parts.push(Part { start: 0, count: m.indices.len() as u32, mat });
    m
}
pub fn slash_texture() -> TextureData {
    texture(64, 64, false, |u, v| {
        let body = ease(v * 1.1) * (1.0 - ease((v - 0.86) / 0.14));
        let inner = 1.0 - body * 0.85;
        let edge = ease((u - inner) / (1.0 - inner).max(0.05)) * (1.0 - ease((u - 0.93) / 0.07));
        let hot = ease((u - 0.62) / 0.3);
        vec4(0.55 + 0.45 * hot, 0.95 + 0.05 * hot, 1.0, edge * body)
    })
}
fn ease(x: f32) -> f32 {
    super::rig::smooth(x)
}
