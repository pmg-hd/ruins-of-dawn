//! A stepped quarter on pilings. Shop fronts face the water. Solid
//! shutters, tile caps and staggered sills throw their own cast shadows.
use super::*;
use stone::*;
use terrain::hash;
fn window(b: &mut Builder, p: Vec3, d: Vec3, c: Vec3, fancy: bool, seed: i32) {
    let side = Y.cross(d);
    let yaw = dir_yaw(d);
    let panel = |b: &mut Builder, m, at, h, col| b.show_at(m, Frame3::yaw(at, yaw), h, col);
    panel(b, Mat::Wood, p + d * 0.051, vec3(0.874, 1.26, 0.093), DARK);
    panel(
        b,
        Mat::Pane,
        p + d * 0.166,
        vec3(0.695, 1.09, 0.035),
        if seed % 4 == 1 { OCHRE } else { BLUE },
    );
    panel(
        b,
        Mat::Stone,
        p - Y * 1.26 + d * 0.18,
        vec3(1.09, 0.153, 0.38),
        WHITE,
    );
    panel(
        b,
        Mat::Wood,
        p + d * 0.264,
        vec3(0.058, 1.024, 0.088),
        WHITE,
    );
    if fancy {
        panel(
            b,
            Mat::Wood,
            p + d * 0.313 + Y * 0.18,
            vec3(0.764, 0.062, 0.057),
            WHITE,
        );
        panel(
            b,
            Mat::Stone,
            p + d * 0.091 + Y * 1.23,
            vec3(1.05, 0.18, 0.293),
            WHITE,
        );
        for sign in [-1., 1.] {
            let axis = p + side * sign * 1.246 + d * 0.44;
            let angle = yaw + sign * (0.458 + hash(seed, 3, 7) * 0.41);
            b.show_at(
                Mat::Wood,
                Frame3::yaw(axis, angle),
                vec3(0.436, 1.07, 0.089),
                c,
            );
            let v = yaw_dir(angle);
            for j in -2..=2 {
                b.show_at(
                    Mat::Wood,
                    Frame3::yaw(axis + Y * j as f32 * 0.39 + v * 0.134, angle),
                    vec3(0.422, 0.041, 0.045),
                    WHITE,
                );
            }
            if seed % 3 == 0 {
                let q = p + side * sign * 0.53 - Y * 1.21 + d * 0.36;
                let pot = b.buf(Mat::Marble, q);
                pot.tint = OCHRE;
                pot.lathe(
                    Frame3::at(q),
                    &[(0.24, 0.), (0.36, 0.31), (0.24, 0.53), (0., 0.54)],
                    9,
                    false,
                );
                pot.tint = Vec3::ONE;
                for i in 0..5 {
                    let a = i as f32 * 2.41;
                    let shoot = Y * (0.63 + 0.21 * a.sin()) + d * 0.34 + side * a.cos() * 0.38;
                    rod(
                        b,
                        Mat::Cloth,
                        q + Y * 0.41,
                        q + shoot,
                        0.122,
                        vec3(0.23, 0.47, 0.16),
                    );
                    ball(b.buf(Mat::Plaster, q), q + shoot, 0.126);
                }
            }
        }
    }
}
// Clay tiles overlap in fan-shaped rows on the foreground eaves.
pub(super) fn roof(
    b: &mut Builder,
    p: Vec3,
    d: Vec3,
    r: f32,
    w: f32,
    rise: f32,
    color: Vec3,
    fine: bool,
) {
    let side = Y.cross(d);
    for k in [-1., 1.] {
        let a = p + d * (r * k);
        let c = p + Y * rise;
        let distance = a.distance(c);
        let along = (c - a).normalize();
        let normal = (Y * r + d * (rise * k)).normalize();
        let g = b.buf(Mat::Tiles, p);
        g.tint = color;
        g.quad(
            [a - side * w, a + side * w, c + side * w, c - side * w],
            normal,
            [
                [0., 0.],
                [w * 0.58, 0.],
                [w * 0.58, distance * 0.31],
                [0., distance * 0.31],
            ],
            [0.78, 0.78, 1., 1.],
        );
        g.tint = Vec3::ONE;
        let n = if fine {
            (distance * 1.84).ceil() as i32
        } else {
            3
        };
        for i in 0..n {
            let q = a.lerp(c, (i as f32 + 0.21) / n as f32);
            let g = b.buf(Mat::Tiles, p);
            g.tint = color * (0.81 + hash(i, p.x as i32, 3) * 0.24);
            g.tube(&[q - side * w, q + side * w], 0.128, 0.128, 6);
            g.tint = Vec3::ONE;
        }
        if fine {
            let count = (w * 3.07) as i32;
            for j in 0..=count {
                let q = a + side * ((j as f32 / count as f32 * 2. - 1.) * w) + normal * 0.067;
                rod(b, Mat::Tiles, q, q + along * distance, 0.108, color);
            }
        }
        b.show_at(
            Mat::Wood,
            Frame3::yaw(a - Y * 0.11, dir_yaw(d)),
            vec3(w + 0.16, 0.189, 0.23),
            WHITE,
        );
        for j in [-1., 1.] {
            rod(
                b,
                Mat::Wood,
                a + side * (j * w) - Y * 0.05,
                c + side * (j * w),
                0.169,
                WHITE,
            );
        }
        let g = b.buf(Mat::Plaster, p);
        let end = side * w * k;
        let q = p + end;
        let a = g.vert(q - d * r, side * k, [0., 0.], WHITE, 0.);
        let z = g.vert(q + d * r, side * k, [r * 0.5, 0.], WHITE, 0.);
        let top = g.vert(q + Y * rise, side * k, [r * 0.25, rise * 0.25], WHITE, 0.);
        g.tri(a, z, top);
    }
    rod(
        b,
        Mat::Marble,
        p + Y * rise - side * (w + 0.36),
        p + Y * rise + side * (w + 0.36),
        0.226,
        color,
    );
    b.show_at(
        Mat::Wood,
        Frame3::yaw(p - Y * 0.129, dir_yaw(d)),
        vec3(w, 0.15, r),
        COPPER,
    );
}
fn house(b: &mut Builder, p: Vec3, d: Vec3, w: f32, r: f32, s: i32, near: bool) {
    let side = Y.cross(d);
    let tone = [
        WHITE,
        vec3(0.862, 0.679, 0.384),
        vec3(0.718, 0.786, 0.807),
        vec3(0.905, 0.478, 0.311),
        vec3(0.76, 0.854, 0.718),
    ][s as usize % 5];
    let cap = [RED, BLUE, COPPER, SEA][s as usize % 4];
    let wide = d.abs() * r + side.abs() * w;
    let length = (p.y + 12.) * 0.5;
    solid(b, Mat::Plaster, p - Y * length, wide + Y * length, tone);
    let sill = p - Y * (p.y + 3.31);
    painted(
        b,
        Mat::StoneDeep,
        sill,
        wide + vec3(0.41, 2.87, 0.42),
        WHITE,
        0.097,
    );
    let q = p + d * r;
    for floor in 0..if near { 3 } else { 2 } {
        let at = q - Y * (2.37 + floor as f32 * 4.27);
        if at.y < -1.97 {
            break;
        }
        for sign in [-1., 1.] {
            window(
                b,
                at + side * (sign * w * 0.47),
                d,
                cap,
                near && floor != 2,
                s + floor,
            );
        }
        if floor == 1 || floor == 0 && s % 3 == 1 {
            let brim = at - Y * 1.77;
            b.show_at(
                Mat::Stone,
                Frame3::yaw(brim + d * 0.83, dir_yaw(d)),
                vec3(w - 0.32, 0.19, 1.036),
                WHITE,
            );
            for i in -3..=3 {
                let a = brim + side * (i as f32 * (w - 0.53) / 3.);
                rod(
                    b,
                    Mat::Wood,
                    a + d * 1.66,
                    a + d * 1.66 + Y * 1.17,
                    0.084,
                    WHITE,
                );
                if i % 2 == 0 {
                    rod(
                        b,
                        Mat::Wood,
                        a + d * 1.47 - Y * 0.11,
                        a - Y * 1.49,
                        0.164,
                        WHITE,
                    );
                }
            }
            for h in [0.5, 1.19] {
                let p = brim + d * 1.66 + Y * h;
                rod(
                    b,
                    Mat::Wood,
                    p - side * (w - 0.51),
                    p + side * (w - 0.51),
                    0.076,
                    WHITE,
                );
            }
        }
    }
    // The sailmakers use this flat roof as a second landing.
    if p == racks::BLEACH {
        return;
    }
    if near {
        for sign in [-1., 1.] {
            window(
                b,
                p + side * sign * w - Y * 2.47,
                side * sign,
                cap,
                false,
                s,
            );
        }
        // Clerestory above the bleaching court, clear of the casks.
        let drop = if p == vec3(22.11, 15., 16.1) {
            1.657
        } else {
            2.8
        };
        let p = p - Y * drop - d * r;
        window(b, p, d * -1., cap, false, s + 5);
    }
    if s % 4 == 2 {
        for side in [X, -X, Z, -Z] {
            let t = p + side * (side.abs().dot(wide) - 0.13);
            b.show_at(
                Mat::Stone,
                Frame3::yaw(t, dir_yaw(side)),
                vec3(
                    Y.cross(side).abs().dot(wide) - if side.x == 0. { 0.49 } else { -0.136 },
                    0.68,
                    0.28,
                ),
                WHITE,
            );
        }
        let cup = p + Y * 0.72;
        let g = b.buf(Mat::Marble, cup);
        g.tint = cap;
        g.lathe(
            Frame3::at(cup),
            &[
                (3.21, -1.),
                (3.13, 0.67),
                (2.87, 1.32),
                (1.96, 2.31),
                (0., 2.77),
            ],
            18,
            true,
        );
        g.tint = Vec3::ONE;
        ring(b.buf(Mat::Trim, cup), cup, Y, 3.19, 0.092, 17);
    } else {
        roof(
            b,
            p,
            d,
            r + 0.53,
            w + 0.59,
            1.84 + hash(s, 8, 7) * 2.21,
            cap,
            near,
        );
    }
    let stack = p + side * (w * 0.54) + d * 2.281;
    let flue = b.buf(Mat::Stone, stack);
    flue.tint = WHITE;
    flue.lathe(
        Frame3::yaw(stack, 0.237),
        &[
            (0.89, -0.34),
            (0.74, 2.1),
            (0.63, 2.36),
            (0.63, 4.2),
            (0.82, 4.31),
            (0.83, 4.47),
            (0.53, 4.64),
            (0.42, 4.64),
            (0.38, 3.81),
        ],
        9,
        false,
    );
    flue.tint = Vec3::ONE;
    ring(
        b.buf(Mat::Trim, stack),
        stack + Y * 4.09,
        Y,
        0.626,
        0.109,
        11,
    );
    ring(
        b.buf(Mat::Marble, stack),
        stack + Y * 4.55,
        Y,
        0.71,
        0.101,
        14,
    );
}

