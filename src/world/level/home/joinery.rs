//! Joinery for the watermill. The visible stone reveals and the arch opening
//! use the same triangles, including the inside of each window.
use super::*;

pub(super) fn trim(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, tone: Vec3) {
    painted(b, m, p, h, tone, 0.024);
}

pub(super) fn angled(b: &mut Builder, m: Mat, at: Vec3, h: Vec3, rot: Quat, tone: Vec3, r: f32) {
    let g = b.buf(m, at);
    g.tint = tone;
    g.bevel_box(Frame3 { at, rot }, h, r);
    g.tint = Vec3::ONE
}

/// A squared return on the playable side and room for the bevel on the outside.
pub(super) fn block(b: &mut Builder, m: Mat, p: Vec3, h: Vec3, tone: Vec3) -> usize {
    let cut = 0.032f32.min(h.min_element() * 0.19);
    painted(b, m, p, h, tone, cut);
    let half = h - vec3(cut * 0.64, cut * 0.22, cut * 0.64);
    b.hull_at(
        Frame3::at(p),
        half,
        if m == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    )
}

/// Top of a walkable slab. Adjacent slabs share the same square edges.
pub(super) fn floor(b: &mut Builder, lo: Vec3, hi: Vec3, m: Mat, color: Vec3) -> usize {
    let p = (lo + hi) * 0.5;
    painted(b, m, p, (hi - lo) * 0.5, color, 0.);
    b.hull(
        lo,
        hi,
        match m {
            Mat::Wood => Surface::Wood,
            Mat::Ground => Surface::Grass,
            _ => Surface::Stone,
        },
    )
}
pub(super) fn round(b: &mut Builder, p: Vec3, r: f32, h: f32, s: Surface) {
    // Two boxes inscribe an octagon. No creases for the shoulder to catch on.
    for turn in [0., PI * 0.25] {
        b.hull_at(
            Frame3::yaw(p + Y * h * 0.5, turn),
            vec3(r * 0.81, h * 0.5, r * 0.81),
            s,
        );
    }
}

pub(super) fn stud(b: &mut Builder, p: Vec3, n: Vec3, r: f32) {
    let g = b.buf(Mat::Gold, p);
    g.tint = BRASS;
    rivet(g, p, n, r);
    g.tint = Vec3::ONE;
}

pub(super) fn hoop(b: &mut Builder, p: Vec3, d: Vec3, r: f32, w: f32, m: Mat, tone: Vec3) {
    let g = b.buf(m, p);
    g.tint = tone;
    ring(g, p, d, r, w, ((r * 9.) as usize).clamp(12, 48));
    g.tint = Vec3::ONE
}

pub(super) fn ellipse(g: &mut Buf, p: Vec3, axes: Vec3, rot: Quat, n: usize) {
    g.surface(n, (n / 2).max(4), |u, v| {
        let t = TAU * u;
        let a = PI * (v - 0.5);
        p + rot * (axes * vec3(t.sin() * a.cos(), a.sin(), t.cos() * a.cos()))
    })
}

pub(super) fn turn(b: &mut Builder, m: Mat, tone: Vec3, p: Vec3, points: &[(f32, f32)], n: usize) {
    let g = b.buf(m, p);
    g.tint = tone;
    g.lathe(Frame3::at(p), points, n, true);
    g.tint = Vec3::ONE
}

pub(super) fn hanging_lamp(b: &mut Builder, p: Vec3, height: f32, r: f32) {
    let cap = r * 1.29;
    rod(b, Mat::Trim, p + Y * cap, p + Y * height, 0.027, INK);
    turn(
        b,
        Mat::Trim,
        SEA,
        p,
        &[
            (0., 0.36 * r),
            (r * 1.14, 0.37 * r),
            (1.024 * r, 0.61 * r),
            (0.651 * r, 0.91 * r),
            (r * 0.21, 1.16 * r),
            (0., 1.45 * r),
        ],
        12,
    );
    turn(
        b,
        Mat::Ember,
        CREAM,
        p,
        &[
            (0., -0.91 * r),
            (0.61 * r, -0.69 * r),
            (0.86 * r, 0.09 * r),
            (0.76 * r, 0.374 * r),
        ],
        9,
    );
    hoop(
        b,
        p + Y * (0.569 * r),
        Y,
        r * 1.113,
        0.024,
        Mat::Gold,
        BRASS,
    );
    turn(
        b,
        Mat::Gold,
        BRASS,
        p,
        &[
            (0., -1.312 * r),
            (0.288 * r, -0.9 * r),
            (0.76 * r, -0.683 * r),
            (0., -0.654 * r),
        ],
        12,
    );
    for j in 0..6 {
        let d = yaw_dir(TAU * j as f32 / 6.);
        rod(
            b,
            Mat::Trim,
            p + (d * 0.627 - Y * 0.704) * r,
            p + (d * 1.081 + Y * 0.471) * r,
            0.019,
            PINE,
        )
    }
    lamp(
        b,
        p - Y * r * 1.13,
        vec3(2.193, 1.297, 0.62) * (0.73 + r),
        4.3 + 5.3 * r,
    );
}

