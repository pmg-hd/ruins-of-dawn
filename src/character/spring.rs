//! Secondary motion of hair, cloth, hanging gear and soft parts: Verlet strands in world space, pulled towards their rest shape.
//! They stay out of the body and the floor, and hair stays outside the cloth.
use super::{
    choker::Choker,
    model::{Chain, Collider, Model},
    skeleton::Skeleton,
};
use crate::types::*;
use std::f32::consts::TAU;

/// Fastest wind that her own movement can cause, m/s. Keeps long falls from turning the cape inside out.
const MAX_DRAUGHT: f32 = 1.7;
/// Longest root jump in one step that still counts as movement.
const TELEPORT: f32 = 1.5;
const MAX_SPEED: f32 = 12.0;
/// Water that soaked hair carries, as a share of its own weight. The spring that holds the curl and the air then have more to move.
const SOAKED: f32 = 1.5;
/// How much of its width a soaked tail loses, as its locks cling together.
const CLING: f32 = 0.34;
/// Joints from the tie down over which that sets in.
const CLING_IN: f32 = 3.0;
/// Largest change of speed in one step that swings gear and soft parts, m/s.
const MAX_JOLT: f32 = 6.0;
/// Share of a push that does not turn into speed: a passing elbow moves a tail aside instead of launching it.
const SOFT_CONTACT: f32 = 0.6;
/// How much of the pull that keeps a segment at its length the joint above it feels. Without it every joint would follow the one
/// above for free, and a strand would crack like a whip.
const REACTION: f32 = 0.9;
/// How far a segment of a tail turns in one step at most, in radians, unless it is that fast already. Everything below swings along
/// with it, so a raised arm that slips under the root, or lets go again, would throw the whole tail. For a moment it may rather sink
/// in or bend too much.
const MAX_SHOVE: f32 = 0.45;
/// Restoring the length after a push can sink the point again; a few passes converge.
const CONTACT_PASSES: u32 = 8;
/// Sewn strips may move apart or together this much of their rest distance.
const SEAM: (f32, f32) = (0.7, 1.12);
const SEAM_PASSES: u32 = 3;
/// Strands of hair stay within this share of their rest distance plus some metres, even if that sinks them into a limb: a tail
/// must not part around an arm. Cloth lies over the limb, so there the contact wins.
const BUNDLE: (f32, f32) = (1.15, 0.006);
const BUNDLE_PASSES: u32 = 6;
/// Cosine from which a limb counts as lying under the cloth.
const UNDER: f32 = 0.6;
/// Distance that hair keeps from cloth: the locks are thicker than the strands that move them.
const COVER: f32 = 0.07;
/// The push fades with depth: hair this deep has gone round the edge of the cloth and must not be torn back through it.
const COVER_DEPTH: f32 = 0.08;
/// Largest push of one pass. Cloth is soft; a firm wall would part the strands of a tail.
const COVER_PUSH: f32 = 0.006;
/// Cloth points farther away than this say nothing about the surface.
const COVER_REACH: f32 = 0.17;
/// Ripples that run down a strand in moving air: speed as a share of the air's, phase between two joints and fastest air that
/// still adds to them.
const RIPPLE: f32 = 0.5;
const RIPPLE_LAG: f32 = 0.75;
const RIPPLE_AIR: f32 = 1.8;

pub struct Springs {
    /// Cloth comes first, because hair lies on top of it.
    sheets: Vec<Sheet>,
    colliders: Vec<Collider>,
    root: Option<(Vec3, Quat)>,
    pub wall: Option<Wall>,
    /// The lounger below her.
    pub seat: Option<Couch>,
    /// Phase of the ripples.
    beat: f32,
    pub(super) choker: Option<Choker>,
    /// Lets the soft parts of her body move.
    pub soft: bool,
}

/// Neighbouring strands sewn together, or a single loose one.
struct Sheet {
    strands: Vec<Strand>,
    seams: Vec<Seam>,
    hair: bool,
    /// Outer side of cloth; hair has none.
    studs: Vec<Stud>,
    phase: f32,
}

struct Strand {
    nodes: Vec<Node>,
    /// Body joint that holds the strand.
    anchor: usize,
    /// The frame it rode on in the last step, and how fast that moved.
    last: (Vec3, Quat),
    speed: Option<Vec3>,
    stiffness: f32,
    damping: f32,
    gravity: f32,
    radius: f32,
    air: f32,
    limit: f32,
    carry: f32,
    /// Part of her body, see `soft.rs`.
    soft: bool,
}

/// One joint, simulated by the point at its far end.
struct Node {
    joint: usize,
    /// Rest direction and length towards the far end.
    dir: Vec3,
    len: f32,
    /// Sideways pull of gravity that the modelled shape already accounts for.
    sag: Vec3,
    pos: Vec3,
    prev: Vec3,
    /// Direction towards the far end when the step began.
    was: Vec3,
    keep: Vec<Contact>,
    /// (sheet of cloth, distance to keep from it), for hair.
    cover: Vec<(usize, f32)>,
}

struct Contact {
    collider: usize,
    /// Never more than the rest distance, so the modelled shape is always reachable.
    distance: f32,
    /// Outer side of cloth that covers this limb: it is always pushed that way.
    out: Option<Vec3>,
}

/// Keeps two points of neighbouring strips together: (strand, node) of each.
struct Seam {
    a: (usize, usize),
    b: (usize, usize),
    len: f32,
}

/// Point of a sheet that knows which way is out.
struct Stud {
    joint: usize,
    /// At rest, in model space.
    at: Vec3,
    out: Vec3,
}

/// What she lies on: where it stands, and whether it is her bed or a lounger.
#[derive(Clone, Copy)]
pub struct Couch {
    pub at: Vec3,
    pub rot: Quat,
    pub bed: bool,
}

/// Steepest climb of a strand out of a pillow, as a share of its length.
const PILLOW_RISE: f32 = 0.45;

/// What strands stay out of, in world space.
struct Obstacles {
    capsules: Vec<(Vec3, Vec3)>,
    /// Points and outward directions of each sheet of cloth.
    cloth: Vec<Vec<(Vec3, Vec3)>>,
    floor: f32,
    wall: Option<Wall>,
    seat: Option<Couch>,
}

