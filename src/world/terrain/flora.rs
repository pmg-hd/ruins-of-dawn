//! Trees, shrubs, ferns and wildflowers. No two of them have the same shape: crowns grow from their branches, and every kind has its own leaves.
use super::{leaves::{self, Leafage, in_cell}, *};

// ---------- Trees ----------
/// Broad-leaved tree. `h` is the height where the crown begins to spread, `hue` its colour: 0 green, 1 golden, 2 blossom.
pub fn tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32) {
    make_tree(b, at, h, spread, hue, seed, false);
}

/// Where the canopy can be reached from above, support feet on the real
/// branches and the flared trunk instead of an upright bounding box.
pub fn climbable_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32) {
    make_tree(b, at, h, spread, hue, seed, true);
}

/// The leaves of a tree of this colour. Green ones differ from one to the next.
fn species(hue: f32, seed: u32) -> Leafage {
    match hue {
        h if h > 1.35 => Leafage::Blossom,
        h if h > 0.62 => Leafage::Lobed,
        _ => [Leafage::Oval, Leafage::Slender, Leafage::Oval, Leafage::Lobed][(hash(seed as i32, 3, 61) * 4.0) as usize % 4],
    }
}

fn make_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, seed: u32, branches: bool) {
    let mut rng = Rng::new(seed);
    let bend = vec3(rng.range(-0.5, 0.5), 0.0, rng.range(-0.5, 0.5)) * h * 0.18;
    let trunk = |t: f32| at + Vec3::Y * h * t + bend * t.max(0.0).powf(1.6);
    let top = trunk(1.0);
    let r = 0.13 + h * 0.035;
    let mut mesh = Buf::default();
    let wood = if branches { &mut mesh } else { b.buf(Mat::Wood, at) };
    wood.tint = vec3(0.86, 0.76, 0.72);
    let flare = [(-0.14, 2.5), (-0.02, 2.0), (0.06, 1.42), (0.16, 1.14), (0.4, 0.95), (0.72, 0.78), (1.0, 0.62), (1.3, 0.3)];
    limb(wood, &flare.map(|(t, k)| (trunk(t), r * k)), 10);
    let mut ends = vec![];
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + rng.range(-0.4, 0.4);
        let d = vec3(a.cos(), rng.range(-0.1, 0.35), a.sin()) * spread * rng.range(0.75, 1.05);
        let c = top + d;
        // Leaves the trunk steeply and thick, then swings outwards.
        let (from, over) = (trunk(0.66), trunk(0.86) + d.with_y(0.0) * 0.32);
        let arc = |t: f32| from.lerp(over, t).lerp(over.lerp(c, t), t);
        limb(wood, &[(0.0, 0.66), (0.2, 0.5), (0.5, 0.36), (1.0, 0.16)].map(|(t, k)| (arc(t), r * k)), 6);
        ends.push((arc(0.62), c, spread * rng.range(0.55, 0.75)));
    }
    // The dice from here on are another set: the limbs above may carry her, and stay as they are.
    let mut rng = Rng::new(seed ^ 0x5bd1);
    let crown = grow_crown(top, spread, &ends, &mut rng);
    for (from, c) in &crown.twigs {
        let mid = from.lerp(*c, 0.5) + Vec3::Y * 0.12 * from.distance(*c);
        limb(wood, &[(*from, r * 0.24), (mid, r * 0.15), (*c, r * 0.06)], 4);
    }
    wood.tint = Vec3::ONE;
    let leaves = b.buf(Mat::Leaf, at);
    let mid = top + Vec3::Y * spread * 0.3;
    let kind = species(hue, seed);
    for k in 0..crown.masses.len() {
        canopy(leaves, &Crown { masses: &crown.masses, floor: f32::MIN, mid, reach: spread * 1.7, hue, share: 1.0, kind, squat: SQUAT }, k, &mut rng);
    }
    if branches {
        b.mesh_hull(&mesh, Surface::Wood);
        b.buf(Mat::Wood, at).append(&mesh, Mat4::IDENTITY);
    } else {
        b.hull(at - vec3(r, 0.5, r), at + vec3(r, h, r), Surface::Wood);
    }
}

