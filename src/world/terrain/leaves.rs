//! The painted sheet of leaves: a grid of cells, two for every kind of foliage, almost white because each plant brings its own colours.
use super::Rng;
use crate::types::*;
use std::f32::consts::{PI, TAU};

/// Cells along each side of the sheet. `turn_card` in `mesh.wgsl` has the same number.
pub(super) const GRID: usize = 4;
const CELL: usize = 192;

/// What grows on a twig. Each takes two cells, so that neighbours differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leafage {
    /// Broad oval leaves, as on a beech.
    Oval,
    /// Narrow ones along thin twigs: olive, willow, myrtle.
    Slender,
    /// Maple and plane.
    Lobed,
    /// Five-petalled blossom with a few young leaves.
    Blossom,
    /// Needles of pine and cypress.
    Needle,
    /// Heads of small flowers, for shrubs.
    Umbel,
}
impl Leafage {
    pub(super) fn cell(self, spin: f32) -> usize {
        let first = match self {
            Self::Oval => 0,
            Self::Slender => 2,
            Self::Lobed => 4,
            Self::Blossom => 6,
            Self::Needle => 8,
            Self::Umbel => 14,
        };
        first + (spin * 7.0) as usize % 2
    }
}
/// A whole frond of fern, its root at v = 0, and a broad smooth leaf that fills its cell along the middle.
pub(super) const FROND: usize = 10;
pub(super) const BROAD: usize = 11;
/// Strand of small leaves that hangs from v = 0.
pub(super) const STRAND: usize = 12;
/// Blades of a reed or an iris that fan out from the root at v = 0.
pub(super) const SWORDS: usize = 13;
/// A place without holes.
pub(super) const CLOSED: [f32; 2] = [0.5 / GRID as f32, 0.5 / GRID as f32];

/// `uv` of a whole cell in that of the sheet, a little inside its borders.
pub(super) fn in_cell(cell: usize, uv: [f32; 2]) -> [f32; 2] {
    let at = [(cell % GRID) as f32, (cell / GRID) as f32];
    [0, 1].map(|k| (at[k] + 0.01 + 0.98 * uv[k]) / GRID as f32)
}