pub(super) fn stone_arch(
    b: &mut Builder,
    p: Vec3,
    n: Vec3,
    r: f32,
    depth: f32,
    w: f32,
    tone: Vec3,
) {
    let f = Frame3::yaw(p, dir_yaw(n));
    let mut g = Buf {
        tint: tone,
        ..Default::default()
    };
    g.arch(f, 2. * r, w, depth, 0., PI);
    cast(b, Mat::Marble, p, &g);
    let q = p + Y * (r + w * 0.513);
    trim(
        b,
        Mat::Trim,
        q,
        n.abs() * (0.5 * depth + 0.103)
            + Y * (w * if w < 0.2 { 0.986 } else { 0.767 })
            + n.cross(Y).abs() * w * 0.63,
        SEA,
    );
    for s in [-1., 1.] {
        stud(b, q + n * s * (0.5 * depth + 0.108), n * s, w * 0.31)
    }
}

/// Places a full thickness stucco wall and the aperture it frames.
pub(super) fn opening(
    b: &mut Builder,
    foot: Vec3,
    n: Vec3,
    w: f32,
    h: f32,
    r: f32,
    sill: f32,
    spring: f32,
) {
    let f = Frame3::yaw(foot, dir_yaw(n));
    let mut wall = Buf {
        tint: WALL,
        ground_shade: 0.24,
        ..Default::default()
    };
    wall.arched_wall(f, w, h, 0.551, r * 2., sill, spring);
    cast(b, Mat::Plaster, foot, &wall);
    dress(b, foot, n, r, sill, spring);
}

/// Dressed stone, sashes and sill of an opening with a round arch.
pub(super) fn dress(b: &mut Builder, foot: Vec3, n: Vec3, r: f32, sill: f32, spring: f32) {
    let d = Y.cross(n);
    let mid = foot + Y * spring;
    let window = sill > 0.;
    let border = if window { 0.173 } else { 0.356 };
    stone_arch(b, mid, n, r + 0.016, 0.724, border, LIME);
    let xy = |a: f32, y: f32, c: f32| d.abs() * a + Y * y + n.abs() * c;
    for a in [-1., 1.] {
        let pos = foot + d * (a * (r + 0.51 * border));
        let y = (sill + spring) * 0.5;
        block(
            b,
            Mat::Marble,
            pos + Y * y,
            xy(border * 0.701, (spring - sill) * 0.506, 0.378),
            LIME,
        );
        block(
            b,
            Mat::Wood,
            pos + Y * spring,
            xy(border * 0.813, 0.122, 0.438),
            PINE,
        );
        if !window {
            for (t, w, h, z, c) in [
                (0.391, 0.74, 0.407, 0.47, SEA),
                (0.807, 0.838, 0.092, 0.514, CREAM),
                (spring - 0.189, 0.656, 0.089, 0.463, CLAY),
            ] {
                block(b, Mat::Marble, pos + Y * t, xy(border * w, h, z), c);
            }
            for side in [-1., 1.] {
                rod(
                    b,
                    Mat::Gold,
                    pos + Y * 0.879 + n * (0.383 * side),
                    pos + Y * (spring - 0.24) + n * (0.383 * side),
                    0.028,
                    BRASS,
                );
            }
        }
    }
    if !window {
        return;
    }
    block(
        b,
        Mat::Wood,
        foot + Y * sill,
        xy(r + 0.28, 0.106, 0.509),
        SEA,
    );
    block(b, Mat::Wood, mid, xy(r + 0.026, 0.058, 0.113), PINE);
    for j in -1..=1 {
        let t = j as f32 * r * 0.475;
        block(
            b,
            Mat::Wood,
            foot + d * t + Y * ((sill + spring) * 0.5),
            xy(0.064, (spring - sill) * 0.502, 0.117),
            PINE,
        );
    }
    let o = mid + Y * 0.023;
    for k in 1..8 {
        let a = k as f32 * PI / 8.;
        let q = d * a.cos() + Y * a.sin();
        rod(b, Mat::Wood, o + q * (r * 0.186), o + q * r, 0.044, PINE);
    }
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for scale in [0.232, 0.8] {
        let points = (0..=18)
            .map(|i| {
                let a = PI * i as f32 / 18.;
                o + (Y * a.sin() + d * a.cos()) * r * scale
            })
            .collect::<Vec<_>>();
        rim.tube(&points, 0.036, 0.036, 7)
    }
    b.buf(Mat::Gold, mid).append(&rim, Mat4::IDENTITY);
}
