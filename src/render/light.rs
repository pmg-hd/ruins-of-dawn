//! Ambient light of the scenery, worked out while the level loads: how much of the sky, of the lamps and of sunlit stone every place sees.
//!
//! A room is a box of cells that stop light in proportion to the surfaces inside them. Light crosses the box slice by slice along a few
//! dozen directions, and once more so that surfaces pass on what they received. The air adds a dim glow of its own, which corners,
//! niches and the foot of walls see least: that is the ambient occlusion. Every cell keeps the mean colour and the side it comes from.
//!
//! Light is relative: 1 is what `Environment::ambient` gives in the open.
use super::uniforms::lin;
use crate::{gpu::Gpu, types::*};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use wgpu::util::DeviceExt;

/// Cells of every room.
const CELLS: [usize; 3] = [56, 36, 64];
const COUNT: usize = CELLS[0] * CELLS[1] * CELLS[2];
/// Distance in memory between neighbours along each axis.
const STRIDE: [usize; 3] = [1, CELLS[0], CELLS[0] * CELLS[1]];
/// Rooms side by side in the texture.
const COLUMNS: usize = 2;
pub const MAX_ROOMS: usize = 16;
/// The last entries of the table on the GPU point at the closed boxes among the rooms.
pub const MAX_INNER: usize = 2;
/// Brightest value the texture holds.
const PEAK: f32 = 4.0;
/// Pairs of directions, mirrored along X.
const DIRECTIONS: usize = 18;
/// Part of the light that stone gives back, indoors and under the open sky.
const STONE: f32 = 0.42;
const GROUND: f32 = 0.5;
/// A lamp of brightness 1 next to stone that lies in the shade and only gets the ambient light.
const LAMP: Vec3 = vec3(4.6, 3.6, 3.7);
/// What painters add: pools of light around lamps and sun patches reach farther than they really would.
const LAMP_GLOW: f32 = 2.4;
const SUN_GLOW: f32 = 3.1;
/// Lamps lose this part of their hue when stone gives back their light.
const MUTED: f32 = 0.42;
/// Hue of the shade in halls, with a brightness of 1: where warm and cool light cancel out, dark stone turns blue instead of grey.
const SHADE: Vec3 = vec3(0.74, 0.95, 2.26);
/// Light from which on, going down, the hue moves there: all the way at the first value.
const CHILL: (f32, f32) = (0.4, 1.0);
/// How much corners darken, indoors and under the open sky.
const DEPTH: [f32; 2] = [1.3, 0.4];
/// Light above 1 is compressed by this, so that small rooms full of lamps keep their shapes.
const SHOULDER: f32 = 0.45;
/// Each one works on a room and needs about 25 MB for it.
const MAX_THREADS: usize = 4;
/// Metres by which a room reaches into its neighbours.
const SEAM: f32 = 2.5;

/// Surfaces that stop light. `density` is below 1 for foliage.
#[derive(Clone, Copy, Debug)]
pub struct Solid<'a> {
    pub verts: &'a [Vertex],
    pub indices: &'a [u32],
    pub density: f32,
}

/// Beam of light that hangs in the air.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec3,
    pub to: Vec3,
    pub radius: f32,
}

