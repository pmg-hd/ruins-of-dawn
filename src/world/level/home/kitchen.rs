//! The kitchen: counters under two windows, a range with a copper hood, a dresser with the good plates and a table laid for breakfast.
use super::*;
use crate::world::level::cloth::Dye;
use annexe::*;
use furniture::*;

/// Where she stands at the sink.
pub(crate) const SINK_SIDE: Vec3 = vec3(20.95, 0., 11.9);
/// Middle of the range along the east wall, next to the counter in the north.
const RANGE_Z: f32 = 14.27;
/// Beaten copper, without the verdigris of old bronze.
const SHEET: Vec3 = vec3(COPPER.x, COPPER.y * 0.86, COPPER.z * 0.57);
const TOP: f32 = 0.92;
const FRONT: Vec3 = SAGE;
const TABLE: Vec3 = vec3(19.0, 0., 11.65);

/// Cupboards from `-w` to `w` with a stone top: `plan` says what each part of them is, as many as wanted. The stone and the cupboard
/// below it leave the middle free for a trough that is `2 * gap` wide.
fn counter(b: &mut Builder, at: Vec3, yaw: f32, w: f32, plan: &[u8], gap: f32) {
    let mut s = spot(b, at, yaw);
    let d = 0.29;
    s.bx(Mat::Wood, vec3(0., 0.05, -0.03), vec3(w - 0.004, 0.05, d - 0.04), INK * 1.4, 0.);
    if gap == 0. {
        s.bx(Mat::Wood, vec3(0., 0.48, -0.01), vec3(w, 0.39, d - 0.02), FRONT * 0.86, 0.004);
        s.bx(Mat::Marble, vec3(0., TOP - 0.022, 0.008), vec3(w + 0.004, 0.024, d + 0.018), LIME, 0.012);
    } else {
        for x in [-1., 1.] {
            s.bx(Mat::Wood, vec3(x * (gap + w) * 0.5, 0.48, -0.01), vec3((w - gap) * 0.5, 0.39, d - 0.02), FRONT * 0.86, 0.004);
            s.bx(Mat::Marble, vec3(x * (gap + w + 0.004) * 0.5, TOP - 0.022, 0.008), vec3((w + 0.004 - gap) * 0.5, 0.024, d + 0.018), LIME, 0.012);
        }
        s.bx(Mat::Wood, vec3(0., 0.41, -0.01), vec3(gap, 0.32, d - 0.02), FRONT * 0.86, 0.);
        s.bx(Mat::Marble, vec3(0., TOP - 0.022, -0.21), vec3(gap, 0.024, 0.09), LIME, 0.);
    }
    let each = 2. * w / plan.len() as f32;
    for (k, kind) in plan.iter().enumerate() {
        let x = each * (k as f32 + 0.5) - w;
        let knob = |s: &mut Spot, x: f32, y: f32| {
            s.turned(Mat::Gold, vec3(x, y, d + 0.016), Quat::from_rotation_x(FRAC_PI_2), &[(0.006, 0.), (0.007, 0.012), (0.016, 0.02), (0.013, 0.03), (0., 0.033)], 9, BRASS);
        };
        let front = |s: &mut Spot, y: f32, h: f32| {
            s.bx(Mat::Wood, vec3(x, y, d - 0.005), vec3(each * 0.5 - 0.008, h, 0.014), FRONT, 0.006);
            s.bx(Mat::Wood, vec3(x, y, d + 0.005), vec3(each * 0.5 - 0.06, (h - 0.05).max(0.015), 0.012), FRONT * 1.08, 0.006);
        };
        match kind {
            // Three drawers.
            0 => {
                for (y, h) in [(0.2, 0.1), (0.43, 0.115), (0.69, 0.13)] {
                    front(&mut s, y, h);
                    knob(&mut s, x, y + 0.02);
                }
            }
            // A door below a drawer.
            1 => {
                front(&mut s, 0.37, 0.265);
                front(&mut s, 0.75, 0.095);
                knob(&mut s, x - each * 0.5 + 0.07, 0.56);
                knob(&mut s, x, 0.75);
            }
            // Linen on a rod hides the rest.
            _ => {
                s.rod(Mat::Gold, vec3(x - each * 0.5 + 0.02, 0.83, d + 0.012), vec3(x + each * 0.5 - 0.02, 0.83, d + 0.012), 0.007, BRASS);
                s.with_surface(Mat::Cloth, LINEN, 36, 3, |u, v| vec3(x + (u - 0.5) * (each - 0.03), 0.12 + 0.71 * v, d + 0.012 + 0.012 * (u * 55.).sin()));
            }
        }
    }
    s.hull(vec3(0., TOP * 0.5, 0.), vec3(w, TOP * 0.5, d + 0.01));
}