impl Obstacles {
    /// Height of whatever a point of a strand would lie on. What hangs beside a lounger or behind it stays there.
    fn support(&self, p: Vec3) -> f32 {
        let Some(Couch { at, rot, bed }) = self.seat else { return self.floor };
        let q = rot.inverse() * (p - at);
        if bed {
            // Like `bedding` in build_bed.py: the mattress, a pillow on each side, and the quilt at the foot.
            let pillow = 1.0 - ((q.x.abs() - 0.36) / 0.33).powi(4) - ((q.z + 0.775) / 0.195).powi(4);
            let quilt = if (0.72..0.97).contains(&q.z) { 0.06 } else { 0.0 };
            let top = 0.53 + 0.10 * pillow.max(0.0).sqrt() + quilt;
            let over = q.x.abs() < 0.82 && q.z.abs() < 1.0 && q.y > 0.35;
            return if over { self.floor.max(at.y + top) } else { self.floor };
        }
        // Like `lounger` in build_home.py: the back leans by 38 degrees.
        let top = 0.445 + (-0.16 - q.z).max(0.0) * 0.781;
        let over = q.x.abs() < 0.33 && (-1.14..1.34).contains(&q.z) && q.y > top - 0.22;
        if over { self.floor.max(at.y + top) } else { self.floor }
    }
    fn in_bed(&self) -> bool {
        self.seat.is_some_and(|c| c.bed)
    }
    /// The cushions that lean on the headboard: a plane, and how far it is from the origin.
    fn headboard(&self, p: Vec3) -> Option<(Vec3, f32)> {
        let Couch { at, rot, .. } = self.seat.filter(|c| c.bed)?;
        let q = rot.inverse() * (p - at);
        if q.x.abs() > 0.95 || !(0.4..1.0).contains(&q.y) || !(-1.2..-0.6).contains(&q.z) {
            return None;
        }
        let normal = rot * vec3(0.0, 0.25, 0.97);
        Some((normal, normal.dot(at + rot * vec3(0.0, 0.53, -0.90))))
    }
    /// How steeply hair may climb where it lies on the pillow: whichever way she turns her head, it never stands on end.
    fn climb(&self, p: Vec3) -> f32 {
        let Some(Couch { at, rot, .. }) = self.seat.filter(|c| c.bed) else { return 1.0 };
        let q = rot.inverse() * (p - at);
        let lies = ((-0.55 - q.z) / 0.1).clamp(0.0, 1.0) * ((1.1 - q.y) / 0.15).clamp(0.0, 1.0);
        1.0 - 0.75 * lies
    }
    /// Lying on her back she has laid her hair over the pillow beside her, on the side to which the `middle` of the bundle
    /// already falls. In shares of its weight.
    fn comb(&self, p: Vec3, middle: &[Vec3]) -> Vec3 {
        let Some(Couch { at, rot, .. }) = self.seat.filter(|c| c.bed) else { return Vec3::ZERO };
        let q = rot.inverse() * (p - at);
        let near = ((-0.62 - q.z) / 0.1).clamp(0.0, 1.0) * ((1.2 - q.y) / 0.15).clamp(0.0, 1.0) * ((0.74 - q.x.abs()) / 0.1).clamp(0.0, 1.0);
        let falls = middle.last().map_or(0.0, |end| (rot.inverse() * (*end - middle[0])).x);
        let side = if falls.abs() > 0.05 { falls } else { q.x };
        // On her front it falls away from the near edge, or nobody sees her face.
        let up = ((q.z + 0.36) / 0.08).clamp(0.0, 1.0) * ((0.25 - q.z) / 0.1).clamp(0.0, 1.0) * ((1.35 - q.y) / 0.1).clamp(0.0, 1.0) * ((0.65 - q.x.abs()) / 0.1).clamp(0.0, 1.0);
        rot * (vec3(1.5 * side.signum(), -1.0, 0.35) * near - Vec3::X * (0.7 * q.x.signum() * up))
    }
}

/// Stone she hangs at: below `edge`, and behind it as seen from where `out` points.
#[derive(Clone, Copy)]
pub struct Wall {
    pub edge: Vec3,
    pub out: Vec3,
}

/// Obstacles as one bundle of hair sees them.
#[derive(Clone, Copy)]
struct Around<'a> {
    obstacles: &'a Obstacles,
    /// Middle of the bundle at each row; empty for anything else. A limb pushes all its strands to that side.
    middle: &'a [Vec3],
    /// Closing a gap goes before limbs and cloth, and may bend the hair more than its own motion does.
    closing: bool,
}

/// Points with `normal · p < height` are out of bounds.
#[derive(Clone, Copy)]
struct HalfSpace {
    normal: Vec3,
    height: f32,
}

impl Springs {
    pub fn new(model: &Model) -> Self {
        let mut groups: Vec<Vec<&Chain>> = vec![];
        for c in &model.chains {
            match groups.last_mut().filter(|_| c.sewn) {
                Some(group) => group.push(c),
                None => groups.push(vec![c]),
            }
        }
        let head = model.joint("head");
        let hair = |g: &Vec<&Chain>| model.joints[g[0].joints[0]].parent == head;
        // Stable, so everything else keeps the order of the file.
        groups.sort_by_key(hair);
        let mut sheets: Vec<Sheet> = groups.iter().enumerate().map(|(k, g)| Sheet::new(model, g, !hair(g), k as f32 * 1.7)).collect();
        let cloth: Vec<_> = sheets.iter().map(|s| s.studs.iter().map(|p| (p.at, p.out)).collect::<Vec<_>>()).collect();
        for node in sheets.iter_mut().filter(|s| s.studs.is_empty()).flat_map(|s| &mut s.strands).filter(|s| Some(s.anchor) == head).flat_map(|s| &mut s.nodes) {
            let over = |(k, studs): (usize, &Vec<_>)| surface(studs, node.pos, f32::MAX).map(|s| (k, (s.normal.dot(node.pos) - s.height).min(COVER)));
            node.cover = cloth.iter().enumerate().filter_map(over).filter(|(_, d)| *d > 0.0).collect();
        }
        Self { sheets, colliders: model.colliders.clone(), root: None, wall: None, seat: None, beat: 0.0, choker: Choker::new(model), soft: true }
    }

    #[cfg(test)]
    pub(super) fn choker(&self) -> Option<&Choker> {
        self.choker.as_ref()
    }

    /// The strands stay as they are, but other clothes hold her body and lie under the choker.
    pub fn dress(&mut self, model: &Model) {
        self.choker = Choker::new(model);
        for strand in self.sheets.iter_mut().flat_map(|s| &mut s.strands).filter(|s| s.soft) {
            if let Some(c) = model.chains.iter().find(|c| c.joints[0] == strand.nodes[0].joint) {
                strand.tune(c);
            }
        }
    }

    /// The next step starts from the rest shape, at rest.
    pub fn reset(&mut self) {
        self.root = None;
        self.wall = None;
        self.beat = 0.0;
        if let Some(choker) = &mut self.choker {
            choker.reset();
        }
    }