/// Part of the level with its own light. Rooms follow each other along Z, but one may have two others beside it.
#[derive(Clone, Debug, Default)]
pub struct Room<'a> {
    pub solids: Vec<Solid<'a>>,
    pub lo: Vec3,
    pub hi: Vec3,
    /// Under the open sky the light is 1, and only what hides it counts. The other fields but `sun` are for halls.
    pub open: bool,
    /// Direction towards the sun, and its colour.
    pub sun: (Vec3, Vec3),
    /// What openings to the sides and above let in, and those at both ends along Z.
    pub sky: Vec3,
    pub ends: [Vec3; 2],
    /// Glow of the air at the bottom and at the top, and how many metres of it make up most of what is seen.
    pub air: [Vec3; 2],
    pub reach: f32,
    pub lamps: Vec<PointLight>,
    pub beams: Vec<Beam>,
    /// Beyond this many metres to a side the two rooms before this one in the list take over, first the one at +X and then the one at -X.
    pub wings: Option<f32>,
    /// Depth where it takes over, if that is not where its box begins. So one box can serve several stretches with other neighbours.
    pub start: Option<f32>,
    /// Places inside the box that lie under the open sky around a house: even light.
    pub outdoors: Option<fn(Vec3) -> bool>,
    /// A closed box under or inside of the others: whatever lies in it takes its light from there. These come last, `MAX_INNER` at most,
    /// and the first one that holds a place wins.
    pub inner: bool,
}

impl Room<'_> {
    /// Takes the box that surfaces with their own light may touch and adds the margin that rooms share.
    pub fn between(lo: Vec3, hi: Vec3) -> Self { Self { lo: lo - Vec3::Z * SEAM, hi: hi + Vec3::Z * SEAM, ..Default::default() } }

    fn seam(&self) -> f32 { self.start.unwrap_or(self.lo.z + SEAM) }
    fn cell(&self) -> Vec3 { (self.hi - self.lo) / size() }
    fn center(&self, i: usize) -> Vec3 {
        let at = place(i).map(|k| k as f32 + 0.5);
        self.lo + Vec3::from(at) * self.cell()
    }
    fn index(&self, p: Vec3) -> Option<usize> {
        let q = (p - self.lo) / self.cell();
        (q.cmpge(Vec3::ZERO).all() && q.cmplt(size()).all()).then(|| q.as_usizevec3().dot(STRIDE.into()))
    }
}

fn size() -> Vec3 { Vec3::from(CELLS.map(|n| n as f32)) }
/// Column, row and slice of a cell.
fn place(i: usize) -> [usize; 3] { [i % CELLS[0], i / STRIDE[1] % CELLS[1], i / STRIDE[2]] }
const LUMA: Vec4 = vec4(0.2126, 0.7152, 0.0722, 0.0);
fn luma(c: Vec3) -> f32 { c.dot(LUMA.truncate()) }
fn compressed(c: Vec3) -> Vec3 { c / (1.0 + SHOULDER * (luma(c) - 1.0).max(0.0)) }

fn chilled(c: Vec3) -> Vec3 {
    let l = luma(c);
    let dark = ((CHILL.1 - l) / (CHILL.1 - CHILL.0)).clamp(0.0, 1.0);
    c.lerp(SHADE * l, 0.5 * dark * dark * (3.0 - 2.0 * dark))
}

/// Light in one place of a solved room.
#[derive(Clone, Copy, Default)]
pub struct Cell {
    color: Vec3,
    /// Side the light comes from; length 1 when all of it comes from one half.
    from: Vec3,
    /// 1 when nothing is near, whatever the light.
    open: f32,
}

impl Cell {
    const OUTSIDE: Self = Self { color: Vec3::ONE, from: Vec3::ZERO, open: 1.0 };
    fn mix(self, other: Self, k: f32) -> Self {
        Self { color: self.color.lerp(other.color, k), from: self.from.lerp(other.from, k), open: self.open + (other.open - self.open) * k }
    }
}

/// The solved rooms on the GPU.
pub struct Rooms {
    pub color: wgpu::TextureView,
    pub from: wgpu::TextureView,
    /// Corner of each room and the depth where it takes over; cells per metre.
    pub boxes: Vec<[[f32; 4]; 2]>,
}

impl Rooms {
    /// Even light everywhere.
    pub fn none(gpu: &Gpu) -> Self { Self::upload(gpu, &[], &[]) }

