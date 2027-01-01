//! A battered wall carries a thinner ashlar course under the exact playable
//! footprint. The returns and armory use the same family of drop grilles.
use super::*;
pub(super) fn plinth(b: &mut Builder, p: Vec3, x: f32, z: f32, m: Mat) {
    slab(b, p, x, z, 0.741, m);
    let h = (p.y + 14.83) * 0.5;
    solid(
        b,
        Mat::StoneDeep,
        p - Y * (h + 0.72),
        vec3(x - 0.17, h, z - 0.17),
        IVORY,
    );
    painted(
        b,
        Mat::Stone,
        p - Y * 1.092,
        vec3(x + 0.132, 0.189, z + 0.132),
        IVORY,
        0.057,
    );
    painted(
        b,
        Mat::Stone,
        p - Y * 3.117,
        vec3(x + 0.033, 0.149, z + 0.033),
        IVORY,
        0.04,
    );
}
pub(super) fn road(b: &mut Builder, a: Vec3, c: Vec3, w: f32, m: Mat) {
    let d = (c - a).normalize();
    let half = d.abs() * a.distance(c) * 0.5 + Y.cross(d).abs() * w * 0.5;
    plinth(b, (a + c) * 0.5, half.x, half.z, m);
    b.leg(Move::Walk, a + d * 0.67, c - d * 0.67);
}
pub(super) fn flight(b: &mut Builder, a: Vec3, c: Vec3, w: f32) {
    stair(b, a, c, w, Mat::Stone);
    let (low, high) = if a.y < c.y { (a, c) } else { (c, a) };
    let d = (high - low).with_y(0.).normalize();
    let side = Y.cross(d);
    for i in 0..5 {
        let r = low.lerp(high, i as f32 * 0.2);
        let l = (high - low).dot(d) * 0.1;
        let p = r + d * l;
        let h = (p.y + 13.65) * 0.5;
        solid(
            b,
            Mat::StoneDeep,
            p - Y * (h + 0.836),
            side.abs() * (w * 0.5 - 0.44) + Y * h + d.abs() * l,
            IVORY,
        );
    }
    for k in [-1., 1.] {
        let post = side * (w * 0.5 - 0.163) * k;
        girder(
            b,
            a + post + Y * 0.39,
            c + post + Y * 0.39,
            0.236,
            0.566,
            Mat::Stone,
            IVORY,
        );
        girder(
            b,
            a + post + Y * 1.048,
            c + post + Y * 1.048,
            0.303,
            0.117,
            Mat::Trim,
            STORM,
        );
    }
}
pub(super) fn grille(b: &mut Builder, p: Vec3, d: Vec3, w: f32, flag: Flag, c: Vec3) {
    let side = Y.cross(d);
    let half = d.abs() * 0.24 + side.abs() * (w * 0.5) + Y * 3.41;
    let mut gate = Model::new();
    for i in -7..=7 {
        let u = side * i as f32 * w / 15.;
        box_at(
            &mut gate,
            Mat::Wood,
            u + Y * 0.241,
            side.abs() * 0.136 + Y * 3.14 + d.abs() * 0.113,
            INK,
        );
        part(&mut gate, Mat::Trim, STORM).tube(&[u - Y * 2.611, u - Y * 3.468], 0.235, 0.015, 6);
    }
    for s in [-1., 1.] {
        for (j, y) in [-2.37, 0.76, 2.24].into_iter().enumerate() {
            let at = d * s * 0.163 + Y * y;
            box_at(
                &mut gate,
                Mat::Trim,
                at,
                side.abs() * (w * 0.5) + Y * 0.154 + d.abs() * 0.069,
                if j == 1 { BRASS } else { c },
            );
            for i in -6..=6 {
                rivet(
                    part(&mut gate, Mat::Gold, IVORY),
                    at + d * s * 0.063 + side * i as f32 * w / 15.,
                    s * d,
                    0.083,
                );
            }
        }
        let p = p + side * s * (w * 0.5 + 0.695);
        // The portcullis slides in continuous stone grooves. A projecting
        // collar at waist height is a handhold all the way around the jamb.
        let h = side.abs() * 0.992 + d.abs() * 1.788;
        solid(b, Mat::Stone, p + Y * 4.62, h + Y * 5.74, IVORY);
        for (i, y) in [0.334, 1.454, 5.43, 8.83].into_iter().enumerate() {
            let band = p + Y * y;
            if y < 2. || (flag == BenchTwo && i == 2) {
                painted(
                    b,
                    Mat::StoneDeep,
                    band,
                    h + Vec3::new(0.043, 0.178, 0.043),
                    if i == 1 { c } else { IVORY },
                    0.018,
                );
            } else {
                solid(
                    b,
                    Mat::StoneDeep,
                    band,
                    h + side.abs() * 0.148 + d.abs() * 0.163 + Y * 0.167,
                    IVORY,
                );
            }
        }
    }
    // A climber can go round a closed grille on the exposed edge of
    // its road. The cheeks join the arch to the foot of the causeway.
    if !matches!(flag, BenchOne | SpearRack | BothWings | LinkWings) {
        for s in [-1., 1.] {
            let face = side * s;
            let half = (w * 0.5 - 2.546) * 0.5;
            let q = p + face * (half + 2.439);
            let toe = p.y + 16.161;
            let h = (toe + 5.077) * 0.5;
            solid(
                b,
                Mat::StoneDeep,
                q + Y * (5.077 - h),
                side.abs() * (half + 0.093) + d.abs() * 2.492 + Y * h,
                IVORY,
            );
            // The lion's dais puts the usual coping within a single
            // jump. Carry both jambs up to the deep lintel here.
            let rise = if flag == BenchTwo { 4.857 } else { 0. };
            if rise > 0. {
                solid(
                    b,
                    Mat::Stone,
                    q + Y * 7.412,
                    side.abs() * (half + 0.141) + d.abs() * 2.561 + Y * 2.48,
                    IVORY,
                );
                for j in [-1., 1.] {
                    let face = q + d * j * 2.578 + Y * 6.828;
                    let g = b.buf(Mat::Gold, face);
                    for k in [-1., 1.] {
                        let start = face + side * k * 0.596;
                        g.tube(
                            &[start, start + Y * 0.764, face + Y * 1.406],
                            0.082,
                            0.086,
                            7,
                        );
                    }
                }
            }
            let cap = q + Y * (5.197 + rise);
            solid(
                b,
                Mat::Stone,
                cap,
                side.abs() * (half + 0.226) + d.abs() * 2.632 + Y * 0.239,
                IVORY,
            );
            for j in [-1., 1.] {
                let a = q + d * j * 2.592;
                let bare = vec3(0., 4.366, 0.);
                let back = a + bare;
                let w = side.abs() * (half * 0.695) + d.abs() * 0.097;
                painted(b, Mat::Trim, a + Y * 2.811, w + Y * 1.53, c, 0.036);
                for sp in [-1., 1.] {
                    let c = back + side * sp * (half * 0.724) + d * j * 0.077;
                    rod(b, Mat::Gold, c - Y * 3.128, c, 0.053, BRASS);
                }
                let btm = back - Y * 1.621 + d * j * 0.097;
                ring(b.buf(Mat::Gold, btm), btm, d, 0.513, 0.067, 13);
            }
        }
    }
    heights::moving(b, gate, p + Y * 3.38, half, Quat::IDENTITY, Y * 6.46, flag);
    solid(
        b,
        Mat::StoneDeep,
        p + Y * 8.55,
        side.abs() * (w * 0.5) + d.abs() * 1.36 + Y * 1.91,
        IVORY,
    );
    for s in [-1., 1.] {
        let pivot = p + Y * 6.39 + s * d * 1.38;
        for j in -2..=2 {
            let q = pivot + side * j as f32 * 1.22;
            solid(
                b,
                Mat::Stone,
                q + Y * 3.48,
                side.abs() * 0.57 + d.abs() * 0.437 + Y * 0.772,
                IVORY,
            );
        }
        arch(b, pivot - Y * 0.36, d, w * 0.44, 2.72, 0.34, IVORY);
    }
}
pub(super) fn arch(b: &mut Builder, p: Vec3, d: Vec3, w: f32, h: f32, r: f32, tone: Vec3) {
    let side = Y.cross(d);
    let shape = |u: f32| {
        p + Y * h * (1. - u.powi(2)) * 0.29
            + Y * h * (1. - u) * 0.71
            + side * (w * (u * 1.5707963).sin())
    };
    for k in [-1., 1.] {
        let mut arc = Buf {
            tint: tone,
            ..Default::default()
        };
        let curve: Vec<_> = (0..=9)
            .map(|i| {
                let u = i as f32 / 9.;
                let q = shape(u);
                q + (k - 1.) * side * (q - p).dot(side)
            })
            .collect();
        arc.tube(&curve, r * 0.91, r, 7);
        cast(b, Mat::Stone, p, &arc);
    }
}
// A real climbing wall with a wooden back, iron rungs and side battens.
pub(super) fn ladder(b: &mut Builder, top: Vec3, d: Vec3, h: f32, w: f32) {
    let side = Y.cross(d);
    let face = Frame3::yaw(top - d * 0.303 - Y * h * 0.5, dir_yaw(d));
    b.show_at(
        Mat::Wood,
        face,
        vec3(w + 0.23, h * 0.5 - 0.097, 0.36),
        STORM,
    );
    b.hull_at(face, vec3(w + 0.16, h * 0.5 - 0.11, 0.339), Surface::Wood);
    b.level.walls.push(crate::world::ClimbWall {
        center: top - Y * h * 0.5,
        normal: d,
        half_w: w,
        half_h: h * 0.5,
        top_exit: true,
    });
    for i in 0..(h / 0.38) as i32 {
        let q = top + d * 0.083 - Y * (0.179 + i as f32 * 0.38);
        rod(
            b,
            Mat::Gold,
            q - side * (w - 0.081),
            q + side * (w - 0.081),
            0.079,
            IVORY,
        );
    }
    for s in [-1., 1.] {
        let q = top + d * 0.091 + side * s * (w - 0.14);
        rod(b, Mat::Wood, q, q - Y * h, 0.091, IVORY);
    }
}
pub(super) fn split(b: &mut Builder, a: Vec3, c: Vec3, w: f32, depth: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d);
    let p = (a + c) * 0.5 - Y * depth;
    let q = d.abs() * (a.distance(c) * 0.5 + 0.031) + side.abs() * (w * 0.5 + 2.72);
    plinth(b, p, q.x, q.z, Mat::PavingDeep);
    for (top, v) in [(a, d), (c, -d)] {
        ladder(b, top + v * 0.23, v, depth, 1.61);
    }
    // Record the clear span. The replay also tests the full run-up
    // and landing, plus the ladders at the bottom of the breach.
    b.leg(Move::Jump, a - d * 0.012, c + d * 0.012);
    b.leg(Move::Walk, p - side, p + side);
}
