//! The gorge that holds the first chapter: one stretch of ground from the first meadow to the back of the temple, with slopes that close it on
//! both sides. Wherever there is something to jump over, there is a shallow pool below with a bank to walk out of it: a missed jump costs a
//! few steps, never a life.
use super::{
    build::{Area, Builder, Mat},
    shapes::Buf,
};
use crate::{
    types::*,
    world::{
        physics::Surface,
        terrain::{self, fbm, hash, noise, smooth},
    },
};
use glam::Vec3Swizzles;
use std::collections::BTreeMap;

/// Height of the bed under the main way: (z, y). Pools are the dips between two banks.
const BED: [(f32, f32); 27] = [
    (-90.0, 0.0),
    (18.0, 0.0),
    (25.0, -1.3),
    (35.5, -1.3),
    (40.5, 0.5),
    (50.4, 0.5),
    (54.0, 7.4),
    (76.6, 7.4),
    (81.0, 5.7),
    (89.9, 5.7),
    (90.7, 8.0),
    (99.8, 8.0),
    (103.6, 14.85),
    (113.2, 14.85),
    (117.0, 12.9),
    (122.7, 12.9),
    (123.4, 14.85),
    (130.8, 14.85),
    (133.8, 13.3),
    (136.6, 13.3),
    (140.2, 15.25),
    (146.0, 15.25),
    (152.0, 17.65),
    (330.0, 17.65),
    (372.0, 22.0),
    (430.0, 24.0),
    (560.0, 24.0),
];
/// Pools at the sides: middle, half size, how deep.
const POOLS: [(Vec2, Vec2, f32); 2] = [(vec2(33.4, 175.0), vec2(6.6, 8.6), 2.0), (vec2(-40.6, 187.0), vec2(13.4, 8.2), 2.0)];
/// Where there is water: from, to, level.
const WATER: [(Vec2, Vec2, f32); 6] = [
    (vec2(-26.0, 19.0), vec2(26.0, 41.0), -0.95),
    (vec2(2.0, 77.0), vec2(22.0, 90.4), 6.05),
    (vec2(-10.0, 113.4), vec2(14.0, 123.3), 13.25),
    (vec2(-10.0, 131.0), vec2(14.0, 140.0), 13.65),
    (vec2(26.0, 165.0), vec2(41.0, 185.0), 16.25),
    (vec2(-55.0, 177.0), vec2(-26.0, 197.0), 16.65),
];
/// The open ground: pairs of round places and everything between them.
const OPEN: [(Vec3, Vec3); 18] = [
    // (x, z, radius) of both ends.
    (vec3(0.0, -9.0, 12.5), vec3(1.0, 8.0, 14.0)),
    (vec3(1.0, 8.0, 12.5), vec3(0.0, 45.0, 10.2)),
    (vec3(0.0, 45.0, 10.2), vec3(0.0, 56.0, 9.2)),
    (vec3(-1.0, 62.0, 10.8), vec3(8.5, 67.0, 10.8)),
    (vec3(8.0, 65.0, 6.0), vec3(21.0, 64.0, 4.0)),
    (vec3(8.6, 72.0, 6.6), vec3(9.6, 97.0, 5.4)),
    (vec3(9.6, 97.0, 5.4), vec3(8.0, 107.0, 7.2)),
    (vec3(8.0, 107.0, 7.2), vec3(2.3, 108.0, 7.0)),
    (vec3(2.0, 108.0, 7.0), vec3(1.4, 145.0, 7.0)),
    (vec3(1.0, 145.0, 7.0), vec3(0.0, 154.0, 10.0)),
    (vec3(0.0, 154.0, 10.0), vec3(0.0, 167.0, 15.0)),
    (vec3(0.0, 167.0, 15.0), vec3(0.0, 177.0, 27.5)),
    (vec3(18.0, 175.0, 11.0), vec3(47.5, 175.0, 11.5)),
    (vec3(-18.0, 187.0, 10.0), vec3(-60.0, 187.0, 11.0)),
    (vec3(0.0, 177.0, 27.5), vec3(0.0, 205.0, 29.0)),
    (vec3(0.0, 205.0, 29.0), vec3(0.0, 372.0, 29.0)),
    (vec3(0.0, 367.0, 26.0), vec3(0.0, 404.0, 26.0)),
    (vec3(0.0, 404.0, 26.0), vec3(0.0, 442.0, 18.0)),
];
/// Falls that feed the pools: where to look for the cliff, towards where it lies, how high it is and how wide the water.
const FALLS: [(Vec2, Vec2, f32, f32); 5] = [
    (vec2(0.0, 30.0), Vec2::NEG_X, 15.0, 4.5),
    (vec2(9.0, 84.5), Vec2::X, 13.0, 3.6),
    (vec2(2.0, 119.5), Vec2::NEG_X, 14.0, 3.8),
    (vec2(33.4, 175.0), Vec2::Y, 15.0, 5.0),
    (vec2(-40.6, 187.0), Vec2::Y, 16.0, 5.5),
];