    pub fn upload(gpu: &Gpu, rooms: &[Room], solved: &[Vec<Cell>]) -> Self {
        let n = if solved.is_empty() { [1; 3] } else { [CELLS[0] * COLUMNS, CELLS[1] * solved.len().div_ceil(COLUMNS), CELLS[2]] };
        let mut color = vec![0u32; n.iter().product()];
        let mut from = vec![[128u8; 4]; color.len()];
        for (k, cells) in solved.iter().enumerate() {
            let corner = k % COLUMNS * CELLS[0] + k / COLUMNS * CELLS[1] * n[0];
            for (i, c) in cells.iter().enumerate() {
                let [x, y, z] = place(i);
                let at = corner + x + (y + z * n[1]) * n[0];
                // The root spends the precision on the dark tones.
                let q = ((c.color / PEAK).clamp(Vec3::ZERO, Vec3::ONE).map(f32::sqrt) * 1023.0 + 0.5).as_uvec3();
                color[at] = q.x | q.y << 10 | q.z << 20;
                from[at] = ((c.from * 0.5 + 0.5).extend(c.open) * 255.0 + 0.5).to_array().map(|v| v as u8);
            }
        }
        let texture = |format, data: &[u8]| {
            let desc = wgpu::TextureDescriptor {
                label: Some("rooms"),
                size: wgpu::Extent3d { width: n[0] as u32, height: n[1] as u32, depth_or_array_layers: n[2] as u32 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D3,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            };
            gpu.device.create_texture_with_data(&gpu.queue, &desc, Default::default(), data).create_view(&Default::default())
        };
        Self {
            color: texture(wgpu::TextureFormat::Rgb10a2Unorm, bytemuck::cast_slice(&color)),
            from: texture(wgpu::TextureFormat::Rgba8Unorm, bytemuck::cast_slice(&from)),
            boxes: (0..rooms.len())
                .map(|k| {
                    let (r, from) = (&rooms[k], &rooms[beside(rooms, k).unwrap_or(k)]);
                    // Nobody gets to a closed box by walking along the line of rooms. Less than zero says which cells are its own.
                    let (seam, kind) = if r.inner { (f32::MAX, -1.0 - k as f32) } else { (from.seam(), r.wings.unwrap_or(0.0)) };
                    [r.lo.extend(seam).into(), r.cell().recip().extend(kind).into()]
                })
                .collect(),
        }
    }
}

/// The room that has this one at its side.
fn beside(rooms: &[Room], k: usize) -> Option<usize> {
    (k + 1..=k + 2).find(|m| rooms.get(*m).is_some_and(|r| r.wings.is_some()))
}

pub fn solve_all(rooms: &[Room]) -> Vec<Vec<Cell>> {
    let inner = rooms.iter().filter(|r| r.inner).count();
    assert!(inner <= MAX_INNER && rooms.len() + inner <= MAX_ROOMS);
    assert!(rooms.iter().skip_while(|r| !r.inner).all(|r| r.inner), "closed boxes come last");
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = vec![];
        while let Some((k, room)) = Some(next.fetch_add(1, Relaxed)).and_then(|k| Some((k, rooms.get(k)?))) {
            done.push((k, solve(room)));
        }
        done
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(MAX_THREADS));
    let mut solved: Vec<_> = std::thread::scope(|s| {
        let helpers: Vec<_> = (1..threads.min(rooms.len())).map(|_| s.spawn(work)).collect();
        let own = work();
        own.into_iter().chain(helpers.into_iter().flat_map(|h| h.join().expect("a solved room"))).collect()
    });
    solved.sort_by_key(|(k, _)| *k);
    let mut solved: Vec<_> = solved.into_iter().map(|(_, cells)| cells).collect();
    let line: Vec<usize> = (0..rooms.len()).filter(|k| !rooms[*k].inner && beside(rooms, *k).is_none()).collect();
    for pair in line.windows(2) {
        let (before, after) = solved.split_at_mut(pair[1]);
        join([&rooms[pair[0]], &rooms[pair[1]]], [&mut before[pair[0]], &mut after[0]]);
    }
    // The even light around a house fades into that of the open ground beside it.
    for (k, room) in rooms.iter().enumerate() {
        let Some(out) = room.outdoors else { continue };
        for (m, yard) in rooms.iter().enumerate().filter(|(_, r)| r.open && r.wings.is_some()) {
            let theirs = solved[m].clone();
            for (i, c) in solved[k].iter_mut().enumerate() {
                let p = room.center(i);
                let near = (1.0 - (yard.seam() - p.z) / SEAM).clamp(0.0, 1.0);
                if let Some(j) = yard.index(p).filter(|_| out(p)) {
                    *c = c.mix(theirs[j], near * near * (3.0 - 2.0 * near));
                }
            }
        }
    }
    solved
}

