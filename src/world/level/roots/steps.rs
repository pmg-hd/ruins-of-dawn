//! The city is cut into the limestone. Its courtyards are a cap over
//! the same deep retaining wall. Bridges are the exception, with a
//! vault or a live bough carrying the treads across a lower passage.
use super::*;
pub(super) fn pad(b: &mut Builder, p: Vec3, x: f32, z: f32, m: Mat) {
    slab(b, p, x, z, 0.667, m);
    let h = (p.y + 32.147) * 0.5;
    let half = vec3(x - 0.133, h, z - 0.133);
    let at = Frame3::at(p - Y * (h + 0.616));
    b.show_at(Mat::Rock, at, half, SHADE);
    b.hull_at(at, half - vec3(0.038, 0.107, 0.038), Surface::Stone);
    if x.min(z) > 1.61 {
        for (dy, inset, s, tint) in [
            (1.031, 0.064, 0.284, LIME),
            (1.486, 0.027, 0.134, MOSS),
            (2.067, 0.112, 0.331, SHADE),
        ] {
            painted(
                b,
                Mat::StoneDeep,
                p - Y * dy,
                vec3(x - inset, s, z - inset),
                tint,
                0.064,
            )
        }
    }
}
pub(super) fn plot(b: &mut Builder, x: [f32; 2], z: [f32; 2], y: f32, m: Mat) {
    let a = vec3(x[0], y, z[0]);
    let c = vec3(x[1], y, z[1]);
    let half = (c - a) * 0.5;
    assert!(half.x > 0.33 && half.z > 0.33);
    pad(b, (a + c) * 0.5, half.x, half.z, m)
}
pub(super) fn lane(b: &mut Builder, a: Vec3, c: Vec3, w: f32, m: Mat) {
    assert_eq!(a.y, c.y);
    let d = (c - a).normalize();
    let half = (c - a).abs() * 0.5 + Y.cross(d).abs() * (w * 0.5);
    pad(b, (a + c) * 0.5, half.x, half.z, m);
    b.leg(Move::Walk, a + d * 0.16, c - d * 0.16);
}
pub(super) fn flight(b: &mut Builder, a: Vec3, c: Vec3, width: f32) {
    stair(b, a, c, width, Mat::Stone);
    let (u, v) = if a.y < c.y { (a, c) } else { (c, a) };
    let d = (v - u).with_y(0.).normalize();
    let side = Y.cross(d);
    let length = (v - u).dot(d);
    let n = ((v.y - u.y) / 2.41).ceil() as usize;
    for j in 0..n {
        let toe = u.lerp(v, j as f32 / n as f32);
        let r = length / (2. * n as f32);
        let deep = (toe.y + 32.39) * 0.5;
        let at = toe + d * r - Y * (deep + 0.804);
        let h = d.abs() * r + side.abs() * (width * 0.5 - 0.267) + Y * deep;
        solid(b, Mat::Rock, at, h, SHADE);
    }
    for s in [-1., 1.] {
        let drift = side * s * (width * 0.5 - 0.253);
        let start = u + drift;
        let end = v + drift;
        girder(
            b,
            start - Y * 0.759,
            end - Y * 0.759,
            0.441,
            0.698,
            Mat::StoneDeep,
            MOSS,
        );
        for j in 0..=n {
            let q = start.lerp(end, j as f32 / n as f32) + d * if j == 0 { 0.375 } else { -0.339 };
            let mut cap = Buf {
                tint: LIME,
                ..Default::default()
            };
            cap.lathe(
                Frame3::yaw(q, dir_yaw(d) + 0.286),
                &[
                    (0.51, -1.46),
                    (0.43, 0.28),
                    (0.342, 0.456),
                    (0.291, 0.674),
                    (0.471, 0.812),
                    (0.4, 1.014),
                    (0., 1.038),
                ],
                7,
                false,
            );
            cast(b, Mat::Stone, q, &cap);
            tube(b, q + Y * 0.749, q + Y * 0.851, 0.469, Mat::Trim, BRASS);
            if j == n {
                ball(b.buf(Mat::Glow, q), q + Y * 1.207, 0.163);
                lamp(b, q + Y * 1.449, vec3(1.733, 0.981, 0.319), 4.18)
            }
        }
        tube(
            b,
            start + Y * 0.754,
            end + Y * 0.749,
            0.116,
            Mat::Trim,
            SHADE,
        );
    }
}
// A gate cuts the full width of the street. Keystones and the hanging
// shutter stay clear of the head of the highest jump once it opens.
pub(super) fn arch(b: &mut Builder, p: Vec3, d: Vec3, key: Flag, dye: Vec3) {
    let side = Y.cross(d);
    let mut shutter = Model::new();
    let half = side.abs() * 4.414 + d.abs() * 0.471 + Y * 4.369;
    // From the return flight you can land on the raised gate. Leave a
    // full bearing surface above all four corners of the moving hull.
    let plank = half + vec3(0.032, 0., 0.032);
    box_at(&mut shutter, Mat::Wood, Vec3::ZERO, plank, dye);
    for i in -4..=4 {
        let q = side * i as f32 * 0.962;
        box_at(
            &mut shutter,
            Mat::Trim,
            q,
            side.abs() * 0.067 + d.abs() * 0.528 + Y * 4.321,
            INK,
        )
    }
    for s in [-1., 1.] {
        let lock = Y * 3.94 * s;
        box_at(
            &mut shutter,
            Mat::Gold,
            lock,
            side.abs() * 4.362 + d.abs() * 0.602 + Y * 0.209,
            BRASS,
        );
        let q = d * s * 0.534;
        ring(part(&mut shutter, Mat::Gold, BRASS), q, d, 2.539, 0.164, 30);
        ring(part(&mut shutter, Mat::Trim, INK), q, d, 2.066, 0.202, 26);
        let face = d * s;
        let fill = part(&mut shutter, Mat::Cloth, dye * 0.726);
        fill.tube(&[q - face * 0.093, q + face * 0.081], 2.095, 2.036, 24);
        let mark = part(&mut shutter, Mat::Gold, LIME);
        let center = q + face * 0.194;
        match key {
            CanalPaddle | Mill | WheelPath => mechanisms::glyph(mark, center, face, 0, 1.439),
            Duct | Inlet | Fan | WindPath => mechanisms::glyph(mark, center, face, 2, 1.618),
            GardenRoot => mechanisms::glyph(mark, center, face, 1, 1.454),
            Brake | NamesLift => {
                for i in 0..3 {
                    let a = i as f32 * TAU / 3.;
                    let pt = center + (side * a.sin() + Y * a.cos()) * 0.976;
                    mechanisms::glyph(mark, pt, face, i, 0.557);
                }
            }
            Globe => {
                ring(mark, center, face, 1.363, 0.114, 18);
                for i in 0..4 {
                    let v = Quat::from_axis_angle(face, FRAC_PI_2 * i as f32) * Y;
                    sculpture::blade(mark, center, center + v * 1.538, face, 0.269, 0.193)
                }
            }
            _ => {
                for i in 0..7 {
                    let v = Quat::from_axis_angle(face, TAU * i as f32 / 7.) * Y;
                    sculpture::blade(
                        mark,
                        center + v * 0.164,
                        center + v * 1.521,
                        face,
                        0.411,
                        0.279,
                    )
                }
            }
        }

        for i in 0..8 {
            let turn = TAU * i as f32 / 8.;
            rivet(
                part(&mut shutter, Mat::Gold, LIME),
                q + (side * turn.sin() + Y * turn.cos()) * 2.506 + d * s * 0.147,
                d * s,
                0.113,
            );
        }
        let heel = p + side * 5.997 * s;
        solid(
            b,
            Mat::Stone,
            heel + Y * 4.886,
            side.abs() * 1.641 + d.abs() * 2.172 + Y * 5.362,
            LIME,
        );
        // The pier goes down to bedrock. A thin flange around the entire
        // opening would be a handhold all the way round a locked shutter.
        let h = (p.y + 35.734) * 0.5;
        solid(
            b,
            Mat::Rock,
            heel + Y * (3.067 - h),
            side.abs() * 1.887 + d.abs() * 2.646 + Y * h,
            SHADE,
        );
        solid(
            b,
            Mat::StoneDeep,
            heel + Y * 1.774,
            side.abs() * 1.968 + d.abs() * 2.784 + Y * 2.196,
            MOSS,
        );
        for (h, v, r) in [
            (4.337, 0.412, 2.039),
            (5.137, 0.132, 1.774),
            (7.397, 0.383, 1.774),
            (8.063, 0.199, 1.901),
        ] {
            brace::course(
                b,
                Mat::StoneDeep,
                heel + Y * h,
                side.abs() * r + d.abs() * (r + 0.752) + Y * v,
                SHADE,
            );
        }
        let spot = heel + Y * 2.427 - d * 3.056;
        tube(b, spot - Y * 1.274, spot + Y * 1.067, 0.308, Mat::Trim, INK);
        tube(
            b,
            spot - Y * 0.781,
            spot + Y * 0.714,
            0.353,
            Mat::Glow,
            LIME,
        );
        lamp(b, spot - d * 0.42, vec3(2.773, 1.587, 0.519), 5.21);
    }
    heights::moving(
        b,
        shutter,
        p + Y * 4.24,
        half,
        Quat::IDENTITY,
        Y * 8.169,
        key,
    );
    for sign in [-1., 1.] {
        let top = p + Y * 8.582 + d * sign * 1.519;
        let mut roof = Buf {
            tint: LIME,
            ..Default::default()
        };
        roof.arch(Frame3::yaw(top, dir_yaw(d)), 10.727, 1.412, 1.349, 0., PI);
        cast(b, Mat::Stone, top, &roof);
        let mut cable = Buf {
            tint: MOSS,
            ..Default::default()
        };
        let mould = (0..=34)
            .map(|i| {
                let a = PI * i as f32 / 34.;
                top + d * sign * 0.726 + (side * a.cos() + Y * a.sin()) * 5.96
            })
            .collect::<Vec<_>>();
        cable.tube(&mould, 0.278, 0.263, 9);
        cast(b, Mat::Trim, top, &cable);
    }
    girder(
        b,
        p - side * 7.78 + Y * 9.667,
        p + side * 7.78 + Y * 9.667,
        0.487,
        0.416,
        Mat::StoneDeep,
        MOSS,
    );
}
pub(super) fn ladder(b: &mut Builder, lip: Vec3, d: Vec3, h: f32) {
    let side = Y.cross(d);
    let top = lip + d * 0.187;
    let at = Frame3::yaw(top - Y * h * 0.5 - d * 0.169, dir_yaw(d));
    b.show_at(
        Mat::StoneDeep,
        at,
        vec3(1.619, h * 0.5 - 0.117, 0.202),
        SHADE,
    );
    b.hull_at(at, vec3(1.565, h * 0.5 - 0.148, 0.194), Surface::Stone);
    b.level.walls.push(crate::world::ClimbWall {
        center: top - Y * h * 0.5,
        normal: d,
        half_w: 1.437,
        half_h: h * 0.5,
        top_exit: true,
    });
    for i in 0..(h / 0.356) as usize {
        let at = top + d * 0.082 - Y * (i as f32 * 0.356 + 0.172);
        rod(
            b,
            Mat::Wood,
            at - side * 1.39,
            at + side * 1.39,
            0.076,
            LIME,
        );
    }
    for s in [-1., 1.] {
        let q = top + d * 0.084 + side * 1.382 * s;
        rod(b, Mat::Trim, q, q - Y * h, 0.092, MOSS);
        for i in 0..(h / 0.971) as usize {
            let m = q - Y * (i as f32 * 0.971 + 0.291);
            rod(b, Mat::Trim, m, m - Y * 0.115, 0.119, BRASS)
        }
    }
}
pub(super) fn catch(b: &mut Builder, a: Vec3, c: Vec3, h: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d);
    let half = (c - a).abs() * 0.5 + side.abs() * 5.17;
    let at = (a + c) * 0.5 - Y * h;
    pad(b, at, half.x, half.z, Mat::PavingDeep);
    ladder(b, a, d, h);
    ladder(b, c, -d, h);
    b.leg(Move::Walk, at - side, at + side);
}
pub(super) fn jump(b: &mut Builder, a: Vec3, d: Vec3, h: f32) {
    let c = a + d * 3.18;
    catch(b, a, c, h);
    b.leg(Move::Jump, a - d * 0.006, c + d * 0.006)
}
pub(super) fn swing(b: &mut Builder, p: Vec3, d: Vec3) {
    let side = Y.cross(d);
    let pivot = p + Y * 7.769;
    b.level.grapples.push(crate::world::GrapplePoint {
        pos: pivot,
        rope: 5.5,
    });
    catch(b, p - d * 5., p + d * 5., 6.469);
    let mut trunk = Buf {
        tint: MOSS,
        ..Default::default()
    };
    let a = p + side * 6.723;
    let c = p - side * 6.479;
    let q = pivot + Y * 1.489;
    for j in [-1., 1.] {
        let shift = d * j * 0.621;
        trunk.tube(
            &[
                a.with_y(-31.867) + shift,
                a - Y * 0.548 + shift,
                a - side * 0.718 + Y * 5.226 + shift,
                q + side * 3.451 + shift,
                q + Y * 0.375 + shift,
                q - side * 4.153 + Y * 1.377 + shift,
                c + Y * 5.862 + shift,
                c - side * 2.23 + shift,
                c.with_y(-30.711) + shift,
            ],
            2.087,
            0.978,
            10,
        );
    }
    cast(b, Mat::Wood, p, &trunk);
    let mut g = Buf {
        tint: BRASS,
        ..Default::default()
    };
    g.tube(&[q + Y * 0.87, pivot + Y * 0.473], 0.218, 0.178, 10);
    ring(&mut g, pivot, d, 0.549, 0.121, 20);
    cast(b, Mat::Gold, pivot, &g);
    lamp(b, pivot - Y * 0.206, vec3(2.41, 1.102, 0.161), 4.21);
    b.leg(Move::Swing, p - d * 5.37, p + d * 5.37);
}
