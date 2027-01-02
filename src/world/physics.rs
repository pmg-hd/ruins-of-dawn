//! Collision world on top of rapier3d's geometry layer (parry). Only `loose.rs` uses rapier as well, for things that do not count
//! here: they read this world and never become part of it.
//!
//! Nothing here is a dynamic body: the level is boxes and triangle meshes, some of them kinematic, and characters are capsules
//! moved by [`Physics::move_capsule`]. That needs a BVH and exact proximity queries, not a solver.
//!
//! How a character stands: the lower `STEP_UP` metres have no side collision and the feet are placed by rays. A step or a seam
//! between two boxes therefore never pushes sideways, and slopes give the same height every frame, without jitter.
use crate::types::*;
use std::sync::Arc;
use rapier3d::parry::{
    bounding_volume::Aabb,
    math as pm,
    partitioning::Bvh,
    query::{PointQuery, Ray, RayCast, ShapeCastOptions, cast_shapes},
    shape::{Ball, Cuboid, SharedShape, TriMesh, Triangle},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Surface {
    #[default]
    Stone,
    Grass,
    Wood,
    Water,
    Metal,
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub col: ColId,
    pub surface: Surface,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Moved {
    pub pos: Vec3,
    pub grounded: bool,
    pub ground_normal: Vec3,
    pub surface: Surface,
    /// Normal of the touched wall.
    pub wall: Option<Vec3>,
    pub ceiling: bool,
    /// Displacement of the platform underfoot during this step. Already included in `pos`.
    pub platform: Vec3,
}

/// Highest step climbed without jumping.
pub const STEP_UP: f32 = 0.35;
/// Side collision starts here while walking: a little above the step so both limits never fight.
const WALK_CLEARANCE: f32 = STEP_UP + 0.02;
/// Same in the air, so jumps do not turn into free steps.
const AIR_CLEARANCE: f32 = 0.12;
/// cos 50.5 degrees: 50 is walkable even with rounding errors.
const WALKABLE: f32 = 0.636;
/// How far below or above the feet may trail the real ground while a step is smoothed.
const MAX_LAG: f32 = 0.25;
/// Larger jumps in one step are teleports and do not carry passengers.
const TELEPORT: f32 = 1.0;
const TOUCH: f32 = 1e-4;

enum Shape {
    Box(Cuboid),
    /// Shared with the loose things, which collide with the same triangles.
    Mesh(Arc<TriMesh>),
}
struct Collider {
    shape: Shape,
    pose: pm::Pose,
    /// Poses at the last two calls to `step`; their difference carries passengers.
    at_step: pm::Pose,
    before: pm::Pose,
    enabled: bool,
    surface: Surface,
}
impl Collider {
    fn aabb(&self) -> Aabb {
        match &self.shape {
            Shape::Box(b) => b.aabb(&self.pose),
            Shape::Mesh(m) => m.aabb(&self.pose),
        }
    }
    fn contains(&self, p: Vec3) -> bool {
        matches!(&self.shape, Shape::Box(b) if b.contains_point(&self.pose, to(p)))
    }
    fn ray(&self, r: &Ray, max: f32) -> Option<(f32, pm::Vector)> {
        let hit = match &self.shape {
            Shape::Box(b) => b.cast_ray_and_get_normal(&self.pose, r, max, true),
            Shape::Mesh(m) => m.cast_ray_and_get_normal(&self.pose, r, max, true),
        }?;
        Some((hit.time_of_impact, hit.normal))
    }
}

pub(super) fn to(v: Vec3) -> pm::Vector {
    v.to_array().into()
}
pub(super) fn from(v: pm::Vector) -> Vec3 {
    v.to_array().into()
}
pub(super) fn pose(p: Vec3, r: Quat) -> pm::Pose {
    pm::Pose::from_parts(to(p), pm::Rotation::from_array(r.normalize().to_array()))
}
fn flat(v: Vec3) -> Vec3 {
    vec3(v.x, 0.0, v.z)
}

/// Convex piece of the level, gathered once per move.
enum Piece<'a> {
    Box(&'a Cuboid, &'a pm::Pose),
    Tri(Triangle),
}
/// Overlap between a capsule and a piece: moving `depth` along `normal` separates them.
#[derive(Clone, Copy)]
struct Contact {
    normal: Vec3,
    depth: f32,
}

impl Piece<'_> {
    /// Closest point of the piece, and whether `p` is inside of it.
    fn project(&self, p: Vec3) -> (Vec3, bool) {
        let r = match self {
            Piece::Box(b, m) => b.project_point(m, to(p), false),
            Piece::Tri(t) => t.project_local_point(to(p), false),
        };
        (from(r.point), r.is_inside)
    }
    fn normal(&self) -> Vec3 {
        match self {
            Piece::Tri(t) => t.normal().map_or(Vec3::Y, from),
            Piece::Box(..) => Vec3::Y,
        }
    }

    /// Contact with the capsule around the vertical segment that starts at `a`. The distance from a point of the segment to a
    /// convex piece is a convex function, so bisecting its slope finds the closest point exactly.
    fn contact(&self, a: Vec3, len: f32, radius: f32) -> Option<Contact> {
        let at = |t: f32| a + Vec3::Y * (len * t);
        let slope = |t: f32| {
            let p = at(t);
            let (q, inside) = self.project(p);
            if inside { 0.0 } else { p.y - q.y }
        };
        let t = if slope(0.0) >= 0.0 {
            0.0
        } else if slope(1.0) <= 0.0 {
            1.0
        } else {
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..18 {
                let m = (lo + hi) * 0.5;
                if slope(m) < 0.0 { lo = m } else { hi = m }
            }
            (lo + hi) * 0.5
        };
        let p = at(t);
        let (q, inside) = self.project(p);
        let d = p - q;
        let dist = d.length();
        if inside && matches!(self, Piece::Box(..)) {
            return Some(Contact { normal: (-d).normalize_or(self.normal()), depth: radius + dist });
        }
        (dist < radius).then(|| Contact { normal: if dist > 1e-5 { d / dist } else { self.normal() }, depth: radius - dist })
    }
}