struct Grown {
    masses: Vec<(Vec3, f32)>,
    twigs: Vec<(Vec3, Vec3)>,
}
/// Masses of leaves at the ends of the branches `(fork, end, size)`, each with smaller ones that grow up and away from it. What they leave
/// open between them shows the sky and the wood.
fn grow_crown(top: Vec3, spread: f32, ends: &[(Vec3, Vec3, f32)], rng: &mut Rng) -> Grown {
    let lean = vec3(rng.range(-0.22, 0.22), 0.0, rng.range(-0.22, 0.22)) * spread;
    let mut g = Grown { masses: vec![(top + lean + Vec3::Y * spread * rng.range(0.5, 0.72), spread * 0.74)], twigs: vec![] };
    for (fork, c, r) in ends {
        g.masses.push((*c, r * 0.8));
        let out = (*c - top).with_y(0.0).normalize_or(Vec3::X);
        for _ in 0..2 {
            let side = Quat::from_rotation_y(rng.range(-1.2, 1.2)) * out;
            let p = *c + (side * rng.range(0.55, 1.0) + Vec3::Y * rng.range(-0.28, 0.85)) * r;
            g.masses.push((p, r * rng.range(0.34, 0.56)));
            g.twigs.push((*fork, p));
        }
    }
    let high = top + lean * 1.5 + Vec3::Y * spread * rng.range(1.15, 1.4);
    g.masses.push((high, spread * rng.range(0.34, 0.46)));
    g
}

/// The same tree for slopes that nobody reaches: no collision, and only a `share` of the leaves.
pub fn far_tree(b: &mut Builder, at: Vec3, h: f32, spread: f32, hue: f32, share: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let (top, r) = (at + Vec3::Y * h, 0.15 + h * 0.035);
    let tip = if b.level.chapter == crate::chapter::Chapter::Canopy { 1.0 } else { 1.2 };
    let wood = b.buf(Mat::Wood, at);
    wood.tint = vec3(0.86, 0.76, 0.72);
    limb(wood, &[(-0.1, 1.8), (0.12, 1.1), (tip, 0.5)].map(|(t, k)| (at + Vec3::Y * h * t, r * k)), 5);
    wood.tint = Vec3::ONE;
    let mut masses = vec![(top + Vec3::Y * spread * rng.range(0.42, 0.62), spread * 0.88)];
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + rng.range(-0.5, 0.5);
        let c = top + vec3(a.cos(), rng.range(-0.15, 0.6), a.sin()) * spread * rng.range(0.72, 1.06);
        masses.push((c, spread * rng.range(0.42, 0.68)));
    }
    let kind = species(hue, seed);
    let leaves = b.buf(Mat::Leaf, at);
    for k in 0..masses.len() {
        canopy(leaves, &Crown { masses: &masses, floor: f32::MIN, mid: top + Vec3::Y * spread * 0.3, reach: spread * 1.7, hue, share, kind, squat: SQUAT }, k, &mut rng);
    }
}

/// Column of dark green, as in the gardens of the east. `h` is its whole height.
pub fn cypress(b: &mut Builder, at: Vec3, h: f32, share: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let r = h * rng.range(0.1, 0.125);
    let lean = vec3(rng.range(-0.02, 0.02), 1.0, rng.range(-0.02, 0.02)) * h;
    let wood = b.buf(Mat::Wood, at);
    wood.tint = vec3(0.72, 0.62, 0.58);
    limb(wood, &[(at - Vec3::Y * 0.3, r * 0.42), (at + lean * 0.1, r * 0.24), (at + lean * 0.55, r * 0.1)], 7);
    wood.tint = Vec3::ONE;
    let n = (h / (r * 1.15)).ceil() as usize;
    let masses: Vec<(Vec3, f32)> = (0..n)
        .map(|k| {
            let t = (k as f32 + 0.5) / n as f32;
            // Swells above the foot and ends in a point.
            let wide = (t * 4.2 + 0.52).min(1.0) * (1.06 - t).powf(0.62);
            let sway = vec3(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0)) * r * 0.16;
            (at + lean * (0.09 + 0.88 * t) + sway, r * wide.max(0.2))
        })
        .collect();
    let leaves = b.buf(Mat::Leaf, at);
    for k in 0..masses.len() {
        let c = Crown { masses: &masses, floor: at.y + 0.1, mid: at + lean * 0.45, reach: h * 0.6, hue: -0.55, share, kind: Leafage::Needle, squat: vec3(1.0, 1.32, 1.0) };
        canopy(leaves, &c, k, &mut rng);
    }
}