/// Neighbours agree where one takes over from the other.
fn join(rooms: [&Room; 2], solved: [&mut Vec<Cell>; 2]) {
    let seam = rooms[1].seam();
    let old = [solved[1].clone(), solved[0].clone()];
    for ((room, other), (cells, theirs)) in [(rooms[0], rooms[1]), (rooms[1], rooms[0])].into_iter().zip(solved.into_iter().zip(old)) {
        for (i, c) in cells.iter_mut().enumerate() {
            let p = room.center(i);
            let near = 1.0 - (p.z - seam).abs() / SEAM;
            if let Some(j) = other.index(p).filter(|_| near > 0.0) {
                *c = c.mix(theirs[j], 0.5 * near * near * (3.0 - 2.0 * near));
            }
        }
    }
}

fn solve(room: &Room) -> Vec<Cell> {
    let cover = coverage(room);
    let mut given = first_light(room, &cover);
    let air = air(room);
    let outside = |towards: Vec3, axis: usize| {
        let light = match axis {
            _ if room.open => Vec3::splat(if towards.y < 0.0 { 1.0 } else { GROUND }),
            1 if towards.y > 0.0 => Vec3::ZERO,
            2 => room.ends[(towards.z < 0.0) as usize],
            _ => room.sky,
        };
        light.extend(1.0)
    };
    if room.open {
        // All of the ground shines as much as that beyond the box.
        given.iter_mut().for_each(|g| *g += Vec3::splat(GROUND));
    } else {
        // What surfaces receive and pass on. Half of the directions will do, one of each pair, and only half of those reach a surface.
        let some: Vec<Vec3> = directions().enumerate().filter(|(k, _)| matches!(k % 4, 0 | 3)).map(|(_, d)| d).collect();
        let light = gather(room, &matter(&cover, &given), &air, &some, outside).0;
        given.iter_mut().zip(light).for_each(|(g, l)| *g += l.truncate() * STONE * 2.0);
    }
    let (light, from) = gather(room, &matter(&cover, &given), &air, &directions().collect::<Vec<_>>(), outside);
    // In the open one half of the directions sees the sky and the other one the ground: that counts as even light.
    let (level, lean) = if room.open { (2.0 / (1.0 + GROUND), Vec3::Y * (1.0 - GROUND) / (1.0 + GROUND)) } else { (1.0, Vec3::ZERO) };
    let hue = |c: Vec3| if room.open { c } else { chilled(c) };
    let cells = light.iter().zip(from).map(|(l, f)| Cell {
        color: hue(compressed(l.truncate() * level) * (l.w * 2.0).min(1.0).powf(DEPTH[room.open as usize])),
        from: (f.truncate() * 2.0 / luma(l.truncate()).max(1e-4) - lean).clamp_length_max(1.0),
        open: (l.w * 2.0).min(1.0),
    });
    let mut cells = spread(&cover, cells.collect());
    // Whatever lies beyond the box reads its rim. Nothing lies beyond a closed one.
    for (i, c) in cells.iter_mut().enumerate() {
        let [x, y, _] = place(i);
        let rim = !room.inner && (x == 0 || y == 0 || x + 1 == CELLS[0] || y + 1 == CELLS[1]);
        if rim || room.outdoors.is_some_and(|f| f(room.center(i))) {
            *c = Cell::OUTSIDE;
        }
    }
    cells
}

