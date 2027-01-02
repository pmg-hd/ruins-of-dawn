//! Rock that she climbs on: shelves that grow out of the wall of the sinkhole, steep banks beside a hollow way, trunks and roots.
//! What is drawn and what she touches is one mesh.
use super::*;
use std::sync::LazyLock;
use terrain::{hash, noise, smooth};

/// The part of the northern wall above which she climbs, column by column. Sampling it once is enough.
static WALL: LazyLock<Vec<Vec<Vec3>>> = LazyLock::new(|| (120..185).map(|k| (0..=land::ROWS).map(|r| land::cliff(k, r)).collect()).collect());

/// How far the northern wall reaches out at a place along it and a height: its z there.
pub(super) fn face(x: f32, y: f32) -> f32 {
    let at = |c: &Vec<Vec3>| {
        let r = c.windows(2).position(|w| w[1].y >= y).unwrap_or(c.len() - 2);
        c[r].lerp(c[r + 1], ((y - c[r].y) / (c[r + 1].y - c[r].y).max(0.01)).clamp(0., 1.))
    };
    let mut last = at(&WALL[0]);
    for c in &WALL[1..] {
        let p = at(c);
        if p.x <= x {
            return last.lerp(p, ((last.x - x) / (last.x - p.x).max(0.01)).clamp(0., 1.)).z;
        }
        last = p;
    }
    last.z
}

/// Grid of points with smooth normals. `hint` points roughly out of it.
pub(super) fn skin(g: &mut Buf, pts: &[Vec<Vec3>], hint: impl Fn(usize, usize) -> Vec3, paint: impl Fn(Vec3, Vec3) -> Vec3) {
    let (n, m) = (pts.len(), pts[0].len());
    let normal = |i: usize, j: usize| {
        let u = pts[(i + 1).min(n - 1)][j] - pts[i.saturating_sub(1)][j];
        let v = pts[i][(j + 1).min(m - 1)] - pts[i][j.saturating_sub(1)];
        u.cross(v).normalize_or_zero()
    };
    let side = (0..n).flat_map(|i| (0..m).map(move |j| (i, j))).map(|(i, j)| normal(i, j).dot(hint(i, j)).signum()).sum::<f32>().signum();
    let base = g.verts.len() as u32;
    let scale = g.uv_scale;
    for (i, j) in (0..n).flat_map(|i| (0..m).map(move |j| (i, j))) {
        let (p, nn) = (pts[i][j], normal(i, j) * side);
        let nn = if nn == Vec3::ZERO { hint(i, j).normalize_or(Y) } else { nn };
        g.vert(p, nn, super::super::super::shapes::box_uv(p, nn, scale), paint(p, nn), 0.);
    }
    for (i, j) in (0..n as u32 - 1).flat_map(|i| (0..m as u32 - 1).map(move |j| (i, j))) {
        let k = base + i * m as u32 + j;
        let w = m as u32;
        if side > 0. {
            g.idx.extend([k, k + w, k + w + 1, k, k + w + 1, k + 1]);
        } else {
            g.idx.extend([k, k + w + 1, k + w, k, k + 1, k + w + 1]);
        }
    }
}
/// Flat face through points in any order around it, as a fan around their middle.
pub(super) fn fan(g: &mut Buf, pts: &[Vec3], n: Vec3, paint: impl Fn(Vec3, Vec3) -> Vec3) {
    let mid = pts.iter().sum::<Vec3>() / pts.len() as f32;
    let scale = g.uv_scale;
    let mut put = |p: Vec3| g.vert(p, n, super::super::super::shapes::box_uv(p, n, scale), paint(p, n), 0.);
    let (c, ids) = (put(mid), pts.iter().map(|p| put(*p)).collect::<Vec<_>>());
    for k in 0..ids.len() {
        let j = (k + 1) % ids.len();
        if (pts[k] - mid).cross(pts[j] - mid).dot(n) > 0. { g.tri(c, ids[k], ids[j]) } else { g.tri(c, ids[j], ids[k]) }
    }
}

/// Rock as in the wall behind it, with moss and dust where feet go.
pub(super) fn stone(p: Vec3, n: Vec3) -> Vec3 {
    let c = land::lime(p, n.with_y(n.y.min(0.3)));
    let worn = smooth(0.7, 0.95, n.y);
    let dust = vec3(0.86, 0.8, 0.66).lerp(vec3(0.5, 0.6, 0.36), smooth(0.05, 0.45, noise(p * 0.55) + noise(p * 1.9) * 0.3));
    c.lerp(dust, worn * 0.85)
}