/// A tap on a stand with two cross handles. The water leaves it `reach` in front of `at`, a little below 0.7 of `tall`.
pub(super) fn tap(s: &mut Spot, at: Vec3, tall: f32, reach: f32) {
    s.lathe(Mat::Gold, at, &[(0.032, 0.), (0.03, 0.012), (0.016, 0.02), (0.015, tall * 0.7)], 12, BRASS);
    let arc: Vec<Vec3> = (0..=10).map(|k| PI * k as f32 / 10.).map(|a| at + vec3(0., tall * 0.7 + reach * 0.5 * a.sin(), reach * 0.5 * (1. - a.cos()))).collect();
    s.line(Mat::Gold, &arc, 0.013, 0.012, BRASS, 9);
    s.line(Mat::Gold, &[at + vec3(0., tall * 0.7, reach), at + vec3(0., tall * 0.7 - 0.03, reach)], 0.015, 0.015, BRASS, 9);
    for x in [-1., 1.] {
        let p = at + X * (x * 0.085);
        s.lathe(Mat::Gold, p, &[(0.022, 0.), (0.012, 0.014), (0.011, 0.05), (0.016, 0.055), (0., 0.06)], 10, BRASS);
        for d in [X, Z] {
            s.line(Mat::Gold, &[p + Y * 0.066 - d * 0.03, p + Y * 0.066 + d * 0.03], 0.0065, 0.0065, BRASS, 7);
        }
        s.lathe(Mat::Marble, p + Y * 0.066, &[(0.011, 0.), (0.009, 0.01), (0., 0.011)], 9, if x < 0. { BLUE } else { RED });
    }
}

/// Stream of water from a tap, for `House::put`.
pub(super) fn stream(len: f32, r: f32) -> Model {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Trim, vec3(0.78, 0.94, 0.98));
    let line: Vec<Vec3> = (0..=6).map(|k| -Y * len * k as f32 / 6.).collect();
    g.tube(&line, r, r * 0.72, 7);
    for (w, y) in [(3.4, 0.003), (2.1, 0.006)] {
        ring(part(&mut m, Mat::Trim, CREAM), -Y * (len - y), Y, r * w, r * 0.28, 14);
    }
    m
}

