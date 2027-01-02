//! Terraced gardens, decorated arcades and the skyline of the old observatory.
use super::*;
use crate::world::terrain::Island;

const LAPIS: Vec3 = vec3(0.12, 0.31, 0.55);
const VERDIGRIS: Vec3 = vec3(0.1, 0.48, 0.5);
const IVORY: Vec3 = vec3(1., 0.92, 0.73);

pub(super) fn crag(b: &mut Builder, p: Vec3, r: f32, seed: f32) {
    let mut rock = Buf::default();
    rock.tint = vec3(0.62, 0.74, 0.82);
    rock.lathe(
        Frame3::yaw(p, seed),
        &[
            (r * 1.36, -p.y - 22.),
            (r * 1.1, -11.),
            (r * 0.95, -6.),
            (r * 1.04, -1.),
            (r * 0.89, 0.),
            (0., 0.),
        ],
        11,
        false,
    );
    b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
}

pub(super) fn arch(b: &mut Builder, at: Vec3, d: Vec3, w: f32) {
    let side = Y.cross(d);
    let spring = at + Y * 4.2;
    let yaw = dir_yaw(d);
    for s in [-1., 1.] {
        let base = at + side * (w * 0.5 + 0.42) * s;
        b.column(base - Y * 1.65, 5.85, 0.55);
        for (h, r) in [(0.16, 0.74), (0.56, 0.59), (3.89, 0.63)] {
            b.show_at(
                Mat::Tiles,
                Frame3::yaw(base + Y * h, yaw),
                vec3(r, 0.16, r),
                LAPIS,
            );
            b.ring(base + Y * (h + 0.13), r + 0.034, 0.094);
        }
    }
    let frame = Frame3::yaw(spring, yaw);
    let mut arch = Buf::default();
    arch.arch(frame, w, 0.75, 1.24, 0., PI);
    b.mesh_hull(&arch, Surface::Stone);
    b.buf(Mat::Marble, at).append(&arch, Mat4::IDENTITY);
    b.buf(Mat::Gold, at)
        .arch(frame, w - 0.085, 0.12, 1.50, 0., PI);
    let head = spring + Y * (w * 0.5 + 0.45);
    b.show_at(
        Mat::Tiles,
        Frame3::yaw(head, yaw),
        vec3(0.39, 0.66, 0.874),
        LAPIS,
    );
    for s in [-1., 1.] {
        let disk = head + d * 0.87 * s;
        b.buf(Mat::Gold, disk)
            .tube(&[disk, disk + d * 0.12 * s], 0.32, 0.23, 12);
        b.buf(Mat::Ember, disk)
            .tube(&[disk + d * 0.1 * s, disk + d * 0.19 * s], 0.14, 0.06, 10);
    }
}

pub(super) fn edges(b: &mut Builder, a: Vec3, c: Vec3, w: f32) {
    edges_on(b, a, c, w, &[-1., 1.]);
}

/// Only to the right of the way from `a` to `c` with -1, only to its left with 1.
pub(super) fn edges_on(b: &mut Builder, a: Vec3, c: Vec3, w: f32, sides: &[f32]) {
    let along = (c - a).normalize();
    let side = Y.cross(along).normalize();
    let rot = Quat::from_mat3(&glam::Mat3::from_cols(side, along.cross(side), along));
    let len = c.distance(a);
    for &sign in sides {
        let off = side * sign * (w * 0.5 - 0.1);
        let p = (a + c) * 0.5 + off;
        let center = p - Y * 0.419;
        b.show_at(
            Mat::StoneDeep,
            Frame3 { at: center, rot },
            vec3(0.296, 0.604, len * 0.5 - 0.094),
            Vec3::ONE,
        );
        b.show_at(
            Mat::Marble,
            Frame3 {
                at: p + Y * 0.27,
                rot,
            },
            vec3(0.34, 0.09, len * 0.5),
            IVORY,
        );
        b.show_at(
            Mat::Gold,
            Frame3 {
                at: p - Y * 0.02,
                rot,
            },
            vec3(0.397, 0.035, len * 0.5 - 0.174),
            Vec3::ONE,
        );
        b.hull_at(
            Frame3 { at: center, rot },
            vec3(0.214, 0.664, len * 0.5 - 0.151),
            Surface::Stone,
        );
        // No fence finials on jumps or on the short approaches.
        if len < 6.0 || w < 4.8 {
            continue;
        }
        let bays = (len / 9.).round().max(1.) as usize;
        for k in 0..=bays {
            let q = a.lerp(c, 0.06 + 0.88 * k as f32 / bays as f32) + off;
            b.show_at(
                Mat::Stone,
                Frame3::yaw(q + Y * 0.253, dir_yaw(along)),
                vec3(0.251, 0.451, 0.251),
                IVORY,
            );
            b.buf(Mat::Gold, q).lathe(
                Frame3::at(q),
                &[(0.25, 0.67), (0.26, 0.69), (0.16, 0.74), (0., 0.81)],
                8,
                false,
            );
        }
    }
}