// Bands of limestone peek through the vegetation. Each island has a
// different weather side and a windward cap of smaller pines.
fn headland(b: &mut Builder, p: Vec3, r: f32, seed: i32, near: bool) {
    let mut stone = Buf::default();
    let mut leaf = Buf::default();
    let random = |i, k| hash(i, k, seed + 121);
    let turn = TAU * random(1, 38);
    for i in 0..if near { 21 } else { 12 } {
        let a = turn + 2.39996 * i as f32;
        let d = vec3(a.cos(), 0., a.sin());
        let drift = (a * 3.4).sin() * 0.09;
        let w = r * (0.132 + random(i, 2) * 0.19);
        let q = (p + d * r * (0.67 + random(i, 3) * 0.157)).with_y(-10.);
        let h = (p.y + 10.) * (0.55 + 0.43 * random(i, 23) + drift);
        let shoulders = [
            (1.3, -0.09),
            (1.15, 0.21),
            (0.867, 0.47),
            (0.967, 0.52),
            (0.73, 0.54),
            (0.584, 0.91),
            (0.416, 0.961),
            (0.04, 1.),
        ];
        let pt = |j: i32, k: usize| {
            let u = (j % 9) as f32 * TAU / 9.;
            let v = vec3(u.sin(), 0., u.cos());
            let (wd, t) = shoulders[k];
            q + v * w * (wd + hash(i, j % 9, seed) * 0.136) + Y * h * (t + 0.031 * (a + u).sin())
                - d * w * t * 0.47
        };
        for k in 0..7 {
            for j in 0..9 {
                let row = [pt(j, k), pt(j + 1, k), pt(j + 1, k + 1), pt(j, k + 1)];
                let normal = (row[1] - row[0]).cross(row[3] - row[0]).normalize_or_zero();
                stone.tint = match k {
                    0 => vec3(0.371, 0.571, 0.554),
                    2 | 3 => vec3(0.76, 0.601, 0.494),
                    5 | 6 => vec3(0.43, 0.648, 0.327),
                    _ => vec3(1., 0.882, 0.73),
                } * (0.786 + random(i, j + 81) * 0.25);
                stone.quad(
                    row,
                    normal,
                    row.map(|v| [v.x * 0.42 + v.z * 0.13, v.y * 0.25]),
                    [0.76, 0.79, 0.99, 1.],
                );
            }
        }
        let top = q + Y * h - d * w * 0.473;
        for j in 0..(if near { 4 } else { 2 }) {
            let u = 0.74 + j as f32 * 2.31;
            let trunk = top + vec3(u.cos(), 0., u.sin()) * w * (0.12 + 0.164 * random(i, j + 481));
            let rad = (0.49 + 0.79 * random(i, j + 421)) * (w * 0.38).clamp(0.64, 1.98);
            let roll = if j == 0 {
                2.68 + random(i, 3)
            } else {
                0.71 + random(i, 8)
            };
            let h = rad * roll;
            leaf.tint = vec3(0.119, 0.47, 0.281).lerp(vec3(0.44, 0.65, 0.312), random(i, j + 62))
                * (0.76 + random(i, j + 66) * 0.26);
            leaf.lathe(
                Frame3::yaw(trunk, u),
                &[
                    (rad * 0.48, -1.19),
                    (rad * 0.81, h * 0.21),
                    (rad * 0.77, h * 0.61),
                    (rad * 0.47, h * 0.86),
                    (0., h),
                ],
                7,
                true,
            );
        }
    }
    if near {
        b.mesh_hull(&stone, Surface::Stone);
        b.mesh_hull(&leaf, Surface::Wood);
    }
    b.buf(Mat::Rock, p).append(&stone, Mat4::IDENTITY);
    b.buf(Mat::Cloth, p).append(&leaf, Mat4::IDENTITY);
}

