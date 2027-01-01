//! The Keeper of Names was carved in place. The limestone body meets the
//! aquifer. A stone mask and a chased brass sun survive above the fracture.
//! A mechanical hand carries the emblem of its own district, even when Kaia has already opened the archive.
use super::*;
const MASK: Vec3 = vec3(0., 56.43, 40.771);
const BODY: Vec3 = vec3(0., 0., 41.36);
const CLAY: Vec3 = vec3(0.836, 0.435, 0.209);
const PATINA: Vec3 = vec3(0.162, 0.469, 0.391);
const STONE: Vec3 = vec3(0.946, 0.791, 0.561);
const POS: [Vec3; 3] = [
    vec3(21.127, 43.886, 31.316),
    vec3(0., 34.514, 29.672),
    vec3(-21.127, 43.886, 31.316),
];

/// A closed, tapered relief. All coordinates are in the sculptor's frame.
pub(super) fn oval(g: &mut Buf, p: Vec3, half: Vec3, q: Quat, n: usize) {
    let h = half.max(Vec3::splat(0.01));
    g.surface(n, (n / 2).max(5), |u, v| {
        let a = TAU * u;
        let r = (v - 0.5) * PI;
        p + q * (h * vec3(a.sin() * r.cos(), r.sin(), a.cos() * r.cos()))
    });
}
pub(super) fn blade(g: &mut Buf, base: Vec3, point: Vec3, normal: Vec3, w: f32, bulge: f32) {
    let axis = (point - base).normalize();
    let right = axis.cross(normal).normalize();
    let out = right.cross(axis);
    g.surface(8, 9, |u, v| {
        let r = (v * PI).sin().max(0.).powf(0.76) * (1.12 - v * 0.29);
        let a = u * TAU;
        base.lerp(point, v)
            + right * (a.sin() * r * w)
            + out * (r * bulge * (a.cos() * 0.438 + 0.761))
    });
}

