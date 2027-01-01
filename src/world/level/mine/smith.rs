//! Machined brass, flanged pipe, forged joints and enamel. Fit an oriented
//! hull to each load-bearing steel, including the diagonal braces.
pub(super) use super::super::craft::fixtures::*;
use super::*;
pub(super) fn part(m: &mut Model, mat: Mat, c: Vec3) -> &mut Buf {
    let g = buf(m, mat);
    g.tint = c;
    g
}
pub(super) fn rivet(g: &mut Buf, at: Vec3, normal: Vec3, r: f32) {
    g.tube(
        &[at - normal * 0.031, at + normal * r * 0.64],
        r,
        r * 0.77,
        7,
    );
}
pub(super) fn box_at(m: &mut Model, mat: Mat, at: Vec3, h: Vec3, c: Vec3) {
    part(m, mat, c).bevel_box(Frame3::at(at), h, 0.024_f32.min(h.min_element() * 0.48));
}
pub(super) fn girder(b: &mut Builder, a: Vec3, c: Vec3, w: f32, h: f32, mat: Mat, tone: Vec3) {
    let dir = (c - a).normalize();
    let rot = Quat::from_rotation_arc(Z, dir);
    let f = Frame3 {
        at: (a + c) * 0.5,
        rot,
    };
    let half = vec3(w, h, a.distance(c) * 0.5);
    let g = b.buf(mat, f.at);
    g.tint = tone;
    g.bevel_box(f, half, 0.018);
    g.tint = Vec3::ONE;
    b.hull_at(
        f,
        half - Vec3::splat(0.019),
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}
pub(super) fn cast(b: &mut Builder, mat: Mat, at: Vec3, g: &Buf) {
    b.mesh_hull(
        g,
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
    b.buf(mat, at).append(g, Mat4::IDENTITY);
}
pub(super) fn tube(b: &mut Builder, a: Vec3, c: Vec3, r: f32, mat: Mat, tone: Vec3) {
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.tube(&[a, c], r, r, 10);
    cast(b, mat, a, &g);
}
pub(super) fn pipe(b: &mut Builder, p: &[Vec3], r: f32, shade: Vec3) {
    let mut main = Buf {
        tint: shade,
        ..Default::default()
    };
    main.tube(p, r, r, 12);
    cast(b, Mat::Trim, p[0], &main);
    let mut collars = Buf::default();
    for seg in p.windows(2) {
        let n = (seg[1] - seg[0]).normalize();
        let count = (seg[0].distance(seg[1]) / 5.1).ceil().max(1.) as i32;
        for i in 0..count {
            let q = seg[0].lerp(seg[1], (i as f32 + 0.32) / count as f32);
            collars.tube(&[q - n * 0.099, q + n * 0.099], r * 1.3, r * 1.3, 12);
            ring(&mut collars, q + n * 0.135, n, r * 1.12, 0.046, 12);
        }
    }
    cast(b, Mat::Gold, p[0], &collars);
}
pub(super) fn lamp_housing(b: &mut Builder, p: Vec3, cool: bool) {
    let mut guard = Buf::default();
    for h in [-0.49, 0.49] {
        let q = p + Y * h;
        guard.tube(&[q - Y * 0.064, q + Y * 0.079], 0.385, 0.31, 10);
    }
    for d in [X, Z, -X, -Z] {
        let q = p + d * 0.332;
        guard.tube(&[q - Y * 0.47, q + Y * 0.47], 0.037, 0.037, 6);
    }
    cast(b, Mat::Gold, p, &guard);
    tube(
        b,
        p - Y * 0.44,
        p + Y * 0.44,
        0.306,
        if cool { Mat::Glow } else { Mat::Ember },
        WHITE,
    );
    lamp(
        b,
        p,
        if cool {
            vec3(0.17, 1.66, 1.94)
        } else {
            vec3(2.26, 0.92, 0.28)
        },
        8.3,
    );
}
pub(super) fn radius(p: Vec3, r: f32, i: usize, n: usize) -> Vec3 {
    let t = i as f32 * TAU / n as f32;
    p + vec3(t.sin(), t.cos(), 0.) * r
}
pub(super) fn wheel(m: &mut Model, r: f32, w: f32, spokes: usize, shade: Vec3) {
    let g = part(m, Mat::Trim, shade);
    g.tube(&[-Z * w * 1.34, Z * w * 1.34], r * 0.183, r * 0.183, 16);
    for z in [-1., 1.] {
        ring(g, Z * z * w, Z, r - w, w, 32);
    }
    for i in 0..spokes {
        let q = radius(Vec3::ZERO, r - w, i, spokes);
        g.tube(&[q * 0.06, q], w * 0.84, w * 0.574, 6);
    }
    let gold = part(m, Mat::Gold, WHITE);
    for z in [-1., 1.] {
        ring(gold, Z * w * 1.03 * z, Z, r - w * 1.7, w * 0.46, 24);
        let q = Z * w * 1.41 * z;
        gold.tube(
            &[q - Z * w * 0.13, q + Z * w * 0.13],
            r * 0.113,
            r * 0.113,
            10,
        );
    }
}
pub(super) fn ticks(g: &mut Buf, p: Vec3, n: usize, scale: f32) {
    for i in 0..n {
        let at = p + X * (i as f32 - (n - 1) as f32 * 0.5) * 0.172 * scale;
        g.bevel_box(Frame3::at(at), vec3(0.052, 0.196, 0.063) * scale, 0.022);
    }
}
