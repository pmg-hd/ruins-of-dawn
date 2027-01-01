//! The race winds between two scalloped banks. Its deepest part passes
//! beneath the stone footbridge. Flat rock shelves lead out to the orchard.
use super::*;
use glam::Vec3Swizzles;
const SURFACE: f32 = -0.348;
const BED: f32 = -3.671;
const CURRENT: Vec3 = vec3(0.491, 0.754, 0.632);
const WHEEL: Vec3 = vec3(32.958, 2.592, 4.592);

fn width(z: f32, s: f32) -> f32 {
    let bend = 0.885 * (z * 0.24 + s * 0.453).cos() + 0.319 * (z * 0.63 + s * 0.758).sin();
    1.558 + s * bend + 0.162 * (z * 1.672 + s * 0.324).cos()
}

fn shore(b: &mut Builder, x: f32, s: f32) {
    // Smooth cross sections are wide enough for walking out by either bank.
    let section = [
        (-0.391, -0.169),
        (0.055, -0.071),
        (0.391, -0.123),
        (0.687, -0.29),
        (1.068, -0.583),
        (1.693, -0.873),
        (2.08, -1.166),
        (2.41, -1.431),
        (2.613, -1.94),
        (2.729, -2.74),
        (2.904, -3.946),
    ];
    const COUNT: usize = 112;
    let mut g = Buf {
        uv_scale: 4.61,
        ..Default::default()
    };
    let point = |u: f32, v: usize| {
        let z = -36.158 + u * 77.385;
        let (n, y) = section[v];
        let widen = width(z, s) - 1.334;
        let mix = if n < 0. { 0. } else { f32::min(n, 1.) };
        let p = vec3(x + s * (n + mix * widen * 0.568), y, z);
        let dy = 0.047 * (3. * z + n).sin() + 0.031 * (1.691 * z + 2.115 * n).cos();
        p + Y * mix * dy
    };
    for j in 0..section.len() - 1 {
        for i in 0..COUNT {
            let a = i as f32 / COUNT as f32;
            let c = (i + 1) as f32 / COUNT as f32;
            let q = [point(a, j), point(c, j), point(c, j + 1), point(a, j + 1)];
            let normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize() * s;
            g.tint = if j < 4 {
                vec3(0.881, 0.918, 0.706)
            } else {
                CURRENT
            };
            let uv = q.map(|p| [(p.x - s * p.y) * 0.197, p.z * 0.19]);
            g.quad(
                q,
                normal,
                uv,
                q.map(|p| {
                    (0.831 + 0.102 * p.y + 0.119 * terrain::noise(p * 1.342)).clamp(0.304, 1.)
                }),
            );
        }
    }
    cast(b, Mat::Rock, vec3(x, 0., 0.), &g);
    // The full return below the bank goes down to bedrock. Swimming cannot
    // carry Kaia under the lawn at a particularly narrow bend.
    let a = x - s * 0.362;
    floor(
        b,
        vec3(a - 0.384, BED - 0.14, -36.521),
        vec3(a + 0.384, -0.174, 41.637),
        Mat::Rock,
        CURRENT,
    );
    let mut rng = terrain::Rng::new(if s > 0. { 573 } else { 772 });
    for i in 0..48 {
        let z = rng.range(-34.411, 39.184);
        if [-19.63, -2.5, 17.34, 24.67, 29.55]
            .iter()
            .any(|v| (z - *v).abs() < 3.032)
            || (s > 0. && (0.1..11.419).contains(&z))
        {
            continue;
        }
        let p = vec3(x + s * rng.range(-1.597, 0.212), -0.09, z);
        let r = rng.range(0.318, 1.27);
        if i % 3 == 0 {
            terrain::rock(b, p, vec3(1., 0.851, 1.224) * r, i * 27 + 292)
        } else {
            terrain::bush(b, p, r, rng.unit() * 0.42, 819 + i as u32 * 79);
        }
        for j in 0..3 {
            let q = p + Z * (j as f32 - 1.) * 0.277 + X * s * 0.402;
            let end = q + Y * rng.range(0.437, 1.097) + X * s * rng.range(-0.197, 0.252);
            rod(b, Mat::Grass, q - Y * 0.406, end, 0.018, PINE);
            rod(
                b,
                Mat::Grass,
                end.lerp(q, 0.189),
                end,
                0.044,
                if j == 1 { CLAY } else { BARK },
            )
        }
    }
}

