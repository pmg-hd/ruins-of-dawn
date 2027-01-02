//! Places to fight in: crowds that come in waves, and cover of the right height. See `docs/campaign/Encounters.md`.
//!
//! Kaia tucks in behind anything solid and enemies look for it by themselves, so nothing here is marked. What counts is the height: low cover
//! hides her and lets her shoot over it, tall cover only serves near its ends.
use super::{build::{Aabb, Builder, Encounter, Flag, Mat}, shapes::Frame3};
use crate::{types::*, world::{SpawnKind, physics::Surface, terrain}};

/// Height of cover that she can shoot over, and of cover that she has to lean out of.
pub const LOW: f32 = 1.06;
pub const TALL: f32 = 2.3;

impl Builder {
    /// Fight against many. Each wave has its own zone number, which nobody else may use. People run in from around the corner, stone gets up
    /// from its heap and spiders come down their thread. From four on, the next wave does not wait for the last one of this one.
    pub fn horde(&mut self, place: Aabb, waves: &[(u32, &[(SpawnKind, Vec3)])], seals: Option<Flag>, won: Flag) {
        let middle = ((place.lo + place.hi) * 0.5).with_y(0.0);
        for (zone, cast) in waves {
            for (kind, at) in *cast {
                self.spawn(*kind, *at, dir_yaw(middle - at.with_y(0.0)), *zone);
            }
        }
        self.level.encounters.push(Encounter { zone: place, waves: waves.iter().map(|w| w.0).collect(), seals, won });
    }

    /// What is left of a wall, `long` metres of it. `at` is on the floor; its faces look along `yaw`.
    pub fn ruined_cover(&mut self, mat: Mat, at: Vec3, yaw: f32, long: f32, tall: bool, seed: i32) {
        let (height, thick) = if tall { (TALL, 0.34) } else { (LOW, 0.30) };
        let turn = Quat::from_rotation_y(yaw);
        let count = (long / 0.85).round().max(2.0) as i32;
        let wide = long / count as f32;
        for k in 0..count {
            let h = |n: i32| terrain::hash(k, n, seed);
            // The ends have crumbled. Nowhere is it lower than what hides her.
            let edge = if k == 0 || k == count - 1 { 0.05 } else { 0.0 };
            let top = height + 0.10 * (h(1) - 0.5) - edge;
            let x = (k as f32 + 0.5) * wide - long * 0.5;
            let split = top * (0.42 + 0.16 * h(2));
            for (lo, hi, n) in [(-0.15, split, 3), (split, top, 4)] {
                let f = Frame3 { at: at + turn * vec3(x, (lo + hi) * 0.5, 0.03 * (h(n) - 0.5)), rot: turn * Quat::from_rotation_y(0.05 * (h(n + 4) - 0.5)) };
                let shade = 0.90 + 0.14 * h(n + 8);
                self.show_at(mat, f, vec3(wide * 0.5 - 0.008, (hi - lo) * 0.5, thick + 0.03 * h(n + 12)), Vec3::splat(shade));
            }
        }
        let hull = Frame3 { at: at + Vec3::Y * (height * 0.5 - 0.1), rot: turn };
        self.hull_at(hull, vec3(long * 0.5, height * 0.5 + 0.08, thick), Surface::Stone);
        // Fallen stones and what grows between them.
        for k in 0..3 {
            let h = |n: i32| terrain::hash(k, n, seed + 77);
            let side = if h(1) > 0.5 { 1.0 } else { -1.0 };
            let p = at + turn * vec3((h(2) - 0.5) * long * 1.1, 0.03, side * (thick + 0.22 + 0.25 * h(3)));
            let g = terrain::boulder(p, vec3(0.13 + 0.10 * h(4), 0.09 + 0.05 * h(5), 0.14 + 0.08 * h(6)), seed + k);
            self.buf(mat, p).append(&g, Mat4::IDENTITY);
        }
    }

    /// Outcrop of natural rock for open country, with steep flanks. `long` metres across `yaw`.
    pub fn rock_cover(&mut self, at: Vec3, yaw: f32, long: f32, tall: bool, seed: i32) {
        let (height, thick) = if tall { (TALL, 0.75) } else { (LOW, 0.55) };
        let turn = Quat::from_rotation_y(yaw);
        let count = (long / 1.1).round().max(1.0) as i32;
        for k in 0..count {
            let h = |n: i32| terrain::hash(k, n, seed);
            let x = (k as f32 + 0.5 - count as f32 * 0.5) * long / count as f32;
            let p = at + turn * vec3(x, height * 0.30, 0.0);
            let g = terrain::boulder(p, vec3(long / count as f32 * 0.5 + 0.34, height * (0.74 + 0.08 * h(1)), thick + 0.12 * h(2)), seed * 7 + k);
            self.buf(Mat::Rock, p).append(&g, Mat4::IDENTITY);
        }
        self.hull_at(Frame3 { at: at + Vec3::Y * (height * 0.5 - 0.1), rot: turn }, vec3(long * 0.5, height * 0.5 + 0.08, thick * 0.80), Surface::Stone);
    }
}
