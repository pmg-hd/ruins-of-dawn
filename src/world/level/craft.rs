//! Pieces whose dimensions have traversal consequences. A tread, leaf,
//! suspended cradle or service sill has one source of truth for both
//! physics and the surface a player actually aims for.
use super::{
    build::*,
    heights,
    shapes::{Buf, Frame3},
};
use crate::{
    types::*,
    world::{physics::Surface, terrain},
};

pub(super) mod fixtures;
pub(super) mod flora;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// A flat landing with a small reveal at its edge. Its footprint is
/// inset by the bevel, including the two far corners of a jump target.
pub(super) fn slab(b: &mut Builder, p: Vec3, x: f32, z: f32, depth: f32, mat: Mat) {
    let at = Frame3::at(p - Y * (depth * 0.5));
    let h = vec3(x, depth * 0.5, z);
    b.show_at(mat, at, h, Vec3::ONE);
    let skin = (depth * 0.09).min(0.055);
    b.hull_at(
        at,
        h - vec3(skin, 0., skin),
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}

/// Walking direction is independent of the direction of ascent. Treat
/// the nosing as part of the tread instead of using a sloped push plane.
pub(super) fn steps(b: &mut Builder, from: Vec3, to: Vec3, width: f32, mat: Mat) {
    let (a, c) = if from.y < to.y {
        (from, to)
    } else {
        (to, from)
    };
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let rise = c.y - a.y;
    let n = (rise / 0.206).ceil().max(1.) as i32;
    let delta = (c - a) / n as f32;
    let run = delta.dot(dir);
    let wooden = mat == Mat::Wood;
    let height = if wooden { 0.16 } else { 0.47 };
    let yaw = dir_yaw(dir);
    for i in 0..n {
        let p = a + delta * (i as f32 + 0.5);
        let r = terrain::hash(i, from.z as i32, from.x as i32);
        let half = vec3(width * 0.5, height, run * 0.5);
        let at = Frame3::yaw(p - Y * height, yaw);
        let tone = if wooden {
            vec3(0.96, 0.87, 0.77)
        } else {
            vec3(0.88, 0.95, 0.91)
        };
        b.show_at(
            mat,
            at,
            half + X * (r * 0.038) + Z * 0.006,
            tone * (0.82 + 0.18 * r),
        );
        b.hull_at(
            at,
            half - X * 0.073 + Z * 0.002,
            if wooden {
                Surface::Wood
            } else {
                Surface::Stone
            },
        );
        if i % 4 == 0 {
            for s in [-1., 1.] {
                let pin = p + side * s * (half.x - 0.24) + Y * 0.003;
                b.buf(Mat::Gold, p).lathe(
                    Frame3::at(pin),
                    &[(0.067, -0.043), (0.068, 0.01), (0., 0.037)],
                    7,
                    false,
                );
            }
        }
    }
    b.leg(Move::Walk, from, to);
}

/// The same on a pair of round stringers, for stairs that one can look under.
pub(super) fn stair(b: &mut Builder, from: Vec3, to: Vec3, width: f32, mat: Mat) {
    steps(b, from, to, width, mat);
    let (a, c) = if from.y < to.y { (from, to) } else { (to, from) };
    let side = Y.cross((c - a).with_y(0.).normalize());
    let wooden = mat == Mat::Wood;
    for s in [-1., 1.] {
        let p = side * s * (width * 0.5 - 0.31) - Y * if wooden { 0.38 } else { 0.93 };
        let r = if wooden { 0.17 } else { 0.32 };
        let mut stringer = Buf::default();
        stringer.tube(&[a + p, c + p], r, r, 8);
        b.mesh_hull(
            &stringer,
            if wooden {
                Surface::Wood
            } else {
                Surface::Stone
            },
        );
        b.buf(if wooden { Mat::Wood } else { Mat::StoneDeep }, a)
            .append(&stringer, Mat4::IDENTITY);
    }
}

/// Cut joists to fit the actual span. The decking sits on a continuous
/// bed and a pair of longitudinal beams. No seams between colliders.
pub(super) fn pier(b: &mut Builder, a: Vec3, c: Vec3, width: f32, key: Option<Flag>) {
    pier_at(b, a, c, width, key.map(|flag| (flag, Y * 8.)));
}

/// A suspended span can descend from its overhead guides instead of
/// coming up from the pit. The same offset moves the deck and its hull.
pub(super) fn pier_at(b: &mut Builder, a: Vec3, c: Vec3, width: f32, motion: Option<(Flag, Vec3)>) {
    assert!((a.y - c.y).abs() < 0.001);
    let dir = (c - a).normalize();
    let side = Y.cross(dir);
    let len = (c - a).length();
    let n = (len / 0.61).round().max(1.) as i32;
    let half = vec3(width * 0.5, 0.224, len * 0.5);
    let at = a.lerp(c, 0.5) - Y * half.y;
    let rot = Quat::from_rotation_y(dir_yaw(dir));
    let mut m = Model::new();
    let wood = buf(&mut m, Mat::Wood);
    wood.tint = vec3(0.53, 0.52, 0.46);
    wood.bevel_box(
        Frame3 {
            at: -Y * 0.077,
            rot,
        },
        half - vec3(0.068, 0.077, 0.),
        0.013,
    );
    for i in 0..n {
        let p = dir * len * ((i as f32 + 0.5) / n as f32 - 0.5) + Y * (half.y - 0.09);
        let f = terrain::hash(i, a.x as i32, c.z as i32);
        wood.tint = vec3(0.95, 0.93, 0.83) * (0.74 + f * 0.26);
        wood.bevel_box(
            Frame3 { at: p, rot },
            vec3(half.x + f * 0.076, 0.09, len / (2. * n as f32) - 0.009),
            0.021,
        );
    }
    wood.tint = vec3(0.52, 0.39, 0.36);
    for sign in [-1., 1.] {
        let q = side * sign * (half.x - 0.27) - Y * 0.29;
        wood.tube(&[q - dir * half.z, q + dir * half.z], 0.17, 0.17, 8);
    }
    let hull = half - vec3(0.094, 0., 0.042);
    if let Some((flag, travel)) = motion {
        heights::moving(b, m, at - travel, hull, rot, travel, flag);
    } else {
        b.buf(Mat::Wood, at)
            .append(wood, Mat4::from_translation(at));
        b.hull_at(Frame3 { at, rot }, hull, Surface::Wood);
    }
    b.leg(Move::Walk, a + dir * 0.059, c - dir * 0.059);
}

/// A solid curved trunk can also serve as a pier. Use the tapered
/// surface for collision to keep the roots and the spaces between them.
pub(super) fn trunk(b: &mut Builder, points: &[Vec3], thick: f32, thin: f32, dye: Vec3) {
    let mut bark = Buf {
        tint: dye,
        ground_shade: 0.34,
        uv_scale: 2.71,
        ..Default::default()
    };
    use std::f32::consts::TAU;
    // Round the bends before sweeping the cambium. Transport the section
    // through each corner instead of independently picking a new radial
    // axis, which twists a fork inside out near horizontal tangents.
    let mut line = vec![points[0]];
    for w in points.windows(3) {
        let near = w[0].distance(w[1]).min(w[2].distance(w[1]));
        let cut = (near * 0.31).min(3.27);
        if cut < 0.41 {
            line.push(w[1]);
            continue;
        }
        let a = w[1] + (w[0] - w[1]).normalize() * cut;
        let z = w[1] + (w[2] - w[1]).normalize() * cut;
        for k in 0..=3 {
            let t = k as f32 / 3.;
            line.push(a.lerp(w[1], t).lerp(w[1].lerp(z, t), t));
        }
    }
    line.push(*points.last().unwrap());
    let last = line.len() - 1;
    let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let sides = if thick.max(thin) > 1.31 { 21 } else { 12 };
    let turns = (TAU * (thick + thin) * 0.5 / 2.62).round().max(1.);
    let mut arc = 0.;
    let mut x = X;
    let mut caps = vec![];
    for (k, &p) in line.iter().enumerate() {
        if k > 0 {
            arc += line[k - 1].distance(p);
        }
        let u = arc / length;
        let tangent = (line[last.min(k + 1)] - line[k.saturating_sub(1)]).normalize_or(Y);
        x = (x - tangent * x.dot(tangent)).normalize_or(tangent.any_orthonormal_vector());
        let y = tangent.cross(x);
        let r = thick * (1. - u) + thin * u;
        let base = bark.verts.len() as u32;
        for j in 0..=sides {
            let s = j as f32 / sides as f32;
            let a = TAU * s + (0.18 * arc).sin() * 0.076;
            let furrow = (a * 5. + 0.2 * u).cos() + 0.41 * (a * 7. - 0.53 * u).cos();
            let radial = x * a.cos() + y * a.sin();
            let normal = (radial + tangent * (thick - thin) / length).normalize();
            let shade = 0.91 + 0.1 * furrow + 0.14 * terrain::hash(8, j % sides, 41);
            let moss =
                (0.31 * normal.y + 0.21 * (arc * 0.29 + a * 3.).sin() + 0.21).clamp(0., 0.62);
            let tint = Vec3::ONE.lerp(vec3(0.54, 1.12, 0.33), moss);
            let v = p + radial * r * (1. + 0.056 * furrow);
            bark.vert(v, normal, [turns * s, arc / 4.61], tint * shade, 0.);
        }
        if k > 0 {
            let z = base;
            let a = z - (sides + 1) as u32;
            for i in 0..sides as u32 {
                bark.tri(a + i, a + i + 1, z + i);
                bark.tri(a + i + 1, z + i + 1, z + i);
            }
        }
        if k == 0 || k == last {
            caps.push((base, p, tangent, if k == 0 { -1. } else { 1. }));
        }
    }
    // End grain is visible on cut stems. Both sides of a supporting
    // bough have to stop a foot or a ray, even at the sawn end.
    for (first, p, t, sign) in caps {
        let hue = vec3(1.13, 1.04, 0.86);
        let hub = bark.vert(p, t * sign, [0.5, 0.5], hue, 0.);
        for j in 0..=sides as u32 {
            let a = j as f32 * TAU / sides as f32;
            let pos = bark.verts[(first + j) as usize].pos.into();
            let i = bark.vert(
                pos,
                t * sign,
                [a.cos() * 0.4 + 0.5, a.sin() * 0.4 + 0.5],
                hue,
                0.,
            );
            if j > 0 && sign > 0. {
                bark.tri(hub, i - 1, i);
            } else if j > 0 {
                bark.tri(hub, i, i - 1);
            }
        }
    }
    b.mesh_hull(&bark, Surface::Wood);
    b.buf(Mat::Wood, points[0]).append(&bark, Mat4::IDENTITY);
}

/// Quarter-sawn boards on one solid footing. The staggered end grain
/// and the lines of brass pegs reveal where the transverse joists run.
pub(super) fn deck(b: &mut Builder, p: Vec3, x: f32, z: f32, depth: f32) {
    let n = (2. * x / 0.53).round() as i32;
    let width = 2. * x / n as f32;
    let tint = vec3(0.48, 0.4, 0.34);
    let centre = Frame3::at(p - Y * depth * 0.5);
    let half = vec3(x, depth * 0.5, z);
    b.show_at(
        Mat::Wood,
        Frame3::at(p - Y * (depth * 0.5 + 0.069)),
        half - vec3(0.041, 0.069, 0.038),
        tint,
    );
    b.hull_at(centre, half - vec3(0.061, 0., 0.061), Surface::Wood);
    for i in 0..n {
        let start = p + X * ((i as f32 + 0.5) * width - x);
        let mut along = -z;
        let mut j = 0;
        while along < z {
            let seed = |k| terrain::hash(i, j, k);
            let len = (if z - along < 5.77 {
                z - along
            } else {
                3.1 + seed(11) * 2.27
            })
            .min(z - along);
            let color = vec3(0.79, 0.74, 0.66).lerp(vec3(1., 0.98, 0.87), seed(1));
            let at = start + Z * (along + len * 0.5) - Y * 0.083;
            b.show_at(
                Mat::Wood,
                Frame3::at(at),
                vec3(width * 0.5 - 0.007, 0.083, len * 0.5 - 0.008),
                color,
            );
            if i % 2 == 0 {
                for k in [-1., 1.] {
                    let pin = at + Y * 0.083 + Z * k * (len * 0.5 - 0.135);
                    b.buf(Mat::Gold, pin).lathe(
                        Frame3::at(pin),
                        &[(0.034, -0.024), (0.036, 0.011), (0., 0.019)],
                        6,
                        false,
                    );
                }
            }
            along = if along + len > z - 0.001 {
                z
            } else {
                along + len
            };
            j += 1;
        }
    }
}

/// A narrow recovery deck that can also follow an inclined cable.
pub(super) fn sling(b: &mut Builder, a: Vec3, c: Vec3, half: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d).normalize();
    let up = d.cross(side);
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, up, d));
    let at = a.lerp(c, 0.5) - up * 0.102;
    let h = vec3(half, 0.102, a.distance(c) * 0.5);
    b.show_at(Mat::Wood, Frame3 { at, rot }, h, vec3(0.71, 0.56, 0.39));
    b.hull_at(
        Frame3 { at, rot },
        h - vec3(0.045, 0., 0.042),
        Surface::Wood,
    );
    let count = (a.distance(c) / 0.54).ceil() as usize;
    for i in 0..=count {
        let p = a.lerp(c, i as f32 / count as f32);
        b.buf(Mat::Wood, p)
            .tube(&[p - side * half, p + side * half], 0.033, 0.033, 6);
    }
    for i in -5i32..=5 {
        let lateral = side * (i as f32 * half / 5.);
        let r = if i.abs() == 5 { 0.064 } else { 0.023 };
        b.buf(Mat::Wood, a)
            .tube(&[a + lateral, c + lateral], r, r, 6);
    }
    for s in [-1., 1.] {
        let edge = side * s * (half - 0.14);
        b.buf(Mat::Wood, a)
            .tube(&[a + edge - up * 0.21, c + edge - up * 0.21], 0.18, 0.18, 7);
    }
}

/// Pack a short dial setting into appended deeds without renumbering old saves.
pub(super) fn bits(f: &std::collections::BTreeSet<Flag>, keys: &[Flag]) -> u8 {
    keys.iter()
        .enumerate()
        .fold(0, |v, (i, k)| v | ((f.contains(k) as u8) << i))
}
pub(super) fn save(f: &mut std::collections::BTreeSet<Flag>, keys: &[Flag], value: u8) {
    for (i, k) in keys.iter().enumerate() {
        if value & (1 << i) == 0 {
            f.remove(k);
        } else {
            f.insert(*k);
        }
    }
}
