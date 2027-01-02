//! The cartographer's table. A model of the millrace and the old sun dial
//! are visible on the approach from either garden.
use super::*;
const WAX: Vec3 = vec3(0.804, 0.136, 0.115);

fn star(b: &mut Builder, p: Vec3, n: Vec3, r: f32, w: f32, mat: Mat, tone: Vec3) {
    let axis = n.any_orthonormal_vector();
    let up = n.cross(axis);
    let point = |a: f32, f: f32| p + (axis * a.cos() + up * a.sin()) * f * r;
    let g = b.buf(mat, p);
    g.tint = tone;
    for k in 0..8 {
        let a = k as f32 * PI * 0.25;
        let center = p + n * w;
        let tip = point(a, if k % 2 == 0 { 1. } else { 0.712 });
        let q = [
            point(a - PI * 0.125, 0.31),
            tip,
            point(a + PI * 0.125, 0.31),
        ];
        for j in 0..2 {
            let d = (q[j] - center).cross(q[j + 1] - center).normalize();
            g.quad(
                [center, q[j], q[j + 1], center],
                d,
                [[0., 0.], [0.15, 0.4], [0.29, 0.07], [0., 0.]],
                [1., 0.72, 1., 1.],
            );
        }
    }
    g.tint = Vec3::ONE;
}
fn marquetry(b: &mut Builder) {
    let p = Y * 0.023;
    let mut g = Buf {
        tint: COVE,
        ..Default::default()
    };
    for (lo, hi, c) in [
        (0., 1.616, SEA),
        (1.616, 1.823, BARK),
        (1.823, 2.65, COVE),
        (2.65, 2.711, SEA),
        (2.711, 2.816, LIME),
        (2.816, 2.973, PINE),
    ] {
        g.tint = c;
        g.lathe(Frame3::at(p), &[(hi, 0.), (lo, 0.)], 64, false);
    }
    b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
    star(b, p + Y * 0.017, Y, 2.56, 0.016, Mat::Gold, BRASS);
    for k in 0..32 {
        let a = k as f32 * TAU / 32.;
        let d = yaw_dir(a);
        let n = Y.cross(d);
        let q = p + d * 2.414 + Y * 0.021;
        if k % 4 != 0 {
            let u = if k % 2 == 0 { 0.183 } else { 0.104 };
            let g = b.buf(Mat::Marble, p);
            g.tint = if k % 2 != 0 { MINT } else { LIME };
            g.quad(
                [
                    q - d * u,
                    q + n * (u * 0.591),
                    q + d * u,
                    q - n * (u * 0.591),
                ],
                Y,
                [[0., 0.], [0.12, 0.13], [0.26, 0.], [0.12, -0.13]],
                [0.88, 1., 0.88, 1.],
            );
            g.tint = Vec3::ONE;
        }
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let q = vec3(5.011 * x, 0.018, 5.966 * z);
            trim(b, Mat::Wood, q, vec3(1.672, 0.008, 0.109), PINE);
            for d in [-1., 1.] {
                trim(
                    b,
                    Mat::Wood,
                    q + Z * d * 1.461 + X * (1.487 * x),
                    vec3(0.128, 0.008, 1.352),
                    SEA,
                );
            }
            star(b, q + Y * 0.019, Y, 0.736, 0.021, Mat::Trim, BRASS);
        }
    }
}