/// Metres beyond the open ground, negative on it.
fn beyond(p: Vec2) -> f32 {
    let d = OPEN.iter().fold(f32::MAX, |m, (a, b)| {
        let (pa, pb) = (vec2(a.x, a.y), vec2(b.x, b.y));
        let d = pb - pa;
        let t = ((p - pa).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        m.min((p - pa - d * t).length() - (a.z + (b.z - a.z) * t))
    });
    // Spurs of rock on both sides of the temple end the clearing.
    let spur = if p.x.abs() > 19.5 { (p.y - 202.0).min((244.0 - p.y) / 3.0).min(6.0) } else { d };
    d.max(spur) + noise(vec3(p.x, 3.0, p.y) * 0.16) * 1.1
}
fn bed(p: Vec2) -> f32 {
    let k = BED.partition_point(|b| b.0 <= p.y).clamp(1, BED.len() - 1);
    let (a, b) = (BED[k - 1], BED[k]);
    let mut y = a.1 + (b.1 - a.1) * ((p.y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    for (c, half, deep) in POOLS {
        y -= deep * (1.0 - smooth(0.5, 1.0, ((p - c) / half).length()));
    }
    y
}
/// How much of a sheer cliff the slope is here: behind the falls.
fn sheer(p: Vec2) -> f32 {
    FALLS.iter().fold(0.0f32, |m, (from, dir, _, w)| {
        let d = p - *from;
        let (along, across) = (d.dot(*dir), d.perp_dot(*dir).abs());
        if along > 0.0 && along < 40.0 { m.max(1.0 - smooth(w * 0.8, w * 1.7, across)) } else { m }
    })
}
/// Slope at the side: a rock face where somebody could try to climb, milder and wooded above.
fn rise(p: Vec2, d: f32) -> f32 {
    if d <= 0.0 {
        return 0.0;
    }
    let s = sheer(p);
    let foot = d.min(5.5) * (3.7 + 2.4 * s);
    let foot = foot.min(5.5 * (2.1 + 0.9 * s));
    let up = (d - 5.5).max(0.0);
    let bumps = fbm(vec3(p.x, 11.0, p.y) * 0.035) * smooth(6.0, 30.0, d) * 16.0 + noise(vec3(p.x, 17.0, p.y) * 0.22) * smooth(3.0, 9.0, d) * 1.6;
    foot + 17.0 * (1.0 - (-up / 26.0).exp()) + up.min(90.0) * 0.16 + bumps
}

pub struct Land<'a> {
    /// Lawns of the level, which lie on this ground like carpets.
    lawns: &'a [terrain::Island],
}
impl Land<'_> {
    pub fn height(&self, p: Vec2) -> f32 {
        let d = beyond(p);
        let mut y = bed(p);
        for l in self.lawns.iter().filter(|l| l.discs.iter().any(|(c, r)| p.distance(c.xz()) < r + 24.0)) {
            // Just below the lawns, so that the step at their rim is one she does not notice. In the pools the bed goes its own way.
            let k = 1.0 - smooth(0.0, 2.2, l.sdf(p));
            if k > 0.0 {
                y += (l.height(p) - 0.3 - y) * k;
            }
        }
        y + rise(p, d)
    }
    fn covered(&self, p: Vec2) -> bool {
        self.lawns.iter().any(|l| l.sdf(p) < -2.4) || (p.x.abs() < 21.0 && (207.0..386.0).contains(&p.y))
    }
}

/// Lines of the grid: fine where she walks, coarse in the distance.
fn lines(spans: &[(f32, f32, f32)]) -> Vec<f32> {
    let mut out = vec![spans[0].0];
    for (a, b, step) in spans {
        let n = ((b - a) / step).round().max(1.0) as i32;
        out.extend((1..=n).map(|k| a + (b - a) * k as f32 / n as f32));
    }
    out
}

pub fn build(b: &mut Builder) {
    let lawns = std::mem::take(&mut b.lawns);
    let land = Land { lawns: &lawns };
    let xs = lines(&[(-150.0, -75.0, 9.0), (-75.0, -30.0, 2.5), (-30.0, 30.0, 1.25), (30.0, 65.0, 2.5), (65.0, 150.0, 9.0)]);
    let zs = lines(&[(-100.0, -26.0, 7.0), (-26.0, 206.0, 1.25), (206.0, 450.0, 5.0), (450.0, 560.0, 10.0)]);
    let at = |i: usize, j: usize| vec2(xs[i], zs[j]);
    let heights: Vec<f32> = (0..zs.len()).flat_map(|j| (0..xs.len()).map(move |i| (i, j))).map(|(i, j)| land.height(at(i, j))).collect();
    let point = |i: usize, j: usize| {
        let p = at(i, j);
        // The slopes are rocks, not a sheet: their corners wander a little. What lies within reach stays put.
        let loose = smooth(4.0, 8.0, beyond(p)) * 0.7;
        let q = vec3(p.x, 0.0, p.y) * 0.9;
        vec3(p.x + noise(q) * loose, heights[j * xs.len() + i], p.y + noise(q + Vec3::splat(5.0)) * loose)
    };
    let mut parts: BTreeMap<(Area, Mat), Buf> = BTreeMap::new();
    // Dry ground and what lies under water sound differently.
    let mut hulls = [Buf::default(), Buf::default(), Buf::default()];
    for j in 0..zs.len() - 1 {
        for i in 0..xs.len() - 1 {
            let mid = (at(i, j) + at(i + 1, j + 1)) * 0.5;
            if [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)].iter().all(|p| land.covered(*p)) {
                continue;
            }
            let far = beyond(mid);
            let area = if far > 3.0 || mid.y > 206.0 {
                Area::Vista
            } else if mid.y > 154.0 {
                Area::Clearing
            } else {
                Area::Cliffs
            };
            let q = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)];
            // Along the shorter diagonal, which follows the banks better.
            let tris = if (q[0].y - q[2].y).abs() <= (q[1].y - q[3].y).abs() { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
            for t in tris {
                let p = t.map(|k| q[k]);
                let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
                let mat = if n.y > 0.74 { Mat::Ground } else { Mat::Rock };
                let g = parts.entry((area, mat)).or_insert_with(|| Buf { uv_scale: if mat == Mat::Ground { 9.0 } else { 7.0 }, ..Default::default() });
                let ids = p.map(|v| {
                    let c = if mat == Mat::Ground { terrain::sward(v.xz()) } else { terrain::strata(v) };
                    // Pale sand towards the water and moss on the shoulders of the rock.
                    let wet = shore(v);
                    let c = c.lerp(vec3(0.84, 0.78, 0.62), wet * 0.85);
                    let c = if mat == Mat::Rock { c.lerp(vec3(0.68, 0.84, 0.5), smooth(0.45, 0.74, n.y) * 0.6) } else { c };
                    let uv = if mat == Mat::Ground { [v.x / 9.0, v.z / 9.0] } else { super::shapes::box_uv(v, n, 7.0) };
                    g.vert(v, soft(&land, v.xz(), n, far), uv, c, 0.0)
                });
                g.tri(ids[0], ids[1], ids[2]);
                if far < 12.0 && mid.y < 212.0 && mid.y > -30.0 {
                    let wet = level_at(mid).is_some_and(|w| p.iter().all(|v| v.y < w + 0.05));
                    let h = &mut hulls[if wet { 2 } else { (mat == Mat::Rock) as usize }];
                    let ids = p.map(|v| h.vert(v, n, [0.0; 2], Vec3::ONE, 0.0));
                    h.tri(ids[0], ids[1], ids[2]);
                }
            }
        }
    }
    for (h, s) in hulls.iter().zip([Surface::Grass, Surface::Stone, Surface::Water]) {
        let col = b.mesh_hull(h, s);
        b.level.slopes.push(col);
    }
    for ((area, mat), g) in parts {
        b.area = area;
        terrain::split_into_cells(b, mat, &g);
    }
    water(b, &land);
    falls(b, &land);
    woods(b, &land);
    grass(b, &land);
    terrain::pave_over(b);
    b.area = Area::Vista;
    for (k, (x, z, r, h)) in [
        (-150.0, 40.0, 26.0, 88.0),
        (-168.0, 150.0, 32.0, 110.0),
        (-150.0, 290.0, 28.0, 120.0),
        (-120.0, 470.0, 34.0, 130.0),
        (0.0, 590.0, 40.0, 140.0),
        (130.0, 480.0, 34.0, 128.0),
        (160.0, 330.0, 30.0, 116.0),
        (170.0, 190.0, 34.0, 112.0),
        (150.0, 60.0, 26.0, 90.0),
        (70.0, -130.0, 28.0, 76.0),
        (-70.0, -130.0, 28.0, 82.0),
    ]
    .into_iter()
    .enumerate()
    {
        terrain::peak(b, vec3(x, 0.0, z), r, h, 700 + k as i32);
    }
}

