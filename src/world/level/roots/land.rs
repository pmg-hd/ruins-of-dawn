//! The sinkhole itself: one continuous ground from the forest on the rim down to the lake at the bottom, and the wall of limestone that
//! closes it off. Everything else of the city stands on it. Quarters level the places they build on with `Pad` and `Road`.
use super::*;
use terrain::{fbm, hash, noise, smooth};

/// Middle of the basin, and half its size from west to east and from north to south.
const MIDDLE: Vec2 = vec2(0., -5.);
const SIZE: Vec2 = vec2(124., 130.);
/// Height of the forest floor on the rim.
pub(super) const RIM: f32 = 64.;
/// Level of the lake in the eastern quarter.
pub(super) const LAKE: f32 = 3.;
/// Shaft of the jaguar behind the southern wall: middle of its floor and radius.
pub(super) const WELL: Vec3 = vec3(0., 32., 166.);
pub(super) const WELL_RADIUS: f32 = 17.5;
/// The ground lies this much lower than a floor that is laid on it.
pub(super) const BED: f32 = SUNK + 0.01;

/// What a place on the ground is made level for.
#[derive(Clone, Copy)]
pub(super) struct Pad {
    pub shape: Shape2,
    /// Height of the floor. The ground itself ends `BED` below it, for paving or for short grass.
    pub y: f32,
    /// Metres on which it runs out into the slope around it.
    pub soft: f32,
    pub cover: Cover,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Shape2 {
    Disc(Vec2, f32),
    /// Middle, half its size and heading.
    Box(Vec2, Vec2, f32),
}
/// What covers the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cover {
    /// Lawn and flowers.
    Grass,
    /// Trodden earth.
    Earth,
    /// A floor is laid here: nothing grows and no tree stands.
    Floor,
}
/// A way along points with their heights.
#[derive(Clone, Copy)]
pub(super) struct Road {
    pub pts: &'static [Vec3],
    pub half: f32,
    pub soft: f32,
    pub cover: Cover,
}
/// A cut into the ground: points on its bed, half the width of the bed and how far its banks reach.
#[derive(Clone, Copy)]
pub(super) struct Cut {
    pub pts: &'static [Vec3],
    pub half: f32,
    pub bank: f32,
}
pub(super) const fn disc(x: f32, z: f32, r: f32, y: f32, soft: f32, cover: Cover) -> Pad {
    Pad { shape: Shape2::Disc(vec2(x, z), r), y, soft, cover }
}
pub(super) const fn plot(x: f32, z: f32, hx: f32, hz: f32, yaw: f32, y: f32, soft: f32, cover: Cover) -> Pad {
    Pad { shape: Shape2::Box(vec2(x, z), vec2(hx, hz), yaw), y, soft, cover }
}

impl Shape2 {
    /// Distance to the border, negative inside.
    pub(super) fn gap(&self, p: Vec2) -> f32 {
        match *self {
            Shape2::Disc(c, r) => p.distance(c) - r,
            Shape2::Box(c, h, yaw) => {
                let d = p - c;
                let (s, k) = yaw.sin_cos();
                let q = vec2(d.x * k - d.y * s, d.x * s + d.y * k).abs() - h;
                q.max(Vec2::ZERO).length() + q.max_element().min(0.)
            }
        }
    }
}
/// Distance to a way and its height there.
fn along(pts: &[Vec3], p: Vec2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.);
    for s in pts.windows(2) {
        let (a, c) = (vec2(s[0].x, s[0].z), vec2(s[1].x, s[1].z));
        let t = ((p - a).dot(c - a) / (c - a).length_squared().max(1e-4)).clamp(0., 1.);
        let d = p.distance(a.lerp(c, t));
        if d < best.0 {
            best = (d, s[0].y + (s[1].y - s[0].y) * t);
        }
    }
    best
}

fn quarters() -> impl Iterator<Item = &'static Quarter> {
    QUARTERS.into_iter()
}

