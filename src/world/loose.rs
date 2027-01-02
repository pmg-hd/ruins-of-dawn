//! Things with a weight of their own: buckets, stools, balls, planks, a bell on its chain, a dummy of straw. `level::loose` builds them.
//!
//! They live in a small world of rapier's that nobody else looks at. It reads the collision of the level, and nothing ever reads it
//! back: whoever walks, climbs, shoots or looks for the floor does not know that they are there. So they cannot block, lift or trap
//! anybody, and a level without them behaves as if this file did not exist. She and the guardians push them as they go: a soft push
//! that never pushes back.
//!
//! Almost all of them sleep, and a sleeper costs nothing but its drawing. Something has to touch one to wake it, and it falls asleep
//! again as soon as it lies still. What moves is the same in every run: nothing here depends on the clock, the picture or chance.
use super::{
    breakables::{self, Rush, Wreck},
    level::{
        build::Level,
        loose::{Body, Lump, Sound},
        scene::Scene,
        wares::Ware,
    },
    physics::{Physics, from, pose, to},
    terrain::hash,
};
use crate::types::*;
use rapier3d::{
    parry::query::{Ray, intersection_test},
    prelude::{
        ColliderBuilder, ColliderHandle, GenericJointBuilder, JointAxesMask, JointAxis, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle, RigidBodyType,
        RopeJointBuilder, SharedShape,
    },
};
use std::collections::BTreeMap;

/// Something placed in a level, standing, lying or hanging. `pos` and `rot` are those of its model.
#[derive(Clone, Copy, Debug)]
pub struct Loose {
    pub ware: Ware,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
    /// First member of what it is joined to, itself for most: they wake and sleep together.
    pub group: usize,
}
#[derive(Clone, Copy, Debug)]
pub enum Hold {
    /// Hangs from a place in the level on that many metres, drawn with a model of `Level::wares`.
    Chain { anchor: Vec3, long: f32, model: usize },
    /// Joined to another thing, and how far it bends there, in radians.
    Limb { to: usize, bend: f32, twist: f32 },
}
/// What holds the thing `of` at the place `at`, as they are at home.
#[derive(Clone, Copy, Debug)]
pub struct Tie {
    pub of: usize,
    pub at: Vec3,
    pub hold: Hold,
}

/// Somebody who walks into things. Columns of a boss have no `id`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Walker {
    pub id: Option<u32>,
    pub feet: Vec3,
    pub vel: Vec3,
    pub radius: f32,
    pub height: f32,
    /// Scatters what it meets.
    pub heavy: bool,
}
/// Flight of a bullet in this step, and the push it has left, in newton seconds.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub from: Vec3,
    pub to: Vec3,
    pub push: f32,
}
/// Something that flew into a guardian: who and how fast.
pub type Bump = (u32, Vec3);

const DT: f32 = crate::game::STEP;
const GRAVITY: f32 = 9.81;
/// Nothing wakes farther away from her than this, and what gets beyond the second is put back.
const NEAR: f32 = 32.0;
const LOST: f32 = 60.0;
/// Fastest it may fly and spin.
const FAST: f32 = 13.0;
const SPIN: f32 = 20.0;
/// Seconds it has to lie still before it sleeps, and how long something may tremble without getting anywhere.
const CALM: f32 = 0.4;
const TREMBLE: f32 = 2.0;
/// Awake at once if nobody says otherwise.
const MOST: usize = 40;
/// Knocks that are heard in one step, and the seconds before the same thing may knock again.
const KNOCKS: usize = 2;
const HUSH: f32 = 0.13;
/// The level is copied this far around whatever moves.
const MARGIN: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Asleep,
    Awake,
    /// Broken, or lost in the depths.
    Gone,
}
#[derive(Clone, Copy, Debug)]
struct Bounds {
    lo: Vec3,
    hi: Vec3,
}
impl Bounds {
    fn grown(self, by: f32) -> Self {
        Self { lo: self.lo - by, hi: self.hi + by }
    }
    fn swept(self, by: Vec3) -> Self {
        Self { lo: self.lo + by.min(Vec3::ZERO), hi: self.hi + by.max(Vec3::ZERO) }
    }
    fn touches(&self, o: &Self) -> bool {
        self.lo.cmple(o.hi).all() && o.lo.cmple(self.hi).all()
    }
    fn holds(&self, o: &Self) -> bool {
        self.lo.cmple(o.lo).all() && o.hi.cmple(self.hi).all()
    }
    fn mid(&self) -> Vec3 {
        (self.lo + self.hi) * 0.5
    }
}

struct Thing {
    body: RigidBodyHandle,
    state: State,
    /// From a chain, or from something that hangs.
    hangs: bool,
    kind: Body,
    pos: Vec3,
    rot: Quat,
    vel: Vec3,
    spin: Vec3,
    /// Centre of mass, and the box around it.
    com: Vec3,
    mass: f32,
    bounds: Bounds,
    /// Corners that the water lifts, in its own space.
    buoys: [Vec3; 8],
    /// Seconds it has been still, and since when it has not left a place.
    calm: f32,
    post: (Vec3, Quat, f32),
    /// Collider of the level it came to rest on.
    floor: Option<u32>,
    /// The part of the level that was copied for it.
    known: Option<Bounds>,
    /// How much of it bullets have worn away: at 1 it breaks.
    wear: f32,
    hush: f32,
    /// Under water, 0 to 1, and the surface.
    wet: f32,
    /// Seconds it has been in it.
    soaked: f32,
    /// Seconds it has slept on the water.
    afloat: Option<f32>,
}

