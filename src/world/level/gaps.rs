//! Looks for holes in the rooms and for faces that fight for the same pixels: where her feet can go, what the camera sees from there and
//! which of the drawn faces share a plane. Every gate is open and the blocks rest on their plates.
use super::{
    build::{Area, Mat, Model, Move},
    props,
};
use crate::{
    chapter::{Chapter, tested},
    player::{HEIGHT, JUMP_HEIGHT, RADIUS, RUN},
    types::*,
    world::{World, physics::Physics, puzzles},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    f32::consts::PI,
    sync::LazyLock,
};

/// Drawn triangle. `n` points to the side it is drawn on.
struct Tri {
    p: [Vec3; 3],
    n: Vec3,
    mat: Mat,
    /// None for what moves: gates, blocks, plates.
    area: Option<Area>,
    /// Shade and texture coordinates of each corner.
    look: [Vec3; 3],
}
impl Tri {
    fn faces(&self, d: Vec3) -> bool {
        d.dot(self.n) < 0.0 || matches!(self.mat, Mat::Marble | Mat::Kit | Mat::KitDeep)
    }
    fn depth(&self) -> f32 {
        self.n.dot((self.p[0] + self.p[1] + self.p[2]) / 3.0)
    }
    /// Whether both draw the same colour at a point, so that it does not matter which one wins.
    fn same_look(&self, o: &Tri, at: Vec3) -> bool {
        let look = |t: &Tri| {
            let (u, v, w) = (t.p[1] - t.p[0], t.p[2] - t.p[0], at - t.p[0]);
            let n = u.cross(v) / u.cross(v).length_squared();
            let (s, t2) = (w.cross(v).dot(n), u.cross(w).dot(n));
            t.look[0] * (1.0 - s - t2) + t.look[1] * s + t.look[2] * t2
        };
        let d = look(self) - look(o);
        let turn = |v: f32| (v - v.round()).abs();
        self.mat == o.mat && d.x.abs() < 0.015 && turn(d.y) + turn(d.z) < 0.02
    }
}

