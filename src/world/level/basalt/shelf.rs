//! Cut basalt over deep, battered footings. The outside band is below
//! the coping. Its top is never used as an extension of a takeoff.
use super::*;

pub(super) fn foot(b: &mut Builder, p: Vec3, x: f32, z: f32, m: Mat) {
    slab(b, p, x, z, 0.731, m);
    let deep = (p.y + 16.27) * 0.5;
    let h = vec3((x - 0.173).max(0.31), deep, (z - 0.173).max(0.31));
    let q = Frame3::at(p - Y * (deep + 0.686));
    b.show_at(Mat::Rock, q, h, SHALE);
    b.hull_at(q, h - vec3(0.097, 0.035, 0.097), Surface::Stone);
    if x.min(z) > 1.3 {
        painted(
            b,
            Mat::StoneDeep,
            p - Y * 1.457,
            vec3(x - 0.053, 0.164, z - 0.053),
            FLINT,
            0.062,
        );
        painted(
            b,
            Mat::Trim,
            p - Y * 1.853,
            vec3(x - 0.118, 0.067, z - 0.118),
            BRASS,
            0.042,
        );
    }
}
pub(super) fn path(b: &mut Builder, a: Vec3, c: Vec3, w: f32, m: Mat) {
    assert_eq!(a.y, c.y);
    let d = (c - a).normalize();
    let half = (c - a).abs() * 0.5 + Y.cross(d).abs() * w * 0.5;
    foot(b, a.lerp(c, 0.5), half.x, half.z, m);
    b.leg(Move::Walk, a + d * 0.16, c - d * 0.16);
}
pub(super) fn run(b: &mut Builder, a: Vec3, c: Vec3, w: f32) {
    stair(b, a, c, w, Mat::Stone);
    let (u, v) = if a.y < c.y { (a, c) } else { (c, a) };
    let d = (v - u).with_y(0.).normalize();
    let side = Y.cross(d);
    let n = ((v.y - u.y) / 2.46).ceil().max(1.) as usize;
    for i in 0..n {
        let bottom = u.lerp(v, i as f32 / n as f32);
        let top = u.lerp(v, (i + 1) as f32 / n as f32);
        let size = (top - bottom).dot(d) * 0.5;
        let h = (bottom.y + 16.71) * 0.5;
        let p = bottom + d * size - Y * (h + 0.744);
        solid(
            b,
            Mat::Rock,
            p,
            d.abs() * size + side.abs() * (0.5 * w - 0.35) + Y * h,
            SHALE,
        );
    }
    for s in [-1., 1.] {
        let shift = side * s * (w * 0.5 - 0.138);
        let a = u + shift;
        let c = v + shift;
        girder(
            b,
            a - Y * 0.84,
            c - Y * 0.84,
            0.511,
            0.737,
            Mat::StoneDeep,
            FLINT,
        );
        for j in 0..=n {
            let foot = a.lerp(c, j as f32 / n as f32) + d * if j == 0 { 0.146 } else { -0.146 };
            tube(b, foot - Y * 1.361, foot + Y * 1.11, 0.141, Mat::Trim, INK);
            tube(
                b,
                foot + Y * 0.784,
                foot + Y * 0.916,
                0.179,
                Mat::Gold,
                BRASS,
            );
        }
        tube(b, a + Y * 1.04, c + Y * 1.04, 0.113, Mat::Trim, OXIDE);
        tube(b, a + Y * 0.52, c + Y * 0.52, 0.067, Mat::Trim, BRASS);
    }
}
pub(super) fn ladder(b: &mut Builder, lip: Vec3, d: Vec3, h: f32) {
    let side = Y.cross(d);
    let top = lip + d * 0.189;
    let at = Frame3::yaw(top - Y * h * 0.5 - d * 0.177, dir_yaw(d));
    b.show_at(
        Mat::StoneDeep,
        at,
        vec3(1.627, h * 0.5 - 0.124, 0.208),
        FLINT,
    );
    b.hull_at(at, vec3(1.556, h * 0.5 - 0.158, 0.195), Surface::Stone);
    b.level.walls.push(crate::world::ClimbWall {
        center: top - Y * h * 0.5,
        normal: d,
        half_w: 1.439,
        half_h: h * 0.5,
        top_exit: true,
    });
    for j in 0..(h / 0.364) as usize {
        let p = top - Y * (0.171 + j as f32 * 0.364) + d * 0.083;
        rod(b, Mat::Trim, p - side * 1.39, p + side * 1.39, 0.077, SALT);
    }
    for s in [-1., 1.] {
        let p = top + d * 0.084 + side * s * 1.371;
        rod(b, Mat::Trim, p, p - Y * h, 0.091, OXIDE);
    }
}
pub(super) fn breakwater(b: &mut Builder, a: Vec3, c: Vec3, depth: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d);
    let p = (a + c) * 0.5 - Y * depth;
    let half = (c - a).abs() * 0.5 + side.abs() * 5.713;
    foot(b, p, half.x, half.z, Mat::PavingDeep);
    for (q, dir) in [(a, d), (c, -d)] {
        ladder(b, q, dir, depth)
    }
    b.leg(Move::Jump, a - d * 0.006, c + d * 0.006);
    b.leg(Move::Walk, p - side, p + side);
}
pub(super) fn sling(b: &mut Builder, center: Vec3, d: Vec3) {
    let side = Y.cross(d);
    let pivot = center + Y * 7.78;
    b.level.grapples.push(crate::world::GrapplePoint {
        pos: pivot,
        rope: 5.5,
    });
    let base = center - Y * 6.73;
    let half = d.abs() * 5. + side.abs() * 5.53;
    foot(b, base, half.x, half.z, Mat::StoneDeep);
    for sign in [-1., 1.] {
        ladder(b, center + d * 5. * sign, -d * sign, 6.73);
        let p = base + side * sign * 4.871;
        let high = p.with_y(pivot.y + 1.79);
        tube(b, p - Y * 1.2, high, 0.402, Mat::Trim, INK);
        for t in [0.132, 0.763, 0.951] {
            let q = p.lerp(high, t);
            tube(b, q, q + Y * 0.281, 0.493, Mat::Trim, BRASS);
        }
        for k in [-1., 1.] {
            let a = p + d * k * 4.33;
            tube(b, a - Y * 0.423, p + Y * 5.481, 0.268, Mat::Trim, OXIDE);
        }
        girder(
            b,
            high - Y * 3.756,
            high - side * 1.984 * sign,
            0.168,
            0.28,
            Mat::Trim,
            OXIDE,
        );
    }
    let q = pivot + Y * 1.63;
    girder(
        b,
        q - side * 5.61,
        q + side * 5.61,
        0.351,
        0.45,
        Mat::Trim,
        OXIDE,
    );
    tube(b, q, pivot + Y * 0.49, 0.174, Mat::Gold, SALT);
    let mut g = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut g, pivot, d, 0.55, 0.112, 18);
    cast(b, Mat::Gold, pivot, &g);
    b.leg(Move::Swing, center - d * 5.37, center + d * 5.37);
}
// Each gap has a ram from bedrock to the underside of the lifted
// causeway. There is no handhold around its flank until it is raised.
pub(super) fn ram(b: &mut Builder, a: Vec3, c: Vec3, w: f32, key: Flag) {
    let d = (c - a).normalize();
    let side = Y.cross(d);
    let p = a.lerp(c, 0.5);
    let l = (c - a).length() * 0.5;
    let half = d.abs() * l + side.abs() * w * 0.5;
    let glass = design::BRIDGES.contains(&key);
    let mut m = Model::new();
    let h = half + Y * 0.53;
    box_at(
        &mut m,
        if glass { Mat::Pane } else { Mat::PavingDeep },
        Vec3::ZERO,
        h,
        if glass { JADE } else { SALT },
    );
    for s in [-1., 1.] {
        let u = side * s * (w * 0.5 - 0.153);
        box_at(
            &mut m,
            Mat::Trim,
            u + Y * 0.119,
            d.abs() * (l - 0.073) + Y * 0.437 + side.abs() * 0.198,
            BRASS,
        );
        for i in -2..=2 {
            let q = u + Y * 0.55 + d * (i as f32 * l * 0.414);
            rivet(part(&mut m, Mat::Gold, SALT), q, Y, 0.091);
        }
        let u = d * s * (l - 0.241);
        box_at(
            &mut m,
            Mat::Stone,
            u + Y * 0.46,
            side.abs() * (w * 0.5 - 0.428) + Y * 0.103 + d.abs() * 0.18,
            FLINT,
        );
    }
    if glass {
        for (i, n) in design::BRIDGES.iter().enumerate() {
            if *n != key {
                continue;
            }
            for j in 0..=i {
                let q = d * ((j as f32 - i as f32 * 0.5) * 1.38) + Y * 0.521;
                ring(part(&mut m, Mat::Gold, SALT), q, Y, 0.514, 0.083, 15);
            }
        }
    }
    let lead = 11.51;
    let seat = p - Y * 0.53;
    heights::moving(
        b,
        m,
        seat - Y * lead,
        h - vec3(0.05, 0., 0.05),
        Quat::IDENTITY,
        Y * lead,
        key,
    );
    let mut cylinder = Model::new();
    let r = (w * 0.31).min(2.22);
    part(&mut cylinder, Mat::Trim, FLINT).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (r, -12.333),
            (r, -1.237),
            (r * 1.289, -0.761),
            (r * 1.289, 0.),
            (0., 0.),
        ],
        12,
        false,
    );
    let col = b.mesh_hull(&cylinder[&Mat::Trim], Surface::Stone);
    let model = b.model(cylinder);
    b.level.gates.push(Gate {
        model,
        col,
        pos: p - Y * (1.036 + lead),
        travel: Y * lead,
        open_when: Some(key),
        shut_when: None,
        secs: 1.45,
    });
    let foot = p - Y * (lead + 1.29);
    tube(b, p.with_y(-16.374), foot, r + 0.313, Mat::Rock, FLINT);
    tube(b, foot - Y * 0.921, foot, r + 0.491, Mat::Trim, OXIDE);
    b.leg(Move::Walk, a + d * 0.124, c - d * 0.124);
}