fn face(b: &mut Builder) {
    let mut stone = Buf {
        tint: STONE,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut glaze = Buf {
        tint: PATINA,
        ..Default::default()
    };
    let mut umber = Buf {
        tint: INK,
        ..Default::default()
    };
    let mut red = Buf {
        tint: CLAY,
        ..Default::default()
    };
    let radial = |v: f32| (1. - v * v).max(0.001).sqrt();
    let width = |v: f32| 6.17 * radial(v) * (1. + 0.176 * v.min(0.));
    let front = |x: f32, y: f32| {
        let v = y / 8.37;
        let h = x / width(v);
        MASK + vec3(x, y, -5.691 * radial(v) * radial(h) + (-y * 0.136).min(0.))
    };
    stone.surface(50, 32, |u, v| {
        let a = u * TAU;
        let t = 2. * v - 1.;
        MASK + vec3(
            -width(t) * a.sin(),
            8.37 * t,
            -a.cos() * 5.691 * radial(t) + (-1.138 * t).min(0.),
        )
    });
    // The nose has a shallow bridge between the eyes and two distinct wings.
    stone.tube(
        &[
            front(0., 2.671) + Z * 0.74,
            front(0., 1.263),
            front(0., -1.347) - Z * 0.853,
            front(0., -2.011) - Z * 1.12,
            front(0., -2.561) + Z * 0.593,
        ],
        0.358,
        0.823,
        9,
    );
    for s in [-1., 1.] {
        let temple = front(s * 4.308, 0.446);
        oval(
            &mut stone,
            front(s * 0.716, -2.138) - Z * 0.178,
            vec3(0.581, 0.419, 0.638),
            Quat::IDENTITY,
            13,
        );
        let mut brow = vec![];
        let mut upper = vec![];
        let mut lower = vec![];
        let mut tear = vec![];
        for j in 0..=14 {
            let t = j as f32 / 14.;
            let x = s * (1.001 + 3.469 * t);
            let y = 0.48 * t + 0.07;
            let z = (t * PI).sin();
            brow.push(front(x, 1.17 + y + z * 0.771) - Z * 0.066);
            upper.push(front(x, y + 0.64 * z) - Z * 0.185);
            lower.push(front(x, y - z * 0.352) - Z * 0.216);
            tear.push(front(s * (3.332 - 0.76 * t + 0.32 * z), -0.717 - 3.97 * t) - Z * 0.131);
        }
        let gaze = front(s * 2.648, 0.443) - Z * 0.094;
        let pitch = Quat::from_rotation_y(-s * 0.447) * Quat::from_rotation_z(s * 0.121);
        oval(&mut umber, gaze, vec3(1.754, 0.612, 0.338), pitch, 20);
        oval(
            &mut glaze,
            gaze - Z * 0.283,
            vec3(0.445, 0.512, 0.304),
            pitch,
            18,
        );
        oval(
            &mut gold,
            gaze - Z * 0.508,
            vec3(0.129, 0.413, 0.157),
            pitch,
            10,
        );
        gold.tube(&upper, 0.167, 0.113, 9);
        umber.tube(&lower, 0.112, 0.091, 9);
        glaze.tube(&brow, 0.285, 0.117, 8);
        red.tube(&tear, 0.467, 0.078, 8);
        for i in 0..3 {
            let p = front(s * (3.657 - 0.173 * i as f32), -1.144 - 0.62 * i as f32) - Z * 0.214;
            oval(&mut gold, p, vec3(0.179, 0.207, 0.211), Quat::IDENTITY, 8);
        }
        let ear = MASK + vec3(5.91 * s, -0.914, 0.134);
        oval(
            &mut stone,
            ear,
            vec3(1.144, 2.114, 1.193),
            Quat::from_rotation_z(-s * 0.25),
            16,
        );
        let end = ear + vec3(s * 0.341, -3.341, -0.741);
        ring(&mut gold, end, Z, 1.69, 0.241, 24);
        blade(
            &mut glaze,
            end - Y * 1.013,
            end - Y * 4.571,
            -Z,
            0.817,
            0.593,
        );
        oval(
            &mut gold,
            ear - Z * 1.014,
            vec3(0.448, 0.69, 0.348),
            pitch,
            12,
        );
        blade(
            &mut glaze,
            temple + Z * 1.881,
            temple + vec3(s * 4.761, 8.963, 0.139),
            -Z,
            1.829,
            1.237,
        );
        for j in 0..4 {
            let n = j as f32;
            let a = ear + vec3(s * (0.173 + n * 0.631), 1.78, n * 1.191);
            let q = a + vec3(s * (1.728 + n * 0.671), -13.37 - n * 2.723, 1.771);
            glaze.tube(
                &[
                    a,
                    a + vec3(s * 1.391, -3.193, 0.818),
                    q + Y * 4.13 - X * s * 1.21,
                    q,
                ],
                1.177,
                0.53,
                9,
            );
            gold.tube(&[q - Y * 0.91, q + Y * 0.374], 0.663, 0.62, 9);
        }
    }
    let lip: Vec<_> = (0..=16)
        .map(|j| {
            let t = j as f32 / 8. - 1.;
            front(
                t * 1.83,
                -3.672 - 0.327 * (t * PI).sin().abs() + 0.174 * t.abs(),
            ) - Z * 0.129
        })
        .collect();
    red.tube(&lip, 0.19, 0.206, 10);
    oval(
        &mut red,
        front(0., -4.293) - Z * 0.027,
        vec3(1.344, 0.281, 0.379),
        Quat::IDENTITY,
        20,
    );
    // Headdress. The middle stone forms a third eye over the empty hand.
    let mut band = vec![];
    for j in 0..=28 {
        let t = j as f32 / 14. - 1.;
        band.push(front(5.467 * t, 2.371 + 1.277 * (t * PI).sin().abs()) - Z * 0.02);
    }
    gold.tube(&band, 0.359, 0.351, 12);
    let temple = front(0., 3.628);
    ring(&mut gold, temple, -Z, 1.194, 0.247, 20);
    oval(
        &mut glaze,
        temple,
        vec3(0.962, 1.642, 0.914),
        Quat::IDENTITY,
        20,
    );
    blade(
        &mut gold,
        temple - Y * 0.386 - Z * 0.88,
        temple + Y * 1.368 - Z * 0.849,
        -Z,
        0.341,
        0.132,
    );
    for j in -5..=5 {
        let k = j as f32;
        let p = front(k * 0.947, 3.484 + 0.473 * k.abs().min(2.));
        let end = MASK
            + vec3(
                k * 1.59,
                13.82 - 0.68 * k.abs() + if j % 2 == 0 { 0.7 } else { -0.42 },
                -2.017,
            );
        blade(&mut glaze, p + Z * 1.117, end, -Z, 1.221, 1.459);
        gold.tube(
            &[p + Z * 0.442, p.lerp(end, 0.51) - Z * 1.341, end],
            0.293,
            0.092,
            8,
        );
    }
    for (g, m) in [
        (&stone, Mat::Marble),
        (&gold, Mat::Gold),
        (&glaze, Mat::Trim),
        (&red, Mat::Cloth),
        (&umber, Mat::Wood),
    ] {
        cast(b, m, MASK, g)
    }
}

fn sun(b: &mut Builder) {
    let p = MASK + Z * 6.491 - Y * 1.084;
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut oxide = Buf {
        tint: PATINA,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: CLAY,
        ..Default::default()
    };
    for (r, w) in [(14.38, 0.297), (16.327, 0.366), (17.153, 0.219)] {
        ring(&mut rim, p, Z, r, w, 64);
    }
    oxide.lathe(
        Frame3 {
            at: p,
            rot: Quat::from_rotation_x(FRAC_PI_2),
        },
        &[
            (14.528, -0.09),
            (14.443, -0.53),
            (16.013, -0.31),
            (16.225, 0.48),
            (14.549, 0.556),
            (14.528, -0.09),
        ],
        64,
        false,
    );
    for j in 0..31 {
        if (14..20).contains(&j) {
            continue;
        }
        let t = j as f32 * TAU / 31.;
        let d = vec3(t.sin(), t.cos(), 0.);
        let base = p + d * 15.41;
        let q = base - Z * 0.55;
        oval(
            &mut rim,
            q,
            vec3(0.51, 0.58, 0.364),
            Quat::from_rotation_z(-t),
            9,
        );
        let far =
            base + d * if j % 3 == 0 {
                10.748
            } else {
                6.73 + 1.669 * (j as f32 * 2.587).sin()
            } + Z * 0.81;
        blade(&mut gold, base, far, -Z, 1.042, 0.912);
        rim.tube(
            &[base - Z * 0.207, q.lerp(far, 0.381) - Z * 0.56, far],
            0.197,
            0.082,
            8,
        )
    }
    cast(b, Mat::Gold, p, &rim);
    cast(b, Mat::Trim, p, &oxide);
    cast(b, Mat::Marble, p, &gold)
}

fn torso(b: &mut Builder) {
    let mut dress = Buf {
        tint: vec3(0.346, 0.625, 0.521),
        ..Default::default()
    };
    let mut carved = Buf {
        tint: STONE,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut jade = Buf {
        tint: INK,
        ..Default::default()
    };
    let f = Frame3::yaw(BODY, 0.193);
    dress.lathe(
        f,
        &[
            (14.739, -34.518),
            (14.101, 13.716),
            (10.478, 20.821),
            (10.21, 25.43),
            (8.06, 32.92),
            (7.573, 38.147),
            (9.497, 41.683),
            (8.072, 45.111),
            (6.711, 47.299),
            (4.163, 48.831),
        ],
        18,
        false,
    );
    carved.lathe(
        f,
        &[
            (4.118, 45.182),
            (4.477, 47.265),
            (3.811, 50.38),
            (3.77, 53.673),
        ],
        24,
        true,
    );
    for (i, h, r) in [
        (1, 20.936, 10.641),
        (2, 24.514, 10.563),
        (3, 31.57, 8.871),
        (4, 46.81, 7.415),
        (5, 48.259, 5.912),
    ] {
        ring(&mut brass, BODY + Y * h, Y, r, 0.314, 36);
        if i % 2 == 1 {
            ring(&mut jade, BODY + Y * (h + 0.592), Y, r - 0.221, 0.332, 36);
        }
    }
    // Overlapping stone leaves form the skirt, and two broken plaits
    // descend from the nape into the water vault.
    for j in 0..21 {
        let u = TAU * j as f32 / 21.;
        let d = vec3(u.sin(), 0., u.cos());
        let heel = BODY + Y * (17.42 + 1.37 * (u * 4.).sin()) + d * 11.084;
        let tip = BODY + Y * (35.416 + 2.912 * (j % 2) as f32) + d * 7.18;
        blade(&mut carved, heel, tip, d, 1.673, 1.592);
        if j % 2 == 1 {
            brass.tube(
                &[heel, heel.lerp(tip, 0.61) + d * 1.962, tip],
                0.171,
                0.106,
                7,
            )
        }
    }
    for s in [-1., 1.] {
        let shoulder = vec3(7.27 * s, 43.161, 40.651);
        let elbow = vec3(15.19 * s, 34.836, 37.61);
        let wrist = POS[usize::from(s < 0.) * 2];
        oval(
            &mut dress,
            shoulder,
            vec3(6.837, 5.29, 5.84),
            Quat::from_rotation_z(-s * 0.426),
            22,
        );
        dress.tube(
            &[shoulder, shoulder.lerp(elbow, 0.72), elbow],
            5.767,
            3.819,
            13,
        );
        oval(
            &mut carved,
            elbow,
            vec3(4.044, 3.92, 3.871),
            Quat::IDENTITY,
            16,
        );
        carved.tube(
            &[elbow, elbow.lerp(wrist, 0.55) + Y * 0.131, wrist],
            3.957,
            2.314,
            16,
        );
        let axis = (wrist - elbow).normalize();
        for (t, r) in [(0.573, 3.157), (0.718, 2.987), (0.857, 2.748)] {
            ring(&mut brass, elbow.lerp(wrist, t), axis, r, 0.361, 19)
        }
        for i in 0..4 {
            let at = shoulder + vec3(s * (0.82 + i as f32 * 0.722), 2.013, 0.);
            let here = at + vec3(3.491 * s, 2.237 + i as f32 * 1.31, 2.722);
            blade(&mut jade, at, here, -Z, 1.583, 1.946);
        }
        let trunk = BODY + vec3(s * 5.641, 32.14, 5.69);
        dress.tube(
            &[
                trunk + Y * 14.246,
                trunk + X * s * 2.6,
                trunk + vec3(s * 3.13, -8.39, 2.724),
                trunk.with_y(-32.174),
            ],
            2.237,
            1.672,
            11,
        );
    }
    let stem = POS[1];
    let joint = stem + vec3(0., -6.041, 3.921);
    carved.tube(&[joint + Z * 7.913, joint, stem], 3.527, 2.564, 13);
    ring(
        &mut brass,
        joint.lerp(stem, 0.71),
        (stem - joint).normalize(),
        2.835,
        0.289,
        21,
    );
    for i in 0..3 {
        let chain: Vec<_> = (0..=24)
            .map(|j| {
                let a = j as f32 / 12. - 1.;
                vec3(
                    8.38 * a,
                    42.027 - i as f32 * 1.21 + a * a * 4.687,
                    30.79 + (a * a * 3.635) + i as f32 * 0.11,
                )
            })
            .collect();
        brass.tube(&chain, 0.269, 0.218, 9);
    }
    for (g, material) in [
        (&dress, Mat::Marble),
        (&carved, Mat::Marble),
        (&jade, Mat::Trim),
        (&brass, Mat::Gold),
    ] {
        cast(b, material, BODY + Y * 37., g)
    }
}

#[derive(Default)]
pub(super) struct Guardian {
    palms: [works::Solid; 3],
    fingers: [works::Solid; 3],
    seal: [usize; 3],
}
fn aim(i: usize) -> Vec3 {
    [vec3(0.71, 0., -0.88), -Z, vec3(-0.71, 0., -0.88)][i].normalize()
}
fn bearing(i: usize) -> Quat {
    Quat::from_rotation_y(dir_yaw(aim(i)))
}
fn hand(b: &mut Builder, w: &mut Guardian, i: usize) {
    let mut palm = Model::new();
    let mut fingers = Model::new();
    let stone = part(&mut palm, Mat::Marble, STONE);
    oval(
        stone,
        vec3(0., 0., 2.754),
        vec3(3.317, 1.757, 4.679),
        Quat::IDENTITY,
        16,
    );
    let side = if i == 2 { -1. } else { 1. };
    let a = vec3(2.192 * side, 0.316, 1.987);
    let t = vec3(3.914 * side, 1.247, 3.695);
    let tip = t + vec3(-0.473 * side, 1.792, 2.293);
    stone.tube(&[a, t, tip], 1.112, 0.697, 10);
    oval(stone, tip, vec3(0.673, 0.733, 0.741), Quat::IDENTITY, 10);
    let gold = part(&mut palm, Mat::Gold, BRASS);
    ring(gold, vec3(0., 0., 0.035), Z, 2.21, 0.351, 20);
    ring(gold, t, (tip - a).normalize(), 0.897, 0.129, 12);
    // Separate knuckles close over the emblem. A transverse pin inside the
    // palm actuates the entire fan. The thumb is part of the lower stone.
    for j in 0..4 {
        let x = side * (1.5 - j as f32) * 1.415;
        let start = vec3(x, -0.167, -0.684);
        let length = [4.691, 5.038, 4.682, 3.683][j];
        let joint = vec3(x * 1.062, 0.722, length * 0.534);
        let tip = vec3(x * 1.041, 2.413 - 0.154 * j as f32, length);
        let finger = part(&mut fingers, Mat::Marble, STONE);
        finger.tube(&[start, vec3(x, 0., 0.), joint, tip], 0.714, 0.533, 11);
        oval(finger, tip, vec3(0.527, 0.557, 0.597), Quat::IDENTITY, 11);
        oval(finger, joint, vec3(0.661, 0.694, 0.676), Quat::IDENTITY, 10);
        ring(
            part(&mut fingers, Mat::Gold, BRASS),
            joint,
            (tip - start).normalize(),
            0.673,
            0.074,
            13,
        );
    }
    w.palms[i] = works::solid_model(b, palm);
    w.fingers[i] = works::solid_model(b, fingers);
    let mut disk = Model::new();
    let face = part(&mut disk, Mat::Cloth, [SKY, MOSS, COPPER][i]);
    let f = Frame3 {
        at: Vec3::ZERO,
        rot: Quat::from_rotation_x(FRAC_PI_2),
    };
    face.lathe(
        f,
        &[
            (0., -0.587),
            (2.587, -0.28),
            (2.732, 0.149),
            (2.428, 0.482),
            (0., 0.59),
        ],
        30,
        false,
    );
    let gold = part(&mut disk, Mat::Gold, BRASS);
    ring(gold, Vec3::ZERO, Z, 2.637, 0.251, 32);
    for j in 0..13 {
        let a = TAU * j as f32 / 13.;
        let d = vec3(a.cos(), a.sin(), 0.);
        blade(gold, d * 2.504, d * 3.616, -Z, 0.321, 0.287);
    }
    for s in [-1., 1.] {
        let p = -Z * s * 0.625;
        let mut rune = Buf {
            tint: LIME,
            ..Default::default()
        };
        mechanisms::glyph(&mut rune, p, -Z * s, i, 1.794);
        part(&mut disk, Mat::Glow, LIME).append(&rune, Mat4::IDENTITY);
    }
    w.seal[i] = b.model(disk)
}
impl Guardian {
    pub fn physical(&self, c: &City, put: &mut impl FnMut(works::Solid, Vec3, Quat)) {
        for (i, pos) in POS.into_iter().enumerate() {
            let v = city::ease(c.hands[i]);
            let q = bearing(i) * Quat::from_rotation_x(0.26 - 0.348 * v);
            put(self.palms[i], pos, q);
            put(
                self.fingers[i],
                pos + q * (Z * 5.234),
                q * Quat::from_rotation_x(-1.639 * (1. - v)),
            );
        }
    }
    pub fn glyphs(&self, c: &City, t: f32, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (i, pos) in POS.into_iter().enumerate() {
            let u = city::ease((c.hands[i] - 0.22) / 0.78);
            if u <= 0. {
                continue;
            }
            let place = pos + aim(i) * 4.476 + Y * (6.38 * u + 0.177 * (1.19 * t).sin());
            let q = Quat::from_rotation_y((1. - u) * 2.91 + 0.214 * (0.73 * t).sin());
            put(self.seal[i], place, q);
        }
    }
}
pub(super) fn build(b: &mut Builder, w: &mut Guardian) {
    torso(b);
    face(b);
    sun(b);
    for j in 0..3 {
        hand(b, w, j)
    }
    for (p, shade, radius) in [
        (
            MASK + vec3(6.721, 1.734, -7.11),
            vec3(3.371, 1.456, 0.511),
            13.713,
        ),
        (
            MASK + vec3(-7.32, 3.861, -7.114),
            vec3(0.619, 2.361, 2.972),
            16.128,
        ),
        (
            BODY + vec3(0., 40.164, -14.134),
            vec3(3.613, 2.013, 0.489),
            19.671,
        ),
    ] {
        lamp(b, p, shade, radius)
    }
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(-8.41, 19.804, -17.69),
        max: vec3(8.41, 22.174, 7.498),
        dir: vec3(0., 0.342, 1.),
        dist: 9.02,
        fov: 1.234,
    });
}