fn bridge(b: &mut Builder, z: f32, stone: bool) {
    let p = vec3(35.5, 0., z);
    let width = if stone { 1.618 } else { 1.121 };
    let len = 5.339;
    let plank = if stone { Mat::Marble } else { Mat::Wood };
    floor(
        b,
        p - vec3(len, 0.293, width),
        p + vec3(len, 0.187, width),
        plank,
        if stone { LIME } else { NUT },
    );
    for s in [-1., 1.] {
        let q = p + Z * s * (width - 0.086);
        if stone {
            stone_arch(b, q - Y * 4.077, Z, 3.515, 0.634, 0.495, LIME);
            for a in [-1., 1.] {
                block(
                    b,
                    Mat::Stone,
                    q + X * a * 4.351 - Y * 1.834,
                    vec3(0.818, 1.963, 0.357),
                    WALL,
                );
            }
        }
        for (j, x) in [-5.021, -2.613, 0., 2.613, 5.021].into_iter().enumerate() {
            let a = q + X * x;
            block(
                b,
                plank,
                a + Y * 0.672,
                vec3(0.137, 0.641, 0.144),
                if stone { SEA } else { BARK },
            );
            trim(
                b,
                Mat::Trim,
                a + Y * 1.294,
                vec3(0.186, 0.084, 0.194),
                BRASS,
            );
            if j == 0 || j == 4 {
                turn(
                    b,
                    Mat::Ember,
                    LIME,
                    a + Y * 1.365,
                    &[
                        (0., 0.),
                        (0.162, 0.021),
                        (0.197, 0.356),
                        (0.075, 0.39),
                        (0., 0.482),
                    ],
                    8,
                );
                turn(
                    b,
                    Mat::Trim,
                    PINE,
                    a + Y * 1.693,
                    &[(0., 0.), (0.258, 0.025), (0., 0.206)],
                    8,
                );
                if s > 0. {
                    lamp(b, a + Y * 1.476, vec3(1.375, 0.759, 0.378), 3.369)
                }
            }
        }
        block(b, Mat::Wood, q + Y * 1.136, vec3(5.251, 0.068, 0.086), SEA);
        if stone {
            block(b, Mat::Wood, q + Y * 0.422, vec3(5.218, 0.069, 0.091), NUT);
            for j in 0..8 {
                let a = q + X * (j as f32 * 1.228 - 4.298) + Y * 0.774;
                for dir in [-1., 1.] {
                    angled(
                        b,
                        Mat::Wood,
                        a,
                        vec3(0.423, 0.059, 0.064),
                        Quat::from_rotation_z(dir * 0.772),
                        PINE,
                        0.021,
                    )
                }
            }
        } else {
            rope(b, q - X * 5., q - X * 0.146, 0.235, 0.043);
            rope(b, q + X * 0.146, q + X * 5., 0.235, 0.043)
        }
    }
}

