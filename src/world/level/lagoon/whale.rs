//! A mother and calf cross the beam. The torso follows a ballistic arc
//! between water contacts. Flukes, tailstock and both pectorals have
//! independent joints, and the splash rings stay at the sea surface.
use super::*;
use stone::ball;
pub(super) const TIME: f32 = 10.36;
pub(super) const WATER: f32 = -4.17;
const SURFACE: Vec3 = vec3(45., WATER, 256.);
const INK: Vec3 = vec3(0.073, 0.122, 0.231);
const BELLY: Vec3 = vec3(0.87, 0.946, 0.992);
const DEEP: Vec3 = vec3(0.065, 0.318, 0.412);
const SPLASHES: [(f32, f32, f32); 3] = [(2.52, -14., 1.), (5.96, 14., 1.), (7.64, 19., 0.61)];

pub(super) struct Orca {
    hull: usize,
    back: usize,
    tail: usize,
    flippers: [usize; 2],
    calf: usize,
    foam: usize,
    spray: usize,
    drop: usize,
}

// Ring normals follow the slope of the back and the fullness of the
// belly. Rows on either side of a marking share normals at the seam.
fn loft(m: &mut Model, section: &[(f32, f32, f32, f32)], front: bool) {
    let steps = if front { 10 } else { 4 };
    let around = if front { 68 } else { 36 };
    let g = buf(m, Mat::Cloth);
    let point = |i: usize| {
        let (x, y, r, d) = section[i];
        vec4(x, y, r, d)
    };
    let row = |k: usize| {
        let i = (k / steps).min(section.len() - 2);
        let f = (k - i * steps) as f32 / steps as f32;
        let prev = point(i.saturating_sub(1));
        let a = point(i);
        let b = point(i + 1);
        let next = point((i + 2).min(section.len() - 1));
        a.lerp(b, f)
            + f * (1. - f) * ((b - prev) * 0.5 - (b - a)).lerp((b - a) - (next - a) * 0.5, f)
    };
    let end = steps * (section.len() - 1);
    let base = g.verts.len() as u32;
    for i in 0..=end {
        let q = row(i);
        let s = row((i + 1).min(end)) - row(i.saturating_sub(1));
        for j in 0..around {
            let a = j as f32 * TAU / around as f32;
            let h = a.cos();
            let p = vec3(q.x, q.y + q.z * h, q.w * a.sin());
            let along = vec3(s.x, s.y + s.z * h, s.w * a.sin());
            let lat = vec3(0., -q.z * a.sin(), q.w * h);
            let n = lat.cross(along).normalize_or_zero();
            let belly = ((-0.548 + 0.143 * (q.x * 0.7 + 2.1).sin() - h) * 8.4 + 0.43).clamp(0., 1.);
            let spot = (((q.x - 5.03) / 1.73).powi(2)
                + ((h - 0.26 + 0.049 * (q.x - 5.)) / 0.174).powi(2))
            .sqrt();
            let bib = if front {
                ((1. - spot) * 5.4).clamp(0., 1.)
            } else {
                0.
            };
            let saddle = if front {
                (1. - ((q.x + 1.05 - h * 1.42) * 0.66).powi(2) - ((h - 0.71) * 2.39).powi(2))
                    .clamp(0., 1.)
            } else {
                0.
            };
            let color = DEEP
                .lerp(INK, (h + 0.45).clamp(0., 1.))
                .lerp(vec3(0.367, 0.584, 0.712), saddle)
                .lerp(BELLY, belly.max(bib));
            g.vert(p, n, [q.x * 0.119, j as f32 / 15.], color, 0.);
        }
    }
    for i in 0..end as u32 {
        for j in 0..around {
            let a = base + i * around + j;
            let z = base + i * around + (j + 1) % around;
            g.tri(a, z, z + around);
            g.tri(a, z + around, a + around);
        }
    }
}
fn flipper(m: &mut Model, sign: f32, fin: bool) {
    let arm = if fin { vec3(0., 0., sign) } else { Y };
    let thick = if fin { Y } else { Z };
    let v = if fin { 1. } else { 0.78 };
    let mut shape = Buf {
        tint: INK,
        ..Default::default()
    };
    let rows = [
        (0., 0.15, 1.04, 0.34),
        (0.71, -0.06, 1.24, 0.29),
        (1.51, -0.58, 1.17, 0.26),
        (2.59, -1.19, 0.87, 0.21),
        (3.28, -1.96, 0.51, 0.13),
        (3.81, -2.64, 0.018, 0.023),
    ];
    for (l, r) in rows.windows(2).enumerate() {
        let ring = |i: usize, j: usize| {
            let a = TAU * j as f32 / 14.;
            let (d, x, w, h) = r[i];
            arm * (d * v) + X * (x + w * a.cos()) + thick * (a.sin() * h)
        };
        for j in 0..14 {
            let verts = [ring(0, j), ring(1, j), ring(1, j + 1), ring(0, j + 1)];
            let face = (verts[1] - verts[0]).cross(verts[3] - verts[0]);
            let avg = verts.iter().copied().sum::<Vec3>() * 0.25;
            let dot = (avg - arm * avg.dot(arm) - X * (r[0].1 + r[1].1) * 0.5).dot(face);
            let normal = face.normalize_or_zero() * if dot < 0. { -1. } else { 1. };
            shape.tint = if fin && j > 7 && l != 4 {
                BELLY
            } else if j == 0 {
                DEEP
            } else {
                INK
            };
            shape.quad(
                verts,
                normal,
                [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                [1.; 4],
            );
        }
    }
    buf(m, Mat::Cloth).append(&shape, Mat4::IDENTITY);
}

pub(super) fn build(b: &mut Builder) -> Orca {
    let mut head = Model::new();
    loft(
        &mut head,
        &[
            (-4.52, 0., 1.37, 1.32),
            (-3.39, 0., 1.81, 1.68),
            (-1.81, 0.16, 2.14, 2.01),
            (-0.31, 0.16, 2.39, 2.29),
            (1.54, 0.19, 2.61, 2.48),
            (3.73, 0.28, 2.69, 2.53),
            (5.45, 0.41, 2.49, 2.41),
            (6.68, 0.34, 2.11, 2.08),
            (7.71, 0.23, 1.81, 1.79),
            (8.63, 0.11, 1.43, 1.48),
            (9.19, 0.079, 0.86, 1.09),
            (9.54, 0.02, 0.388, 0.6),
            (9.62, 0.01, 0.013, 0.014),
        ],
        true,
    );
    for side in [-1., 1.] {
        let q = vec3(6.28, 0.11, side * 2.22);
        let eye = buf(&mut head, Mat::Wood);
        eye.tint = INK;
        ball(eye, q, 0.245);
        ball(buf(&mut head, Mat::Trim), q + Z * side * 0.19, 0.126);
        ball(buf(&mut head, Mat::Glow), q + Z * side * 0.296, 0.057);
        let lip = buf(&mut head, Mat::Cloth);
        lip.tint = INK;
        lip.tube(
            &[
                vec3(5.76, -0.35, 2.3 * side),
                vec3(7.28, -0.51, 1.81 * side),
                vec3(8.66, -0.28, 1.48 * side),
                vec3(9.42, -0.15, 0.85 * side),
                vec3(9.61, -0.137, 0.),
            ],
            0.072,
            0.051,
            8,
        );
        let stroke = buf(&mut head, Mat::Cloth);
        stroke.tint = BELLY;
        stroke.tube(
            &[
                vec3(-2.91, -1.04, 1.4 * side),
                vec3(-0.91, -0.71, 2.19 * side),
                vec3(1.48, -1.44, 1.86 * side),
            ],
            0.28,
            0.256,
            11,
        );
    }
    let mut fin = Model::new();
    flipper(&mut fin, 1., false);
    for (mat, g) in fin {
        buf(&mut head, mat).append(&g, Mat4::from_translation(vec3(0.15, 2.08, 0.)));
    }
    let mut back = Model::new();
    loft(
        &mut back,
        &[
            (-3.74, 0., 0.71, 0.61),
            (-2.3, 0., 0.94, 0.86),
            (-1.09, 0., 1.27, 1.18),
            (0., 0., 1.68, 1.57),
            (1.09, 0., 1.54, 1.41),
        ],
        false,
    );
    let mut tail = Model::new();
    loft(
        &mut tail,
        &[
            (-3.26, 0., 0.21, 0.32),
            (-2.83, 0., 0.37, 0.39),
            (-1.99, 0., 0.56, 0.54),
            (-0.78, 0., 0.72, 0.63),
            (0.43, 0., 0.87, 0.71),
            (0.81, 0., 0.46, 0.46),
        ],
        false,
    );
    for side in [-1., 1.] {
        let mut fin = Model::new();
        flipper(&mut fin, side, true);
        for (mat, g) in fin {
            buf(&mut tail, mat).append(&g, Mat4::from_translation(-X * 2.24));
        }
    }
    let mut baby = Model::new();
    for (part, x) in [(&head, 0.), (&back, -4.17), (&tail, -7.58)] {
        for (m, g) in part {
            buf(&mut baby, *m).append(
                g,
                Mat4::from_scale(Vec3::splat(0.476)) * Mat4::from_translation(X * x),
            );
        }
    }
    market::relief(b, &baby);
    let flippers = [-1., 1.].map(|s| {
        let mut m = Model::new();
        flipper(&mut m, s, true);
        b.model(m)
    });
    let mut foam = Model::new();
    // Broken wake with displaced crests. Leave dark patches between the
    // pieces, so it reads as spray against the surface at every angle.
    for i in 0..32 {
        let g = buf(&mut foam, Mat::Cloth);
        let tint = terrain::hash(107, i, 16);
        g.tint = BELLY.lerp(SEA, tint * 0.53);
        let angle = i as f32 * 2.41;
        let radius = 1.67 + 4.11 * terrain::hash(69, i, 5);
        let arc: Vec<_> = (0..=8)
            .map(|k| {
                let a = angle + k as f32 * 0.063;
                let h = terrain::hash(i, k, 789);
                let r = radius + 0.56 * h;
                vec3(a.cos() * r * 1.43, h * 0.235, a.sin() * r * 0.93)
            })
            .collect();
        g.tube(&arc, 0.057 + 0.147 * tint, 0.039, 6);
    }
    let mut spray = Model::new();
    let g = buf(&mut spray, Mat::Cloth);
    g.tint = BELLY;
    for i in 0..8 {
        let k = i as f32 * 0.84;
        let d = vec3(k.cos(), 0., k.sin());
        g.tube(
            &[
                d * 0.26,
                d * (0.56 + 0.16 * k) + Y * (1.11 + 0.51 * k),
                d * (2.06 + 0.11 * k) + Y * (1.24 + 0.62 * k),
            ],
            0.337,
            0.03,
            7,
        );
    }
    let mut drop = Model::new();
    ball(buf(&mut drop, Mat::Cloth), Vec3::ZERO, 0.185);
    Orca {
        hull: b.model(head),
        back: b.model(back),
        tail: b.model(tail),
        flippers,
        calf: b.model(baby),
        foam: b.model(foam),
        spray: b.model(spray),
        drop: b.model(drop),
    }
}

fn location(t: f32) -> Vec3 {
    let time = t - 4.44;
    SURFACE
        + vec3(
            time * 8.48,
            12.26 - 4.905 * time * time,
            3.11 * (time * 0.53).sin(),
        )
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let (eye, target, fov) = if reduced {
        (SURFACE + vec3(5., 15.7, -33.), SURFACE + Y * 4.14, 0.86)
    } else if t < 1.86 {
        let p = H + vec3(0., 1.52, 9.13);
        (
            p + vec3(4. - 0.72 * t, 1.75, -4.25),
            p + vec3(-0.69, -0.3, 0.93),
            0.9,
        )
    } else if t < 6.48 {
        let q = location(t);
        let focus = q.with_y(q.y.max(WATER) + 2.82);
        (
            SURFACE + vec3(14.73 - (t - 1.86) * 3.18, 5.19 + (t - 1.86) * 0.51, -29.15),
            SURFACE.lerp(focus, 0.72) + Y * 0.88,
            0.866,
        )
    } else {
        let q = SURFACE + vec3(17.35, WATER + 5.6, 4.);
        (
            SURFACE + vec3(-10.41, 12.6 + (t - 6.48) * 1.8, -28.73),
            q + X * ((t - 6.48) * 1.02),
            0.85,
        )
    };
    *c = Camera {
        eye,
        target,
        fov_y: fov,
        ..Default::default()
    };
}
impl Orca {
    pub(super) fn draw(&self, s: &Tide, _time: f32, mut put: impl FnMut(usize, Vec3, Quat)) {
        let Some(t) = s.stroke else {
            return;
        };
        if (1.75..7.02).contains(&t) {
            let yaw = Quat::from_rotation_y(0.16 * (t - 4.44));
            let roll = Quat::from_rotation_x(-0.31 + 0.42 * ((t - 2.23) * 1.09).sin());
            let body = yaw * Quat::from_rotation_z((-9.81 * (t - 4.63) / 9.23).atan()) * roll;
            let p = location(t);
            put(self.hull, p, body);
            let tail_base = p - body * X * 4.07;
            let spine = body * Quat::from_rotation_z(0.314 * (t * 3.71).sin());
            put(self.back, tail_base, spine);
            put(
                self.tail,
                tail_base - spine * X * 3.61,
                spine * Quat::from_rotation_z(0.51 * (t * 3.71 - 0.84).sin()),
            );
            for (i, d) in [-1., 1.].into_iter().enumerate() {
                let anchor = p + body * vec3(2.96, -0.91, d * 2.051);
                put(
                    self.flippers[i],
                    anchor,
                    body * Quat::from_rotation_x(d * (0.27 + 0.31 * (t * 2.34).sin())),
                );
            }
        }
        if t > 5.21 {
            let a = t - 7.24;
            let p = SURFACE + vec3(16. + a * 8.34, 4.62 - 4.905 * a * a, 6.92);
            put(
                self.calf,
                p,
                Quat::from_rotation_z((-a * 1.21).atan()) * Quat::from_rotation_x(0.23),
            );
        }
        for (j, (impact, shift, scale)) in SPLASHES.into_iter().enumerate() {
            let dt = t - impact;
            if !(0.0..3.26).contains(&dt) {
                continue;
            }
            let center = SURFACE + X * shift + Z * (if j == 2 { 6.71 } else { shift * 0.13 });
            let wave = (dt * 1.4).min(1.) * (1. - dt / 3.26);
            put(
                self.foam,
                center + Y * (0.18 + (dt * 4.).sin() * 0.09),
                Quat::from_rotation_y(dt * 0.125),
            );
            for k in 0..38 {
                let angle = k as f32 * 2.39;
                let d = vec3(angle.cos(), 0., angle.sin());
                let h = terrain::hash(k, 21, j as i32);
                let speed = scale * (6. + 6.71 * h);
                let pt = center
                    + d * (1.32 + dt * (2.26 + 5.17 * h))
                    + Y * (speed * dt - 4.905 * dt * dt);
                if pt.y > WATER {
                    put(self.drop, pt, Quat::IDENTITY);
                }
                if k % 4 == 0 {
                    let p = center
                        + d * (2.47 + dt * 2.31)
                        + Y * (wave * (1. + h) * 4.46 - 3.29 - 1.92 * dt);
                    put(self.spray, p, Quat::from_rotation_y(angle));
                }
            }
        }
    }
}
