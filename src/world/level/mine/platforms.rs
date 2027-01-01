//! Fallen wagons leave a row of ore pans above the wash floor. The
//! rescue ladders face the fault so either side can be taken after a fall.
use super::*;
use pit::{cradle, gate};
use smith::*;
pub(super) fn ladder(b: &mut Builder, top: Vec3, d: Vec3, h: f32, w: f32) {
    let side = Y.cross(d);
    let face = Frame3::yaw(top - Y * h * 0.5 - d * 0.303, dir_yaw(d));
    b.show_at(
        Mat::Wood,
        face,
        vec3(w + 0.23, h * 0.5 - 0.097, 0.36),
        COPPER,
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
        let p = top + d * 0.093 - Y * (0.19 + i as f32 * 0.38);
        rod(
            b,
            Mat::Trim,
            p - side * (w - 0.08),
            p + side * (w - 0.08),
            0.073,
            WHITE,
        );
    }
    for u in [-1., 1.] {
        let p = top + d * 0.081 + side * (u * (w - 0.15));
        rod(b, Mat::Cloth, p, p - Y * h, 0.071, HONEY);
    }
}

fn derrick(b: &mut Builder, p: Vec3, d: Vec3, depth: f32) {
    let side = Y.cross(d);
    let pivot = p + Y * 7.7;
    let top = p + Y * 9.32;
    b.grapple_facing(pivot, 5.5, top, d);
    b.leg(Move::Swing, p - d * 5.4, p + d * 5.4);
    let low = p - Y * depth;
    let size = d.abs() * 5.17 + side.abs() * 3.26;
    slab(b, low, size.x, size.z, 0.62, Mat::Wood);
    b.leg(Move::Walk, low - d * 4.39, low + d * 4.39);
    for k in [-1., 1.] {
        ladder(b, p + d * 4.74 * k, -d * k, depth, 1.94);
        let base = p + side * (5.49 * k);
        let heel = base.with_y(-14.);
        girder(b, heel, base + Y * 10.52, 0.54, 0.51, Mat::Trim, IRON);
        girder(
            b,
            base + Y * 4.36,
            top + side * k * 0.76,
            0.239,
            0.318,
            Mat::Trim,
            COPPER,
        );
        girder(
            b,
            base - Y * (depth + 4.),
            low + side * k * 0.238 - Y * 0.787,
            0.261,
            0.29,
            Mat::Wood,
            WHITE,
        );
        lamp_housing(b, base + Y * 4.12 - side * k * 0.79, false);
        tube(
            b,
            base.with_y(low.y - 0.5),
            low - Y * 0.52,
            0.35,
            Mat::Wood,
            WHITE,
        );
        for y in [-depth - 0.96, 2.51, 7.27, 9.91] {
            let a = base + Y * y;
            painted(b, Mat::Gold, a, vec3(0.57, 0.143, 0.59), WHITE, 0.052);
        }
        for j in [-1., 1.] {
            let q = base + d * j * 6.8;
            girder(
                b,
                base + Y * 8.3,
                q - Y * 1.43,
                0.216,
                0.237,
                Mat::Trim,
                IRON,
            );
            girder(
                b,
                base - Y * 0.86,
                q - Y * 1.07,
                0.316,
                0.237,
                Mat::Wood,
                WHITE,
            );
        }
    }
    girder(
        b,
        top - side * 6.5,
        top + side * 6.5,
        0.47,
        0.41,
        Mat::Trim,
        RED,
    );
    let mut gear = Buf {
        tint: HONEY,
        ..Default::default()
    };
    ring(&mut gear, top, d, 0.862, 0.158, 28);
    gear.tube(&[top - d * 0.63, top + d * 0.63], 0.47, 0.47, 12);
    cast(b, Mat::Gold, top, &gear);
}

pub(super) fn skips(b: &mut Builder, start: Vec3, n: i32, low: f32, step: f32) {
    let length = n as f32 * step + (n - 1) as f32 * 3.06;
    let end = start + Z * length;
    let trough = start.lerp(end, 0.5) - Y * low;
    let r = length * 0.5;
    slab(b, trough, 3.63, r + 0.139, 0.736, Mat::StoneDeep);
    b.leg(Move::Walk, trough - Z * (r - 0.71), trough + Z * (r - 0.71));
    ladder(b, start + Z * 0.199, Z, low, 2.14);
    ladder(b, end - Z * 0.199, -Z, low, 2.14);
    for s in [-1., 1.] {
        let a = trough + X * 3.39 * s;
        girder(b, a - Z * r, a + Z * r, 0.199, 0.192, Mat::Wood, WHITE);
        for k in [-1., 1.] {
            let p = a + Z * k * (r - 1.);
            tube(b, p.with_y(-15.), p, 0.43, Mat::Wood, WHITE);
        }
    }
    for i in 0..n - 1 {
        let a = start + Z * (i as f32 * (step + 3.06));
        let x = if i % 2 == 1 { -0.62 } else { 0.61 };
        let p = a + Z * (step + 1.53) + X * x;
        let dye = if i % 2 == 0 { RED } else { TARNISH };
        slab(b, p, 1.981, 1.53, 0.464, Mat::Wood);
        solid(b, Mat::Trim, p - Y * 1.09, vec3(1.831, 0.693, 1.384), dye);
        for s in [-1., 1.] {
            let q = p + Z * s * 1.42;
            painted(
                b,
                Mat::Gold,
                q - Y * 0.047,
                vec3(1.86, 0.073, 0.163),
                WHITE,
                0.029,
            );
            for j in -1..=1 {
                let point = p + X * s * 1.867 + Z * (j as f32 * 1.28) - Y * 1.06;
                painted(b, Mat::Trim, point, vec3(0.071, 0.727, 0.087), WHITE, 0.038);
            }
            let at = p + X * (3.013 * s - x);
            let stem = at - Z * 0.142;
            tube(
                b,
                stem.with_y(-14.),
                stem + Y * 1.39,
                0.263,
                Mat::Trim,
                IRON,
            );
            lamp_housing(b, stem + Y * 1.82, true);
            girder(
                b,
                stem + Y * 0.71,
                p + X * s * 1.86 - Y * 1.43,
                0.091,
                0.092,
                Mat::Gold,
                WHITE,
            );
        }
        girder(
            b,
            p - X * 3.11 - Y * 1.936,
            p + X * 3.11 - Y * 1.936,
            0.172,
            0.21,
            Mat::Trim,
            IRON,
        );
    }
    for i in 0..n {
        let a = start + Z * (i as f32 * (step + 3.06));
        b.leg(Move::Jump, a - Z * 0.095, a + Z * (step + 0.095));
    }
}

