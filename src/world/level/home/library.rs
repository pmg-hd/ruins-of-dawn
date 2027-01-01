//! Books near an old range, a bench facing the aquarium and a sliding
//! bookshelf. The passage opens towards the wheel even from the garden.
use super::*;
const BURGUNDY: Vec3 = vec3(0.529, 0.145, 0.179);
const REEF: Vec3 = vec3(0.988, 0.378, 0.256);
const TANK: Vec3 = vec3(14., 0., 5.691);
const SPINES: [Vec3; 8] = [RED, BLUE, SEA, CLAY, BURGUNDY, COVE, SAFFRON, PINE];
pub(crate) const BOOK: Vec3 = vec3(10.962, 0., -3.937);
pub(crate) const WINDOW: Vec3 = vec3(14., 0., 3.163);

pub(super) fn fish(k: usize) -> Model {
    let mut m = Model::new();
    let (skin, fin, scale) = match k % 3 {
        0 => (REEF, CLAY, 0.983),
        1 => (SAFFRON, RED, 0.732),
        _ => (MINT, BLUE, 1.154),
    };
    let body = vec3(0.216, 0.118, 0.067) * scale;
    ellipse(
        part(&mut m, Mat::Cloth, skin),
        Vec3::ZERO,
        body,
        Quat::IDENTITY,
        12,
    );
    for j in [-1., 1.] {
        let g = part(&mut m, Mat::Cloth, fin);
        // Each fin has two sides even when the school turns towards the glass.
        for d in [-Z, Z] {
            let v = [
                vec3(-0.159, 0., 0.),
                vec3(-0.194, 0.049 * j, 0.),
                vec3(-0.353, 0.147 * j, 0.),
                vec3(-0.309, 0., 0.),
            ];
            g.quad(
                v.map(|p| (p + d * 0.006) * scale),
                d,
                [[0., 0.], [0.224, 0.029], [0.214, 0.14], [0., 0.16]],
                [0.781, 1., 1., 0.871],
            );
        }
        ellipse(
            g,
            vec3(0.013, j * 0.091, 0.) * scale,
            vec3(0.091, 0.059, 0.014) * scale,
            Quat::from_rotation_z(-j * 0.417),
            8,
        );
        let q = vec3(0.147, 0.024, 0.051 * j) * scale;
        ball(part(&mut m, Mat::Cloth, CREAM), q, 0.031 * scale);
        ball(
            part(&mut m, Mat::Trim, INK),
            q + Z * j * 0.025 * scale,
            0.02 * scale,
        );
    }
    let g = part(&mut m, Mat::Marble, CREAM);
    for offset in [-0.468, 0.193] {
        let r = (1.0f32 - offset * offset).sqrt();
        g.surface(16, 2, |u, v| {
            let a = u * TAU;
            let x = offset + (v - 0.5) * 0.123;
            vec3(x, a.cos() * r * 1.036, a.sin() * r * 1.057) * body
        })
    }
    m
}

fn coral(b: &mut Builder, p: Vec3, r: f32, tone: Vec3) {
    let limb = |b: &mut Builder, pts: [Vec3; 4], w: f32| {
        let g = b.buf(Mat::Cloth, p);
        g.tint = tone;
        for (i, ab) in pts.windows(2).enumerate() {
            let f = |j: usize| r * (w + (0.024 - w) * j as f32 / 3.);
            g.tube(&[p + ab[0] * r, p + ab[1] * r], f(i), f(i + 1), 7);
            ball(g, p + ab[1] * r, 1.069 * f(i + 1));
        }
        ball(g, p + pts[3] * r, 0.036 * r);
        g.tint = Vec3::ONE;
    };
    limb(
        b,
        [
            Vec3::ZERO,
            vec3(0.023, 0.293, -0.013),
            vec3(-0.034, 0.657, -0.041),
            vec3(0.082, 0.94, 0.),
        ],
        0.068,
    );
    for j in [-1., 1.] {
        let d = X * j;
        for i in 0..2 {
            let h = 0.183 + 0.31 * i as f32;
            let q = Y * h + d * 0.021;
            let mid = q + Y * 0.11 + d * (0.139 + 0.076 * j);
            limb(
                b,
                [
                    q,
                    mid,
                    mid + Y * 0.151 + d * 0.084,
                    mid + Y * 0.283 + d * 0.181 - Z * 0.036,
                ],
                0.057,
            );
            limb(
                b,
                [
                    mid,
                    mid + Y * 0.039,
                    mid + Y * 0.213 + Z * 0.079,
                    mid + Y * 0.264 + Z * 0.132,
                ],
                0.032,
            )
        }
    }
}