/// Radius of the basin in a direction from its middle.
fn reach(dir: Vec2) -> f32 {
    let d = dir.normalize_or(Vec2::X);
    let round = 1. / vec2(d.x / SIZE.x, d.y / SIZE.y).length();
    round + fbm(vec3(d.x * 2.3, 3.7, d.y * 2.3)) * 11. + noise(vec3(d.x * 9., 8.1, d.y * 9.)) * 2.2
}
/// How far inside the basin a place lies, in metres from the foot of its wall. Negative on the rim.
pub(super) fn inside(p: Vec2) -> f32 {
    let d = p - MIDDLE;
    reach(d) - d.length()
}

/// The floor of the basin before anybody levelled it: low by the lake in the east, in high terraces in the west.
fn bowl(p: Vec2) -> f32 {
    let q = vec3(p.x, 11., p.y);
    // Corners are no higher than the sides that meet there.
    let (west, north, south) = (25. * smooth(34., 108., -p.x), 14. * smooth(38., 108., -p.y), 11. * smooth(42., 104., p.y));
    let y = 12. + vec3(west, north, south).length() - 7.5 * smooth(34., 86., p.x) * smooth(-96., -58., p.y);
    // Scree at the foot of the wall.
    let heap = smooth(17., 0., inside(p));
    y + heap * heap * 9. + fbm(q * 0.045) * 3.4 + noise(q * 0.19) * 0.55
}
fn upland(p: Vec2) -> f32 {
    let q = vec3(p.x, 29., p.y);
    let far = smooth(150., 235., (p - MIDDLE).length());
    // Along the edge it lies level, so that nothing hides the basin from whoever stands there.
    let back = smooth(8., 46., -inside(p));
    RIM + 0.4 + 1.2 * back + fbm(q * 0.03) * (1.4 + 4.2 * back) + noise(q * 0.16) * 0.5 + far * (10. + 26. * (noise(q * 0.017) * 0.5 + 0.5)) - 7. * smooth(0., 1., far)
}

fn shape(p: Vec2, mut y: f32, up: bool) -> f32 {
    for cut in quarters().flat_map(|q| q.cuts).filter(|c| (c.pts[0].y > RIM - 12.) == up) {
        let (d, bed) = along(cut.pts, p);
        let wobble = noise(vec3(p.x, bed, p.y) * 0.23) * 1.3;
        let k = smooth(cut.half + cut.bank, cut.half, d + wobble);
        y += (bed.min(y) - y) * k;
    }
    for r in quarters().flat_map(|q| q.roads).filter(|r| (r.pts[0].y > RIM - 12.) == up) {
        let (d, top) = along(r.pts, p);
        y += (top - BED - y) * smooth(r.half + r.soft, r.half, d);
    }
    for pad in quarters().flat_map(|q| q.pads).filter(|c| (c.y > RIM - 12.) == up) {
        y += (pad.y - BED - y) * smooth(pad.soft, 0., pad.shape.gap(p));
    }
    y
}
/// Height of the ground at a place, on the floor of the basin or on its rim.
pub(super) fn ground(x: f32, z: f32) -> f32 {
    let p = vec2(x, z);
    if inside(p) > -3. { shape(p, bowl(p), false) } else { shape(p, upland(p), true) }
}
pub(super) fn on_ground(x: f32, z: f32) -> Vec3 {
    vec3(x, ground(x, z), z)
}
pub(super) fn normal(x: f32, z: f32) -> Vec3 {
    let e = 0.6;
    vec3(ground(x - e, z) - ground(x + e, z), 2. * e, ground(x, z - e) - ground(x, z + e)).normalize()
}
/// What covers the ground at a place, and how strongly.
pub(super) fn cover(p: Vec2) -> (Cover, f32) {
    let up = inside(p) <= -3.;
    let mut best = (Cover::Grass, 1.);
    let ragged = noise(vec3(p.x, 4., p.y) * 0.9) * 0.45;
    for r in quarters().flat_map(|q| q.roads).filter(|r| (r.pts[0].y > RIM - 12.) == up) {
        let k = smooth(0.55, -0.45, along(r.pts, p).0 - r.half + ragged);
        if k > 0.01 && r.cover != Cover::Grass {
            best = (r.cover, k);
        }
    }
    for pad in quarters().flat_map(|q| q.pads).filter(|c| (c.y > RIM - 12.) == up) {
        let k = smooth(0.55, -0.45, pad.shape.gap(p) + ragged);
        if k > 0.01 {
            best = if pad.cover == Cover::Grass { if k > 0.5 { (Cover::Grass, 1.) } else { best } } else { (pad.cover, k) };
        }
    }
    best
}
/// A place where the ground is left out, because there is a shaft or a cellar below it.
fn open(p: Vec2) -> bool {
    p.distance(vec2(WELL.x, WELL.z)) < WELL_RADIUS + 1.6 || quarters().flat_map(|q| q.holes).any(|h| h.gap(p) < 0.)
}