/// Normal of the ground, with the facets of the rock still in it where it is steep.
fn soft(land: &Land, p: Vec2, facet: Vec3, far: f32) -> Vec3 {
    if far > 40.0 {
        return facet;
    }
    let e = 0.9;
    let h = |x: f32, z: f32| land.height(p + vec2(x, z));
    let n = vec3(h(-e, 0.0) - h(e, 0.0), 2.0 * e, h(0.0, -e) - h(0.0, e)).normalize();
    n.lerp(facet, smooth(0.95, 0.6, facet.y) * 0.6).normalize_or(facet)
}
fn level_at(p: Vec2) -> Option<f32> {
    WATER.iter().find(|(lo, hi, _)| p.cmpge(*lo).all() && p.cmple(*hi).all()).map(|w| w.2)
}
fn shore(v: Vec3) -> f32 {
    level_at(v.xz()).map_or(0.0, |w| 1.0 - smooth(0.1, 0.75, v.y - w))
}

fn water(b: &mut Builder, land: &Land) {
    for (lo, hi, y) in WATER {
        b.area = if lo.y > 154.0 { Area::Clearing } else { Area::Cliffs };
        const STEP: f32 = 1.0;
        let (nx, nz) = (((hi.x - lo.x) / STEP) as i32, ((hi.y - lo.y) / STEP) as i32);
        let mut g = Buf::default();
        for (i, j) in (0..nz).flat_map(|j| (0..nx).map(move |i| (i, j))) {
            let c = lo + vec2(i as f32 + 0.5, j as f32 + 0.5) * STEP;
            let under = [(0.0, 0.0), (0.9, 0.0), (-0.9, 0.0), (0.0, 0.9), (0.0, -0.9)].iter().any(|(x, z)| land.height(c + vec2(*x, *z)) < y);
            if under {
                let p = |x: f32, z: f32| vec3(c.x + x * STEP, y, c.y + z * STEP);
                let q = [p(-0.5, 0.5), p(0.5, 0.5), p(0.5, -0.5), p(-0.5, -0.5)];
                g.quad(q, Vec3::Y, q.map(|p| [y - land.height(p.xz()), 0.0]), [1.0; 4]);
            }
        }
        let mid = (lo + hi) * 0.5;
        b.buf(Mat::Water, vec3(mid.x, y, mid.y)).append(&g, Mat4::IDENTITY);
    }
}

