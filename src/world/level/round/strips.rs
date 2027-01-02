//! Curves put together from separate flat faces: the stones of arches, the round tops of doors and windows, and drums with facets.
use super::*;

/// Corners of a face made by `Buf::quad`.
type Face = [u32; 4];

impl Work<'_> {
    fn face(&self, t: usize) -> Option<Face> {
        let (p, q) = (self.tri(t)?, self.tri(t + 1)?);
        let i = p[0];
        let whole = p == [i, i + 1, i + 2] && q == [i, i + 2, i + 3] || p == [i, i + 2, i + 1] && q == [i, i + 3, i + 2];
        whole.then_some([i, i + 1, i + 2, i + 3])
    }
    /// Like `Buf::quad`, but between two edges that are cut into pieces: `line` gives the two ends at every cut.
    fn ribbon(&mut self, line: Vec<[Point; 2]>) {
        let (a, b) = (line[0], line[line.len() - 1]);
        let n = (b[0].pos - a[0].pos).cross(a[1].pos - a[0].pos);
        let mid = line[line.len() / 2][0].normal;
        let rows = [0, 1].map(|k| line.iter().map(|p| p[k]).collect::<Vec<_>>());
        self.sheet(&rows, n.dot(mid) < 0.0);
    }

    /// One stone of `Buf::arch`: six faces, of which four follow the curve.
    pub(super) fn voussoir(&mut self, t: usize) -> Option<usize> {
        let faces: Vec<Face> = (0..6).map_while(|k| self.face(t + k * 2)).collect();
        let [front, back, top, bottom, ..] = faces[..] else { return None };
        if faces.len() < 6 || faces.windows(2).any(|f| f[0][0] + 4 != f[1][0]) {
            return None;
        }
        let p = |i: u32| self.pos(i);
        let one = |a: u32, b: u32| same(p(a), p(b));
        let [a0, b0, b1, a1] = front;
        let linked = one(top[0], a1) && one(top[1], b1) && one(bottom[0], a0) && one(bottom[1], b0) && one(top[2], back[2]) && one(bottom[3], back[0]);
        let (da, db) = (p(a1) - p(a0), p(b1) - p(b0));
        let alike = (da.length() - db.length()).abs() < 2e-3 * da.length();
        let angle = da.angle_between(db);
        if !linked || !alike || !(0.03..1.2).contains(&angle) {
            return None;
        }
        let half = angle * 0.5;
        // The inner edge is the shorter one: with the other order the wedge would be a keyhole.
        let (inner, outer) = (p(a0).distance(p(b0)), p(a1).distance(p(b1)));
        let centred = (outer - inner - 2.0 * half.sin() * da.length()).abs() < 5e-3 * outer.max(0.2);
        if !centred || outer / (2.0 * half.sin()) > 400.0 {
            return None;
        }
        let radius = outer / (2.0 * half.sin());
        let pieces = ((self.detail.around(radius) as f32 * angle / TAU).ceil() as usize).max(2);
        let sag = radius * (1.0 - half.cos());
        if sag > ARCH {
            self.keep(t, 12);
            return Some(12);
        }
        // Places on the circle between two corners, and how far the way from the middle has turned there.
        let turn = |k: usize| half * (2.0 * k as f32 / pieces as f32 - 1.0);
        let out = (da + db).normalize();
        let bent = |a: Point, b: Point, k: usize| {
            let (side, x) = (b.pos - a.pos, turn(k));
            let along = side.normalize_or_zero();
            let r = side.length() / (2.0 * half.sin());
            let pos = if k == 0 { a.pos } else if k == pieces { b.pos } else { (a.pos + b.pos) * 0.5 + along * (r * x.sin()) + out * (r * (x.cos() - half.cos())) };
            Point { pos, ..a.mix(b, k as f32 / pieces as f32) }
        };
        for f in [front, back] {
            let [a0, b0, b1, a1] = f.map(|i| self.point(i));
            self.ribbon((0..=pieces).map(|k| [bent(a0, b0, k), bent(a1, b1, k)]).collect());
        }
        for (f, side) in [(top, 1.0), (bottom, -1.0)] {
            let [a, b, c, d] = f.map(|i| self.point(i));
            let along = (b.pos - a.pos).normalize_or_zero();
            let normal = |k: usize| (out * turn(k).cos() + along * turn(k).sin()) * side;
            let line = (0..=pieces).map(|k| [Point { normal: normal(k), ..bent(a, b, k) }, Point { normal: normal(k), ..bent(d, c, k) }]);
            let line: Vec<_> = line.collect();
            self.ribbon(line);
        }
        self.keep(t + 8, 4);
        Some(12)
    }

    /// Flat faces side by side whose edges lie on a circle: the head of a doorway, and the wall above it.
    pub(super) fn facets(&mut self, t: usize) -> Option<usize> {
        let first = self.face(t)?;
        let mut faces = vec![first];
        while let Some(f) = self.face(t + faces.len() * 2) {
            let last = faces[faces.len() - 1];
            if !same(self.pos(last[1]), self.pos(f[0])) || !same(self.pos(last[2]), self.pos(f[3])) {
                break;
            }
            faces.push(f);
        }
        let mut done = 0;
        while done < faces.len() {
            let (skip, run, h) = match self.round_run(&faces[done..]) {
                Some(found) => found,
                None => (faces.len() - done, 0, 0.0),
            };
            self.keep(t + done * 2, skip * 2);
            done += skip;
            if run > 0 {
                let whole = faces[done..done + run].to_vec();
                if !self.round_off(&whole, h) {
                    self.keep(t + done * 2, run * 2);
                }
                done += run;
            }
        }
        Some(faces.len() * 2)
    }

    /// The first run of faces on a circle: how many come before it, how many belong to it and their angle.
    fn round_run(&self, faces: &[Face]) -> Option<(usize, usize, f32)> {
        const LEAST: usize = 4;
        let edge = |low: bool| {
            let mut line: Vec<Vec3> = faces.iter().map(|f| self.pos(f[if low { 0 } else { 3 }])).collect();
            let last = faces[faces.len() - 1];
            line.push(self.pos(last[if low { 1 } else { 2 }]));
            line
        };
        let (a, b) = (edge(true), edge(false));
        for s in 0..(faces.len() + 1).saturating_sub(LEAST) {
            for line in [&a, &b] {
                let side = |k: usize| line[k + 1] - line[k];
                let h = side(s).angle_between(side(s + 1));
                if !(0.035..0.56).contains(&h) {
                    continue;
                }
                // Both edges have to keep to the same rhythm.
                let fits = |line: &Vec<Vec3>, k: usize| {
                    let miss = line[k + 3] - line[k] - (line[k + 2] - line[k + 1]) * (1.0 + 2.0 * h.cos());
                    miss.length() < 0.02 * (line[k + 2].distance(line[k + 1])).max(side(s).length())
                };
                let mut n = 2;
                while s + n < faces.len() && fits(&a, s + n - 2) && fits(&b, s + n - 2) {
                    n += 1;
                }
                if n >= LEAST {
                    return Some((s, n, h));
                }
            }
        }
        None
    }

    fn round_off(&mut self, faces: &[Face], h: f32) -> bool {
        let n = faces.len();
        let longest = faces.iter().map(|f| self.pos(f[0]).distance(self.pos(f[1])).max(self.pos(f[3]).distance(self.pos(f[2])))).fold(0.0, f32::max);
        let radius = longest * 0.5 / (h * 0.5).sin();
        let sides = (self.detail.around(radius) as f32 * n as f32 * h / TAU).ceil() as usize;
        if sides as f32 <= n as f32 * 1.12 || radius * (1.0 - (h * 0.5).cos()) > OUT * 1.5 {
            return false;
        }
        let normal = |k: usize| Vec3::from(self.src.verts[faces[k][0] as usize].normal);
        let flat = (1..n).all(|k| normal(k).dot(normal(0)) > 0.9999);
        // Where two faces meet, halfway between their normals.
        let between = |k: usize| match k {
            _ if flat => normal(0),
            0 => (normal(0) * 2.0 - (normal(0) + normal(1)).normalize_or_zero() * (h * 0.5).cos()).normalize_or(normal(0)),
            k if k == n => (normal(n - 1) * 2.0 - (normal(n - 2) + normal(n - 1)).normalize_or_zero() * (h * 0.5).cos()).normalize_or(normal(n - 1)),
            k => (normal(k - 1) + normal(k)).normalize_or(normal(k)),
        };
        let knot = |k: usize, far: bool| {
            let i = match (k < n, far) {
                (true, false) => faces[k][0],
                (true, true) => faces[k][3],
                (false, false) => faces[n - 1][1],
                (false, true) => faces[n - 1][2],
            };
            self.pos(i)
        };
        let place = |x: f32, far: bool| {
            let i = (x as usize).min(n - 1);
            let t = x - i as f32;
            let past = |k: usize, t: f32| arc(knot(k - 1, far), knot(k, far), knot(k + 1, far), h, t * h);
            let pos = match (i > 0, i + 2 <= n) {
                (true, true) => past(i, t).lerp(past(i + 1, t - 1.0), t),
                (true, false) => past(i, t),
                _ => past(i + 1, t - 1.0),
            };
            let (a, b) = if far { (faces[i][3], faces[i][2]) } else { (faces[i][0], faces[i][1]) };
            Point { pos, normal: between(i).lerp(between(i + 1), t), ..self.point(a).mix(self.point(b), t) }
        };
        let line: Vec<[Point; 2]> = (0..=sides).map(|j| j as f32 * n as f32 / sides as f32).map(|x| [place(x, false), place(x, true)]).collect();
        self.ribbon(line);
        true
    }
}
