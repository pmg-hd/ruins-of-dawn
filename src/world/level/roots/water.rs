//! The water quarter: the lower town stands in its lake. Over boats, roofs and the arches of the aqueduct she gets onto the walls of a canal
//! that is full to the brim, lets it run out, dives through the drowned bakery and comes up in the yard of the mill. The great wheel there
//! is jammed. Once it turns it lifts the water, and her, up to the aqueduct, and on top of that she wades back to the forum.
use super::*;
use crate::world::{
    SpawnKind, UseKind,
    level::{heights, shapes::Frame3, wares::Ware},
    marks::{How, Mark},
};
use kit::*;
use std::f32::consts::{FRAC_PI_2, PI};

mod aqueduct;
mod bakery;
mod head;
mod life;
mod market;
mod mill;
mod town;
mod wheel;

pub(super) const SUN: Vec3 = vec3(80., 0.5, 6.);
const LAKE: f32 = land::LAKE;
/// Floor of the quays, the yard and everything else that is dry.
const QUAY: f32 = 5.5;

// Deeds that only this quarter knows.
const WEST_WEDGE: Flag = LockLath0;
const EAST_WEDGE: Flag = LockLath1;
const YARD_WON: Flag = LockLath2;
/// Handles of the three troughs. They are only set once everything is done.
const HANDLES: [Flag; 3] = [LockLath3, LockLath4, LockLath5];

/// Everything that is modelled around the origin and posed every frame.
#[derive(Default)]
pub(super) struct Works {
    town: town::Works,
    bakery: bakery::Works,
    wheel: wheel::Works,
    head: head::Works,
    aqueduct: aqueduct::Works,
    life: life::Works,
    falls: Falls,
}

#[derive(Default, Clone, Debug)]
pub(super) struct Water {
    /// 0..1: how far the canal has run out.
    drain: f32,
    /// 0..1: how full the race of the wheel is.
    race: f32,
    /// 0..1: speed of the wheel, and how far it has turned.
    spin: f32,
    turn: f32,
    /// How far each wedge has dropped.
    loose: [f32; 2],
    /// Heading of each trough in quarter turns from the right one: where it was turned to, and as it stands right now.
    aims: [i32; 3],
    arms: [f32; 3],
    /// Seconds for which the water has run all the way.
    steady: f32,
    /// 0..1: how far the water has come down the aqueduct.
    flood: f32,
    /// What she has been shown already.
    seen: [bool; 3],
}

const fn fill(pts: &'static [Vec3], half: f32, bank: f32) -> Cut {
    Cut { pts, half, bank }
}
impl Part for Water {
    type Works = Works;
    const GROUND: Quarter = Quarter {
        pads: &[
            // Bridgehead and market quay.
            plot(59.6, -21.5, 2.2, 8.2, 0., QUAY, 2.2, Earth),
            plot(53.6, -3.4, 3.2, 7.9, 0., QUAY, 1., Floor),
            // Yard of the mill and the quay under its wheel, as far as the cliff.
            plot(83., -34.5, 9.6, 8.4, 0., QUAY, 2., Floor),
            plot(107., -18., 11.4, 25.6, 0., QUAY, 2., Grass),
            // The bakery and its canal go deeper than the bed of the lake.
            plot(79.5, 0.4, 9.5, 12.6, 0., -5.5, 4., Floor),
            plot(85.8, -18., 2.6, 6.6, 0., -3., 1.5, Floor),
            // The foot of the tower, and the basin below the end of the aqueduct.
            plot(99.5, 15., 5.5, 5., 0., -2., 1.5, Floor),
            plot(37.7, 17., 7.6, 4.8, 0., 12., 5., Floor),
        ],
        roads: &[],
        cuts: &[
            fill(&[vec3(64., 9., -96.), vec3(60., 4.5, -70.), vec3(68., 0.6, -44.), vec3(67.6, 0.2, -20.)], 2.6, 7.),
            fill(&[vec3(72., 0.5, -14.), vec3(82., -1.2, 4.), vec3(84., -1., 24.)], 13., 12.),
            fill(&[vec3(65., -0.6, -8.), vec3(65., -1.2, 12.), vec3(67., -1., 30.)], 5.5, 4.5),
        ],
        holes: &[
            // Shaft up from the bakery, the race, the basin.
            Shape2::Box(vec2(84.7, -27.95), vec2(3.1, 2.45), 0.),
            Shape2::Box(vec2(104., -17.5), vec2(1.2, 25.5), 0.),
            Shape2::Box(vec2(37.7, 17.), vec2(6.2, 3.4), 0.),
        ],
        mouths: &[],
        clear: &[Shape2::Box(vec2(78., 4.), vec2(24., 26.), 0.), Shape2::Box(vec2(98., -18.), vec2(28., 30.), 0.), Shape2::Box(vec2(66., 17.), vec2(40., 4.), 0.)],
    };
    const KEYS: &'static [Flag] = &[CanalPaddle, FlourGate, Mill, WheelPath, HANDLES[0], HANDLES[1], HANDLES[2]];

