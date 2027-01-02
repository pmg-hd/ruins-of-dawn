//! Shaped mirror backs, silver, bearings, receiver ceramics and the
//! moving parts of the astronomical instruments.
use super::*;

fn hoop(m: &mut Model, mat: Mat, p: Vec3, r: f32, w: f32) {
    let points: Vec<_> = (0..=64)
        .map(|i| {
            let t = i as f32 * TAU / 64.;
            p + vec3(t.cos(), t.sin(), 0.) * r
        })
        .collect();
    buf(m, mat).tube(&points, w, w, 9);
}

fn gem(m: &mut Model, p: Vec3, w: f32, mat: Mat) {
    let f = Frame3::at(p);
    buf(m, mat).lathe(
        f,
        &[(0., -w * 1.4), (w, 0.), (w * 0.45, w * 0.55), (0., w * 1.4)],
        8,
        false,
    );
}

fn speculum(b: &mut Builder) -> (usize, usize, usize) {
    let mut silver = Model::new();
    let glass = buf(&mut silver, Mat::Silver);
    let hub = glass.vert(Vec3::ZERO, -Z, [0.5, 0.5], Vec3::ONE, 0.);
    for i in 0..=72 {
        let a = i as f32 * TAU / 72.;
        let (y, x) = a.sin_cos();
        let v = glass.vert(
            vec3(x, y, 0.) * RADIUS,
            -Z,
            [0.5 + 0.5 * x, 0.5 - 0.5 * y],
            Vec3::ONE,
            0.,
        );
        if i > 0 {
            glass.tri(hub, v, v - 1);
        }
    }
    let mut mirror = Model::new();
    let back = Frame3 {
        at: Vec3::ZERO,
        rot: Quat::from_rotation_x(PI / 2.),
    };
    let g = buf(&mut mirror, Mat::Cloth);
    g.tint = vec3(0.27, 0.59, 0.71);
    g.lathe(
        back,
        &[
            (0., -0.15),
            (2.53, -0.15),
            (2.71, 0.),
            (2.48, 0.2),
            (0.25, 0.33),
            (0., 0.33),
        ],
        72,
        true,
    );
    for (r, w, z, mat) in [
        (2.52, 0.14, -0.1, Mat::Gold),
        (2.69, 0.1, 0., Mat::Rune),
        (2.78, 0.055, 0., Mat::Gold),
        (2.44, 0.045, -0.215, Mat::Trim),
        (1.9, 0.06, 0.26, Mat::Gold),
        (0.66, 0.08, 0.33, Mat::Gold),
    ] {
        hoop(&mut mirror, mat, Z * z, r, w);
    }
    for k in 0..32 {
        let a = k as f32 * TAU / 32.;
        let d = vec3(a.cos(), a.sin(), 0.);
        if k % 4 == 0 {
            let p = d * 2.7 - Z * 0.11;
            gem(&mut mirror, p, 0.19, Mat::Gold);
            gem(&mut mirror, p - Z * 0.17, 0.12, Mat::Glow);
            buf(&mut mirror, Mat::Gold).tube(
                &[d * 0.22 + Z * 0.34, d * 2.63 + Z * 0.21],
                0.12,
                0.028,
                8,
            );
        } else {
            buf(&mut mirror, Mat::Gold).tube(
                &[d * 2.58 - Z * 0.12, d * 2.77 - Z * 0.12],
                0.032,
                0.04,
                7,
            );
        }
    }
    let mut beam = Model::new();
    buf(&mut beam, Mat::Ember).tube(&[Vec3::ZERO, Z * 9.62], 0.047, 0.042, 9);
    for i in 0..2 {
        let p = center(i);
        b.buf(Mat::Gold, p).lathe(
            Frame3::at(p),
            &[
                (1.32, -3.18),
                (1.32, -2.98),
                (0.82, -2.84),
                (0.48, -2.66),
                (0.32, -2.5),
            ],
            24,
            false,
        );
        let source = p - incident(i) * 9.6;
        architecture::mirror_bench(b, p, source, i);
        for (q, round, lit) in [
            (source, false, true),
            (p + outgoing(i, STOPS[i]) * 9.6, i == 1, false),
            (p + outgoing(i, 0) * 9.6, i != 1, false),
        ] {
            let d = (p - q).normalize();
            let x = Y.cross(d);
            let plinth = q - Y * 3.15;
            b.buf(Mat::Tiles, q).lathe(
                Frame3::at(plinth),
                &[
                    (1.06, -0.36),
                    (1.12, 0.037),
                    (0.76, 0.071),
                    (0.71, 0.169),
                    (0.53, 0.28),
                ],
                16,
                false,
            );
            b.column(q - Y * 3.16, 2.08, 0.45);
            if round || lit {
                ring(
                    b,
                    q,
                    x,
                    Y,
                    1.05,
                    0.18,
                    if lit { Mat::Gold } else { Mat::Marble },
                );
                if lit {
                    b.buf(Mat::Ember, q)
                        .tube(&[q - d * 0.3, q + d * 0.1], 0.66, 0.37, 16);
                }
            } else {
                for (u, v) in [(x, Y), (Y, x)] {
                    for sign in [-1., 1.] {
                        let at = q + u * sign;
                        b.buf(Mat::Marble, at)
                            .tube(&[at - v * 1.12, at + v * 1.12], 0.16, 0.16, 8);
                    }
                }
            }
            let face = Frame3 {
                at: q - d * 0.29,
                rot: Quat::from_rotation_arc(Y, d),
            };
            b.buf(if lit { Mat::Ember } else { Mat::Rune }, q)
                .cylinder(face, 0.86, 0.88, 0.22, 24);
            if !lit {
                // A duplicate of the receiver profile in brass on the plinth
                // stays readable from the overhead inspection camera.
                let floor = q - Y * 3.09;
                if round {
                    ring(b, floor, X, Z, 1.15, 0.095, Mat::Gold);
                } else {
                    for (u, v) in [(x, d), (d, x)] {
                        for s in [-1., 1.] {
                            let a = floor + u * s * 1.15;
                            b.buf(Mat::Gold, q).tube(
                                &[a - v * 1.15, a + v * 1.15],
                                0.095,
                                0.095,
                                8,
                            );
                        }
                    }
                }
            }
        }
    }
    (b.model(mirror), b.model(silver), b.model(beam))
}

