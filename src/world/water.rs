//! Contact with the same pools, canals and waterfalls as the renderer.
//! Keep the footprint and interpolated depth before uploading the level geometry.
use super::{
    level::build::{Level, Mat, Model, Power},
    puzzles::State,
    terrain::Waterfall,
};
use crate::types::*;
use glam::Vec3Swizzles;
use std::collections::HashMap;

struct Patch {
    corners: [Vec3; 3],
    depths: Vec3,
    gate: Option<(Power, bool)>,
}

impl Patch {
    fn surface(&self, p: Vec3, state: &State) -> Option<f32> {
        let [a, b, c] = self.corners;
        if p.y > a.y + 0.045 || self.gate.is_some_and(|(power, on)| state.powered(power) != on) {
            return None;
        }
        let (ab, ac, ap) = ((b - a).xz(), (c - a).xz(), (p - a).xz());
        let area = ab.perp_dot(ac);
        if area.abs() < 1e-6 {
            return None;
        }
        let (u, v) = (ap.perp_dot(ac) / area, ab.perp_dot(ap) / area);
        let bary = vec3(1.0 - u - v, u, v);
        if bary.min_element() < -1e-5 {
            return None;
        }
        let depth = bary.dot(self.depths);
        // Avoid soaking someone below another floor or on the dry side of a bank.
        if depth < 0.002 || a.y - p.y > depth + 0.055 {
            return None;
        }
        Some(a.y)
    }
}

type Cell = (i32, i32);
fn cell(p: Vec2) -> Cell {
    let key = (p * 0.5).floor().as_ivec2();
    (key.x, key.y)
}

#[derive(Default)]
pub(super) struct Water {
    patches: Vec<Patch>,
    cells: HashMap<Cell, Vec<usize>>,
    // A single triangle of open sea can span thousands of cells.
    large: Vec<usize>,
}

impl Water {
    pub fn new(level: &Level) -> Self {
        let mut water = Self::default();
        for chunk in &level.chunks {
            water.add(&chunk.model, None);
        }
        for c in &level.conduits {
            for (i, model) in c.models.iter().enumerate() {
                water.add(&level.models[*model], Some((c.power, i == 1)));
            }
        }
        water
    }

    fn add(&mut self, model: &Model, gate: Option<(Power, bool)>) {
        let Some(mesh) = model.get(&Mat::Water) else { return };
        for face in mesh.idx.chunks_exact(3) {
            let v = [face[0], face[1], face[2]].map(|i| &mesh.verts[i as usize]);
            let corners = v.map(|v| Vec3::from_array(v.pos));
            let depths = Vec3::from_array(v.map(|v| v.uv[0]));
            let id = self.patches.len();
            self.patches.push(Patch { corners, depths, gate });
            let [a, b, c] = corners.map(|p| p.xz());
            let (x0, z0) = cell(a.min(b).min(c));
            let (x1, z1) = cell(a.max(b).max(c));
            if (x1 - x0 + 1) * (z1 - z0 + 1) > 64 {
                self.large.push(id);
            } else {
                for x in x0..=x1 {
                    for z in z0..=z1 {
                        self.cells.entry((x, z)).or_default().push(id);
                    }
                }
            }
        }
    }

    pub fn surface(&self, p: Vec3, state: &State) -> Option<f32> {
        let local = self.cells.get(&cell(p.xz())).into_iter().flatten();
        local.chain(&self.large).filter_map(|&k| self.patches[k].surface(p, state)).max_by(f32::total_cmp)
    }

    /// Broad phase for an entire pose, including overhead reaches and dives.
    /// A false positive costs a few probes. Only the exact test can wet a garment.
    pub fn nearby(&self, feet: Vec3, falls: &[Waterfall]) -> bool {
        const REACH: f32 = 2.25;
        let (x0, z0) = cell(feet.xz() - Vec2::splat(REACH));
        let (x1, z1) = cell(feet.xz() + Vec2::splat(REACH));
        for x in x0..=x1 {
            for z in z0..=z1 {
                if self.cells.contains_key(&(x, z)) { return true }
            }
        }
        for &k in &self.large {
            let [a, b, c] = self.patches[k].corners;
            let p = feet.xz().clamp(a.min(b).min(c).xz(), a.max(b).max(c).xz());
            if p.distance_squared(feet.xz()) <= REACH * REACH && feet.y < a.y + REACH {
                return true;
            }
        }
        falls.iter().any(|w| feet.xz().distance_squared(w.top.xz()) <= (REACH + w.reach + 0.7 + w.width * 0.625).powi(2))
    }