pub(super) fn aqueduct(b: &mut Builder, mid: Vec3) {
    for i in -2i32..=2 {
        let p = mid + X * 8. * i as f32 + Y * 4.;
        // Shared piers. Never build two coincident shafts in adjacent bays.
        let f = Frame3::at(p + Y * 4.2);
        b.buf(Mat::Stone, p).arch(f, 7.05, 0.86, 2.41, 0., PI);
        b.buf(Mat::Gold, p).arch(f, 6.96, 0.15, 2.73, 0., PI);
        let pier = p - X * 4.;
        b.column(pier - Y * 0.58, 4.78, 0.61);
        if i == 2 {
            b.column(pier + X * 8. - Y * 0.58, 4.78, 0.61);
        }
        if i != 0 {
            let q = p + Z * 1.88;
            terrain::waterfall(b, q, Z, 3.6, 4.5, 1.6);
            terrain::hanging_vines(b, q - X * 3.8, q + X * 3.8, Z, 2.9, 720 + i.unsigned_abs());
        }
    }
    for s in [-1., 1.] {
        let gate = mid + Z * s * 1.89 - Y * 3.5;
        b.buf(Mat::Gold, gate)
            .arch(Frame3::at(gate), 7.8, 0.49, 0.24, 0., PI);
        for x in [-3.97, 3.97] {
            let p = gate + X * x;
            b.buf(Mat::Gold, p)
                .tube(&[p - Y * 3.42, p], 0.154, 0.126, 10);
            for h in [0.35, 2.13] {
                let q = p - Y * h;
                b.buf(Mat::Glow, p)
                    .tube(&[q - Y * 0.22, q + Y * 0.22], 0.194, 0.194, 10);
            }
        }
        for i in 0..6 {
            let base = mid + X * s * 20. + Z * (i as f32 * 7. - 17.5);
            b.column(base - Y * 6.8, 13.7, 0.8);
            b.banner(base - X * s * 0.91 + Y * 6.5, -X * s, 1.7, 4.5);
            if i < 5 {
                b.buf(Mat::Marble, base).arch(
                    Frame3::yaw(base + Z * 3.5 + Y * 6.9, PI / 2.),
                    6.3,
                    0.84,
                    1.52,
                    0.,
                    PI,
                );
            }
        }
        let lip = mid + X * s * 20. + Y * 10.9;
        b.show_at(Mat::Tiles, Frame3::at(lip), vec3(1.45, 0.35, 18.8), LAPIS);
        terrain::hanging_vines(
            b,
            lip - Z * 17. - X * s * 1.4,
            lip + Z * 17. - X * s * 1.4,
            -X * s,
            3.6,
            741,
        );
    }
    spring_bed(b, mid - Y * 7.);
}