/// Mountain pine or fir: whorls of boughs that get shorter towards the top. Without collision.
pub fn conifer(b: &mut Builder, at: Vec3, h: f32, share: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let wide = h * rng.range(0.2, 0.27);
    let lean = vec3(rng.range(-0.04, 0.04), 1.0, rng.range(-0.04, 0.04)) * h;
    let wood = b.buf(Mat::Wood, at);
    wood.tint = vec3(0.66, 0.52, 0.5);
    limb(wood, &[(at - Vec3::Y * 0.4, h * 0.03), (at + lean * 0.2, h * 0.02), (at + lean * 0.95, h * 0.004)], 5);
    wood.tint = Vec3::ONE;
    let tiers = if share < 0.5 { 5 } else { 7 };
    let mut masses = vec![];
    for k in 0..tiers {
        let t = k as f32 / tiers as f32;
        let r = wide * (1.0 - t).powf(0.85) * rng.range(0.88, 1.1);
        let c = at + lean * (0.2 + 0.76 * t);
        masses.push((c, r * 0.72));
        if share >= 0.5 {
            // A few boughs reach further than the rest.
            let a = rng.range(0.0, TAU);
            masses.extend([0.0, 2.3, 4.2].map(|d| (c + vec3((a + d).cos(), -0.2, (a + d).sin()) * r * 0.72, r * 0.42)));
        }
    }
    let leaves = b.buf(Mat::Leaf, at);
    for k in 0..masses.len() {
        let c = Crown { masses: &masses, floor: f32::MIN, mid: at + lean * 0.35, reach: h * 0.62, hue: -0.9, share, kind: Leafage::Needle, squat: vec3(1.0, 0.62, 1.0) };
        canopy(leaves, &c, k, &mut rng);
    }
}

/// Round limb through points with a radius each. Where it starts much thicker than it goes on, it spreads into roots.
pub(super) fn limb(g: &mut Buf, pts: &[(Vec3, f32)], sides: usize) {
    let (base, w, last) = (g.verts.len() as u32, sides as u32 + 1, pts.len() - 1);
    let mut x = Vec3::X;
    let mut along = 0.0;
    for (k, (p, r)) in pts.iter().enumerate() {
        let ((p0, r0), (p1, r1)) = (pts[k.saturating_sub(1)], pts[(k + 1).min(last)]);
        let t = (p1 - p0).normalize_or(Vec3::Y);
        x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector());
        let y = t.cross(x);
        let slope = (r1 - r0) / (p1 - p0).length().max(1e-3);
        let lobes = smooth(1.2, 2.4, r / pts[last / 2].1) * 0.3;
        along += (*p - p0).length() * 0.5;
        for s in 0..=sides {
            let a = s as f32 / sides as f32 * TAU;
            let d = x * a.cos() + y * a.sin();
            g.vert(*p + d * *r * (1.0 + lobes * (a * 5.0).cos()), (d - t * slope).normalize(), [s as f32 / sides as f32, along], Vec3::ONE, 0.0);
        }
    }
    for i in (0..last as u32).flat_map(|k| (0..w - 1).map(move |s| base + k * w + s)) {
        g.idx.extend([i, i + 1, i + w, i + 1, i + w + 1, i + w]);
    }
}

// ---------- Crowns ----------
/// Share of a mass of leaves filled by its core.
const CORE: f32 = 0.6;
/// Masses of leaves are a little lower than wide.
const SQUAT: Vec3 = vec3(1.0, 0.84, 1.0);

/// A crown put together from round masses (middle, radius).
struct Crown<'a> {
    masses: &'a [(Vec3, f32)],
    /// Nothing grows below it.
    floor: f32,
    /// Middle and size of the whole: all of it is lit as if it were one big sphere.
    mid: Vec3,
    reach: f32,
    hue: f32,
    /// Below 1 it makes do with fewer and larger clusters.
    share: f32,
    kind: Leafage,
    squat: Vec3,
}