fn stove(b: &mut Builder) {
    let mut s = spot(b, vec3(IN[1] - 0.32, 0., RANGE_Z), -FRAC_PI_2);
    let iron = vec3(0.17, 0.25, 0.27);
    s.bx(Mat::Trim, vec3(0., 0.48, 0.), vec3(0.42, 0.4, 0.3), iron, 0.016);
    for x in [-0.36, 0.36] {
        for z in [-0.22, 0.24] {
            s.lathe(Mat::Trim, vec3(x, 0., z), &[(0., 0.), (0.035, 0.), (0.025, 0.05), (0.03, 0.1)], 8, INK);
        }
    }
    s.bx(Mat::Trim, vec3(0., 0.9, 0.005), vec3(0.435, 0.022, 0.32), INK * 1.3, 0.01);
    s.bx(Mat::Gold, vec3(0., 0.868, 0.325), vec3(0.43, 0.008, 0.005), BRASS, 0.003);
    for (x, y, w, h) in [(-0.2, 0.6, 0.18, 0.13), (-0.2, 0.28, 0.18, 0.13), (0.2, 0.44, 0.17, 0.29)] {
        s.bx(Mat::Trim, vec3(x, y, 0.305), vec3(w, h, 0.016), iron * 1.25, 0.01);
        s.bx(Mat::Gold, vec3(x, y + h - 0.045, 0.335), vec3(w * 0.5, 0.008, 0.008), BRASS, 0.005);
        s.disc(Mat::Gold, vec3(x, y - 0.02, 0.3225), Z, 0.035, BRASS);
    }
    s.rod(Mat::Gold, vec3(-0.38, 0.8, 0.375), vec3(0.38, 0.8, 0.375), 0.011, BRASS);
    for x in [-0.34, 0.34] {
        s.rod(Mat::Gold, vec3(x, 0.8, 0.31), vec3(x, 0.8, 0.375), 0.009, BRASS);
    }
    hung_towel(&mut s, vec3(0.14, 0.8, 0.375), 0.24, 0.42, CREAM, RED);
    for (x, z, r) in [(-0.2, 0.1, 0.105), (0.2, 0.1, 0.09), (-0.2, -0.16, 0.08), (0.2, -0.16, 0.09)] {
        s.lathe(Mat::Trim, vec3(x, 0.921, z), &[(r, 0.), (r - 0.008, 0.008), (r - 0.02, 0.003), (0.02, 0.003), (0., 0.009)], 18, INK);
    }
    // A kettle and a pot with a lid and its spoon.
    let p = vec3(-0.2, 0.93, 0.1);
    s.lathe(Mat::Gold, p, &[(0., 0.), (0.085, 0.), (0.1, 0.03), (0.088, 0.09), (0.045, 0.125), (0.03, 0.13), (0.012, 0.145), (0., 0.155)], 18, COPPER);
    s.line(Mat::Gold, &[p + vec3(-0.08, 0.04, 0.02), p + vec3(-0.13, 0.08, 0.035), p + vec3(-0.155, 0.125, 0.04)], 0.019, 0.01, COPPER, 9);
    let arc: Vec<Vec3> = (0..=8).map(|k| PI * k as f32 / 8.).map(|a| p + vec3(0.075 * a.cos(), 0.1 + 0.1 * a.sin(), 0.)).collect();
    s.line(Mat::Wood, &arc, 0.008, 0.008, BARK, 7);
    let p = vec3(0.2, 0.93, -0.14);
    s.lathe(Mat::Trim, p, &[(0., 0.), (0.1, 0.), (0.112, 0.02), (0.112, 0.12), (0.118, 0.128), (0.06, 0.15), (0., 0.155)], 20, RED);
    s.lathe(Mat::Gold, p + Y * 0.15, &[(0.012, 0.), (0.02, 0.016), (0., 0.026)], 10, BRASS);
    for x in [-1., 1.] {
        s.line(Mat::Trim, &[p + vec3(x * 0.11, 0.1, -0.03), p + vec3(x * 0.145, 0.1, 0.), p + vec3(x * 0.11, 0.1, 0.03)], 0.009, 0.009, RED, 6);
    }
    s.hull(Y * 0.46, vec3(0.43, 0.46, 0.32));
    // Hood of beaten copper on a wooden shelf, and glazed tiles behind.
    for i in 0..7 {
        for j in 0..5 {
            let c = vec3(-0.45 + 0.15 * i as f32, 0.995 + 0.15 * j as f32, -0.3);
            s.bx(Mat::Marble, c, vec3(0.0725, 0.0725, 0.012), if (i + j) % 2 == 0 { CREAM } else { TEAL }, 0.004);
            if (i + j) % 2 == 0 {
                s.disc(Mat::Marble, c + Z * 0.014, Z, 0.03, SAFFRON);
            }
        }
    }
    s.with_surface(Mat::Ware, SHEET, 32, 8, |u, v| {
        let a = u * TAU;
        let t = (1. - v).powf(1.9);
        let k = (a.sin().abs().powf(6.) + a.cos().abs().powf(6.)).powf(1. / 6.);
        vec3(a.sin() / k * (0.17 + 0.31 * t), 1.95 + 0.62 * v, a.cos() / k * (0.13 + 0.17 * t) - 0.19 + 0.17 * t)
    });
    s.bx(Mat::Ware, vec3(0., 1.93, -0.02), vec3(0.49, 0.035, 0.31), SHEET * 0.9, 0.01);
    s.bx(Mat::Ware, vec3(0., 3.33, -0.2), vec3(0.165, 0.78, 0.125), SHEET, 0.02);
    for y in [2.585, 3.3, 4.02] {
        s.bx(Mat::Gold, vec3(0., y, -0.19), vec3(0.178, 0.018, 0.138), BRASS, 0.006);
    }
    for k in 0..9 {
        s.turned(Mat::Gold, vec3(-0.44 + 0.11 * k as f32, 1.93, 0.292), Quat::from_rotation_x(FRAC_PI_2), &[(0.01, 0.), (0., 0.008)], 7, BRASS);
    }
    s.hull(vec3(0., 2.2, -0.05), vec3(0.45, 0.3, 0.27));
}

