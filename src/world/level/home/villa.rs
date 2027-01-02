//! The old mill has a double-height drying hall between two lower roofs.
//! Spacing, furniture and views differ on the long and short sides.
use super::*;

struct Bay {
    at: Vec3,
    normal: Vec3,
    span: f32,
    height: f32,
    radius: f32,
    sill: f32,
    spring: f32,
}

fn bays() -> Vec<Bay> {
    let mut v = vec![];
    for s in [-1., 1.] {
        let n = Z * s;
        v.push(Bay {
            at: n * 10.,
            normal: n,
            span: 7.64,
            height: 8.96,
            radius: 2.841,
            sill: 0.,
            spring: 3.372,
        });
        for a in [-1., 1.] {
            v.push(Bay {
                at: n * 10. + X * (5.91 * a),
                normal: n,
                span: 4.18,
                height: 8.96,
                radius: 1.225,
                sill: 1.125,
                spring: 4.019,
            });
            v.push(Bay {
                at: n * 7. + X * (-15. + 3.5 * a),
                normal: n,
                span: 7.,
                height: 5.91,
                radius: 1.957,
                sill: 1.873,
                spring: 3.271,
            });
        }
        v.push(Bay {
            at: X * (s * 8.),
            normal: X * s,
            span: 19.45,
            height: 8.975,
            radius: 2.259,
            sill: 0.,
            spring: 3.077,
        });
    }
    v.push(Bay {
        at: X * (-22.),
        normal: -X,
        span: 13.45,
        height: 5.94,
        radius: 1.811,
        sill: 0.,
        spring: 2.802,
    });
    v.push(Bay {
        at: vec3(14., 0., -7.),
        normal: -Z,
        span: 12.,
        height: 5.92,
        radius: 1.778,
        sill: 0.,
        spring: 2.891,
    });
    v.push(Bay {
        at: vec3(20., 0., 4.165),
        normal: X,
        span: 5.12,
        height: 5.915,
        radius: 1.32,
        sill: 1.334,
        spring: 3.085,
    });
    v
}

#[cfg(test)]
pub(in crate::world::level) fn openings() -> Vec<(Vec3, Vec3)> {
    let mut holes: Vec<_> = bays()
        .into_iter()
        .map(|w| {
            let height = (w.spring + w.radius - w.sill) * 0.5;
            (
                w.at + Y * (w.sill + height),
                w.normal.abs() * 0.403
                    + Y * (height + 0.024)
                    + w.normal.cross(Y).abs() * (w.radius + 0.028),
            )
        })
        .collect();
    for w in annexe::ALL {
        for h in w.holes {
            let half = (h.spring + h.rise - h.sill) * 0.5;
            holes.push((w.p(h.at, h.sill + half, 0.), w.half(h.r + 0.03, half + 0.03, w.half + 0.13)));
        }
    }
    holes
}

