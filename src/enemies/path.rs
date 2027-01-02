//! Ways around things. Steering only looks at the next step; here whoever has lost sight of her finds the way round the building, and
//! reinforcements find somewhere to come from that she cannot see. Nothing is marked in the levels: the floor is felt out with rays.
use super::steer::{self, flat};
use crate::{types::*, world::physics::Physics};
use std::collections::HashMap;

/// Distance between two places that are tried.
const CELL: f32 = 1.3;
/// Places that a search looks at before it gives up. Each costs some rays, and phones have to pay for them too.
const PURSUIT: usize = 150;
const ENTRY: usize = 260;
/// Nobody comes out of a place that is closer to her than this.
const APART: f32 = 8.0;

type Cell = (i32, i32);

/// The floor around `from`, place after place, the most promising one first.
struct Flood<'a> {
    ph: &'a Physics,
    radius: f32,
    origin: Vec3,
    /// Where each place lies, from which one it was reached and how long the way was.
    seen: HashMap<Cell, (Vec3, Cell, f32)>,
    open: Vec<(f32, Cell)>,
}
impl<'a> Flood<'a> {
    fn new(ph: &'a Physics, from: Vec3, radius: f32) -> Self {
        Self { ph, radius, origin: from, seen: HashMap::from([((0, 0), (from, (0, 0), 0.0))]), open: vec![(0.0, (0, 0))] }
    }
    /// The next place, after which its neighbours wait for their turn.
    fn next(&mut self, cost: impl Fn(Vec3) -> f32) -> Option<(Cell, Vec3)> {
        let best = (0..self.open.len()).min_by(|a, b| self.open[*a].0.total_cmp(&self.open[*b].0).then(self.open[*a].1.cmp(&self.open[*b].1)))?;
        let (_, cell) = self.open.swap_remove(best);
        let (at, _, way) = self.seen[&cell];
        for (x, z) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
            let to = (cell.0 + x, cell.1 + z);
            if self.seen.contains_key(&to) {
                continue;
            }
            let goal = self.origin + vec3(to.0 as f32, 0.0, to.1 as f32) * CELL;
            let step = flat(goal - at);
            let long = step.length();
            if !steer::clear(self.ph, at, step / long, self.radius) || !steer::visible(self.ph, at + Vec3::Y * 0.9, goal.with_y(at.y + 0.9)) {
                continue;
            }
            let Some(y) = steer::ground(self.ph, goal.with_y(at.y), 0.8) else { continue };
            let place = goal.with_y(y);
            self.seen.insert(to, (place, cell, way + long));
            self.open.push((way + long + cost(place), to));
        }
        Some((cell, at))
    }
    /// Back to where the search began, that place first.
    fn trail(&self, mut cell: Cell) -> Vec<Vec3> {
        let mut out = vec![];
        while cell != (0, 0) {
            let (at, before, _) = self.seen[&cell];
            out.push(at);
            cell = before;
        }
        out
    }
}

/// Places to go through to get close to `goal`, the last one first. `None` if there is no way, or a very long one.
pub fn pursue(ph: &Physics, from: Vec3, goal: Vec3, radius: f32) -> Option<Vec<Vec3>> {
    let mut flood = Flood::new(ph, from, radius);
    for _ in 0..PURSUIT {
        let (cell, at) = flood.next(|p| flat(goal - p).length() * 1.2)?;
        if flat(goal - at).length() < CELL * 1.1 && (goal.y - at.y).abs() < 1.2 {
            return Some(flood.trail(cell));
        }
    }
    None
}

/// Whether anything of somebody who stands at `p` shows from where she or the camera behind her is.
pub fn in_view(ph: &Physics, her: Vec3, p: Vec3) -> bool {
    let back = flat(her - p).normalize_or_zero() * 2.0;
    [her + Vec3::Y * 1.5, her + back + Vec3::Y * 2.2].into_iter()
        .any(|eye| [0.5, 1.1, 1.75].into_iter().any(|h| steer::visible(ph, eye, p + Vec3::Y * h)))
}

/// The closest place to `home` from where somebody can walk in without having been seen: the way from there, the last place first. Empty if
/// `home` itself is out of her sight. `None` if everything around it lies open.
pub fn entrance(ph: &Physics, home: Vec3, her: Vec3, radius: f32) -> Option<Vec<Vec3>> {
    let hidden = |p: Vec3| flat(p - her).length() > APART && !in_view(ph, her, p);
    let mut flood = Flood::new(ph, home, radius);
    for _ in 0..ENTRY {
        let (cell, at) = flood.next(|_| 0.0)?;
        if hidden(at) {
            let mut way = flood.trail(cell);
            way.reverse();
            if !way.is_empty() {
                way.insert(0, home);
            }
            return Some(way);
        }
    }
    None
}