    fn build(b: &mut Builder) -> Works {
        b.area = Area::Highlands;
        b.level.rules.joins.push((vec![WEST_WEDGE, EAST_WEDGE], Mill));
        let works = Works {
            town: town::build(b),
            bakery: bakery::build(b),
            wheel: wheel::build(b),
            head: head::build(b),
            aqueduct: aqueduct::build(b),
            life: life::build(b),
            falls: Falls::build(b),
        };
        mill::build(b);
        market::build(b);
        lake(b);
        works
    }
    fn reset(&mut self, f: &Keys) {
        let done = |k: Flag| if f.contains(&k) { 1. } else { 0. };
        (self.drain, self.race, self.spin, self.flood) = (done(CanalPaddle), done(FlourGate), done(Mill), done(WheelPath));
        self.loose = [WEST_WEDGE, EAST_WEDGE].map(done);
        self.aims = if f.contains(&WheelPath) { [0; 3] } else { head::START };
        self.arms = self.aims.map(|k| k as f32);
        self.seen = [CanalPaddle, FlourGate, Mill].map(|k| f.contains(&k));
    }
    fn ready(&self, key: Flag, _at: Vec3, f: &Keys) -> bool {
        !HANDLES.contains(&key) || f.contains(&Mill) && !f.contains(&WheelPath) && self.still()
    }
    fn operate(&mut self, a: &mut Act) -> bool {
        match HANDLES.iter().position(|k| *k == a.key) {
            // Each winch takes the next trough along.
            Some(k) => {
                for aim in &mut self.aims[k..(k + 2).min(3)] {
                    *aim = (*aim + 1) % 4;
                }
                a.ev.push(Event::Sfx(Sfx::Lever, a.at));
                a.ev.push(Event::Sfx(Sfx::BlockPush, a.at + Y * 2.));
                a.ev.push(Event::Rumble(0.16, 0.24));
                false
            }
            None => a.done(),
        }
    }
    fn tick(&mut self, now: &mut Now) {
        let dt = now.dt;
        let mut run = |x: &mut f32, on: bool, seconds: f32| if on { *x = (*x + dt / seconds).min(1.) };
        run(&mut self.drain, now.flags.contains(&CanalPaddle), 6.5);
        for (loose, key) in self.loose.iter_mut().zip([WEST_WEDGE, EAST_WEDGE]) {
            run(loose, now.flags.contains(&key), 1.3);
        }
        run(&mut self.race, now.flags.contains(&FlourGate), 7.);
        run(&mut self.spin, now.flags.contains(&Mill), 5.);
        run(&mut self.flood, now.flags.contains(&WheelPath), 9.);
        self.turn = (self.turn + self.spin * self.spin * wheel::SPEED * dt).rem_euclid(TAU);
        for (arm, goal) in self.arms.iter_mut().zip(self.aims) {
            *arm = head::approach(*arm, goal as f32, dt * 0.9);
        }
        self.steady = if head::solved(self) { self.steady + dt } else { 0. };
        if self.steady > 1.1 && now.flags.insert(WheelPath) {
            now.flags.extend(HANDLES);
            now.look.show(vec3(97.5, 31.2, 21.8), vec3(70., 27., 15.), 6.);
            now.ev.push(Event::Sfx(Sfx::DoorOpen, vec3(83., 29., 17.)));
            now.ev.push(Event::Rumble(0.5, 0.5));
        }
        for (k, flag) in [CanalPaddle, FlourGate, Mill].into_iter().enumerate() {
            if now.flags.contains(&flag) && !std::mem::replace(&mut self.seen[k], true) {
                self.show(k, now);
            }
        }
    }
    fn pose(&self, w: &Works, time: f32, f: &Keys, put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        w.town.pose(time, put);
        w.bakery.pose(self.drain, put);
        w.wheel.pose(self, time, put);
        w.head.pose(self, f, put);
        w.aqueduct.pose(self.flood, put);
        w.life.pose(time, put);
        w.falls.pose(&self.streams(f), put);
    }
    fn swell(&self, w: &Works, pool: usize) -> f32 {
        if pool == w.bakery.canal { bakery::level(self.drain) - bakery::HIGH } else if w.wheel.pools.contains(&pool) { wheel::level(self.race) - wheel::RACE } else { 0. }
    }
    fn objective(f: &Keys) -> Option<&'static str> {
        [(CanalPaddle, "objective.roots_float"),
            (FlourGate, "objective.roots_flour"),
            (Mill, "objective.roots_wheel"),
            (WheelPath, "objective.roots_channel")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
    fn lights(&self, all: &mut Vec<PointLight>, f: &Keys) {
        life::lights(self, all, f);
    }
    fn air(&self, frame: &mut Frame, f: &Keys) {
        life::air(self, frame, f);
    }
    fn falls(&self, w: &Works, time: f32, f: &Keys, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
        self.streams(f).iter().flatten().for_each(|s| strands(w.falls.strand, s, time, emit));
    }
}

impl Water {
    fn still(&self) -> bool {
        self.arms.iter().all(|a| (a - a.round()).abs() < 1e-3)
    }
    /// What has just been set going, seen from where it is best seen.
    fn show(&mut self, k: usize, now: &mut Now) {
        let (eye, target, seconds, sound) = [
            (vec3(71.2, 9.6, -3.5), vec3(75., 1.6, 10.), 5.4, Sfx::DoorOpen),
            (vec3(97.6, 8.6, -37.5), vec3(104., 7., -28.), 4., Sfx::DoorOpen),
            (vec3(84.5, 14., -27.), vec3(104., 17.5, -8.), 5., Sfx::BossSlam),
        ][k];
        now.look.show(eye, target, seconds);
        now.ev.push(Event::Sfx(sound, target));
        now.ev.push(Event::Rumble(0.5, 0.4));
    }
    /// All water that falls right now because of what she has done.
    fn streams(&self, f: &Keys) -> [Option<Stream>; STREAMS] {
        let mut out = [None; STREAMS];
        bakery::gush(self.drain, &mut out[0]);
        wheel::spouts(self.race, &mut out[1..5]);
        head::pour(self, f, &mut out[5..8]);
        aqueduct::spill(self.flood, &mut out[8..11]);
        wheel::dump(self, &mut out[11..13]);
        out
    }
}

// ---------- Small carpentry ----------
/// Straight piece of timber or stone between two points, solid if wanted.
fn bar(b: &mut Builder, mat: Mat, a: Vec3, c: Vec3, wide: f32, high: f32, tint: Vec3, solid: bool) {
    let dir = (c - a).normalize_or(Z);
    let side = Y.cross(dir).normalize_or(X);
    let f = Frame3 { at: (a + c) * 0.5, rot: Quat::from_mat3(&glam::Mat3::from_cols(side, dir.cross(side), dir)) };
    let half = vec3(wide * 0.5, high * 0.5, a.distance(c) * 0.5);
    if mat == Mat::Wood {
        timber(b.buf(Mat::Ware, f.at), f, half, tint);
    } else {
        b.show_at(mat, f, half, tint);
    }
    if solid {
        b.hull_at(f, half, if mat == Mat::Wood { Surface::Wood } else { Surface::Stone });
    }
}
/// Solid block between two corners with a shade of its own.
fn block(b: &mut Builder, mat: Mat, lo: Vec3, hi: Vec3, tint: Vec3) {
    if mat == Mat::Wood {
        plank(b, lo, hi, tint);
        b.hull(lo, hi, Surface::Wood);
        return;
    }
    b.show_tinted(mat, lo, hi, tint);
    b.hull(lo, hi, Surface::Stone);
}
/// Ring of narrow wedge stones over a round opening. `f` is at the middle of its span, at the height where it springs.
fn ring(b: &mut Builder, mat: Mat, f: Frame3, wide: f32, thick: f32, deep: f32, tint: Vec3) {
    let g = b.buf(mat, f.at);
    g.tint = tint;
    let parts = ((wide / 1.5).ceil() as usize).clamp(2, 4);
    for k in 0..parts {
        g.arch(f, wide, thick, deep, PI * k as f32 / parts as f32, PI * (k + 1) as f32 / parts as f32);
    }
    g.tint = Vec3::ONE;
}
/// A slab with rectangular openings in it, cut up into as few blocks as its lines allow.
fn slab(b: &mut Builder, mat: Mat, lo: Vec3, hi: Vec3, holes: &[[f32; 4]], tint: Vec3) {
    let mut xs = vec![lo.x, hi.x];
    xs.extend(holes.iter().flat_map(|h| [h[0], h[1]]).filter(|x| *x > lo.x && *x < hi.x));
    xs.sort_by(f32::total_cmp);
    xs.dedup();
    for x in xs.windows(2) {
        let mid = (x[0] + x[1]) * 0.5;
        let mut z = lo.z;
        let mut cuts: Vec<_> = holes.iter().filter(|h| h[0] < mid && h[1] > mid).map(|h| (h[2], h[3])).collect();
        cuts.sort_by(|a, c| a.0.total_cmp(&c.0));
        cuts.push((hi.z, hi.z));
        for (from, to) in cuts {
            if from > z + 0.01 {
                block(b, mat, vec3(x[0], lo.y, z), vec3(x[1], hi.y, from), tint);
            }
            z = z.max(to);
        }
    }
}
/// Long wall of the quarter: dressed stone with piers, a plinth, a glazed band and a heavy cornice. `a` to `c` is its middle.
fn rampart(b: &mut Builder, a: Vec2, c: Vec2, y0: f32, y1: f32, foot: f32, seed: i32) {
    let along = (c - a).normalize_or(Vec2::X);
    let (len, yaw) = (a.distance(c), (-along.y).atan2(along.x));
    let mid = (a + c) * 0.5;
    let at = |u: f32, y: f32, out: f32| {
        let p = mid + along * u + vec2(-along.y, along.x) * out;
        vec3(p.x, y, p.y)
    };
    let f = |u: f32, y: f32, out: f32| Frame3::yaw(at(u, y, out), yaw);
    b.solid_at(Mat::Stone, f(0., (y0 + y1) * 0.5, 0.), vec3(len * 0.5, (y1 - y0) * 0.5, 0.55));
    b.solid_at(Mat::Plaster, f(0., y1 + 0.16, 0.), vec3(len * 0.5 + 0.06, 0.18, 0.72));
    b.show_at(Mat::Tiles, f(0., y1 - 0.42, 0.), vec3(len * 0.5, 0.17, 0.585), vec3(0.8, 0.95, 0.95));
    b.show_at(Mat::Plaster, f(0., foot + 0.3, 0.), vec3(len * 0.5, 0.42, 0.62), vec3(0.86, 0.84, 0.76));
    let n = (len / 6.5).round().max(1.) as i32;
    for k in 0..=n {
        let u = (k as f32 / n as f32 - 0.5) * (len - 1.3);
        let top = y1 - 0.75 - 0.35 * terrain::hash(k, seed, 5);
        b.solid_at(Mat::Stone, f(u, (y0 + top) * 0.5, 0.), vec3(0.62, (top - y0) * 0.5, 0.84));
        b.show_at(Mat::Plaster, f(u, top + 0.09, 0.), vec3(0.68, 0.11, 0.9), vec3(0.95, 0.92, 0.84));
    }
}
/// Another one of the same kind: it shares the model and has a body of its own.
fn twin(b: &mut Builder, p: Piece) -> Piece {
    let col = p.col.map(|c| {
        let same = b.level.colliders[c].clone();
        b.level.colliders.push(same);
        b.level.colliders.len() - 1
    });
    Piece { model: p.model, col }
}
/// Piece of a model for something that is posed: a box with a bevel.
fn part(m: &mut Model, mat: Mat, at: Vec3, half: Vec3, tint: Vec3) {
    if mat == Mat::Wood {
        return timber(buf(m, Mat::Ware), Frame3::at(at), half, tint);
    }
    let g = buf(m, mat);
    g.tint = tint;
    g.bevel_box(Frame3::at(at), half, (half.min_element() * 0.22).min(0.07));
    g.tint = Vec3::ONE;
}
fn mark(b: &mut Builder, pos: Vec3, radius: f32, how: How, needs: Option<Flag>, sets: Flag, facing: Vec3) {
    b.level.marks.push(Mark { pos, radius, how, needs, sets, facing, hint: None });
}
const OAK: Vec3 = vec3(1., 0.97, 0.9);
/// Weathered oak of all beams and machines, before `OAK` shades it.
const BEAM: Vec3 = vec3(0.76, 0.54, 0.35);
/// A beam or plank with the fibres along its longest side.
fn timber(g: &mut Buf, f: Frame3, half: Vec3, tint: Vec3) {
    let first = g.verts.len();
    g.tint = tint * BEAM;
    g.bevel_box(f, half, (half.min_element() * 0.22).min(0.06));
    g.tint = Vec3::ONE;
    let along = (0..3).max_by(|a, c| half[*a].total_cmp(&half[*c])).unwrap_or(0);
    let own = 12. + 7. * terrain::hash((f.at.x * 9.) as i32, (f.at.y * 9.) as i32, (f.at.z * 9.) as i32);
    for v in &mut g.verts[first..] {
        let p = f.rot.inverse() * (Vec3::from(v.pos) - f.at);
        v.uv = [own + p[(along + 1) % 3] + p[(along + 2) % 3], own + p[along]];
    }
}
/// A plank that is only seen.
fn plank(b: &mut Builder, lo: Vec3, hi: Vec3, tint: Vec3) {
    timber(b.buf(Mat::Ware, lo), Frame3::at((lo + hi) * 0.5), (hi - lo) * 0.5, tint);
}
/// Old bronze on timber and machines.
const BRONZE: Vec3 = vec3(0.72, 0.52, 0.3);
const WET: Vec3 = vec3(0.62, 0.66, 0.6);

// ---------- Water ----------
/// The lake in tiles around everything that has a level of its own. What lies under a roof has no sheet of its own.
fn lake(b: &mut Builder) {
    let open = [[50., 69.2, -66., 42.], [69.2, 94., -25.3, -12.], [69.2, 76., -12., -8.8], [69.2, 94., 12.8, 42.], [90., 94., -12., 12.8], [94., 112., 9., 42.], [69.2, 73.4, -66., -25.3]];
    for [x0, x1, z0, z1] in open {
        sheet(b, vec2(x0, z0), vec2(x1, z1), LAKE);
        b.level.pools.push(Aabb::new(vec3(x0, -9., z0), vec3(x1, LAKE, z1)));
    }
    // Inside of the bakery the same water stands to the ceiling, but not where air is caught.
    for [x0, x1, z0, z1] in bakery::WET_ROOMS {
        b.level.pools.push(Aabb::new(vec3(x0, -9., z0), vec3(x1, LAKE, z1)));
    }
    for (c, r, y) in bakery::AIR {
        b.level.pools.push(Aabb::new(vec3(c.x - r, -9., c.y - r), vec3(c.x + r, y, c.y + r)));
    }
}
/// Water over whatever ground lies lower, shallow towards its banks.
fn sheet(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32) {
    const S: f32 = 3.;
    let (nx, nz) = (((hi.x - lo.x) / S).ceil() as i32, ((hi.y - lo.y) / S).ceil() as i32);
    for j in 0..nz {
        for i in 0..nx {
            let c = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)].map(|(i, j)| (lo + vec2(i as f32, j as f32) * S).min(hi));
            let depth = c.map(|p| y - land::ground(p.x, p.y));
            if depth.iter().all(|d| *d < -0.5) {
                continue;
            }
            let p = c.map(|p| vec3(p.x, y, p.y));
            b.buf(Mat::Water, (p[0] + p[2]) * 0.5).quad(p, Y, depth.map(|d| [d.max(0.05), 0.]), [1.; 4]);
        }
    }
}
/// Flat water of a moving level, around the origin.
fn surface(m: &mut Model, lo: Vec2, hi: Vec2, depth: f32) {
    const S: f32 = 4.;
    let (nx, nz) = (((hi.x - lo.x) / S).ceil() as i32, ((hi.y - lo.y) / S).ceil() as i32);
    for j in 0..nz {
        for i in 0..nx {
            let p = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)].map(|(i, j)| (lo + vec2(i as f32, j as f32) * S).min(hi)).map(|p| vec3(p.x, 0., p.y));
            buf(m, Mat::Water).quad(p, Y, [[depth, 0.]; 4], [1.; 4]);
        }
    }
}