// ---------- The wall ----------
pub(super) const TURNS: usize = 300;
pub(super) const ROWS: usize = 26;
/// Point of the wall in a direction, `t` of the way from its foot to its edge, and the height there.
pub(super) fn cliff(k: usize, row: usize) -> Vec3 {
    let a = (k % TURNS) as f32 / TURNS as f32 * TAU;
    let dir = vec2(a.sin(), a.cos());
    let r = reach(dir);
    let t = row as f32 / ROWS as f32;
    let foot = {
        let p = MIDDLE + dir * (r - 1.6);
        ground(p.x, p.y) - 2.4
    };
    let head = {
        let p = MIDDLE + dir * (r + 5.);
        ground(p.x, p.y) + 0.08
    };
    let y = foot + (head - foot) * t;
    let q = vec3(dir.x * r, y * 1.35, dir.y * r);
    // Beds of harder stone stand out, the softer ones between them are washed out. Buttresses and bays from side to side.
    let beds = (y * 0.52 + noise(q * 0.03) * 2.4).sin();
    let bays = noise(vec3(q.x, y * 0.25, q.z) * 0.052) * 3.1;
    let rough = noise(q * 0.21) * 1.1 + noise(q * 0.5) * 0.42;
    let room = smooth(0., 0.13, t) * smooth(1., 0.94, t);
    let lean = -1.6 + 6.6 * t.powf(0.85);
    let out = lean + (beds * 0.62 + bays + rough) * room;
    vec3(MIDDLE.x + dir.x * (r + out), y, MIDDLE.y + dir.y * (r + out))
}
/// A point on the wall at a heading from the middle of the basin (0 = south, a quarter turn = east) and a height, and where it faces.
pub(super) fn wall_at(heading: f32, y: f32) -> (Vec3, Vec3) {
    let turn = heading.rem_euclid(TAU) / TAU * TURNS as f32;
    let (k, u) = (turn as usize, turn.fract());
    let at = |row: usize| cliff(k, row).lerp(cliff(k + 1, row), u);
    let row = (0..ROWS).find(|r| at(r + 1).y >= y).unwrap_or(ROWS - 1);
    let (a, c) = (at(row), at(row + 1));
    let p = a.lerp(c, ((y - a.y) / (c.y - a.y).max(0.01)).clamp(0., 1.));
    let side = cliff(k + 1, row) - cliff(k, row);
    let n = side.cross(c - a).normalize_or(Vec3::X);
    (p, if n.dot(vec3(MIDDLE.x - p.x, 0., MIDDLE.y - p.z)) < 0. { -n } else { n })
}

/// Cream limestone, darker and greener where water runs down and towards the foot.
pub(super) fn lime(p: Vec3, n: Vec3) -> Vec3 {
    let bed = (p.y * 0.52 + noise(p * 0.03) * 2.4).sin() * 0.5 + 0.5;
    let warm = vec3(0.96, 0.9, 0.78).lerp(vec3(0.82, 0.78, 0.7), smooth(0.35, 0., bed));
    let streak = smooth(0.25, 0.75, noise(vec3(p.x * 0.33, p.y * 0.035, p.z * 0.33)) * 0.5 + 0.5);
    let wet = warm.lerp(vec3(0.44, 0.52, 0.47), streak * 0.55);
    // Moss on whatever looks up.
    wet.lerp(vec3(0.42, 0.62, 0.33), smooth(0.25, 0.62, n.y + noise(p * 0.4) * 0.18) * 0.85)
}