/// Gabled roof with its ridge along `n`. Where a higher wall stands over the slope at +Z, `abut` gives the X from which on that slope ends
/// there, and how far from the ridge.
fn roof(b: &mut Builder, p: Vec3, n: Vec3, r: f32, len: f32, rise: f32, abut: Option<(f32, f32)>) {
    let x = Y.cross(n);
    let run = r + 1.026;
    let slope = rise / r;
    let rot = Quat::from_rotation_y(dir_yaw(n));
    let d = len + 0.946;
    for s in [-1., 1.] {
        let side = x * s;
        let a = p + Y * rise;
        let eave = p + side * run - Y * (1.026 * slope);
        let q = rot * Quat::from_rotation_z(-s * slope.atan());
        // Parts along the ridge: middle, half of their length, and how far they reach down.
        let cut = abut.filter(|_| side.z > 0.5);
        let parts = match cut {
            Some((x, reach)) => {
                let (lo, hi) = (p.x - d, p.x + d);
                vec![((lo + x) * 0.5 - p.x, (x - lo) * 0.5, run), ((x + hi) * 0.5 - p.x, (hi - x) * 0.5, reach)]
            }
            None => vec![(0., d, run)],
        };
        for (at, half_len, reach) in parts {
            let a = a + n * at;
            let eave = p + n * at + side * reach + Y * (rise - reach * slope);
            let half = vec3(a.distance(eave) * 0.5 + 0.031, 0.179, half_len);
            let f = Frame3 { at: (a + eave) * 0.5, rot: q };
            angled(b, Mat::Wood, f.at, half, q, NUT, 0.048);
            b.hull_at(f, half - Vec3::splat(0.021), Surface::Wood);
            let up = (q * Y) * 0.19;
            annexe::tiles(b, a + up, eave + up + (eave - a).normalize() * if reach < run { 0. } else { 0.12 }, n.abs(), half_len + if reach < run { 0. } else { 0.06 }, 17 + (p.x * 3.) as i32);
        }
        let half = vec3(a.distance(eave) * 0.5 + 0.031, 0.179, d);
        for (h, w, c) in [
            (0., 0.179, PINE),
            (-0.196, 0.054, CLAY),
            (-0.326, 0.137, SEA),
        ] {
            let long = d - 0.103 - h * 0.371;
            let (mid, long) = cut.map_or((0., long), |(x, _)| ((x - p.x - long) * 0.5, (x - p.x + long) * 0.5));
            trim(
                b,
                Mat::Wood,
                eave + n * mid + Y * h,
                n.abs() * long + Y * w + x.abs() * (w + 0.127),
                c,
            );
        }
        for end in [n, -n] {
            if n == X && end.x * p.x < 0. {
                continue;
            }
            // Beside a higher wall the barge board ends there.
            let (half, eave) = match cut {
                Some((_, reach)) => (half.with_x(half.x * reach / run), a + (eave - a) * (reach / run)),
                None => (half, eave),
            };
            let v = end * (d + 0.108 + s * 0.023);
            angled(
                b,
                Mat::Wood,
                (a + eave) * 0.5 + v,
                vec3(half.x, 0.27, 0.161),
                q,
                SEA,
                0.046,
            );
            angled(
                b,
                Mat::Gold,
                (a + eave) * 0.5 + v + end * 0.163,
                vec3(half.x, 0.036, 0.051),
                q,
                BRASS,
                0.016,
            );
            for j in 1..=6 {
                let t = j as f32 / 7.;
                stud(b, a.lerp(eave, t) + v + end * 0.226, end, 0.079);
            }
        }
        // Exposed purlins follow the slope. Their ends are stepped back at the gable.
        for j in 1..=4 {
            if cut.is_some() && j == 4 {
                continue;
            }
            let m = a.lerp(eave, j as f32 * 0.198) - Y * 0.232;
            trim(
                b,
                Mat::Wood,
                m,
                n.abs() * (d - 0.186) + Y * 0.172 + x.abs() * 0.133,
                BARK,
            );
        }
        let count = (2. * len / 1.119).round() as usize;
        for k in 0..=count {
            let t = k as f32 / count as f32;
            let tip = eave + n * ((2. * t - 1.) * (len - 0.266));
            if cut.is_some_and(|(x, _)| tip.x > x - 0.1) {
                continue;
            }
            trim(
                b,
                Mat::Wood,
                tip - side * 0.667 - Y * 0.346,
                x.abs() * 0.748 + Y * 0.143 + n.abs() * 0.097,
                NUT,
            );
            trim(
                b,
                Mat::Wood,
                tip - side * 0.896 - Y * 0.519,
                x.abs() * 0.464 + Y * 0.127 + n.abs() * 0.119,
                PINE,
            );
        }
    }
    // Scribed stucco in the gables. Outside and inside are opaque.
    let peak = p + Y * rise;
    for s in [-1., 1.] {
        let end = n * s;
        let c = p + end * len;
        let mut g = Buf {
            tint: WALL,
            ..Default::default()
        };
        for a in [-1., 1.] {
            let norm = end * a;
            let foot = c + norm * 0.241 - Y * 0.036;
            let q = [foot - x * r, foot + x * r, foot + Y * rise, foot + Y * rise];
            g.quad(
                q,
                norm,
                [[0., 0.], [r * 0.38, 0.], [r * 0.19, 1.], [r * 0.19, 1.]],
                [0.873, 0.873, 1., 1.],
            );
            trim(
                b,
                Mat::Wood,
                c + norm * 0.248 + Y * (0.458 * rise),
                x.abs() * 0.116 + Y * (rise * 0.546) + n.abs() * 0.194,
                BARK,
            );
            for side in [x, -x] {
                let q = c + norm * 0.266;
                girder(
                    b,
                    q + side * (0.618 * r),
                    q + Y * (rise * 0.629),
                    0.098,
                    0.084,
                    Mat::Wood,
                    BARK,
                );
            }
        }
        cast(b, Mat::Plaster, c, &g);
        for (down, over, h, deep, tone) in [(0.159, 0.514, 0.173, 0.387, PINE), (0.391, 0.306, 0.103, 0.424, SEA)] {
            // The higher wall stops them short.
            let (far, near) = (r + over, abut.map_or(r + over, |_| r - 0.03));
            trim(b, Mat::Wood, c - Y * down + Z * ((near - far) * 0.5), x.abs() * ((near + far) * 0.5) + Y * h + n.abs() * deep, tone);
        }
        let tag = peak + end * (d + 0.11);
        turn(
            b,
            Mat::Trim,
            SEA,
            tag,
            &[
                (0., 0.026),
                (0.164, 0.147),
                (0.22, 0.492),
                (0.117, 0.664),
                (0., 1.041),
            ],
            10,
        );
        stud(b, tag + Y * 0.354 + end * 0.198, end, 0.11);
    }
    rod(
        b,
        Mat::Tiles,
        peak - n * (d + 0.172) + Y * 0.272,
        peak + n * (d + 0.172) + Y * 0.272,
        0.235,
        LIME,
    );
}