struct Sheet {
    px: Vec<Vec4>,
    rng: Rng,
    cell: usize,
}
impl Sheet {
    /// Paints one leaf: `shape(u, v)` is how far inside it a place lies, in lengths of the leaf, with `u` along `axis` from -1 to 1.
    fn leaf(&mut self, at: Vec2, axis: Vec2, long: f32, tone: f32, rib: f32, shape: impl Fn(f32, f32) -> f32) {
        let side = CELL * GRID;
        let reach = |v: f32| ((v - long) * CELL as f32).max(0.0) as usize..(((v + long) * CELL as f32).max(0.0) as usize + 2).min(CELL);
        for j in reach(at.y) {
            for i in reach(at.x) {
                let p = vec2(i as f32 + 0.5, j as f32 + 0.5) / CELL as f32 - at;
                let (u, v) = (p.dot(axis) / long, axis.perp_dot(p) / long);
                let cover = (shape(u, v) * long * CELL as f32 + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                // Lighter towards the tip, one half darker than the other, and a pale rib between them.
                let vein = (1.0 - (v.abs() * long * CELL as f32 / 1.3)).clamp(0.0, 1.0) * rib;
                let light = tone * (0.92 + 0.08 * u) * if v > 0.0 { 1.0 } else { 0.93 } + vein * 0.12;
                let out = &mut self.px[(self.cell / GRID * CELL + j) * side + self.cell % GRID * CELL + i];
                *out = out.truncate().lerp(vec3(light, light * 1.01, light * 0.97), cover).extend(out.w.max(cover));
            }
        }
    }
    fn tone(&mut self, lo: f32, hi: f32) -> f32 {
        self.rng.range(lo, hi)
    }
    /// Calls `f` with a place and its angle for rings of `(count, distance)` around the middle, the outer ones first.
    fn rings(&mut self, rings: &[(usize, f32)], mut f: impl FnMut(&mut Self, Vec2, f32, f32)) {
        for (n, (count, dist)) in rings.iter().enumerate() {
            let turn = self.rng.range(0.0, TAU);
            for k in 0..*count {
                let a = turn + (k as f32 + self.rng.range(-0.3, 0.3)) / *count as f32 * TAU;
                let at = Vec2::splat(0.5) + Vec2::from_angle(a) * *dist * self.rng.range(0.85, 1.05);
                f(self, at, a, n as f32 / rings.len() as f32);
            }
        }
    }
}

fn oval(u: f32, v: f32) -> f32 {
    if u.abs() >= 1.0 { -1.0 } else { 0.6 * (1.0 - u * u).powf(0.62) * (1.0 - 0.28 * u) - v.abs() }
}
fn slender(u: f32, v: f32) -> f32 {
    if u.abs() >= 1.0 { -1.0 } else { 0.27 * (1.0 - u * u).powf(0.8) * (1.0 - 0.2 * u) - v.abs() }
}
/// Leaf or flower drawn around its middle with `n` lobes as deep as `deep`.
fn lobes(u: f32, v: f32, n: f32, deep: f32) -> f32 {
    let (r, a) = ((u * u + v * v).sqrt(), v.atan2(u));
    (1.0 - deep) + deep * (a * n * 0.5).cos().abs().powf(0.7) - r
}

pub fn leaf_sheet() -> TextureData {
    let side = CELL * GRID;
    let mut s = Sheet { px: vec![vec4(0.84, 0.87, 0.83, 0.0); side * side], rng: Rng::new(77), cell: 0 };
    for twin in 0..2 {
        s.cell = twin;
        s.rings(&[(14, 0.37), (12, 0.28), (10, 0.18), (6, 0.08), (2, 0.01)], |s, at, a, deep| {
            let (axis, long, tone) = (Vec2::from_angle(a + s.rng.range(-0.6, 0.6)), s.rng.range(0.085, 0.118), s.tone(0.76, 0.9) + 0.1 * deep);
            s.leaf(at, axis, long, tone, 1.0, oval);
        });
        s.cell = 2 + twin;
        // A closed heart below, and twigs with pairs of leaves that reach out to the corners.
        s.rings(&[(13, 0.2), (9, 0.09)], |s, at, a, _| {
            let (axis, tone) = (Vec2::from_angle(a + s.rng.range(-0.7, 0.7)), s.tone(0.72, 0.84));
            s.leaf(at, axis, 0.13, tone, 0.6, slender);
        });
        s.rings(&[(7, 0.05), (5, 0.03)], |s, at, a, _| {
            let dir = Vec2::from_angle(a);
            let bend = s.rng.range(-0.5, 0.5);
            let long = s.rng.range(0.34, 0.41);
            for k in 0..8 {
                let t = (k as f32 + 0.5) / 8.0;
                let p = at + Vec2::from_angle(a + bend * t) * long * t;
                for hand in [-1.0, 1.0] {
                    let axis = Vec2::from_angle(a + bend * t + hand * (0.85 - 0.5 * t));
                    let (leaf, tone) = (0.066 * (1.15 - 0.5 * t), s.tone(0.84, 1.0));
                    s.leaf(p + axis * leaf * 0.9, axis, leaf, tone, 0.8, slender);
                }
            }
            let _ = dir;
        });
        s.cell = 4 + twin;
        s.rings(&[(9, 0.36), (8, 0.25), (6, 0.14), (3, 0.03)], |s, at, a, deep| {
            let (axis, long, tone) = (Vec2::from_angle(a + s.rng.range(-0.5, 0.5)), s.rng.range(0.105, 0.135), s.tone(0.76, 0.9) + 0.1 * deep);
            s.leaf(at, axis, long, tone, 1.0, |u, v| lobes(u, v, 5.0, 0.52));
        });
        s.cell = 6 + twin;
        s.rings(&[(12, 0.36), (8, 0.2)], |s, at, a, _| {
            let (axis, tone) = (Vec2::from_angle(a), s.tone(0.62, 0.72));
            s.leaf(at, axis, 0.1, tone, 0.5, oval);
        });
        s.rings(&[(12, 0.37), (11, 0.28), (9, 0.18), (6, 0.08), (1, 0.0)], |s, at, a, _| {
            let (axis, long, tone) = (Vec2::from_angle(a), s.rng.range(0.062, 0.078), s.tone(0.9, 1.04));
            s.leaf(at, axis, long, tone, 0.0, |u, v| lobes(u, v, 5.0, 0.42));
            s.leaf(at, axis, long * 0.24, 0.7, 0.0, |u, v| 1.0 - (u * u + v * v).sqrt());
        });
        s.cell = 8 + twin;
        s.rings(&[(40, 0.1), (30, 0.06), (20, 0.02)], |s, at, a, deep| {
            let (axis, long, tone) = (Vec2::from_angle(a + s.rng.range(-0.2, 0.2)), s.rng.range(0.12, 0.17) * (1.0 - 0.3 * deep), s.tone(0.66, 0.86));
            s.leaf(at + axis * long * 0.8, axis, long, tone, 0.0, |u, v| if u.abs() < 1.0 { 0.085 - v.abs() } else { -1.0 });
        });
        s.rings(&[(9, 0.07), (6, 0.03)], |s, at, a, _| {
            for k in 0..11 {
                let t = k as f32 / 11.0;
                let p = at + Vec2::from_angle(a) * 0.36 * t;
                for hand in [-1.0, 1.0] {
                    let axis = Vec2::from_angle(a + hand * 0.62);
                    let (long, tone) = (0.05 * (1.2 - 0.6 * t), s.tone(0.86, 1.02));
                    s.leaf(p + axis * long, axis, long, tone, 0.0, |u, v| if u.abs() < 1.0 { 0.13 * (1.1 - u) - v.abs() } else { -1.0 });
                }
            }
        });
        s.cell = 14 + twin;
        s.rings(&[(12, 0.33), (9, 0.2)], |s, at, a, _| {
            let tone = s.tone(0.6, 0.72);
            s.leaf(at, Vec2::from_angle(a), 0.11, tone, 0.5, slender);
        });
        s.rings(&[(20, 0.3), (18, 0.23), (14, 0.16), (9, 0.09), (4, 0.03)], |s, at, a, deep| {
            let (long, tone) = (s.rng.range(0.042, 0.055), s.tone(0.82, 0.94) + 0.1 * deep);
            s.leaf(at, Vec2::from_angle(a), long, tone, 0.0, |u, v| lobes(u, v, 4.0, 0.4));
        });
    }
    s.cell = FROND;
    for k in 0..24 {
        let t = (k as f32 + 0.6) / 25.0;
        let wide = 0.47 * (t * 5.0).min(1.0) * (1.0 - t).powf(0.72);
        for hand in [-1.0, 1.0] {
            let axis = vec2(hand, 0.34).normalize();
            let long = (wide * 0.5).max(0.02);
            let tone = s.tone(0.82, 0.98);
            s.leaf(vec2(0.5, 0.03 + 0.95 * t) + axis * long, axis, long, tone, 0.7, move |u, v| {
                // Cut into teeth on both sides.
                let teeth = 1.0 - 0.3 * (u * 24.0 * long / 0.235).sin().abs();
                if u.abs() < 1.0 { (0.021 / long).min(0.5) * (1.06 - u).min(1.0) * teeth - v.abs() } else { -1.0 }
            });
        }
    }
    s.leaf(Vec2::splat(0.5), Vec2::Y, 0.5, 0.74, 0.0, |u, v| 0.018 * (1.05 - u) - v.abs());
    s.cell = BROAD;
    s.leaf(Vec2::splat(0.5), Vec2::Y, 0.5, 0.92, 1.0, |u, v| if u.abs() < 1.0 { 0.9 * (1.0 - u * u).powf(0.55) * (1.0 - 0.2 * u) - v.abs() } else { -1.0 });
    for j in 0..CELL {
        for i in 0..CELL {
            // Side ribs that run forwards.
            let (u, v) = (j as f32 / CELL as f32, (i as f32 / CELL as f32 - 0.5).abs());
            let wave = ((u - v * 0.7) * 11.0 * TAU).cos();
            let at = (s.cell / GRID * CELL + j) * side + s.cell % GRID * CELL + i;
            let out = &mut s.px[at];
            *out = (out.truncate() * (0.96 + 0.05 * wave.max(-0.4))).extend(out.w);
        }
    }
    s.cell = STRAND;
    for k in 0..46 {
        let t = (k as f32 + 0.5) / 46.0;
        let x = 0.5 + 0.05 * (t * 9.0).sin();
        let hand = if k % 2 == 0 { 1.0 } else { -1.0 };
        let axis = Vec2::from_angle(PI * 0.5 - hand * s.rng.range(0.5, 1.1));
        let (long, tone) = (s.rng.range(0.07, 0.105) * (1.15 - 0.6 * t), s.tone(0.8, 1.0));
        s.leaf(vec2(x, 0.02 + 0.93 * t) + axis * long * 0.8, axis, long, tone, 0.8, oval);
    }
    s.cell = SWORDS;
    for k in 0..19 {
        let lean = ((k as f32 * 7.0) % 19.0 / 18.0 - 0.5) * 0.9;
        let long = s.rng.range(0.34, 0.48) * (1.0 - 0.25 * lean.abs());
        let axis = vec2(lean, 1.0).normalize();
        let tone = s.tone(0.74, 1.0);
        s.leaf(vec2(0.5 + lean * 0.16, 0.0) + axis * long, axis, long, tone, 0.6, move |u, v| if u.abs() < 1.0 { 0.014 / long * (1.02 - u.max(-0.2)).powf(0.7) - v.abs() } else { -1.0 });
    }
    let rgba = s.px.iter().flat_map(|p| p.to_array().map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect();
    TextureData { w: side as u32, h: side as u32, rgba, srgb: true, repeat: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `LEAVES=out.png` also saves the sheet.
    #[test]
    fn every_cell_holds_leaves_and_closed_ones_hide_what_lies_behind() {
        let t = leaf_sheet();
        let alpha = |x: usize, y: usize| t.rgba[(y * t.w as usize + x) * 4 + 3];
        for cell in 0..GRID * GRID {
            let filled = (0..CELL * CELL).filter(|k| alpha(cell % GRID * CELL + k % CELL, cell / GRID * CELL + k / CELL) > 127).count() as f32 / (CELL * CELL) as f32;
            assert!((0.16..0.92).contains(&filled), "cell {cell}: {filled}");
        }
        let c = (CLOSED[0] * t.w as f32) as usize;
        for k in 0..400 {
            assert!(alpha(c - 10 + k % 20, c - 10 + k / 20) > 250, "the cores of the crowns have a hole");
        }
        if let Ok(path) = std::env::var("LEAVES") {
            let rgb: Vec<u8> = t.rgba.chunks(4).flat_map(|p| [0, 1, 2].map(|k| (p[k] as u32 * p[3] as u32 / 255) as u8)).collect();
            image::save_buffer(path, &rgb, t.w, t.h, image::ExtendedColorType::Rgb8).unwrap();
        }
    }
}