#[derive(Clone, Copy)]
struct Ground {
    y: f32,
    normal: Vec3,
    col: ColId,
    surface: Surface,
    walkable: bool,
}
/// Capsule being moved.
#[derive(Clone, Copy)]
struct Body {
    radius: f32,
    height: f32,
}
impl Body {
    /// Bottom of the segment and its length for a capsule that ignores the first `clearance` metres above the feet.
    fn segment(&self, feet: Vec3, clearance: f32) -> (Vec3, f32) {
        let clearance = clearance.min(self.height - 2.0 * self.radius).max(0.0);
        (feet + Vec3::Y * (clearance + self.radius), (self.height - clearance - 2.0 * self.radius).max(0.0))
    }
    /// How far from the centre the feet still find support when standing over an edge.
    fn foot(&self) -> f32 {
        (self.radius * 0.5).min(0.2)
    }
}

#[derive(Default)]
pub struct Physics {
    cols: Vec<Collider>,
    bvh: Bvh,
    /// Water where only swimmers go. Empty where the level of the water changes.
    pub lakes: Vec<(Vec3, Vec3)>,
    /// What moved, came or went since the last `step`.
    stirred: Vec<u32>,
}
impl Physics {
    /// Whether the floor at `p` lies under more water than somebody on foot can wade.
    pub fn drowned(&self, p: Vec3) -> bool {
        self.lakes.iter().any(|(lo, hi)| p.cmpge(*lo - Vec3::Y).all() && p.cmple(*hi).all() && hi.y - p.y > 1.15)
    }
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, shape: Shape, pose: pm::Pose, surface: Surface) -> ColId {
        let id = self.cols.len() as u32;
        let c = Collider { shape, pose, at_step: pose, before: pose, enabled: true, surface };
        self.bvh.insert(c.aabb(), id);
        self.cols.push(c);
        ColId(id)
    }
    pub fn add_box(&mut self, center: Vec3, half: Vec3, rot: Quat, s: Surface) -> ColId {
        self.add(Shape::Box(Cuboid::new(to(half.abs().max(Vec3::splat(1e-3))))), pose(center, rot), s)
    }
    /// World-space triangles, visible from both sides. An empty or broken mesh becomes a disabled collider.
    pub fn add_mesh(&mut self, verts: &[Vec3], idx: &[u32], s: Surface) -> ColId {
        let solid = |t: &[u32]| {
            let p = |i: usize| verts.get(t[i] as usize).copied().filter(|v| v.is_finite());
            matches!((p(0), p(1), p(2)), (Some(a), Some(b), Some(c)) if (b - a).cross(c - a).length() > 1e-8)
        };
        let tris: Vec<[u32; 3]> = idx.chunks_exact(3).filter(|t| solid(t)).map(|t| [t[0], t[1], t[2]]).collect();
        let points = verts.iter().map(|v| to(if v.is_finite() { *v } else { Vec3::ZERO })).collect();
        match TriMesh::new(points, tris) {
            Ok(m) => self.add(Shape::Mesh(Arc::new(m)), pose(Vec3::ZERO, Quat::IDENTITY), s),
            Err(_) => {
                let c = self.add_box(Vec3::ZERO, Vec3::ZERO, Quat::IDENTITY, s);
                self.set_enabled(c, false);
                c
            }
        }
    }
    /// Takes effect at once for queries; characters standing on it are carried on their next move after `step`.
    pub fn set_pose(&mut self, c: ColId, pos: Vec3, rot: Quat) {
        let Some(col) = self.cols.get_mut(c.0 as usize) else { return };
        if !pos.is_finite() || !rot.is_finite() {
            return;
        }
        let now = pose(pos, rot);
        if now != col.pose {
            self.stirred.push(c.0);
        }
        col.pose = now;
        if col.enabled {
            self.bvh.insert(col.aabb(), c.0)
        }
    }
    pub fn set_enabled(&mut self, c: ColId, on: bool) {
        let Some(col) = self.cols.get_mut(c.0 as usize) else { return };
        if col.enabled == on {
            return;
        }
        col.enabled = on;
        self.stirred.push(c.0);
        if on { self.bvh.insert(col.aabb(), c.0) } else { self.bvh.remove(c.0) }
    }
    /// Call once per fixed step, after the `set_pose` calls.
    pub fn step(&mut self, _dt: f32) {
        self.stirred.clear();
        for c in &mut self.cols {
            c.before = c.at_step;
            c.at_step = c.pose
        }
    }

    /// Nearest hit. Boxes that contain the origin are ignored, so a query may start inside of an object.
    pub fn ray(&self, o: Vec3, dir: Vec3, max: f32) -> Option<Hit> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO || !o.is_finite() {
            return None;
        }
        let ray = Ray::new(to(o), to(dir));
        let test = |id: u32, best: f32| {
            self.cols[id as usize].ray(&ray, best).filter(|h| h.0 > 0.0 || !self.cols[id as usize].contains(o)).map(|h| h.0)
        };
        let (id, t) = self.bvh.cast_ray(&ray, max, test)?;
        let c = &self.cols[id as usize];
        let (_, normal) = c.ray(&ray, max)?;
        Some(Hit { t, point: o + dir * t, normal: from(normal), col: ColId(id), surface: c.surface })
    }
    /// `point` is where the sphere touches and `t` how far its centre travelled; `t` = 0 when it starts overlapping something.
    pub fn sphere_cast(&self, o: Vec3, dir: Vec3, r: f32, max: f32) -> Option<Hit> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO || !o.is_finite() {
            return None;
        }
        let (a, b) = (o, o + dir * max);
        let reach = Aabb::new(to(a.min(b) - r), to(a.max(b) + r));
        let (ball, start) = (Ball::new(r), pm::Pose::from_translation(to(o)));
        let mut opt = ShapeCastOptions::with_max_time_of_impact(max);
        let mut best: Option<Hit> = None;
        for id in self.bvh.intersect_aabb(&reach) {
            let c = &self.cols[id as usize];
            let (shape, zero): (&dyn rapier3d::parry::shape::Shape, _) = (
                match &c.shape {
                    Shape::Box(b) => b,
                    Shape::Mesh(m) => &**m,
                },
                pm::Vector::ZERO,
            );
            let Ok(Some(h)) = cast_shapes(&c.pose, zero, shape, &start, to(dir), &ball, opt) else { continue };
            if best.is_some_and(|b| b.t <= h.time_of_impact) {
                continue;
            }
            opt.max_time_of_impact = h.time_of_impact;
            // The witness of the ball is exact, unlike the normal of a grazing hit on a mesh edge.
            let point = from(c.pose.transform_point(h.witness1));
            let normal = (o + dir * h.time_of_impact - point).normalize_or(from(c.pose.rotation * h.normal1));
            best = Some(Hit { t: h.time_of_impact, point, normal, col: ColId(id), surface: c.surface });
        }
        best
    }
    /// Distance an oriented box can travel before touching anything except `ignore`. Used by pushable blocks.
    pub fn box_cast(&self, center: Vec3, half: Vec3, rot: Quat, dir: Vec3, max: f32, ignore: &[ColId]) -> f32 {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return 0.0;
        }
        let (shape, start) = (Cuboid::new(to(half)), pose(center, rot));
        let reach = shape.aabb(&start);
        let end = Aabb::new(reach.mins + to(dir * max), reach.maxs + to(dir * max));
        let all = Aabb::new(reach.mins.min(end.mins), reach.maxs.max(end.maxs));
        self.bvh.intersect_aabb(&all).filter(|id| !ignore.contains(&ColId(*id))).fold(max, |best, id| {
            let c = &self.cols[id as usize];
            let other: &dyn rapier3d::parry::shape::Shape = match &c.shape {
                Shape::Box(b) => b,
                Shape::Mesh(m) => &**m,
            };
            let opt = ShapeCastOptions::with_max_time_of_impact(best);
            cast_shapes(&c.pose, pm::Vector::ZERO, other, &start, to(dir), &shape, opt)
                .ok()
                .flatten()
                .map_or(best, |h| h.time_of_impact.min(best))
        })
    }

    fn pieces(&self, min: Vec3, max: Vec3) -> Vec<Piece<'_>> {
        let mut out = vec![];
        for id in self.bvh.intersect_aabb(&Aabb::new(to(min), to(max))) {
            let c = &self.cols[id as usize];
            match &c.shape {
                Shape::Box(b) => out.push(Piece::Box(b, &c.pose)),
                Shape::Mesh(m) => {
                    let local = Aabb::new(to(min), to(max)).transform_by(&c.pose.inverse());
                    out.extend(m.bvh().intersect_aabb(&local).map(|i| Piece::Tri(m.triangle(i).transformed(&c.pose))));
                }
            }
        }
        out
    }

    /// Pushes a capsule out of everything, deepest contact first so that seams between coplanar faces never catch it.
    /// `walking` slides along walls horizontally only. `None` when there is no free place nearby.
    fn resolve(&self, feet: Vec3, b: Body, clearance: f32, walking: bool, mut touched: impl FnMut(Vec3)) -> Option<Vec3> {
        let (lo, len) = b.segment(feet, clearance);
        let reach = Vec3::splat(b.radius + 0.3);
        let pieces = self.pieces(lo - reach, lo + Vec3::Y * len + reach);
        let mut off = Vec3::ZERO;
        for _ in 0..10 {
            let deepest = pieces.iter().filter_map(|p| p.contact(lo + off, len, b.radius)).max_by(|a, b| a.depth.total_cmp(&b.depth));
            let Some(c) = deepest.filter(|c| c.depth > TOUCH) else { return Some(feet + off) };
            touched(c.normal);
            let side = flat(c.normal);
            if !walking {
                off += c.normal * c.depth
            } else if side.length() > 0.2 {
                off += side.normalize() * (c.depth / side.length()).min(b.radius)
            } else if c.depth < 0.02 {
                return Some(feet + off);
            }
            // Grazes the floor or the ceiling: the feet decide the height.
            else {
                return None;
            }
            if off.length() > b.radius * 2.0 + 0.6 {
                return None;
            }
        }
        let rest = pieces.iter().filter_map(|p| p.contact(lo + off, len, b.radius)).map(|c| c.depth).fold(0.0, f32::max);
        (rest < 0.01).then_some(feet + off)
    }

    /// Support between `up` above and `down` below the feet. The centre decides; the rim only holds her over an edge.
    fn ground(&self, feet: Vec3, foot: f32, up: f32, down: f32) -> Option<Ground> {
        let probe = |x: f32, z: f32| {
            let h = self.ray(feet + vec3(x, up, z), Vec3::NEG_Y, up + down)?;
            Some(Ground { y: h.point.y, normal: h.normal, col: h.col, surface: h.surface, walkable: h.normal.y > WALKABLE })
        };
        // The second try covers a ray that slips exactly between two triangles.
        let center = probe(0.0, 0.0).or_else(|| probe(0.002, 0.003));
        if center.is_some_and(|g| g.walkable) {
            return center;
        }
        let rim = (0..8).filter_map(|i| {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            probe(s * foot, c * foot)
        });
        rim.filter(|g| g.walkable).max_by(|a, b| a.y.total_cmp(&b.y)).or(center)
    }

    /// Height and normal of the nearest floor around the height of `p`, for the feet that are drawn.
    pub fn ground_near(&self, p: Vec3) -> Option<(f32, Vec3)> {
        self.ray(p + Vec3::Y * 0.42, Vec3::NEG_Y, 0.9).map(|h| (h.point.y, h.normal))
    }

    /// Displacement during the last `step` of the point of `c` that is now at `p`.
    pub fn motion(&self, c: ColId, p: Vec3) -> Vec3 {
        let Some(c) = self.cols.get(c.0 as usize) else { return Vec3::ZERO };
        if c.before == c.at_step {
            return Vec3::ZERO;
        }
        // `p` is where the passenger was before the platform moved.
        let d = from(c.at_step.transform_point(c.before.inverse_transform_point(to(p)))) - p;
        if d.length() < TELEPORT { d } else { Vec3::ZERO }
    }

    // ---------- For the loose things ----------

    /// Colliders that changed since the last `step`, each once.
    pub(super) fn stirred(&self) -> Vec<u32> {
        let mut all = self.stirred.clone();
        all.sort_unstable();
        all.dedup();
        all
    }
    /// Colliders whose boxes touch this one, in order.
    pub(super) fn around(&self, lo: Vec3, hi: Vec3) -> Vec<u32> {
        let mut all: Vec<u32> = self.bvh.intersect_aabb(&Aabb::new(to(lo), to(hi))).collect();
        all.sort_unstable();
        all
    }
    /// Shape of a collider, its pose and whether it is there.
    pub(super) fn solid(&self, id: u32) -> (SharedShape, pm::Pose, bool) {
        let c = &self.cols[id as usize];
        let shape = match &c.shape {
            Shape::Box(b) => SharedShape::new(*b),
            Shape::Mesh(m) => SharedShape(m.clone()),
        };
        (shape, c.pose, c.enabled)
    }
    pub(super) fn place(&self, id: u32) -> (pm::Pose, bool) {
        let c = &self.cols[id as usize];
        (c.pose, c.enabled)
    }
    /// How far a collider has gone since the last `step`.
    pub(super) fn stride(&self, id: u32) -> pm::Pose {
        let c = &self.cols[id as usize];
        c.pose * c.at_step.inverse()
    }
    pub(super) fn bounds(&self, id: u32) -> (Vec3, Vec3) {
        let b = self.cols[id as usize].aabb();
        (from(b.mins), from(b.maxs))
    }

    /// Vertical capsule with `pos` at the feet: steps up to 0.35 m, slopes up to 50 degrees.
    ///
    /// With `was_grounded` and no upward `delta` it walks: it follows the ground, rides platforms and ignores `delta.y` until the
    /// ground ends. Otherwise it flies and lands on whatever is walkable. Steps are smoothed, so `pos.y` may trail the ground for
    /// a few frames.
    pub fn move_capsule(&self, pos: Vec3, radius: f32, height: f32, delta: Vec3, was_grounded: bool) -> Moved {
        let mut m = Moved { pos, ..Default::default() };
        if !pos.is_finite() || !delta.is_finite() {
            return m;
        }
        let b = Body { radius, height: height.max(radius * 2.0) };
        let mut left = delta;
        let start = if was_grounded && delta.y <= 1e-4 {
            self.ground(pos, b.foot(), WALK_CLEARANCE + 0.03, WALK_CLEARANCE).filter(|g| g.walkable)
        } else {
            None
        };
        if let Some(g) = start {
            m.platform = self.motion(g.col, vec3(pos.x, g.y, pos.z));
            m.pos += m.platform;
            left = self.walk(&mut m, g, b, delta);
        }
        if !m.grounded {
            self.fly(&mut m, b, left)
        }
        m
    }

    /// Returns the displacement left when the ground ends.
    fn walk(&self, m: &mut Moved, start: Ground, b: Body, delta: Vec3) -> Vec3 {
        let (run, mut g) = (flat(delta), start);
        // The platform may have moved after its motion was measured (a block pushed this very step).
        if let Some(h) = self.ground(m.pos.with_y(g.y), b.foot(), STEP_UP, STEP_UP).filter(|h| h.walkable) {
            g = h
        }
        // In short strides: on steep stairs the one after the next riser comes within reach before she stands on the next tread.
        let n = (run.length() / (b.radius * 0.17)).ceil().clamp(1.0, 256.0);
        let d = run / n;
        for k in 0..n as u32 {
            let from = m.pos;
            let mut wall = None;
            let mut slide = |p: Vec3| {
                self.resolve(p.with_y(g.y), b, WALK_CLEARANCE, true, |c| {
                    if flat(c).length() > 0.2 {
                        wall = Some(c)
                    }
                })
                .unwrap_or(from)
            };
            let mut p = slide(from + d);
            let mut next = self.ground(p.with_y(g.y), b.foot(), WALK_CLEARANCE + 0.03, WALK_CLEARANCE);
            let steep = |n: Option<Ground>| n.filter(|h| !h.walkable && h.y > g.y + 0.01);
            if let Some(s) = steep(next) {
                // Too steep to climb: it acts as a wall.
                let side = flat(s.normal).normalize_or_zero();
                p = slide(from + d - side * d.dot(side).min(0.0));
                next = self.ground(p.with_y(g.y), b.foot(), WALK_CLEARANCE + 0.03, WALK_CLEARANCE);
                if steep(next).is_some() {
                    p = from;
                    next = Some(g)
                }
                wall = Some(s.normal);
            }
            m.wall = wall.or(m.wall);
            m.pos = vec3(p.x, from.y, p.z);
            match next.filter(|h| h.walkable) {
                Some(h) => g = h,
                None => {
                    m.pos.y = m.pos.y.max(g.y);
                    return delta - d * (k + 1) as f32;
                }
            }
        }
        m.grounded = true;
        (m.ground_normal, m.surface) = (g.normal, g.surface);
        // Slopes are followed exactly; anything faster than that is a step and gets smoothed.
        let rate = run.length() * 1.3 + 0.04;
        let gap = g.y - m.pos.y;
        if gap.abs() > TOUCH {
            m.pos.y = (m.pos.y + gap.clamp(-rate, rate)).clamp(g.y - MAX_LAG, g.y + MAX_LAG)
        }
        Vec3::ZERO
    }

    fn fly(&self, m: &mut Moved, b: Body, delta: Vec3) {
        let n = (delta.length() / (b.radius * 0.4).min(0.12)).ceil().clamp(1.0, 400.0);
        let d = delta / n;
        // On a steep-ish but walkable slope the round body touches before the feet do.
        let early = (b.radius * (1.0 / WALKABLE - 1.0) - AIR_CLEARANCE).max(0.0) + 0.02;
        for k in 0..n as u32 {
            let from = m.pos;
            let mut on_slope = false;
            let touched = |c: Vec3| {
                if c.y > WALKABLE {
                    on_slope = true
                } else if c.y < -0.5 {
                    m.ceiling = true
                } else {
                    m.wall = Some(c)
                }
            };
            m.pos = self.resolve(from + d, b, AIR_CLEARANCE, false, touched).unwrap_or(from);
            if d.y > 0.0 {
                continue;
            }
            // A little more than the clearance: resting on a lip, the feet are exactly that far below the floor.
            let up = AIR_CLEARANCE + 0.03 + (from.y - m.pos.y).max(0.0);
            let Some(g) = self.ground(m.pos, b.foot(), up, if on_slope { early } else { 0.005 }).filter(|g| g.walkable) else { continue };
            m.pos.y = g.y;
            (m.grounded, m.ground_normal, m.surface) = (true, g.normal, g.surface);
            let rest = flat(d) * (n - 1.0 - k as f32);
            if rest.length() > 1e-5 {
                self.walk(m, g, b, rest);
            }
            return;
        }
    }

    /// Room for a character standing at `pos`. Touching the floor, a step or a wall does not count as blocked.
    pub fn capsule_free(&self, pos: Vec3, radius: f32, height: f32) -> bool {
        let b = Body { radius, height };
        let (lo, len) = b.segment(pos, AIR_CLEARANCE);
        let reach = Vec3::splat(radius);
        self.pieces(lo - reach, lo + Vec3::Y * len + reach).iter().all(|p| p.contact(lo, len, radius).is_none_or(|c| c.depth < 0.03))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const R: f32 = 0.32;
    const H: f32 = 1.65;
    const DT: f32 = 1.0 / 60.0;
    const RUN: f32 = 5.2 * DT;

    fn world(boxes: &[(Vec3, Vec3)]) -> Physics {
        let mut ph = Physics::new();
        for (c, h) in boxes {
            ph.add_box(*c, *h, Quat::IDENTITY, Surface::Stone);
        }
        ph
    }
    fn floor() -> (Vec3, Vec3) {
        (vec3(0.0, -0.5, 0.0), vec3(50.0, 0.5, 50.0))
    }
    /// Walks for `n` steps and returns every result.
    fn walk(ph: &Physics, mut p: Vec3, d: Vec3, n: usize) -> Vec<Moved> {
        let mut g = true;
        (0..n)
            .map(|_| {
                let m = ph.move_capsule(p, R, H, d, g);
                p = m.pos;
                g = m.grounded;
                m
            })
            .collect()
    }
    fn ramp(degrees: f32) -> Physics {
        let mut ph = world(&[floor()]);
        let l = 12.0;
        let (h, z) = (l * degrees.to_radians().sin(), l * degrees.to_radians().cos());
        ph.add_mesh(
            &[vec3(-4.0, 0.0, 2.0), vec3(4.0, 0.0, 2.0), vec3(4.0, h, 2.0 + z), vec3(-4.0, h, 2.0 + z)],
            &[0, 2, 1, 0, 3, 2],
            Surface::Grass,
        );
        ph
    }

    #[test]
    fn idle_is_perfectly_still() {
        for deg in [10.0, 30.0, 45.0, 50.0] {
            let ph = ramp(deg);
            let p = ph.move_capsule(vec3(0.3, 3.0 * f32::tan(deg.to_radians()) + 0.05, 5.0), R, H, vec3(0.0, -0.1, 0.0), true);
            assert!(p.grounded, "{deg}");
            let v = walk(&ph, p.pos, vec3(0.0, -0.1, 0.0), 120);
            assert!(v.iter().all(|m| m.grounded && m.pos == v[0].pos), "{deg}: {:?} -> {:?}", v[0].pos, v[119].pos);
        }
    }
    #[test]
    fn slopes_up_to_50_are_walked_smoothly_both_ways() {
        for deg in [15.0f32, 35.0, 50.0] {
            let ph = ramp(deg);
            let up = walk(&ph, vec3(0.0, 0.0, 1.0), Vec3::Z * RUN, 70);
            assert!(up.iter().all(|m| m.grounded && m.wall.is_none()), "{deg}");
            let last = up.last().unwrap().pos;
            assert!(
                (last.z - 1.0 - 70.0 * RUN).abs() < 1e-3 && (last.y - (last.z - 2.0) * deg.to_radians().tan()).abs() < 0.01,
                "{deg} {last}"
            );
            let rise = |a: &Moved, b: &Moved| b.pos.y - a.pos.y;
            for w in up[20..].windows(2) {
                assert!((rise(&w[0], &w[1]) - RUN * deg.to_radians().tan()).abs() < 2e-3, "jitter at {deg}")
            }
            let down = walk(&ph, last, -Vec3::Z * RUN, 60);
            assert!(down.iter().all(|m| m.grounded), "left the ground going down {deg}");
        }
    }
    #[test]
    fn steeper_slopes_block_and_slide_down() {
        let ph = ramp(60.0);
        let v = walk(&ph, vec3(0.0, 0.0, 1.0), Vec3::Z * RUN, 120);
        let last = v.last().unwrap();
        assert!(last.pos.y < 0.05 && last.grounded && last.wall.is_some(), "{last:?}");
        // Dropped on the slope, she ends at its foot.
        let (mut p, mut vel, mut g) = (vec3(0.0, 8.0, 4.5), Vec3::ZERO, false);
        for _ in 0..240 {
            vel.y -= 20.0 * DT;
            let m = ph.move_capsule(p, R, H, vel * DT, g);
            if let Some(n) = m.wall {
                vel -= n * vel.dot(n).min(0.0)
            }
            if m.grounded {
                vel = Vec3::ZERO
            }
            p = m.pos;
            g = m.grounded;
        }
        assert!(g && p.y < 0.05 && p.z < 2.2, "{p}");
    }
    #[test]
    fn steps_up_to_35_cm_only() {
        for (h, ok) in [(0.1, true), (0.2, true), (0.35, true), (0.42, false), (0.6, false), (1.0, false)] {
            let ph = world(&[floor(), (vec3(0.0, h * 0.5, 4.0), vec3(2.0, h * 0.5, 2.0))]);
            let last = *walk(&ph, vec3(0.0, 0.0, 1.0), Vec3::Z * RUN, 40).last().unwrap();
            assert_eq!(last.pos.y > h - 0.01, ok, "{h}: {last:?}");
            assert!(last.grounded);
            if !ok {
                assert!(last.pos.z < 2.0 - 0.1 && last.wall.is_some_and(|n| n.z < 0.0), "{h}: {last:?}")
            }
        }
    }
    #[test]
    fn stairs_are_smooth_up_and_down() {
        let steps: Vec<_> = (0..12)
            .map(|i| {
                let h = 0.3 * (i + 1) as f32;
                (vec3(0.0, h * 0.5, 2.0 + 0.35 * i as f32 + 5.0), vec3(2.0, h * 0.5, 5.0))
            })
            .chain([floor()])
            .collect();
        let ph = world(&steps);
        let up = walk(&ph, vec3(0.0, 0.0, 0.0), Vec3::Z * RUN, 90);
        let top = up.last().unwrap().pos;
        assert!((top.y - 3.6).abs() < 1e-3, "{top}");
        assert!(up.iter().all(|m| m.grounded));
        for w in up.windows(2) {
            assert!(w[1].pos.y - w[0].pos.y < 0.16, "popped {}", w[1].pos.y - w[0].pos.y)
        }
        let down = walk(&ph, top, -Vec3::Z * RUN, 90);
        assert!(down.iter().all(|m| m.grounded) && down.last().unwrap().pos.y.abs() < 1e-3);
    }
    #[test]
    fn floor_seams_never_catch() {
        // Tiles of slightly different sizes, plus the triangulated version of the same floor.
        let tiles: Vec<_> = (0..40).map(|i| (vec3(0.0, -0.5, i as f32 * 0.5), vec3(3.0, 0.5, 0.25))).collect();
        let last = *walk(&world(&tiles), vec3(0.1, 0.0, 0.0), Vec3::Z * RUN, 180).last().unwrap();
        assert!((last.pos.z - 180.0 * RUN).abs() < 1e-3 && last.pos.y.abs() < 1e-4, "{last:?}");
        let mut ph = Physics::new();
        let (mut v, mut t) = (vec![], vec![]);
        for z in 0..41 {
            for x in 0..5 {
                v.push(vec3(x as f32 - 2.0, 0.0, z as f32 * 0.5))
            }
        }
        for z in 0..40u32 {
            for x in 0..4u32 {
                let a = z * 5 + x;
                t.extend([a, a + 5, a + 1, a + 1, a + 5, a + 6])
            }
        }
        ph.add_mesh(&v, &t, Surface::Grass);
        // Along an edge shared by triangles: the worst case for rays.
        let last = *walk(&ph, Vec3::ZERO, Vec3::Z * RUN, 180).last().unwrap();
        assert!((last.pos.z - 180.0 * RUN).abs() < 1e-3 && last.pos.y.abs() < 1e-4 && last.surface == Surface::Grass, "{last:?}");
    }
    #[test]
    fn sliding_along_a_wall_of_boxes_keeps_the_speed() {
        let mut b: Vec<_> = (0..40).map(|i| (vec3(1.0, 1.5, i as f32 * 0.5), vec3(0.5, 1.5, 0.25))).collect();
        b.push(floor());
        let ph = world(&b);
        let v = walk(&ph, vec3(0.1, 0.0, 0.0), vec3(RUN * 0.7, 0.0, RUN * 0.7), 150);
        for w in v[10..].windows(2) {
            assert!((w[1].pos.z - w[0].pos.z - RUN * 0.7).abs() < 1e-3, "stuck at {}", w[1].pos)
        }
        assert!((v[149].pos.x - (0.5 - R)).abs() < 2e-3);
        // Same against the wall while falling.
        let (mut p, mut prev) = (vec3(0.17, 2.5, 1.0), 2.5);
        for _ in 0..20 {
            let m = ph.move_capsule(p, R, H, vec3(0.05, -0.1, 0.03), false);
            p = m.pos;
            assert!(p.y < prev - 0.099 && m.wall.is_some(), "{m:?} after {prev}");
            prev = p.y
        }
    }
    #[test]
    fn a_fall_never_hangs_on_a_lip() {
        // Far from the origin, where rounding decides whether a ray that starts on the floor hits it.
        let edge = vec3(28.75, 18.0, 175.0);
        let ph = world(&[(edge + vec3(0.0, -0.5, 4.0), vec3(3.0, 0.5, 4.0))]);
        let mut stuck = vec![];
        for (speed, rise) in [(1.5f32, 0.02f32), (3.0, 0.3), (5.2, 0.8), (5.2, 1.6)] {
            for k in 0..240 {
                let mut p = edge + vec3(0.0, rise, 0.4 - k as f32 * 0.01);
                let (mut fall, mut landed) = (0.0f32, false);
                for _ in 0..60 {
                    fall -= 20.0 * DT;
                    let m = ph.move_capsule(p, R, H, vec3(0.0, fall, speed) * DT, false);
                    // Like the player: whatever stops the body also stops its speed.
                    fall = fall.max((m.pos.y - p.y) / DT);
                    p = m.pos;
                    if m.grounded {
                        landed = true;
                        break;
                    }
                }
                if !landed && p.y > edge.y - 2.0 {
                    stuck.push((speed, k, p));
                }
            }
        }
        assert!(stuck.is_empty(), "{} falls hang, first {:?}", stuck.len(), stuck[0]);
    }
    #[test]
    fn corners_stop_without_shaking() {
        let ph = world(&[floor(), (vec3(2.0, 1.0, 0.0), vec3(0.5, 1.0, 5.0)), (vec3(0.0, 1.0, 2.0), vec3(5.0, 1.0, 0.5))]);
        let v = walk(&ph, Vec3::ZERO, vec3(RUN, 0.0, RUN), 80);
        assert!(v[60..].iter().all(|m| m.pos.distance(v[79].pos) < 1e-3), "{} {}", v[60].pos, v[79].pos);
        assert!(v[79].pos.x < 1.5 - R + 0.002 && v[79].pos.z < 1.5 - R + 0.002);
    }
    #[test]
    fn nothing_tunnels() {
        let mut ph = world(&[floor(), (vec3(0.0, 2.0, 5.0), vec3(5.0, 2.0, 0.02))]);
        ph.add_mesh(
            &[vec3(-5.0, 6.0, -5.0), vec3(5.0, 6.0, -5.0), vec3(5.0, 6.0, 5.0), vec3(-5.0, 6.0, 5.0)],
            &[0, 1, 2, 0, 2, 3],
            Surface::Wood,
        );
        for speed in [5.0f32, 20.0, 60.0, 300.0] {
            for (from, dir) in [
                (vec3(0.0, 0.0, 0.0), Vec3::Z),
                (vec3(0.3, 0.5, 9.0), -Vec3::Z),
                (vec3(1.0, 20.0, 0.0), -Vec3::Y),
                (vec3(1.0, 2.0, 0.0), Vec3::Y),
                (vec3(1.0, 1.0, 0.0), vec3(0.0, -0.9, 1.0)),
            ] {
                let (mut p, mut g) = (from, false);
                for _ in 0..200 {
                    let m = ph.move_capsule(p, R, H, dir.normalize() * speed * DT, g);
                    p = m.pos;
                    g = m.grounded
                }
                assert!(p.is_finite() && p.y > -0.01, "fell through the floor at {speed}: {p}");
                if from.z == 0.0 && dir.z > 0.0 {
                    assert!(p.z < 5.0 - R + 0.01, "crossed the wall at {speed}: {p}")
                }
                if from.z > 5.0 {
                    assert!(p.z > 5.0 + R - 0.03, "crossed the wall at {speed}: {p}")
                }
                if from.y == 20.0 {
                    assert!((p.y - 6.0).abs() < 0.01, "crossed the thin floor at {speed}: {p}")
                }
                if from.y == 2.0 {
                    assert!(p.y + H < 6.01, "crossed the ceiling at {speed}: {p}")
                }
            }
        }
    }
    #[test]
    fn ground_snaps_at_edges_but_not_over_drops() {
        let ph = world(&[
            (vec3(0.0, -0.5, 0.0), vec3(2.0, 0.5, 2.0)),
            (vec3(0.0, -0.8, 3.0), vec3(2.0, 0.5, 1.0)),
            (vec3(0.0, -3.0, 6.0), vec3(5.0, 0.5, 2.0)),
        ]);
        let v = walk(&ph, Vec3::ZERO, Vec3::Z * RUN, 60);
        let first = v.iter().position(|m| !m.grounded).unwrap();
        assert!(v[first].pos.z > 4.0 && v[first].pos.z < 4.0 + 0.3, "{:?}", v[first]);
        assert!(v[first - 1].pos.y < -0.2, "did not follow the small step down");
    }
    #[test]
    fn platforms_carry() {
        let mut ph = world(&[]);
        let c = ph.add_box(vec3(0.0, 0.0, 0.0), vec3(1.5, 0.25, 1.5), Quat::IDENTITY, Surface::Metal);
        ph.step(DT);
        ph.step(DT);
        let (mut p, mut at) = (vec3(0.4, 0.25, 0.3), Vec3::ZERO);
        for i in 0..240 {
            let t = i as f32 * DT;
            at += vec3(3.0 * DT, 2.5 * (t * 2.0).cos() * DT, 0.0);
            ph.set_pose(c, at, Quat::IDENTITY);
            ph.step(DT);
            let m = ph.move_capsule(p, R, H, vec3(0.0, -0.05, 0.0), true);
            assert!(m.grounded && (m.pos - at - vec3(0.4, 0.25, 0.3)).length() < 0.01, "{i}: {} {at}", m.pos);
            assert!((m.platform.x - 3.0 * DT).abs() < 1e-4);
            p = m.pos;
        }
        // A turning platform carries around its axis.
        let (mut ph, mut p) = (world(&[]), vec3(1.0, 0.25, 0.0));
        let c = ph.add_box(Vec3::ZERO, vec3(2.0, 0.25, 2.0), Quat::IDENTITY, Surface::Metal);
        ph.step(DT);
        for i in 1..=90 {
            ph.set_pose(c, Vec3::ZERO, Quat::from_rotation_y(i as f32 * DT));
            ph.step(DT);
            p = ph.move_capsule(p, R, H, Vec3::ZERO, true).pos
        }
        assert!(p.distance(Quat::from_rotation_y(1.5) * vec3(1.0, 0.25, 0.0)) < 0.02, "{p}");
    }
    #[test]
    fn moving_walls_push_and_teleports_do_not_carry() {
        let mut ph = world(&[floor()]);
        let c = ph.add_box(vec3(0.0, 1.0, -2.0), vec3(1.0, 1.0, 0.5), Quat::IDENTITY, Surface::Stone);
        ph.step(DT);
        let mut p = Vec3::ZERO;
        for i in 1..60 {
            ph.set_pose(c, vec3(0.0, 1.0, -2.0 + i as f32 * 0.05), Quat::IDENTITY);
            ph.step(DT);
            p = ph.move_capsule(p, R, H, Vec3::ZERO, true).pos;
        }
        assert!((p.z - (-2.0 + 59.0 * 0.05 + 0.5 + R)).abs() < 0.01 && p.y.abs() < 1e-3, "{p}");
        let mut ph = world(&[]);
        let c = ph.add_box(Vec3::ZERO, vec3(20.0, 0.25, 20.0), Quat::IDENTITY, Surface::Stone);
        ph.step(DT);
        ph.set_pose(c, vec3(10.0, 0.0, 0.0), Quat::IDENTITY);
        ph.step(DT);
        assert_eq!(ph.move_capsule(vec3(0.0, 0.25, 0.0), R, H, Vec3::ZERO, true).pos.x, 0.0);
    }
    #[test]
    fn rays_and_sphere_casts() {
        let mut ph = world(&[floor()]);
        let c = ph.add_box(vec3(0.0, 1.0, 5.0), vec3(1.0, 1.0, 0.5), Quat::IDENTITY, Surface::Wood);
        let h = ph.ray(vec3(0.0, 1.0, 0.0), Vec3::Z * 7.0, 20.0).unwrap();
        assert!((h.t - 4.5).abs() < 1e-4 && h.normal.distance(-Vec3::Z) < 1e-4 && h.col == c && h.surface == Surface::Wood);
        assert!(ph.ray(vec3(0.0, 1.0, 0.0), Vec3::Z, 4.0).is_none() && ph.ray(Vec3::Y, Vec3::ZERO, 4.0).is_none());
        assert!((ph.ray(vec3(0.0, 1.0, 5.0), Vec3::NEG_Y, 9.0).unwrap().t - 1.0).abs() < 1e-4, "starts inside the box and sees the floor");
        let s = ph.sphere_cast(vec3(0.0, 1.0, 0.0), Vec3::Z, 0.5, 20.0).unwrap();
        assert!((s.t - 4.0).abs() < 1e-3 && s.normal.distance(-Vec3::Z) < 1e-2, "{s:?}");
        let s = ph.sphere_cast(vec3(0.0, 0.3, 0.0), Vec3::Z, 0.5, 20.0).unwrap();
        assert_eq!(s.t, 0.0);
        ph.set_enabled(c, false);
        assert!(ph.ray(vec3(0.0, 1.0, 0.0), Vec3::Z, 20.0).is_none() && ph.sphere_cast(vec3(0.0, 1.0, 0.0), Vec3::Z, 0.5, 20.0).is_none());
        ph.set_enabled(c, true);
        assert!(ph.ray(vec3(0.0, 1.0, 0.0), Vec3::Z, 20.0).is_some());
        ph.set_pose(c, vec3(0.0, 1.0, 9.0), Quat::IDENTITY);
        assert!((ph.ray(vec3(0.0, 1.0, 0.0), Vec3::Z, 20.0).unwrap().t - 8.5).abs() < 1e-4);
        assert!((ph.box_cast(vec3(0.0, 1.0, 9.0), Vec3::splat(0.9), Quat::IDENTITY, Vec3::X, 3.0, &[c]) - 3.0).abs() < 1e-3);
    }
    #[test]
    fn free_space() {
        let ph = world(&[floor(), (vec3(0.0, 2.2, 3.0), vec3(1.0, 1.0, 1.0)), (vec3(5.0, 1.0, 0.0), vec3(0.5, 1.0, 2.0))]);
        assert!(ph.capsule_free(Vec3::ZERO, R, H));
        assert!(!ph.capsule_free(vec3(0.0, 0.0, 3.0), R, H) && ph.capsule_free(vec3(0.0, 0.0, 3.0), R, 1.0));
        assert!(!ph.capsule_free(vec3(4.4, 0.0, 0.0), R, H) && ph.capsule_free(vec3(4.17, 0.0, 0.0), R, H));
        assert!(ramp(45.0).capsule_free(vec3(0.0, 3.0, 5.0), R, H));
    }
    #[test]
    fn bad_input_is_harmless() {
        let mut ph = world(&[floor()]);
        let e = ph.add_mesh(&[], &[], Surface::Stone);
        ph.add_mesh(&[Vec3::NAN, Vec3::X, Vec3::Z], &[0, 1, 2, 1, 1, 2, 7, 8, 9], Surface::Stone);
        ph.set_pose(e, Vec3::NAN, Quat::IDENTITY);
        ph.set_pose(ColId(999), Vec3::ZERO, Quat::IDENTITY);
        ph.set_enabled(ColId(999), true);
        ph.step(DT);
        assert_eq!(ph.move_capsule(Vec3::Y, R, H, Vec3::NAN, true).pos, Vec3::Y);
        assert!(ph.move_capsule(Vec3::Y, R, H, vec3(0.0, -2.0, 0.0), false).grounded);
    }
}