/// A collider of the level in the world of the loose things.
struct Copy {
    handle: ColliderHandle,
    /// Only what moves has a body: it takes along what lies on it.
    body: Option<RigidBodyHandle>,
    pose: rapier3d::parry::math::Pose,
    on: bool,
}

#[derive(Default)]
pub struct Tumble {
    things: Vec<Thing>,
    solver: PhysicsWorld,
    copies: BTreeMap<u32, Copy>,
    awake: usize,
    most: Option<usize>,
    /// What it held was taken once and for all.
    looted: Vec<bool>,
    spoils: Vec<(Pickup, Vec3)>,
    bumps: Vec<Bump>,
    /// Broken in this step: number, pose and push.
    broken: Vec<(usize, Vec3)>,
    steps: u32,
}

fn shape(l: &Lump, s: f32) -> SharedShape {
    match l {
        Lump::Ball(r) => SharedShape::ball(r * s),
        Lump::Can(r, half) => SharedShape::cylinder(half * s, r * s),
        Lump::Bar(half) => SharedShape::cuboid(half.x * s, half.y * s, half.z * s),
        Lump::Rod(a, b, r) => SharedShape::capsule(to(*a * s), to(*b * s), r * s),
        Lump::Rings(rings) => {
            let points: Vec<_> = rings.iter().flat_map(|(r, y)| {
                (0..10).map(move |k| {
                    let (sn, cs) = (k as f32 * std::f32::consts::TAU / 10.0).sin_cos();
                    to(vec3(sn * r, *y, cs * r) * s)
                })
            }).collect();
            SharedShape::convex_hull(&points).unwrap_or_else(|| SharedShape::ball(0.1 * s))
        }
    }
}

impl Tumble {
    pub fn new(level: &Level) -> Self {
        let mut t = Self { looted: vec![false; level.loose.len()], ..Default::default() };
        t.gather(level);
        t
    }
    pub fn allow(&mut self, most: usize) {
        self.most = Some(most);
    }
    fn most(&self) -> usize {
        self.most.unwrap_or(MOST)
    }