fn marker(b: &mut Builder, p: Vec3, seed: i32) {
    let r = 2.28 + hash(4, seed, 0) * 1.19;
    let h = r * (2.18 + hash(9, seed, 5) * 2.);
    let g = b.buf(Mat::Stone, p);
    g.tint = WHITE;
    g.lathe(
        Frame3::at(p),
        &[
            (r * 1.34, -3.3),
            (r * 1.19, 0.64),
            (r, 1.51),
            (r * 0.91, h - 0.47),
            (r * 1.2, h),
            (r * 1.21, h + 0.73),
            (0., h + 0.73),
        ],
        13,
        false,
    );
    g.tint = Vec3::ONE;
    let head = p + Y * (h + 0.64);
    for i in 0..8 {
        let u = i as f32 * TAU / 8.;
        let d = vec3(u.cos(), 0., u.sin());
        rod(
            b,
            Mat::Wood,
            head + d * 0.71 * r,
            head + Y * 2.44 + d * 0.71 * r,
            0.17,
            WHITE,
        );
        let q = p + d * 0.95 * r + Y * h * 0.66;
        b.show_at(
            Mat::Wood,
            Frame3::yaw(q, dir_yaw(d)),
            vec3(0.307, 0.814, 0.161),
            DARK,
        );
    }
    let g = b.buf(Mat::Tiles, head);
    g.tint = if seed % 2 == 1 { RED } else { SEA };
    g.lathe(
        Frame3::at(head),
        &[(r, 2.19), (r * 1.14, 2.37), (r * 0.38, 3.62), (0., 4.58)],
        14,
        false,
    );
    g.tint = Vec3::ONE;
    ball(b.buf(Mat::Ember, head), head + Y * 1.33, 0.771);
    rod(b, Mat::Trim, head + Y * 3.81, head + Y * 7.67, 0.137, WHITE);
}
fn islet(b: &mut Builder, p: Vec3, r: f32, seed: i32, close: bool) {
    if [
        821, 822, 823, 824, 825, 830, 831, 832, 834, 835, 836, 837, 838, 839, 840,
    ]
    .contains(&seed)
        || seed >= 2074 && seed % 3 != 0
    {
        headland(b, p, r, seed, close);
    }
    if [823, 830, 834, 836, 837].contains(&seed) {
        marker(b, p, seed);
    }
    let n = 17;
    let y = p.y + 11.;
    let center = p - Y * y;
    let form = [
        (0., 1.31),
        (0.34, 1.18),
        (0.49, 0.961),
        (0.72, 0.81),
        (0.94, 0.62),
        (1., 0.35),
    ];
    let point = |i: usize, j: i32| {
        let k = j % n;
        let a = TAU * k as f32 / n as f32;
        let (t, w) = form[i];
        let reach = r * (w + hash(k, seed, 6) * 0.267 + hash(i as i32, k, seed) * 0.19);
        center
            + vec3(
                a.cos() * reach,
                t * y + hash(k, seed + i as i32, 198) * r * 0.106,
                a.sin() * reach,
            )
    };
    let mut stone = Buf::default();
    for i in 0..5 {
        for j in 0..n {
            let row = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            let normal = (row[1] - row[0]).cross(row[3] - row[0]).normalize_or_zero();
            stone.tint = if i < 2 {
                vec3(0.54, 0.65, 0.63)
            } else {
                vec3(0.96, 0.83, 0.71)
            } * (0.771 + 0.224 * hash(i as i32, j, seed));
            stone.quad(
                row,
                normal,
                row.map(|q| [q.x * 0.17 + q.z * 0.27, q.y * 0.21]),
                [0.74, 0.95, 1., 0.76],
            );
        }
    }
    for j in 0..n {
        let a = point(5, j + 1);
        let c = point(5, j);
        let finish = |g: &mut Buf, p: Vec3| {
            g.vert(p, Y, [p.x * 0.25, p.z * 0.25], vec3(0.36, 0.56, 0.295), 0.)
        };
        let u = finish(&mut stone, a);
        let v = finish(&mut stone, c);
        let w = finish(&mut stone, p);
        stone.tri(u, v, w);
    }
    if close {
        b.mesh_hull(&stone, Surface::Stone);
    }
    b.buf(Mat::Rock, p).append(&stone, Mat4::IDENTITY);
    for j in 0..if close { 6 } else { 4 } {
        let a = point(5, j * 3);
        let q = a.lerp(p, 0.24);
        let h = 3.48 + hash(j, seed, 3) * 9.61;
        let mut g = Buf::default();
        g.tint = vec3(0.128, 0.282, 0.216) * (0.56 + hash(j, seed, 5) * 0.56);
        g.lathe(
            Frame3::at(q),
            &[
                (0.3, -1.18),
                (0.62, 0.73),
                (0.16 * h, 0.29 * h),
                (0.087 * h, 0.76 * h),
                (0., h),
            ],
            7,
            true,
        );
        if close {
            b.mesh_hull(&g, Surface::Wood);
        }
        b.buf(Mat::Cloth, q).append(&g, Mat4::IDENTITY);
    }
}