// Water weeds catch in seams around the old penstock. The passage runs
// between two rows of bronze collars, visible at either water level.
fn spring_bed(b: &mut Builder, floor: Vec3) {
    for side in [-1., 1.] {
        let q = floor + X * side * 3.59;
        for s in [-1., 1.] {
            let foot = q + Z * s * 2.34;
            b.solid_at(
                Mat::PavingDeep,
                Frame3::at(foot + Y * 0.29),
                vec3(0.54, 0.39, 0.62),
            );
            b.buf(Mat::Gold, foot).lathe(
                Frame3::at(foot),
                &[
                    (0.59, 0.61),
                    (0.61, 0.76),
                    (0.35, 0.82),
                    (0.37, 0.92),
                    (0., 0.93),
                ],
                12,
                false,
            );
            // A fallen voussoir in the mud, with the same angled collision.
            for k in 0..3 {
                let center =
                    floor + X * side * (5.26 + k as f32 * 1.9) + Z * s * (4.8 + k as f32 * 0.87);
                let frame = Frame3 {
                    at: center,
                    rot: Quat::from_rotation_y(side * s * 0.67)
                        * Quat::from_rotation_z(side * (k as f32 - 1.) * 0.39),
                };
                b.solid_at(Mat::Stone, frame, vec3(0.97, 0.49 + 0.15 * k as f32, 0.66));
            }
        }
        b.buf(Mat::Gold, q).tube(
            &[q - Z * 4.26 + Y * 0.133, q + Z * 4.28 + Y * 0.133],
            0.12,
            0.118,
            8,
        );
        for k in 0..9 {
            let at = q + Z * (k - 4) as f32 * 0.84 + Y * 0.129;
            b.buf(Mat::Gold, q)
                .tube(&[at - Z * 0.093, at + Z * 0.093], 0.178, 0.178, 10);
        }
    }
    for i in 0..70 {
        let h = |j| terrain::hash(i, 196, j);
        let sign = if i % 2 == 0 { 1. } else { -1. };
        let q = floor + X * sign * (2.48 + h(0) * 2.8) + Z * (h(1) - 0.5) * 16.;
        if (q.z - floor.z).abs() < 1.98 && (q.x - floor.x).abs() > 3.65 {
            continue;
        }
        let mut leaves = Buf::default();
        for k in 0..8 {
            let angle = TAU * h(5 + 3 * k);
            let d = X * angle.sin() + Z * angle.cos();
            let w = Y.cross(d) * (0.059 + 0.08 * h(7 + 3 * k));
            let len = 0.59 + 1.27 * h(6 + 3 * k);
            leaves.tint = vec3(0.24, 0.57, 0.36) + vec3(0.16, 0.27, 0.04) * h(30 + k);
            let point =
                |t: f32| q + d * (0.12 + t * t * 0.52) + Y * (len * t - 0.04) - Z * (0.57 * t * t);
            for j in 0..3 {
                let t = j as f32 / 3.;
                let u = (j + 1) as f32 / 3.;
                let (a, c) = (point(t), point(u));
                let v = w * (1. - t * t);
                let z = w * (1. - u * u);
                leaves.quad(
                    [a - v, a + v, c + z, c - z],
                    w.cross(c - a).normalize_or(Y),
                    [[0., t], [1., t], [1., u], [0., u]],
                    [
                        0.59 + t * 0.33,
                        0.56 + t * 0.37,
                        0.74 + u * 0.26,
                        0.76 + u * 0.24,
                    ],
                );
            }
        }
        b.buf(Mat::Vine, q).append(&leaves, Mat4::IDENTITY);
    }
}

pub(super) fn bed(b: &mut Builder, p: Vec3, r: f32, seed: u32, tall: bool) {
    let island = Island {
        discs: vec![(p + Y * 0.16, r), (p + vec3(1.2, 0.2, 0.7), r * 0.83)],
        depth: if tall {
            4.
        } else if r >= 4.8 {
            6.8
        } else {
            2.3
        },
        bumps: 0.08,
        grass: 0.85,
        seed: seed as f32,
        thickets: if tall {
            vec![(vec2(p.x, p.z), 2.1)]
        } else {
            vec![]
        },
        ..Default::default()
    };
    super::super::cliffs::finish_island(b, &island, 3);
}

