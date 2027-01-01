//! Both beds pivot around a horizontal axle. Cells, stops, seed and the
//! overhead inspection view all use the same local coordinate system.
use super::*;
use puzzle::{BEDS, Bed};
use sculpture::{blade, oval};
use works::{Solid, solid_model};

const TRACK: f32 = 10.291;
fn at(i: usize) -> Vec3 {
    [E, O][i] + vec3(0., 2.965, 11.469)
}
fn cell(bed: Bed, k: usize) -> Vec3 {
    let n = bed.size;
    let step = TRACK / n as f32;
    let x = k % n;
    let y = k / n;
    vec3(
        (x as f32 + 0.5) * step - TRACK * 0.5,
        0.,
        (y as f32 + 0.5) * step - TRACK * 0.5,
    )
}
#[derive(Default)]
pub(super) struct Nursery {
    trays: [Solid; 2],
    ball: Solid,
    bloom: usize,
    hanging: [Solid; 2],
    hook: Solid,
    cord: [usize; 3],
}
fn tray(b: &mut Builder, i: usize) -> Solid {
    let bed = BEDS[i];
    let p = at(i);
    let r = TRACK * 0.5;
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        -Y * 0.41,
        vec3(r + 0.183, 0.241, r + 0.178),
        MOSS,
    );
    for s in [-1., 1.] {
        // The bronze collar rides in a stone pedestal.
        let pivot = p + X * s * (r + 0.745);
        let q = pivot.with_y(p.y - 3.071);
        tube(b, q, pivot, 0.551, Mat::Stone, LIME);
        tube(
            b,
            pivot - X * 0.414,
            pivot + X * 0.421,
            0.492,
            Mat::Trim,
            INK,
        );
        let mut edge = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut edge, pivot + X * s * 0.417, X, 0.465, 0.097, 15);
        cast(b, Mat::Gold, pivot, &edge);
        for (u, v) in [(X, Z), (Z, X)] {
            let a = u * s * (r + 0.108);
            box_at(
                &mut m,
                Mat::Trim,
                a + Y * 0.064,
                v * (r + 0.061) + u * 0.129 + Y * 0.401,
                INK,
            );
            let c = a + Y * 0.476;
            part(&mut m, Mat::Gold, BRASS).tube(&[c - v * 5.368, c + v * 5.367], 0.081, 0.083, 8);
        }
    }
    let step = TRACK / bed.size as f32;
    let h = step * 0.482;
    for (k, &mark) in bed.stone.iter().enumerate() {
        let a = cell(bed, k);
        let col = if (k % bed.size + k / bed.size) % 2 == 0 {
            vec3(0.152, 0.352, 0.363)
        } else {
            vec3(0.136, 0.283, 0.329)
        };
        box_at(&mut m, Mat::Marble, a - Y * 0.101, vec3(h, 0.106, h), col);
        match mark {
            b'#' => {
                box_at(
                    &mut m,
                    Mat::Stone,
                    a + Y * 0.432,
                    vec3(h * 0.968, 0.477, h * 0.967),
                    LIME,
                );
                box_at(
                    &mut m,
                    Mat::Trim,
                    a + Y * 0.851,
                    vec3(h * 1.027, 0.097, h * 1.028),
                    BRASS,
                );
                let g = part(&mut m, Mat::Gold, INK);
                for s in [-1., 1.] {
                    let v = (X * s + Z) * h * 0.697;
                    g.tube(&[a + Y * 0.953 + v, a + Y * 0.953 - v], 0.063, 0.061, 7);
                }
            }
            b's' => {
                ring(
                    part(&mut m, Mat::Gold, LIME),
                    a + Y * 0.044,
                    Y,
                    0.534,
                    0.042,
                    22,
                );
            }
            b'1'..=b'3' => {
                // One, two or three veins survive on each inlay. Light the
                // fruit permanently only after the ball comes to rest here.
                let g = part(&mut m, Mat::Cloth, MINT);
                blade(g, a - (X + Z) * 0.51, a + (X + Z) * 0.49, Y, 0.526, 0.091);
                let n = (mark - b'0') as usize;
                let g = part(&mut m, Mat::Gold, LIME);
                for j in 0..n {
                    let v = a + Y * 0.139 + X * (j as f32 - (n - 1) as f32 * 0.5) * 0.223;
                    g.tube(&[v - Z * 0.242, v + Z * 0.242], 0.062, 0.062, 8)
                }
                ring(g, a + Y * 0.046, Y, h * 0.887, 0.035, 19);
            }
            _ => {}
        }
    }
    lamp(
        b,
        p + vec3(2.786, 4.856, 2.179),
        vec3(1.272, 2.631, 2.207),
        8.772,
    );
    solid_model(b, m)
}

