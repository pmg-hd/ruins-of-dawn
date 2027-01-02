//! Models of the small interactive objects.
use super::{
    build::{Mat, Model, PROUD, buf},
    shapes::Frame3,
    temple::BLOCK_HALF,
};
use crate::types::*;
use std::f32::consts::{PI, TAU};

fn at0() -> Frame3 {
    Frame3::at(Vec3::ZERO)
}

/// Faceted aether gem.
pub fn gem() -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Glow).lathe(at0(), &[(0.0, -0.2), (0.13, 0.03), (0.08, 0.13), (0.0, 0.15)], 6, false);
    m
}

pub fn medkit() -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Trim).bevel_box(at0(), vec3(0.24, 0.17, 0.14), 0.05);
    let g = buf(&mut m, Mat::Glow);
    for s in [-1.0, 1.0] {
        g.bevel_box(Frame3::at(vec3(0.0, 0.0, s * 0.145)), vec3(0.09, 0.03, 0.01), 0.004);
        g.bevel_box(Frame3::at(vec3(0.0, 0.0, s * 0.145)), vec3(0.03, 0.09, 0.01), 0.004);
    }
    let handle: Vec<Vec3> = (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| vec3(a.cos() * 0.09, 0.16 + a.sin() * 0.07, 0.0)).collect();
    buf(&mut m, Mat::Gold).tube(&handle, 0.02, 0.02, 6);
    m
}

/// Small golden sun that marks a secret.
pub fn secret() -> Model {
    let mut m = Model::new();
    let f = Frame3 { at: Vec3::ZERO, rot: Quat::from_rotation_x(PI * 0.5) };
    let g = buf(&mut m, Mat::Gold);
    g.lathe(f, &[(0.0, -0.06), (0.2, -0.05), (0.22, 0.0), (0.2, 0.05), (0.0, 0.06)], 24, true);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let d = vec3(a.sin(), a.cos(), 0.0);
        let r = Frame3 { at: d * 0.32, rot: Quat::from_rotation_z(-a) };
        g.bevel_box(r, vec3(0.03, if k % 2 == 0 { 0.09 } else { 0.05 }, 0.025), 0.01);
    }
    buf(&mut m, Mat::Glow).lathe(f, &[(0.0, -0.09), (0.1, -0.05), (0.1, 0.05), (0.0, 0.09)], 16, true);
    m
}

/// Pushable block, carved from one pale stone: a sunken panel on every side with a rune in it, golden corners and a worn hollow on top.
pub fn block() -> Model {
    const RAIL: f32 = 0.1;
    // Every step between two parts is wider than `GAP` in gaps.rs, and only the metal touches the floor.
    const STEP: f32 = 0.017;
    let mut m = Model::new();
    let h = BLOCK_HALF;
    let g = buf(&mut m, Mat::Carved);
    g.tint = vec3(0.86, 0.85, 0.84);
    g.bevel_box(at0(), h - vec3(0.055, 2.2 * STEP, 0.055), 0.02);
    g.tint = Vec3::ONE;
    for s in [-1.0, 1.0] {
        // Along the top and the bottom, around the panels and the hollow.
        for y in [-1.0, 1.0] {
            let c = vec3(0.0, y * (h.y - RAIL - STEP), s * (h.z - RAIL));
            g.bevel_box(Frame3::at(c), vec3(h.x - 0.05, RAIL, RAIL), 0.035);
            g.bevel_box(Frame3::at(vec3(c.z, c.y, 0.0)), vec3(RAIL, RAIL, h.z - 2.0 * RAIL), 0.035);
        }
    }
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            // Cast caps hold the stone where hands and walls hit it, over a slim edge.
            let at = |y: f32| Frame3::at(vec3(x * (h.x - 0.075), y, z * (h.z - 0.075)));
            let g = buf(&mut m, Mat::Gold);
            g.bevel_box(at(0.0), vec3(0.057, h.y - 0.12, 0.057), 0.02);
            for y in [-1.0, 1.0] {
                g.bevel_box(at(y * (h.y - 0.102)), vec3(0.092, 0.102, 0.092), 0.03);
            }
        }
    }
    for k in 0..4 {
        let rot = Quat::from_rotation_y(k as f32 * PI * 0.5);
        let f = Frame3 { at: rot * vec3(0.0, 0.0, h.x - 0.06), rot: rot * Quat::from_rotation_x(PI * 0.5) };
        buf(&mut m, Mat::Gold).lathe(f, &[(0.27, 0.0), (0.262, 0.035), (0.22, 0.045), (0.19, 0.03), (0.18, 0.0)], 32, true);
        buf(&mut m, Mat::Glow).lathe(f, &[(0.11, 0.0), (0.09, 0.035), (0.0, 0.045)], 24, true);
    }
    m
}

