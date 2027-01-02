//! Living wood that she walks on and hangs from: boughs with a worn top, shelf fungi, roots and lianas.
use super::*;
use terrain::{hash, noise, smooth};

/// Everything here is painted by its vertices, like the stones of the city, and shares their material.
pub(super) const PAINTED: Mat = Mat::Plaster;
/// Bark and living wood: painted the same way, with fibres that follow its texture coordinates.
pub(super) const BARK: Mat = Mat::KitDeep;
pub(super) const GREEN: Vec3 = vec3(0.4, 0.53, 0.24);

/// Grey bark of the ceiba: pale, with runs of damp and patches of lichen, green towards the soil.
pub(super) fn bark(p: Vec3, soil: f32) -> Vec3 {
    let broad = noise(p * 0.45) * 0.5 + 0.5;
    let fine = noise(vec3(p.x * 2.7, p.y * 0.6, p.z * 2.7)) * 0.5 + 0.5;
    let c = vec3(0.6, 0.55, 0.47).lerp(vec3(0.88, 0.84, 0.74), (broad * 0.55 + fine * 0.5).min(1.));
    let c = c.lerp(vec3(0.74, 0.79, 0.64), smooth(0.2, 0.5, noise(p * 0.9 + Vec3::splat(5.))) * 0.5);
    let run = smooth(0.25, 0.7, noise(vec3(p.x * 1.3, p.y * 0.14, p.z * 1.3)));
    let c = c * Vec3::ONE.lerp(vec3(0.72, 0.74, 0.68), run * 0.7);
    c.lerp(GREEN, smooth(2.2, -0.2, p.y - soil + noise(p * 0.8) * 1.2) * 0.62)
}

/// Smooth curve through points with a thickness each.
pub(super) fn flow(p: &[(Vec3, f32)], sub: i32) -> Vec<(Vec3, f32)> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=sub {
            let t = k as f32 / sub as f32;
            let (t2, t3) = (t * t, t * t * t);
            let q = (b.0 * 2. + (c.0 - a.0) * t + (a.0 * 2. - b.0 * 5. + c.0 * 4. - d.0) * t2 + (b.0 * 3. - a.0 - c.0 * 3. + d.0) * t3) * 0.5;
            out.push((q, b.1 + (c.1 - b.1) * t));
        }
    }
    out
}

/// Height of the walked top of a bough over the middle of it, as a share of its radius.
pub(super) const CREST: f32 = 0.62;
/// Limb along points with a radius each. With `crest` its top is worn flat and mossy, wide enough to walk on.
pub(super) fn limb(g: &mut Buf, pts: &[(Vec3, f32)], sides: usize, crest: bool, paint: &dyn Fn(Vec3) -> Vec3) {
    let (base, w, last) = (g.verts.len() as u32, sides as u32 + 1, pts.len() - 1);
    let mut side = Vec3::X;
    let mut along = 0.;
    for (k, (p, r)) in pts.iter().enumerate() {
        let (a, c) = (pts[k.saturating_sub(1)].0, pts[(k + 1).min(last)].0);
        let t = (c - a).normalize_or(Y);
        // Lying limbs keep their top up, standing ones carry their side on.
        let lying = t.cross(Y);
        side = if crest && lying.length() > 0.2 { lying.normalize() } else { (side - t * side.dot(t)).normalize_or(t.any_orthonormal_vector()) };
        let up = side.cross(t);
        along += p.distance(pts[k.saturating_sub(1)].0) * 0.5;
        for s in 0..=sides {
            let a = (s % sides) as f32 / sides as f32 * TAU;
            let (sn, cs) = a.sin_cos();
            let fold = (a * 3. + along * 0.8).cos() * 0.035 + (a * 5. - along * 1.5).cos() * 0.025;
            let mut q = vec2(cs, sn) * (1. + fold);
            let mut n = vec2(cs, sn);
            let worn = crest && q.y > CREST;
            if worn {
                n = vec2(cs * (1. - smooth(CREST, CREST + 0.1, q.y)), 1.).normalize();
                q.y = CREST;
            }
            let at = *p + side * q.x * *r + up * q.y * *r;
            let tone = paint(at) * (1. + fold * 2.4);
            let moss = if crest { smooth(0.35, 0.8, n.y + noise(at * 1.1) * 0.4) * 0.6 } else { 0. };
            g.vert(at, side * n.x + up * n.y, [s as f32 / sides as f32 * 2., along], tone.lerp(GREEN * (0.9 + 0.3 * noise(at * 2.3)), moss), 0.);
        }
    }
    for i in (0..last as u32).flat_map(|k| (0..w - 1).map(move |s| base + k * w + s)) {
        g.idx.extend([i, i + w, i + 1, i + 1, i + w, i + w + 1]);
    }
    // Both ends close.
    for (k, flip) in [(0u32, false), (last as u32, true)] {
        let (p, _) = pts[k as usize];
        let n = (pts[(k as usize + 1).min(last)].0 - pts[(k as usize).saturating_sub(1)].0).normalize_or(Y) * if flip { 1. } else { -1. };
        let c = g.vert(p, n, [0.; 2], paint(p) * 0.8, 0.);
        for s in 0..w - 1 {
            let (i, j) = (base + k * w + s, base + k * w + s + 1);
            g.idx.extend(if flip { [c, i, j] } else { [c, j, i] });
        }
    }
}

