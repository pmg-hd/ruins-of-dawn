//! Sheets of quads between rows of corners: lathes, tubes, trunks, balls, bowls. Finds them, and sweeps them again on round sections.
use super::*;

/// Rows of corners of equal length. Each span is a strip between two of them.
struct Grid {
    rows: Vec<Vec<u32>>,
    spans: Vec<(usize, usize)>,
    flip: bool,
    triangles: usize,
    /// Made by `lathe`: every strip has corners of its own.
    turned: bool,
}

/// How the corners of the rows follow each other.
#[derive(Clone, Copy, Debug)]
enum Section {
    /// On a circle or an ellipse, this angle apart.
    Arc { h: f32, closed: bool },
    /// Any other closed line: a trunk with furrows, a hull.
    Loop,
    /// The shaft of a column: ridge, groove, ridge, groove.
    Flutes,
}

struct Strip {
    a: Vec<u32>,
    b: Vec<u32>,
    step: [u32; 2],
    flip: bool,
    triangles: usize,
}

impl Work<'_> {
    /// Two triangles that share the diagonal of a cell of a grid: its lowest corner, the way to its two neighbours, and whether the first
    /// triangle runs from the nearer one to the farther one.
    fn cell(&self, t: usize) -> Option<([u32; 3], bool)> {
        let (p, q) = (self.tri(t)?, self.tri(t + 1)?);
        let apex = |a: [u32; 3], b: [u32; 3]| a.into_iter().find(|i| !b.contains(i));
        let (x, y) = (apex(p, q)?, apex(q, p)?);
        let mut s = [p[0], p[1], p[2], y];
        s.sort();
        let diagonal = [x.min(y), x.max(y)];
        let fits = s[0] < s[1] && s[1] < s[2] && s[2] < s[3] && s[0] + s[3] == s[1] + s[2];
        if !fits || diagonal != [s[0], s[3]] && diagonal != [s[1], s[2]] {
            return None;
        }
        let place = |i: u32| match i {
            i if i == s[0] => Vec2::ZERO,
            i if i == s[1] => Vec2::X,
            i if i == s[2] => Vec2::Y,
            _ => Vec2::ONE,
        };
        let turn = (place(p[1]) - place(p[0])).perp_dot(place(p[2]) - place(p[0]));
        Some(([s[0], s[1] - s[0], s[2] - s[0]], turn > 0.0))
    }

    fn strip(&self, t: usize) -> Option<Strip> {
        let ([first, d1, d2], ahead) = self.cell(t)?;
        let next = self.cell(t + 2)?.0;
        let along = next[0].checked_sub(first).filter(|s| *s == d1 || *s == d2)?;
        let across = d1 + d2 - along;
        let mut n = 1;
        while self.cell(t + n * 2).is_some_and(|(c, _)| c == [first + n as u32 * along, d1, d2]) {
            n += 1;
        }
        let mut a: Vec<u32> = (0..=n as u32).map(|k| first + k * along).collect();
        // Some close the ring without corners of their own.
        if let (Some(p), Some(q)) = (self.tri(t + n * 2), self.tri(t + n * 2 + 1)) {
            let wanted = [first, first + across, a[n], a[n] + across];
            if p.iter().chain(&q).all(|i| wanted.contains(i)) && wanted.iter().all(|i| p.contains(i) || q.contains(i)) {
                a.push(first);
                n += 1;
            }
        }
        let b = a.iter().map(|i| i + across).collect();
        (n >= 3).then_some(Strip { a, b, step: [along, across], flip: ahead != (along == d1), triangles: n * 2 })
    }

    fn find_grid(&self, t: usize) -> Option<Grid> {
        let Strip { a, b, step, flip, triangles } = self.strip(t)?;
        let n = a.len();
        let mut g = Grid { rows: vec![a, b], spans: vec![(0, 1)], flip, triangles, turned: false };
        while let Some(s) = self.strip(t + g.triangles).filter(|s| s.a.len() == n && s.step == step && s.flip == flip) {
            let last = g.rows.len() - 1;
            if s.a == g.rows[last] {
                g.spans.push((last, last + 1));
            } else if s.a.iter().zip(&g.rows[last]).all(|(i, j)| same(self.pos(*i), self.pos(*j))) {
                g.rows.push(s.a);
                g.spans.push((last + 1, last + 2));
            } else {
                break;
            }
            g.rows.push(s.b);
            g.triangles += s.triangles;
        }
        g.turned = step == [2, 1];
        Some(g)
    }

    pub(super) fn grid(&mut self, t: usize) -> Option<usize> {
        let mut g = self.find_grid(t)?;
        let mut section = self.section(&g.rows);
        if section.is_none() && g.spans.len() + 1 == g.rows.len() && g.rows.len() > 3 {
            // Made column by column.
            let turned: Vec<Vec<u32>> = (0..g.rows[0].len()).map(|c| g.rows.iter().map(|r| r[c]).collect()).collect();
            section = self.section(&turned);
            if section.is_some() {
                g.spans = (1..turned.len()).map(|k| (k - 1, k)).collect();
                (g.rows, g.flip) = (turned, !g.flip);
            }
        }
        let sides = g.rows[0].len() - 1;
        let meant = if g.turned { 7 } else { 5 };
        match section.filter(|s| sides >= meant || matches!(s, Section::Arc { closed: false, .. })) {
            Some(s) => self.sweep(t, &g, s),
            None => self.keep(t, g.triangles),
        }
        Some(g.triangles)
    }

    #[cfg(test)]
    pub(super) fn measure(&self, t: usize) -> Option<(f32, usize, bool)> {
        let g = self.find_grid(t)?;
        Some((g.rows.iter().map(|r| self.middle(r).1).fold(0.0, f32::max), g.rows[0].len() - 1, g.turned))
    }

    /// Whether the piece that starts at triangle `t` is something to stand on.
    #[cfg(test)]
    pub(super) fn stands(&self, t: usize) -> bool {
        self.find_grid(t).is_some_and(|g| self.walkable(&g, g.rows.iter().map(|r| self.middle(r).1).fold(0.0, f32::max)))
    }

    fn middle(&self, row: &[u32]) -> (Vec3, f32) {
        let own = &row[1..];
        let c = own.iter().map(|i| self.pos(*i)).sum::<Vec3>() / own.len() as f32;
        (c, own.iter().map(|i| self.pos(*i).distance(c)).fold(0.0, f32::max))
    }

    fn section(&self, rows: &[Vec<u32>]) -> Option<Section> {
        let n = rows[0].len() - 1;
        let widest = rows.iter().map(|r| self.middle(r).1).fold(0.0, f32::max);
        let real: Vec<&Vec<u32>> = rows.iter().filter(|r| self.middle(r).1 > widest * 1e-3).collect();
        if widest < 1e-4 || real.is_empty() {
            return None;
        }
        let p = |r: &[u32], k: usize| self.pos(r[k]);
        // How far the corner after next is from where the circle through the last three would have it.
        let regular = |h: f32, closed: bool| {
            let k = 1.0 + 2.0 * h.cos();
            real.iter().all(|r| {
                let size = self.middle(r).1;
                // A slope that hardly bends is not a piece of a huge circle because it is nearly one.
                let least = if closed { 0.012 } else { p(r, 0).distance(p(r, 1)) * h * 0.1 };
                let steps = if closed { n } else { n - 2 };
                (0..steps).all(|i| {
                    let q = |j: usize| p(r, if closed { (i + j) % n } else { i + j });
                    (q(3) - q(0) - (q(2) - q(1)) * k).length() < (size * 0.02).min(0.012).min(least)
                })
            })
        };
        let closed = real.iter().all(|r| p(r, 0).distance(p(r, n)) < self.middle(r).1 * 2e-3);
        if closed {
            let h = TAU / n as f32;
            if n >= 4 && regular(h, true) {
                return Some(Section::Arc { h, closed });
            }
            return self.uneven(&real, n);
        }
        if n < 3 {
            return None;
        }
        // The first row that bends tells the angle, all have to agree.
        let h = real.iter().find_map(|r| {
            let q = [0, 1, 2, 3].map(|k| p(r, k));
            let side = q[2] - q[1];
            let c = ((q[3] - q[0]).dot(side) / side.length_squared().max(1e-12) - 1.0) * 0.5;
            (c > 0.55 && c < 0.9985).then(|| c.acos())
        })?;
        regular(h, false).then_some(Section::Arc { h, closed })
    }

    /// Closed lines that are no circles.
    fn uneven(&self, rows: &[&Vec<u32>], n: usize) -> Option<Section> {
        let radii = |r: &Vec<u32>| {
            let c = self.middle(r).0;
            (0..n).map(|k| self.pos(r[k]).distance(c)).collect::<Vec<_>>()
        };
        if n >= 12 && n.is_multiple_of(2) {
            let zigzag = |r: &&Vec<u32>, least: f32| {
                let d = radii(r);
                (0..n).step_by(2).all(|k| d[k + 1] < d[k] * least && d[k + 1] < d[(k + 2) % n] * least)
            };
            if rows.iter().all(|r| zigzag(r, 0.97)) {
                let shallow = rows.iter().all(|r| radii(r).chunks(2).all(|d| d[1] > d[0] * 0.8));
                // Anything deeper is a gear or a star.
                return (shallow && n >= 16).then_some(Section::Flutes);
            }
        }
        let gentle = rows.iter().all(|r| {
            let d = radii(r);
            let side = |k: usize| self.pos(r[(k + 1) % n]) - self.pos(r[k % n]);
            let round = d.iter().cloned().fold(f32::MAX, f32::min) > d.iter().cloned().fold(0.0, f32::max) * 0.55;
            round && (0..n).all(|k| side(k).angle_between(side(k + 1)) < 1.5)
        });
        (n >= 7 && gentle).then_some(Section::Loop)
    }

    fn sweep(&mut self, t: usize, g: &Grid, section: Section) {
        let n = g.rows[0].len() - 1;
        let rings: Vec<(Vec3, f32)> = g.rows.iter().map(|r| self.middle(r)).collect();
        let mut radius = rings.iter().map(|r| r.1).fold(0.0, f32::max);
        // How many sides, and by how much the whole has to shrink to stay with its collider.
        // What is too large to become a circle that way goes a part of the way.
        let (mut sides, mut shrink, mut share, mut cap) = (n, 0.0, 1.0, OUT);
        match section {
            Section::Arc { h, closed } => {
                if !closed {
                    let chord = |r: &Vec<u32>| self.pos(r[0]).distance(self.pos(r[1]));
                    radius = g.rows.iter().map(chord).fold(0.0, f32::max) * 0.5 / (h * 0.5).sin();
                }
                let want = (self.detail.around(radius) as f32 * if closed { 1.0 } else { n as f32 * h / TAU }).ceil() as usize;
                let sag = radius * (1.0 - (h * 0.5).cos());
                let stands = self.walkable(g, radius);
                let room = if !closed {
                    0.0
                } else if sag > OUT && self.free(g, n, radius) {
                    #[cfg(test)]
                    self.free.push(t);
                    cap = BULGE;
                    FREE
                } else if stands {
                    RIM
                } else {
                    BACK
                };
                share = ((OUT + room) / sag.max(1e-6)).min(1.0);
                if share < 0.35 {
                    share = 0.0;
                } else if want as f32 > n as f32 * 1.12 {
                    // The corners that are left must not be cut off on top of that.
                    sides = if share < 1.0 { want.next_multiple_of(n) } else { want };
                    shrink = (sag * share - OUT).max(0.0) / radius;
                }
                if stands && cap == OUT {
                    // A dome bulges both ways, and one adds to the other.
                    cap = (OUT * 1.2 - (sag * share).min(OUT)).clamp(OUT * 0.33, OUT);
                }
            }
            Section::Loop => {
                let sag = radius * (1.0 - (PI / n as f32).cos());
                if sag >= OUT && self.free(g, n, radius) {
                    #[cfg(test)]
                    self.free.push(t);
                    cap = BULGE;
                }
                let fits = sag < cap * 2.0;
                if cap == OUT && self.walkable(g, radius) {
                    cap = OUT * 0.55;
                }
                if fits {
                    sides = n * self.detail.around(radius).div_ceil(n).clamp(1, 4);
                }
            }
            Section::Flutes if radius > 0.1 => sides = n / 2 * self.detail.flute,
            Section::Flutes => {}
        }
        let phases = match section {
            Section::Arc { h, closed: true } if share > 0.0 && !g.turned => self.phases(g, &rings, h),
            _ => vec![0.0; g.rows.len()],
        };
        if phases.iter().any(|p| *p != 0.0) {
            if self.walkable(g, radius) && !self.free(g, n, radius) {
                // Without its twist it would be thicker than what she stands on.
                self.keep(t, g.triangles);
                return;
            }
            #[cfg(test)]
            self.wrung.push(t);
        }
        let mut rows: Vec<Vec<Point>> = match section {
            Section::Arc { h, closed } if share > 0.0 => {
                g.rows.iter().zip(&phases).map(|(r, phase)| (0..=sides).map(|j| self.on_arc(r, j as f32 * n as f32 / sides as f32, phase / h, h, closed, share)).collect()).collect()
            }
            Section::Loop if sides > n => g.rows.iter().map(|r| self.smooth_loop(r, sides / n, cap)).collect(),
            Section::Flutes if sides != n => g.rows.iter().map(|r| self.fluted(r, self.detail.flute)).collect(),
            _ => g.rows.iter().map(|r| r.iter().map(|i| self.point(*i)).collect()).collect(),
        };
        if !matches!(section, Section::Arc { closed: false, .. }) {
            for (row, (c, _)) in rows.iter_mut().zip(&rings) {
                let first = row[0];
                // No seam where the ring closes.
                if let Some(last) = row.last_mut() {
                    (last.pos, last.normal) = (first.pos, first.normal);
                }
                if shrink > 0.0 {
                    row.iter_mut().for_each(|p| p.pos = p.pos.lerp(*c, shrink));
                }
            }
        }
        let (corners, before) = (self.out.verts.len(), self.out.idx.len());
        for chain in self.chains(g) {
            self.bend(g, &rows[chain[0].0..=chain[chain.len() - 1].1], &rings[chain[0].0..=chain[chain.len() - 1].1], radius, cap);
        }
        if self.out.idx.len() - before <= g.triangles * 3 && sides == n {
            // Good enough as it was.
            self.out.idx.truncate(before);
            self.out.verts.truncate(corners);
            self.keep(t, g.triangles);
            return;
        }
        if sides != n {
            for (r, row) in g.rows.iter().zip(&rows) {
                self.rims.insert(key(self.pos(r[0])), row.iter().map(|p| p.pos).collect());
            }
        }
    }

    /// Whether nothing holds her there. Hills and courts with eight sides are meant to have them.
    fn free(&self, g: &Grid, n: usize, radius: f32) -> bool {
        let places = || {
            g.spans.iter().flat_map(|(a, b)| (0..n).map(move |k| (*a, *b, k))).map(|(a, b, k)| {
                [g.rows[a][k], g.rows[a][k + 1], g.rows[b][k], g.rows[b][k + 1]].map(|i| self.pos(i)).iter().sum::<Vec3>() * 0.25
            })
        };
        self.mat != Mat::Rock && !(n <= 8 && radius > 6.0) && self.solids.is_some_and(|s| !s.hold(places()))
    }

    /// Whether she could stand on it: a level part that is more than a narrow edge. Ropes and rails are too thin.
    fn walkable(&self, g: &Grid, radius: f32) -> bool {
        let n = g.rows[0].len() - 1;
        radius > 0.35 && g.spans.iter().any(|(a, b)| {
            (0..n).step_by((n / 4).max(1)).any(|c| {
                let (p, q, r) = (self.pos(g.rows[*a][c]), self.pos(g.rows[*b][c]), self.pos(g.rows[*a][c + 1]));
                let (s, normal) = (self.pos(g.rows[*b][c + 1]), self.src.verts[g.rows[*a][c] as usize].normal[1]);
                let face = (q - p).cross(r - p) + (r - s).cross(q - s);
                normal > 0.1 && face.normalize_or_zero().y.abs() > 0.7 && p.distance(q) > 0.3_f32.min(radius * 0.5)
            })
        })
    }

    /// A place on a row, `x` corners from its start. The section is turned by `phase` corners; its texture stays. `share` is how far it goes from
    /// the straight side to the circle.
    fn on_arc(&self, row: &[u32], x: f32, phase: f32, h: f32, closed: bool, share: f32) -> Point {
        let n = row.len() - 1;
        let cell = |x: f32| {
            let i = (x.floor().max(0.0) as usize).min(n - 1);
            (i, x - i as f32)
        };
        let blend = |x: f32| {
            let (i, t) = cell(x);
            self.point(row[i]).mix(self.point(row[i + 1]), t)
        };
        let flat = blend(x);
        let y = if phase == 0.0 { x } else { (x + phase).rem_euclid(n as f32) };
        let (i, t) = cell(y);
        let p = |k: isize| self.point(row[if closed { k.rem_euclid(n as isize) as usize } else { k as usize }]);
        let i = i as isize;
        let past = |k: isize, t: f32| {
            let (a, b, c) = (p(k - 1), p(k), p(k + 1));
            (arc(a.pos, b.pos, c.pos, h, t), arc(a.normal, b.normal, c.normal, h, t))
        };
        let (pos, normal) = match (closed || i > 0, closed || i + 2 <= n as isize) {
            (true, true) => {
                let (a, b) = (past(i, t * h), past(i + 1, (t - 1.0) * h));
                (a.0.lerp(b.0, t), a.1.lerp(b.1, t))
            }
            (true, false) => past(i, t * h),
            _ => past(i + 1, (t - 1.0) * h),
        };
        let side = blend(y);
        Point { pos: if share < 1.0 { side.pos.lerp(pos, share) } else { pos }, normal, uv: flat.uv, color: side.color }
    }

    /// Tubes choose the start of every ring anew. These turns bring neighbours back in line, so that no bend is wrung like a cloth.
    fn phases(&self, g: &Grid, rings: &[(Vec3, f32)], h: f32) -> Vec<f32> {
        let quarter = TAU / h * 0.25;
        let axes = |r: &Vec<u32>, c: Vec3| [0.0, quarter].map(|x| self.on_arc(r, x, 0.0, h, true, 1.0).pos - c);
        let mut out = vec![0.0; rings.len()];
        let mut last: Option<[Vec3; 2]> = None;
        for (k, (r, (c, size))) in g.rows.iter().zip(rings).enumerate() {
            if *size < 1e-4 {
                out[k] = if k > 0 { out[k - 1] } else { 0.0 };
                continue;
            }
            let own = axes(r, *c);
            if let Some([x, y]) = last {
                let (from, to) = (x.cross(y).normalize_or(Vec3::Y), own[0].cross(own[1]).normalize_or(Vec3::Y));
                let moved = Quat::from_rotation_arc(from, to) * x;
                let turn = (moved.dot(own[1]) / own[1].length_squared()).atan2(moved.dot(own[0]) / own[0].length_squared());
                out[k] = if turn.abs() < 0.05 { 0.0 } else { turn };
            }
            let (s, c) = out[k].sin_cos();
            last = Some([own[0] * c + own[1] * s, own[1] * c - own[0] * s]);
        }
        out
    }

    /// A closed line with `k` times the corners, curved like its neighbours.
    fn smooth_loop(&self, row: &[u32], k: usize, cap: f32) -> Vec<Point> {
        let n = row.len() - 1;
        let p: Vec<Vec3> = row[..n].iter().map(|i| self.pos(*i)).collect();
        let sharp = vec![false; n];
        let ways = ways(&p, &sharp, true, cap);
        (0..=n * k)
            .map(|j| {
                let (i, t) = ((j / k).min(n - 1), j as f32 / k as f32);
                let t = t - i as f32;
                let flat = self.point(row[i]).mix(self.point(row[i + 1]), t);
                Point { pos: if t == 0.0 { p[i] } else { curve(p[i], p[(i + 1) % n], ways[i], t) }, ..flat }
            })
            .collect()
    }

    /// Hollow flutes with an edge between them, where the rough version only zigzags.
    fn fluted(&self, row: &[u32], k: usize) -> Vec<Point> {
        let n = row.len() - 1;
        let (ridges, h) = (n / 2, TAU / n as f32 * 2.0);
        let c = self.middle(row).0;
        let corner = |i: usize| self.point(row[i % n]);
        (0..=ridges * k)
            .map(|j| {
                let (i, t) = ((j / k).min(ridges - 1), j as f32 / k as f32);
                let t = t - i as f32;
                let (before, a, groove, b, after) = (corner(i * 2 + n - 2), corner(i * 2), corner(i * 2 + 1), corner(i * 2 + 2), corner(i * 2 + 4));
                let on = |x: f32| arc(before.pos, a.pos, b.pos, h, x * h).lerp(arc(a.pos, b.pos, after.pos, h, (x - 1.0) * h), x);
                let deep = on(0.5).distance(c) - groove.pos.distance(c);
                let hollow = |x: f32| {
                    let p = on(x);
                    p - (p - c).normalize_or_zero() * deep * (1.0 - (x * 2.0 - 1.0).powi(2))
                };
                let normal = arc(before.normal, a.normal, b.normal, h, t * h);
                let side = hollow((t + 0.02).min(1.0)) - hollow((t - 0.02).max(0.0));
                // The edge itself looks straight out.
                let normal = if t < 0.01 || t > 0.99 { normal } else { (normal - side * (normal.dot(side) / side.length_squared())).normalize_or(normal) };
                let flat = self.point(row[i * 2]).mix(self.point(row[i * 2 + 2]), t);
                let shade = 1.0 - (t * 2.0 - 1.0).powi(2);
                Point { pos: hollow(t), normal, uv: flat.uv, color: flat.color.lerp(groove.color, shade) }
            })
            .collect()
    }

    /// Spans in a row that share their normals where they meet.
    fn chains(&self, g: &Grid) -> Vec<Vec<(usize, usize)>> {
        let mut out: Vec<Vec<(usize, usize)>> = vec![];
        for s in &g.spans {
            let smooth = |(_, b): &(usize, usize)| {
                let close = |(i, j): (&u32, &u32)| {
                    let n = |i: &u32| Vec3::from(self.src.verts[*i as usize].normal);
                    i == j || n(i).dot(n(j)) > 0.999
                };
                g.rows[*b].iter().zip(&g.rows[s.0]).all(close)
            };
            match out.last_mut() {
                Some(c) if smooth(&c[c.len() - 1]) => c.push(*s),
                _ => out.push(vec![*s]),
            }
        }
        out
    }

    /// Adds the sheet through `rows`, with more rows where it bends. Rows that lie on top of each other count once.
    fn bend(&mut self, g: &Grid, rows: &[Vec<Point>], rings: &[(Vec3, f32)], radius: f32, cap: f32) {
        let w = rows[0].len();
        let mut line: Vec<Vec<Point>> = vec![];
        let mut centres: Vec<(Vec3, f32)> = vec![];
        for (r, c) in rows.iter().zip(rings) {
            let double = line.last().is_some_and(|l| l.iter().zip(r).all(|(a, b)| same(a.pos, b.pos)));
            if !double {
                line.push(r.clone());
                centres.push(*c);
            }
        }
        let last = line.len() - 1;
        if last == 0 {
            return;
        }
        // A hoop: both ends lie in the same place, each square to its own first piece.
        let way: f32 = centres.windows(2).map(|c| c[0].0.distance(c[1].0)).sum();
        let thick = centres.iter().map(|c| c.1).fold(0.0, f32::max);
        let hoop = last >= 5 && !g.turned && way > thick * 4.0 && centres[0].1 > 0.0 && same(centres[0].0, centres[last].0);
        if hoop {
            let (ahead, behind) = ((centres[1].0 - centres[0].0).normalize_or_zero(), (centres[last].0 - centres[last - 1].0).normalize_or_zero());
            if let Some(tangent) = (ahead + behind).try_normalize() {
                for (k, way) in [(0, ahead), (last, behind)] {
                    let q = Quat::from_rotation_arc(way, tangent);
                    line[k].iter_mut().for_each(|p| (p.pos, p.normal) = (centres[k].0 + q * (p.pos - centres[k].0), q * p.normal));
                }
            }
        }
        let column = |c: usize| line.iter().map(|r| r[c].pos).collect::<Vec<Vec3>>();
        // Corners are corners all around.
        let mut sharp = vec![false; last + 1];
        for c in (0..w).step_by((w / 16).max(1)) {
            let p = column(c);
            for (k, q) in p.windows(3).enumerate() {
                sharp[k + 1] |= (q[1] - q[0]).angle_between(q[2] - q[1]) > 1.1;
            }
        }
        let cap = if hoop { cap.max(OUT * 2.0) } else { cap };
        let ways: Vec<Vec<[Vec3; 2]>> = (0..w).map(|c| {
            let mut p = column(c);
            if hoop {
                p.pop();
            }
            ways(&p, &sharp, hoop, cap)
        }).collect();
        let mut out: Vec<Vec<Point>> = vec![line[0].clone()];
        for k in 0..last {
            let (mut sag, mut turn) = (0.0f32, 0.0f32);
            for c in 0..w {
                let side = line[k + 1][c].pos - line[k][c].pos;
                if side.length_squared() > 1e-10 {
                    let [a, b] = ways[c][k].map(|v| v.angle_between(side));
                    sag = sag.max(side.length() * (a.tan() + b.tan()) * 0.125);
                    turn = turn.max(a + b);
                }
            }
            // A twisted side that is not rounded consists of two triangles, and more of them would fill the hollow between.
            let (a, b) = (&line[k], &line[k + 1]);
            let hollow = |c: usize| (a[c + 1].pos - a[c].pos).cross(b[c].pos - a[c].pos).normalize_or_zero().dot(b[c + 1].pos - a[c].pos).abs() * 0.25;
            if w == g.rows[0].len() && (0..w - 1).any(|c| hollow(c) > cap) {
                sag = 0.0;
            }
            // Nobody sees the corner in a shaft that only swells a little.
            let pieces = if sag < 5e-4 || turn < 0.08 { 1 } else { self.detail.along(sag, turn, radius) };
            for m in 1..pieces {
                let t = m as f32 / pieces as f32;
                out.push((0..w).map(|c| {
                    let (a, b) = (line[k][c], line[k + 1][c]);
                    Point { pos: curve(a.pos, b.pos, ways[c][k], t), ..a.mix(b, t) }
                }).collect());
            }
            out.push(line[k + 1].clone());
        }
        self.sheet(&out, g.flip);
    }

    /// The lid on the end of something that has just become rounder.
    pub(super) fn lid(&mut self, t: usize) -> Option<usize> {
        let (a, b) = (self.tri(t)?, self.tri(t + 1)?);
        let hub = a.into_iter().find(|i| b.contains(i) && a.iter().all(|j| j == i || *j > *i))?;
        let edge = |t: usize| {
            let f = self.tri(t)?;
            let k = f.iter().position(|i| *i == hub)?;
            let (x, y) = (f[(k + 1) % 3], f[(k + 2) % 3]);
            (x.abs_diff(y) == 1).then_some((x.min(y), x < y))
        };
        let (first, ahead) = edge(t)?;
        let mut n = 1;
        while edge(t + n) == Some((first + n as u32, ahead)) {
            n += 1;
        }
        if n < 5 || !same(self.pos(first), self.pos(first + n as u32)) {
            return None;
        }
        let Some(rim) = self.rims.get(&key(self.pos(first))).cloned() else {
            self.keep(t, n);
            return Some(n);
        };
        let base = self.out.verts.len() as u32;
        let (middle, sides) = (self.point(hub), rim.len() - 1);
        self.out.verts.push(middle.vertex());
        for (j, pos) in rim.iter().enumerate() {
            let x = j as f32 * n as f32 / sides as f32;
            let i = (x as usize).min(n - 1);
            let flat = self.point(first + i as u32).mix(self.point(first + i as u32 + 1), x - i as f32);
            self.out.verts.push(Point { pos: *pos, normal: middle.normal, ..flat }.vertex());
        }
        for i in base + 1..base + 1 + sides as u32 {
            self.out.idx.extend(if ahead { [base, i, i + 1] } else { [base, i + 1, i] });
        }
        Some(n)
    }
}