fn wall(b: &mut Builder) {
    let mouths: Vec<_> = quarters().flat_map(|q| q.mouths).copied().collect();
    let mut g = Buf { uv_scale: 6., ..Default::default() };
    let rows: Vec<Vec<Vec3>> = (0..TURNS).map(|k| (0..=ROWS).map(|r| cliff(k, r)).collect()).collect();
    let at = |k: i32, r: i32| rows[k.rem_euclid(TURNS as i32) as usize][r.clamp(0, ROWS as i32) as usize];
    for k in 0..TURNS as i32 {
        for r in 0..ROWS as i32 {
            let c = [(k, r), (k, r + 1), (k + 1, r + 1), (k + 1, r)];
            let p = c.map(|(k, r)| at(k, r));
            let middle = (p[0] + p[2]) * 0.5;
            if mouths.iter().any(|m| m.has(middle)) {
                continue;
            }
            let ids = c.map(|(k, r)| {
                let n = (at(k + 1, r) - at(k - 1, r)).cross(at(k, r + 1) - at(k, r - 1)).normalize_or(Y);
                let p = at(k, r);
                let n = if n.dot(vec3(MIDDLE.x - p.x, 0., MIDDLE.y - p.z)) < 0. { -n } else { n };
                g.vert(p, n, super::super::shapes::box_uv(p, n, 6.), lime(p, n), 0.)
            });
            g.tri(ids[0], ids[1], ids[2]);
            g.tri(ids[0], ids[2], ids[3]);
        }
    }
    // Turf that laps over the edge.
    let mut lip = Buf { uv_scale: 9., ..Default::default() };
    for k in 0..TURNS as i32 {
        let ring = |k: i32, d: f32, lift: f32| {
            let a = k.rem_euclid(TURNS as i32) as f32 / TURNS as f32 * TAU;
            let dir = vec2(a.sin(), a.cos());
            let p = MIDDLE + dir * (reach(dir) + d);
            vec3(p.x, ground(p.x, p.y) + lift, p.y)
        };
        for ((d0, l0), (d1, l1)) in [((5., 0.08), (8.2, 0.07)), ((8.2, 0.07), (10.5, -0.7))] {
            let p = [ring(k, d0, l0), ring(k, d1, l1), ring(k + 1, d1, l1), ring(k + 1, d0, l0)];
            if p.iter().any(|q| open(vec2(q.x, q.z))) {
                continue;
            }
            let ids = p.map(|q| lip.vert(q, Y, [q.x / 9., q.z / 9.], terrain::sward(vec2(q.x, q.z)), 0.));
            lip.tri(ids[0], ids[1], ids[2]);
            lip.tri(ids[0], ids[2], ids[3]);
        }
    }
    let col = b.mesh_hull(&g, Surface::Stone);
    b.level.slopes.push(col);
    b.mesh_hull(&lip, Surface::Grass);
    terrain::split_into_cells(b, Mat::Rock, &g);
    terrain::split_into_cells(b, Mat::Ground, &lip);
}

// ---------- The ground ----------
/// Metres between two points of the grid: finer where she walks.
const STEP: f32 = 1.5;
const COARSE: f32 = 9.;
const HALF: i32 = 96;
const FAR: i32 = 30;

fn soil(p: Vec3, n: Vec3) -> Vec3 {
    let q = vec2(p.x, p.z);
    let (kind, k) = cover(q);
    let grass = terrain::sward(q);
    let earth = vec3(0.72, 0.58, 0.41) * (0.94 + 0.12 * noise(p * 0.8));
    let c = match kind {
        Cover::Grass => grass,
        Cover::Earth => grass.lerp(earth, k * 0.95),
        Cover::Floor => grass.lerp(vec3(0.55, 0.5, 0.39), k * 0.9),
    };
    // Mud under water, bare rock where it is steep.
    let wet = smooth(0.9, -0.6, p.y - LAKE) * smooth(40., 50., p.x);
    let c = c.lerp(vec3(0.5, 0.46, 0.33), wet);
    c.lerp(lime(p, n) * 0.96, smooth(0.8, 0.62, n.y))
}