fn wheel(b: &mut Builder, h: &mut House) {
    let p = WHEEL;
    // A flume from the upper spring feeds an overshot wheel. Shafts and
    // brackets stand still. All the paddles turn about the same axle.
    let mut m = Model::new();
    for s in [-1., 1.] {
        let d = X * 0.708 * s;
        for r in [0.613, 2.417, 2.702] {
            ring(
                part(&mut m, Mat::Wood, if r > 2.6 { PINE } else { NUT }),
                d,
                X,
                r,
                0.121,
                36,
            )
        }
        for j in 0..12 {
            let a = j as f32 * TAU / 12.;
            let q = Quat::from_rotation_x(a);
            let r = q * Y;
            part(&mut m, Mat::Wood, NUT).bevel_box(
                Frame3 {
                    at: d + r * 1.423,
                    rot: q,
                },
                vec3(0.118, 1.081, 0.124),
                0.017,
            );
            for k in [0.603, 2.404] {
                rivet(
                    part(&mut m, Mat::Gold, BRASS),
                    d + X * 0.112 * s + r * k,
                    X * s,
                    0.088,
                )
            }
        }
    }
    for j in 0..24 {
        let q = Quat::from_rotation_x(j as f32 * TAU / 24.);
        part(&mut m, Mat::Wood, if j % 3 == 0 { SEA } else { NUT }).bevel_box(
            Frame3 {
                at: q * Y * 2.606,
                rot: q,
            },
            vec3(0.881, 0.343, 0.077),
            0.021,
        );
    }
    h.put(b, m, p, Motion::Wheel);
    for s in [-1., 1.] {
        let end = p + X * s * 1.252;
        block(
            b,
            Mat::Stone,
            end.with_y(0.091),
            vec3(0.254, 2.731, 0.486),
            WALL,
        );
        block(
            b,
            Mat::Wood,
            end - Y * 0.116,
            vec3(0.317, 0.292, 0.527),
            SEA,
        );
        // The cutwater keeps the wheel well separate from the swimming lane.
        block(
            b,
            Mat::Stone,
            end.with_y(-1.279),
            vec3(0.314, 2.283, 3.386),
            SHADE,
        );
        block(
            b,
            Mat::Marble,
            end.with_y(1.068),
            vec3(0.361, 0.119, 3.432),
            LIME,
        );
        for z in [-1., 1.] {
            girder(
                b,
                end + Z * z * 2.683 - Y * 1.49,
                end - Y * 0.281,
                0.113,
                0.14,
                Mat::Wood,
                NUT,
            );
        }
    }
    for s in [-1., 1.] {
        let end = p + Z * s * 3.238;
        block(
            b,
            Mat::Stone,
            end.with_y(-1.645),
            vec3(1.294, 2.676, 0.246),
            LIME,
        );
        block(
            b,
            Mat::Wood,
            end.with_y(1.133),
            vec3(1.411, 0.126, 0.305),
            SEA,
        );
    }
    tube(b, p - X * 3.858, p + X * 1.819, 0.22, Mat::Trim, INK);
    stud(b, p + X * 1.847, X, 0.211);
    let chute = vec3(32.939, 5.413, 6.223);
    for s in [-1., 1.] {
        block(
            b,
            Mat::Wood,
            chute + X * s * 0.681 + Z * 4.204,
            vec3(0.114, 0.297, 4.201),
            NUT,
        );
    }
    block(
        b,
        Mat::Wood,
        chute + Z * 4.19 - Y * 0.123,
        vec3(0.644, 0.236, 4.256),
        BARK,
    );
    b.water_rect(vec2(32.354, 6.211), vec2(33.534, 14.603), 5.526, 0.248);
    terrain::waterfall(b, chute + Y * 0.11, -Z, 1.147, 5.533 - SURFACE, 2.873);
    terrain::waterfall(b, vec3(32.926, 7.217, 15.439), -Z, 1.108, 1.691, 1.327);
    for (i, (x, z, r, y)) in [
        (30.178, 13.572, 2.317, 6.766),
        (32.768, 16.957, 2.186, 7.619),
        (33.389, 16.392, 1.327, 6.471),
        (30.76, 18.816, 2.457, 4.871),
        (33.013, 18.387, 2.294, 3.934),
    ]
    .into_iter()
    .enumerate()
    {
        terrain::rock(
            b,
            vec3(x, -0.638, z),
            vec3(r, y, r * 0.914),
            591 + i as i32 * 73,
        )
    }
}