fn chimney(b: &mut Builder, p: Vec3, h: f32) {
    block(
        b,
        Mat::Stone,
        p + Y * h * 0.5,
        vec3(0.714, h * 0.5, 0.674),
        LIME,
    );
    let cap = p + Y * h;
    for (dy, dx, c) in [
        (-0.384, 0.795, RED),
        (-0.158, 0.879, WALL),
        (0.159, 0.769, BARK),
        (0.43, 0.941, LIME),
    ] {
        block(b, Mat::Stone, cap + Y * dy, vec3(dx, 0.14, dx - 0.053), c);
    }
    for s in [-1., 1.] {
        turn(
            b,
            Mat::Plaster,
            RED,
            cap + X * (0.428 * s),
            &[
                (0.35, 0.53),
                (0.266, 1.071),
                (0.313, 1.086),
                (0.311, 1.251),
                (0.129, 1.213),
                (0.104, 0.729),
            ],
            12,
        );
    }
}

fn braces(b: &mut Builder, at: Vec3, axis: Vec3, w: f32, h: f32, drop: f32) {
    let n = axis.cross(Y);
    let c = at + Y * h;
    trim(
        b,
        Mat::Wood,
        c,
        axis.abs() * w + Y * 0.161 + n.abs() * 0.173,
        BARK,
    );
    for s in [-1., 1.] {
        let d = axis * s;
        let edge = c + d * (w - 0.216);
        let knee = edge - d * 1.0 - Y * drop * 0.45;
        girder(
            b,
            edge - Y * drop,
            edge - d * 2.1,
            0.134,
            0.147,
            Mat::Wood,
            NUT,
        );
        girder(
            b,
            c + d * w,
            c + Y * (w * 0.315),
            0.105,
            0.115,
            Mat::Wood,
            BARK,
        );
        trim(
            b,
            Mat::Trim,
            edge - Y * drop * 0.899,
            axis.abs() * 0.21 + Y * 0.116 + n.abs() * 0.268,
            SEA,
        );
        for v in [-n, n] {
            stud(b, knee + v * 0.179, v, 0.084)
        }
    }
}

// The sunny side grows nasturtiums. On the pool side the lilac hangs
// down over the box. Keep the inside reveal clear of stems and leaves.
fn window_box(b: &mut Builder, at: Vec3, n: Vec3, sill: f32) {
    let d = Y.cross(n);
    let seed = if at.x < -15. { 518 } else { 491 };
    let p = at + Y * (sill - 0.316) + n * 0.583;
    let ext = |x: f32, h: f32, z: f32| d.abs() * x + Y * h + n.abs() * z;
    block(b, Mat::Wood, p, ext(1.634, 0.218, 0.275), RED);
    trim(b, Mat::Trim, p + Y * 0.137, ext(1.729, 0.086, 0.326), CLAY);
    trim(b, Mat::Trim, p - Y * 0.201, ext(1.658, 0.054, 0.298), BARK);
    let lip = p + Y * 0.239;
    trim(b, Mat::Ground, lip, ext(1.513, 0.043, 0.193), BARK);
    for s in [-1., 1.] {
        let arm = p + d * (1.117 * s) - Y * 0.258;
        girder(
            b,
            arm + n * 0.204,
            arm - n * 0.32 - Y * 0.564,
            0.061,
            0.073,
            Mat::Wood,
            PINE,
        );
        trim(b, Mat::Wood, arm + n * 0.064, ext(0.093, 0.051, 0.367), SEA);
        stud(b, arm + Y * 0.234 + n * 0.284, n, 0.058);
    }
    for i in 0..6 {
        let a = lip + d * (i as f32 * 0.518 - 1.296) + Y * 0.067;
        let tone = match (i + seed) % 3 {
            0 => SAFFRON,
            1 => CREAM,
            _ => vec3(0.867, 0.145, 0.263),
        };
        orchard::flowers(b, a, 0.621, tone, seed + i * 27);
    }
    let top = lip + n * 0.331;
    if n == Z {
        arbour::wisteria(b, top - d * 1.462, top + d * 1.463, n, 0.928, seed)
    } else {
        terrain::hanging_vines(b, top - d * 1.412, top + d * 1.416, n, 0.666, seed)
    }
    let foot = at + n * 0.351;
    block(
        b,
        Mat::Stone,
        foot + Y * 0.122,
        ext(3.482, 0.317, 0.119),
        LIME,
    );
    trim(
        b,
        Mat::Wood,
        foot + Y * 0.422,
        ext(3.437, 0.064, 0.162),
        SEA,
    );
    for k in 0..5 {
        let spot = foot + d * (k as f32 * 1.35 - 2.754) + n * 0.387;
        terrain::bush(
            b,
            spot,
            0.419 + 0.193 * terrain::hash(k, 512, 7),
            0.331,
            seed + k as u32,
        );
    }
}