fn grid(b: &mut Builder, step: f32, n: i32, keep: impl Fn(Vec2) -> bool, solid: bool) {
    let w = (2 * n + 1) as usize;
    let place = |i: i32, j: i32| MIDDLE + vec2(i as f32, j as f32) * step;
    let pts: Vec<Vec3> = (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))).map(|(i, j)| {
        let p = place(i, j);
        on_ground(p.x, p.y)
    }).collect();
    let id = |i: i32, j: i32| ((j + n) as usize) * w + (i + n) as usize;
    let mut turf = Buf { uv_scale: 9., ..Default::default() };
    let mut rock = Buf { uv_scale: 6., ..Default::default() };
    let mut all = Buf::default();
    let mut ids: [std::collections::HashMap<usize, u32>; 2] = Default::default();
    for j in -n..n {
        for i in -n..n {
            let c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            if !c.iter().all(|(i, j)| keep(place(*i, *j))) {
                continue;
            }
            let p = c.map(|(i, j)| pts[id(i, j)]);
            let steep = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Y).y.abs().min((p[1] - p[2]).cross(p[3] - p[2]).normalize_or(Y).y.abs());
            let kind = usize::from(steep < 0.62);
            let out = if kind == 1 { &mut rock } else { &mut turf };
            let v = c.map(|(i, j)| {
                *ids[kind].entry(id(i, j)).or_insert_with(|| {
                    let p = pts[id(i, j)];
                    let n = normal(p.x, p.z);
                    let uv = if kind == 1 { super::super::shapes::box_uv(p, n, 6.) } else { [p.x / 9., p.z / 9.] };
                    out.vert(p, n, uv, soil(p, n), 0.)
                })
            });
            // The shorter diagonal follows ridges and hollows better.
            let split = if (p[0].y - p[2].y).abs() <= (p[1].y - p[3].y).abs() { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
            let base = all.verts.len() as u32;
            all.verts.extend(p.map(|p| Vertex { pos: p.to_array(), normal: [0., 1., 0.], uv: [0.; 2], color: [255; 4] }));
            for t in split {
                out.tri(v[t[0]], v[t[1]], v[t[2]]);
                all.idx.extend(t.map(|k| base + k as u32));
            }
        }
    }
    if solid {
        b.mesh_hull(&all, Surface::Grass);
    }
    terrain::split_into_cells(b, Mat::Ground, &turf);
    terrain::split_into_cells(b, Mat::Rock, &rock);
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    grid(b, STEP, HALF, |p| inside(p) > -2.6 && !open(p), true);
    // In the south it reaches further: there is the clearing behind the well.
    let near = |p: Vec2| (p - MIDDLE).abs().max_element() < HALF as f32 * STEP + 52. || (p.x - MIDDLE.x).abs() < 52. && (100. ..216.).contains(&(p.y - MIDDLE.y));
    grid(b, STEP, HALF + 48, |p| inside(p) < -5.4 && near(p) && !open(p), true);
    wall(b);
    b.area = Area::Vista;
    grid(b, COARSE, FAR, |p| !((p - MIDDLE).abs().max_element() < 189. || p.x.abs() < 44. && (100. ..206.).contains(&(p.y - MIDDLE.y))), false);
    b.area = Area::Highlands;
}

