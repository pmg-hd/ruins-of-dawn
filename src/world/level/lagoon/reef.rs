//! Each flooded block carries the traces of its former trade.
use super::*;
use diving::*;
use stone::*;
use terrain::hash;

fn coral(b: &mut Builder, p: Vec3, s: f32, seed: i32) {
    let mut g = Buf::default();
    g.tint = [RED, OCHRE, vec3(0.76, 0.246, 0.447), SEA][seed as usize % 4];
    for i in 0..6 {
        let a = i as f32 * 2.38;
        let d = vec3(a.cos(), 0., a.sin());
        let h = s * (0.47 + hash(i, seed, 601) * 0.53);
        let elbow = p + d * (s * 0.42) + Y * h * 0.48;
        let top = elbow + (Y * 0.52 + d * 0.29) * h;
        g.tube(&[p - Y * 0.094, elbow, top], s * 0.116, s * 0.044, 7);
        g.tube(
            &[
                elbow,
                elbow + Y * 0.17 * s - d * 0.092 * s,
                elbow + Y * 0.51 * h - d * 0.094 * s,
            ],
            s * 0.061,
            s * 0.034,
            6,
        );
        if i % 2 == 0 {
            g.tube(
                &[
                    elbow,
                    elbow + d * 0.271 * s,
                    elbow + d * 0.365 * s + Y * 0.24 * s,
                ],
                s * 0.059,
                s * 0.032,
                5,
            );
        }
    }
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Plaster, p).append(&g, Mat4::IDENTITY);
}
fn weed(b: &mut Builder, p: Vec3, size: f32, n: i32) {
    let g = b.buf(Mat::Grass, p);
    for i in 0..14 {
        let a = i as f32 * 2.39;
        let d = vec3(a.cos(), 0., a.sin());
        let x = Y.cross(d);
        let h = size * (0.49 + hash(i, n, 39) * 0.71);
        let tip = |j: i32, s: f32| {
            let t = j as f32 / 5.;
            let w = (0.21 + t * 0.29) * t + 0.094 * (t * TAU + a).sin();
            p + (Y * t + d * w) * h + X * (t * t * 0.37) + x * (1. - t) * s * 0.15
        };
        let tone = vec3(0.065, 0.317 + hash(n, 34, i) * 0.286, 0.248);
        for j in 0..5 {
            let pts = [tip(j, -1.), tip(j, 1.), tip(j + 1, 1.), tip(j + 1, -1.)];
            let start = g.verts.len() as u32;
            for (k, p) in pts.into_iter().enumerate() {
                let v = (j + if k > 1 { 1 } else { 0 }) as f32 * 0.2;
                g.vert(
                    p,
                    d,
                    [if k == 1 || k == 2 { 1. } else { 0. }, v],
                    tone * (0.4 + v * 0.57),
                    v * 0.35,
                );
            }
            g.tri(start, start + 1, start + 2);
            g.tri(start, start + 2, start + 3);
        }
    }
}
fn jar(b: &mut Builder, p: Vec3, r: f32, dye: Vec3) {
    let mut g = Buf {
        tint: dye,
        ..Default::default()
    };
    let profile = [
        (0.42, 0.),
        (0.67, 0.16),
        (0.93, 0.89),
        (1., 1.39),
        (0.93, 1.61),
        (0.53, 2.06),
        (0.49, 2.39),
        (0.68, 2.54),
        (0.48, 2.59),
        (0.33, 2.27),
        (0., 2.13),
    ]
    .map(|(w, h)| (w * r, h * r));
    g.lathe(Frame3::at(p), &profile, 14, true);
    for k in [-1., 1.] {
        g.tube(
            &[
                p + (X * 0.87 * k + Y * 1.47) * r,
                p + (X * 1.284 * k + Y * 1.96) * r,
                p + (X * 0.94 * k + Y * 2.27) * r,
                p + (X * 0.44 * k + Y * 2.27) * r,
            ],
            r * 0.096,
            r * 0.091,
            7,
        );
    }
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Marble, p).append(&g, Mat4::IDENTITY);
    ring(b.buf(Mat::Gold, p), p + Y * r * 1.39, Y, r, 0.057, 16);
}
fn alley(b: &mut Builder, r: Reach, n: i32) {
    let col = r.side();
    for k in [-1., 1.] {
        for j in 0..10 {
            let t = (j as f32 + 0.57) * r.len * 0.1;
            let f = hash(n, j, k as i32);
            let extent = if r.bank == DRAIN.bank {
                6.11
            } else {
                r.w - 2.44 - 1.42 * f
            };
            let at = r.p(t, k * extent).with_y(r.bed);
            weed(b, at, 1.56 + 1.34 * f, j + n);
            let channel =
                k > 0. && ((n == 0 && (t - 18.).abs() < 5.8) || (n == 4 && (t - 21.8).abs() < 5.8));
            if j % 2 == 0 && !channel {
                coral(b, at + r.d * 0.74, 1.36 + 0.57 * f, n + j);
            }
        }
        for j in 0..4 {
            let q = r
                .p(r.len * 0.5 - 4. + 2.47 * j as f32, k * (r.w - 2.71))
                .with_y(r.bed);
            if r.bank == HULL.bank || r.bank == LOCK.bank {
                continue;
            }
            jar(
                b,
                q,
                0.46 + hash(n, j, 214) * 0.47,
                if j % 2 == 0 { OCHRE } else { SEA },
            );
        }
    }
    // Two fronds curl through each broken opening. Keep the broad
    // middle free for turning at the deepest point of a dive.
    let mouths: &[(f32, f32, f32)] = match n {
        0 => &[(13., 0., 5.13), (24., -2.44, 5.12)],
        1 => &[(15., 3.3, 4.58), (30., -3.3, 4.5)],
        2 => &[(15., -3.71, 5.12), (33., 3.91, 5.16)],
        3 => &[(15., 2.4, 4.41), (30., -2.2, 4.96)],
        4 => &[(14.69, -2.41, 4.61), (29.41, 3.38, 4.7)],
        5 => &[(13.5, 0., 4.34)],
        _ => &[(14.4, 0., 4.221)],
    };
    for &(t, offset, w) in mouths {
        for k in [-1., 1.] {
            let foot = r.p(t, offset + k * (w + 0.47)).with_y(r.bed);
            for sign in [-1., 1.] {
                let p = foot + r.d * sign * 2.18;
                coral(b, p, 1.04 + hash(t as i32, n, k as i32) * 0.56, n + 5);
                weed(b, p + col * k * 1.04, 1.94, 5 + n);
                let q = p + Y * 0.97;
                lamp(b, q, vec3(0.52, 1.21, 1.47), 4.75);
            }
        }
        if n == 1 || n == 4 {
            let p = r.p(t, offset).with_y(r.bed + 0.26);
            // Cut the reveal through the whole depth of the arch. A
            // freestanding outer ring leaves a foothold inside the soffit.
            let mut spandrel = Buf {
                tint: WHITE,
                ..Default::default()
            };
            let spring = 0.45;
            spandrel.arched_wall(
                Frame3::yaw(p - Y * spring, dir_yaw(r.d)),
                2. * w + 1.24,
                w + 2.14,
                4.714,
                2. * w + 0.342,
                0.,
                spring,
            );
            b.mesh_hull(&spandrel, Surface::Stone);
            b.buf(Mat::StoneDeep, p).append(&spandrel, Mat4::IDENTITY);
            for s in [-1., 1.] {
                let q = p + r.d * s * 2.095;
                let mut jamb = Buf {
                    tint: if n == 1 { SEA } else { OCHRE },
                    ..Default::default()
                };
                jamb.arch(Frame3::yaw(q, dir_yaw(r.d)), 2. * w, 0.52, 0.76, 0., PI);
                b.mesh_hull(&jamb, Surface::Stone);
                b.buf(Mat::Marble, q).append(&jamb, Mat4::IDENTITY);
                let p = (q + r.d * s * 0.33).with_y(r.bank.y + 1.01);
                ring(b.buf(Mat::Trim, p), p, r.d, 1.87, 0.126, 29);
            }
        }
    }
}
fn chain_lock(b: &mut Builder) {
    let j = LOCK.p(21.8, 0.).with_y(LOCK.bed);
    for k in [1., -1.] {
        let p = j + X * k * 7.13;
        chain(b, p + Y * 15., p + Y * 0.33);
        let at = p + Y * 0.98;
        let mut g = Buf::default();
        g.lathe(
            Frame3::at(at),
            &[
                (1.61, -1.12),
                (1.54, -0.48),
                (1.11, 1.31),
                (0.49, 1.74),
                (0., 1.81),
            ],
            16,
            false,
        );
        b.mesh_hull(&g, Surface::Stone);
        b.buf(Mat::Gold, at).append(&g, Mat4::IDENTITY);
        let a = p + Y * 4.91;
        lamp(b, a, vec3(0.42, 1.49, 2.14), 6.73);
        for n in 0..5 {
            let a = p + Y * (2.06 + n as f32 * 1.76);
            ring(b.buf(Mat::Trim, p), a, Y, 0.64, 0.07, 13);
        }
    }
    chain(b, j - Y * 0.073 - X * 4.69, j - Y * 0.074 + X * 13.47);
    for (jj, x) in [(0, -2.48), (1, 3.33)] {
        let p = LOCK
            .p(if jj == 0 { 8. } else { 35. }, x + 2.88)
            .with_y(LOCK.bed);
        chain(b, p, p + Z * 6.98);
    }
}