fn desk(b: &mut Builder) {
    let p = Vec3::ZERO;
    // A broad work top with an inlaid map. The legs leave feet and camera room.
    turn(
        b,
        Mat::Wood,
        BARK,
        p,
        &[
            (0., 0.),
            (1.045, 0.045),
            (1., 0.154),
            (0.638, 0.307),
            (0.41, 0.464),
            (0.583, 0.641),
            (1.301, 0.789),
            (1.35, 0.914),
            (0., 0.917),
        ],
        24,
    );
    round(b, p, 1.164, 0.916, Surface::Wood);
    hoop(b, p + Y * 0.782, Y, 1.296, 0.04, Mat::Gold, BRASS);
    hoop(b, p + Y * 0.156, Y, 0.982, 0.034, Mat::Trim, MINT);
    turn(
        b,
        Mat::Trim,
        SEA,
        p,
        &[
            (1.348, 0.884),
            (1.378, 0.93),
            (1.336, 0.971),
            (1.119, 0.973),
            (1.094, 0.932),
        ],
        36,
    );
    turn(b, Mat::Cloth, COVE, p, &[(1.142, 0.939), (0., 0.939)], 32);
    hoop(b, p + Y * 0.967, Y, 1.101, 0.017, Mat::Gold, BRASS);
    for k in 0..24 {
        let a = TAU * k as f32 / 24.;
        let v = yaw_dir(a);
        let p = p + Y * 0.979 + v * 1.227;
        if k % 3 == 0 {
            star(b, p, Y, 0.096, 0.034, Mat::Gold, BRASS)
        } else {
            rod(b, Mat::Gold, p - v * 0.042, p + v * 0.042, 0.014, BRASS)
        }
    }
    // Relief map of islands, mountains in light stone, red wax marks of return.
    for (k, (x, z, r, h)) in [
        (-0.53, -0.247, 0.249, 0.114),
        (-0.332, 0.209, 0.409, 0.21),
        (0.19, 0.465, 0.241, 0.137),
        (0.479, 0.132, 0.226, 0.134),
        (0.351, -0.306, 0.302, 0.226),
        (0.098, -0.733, 0.091, 0.069),
    ]
    .into_iter()
    .enumerate()
    {
        let pos = vec3(x, 0.943, z);
        turn(
            b,
            Mat::Plaster,
            LIME,
            pos,
            &[
                (r * 1.142, 0.004),
                (r * 0.87, 0.056),
                (r * 0.51, h * 0.604),
                (r * 0.202, h),
                (0., h),
            ],
            6 + k,
        );
        let q = pos + Y * h;
        if k % 2 == 0 {
            rod(b, Mat::Trim, pos, q + Y * 0.168, 0.015, PINE);
            let g = b.buf(Mat::Cloth, pos);
            g.tint = WAX;
            ball(g, q + Y * 0.159, 0.043);
            g.tint = Vec3::ONE;
        }
    }
    for k in 0..3 {
        let pos = vec3(-0.24, 1.042, -0.747) + Z * (k as f32 * 0.145);
        rod(
            b,
            Mat::Plaster,
            pos - X * 0.308,
            pos + X * 0.161,
            0.061,
            CREAM,
        );
        hoop(b, pos, X, 0.063, 0.016, Mat::Cloth, RED);
    }
    lamp(b, p + Y * 2.195, vec3(1.27, 0.826, 0.418), 4.3);
}

fn pendulum(b: &mut Builder, h: &mut House) {
    let at = vec3(0., 4.991, 0.);
    rod(b, Mat::Trim, at, at + Y * 2.464, 0.047, PINE);
    // A model of the bronze tide dial hangs above the table, with an orbiting moon.
    let mut m = Model::new();
    for (i, (r, a)) in [(1.294, 0.038), (1.061, 0.9), (0.822, -1.25), (0.61, 0.473)]
        .into_iter()
        .enumerate()
    {
        let normal = Quat::from_rotation_z(a) * Y;
        let tone = if i % 2 == 0 { BRASS } else { MINT };
        ring(
            part(&mut m, if i % 2 == 0 { Mat::Gold } else { Mat::Trim }, tone),
            Vec3::ZERO,
            normal,
            r,
            0.046,
            36,
        );
    }
    ball(part(&mut m, Mat::Ember, LIME), Vec3::ZERO, 0.287);
    ball(
        part(&mut m, Mat::Marble, CREAM),
        vec3(0.704, -0.869, 0.),
        0.143,
    );
    h.put(b, m, at, Motion::Orrery(0.122));
    for k in 0..8 {
        let d = yaw_dir(k as f32 * TAU / 8.);
        rod(b, Mat::Gold, at + d * 1.327, at + Y * 1.706, 0.016, BRASS);
        turn(
            b,
            Mat::Ember,
            LIME,
            at + d * 1.33,
            &[(0., -0.441), (0.083, -0.191), (0.074, -0.114), (0., 0.)],
            8,
        );
    }
    lamp(b, at - Y * 1.022, vec3(2.436, 1.87, 0.922), 7.63);
}