/// One of the masses: a core in the deepest tone, which hides what lies behind it, with clusters of leaves all around.
fn canopy(g: &mut Buf, crown: &Crown, which: usize, rng: &mut Rng) {
    let Crown { masses, floor, mid, reach, hue, share, kind, squat } = *crown;
    let (c, r) = masses[which];
    let (low, high) = leaf_colors(hue);
    // One mass is a little fresher or older than the next.
    let own = vec3(1.0, 1.0, 1.0) + vec3(0.09, 0.03, -0.05) * rng.range(-1.0, 1.0);
    let normal = |d: Vec3, p: Vec3| (d + (p - mid).normalize_or(Vec3::Y) * 0.8 + Vec3::Y * 0.35).normalize();
    let color = |d: Vec3, p: Vec3| low.lerp(high, 0.1 + 0.9 * smooth(-0.75, 0.95, (p.y - mid.y) / reach + d.y * 0.42)) * own;
    core(g, if share < 1.0 || r < 0.7 { [6, 3] } else { [8, 5] }, |d| {
        let p = c + d * r * CORE * squat;
        (p, normal(d, p), color(d, p) * 0.74)
    });
    let count = ((16.0 + r * r * 14.0) * share).max(7.0) as usize;
    for k in 0..count {
        // Even all around: a spiral from top to bottom.
        let (y, a) = (1.0 - 2.0 * (k as f32 + rng.unit()) / count as f32, k as f32 * 2.39996 + rng.range(-0.35, 0.35));
        let flat = (1.0 - y * y).max(0.0).sqrt();
        let d = vec3(a.cos() * flat, y, a.sin() * flat);
        // Loose sprays stick out and let the sky through.
        let (out, size) = if k % 3 == 0 { (rng.range(0.96, 1.2), rng.range(0.22, 0.34)) } else { (rng.range(0.7, 0.96), rng.range(0.34, 0.47)) };
        let p = c + d * r * out * squat;
        let (n, tint) = ((normal(d, p) + rng.dir() * 0.22).normalize(), color(d, p) * rng.range(0.9, 1.08));
        let spin = rng.unit();
        let leaf = Cluster { at: p, n, size: (r.sqrt() * size * share.powf(-0.4)).min(0.98), spin, cell: kind.cell(rng.unit()) };
        let buried = masses.iter().any(|(q, s)| ((p - *q) / squat).length() < s * CORE);
        if !buried && p.y > floor {
            leaf.draw(g, tint);
        }
    }
}

/// The tree at the end of the wadi. Three smaller sprays grow out around the main branch. Their overlap is shaded as a single bough.
pub fn crown(g: &mut Buf, at: Vec3, r: f32, hue: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let start = rng.unit() * TAU;
    let mut masses = [(at, r * 0.79); 4];
    for (i, p) in masses[1..].iter_mut().enumerate() {
        let (s, c) = (start + i as f32 * 2.09 + rng.range(-0.35, 0.35)).sin_cos();
        let lift = if i == 1 { rng.range(0.24, 0.42) } else { rng.range(-0.28, 0.07) };
        *p = (at + vec3(c * 0.67, lift, s * 0.67) * r, r * rng.range(0.43, 0.62));
    }
    let c = Crown { masses: &masses, floor: f32::MIN, mid: at, reach: r * 1.38, hue, share: 0.6, kind: species(hue, seed), squat: SQUAT };
    for k in 0..masses.len() {
        canopy(g, &c, k, &mut rng);
    }
}

/// Closed low ball. `at` gives position, normal and colour for a direction.
fn core(g: &mut Buf, [sides, rows]: [u32; 2], at: impl Fn(Vec3) -> (Vec3, Vec3, Vec3)) {
    let base = g.verts.len() as u32;
    for (j, i) in (0..=rows).flat_map(|j| (0..=sides).map(move |i| (j, i))) {
        let ((sb, cb), (sa, ca)) = ((j as f32 / rows as f32 * std::f32::consts::PI).sin_cos(), (i as f32 / sides as f32 * TAU).sin_cos());
        let (p, n, c) = at(vec3(ca * sb, -cb, sa * sb));
        // Beyond the sheet: part of a crown, see `mesh.wgsl`.
        g.vert(p, n, leaves::CLOSED.map(|v| v + 1.0), c, LEAF_WIND);
    }
    for (j, i) in (0..rows).flat_map(|j| (0..sides).map(move |i| (j, i))) {
        let q = base + j * (sides + 1) + i;
        if j > 0 {
            g.idx.extend([q, q + sides + 1, q + 1]);
        }
        if j + 1 < rows {
            g.idx.extend([q + 1, q + sides + 1, q + sides + 2]);
        }
    }
}