fn shutters(b: &mut Builder, p: Vec3, n: Vec3, w: f32, h: f32) {
    let side = Y.cross(n);
    for s in [-1., 1.] {
        let d = side * s;
        let a = p + d * (w + 0.841) + n * 0.379;
        let ext = |t: f32, y: f32, k: f32| side.abs() * t + Y * y + n.abs() * k;
        block(b, Mat::Wood, a, ext(0.488, h, 0.089), PINE);
        for y in [h - 0.117, -h + 0.117] {
            trim(
                b,
                Mat::Wood,
                a + Y * y + n * 0.089,
                ext(0.51, 0.086, 0.074),
                MINT,
            );
            for k in [-1., 1.] {
                stud(b, a + Y * y + n * 0.155 + d * (0.35 * k), n, 0.05)
            }
        }
        for j in -4..=4 {
            let y = h * 0.171 * j as f32;
            trim(
                b,
                Mat::Wood,
                a + Y * y + n * 0.092,
                ext(0.386, h * 0.069, 0.047),
                SEA,
            )
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    // Bring the boom in before turning through a jamb. Leave the player's yaw free.
    for (x, u) in [(-22.83, -6.14), (6.14, 21.436)] {
        b.level.camera_hints.push(crate::world::CameraHint {
            min: vec3(x, -0.4, -7.26),
            max: vec3(u, 5., 7.26),
            dir: Vec3::ZERO,
            dist: 3.001,
            fov: 0.983,
        });
    }
    floor(
        b,
        vec3(-8., -0.321, -10.),
        vec3(8., 0., 10.),
        Mat::Paving,
        LIME,
    );
    floor(
        b,
        vec3(-22., -0.311, -7.),
        vec3(-8., 0., 7.),
        Mat::Wood,
        vec3(0.798, 0.537, 0.344),
    );
    floor(
        b,
        vec3(8., -0.319, -7.),
        vec3(20., 0., 7.),
        Mat::Wood,
        vec3(0.774, 0.493, 0.319),
    );
    for bay in bays() {
        let Bay {
            at,
            normal,
            span,
            height,
            radius,
            sill,
            spring,
        } = bay;
        if at.x == 8. {
            // Its wall has another door, to the rooms where she lives.
            annexe::HALL_EAST.raise(b);
            dress(b, at, normal, radius, sill, spring);
        } else {
            opening(b, at, normal, span, height, radius, sill, spring);
        }
        if at.x < -8.5 && sill > 0. {
            shutters(b, at + Y * (spring + sill) * 0.5, normal, radius, 0.876);
            window_box(b, at, normal, sill);
        }
        if sill == 0. {
            for s in [-1., 1.] {
                let d = normal.cross(Y) * s;
                let where_ = at + d * (radius + 0.954);
                for side in [-normal, normal] {
                    let foot = where_ + side * 0.58;
                    if at.x == -22. && side == -X {
                        block(
                            b,
                            Mat::Wood,
                            foot + Y * 3.871,
                            vec3(0.419, 0.294, 0.298),
                            SEA,
                        );
                    }
                    trim(
                        b,
                        Mat::Wood,
                        foot + Y * 4.008,
                        side.abs() * 0.358 + Y * 0.09 + d.abs() * 0.064,
                        BARK,
                    );
                    hanging_lamp(b, foot + Y * 3.462 + side * 0.263, 0.551, 0.251);
                }
            }
        }
    }
    // The stepped returns of the hidden library.
    for (za, zb) in [(-6.725, -4.085), (-0.915, 1.605)] {
        block(
            b,
            Mat::Plaster,
            vec3(20., 2.962, (za + zb) * 0.5),
            vec3(0.27, 2.962, (zb - za) * 0.5),
            WALL,
        );
    }
    block(
        b,
        Mat::Plaster,
        vec3(20., 4.632, -2.5),
        vec3(0.278, 1.297, 1.585),
        WALL,
    );
    for s in [-1., 1.] {
        let z = Z * s;
        for x in [-7.872, 7.872] {
            let at = X * x + z * 9.878;
            // In the lobby its inner side ends in the wall, up to the roof over that.
            let lobby = x > 0. && s > 0.;
            if lobby {
                block(b, Mat::Wood, vec3(7.83, 1.9345, at.z), vec3(0.426, 1.9855, 0.514), PINE);
                block(b, Mat::Wood, vec3(7.872, 6.4045, at.z), vec3(0.468, 2.4845, 0.514), PINE);
            } else {
                block(b, Mat::Wood, at + Y * 4.419, vec3(0.468, 4.47, 0.514), PINE);
            }
            for (m, c, h, w) in [
                (Mat::Marble, LIME, 0.469, 0.527),
                (Mat::Wood, SEA, 7.869, 0.552),
            ] {
                if lobby && h < 1. {
                    block(b, m, vec3(7.8035, h, at.z), vec3(0.4585, 0.487, w + 0.041), c);
                    trim(b, Mat::Trim, vec3(7.769, h + 0.456, at.z), vec3(0.499, 0.1, w + 0.116), BRASS);
                    continue;
                }
                block(b, m, at + Y * h, vec3(w, 0.487, w + 0.041), c);
                trim(
                    b,
                    Mat::Trim,
                    at + Y * (h + 0.456),
                    vec3(w + 0.075, 0.1, w + 0.116),
                    BRASS,
                );
            }
        }
        for x in [-22.0f32, 20.] {
            if x > 0. && s > 0. {
                continue;
            }
            let d = x.signum();
            let at = vec3(x - d * 0.082, 0., s * 6.91);
            block(b, Mat::Wood, at + Y * 2.866, vec3(0.434, 3., 0.451), SEA);
            block(
                b,
                Mat::Marble,
                at + Y * 0.338,
                vec3(0.513, 0.491, 0.526),
                WALL,
            );
            trim(
                b,
                Mat::Stone,
                at + Y * 0.821,
                vec3(0.561, 0.128, 0.573),
                LIME,
            );
        }
        for a in [-1., 1.] {
            let at = vec3(5.681 * a, 0., s * 10.);
            for y in [5.894, 6.076] {
                trim(
                    b,
                    Mat::Wood,
                    at + Y * y,
                    vec3(1.846, 0.071, 0.332),
                    SEA,
                );
            }
        }
        for z in [-8.276, 8.276] {
            if s * z > 0. && s > 0. {
                continue;
            }
            let at = vec3(8. * s, 0., z);
            block(b, Mat::Wood, at + Y * 4.322, vec3(0.476, 4.38, 0.149), PINE);
        }
        trim(
            b,
            Mat::Wood,
            X * (8. * s) + Y * 8.027,
            vec3(0.417, 0.234, 9.721),
            SEA,
        );
        trim(
            b,
            Mat::Gold,
            X * (8. * s) + Y * 7.798,
            vec3(0.443, 0.043, 9.725),
            BRASS,
        );
    }
    roof(b, Vec3::ZERO + Y * 8.96, Z, 8., 10., 2.876, None);
    roof(b, vec3(-15.525, 5.91, 0.), X, 7., 6.515, 2.037, None);
    roof(b, vec3(14.525, 5.92, 0.), X, 7., 5.515, 2.037, Some((annexe::W - masonry::THICK, 6.72)));
    for z in [-7.074, 0., 7.074] {
        braces(b, Z * z, X, 7.848, 7.325, 2.753)
    }
    for x in [-19.13, -15., -10.968, 10.916, 16.912] {
        braces(b, X * x, Z, 6.844, 5.136, 1.367)
    }
    chimney(b, vec3(18.754, 0., -5.713), 8.346);
    chimney(b, vec3(-9.547, 0., -5.883), 9.187);
}