    /// `s` holds the solved body; the joints of every strand are written back to it. `root` is at her feet, on the floor.
    pub fn step(&mut self, h: f32, s: &mut Skeleton, root: (Vec3, Quat), wind: Vec3, hair: [f32; 4]) {
        let last = self.root.replace(root).filter(|last| last.0.distance(root.0) < TELEPORT);
        let draught = last.map_or(0.0, |last| (root.0.distance(last.0) / h).min(6.0) * 0.25) + wind.length().min(3.0);
        self.beat = (self.beat + h * TAU * (0.45 + 0.3 * draught)) % (TAU * 64.0);
        let mut obstacles = Obstacles {
            capsules: self.colliders.iter().map(|c| (s.point(c.joint, c.a), s.point(c.joint, c.b))).collect(),
            cloth: Vec::with_capacity(self.sheets.len()),
            floor: root.0.y,
            wall: self.wall,
            seat: self.seat,
        };
        for sheet in &mut self.sheets {
            let wet = if sheet.hair { hair } else { [0.0; 4] };
            for strand in &mut sheet.strands {
                strand.ride(last.is_some() && (self.soft || !strand.soft), s, root, h, wet);
            }
            let middle = sheet.middle();
            for strand in sheet.strands.iter_mut().filter(|strand| self.soft || !strand.soft) {
                let around = Around { obstacles: &obstacles, middle: &middle, closing: false };
                strand.advance(h, s, wind, self.beat + sheet.phase, around, wet);
            }
            sheet.sew(s, &obstacles);
            if sheet.hair && sheet.is_bundle() {
                sheet.cling(s, wet);
            }
            obstacles.cloth.push(sheet.studs.iter().map(|p| (s.point(p.joint, p.at), s.rot(p.joint) * p.out)).collect());
        }
        if let Some(choker) = &mut self.choker {
            choker.step(h, s);
        }
    }
}

impl Sheet {
    fn new(model: &Model, chains: &[&Chain], cloth: bool, phase: f32) -> Self {
        let mut strands: Vec<_> = chains.iter().map(|c| Strand::new(model, c)).collect();
        let mut seams = vec![];
        for (k, pair) in strands.windows(2).enumerate() {
            let rows = pair[0].nodes.len().min(pair[1].nodes.len());
            // Straight across, plus both diagonals so that the sheet does not shear.
            let pairs = (0..rows).flat_map(|i| [(i, i), (i, i + 1), (i + 1, i)]).filter(|(i, j)| i.max(j) < &rows);
            seams.extend(pairs.map(|(i, j)| Seam { a: (k, i), b: (k + 1, j), len: pair[0].nodes[i].pos.distance(pair[1].nodes[j].pos) }));
        }
        let studs = if cloth && strands.len() > 1 { Self::studs(model, &strands) } else { vec![] };
        // The part of the body that carries the sheet; only limbs beyond it can swing through the cloth.
        let trunk: Vec<_> = std::iter::successors(Some(strands[0].anchor), |&j| model.joints[j].parent).collect();
        for n in strands.iter_mut().flat_map(|strand| &mut strand.nodes) {
            let Some(stud) = studs.iter().find(|p| p.joint == n.joint) else { continue };
            for contact in &mut n.keep {
                let k = &model.colliders[contact.collider];
                let under = (n.pos - closest(k.a, k.b, n.pos)).normalize_or_zero().dot(stud.out) > UNDER;
                contact.out = (under && !trunk.contains(&k.joint)).then_some(stud.out);
            }
        }
        Self { strands, seams, studs, phase, hair: !cloth }
    }

    fn studs(model: &Model, strands: &[Strand]) -> Vec<Stud> {
        let mut studs = vec![];
        for (k, strand) in strands.iter().enumerate() {
            let (left, right) = (&strands[k.saturating_sub(1)], &strands[(k + 1).min(strands.len() - 1)]);
            for (i, n) in strand.nodes.iter().enumerate() {
                let across = right.nodes[i].pos - left.nodes[i].pos;
                let out = n.dir.cross(across).normalize_or(Vec3::NEG_Z);
                // Away from the middle of the body.
                let out = if out.dot(n.pos.with_y(0.0)) < 0.0 { -out } else { out };
                if i == 0 {
                    studs.push(Stud { joint: n.joint, at: model.joints[n.joint].pos, out });
                }
                studs.push(Stud { joint: n.joint, at: n.pos, out });
            }
        }
        studs
    }

    fn is_bundle(&self) -> bool {
        self.studs.is_empty() && self.strands.len() > 1
    }

    fn middle(&self) -> Vec<Vec3> {
        if !self.is_bundle() {
            return vec![];
        }
        let rows = self.strands.iter().map(|strand| strand.nodes.len()).min().unwrap_or(0);
        (0..rows).map(|i| self.strands.iter().map(|strand| strand.nodes[i].pos).sum::<Vec3>() / self.strands.len() as f32).collect()
    }

    /// The locks of a wet tail draw in around its strands.
    fn cling(&self, s: &mut Skeleton, wet: [f32; 4]) {
        for strand in &self.strands {
            for (i, n) in strand.nodes.iter().enumerate() {
                s.draw_in(n.joint, n.dir, CLING * strand.water(i, s, wet) * (i as f32 / CLING_IN).min(1.0));
            }
        }
    }

    /// Pulls the strips back together.
    fn sew(&mut self, s: &mut Skeleton, obstacles: &Obstacles) {
        if self.seams.is_empty() {
            return;
        }
        for _ in 0..SEAM_PASSES {
            for Seam { a, b, len } in &self.seams {
                let fix = self.gap(*a, *b, len * SEAM.0, len * SEAM.1) * 0.5;
                self.strands[a.0].nodes[a.1].pos += fix;
                self.strands[b.0].nodes[b.1].pos -= fix;
            }
            let middle = self.middle();
            self.strands.iter_mut().for_each(|strand| strand.constrain(s, Around { obstacles, middle: &middle, closing: false }));
        }
        if self.is_bundle() {
            self.bundle(s, obstacles);
        }
    }

    /// Closes the gaps of a parted bundle from the root down: every row hangs from one that is already together.
    fn bundle(&mut self, s: &mut Skeleton, obstacles: &Obstacles) {
        let rows = self.strands.iter().map(|strand| strand.nodes.len()).max().unwrap_or(0);
        let mut parted = false;
        let middle = self.middle();
        let around = Around { obstacles, middle: &middle, closing: false };
        for row in 0..rows {
            if parted {
                self.strands.iter_mut().filter(|strand| row < strand.nodes.len()).for_each(|strand| {
                    strand.constrain_node(row, s, around);
                });
            }
            for _ in 0..BUNDLE_PASSES {
                let mut calm = true;
                for Seam { a, b, len } in self.seams.iter().filter(|q| q.a.1.max(q.b.1) == row) {
                    let gap = self.gap(*a, *b, 0.0, len * BUNDLE.0 + BUNDLE.1);
                    if gap == Vec3::ZERO {
                        continue;
                    }
                    calm = false;
                    // The rows above are settled; only this one moves.
                    let share = if a.1 == b.1 { 0.5 } else { 1.0 };
                    for (end, fix) in [(a, gap * share), (b, -gap * share)] {
                        if end.1 == row {
                            self.strands[end.0].nodes[row].pos += fix;
                            self.strands[end.0].constrain_node(row, s, Around { closing: true, ..around });
                        }
                    }
                }
                if calm {
                    break;
                }
                parted = true;
            }
        }
    }

    /// How far `a` has to move towards `b` for their distance to be between `low` and `high`.
    fn gap(&self, a: (usize, usize), b: (usize, usize), low: f32, high: f32) -> Vec3 {
        let d = self.strands[b.0].nodes[b.1].pos - self.strands[a.0].nodes[a.1].pos;
        let now = d.length().max(1e-6);
        if (low..=high).contains(&now) { Vec3::ZERO } else { d * (1.0 - now.clamp(low, high) / now) }
    }
}