const LEAF_WIND: f32 = 0.35;
/// Cards on top of a crown stand up when they turn to the viewer. They are stored this share of their size higher, and the shader takes
/// it off again, so that the birds find their perch on top of the leaves and not between them.
pub(super) const RISE: f32 = 0.4;
/// Square card with a cluster of leaves.
struct Cluster {
    at: Vec3,
    /// Of the crown at this place, and of the card before the shader turns it to the viewer.
    n: Vec3,
    /// Half the side, in metres.
    size: f32,
    /// Turns around `n`.
    spin: f32,
    /// Cell of the sheet.
    cell: usize,
}
impl Cluster {
    /// The shader needs the middle of the card at each corner. It finds it from the normal and from `uv`: the whole part, less 2, is the
    /// corner in the cells of the sheet, and the rest is half of `size` and `spin`. See `turn_card` in `mesh.wgsl`.
    fn draw(&self, g: &mut Buf, color: Vec3) {
        let (x, y) = self.n.any_orthonormal_pair();
        let turn = Vec2::from_angle(self.spin * TAU) * self.size;
        let at = self.at + Vec3::Y * (RISE * self.size * self.n.y.max(0.0));
        let [a, b, c, d] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v): (f32, f32)| {
            let k = turn.rotate(vec2(u, v) * 2.0 - 1.0);
            let cell = vec2((self.cell % leaves::GRID) as f32, (self.cell / leaves::GRID) as f32);
            let uv = Vec2::splat(2.0) + cell * 2.0 + vec2(u, v) + vec2(self.size * 0.5, self.spin).min(Vec2::splat(0.999));
            g.vert(at + x * k.x + y * k.y, self.n, uv.to_array(), color, LEAF_WIND)
        });
        g.idx.extend([a, b, c, a, c, d]);
    }
}

/// 0 = green, 1 = golden, 2 = blossom; down to -1 the dark green of conifers.
fn leaf_colors(hue: f32) -> (Vec3, Vec3) {
    const SET: [(Vec3, Vec3); 4] = [
        (vec3(0.08, 0.26, 0.27), vec3(0.34, 0.56, 0.35)),
        (vec3(0.18, 0.44, 0.34), vec3(0.66, 0.84, 0.36)),
        (vec3(0.74, 0.46, 0.24), vec3(1.0, 0.83, 0.4)),
        (vec3(0.66, 0.4, 0.62), vec3(1.0, 0.82, 0.86)),
    ];
    let hue = hue.clamp(-1.0, 1.999) + 1.0;
    let (k, t) = (hue as usize, hue.fract());
    (SET[k].0.lerp(SET[k + 1].0, t), SET[k].1.lerp(SET[k + 1].1, t))
}

// ---------- Shrubs and herbs ----------
/// Shrub of several stems, about `r` wide. Some are in flower.
pub fn bush(b: &mut Builder, at: Vec3, r: f32, hue: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let roll = hash(seed as i32, 9, 31);
    let mut masses = vec![(at + Vec3::Y * r * 0.5, r * 0.72)];
    let turn = rng.range(0.0, TAU);
    for k in 0..4 {
        let a = turn + (k as f32 + rng.range(-0.3, 0.3)) / 4.0 * TAU;
        masses.push((at + vec3(a.cos(), rng.range(0.18, 0.85), a.sin()) * r * vec3(0.66, 1.0, 0.66), r * rng.range(0.3, 0.5)));
    }
    let kind = species(hue, seed);
    let g = b.buf(Mat::Leaf, at);
    for k in 0..masses.len() {
        let c = Crown { masses: &masses, floor: at.y + r * 0.08, mid: at, reach: r * 1.3, hue, share: 1.0, kind, squat: SQUAT };
        canopy(g, &c, k, &mut rng);
    }
    if roll > 0.45 || hue > 1.35 {
        const PETALS: [Vec3; 5] = [vec3(0.97, 0.95, 1.0), vec3(0.96, 0.56, 0.68), vec3(0.62, 0.56, 0.96), vec3(1.0, 0.74, 0.4), vec3(0.9, 0.36, 0.42)];
        let petals = PETALS[(roll * 53.0) as usize % 5];
        for (c, s) in &masses {
            for _ in 0..(2.0 + s * 5.0) as usize {
                let d = (rng.dir() + Vec3::Y * 0.5).normalize();
                let n = (d + Vec3::Y * 0.3).normalize();
                Cluster { at: *c + d * *s * 1.02 * SQUAT, n, size: 0.17 + 0.08 * rng.unit(), spin: rng.unit(), cell: Leafage::Umbel.cell(rng.unit()) }.draw(g, petals * rng.range(0.92, 1.06));
            }
        }
    }
}