fn sink(b: &mut Builder, h: &mut House) {
    let mut s = spot(b, vec3(IN[1] - 0.3, TOP, SINK.at), -FRAC_PI_2);
    // Stoneware trough with an apron that stands out of the cupboards.
    let (w, d, e) = (0.4, 0.23, 0.045);
    let c = vec3(0., -0.085, 0.085);
    for x in [-1., 1.] {
        s.bx(Mat::Marble, c + X * (x * (w - e * 0.5)), vec3(e * 0.5 + 0.004, 0.115, d), CREAM, 0.014);
    }
    for z in [-1., 1.] {
        s.bx(Mat::Marble, c + Z * (z * (d - e * 0.5)), vec3(w, 0.115, e * 0.5 + 0.004), CREAM, 0.014);
    }
    s.bx(Mat::Marble, c - Y * 0.075, vec3(w - 0.03, 0.02, d - 0.03), CREAM * 0.86, 0.);
    s.disc(Mat::Gold, c - Y * 0.053, Y, 0.03, BRASS);
    tap(&mut s, vec3(0., 0., -0.2), 0.27, 0.22);
    let mouth = s.p(vec3(0., 0.27 * 0.7 - 0.03, 0.02));
    h.put(b, stream(0.27 * 0.7 - 0.03 + 0.14, 0.011), mouth, Motion::Tap(0));
    let mut s = spot(b, vec3(IN[1] - 0.3, TOP, SINK.at), -FRAC_PI_2);
    // Brush, soap, and plates that dry in a rack.
    s.bx(Mat::Wood, vec3(0.49, 0.03, -0.14), vec3(0.03, 0.03, 0.05), OAK, 0.01);
    s.soft(vec3(-0.49, 0.02, -0.1), vec3(0.04, 0.018, 0.027), Quat::IDENTITY, MINT, 3.5);
    for k in 0..4 {
        let x = -0.68 - 0.055 * k as f32;
        let rot = Quat::from_rotation_z(-FRAC_PI_2 + 0.12);
        s.turned(Mat::Marble, vec3(x, 0.125, -0.04), rot, &[(0., 0.), (0.06, 0.), (0.105, 0.012), (0.1, 0.018), (0.06, 0.008), (0., 0.008)], 20, if k % 2 == 0 { CREAM } else { MINT });
    }
    for z in [-0.11, 0.03] {
        s.rod(Mat::Wood, vec3(-0.94, 0.03, z), vec3(-0.64, 0.03, z), 0.009, OAK);
        for k in 0..6 {
            s.rod(Mat::Wood, vec3(-0.92 + 0.055 * k as f32, 0.03, z), vec3(-0.92 + 0.055 * k as f32, 0.12, z), 0.005, OAK);
        }
    }
    for (x, k, size) in [(0.74, 2, 0.5), (0.94, 1, 0.3)] {
        plant(s.b, s.f.p(vec3(x, 0., -0.15)), size, k, [CLAY, TEAL][k % 2], 60 + k as i32);
    }
}

