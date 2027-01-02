//! What has taken root along the rims of the courts since the astronomers left. Everything looks for a place of its own: off the way,
//! away from whatever moves or is used, and never where a bridge or a stair arrives.
use super::*;
use crate::world::level::build::Shape;

/// Metres from the middle of a court to the middle of each of its eight sides.
const APOTHEM: f32 = ridge::COURT_RADIUS;

pub(super) struct Taken {
    boxes: Vec<(Vec3, Vec3, Quat)>,
    meshes: Vec<Aabb>,
    spots: Vec<Vec3>,
    ways: Vec<(Vec3, Vec3)>,
    /// Jars, tools and the like.
    wares: Vec<Vec3>,
    /// Middle of the pool below a waterfall, and how far it reaches.
    pools: Vec<(Vec3, f32)>,
}

impl Taken {
    pub(super) fn of(b: &Builder, p: Vec3) -> Self {
        let l = &b.level;
        let mut t = Self { boxes: vec![], meshes: vec![], spots: vec![], ways: vec![], wares: vec![], pools: vec![] };
        for c in &l.colliders {
            match &c.shape {
                Shape::Box { center, half, rot } => {
                    if center.distance(p) < half.length() + 20. {
                        t.boxes.push((*center, *half, *rot));
                    }
                }
                Shape::Mesh { verts, .. } => {
                    let mut a = Aabb::EMPTY;
                    verts.iter().for_each(|v| a.grow(*v));
                    let middle = (a.lo + a.hi) * 0.5;
                    // The court itself does not count.
                    if (middle - p).with_y(0.).length() > 1. || a.hi.x - a.lo.x < 20. {
                        t.meshes.push(a);
                    }
                }
            }
        }
        t.spots.extend(l.usables.iter().map(|u| u.pos));
        t.spots.extend(l.spawns.iter().map(|s| s.pos));
        t.spots.extend(l.items.iter().map(|i| i.pos));
        t.spots.extend(l.checkpoints.iter().map(|c| c.pos));
        t.pools.extend(l.waterfalls.iter().map(|w| (w.top + w.out * w.reach * 1.5 - Y * w.drop, w.width * 0.5 + 1.9)).filter(|w| w.0.distance(p) < 20.));
        t.wares.extend(l.breakables.iter().map(|w| w.pos).chain(l.loose.iter().map(|w| w.pos)).filter(|w| w.distance(p) < 20.));
        t.spots.retain(|s| s.distance(p) < 20.);
        t.ways = l.route.iter().map(|r| (r.from, r.to)).filter(|(a, c)| (*a + (*c - *a) * ((p - *a).dot(*c - *a) / (*c - *a).length_squared().max(0.01)).clamp(0., 1.)).distance(p) < 20.).collect();
        t
    }
    /// Something solid within `gap` of a point.
    fn hit(&self, q: Vec3, gap: f32) -> bool {
        self.boxes.iter().any(|(c, h, rot)| (rot.inverse() * (q - *c)).abs().cmple(*h + gap).all()) || self.meshes.iter().any(|a| (q.clamp(a.lo, a.hi) - q).length() < gap)
    }
    pub(super) fn free(&self, q: Vec3, gap: f32, way: f32) -> bool {
        let aside = self.ways.iter().all(|(a, c)| {
            let d = *c - *a;
            let k = ((q - *a).dot(d) / d.length_squared().max(0.01)).clamp(0., 1.);
            (*a + d * k).distance(q) > way
        });
        aside && self.spots.iter().all(|s| (*s - q).with_y((s.y - q.y) * 0.4).length() > way + 0.4) && !self.hit(q + Y * 0.9, gap) && !self.hit(q + Y * 1.9, gap * 0.6)
    }
    /// Room for something small that stands on the floor at `q`, clear of walls and basins.
    pub(super) fn bare(&self, q: Vec3) -> bool {
        !self.hit(q + Y * 0.42, 0.34) && self.pools.iter().all(|(c, r)| (*c - q).with_y((c.y - q.y) * 0.4).length() > *r)
    }
    fn hides(&self, q: Vec3, gap: f32) -> bool {
        self.wares.iter().any(|w| (*w - q).with_y((w.y - q.y) * 0.4).length() < gap)
    }
    /// Nothing leads on from the rim here.
    fn brink(&self, q: Vec3, out: Vec3) -> bool {
        [0.5, 1.3].iter().all(|k| [-0.25, 0.5].iter().all(|y| !self.hit(q + out * *k + Y * *y, 0.3)))
    }
}