/// Long leaf that rises from `root`, arches over and hangs, painted with a whole cell of the sheet.
struct Arch {
    root: Vec3,
    out: Vec3,
    long: f32,
    /// Slope at the root, and how much of it is lost along the way.
    rise: f32,
    droop: f32,
    wide: f32,
    /// How far its halves fold up along the middle.
    fold: f32,
}
fn arching_leaf(g: &mut Buf, a: &Arch, rows: usize, cell: usize, [low, high]: [Vec3; 2]) {
    let side = Vec3::Y.cross(a.out);
    let spine = |t: f32| a.root + a.out * a.long * t * (1.0 - 0.16 * t) + Vec3::Y * a.long * (a.rise * t - a.droop * t * t);
    let ids: Vec<[u32; 3]> = (0..=rows)
        .map(|k| {
            let t = k as f32 / rows as f32;
            let (p, along) = (spine(t), (spine(t + 0.05) - spine(t - 0.05)).normalize());
            let up = along.cross(side).normalize() * if along.cross(side).y < 0.0 { -1.0 } else { 1.0 };
            let c = low.lerp(high, t);
            [-1.0, 0.0, 1.0].map(|s: f32| {
                let n = (up - side * s * a.fold).normalize();
                g.vert(p + side * s * a.wide + up * s.abs() * a.fold * a.wide, n, in_cell(cell, [0.5 + 0.5 * s, t]), c, t * 0.55)
            })
        })
        .collect();
    for w in ids.windows(2) {
        for s in 0..2 {
            g.idx.extend([w[0][s], w[0][s + 1], w[1][s + 1], w[0][s], w[1][s + 1], w[1][s]]);
        }
    }
}

/// Fern: a shuttlecock of fronds, `r` wide.
pub fn fern(b: &mut Builder, at: Vec3, r: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let g = b.buf(Mat::Leaf, at);
    let n = 9 + (rng.unit() * 4.0) as usize;
    for k in 0..n {
        let inner = k % 3 == 0;
        let out = yaw_dir((k as f32 + rng.range(-0.3, 0.3)) / n as f32 * TAU);
        let long = r * rng.range(0.85, 1.2);
        let (rise, droop) = if inner { (rng.range(1.2, 1.5), 0.85) } else { (rng.range(0.7, 1.0), rng.range(0.75, 0.95)) };
        let green = vec3(0.2, 0.44, 0.26).lerp(vec3(0.3, 0.5, 0.2), rng.unit());
        let a = Arch { root: at + out * 0.04 * r, out, long, rise, droop, wide: long * rng.range(0.2, 0.27), fold: 0.28 };
        arching_leaf(g, &a, 5, leaves::FROND, [green, vec3(0.62, 0.82, 0.36) * rng.range(0.9, 1.05)]);
    }
}

/// Broad smooth leaves around a heart, as by a shady pool. Every now and then one of them carries a flower.
pub fn broad_herb(b: &mut Builder, at: Vec3, r: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let g = b.buf(Mat::Leaf, at);
    for k in 0..11 {
        let out = yaw_dir(k as f32 * 2.39996 + rng.range(-0.3, 0.3));
        let young = k as f32 / 11.0;
        let long = r * rng.range(0.8, 1.1) * (1.0 - 0.3 * young);
        let a = Arch { root: at + out * 0.05 * r, out, long, rise: 0.55 + 1.3 * young, droop: 0.72, wide: long * 0.27, fold: 0.34 };
        arching_leaf(g, &a, 4, leaves::BROAD, [vec3(0.16, 0.42, 0.28), vec3(0.52, 0.78, 0.4) * rng.range(0.9, 1.08)]);
    }
}

/// Irises and rushes at the edge of the water.
pub fn irises(b: &mut Builder, at: Vec3, h: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let g = b.buf(Mat::Leaf, at);
    for k in 0..4 {
        let x = yaw_dir(k as f32 * 0.79 + rng.range(-0.2, 0.2));
        let (w, tall, foot) = (h * 0.62, h * rng.range(0.85, 1.1), at + rng.dir().with_y(0.0) * h * 0.12);
        let n = (Vec3::Y * 1.4 + Vec3::Y.cross(x)).normalize();
        let c = |t: f32| vec3(0.2, 0.44, 0.34).lerp(vec3(0.62, 0.8, 0.44), t);
        let ids = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t): (f32, f32)| g.vert(foot + x * s * w * (0.9 + 0.1 * t) + Vec3::Y * tall * t, n, in_cell(leaves::SWORDS, [0.5 + 0.5 * s, t]), c(t), 0.7 * t));
        g.idx.extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
    }
    for _ in 0..4 {
        let p = at + rng.dir().with_y(0.0) * h * 0.4 + Vec3::Y * h * rng.range(0.8, 1.05);
        Cluster { at: p, n: (Vec3::Y + rng.dir() * 0.4).normalize(), size: 0.1 + 0.04 * rng.unit(), spin: rng.unit(), cell: Leafage::Blossom.cell(rng.unit()) }.draw(g, vec3(0.62, 0.5, 0.98) * rng.range(0.9, 1.1));
    }
}