/// Every so many metres along a line, its corners included.
pub(super) fn resample(line: &[Vec3], step: f32) -> Vec<Vec3> {
    let mut out = vec![line[0]];
    for s in line.windows(2) {
        let n = (s[0].distance(s[1]) / step).ceil().max(1.) as i32;
        out.extend((1..=n).map(|k| s[0].lerp(s[1], k as f32 / n as f32)));
    }
    out
}
/// Rounds the corners of a line.
pub(super) fn smoothed(line: &[Vec3], sub: i32) -> Vec<Vec3> {
    let at = |i: i32| line[i.clamp(0, line.len() as i32 - 1) as usize];
    let mut out = vec![line[0]];
    for i in 0..line.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=sub {
            let t = k as f32 / sub as f32;
            out.push(0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t));
        }
    }
    out
}

/// Shelf of rock in the northern wall. `edge` is the outer edge of its floor, from east to west; the floor reaches back into the wall,
/// and the rock below it slopes back to the wall over `thick` metres. Its edge is upright: she can hang from it.
pub(super) fn shelf(b: &mut Builder, edge: &[Vec3], thick: f32, seed: i32) {
    let line = resample(edge, 0.72);
    let rough = |p: Vec3, s: f32| noise(p * 0.8 + Vec3::splat(seed as f32 * 3.1 + s));
    let back = |p: Vec3| (0..4).map(|k| face(p.x, p.y + k as f32 * 0.7 - 0.7)).fold(f32::MAX, f32::min) - 1.3;
    let top: Vec<Vec<Vec3>> = line.iter().map(|p| {
        let z = back(*p).min(p.z - 1.);
        [0., 0.35, 0.7].iter().map(|t| p.with_z(z + (p.z - 0.3 - z) * t) + Y * 0.02 * rough(*p * 1.7, *t * 9.)).chain([*p - Z * 0.28, *p]).collect()
    }).collect();
    let front: Vec<Vec<Vec3>> = line.iter().map(|p| {
        let wall = face(p.x, p.y - thick);
        let w = (p.z - wall).max(0.5);
        let r = |s: f32| rough(*p, s);
        vec![
            *p,
            *p - Y * 0.16 + Z * 0.015,
            *p - Y * (0.52 + 0.08 * r(1.)) + Z * 0.02,
            *p - Y * (0.52 + thick * 0.12) + Z * (0.06 + 0.16 * r(2.)),
            *p - Y * thick * 0.42 + Z * (0.35 * r(3.) - w * 0.16),
            *p - Y * thick * 0.68 + Z * (0.45 * r(4.) - w * 0.46),
            vec3(p.x, p.y - thick, wall - 0.9),
        ]
    }).collect();
    let mut g = Buf { uv_scale: 5., ..Default::default() };
    skin(&mut g, &top, |_, _| Y, stone);
    skin(&mut g, &front, |_, _| vec3(0., -0.2, 1.), stone);
    for (k, n) in [(0, line[0] - line[1]), (line.len() - 1, line[line.len() - 1] - line[line.len() - 2])] {
        let mut ring: Vec<Vec3> = top[k].clone();
        ring.extend(&front[k][1..]);
        ring.push(front[k][6].with_z(top[k][0].z));
        fan(&mut g, &ring, n.with_y(0.).with_z(0.).normalize_or(X), stone);
    }
    terrain::split_into_cells(b, Mat::Rock, &g);
    b.mesh_hull(&g, Surface::Stone);
    // What grows where the floor meets the wall, out of the way of her feet.
    for (k, p) in resample(edge, 1.35).iter().enumerate().skip(1) {
        let h = |s: i32| hash(seed, k as i32, 60 + s);
        let wall = face(p.x, p.y + 0.5);
        let door = [(tunnel::EXIT, tunnel::OUT, 2.4), (tunnel::MOUTH.x, tunnel::TOP, 4.4)].iter().any(|(x, y, w)| (p.x - x).abs() < *w && (p.y - y).abs() < 0.1);
        if door || p.z - wall < 1.7 || h(0) < 0.3 { continue }
        let at = vec3(p.x + h(1) - 0.5, p.y, wall + 0.25 + 0.3 * h(2));
        let s = (seed * 53 + k as i32) as u32;
        match (h(3) * 5.) as i32 {
            0 | 1 => terrain::fern(b, at, 0.55 + 0.5 * h(4), s),
            2 => terrain::broad_herb(b, at, 0.5 + 0.4 * h(4), s),
            3 => terrain::irises(b, at, 0.45 + 0.3 * h(4), s),
            _ => terrain::rock(b, at - Y * 0.05, vec3(0.3 + 0.3 * h(4), 0.22 + 0.2 * h(5), 0.3 + 0.2 * h(6)), s as i32),
        }
    }
}