/// Well spread directions, the same to the left and to the right.
fn directions() -> impl Iterator<Item = Vec3> {
    (0..DIRECTIONS).flat_map(|k| {
        let x = (k as f32 + 0.5) / DIRECTIONS as f32;
        let (s, c) = (k as f32 * 2.399_963).sin_cos();
        let r = (1.0 - x * x).sqrt();
        [vec3(x, s * r, c * r), vec3(-x, s * r, c * r)]
    })
}

/// How much of the light every cell stops, from the area of the surfaces inside it.
fn coverage(room: &Room) -> Vec<f32> {
    let touches = |s: &&Solid| {
        let (lo, hi) = s.verts.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(v.pos.into()), hi.max(v.pos.into())));
        lo.cmple(room.hi).all() && hi.cmpge(room.lo).all()
    };
    let mut cover = vec![0.0; COUNT];
    let scale = room.cell().recip();
    for s in room.solids.iter().filter(touches) {
        for t in s.indices.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|i| (Vec3::from(s.verts[i as usize].pos) - room.lo) * scale);
            let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            if hi.cmpge(Vec3::ZERO).all() && lo.cmplt(size()).all() {
                scatter(p, s.density, &mut cover);
            }
        }
    }
    // Slanted surfaces cross their cells in part, and must not let light through all the same.
    cover.iter_mut().for_each(|c| *c = (*c * 1.4).min(1.0));
    cover
}

/// Spreads the area of a triangle over the cells it crosses, in samples closer together than a cell.
fn scatter([a, b, c]: [Vec3; 3], density: f32, cover: &mut [f32]) {
    const PER_CELL: f32 = 1.6;
    let area = (b - a).cross(c - a).length() * 0.5 * density;
    // Rows run along the longest side, which keeps thin triangles cheap.
    let [a, b, c] = [[a, b, c], [b, c, a], [c, a, b]].into_iter().max_by(|s, t| s[0].distance_squared(s[1]).total_cmp(&t[0].distance_squared(t[1]))).unwrap_or([a, b, c]);
    let height = area * 2.0 / density.max(1e-3) / a.distance(b).max(1e-6);
    let rows = (height * PER_CELL).ceil().max(1.0);
    for r in 0..rows as usize {
        let t = (r as f32 + 0.5) / rows;
        let (from, to) = (a.lerp(c, t), b.lerp(c, t));
        let n = (from.distance(to) * PER_CELL).ceil().max(1.0);
        let share = area * 2.0 * (1.0 - t) / (rows * n);
        for k in 0..n as usize {
            let q = from.lerp(to, (k as f32 + 0.5) / n);
            if q.cmpge(Vec3::ZERO).all() && q.cmplt(size()).all() {
                cover[q.as_usizevec3().dot(STRIDE.into())] += share;
            }
        }
    }
}

/// What every cell adds to the light that crosses it, and the part of it that gets through in w.
fn matter(cover: &[f32], given: &[Vec3]) -> Vec<Vec4> { cover.iter().zip(given).map(|(c, g)| (*g * *c).extend(1.0 - c)).collect() }

/// Light that travels along one direction, slice by slice.
struct Front {
    /// What the cells of the last slice passed on, with a rim for the light from outside, and room for the next slice.
    slice: Vec<Vec4>,
    next: Vec<Vec4>,
    /// The light of a cell comes from between four cells of the slice before: the first of them, and the weights.
    first: usize,
    weights: [f32; 4],
    /// Part of the light that is left after crossing the air of a cell.
    kept: f32,
    side: Vec4,
}