fn screens(b: &mut Builder) -> (usize, usize, [usize; 3]) {
    let mut lamp = Model::new();
    gem(&mut lamp, Vec3::ZERO, 0.45, Mat::Ember);
    hoop(&mut lamp, Mat::Glow, Vec3::ZERO, 0.64, 0.056);
    let mut vane = Model::new();
    for i in -2..=2 {
        let y = i as f32 * 0.34;
        let w = (0.88 - y * y).sqrt();
        buf(&mut vane, Mat::Wood).bevel_box(Frame3::at(Y * y), vec3(w, 0.15, 0.08), 0.03);
    }
    for (p, n, pattern) in [(K, 3, 7), (N, 5, WING)] {
        let hub = p + Z * 9. + Y * 3.35;
        let w = 1.5 * n as f32;
        b.show_at(
            Mat::PavingDeep,
            Frame3::at(hub - Y * 2.92),
            vec3(w + 0.11, 0.46, 0.59),
            Vec3::ONE,
        );
        b.hull_at(
            Frame3::at(hub - Y * 2.91),
            vec3(w, 0.51, 0.58),
            Surface::Stone,
        );
        b.solid_at(Mat::Tiles, Frame3::at(hub + Z * 0.71), vec3(w, 3.45, 0.48));
        b.hull_at(
            Frame3::at(hub + Y * 0.22 - Z * 0.06),
            vec3(w, 3.21, 0.284),
            Surface::Stone,
        );
        b.show_at(
            Mat::PavingDeep,
            Frame3::at(hub + Y * 0.17 + Z * 0.246),
            vec3(w - 0.04, 2.88, 0.077),
            Vec3::ONE,
        );
        for i in 0..n {
            let q = hub + X * ((i - n / 2) as f32 * 3.);
            ring(b, q, X, Y, 1., 0.18, Mat::Marble);
            ring(b, q - Z * 0.07, X, Y, 0.84, 0.057, Mat::Gold);
            b.buf(Mat::Rune, q).cylinder(
                Frame3 {
                    at: q + Z * 0.31,
                    rot: Quat::from_rotation_arc(Y, -Z),
                },
                0.98,
                0.92,
                0.27,
                24,
            );
            if p == N {
                // Read the sequence on the processional pavement, then
                // trace the pipe over the fifth light back to the first.
                continue;
            }
            let socket = q + Y * 1.87;
            ring(b, socket, X, Y, 0.38, 0.09, Mat::Gold);
            if pattern & (1 << i) != 0 {
                // A closed star versus an open ring, readable without bloom or colour.
                b.buf(Mat::Trim, q).cylinder(
                    Frame3 {
                        at: socket + Z * 0.2,
                        rot: Quat::from_rotation_arc(Y, -Z),
                    },
                    0.35,
                    0.32,
                    0.31,
                    16,
                );
                for axis in [X, Y] {
                    b.buf(Mat::Trim, q).tube(
                        &[
                            socket - axis * 0.57 - Z * 0.08,
                            socket - Z * 0.16,
                            socket + axis * 0.57 - Z * 0.08,
                        ],
                        0.067,
                        0.067,
                        6,
                    );
                }
            }
        }
        for s in [-1., 1.] {
            b.column(hub + X * w * s - Y * 3.5, 7.6, 0.56);
        }
        b.show_at(
            Mat::Frieze,
            Frame3::at(hub + Y * 3.36),
            vec3(w + 0.65, 0.45, 0.9),
            Vec3::ONE,
        );
    }
    architecture::lantern_walk(b, WING);
    let dial = M + Y * 4. + Z * 9.;
    b.solid_at(
        Mat::Tiles,
        Frame3::at(dial + Z * 0.65),
        vec3(5.5, 4.12, 0.39),
    );
    ring(b, dial, X, Y, 3.37, 0.16, Mat::Gold);
    b.buf(Mat::Trim, dial)
        .tube(&[dial + Y * 3.97, dial + Y * 3.28], 0.34, 0.04, 6);
    let iris = std::array::from_fn(|i| {
        let mut disk = Model::new();
        let r = 2.88 - i as f32 * 0.87;
        hoop(&mut disk, Mat::Gold, Vec3::ZERO, r, 0.18);
        for k in 0..12 {
            let a = k as f32 * PI / 6.;
            let p = vec3(a.sin(), a.cos(), 0.) * r;
            if k == 0 {
                gem(&mut disk, p - Z * 0.16, 0.32, Mat::Ember);
            } else {
                gem(&mut disk, p - Z * 0.12, 0.11, Mat::Rune);
            }
        }
        b.model(disk)
    });
    (b.model(lamp), b.model(vane), iris)
}