// The open sea is below the harbour and above several riverbeds.
// Split its surface at each retaining wall so no second water line
// cuts through Kaia or her camera during a deep dive.
pub(super) fn sea(lanes: &[Aabb]) -> Vec<(Vec2, Vec2)> {
    // Share the endpoints on both sides of a join. Otherwise the
    // displacement shader moves a long edge and two short edges
    // independently, leaving a crack across the surface.
    let mut x = vec![-472., 615.];
    let mut z = vec![-397., 651.];
    let beds: Vec<_> = lanes
        .iter()
        .map(|lane| {
            let low = vec2(lane.lo.x, lane.lo.z) - Vec2::splat(0.23);
            let high = vec2(lane.hi.x, lane.hi.z) + Vec2::splat(0.23);
            x.extend([low.x, high.x]);
            z.extend([low.y, high.y]);
            (low, high)
        })
        .collect();
    for cuts in [&mut x, &mut z] {
        cuts.sort_by(f32::total_cmp);
        cuts.dedup();
    }
    let mut free = Vec::new();
    for r in x.windows(2) {
        for s in z.windows(2) {
            let a = vec2(r[0], s[0]);
            let b = vec2(r[1], s[1]);
            if !beds
                .iter()
                .any(|&(lo, hi)| a.max(lo).cmplt(b.min(hi)).all())
            {
                free.push((a, b))
            }
        }
    }
    free
}
pub(super) fn build(b: &mut Builder) {
    for (a, z) in sea(&b.level.pools) {
        b.water_rect(a, z, whale::WATER, 17.44);
    }
    // Leave the entrance channel and the strait at the tip of the beacon
    // open to the horizon. The market and the baths turn in opposite directions.
    for (i, (x, z, top, d, w, r)) in [
        (-10., -68., 17., X, 6.6, 5.21),
        (27., -74., 22., -X, 6.21, 5.69),
        (-14., -42., 14., X, 6.4, 4.93),
        (33., -48., 13., -X, 6.2, 5.23),
        (-14., -25., 11., Z, 5.4, 5.12),
        (36., -15., 15., -Z, 4.32, 4.36),
        (-16., -18.86, 10., Z, 5.871, 3.821),
        (-30., -20., 15., Z, 6.74, 4.31),
        (-27., 20., 16., -Z, 5.47, 4.52),
        (-11., 12., 13., -Z, 6.38, 4.37),
        (-47., -23., 11., Z, 7.48, 4.13),
        (-44., 24., 18., -Z, 7.1, 5.3),
        (-66., -27., 12., Z, 6.14, 4.28),
        (-88., -27., 19., Z, 6.63, 4.85),
        (-76., 23., 19., -Z, 6.07, 4.57),
        (-97., 25., 12., -Z, 6.13, 4.24),
        (-143., -5., 19., X, 6., 5.),
        (-128., 20., 18., X, 7., 4.78),
        (-129., 37., 20., X, 5.15, 5.03),
        (-98., 41., 19., -X, 6.01, 4.04),
        (-111., 86., 25., -Z, 6.57, 5.81),
        (-96., 86., 21., -Z, 5.67, 4.61),
        (-66., 41., 16., Z, 6.87, 4.44),
        (-59., 85., 19., -Z, 5.17, 5.71),
        (-42., 46., 23., Z, 6.39, 4.97),
        (-20., 80., 21., -Z, 6., 4.42),
        (-3., 55., 15., Z, 5.62, 4.14),
        (21.23, 45., 15., -X, 4.872, 2.49),
        (22.11, 16.1, 15., -X, 4.48, 3.77),
        (29., 16., 8., -Z, 3.62, 3.31),
        (55., -24., 13., Z, 6.32, 4.47),
        // An open fairway separates the projecting balconies from
        // the raised parapet of the school, even at the narrow bend.
        (86.308, -3., 14., -X, 5.87, 4.67),
        (92.179, 20., 13., -X, 7.17, 5.16),
        (91.706, 35., 18., -X, 5.73, 4.26),
        (19.44, 85.11, 14., -Z, 4.31, 3.71),
        (29.374, 90.73, 11., -X, 3.821, 3.21),
        (94.196, 65., 12., -X, 6.31, 4.49),
        (89.491, 90., 11., -X, 6.73, 4.25),
        (71., 117., 17., -X, 5.51, 4.22),
        (23., 106., 16., X, 7.74, 4.28),
        (55., 154., 17., -Z, 6.72, 4.81),
        (37., 159., 15., -Z, 5.67, 5.36),
        (7., 124., 13., Z, 5.87, 4.92),
        (-13., 157.443, 22.427, -Z, 5.33, 4.89),
        (-29.791, 82.341, 20.683, -X, 5.121, 3.81),
        (-56., 96., 16., X, 7.44, 5.03),
        (-77., 115., 16., Z, 7.18, 4.42),
        (-81., 156., 18., -Z, 6.57, 3.83),
        (-109., 116., 19., Z, 6.11, 4.13),
        (-134., 134., 15., X, 6.12, 5.04),
        (-139., 156., 17., X, 6.13, 4.67),
        (-138., 185., 18., X, 7.51, 5.31),
        (-107., 233., 18., -Z, 6.52, 5.17),
        (-95., 229., 22., -Z, 4.19, 5.44),
        (-73., 193., 23., Z, 4.87, 4.34),
        (-56., 172., 20., X, 5.36, 4.44),
        (-29., 178., 23., -X, 6.21, 5.82),
        (-63., 226., 24., -Z, 4.89, 4.08),
    ]
    .into_iter()
    .enumerate()
    {
        house(b, vec3(x, top, z), d, w, r, i as i32, i % 5 != 1);
    }
    for (i, (x, y, z, r)) in [
        (-48., 25., -63., 18.),
        (61., 26., -62., 18.),
        (-132., 32., -79., 25.),
        (-187., 37., 0., 27.),
        (-181., 29., 67., 23.),
        (-84., 15., 95., 9.),
        (-2., 19., 84., 9.81),
        (-23., 13., 35., 9.),
        (-82., 22., 34., 8.),
        // Keep the open channel between the school and the three
        // headlands, including the submerged shelves of the reefs.
        (164., 22., 14., 36.),
        (172., 36., 87., 39.),
        (159., 18., 148., 21.),
        (8., 21., 174., 12.),
        (84., 20., 189., 13.),
        (-5., 11., 238., 11.),
        (-153., 33., 254., 31.),
        (180., 25., 274., 31.),
        (-52., 7., 352., 17.),
        (143., 16., 376., 19.),
        (-147., 26., 336., 33.),
    ]
    .into_iter()
    .enumerate()
    {
        islet(b, vec3(x, y, z), r, 821 + i as i32, i < 15);
    }
    for i in 0..34 {
        let angle = TAU * i as f32 / 34.;
        if angle.cos() > 0.42 {
            continue;
        }
        let p = vec3(
            -20. + angle.sin() * 296.,
            17. + hash(i, 431, 9) * 52.,
            74. + angle.cos() * 315.,
        );
        islet(b, p, 27. + hash(i, 835, 4) * 40., 2074 + i, false);
    }
}