impl Front {
    /// `n` is the size of a slice, `step` how far the light gets in cells: sideways, sideways and across.
    fn new(n: [usize; 2], step: Vec3, outside: [Vec4; 3], kept: f32, side: Vec4) -> Self {
        let (width, rows) = (n[0] + 2, n[1] + 2);
        let mut slice = vec![outside[2]; width * rows];
        (0..rows).for_each(|r| slice[r * width + if step.x > 0.0 { 0 } else { width - 1 }] = outside[0]);
        let row = if step.y > 0.0 { 0 } else { (rows - 1) * width };
        slice[row..row + width].fill(outside[1]);
        let back = (Vec2::ONE - step.truncate() / step.z.abs()).clamp(Vec2::ZERO, Vec2::splat(1.999));
        let f = back.fract();
        Self {
            next: slice.clone(),
            slice,
            first: back.y as usize * width + back.x as usize,
            weights: [(1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y],
            kept,
            side,
        }
    }

    fn cross(&mut self, n: [usize; 2], matter: &[Vec4], air: &[Vec4], light: &mut [Vec4], from: &mut [Vec4]) {
        let width = n[0] + 2;
        let share = Vec4::splat(self.side.w);
        let side = self.side.with_w(0.0);
        for r in 0..n[1] {
            let at = self.first + r * width;
            let (a, b) = (&self.slice[at..at + n[0] + 1], &self.slice[at + width..at + width + n[0] + 1]);
            let row = r * n[0]..(r + 1) * n[0];
            let (matter, air) = (&matter[row.clone()], &air[row.clone()]);
            let (light, from) = (&mut light[row.clone()], &mut from[row]);
            let out = &mut self.next[(r + 1) * width + 1..][..n[0]];
            for k in 0..n[0] {
                let l = a[k] * self.weights[0] + a[k + 1] * self.weights[1] + b[k] * self.weights[2] + b[k + 1] * self.weights[3];
                light[k] += l * share;
                from[k] += side * l.dot(LUMA);
                let m = matter[k];
                out[k] = (l * self.kept + air[k] * (1.0 - self.kept)) * m.w + m.with_w(0.0);
            }
        }
        std::mem::swap(&mut self.slice, &mut self.next);
    }
}

/// Light that arrives in every cell along `ways`: its mean, and the side it comes from. `outside` tells what enters across an axis.
fn gather(room: &Room, matter: &[Vec4], air: &[Vec4], ways: &[Vec3], outside: impl Fn(Vec3, usize) -> Vec4) -> (Vec<Vec4>, Vec<Vec4>) {
    let (mut light, mut from) = (vec![Vec4::ZERO; COUNT], vec![Vec4::ZERO; COUNT]);
    for axis in 0..3 {
        // Slices lie across the axis along which the light advances fastest, and next to each other in memory.
        let sides = [(axis + 1) % 3, (axis + 2) % 3];
        let n = sides.map(|a| CELLS[a]);
        let order: Vec<usize> = (0..COUNT).map(|i| i % n[0] * STRIDE[sides[0]] + i / n[0] % n[1] * STRIDE[sides[1]] + i / (n[0] * n[1]) * STRIDE[axis]).collect();
        let sorted = |v: &[Vec4]| order.iter().map(|i| v[*i]).collect::<Vec<_>>();
        let (matter, air) = (sorted(matter), sorted(air));
        let (mut lit, mut side) = (vec![Vec4::ZERO; COUNT], vec![Vec4::ZERO; COUNT]);
        for forward in [true, false] {
            let front = |way: &Vec3| {
                let step = *way / room.cell();
                (step.abs().max_position() == axis && (step[axis] > 0.0) == forward).then(|| {
                    let kept = if room.reach > 0.0 { (-1.0 / (step[axis].abs() * room.reach)).exp() } else { 1.0 };
                    let steps = vec3(step[sides[0]], step[sides[1]], step[axis]);
                    Front::new(n, steps, [sides[0], sides[1], axis].map(|a| outside(*way, a)), kept, way.extend(-1.0) / -(ways.len() as f32))
                })
            };
            let mut fronts: Vec<Front> = ways.iter().filter_map(front).collect();
            for s in 0..CELLS[axis] {
                let at = if forward { s } else { CELLS[axis] - 1 - s } * n[0] * n[1];
                let slice = at..at + n[0] * n[1];
                for f in &mut fronts {
                    f.cross(n, &matter[slice.clone()], &air[slice.clone()], &mut lit[slice.clone()], &mut side[slice.clone()]);
                }
            }
        }
        for (k, i) in order.into_iter().enumerate() {
            light[i] += lit[k];
            from[i] += side[k];
        }
    }
    (light, from)
}

fn air(room: &Room) -> Vec<Vec4> {
    let own = |i: usize| {
        let h = place(i)[1] as f32 / CELLS[1] as f32;
        let p = room.center(i);
        let lit = room.beams.iter().map(|b| inside(b, p)).fold(0.0, f32::max);
        (room.air[0].lerp(room.air[1], h) + lin(room.sun.1) * lit * 2.0).extend(1.0)
    };
    (0..COUNT).map(own).collect()
}

/// 1 on the axis of a beam, 0 from its rim on.
fn inside(b: &Beam, p: Vec3) -> f32 {
    let axis = b.to - b.from;
    let t = (p - b.from).dot(axis) / axis.length_squared();
    if (0.0..=1.0).contains(&t) { (1.0 - p.distance(b.from + axis * t) / b.radius).max(0.0) } else { 0.0 }
}

/// What surfaces give back of the light that sun, beams and lamps cast on them.
fn first_light(room: &Room, cover: &[f32]) -> Vec<Vec3> {
    let mut given = vec![Vec3::ZERO; COUNT];
    if !room.open {
        let clear = Room { reach: 0.0, ..room.clone() };
        let nothing = vec![Vec4::ZERO; COUNT];
        let enters = |_, axis: usize| Vec4::splat(if axis == 2 { 0.0 } else { 1.0 });
        let sunlight = gather(&clear, &matter(cover, &given), &nothing, &[-room.sun.0], enters).0;
        given.iter_mut().zip(sunlight).for_each(|(g, l)| *g = lin(room.sun.1) * LAMP * STONE * SUN_GLOW * l.x);
    }
    for l in &room.lamps {
        let color = lin(l.color);
        let color = color.lerp(Vec3::splat(luma(color)), MUTED) * LAMP * STONE * if room.open { 0.4 } else { LAMP_GLOW };
        let corner = |p: Vec3| ((p - room.lo) / room.cell()).clamp(Vec3::ZERO, size() - 1.0).as_usizevec3();
        let (lo, hi) = (corner(l.pos - l.radius), corner(l.pos + l.radius));
        for (z, y, x) in (lo.z..=hi.z).flat_map(|z| (lo.y..=hi.y).flat_map(move |y| (lo.x..=hi.x).map(move |x| (z, y, x)))) {
            let i = x + y * STRIDE[1] + z * STRIDE[2];
            let p = room.center(i);
            let k = 1.0 - l.pos.distance_squared(p) / (l.radius * l.radius);
            if k > 0.0 && cover[i] > 0.1 {
                // Wider than the pools that `point_lights` draws in halls, but smaller than outdoors.
                let near = k * k * if room.open { 1.0 } else { 1.6 * k };
                given[i] += color * near * clearance(room, cover, p, l.pos);
            }
        }
    }
    given
}

/// Part of the light of a lamp that reaches `p`.
fn clearance(room: &Room, cover: &[f32], p: Vec3, lamp: Vec3) -> f32 {
    let d = lamp - p;
    let n = (d / room.cell()).abs().max_element().ceil() as usize;
    // Neither its own cell nor the one next to it hides the lamp.
    (2..n).filter_map(|k| room.index(p + d * k as f32 / n as f32)).map(|i| 1.0 - cover[i]).product()
}

/// Surfaces are drawn with the light in front of them: solid cells take over that of their open neighbours.
fn spread(cover: &[f32], mut cells: Vec<Cell>) -> Vec<Cell> {
    let mut known: Vec<f32> = cover.iter().map(|c| if *c < 0.5 { 1.0 - c } else { 0.0 }).collect();
    for _ in 0..2 {
        let (old, before) = (cells.clone(), known.clone());
        for i in (0..COUNT).filter(|i| before[*i] == 0.0) {
            let at = place(i);
            let mut sum = Cell::default();
            let mut weight = 0.0;
            for side in 0..27 {
                let go = [side % 3, side / 3 % 3, side / 9];
                if (0..3).all(|a| (1..=CELLS[a]).contains(&(at[a] + go[a]))) {
                    let j = i + go.iter().zip(STRIDE).map(|(g, s)| g * s).sum::<usize>() - STRIDE.iter().sum::<usize>();
                    weight += before[j];
                    if before[j] > 0.0 {
                        sum = sum.mix(old[j], before[j] / weight);
                    }
                }
            }
            if weight > 0.0 {
                (cells[i], known[i]) = (sum, 1.0);
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Floor of a square with sides of 20 m, and a wall along one side.
    fn yard() -> (Vec<Vertex>, Vec<u32>) {
        let v = |x: f32, y: f32, z: f32| Vertex { pos: [x, y, z], ..Default::default() };
        let verts = vec![v(-10.0, 0.0, 0.0), v(10.0, 0.0, 0.0), v(10.0, 0.0, 20.0), v(-10.0, 0.0, 20.0), v(-10.0, 6.0, 20.0), v(10.0, 6.0, 20.0)];
        (verts, vec![0, 1, 2, 0, 2, 3, 3, 2, 5, 3, 5, 4])
    }

    fn at(room: &Room, cells: &[Cell], p: Vec3) -> Cell { cells[room.index(p).expect("inside")] }

    #[test]
    fn the_open_is_even_and_corners_are_dark() {
        let (verts, indices) = yard();
        let solids = vec![Solid { verts: &verts, indices: &indices, density: 1.0 }];
        let room = Room { solids, open: true, ..Room::between(vec3(-14.0, -3.0, -3.0), vec3(14.0, 15.0, 24.0)) };
        let cells = &solve_all(std::slice::from_ref(&room))[0];
        let (field, corner) = (at(&room, cells, vec3(0.0, 0.8, 8.0)), at(&room, cells, vec3(0.0, 0.5, 19.4)));
        assert!((luma(field.color) - 1.0).abs() < 0.12 && field.from.length() < 0.2, "{} {}", field.color, field.from);
        assert!(luma(corner.color) < 0.9 * luma(field.color) && corner.from.z < -0.2, "{} {}", corner.color, corner.from);
    }

    #[test]
    fn halls_are_lit_through_their_openings() {
        let (verts, indices) = yard();
        let solids = vec![Solid { verts: &verts, indices: &indices, density: 1.0 }];
        // Closed but for the end opposite the wall.
        let hall = Room { solids, ends: [Vec3::ONE, Vec3::ZERO], reach: 4.0, ..Room::between(vec3(-9.9, -0.2, 2.0), vec3(9.9, 5.9, 24.0)) };
        let cells = &solve_all(std::slice::from_ref(&hall))[0];
        let [door, middle, corner, behind] = [3.0, 12.0, 19.6, 22.0].map(|z| at(&hall, cells, vec3(0.0, 0.3, z)));
        assert!(luma(door.color) > luma(middle.color) && luma(middle.color) > luma(corner.color), "{} {} {}", door.color, middle.color, corner.color);
        assert!(corner.open < 0.8 * middle.open, "{} {}", corner.open, middle.open);
        assert!(corner.color.z > 1.2 * corner.color.x, "shade is blue under a white light: {}", corner.color);
        assert!(luma(behind.color) < 0.02, "light must not cross the wall: {}", behind.color);
    }
}