/// Strands of ivy and wisteria that hang from an edge and swing in the wind. `flowers` mixes blossom among the leaves.
pub fn curtain(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3, len: f32, flowers: bool, seed: u32) {
    let mut rng = Rng::new(seed);
    let side = (c - a).normalize_or(Vec3::X);
    let wide = (c - a).length();
    let g = b.buf(Mat::Leaf, (a + c) * 0.5);
    // Two layers: long thin ones behind, short full ones in front of them.
    for (gap, reach, out, w0) in [(0.3, 1.0, 0.04, 0.2), (0.24, 0.62, 0.13, 0.27)] {
        let n = (wide / gap) as usize + 1;
        for k in 0..n {
            let top = a.lerp(c, ((k as f32 + rng.unit()) / n as f32).min(1.0)) + normal * (out + rng.range(0.0, 0.07)) + Vec3::Y * 0.06;
            // Neighbours hang about equally deep: the edge of the curtain swings instead of fraying.
            let swell = 0.62 + 0.38 * ((k as f32 * gap * 1.9) + seed as f32).sin();
            let long = len * reach * swell.max(0.22) * rng.range(0.72, 1.0);
            let bloom = flowers && rng.unit() < 0.42;
            let (low, high) = if bloom { (vec3(0.74, 0.62, 1.0), vec3(0.98, 0.86, 1.0)) } else { (vec3(0.72, 0.9, 0.42), vec3(0.34, 0.6, 0.34)) };
            let w = w0 * rng.range(0.85, 1.2);
            let x = (side + normal * rng.range(-0.5, 0.5)).normalize();
            let n = (normal + Vec3::Y * 0.5).normalize();
            let rows = (long / 0.8).ceil().clamp(1.0, 5.0) as usize;
            let tone = rng.range(0.9, 1.1);
            let ids: Vec<[u32; 2]> = (0..=rows)
                .map(|r| {
                    let t = r as f32 / rows as f32;
                    let p = top - Vec3::Y * long * t + normal * 0.05 * (t * 5.0 + k as f32).sin();
                    [-1.0, 1.0].map(|s: f32| g.vert(p + x * s * w, n, in_cell(leaves::STRAND, [0.5 + 0.5 * s, t]), high.lerp(low, t) * tone, 0.5 * t))
                })
                .collect();
            for w in ids.windows(2) {
                g.idx.extend([w[0][0], w[0][1], w[1][1], w[0][0], w[1][1], w[1][0]]);
            }
        }
    }
    // Leaves that creep over the edge hide where the strands begin.
    for _ in 0..(wide * 7.0) as usize {
        let at = a.lerp(c, rng.unit()) + normal * rng.range(-0.1, 0.18) + Vec3::Y * rng.range(-0.28, 0.12);
        let tint = vec3(0.34, 0.6, 0.34).lerp(vec3(0.66, 0.86, 0.42), rng.unit());
        Cluster { at, n: (normal + Vec3::Y * 0.7 + rng.dir() * 0.5).normalize(), size: rng.range(0.2, 0.34), spin: rng.unit(), cell: Leafage::Oval.cell(rng.unit()) }.draw(g, tint);
    }
}

/// Maps the texture coordinates that were given to `verts` from 0 to 1 onto one leaf of the sheet without holes inside.
pub fn smooth_leaf(verts: &mut [crate::types::Vertex]) {
    verts.iter_mut().for_each(|v| v.uv = leaves::CLOSED);
}

// ---------- Wildflowers ----------
/// Colour of the middle of every flower: the butterflies find them by it.
const HEART: Vec3 = vec3(1.0, 0.8, 0.35);