fn stones(b: &mut Builder, z: f32) {
    // The middle stepping stone sits on an arch. Even with the five dry
    // steps in place, a swimmer can pass right underneath.
    stone_arch(
        b,
        vec3(35.492, -2.918, z - 0.068),
        Z,
        1.297,
        0.779,
        0.321,
        SHADE,
    );
    for j in 0..5 {
        let x = 31.948 + j as f32 * 1.772;
        let at = vec3(x, 0., z + 0.338 * (j as f32 * 1.871).sin());
        let y = 0.137 + 0.173 * (j as f32 * 1.42).sin();
        let mut g = Buf {
            tint: LIME,
            ..Default::default()
        };
        g.lathe(
            Frame3::yaw(at, 0.397 * j as f32),
            &[
                (0.736, if j == 2 { -1.409 } else { -3.75 }),
                (0.596, -0.591),
                (0.669, y - 0.136),
                (0.587, y),
                (0., y),
            ],
            7,
            false,
        );
        cast(b, Mat::Rock, at, &g);
    }
}
fn cascade(b: &mut Builder) {
    for (x, z, r, h, i) in [
        (32.748, 38.801, 3.927, 5.63, 831),
        (36.813, 39.637, 3.217, 5.029, 413),
        (39.516, 37.159, 3.126, 6.31, 1227),
        (28.946, 35.638, 3.021, 5.364, 33),
        (41.581, 33.128, 2.181, 2.464, 45),
        (47.997, 36.026, 3.876, 6.435, 71),
    ] {
        let p = vec3(x, -0.596, z);
        terrain::rock(b, p, vec3(r, h, r * 0.843), i);
        terrain::bush(b, p + Y * h * 0.819, 1.783, 0.35, i as u32);
    }
    let lip = vec3(35.513, 3.856, 36.841);
    terrain::waterfall(b, lip, -Z, 4.119, lip.y - SURFACE, 1.82);
    terrain::waterfall(
        b,
        vec3(32.993, 2.819, 36.426),
        -Z,
        0.957,
        2.819 - SURFACE,
        1.619,
    );
    terrain::hanging_vines(
        b,
        vec3(37.716, 3.209, 35.89),
        vec3(39.928, 3.318, 34.599),
        -Z,
        1.67,
        193,
    );
}

// Cast-iron penstock at the tail of the race. The two stone cheeks carry
// the spindle. The grating is solid down to the bed even at low water.
fn sluice(b: &mut Builder) {
    let p = vec3(35.549, 0., -34.733);
    let span = 2.047;
    let sill = p - Y * 0.052;
    stone_arch(b, sill, Z, span, 1.994, 0.537, SHADE);
    for s in [-1., 1.] {
        let a = p + X * s * (span + 0.647);
        block(
            b,
            Mat::Stone,
            a - Y * 0.319,
            vec3(0.773, 3.867, 1.414),
            LIME,
        );
        block(
            b,
            Mat::Marble,
            a + Y * 3.622,
            vec3(0.891, 0.184, 1.581),
            PINE,
        );
        trim(b, Mat::Wood, a + Y * 3.865, vec3(0.614, 0.187, 0.761), NUT);
        turn(
            b,
            Mat::Trim,
            BRASS,
            a + Y * 4.089,
            &[(0.427, -0.064), (0.216, 0.105), (0., 0.518)],
            7,
        );
        terrain::hanging_vines(
            b,
            a - X * 0.682 + Y * 3.488 + Z * 1.446,
            a + X * 0.688 + Y * 3.486 + Z * 1.446,
            Z,
            2.49,
            if s < 0. { 14 } else { 106 },
        );
        for t in [-1., 1.] {
            let q = a + X * 0.344 * t;
            trim(
                b,
                Mat::Trim,
                q + Y * 2.052 + Z * 1.42,
                vec3(0.092, 0.834, 0.124),
                SEA,
            );
            stud(b, q + Y * 1.241 + Z * 1.54, Z, 0.117)
        }
    }
    block(
        b,
        Mat::Trim,
        p - Z * 0.971 - Y * 0.492,
        vec3(2.105, 3.302, 0.248),
        INK * 0.4,
    );
    for j in -5..=5 {
        let x = j as f32 * 0.361;
        let top = (span * span - x * x).sqrt();
        let h = (top - BED) * 0.5;
        let q = p + X * x + Z * 0.534;
        block(b, Mat::Trim, q + Y * (top - h), vec3(0.056, h, 0.079), PINE);
        for t in [-1.572, 0.363] {
            stud(b, q + Y * t + Z * 0.147, Z, 0.048);
        }
    }
    for y in [-1.572, 0.363] {
        block(
            b,
            Mat::Trim,
            p + Z * 0.619 + Y * y,
            vec3(2.104, 0.102, 0.058),
            BARK,
        );
    }
    let g = p + Y * 3.626;
    block(b, Mat::Wood, g, vec3(2.87, 0.229, 0.379), BARK);
    let mid = p + Y * 3.318 + Z * 1.389;
    tube(b, mid + Y * 0.891, mid - Y * 0.97, 0.077, Mat::Trim, PINE);
    let mut rim = Buf {
        tint: RED,
        ..Default::default()
    };
    ring(&mut rim, mid, Z, 0.629, 0.073, 17);
    cast(b, Mat::Trim, mid, &rim);
    hoop(b, mid, Z, 0.174, 0.056, Mat::Gold, BRASS);
    for i in 0..6 {
        let d = Quat::from_rotation_z(PI * i as f32 / 3.) * Y;
        tube(b, mid, mid + d * 0.776, 0.042, Mat::Trim, SEA);
        stud(b, mid + d * 0.783, Z, 0.089)
    }
    tube(b, mid - Z * 1.631, mid + Z * 0.096, 0.105, Mat::Wood, NUT);
    terrain::hanging_vines(
        b,
        p + vec3(-1.662, 3.318, 0.721),
        p + vec3(1.574, 3.322, 0.721),
        Z,
        1.671,
        331,
    );
    for s in [-1., 1.] {
        let q = p + X * s * 3.849 + Z * 0.862;
        terrain::rock(
            b,
            q - Y * 0.724,
            vec3(1.618, 2.593, 2.476),
            if s < 0. { 861 } else { 793 },
        );
        terrain::bush(
            b,
            q + Y * 1.392,
            1.463,
            0.41,
            if s < 0. { 920 } else { 302 },
        );
    }
}