fn seeds(b: &mut Builder, w: &mut Nursery) {
    for (i, m) in w.trays.iter_mut().enumerate() {
        *m = tray(b, i)
    }
    let mut ball = Model::new();
    oval(
        part(&mut ball, Mat::Gold, vec3(1., 0.548, 0.083)),
        Vec3::ZERO,
        Vec3::splat(0.549),
        Quat::IDENTITY,
        22,
    );
    let g = part(&mut ball, Mat::Glow, vec3(1., 0.747, 0.293));
    for n in [X, Y, Z] {
        ring(g, Vec3::ZERO, n, 0.528, 0.049, 21)
    }
    w.ball = solid_model(b, ball);
    let mut bloom = Model::new();
    let g = part(&mut bloom, Mat::Glow, MINT);
    ring(g, Y * 0.083, Y, 0.597, 0.075, 17);
    for k in 0..5 {
        let v = Quat::from_rotation_y(k as f32 * TAU / 5.) * X;
        blade(
            g,
            Y * 0.093 + v * 0.371,
            Y * 0.263 + v * 0.74,
            Y,
            0.142,
            0.091,
        );
    }
    w.bloom = b.model(bloom)
}

fn weave(b: &mut Builder, full: bool) -> Solid {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Wood, vec3(1., 0.833, 0.467));
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.538),
            (0.48, -0.538),
            (0.787, -0.211),
            (0.891, 0.369),
            (0.809, 0.366),
            (0.691, -0.163),
            (0.461, -0.443),
            (0., -0.446),
        ],
        16,
        true,
    );
    for (j, r) in [0.495, 0.66, 0.759, 0.811, 0.834, 0.857, 0.88, 0.904]
        .into_iter()
        .enumerate()
    {
        ring(
            g,
            Y * (j as f32 * 0.126 - 0.507),
            Y,
            r,
            if j == 7 { 0.098 } else { 0.043 },
            16,
        )
    }
    let edge = part(&mut m, Mat::Trim, BRASS);
    for i in 0..12 {
        let d = Quat::from_rotation_y(i as f32 * TAU / 12.) * X;
        edge.tube(
            &[
                d * 0.502 - Y * 0.527,
                d * 0.808 - Y * 0.17,
                d * 0.918 + Y * 0.38,
            ],
            0.054,
            0.047,
            6,
        );
        if i % 3 == 0 {
            edge.tube(&[d * 0.923 + Y * 0.364, Y * 1.928], 0.064, 0.05, 7)
        }
    }
    ring(edge, Y * 1.91, Z, 0.188, 0.053, 10);
    if full {
        for j in 0..5 {
            let d = Quat::from_rotation_y(j as f32 * TAU / 5.) * Z;
            let at = d * 0.408 + Y * 0.374;
            oval(
                part(&mut m, Mat::Cloth, if j % 2 == 0 { COPPER } else { BRASS }),
                at,
                vec3(0.32, 0.429, 0.324),
                Quat::IDENTITY,
                9,
            );
            blade(
                part(&mut m, Mat::Marble, MOSS),
                at + Y * 0.352,
                at - d * 0.269 + Y * 1.049,
                d,
                0.123,
                0.098,
            );
        }
    }
    solid_model(b, m)
}
fn pivot(at: Vec3, i: usize) -> Vec3 {
    at + vec3((i as f32 - 1.) * 3.06, 8.049, 8.533)
}
fn baskets(b: &mut Builder, w: &mut Nursery) {
    w.hanging = [weave(b, false), weave(b, true)];
    let mut m = Model::new();
    let hook = part(&mut m, Mat::Trim, BRASS);
    hook.tube(
        &[
            Y * 1.649 + X * 0.223,
            Y * 1.571 + X * 0.147,
            Y * 1.623 - X * 0.163,
            Y * 1.93 - X * 0.17,
            Y * 2.356 + X * 0.088,
            Y * 2.423 + Z * 1.837,
        ],
        0.081,
        0.141,
        9,
    );
    ring(hook, Y * 1.912, Z, 0.274, 0.069, 12);
    w.hook = solid_model(b, m);
    for (i, &h) in [1.493, 1.511, 2.597].iter().enumerate() {
        let r = [0.136, 0.087, 0.041][i];
        let mut cord = Model::new();
        part(&mut cord, Mat::Wood, BRASS).tube(&[Vec3::ZERO, Y * h], r, r, 7);
        w.cord[i] = b.model(cord);
    }
    for place in [L, BASKETS] {
        let q = pivot(place, 1);
        if place == L {
            let p = q + Z * 1.82;
            tube(b, p - Y * 2.469, p, 0.139, Mat::Trim, INK);
            tube(b, q, p, 0.162, Mat::Wood, LIME)
        }
        for s in [-1., 1.] {
            let p = q + X * s * 4.712;
            let toe = p.with_y(place.y - 0.394);
            tube(b, toe, p, 0.341, Mat::Wood, LIME);
            tube(b, toe, p - Y * 6.738, 0.467, Mat::Trim, BRASS);
            for z in [-1., 1.] {
                girder(
                    b,
                    p - Y * 1.986,
                    p - X * 1.586 * s + Z * 0.311 * z,
                    0.126,
                    0.203,
                    Mat::Wood,
                    LIME,
                )
            }
            lamp(
                b,
                p - X * 1.14 * s - Y * 0.983 - Z * 1.108,
                vec3(1.478, 0.948, 0.367),
                4.223,
            );
        }
        girder(
            b,
            q - X * 5.489,
            q + X * 5.481,
            0.45,
            0.367,
            Mat::Wood,
            LIME,
        );
        for i in 0..3 {
            let p = pivot(place, i);
            let mut rim = Buf {
                tint: BRASS,
                ..Default::default()
            };
            ring(&mut rim, p, Z, 0.591, 0.108, 15);
            cast(b, Mat::Gold, p, &rim);
            tube(
                b,
                p - Z * 0.592,
                p + Z * 0.648,
                0.544,
                Mat::Cloth,
                controls::COLOURS[i],
            );
            for j in 0..=i {
                let a = p - Z * 0.61 + X * (j as f32 - i as f32 * 0.5) * 0.142;
                rod(b, Mat::Gold, a - Y * 0.224, a + Y * 0.224, 0.039, LIME)
            }
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Nursery) {
    seeds(b, w);
    baskets(b, w)
}

// Pivot through a small angle, roll in the trough and catch on the
// raised stop. A return lifts the seed over all the intervening walls.
struct Motion {
    tilt: Quat,
    seat: Vec3,
    spin: Quat,
    fruit: u8,
}
fn motion(i: usize, c: &City, f: &Keys) -> Motion {
    let bed = BEDS[i];
    let seed = bed.read(f);
    let mut seat = cell(bed, seed.at) + Y * 0.556;
    let mut tilt = Quat::from_rotation_x(-0.386);
    let mut spin = Quat::IDENTITY;
    let mut fruit = seed.passed;
    if let Some((n, prev, next, t)) = c.roll
        && i == n
    {
        let slide = city::ease((t - 0.108) / 0.896);
        let d = cell(bed, next.at) - cell(bed, prev.at);
        let lift = (slide * PI).sin().max(0.);
        let reset = c.start.is_some_and(|(key, j, _)| key == bed.key && j == 4);
        if t < 0.904 {
            fruit = prev.passed
        }
        seat -= d * (1. - slide);
        if reset {
            seat += Y * (lift.sqrt() * 2.656);
        } else {
            let axis = Y.cross(d).normalize_or_zero();
            if axis.length_squared() > 0.5 {
                tilt *= Quat::from_axis_angle(axis, 0.119 * (t * PI / 1.21).sin());
                spin = Quat::from_axis_angle(axis, slide * d.length() / 0.549);
            }
        }
    }
    Motion {
        tilt,
        seat,
        spin,
        fruit,
    }
}

fn move_baskets(c: &City, t: f32, f: &Keys, mut put: impl FnMut(bool, Vec3, Quat, bool, Vec3)) {
    for (place, retainer, j) in [(L, Vine, 1), (BASKETS, Basket, 2)] {
        for i in 0..3 {
            let q = pivot(place, i);
            let fixed = j == i;
            let caught = retainer == Vine && fixed;
            let active = fixed && f.contains(&retainer);
            let u = if !active {
                0.
            } else if let Some((k, _, v)) = c.start
                && retainer == k
            {
                city::ease((v - if caught { 0.321 } else { 0. }) / 1.277)
            } else {
                1.
            };
            let lean = if fixed {
                0.
            } else {
                (t * 1.734 + i as f32 * 2.461).sin() * 0.102
            };
            let r = Quat::from_rotation_z(lean);
            let height = if !fixed {
                4.141
            } else if caught {
                4.84 - 1.437 * u
            } else {
                3.974 + 3.448 * u
            };
            let center = q - r * Y * height;
            put(!fixed, center, r, caught, q)
        }
    }
}
impl Nursery {
    pub fn physical(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(Solid, Vec3, Quat)) {
        for i in 0..2 {
            let Motion {
                tilt, seat, spin, ..
            } = motion(i, c, f);
            put(self.trays[i], at(i), tilt);
            put(self.ball, at(i) + tilt * seat, tilt * spin)
        }
        move_baskets(c, t, f, |full, pos, rot, hook, _| {
            put(self.hanging[usize::from(full)], pos, rot);
            if hook {
                // Keep the hook bolted to its pin. It swings aside before
                // the empty cradle is wound up past it.
                let angle = if !f.contains(&Vine) {
                    0.
                } else if let Some((Vine, _, t)) = c.start {
                    city::ease(t / 0.433)
                } else {
                    1.
                };
                let pin = Y * 2.423 + Z * 1.837;
                let axis = pivot(L, 1) - Y * 4.84 + pin;
                let r = Quat::from_rotation_y(-angle * 1.653);
                put(self.hook, axis - r * pin, r);
            }
        })
    }
    pub fn draw(&self, c: &City, t: f32, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (i, bed) in BEDS.iter().enumerate() {
            let Motion { tilt, fruit, .. } = motion(i, c, f);
            for (j, &k) in bed.stone.iter().enumerate() {
                if k > b'0' && k <= b'0' + fruit {
                    put(self.bloom, at(i) + tilt * cell(*bed, j), tilt)
                }
            }
        }
        move_baskets(c, t, f, |_, pos, rot, _, q| {
            let high = pos.distance(q) - 1.91;
            // Three nested sleeves share the load without poking through
            // the pulley or losing contact at full extension.
            let n = if high <= 2.978 { 2 } else { 3 };
            for i in 0..n {
                let offset = match i {
                    0 => 0.,
                    1 => (high - 1.511).min(1.476),
                    _ => high - 2.597,
                };
                put(self.cord[i], pos + rot * Y * (1.91 + offset), rot)
            }
        })
    }
}