pub(in crate::world::level::orrery) fn instruments(b: &mut Builder) {
    let (mirror, silver, beam) = speculum(b);
    let (lamp, vane, iris) = screens(b);
    let mut lens = Model::new();
    buf(&mut lens, Mat::Gold).arch(Frame3::at(Vec3::ZERO), 3.7, 0.49, 0.32, 0., PI);
    let rail = D - Z * 9. + Y * 3.35;
    b.hull_at(
        Frame3::at(rail - Y * 1.61),
        vec3(7.25, 1.49, 0.69),
        Surface::Wood,
    );
    b.show_at(
        Mat::PavingDeep,
        Frame3::at(rail - Y * 1.66 - Z * 0.26),
        vec3(7.26, 0.47, 0.42),
        Vec3::ONE,
    );
    b.show_at(
        Mat::Gold,
        Frame3::at(rail - Y * 1.21 + Z * 0.063),
        vec3(7.35, 0.079, 0.32),
        Vec3::ONE,
    );
    b.show_at(
        Mat::PavingDeep,
        Frame3::at(rail - Y * 0.63 - Z * 0.46),
        vec3(7.35, 0.68, 0.34),
        Vec3::ONE,
    );
    b.show_at(
        Mat::Tiles,
        Frame3::at(rail - Y * 0.22 + Z * 0.29),
        vec3(7.32, 0.095, 0.49),
        Vec3::ONE,
    );
    b.show_at(
        Mat::Tiles,
        Frame3::at(rail - Y * 1.09 + Z * 0.21),
        vec3(7.22, 0.958, 0.076),
        Vec3::ONE,
    );
    for s in [-1., 1.] {
        let p = rail + X * s * 7.06;
        b.show_at(
            Mat::Marble,
            Frame3::at(p - Y * 0.89),
            vec3(0.33, 1.09, 0.61),
            Vec3::ONE,
        );
        b.hull_at(
            Frame3::at(p + Y * 0.46),
            vec3(0.24, 0.39, 0.24),
            Surface::Stone,
        );
        b.buf(Mat::Gold, p).lathe(
            Frame3::at(p),
            &[(0.4, 0.18), (0.34, 0.41), (0.18, 0.5), (0., 0.96)],
            9,
            false,
        );
    }
    buf(&mut lens, Mat::Wood).tube(&[X * 2.06, -X * 2.06], 0.095, 0.095, 8);
    for i in 0..4 {
        let p = rail + X * ((i as f32 - 1.5) * 3.1);
        b.column(p - Y * 3.35, 0.91, 0.41);
        if i == MOON {
            // Seat the fixed half proud of the blue carriage, in sight
            // from both controls. Only the upper half rides the rail.
            let face = p + Z * 0.617;
            for side in [-1., 1.] {
                let pin = face + X * side * 2.04;
                b.buf(Mat::Ember, p)
                    .tube(&[pin - Z * 0.17, pin + Z * 0.231], 0.192, 0.183, 10);
            }
            b.buf(Mat::Trim, p)
                .arch(Frame3::at(p + Z * 0.617), 3.7, 0.49, 0.32, PI, TAU);
        }
    }
    b.show_at(
        Mat::Wood,
        Frame3::at(rail - Y * 2.41),
        vec3(7.4, 0.19, 0.51),
        Vec3::ONE,
    );
    for s in [-1., 1.] {
        buf(&mut lens, Mat::Gold).tube(&[X * s * 2. - Y * 2.39, X * s * 2.], 0.12, 0.12, 10);
    }
    let mut gear = Model::new();
    hoop(&mut gear, Mat::Gold, Vec3::ZERO, 2.6, 0.145);
    gem(&mut gear, Y * 2.6, 0.35, Mat::Ember);
    let hub = L + Y * 3. + Z * 8.1;
    let mut rim = Buf::default();
    rim.arch(Frame3::at(hub + Z * 0.13), 5.67, 0.59, 0.39, 0., TAU);
    b.mesh_hull(&rim, Surface::Wood);
    b.buf(Mat::PavingDeep, hub).append(&rim, Mat4::IDENTITY);
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        let d = vec3(a.sin(), a.cos(), 0.);
        b.buf(if i == 0 { Mat::Glow } else { Mat::Rune }, hub).tube(
            &[hub + d * 3.2, hub + d * 2.87],
            0.21,
            0.055,
            7,
        );
    }
    let mut disk = Model::new();
    let rot = Mat4::from_rotation_x(PI / 2.);
    let mut band = Model::new();
    hoop(&mut band, Mat::Gold, Vec3::ZERO, 4.8, 0.26);
    buf(&mut disk, Mat::Gold).append(buf(&mut band, Mat::Gold), rot);
    for i in 0..5 {
        let a = TAU * i as f32 / 5.;
        let d = Z * a.cos() + X * a.sin();
        buf(&mut disk, Mat::Wood).tube(&[Vec3::ZERO, d * 4.75], 0.11, 0.19, 8);
        gem(
            &mut disk,
            d * 4.78,
            if i == 0 { 0.5 } else { 0.24 },
            if i == 0 { Mat::Glow } else { Mat::Gold },
        );
    }
    let f = F + Y * 6.;
    let mut ray = Model::new();
    buf(&mut ray, Mat::Gold).tube(&[-X * 5., X * 6.4], 0.24, 0.087, 10);
    gem(&mut ray, X * 5.85, 0.43, Mat::Ember);
    ring(b, f + X * 6. - Z * 0.92, X, Y, 0.72, 0.1, Mat::Marble);
    ring(
        b,
        f + Quat::from_rotation_x(-PI / 6.) * Z * 4.78,
        Z,
        Y,
        0.82,
        0.145,
        Mat::Marble,
    );
    // Suspension wires lead to the *fixed* verniers, never to the two
    // moving points. Follow them from above even when the colour is off.
    for (target, side) in [
        (f + X * 6. - Z * 0.92, X),
        (f + Quat::from_rotation_x(-PI / 6.) * Z * 4.78, Z),
    ] {
        let anchor = F + Y * 12.5 + side * 7.;
        b.buf(Mat::Gold, f)
            .tube(&[anchor, target + Y * 0.76], 0.072, 0.055, 9);
        b.buf(Mat::PavingDeep, f).lathe(
            Frame3::at(target + Y * 0.71),
            &[(0.186, -0.11), (0.23, 0.09), (0.18, 0.211), (0., 0.44)],
            8,
            false,
        );
    }
    let stars = std::array::from_fn(|i| stencil(b, i));
    let mut shadow = Model::new();
    buf(&mut shadow, Mat::Glow).cylinder(Frame3::at(Vec3::ZERO), 0.37, 0.37, 0.04, 12);
    b.level.instruments = Some(Instruments {
        glass: std::array::from_fn(|_| {
            let mut proxy = Buf::default();
            proxy.cylinder(
                Frame3 {
                    at: -Z * 0.19,
                    rot: Quat::from_rotation_x(PI / 2.),
                },
                2.8,
                2.8,
                0.38,
                32,
            );
            b.mesh_hull(&proxy, Surface::Stone)
        }),
        silver,
        mirror,
        beam,
        lamp,
        vane,
        grips: controls::grips(b),
        iris,
        stars,
        gear: b.model(gear),
        lens: b.model(lens),
        disk: b.model(disk),
        shadow: b.model(shadow),
        relic: controls::relic(b),
        bird: flight::build(b),
        gauges: sluice::build(b),
        ray: b.model(ray),
    });
}