fn crest(b: &mut Builder, p: Vec3, n: Vec3) {
    let q = Quat::from_rotation_arc(Y, n);
    let g = b.buf(Mat::Trim, p);
    g.tint = SEA;
    g.cylinder(Frame3 { at: p, rot: q }, 0.717, 0.739, 0.069, 24);
    g.tint = Vec3::ONE;
    hoop(b, p + n * 0.059, n, 0.718, 0.056, Mat::Gold, BRASS);
    star(b, p + n * 0.092, n, 0.652, 0.139, Mat::Gold, BRASS);
    for s in [-1., 1.] {
        let d = Y.cross(n) * s;
        for j in 0..3 {
            let at = p + d * (1.176 + 0.194 * j as f32) + Y * ((j as f32 - 1.) * 0.217) + n * 0.085;
            rod(
                b,
                Mat::Trim,
                at - d * 0.314,
                at + d * 0.284 + Y * 0.112,
                0.057,
                PINE,
            );
            stud(b, at + d * 0.276 + Y * 0.11, n, 0.063);
        }
    }
}

fn luggage(b: &mut Builder, p: Vec3) {
    block(
        b,
        Mat::Cloth,
        p + Y * 0.309,
        vec3(0.434, 0.301, 0.249),
        BARK,
    );
    trim(b, Mat::Cloth, p + Y * 0.568, vec3(0.476, 0.124, 0.274), NUT);
    for x in [-0.239, 0.239] {
        trim(
            b,
            Mat::Cloth,
            p + Y * 0.391 + X * x,
            vec3(0.057, 0.356, 0.315),
            INK,
        );
        trim(
            b,
            Mat::Gold,
            p + Y * 0.469 + X * x - Z * 0.321,
            vec3(0.077, 0.058, 0.018),
            BRASS,
        );
    }
    let g = b.buf(Mat::Wood, p);
    g.tint = BARK;
    g.tube(
        &[
            p + vec3(-0.194, 0.685, 0.),
            p + vec3(-0.122, 0.836, 0.),
            p + vec3(0.127, 0.836, 0.),
            p + vec3(0.198, 0.685, 0.),
        ],
        0.036,
        0.036,
        9,
    );
    g.tint = Vec3::ONE;
    let roll = p + X * 0.634 + Y * 0.32;
    for i in 0..3 {
        let p = roll + yaw_dir(2.1 * i as f32) * 0.124;
        let end = p + Y * (0.333 + 0.092 * i as f32);
        rod(b, Mat::Cloth, p - Y * 0.299, end, 0.096, CREAM);
        hoop(b, end - Y * 0.245, Y, 0.095, 0.019, Mat::Cloth, WAX);
    }
}

fn herbs(b: &mut Builder, p: Vec3, i: u32) {
    turn(
        b,
        Mat::Plaster,
        CLAY,
        p,
        &[
            (0.371, 0.),
            (0.426, 0.094),
            (0.643, 0.685),
            (0.598, 0.872),
            (0.51, 0.953),
            (0.546, 1.031),
            (0.442, 1.046),
            (0.32, 0.854),
            (0., 0.871),
        ],
        16,
    );
    round(b, p, 0.547, 0.944, Surface::Stone);
    hoop(b, p + Y * 0.697, Y, 0.621, 0.064, Mat::Trim, MINT);
    for k in 0..4 {
        let v = yaw_dir((k as f32) * 1.783);
        let top = p + v * 0.46 + Y * (1.47 + 0.13 * k as f32);
        rod(b, Mat::Grass, p + Y * 0.884, top, 0.035, SEA);
        terrain::bush(b, top, 0.577, 0.19, i * 109 + k);
        for j in 0..3 {
            let fruit = top + yaw_dir(j as f32 * 2.4) * 0.447 + Y * 0.19;
            let g = b.buf(Mat::Grass, p);
            g.tint = if j % 2 == 0 { SAFFRON } else { RED };
            ball(g, fruit, 0.101);
            g.tint = Vec3::ONE;
        }
    }
}