pub(super) fn build(b: &mut Builder) {
    for (n, p) in [A, J, B, K, C, L, D, M, E, N, F, O, G, H].into_iter().enumerate() {
        b.area = Area::Highlands;
        let taken = Taken::of(b, p);
        let n = n as i32;
        // The lower courts are damp and shady, the upper ones dry and sunny.
        let damp = p.y < 30.;
        for side in 0..8 {
            let a = side as f32 * PI * 0.25;
            let out = vec3(a.sin(), 0., a.cos());
            let along = Y.cross(out);
            let wide = APOTHEM * (PI / 8.).tan();
            for k in 0..6 {
                let u = (k as f32 + 0.5) / 6. * 2. - 1.;
                let h = |s| terrain::hash(n * 64 + side * 8 + k, s, 871);
                let rim = p + out * APOTHEM + along * u * wide;
                if !taken.brink(rim, out) {
                    continue;
                }
                let seed = (n * 64 + side * 8 + k) as u32;
                // Strands over the edge, in runs of a few metres.
                let run = terrain::hash(n * 8 + side, k / 3, 872);
                if run > 0.3 {
                    let half = along * (wide / 6. + 0.06);
                    terrain::curtain(b, rim - half + out * 0.1 - Y * 0.03, rim + half + out * 0.1 - Y * 0.03, out, 1.4 + 2.6 * run * (0.6 + 0.4 * h(1)), run > 0.72, 2000 + seed);
                }
                let at = rim - out * (0.55 + 0.5 * h(2)) + along * (h(3) - 0.5) * 0.9;
                if !taken.free(at, 0.45, 2.1) || taken.hides(at, 0.8) {
                    continue;
                }
                // Drifts of one kind, with gaps between them.
                let drift = terrain::hash(n * 8 + side, k / 2, 873);
                match (drift * 6.) as i32 {
                    0 => {}
                    1 if damp => terrain::fern(b, at, 0.6 + 0.4 * h(4), seed),
                    1 | 2 => terrain::bush(b, at, 0.45 + 0.35 * h(4), h(5), seed),
                    3 if damp => terrain::broad_herb(b, at, 0.55 + 0.3 * h(4), seed),
                    3 => terrain::irises(b, at, 0.65 + 0.3 * h(4), seed),
                    _ => {
                        terrain::bush(b, at - out * 0.1, 0.4 + 0.25 * h(4), 0.1 + 0.2 * drift, seed);
                        if damp { terrain::fern(b, at - out * 0.5 + along * 0.6, 0.5, seed + 7) } else { terrain::irises(b, at - out * 0.5 + along * 0.55, 0.6, seed + 7) }
                    }
                }
            }
            // Cypresses in tubs stand in the corners.
            let corner = p + yaw_dir(a + PI / 8.) * (APOTHEM - 0.45);
            if terrain::hash(n, side, 874) > 0.42 && taken.free(corner, 1.7, 2.5) && !taken.hides(corner, 1.) && taken.brink(corner, yaw_dir(a + PI / 8.)) {
                tub(b, corner, 4.4 + 2.2 * terrain::hash(n, side, 875), (n * 8 + side) as u32);
            }
        }
    }
}

fn tub(b: &mut Builder, p: Vec3, h: f32, seed: u32) {
    b.solid_at(Mat::Stone, Frame3::yaw(p + Y * 0.34, seed as f32), vec3(0.46, 0.36, 0.46));
    b.buf(Mat::Marble, p).lathe(Frame3::at(p), &[(0.5, 0.), (0.62, 0.5), (0.72, 0.62), (0.72, 0.76), (0.56, 0.76), (0.54, 0.66), (0., 0.68)], 12, false);
    ring(b, p + Y * 0.56, X, Z, 0.68, 0.035, Mat::Gold);
    terrain::cypress(b, p + Y * 0.6, h, 1., 1800 + seed);
    b.hull(p + vec3(-0.14, 0.6, -0.14), p + vec3(0.14, 0.6 + h * 0.86, 0.14), Surface::Wood);
    terrain::irises(b, p + Y * 0.62, 0.4, 1900 + seed);
}