fn tank(b: &mut Builder, h: &mut House) {
    let o = TANK;
    block(b, Mat::Wood, o + Y * 0.377, vec3(2.948, 0.395, 0.951), SEA);
    block(
        b,
        Mat::Marble,
        o + Y * 0.769,
        vec3(3.127, 0.109, 1.074),
        LIME,
    );
    for x in -2..=2 {
        let p = o + X * (1.153 * x as f32) - Z * 0.943 + Y * 0.384;
        trim(b, Mat::Wood, p, vec3(0.473, 0.251, 0.058), PINE);
        trim(b, Mat::Wood, p - Z * 0.052, vec3(0.403, 0.188, 0.041), SEA);
        stud(b, p - Z * 0.107, -Z, 0.064);
    }
    // A solid tank for the player's capsule. Its water is behind glass,
    // deliberately separate from the swimming volumes.
    block(
        b,
        Mat::Cloth,
        o + Y * 1.916 + Z * 0.831,
        vec3(2.882, 1.119, 0.079),
        COVE,
    );
    let glass = o + Y * 1.864 - Z * 0.838;
    let g = b.buf(Mat::Pane, glass);
    let a = X * 2.896;
    let c = Y * 1.013;
    g.quad(
        [glass - a - c, glass + a - c, glass + a + c, glass - a + c],
        -Z,
        [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        [1.; 4],
    );
    b.hull(
        o + vec3(-2.908, 0.849, -0.837),
        o + vec3(2.908, 2.886, 0.816),
        Surface::Stone,
    );
    block(b, Mat::Wood, o + Y * 2.962, vec3(3.008, 0.144, 0.959), PINE);
    trim(
        b,
        Mat::Gold,
        o + Y * 2.924 - Z * 0.955,
        vec3(2.939, 0.027, 0.039),
        BRASS,
    );
    trim(b, Mat::Glow, o + Y * 2.775, vec3(2.766, 0.024, 0.536), LIME);
    for s in [-1., 1.] {
        for z in [-1., 1.] {
            let q = o + X * s * 2.901 + Z * z * 0.834;
            block(b, Mat::Wood, q + Y * 1.854, vec3(0.087, 1.033, 0.103), PINE);
            for y in [0.962, 2.737] {
                trim(b, Mat::Gold, q + Y * y, vec3(0.148, 0.079, 0.153), BRASS)
            }
        }
        lamp(
            b,
            o + X * (1.561 * s) + Y * 2.165 - Z * 0.473,
            vec3(0.341, 2.719, 3.716),
            3.846,
        );
    }
    let hash = |i, j| terrain::hash(451, i, j);
    for i in 0..29 {
        let p = o + vec3(
            5.157 * (hash(i, 4) - 0.5),
            0.873,
            1.031 * (hash(i, 5) - 0.5),
        );
        let rock = terrain::boulder(
            p,
            vec3(0.21 + 0.154 * hash(i, 9), 0.13 + 0.281 * hash(i, 3), 0.2),
            129 + i,
        );
        b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
    }
    for (i, x) in [-2.241, -1.845, -0.73, 0.696, 1.925, 2.427]
        .into_iter()
        .enumerate()
    {
        coral(
            b,
            o + vec3(x, 0.94, 0.287),
            0.516 + hash(i as i32, 19) * 0.684,
            [REEF, MINT, SAFFRON][i % 3],
        )
    }
    for i in 0..14 {
        let p = o + vec3((hash(i, 2) - 0.5) * 5.294, 0.934, 0.579);
        for j in 0..3 {
            let r = 0.44 + hash(i, j + 7) * 0.658;
            let dx = (j as f32 - 1.) * 0.188;
            let g = b.buf(Mat::Cloth, p);
            g.tint = if j == 1 { MINT } else { SEA };
            g.surface(2, 7, |u, v| {
                p + vec3(
                    (0.5 - u) * 0.109 * (1. - v.powi(3)) + v * dx + 0.076 * (7. * v).sin(),
                    v * r,
                    -0.139 * v - 0.041 * j as f32,
                )
            });
            g.tint = Vec3::ONE;
        }
    }
    for i in 0..8 {
        let phase = i as f32 * 1.791;
        h.put(
            b,
            fish(i),
            o + Y * (1.461 + 0.13 * i as f32) - Z * 0.123,
            Motion::Fish(phase),
        );
    }
    for i in 0..17 {
        let dx = if i % 2 == 0 { -2.169 } else { 1.198 };
        let p = o + X * (dx + hash(i, 21) * 0.214) - Z * 0.394 + Y * 1.073;
        let mut m = Model::new();
        let r = 0.015 + hash(i, 22) * 0.039;
        ring(part(&mut m, Mat::Trim, CREAM), Vec3::ZERO, -Z, r, 0.006, 8);
        h.put(b, m, p, Motion::Bubble(hash(i, 62)));
    }
}

// A bookcase can be built into the wall or slide as one piece. Z runs along
// the shelf, and the painted spines face the negative X side of the frame.
fn bookcase(movable: bool) -> Model {
    let mut m = Model::new();
    box_at(
        &mut m,
        Mat::Wood,
        Vec3::ZERO + X * 0.133,
        vec3(0.09, 1.711, 1.711),
        BARK,
    );
    for s in [-1., 1.] {
        let end = Z * 1.687 * s;
        box_at(&mut m, Mat::Wood, end, vec3(0.328, 1.71, 0.079), SEA);
        box_at(
            &mut m,
            Mat::Trim,
            end - X * 0.329,
            vec3(0.037, 1.595, 0.039),
            BRASS,
        );
    }
    for i in 0..=6 {
        let y = Y * (i as f32 * 0.516 - 1.587);
        box_at(&mut m, Mat::Wood, y, vec3(0.315, 0.061, 1.663), NUT);
        box_at(
            &mut m,
            Mat::Wood,
            y - X * 0.317,
            vec3(0.039, 0.046, 1.599),
            PINE,
        );
        if i == 6 {
            break;
        }
        let mut edge = -1.581;
        let mut j = 0;
        while edge < 1.439 {
            let key = i * 511 + j;
            let w = 0.064 + 0.056 * terrain::hash(5, key, 17);
            if edge + 2. * w > 1.582 {
                break;
            }
            let h = 0.124 + 0.061 * terrain::hash(2, key, 7);
            let loose = movable && i == 2 && j == 7;
            let lead = if loose {
                0.233
            } else {
                0.041 * terrain::hash(14, key, 72)
            };
            let p = y + Y * (h + 0.062) + Z * (edge + w) - X * (0.096 + lead);
            let tone = if loose {
                MINT
            } else {
                SPINES[(key * 7 + 3) as usize % 8]
            };
            box_at(&mut m, Mat::Cloth, p, vec3(0.167, h, w), tone);
            if loose || key % 3 != 0 {
                for s in [-1., 1.] {
                    box_at(
                        &mut m,
                        Mat::Gold,
                        p - X * 0.169 + Y * s * (h - 0.06),
                        vec3(0.011, 0.011, w * 0.81),
                        BRASS,
                    );
                }
            }
            if loose {
                rivet(part(&mut m, Mat::Ember, LIME), p - X * 0.178, -X, 0.046)
            }
            edge += 2. * w + 0.009;
            j += 1;
        }
    }
    for (z, h, w, dy) in [(0., 0.093, 1.827, 1.663), (0., 0.102, 1.795, -1.667)] {
        box_at(&mut m, Mat::Wood, Y * dy + Z * z, vec3(0.397, h, w), SEA)
    }
    m
}

fn shelves(b: &mut Builder, h: &mut House) {
    let books = bookcase(true);
    h.shelf = Some(b.hull_at(Frame3::at(PANEL), vec3(0.348, 1.701, 1.744), Surface::Wood));
    h.put(b, books, PANEL, Motion::Shelf);
    let books = bookcase(false);
    let base = vec3(10.126, 1.724, -6.24);
    let rot = Quat::from_rotation_y(FRAC_PI_2);
    let transform = Mat4::from_rotation_translation(rot, base);
    for (&m, g) in &books {
        b.buf(m, base).append(g, transform)
    }
    b.hull_at(
        Frame3 { at: base, rot },
        vec3(0.341, 1.711, 1.743),
        Surface::Wood,
    );
    for x in [19.182, 20.4] {
        trim(
            b,
            Mat::Wood,
            vec3(x, 3.654, -0.964),
            vec3(0.168, 0.138, 3.584),
            NUT,
        )
    }
    // A covered path to the race with a tool rack and a low window on the wheel.
    floor(
        b,
        vec3(20., -0.34, -4.591),
        vec3(26., 0.012, -0.456),
        Mat::Stone,
        SHADE,
    );
    floor(
        b,
        vec3(20., 3.692, -4.691),
        vec3(26.238, 3.938, -0.248),
        Mat::Wood,
        BARK,
    );
    trim(
        b,
        Mat::Tiles,
        vec3(23.289, 3.962, -2.46),
        vec3(3.259, 0.116, 2.514),
        LIME,
    );
    for z in [-4.464, -0.497] {
        let p = vec3(23.105, 0., z);
        block(
            b,
            Mat::Stone,
            p + Y * 1.839,
            vec3(2.983, 1.938, 0.271),
            WALL,
        );
        for i in 0..4 {
            let q = p - X * (2.141 - 1.582 * i as f32);
            block(b, Mat::Wood, q + Y * 1.821, vec3(0.112, 1.914, 0.349), NUT);
        }
        trim(b, Mat::Wood, p + Y * 3.491, vec3(3.152, 0.161, 0.386), SEA)
    }
    for x in [21.082, 24.821] {
        hanging_lamp(b, vec3(x, 2.926, -2.465), 0.82, 0.273)
    }
    let p = vec3(23.582, 1.711, -4.117);
    for k in -2..=2 {
        let p = p + X * (k as f32) * 0.426;
        let a = Quat::from_rotation_z(k as f32 * -0.126);
        angled(b, Mat::Wood, p, vec3(0.043, 0.623, 0.054), a, NUT, 0.024);
        angled(
            b,
            Mat::Trim,
            p - a * Y * 0.62,
            vec3(0.116, 0.24, 0.078),
            a,
            if k % 2 == 0 { SEA } else { BLUE },
            0.034,
        );
    }
    terrain::hanging_vines(
        b,
        vec3(26.331, 3.811, -4.434),
        vec3(26.33, 3.811, -0.56),
        X,
        0.867,
        523,
    );
}

fn armchair(b: &mut Builder, p: Vec3, yaw: f32, tone: Vec3) {
    let q = Quat::from_rotation_y(yaw);
    let mut piece = |m: Mat, offset: Vec3, half: Vec3, c: Vec3, bevel: f32| {
        let f = Frame3 {
            at: p + q * offset,
            rot: q,
        };
        angled(b, m, f.at, half, q, c, bevel);
        b.hull_at(f, half - vec3(0.037, 0.016, 0.035), Surface::Wood);
    };
    piece(Mat::Wood, Y * 0.199, vec3(0.784, 0.182, 0.643), BARK, 0.069);
    piece(
        Mat::Cloth,
        Y * 0.491,
        vec3(0.763, 0.155, 0.683),
        tone,
        0.117,
    );
    piece(
        Mat::Cloth,
        Y * 0.89 - Z * 0.607,
        vec3(0.784, 0.521, 0.174),
        tone,
        0.123,
    );
    for s in [-1., 1.] {
        piece(
            Mat::Cloth,
            Y * 0.699 + X * 0.718 * s,
            vec3(0.126, 0.232, 0.608),
            tone,
            0.093,
        )
    }
    for s in [-1., 1.] {
        for x in [-1., 1.] {
            stud(
                b,
                p + q * vec3(x * 0.281, 1.03 + s * 0.216, -0.429),
                q * Z,
                0.037,
            )
        }
    }
}

// A sketch on the recto changes with the open leaf. The same bookmark
// selects its prose in the reading panel and the miniature on the desk.
fn illustration(k: u8) -> Model {
    let mut m = Model::new();
    let line = |m: &mut Model, p: &[Vec3], c: Vec3, r: f32| {
        part(m, Mat::Cloth, c).tube(p, r, r, 6);
    };
    let spot = |m: &mut Model, p: Vec3, c: Vec3, r: f32| {
        ellipse(
            part(m, Mat::Cloth, c),
            p,
            vec3(r, 0.006, r),
            Quat::IDENTITY,
            12,
        );
    };
    for s in [-1., 1.] {
        let x = X * 0.232 * s;
        line(&mut m, &[x - Z * 0.311, x + Z * 0.309], CLAY, 0.0045);
    }
    for y in [-0.311, 0.309] {
        line(
            &mut m,
            &[-X * 0.232 + Z * y, X * 0.232 + Z * y],
            CLAY,
            0.0045,
        );
        spot(&mut m, Z * y, RED, 0.021);
    }
    match k {
        0 => {
            let c = -Z * 0.043;
            for r in [0.137, 0.174] {
                ring(part(&mut m, Mat::Cloth, BURGUNDY), c, Y, r, 0.009, 29)
            }
            for j in 0..10 {
                let d = yaw_dir(j as f32 * TAU / 10.);
                line(&mut m, &[c, c + d * 0.192], BARK, 0.006);
            }
            spot(&mut m, c + Y * 0.014, SAFFRON, 0.033);
            for s in [-1., 1.] {
                line(
                    &mut m,
                    &[c + Y * 0.01, c + Z * 0.199 + X * 0.093 * s],
                    COVE,
                    0.008,
                );
            }
        }
        1 => {
            for j in 0..3 {
                let r = 0.185 - j as f32 * 0.048;
                let c = Z * (0.017 - 0.022 * j as f32);
                let mut path = vec![c - X * r + Z * r * 0.795];
                for i in 0..17 {
                    let a = PI * i as f32 / 16.;
                    path.push(c - r * (X * a.cos() + Z * a.sin()))
                }
                path.push(c + X * r + Z * r * 0.795);
                line(&mut m, &path, [COVE, BLUE, SEA][j], 0.009);
            }
            spot(&mut m, vec3(0.094, 0., -0.232), RED, 0.033)
        }
        2 => {
            spot(&mut m, -Z * 0.119, CLAY, 0.089);
            let center = Y * 0.013;
            for s in [-1., 1.] {
                let d = X * s;
                let g = part(&mut m, Mat::Cloth, COVE);
                g.surface(1, 4, |u, v| {
                    center
                        + d * (0.21 * v)
                        + Z * (0.071 * (v * PI * 1.239).sin() + (u - 0.5) * (1. - v) * 0.138)
                });
                g.tube(&[center, center + d * 0.064 + Z * 0.139], 0.033, 0.003, 6);
            }
            spot(&mut m, center - Z * 0.062, INK, 0.039);
        }
        _ => {
            for (p, r) in [(-0.083, 0.013), (-0.127, 0.019), (-0.211, 0.033)] {
                ring(
                    part(&mut m, Mat::Cloth, SEA),
                    X * (0.105 - p * 0.179) + Z * p,
                    Y,
                    r,
                    0.006,
                    11,
                )
            }
            let g = part(&mut m, Mat::Cloth, RED);
            ellipse(g, X * 0.033, vec3(0.123, 0.008, 0.087), Quat::IDENTITY, 16);
            g.surface(1, 1, |u, v| {
                -X * (0.056 + v * 0.117) + Z * ((u - 0.5) * (0.044 + v * 0.127))
            });
            spot(&mut m, vec3(0.103, 0.011, -0.017), INK, 0.018);
            spot(&mut m, vec3(0.063, 0., 0.143), LIME, 0.022)
        }
    }
    for i in 0..3 {
        let h = 0.196 + 0.029 * i as f32;
        let v = (0..15)
            .map(|j| {
                let t = j as f32 / 14.;
                vec3(
                    0.369 * (t - 0.5),
                    0.,
                    h + 0.013 * (t * 18.73 + i as f32 * 1.1).cos(),
                )
            })
            .collect::<Vec<_>>();
        line(&mut m, &v, if i == 2 { SEA } else { BLUE }, 0.006);
    }
    m
}

fn reading(b: &mut Builder, h: &mut House) {
    let v = BOOK;
    block(b, Mat::Wood, v + Y * 0.487, vec3(0.891, 0.501, 0.574), PINE);
    block(b, Mat::Wood, v + Y * 1.023, vec3(1.046, 0.077, 0.702), NUT);
    let p = v + Y * 1.141 + X * 0.236;
    for s in [-1., 1.] {
        let rot = Quat::from_rotation_z(s * 0.127);
        let q = p + X * 0.321 * s;
        angled(
            b,
            Mat::Cloth,
            q,
            vec3(0.326, 0.036, 0.432),
            rot,
            BURGUNDY,
            0.023,
        );
        angled(
            b,
            Mat::Cloth,
            q + Y * 0.071,
            vec3(0.306, 0.042, 0.407),
            rot,
            CREAM,
            0.026,
        );
        let at = |x: f32, y: f32, z: f32| q + Y * 0.071 + rot * vec3(x, y, z);
        if s > 0. {
            for k in 0..4 {
                h.put(b, illustration(k), at(0., 0.054, 0.), Motion::Drawing(k))
            }
        } else {
            let g = b.buf(Mat::Cloth, q);
            for j in 0..12 {
                if j == 5 || j == 9 {
                    continue;
                }
                let n = (3 + ((j * 7 + 1) % 4)) as usize;
                let mut x = -0.243;
                for i in 0..n {
                    let phase = terrain::hash(i as i32, 722, j);
                    let length = 0.032 + 0.051 * phase;
                    let stroke = (0..10)
                        .map(|k| {
                            let t = k as f32 / 9.;
                            at(
                                x + t * length,
                                0.051,
                                -0.302 + j as f32 * 0.055 + (phase * 4. + t * 17.38).cos() * 0.009,
                            )
                        })
                        .collect::<Vec<_>>();
                    g.tint = if j == 0 { BURGUNDY } else { COVE };
                    g.tube(&stroke, 0.0038, 0.0044, 5);
                    x += length + 0.016;
                }
            }
            g.tint = Vec3::ONE;
            ring(g, at(-0.173, 0.052, 0.206), rot * Y, 0.063, 0.004, 20);
        }
    }
    trim(
        b,
        Mat::Cloth,
        p + Y * 0.086 + Z * 0.032,
        vec3(0.032, 0.014, 0.525),
        SEA,
    );
    let q = v + Y * 1.137 - X * 0.671;
    turn(
        b,
        Mat::Trim,
        BLUE,
        q,
        &[
            (0.14, -0.034),
            (0.136, 0.119),
            (0.089, 0.253),
            (0.103, 0.296),
            (0., 0.308),
        ],
        12,
    );
    let tip = q + vec3(-0.196, 0.815, 0.061);
    rod(b, Mat::Trim, q, tip, 0.018, BRASS);
    for i in 0..8 {
        let a = q.lerp(tip, i as f32 * 0.071 + 0.43);
        for s in [-1., 1.] {
            rod(
                b,
                Mat::Cloth,
                a,
                a + X * 0.074 * s + Y * 0.082,
                0.013,
                CREAM,
            )
        }
    }
    hanging_lamp(b, v + Y * 3.294 + X * 0.102, 1.986, 0.278);
    armchair(b, vec3(17.427, 0., 0.986), -0.694, SEA);
    armchair(b, vec3(10.657, 0., 1.226), 0.826, BURGUNDY);
    for k in 0..2 {
        let p = vec3(15.975 + 0.19 * k as f32, 0.021, -4.023);
        let h = vec3(2.148 - k as f32 * 0.398, 0.013, 1.671 - k as f32 * 0.316);
        trim(
            b,
            Mat::Cloth,
            p + Y * (0.029 * k as f32),
            h,
            if k == 0 { BURGUNDY } else { RED },
        )
    }
}

fn hearth(b: &mut Builder) {
    use super::super::build::Fire;
    let c = vec3(16.934, 0., -5.684);
    block(
        b,
        Mat::Stone,
        c + Y * 0.113,
        vec3(1.619, 0.188, 0.924),
        SHADE,
    );
    block(
        b,
        Mat::StoneDeep,
        c + Y * 1.416 - Z * 0.693,
        vec3(1.352, 1.318, 0.261),
        INK,
    );
    block(
        b,
        Mat::Plaster,
        c + Y * 3.496 - Z * 0.357,
        vec3(1.135, 2.431, 0.58),
        CLAY,
    );
    for d in [-X, X] {
        block(
            b,
            Mat::Marble,
            c + d * 1.181 + Y * 0.916,
            vec3(0.266, 0.781, 0.613),
            LIME,
        );
        trim(
            b,
            Mat::Trim,
            c + d * 1.181 + Y * 1.491,
            vec3(0.339, 0.127, 0.666),
            SEA,
        );
    }
    block(b, Mat::Wood, c + Y * 1.811, vec3(1.53, 0.206, 0.713), NUT);
    trim(
        b,
        Mat::Gold,
        c + Y * 1.771 + Z * 0.709,
        vec3(1.479, 0.043, 0.039),
        BRASS,
    );
    let clock = c + Y * 3.041 + Z * 0.275;
    let face = Frame3 {
        at: clock,
        rot: Quat::from_rotation_x(FRAC_PI_2),
    };
    let g = b.buf(Mat::Marble, c);
    g.tint = LIME;
    g.cylinder(face, 0.609, 0.609, 0.056, 24);
    g.tint = Vec3::ONE;
    hoop(b, clock, Z, 0.643, 0.084, Mat::Trim, SEA);
    rod(
        b,
        Mat::Trim,
        clock + Z * 0.092,
        clock + vec3(-0.391, 0.303, 0.092),
        0.032,
        PINE,
    );
    rod(
        b,
        Mat::Trim,
        clock + Z * 0.091,
        clock + vec3(0.284, -0.161, 0.091),
        0.038,
        PINE,
    );
    for k in 0..12 {
        let a = k as f32 * TAU / 12.;
        stud(
            b,
            clock + vec3(0.521 * a.sin(), 0.521 * a.cos(), 0.067),
            Z,
            0.047,
        )
    }
    for i in -1..=1 {
        let d = c + Y * 0.423 + Z * (i as f32 * 0.185 + 0.322);
        rod(b, Mat::Wood, d - X * 0.736, d + X * 0.732, 0.116, BARK);
        b.level.fires.push(Fire {
            pos: c + vec3(0.439 * i as f32, 0.485, 0.441),
            size: 0.617,
            color: vec3(1., 0.524, 0.183),
            light: 1.702,
        });
    }
    lamp(
        b,
        c + Y * 1.314 + Z * 1.297,
        vec3(2.439, 1.013, 0.268),
        4.614,
    );
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    tank(b, h);
    shelves(b, h);
    reading(b, h);
    hearth(b);
}