/// Great globe in a turned stand, between shelves for rolled maps.
fn globe(b: &mut Builder, at: Vec3) {
    use furniture::*;
    let mut s = spot(b, at + X * 0.62, FRAC_PI_2);
    for k in 0..3 {
        let d = yaw_dir(k as f32 * TAU / 3. + 0.4);
        s.line(Mat::Wood, &[d * 0.5, d * 0.44 + Y * 0.16, d * 0.2 + Y * 0.34, d * 0.46 + Y * 0.78], 0.035, 0.03, WALNUT, 9);
        s.lathe(Mat::Gold, d * 0.5, &[(0., -0.0), (0.04, 0.), (0.045, 0.03), (0.02, 0.06)], 9, BRASS);
    }
    s.lathe(Mat::Wood, Y * 0.3, &[(0., 0.), (0.07, 0.02), (0.1, 0.08), (0.05, 0.14), (0., 0.16)], 14, WALNUT);
    s.lathe(Mat::Wood, Y * 0.78, &[(0.5, 0.), (0.6, 0.), (0.61, 0.03), (0.6, 0.055), (0.5, 0.055), (0.5, 0.)], 32, NUT);
    s.lathe(Mat::Gold, Y * 0.836, &[(0.585, 0.), (0.52, 0.)], 32, BRASS);
    let axis = Quat::from_rotation_z(0.41);
    let c = Y * 0.86;
    let ball: Vec<(f32, f32)> = (0..=16).map(|k| PI * (k as f32 / 16. - 0.5)).map(|a| (a.cos().max(0.) * 0.46, a.sin() * 0.46)).collect();
    s.turned(Mat::Cloth, c, axis, &ball, 36, COVE * 1.5);
    // Land, drawn from noise, a little above the sea.
    for i in 0..36 {
        for j in 2..16 {
            let corner = |i: usize, j: usize| {
                let (a, e) = (i as f32 * TAU / 36., PI * (j as f32 / 18. - 0.5));
                vec3(a.sin() * e.cos(), e.sin(), a.cos() * e.cos())
            };
            let q = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)];
            let mid = (q[0] + q[2]) * 0.5;
            let land = terrain::noise(mid * 2.1 + Vec3::splat(4.7)) + 0.4 * terrain::noise(mid * 5.3);
            if land > 0.1 {
                let tone = if land > 0.42 { CLAY } else { vec3(0.86, 0.76, 0.5) };
                s.patch(Mat::Cloth, q.map(|p| c + axis * p * 0.4655), axis * mid.normalize(), tone);
            }
        }
    }
    let ring: Vec<Vec3> = (0..=40).map(|k| k as f32 * TAU / 40.).map(|a| c + vec3(a.sin() * 0.505, a.cos() * 0.505, 0.)).collect();
    s.line(Mat::Gold, &ring, 0.014, 0.014, BRASS, 8);
    for d in [-1., 1.] {
        s.lathe(Mat::Gold, c + axis * Y * (d * 0.49) - Y * 0.02, &[(0., 0.), (0.03, 0.01), (0.03, 0.03), (0., 0.04)], 10, BRASS);
    }
    s.hull(Y * 0.65, vec3(0.44, 0.65, 0.44));
    for x in [-1., 1.] {
        // Pigeonholes full of charts.
        let mut s = spot(b, at + vec3(0.1, 0., x * 1.28), FRAC_PI_2);
        for w in [-0.5, -0.17, 0.17, 0.5] {
            s.bx(Mat::Wood, vec3(w, 0.75, 0.), vec3(0.018, 0.75, 0.3), WALNUT, 0.006);
        }
        s.bx(Mat::Wood, vec3(0., 0.75, -0.29), vec3(0.5, 0.75, 0.01), BARK, 0.);
        for k in 0..=5 {
            s.bx(Mat::Wood, Y * (0.06 + 0.285 * k as f32), vec3(if k == 5 { 0.55 } else { 0.5 }, 0.016, if k == 5 { 0.33 } else { 0.3 }), if k == 5 { NUT } else { WALNUT }, 0.006);
        }
        for i in 0..3 {
            for j in 0..5 {
                let n = (terrain::hash(i, j, (x * 3.) as i32 + 7) * 4.9) as i32;
                for k in 0..n {
                    let (dx, dy) = [(-0.075, 0.), (0.06, 0.), (-0.01, 0.1), (0.09, 0.11)][k as usize];
                    let p = vec3(-0.335 + 0.335 * i as f32 + dx, 0.12 + 0.285 * j as f32 + dy, 0.);
                    let out = 0.26 + 0.07 * terrain::hash(i + k, j, 31);
                    let tone = [CREAM, LINEN, vec3(0.93, 0.82, 0.62)][(i + j + k) as usize % 3];
                    s.rod(Mat::Cloth, p.with_z(-0.25), p.with_z(out), 0.042, tone);
                    s.disc(Mat::Cloth, p.with_z(out + 0.001), Z, 0.042, tone * 0.86);
                    s.disc(Mat::Cloth, p.with_z(out + 0.0025), Z, 0.016, BARK);
                    s.turned(Mat::Cloth, p.with_z(out - 0.07), Quat::from_rotation_x(FRAC_PI_2), &[(0.0435, 0.), (0.0435, 0.014)], 10, WAX);
                }
            }
        }
        s.hull(Y * 0.75, vec3(0.5, 0.75, 0.31));
        if x < 0. {
            pile(&mut s, vec3(-0.25, 1.505, 0.), 5, 3);
            s.lathe(Mat::Marble, vec3(0.2, 1.505, 0.), &[(0., 0.), (0.07, 0.), (0.13, 0.12), (0.06, 0.27), (0.08, 0.33), (0.065, 0.33)], 18, SEA);
        } else {
            plant(s.b, s.f.p(vec3(0., 1.505, 0.)), 0.95, 2, CLAY, 19);
        }
    }
    picture(b, vec3(-7.72, 2.65, at.z), X, vec2(0.95, 0.62), 1, BRASS * 0.8);
    lamp(b, at + vec3(1.35, 2.3, 0.), vec3(1.15, 0.82, 0.5), 3.4);
}

