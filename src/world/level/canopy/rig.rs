//! The actual state of a feeder is on the instrument. Every position
//! is read from the same quantities the controls and save restore use.
use super::*;
pub(crate) struct Garden {
    weight: usize,
    float: usize,
    elbow: usize,
    fork: usize,
    skin: usize,
    signal: usize,
    drop: usize,
    drop_large: usize,
    impact: usize,
    flower: petals::Crown,
    vessels: measures::Siphon,
}
fn mill(i: usize) -> Vec3 {
    C + vec3(-8.55, 1.16, (i as f32 - 1.) * 3.32)
}
fn lock(i: usize) -> Vec3 {
    E + vec3((i as f32 - 1.) * 3.32, 3.91, 8.6)
}
fn reed(i: usize) -> Vec3 {
    O + vec3((i as f32 - 1.) * 3.32, 1.28, 7.84)
}
fn channel(three: bool) -> Model {
    let mut m = Model::new();
    let mount = Frame3 {
        at: Z * 0.54,
        rot: Quat::from_rotation_arc(Y, -Z),
    };
    buf(&mut m, Mat::PavingDeep).cylinder(mount, 1.46, 1.52, 0.43, 24);
    buf(&mut m, Mat::Gold).lathe(
        mount,
        &[(1.48, 0.21), (1.556, 0.34), (1.56, 0.46), (1.34, 0.47)],
        24,
        false,
    );
    let arms = if three { vec![-X, X, -Y] } else { vec![Y, X] };
    for d in arms {
        let side = Z.cross(d);
        for k in [-1., 1.] {
            let edge = side * 0.29 * k;
            buf(&mut m, Mat::Trim).tube(&[edge, edge + d * 1.56], 0.083, 0.075, 7);
        }
        buf(&mut m, Mat::Stone).tube(&[Vec3::ZERO, d * 1.56], 0.21, 0.19, 8);
    }
    buf(&mut m, Mat::Gold).tube(&[Z * 0.16, -Z * 0.33], 0.39, 0.18, 9);
    m
}
pub(super) fn build(b: &mut Builder) -> Garden {
    let mut q = Model::new();
    let id = Frame3::at(Vec3::ZERO);
    buf(&mut q, Mat::Wood).lathe(
        id,
        &[
            (0., -0.54),
            (0.71, -0.48),
            (0.87, 0.47),
            (0.75, 0.52),
            (0., 0.52),
        ],
        12,
        false,
    );
    buf(&mut q, Mat::Trim).lathe(
        id,
        &[(0.78, -0.13), (0.91, -0.08), (0.91, 0.11), (0.81, 0.16)],
        12,
        false,
    );
    buf(&mut q, Mat::Wood).tube(&[Y * 0.39, Y * 9.41], 0.063, 0.078, 7);
    let weight = b.model(q);
    let pointer = tackle::dial(b);
    let float = b.model(pointer);
    let elbow = b.model(channel(false));
    let fork = b.model(channel(true));
    let mut head = Model::new();
    buf(&mut head, Mat::Marble).lathe(id, &[(1.07, 0.), (1., 0.29), (0., 0.3)], 16, true);
    buf(&mut head, Mat::Gold).lathe(id, &[(1.09, -0.35), (1.12, 0.13), (0.92, 0.21)], 16, false);
    let skin = b.model(head);
    let mut lamp = Model::new();
    buf(&mut lamp, Mat::Glow).lathe(
        id,
        &[(0., -0.55), (0.38, -0.09), (0.39, 0.12), (0., 0.55)],
        9,
        true,
    );
    let signal = b.model(lamp);
    let mut bead = Model::new();
    buf(&mut bead, Mat::Glow).lathe(
        id,
        &[(0., -0.163), (0.105, -0.073), (0.09, 0.06), (0., 0.18)],
        7,
        true,
    );
    let drop = b.model(bead);
    let mut splash = Model::new();
    buf(&mut splash, Mat::Glow).lathe(
        id,
        &[
            (0.83, 0.),
            (1.09, 0.06),
            (1.08, 0.24),
            (0.76, 0.19),
            (0.83, 0.),
        ],
        24,
        false,
    );
    let impact = b.model(splash);
    let mut water = Model::new();
    buf(&mut water, Mat::Glow).lathe(
        id,
        &[
            (0., -0.47),
            (0.23, -0.4),
            (0.39, -0.19),
            (0.36, 0.04),
            (0.18, 0.31),
            (0., 0.64),
        ],
        13,
        true,
    );
    let drop_large = b.model(water);
    let flower = petals::Crown::build(b);
    for i in 0..3 {
        let at = mill(i);
        let pole = at - X * 1.11;
        b.solid_at(
            Mat::Wood,
            Frame3::at(pole + Y * 3.02),
            vec3(0.56, 4.21, 0.48),
        );
        slab(b, at - Y * 0.05, 1.28, 1.34, 1.24, Mat::PavingDeep);
        // Keep the moving counterweight and the ladder of notches
        // behind the timber foot of the cabinet, including from above.
        b.hull_at(
            Frame3::at(at + Y * 2.93),
            vec3(0.91, 3.34, 1.14),
            Surface::Wood,
        );
        for side in [-1., 1.] {
            let rail = at + Z * 1.19 * side - X * 0.39;
            b.buf(Mat::Wood, rail)
                .tube(&[rail - Y, rail + Y * 6.37], 0.135, 0.16, 7);
            b.hull_at(
                Frame3::at(rail + Y * 2.63),
                vec3(0.147, 3.56, 0.147),
                Surface::Wood,
            );
            let front = rail + X * 1.31;
            b.buf(Mat::Gold, front)
                .tube(&[front - Y * 0.19, front + Y * 6.23], 0.049, 0.071, 8);
            b.hull_at(
                Frame3::at(front + Y * 3.01),
                vec3(0.099, 3.17, 0.095),
                Surface::Stone,
            );
            let notch = rail + Y * 1.86;
            b.buf(Mat::Gold, rail)
                .tube(&[notch - Y * 0.17, notch + Y * 0.17], 0.22, 0.22, 8);
        }
        for k in 0..=6 {
            let q = at + Y * (k as f32 * 0.93);
            let material = if k == 2 { Mat::Trim } else { Mat::Marble };
            for sign in [-1., 1.] {
                let pos = q + Z * sign * 1.19;
                b.buf(material, q).tube(
                    &[pos - X * 0.69, pos + X * 0.94],
                    0.075,
                    if k == 2 { 0.17 } else { 0.059 },
                    7,
                );
            }
        }
        let drum = reed(i);
        let mut cask = Buf::default();
        cask.lathe(
            Frame3::at(drum),
            &[
                (0., -1.62),
                (0.91, -1.53),
                (1.04, -1.16),
                (0.76, -0.86),
                (0.87, -0.69),
                (1.12, 0.13),
                (0.98, 0.81),
                (0., 0.81),
            ],
            20,
            true,
        );
        b.mesh_hull(&cask, Surface::Wood);
        b.buf(Mat::Wood, drum).append(&cask, Mat4::IDENTITY);
        for j in 0..10 {
            let radial = |i: f32| {
                let a = (j as f32 + i) * PI * 0.2;
                vec3(a.sin(), 0., a.cos())
            };
            let cord = [
                drum + radial(0.) * 1.14 + Y * 0.18,
                drum + radial(0.5) * 0.98 - Y * 0.74,
                drum + radial(1.) * 1.14 + Y * 0.18,
            ];
            b.buf(Mat::Trim, drum).tube(&cord, 0.033, 0.036, 5);
        }
        weave::ring(b, drum - Y * 0.77, Y, 0.89, 0.082, Mat::Gold);
        let top = drum + Y * (6.31 + i as f32 * 1.17);
        b.buf(Mat::Wood, drum).tube(
            &[drum + Z * 1.63 - Y * 2., top + Z * 1.64, top],
            0.61,
            0.53,
            10,
        );
        b.hull_at(
            Frame3::at(drum + Z * 1.65 + Y * 3.),
            vec3(0.52, 4.66, 0.5),
            Surface::Wood,
        );
    }
    b.solid_at(
        Mat::Wood,
        Frame3::at(C - X * 7.39 + Y * 1.04),
        vec3(0.36, 1.14, 5.02),
    );
    b.solid_at(
        Mat::Wood,
        Frame3::at(C - X * 9.62 + Y * 7.63),
        vec3(1.48, 0.52, 5.69),
    );
    slab(
        b,
        E + Z * 9.71 + Y * 6.93,
        6.32,
        0.79,
        7.18,
        Mat::PavingDeep,
    );
    b.solid_at(
        Mat::StoneDeep,
        Frame3::at(E + Z * 8.98 + Y * 1.1),
        vec3(5.18, 1.21, 0.67),
    );
    for x in [-3.32, 3.32] {
        let p = E + Y * 3.91 + X * x + Z * 8.71;
        b.buf(Mat::Trim, p).tube(
            &[
                p + Y * 1.46,
                p + Y * 2.42,
                p + Y * 2.42 + X * x.signum() * 3.7,
            ],
            0.18,
            0.19,
            9,
        );
    }
    b.buf(Mat::Trim, E).tube(
        &[E + Z * 8.69 + Y * 2.44, E + Z * 8.69 + Y * 0.19],
        0.22,
        0.27,
        9,
    );
    Garden {
        weight,
        float,
        elbow,
        fork,
        skin,
        signal,
        drop,
        drop_large,
        impact,
        flower,
        vessels: measures::Siphon::build(b),
    }
}
impl Garden {
    pub(crate) fn draw(
        &self,
        r: &Rain,
        t: f32,
        keys: &BTreeSet<Flag>,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        for i in 0..3 {
            let a = mill(i) + Y * (r.knots[i] * 0.93);
            put(self.weight, a, Quat::IDENTITY);
            let at = tackle::gauge(i) + Y * (r.knots[i] * 0.518);
            put(self.float, at, Quat::IDENTITY);
            let q = if i == 2 {
                Quat::from_rotation_z(PI * 0.5)
            } else {
                Quat::IDENTITY
            };
            let rot = Quat::from_rotation_z(-r.angles[i] * PI * 0.5);
            put(
                if i == 1 { self.fork } else { self.elbow },
                lock(i),
                rot * q,
            );
            let p = reed(i);
            put(
                self.skin,
                p + Y * (0.81 - 0.62 * r.flash[i]),
                Quat::IDENTITY,
            );
            if r.flash[i] > 0. {
                put(
                    self.impact,
                    p + Y * (0.98 - 0.62 * r.flash[i]),
                    Quat::IDENTITY,
                );
            }
            if r.knots[i] == 2. {
                put(self.signal, a + X * 0.97, Quat::IDENTITY);
            }
        }
        for (i, k) in feeder::NOTES.into_iter().enumerate() {
            if i < r.struck {
                put(
                    self.signal,
                    O + vec3((i as f32 - 1.5) * 1.67, 4.04, 7.53),
                    Quat::IDENTITY,
                );
            }
            if let Some(dt) = r.demo {
                let t0 = dt - i as f32 * 0.82;
                if (0.06..0.74).contains(&t0) {
                    put(
                        self.drop_large,
                        reed(k) + Y * (1.37 + (4.91 + k as f32) * (1. - (t0 / 0.74).powi(2))),
                        Quat::IDENTITY,
                    );
                }
            }
        }
        self.water(r, t, keys, &mut put);
        let wet = keys.contains(&Cable) || keys.contains(&Reed);
        if wet {
            for i in [0, 2] {
                if !keys.contains(&if i == 0 { Cable } else { Reed }) {
                    continue;
                }
                let p = lock(i);
                put(
                    self.signal,
                    p - Z * 0.22 + Y * (1.58 + 0.73 * (t * 1.67).fract()),
                    Quat::IDENTITY,
                );
            }
        }
        self.vessels.draw(r, &mut put);
        self.flower.draw(r, keys, put);
    }

