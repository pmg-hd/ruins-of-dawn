//! A working harbour lock below the sailmaker's loggia. Looking south
//! from the rail, east is right. Each pair of pawls has the same colour,
//! tally and travel directions as one lighter in the cut.
use super::super::craft::fixtures::*;
use super::super::shapes::Buf;
use super::*;
use bells::{BRASS, IVORY, Motion, moving};
use convoy::{BASIN, BOATS, CELL};
const Y: Vec3 = Vec3::Y;
pub(super) const RAIL: Vec3 = vec3(-82., 7., -32.15);
pub(super) const CARGO: [Vec3; 6] = [
    vec3(0.863, 0.125, 0.091),
    vec3(0.185, 0.587, 0.181),
    vec3(0.187, 0.461, 0.911),
    vec3(0.939, 0.584, 0.084),
    vec3(0.599, 0.221, 0.787),
    vec3(0.111, 0.717, 0.732),
];
const PLANK: Vec3 = vec3(0.662, 0.363, 0.179);
const TAR: Vec3 = vec3(0.098, 0.116, 0.146);
pub(super) fn prompt(n: usize) -> &'static str {
    match (BOATS[n / 2].across, n % 2 == 1) {
        (true, true) => "prompt.haulright",
        (true, false) => "prompt.haulleft",
        (false, true) => "prompt.haulfar",
        (false, false) => "prompt.haulnear",
    }
}
pub(super) fn overlook() -> (Vec3, Vec3, f32) {
    (vec3(-82., 29.377, -30.204), vec3(-82., 0., -44.091), 1.012)
}

fn score(g: &mut Buf, c: Vec3, d: Vec3, n: Vec3, k: usize, scale: f32) {
    let tangent = n.cross(d);
    let columns = if k >= 3 { 2 } else { 1 };
    for j in 0..=k {
        let layer = j / 3;
        let count = (k + 1 - layer * 3).min(3);
        let off = j as f32 % 3. - 0.5 * (count - 1) as f32;
        let start = c + scale
            * (d * (layer as f32 - 0.5 * (columns - 1) as f32) * 0.687 + tangent * off * 0.413);
        g.tube(
            &[start - d * scale * 0.232, start + d * scale * 0.232],
            0.102 * scale,
            0.106 * scale,
            8,
        );
    }
}
fn arrow(g: &mut Buf, c: Vec3, d: Vec3, n: Vec3, s: f32) {
    let side = n.cross(d);
    g.tube(
        &[
            c - side * s * 0.538 - d * s * 0.197,
            c + d * s * 0.182,
            c + side * s * 0.538 - d * s * 0.197,
        ],
        s * 0.132,
        s * 0.133,
        7,
    );
}