/// Steep bank of mossy rock along a line, which is its foot on the side where she walks; `inner` tells on which side of the line that is
/// (1: right of whoever goes along it). The third coordinate of the points is its height. Nobody climbs it.
pub(super) fn bank(b: &mut Builder, line: &[(Vec2, f32)], inner: f32, seed: i32) {
    let pts: Vec<Vec3> = line.iter().map(|(p, h)| vec3(p.x, *h, p.y)).collect();
    let pts = resample(&smoothed(&pts, 5), 1.5);
    let mut rows = vec![];
    for (k, p) in pts.iter().enumerate() {
        let on = (pts[(k + 1).min(pts.len() - 1)] - pts[k.saturating_sub(1)]).with_y(0.).normalize_or(Z);
        let out = vec3(on.z, 0., -on.x) * inner;
        let y = land::ground(p.x, p.z).clamp(63.6, 66.5);
        let h = p.y;
        let lump = |t: f32| noise(vec3(p.x * 0.33, t * 1.3 + seed as f32, p.z * 0.33)) * 0.75 + noise(vec3(p.x * 0.95, t * 3.1, p.z * 0.95)) * 0.3;
        let ring = [(-0.3, -0.9), (0., 0.6), (0.25, 1.7), (0.45, 2.9), (0.65, 4.0), (1.25, h * 0.97), (2.4, h + 0.25), (4.2, h * 0.8), (6.6, h * 0.35), (8.4, -0.8)];
        rows.push(ring.iter().enumerate().map(|(j, (o, up))| {
            let loose = [0.25, 0.5, 0.75, 0.85, 0.7, 0.7, 0.9, 1.2, 1.2, 0.6][j];
            let q = *p + out * (o + loose * lump(j as f32));
            let ground = if j > 7 { land::ground(q.x, q.z).max(58.) } else { y };
            q.with_y(ground + up + if j > 4 { 0.55 * lump(j as f32 + 20.) } else { 0. })
        }).collect::<Vec<_>>());
    }
    let split = 5;
    let rock: Vec<Vec<Vec3>> = rows.iter().map(|r| r[..=split].to_vec()).collect();
    let turf: Vec<Vec<Vec3>> = rows.iter().map(|r| r[split..].to_vec()).collect();
    let side = |rows: &[Vec<Vec3>], i: usize| {
        let on = (rows[(i + 1).min(rows.len() - 1)][0] - rows[i.saturating_sub(1)][0]).with_y(0.).normalize_or(Z);
        vec3(-on.z, 0.25, on.x) * inner.signum()
    };
    let mossy = |p: Vec3, n: Vec3| land::lime(p, n).lerp(vec3(0.4, 0.5, 0.3), smooth(-0.1, 0.5, noise(p * 0.45)) * 0.55);
    let mut g = Buf { uv_scale: 5., ..Default::default() };
    skin(&mut g, &rock, |i, _| side(&rock, i).with_y(0.25), mossy);
    for (k, s) in [(0, -1.), (rows.len() - 1, 1.)] {
        let n = (pts[1] - pts[0]).with_y(0.).normalize_or(Z);
        let m = (pts[pts.len() - 1] - pts[pts.len() - 2]).with_y(0.).normalize_or(Z);
        fan(&mut g, &rows[k], if s < 0. { -n } else { m }, mossy);
    }
    let mut t = Buf { uv_scale: 9., ..Default::default() };
    skin(&mut t, &turf, |_, _| Y, |p, _| terrain::sward(vec2(p.x, p.z)) * 0.94);
    for v in &mut t.verts {
        v.uv = [v.pos[0] / 9., v.pos[2] / 9.];
    }
    terrain::split_into_cells(b, Mat::Rock, &g);
    terrain::split_into_cells(b, Mat::Ground, &t);
    for (g, s) in [(&g, Surface::Stone), (&t, Surface::Grass)] {
        let col = b.mesh_hull(g, s);
        b.level.slopes.push(col);
    }
}