pub fn plate(lit: bool) -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Carved).bevel_box(Frame3::at(Vec3::Y * -0.03), vec3(0.95, 0.09, 0.95), 0.03);
    let g = buf(&mut m, Mat::Gold);
    for (c, h) in [
        (vec3(0.0, 0.06, 0.86), vec3(0.95, 0.02, 0.06)),
        (vec3(0.0, 0.06, -0.86), vec3(0.95, 0.02, 0.06)),
        (vec3(0.86, 0.06, 0.0), vec3(0.06, 0.02, 0.95)),
        (vec3(-0.86, 0.06, 0.0), vec3(0.06, 0.02, 0.95)),
    ] {
        g.bevel_box(Frame3::at(c), h, 0.01);
    }
    let rune = if lit { Mat::Glow } else { Mat::Rune };
    let g = buf(&mut m, rune);
    g.lathe(at0(), &[(0.6, 0.06 + PROUD), (0.46, 0.06 + PROUD)], 32, false);
    g.lathe(at0(), &[(0.22, 0.06 + PROUD), (0.0, 0.06 + PROUD)], 24, false);
    m
}

pub fn lever_base() -> Model {
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Carved);
    g.lathe(at0(), &[(0.46, 0.0), (0.46, 0.14), (0.3, 0.26), (0.24, 0.72), (0.34, 0.86), (0.34, 0.96), (0.0, 0.96)], 8, false);
    buf(&mut m, Mat::Gold).lathe(at0(), &[(0.36, 0.84), (0.39, 0.9), (0.36, 0.96)], 8, false);
    m
}
/// Pivots around its origin.
pub fn lever_arm(ready: bool) -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Gold).tube(&[Vec3::ZERO, vec3(0.0, 0.52, 0.0)], 0.04, 0.03, 8);
    let knob = if ready { Mat::Glow } else { Mat::Trim };
    let f = Frame3::at(Vec3::Y * 0.56);
    buf(&mut m, knob).lathe(f, &[(0.0, -0.1), (0.075, -0.06), (0.1, 0.0), (0.075, 0.06), (0.0, 0.1)], 14, true);
    m
}

/// Pedestal with a floating rune: puts the blocks back.
pub fn shrine() -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Carved).lathe(at0(), &[(0.5, 0.0), (0.5, 0.16), (0.3, 0.3), (0.22, 0.8), (0.42, 1.0), (0.36, 1.04), (0.0, 0.98)], 12, false);
    buf(&mut m, Mat::Gold).lathe(at0(), &[(0.43, 0.96), (0.46, 1.01), (0.42, 1.06)], 24, true);
    m
}
pub fn rune() -> Model {
    let mut m = Model::new();
    let ring: Vec<Vec3> = (0..=24).map(|k| k as f32 / 24.0 * TAU).map(|a| vec3(a.cos(), a.sin(), 0.0) * 0.2).collect();
    buf(&mut m, Mat::Glow).tube(&ring, 0.025, 0.025, 6);
    buf(&mut m, Mat::Glow).lathe(at0(), &[(0.0, -0.11), (0.07, 0.0), (0.0, 0.11)], 4, false);
    m
}

/// The Heart of Dawn: a golden crystal inside two rings.
pub fn heart() -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Ember).lathe(at0(), &[(0.0, -0.42), (0.22, -0.06), (0.24, 0.08), (0.12, 0.27), (0.0, 0.34)], 8, false);
    for (r, tilt) in [(0.42, 0.5), (0.52, -0.6)] {
        let rot = Quat::from_rotation_z(tilt);
        let ring: Vec<Vec3> = (0..=32).map(|k| k as f32 / 32.0 * TAU).map(|a| rot * vec3(a.cos() * r, 0.0, a.sin() * r)).collect();
        buf(&mut m, Mat::Gold).tube(&ring, 0.022, 0.022, 6);
    }
    m
}

/// What the court keeps: a seed of light in a cup of golden roots.
pub fn seed() -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Glow).lathe(at0(), &[(0.0, -0.3), (0.16, -0.12), (0.2, 0.04), (0.11, 0.22), (0.0, 0.36)], 12, true);
    for k in 0..6 {
        let rot = Quat::from_rotation_y(k as f32 / 6.0 * TAU);
        let root: Vec<Vec3> = (0..=10)
            .map(|i| i as f32 / 10.0)
            .map(|t| rot * vec3(0.05 + 0.3 * (t * PI * 0.8).sin(), -0.48 + 0.72 * t, 0.16 * (t * 4.0).sin()))
            .collect();
        buf(&mut m, Mat::Gold).tube(&root, 0.04, 0.012, 6);
    }
    m
}