    // Follow the actual mouths on the dials. A dead end still shows
    // exactly where the water stops, including with one feeder open.
    fn water(
        &self,
        r: &Rain,
        t: f32,
        keys: &BTreeSet<Flag>,
        mut put: impl FnMut(usize, Vec3, Quat),
    ) {
        let inlet = |i: usize| lock(i) - Z * 0.26;
        let mut trickle = |a: Vec3, dir: Vec3| {
            for n in 0..3 {
                let f = (t * 0.96 + n as f32 / 3.).fract();
                put(
                    self.drop,
                    a + dir * (0.23 + f * 1.43),
                    Quat::from_rotation_arc(Y, dir),
                );
            }
        };
        let mut fed = false;
        for (i, key, flipped, dir) in [(0, Cable, 3, X), (2, Reed, 1, -X)] {
            if !keys.contains(&key) || (r.angles[i] - r.turns[i] as f32).abs() > 0.01 {
                continue;
            }
            if r.turns[i] == 0 || r.turns[i] == flipped {
                trickle(inlet(i) + Y * 1.87, -Y);
                if r.turns[i] == 0 {
                    trickle(inlet(i), dir);
                    if r.turns[1] != flipped && (r.angles[1] - r.turns[1] as f32).abs() < 0.01 {
                        trickle(inlet(1) - dir * 1.87, dir);
                        fed = true;
                    }
                } else {
                    trickle(inlet(i), -dir);
                }
            }
        }
        if fed && r.turns[1] != 2 {
            trickle(inlet(1), -Y);
            if keys.contains(&ForkSet) {
                trickle(inlet(1) - Y * 1.43, -Y);
            }
        }
    }
}