fn ribbon(g: &mut Buf, p: Vec3, r: f32, d: Vec3, shade: Vec3) {
    let w = Y.cross(d);
    g.tint = shade;
    g.surface(1, 4, |u, t| {
        let curl = 0.281 * t * t + 0.031 * (t * 5.164).sin();
        p + (Y * t + d * curl + w * (u - 0.5) * (0.101 - 0.098 * t)) * r
    });
    g.tint = Vec3::ONE;
}

fn lilies(b: &mut Builder, p: Vec3, r: f32, seed: u32) {
    let mut rng = terrain::Rng::new(seed);
    let g = b.buf(Mat::Grass, p);
    let at = p.with_y(SURFACE + 0.047);
    for j in 0..6 {
        let a = j as f32 * 2.394;
        let width = r * rng.range(0.136, 0.239);
        let q = at + yaw_dir(a) * (0.071 + 0.093 * j as f32) + Y * rng.range(-0.028, 0.039);
        g.tint = PINE.lerp(vec3(0.601, 0.766, 0.326), rng.range(0.267, 0.916));
        g.surface(9, 1, |u, v| {
            q + yaw_dir(a + u * 5.921) * v * width + Y * (0.027 * v)
        });
    }
    for i in 0..8 {
        let d = yaw_dir(i as f32 * PI / 4.);
        g.tint = if i % 2 == 0 {
            CREAM
        } else {
            vec3(1., 0.527, 0.643)
        };
        let w = Y.cross(d);
        g.surface(3, 3, |u, v| {
            at + (d * v * 0.163
                + Y * (0.074 + v * v * 0.122)
                + w * ((PI * v).sin() * (u - 0.5) * 0.103))
                * r
        });
    }
    g.tint = SAFFRON;
    ball(g, at + Y * (r * 0.103), r * 0.061);
    g.tint = Vec3::ONE
}