fn bath(b: &mut Builder) {
    let at = BATH.p(22.5, 0.) + Y * 6.82;
    for i in 0..14 {
        let u = TAU * i as f32 / 14.;
        let d = vec3(u.cos(), 0., u.sin());
        let p = at + d * 11.73;
        if [2, 3, 8, 12].contains(&i) {
            continue;
        }
        let mut g = Buf {
            tint: if i % 2 == 0 { SEA } else { BLUE },
            ..Default::default()
        };
        let form = [
            (12.11, 0.),
            (12.38, 0.48),
            (11.12, 1.41),
            (9.77, 4.94),
            (7.1, 7.46),
            (3.42, 8.89),
            (1.56, 8.19),
        ];
        g.lathe_arc(Frame3::at(at), &form, 5, true, u, u + TAU / 14.);
        b.buf(Mat::Marble, p).append(&g, Mat4::IDENTITY);
        let ribs = form.map(|(r, h)| at + d * r + Y * (h + 0.18));
        b.buf(Mat::Gold, p).tube(&ribs, 0.19, 0.13, 8);
        if [1, 5, 9, 11].contains(&i) {
            let post = p.with_y(BATH.bed);
            let mut pier = Buf::default();
            pier.lathe(
                Frame3::at(post),
                &[
                    (1.36, -0.2),
                    (1.19, 1.43),
                    (0.79, 2.61),
                    (0.74, 13.79),
                    (1.24, 15.64),
                    (1.41, 16.03),
                    (0., 16.03),
                ],
                10,
                false,
            );
            b.mesh_hull(&pier, Surface::Stone);
            b.buf(Mat::Stone, p).append(&pier, Mat4::IDENTITY);
            for h in [3.4, 5.2, 9.1, 11.6, 13.9] {
                ring(b.buf(Mat::Trim, p), post + Y * h, Y, 0.78, 0.085, 12);
            }
        }
    }
    ring(b.buf(Mat::Gold, at), at, Y, 11.92, 0.328, 37);
    for s in [-1., 1.] {
        let q = C + Z * 25.53;
        beam(
            b,
            q + X * s * 0.51 - Y * 0.54,
            q + X * s * 0.51 + Y * 3.67,
            0.149,
            WHITE,
        );
        let v = K - Z * 18.31 + X * s * 0.51;
        beam(b, v - Y * 8.42, v + Y * 2.47, 0.24, WHITE);
        buoy(b, v + Y * 2.91, true);
    }
    let q = C + Z * 25.53;
    jar(b, q, 0.7, BLUE);
    buoy(b, q + Y * 3.16, false);
    b.hull_at(
        Frame3::at(q + Y * 2.71),
        vec3(0.33, 0.92, 0.33),
        Surface::Wood,
    );
    beam(
        b,
        q + Y * 3.64 - X * 0.72,
        q + Y * 3.64 + X * 0.72,
        0.13,
        WHITE,
    );
}