/// One flower with its stem and a pair of leaves. Kinds: ox-eye daisy, poppy, sage, cosmos, cornflower and yarrow.
pub(super) fn flower(g: &mut Buf, kind: usize, rng: &mut Rng) {
    let at = scatter(rng, TUFT * 0.72);
    let h = rng.range(0.4, 0.68) * [1.0, 1.05, 0.95, 1.2, 1.0, 1.1][kind % 6];
    let lean = vec3(rng.range(-0.1, 0.1), 0.0, rng.range(-0.1, 0.1));
    let head = at + lean + Vec3::Y * h;
    let green = vec3(0.36, 0.6, 0.3);
    let turn = rng.range(0.0, TAU);
    let s = yaw_dir(turn) * 0.009;
    let stem = [(at - s, 0.0), (at + s, 0.0), (head, 0.9)].map(|(p, w)| g.vert(p, Vec3::Y, [0.0; 2], green, w));
    g.tri(stem[0], stem[1], stem[2]);
    for k in 0..2 {
        // Leaves on the stem, folded out to either side.
        let t = 0.18 + 0.2 * k as f32;
        let d = yaw_dir(turn + 1.3 + 2.7 * k as f32);
        let p = at + lean * t + Vec3::Y * h * t;
        let long = 0.17 - 0.05 * k as f32;
        let across = Vec3::Y.cross(d) * 0.022;
        let n = (Vec3::Y + d * 0.3).normalize();
        let leaf = [(p, 0.3), (p + d * long * 0.55 + across + Vec3::Y * 0.05, 0.4), (p + d * long + Vec3::Y * 0.03, 0.45), (p + d * long * 0.55 - across + Vec3::Y * 0.05, 0.4)].map(|(p, w)| g.vert(p, n, [0.0; 2], green * 1.12, w));
        g.idx.extend([leaf[0], leaf[1], leaf[2], leaf[0], leaf[2], leaf[3]]);
    }
    let up = (Vec3::Y + lean * 2.5 + rng.dir().with_y(0.0) * 0.25).normalize();
    let x = up.any_orthonormal_vector();
    let y = up.cross(x);
    let dir = |a: f32| x * a.cos() + y * a.sin();
    let heart = g.vert(head + up * 0.016, up, [0.0; 2], HEART, 0.9);
    let tone = rng.range(0.92, 1.06);
    // (petals, length, half of their width as an angle, lift of the tips, colours at the base and the tip)
    let (n, long, wide, lift, base, tip) = match kind % 6 {
        0 => (9, 0.075, 0.30, 0.10, vec3(1.0, 0.96, 0.84), vec3(1.0, 1.0, 0.98)),
        1 => (5, 0.082, 0.66, 0.62, vec3(0.55, 0.12, 0.1), vec3(1.0, 0.36, 0.2)),
        3 => (8, 0.088, 0.36, 0.2, vec3(0.86, 0.36, 0.6), vec3(1.0, 0.72, 0.86)),
        4 => (9, 0.062, 0.34, 0.42, vec3(0.28, 0.26, 0.78), vec3(0.5, 0.62, 1.0)),
        2 => {
            // Whorls of small lips up the stalk.
            for k in 0..7 {
                let t = k as f32 / 7.0;
                let p = head - Vec3::Y * (0.24 * (1.0 - t) - 0.02);
                let r = 0.034 * (1.15 - 0.75 * t);
                let c = vec3(0.46, 0.34, 0.86).lerp(vec3(0.76, 0.6, 1.0), t) * tone;
                let ring = [0.0, 2.1, 4.2].map(|a| g.vert(p + yaw_dir(turn + a + k as f32) * r, (yaw_dir(turn + a) + Vec3::Y * 0.6).normalize(), [0.0; 2], c, 0.85));
                let peak = g.vert(p + Vec3::Y * 0.052, Vec3::Y, [0.0; 2], c * 1.08, 0.9);
                for i in 0..3 {
                    g.tri(ring[i], ring[(i + 1) % 3], peak);
                }
            }
            return;
        }
        _ => {
            // A flat plate of tiny heads.
            for k in 0..7 {
                let d = if k == 0 { Vec3::ZERO } else { dir(turn + k as f32 * 1.047) * 0.058 };
                let c = vec3(1.0, 0.8, 0.3).lerp(vec3(1.0, 0.92, 0.6), rng.unit()) * tone;
                let p = head + d + up * (0.02 - 0.2 * d.length());
                let hex = [0, 1, 2, 3, 4].map(|i| g.vert(p + dir(i as f32 * 1.2566) * 0.03, up, [0.0; 2], c, 0.9));
                g.idx.extend([hex[0], hex[1], hex[2], hex[0], hex[2], hex[3], hex[0], hex[3], hex[4]]);
            }
            return;
        }
    };
    for k in 0..n {
        let a = turn + k as f32 / n as f32 * TAU;
        let long = long * rng.range(0.92, 1.08);
        let at = |a: f32, r: f32| head + dir(a) * long * r + up * long * lift * r * r;
        let nrm = (up + dir(a) * 0.3).normalize();
        let l = g.vert(at(a - wide, 0.72), nrm, [0.0; 2], base.lerp(tip, 0.75) * tone, 0.9);
        let m = g.vert(at(a, 1.06), nrm, [0.0; 2], tip * tone, 0.9);
        let r = g.vert(at(a + wide, 0.72), nrm, [0.0; 2], base.lerp(tip, 0.6) * tone, 0.9);
        g.idx.extend([heart, r, m, heart, m, l]);
    }
}