struct Node {
    lo: Vec3,
    hi: Vec3,
    /// Leaf: first triangle. Branch: second child; the first one is the next node.
    at: u32,
    count: u32,
}
/// Every opaque triangle of the level, in a tree of boxes.
struct Soup {
    tris: Vec<Tri>,
    nodes: Vec<Node>,
}
impl Soup {
    fn new(w: &World) -> Self {
        let l = &w.level;
        let mut tris = vec![];
        let mut transformed = |m: &Model, at: Vec3, rot: Quat, area: Option<Area>| {
            use Mat::*;
            for (mat, g) in m.iter().filter(|(m, _)| !matches!(m, Leaf | Vine | Banner | Grass | Fall | Streak | Shaft | Mist | Water | Sail)) {
                for t in g.idx.chunks_exact(3) {
                    let v = [t[0], t[1], t[2]].map(|i| &g.verts[i as usize]);
                    let p = v.map(|v| rot * Vec3::from(v.pos) + at);
                    let n = (p[1] - p[0]).cross(p[2] - p[0]);
                    if n.length() < 1e-7 {
                        continue;
                    }
                    // The renderer turns every face towards its normals.
                    let side: Vec3 = v.iter().map(|v| rot * Vec3::from(v.normal)).sum();
                    let n = n.normalize() * if n.dot(side) < 0.0 { -1.0 } else { 1.0 };
                    let look = v.map(|v| vec3(v.color[0] as f32 / 255.0, v.uv[0], v.uv[1]));
                    tris.push(Tri { p, n, mat: *mat, area, look });
                }
            }
        };
        // These must use the same poses as World::paint and sync_apparatus.
        // A solved mechanism and the boarding deck can both support a player.
        if let Some(house) = l.house.as_deref() {
            house.pose(&w.home, w.state.time, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        if let Some(instruments) = &l.instruments {
            instruments.pose(&w.state.optics, &w.state.flags, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        if let Some(walls) = &l.wards {
            walls.pose(&w.state.city, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id], p, q, None));
        }
        if let Some(m) = &l.molds {
            m.pose(&w.state.kiln, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id], p, q, None));
        }
        if let Some(d) = &l.drum {
            d.draw(&w.state.castle, w.state.bearing, &w.state.flags, w.state.time, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        if let Some(stock) = &l.stock {
            let rail = &w.state.traffic;
            stock.plant.draw(rail, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id],p,q,None));
            transformed(&l.models[stock.cart], rail.car(&w.state.flags), super::mine::heading(), None);
            for (i,cage) in stock.cages.iter().enumerate(){
                transformed(&l.models[cage.model], rail.platform(cage,i), Quat::IDENTITY, None);
            }
            for p in [rail.tub(), rail.empty(&w.state.flags)] {
                transformed(&l.models[stock.tub], p, Quat::IDENTITY, None);
            }
        }
        if let Some(port) = &l.shoal {
            port.draw(&w.state.tide, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        if let Some(loft) = &l.loft {
            loft.draw(&w.state.choir, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        if let Some(garden) = &l.garden {
            garden.draw(&w.state.rain, w.state.time, &w.state.flags, |id,p,q| transformed(&l.models[id],p,q,None));
        }
        for b in &l.breakables {
            let foot = b.pos - Vec3::Y * b.drop;
            transformed(&l.wares.models[l.wares.makes[&b.ware].model], foot, b.rot, None);
        }
        for rotor in &l.rotors {
            transformed(&l.models[rotor.model], rotor.hub, rotor.rotation(w.state.time, &w.state), None);
        }
        for r in &l.rigging {
            if r.collision().is_some() {
                let (at, rot) = r.pose(&w.state.bells, &w.state.flags, w.state.time);
                transformed(&l.models[r.model], at, rot, None);
            }
        }
        for fig in &l.figures {
            if fig.col.is_some()
                && let Some((at, rot)) = fig.pose(&w.state.scales, &w.state.flags, w.state.time)
            {
                transformed(&l.models[fig.model], at, rot, None);
            }
        }
        let mut add = |m: &Model, at, area| transformed(m, at, Quat::IDENTITY, area);
        l.chunks.iter().for_each(|c| add(&c.model, Vec3::ZERO, Some(c.area)));
        l.gates.iter().for_each(|g| add(&l.models[g.model], puzzles::gate_pos(g, 1.0), None));
        l.movers.iter().for_each(|m| add(&l.models[m.model], w.state.platform(m), None));
        l.conduits.iter().for_each(|c| add(&l.models[c.models[0]], Vec3::ZERO, None));
        w.blocks.iter().for_each(|b| add(&props::block(), b.pos, None));
        l.tiles.iter().for_each(|t| add(&l.models[t.model], t.pos, None));
        l.plates.iter().for_each(|p| add(&props::plate(false), p.pos, None));
        let mut s = Self { tris, nodes: vec![] };
        s.split(0, s.tris.len());
        s
    }
    fn split(&mut self, from: usize, to: usize) {
        let part = &mut self.tris[from..to];
        let all = |f: fn(Vec3, Vec3) -> Vec3, z: Vec3| part.iter().flat_map(|t| t.p).fold(z, f);
        let (lo, hi) = (all(Vec3::min, Vec3::MAX), all(Vec3::max, Vec3::MIN));
        let me = self.nodes.len();
        self.nodes.push(Node { lo: lo - 1e-3, hi: hi + 1e-3, at: from as u32, count: (to - from) as u32 });
        if to - from <= 4 {
            return;
        }
        let axis = (hi - lo).max_position();
        let mid = (to - from) / 2;
        let c = |t: &Tri| t.p.iter().map(|p| p[axis]).sum::<f32>();
        part.select_nth_unstable_by(mid, |a, b| c(a).total_cmp(&c(b)));
        self.split(from, from + mid);
        (self.nodes[me].at, self.nodes[me].count) = (self.nodes.len() as u32, 0);
        self.split(from + mid, to);
    }
    /// Closest triangle along a ray, among those that `pick` takes.
    fn cast(&self, o: Vec3, d: Vec3, max: f32, pick: impl Fn(&Tri) -> bool) -> Option<(f32, &Tri)> {
        self.find(o, d, max, pick, false)
    }
    fn find(&self, o: Vec3, d: Vec3, max: f32, pick: impl Fn(&Tri) -> bool, any: bool) -> Option<(f32, &Tri)> {
        let inv = d.recip();
        let mut best = max;
        let mut hit = None;
        let mut stack = vec![0u32];
        while let Some(i) = stack.pop() {
            let n = &self.nodes[i as usize];
            let (a, b) = ((n.lo - o) * inv, (n.hi - o) * inv);
            let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
            if near > far || far < 0.0 || near > best {
                continue;
            }
            if n.count == 0 {
                stack.extend([n.at, i + 1]);
                continue;
            }
            for t in &self.tris[n.at as usize..(n.at + n.count) as usize] {
                let (e1, e2, s) = (t.p[1] - t.p[0], t.p[2] - t.p[0], o - t.p[0]);
                let h = d.cross(e2);
                let k = 1.0 / e1.dot(h);
                let u = s.dot(h) * k;
                let q = s.cross(e1);
                let (v, at) = (d.dot(q) * k, e2.dot(q) * k);
                if u >= -1e-5 && v >= -1e-5 && u + v <= 1.0 + 1e-5 && at > 1e-4 && at < best && pick(t) {
                    if any {
                        return Some((at, t));
                    }
                    (best, hit) = (at, Some(t));
                }
            }
        }
        hit.map(|t| (best, t))
    }
}

/// Places where something is wrong, by kind.
type Faults = BTreeMap<String, Vec<Vec3>>;

/// One line for each kind and each group of places close to each other.
fn list(faults: &Faults) -> String {
    let mut out = String::new();
    for (what, points) in faults {
        let mut cells: BTreeMap<[i32; 3], (usize, Vec3)> = BTreeMap::new();
        for p in points {
            cells.entry((*p / 2.0).round().as_ivec3().to_array()).or_insert((0, *p)).0 += 1;
        }
        out += &format!("{what}: {} places\n", points.len());
        cells.values().take(40).for_each(|(n, p)| out += &format!("  {p:.2} and {} more\n", n - 1));
    }
    out
}

/// What closes a room, or shows through its doorways.
fn near(a: Area) -> bool {
    !matches!(a, Area::Shell | Area::Vista | Area::Cliffs | Area::Clearing)
}

struct Place {
    w: World,
    ph: Physics,
    soup: Soup,
}
static PLACE: LazyLock<Place> = LazyLock::new(|| {
    let mut ph = Physics::new();
    let mut w = World::from_level(super::build(tested()), &mut ph);
    let last = w.checkpoints.len() as u32 - 1;
    w.restore(last, &mut ph);
    w.open_everything(&mut ph);
    ph.step(1.0 / 60.0);
    let soup = Soup::new(&w);
    Place { w, ph, soup }
});

/// A whole valley takes longer strides than the rooms do.
fn stride() -> f32 {
    if tested() == Chapter::Canopy { 0.7 } else { 0.35 }
}
/// Places outdoors where the walk does not go: before the temple of the prologue.
fn outdoors(p: Vec3) -> bool {
    tested() == Chapter::Prologue && p.z <= 204.0
}

/// Tries every direction from every place she can reach in the temple.
#[derive(Default)]
struct Walk {
    jumps: bool,
    seen: HashSet<[i32; 3]>,
    open: Vec<Vec3>,
    spots: Vec<Vec3>,
    faults: Faults,
}
impl Walk {
    fn all(jumps: bool) -> Self {
        let mut k = Self { jumps, ..Self::default() };
        for l in &PLACE.w.level.route {
            k.stand(l.to);
        }
        // Behind a bookcase that is still shut here.
        if tested() == Chapter::Home {
            k.stand(super::home::vault::QUAY);
        }
        while let Some(p) = k.open.pop() {
            k.explore(p);
        }
        k
    }
    fn fault(&mut self, what: impl Into<String>, at: Vec3) {
        self.faults.entry(what.into()).or_default().push(at);
    }
    /// Notes a place to go on from. False where her feet only hang on to an edge, with nothing under the middle of her.
    fn stand(&mut self, p: Vec3) -> bool {
        let Some(h) = PLACE.ph.ray(p + Vec3::Y * 0.4, Vec3::NEG_Y, 0.9) else { return false };
        let y = if (h.point.y - p.y).abs() < 0.36 { h.point.y } else { p.y };
        if !outdoors(p) && self.seen.insert((vec3(p.x, y, p.z) / vec3(stride(), 0.4, stride())).round().as_ivec3().to_array()) {
            self.open.push(p.with_y(y));
        }
        true
    }
    fn explore(&mut self, p: Vec3) {
        self.spots.push(p);
        // Between two loose tiles there is a gap as wide as a foot.
        let on_tiles = PLACE.w.level.tiles.iter().any(|t| (t.pos - p).abs().max_element() < t.half + 0.2);
        // The edges of slabs are bevelled: a finger beside her counts as well.
        let bare = || [Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].iter().all(|d| PLACE.soup.cast(p + *d * 0.03 + Vec3::Y * 0.6, Vec3::NEG_Y, 3.0, |t| t.n.y > 0.0).is_none());
        if !on_tiles && bare() {
            self.fault("stands on nothing", p);
        }
        let mut edge = false;
        for k in 0..8 {
            let d = yaw_dir(k as f32 * PI / 4.0);
            let long = if k % 2 == 1 { stride() * 1.414 } else { stride() };
            let m = PLACE.ph.move_capsule(p, RADIUS, HEIGHT, d * long, true);
            let went = m.pos - p;
            edge |= !m.grounded || went.dot(d) < long * 0.6;
            for h in [0.9, 1.5] {
                let wall =
                    PLACE.soup.cast(p + Vec3::Y * h, went.normalize_or(d), went.length(), |t| t.area.is_some_and(near) && t.faces(went));
                if let Some((_, t)) = wall {
                    self.fault(format!("walks through {:?} of {:?}", t.mat, t.area), p);
                }
            }
            if !(m.grounded && self.stand(m.pos)) {
                self.fly(p, m.pos, d * 2.0);
            }
        }
        if self.jumps && edge {
            for k in 0..8 {
                self.fly(p, p, yaw_dir(k as f32 * PI / 4.0) * RUN + Vec3::Y * (2.0 * 15.0 * JUMP_HEIGHT).sqrt());
            }
        }
    }
    fn fly(&mut self, from: Vec3, mut p: Vec3, mut vel: Vec3) {
        const DT: f32 = 1.0 / 30.0;
        // The abyss is there to be crossed. At both ends of it nobody walks off the sides, but whoever wants to jumps over the parapets.
        let (a, b) = if self.jumps { (303.0, 355.0) } else { (308.6, 349.4) };
        let pit = match tested() {
            // The open ridge paths have unguarded drops beyond the walkable floor.
            Chapter::Canopy | Chapter::Pass => true,
            Chapter::Roots => true,
            Chapter::Mine => true,
            Chapter::Keep => true,
            Chapter::Lagoon => true,
            Chapter::Orrery => true,
            Chapter::Basalt => true,
            Chapter::Prologue => (a..b).contains(&from.z),
            Chapter::Court if self.jumps => (-47.0..-22.0).contains(&from.x) || (39.5..51.0).contains(&from.x),
            // Water everywhere, and its bed below.
            Chapter::Home | Chapter::Harbour | Chapter::Necropolis => false,
            Chapter::Court => (-43.4..-26.2).contains(&from.x) || (43.2..47.6).contains(&from.x),
        };
        for _ in 0..300 {
            vel.y = (vel.y - 15.0 * DT).max(-22.0);
            let m = PLACE.ph.move_capsule(p, RADIUS, HEIGHT, vel * DT, false);
            if let Some(n) = m.wall {
                vel -= n * vel.dot(n).min(0.0);
            }
            if m.ceiling {
                vel.y = vel.y.min(0.0);
            }
            p = m.pos;
            if m.grounded {
                if self.stand(p) {
                    return;
                }
                vel.y = 0.0;
            }
            if p.y < PLACE.w.kill_y(p) {
                if !pit {
                    self.fault("falls into the void", from);
                }
                return;
            }
        }
    }
}
static WALK: LazyLock<Walk> = LazyLock::new(|| Walk::all(false));

#[test]
fn nobody_walks_out_of_a_room() {
    assert!(WALK.spots.len() > 8_000, "{}", WALK.spots.len());
    assert!(WALK.faults.is_empty(), "\n{}", list(&WALK.faults));
}

/// On foot, from the map table through every door and up the stair.
#[test]
fn she_reaches_every_room_of_her_house() {
    use super::home::*;
    if tested() != Chapter::Home {
        return;
    }
    let (bed, yaw) = BED;
    let side = yaw_dir(yaw).cross(Vec3::Y) * 1.3;
    for at in [WARDROBE, LAMP, BED_LAMP, HEARTH, RECORDS, SINK_SIDE, TUB_SIDE, BASIN_SIDE, bed + side, bed - side] {
        assert!(WALK.spots.iter().any(|p| p.distance(at) < 0.5), "nobody gets to {at}");
    }
}

/// Minutes: she also jumps from every edge and against every wall.
#[test]
#[ignore]
fn nobody_jumps_out_of_a_room() {
    let k = Walk::all(true);
    println!("{} places", k.spots.len());
    assert!(k.faults.is_empty(), "\n{}", list(&k.faults));
}

/// What stops her can be seen: wherever there is something solid, something is drawn there at some height between her feet and her head.
/// Railings count although a ray slips between their balusters, and so do round things in a square hull.
#[test]
fn no_wall_is_invisible() {
    let mut taken = HashSet::new();
    let mut faults = Faults::new();
    for p in WALK.spots.iter().filter(|p| taken.insert((**p / 0.7).round().as_ivec3())) {
        for d in (0..16).map(|k| yaw_dir(k as f32 * PI / 8.0)) {
            for h in [0.5, 1.0, 1.5] {
                let Some(hit) = PLACE.ph.ray(*p + Vec3::Y * h, d, 3.0) else { continue };
                let drawn = |h: f32| {
                    let from = |s: f32| *p + vec3(d.z * s, h, -d.x * s);
                    // Posts are thinner than what lies between two rays at arm's length.
                    [0.0, -0.4, 0.4, -0.15, 0.15].into_iter().any(|s| PLACE.soup.cast(from(s), d, hit.t + 0.45, |_| true).is_some())
                };
                if ![h, 0.12, 0.3, 0.6, 0.7, 0.95, 1.25, 1.6].into_iter().any(drawn) {
                    faults.entry("stops at nothing".into()).or_default().push(hit.point);
                }
            }
        }
    }
    assert!(faults.is_empty(), "\n{}", list(&faults));
}

/// Inside of every room, as two corners.
const ROOMS: [[f32; 6]; 16] = [
    [-9.0, 19.2, 203.0, 9.0, 35.0, 243.0],
    [-2.6, 19.2, 243.0, 2.6, 25.0, 247.0],
    [-14.0, 19.2, 247.0, 14.0, 33.0, 275.0],
    [14.0, 19.2, 253.4, 20.5, 22.6, 258.6],
    [-2.6, 19.2, 275.0, 2.6, 25.0, 279.0],
    [-10.0, 19.2, 279.0, 10.0, 31.0, 299.0],
    [-2.6, 19.2, 299.0, 2.6, 25.0, 303.0],
    [-17.0, -13.0, 303.0, 17.0, 42.0, 355.0],
    [-2.4, 19.6, 355.0, 2.4, 25.0, 359.0],
    [-8.0, 19.6, 359.0, 8.0, 56.0, 375.0],
    [8.0, 25.2, 363.6, 11.4, 29.4, 375.0],
    [8.0, 44.6, 366.4, 11.4, 48.8, 375.0],
    [-8.0, 32.4, 375.0, 2.2, 36.8, 378.6],
    [-4.0, 44.6, 376.2, 4.0, 50.6, 382.4],
    [-2.6, 44.6, 426.0, 2.6, 50.2, 431.0],
    [-9.0, 44.6, 431.0, 9.0, 53.0, 449.0],
];
const COURT: [[f32; 6]; 6] = [
    [18.8, -6.3, 89.0, 44.0, 13.0, 109.0],
    [-50.0, -13.0, 3.0, -22.0, 9.5, 23.0],
    [22.0, 0.0, 3.0, 31.0, 9.0, 23.0],
    [31.0, -13.0, 9.0, 50.0, 9.0, 17.0],
    [51.1, 0.0, 3.0, 64.0, 9.0, 23.0],
    [-14.0, 0.0, 46.0, 14.0, 14.0, 84.0],
];
const PORT: [[f32; 6]; 2] = [[-45., -4.8, 42.5, -27., 11.5, 63.], [-12., -4.8, 82., 12., 14., 115.]];
fn rooms() -> &'static [[f32; 6]] {
    match tested() {
        Chapter::Prologue => &ROOMS,
        Chapter::Canopy | Chapter::Pass => &[],
        Chapter::Roots => &[],
        Chapter::Mine => &[],
        Chapter::Keep => &[],
        Chapter::Lagoon => &[],
        Chapter::Orrery => &[],
        Chapter::Basalt => &[],
        Chapter::Court => &COURT,
        Chapter::Home => super::home::INTERIORS,
        Chapter::Harbour => &PORT,
        Chapter::Necropolis => &[[24., 0., 24., 48., 12., 48.]],
    }
}
/// Where the sky, or the bottom of the abyss, may be seen from inside: centre and half size.
fn openings() -> Vec<(Vec3, Vec3)> {
    if tested() == Chapter::Home { return super::home::villa::openings(); }
    if tested() == Chapter::Necropolis {
        return vec![
            (vec3(23.5, 3., 36.), vec3(1., 3., 3.1)),
            (vec3(48.5, 3., 36.), vec3(1., 3., 3.1)),
            (vec3(41., 3., 48.5), vec3(2.1, 3., 1.)),
        ];
    }
    if tested() == Chapter::Harbour {
        // Underpass, service stair, return lane, customs grille and lift.
        return vec![
            (vec3(-45.5, 5.15, 44.9), vec3(0.7, 2.6, 2.)),
            (vec3(12.5, 2.7, 86.), vec3(0.7, 2.8, 2.8)),
            (vec3(-26.5, -3.1, 53.), vec3(0.65, 1.85, 3.1)),
            (vec3(-38., 6.7, 63.5), vec3(2.1, 2.6, 0.65)),
            (vec3(-43., 1.8, 63.5), vec3(1.8, 1.9, 0.65)),
            (vec3(0., 2.6, 81.18), vec3(2.7, 2.7, 1.1)),
            (vec3(-12.5, 7.15, 111.), vec3(0.65, 2.6, 3.1)),
        ];
    }
    if tested() == Chapter::Court {
        return vec![
            (vec3(-21.0, 2.2, 13.0), vec3(1.2, 2.3, 1.9)),
            (vec3(21.0, 2.2, 13.0), vec3(1.2, 2.3, 1.9)),
            (vec3(0.0, 3.7, 45.0), vec3(3.1, 3.8, 1.2)),
            (vec3(0.0, 2.8, 84.5), vec3(2.3, 2.9, 0.8)),
            (vec3(18.0, 2.2, 99.0), vec3(1.2, 2.3, 1.9)),
            // Open transom above the cistern door, exactly between the
            // new loft floor and the underside of the stone lintel.
            (vec3(18.575, 5.843, 99.0), vec3(0.175, 1.373, 1.8)),
            (vec3(-35.0, -14.0, 13.0), vec3(15.0, 1.5, 10.0)),
            (vec3(45.4, -14.0, 13.0), vec3(1.8, 1.5, 4.0)),
        ];
    }
    let window = |x: f32, y: f32, z: f32| [-1.0, 1.0].map(|s| (vec3(s * x, y, z), vec3(0.6, 2.3, 1.15)));
    let mut v: Vec<_> = [206.0, 212.0, 218.0, 224.0, 230.0, 236.0].into_iter().flat_map(|z| window(9.5, 29.8, z)).collect();
    v.extend([251.5, 257.0, 262.5, 268.0].into_iter().flat_map(|z| window(14.5, 28.65, z)));
    v.extend([
        (vec3(0.0, 24.0, 201.5), vec3(3.3, 5.0, 1.6)),
        (vec3(0.0, -14.0, 329.0), vec3(18.5, 1.0, 27.5)),
        (vec3(0.0, 56.0, 367.0), vec3(4.1, 0.6, 4.1)),
        (vec3(0.0, 47.4, 383.2), vec3(2.3, 2.9, 0.9)),
        (vec3(0.0, 47.4, 425.3), vec3(2.3, 2.9, 0.8)),
        (vec3(0.0, 58.5, 440.0), vec3(2.6, 1.5, 2.6)),
    ]);
    v
}

/// What is wrong with what an eye inside a room sees in a direction, unless it looks through one of the `holes`.
fn leak(holes: &[(Vec3, Vec3)], eye: Vec3, d: Vec3) -> Option<String> {
    let through = holes.iter().any(|(c, h)| {
        let (a, b) = ((*c - *h - eye) / d, (*c + *h - eye) / d);
        a.max(b).min_element() >= a.min(b).max_element().max(0.0)
    });
    if through {
        return None;
    }
    match PLACE.soup.cast(eye, d, 300.0, |t| t.faces(d) && t.area.is_none_or(near)) {
        None => Some("sees the sky at".into()),
        Some((_, t)) if t.area.is_some_and(|a| !a.shows_from(eye)) => Some(format!("{:?} is missing at", t.area)),
        _ => None,
    }
}

/// Points all over the walls of a box, denser along its edges, where the walls meet.
fn shell(lo: Vec3, hi: Vec3) -> Vec<Vec3> {
    let mut v = vec![];
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for side in [0.0f32, 1.0] {
            for i in 0..256 {
                let mut t = Vec3::splat(side);
                (t[a], t[b]) = ((i / 16) as f32 / 15.0, (i % 16) as f32 / 15.0);
                v.push(lo + (hi - lo) * t);
            }
            for i in 0..90 {
                for other in [0.0, 1.0] {
                    let mut t = Vec3::splat(side);
                    (t[a], t[b]) = (i as f32 / 89.0, other);
                    v.push(lo + (hi - lo) * t);
                }
            }
        }
    }
    v
}

/// Where the camera may be while she stands at `p`: over her shoulder, and further back in two directions.
fn eyes(p: Vec3, k: usize) -> [Vec3; 3] {
    let head = p + Vec3::Y * 1.42;
    let back = |turn: f32, pitch: f32| {
        let d = yaw_dir(k as f32 * 0.8 + turn) * pitch.cos() + Vec3::Y * pitch.sin();
        head + d * PLACE.ph.sphere_cast(head, d, 0.22, 4.2).map_or(4.2, |h| h.t)
    };
    [head, back(0.0, 0.35), back(PI, 0.05)]
}

#[test]
fn nobody_sees_the_sky_through_a_wall() {
    let holes = openings();
    let look = |room: &[f32; 6]| {
        let (lo, hi) = (Vec3::from_slice(&room[..3]), Vec3::from_slice(&room[3..]));
        let mut taken = HashSet::new();
        let within = |p: &&Vec3| p.cmpge(lo - 0.1).all() && p.cmple(hi).all();
        let spots: Vec<Vec3> = WALK.spots.iter().filter(within).filter(|p| taken.insert((**p / 4.0).round().as_ivec3())).copied().collect();
        let mut faults = Faults::new();
        let few = (spots.len() / 6).max(1);
        for (k, p) in spots.iter().step_by(few).enumerate() {
            for eye in eyes(*p, k) {
                for at in shell(lo, hi) {
                    let d = (at - eye).normalize();
                    let Some(fault) = leak(&holes, eye, d) else { continue };
                    faults.entry(fault).or_default().push(at);
                }
            }
        }
        faults
    };
    LazyLock::force(&WALK);
    let mut faults = Faults::new();
    std::thread::scope(|s| {
        let look = &look;
        let jobs: Vec<_> = (0..4).map(|k| s.spawn(move || rooms().iter().skip(k).step_by(4).map(look).collect::<Vec<_>>())).collect();
        for (what, at) in jobs.into_iter().flat_map(|j| j.join().unwrap()).flatten() {
            faults.entry(what).or_default().extend(at);
        }
    });
    assert!(faults.is_empty(), "\n{}", list(&faults));
}

/// Wherever she stands or jumps and wherever the view turns, the walls stop the camera before it reaches what is drawn. Behind a wall,
/// the back of it is not there and the room lies open.
#[test]
fn the_camera_stays_inside() {
    /// As far as it goes while she swings or fights.
    const FAR: f32 = 6.4;
    let holes = openings();
    let inside = |p: &&Vec3| rooms().iter().any(|r| p.cmpge(Vec3::from_slice(&r[..3]) - 0.1).all() && p.cmple(Vec3::from_slice(&r[3..])).all());
    let mut taken = HashSet::new();
    let spots: Vec<Vec3> = WALK.spots.iter().filter(inside).filter(|p| taken.insert((**p / 0.6).round().as_ivec3())).copied().collect();
    let look = |p: &Vec3| {
        let mut faults = vec![];
        let up = PLACE.ph.sphere_cast(*p + Vec3::Y * 1.42, Vec3::Y, 0.3, JUMP_HEIGHT).map_or(JUMP_HEIGHT, |h| h.t);
        for (rise, k) in [0.0, up].into_iter().flat_map(|r| (0..64).map(move |k| (r, k))) {
            let head = *p + Vec3::Y * (1.42 + rise);
            let pitch = [1.2f32, 0.7, 0.17, -0.5][k % 4];
            let d = yaw_dir((k / 4) as f32 * PI / 8.0) * pitch.cos() + Vec3::Y * pitch.sin();
            let room = PLACE.ph.sphere_cast(head, d, 0.22, FAR).map_or(FAR, |h| h.t);
            // As far as the near plane reaches around the eye.
            if PLACE.soup.cast(head, d, room + 0.12, |t| t.faces(d) && t.area.is_none_or(near)).is_none() {
                continue;
            }
            let eye = head + d * room;
            let turn = Quat::from_rotation_arc(Vec3::NEG_Z, -d);
            let seen = (0..77).map(|k| turn * vec3((k % 11 - 5) as f32 * 0.17, (k / 11 - 3) as f32 * 0.16, -1.0).normalize());
            faults.extend(seen.filter_map(|d| leak(&holes, eye, d)).take(1).map(|f| (f, eye)));
        }
        faults
    };
    let mut faults = Faults::new();
    std::thread::scope(|s| {
        let look = &look;
        let jobs: Vec<_> = spots.chunks(spots.len() / 4 + 1).map(|c| s.spawn(move || c.iter().flat_map(look).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).for_each(|(what, at)| faults.entry(what).or_default().push(at));
    });
    assert!(faults.is_empty(), "\n{}", list(&faults));
}

/// The doorways are in line: through them a room shows from others far away.
#[test]
fn no_room_is_missing_behind_the_doorways() {
    if tested() != Chapter::Prologue {
        return;
    }
    let holes = openings();
    let mut taken = HashSet::new();
    let mut faults = Faults::new();
    for p in WALK.spots.iter().filter(|p| p.x.abs() < 6.0 && taken.insert((**p / 1.5).round().as_ivec3())) {
        for (z, y) in [(205.0, 19.2), (245.0, 19.2), (277.0, 19.2), (301.0, 19.2), (357.0, 19.6), (383.2, 44.6), (425.2, 44.6)] {
            for (x, h) in [(0.0, 1.0), (0.0, 2.6), (0.0, 4.4), (-1.4, 2.0), (1.4, 2.0)] {
                let eye = *p + Vec3::Y * 1.6;
                let fault = leak(&holes, eye, (vec3(x, y + h, z) - eye).normalize()).filter(|f| f.contains("missing"));
                fault.map(|f| faults.entry(f).or_default().push(eye));
            }
        }
    }
    assert!(faults.is_empty(), "\n{}", list(&faults));
}

/// Whoever misses a jump over the flooded hall falls along walls and pillars, not through them.
#[test]
fn the_abyss_is_solid_all_the_way_down() {
    if tested() != Chapter::Prologue {
        return;
    }
    let mut faults = Faults::new();
    for (x, y, z) in (0..11 * 5 * 15).map(|k| ((k % 11 - 5) * 3, k / 11 % 5 * 5, k / 55 * 3)) {
        let p = vec3(x as f32 + 0.1, y as f32 * 0.1 + 17.1, z as f32 + 310.1);
        for d in (0..16).map(|k| yaw_dir(k as f32 * PI / 8.0 + 0.1)) {
            let Some((t, wall)) = PLACE.soup.cast(p, d, 60.0, |t| t.faces(d) && t.area.is_none_or(|a| near(a) && a.shows_from(p))) else {
                faults.entry("nothing drawn".into()).or_default().push(p);
                continue;
            };
            // Trims stand out a little: a ray may graze one and miss the stone behind it.
            let trim = matches!(wall.mat, Mat::Gold | Mat::Frieze);
            if !trim && PLACE.ph.ray(p, d, t + 0.5).is_none() && PLACE.ph.sphere_cast(p, d, 0.15, t + 0.5).is_none() {
                faults.entry(format!("falls through {:?}", wall.mat)).or_default().push(p + d * t);
            }
        }
    }
    assert!(faults.is_empty(), "\n{}", list(&faults));
}

/// Part of `b` covered by `a`: size and centre.
fn overlap(a: &Tri, b: &Tri) -> Option<(f32, Vec3)> {
    let mut poly = b.p.to_vec();
    let turn = (a.p[1] - a.p[0]).cross(a.p[2] - a.p[0]);
    for k in 0..3 {
        let (p, q) = (a.p[k], a.p[(k + 1) % 3]);
        let side = |v: Vec3| (q - p).cross(v - p).dot(turn);
        let old = std::mem::take(&mut poly);
        for i in 0..old.len() {
            let (u, v) = (old[i], old[(i + 1) % old.len()]);
            let (su, sv) = (side(u), side(v));
            if su >= 0.0 {
                poly.push(u);
            }
            if (su >= 0.0) != (sv >= 0.0) {
                poly.push(u.lerp(v, su / (su - sv)));
            }
        }
        if poly.len() < 3 {
            return None;
        }
    }
    let size = (1..poly.len() - 1).map(|k| (poly[k] - poly[0]).cross(poly[k + 1] - poly[0]).length() * 0.5).sum();
    Some((size, poly.iter().sum::<Vec3>() / poly.len() as f32))
}

/// Overlapping faces that look the same way, closer than the depth buffer can tell apart from afar.
fn twins() -> Vec<(&'static Tri, &'static Tri, Vec3)> {
    // Nobody sees the decals in the rooms of her house from afar, and the depth buffer is precise to a small part of this.
    let gap = if tested() == Chapter::Home { 3e-4 } else { 0.015 };
    let tris = &PLACE.soup.tris;
    let mut planes: HashMap<([i32; 3], i32), Vec<usize>> = HashMap::new();
    let plane = |t: &Tri| ((t.n * 40.0).round().as_ivec3().to_array(), (t.depth() / 0.05).floor() as i32);
    tris.iter().enumerate().for_each(|(k, t)| planes.entry(plane(t)).or_default().push(k));
    let mut out = vec![];
    for ((n, d), here) in &planes {
        let next = planes.get(&(*n, d + 1)).map_or(&[][..], |v| v);
        let mut cells: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for k in here.iter().chain(next) {
            let p = tris[*k].p;
            let (lo, hi) = (p[0].min(p[1]).min(p[2]).floor().as_ivec3(), p[0].max(p[1]).max(p[2]).floor().as_ivec3());
            for x in lo.x..=hi.x {
                for y in lo.y..=hi.y {
                    (lo.z..=hi.z).for_each(|z| cells.entry([x, y, z]).or_default().push(*k));
                }
            }
        }
        let mut done = HashSet::new();
        for list in cells.values() {
            for (i, a) in list.iter().enumerate() {
                for b in &list[i + 1..] {
                    let (s, t) = (&tris[*a.min(b)], &tris[*a.max(b)]);
                    // Pairs entirely in the next slice are checked there.
                    if (s.depth() - t.depth()).abs() > gap || s.depth().min(t.depth()) / 0.05 >= (d + 1) as f32 || !done.insert((a.min(b), a.max(b)))
                    {
                        continue;
                    }
                    let Some((size, at)) = overlap(s, t) else { continue };
                    if size > 2e-3 && s.n.dot(at - s.p[0]).abs() < gap && !s.same_look(t, at) {
                        out.push((s, t, at));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn no_two_faces_share_a_plane() {
    // Along the route outdoors, and all over the floors of the temple.
    let mut taken = HashSet::new();
    let route = PLACE.w.level.route.iter().flat_map(|l| {
        let n = if matches!(l.how, Move::Walk) { (l.from.distance(l.to) / 3.0).ceil().max(1.0) as i32 } else { 1 };
        (1..=n).map(move |k| l.from.lerp(l.to, k as f32 / n as f32))
    });
    let inside = WALK.spots.iter().filter(|p| taken.insert((**p / 3.0).round().as_ivec3())).copied();
    let eyes: Vec<Vec3> = route.chain(inside).flat_map(|p| [0, 2].map(|k| eyes(p, k))).flatten().collect();
    // The folds of a statue touch each other. Reject those before tracing
    // thousands of visibility rays. Each chunk checks every eye as before.
    let candidates = twins();
    let visible = |&(a, b, at): &(&Tri, &Tri, Vec3)| {
        // So do the boards, braces and hoops of a crate or a barrel.
        if a.mat == b.mat && matches!(a.mat, Mat::Marble | Mat::Kit | Mat::KitDeep | Mat::Ware) {
            return None;
        }
        let from = at + a.n * 0.02;
        let shown = |t: &Tri, e: Vec3| t.area.is_none_or(|a| a.shows_from(e));
        let seen = eyes.iter().any(|e| {
            let d = *e - from;
            d.dot(a.n) > 0.0
                && d.length() < 90.0
                && shown(a, *e)
                && shown(b, *e)
                && PLACE.soup.find(from, d.normalize(), d.length(), |_| true, true).is_none()
        });
        seen.then(|| (a.mat.min(b.mat), a.mat.max(b.mat), at))
    };
    let mut faults = Faults::new();
    std::thread::scope(|scope| {
        let jobs: Vec<_> = candidates
            .chunks(1 + candidates.len() / 4)
            .map(|chunk| scope.spawn(move || chunk.iter().filter_map(visible).collect::<Vec<_>>()))
            .collect();
        for (a, b, at) in jobs.into_iter().flat_map(|h| h.join().unwrap()) {
            faults.entry(format!("{a:?} and {b:?} in the same plane")).or_default().push(at);
        }
    });
    assert!(faults.is_empty(), "\n{}", list(&faults));
}