impl Strand {
    fn new(model: &Model, c: &Chain) -> Self {
        let soft = super::soft::is_soft(&model.joints[c.joints[0]].name);
        let ends = c.joints.iter().skip(1).map(|&j| model.joints[j].pos).chain([c.tip]);
        let node = |(&joint, end): (&usize, Vec3)| {
            let offset = end - model.joints[joint].pos;
            let dir = offset.normalize_or(Vec3::NEG_Y);
            let reach = |k: &Collider| (k.radius + c.radius).min(end.distance(closest(k.a, k.b, end)));
            let contact = |(collider, distance)| Contact { collider, distance, out: None };
            // Soft parts are the body itself, so nothing holds them but their own limit: not a seat or a wall she leans on, either.
            let keep = model.colliders.iter().map(reach).enumerate().filter(|(_, d)| !soft && *d > 0.01).map(contact).collect();
            Node { joint, dir, len: offset.length().max(1e-3), sag: Vec3::NEG_Y.reject_from_normalized(dir), pos: end, prev: end, was: dir, keep, cover: vec![] }
        };
        Self {
            nodes: c.joints.iter().zip(ends).map(node).collect(),
            anchor: model.joints[c.joints[0]].parent.unwrap_or(0),
            last: Default::default(),
            speed: None,
            stiffness: c.stiffness,
            damping: c.damping,
            gravity: c.gravity,
            radius: c.radius,
            air: c.air,
            limit: c.limit,
            carry: c.carry,
            soft,
        }
    }

    fn tune(&mut self, c: &Chain) {
        (self.stiffness, self.damping, self.limit, self.carry) = (c.stiffness, c.damping, c.limit, c.carry);
    }

    /// How wet node `i` is, 0..1, from the amounts at the crown, at the sides and on the upper and lower tail.
    fn water(&self, i: usize, s: &Skeleton, wet: [f32; 4]) -> f32 {
        let [top, tip] = if s.rest(self.nodes[0].joint).z < -0.1 { [wet[2], wet[3]] } else { [wet[0], wet[1]] };
        top + (tip - top) * ((i + 1) as f32 / self.nodes.len() as f32)
    }

    /// Soft parts and gear on a single joint. They bend gently towards their limit instead of stopping dead.
    fn is_short(&self) -> bool {
        self.nodes.len() == 1
    }

    /// Moves the strand along with her body, or puts it in its rest shape when there is no `past` to continue.
    fn ride(&mut self, past: bool, s: &Skeleton, root: (Vec3, Quat), h: f32, wet: [f32; 4]) {
        let n = &self.nodes[0];
        let to = if self.is_short() { (s.point(self.anchor, s.rest(n.joint) + n.dir * n.len), s.rot(self.anchor)) } else { root };
        let from = std::mem::replace(&mut self.last, to);
        if !past {
            self.speed = None;
            for n in &mut self.nodes {
                n.pos = s.point(self.anchor, s.rest(n.joint) + n.dir * n.len);
                n.prev = n.pos;
            }
        } else if self.is_short() {
            self.ride_along(from, to, h);
        } else {
            self.trail_behind(from, to, h, mass(self.water(self.nodes.len() / 2, s, wet)));
        }
    }

    /// Long strands follow a share of the way she travels, so moving air is what they feel of a steady run. Heavy ones feel less of it.
    fn trail_behind(&mut self, from: (Vec3, Quat), to: (Vec3, Quat), h: f32, mass: f32) {
        let travel = to.0.distance(from.0);
        let share = (1.0 - (1.0 - self.carry) / mass).max(1.0 - MAX_DRAUGHT * h / travel.max(1e-6));
        let (shift, turn) = ((to.0 - from.0) * share, Quat::IDENTITY.slerp(to.1 * from.1.inverse(), self.carry));
        for n in &mut self.nodes {
            for p in [&mut n.pos, &mut n.prev] {
                *p = from.0 + turn * (*p - from.0) + shift;
            }
        }
    }

    /// Short ones move with the joint that holds them. Only a change of its speed swings them, never a steady run.
    fn ride_along(&mut self, from: (Vec3, Quat), to: (Vec3, Quat), h: f32) {
        let speed = (to.0 - from.0) / h;
        let jolt = self.speed.replace(speed).map_or(Vec3::ZERO, |old| (speed - old).clamp_length_max(MAX_JOLT)) * (1.0 - self.carry);
        let turn = to.1 * from.1.inverse();
        let n = &mut self.nodes[0];
        let drift = turn * (n.pos - n.prev) - jolt * h;
        n.pos = to.0 + turn * (n.pos - from.0);
        n.prev = n.pos - drift;
    }

    /// Integrates one step and leaves the strand in a valid shape.
    fn advance(&mut self, h: f32, s: &mut Skeleton, wind: Vec3, beat: f32, around: Around, wet: [f32; 4]) {
        let body = s.rot(self.anchor);
        let count = self.nodes.len() as f32;
        // Hair that lies on a pillow has nothing to hold up, and the linen slows it down.
        let (loose, slow) = if around.obstacles.in_bed() && !self.is_short() { (0.4, 3.0) } else { (1.0, 1.0) };
        let (stiffness, keep_speed) = (self.stiffness * loose, (-self.damping * slow * h).exp());
        // Gear and soft parts swing with her, not with the wind.
        let ripples = if self.is_short() { 0.0 } else { RIPPLE * (self.damping + self.air) };
        for i in 0..self.nodes.len() {
            let water = self.water(i, s, wet);
            let n = &mut self.nodes[i];
            let (base, frame) = s.follow(n.joint);
            let depth = (i + 1) as f32 / count;
            // Water makes the hair heavier: the curl holds up less of it, and both spring and air take longer to set it in motion.
            let mass = mass(water);
            let speed = ((n.pos - n.prev) / h).clamp_length_max(MAX_SPEED) * keep_speed * (1.0 - 4.0 * h * water).max(0.0);
            let pull = (base + frame * n.dir * n.len - n.pos) * (stiffness / mass);
            let weight = (Vec3::NEG_Y - body * n.sag / mass + around.obstacles.comb(n.pos, around.middle)) * self.gravity;
            // The loose end is lighter, so the air holds it back more.
            let flow = wind - speed;
            let along = (n.pos - base).normalize_or(Vec3::NEG_Y);
            let across = flow.cross(along).clamp_length_max(RIPPLE_AIR);
            let (sin, cos) = (beat - i as f32 * RIPPLE_LAG).sin_cos();
            let ripple = (across * sin + across.cross(along) * (0.6 * cos)) * (ripples * depth);
            n.was = along;
            n.prev = n.pos;
            let air = (flow * ((0.5 + depth) * self.air) + ripple) / mass;
            n.pos += (speed + (pull + weight + air) * h) * h;
            let tug = self.constrain_node(i, s, around);
            if i > 0 {
                // The modelled shape already accounts for the weight it carries.
                self.nodes[i - 1].prev += (tug + weight * (h * h)) * REACTION;
            }
        }
    }