fn desks(b: &mut Builder) {
    for s in [-1., 1.] {
        for j in 0..4 {
            let p = SCHOOL.p(20. + j as f32 * 3.18, 7.74 * s).with_y(SCHOOL.bed);
            let t = p + Y * 1.38;
            solid(b, Mat::Wood, t, vec3(1.69, 0.14, 0.83), WHITE);
            for x in [-1., 1.] {
                let a = t + X * x * 1.46;
                beam(b, a, a - Y * 1.52, 0.11, WHITE);
            }
            let q = p + Z * 1.24 + Y * 0.69;
            solid(b, Mat::Wood, q, vec3(1.39, 0.12, 0.32), WHITE);
            for x in [-1., 1.] {
                beam(
                    b,
                    q + X * 1.17 * x - Y * 0.81,
                    q + X * 1.17 * x + Y * 0.069,
                    0.106,
                    WHITE,
                );
            }
            let p = t + Y * 0.22;
            painted(b, Mat::Stone, p, vec3(0.49, 0.091, 0.39), WHITE, 0.039);
        }
    }
    // The missing tile in the schoolyard survives below the waterline.
    let motif = market::fish(1.44, OCHRE, true);
    let at = SCHOOL.p(30.67, -6.14).with_y(-2.91);
    solid(
        b,
        Mat::Marble,
        at + Z * 0.429,
        vec3(2.312, 2.39, 0.297),
        BLUE,
    );
    let mut boss = Buf {
        tint: BLUE,
        ..Default::default()
    };
    boss.tube(&[at - Z * 0.146, at + Z * 0.21], 1.64, 1.72, 27);
    b.mesh_hull(&boss, Surface::Stone);
    b.buf(Mat::Marble, at).append(&boss, Mat4::IDENTITY);
    ring(b.buf(Mat::Trim, at), at - Z * 0.096, Z, 1.71, 0.131, 27);
    market::medallion(b, at, 1.369);
    lamp(b, at - Z * 1.47, vec3(2.34, 1.49, 0.51), 6.22);
    let missing = tide::LESSON[2];
    for j in 0..=missing {
        let pos = at + Y * ((j as f32 - missing as f32 * 0.5) * 1.48) - Z * 0.17;
        market::motif(b, &motif, pos, 0., true);
        let mut raised = Buf::default();
        raised.append(
            &motif[&Mat::Marble],
            Mat4::from_rotation_translation(Quat::from_rotation_y(PI), pos),
        );
        b.mesh_hull(&raised, Surface::Stone);
    }
    let t = E + vec3(0., 7.83, -18.84);
    skyline::roof(b, t, Z, 4.82, 13., 3.71, RED, true);
    for s in [-1., 1.] {
        let p = t + X * 11.75 * s;
        beam(b, p.with_y(-7.), p, 0.64, WHITE);
        beam(b, p - Y * 4.06, p - X * 4.72 * s, 0.271, WHITE);
    }
}
pub(super) fn build(b: &mut Builder) {
    for (i, r) in DISTRICTS.into_iter().enumerate() {
        alley(b, r, i as i32);
    }
    bath(b);
    chain_lock(b);
    desks(b);
}