// Each voussoir has its own tint and a slightly raised centre. Keep the
// mortar between the voussoirs visible even in the unlit quality preset.
pub(super) fn mosaic(b: &mut Builder, p: Vec3, r: f32) {
    let q = p + Y * 0.055;
    let petals = if p == M {
        12
    } else if p == F {
        5
    } else if p == H {
        10
    } else {
        16
    };
    let rays = if p == A { 8 } else { petals };
    let radial = |t: f32| vec3(t.cos(), 0., t.sin());
    b.buf(Mat::PavingDeep, p)
        .cylinder(Frame3::at(p - Y * 0.042), r, r, 0.069, 48);
    let mut tiles = Buf::default();
    for j in 0..7 {
        let a = r * (0.038 + j as f32 * 0.134) + 0.008;
        let c = a + r * 0.134 - 0.023;
        let n = 8 + j * 8;
        for k in 0..n {
            let phase = (j % 2) as f32 * 0.45;
            let start = TAU * (k as f32 + phase) / n as f32;
            let u = radial(start + 0.01 / c);
            let v = radial(start + TAU / n as f32 - 0.01 / c);
            let t = terrain::hash(j, k, 14);
            let color = if j == 6 {
                if k % 4 == 0 { IVORY } else { VERDIGRIS }
            } else if j == 4 && k % 5 == 0 {
                VERDIGRIS
            } else {
                LAPIS
            };
            tiles.tint = color * (0.72 + 0.34 * t);
            let cap = q + Y * (0.007 + t * 0.01);
            let pts = [q + u * a, cap + v * a, cap + v * c, q + u * c];
            tiles.quad(
                pts,
                Y,
                pts.map(|p| [p.x * 0.28, p.z * 0.28]),
                [0.82, 1., 1., 0.76],
            );
        }
    }
    b.buf(Mat::Marble, p).append(&tiles, Mat4::IDENTITY);
    for (radius, width) in [(0.99, 0.038), (0.84, 0.026), (0.2, 0.025)] {
        ring(b, q + Y * 0.009, X, Z, r * radius, width, Mat::Gold);
    }
    let mut star = Buf::default();
    for k in 0..rays {
        let u = radial(TAU * k as f32 / rays as f32);
        let v = Y.cross(u);
        let tip = if k % 2 == 0 || p == F { 0.8 } else { 0.48 };
        let root = q + Y * 0.043 + u * r * 0.10;
        let edge = q + Y * 0.039 + u * r * tip;
        let crest = q + Y * 0.071 + u * r * 0.26;
        for sign in [-1., 1.] {
            let a = q + Y * 0.042 + u * r * 0.26 + v * (r * 0.047 * sign);
            let points = [root, a, edge, crest];
            let n = (edge - root).cross(crest - a).normalize_or(Y);
            star.tint = if sign < 0. {
                vec3(0.85, 0.61, 0.33)
            } else {
                IVORY
            };
            star.quad(
                points,
                n * n.y.signum(),
                points.map(|p| [p.x * 0.47, p.z * 0.47]),
                [0.67, 0.83, 1., 1.],
            );
        }
    }
    b.buf(Mat::Gold, p).append(&star, Mat4::IDENTITY);
    b.buf(Mat::Gold, q).lathe(
        Frame3::at(q),
        &[(r * 0.148, 0.), (r * 0.124, 0.058), (0., 0.06)],
        24,
        false,
    );
}
pub(super) fn build(b: &mut Builder) {
    super::valley::build(b);
    for (i, p) in [A, J, B, K, C, L, D, M, E, N, F, O, G, H]
        .into_iter()
        .enumerate()
    {
        if [A, B, M, F, H].contains(&p) {
            mosaic(b, p, if p == B { 8. } else { 4.3 });
        }
        for s in [-1., 1.] {
            let seed = 831 + i as u32 * 2 + u32::from(s > 0.);
            let q = p + vec3(s * 8., 0., if p == J { 4.2 } else { -6.6 });
            if [D, G, L, F, M, E, B].contains(&p) {
                continue;
            }
            // Keep the underside of the organ planter clear of the new
            // western stair, including the headroom for an uphill run.
            if p == N && s < 0. {
                bed(b, q + X * 0.64, 2.6, seed, false);
                continue;
            }
            bed(b, q, if p == J { 4.6 } else { 3.9 }, seed, p == J);
            let pos = q + X * s * 1.2;
            if p != J && p != E && p != N {
                terrain::tree(
                    b,
                    pos,
                    5. + (seed % 5) as f32,
                    3.6,
                    if i % 3 == 0 { 0.84 } else { 0.32 },
                    seed,
                );
            }
        }
    }
    // Hinge of the two routes, a brass armillary on a tiled drum.
    for i in 0..8 {
        let a = (i as f32 + 0.5) * PI / 4.;
        let dir = vec3(a.cos(), 0., a.sin());
        let p = B + dir * 13.95;
        b.column(p - Y * 1.12, 11.65, 0.74);
        b.buf(Mat::PavingDeep, p)
            .tube(&[p - Y * 6.7 - dir * 4.4, p - Y * 1.32], 1.55, 1.19, 8);
        b.buf(Mat::Stone, p).tube(
            &[p - dir * 3.6 - Y * 1.65, p + dir * 0.79 - Y * 1.65],
            1.19,
            1.07,
            8,
        );
        b.banner(p - dir * 0.9 + Y * 6.3, -dir, 1.5, 4.3);
        b.buf(Mat::Marble, p).arch(
            Frame3::yaw(
                B + Y * 4.78 + Quat::from_rotation_y(PI / 8.) * dir * 12.89,
                dir_yaw(dir) + PI / 8.,
            ),
            9.8,
            0.8,
            1.,
            0.,
            PI,
        );
    }
    b.buf(Mat::Frieze, B).lathe(
        Frame3::at(B),
        &[
            (12.42, 10.01),
            (14.19, 10.09),
            (14.22, 10.49),
            (13.95, 10.68),
        ],
        48,
        false,
    );
    for (p, d, w) in [(C - Z * 10., Z, 9.), (H + X * 9., X, 6.)] {
        arch(b, p, d, w);
    }
    // Hanging gardens on the slopes beside the first stair and along
    // the limestone channel. Plant in drifts, clear of the running line.
    for (i, p) in [
        J - X * 10. - Z * 14.,
        J - X * 13. + Z * 4.,
        A + X * 19. - Z * 4.,
        K - X * 19. - Z * 8.85,
        K + X * 19. - Z * 11.,
        C + X * 16.5 - Z * 5.,
        L + X * 17. - Z * 6.,
        D - X * 8. + Z * 12.,
    ]
    .into_iter()
    .enumerate()
    {
        let at = p - Y * (1.4 + i as f32 % 3.);
        crag(b, at - Y * 2.1, 5.1, i as f32);
        bed(b, at, 7., 901 + i as u32, false);
        terrain::tree(b, at, 6. + (i % 4) as f32, 4.6, 0.25, 919 + i as u32);
    }
}