    /// Everything stands in its place again, whole. What was inside stays taken.
    pub fn restore(&mut self, level: &Level) {
        if !self.things.is_empty() {
            self.gather(level);
        }
    }
    /// A new game: even what was inside is there again.
    pub fn renew(&mut self, level: &Level) {
        self.looted = vec![false; level.loose.len()];
        self.restore(level);
    }
    fn gather(&mut self, level: &Level) {
        self.solver = PhysicsWorld::new();
        self.solver.integration_parameters.dt = DT;
        self.copies.clear();
        self.things.clear();
        (self.awake, self.steps) = (0, 0);
        self.broken.clear();
        self.bumps.clear();
        for l in &level.loose {
            let kind = level.wares.makes[&l.ware].body.clone().unwrap_or_default();
            let body = RigidBodyBuilder::new(RigidBodyType::Fixed).pose(pose(l.pos, l.rot)).ccd_enabled(true).can_sleep(false).gyroscopic_forces_enabled(true)
                .linear_damping(0.05).angular_damping(kind.lazy);
            let body = self.solver.insert_body(body);
            let s = l.scale;
            let volumes: Vec<f32> = kind.lumps.iter().map(|(l, ..)| shape(l, s).mass_properties(1.0).mass().max(1e-6)).collect();
            let whole: f32 = volumes.iter().sum();
            for ((lump, at, turn), volume) in kind.lumps.iter().zip(&volumes) {
                let c = ColliderBuilder::new(shape(lump, s)).position(pose(*at * s, *turn)).mass(kind.mass * s * s * s * volume / whole)
                    .friction(kind.grip).restitution(kind.bounce);
                self.solver.insert_collider(c, Some(body));
            }
            self.solver.bodies[body].recompute_mass_properties_from_colliders(&self.solver.colliders);
            let mut thing = Thing {
                body, hangs: false, state: State::Asleep, pos: l.pos, rot: l.rot, vel: Vec3::ZERO, spin: Vec3::ZERO, com: l.pos, mass: kind.mass * s * s * s,
                bounds: Bounds { lo: l.pos, hi: l.pos }, buoys: [Vec3::ZERO; 8], calm: 0.0, post: (l.pos, l.rot, 0.0), floor: None, known: None,
                wear: 0.0, hush: 0.0, wet: 0.0, soaked: 0.0, afloat: None, kind,
            };
            let (b, set) = (&self.solver.bodies[body], &self.solver.colliders);
            thing.bounds = bounds(b, set);
            thing.com = from(b.center_of_mass());
            // In its own space, a little inside of its box.
            let (lo, hi) = b.colliders().iter().map(|c| set[*c].shape().compute_aabb(&(b.position().inverse() * set[*c].position())))
                .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), b| (lo.min(from(b.mins)), hi.max(from(b.maxs))));
            let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.36);
            thing.buoys = std::array::from_fn(|k| mid + half * vec3((k & 1) as f32 * 2.0 - 1.0, (k >> 1 & 1) as f32 * 2.0 - 1.0, (k >> 2) as f32 * 2.0 - 1.0));
            self.things.push(thing);
        }
        if level.ties.is_empty() {
            return;
        }
        let nail = self.solver.insert_body(RigidBodyBuilder::fixed());
        for t in &level.ties {
            let own = |k: usize, p: Vec3| pose(level.loose[k].pos, level.loose[k].rot).inverse() * pose(p, Quat::IDENTITY);
            let of = self.things[t.of].body;
            match t.hold {
                Hold::Chain { anchor, long, .. } => {
                    for i in Self::group(level, t.of) {
                        self.things[i].hangs = true;
                        self.solver.bodies[self.things[i].body].set_linear_damping(0.3);
                    }
                    let j = RopeJointBuilder::new(long).local_anchor1(to(anchor)).local_anchor2(own(t.of, t.at).translation);
                    self.solver.insert_impulse_joint(nail, of, j);
                }
                Hold::Limb { to: other, bend, twist } => {
                    // The axis of the joint runs along the limb, which hangs down its own -Y.
                    let along = pose(t.at, level.loose[t.of].rot * Quat::from_rotation_arc(Vec3::X, Vec3::NEG_Y));
                    let frame = |k: usize| pose(level.loose[k].pos, level.loose[k].rot).inverse() * along;
                    let j = GenericJointBuilder::new(JointAxesMask::LIN_AXES).local_frame1(frame(other)).local_frame2(frame(t.of)).contacts_enabled(false)
                        .limits(JointAxis::AngX, [-twist, twist]).limits(JointAxis::AngY, [-bend, bend]).limits(JointAxis::AngZ, [-bend, bend]);
                    self.solver.insert_impulse_joint(self.things[other].body, of, j.build());
                }
            }
        }
    }

    // ---------- Waking and sleeping ----------

    fn group(level: &Level, k: usize) -> impl Iterator<Item = usize> + use<> {
        let g = level.loose[k].group;
        let n = level.loose[g..].iter().take_while(|l| l.group == g).count();
        g..g + n
    }
    /// Wakes a thing, what it is joined to and what stands on it. Too many at once, and it stays as it is.
    fn wake(&mut self, level: &Level, k: usize) -> bool {
        match self.things[k].state {
            State::Awake => return true,
            State::Gone => return false,
            State::Asleep => {}
        }
        let all: Vec<usize> = Self::group(level, k).filter(|i| self.things[*i].state == State::Asleep).collect();
        if !self.make_room(level, all.len()) {
            return false;
        }
        for &i in &all {
            let t = &mut self.things[i];
            t.state = State::Awake;
            (t.calm, t.post, t.known, t.floor, t.afloat) = (0.0, (t.pos, t.rot, 0.0), None, None, None);
            self.solver.bodies[t.body].set_body_type(RigidBodyType::Dynamic, true);
            self.awake += 1;
        }
        for i in all {
            self.wake_above(level, i);
        }
        true
    }
    /// What leans or stands on a thing that is about to go.
    fn wake_above(&mut self, level: &Level, k: usize) {
        let b = self.things[k].bounds.grown(0.03);
        for i in 0..self.things.len() {
            let t = &self.things[i];
            if i != k && t.state == State::Asleep && t.bounds.touches(&b) && t.bounds.mid().y > b.mid().y {
                self.wake(level, i);
            }
        }
    }
    /// Puts the calmest to sleep until `n` more fit.
    fn make_room(&mut self, level: &Level, n: usize) -> bool {
        while self.awake + n > self.most() {
            let lull = |i: &usize| Self::group(level, *i).map(|i| &self.things[i]).filter(|t| t.state == State::Awake).map(|t| t.vel.length() + t.spin.length() * 0.1).fold(0.0, f32::max);
            let calm = (0..self.things.len()).filter(|i| self.things[*i].state == State::Awake && self.things[*i].calm > 0.1)
                .map(|i| (lull(&i), i)).filter(|(v, _)| *v < 0.5).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((_, i)) = calm else { return false };
            for i in Self::group(level, i) {
                self.sleep(i, None);
            }
        }
        true
    }
    fn sleep(&mut self, k: usize, ph: Option<&Physics>) {
        let t = &mut self.things[k];
        if t.state != State::Awake {
            return;
        }
        t.state = State::Asleep;
        (t.vel, t.spin) = (Vec3::ZERO, Vec3::ZERO);
        t.afloat = (t.wet > 0.05 && t.kind.floats < 1.0).then_some(0.0);
        self.solver.bodies[t.body].set_body_type(RigidBodyType::Fixed, false);
        self.awake -= 1;
        let deep = t.com.y - t.bounds.lo.y + 0.12;
        t.floor = ph.and_then(|ph| ph.ray(t.com, Vec3::NEG_Y, deep)).map(|h| h.col.0);
    }
    fn remove(&mut self, k: usize) {
        let t = &mut self.things[k];
        if t.state == State::Awake {
            self.awake -= 1;
        }
        t.state = State::Gone;
        let body = &mut self.solver.bodies[t.body];
        body.set_body_type(RigidBodyType::Fixed, false);
        body.set_enabled(false);
    }
    /// Another pose, for what sleeps on something that moves.
    fn put(&mut self, k: usize, pos: Vec3, rot: Quat) {
        let t = &mut self.things[k];
        t.com += pos - t.pos;
        (t.pos, t.rot) = (pos, rot);
        self.solver.bodies[t.body].set_position(pose(pos, rot), false);
        self.solver.bodies.propagate_modified_body_positions_to_colliders(&mut self.solver.colliders);
        t.bounds = bounds(&self.solver.bodies[t.body], &self.solver.colliders);
    }

    /// The level has moved under them: lifts take them along, and whatever lost its floor falls.
    fn follow(&mut self, level: &Level, her: Vec3, ph: &Physics) {
        for c in ph.stirred() {
            let (_, on) = ph.place(c);
            let (lo, hi) = ph.bounds(c);
            let moved = Bounds { lo, hi }.grown(0.02);
            for k in 0..self.things.len() {
                let t = &self.things[k];
                if t.state != State::Asleep || t.com.distance_squared(her) > LOST * LOST {
                    continue;
                }
                let (stands, near) = (t.floor == Some(c), t.com.distance_squared(her) < NEAR * NEAR);
                if stands && on {
                    let by = ph.stride(c);
                    let now = by * pose(t.pos, t.rot);
                    let (p, r) = (from(now.translation), Quat::from_array(now.rotation.to_array()));
                    if p.distance(t.pos) < 1.0 {
                        if p != t.pos || r != t.rot {
                            self.put(k, p, r);
                        }
                        continue;
                    }
                }
                if stands || on && near && t.bounds.touches(&moved) && self.meets(k, c, ph) {
                    self.wake(level, k);
                }
            }
        }
    }

    /// Whether a collider of the level reaches into it, and not only its box.
    fn meets(&self, k: usize, c: u32, ph: &Physics) -> bool {
        let (shape, at, _) = ph.solid(c);
        self.solver.bodies[self.things[k].body].colliders().iter().any(|own| {
            let own = &self.solver.colliders[*own];
            intersection_test(&at, &*shape, own.position(), own.shape()).is_ok_and(|i| i.intersecting)
        })
    }

    // ---------- Pushes ----------

    /// Gives a thing a push at a place, in newton seconds.
    fn push(&mut self, k: usize, j: Vec3, at: Vec3) {
        let b = &mut self.solver.bodies[self.things[k].body];
        b.apply_impulse_at_point(to(j), to(at), true);
        let (v, w) = (from(b.linvel()), from(b.angvel()));
        if v.length() > FAST {
            b.set_linvel(to(v.clamp_length_max(FAST)), true);
        }
        if w.length() > SPIN {
            b.set_angvel(to(w.clamp_length_max(SPIN)), true);
        }
        let t = &mut self.things[k];
        (t.vel, t.calm) = (from(b.linvel()), 0.0);
    }
    /// Nearest place of a thing to `p`, and whether `p` is inside of it.
    fn closest(&self, k: usize, p: Vec3) -> (Vec3, bool) {
        let b = &self.solver.bodies[self.things[k].body];
        b.colliders().iter().map(|c| {
            let c = &self.solver.colliders[*c];
            let r = c.shape().project_point(c.position(), to(p), true);
            (from(r.point), r.is_inside)
        }).min_by(|a, b| (!a.1, a.0.distance(p)).partial_cmp(&(!b.1, b.0.distance(p))).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or((p, false))
    }

    /// Somebody walks into it. Whoever stands still moves nothing, and nothing moves whoever walks.
    fn shove(&mut self, level: &Level, k: usize, w: &Walker, ev: &mut Vec<Event>) {
        let t = &self.things[k];
        let b = t.bounds;
        if t.state == State::Gone || b.hi.y < w.feet.y + 0.05 || b.lo.y > w.feet.y + w.height {
            return;
        }
        // At the height of her hips, or wherever it is.
        let y = (w.feet.y + w.height * 0.45).clamp(b.lo.y + 0.01, (b.hi.y - 0.03).max(b.lo.y + 0.01)).max(w.feet.y);
        let axis = w.feet.with_y(y);
        let out = (b.lo.max(axis.min(b.hi)) - axis).with_y(0.0).length();
        if out > w.radius + 0.04 {
            return;
        }
        let (near, inside) = self.closest(k, axis);
        let gap = (near - axis).with_y(0.0);
        if !inside && (gap.length() > w.radius + 0.04 || (near.y - axis.y).abs() > 0.3) {
            return;
        }
        let pace = w.vel.with_y(0.0);
        let middle = (t.com - axis).with_y(0.0);
        // Away from her, and a little the way she goes: what she meets head on does not slip to the side at once.
        let n = (if inside { middle } else { gap }).normalize_or(pace.normalize_or(Vec3::Z));
        let n = (n + middle.normalize_or_zero() * 0.3 + pace.normalize_or_zero() * 0.5).normalize_or(n);
        let depth = w.radius + 0.04 - if inside { 0.0 } else { gap.length() };
        let along = pace.dot(n);
        let moving = along > 0.25;
        if t.state == State::Asleep && !moving {
            return;
        }
        let here = self.solver.bodies[t.body].velocity_at_point(to(near));
        let own = from(here).dot(n);
        // It flies into somebody and drops off.
        if own < -3.0 && let Some(id) = w.id.filter(|_| !w.heavy) {
            self.bumps.push((id, t.vel * (t.mass / 6.0).min(1.0)));
        }
        let speed = pace.length();
        let eager = if w.heavy { 1.7 } else if speed > 3.0 { 1.22 } else { 1.04 };
        let aim = if moving { along * eager + if w.heavy { 1.6 } else { (depth * 4.0).min(0.6) } } else { -own * 0.25 };
        let (need, mass) = (aim - own, t.mass);
        if need <= 0.02 || !moving && own > -0.3 {
            return;
        }
        let strength = if w.heavy { 90.0 } else { 11.0 };
        let asleep = t.state == State::Asleep;
        if !self.wake(level, k) {
            return;
        }
        // The running foot lifts it.
        let lift = if speed > 3.0 { 0.22 } else { 0.03 };
        let j = (need * mass * 0.8).min(strength);
        self.push(k, (n + Vec3::Y * lift) * j, near.lerp(self.things[k].com, 0.5));
        if asleep && speed > 3.0 {
            self.knock(k, speed * 0.45, near, ev);
        }
    }

    /// What was shot, hit, kicked or blown away in this step. `strike` is that of `Wreck::smash`. Returns what fell out of things.
    pub fn stir(&mut self, level: &Level, rush: Rush, strike: impl Fn(Vec3, f32) -> Option<Vec3>, shots: &[Flight], ev: &mut Vec<Event>) -> Vec<(Pickup, Vec3)> {
        if self.things.is_empty() {
            return vec![];
        }
        let blasts: Vec<Vec3> = ev.iter().filter_map(|e| match *e {
            Event::Burst(Burst::Explosion, p, _) => Some(p),
            _ => None,
        }).collect();
        let swings: Vec<(Vec3, Vec3, f32)> = ev.iter().filter_map(|e| match *e {
            Event::Swing { from, way, reach } => Some((from, way, reach)),
            _ => None,
        }).collect();
        for k in 0..self.things.len() {
            let t = &self.things[k];
            if t.state == State::Gone || t.bounds.mid().distance_squared(rush.feet) > LOST * LOST {
                continue;
            }
            let (c, b) = (t.bounds.mid(), t.bounds);
            let half = (b.hi - b.lo) * 0.5;
            // A heavy thing flies less far than a light one, though not in proportion.
            let light = (3.0 / t.mass).sqrt().clamp(0.4, 1.3);
            let chance = |s: i32| hash((c.x * 41.0) as i32, (c.z * 41.0) as i32, s + self.steps as i32) - 0.5;
            let mut blows: Vec<(Vec3, Vec3)> = vec![];
            for p in &blasts {
                const REACH: f32 = 4.6;
                let near = b.lo.max(p.min(b.hi));
                let gap = near.distance(*p);
                if gap < REACH {
                    let way = ((c - *p).normalize_or(Vec3::Y) + Vec3::Y * 0.45).normalize();
                    blows.push((way * (9.5 * (1.0 - gap / REACH).sqrt() * light), near.lerp(c, 0.6)));
                }
            }
            for (from, way, reach) in &swings {
                let out = (c - *from).with_y(0.0).normalize_or(*way);
                let gap = b.lo.max(from.min(b.hi)).distance(*from);
                if gap < *reach && (*way == Vec3::ZERO || out.dot(*way) > 0.3) {
                    blows.push(((out + Vec3::Y * 0.4) * (6.5 * light), c - out * half.x * 0.5 + Vec3::Y * half.y * 0.2));
                }
            }
            // Her foot finds what lies low as well.
            if c.distance_squared(rush.feet) < 9.0 && let Some(d) = strike(c.with_y(c.y.max(rush.feet.y + 0.45)), half.x.max(half.z).min(0.5)) {
                // `contact` counts from the damage: about 1.75 is a jab that nudges, 2.4 a kick that makes it fly.
                let way = d.normalize_or(Vec3::Z);
                let hard = (d.length() - 1.76).clamp(-0.26, 0.74);
                let (speed, up) = (3.2 + 6.2 * hard, 0.16 + 0.44 * hard);
                let side = Vec3::Y.cross(way) * (half.x * 0.5 * chance(1));
                blows.push(((way + Vec3::Y * up) * (speed * light), c - way * half.x * 0.6 + side - Vec3::Y * half.y * 0.25));
            }
            if !blows.is_empty() && self.wake(level, k) {
                let mass = self.things[k].mass;
                for (v, at) in blows {
                    self.push(k, v * mass, at.lerp(self.things[k].com, 0.5));
                    self.knock(k, v.length(), c, ev);
                }
            }
        }
        for s in shots {
            self.shoot(level, s, ev);
        }
        std::mem::take(&mut self.spoils)
    }

    /// A bullet goes through up to three things. Where it hits decides how they spin.
    fn shoot(&mut self, level: &Level, s: &Flight, ev: &mut Vec<Event>) {
        let (way, long) = ((s.to - s.from).normalize_or_zero(), s.to.distance(s.from));
        if way == Vec3::ZERO || long < 1e-4 {
            return;
        }
        let path = Bounds { lo: s.from.min(s.to), hi: s.from.max(s.to) };
        let ray = Ray::new(to(s.from), to(way));
        let mut hits: Vec<(f32, usize)> = (0..self.things.len()).filter(|k| self.things[*k].state != State::Gone && self.things[*k].bounds.touches(&path))
            .filter_map(|k| {
                let b = &self.solver.bodies[self.things[k].body];
                let t = b.colliders().iter().filter_map(|c| {
                    let c = &self.solver.colliders[*c];
                    c.shape().cast_ray(c.position(), &ray, long, false)
                }).min_by(f32::total_cmp)?;
                Some((t, k))
            }).collect();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (n, (t, k)) in hits.into_iter().take(3).enumerate() {
            let at = s.from + way * t;
            ev.push(Event::Burst(Burst::Impact, at, -way));
            let thing = &mut self.things[k];
            thing.wear += thing.kind.shots.map_or(0.0, |n| 1.0 / n as f32);
            if thing.wear > 0.99 && thing.kind.tough.is_some() {
                self.broken.push((k, way * 2.2));
                self.fall_apart(level);
                continue;
            }
            if !self.wake(level, k) {
                continue;
            }
            let m = self.things[k].mass;
            let j = s.push.min(m * 5.0) * 0.7f32.powi(n as i32);
            self.push(k, (way + Vec3::Y * 0.14) * j, at);
            self.knock(k, 2.2, at, ev);
        }
    }

    // ---------- A step ----------

    /// `water` is the height of its surface over a place. Ask for the pieces with `breaks` afterwards.
    pub fn update(&mut self, level: &Level, her: &Presence, crowd: &[Walker], depth: f32, water: impl Fn(Vec3) -> Option<f32>, ph: &Physics, ev: &mut Vec<Event>) {
        if self.things.is_empty() {
            return;
        }
        self.steps = self.steps.wrapping_add(1);
        self.bumps.clear();
        if self.steps == 1 {
            // What they stand on at home.
            for t in &mut self.things {
                t.floor = ph.ray(t.com, Vec3::NEG_Y, t.com.y - t.bounds.lo.y + 0.12).map(|h| h.col.0);
            }
        }
        self.follow(level, her.pos, ph);
        let height = if her.crouching { crate::player::CROUCH_HEIGHT } else { crate::player::HEIGHT };
        let kaia = Walker { id: None, feet: her.pos, vel: her.vel, radius: 0.32, height, heavy: false };
        for w in std::iter::once(&kaia).chain(crowd) {
            if w.feet.distance_squared(her.pos) > NEAR * NEAR {
                continue;
            }
            let reach = Vec3::new(w.radius + 0.05, 0.0, w.radius + 0.05);
            let body = Bounds { lo: w.feet - reach, hi: w.feet + reach + Vec3::Y * w.height };
            for k in 0..self.things.len() {
                if self.things[k].bounds.touches(&body) {
                    self.shove(level, k, w, ev);
                }
            }
        }
        // What comes flying wakes what it is about to hit.
        for k in 0..self.things.len() {
            let t = &self.things[k];
            if t.state != State::Awake || t.vel.length() < 0.35 {
                continue;
            }
            let path = t.bounds.grown(0.02).swept(t.vel * DT * 2.0);
            for i in 0..self.things.len() {
                if self.things[i].state == State::Asleep && self.things[i].bounds.touches(&path) {
                    self.wake(level, i);
                }
            }
        }
        if self.awake == 0 {
            self.drift();
            return;
        }
        self.copy(ph);
        let before = self.forces(&water, ev);
        self.solver.step();
        self.settle(level, before, her.pos, depth, ph, ev);
        self.drift();
    }

    /// Brings the level around whatever moves into the solver, as it is now.
    fn copy(&mut self, ph: &Physics) {
        let mut wanted = vec![];
        for (k, t) in self.things.iter_mut().enumerate() {
            if t.state != State::Awake {
                continue;
            }
            let path = t.bounds.grown(0.1).swept(t.vel * DT * 2.0);
            if t.known.is_none_or(|b| !b.holds(&path)) || (self.steps as usize + k) % 10 == 0 {
                let all = path.grown(MARGIN);
                t.known = Some(all);
                wanted.extend(ph.around(all.lo, all.hi));
            }
        }
        for (id, c) in &mut self.copies {
            let (now, on) = ph.place(*id);
            if on != c.on {
                c.on = on;
                self.solver.colliders[c.handle].set_enabled(on);
            }
            if now == c.pose {
                if let Some(b) = c.body {
                    self.solver.bodies[b].set_next_kinematic_position(now);
                }
                continue;
            }
            let body = *c.body.get_or_insert_with(|| {
                let (shape, ..) = ph.solid(*id);
                self.solver.remove_collider(c.handle);
                let body = self.solver.insert_body(RigidBodyBuilder::kinematic_position_based().pose(c.pose));
                c.handle = self.solver.insert_collider(ground(shape).enabled(on), Some(body));
                body
            });
            let body = &mut self.solver.bodies[body];
            if from(now.translation).distance(from(c.pose.translation)) > 1.0 { body.set_position(now, false) } else { body.set_next_kinematic_position(now) }
            c.pose = now;
        }
        for id in wanted {
            if self.copies.contains_key(&id) {
                continue;
            }
            let (shape, pose, on) = ph.solid(id);
            let handle = self.solver.insert_collider(ground(shape).position(pose).enabled(on), None);
            self.copies.insert(id, Copy { handle, body: None, pose, on });
        }
    }

    /// Water and limits. Returns the speeds that the solver starts from.
    fn forces(&mut self, water: &impl Fn(Vec3) -> Option<f32>, ev: &mut Vec<Event>) -> Vec<Vec3> {
        let mut splashes = 0;
        self.things.iter_mut().map(|t| {
            if t.state != State::Awake {
                return Vec3::ZERO;
            }
            let body = &mut self.solver.bodies[t.body];
            body.reset_forces(true);
            body.reset_torques(true);
            let was = std::mem::replace(&mut t.wet, 0.0);
            if was == 0.0 {
                t.soaked = 0.0;
            }
            if let Some(top) = water(t.com.with_y(t.bounds.lo.y + 0.01)) {
                let size = ((t.bounds.hi - t.bounds.lo).min_element() * 0.5).max(0.08);
                for c in t.buoys {
                    let p = t.pos + t.rot * c;
                    // A ripple at first, so that a plank does not stand on its end.
                    let top = top + 0.008 * (1.0 - t.soaked * 0.15).max(0.0) * (p.x * 2.1 + p.z * 1.3 + self.steps as f32 * 0.035).sin();
                    let deep = ((top - p.y) / size * 0.5 + 0.5).clamp(0.0, 1.0) / 8.0;
                    t.wet += deep;
                    body.add_force_at_point(to(Vec3::Y * (t.mass * GRAVITY / t.kind.floats * deep)), to(p), true);
                }
                t.soaked += DT;
                let slow = if t.wet > 0.0 { 1.0 - (0.6 + 2.8 * t.wet) * DT } else { 1.0 };
                body.set_linvel(to(t.vel * slow), true);
                if t.wet > 0.0 {
                    body.set_angvel(to(t.spin * (1.0 - (1.5 + 3.5 * t.wet) * DT)), true);
                }
                if was == 0.0 && t.wet > 0.0 && t.vel.y < -1.2 && splashes < KNOCKS {
                    splashes += 1;
                    ev.push(Event::Burst(Burst::Splash, t.com.with_y(top + 0.02), Vec3::Y));
                }
            }
            // The last small swings die away sooner.
            if t.hangs && t.vel.length() < 0.35 {
                let slow = 1.0 - 1.1 * DT;
                body.set_linvel(to(t.vel * slow), true);
                body.set_angvel(to(t.spin * slow), true);
            }
            from(body.linvel())
        }).collect()
    }

    /// Reads the solver: knocks, breaks, sleep, and what got lost.
    fn settle(&mut self, level: &Level, before: Vec<Vec3>, her: Vec3, depth: f32, ph: &Physics, ev: &mut Vec<Event>) {
        let mut knocks: Vec<(f32, usize)> = vec![];
        let mut lost = vec![];
        for (k, t) in self.things.iter_mut().enumerate() {
            if t.state != State::Awake {
                continue;
            }
            let b = &self.solver.bodies[t.body];
            (t.pos, t.rot) = (from(b.translation()), Quat::from_array(b.rotation().to_array()));
            (t.vel, t.spin, t.com) = (from(b.linvel()), from(b.angvel()), from(b.center_of_mass()));
            t.bounds = bounds(b, &self.solver.colliders);
            t.hush -= DT;
            if !t.pos.is_finite() || t.com.y < depth || t.com.distance(her) > LOST {
                lost.push(k);
                continue;
            }
            let blow = (t.vel - before[k] + Vec3::Y * (GRAVITY * DT * (1.0 - t.wet))).length();
            if t.kind.tough.is_some_and(|most| blow > most) {
                self.broken.push((k, before[k] * 0.35));
                continue;
            }
            if blow > 0.55 && t.hush <= 0.0 {
                knocks.push((blow, k));
            }
            let still = t.vel.length() < 0.12 && t.spin.length() < 0.6;
            t.calm = if still { t.calm + DT } else { 0.0 };
            // Trembling in a corner, or turning on the spot for ever.
            let (at, turn, since) = &mut t.post;
            *since += DT;
            let (far, much) = if t.hangs || t.wet > 0.0 { (0.012, 0.05) } else { (0.05, 0.2) };
            if at.distance(t.pos) > far || turn.angle_between(t.rot) > much {
                t.post = (t.pos, t.rot, 0.0);
            }
        }
        knocks.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (blow, k) in knocks.into_iter().take(KNOCKS) {
            let at = self.things[k].com;
            self.knock(k, blow, at, ev);
            if blow > 3.0 && self.things[k].wet == 0.0 {
                ev.push(Event::Burst(Burst::Dust, self.things[k].com.with_y(self.things[k].bounds.lo.y + 0.03), Vec3::Y));
            }
        }
        for k in lost {
            self.remove(k);
        }
        self.fall_apart(level);
        for k in 0..self.things.len() {
            let rests = |t: &Thing| t.state != State::Awake || t.calm > if t.hangs || t.wet > 0.0 { 2.0 } else { CALM } || t.post.2 > TREMBLE;
            if self.things[k].state == State::Awake && level.loose[k].group == k && Self::group(level, k).all(|i| rests(&self.things[i])) {
                for i in Self::group(level, k) {
                    self.sleep(i, Some(ph));
                }
            }
        }
    }

    /// Takes out what broke and pays what was inside, once. The pieces wait for `breaks`.
    fn fall_apart(&mut self, level: &Level) {
        let all: Vec<usize> = self.broken.iter().map(|b| b.0).filter(|k| self.things[*k].state != State::Gone).collect();
        for k in all {
            self.remove(k);
            self.wake_above(level, k);
            let l = &level.loose[k];
            if !std::mem::replace(&mut self.looted[k], true) && let Some(kind) = breakables::inside(l.ware, l.pos) {
                self.spoils.push((kind, self.things[k].bounds.mid()));
            }
        }
    }
    /// Hands over what broke since the last time, for its pieces to fly.
    pub fn breaks(&mut self, level: &Level, wreck: &mut Wreck, her: Vec3, ev: &mut Vec<Event>) {
        for (k, push) in std::mem::take(&mut self.broken) {
            let (t, l) = (&self.things[k], &level.loose[k]);
            wreck.burst(level, l.ware, l.scale, Mat4::from_rotation_translation(t.rot, t.pos), t.bounds.mid(), push, her, ev);
        }
    }
    /// Guardians that something flew into in the last step.
    pub fn bumps(&self) -> &[Bump] {
        &self.bumps
    }

    fn knock(&mut self, k: usize, blow: f32, at: Vec3, ev: &mut Vec<Event>) {
        let t = &mut self.things[k];
        if t.hush > 0.0 {
            return;
        }
        t.hush = HUSH;
        let (sound, pitch, gain) = match t.kind.sound {
            Sound::Wood => (Sfx::Tick, 0.62, 0.8),
            Sound::Metal => (Sfx::Tick, 1.12, 0.8),
            Sound::Clay => (Sfx::Tick, 0.86, 0.6),
            Sound::Bone => (Sfx::Tick, 1.45, 0.55),
            Sound::Soft => (Sfx::Land, 0.9, 0.6),
            Sound::Bell => (Sfx::Chime, 0.5, 1.0),
        };
        // Bigger things sound lower.
        let low = (2.0 / t.mass).powf(0.12).clamp(0.8, 1.25);
        ev.push(Event::Clatter { sound, at, gain: gain * (blow / 5.0).clamp(0.12, 1.0), pitch: pitch * low });
    }

    fn drift(&mut self) {
        self.things.iter_mut().filter_map(|t| t.afloat.as_mut()).for_each(|t| *t += DT);
    }

    // ---------- For the others ----------

    /// Where the view meets something loose that is not behind `limit`: there she aims.
    pub fn sight(&self, eye: Vec3, way: Vec3, skip: f32, limit: f32) -> Option<Vec3> {
        let ray = Ray::new(to(eye + way * skip), to(way));
        let all = self.things.iter().filter(|t| t.state != State::Gone);
        all.filter_map(|t| {
            let along = (t.com - eye).dot(way);
            let size = t.bounds.hi.distance(t.bounds.lo) * 0.5;
            // Thin things forgive her a little.
            if along < skip || along > limit + size || (eye + way * along).distance(t.com) > size + 0.02 * along {
                return None;
            }
            let b = &self.solver.bodies[t.body];
            let hit = b.colliders().iter().filter_map(|c| {
                let c = &self.solver.colliders[*c];
                c.shape().cast_ray(c.position(), &ray, limit - skip, true)
            }).min_by(f32::total_cmp);
            match hit {
                Some(d) => Some((skip + d, eye + way * (skip + d))),
                None => {
                    let p = eye + way * along;
                    let near = b.colliders().iter().map(|c| {
                        let c = &self.solver.colliders[*c];
                        from(c.shape().project_point(c.position(), to(p), true).point)
                    }).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))?;
                    (near.distance(p) < 0.016 * along && along < limit).then_some((along, near.lerp(t.com, 0.1)))
                }
            }
        }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| p)
    }

    pub(super) fn draw(&self, f: &mut Frame, level: &Level, scene: &Scene, near: &impl Fn(Vec3, f32) -> bool) {
        let eye = f.camera.eye;
        for (t, l) in self.things.iter().zip(&level.loose) {
            let size = (t.bounds.hi - t.bounds.lo).max_element();
            if t.state == State::Gone || !near(t.com, if size < 0.5 { 42.0 } else { 75.0 }) {
                continue;
            }
            let (bob, tilt) = t.afloat.map_or((0.0, Quat::IDENTITY), |s| {
                // It starts from where it came to rest.
                let (a, k) = (s * 1.7, (s * 0.5).min(1.0));
                (a.sin() * 0.012 * k, Quat::from_rotation_x((a * 0.8).sin() * 0.04 * k) * Quat::from_rotation_z((a * 0.63).sin() * 0.04 * k))
            });
            let xf = Mat4::from_scale_rotation_translation(Vec3::splat(l.scale), tilt * t.rot, t.pos + Vec3::Y * bob);
            // Nothing hides her from the camera.
            let gap = t.bounds.lo.max(eye.min(t.bounds.hi)).distance(eye);
            f.draws.push(Draw { dissolve: (1.2 - gap * 2.0).clamp(0.0, 0.85), ..Draw::new(scene.wares[level.wares.makes[&l.ware].model], xf) });
        }
        for tie in &level.ties {
            let Hold::Chain { anchor, long, model } = tie.hold else { continue };
            let (t, l) = (&self.things[tie.of], &level.loose[tie.of]);
            if t.state == State::Gone || !near(anchor, 60.0) {
                continue;
            }
            let end = t.pos + t.rot * (l.rot.inverse() * (tie.at - l.pos));
            let way = end - anchor;
            let turn = Quat::from_rotation_arc(Vec3::NEG_Y, way.normalize_or(Vec3::NEG_Y));
            f.draws.push(Draw::new(scene.wares[model], Mat4::from_scale_rotation_translation(vec3(1.0, way.length() / long, 1.0), turn, anchor)));
        }
    }

    #[cfg(test)]
    pub fn pose(&self, k: usize) -> Option<(Vec3, Quat)> {
        let t = &self.things[k];
        (t.state != State::Gone).then_some((t.pos, t.rot))
    }
    #[cfg(test)]
    pub fn busy(&self) -> usize {
        self.awake
    }
}

fn ground(shape: SharedShape) -> ColliderBuilder {
    ColliderBuilder::new(shape).friction(0.8).restitution(0.1)
}
fn bounds(b: &rapier3d::prelude::RigidBody, set: &rapier3d::prelude::ColliderSet) -> Bounds {
    b.colliders().iter().map(|c| set[*c].compute_aabb()).fold(Bounds { lo: Vec3::MAX, hi: Vec3::MIN }, |w, b| Bounds { lo: w.lo.min(from(b.mins)), hi: w.hi.max(from(b.maxs)) })
}

#[cfg(test)]
mod tests;