const STREAMS: usize = 13;
/// Falling water that comes and goes.
#[derive(Clone, Copy, Debug)]
struct Stream {
    top: Vec3,
    out: Vec3,
    width: f32,
    drop: f32,
    reach: f32,
    /// 0..1: how much of it there is.
    flow: f32,
}
impl Stream {
    fn fall(&self) -> terrain::Waterfall {
        terrain::Waterfall { top: self.top, out: self.out, width: self.width * (0.35 + 0.65 * self.flow), drop: self.drop, reach: self.reach }
    }
}
/// The sheets of falling water come in a few sizes. Each is a metre wide and is posed where water falls.
#[derive(Default)]
struct Falls {
    strand: usize,
    sheets: Vec<(f32, f32, f32, usize)>,
}
/// Width, drop and reach of the sheets.
const SHEETS: [(f32, f32, f32); 7] = [(2.9, 25., 2.6), (0.75, 1.2, 0.9), (0.9, 3.4, 1.5), (1.5, 3.4, 1.9), (1.5, 15.5, 2.9), (0.8, 24., 2.6), (1.9, 3.4, 1.7)];
impl Falls {
    fn build(b: &mut Builder) -> Self {
        let strand = b.model(terrain::strand_model());
        let sheets = SHEETS.map(|(width, drop, reach)| {
            let w = terrain::Waterfall { top: Vec3::ZERO, out: Z, width, drop, reach };
            let mut m = Model::new();
            let g = buf(&mut m, Mat::Fall);
            const ROWS: usize = 14;
            const COLS: usize = 6;
            for r in 0..=ROWS {
                let t = r as f32 / ROWS as f32;
                for c in 0..=COLS {
                    let u = c as f32 / COLS as f32 - 0.5;
                    let n = (Z + Y * 0.3 + X * u * 0.9).normalize();
                    let alpha = (1. - (u.abs() * 2.).powi(6)) * (1. - t).powf(0.4) * (t * 30. + 0.4).min(1.);
                    g.vert(w.point(u, t), n, [u + 0.5, t * drop * 1.5 / 26.], vec3(0.6, 0.88, 0.98).lerp(Vec3::ONE, (0.25 + t).min(1.)), alpha);
                }
            }
            let stride = COLS as u32 + 1;
            for r in 0..ROWS as u32 {
                for c in 0..COLS as u32 {
                    let i = r * stride + c;
                    g.idx.extend([i, i + stride, i + 1, i + 1, i + stride, i + stride + 1]);
                }
            }
            (width, drop, reach, b.model(m))
        });
        Self { strand, sheets: sheets.to_vec() }
    }
    fn pose(&self, all: &[Option<Stream>], put: &mut dyn FnMut(Piece, Vec3, Quat)) {
        for s in all.iter().flatten().filter(|s| s.flow > 0.25) {
            let off = |k: &&(f32, f32, f32, usize)| (k.1 - s.drop).abs() * 3. + (k.0 - s.width).abs();
            if let Some(k) = self.sheets.iter().min_by(|a, c| off(a).total_cmp(&off(c))) {
                put(Piece { model: Some(k.3), col: None }, s.top, Quat::from_rotation_y(dir_yaw(s.out)));
            }
        }
    }
}
/// White strands that slide down a fall, faster the lower they are.
fn strands(model: usize, s: &Stream, t: f32, emit: &mut dyn FnMut(usize, Mat4, terrain::Waterfall)) {
    let w = s.fall();
    let yaw = Quat::from_rotation_y(dir_yaw(w.out));
    let n = ((w.width * 3.2) as i32).max(3);
    for i in 0..n {
        let h = |k: i32| terrain::hash(i, (s.top.x * 3. + s.top.z) as i32, k);
        let life = (t * (0.34 + 0.12 * h(1)) + h(2)).fract();
        let (u, fall) = ((i as f32 + h(3)) / n as f32 - 0.5, life * life * 0.4 + life * 0.6);
        let long = (0.8 + 3.6 * fall) * (w.drop / 9.).clamp(0.25, 1.6);
        let scale = vec3((0.3 + h(4) * 0.4) * (1. + fall), long, 1.);
        emit(model, Mat4::from_scale_rotation_translation(scale, yaw, w.point(u, 0.06 + fall * 0.8) + w.out * 0.1), w);
    }
}