fn lighter(b: &mut Builder, k: usize) {
    let v = BOATS[k];
    let tone = CARGO[k];
    let r = CELL * v.size as f32 * 0.5 - 0.186;
    let mut m = Model::new();
    // Carvel planking narrows sharply into a high prow at each end.
    let hull = part(&mut m, Mat::Wood, PLANK);
    let mut sheer = Vec::new();
    let mut feet = Vec::new();
    for j in 0..=20 {
        let t = (j as f32 - 10.) * 0.1;
        let width = 1.376 - 1.247 * t.abs().powf(3.7);
        let rise = 0.734 + t.powi(4) * 0.567;
        sheer.push(E * t * r + Y * rise + N * width);
        feet.push(E * t * r * 0.943 - Y * 0.547 + N * width * 0.636);
    }
    let wall = |g: &mut Buf, p: Vec3, q: Vec3, l: Vec3, h: Vec3| {
        let face = [p, q, l, h];
        let normal = (q - p).cross(l - p).normalize_or(Y);
        g.quad(
            face,
            normal,
            [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            [0.891, 0.886, 1., 1.],
        )
    };
    let reflect = |p: Vec3| p.with_z(-p.z);
    for i in 1..sheer.len() {
        let (a, c) = (sheer[i - 1], sheer[i]);
        let (p, q) = (feet[i - 1], feet[i]);
        wall(hull, p, q, c, a);
        wall(hull, reflect(q), reflect(p), reflect(a), reflect(c));
        wall(hull, a, c, reflect(c), reflect(a));
    }
    for &index in &[0, 20] {
        let a = sheer[index];
        let p = feet[index];
        if index == 0 {
            wall(hull, p, a, reflect(a), reflect(p))
        } else {
            wall(hull, p, reflect(p), reflect(a), a)
        }
    }
    let rail = part(&mut m, Mat::Trim, BRASS);
    rail.tube(&sheer, 0.093, 0.091, 9);
    rail.tube(
        &sheer.iter().copied().map(reflect).collect::<Vec<_>>(),
        0.092,
        0.092,
        9,
    );
    let paint = part(&mut m, Mat::Cloth, tone);
    for s in [-1., 1.] {
        let ribs = sheer
            .iter()
            .map(|v| v.with_z(v.z * s) - Y * 0.316)
            .collect::<Vec<_>>();
        paint.tube(&ribs, 0.193, 0.174, 8);
        for i in [3, 6, 10, 14, 17] {
            let a = sheer[i].with_z(sheer[i].z * s);
            let p = feet[i].with_z(feet[i].z * s);
            paint.tube(&[p, a], 0.118, 0.089, 7);
        }
    }
    for i in -4..=4 {
        let t = i as f32 * 0.173;
        let at = E * t * r + Y * (0.812 + 0.46 * t.powi(4));
        box_at(
            &mut m,
            Mat::Wood,
            at,
            vec3(r * 0.084, 0.063, 1.202 - 0.399 * t.abs().powi(4)),
            IVORY,
        )
    }
    for s in [-1., 1.] {
        let end = E * (r - 0.29) * s + Y * 1.558;
        let q = E * (r - 1.462) * s + Y * 1.077;
        let bow = part(&mut m, Mat::Cloth, tone);
        bow.tube(
            &[q, end - Y * 0.275, end, end - E * 0.243 * s + Y * 0.142],
            0.341,
            0.129,
            11,
        );
        let c = E * s * r * 0.575 + Y * 1.087;
        arrow(part(&mut m, Mat::Trim, TAR), c, E * s, Y, 1.171);
        ring(
            part(&mut m, Mat::Gold, BRASS),
            end + Y * 0.141,
            N,
            0.213,
            0.065,
            11,
        )
    }
    // The first boat carries the ring on the side of the open arch.
    if k == 0 {
        let at = E * (r - 0.821) + Y * 1.608;
        ring(part(&mut m, Mat::Gold, BRASS), at, Y, 0.59, 0.171, 17);
        ring(
            part(&mut m, Mat::Glow, IVORY),
            at + Y * 0.141,
            Y,
            0.565,
            0.054,
            17,
        );
    }
    let at = Y * 1.361;
    let top = part(&mut m, Mat::Cloth, tone);
    top.lathe(
        Frame3::at(at),
        &[
            (0., -0.379),
            (1.088, -0.348),
            (1.116, -0.196),
            (1.067, -0.038),
            (0.957, 0.),
            (0., 0.),
        ],
        20,
        true,
    );
    ring(
        part(&mut m, Mat::Trim, BRASS),
        at - Y * 0.078,
        Y,
        1.091,
        0.087,
        22,
    );
    score(
        part(&mut m, Mat::Marble, IVORY),
        at + Y * 0.052,
        E,
        Y,
        k,
        1.073,
    );
    moving(b, v.centre(v.rest as f32), Motion::Lighter(k), m)
}

pub(super) fn peg(i: usize) -> Vec3 {
    RAIL + E * ((i / 2) as f32 - 2.5) * 3.746 + E * (if i % 2 == 0 { -0.849 } else { 0.849 })
}
fn lever(b: &mut Builder, i: usize) {
    let p = peg(i);
    let key = i / 2;
    let tone = CARGO[key];
    let dir = if BOATS[key].across { E } else { S } * (if i % 2 == 1 { 1. } else { -1. });
    let hub = p + Y * 0.982;
    let mut casing = Buf {
        tint: TAR,
        ..Default::default()
    };
    casing.lathe(
        Frame3::at(p),
        &[
            (0., -0.151),
            (0.653, -0.061),
            (0.673, 0.14),
            (0.441, 0.273),
            (0.376, 0.691),
            (0.619, 0.724),
            (0.653, 0.921),
            (0., 0.938),
        ],
        16,
        true,
    );
    let mut colour = Buf {
        tint: tone,
        ..Default::default()
    };
    colour.tube(&[p + Y * 0.342, p + Y * 0.63], 0.456, 0.431, 14);
    colour.tube(&[hub - Y * 0.059, hub], 0.649, 0.632, 16);
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut brass, hub - Y * 0.015, Y, 0.658, 0.046, 16);
    let mut enamel = Buf {
        tint: IVORY,
        ..Default::default()
    };
    arrow(&mut enamel, hub + Y * 0.116, dir, Y, 0.806);
    let side = hub + N * 0.591 - Y * 0.496;
    colour.tube(&[side - N * 0.207, side + N * 0.017], 0.409, 0.435, 14);
    ring(&mut brass, side + N * 0.047, N, 0.428, 0.058, 15);
    score(&mut enamel, side + N * 0.084, Y, N, key, 0.468);
    cast(b, Mat::Wood, p, &casing);
    cast(b, Mat::Trim, p, &brass);
    cast(b, Mat::Tiles, p, &colour);
    cast(b, Mat::Marble, p, &enamel);
    let mut arm = Model::new();
    let h = Y * 0.546;
    for s in [-1., 1.] {
        let a = E * 0.576 * s;
        part(&mut arm, Mat::Gold, BRASS).tube(
            &[a - Y * 0.141, a + Y * 0.247, h + E * 0.424 * s],
            0.073,
            0.074,
            8,
        )
    }
    part(&mut arm, Mat::Cloth, tone).tube(&[h - E * 0.529, h + E * 0.529], 0.086, 0.089, 8);
    moving(b, hub + S * 0.427, Motion::Lever(i), arm);
    b.usable(UseKind::Port(Control::Capstan(i)), p + N * 0.553, N, true);
}
pub(super) fn build(b: &mut Builder) {
    for i in 0..6 {
        lighter(b, i)
    }
    for i in 0..12 {
        lever(b, i)
    }
    // The floor tiles stay level when viewed under the surface. Rope
    // lines at water level mark every stop, including the empty berths.
    let a = BASIN + Y * 0.118;
    for i in 0..=6 {
        for d in [E, N] {
            let line = a + d * CELL * (i as f32 - 3.);
            let n = Y.cross(d);
            rod(
                b,
                Mat::Cloth,
                line - n * CELL * 3.03,
                line + n * CELL * 3.03,
                0.043,
                IVORY,
            )
        }
    }
    let mouth = BASIN + E * 11.368 + N * CELL * 0.5;
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for j in 0..4 {
        let q = mouth - E * (j as f32 * 0.339) + Y * 0.229;
        arrow(&mut brass, q, E, Y, 0.659)
    }
    cast(b, Mat::Gold, mouth, &brass);
    let v = mouth + Y * 1.822 + S * 1.758;
    let mut boom = Model::new();
    box_at(
        &mut boom,
        Mat::Wood,
        W * 1.576,
        vec3(1.637, 0.143, 0.124),
        TAR,
    );
    for i in 0..6 {
        box_at(
            &mut boom,
            Mat::Cloth,
            W * (0.29 + 0.5 * i as f32),
            vec3(0.114, 0.162, 0.158),
            CARGO[0],
        )
    }
    moving(b, v, Motion::Boom, boom);
    tube(b, v - Y * 2.721, v + Y * 0.651, 0.276, Mat::Trim, BRASS);
    let mut eye = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut eye, mouth + Y * 2.617, E, 1.322, 0.173, 24);
    ring(&mut eye, mouth + Y * 2.617, E, 1.017, 0.071, 24);
    cast(b, Mat::Trim, mouth, &eye);
    lamp(
        b,
        mouth + Y * 3.736 + W * 0.661,
        vec3(4.337, 1.193, 0.185),
        6.921,
    );
    b.level.camera_hints.push(crate::world::CameraHint {
        min: RAIL + vec3(-11.976, -0.1, -0.396),
        max: RAIL + vec3(11.976, 1.73, 4.61),
        dir: vec3(0., -0.774, -1.),
        dist: 6.41,
        fov: 1.146,
    });
}