fn falls(b: &mut Builder, land: &Land) {
    for (from, dir, up, w) in FALLS {
        b.area = if from.y > 154.0 { Area::Clearing } else { Area::Cliffs };
        let floor = level_at(from).unwrap_or(bed(from));
        let (mut p, mut bank) = (from, from);
        for _ in 0..200 {
            let y = land.height(p);
            if y >= floor + up { break }
            if y < floor - 0.08 { bank = p }
            p += dir * 0.25;
        }
        let at = vec3(p.x, floor + up + 0.2, p.y) + vec3(dir.x, 0.0, dir.y) * 0.4;
        // Clear the slope and touch down inside the pool, where a running
        // character can pass through the visible sheet and catch the spray.
        let reach = at.xz().distance(bank) + 0.9;
        terrain::waterfall(b, at, -vec3(dir.x, 0.0, dir.y), w, up + 0.2, reach);
    }
}

/// Trees on the slopes, closer together the nearer they are.
fn woods(b: &mut Builder, land: &Land) {
    b.area = Area::Vista;
    let mut n = 0;
    for (j, i) in (-9..50).flat_map(|j| (-14..15).map(move |i| (j, i))) {
        let h = |s: i32| hash(i, j, s);
        let p = vec2(i as f32 + h(1) * 0.8, j as f32 + h(2) * 0.8) * 9.0;
        let d = beyond(p);
        if !(7.5..52.0).contains(&d) || sheer(p) > 0.1 || h(3) < 0.2 + d * 0.0085 {
            continue;
        }
        let y = land.height(p);
        let steep = (land.height(p + Vec2::X) - y).abs().max((land.height(p + Vec2::Y) - y).abs());
        if steep > 1.4 {
            continue;
        }
        let hue = if h(4) < 0.16 { 1.9 } else { h(5) * 0.35 };
        terrain::far_tree(b, vec3(p.x, y - 0.2, p.y), 2.6 + h(6) * 1.6, 1.9 + h(7) * 1.3, hue, if d < 20.0 { 0.34 } else { 0.18 }, 9000 + n);
        n += 1;
    }
}

/// Grass on the banks between the lawns.
fn grass(b: &mut Builder, land: &Land) {
    b.area = Area::Cliffs;
    let mut spots = vec![];
    for (j, i) in (-24..208).flat_map(|j| (-70..60).map(move |i| (j, i))) {
        let h = |s: i32| hash(i, j, 50 + s);
        let p = vec2(i as f32 + h(1) * 0.9, j as f32 + h(2) * 0.9);
        let y = land.height(p);
        let open = beyond(p) < 1.5 && land.lawns.iter().all(|l| l.sdf(p) > -0.3) && level_at(p).is_none_or(|w| y > w + 0.45);
        if !open || h(3) < 0.12 {
            continue;
        }
        let n = vec3(land.height(p - Vec2::X * 0.5) - land.height(p + Vec2::X * 0.5), 1.0, land.height(p - Vec2::Y * 0.5) - land.height(p + Vec2::Y * 0.5));
        if n.normalize().y > 0.76 {
            spots.push((vec3(p.x, y, p.y), n.normalize()));
        }
    }
    terrain::sow(b, &spots);
}