/// A still sheet of water over whatever lies lower than `y` in a rectangle. Shallow towards its banks.
pub(super) fn water(b: &mut Builder, lo: Vec2, hi: Vec2, y: f32) {
    const S: f32 = 3.;
    let (nx, nz) = (((hi.x - lo.x) / S).ceil() as i32, ((hi.y - lo.y) / S).ceil() as i32);
    for j in 0..nz {
        for i in 0..nx {
            let c = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)].map(|(i, j)| (lo + vec2(i as f32, j as f32) * S).min(hi));
            let depth = c.map(|p| y - ground(p.x, p.y));
            if depth.iter().all(|d| *d < -0.5) {
                continue;
            }
            let p = c.map(|p| vec3(p.x, y, p.y));
            b.buf(Mat::Water, (p[0] + p[2]) * 0.5).quad(p, Y, depth.map(|d| [d.max(0.05), 0.]), [1.; 4]);
        }
    }
    let pool = Aabb::new(vec3(lo.x, y - 9., lo.y), vec3(hi.x, y, hi.y));
    b.level.pools.push(pool);
}

/// Whether plants may stand here: nobody has levelled the place, it is no river bed and no cliff.
fn wild(p: Vec2, room: f32) -> bool {
    let up = inside(p) <= -3.;
    if up && inside(p) > -9. || !up && inside(p) < 3.5 || open(p) {
        return false;
    }
    let (x, z) = (p.x, p.y);
    normal(x, z).y > 0.78
        && (up || ground(x, z) > LAKE + 0.5 || x < 30.)
        && !quarters().flat_map(|q| q.clear).any(|s| s.gap(p) < room)
        && !quarters().flat_map(|q| q.pads).any(|c| (c.y > RIM - 12.) == up && c.cover != Cover::Grass && c.shape.gap(p) < room + 0.6)
        && !quarters().flat_map(|q| q.roads).any(|r| (r.pts[0].y > RIM - 12.) == up && along(r.pts, p).0 < r.half + room)
        && !quarters().flat_map(|q| q.cuts).any(|c| along(c.pts, p).0 < c.half + room)
}

