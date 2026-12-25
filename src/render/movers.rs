//! Boxes around everything that moves. The shaders let them take light from the floor and the walls next to them, which the
//! precomputed light of `light.rs` cannot know about.
use super::store::Store;
use crate::types::*;

pub const MAX_MOVERS: usize = 12;
/// Things farther from the camera keep their light, in metres.
const RANGE: f32 = 32.0;
/// Metres around a body that it darkens, as in `lighting.wgsl`.
const REACH: f32 = 0.9;
/// Pieces this close together belong to one body.
const JOINT: f32 = 0.1;

/// How much farther away furniture counts than it is: whoever fights and whatever can be pushed comes first.
const YIELD: f32 = 12.0;
/// Metres over which the shadow of a body fades before another one takes its place.
const FADE: f32 = 3.0;

/// Pieces of one body, weighted by their volume.
#[derive(Clone, Copy)]
struct Body {
    lo: Vec3,
    hi: Vec3,
    weight: f32,
    sum: Vec3,
    squares: Vec3,
    furniture: bool,
}

impl Body {
    fn new(center: Vec3, half: Vec3, furniture: bool) -> Self {
        let weight = half.max(Vec3::splat(0.02)).element_product();
        let squares = (center * center + half * half / 3.0) * weight;
        Self { lo: center - half, hi: center + half, weight, sum: center * weight, squares, furniture }
    }

    fn touches(&self, o: &Body) -> bool { (self.lo - JOINT).cmple(o.hi).all() && (self.hi + JOINT).cmpge(o.lo).all() }

    fn join(&mut self, o: &Body) {
        (self.lo, self.hi) = (self.lo.min(o.lo), self.hi.max(o.hi));
        (self.weight, self.sum, self.squares) = (self.weight + o.weight, self.sum + o.sum, self.squares + o.squares);
        self.furniture &= o.furniture;
    }

    /// Small things in the hands or on the back of a figure.
    fn carried_by(&self, figure: &Body) -> bool {
        const ARM: f32 = 0.9;
        let gap = (self.sum / self.weight - figure.sum / figure.weight).with_y(0.0).length();
        (self.hi - self.lo).max_element() < ARM && gap < ARM && self.lo.y < figure.hi.y + ARM && self.hi.y > figure.lo.y
    }

    /// The nearest bodies have the lowest rank.
    fn rank(&self, eye: Vec3) -> f32 { eye.distance(eye.clamp(self.lo, self.hi)) + if self.furniture { YIELD } else { 0.0 } }

    /// Core and radius of a rounded box. Limbs and weapons that stick out hardly count, but the box reaches down to the feet.
    /// With less than all of its `strength` the radius shrinks, and the shadow fades.
    fn rounded(&self, strength: f32) -> [[f32; 4]; 2] {
        let mean = self.sum / self.weight;
        let half = ((self.squares / self.weight - mean * mean).max(Vec3::ZERO) * 3.0).map(f32::sqrt);
        let (lo, hi) = ((mean - half).with_y(self.lo.y), mean + half);
        let half = (hi - lo) * 0.5;
        let radius = (half.min_element() * 0.8).clamp(0.12, 0.6);
        let core = (half - radius).max(Vec3::ZERO);
        let end = core.length() + radius + REACH;
        [((lo + hi) * 0.5).extend(radius * strength).to_array(), core.extend(end * end).to_array()]
    }
}

/// Scenery stands where it was built; whatever has a place of its own can move.
pub fn moves(d: &Draw) -> bool { d.xf != Mat4::IDENTITY }