/// Standing stone that lights up when its checkpoint is reached.
pub fn waystone(lit: bool) -> Model {
    let mut m = Model::new();
    buf(&mut m, Mat::Carved).lathe(at0(), &[(0.34, 0.0), (0.34, 0.12), (0.22, 0.2), (0.15, 1.25), (0.0, 1.45)], 4, false);
    buf(&mut m, Mat::Gold).lathe(at0(), &[(0.2, 0.7), (0.235, 0.75), (0.19, 0.8)], 4, false);
    let g = buf(&mut m, if lit { Mat::Glow } else { Mat::Rune });
    g.lathe(Frame3::at(Vec3::Y * 1.72), &[(0.0, -0.18), (0.1, 0.0), (0.0, 0.22)], 6, false);
    m
}
/// Page of the map: a sheet of parchment with a coast, a route and a rose.
pub fn page() -> Model {
    let mut m = Model::new();
    let bow = |x: f32, y: f32| vec3(x, y, (x * 3.2).sin() * 0.05 + y * y * 0.12);
    let g = buf(&mut m, Mat::Cloth);
    g.tint = vec3(0.97, 0.88, 0.68);
    g.surface(6, 6, |u, v| bow((u - 0.5) * 0.62, (v - 0.5) * 0.8));
    let mut line = |mat: Mat, tint: Vec3, r: f32, pts: &[(f32, f32)]| {
        for side in [-0.012, 0.012] {
            let p: Vec<Vec3> = pts.iter().map(|(x, y)| bow(*x, *y) + Vec3::Z * side).collect();
            let g = buf(&mut m, mat);
            g.tint = tint;
            g.tube(&p, r, r, 4);
        }
    };
    line(Mat::Cloth, vec3(0.45, 0.3, 0.3), 0.006, &[(-0.26, 0.1), (-0.16, 0.16), (-0.1, 0.06), (0.02, 0.1), (0.1, 0.24), (0.24, 0.28)]);
    line(Mat::Cloth, vec3(0.8, 0.26, 0.24), 0.007, &[(-0.2, -0.28), (-0.06, -0.2), (0.04, -0.06), (0.14, 0.02), (0.2, 0.16)]);
    let ink = vec3(0.33, 0.21, 0.19);
    let tide = vec3(0.12, 0.39, 0.49);
    let red = vec3(0.76, 0.22, 0.12);
    line(Mat::Cloth, ink, 0.006, &[(-0.28, -0.37), (-0.28, 0.37), (0.28, 0.37), (0.28, -0.37), (-0.28, -0.37)]);
    for (x, y) in [(-0.19, 0.19), (-0.115, 0.21), (-0.034, 0.17)] {
        line(Mat::Cloth, tide, 0.008, &[(x - 0.042, y), (x, y + 0.086), (x + 0.051, y - 0.022)]);
    }
    // A three-pointed peak, a broken line of ink and a star at the end
    // of the voyage. Read the actual note in the current language.
    line(Mat::Cloth, ink, 0.007, &[(0.05, 0.24), (0.108, 0.33), (0.162, 0.27), (0.19, 0.31), (0.236, 0.25)]);
    for r in 0..3 {
        let marks: Vec<_> = (0..=25)
            .map(|i| {
                let v = i as f32;
                let x = 0.01 + v * 0.008;
                let y = -0.31 + r as f32 * 0.05 + 0.009 * (v * 1.54).sin() + 0.006 * (v * 0.57).cos();
                (x, y)
            })
            .collect();
        line(Mat::Cloth, ink, 0.004, &marks);
    }
    for (x, y) in [(-0.2, -0.28), (-0.06, -0.2), (0.04, -0.06), (0.14, 0.02), (0.2, 0.16)] {
        let dot: Vec<_> = (0..=8)
            .map(|i| {
                let a = i as f32 * PI / 4.;
                (x + 0.017 * a.cos(), y + 0.017 * a.sin())
            })
            .collect();
        line(Mat::Cloth, red, 0.009, &dot);
    }
    let ring: Vec<_> = (0..=24)
        .map(|i| {
            let a = i as f32 * PI / 12.;
            (-0.20 + 0.055 * a.cos(), -0.12 + 0.055 * a.sin())
        })
        .collect();
    line(Mat::Cloth, tide, 0.006, &ring);
    line(Mat::Glow, Vec3::ONE, 0.008, &[(-0.2, -0.05), (-0.2, -0.19)]);
    line(Mat::Glow, Vec3::ONE, 0.008, &[(-0.27, -0.12), (-0.13, -0.12)]);
    m
}