    fn constrain(&mut self, s: &mut Skeleton, around: Around) {
        for i in 0..self.nodes.len() {
            self.constrain_node(i, s, around);
        }
    }

    /// Length, bend and contacts of one node; then its joint follows. Returns how far length and bend moved it.
    fn constrain_node(&mut self, i: usize, s: &mut Skeleton, around: Around) -> Vec3 {
        let short = self.is_short();
        let n = &mut self.nodes[i];
        let (base, frame) = s.follow(n.joint);
        let rest = frame * n.dir;
        let limit = if short || around.closing { self.limit * 3.0 } else { self.limit };
        let free = limit_angle(rest, n.pos - base, limit) * n.len;
        let tug = base + free - n.pos;
        let mut to = free;
        if !around.closing {
            to = around.obstacles.push_out(base, to, rest, s.rot(self.anchor), n, around.middle.get(i));
            if !around.middle.is_empty() {
                to = limit_angle(n.was, to, n.was.angle_between(n.pos - base).max(MAX_SHOVE)) * n.len
            }
            n.prev += (to - free) * SOFT_CONTACT;
        }
        // The floor has the last word. Locks and hems are thicker than the strands that carry them.
        let in_bed = around.obstacles.in_bed();
        let ground = around.obstacles.support(base + to) + self.radius * if in_bed { 1.0 } else { 2.0 } - base.y;
        if to.y < ground && !self.soft {
            // A pillow gives way under her head, so what is caught in there comes up gently instead of standing on end.
            to = lay_on(to, Vec3::Y, ground.min(if in_bed { n.len * PILLOW_RISE } else { n.len }), rest, n.len);
        }
        let climb = if self.soft || short { 1.0 } else { around.obstacles.climb(base) };
        if to.y > n.len * climb {
            to = lay_on(to, Vec3::NEG_Y, -n.len * climb, rest, n.len);
        }
        if let Some((normal, height)) = around.obstacles.headboard(base + to).filter(|_| !self.soft && !short) {
            let height = height + self.radius - normal.dot(base);
            if normal.dot(to) < height {
                to = lay_on(to, normal, height.min(n.len * 0.8), rest, n.len);
            }
        }
        if let Some(wall) = around.obstacles.wall.filter(|_| !self.soft) {
            // Out of the stone the short way: up onto the top or back out of the face.
            let (up, out) = (wall.edge.y - base.y, wall.out.dot(wall.edge - base));
            let (sunk, inside) = (up - to.y, out - wall.out.dot(to));
            if sunk > 0.0 && inside > -2.0 * self.radius {
                let (normal, height) = if sunk < inside { (Vec3::Y, up) } else { (wall.out, out) };
                to = lay_on(to, normal, height + 2.0 * self.radius, rest, n.len)
            }
        }
        n.pos = base + to;
        let mut turn = Quat::from_rotation_arc(rest, to / n.len);
        if short {
            let (axis, angle) = turn.to_axis_angle();
            turn = Quat::from_axis_angle(axis, self.limit * (angle / self.limit).tanh());
        }
        s.set(n.joint, base, turn * frame);
        tug
    }
}

impl Obstacles {
    /// Turns the segment `to`, which starts at `base`, until its end is clear.
    fn push_out(&self, base: Vec3, mut to: Vec3, rest: Vec3, body: Quat, n: &Node, middle: Option<&Vec3>) -> Vec3 {
        let end = base + to;
        for &(k, distance) in &n.cover {
            if let Some(w) = surface(&self.cloth[k], end, COVER_REACH) {
                let missing = w.height + distance - w.normal.dot(end);
                let hold = 1.0 - (missing - distance).max(0.0) / COVER_DEPTH;
                if missing > 0.0 && hold > 0.0 {
                    to = (to + w.normal * (missing.min(COVER_PUSH) * hold)).normalize_or(rest) * n.len;
                }
            }
        }
        for _ in 0..CONTACT_PASSES {
            let mut clear = true;
            for &Contact { collider, distance, out: outer } in &n.keep {
                let (a, b) = self.capsules[collider];
                let near = closest(a, b, base + to);
                let mut out = base + to - near;
                if out.length_squared() < distance * distance {
                    let side = outer.map(|o| body * o).or_else(|| middle.map(|&m| m - closest(a, b, m)));
                    if let Some(side) = side.filter(|side| side.dot(out) < 0.0) {
                        out = side;
                    }
                    to = (near + out.normalize_or(rest) * distance - base).normalize_or(rest) * n.len;
                    clear = false;
                }
            }
            if clear {
                break;
            }
        }
        to
    }
}

/// Of hair from dry, 0, to soaked, 1, relative to dry hair.
fn mass(water: f32) -> f32 {
    1.0 + SOAKED * water
}

/// Plane that best fits the part of a sheet around `p`, if any of its points is within `reach`.
fn surface(points: &[(Vec3, Vec3)], p: Vec3, reach: f32) -> Option<HalfSpace> {
    let (mut total, mut normal, mut height) = (0.0, Vec3::ZERO, 0.0);
    for &(at, out) in points {
        let d2 = p.distance_squared(at);
        if d2 < reach * reach {
            let near = 1.0 - d2 / (reach * reach);
            let w = near * near / (d2 + 1e-4);
            total += w;
            normal += out * w;
            height += out.dot(p - at) * w;
        }
    }
    let normal = normal.try_normalize()?;
    Some(HalfSpace { normal, height: normal.dot(p) - height / total })
}

/// Lifts the end of a segment of length `len` to `height` along the normal of a surface and spreads the rest of it over that.
fn lay_on(to: Vec3, normal: Vec3, height: f32, rest: Vec3, len: f32) -> Vec3 {
    let height = height.min(len);
    let flat = |v: Vec3| v.reject_from_normalized(normal).try_normalize();
    let along = flat(to).or(flat(rest)).unwrap_or(normal.any_orthonormal_vector());
    along * (len * len - height * height).sqrt() + normal * height
}

/// Unit vector along `v`, at most `limit` radians away from `rest`.
fn limit_angle(rest: Vec3, v: Vec3, limit: f32) -> Vec3 {
    let v = v.normalize_or(rest);
    let angle = rest.angle_between(v);
    if angle <= limit {
        return v;
    }
    let axis = rest.cross(v).normalize_or(rest.any_orthonormal_vector());
    Quat::from_axis_angle(axis, limit) * rest
}