/// Panels, cornices and curtains along the walls.
fn walls(b: &mut Builder) {
    use crate::world::level::cloth::Dye;
    use furniture::*;
    use masonry::*;
    let door = |at: f32, r: f32| Hole::door(at, r + 0.3, 3., 0.5);
    let light = |at| Hole::window(at, 1.25, 1.125, 4.019, 1.25);
    let (ns, ew, east) = ([door(0., 2.95), light(-5.91), light(5.91)], [door(0., 2.4)], [door(0., 2.4), annexe::HALL_DOOR]);
    let wall = |n: Vec3, plane: f32, end: f32, holes| Wall { n, plane, from: -end, to: end, base: 0., top: &[], half: THICK, holes, tint: [WALL; 2] };
    for w in [wall(Z, 10., 7.4, &ns[..]), wall(-Z, -10., 7.4, &ns[..]), wall(X, 8., 9.36, &east[..]), wall(-X, -8., 9.36, &ew[..])] {
        w.panelling(b, -1., 1.02, PINE * 1.5, SEA * 0.82);
    }
    // Above the panels a pale coat of plaster up to the roof; the wall towards the lobby has its own.
    let round = |at: f32, r: f32, sill: f32, spring: f32| Hole { at, r, sill, spring, rise: r };
    let ends = [round(0., 2.86, 0., 3.372), round(-5.91, 1.24, 1.125, 4.019), round(5.91, 1.24, 1.125, 4.019)];
    let west = [round(0., 2.28, 0., 3.077)];
    let (gable, flat) = ([(-7.4, 8.86), (0., 11.5), (7.4, 8.86)], [(0., 7.9)]);
    for (w, top) in [(wall(Z, 10., 7.4, &ends[..]), &gable[..]), (wall(-Z, -10., 7.4, &ends[..]), &gable[..]), (wall(-X, -8., 9.36, &west[..]), &flat[..])] {
        Wall { top, tint: [WALL, annexe::HALL], ..w }.coat(b);
    }
    for z in [-10., 10.] {
        for x in [-5.91, 5.91] {
            curtains(b, vec3(x, 5.72, z - 0.42 * f32::signum(z)), -Z * f32::signum(z), 1.45, 4.3, 0.3, Dye::Bands(CLAY, SAFFRON), 0.5);
        }
    }
    rug(b, vec3(0., 0.0, -6.9), 0., vec2(1.5, 1.0), [RED, COVE, SAFFRON, LINEN]);
    rug(b, vec3(0., 0.0, 6.9), 0., vec2(1.5, 1.0), [RED, COVE, SAFFRON, LINEN]);
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    walls(b);
    marquetry(b);
    desk(b);
    pendulum(b, h);
    luggage(b, vec3(1.383, 0.02, -0.528));
    for s in [-1., 1.] {
        for n in [-Z, Z] {
            crest(b, Z * (10. * s) + Y * 7.274 + n * 0.273, n);
        }
        for d in [-1., 1.] {
            let q = vec3(d * 6.563, 0., s * 7.553);
            // Leave the windowsill and the globe accessible.
            if s < 0. {
                herbs(b, q, if d < 0. { 46 } else { 18 });
            }
            let at = vec3(d * 7.383, 0., s * 5.332);
            hanging_lamp(b, vec3(d * 5.43, 4.024, s * 6.989), 3.35, 0.413);
            if d < 0. && s > 0. {
                globe(b, at);
                continue;
            }
            block(b, Mat::Wood, at + Y * 0.48, vec3(0.354, 0.493, 1.854), PINE);
            block(b, Mat::Wood, at + Y * 0.979, vec3(0.409, 0.083, 1.922), NUT);
            for j in -1..=1 {
                let p = at + Z * (j as f32 * 1.22) - X * d * 0.363;
                trim(b, Mat::Wood, p + Y * 0.521, vec3(0.06, 0.323, 0.49), SEA);
                stud(b, p + Y * 0.716 - X * d * 0.069, -X * d, 0.057);
            }
            let q = at - X * d * 0.152;
            for j in 0..4 {
                let v = q + Z * ((j as f32 - 1.5) * 0.417);
                let h = 0.21 + 0.13 * (j % 3) as f32;
                turn(
                    b,
                    Mat::Plaster,
                    [CREAM, SEA, CLAY, MINT][j],
                    v + Y * 1.051,
                    &[
                        (0.124, 0.),
                        (0.185, h * 0.316),
                        (0.161, h * 0.653),
                        (0.079, h),
                        (0.082, h + 0.046),
                        (0., h + 0.02),
                    ],
                    10,
                );
            }
            let c = vec3(7.668 * d, 3.809, 5.288 * s);
            let n = -X * d;
            let g = b.buf(Mat::Cloth, c);
            g.tint = if s * d < 0. { SEA } else { RED };
            g.surface(18, 22, |u, v| {
                let w = (TAU * (3. * u + 0.121 * v)).cos() * 0.066;
                c + Y * (v - 0.5) * (3.643 - 0.604 * (u - 0.5).abs())
                    + n * (w + 0.145)
                    + Y.cross(n) * (u - 0.5) * 2.177
            });
            g.tint = Vec3::ONE;
            rod(
                b,
                Mat::Gold,
                c + Y * 1.779 + n * 0.14 - Z * 1.335,
                c + Y * 1.779 + n * 0.14 + Z * 1.335,
                0.053,
                BRASS,
            );
            let at = c + n * 0.267;
            star(b, at, n, 0.747, 0.05, Mat::Gold, BRASS);
            hoop(b, at, n, 0.824, 0.026, Mat::Marble, LIME);
            for a in [-1., 1.] {
                stud(b, at + Y * a * 1.12, n, 0.065);
            }
        }
    }
}