    pub fn contact(&self, p: Vec3, state: &State, falls: &[Waterfall]) -> f32 {
        let pool = self.surface(p, state).map_or(0.0, |y| ((y + 0.045 - p.y) / 0.045).clamp(0.0, 1.0));
        falls.iter().map(|w| spray(w, p)).fold(pool, f32::max)
    }
}

/// Invert the sheet parametrisation in terrain. Spray fades out on both sides.
fn spray(w: &Waterfall, p: Vec3) -> f32 {
    let below = w.top.y - p.y;
    if below < -0.10 || below > w.drop + 0.15 {
        return 0.0;
    }
    let t = w.time_at_drop(below);
    let across = Vec3::Y.cross(w.out).dot(p - w.top);
    let u = (across / (w.width * (1.0 + t * 0.25))).clamp(-0.5, 0.5);
    let reach = 0.36 + 0.24 * t;
    (1.0 - p.distance(w.point(u, t)) / reach).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{chapter::Chapter, world::level::{self, build::Flag}};

    #[test]
    fn the_bank_and_the_floor_below_the_pool_stay_dry() {
        let level = level::build(Chapter::Prologue);
        let water = Water::new(&level);
        let state = State::new(&level);
        let wet = |p| water.contact(p, &state, &level.waterfalls);
        assert!(!water.nearby(vec3(0.0, 0.1, -6.0), &level.waterfalls));
        assert!(water.nearby(vec3(0.0, -1.1, 30.0), &level.waterfalls));
        assert!(wet(vec3(0.0, -1.1, 30.0)) > 0.99);
        assert_eq!(wet(vec3(0.0, -2.0, 30.0)), 0.0);
        assert_eq!(wet(vec3(0.0, -0.8, 30.0)), 0.0);
        assert_eq!(wet(vec3(0.0, -1.1, 12.0)), 0.0);
        let fall = &level.waterfalls[0];
        let centre = fall.point(-0.22, 0.42);
        assert!(water.nearby(centre - Vec3::Y * 1.5, &level.waterfalls));
        assert!(wet(centre) > 0.99);
        assert_eq!(wet(centre - fall.out * 1.5), 0.0);
    }

    #[test]
    fn every_waterfall_reaches_the_pool_in_front_of_the_cliff() {
        use crate::world::{World, physics::Physics};
        let mut ph = Physics::new();
        let world = World::from_level(level::build(Chapter::Prologue), &mut ph);
        ph.step(1.0 / 60.0);
        assert!(!world.level.waterfalls.is_empty());
        for w in &world.level.waterfalls {
            let foot = w.impact(0.0);
            let bank = ph.ray(foot + Vec3::Y * 2.0, Vec3::NEG_Y, 4.0).unwrap();
            assert!(bank.normal.y > 0.68 && bank.point.y < foot.y, "blocked at {foot:?}: {bank:?}");
            let pool = world.water.surface(foot, &world.state).unwrap();
            assert!((pool - foot.y).abs() < 1e-4);
            let contact = world.water_contact(bank.point).unwrap();
            let shoulder = bank.point + Vec3::Y * 1.30;
            assert!(contact(shoulder) > 0.38, "no spray at {shoulder:?}");
            assert_eq!(contact(shoulder + w.out * 1.2), 0.0);
        }
    }

    #[test]
    fn the_wadi_only_fills_after_the_sluices_open() {
        let level = level::build(Chapter::Court);
        let water = Water::new(&level);
        let mut state = State::new(&level);
        let bed = vec3(0.0, -1.1, 104.0);
        assert_eq!(water.contact(bed, &state, &level.waterfalls), 0.0);
        state.flags.insert(Flag::Flow);
        assert_eq!(water.contact(bed, &state, &level.waterfalls), 1.0);
        assert_eq!(water.contact(bed + Vec3::X * 4.0, &state, &level.waterfalls), 0.0);
    }
}