/// Bark: grey brown with lichen, green on top.
pub(super) fn bark(p: Vec3, n: Vec3) -> Vec3 {
    let c = vec3(0.5, 0.4, 0.31).lerp(vec3(0.74, 0.64, 0.5), noise(vec3(p.x * 1.9, p.y * 1.9, p.z * 1.9)) * 0.5 + 0.5);
    c.lerp(vec3(0.36, 0.5, 0.24), smooth(0.35, 0.85, n.y + noise(p * 0.9) * 0.35) * 0.85)
}
/// Round trunk or root through points with a thickness each, with ridges along it. `solid` ones stop her but give no hold.
pub(super) fn trunk(b: &mut Builder, pts: &[(Vec3, f32)], ridges: f32, solid: bool) {
    let axis: Vec<Vec3> = smoothed(&pts.iter().map(|p| p.0).collect::<Vec<_>>(), 4);
    let thick = |k: usize| {
        let (i, t) = (k / 4, (k % 4) as f32 / 4.);
        pts[i].1 + (pts[(i + 1).min(pts.len() - 1)].1 - pts[i].1) * t
    };
    let most = pts.iter().map(|p| p.1).fold(0., f32::max);
    let sides = (8. + most * 9.).min(26.) as usize;
    let mut x = Vec3::ZERO;
    let mut rows = vec![];
    for (k, p) in axis.iter().enumerate() {
        let t = (axis[(k + 1).min(axis.len() - 1)] - axis[k.saturating_sub(1)]).normalize_or(Y);
        x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector());
        let y = t.cross(x);
        let r = thick(k);
        rows.push((0..=sides).map(|s| {
            let a = (s % sides) as f32 / sides as f32 * TAU;
            let d = x * a.cos() + y * a.sin();
            let fold = (a * 5. + k as f32 * 0.35).sin() * 0.5 + (a * 9. - k as f32 * 0.2).sin() * 0.35;
            *p + d * r * (1. + ridges * fold + 0.1 * noise((*p + d * r) * 0.9 / r.max(0.3)))
        }).collect::<Vec<_>>());
    }
    let mut g = Buf { uv_scale: 3., ..Default::default() };
    skin(&mut g, &rows, |i, j| rows[i][j] - axis[i], bark);
    let n = rows.len() - 1;
    for (k, d) in [(0, axis[0] - axis[1]), (n, axis[n] - axis[n - 1])] {
        // Broken ends show the pale wood.
        fan(&mut g, &rows[k][..sides], d.normalize_or(Y), |p, _| vec3(0.78, 0.6, 0.4) * (0.9 + 0.2 * noise(p * 3.)));
    }
    b.buf(Mat::Wood, axis[n / 2]).append(&g, Mat4::IDENTITY);
    if solid {
        let col = b.mesh_hull(&g, Surface::Wood);
        b.level.slopes.push(col);
    }
}

/// Tall grass on open ground, to hide in and for the look of it.
pub(super) fn thicket(b: &mut Builder, at: Vec2, r: f32) {
    const PITCH: f32 = 0.42;
    let n = (r / PITCH) as i32 + 1;
    let (ci, cj) = ((at.x / PITCH).round() as i32, (at.y / PITCH).round() as i32);
    let mut t = terrain::Thicket { center: land::on_ground(at.x, at.y), radius: r, reeds: vec![] };
    for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (ci + i, cj + j))) {
        let h = |s: i32| hash(i, j, s + 870);
        let p = vec2(i as f32 + h(1) * 0.7 - 0.35, j as f32 + h(2) * 0.7 - 0.35) * PITCH;
        let edge = r - p.distance(at) - noise(vec3(p.x, 3., p.y) * 0.9) * 0.4;
        if edge < 0. || land::cover(p).0 != Grass {
            continue;
        }
        let tall = (0.94 + 0.16 * h(7)) * (0.78 + 0.22 * smooth(0., 0.9, edge));
        let xf = Mat4::from_scale_rotation_translation(vec3(1., tall, 1.), Quat::from_rotation_y(h(3) * TAU), land::on_ground(p.x, p.y));
        t.reeds.push(terrain::Reed { xf, tint: Vec3::splat(0.94 + 0.12 * h(5)) * vec3(0.96 + 0.08 * h(6), 1., 1.), kind: (h(4) * terrain::REED_KINDS as f32) as usize % terrain::REED_KINDS });
    }
    b.level.thickets.push((b.area, t));
}