/// Everything that grows in the basin and on its rim by itself. Comes last, so that it keeps clear of what stands there.
pub(super) fn grow(b: &mut Builder) {
    let free = |b: &Builder, p: Vec3, r: f32| !b.footprints.iter().any(|f| {
        let d = vec2(p.x, p.z) - f.center;
        f.y > p.y - 0.3 && f.y < p.y + 9. && d.length() < f.half.max_element() * 1.3 + r
    });
    // Woods: loose in the basin, closed on the rim.
    for j in -26..=26 {
        for i in -26..=26 {
            let h = |s: i32| hash(i, j, 300 + s);
            let p = MIDDLE + (vec2(i as f32, j as f32) + vec2(h(0) - 0.5, h(1) - 0.5) * 0.8) * 7.4;
            let up = inside(p) < -3.;
            let wood = fbm(vec3(p.x, 51., p.y) * 0.031);
            // Nobody sees more than the front of the wood, except from the way through it.
            if inside(p) < -34. && p.distance(vec2(24., p.y.clamp(-202., -140.))) > 40. {
                continue;
            }
            let here = if up { h(2) < if inside(p) < -46. { 0.5 } else { 0.72 } } else { wood > 0.02 && h(2) < 0.3 + wood * 1.4 };
            if !here || !wild(p, 2.2) {
                continue;
            }
            let at = on_ground(p.x, p.y) - Y * 0.15;
            if !free(b, at, 2.) {
                continue;
            }
            let (size, hue, seed) = (h(3), h(4) * h(4) * 0.5, (4000 + i * 61 + j) as u32);
            // What is only seen from afar comes in larger pieces.
            b.area = if up && p.distance(vec2(18., -182.)) > 48. { Area::Vista } else { Area::Highlands };
            // Only what she can come close to has a trunk that stops her.
            if up && inside(p) < -46. {
                terrain::far_tree(b, at, 9. + 7. * size, 5.4 + 2.4 * size, hue, 0.42, seed);
            } else if up && vec2(p.x - 17., p.y + 172.).length() > 42. {
                terrain::far_tree(b, at, 8. + 6. * size, 4.8 + 2. * size, hue, 0.62, seed);
            } else {
                terrain::tree(b, at, 5. + 5. * size, 3.4 + 2. * size, if h(5) > 0.9 { 1.2 + 0.8 * h(6) } else { hue }, seed);
            }
        }
    }
    b.area = Area::Highlands;
    // Undergrowth in groups, thicker under the trees.
    for j in -40..=40 {
        for i in -40..=40 {
            let h = |s: i32| hash(i, j, 500 + s);
            let p = MIDDLE + (vec2(i as f32, j as f32) + vec2(h(0), h(1)) - 0.5) * 3.1;
            let thick = fbm(vec3(p.x, 77., p.y) * 0.06);
            if h(2) > 0.1 + thick * 0.75 || !wild(p, 0.7) {
                continue;
            }
            let at = on_ground(p.x, p.y);
            if !free(b, at, 0.5) {
                continue;
            }
            let seed = (9000 + i * 97 + j) as u32;
            match (h(3) * 7.) as i32 {
                0 | 1 => terrain::fern(b, at, 0.7 + 0.7 * h(4), seed),
                2 | 3 => terrain::broad_herb(b, at, 0.6 + 0.7 * h(4), seed),
                4 | 5 => terrain::bush(b, at - Y * 0.1, 0.7 + 0.7 * h(4), h(5) * h(5) * 1.9, seed),
                _ => {
                    let size = vec3(0.7 + h(4), 0.5 + 0.6 * h(5), 0.7 + h(6));
                    terrain::rock(b, at + Y * size.y * 0.15, size, seed as i32)
                }
            }
        }
    }
    // Grass wherever the ground is green, in one continuous sheet that thins out towards ways and rock.
    let mut spots = vec![];
    const PITCH: f32 = 1.06;
    for j in -126..=126 {
        for i in -122..=122 {
            let h = |s: i32| hash(i, j, 700 + s);
            let p = MIDDLE + (vec2(i as f32, j as f32) + vec2(h(0), h(1)) * 0.8) * PITCH;
            let edge = inside(p);
            if edge < 1.6 && !(edge < -9. && vec2(p.x - 17., p.y + 172.).length() < 30.) || open(p) {
                continue;
            }
            let (kind, k) = cover(p);
            if kind != Cover::Grass && k > 0.3 + 0.35 * h(2) {
                continue;
            }
            let (y, n) = (ground(p.x, p.y), normal(p.x, p.y));
            if n.y < 0.76 || p.x > 30. && y < LAKE + 0.25 || p.x > 30. && y < LAKE + 1. && h(3) < 0.5 {
                continue;
            }
            spots.push((vec3(p.x, y - 0.02, p.y), n));
        }
    }
    terrain::sow(b, &spots);
}

/// One of the parts that share out the work on the ground.
pub(super) struct Quarter {
    pub pads: &'static [Pad],
    pub roads: &'static [Road],
    pub cuts: &'static [Cut],
    /// Left out of the ground.
    pub holes: &'static [Shape2],
    /// Left out of the wall.
    pub mouths: &'static [Aabb],
    /// Nothing is planted here by the basin itself: the part has plans for it.
    pub clear: &'static [Shape2],
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody walks up the wall: from side to side its foot is steeper than her feet can hold.
    #[test]
    fn the_wall_keeps_her_in() {
        for k in 0..TURNS {
            let (a, c) = (cliff(k, 2), cliff(k, 6));
            let run = vec2(c.x - a.x, c.z - a.z).length();
            assert!((c.y - a.y) > run * 1.25, "{a} {c}");
            assert!(cliff(k, ROWS).y - cliff(k, 1).y > 18., "{}", cliff(k, 1));
        }
    }
    /// The whole floor of the basin is one piece: it can be walked from the gate to every quarter.
    #[test]
    fn the_ground_is_continuous() {
        let mut steep = 0;
        let mut all = 0;
        for i in -110..110 {
            for j in -120..115 {
                let p = vec2(i as f32, j as f32);
                if inside(p) < 4. || open(p) { continue }
                all += 1;
                steep += usize::from(normal(p.x, p.y).y < 0.64);
            }
        }
        assert!(steep * 5 < all, "{steep} of {all} places are too steep");
    }
}