fn dresser(b: &mut Builder) {
    let at = vec3(21.12, 0., IN[2] + 0.24);
    drawers(b, at, 0., vec3(0.8, 0.46, 0.23), 2, 3, TEAL, TEAL * 1.12);
    let mut s = spot(b, at + Y * 0.92, 0.);
    for x in [-1., 1.] {
        s.bx(Mat::Wood, vec3(x * 0.765, 0.6, -0.08), vec3(0.02, 0.6, 0.14), TEAL, 0.008);
    }
    s.bx(Mat::Wood, vec3(0., 0.6, -0.215), vec3(0.76, 0.6, 0.008), TEAL * 1.25, 0.);
    s.bx(Mat::Wood, vec3(0., 1.23, -0.07), vec3(0.84, 0.035, 0.18), TEAL, 0.014);
    s.bx(Mat::Wood, vec3(0., 1.18, -0.07), vec3(0.8, 0.02, 0.155), SAFFRON * 0.9, 0.006);
    for (k, y) in [0.38, 0.78].into_iter().enumerate() {
        s.bx(Mat::Wood, vec3(0., y, -0.1), vec3(0.75, 0.012, 0.11), TEAL, 0.004);
        for i in 0..5 {
            let x = -0.58 + 0.29 * i as f32;
            let c = [[CREAM, CLAY], [MINT, CREAM], [CREAM, BLUE]][(i + k) % 3];
            let rot = Quat::from_rotation_x(FRAC_PI_2 - 0.16);
            s.turned(Mat::Marble, vec3(x, y + 0.13, -0.18), rot, &[(0., 0.), (0.07, 0.), (0.115, 0.016), (0.112, 0.02), (0.07, 0.008), (0., 0.008)], 20, c[0]);
            s.turned(Mat::Marble, vec3(x, y + 0.13, -0.1785), rot, &[(0.11, 0.02), (0.09, 0.0135)], 20, c[1]);
            s.turned(Mat::Marble, vec3(x, y + 0.13, -0.178), rot, &[(0.035, 0.0085), (0., 0.0085)], 14, c[1]);
        }
        for i in 0..5 {
            // Cups hang from hooks below each shelf.
            mug(&mut s, vec3(-0.44 + 0.22 * i as f32, y - 0.115, -0.03), 0.9, [SAFFRON, CREAM, CLAY, SEA, CREAM][i]);
        }
    }
    bowl(&mut s, vec3(-0.45, 0., -0.02), 0.15, SAFFRON, CREAM);
    bottle(&mut s, vec3(0.2, 0., -0.06), 0.042, 0.27, SEA);
    bottle(&mut s, vec3(0.31, 0., -0.03), 0.036, 0.22, CLAY);
    s.lathe(Mat::Marble, vec3(0.56, 0., -0.02), &[(0., 0.), (0.07, 0.), (0.1, 0.05), (0.09, 0.14), (0.055, 0.19), (0.07, 0.23), (0.058, 0.23)], 18, CREAM);
    s.line(Mat::Marble, &[vec3(0.65, 0.17, -0.02), vec3(0.7, 0.15, -0.02), vec3(0.695, 0.07, -0.02), vec3(0.655, 0.05, -0.02)], 0.011, 0.011, CREAM, 7);
    s.hull(vec3(0., 0.62, -0.08), vec3(0.8, 0.62, 0.15));
}