/// Core box (centre, w = radius around it) and half its size (w = squared distance where its effect ends): the `most` nearest ones.
pub fn boxes(f: &Frame, store: &Store, most: usize) -> Vec<[[f32; 4]; 2]> {
    let eye = f.camera.eye;
    let ahead = (f.camera.target - eye).normalize_or(Vec3::Z);
    let mut bodies: Vec<Body> = vec![];
    for d in f.draws.iter().filter(|d| moves(d) && d.dissolve < 0.5) {
        let Some(mesh) = store.meshes.get(d.mesh.0 as usize).filter(|m| m.has_opaque && !m.foliage) else { continue };
        let bounds = mesh.bounds.transform(&d.xf);
        let gap = bounds.center - eye;
        let behind = gap.dot(ahead) < -(bounds.radius + REACH);
        if !(0.15..5.0).contains(&bounds.radius) || gap.length() > RANGE + bounds.radius || behind {
            continue;
        }
        let m = glam::Mat3::from_mat4(d.xf);
        let half = m.x_axis.abs() * mesh.half.x + m.y_axis.abs() * mesh.half.y + m.z_axis.abs() * mesh.half.z;
        let mut body = Body::new(bounds.center, half, mesh.furniture);
        while let Some(k) = bodies.iter().position(|b| b.touches(&body)) {
            body.join(&bodies.swap_remove(k));
        }
        bodies.push(body);
    }
    let figure = |d: &SkinnedDraw| {
        let mesh = store.skinned.get(d.mesh.0 as usize)?;
        Some(Body::new(mesh.bounds.transform(d.palette.first()?).center, vec3(0.24, mesh.half.y, 0.24), false))
    };
    let figures: Vec<Body> = f.skinned.iter().filter_map(figure).collect();
    nearest(&figures, bodies, eye, most.min(MAX_MOVERS)).iter().map(|(b, strength)| b.rounded(*strength)).collect()
}

/// All figures, and then the bodies next to the camera. Each has faded away by the time it has to make room for another one.
fn nearest(figures: &[Body], mut others: Vec<Body>, eye: Vec3, most: usize) -> Vec<(Body, f32)> {
    others.retain(|b| !figures.iter().any(|f| b.carried_by(f)));
    others.sort_by(|a, b| a.rank(eye).total_cmp(&b.rank(eye)));
    let room = most.saturating_sub(figures.len());
    let end = others.get(room).map_or(RANGE, |b| b.rank(eye).min(RANGE));
    let faded = others.into_iter().take(room).map(|b| (b, ((end - b.rank(eye)) / FADE).clamp(0.0, 1.0))).filter(|(_, strength)| *strength > 0.0);
    figures.iter().take(most).map(|b| (*b, 1.0)).chain(faded).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_make_a_body() {
        let mut body = Body::new(vec3(0.0, 1.4, 0.0), vec3(0.4, 0.5, 0.3), false);
        let leg = Body::new(vec3(0.2, 0.45, 0.0), vec3(0.1, 0.45, 0.1), false);
        assert!(body.touches(&leg) && !body.touches(&Body::new(Vec3::X * 2.0, Vec3::splat(0.5), false)));
        body.join(&leg);
        let [core, half] = body.rounded(1.0);
        assert!((core[1] - core[3] - half[1]).abs() < 1e-4, "stands on its feet");
        assert!(half[0] + core[3] < 0.5 && core[1] + half[1] + core[3] > 1.6);
    }

    #[test]
    fn whoever_fights_comes_first() {
        let kaia = Body::new(vec3(0.0, 0.8, 4.0), vec3(0.24, 0.8, 0.24), false);
        let pistol = |x: f32| Body::new(vec3(x, 1.0, 4.4), vec3(0.05, 0.1, 0.2), false);
        let block = Body::new(vec3(0.0, 0.5, 5.0), vec3(0.7, 0.5, 0.7), false);
        let stone = Body::new(vec3(1.5, 1.0, 3.0), vec3(0.3, 1.0, 0.3), true);
        let guardian = |z: f32| Body::new(vec3(0.0, 1.2, z), vec3(0.6, 1.2, 0.5), false);
        let at = |found: &[(Body, f32)]| found.iter().map(|(b, k)| (b.sum.z / b.weight, *k)).collect::<Vec<_>>();
        let others = vec![pistol(-0.4), stone, guardian(12.0), pistol(0.4), block];
        let found = nearest(&[kaia], others.clone(), Vec3::ZERO, 3);
        assert!(at(&found).iter().map(|b| b.0.round()).eq([4.0, 5.0, 12.0]), "{:?}", at(&found));
        // The one that has to go next hardly shows any more.
        let found = nearest(&[kaia], [others, vec![guardian(11.9)]].concat(), Vec3::ZERO, 3);
        assert!(at(&found).last().is_some_and(|b| b.1 < 0.1), "{:?}", at(&found));
    }
}