/// Limb that is drawn and solid alike.
pub(super) fn bough(b: &mut Builder, pts: &[(Vec3, f32)], crest: bool, soil: f32) {
    let thick = pts.iter().map(|p| p.1).fold(0., f32::max);
    let mut g = Buf::default();
    limb(&mut g, pts, (9. + thick * 14.).min(24.) as usize, crest, &|p| bark(p, soil));
    living(b, &g, pts[pts.len() / 2].0);
}
pub(super) fn living(b: &mut Builder, g: &Buf, at: Vec3) {
    b.mesh_hull(g, Surface::Wood);
    b.buf(BARK, at).append(g, Mat4::IDENTITY);
}
pub(super) fn solid(b: &mut Builder, g: &Buf, at: Vec3, surface: Surface) {
    b.mesh_hull(g, surface);
    b.buf(PAINTED, at).append(g, Mat4::IDENTITY);
}

/// A shelf fungus on a round trunk: flat on top, with a blunt rim for her hands. `root` is its middle on the bark at the height of its
/// top, `out` the way it grows; `half` its half width and `deep` how far it stands out.
pub(super) fn bracket(b: &mut Builder, root: Vec3, out: Vec3, half: f32, deep: f32, seed: i32) {
    let side = Y.cross(out);
    let mut g = Buf::default();
    const N: usize = 18;
    const RIM: f32 = 0.24;
    let edge = |s: usize, k: f32| {
        let a = (s as f32 / N as f32 - 0.5) * PI_;
        let wave = 1. + 0.045 * (a * 5. + seed as f32).sin();
        root - out * 0.5 + side * a.sin() * half * k * wave + out * (a.cos().max(0.).powf(0.8) * deep * wave + 0.5) * k
    };
    let tone = |p: Vec3, k: f32| {
        // Rings of growth, one for every rainy season.
        let ring = (k * 21. + noise(p * 2.) * 1.3).sin() * 0.5 + 0.5;
        let c = vec3(0.64, 0.42, 0.26).lerp(vec3(0.86, 0.66, 0.42), ring).lerp(vec3(0.99, 0.94, 0.82), smooth(0.8, 0.97, k));
        c.lerp(GREEN, smooth(0.1, 0.6, noise(p * 1.4) + 0.35 - k) * 0.55)
    };
    let steps = [0.05, 0.3, 0.52, 0.72, 0.87, 1.];
    let top = g.verts.len() as u32;
    for k in steps {
        for s in 0..=N {
            let p = edge(s, k);
            g.vert(p, Y, [p.x * 0.3, p.z * 0.3], tone(p, k), 0.);
        }
    }
    let w = N as u32 + 1;
    for (j, s) in (0..steps.len() as u32 - 1).flat_map(|j| (0..N as u32).map(move |s| (j, s))) {
        let i = top + j * w + s;
        g.idx.extend([i, i + w, i + w + 1, i, i + w + 1, i + 1]);
    }
    // Rim, then the pale underside that runs back into the bark.
    let rows = [(1., 0., 0.), (1., RIM, 0.), (0.9, RIM + 0.07, -0.8), (0.55, 0.62, -0.9), (0.12, 1.15, -0.6)];
    for r in rows.windows(2) {
        let base = g.verts.len() as u32;
        for (k, down, tilt) in r {
            for s in 0..=N {
                let p = edge(s, *k) - Y * *down;
                let a = (s as f32 / N as f32 - 0.5) * PI_;
                let n = (side * a.sin() + out * a.cos() + Y * *tilt).normalize();
                g.vert(p, n, [s as f32 * 0.1, *down], if *down == 0. || *down == RIM { vec3(0.97, 0.9, 0.76) } else { vec3(0.92, 0.84, 0.7) * (1.06 - 0.35 * *down) }, 0.);
            }
        }
        for s in 0..N as u32 {
            let i = base + s;
            g.idx.extend([i, i + w, i + w + 1, i, i + w + 1, i + 1]);
        }
    }
    face_out(&mut g);
    let col = b.mesh_hull(&g, Surface::Wood);
    b.buf(PAINTED, root).append(&g, Mat4::IDENTITY);
    if half < 0.8 {
        // Too small to hold on to.
        b.level.slopes.push(col);
        return;
    }
    b.footprints.push(Footprint { center: vec2(root.x, root.z), half: vec2(half * 0.5, deep * 0.5), yaw: dir_yaw(out), y: root.y });
}
const PI_: f32 = std::f32::consts::PI;
/// Turns every triangle towards the normals of its corners.
pub(super) fn face_out(g: &mut Buf) {
    for t in g.idx.chunks_exact_mut(3) {
        let v = [t[0], t[1], t[2]].map(|i| &g.verts[i as usize]);
        let p = v.map(|v| Vec3::from(v.pos));
        let n: Vec3 = v.iter().map(|v| Vec3::from(v.normal)).sum();
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0. {
            t.swap(1, 2);
        }
    }
}

/// A rope of twisted bast.
pub(super) fn rope(g: &mut Buf, pts: &[Vec3], r: f32) {
    let old = g.tint;
    g.tint = vec3(0.8, 0.66, 0.44);
    g.tube(pts, r, r, 7);
    g.tint = old;
}
/// Points of a line that sags by `sag` metres.
pub(super) fn sagging(a: Vec3, c: Vec3, sag: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|k| {
        let t = k as f32 / n as f32;
        a.lerp(c, t) - Y * sag * 4. * t * (1. - t)
    }).collect()
}
/// Number in 0..1 that belongs to a seed.
pub(super) fn roll(seed: i32, k: i32, s: i32) -> f32 {
    hash(seed * 31 + 7, k, s)
}