fn survey(b: &mut Builder) {
    let hopper = D + Z * 8.54;
    for s in [-1., 1.] {
        let j = hopper + X * s * 3.02;
        solid(b, Mat::Wood, j + Y * 2.86, vec3(0.45, 3.02, 2.97), WHITE);
        girder(
            b,
            j + Y * 0.3 - Z * 2.62,
            j + Y * 4.03 + Z * 2.62,
            0.27,
            0.31,
            Mat::Trim,
            IRON,
        );
        lamp_housing(b, j + Y * 2.01 - Z * 3.38, true);
    }
    solid(
        b,
        Mat::Wood,
        hopper + Y * 2.2,
        vec3(2.607, 0.993, 1.28),
        WHITE,
    );
    for t in [-1., 1.] {
        let q = hopper + Z * 1.293 * t + Y * 1.48;
        painted(b, Mat::Trim, q, vec3(2.565, 0.174, 0.09), HONEY, 0.033);
        girder(
            b,
            q - X * 2.43 + Y * 0.49,
            q + X * 2.43 + Y * 1.18,
            0.137,
            0.128,
            Mat::Wood,
            WHITE,
        );
    }
    let mut g = Buf {
        tint: RED,
        ..Default::default()
    };
    g.lathe(
        Frame3::yaw(hopper, PI * 0.25),
        &[
            (1.36, 2.48),
            (5.9, 6.66),
            (5.93, 7.01),
            (5.55, 7.09),
            (1.28, 3.02),
            (0., 3.11),
        ],
        4,
        false,
    );
    cast(b, Mat::Trim, hopper, &g);
    b.item(Pickup::Secret, D + Z * 11.62 + Y * 0.57);
    let ledge = F + X * 19.53;
    slab(b, ledge, 3.41, 3.86, 0.932, Mat::Stone);
    strata::bench(b, ledge, 3.39, 3.82);
    b.leg(Move::Jump, F + X * 12.94, ledge - X * 3.36);
    b.item(Pickup::Secret, ledge + Y * 0.61);
    for s in [-1., 1.] {
        strata::geode(b, ledge + Z * 2.76 * s, 1.36, 80 + s as i32, true);
    }
    let base = F + X * 14.56 - Y * 5.79;
    slab(b, base, 1.72, 3.99, 0.781, Mat::Wood);
    ladder(b, F + X * 13.111, X, 5.79, 1.89);
    cradle(b, base, X, 6.53);
}

pub(super) fn build(b: &mut Builder) {
    survey(b);
    gate(b, D + X * 13., D + X * 24., 5.87, Ratchet);
    pier(b, D + X * 24., D + X * 27., 5.83, None);
    derrick(b, D + X * 32., X, 5.95);
    pier(b, D + X * 37., M - X * 13., 5.46, None);
    cradle(b, D + X * 43., X, 5.46);

    gate(b, F + Z * 13., F + Z * 25., 6., LoadAshore);
    pier(b, F + Z * 25., G - Z * 13., 6.14, None);
    cradle(b, F + Z * 38., Z, 6.14);

    let p = G - X * 8.;
    gate(b, p + Z * 13., p + Z * 24., 5.19, JawLift);
    let mid = p + vec3(0., 11., 38.);
    stair(b, p + Z * 24., mid - Z * 2.48, 5.19, Mat::Wood);
    slab(b, mid, 3.051, 2.48, 0.83, Mat::Trim);
    strata::bench(b, mid, 3.15, 2.6);
    stair(b, mid + Z * 2.48, O - X * 8. - Z * 13., 5.27, Mat::Wood);
    let foot = O + X * 7.;
    gate(b, foot + Z * 13., foot + Z * 24., 5.71, SafetyCatch);
    // Split the grade between both heads so the lowest step remains
    // a full tread. Keep the ladder dismounts level on both banks.
    let end = foot + Z * 28.25 + Y * 2.66;
    stair(b, foot + Z * 24., end - Z * 0.923, 5.72, Mat::Stone);
    pier(b, end - Z * 0.923, end, 5.72, None);
    skips(b, end, 3, 6.33, 3.166);
    let lip = end + Z * (3. * 3.166 + 6.12);
    pier(b, lip, lip + Z * 0.914, 5.72, None);
    stair(b, lip + Z * 0.914, H + X * 7. - Z * 13., 5.72, Mat::Stone);
    cradle(b, lip + Z * 0.33, Z, 5.72);
    let center = H + Z * 24.;
    pier(b, H + Z * 13., center - Z * 5., 5.82, None);
    derrick(b, center, Z, 5.2);
    pier(b, center + Z * 5., center + Z * 8.76, 5.86, None);
}