/// Directions in which a curve through `p` leaves one corner and reaches the next, for every side. Equal sides give a circle. A long side
/// next to a short one stays nearly straight. No side leaves its chord by more than about `cap`.
fn ways(p: &[Vec3], sharp: &[bool], closed: bool, cap: f32) -> Vec<[Vec3; 2]> {
    let n = p.len();
    let sides = if closed { n } else { n - 1 };
    let side = |k: usize| p[(k + 1) % n] - p[k % n];
    let dir: Vec<Vec3> = (0..sides).map(|k| side(k).normalize_or_zero()).collect();
    let len: Vec<f32> = (0..sides).map(|k| side(k).length()).collect();
    // The direction at the corner where side `j` ends and side `k` begins.
    let through = |j: usize, k: usize| {
        if sharp[k % n] || len[j] < 1e-5 || len[k] < 1e-5 {
            return None;
        }
        dir[j].lerp(dir[k], len[k] / (len[j] + len[k])).try_normalize()
    };
    // At a free end it goes on bending as it did before, if the last sides are alike.
    let mirrored = |own: usize, next: usize, far: Option<Vec3>| {
        let alike = len[own] > len[next] * 0.75 && len[own] < len[next] * 1.33;
        far.filter(|_| alike).map_or(dir[own], |f| dir[own] * (2.0 * dir[own].dot(f)) - f)
    };
    (0..sides)
        .map(|k| {
            let start = if closed { through((k + n - 1) % n, k) } else if k > 0 { through(k - 1, k) } else { None };
            let end = if closed { through(k, (k + 1) % n) } else if k + 1 < sides { through(k, k + 1) } else { None };
            let mut w = [start.unwrap_or(dir[k]), end.unwrap_or(dir[k])];
            if !closed && sides > 1 {
                if k == 0 {
                    w[0] = mirrored(0, 1, end);
                }
                if k + 1 == sides {
                    w[1] = mirrored(k, k - 1, start);
                }
            }
            let sag = w.iter().map(|v| v.angle_between(dir[k]).min(1.2).tan()).sum::<f32>() * len[k] * 0.125;
            if sag > cap { w.map(|v| dir[k].lerp(v, cap / sag).normalize_or(dir[k])) } else { w }
        })
        .collect()
}

/// Curve from `a` to `b` that starts and ends in the given directions; a piece of a circle if they fit one.
fn curve(a: Vec3, b: Vec3, [from, to]: [Vec3; 2], t: f32) -> Vec3 {
    let side = b - a;
    let len = side.length();
    let pull = |v: Vec3| {
        let c = (v.dot(side) / len.max(1e-6)).clamp(0.2, 1.0);
        // The square of the cosine of half the angle.
        v * (len * 2.0 / (1.0 + c))
    };
    let (t2, t3) = (t * t, t * t * t);
    a * (2.0 * t3 - 3.0 * t2 + 1.0) + pull(from) * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + pull(to) * (t3 - t2)
}