fn brook(b: &mut Builder, h: &mut House) {
    let mut rng = terrain::Rng::new(317);
    for s in [-1., 1.] {
        for j in 0..72 {
            let z = -32.117 + j as f32 * 0.916 + rng.range(-0.294, 0.284);
            let at = vec3(35.5 + 4.392 * s, SURFACE, z);
            if [-19.63, -2.5, 24.494]
                .iter()
                .any(|v| (z - *v).abs() < 2.236)
                || s < 0. && (-0.2..17.31).contains(&z)
            {
                continue;
            }
            if j % 4 == 1 {
                let r = rng.range(0.497, 1.189);
                let p = at - X * s * rng.range(0.136, 0.519) - Y * 0.384;
                terrain::rock(
                    b,
                    p,
                    vec3(0.961, 0.715, 1.062) * r,
                    4319 + 211 * j + (s * 21.) as i32,
                );
                if r > 0.915 {
                    terrain::bush(b, p + Y * 0.442, 0.585, 0.21, 25 + j as u32);
                }
            } else if j % 4 == 0 {
                lilies(
                    b,
                    at - X * (1.64 * s),
                    rng.range(0.741, 1.239),
                    953 + j as u32,
                );
            } else {
                let g = b.buf(Mat::Grass, at);
                for _ in 0..17 {
                    let p = at - X * s * rng.range(-0.047, 0.783) + Z * rng.range(-0.44, 0.457)
                        - Y * 0.379;
                    ribbon(
                        g,
                        p,
                        rng.range(0.94, 1.787),
                        yaw_dir(rng.unit() * TAU),
                        PINE.lerp(vec3(0.579, 0.811, 0.324), rng.unit()),
                    );
                }
            }
        }
    }
    // Small stones stay below the player's step height. Grasses grow out of
    // the sides leaving the middle of the stream clear even behind the arch.
    for k in 0..231 {
        let p = vec3(
            rng.range(34.066, 36.934),
            BED - 0.023,
            rng.range(-32.59, 33.782),
        );
        let r = rng.range(0.069, 0.348);
        let g = b.buf(Mat::Rock, p);
        g.tint = [MINT, SHADE, BLUE, LIME, BARK][k % 5];
        ellipse(
            g,
            p,
            vec3(r, 0.383 * r, 0.662 * r),
            Quat::from_rotation_y(rng.unit() * PI),
            6,
        );
        g.tint = Vec3::ONE;
        if p.x < 34.981 || p.x > 36.229 {
            let g = b.buf(Mat::Grass, p);
            for _ in 0..5 {
                let d = yaw_dir(rng.unit() * TAU);
                ribbon(
                    g,
                    p + d * 0.114,
                    rng.range(0.368, 1.226),
                    d,
                    SEA.lerp(PINE, rng.unit()),
                )
            }
        }
    }
    for (k, z) in [-27.29, -10.84, 8.47, 29.853].into_iter().enumerate() {
        for j in 0..3 {
            let a = 0.373 * j as f32 + 1.473 * k as f32;
            let p = vec3(
                35.56 + 0.211 * (j as f32 - 1.),
                -1.826 + 0.231 * j as f32,
                z,
            );
            h.put(b, library::fish(k + j), p, Motion::Trout(a));
        }
    }
    sluice(b);
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    let lo = vec3(31., BED - 0.418, -36.729);
    let hi = vec3(40., BED, 41.903);
    floor(b, lo, hi, Mat::Rock, CURRENT);
    for z in [-36.663, 41.678] {
        floor(
            b,
            vec3(30.59, BED - 0.323, z - 0.526),
            vec3(40.392, -0.453, z + 0.523),
            Mat::Rock,
            SHADE,
        );
    }
    b.water_rect(lo.xz(), hi.xz(), SURFACE, 3.29);
    b.level.pools.push(Aabb::new(lo, hi.with_y(SURFACE)));
    shore(b, 31., 1.);
    shore(b, 40., -1.);
    bridge(b, -2.5, true);
    bridge(b, -19.63, false);
    stones(b, 24.673);
    cascade(b);
    wheel(b, h);
    brook(b, h);
}