/// Point of the segment `a`-`b` closest to `p`.
fn closest(a: Vec3, b: Vec3, p: Vec3) -> Vec3 {
    let ab = b - a;
    a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f32 = 1.0 / 60.0;

    struct Rig {
        s: Skeleton,
        springs: Springs,
    }

    impl Rig {
        fn new() -> Self {
            Self::wearing(crate::character::Clothes::MODEL)
        }
        fn wearing(clothes: crate::character::Clothes) -> Self {
            let model = crate::character::dressed(clothes).unwrap();
            Self { s: Skeleton::new(&model), springs: Springs::new(&model) }
        }
        fn step(&mut self, pos: Vec3, rot: Quat, pose: &Pose, wind: Vec3) {
            self.s.pose(pos, rot, pose);
            self.springs.step(H, &mut self.s, (pos, rot), wind, [0.0; 4]);
        }
        fn strands(&self) -> impl Iterator<Item = &Strand> {
            self.springs.sheets.iter().flat_map(|s| &s.strands)
        }
        fn ends(&self) -> Vec<Vec3> {
            self.strands().flat_map(|s| s.nodes.iter().map(|n| n.pos)).collect()
        }
        /// Largest distance between a simulated point and where the unbent model would put it.
        fn stretch(&self) -> f32 {
            let rest = self.strands().flat_map(|s| s.nodes.iter().map(|n| self.s.point(s.anchor, self.s.rest(n.joint) + n.dir * n.len)));
            self.ends().iter().zip(rest).map(|(a, b)| a.distance(b)).fold(0.0, f32::max)
        }
        /// Deepest penetration into the body, beyond what the rest shape already has.
        fn depth(&self) -> f32 {
            let mut deepest = 0.0f32;
            for n in self.strands().flat_map(|s| &s.nodes) {
                for &Contact { collider: i, distance, .. } in &n.keep {
                    let c = &self.springs.colliders[i];
                    let near = closest(self.s.point(c.joint, c.a), self.s.point(c.joint, c.b), n.pos);
                    deepest = deepest.max(distance - near.distance(n.pos));
                }
            }
            deepest
        }
    }

    /// Her hair in bed, clip by clip, from the middle of the bed.
    fn in_bed(side: f32, clips: &[u8], mut look: impl FnMut(u8, f32, &Rig)) {
        use crate::{anim::Animator, player::bed};
        let mut r = Rig::new();
        r.springs.seat = Some(Couch { at: Vec3::ZERO, rot: Quat::IDENTITY, bed: true });
        let (pos, rot) = (bed::BESIDE * vec3(side, 1.0, 1.0), Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * side));
        let mut a = Animator::new();
        let mut i = AnimInput { state: MoveState::Lounge, shimmy: side, ..Default::default() };
        for &clip in clips {
            i.combo = clip;
            let n = (bed::seconds(clip) / H) as u32;
            for k in 0..n {
                a.update(H, pos, rot, &i);
                i.t += H;
                r.step(pos, rot, &a.pose, Vec3::ZERO);
                look(clip, k as f32 * H, &r);
            }
        }
    }

    #[test]
    fn her_hair_lies_beside_her_in_bed() {
        use crate::player::bed::*;
        let mut wrong = vec![];
        for side in [1.0, -1.0] {
            in_bed(side, &[IN, BACK, CEILING, STRETCH, CUDDLE, KNEE, HAIR, BACK, OVER, FRONT, ROUND, CURL, SLEEP, WAKE], |clip, t, r| {
                let tail = &r.springs.sheets.last().unwrap().strands;
                for s in tail {
                    let (root, end) = (s.nodes[0].pos, s.nodes.last().unwrap().pos);
                    let high = s.nodes.iter().fold(0.0, |h: f32, n| h.max(n.pos.y));
                    let lies = match clip {
                        // Whatever she does on her back, it never flies up.
                        CEILING | STRETCH | CUDDLE | KNEE => high < 0.98,
                        BACK | HAIR if t > 2.0 => high < 0.94 && (end.x - root.x).abs() > 0.1,
                        SLEEP => high < 1.0,
                        _ => true,
                    };
                    let through = clip != IN && s.nodes.iter().any(|n| n.pos.x.abs() < 0.8 && (n.pos.y < 0.47 || n.pos.z < -1.06));
                    if !lies || through {
                        wrong.push(format!("{clip} at {t:.2}, side {side}: {}", s.nodes.iter().step_by(2).map(|n| format!("{:.2}", n.pos)).collect::<String>()));
                    }
                }
            });
        }
        assert!(wrong.is_empty(), "{} strands, such as\n{}", wrong.len(), wrong.iter().step_by(wrong.len() / 24 + 1).cloned().collect::<Vec<_>>().join("\n"));
    }

    #[test]
    fn stays_in_shape_when_standing_still() {
        let mut r = Rig::new();
        for _ in 0..300 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        assert!(r.stretch() < 0.01, "drifted {}", r.stretch());
    }

    #[test]
    fn a_coat_hangs_still_and_lifts_over_a_raised_thigh() {
        let mut r = Rig::wearing(crate::character::Clothes::from_key("winter").unwrap());
        assert!(r.strands().count() > Rig::new().strands().count());
        for _ in 0..300 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        assert!(r.stretch() < 0.015, "drifted {}", r.stretch());
        let hips = r.springs.sheets.iter().position(|s| !s.hair && s.strands.len() == 10).expect("the skirt of the coat");
        let front = |r: &Rig| r.springs.sheets[hips].strands[0].nodes[1].pos;
        let still = front(&r);
        let thigh = BONE_NAMES.iter().position(|n| *n == "leftUpperLeg").unwrap();
        let mut pose = Pose::default();
        pose.rot[thigh] = Quat::from_rotation_x(-1.2);
        for _ in 0..120 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &pose, Vec3::ZERO);
        }
        assert!(front(&r).distance(still) > 0.03, "the hem stays at {still}");
    }

    #[test]
    fn survives_violent_motion_and_comes_back() {
        let mut r = Rig::wearing(crate::character::Clothes::from_key("winter").unwrap());
        for n in 0..600u32 {
            let t = n as f32 * H;
            let mut pose = Pose::default();
            pose.rot[5] = Quat::from_rotation_x((t * 9.0).sin() * 0.8) * Quat::from_rotation_y((t * 13.0).sin());
            pose.rot[1] = Quat::from_rotation_x((t * 7.0).sin() * 0.7);
            let pos = vec3((t * 5.0).sin() * 3.0, (t * 11.0).cos().abs() * 2.0, t * 8.0);
            r.step(pos, Quat::from_rotation_y((n / 20) as f32 * 2.6), &pose, vec3(9.0, 0.0, -9.0));
            for p in r.ends() {
                assert!(p.is_finite() && p.distance(pos) < 3.0, "strand escaped to {p} at step {n}");
            }
        }
        let end = vec3(0.0, 0.0, 80.0);
        for _ in 0..300 {
            r.step(end, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        assert!(r.stretch() < 0.02, "did not settle: {}", r.stretch());
    }

    #[test]
    fn stays_out_of_the_body() {
        let mut r = Rig::new();
        let mut worst = 0.0f32;
        for n in 0..600u32 {
            let t = n as f32 * H;
            let mut pose = Pose::default();
            pose.rot[1] = Quat::from_rotation_x((t * 2.0).sin() * 0.5);
            pose.rot[5] = Quat::from_rotation_x((t * 3.0).sin() * 0.4);
            pose.rot[14] = Quat::from_rotation_x(-(t * 6.0).sin());
            pose.rot[18] = Quat::from_rotation_x((t * 6.0).sin());
            r.step(vec3(0.0, 0.0, t * 5.0), Quat::IDENTITY, &pose, vec3(2.0, 0.0, 1.0));
            worst = worst.max(r.depth());
        }
        assert!(worst < 0.02, "penetrated {worst}");
    }

    #[test]
    fn sewn_strips_stay_together() {
        let mut r = Rig::new();
        assert!(r.springs.sheets.iter().any(|s| !s.seams.is_empty()));
        for n in 0..600u32 {
            let t = n as f32 * H;
            let turn = Quat::from_rotation_y((t * 2.0).sin() * 2.0);
            let gust = vec3((t * 3.0).sin(), 0.4, (t * 1.7).cos()) * 5.0;
            r.step(vec3(0.0, (t * 4.0).sin().abs(), t * 5.0), turn, &Pose::default(), gust);
            for (sheet, s) in r.springs.sheets.iter().flat_map(|sheet| sheet.seams.iter().map(move |s| (sheet, s))) {
                let (a, b) = (sheet.strands[s.a.0].nodes[s.a.1].pos, sheet.strands[s.b.0].nodes[s.b.1].pos);
                assert!(a.distance(b) < s.len * 1.4 + 0.02, "torn at step {n}: {} instead of {}", a.distance(b), s.len);
            }
        }
    }

    #[test]
    fn tails_hang_calmly_while_she_moves_along_a_ledge() {
        let (mut r, mut a) = (Rig::new(), crate::anim::Animator::new());
        let mut hands = [vec3(0.2, 1.95, 0.34), vec3(-0.2, 1.95, 0.34)];
        let (mut last, mut top) = (vec![], 0.0f32);
        for n in 0..900 {
            let x = (n as f32 * H * 0.5).sin() * 2.7;
            // One hand after the other takes a new hold.
            if n % 10 == 0 {
                let h = n / 10 % 2;
                hands[h].x = x + if h == 0 { 0.2 } else { -0.2 };
            }
            let i = AnimInput { state: MoveState::LedgeShimmy, t: n as f32 * H, shimmy: 1.0, hands: Some(hands), ..Default::default() };
            let pos = Vec3::X * x;
            a.update(H, pos, Quat::IDENTITY, &i);
            r.step(pos, Quat::IDENTITY, &a.pose, Vec3::ZERO);
            let hair: Vec<_> = r.strands().filter(|s| s.nodes.len() > 5 && s.limit < 0.45).flat_map(|s| s.nodes.iter().map(|n| n.pos - pos)).collect();
            if n > 60 {
                top = hair.iter().zip(&last).map(|(a, b): (&Vec3, &Vec3)| a.distance(*b)).fold(top, f32::max)
            }
            last = hair;
        }
        assert!(top < 0.25, "a joint jumps by {top} m in one step");
    }

    #[test]
    fn teleport_and_reset_have_no_whiplash() {
        let mut r = Rig::new();
        for _ in 0..60 {
            r.step(Vec3::ZERO, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        for k in 0..2 {
            let to = Vec3::splat(100.0 * (k + 1) as f32);
            if k == 1 {
                r.springs.reset();
            }
            for _ in 0..10 {
                r.step(to, Quat::from_rotation_y(2.0), &Pose::default(), Vec3::ZERO);
                assert!(r.stretch() < 0.02, "whiplash of {}", r.stretch());
            }
        }
    }

    #[test]
    fn the_wet_ponytail_catches_less_wind() {
        let drift = |wet| {
            let mut r = Rig::new();
            let mut offsets = vec![];
            for n in 0..180 {
                r.s.pose(Vec3::ZERO, Quat::IDENTITY, &Pose::default());
                r.springs.step(H, &mut r.s, (Vec3::ZERO, Quat::IDENTITY), Vec3::X * 3.0, [wet; 4]);
                if n < 60 { continue }
                for strand in r.strands().filter(|s| s.nodes.len() > 5) {
                    let last = strand.nodes.last().unwrap();
                    let rest = r.s.rest(last.joint) + last.dir * last.len;
                    offsets.push((last.pos.x - rest.x).abs());
                }
            }
            offsets.iter().sum::<f32>() / offsets.len() as f32
        };
        let (dry, wet) = (drift(0.0), drift(1.0));
        assert!(dry > 0.01 && wet < dry * 0.7, "dry {dry} m, wet {wet} m");
    }

    #[test]
    fn water_weighs_the_ponytail_down() {
        let mut r = Rig::new();
        let mut pos = Vec3::ZERO;
        let hair: Vec<_> = (0..r.springs.sheets.len()).filter(|&k| r.springs.sheets[k].is_bundle() && r.springs.sheets[k].hair).collect();
        assert_eq!(hair.len(), 1);
        // Mean place of the ends relative to her, as they sway, and how wide the lowest joint draws the locks around it.
        let mut hang = |speed: f32, wind: Vec3, wet: f32| {
            let mut ends = Vec3::ZERO;
            for n in 0..480 {
                pos.z += speed * H;
                r.s.pose(pos, Quat::IDENTITY, &Pose::default());
                r.springs.step(H, &mut r.s, (pos, Quat::IDENTITY), wind, [wet; 4]);
                assert!(r.depth() < 0.01, "{} m into her body", r.depth());
                if n >= 180 {
                    ends += r.springs.sheets[hair[0]].strands.iter().map(|s| s.nodes.last().unwrap().pos - pos).sum::<Vec3>() / 900.0;
                }
            }
            let n = r.springs.sheets[hair[0]].strands[0].nodes.last().unwrap();
            (ends, r.s.palette()[n.joint].transform_vector3(n.dir.any_orthonormal_vector()).length())
        };
        let still = [0.0, 1.0, 0.0].map(|wet| hang(0.0, Vec3::ZERO, wet));
        assert!((0.015..0.05).contains(&(still[0].0.y - still[1].0.y)), "{still:?}");
        assert!((still[0].1 - 1.0).abs() < 1e-3 && (0.5..0.8).contains(&still[1].1), "{still:?}");
        assert!((still[2].0 - still[0].0).length() < 0.005 && (still[2].1 - 1.0).abs() < 1e-3, "not the same once it is dry: {still:?}");
        let breeze = [0.0, 1.0].map(|wet| hang(0.0, vec3(1.2, 0.0, 0.4), wet).0);
        assert!((0.04..0.10).contains(&(breeze[0].y - breeze[1].y)), "in a breeze: {breeze:?}");
        let run = [0.0, 1.0].map(|wet| hang(6.0, vec3(1.2, 0.0, 0.4), wet).0);
        assert!(run[1].z > run[0].z + 0.04 && run[1].y < run[0].y - 0.05, "on a run: {run:?}");
    }

    #[test]
    fn wet_hair_leaves_the_coat_alone() {
        let hems = |wet: f32| {
            let mut r = Rig::wearing(crate::character::Clothes::from_key("winter").unwrap());
            for n in 0..120 {
                let pos = Vec3::Z * 6.0 * (n as f32 * H);
                r.s.pose(pos, Quat::IDENTITY, &Pose::default());
                r.springs.step(H, &mut r.s, (pos, Quat::IDENTITY), Vec3::ZERO, [wet; 4]);
            }
            let cloth: Vec<_> = r.springs.sheets.iter().filter(|s| !s.hair).flat_map(|s| &s.strands).flat_map(|s| &s.nodes).map(|n| n.pos).collect();
            assert!(cloth.len() > 10);
            cloth
        };
        assert_eq!(hems(0.0), hems(1.0));
    }

    /// How far `name` swings, in degrees: most of it in the wind, the peak of a landing, and what is left after 0.4 and 1 s.
    fn swing(name: &str, clothes: crate::character::Clothes, soft: bool) -> [f32; 4] {
        let model = crate::character::dressed(clothes).unwrap();
        let joint = model.joint(name).unwrap();
        let parent = model.joints[joint].parent.unwrap();
        let angle = |r: &Rig| r.s.rot(joint).angle_between(r.s.rot(parent)).to_degrees();
        let mut r = Rig::wearing(clothes);
        r.springs.soft = soft;
        let (mut pos, mut out) = (vec3(0.0, 9.0, 0.0), [0.0f32; 4]);
        for _ in 0..120 {
            r.step(pos, Quat::IDENTITY, &Pose::default(), vec3(4.0, 0.0, 3.0));
            out[0] = out[0].max(angle(&r));
        }
        for _ in 0..30 {
            pos.y -= 6.0 * H;
            r.step(pos, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
        }
        for n in 0..75 {
            r.step(pos, Quat::IDENTITY, &Pose::default(), Vec3::ZERO);
            let slot = match n { 0..24 => 1, 24..60 => 2, _ => 3 };
            out[slot] = out[slot].max(angle(&r));
        }
        out
    }

    #[test]
    fn soft_parts_answer_jolts_but_not_the_wind() {
        use crate::character::{Clothes, Outfit};
        for outfit in Outfit::ALL {
            let clothes = Clothes { outfit, ..Clothes::MODEL };
            for name in ["leftBust", "rightBust", "leftGlute", "rightGlute"] {
                let [wind, peak, after, rest] = swing(name, clothes, true);
                assert!(wind < 0.3, "{outfit:?}: {name} moves {wind} degrees in the wind");
                assert!((2.5..9.0).contains(&peak), "{outfit:?}: {name} swings {peak} degrees on landing");
                assert!(after < 0.5 * peak && rest < 0.4, "{outfit:?}: {name} still at {after}, then {rest} degrees");
                assert_eq!(swing(name, clothes, false), [0.0; 4], "{outfit:?}: {name} moves although it is turned off");
            }
        }
        let peak = |outfit| swing("leftBust", Clothes { outfit, ..Clothes::MODEL }, true)[1];
        assert!(peak(Outfit::Dive) < 0.75 * peak(Outfit::Expedition), "neoprene holds her more firmly");
    }

    #[test]
    fn a_lounger_does_not_push_them_out_of_shape() {
        // On her back, with the glutes on the seat.
        let lie = |seat: Option<Couch>| {
            let mut r = Rig::new();
            r.springs.seat = seat;
            let back = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            let pos = vec3(0.0, 0.445 + 0.115, 0.3) - back * vec3(0.0, 0.983, 0.007);
            for _ in 0..60 {
                r.step(pos, back, &Pose::default(), Vec3::ZERO);
            }
            r.strands().filter(|s| s.soft).map(|s| r.s.rot(s.nodes[0].joint).angle_between(r.s.rot(s.anchor)).to_degrees()).collect::<Vec<_>>()
        };
        let bent = lie(Some(Couch { at: Vec3::ZERO, rot: Quat::IDENTITY, bed: false }));
        assert_eq!(bent, lie(None));
        assert!(bent.len() == 4 && bent.iter().all(|a| *a < 4.0), "they settle by {bent:?} degrees");
    }

    #[test]
    fn other_clothes_hold_her_differently_without_new_springs() {
        use crate::character::{Clothes, Outfit, dressed};
        let mut r = Rig::wearing(Clothes { outfit: Outfit::Expedition, ..Clothes::MODEL });
        r.springs.dress(&dressed(Clothes { outfit: Outfit::Dive, ..Clothes::MODEL }).unwrap());
        let other = Rig::wearing(Clothes { outfit: Outfit::Dive, ..Clothes::MODEL });
        let soft = |r: &Rig| r.strands().filter(|s| s.soft).map(|s| (s.limit, s.carry, s.stiffness)).collect::<Vec<_>>();
        assert_eq!(soft(&r), soft(&other));
        assert_eq!(soft(&r).len(), 4);
    }

    #[test]
    fn nothing_hangs_through_the_floor() {
        let mut r = Rig::new();
        let mut lowest = f32::MAX;
        // Crouches, stands up and drops again.
        for n in 0..400u32 {
            let down = 0.5 - 0.5 * (n as f32 * H * 4.0).cos();
            let pose = Pose { hips: Vec3::NEG_Y * 0.55 * down, ..Default::default() };
            r.step(Vec3::Y * 2.0, Quat::IDENTITY, &pose, vec3(1.0, 0.0, 0.0));
            lowest = r.ends().iter().fold(lowest, |low, p| low.min(p.y - 2.0));
        }
        assert!(lowest > -0.005, "{lowest} below the floor");
    }

    #[test]
    fn cloth_lifts_the_hair_on_it() {
        // A sheet in the plane z = 0 that faces +Z, and a lock hanging in front of it.
        let sheet = (0..25).map(|k| (vec3((k % 5) as f32 * 0.1 - 0.2, (k / 5) as f32 * -0.1 + 0.2, 0.0), Vec3::Z)).collect();
        let o = Obstacles { capsules: vec![], cloth: vec![sheet], floor: -9.0, wall: None, seat: None };
        let n = Node { joint: 0, dir: Vec3::NEG_Y, len: 0.1, sag: Vec3::ZERO, pos: Vec3::ZERO, prev: Vec3::ZERO, was: Vec3::NEG_Y, keep: vec![], cover: vec![(0, 0.05)] };
        let settle = |z: f32| {
            let base = vec3(0.02, 0.05, z);
            let mut to = Vec3::NEG_Y * n.len;
            for _ in 0..40 {
                to = o.push_out(base, to, Vec3::NEG_Y, Quat::IDENTITY, &n, None);
            }
            (base + to).z
        };
        assert!(settle(0.03) > 0.045, "still at {}", settle(0.03));
        assert!(settle(-0.01) > 0.0, "still under the cloth: {}", settle(-0.01));
        assert_eq!(settle(-0.12), -0.12, "hair that went round the edge is pulled back through the cloth");
        assert_eq!(settle(0.08), 0.08, "clear hair is moved");
    }
}