fn table(b: &mut Builder, _h: &mut House) {
    let mut s = spot(b, TABLE, 0.);
    for x in [-0.37, 0.37] {
        for z in [-0.86, 0.86] {
            s.lathe(Mat::Wood, vec3(x, 0., z), &[(0., 0.), (0.03, 0.), (0.042, 0.05), (0.028, 0.1), (0.05, 0.42), (0.034, 0.52), (0.052, 0.56), (0.052, 0.7)], 12, LINEN);
        }
    }
    s.bx(Mat::Wood, Y * 0.66, vec3(0.38, 0.05, 0.86), LINEN, 0.01);
    for k in 0..4 {
        s.bx(Mat::Wood, vec3(-0.345 + 0.23 * k as f32, 0.735, 0.), vec3(0.1135, 0.024, 1.02), OAK * (0.95 + 0.05 * (k % 2) as f32), 0.008);
    }
    s.hull(Y * 0.68, vec3(0.46, 0.08, 1.02));
    s.bx(Mat::Cloth, Y * 0.7605, vec3(0.16, 0.003, 1.025), CLAY, 0.002);
    for z in [-0.9, -0.82, 0.82, 0.9] {
        s.bx(Mat::Cloth, vec3(0., 0.7625, z), vec3(0.158, 0.0022, 0.014), CREAM, 0.);
    }
    for z in [-1., 1.] {
        s.bx(Mat::Cloth, vec3(0., 0.69, z * 1.0265), vec3(0.16, 0.072, 0.003), CLAY, 0.002);
    }
    let y = 0.76;
    bowl(&mut s, vec3(0., y + 0.004, 0.06), 0.17, TEAL, CREAM);
    for (k, c) in [SAFFRON, RED, SAFFRON, CLAY, RED].into_iter().enumerate() {
        let d = yaw_dir(k as f32 * 1.26) * if k == 4 { 0. } else { 0.075 };
        s.lathe(Mat::Cloth, vec3(0., y + 0.05 + if k == 4 { 0.045 } else { 0. }, 0.06) + d, &[(0., 0.), (0.03, 0.01), (0.042, 0.038), (0.028, 0.07), (0.006, 0.072), (0., 0.066)], 12, c);
    }
    bouquet(&mut s, vec3(0., y + 0.004, 0.52), 1.05, MINT, [CREAM, SAFFRON, ROSE]);
    for (x, z, turn) in [(-0.3, -0.34, 0.), (0.3, 0.3, 1.), (-0.3, 0.4, 0.)] {
        plate(&mut s, vec3(x, y, z), 0.125, CREAM, [CLAY, SEA][turn as usize]);
        let out = if x < 0. { -1. } else { 1. };
        for (dz, len) in [(-0.155, 0.085), (0.155, 0.09)] {
            s.line(Mat::Silver, &[vec3(x - out * len, y + 0.005, z + dz), vec3(x + out * len, y + 0.006, z + dz)], 0.0035, 0.006, CREAM, 6);
        }
        mug(&mut s, vec3(x - out * 0.1, y, z + 0.2), x * 3., [SAFFRON, BLUE][turn as usize]);
    }
    // Bread on a board, and the letter she is reading.
    s.bx(Mat::Wood, vec3(0.02, y + 0.012, -0.34), vec3(0.11, 0.011, 0.18), NUT, 0.01);
    s.soft(vec3(0.02, y + 0.07, -0.29), vec3(0.065, 0.055, 0.115), Quat::from_rotation_y(0.2), vec3(0.87, 0.58, 0.32), 2.8);
    for k in 0..2 {
        s.soft(vec3(0.02, y + 0.03 + 0.012 * k as f32, -0.45 + 0.025 * k as f32), vec3(0.055, 0.045, 0.009), Quat::from_rotation_x(1.35), vec3(0.96, 0.82, 0.6), 4.);
    }
    s.tilt(Mat::Cloth, vec3(0.28, y + 0.003, -0.42), vec3(0.085, 0.0018, 0.12), Quat::from_rotation_y(0.25), CREAM, 0.);
    s.tilt(Mat::Cloth, vec3(0.3, y + 0.006, -0.2), vec3(0.07, 0.0018, 0.045), Quat::from_rotation_y(-0.3), ROSE, 0.);
    for (x, z, yaw) in [(-0.63, -0.38, FRAC_PI_2), (-0.66, 0.42, FRAC_PI_2 + 0.12), (0.65, 0.34, -FRAC_PI_2), (0.7, -0.45, -FRAC_PI_2 - 0.3)] {
        chair(b, TABLE + vec3(x, 0., z), yaw, [LINEN, SEA, LINEN, CLAY][((x + 1.) * 2. + z + 1.) as usize % 4], [CLAY, SAFFRON][(z > 0.) as usize]);
    }
    pendant(b, TABLE + Y * CEIL, 1.95, 0.27, SEA);
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    b.area = Area::Room(4);
    let n = IN[3];
    masonry::star_tiles(b, vec2(16.64, IN[2]), vec2(E - 0.25, n), 0., 0.46, [vec3(0.93, 0.87, 0.77), LINEN], CLAY, TEAL);
    painted(b, Mat::Gold, vec3(16.6, 0.004, (RAIL + n) * 0.5), vec3(0.035, 0.006, (n - RAIL) * 0.5), BRASS, 0.004);
    EAST.cornice(b, -1., CEIL, LINEN, CLAY);
    SOUTH.strip(b, -1., &SOUTH.free(0.1, 0.14).split_off(1), Mat::Wood, LINEN, (0.1, 0.1, 0.035));
    let x = IN[1] - 0.3;
    counter(b, vec3(x, 0., 9.72), -FRAC_PI_2, 0.75, &[1, 0], 0.);
    counter(b, vec3(x, 0., 11.9), -FRAC_PI_2, 1.43, &[1, 2, 2, 1], 0.38);
    counter(b, vec3(x, 0., 13.5845), -FRAC_PI_2, 0.246, &[1], 0.);
    counter(b, vec3((19.35 + IN[1]) * 0.5, 0., n - 0.3), PI, (IN[1] - 19.35) * 0.5, &[1, 0, 1, 1], 0.);
    stove(b);
    sink(b, h);
    dresser(b);
    table(b, h);
    // Tiles behind the counters.
    EAST.tiling(b, -1., (9.0, 15.3), (TOP, 1.5), 0.1, [CREAM, LINEN], Some(SEA));
    NORTH.tiling(b, -1., (19.3, 22.1), (TOP, 1.5), 0.1, [CREAM, LINEN], Some(SEA));
    // Pans and ladles on a rail, jars on shelves.
    let mut s = spot(b, vec3(IN[1], 0., 9.75), -FRAC_PI_2);
    s.rod(Mat::Gold, vec3(-0.66, 1.84, 0.07), vec3(0.66, 1.84, 0.07), 0.01, BRASS);
    for x in [-0.6, 0.6] {
        s.rod(Mat::Gold, vec3(x, 1.84, 0.), vec3(x, 1.84, 0.07), 0.009, BRASS);
    }
    for (k, r) in [0.14, 0.115, 0.095, 0.075].into_iter().enumerate() {
        let x = -0.5 + 0.29 * k as f32;
        let p = vec3(x, 1.56 - r * 0.4, 0.05);
        s.turned(Mat::Gold, p, Quat::from_rotation_x(FRAC_PI_2), &[(0., 0.), (r * 0.95, 0.), (r, 0.01), (r, 0.045), (r * 0.96, 0.045), (r * 0.92, 0.012), (0., 0.01)], 22, COPPER);
        s.line(Mat::Trim, &[p + Y * r * 0.95, vec3(x, 1.8, 0.05), vec3(x, 1.845, 0.06)], 0.009, 0.007, INK, 6);
    }
    shelf(&mut s, vec3(0., 2.12, 0.13), vec2(0.7, 0.13), OAK);
    for k in 0..6 {
        let x = -0.58 + 0.215 * k as f32;
        let c = [CREAM, SEA, CLAY, LINEN, SAFFRON, MINT][k];
        s.lathe(Mat::Marble, vec3(x, 2.138, 0.13), &[(0., 0.), (0.06, 0.), (0.068, 0.02), (0.068, 0.13), (0.055, 0.15)], 14, c);
        s.lathe(Mat::Wood, vec3(x, 2.285, 0.13), &[(0.06, 0.), (0.06, 0.016), (0.012, 0.018), (0.016, 0.036), (0., 0.042)], 12, OAK);
    }
    let mut s = spot(b, vec3(21.75, 0., n), PI);
    shelf(&mut s, vec3(0., 1.72, 0.12), vec2(0.28, 0.12), OAK);
    for (k, c) in [RED, CREAM, SEA].into_iter().enumerate() {
        bottle(&mut s, vec3(-0.17 + 0.16 * k as f32, 1.738, 0.11), 0.04, 0.24 - 0.03 * k as f32, c);
    }
    // A board, a basket of eggs and a block of knives on the north counter.
    let mut s = spot(b, vec3(20., TOP, n - 0.3), PI);
    s.tilt(Mat::Wood, vec3(0.5, 0.17, -0.24), vec3(0.14, 0.17, 0.012), Quat::from_rotation_x(-0.16), NUT, 0.012);
    basket(&mut s, vec3(-0.15, 0., -0.05), 0.13, 0.09, vec3(0.82, 0.64, 0.4));
    for k in 0..7 {
        let d = yaw_dir(k as f32 * 2.4) * (0.022 * k as f32).sqrt() * 0.25;
        s.soft(vec3(-0.15, 0.055, -0.05) + d, vec3(0.024, 0.031, 0.024), Quat::from_rotation_z(0.4 * k as f32), [LINEN, vec3(0.9, 0.74, 0.6)][k % 2], 2.1);
    }
    s.lathe(Mat::Marble, vec3(-1.5, 0., -0.08), &[(0., 0.), (0.07, 0.), (0.075, 0.18), (0.06, 0.18)], 14, CLAY);
    for k in 0..5 {
        let d = yaw_dir(k as f32 * 1.3) * 0.035;
        s.line(Mat::Wood, &[vec3(-1.5, 0.1, -0.08) + d * 0.5, vec3(-1.5, 0.33, -0.08) + d * 1.6], 0.006, 0.014, [OAK, NUT][k % 2], 6);
    }
    for (x, k) in [(-0.4, 0), (-0.58, 1), (-0.74, 2)] {
        plant(s.b, s.f.p(vec3(x, HERBS.sill + 0.015 - TOP, -0.33)), 0.42, k % 2, [CLAY, CREAM, SEA][k], 70 + k as i32);
    }
    // Herbs and garlic dry on the beam.
    let mut s = spot(b, vec3(16.58, 3.72, 12.), FRAC_PI_2);
    for k in 0..7 {
        let x = -1.5 + 0.5 * k as f32;
        s.rod(Mat::Cloth, vec3(x, 0.08, 0.02), vec3(x, -0.1, 0.05), 0.004, LINEN);
        if k % 3 == 1 {
            for i in 0..5 {
                s.lathe(Mat::Cloth, vec3(x + 0.02 * if i % 2 == 0 { 1. } else { -1. }, -0.17 - 0.06 * i as f32, 0.055), &[(0., 0.), (0.03, 0.01), (0.034, 0.03), (0.01, 0.055), (0., 0.06)], 9, CREAM);
            }
        } else {
            for i in 0..12 {
                let d = yaw_dir(i as f32 * 2.4) * (0.02 + 0.055 * (i % 4) as f32 / 4.);
                s.line(Mat::Cloth, &[vec3(x, -0.1, 0.05), vec3(x, -0.24, 0.05) + d * 0.7, vec3(x, -0.34 - 0.02 * (i % 3) as f32, 0.05) + d], 0.004, 0.012, [SAGE, SEA, vec3(0.62, 0.5, 0.72)][(k + i / 6) % 3] * 0.9, 4);
            }
        }
    }
    // Crate of apples by the garden door.
    let mut s = spot(b, vec3(16.95, 0., 14.95), 0.1);
    for y in [0.06, 0.15, 0.24] {
        for (p, e) in [(vec3(0., y, 0.15), vec3(0.22, 0.036, 0.009)), (vec3(0., y, -0.15), vec3(0.22, 0.036, 0.009)), (vec3(0.22, y, 0.), vec3(0.009, 0.036, 0.15)), (vec3(-0.22, y, 0.), vec3(0.009, 0.036, 0.15))] {
            s.bx(Mat::Wood, p, e, OAK, 0.003);
        }
    }
    for k in 0..14 {
        let (i, j) = (k % 5, k / 5);
        s.lathe(Mat::Cloth, vec3(-0.16 + 0.08 * i as f32, 0.19, -0.09 + 0.09 * j as f32), &[(0., 0.), (0.028, 0.008), (0.04, 0.036), (0.028, 0.066), (0.006, 0.068), (0., 0.062)], 10, [RED, SAFFRON, CLAY][(i * 2 + j) % 3]);
    }
    s.hull(Y * 0.14, vec3(0.22, 0.14, 0.15));
    curtains(b, vec3(GARDEN_DOOR.at, 3.2, n - 0.17), -Z, 0.98, 3.16, 0.3, Dye::Stripes(CREAM, SAFFRON, 9), 0.08);
    curtains(b, vec3(IN[1] - 0.17, 3.08, SINK.at), -X, 1.1, 1.62, 0.28, Dye::Stripes(CREAM, CLAY, 9), 0.08);
    picture(b, vec3(20.2, 2.6, IN[2]), Z, vec2(0.13, 0.17), 2, OAK);
}
