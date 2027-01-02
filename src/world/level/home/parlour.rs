//! The lobby with her outdoor things, and the parlour: seats around a fire, records, books and a guitar.
use super::*;
use crate::world::level::{build::Fire, cloth::Dye};
use annexe::*;
use furniture::*;

/// The lamp beside the sofa, the hearth and the gramophone, each where she stands to use it.
pub(crate) const LAMP: Vec3 = vec3(15.42, 0., 10.72);
pub(crate) const HEARTH: Vec3 = vec3(13.55, 0., 14.1);
pub(crate) const RECORDS: Vec3 = vec3(15.45, 0., 14.3);
const FIRE: f32 = 13.55;

fn lobby(b: &mut Builder) {
    masonry::star_tiles(b, vec2(8., 7.3), vec2(W - 0.255, LOBBY[1] - 0.2), 0., 0.42, [CREAM, LINEN], SEA, TEAL);
    for (w, side, high) in [(LIBRARY_NORTH, 1., 1.15), (LOBBY_NORTH, -1., 0.92)] {
        w.panelling(b, side, high, TEAL, TEAL * 1.15);
    }
    // Coats on a rail with a shelf for hats.
    let mut s = spot(b, vec3(9.6, 0., LOBBY[0]), 0.);
    s.bx(Mat::Wood, vec3(0., 1.72, 0.02), vec3(0.95, 0.06, 0.02), OAK, 0.01);
    shelf(&mut s, vec3(0., 1.98, 0.14), vec2(0.98, 0.14), OAK);
    for k in 0..6 {
        let x = -0.78 + 0.312 * k as f32;
        s.line(Mat::Gold, &[vec3(x, 1.74, 0.03), vec3(x, 1.71, 0.085), vec3(x, 1.74, 0.11), vec3(x, 1.775, 0.11)], 0.008, 0.008, BRASS, 6);
    }
    for (x, len, c, w) in [(-0.78, 1.02, CLAY, 0.18), (-0.156, 0.86, COVE, 0.17), (0.468, 0.72, SAFFRON, 0.15)] {
        coat(&mut s, x, len, c, w);
    }
    // A scarf, a straw hat, a coil of rope and her satchel.
    for (x, z, len) in [(0.118, 0.1, 0.72), (0.178, 0.135, 0.58)] {
        let fall = move |t: f32| vec3(x + 0.012 * (t * 7. + x * 30.).sin(), 1.765 - len * t, z + 0.014 * (t * 9.).sin() + 0.03 * t);
        s.with_surface(Mat::Cloth, MADDER_SCARF, 12, 16, move |u, v| {
            let a = u * TAU;
            fall(1. - v) + vec3(a.sin() * 0.042, 0., a.cos() * (0.014 + 0.006 * (a * 3.).sin()))
        });
        for (y, c) in [(0.86, CREAM), (0.92, CREAM)] {
            s.bx(Mat::Cloth, fall(y), vec3(0.0435, 0.008, 0.0185), c, 0.006);
        }
        for k in 0..7 {
            let p = fall(1.) + X * (0.0115 * (k as f32 - 3.));
            s.line(Mat::Cloth, &[p, p + vec3(0.003 * (k as f32 * 2.1).sin(), -0.055, 0.004)], 0.004, 0.0025, MADDER_SCARF * 0.92, 4);
        }
    }
    s.line(Mat::Cloth, &[vec3(0.118, 1.76, 0.1), vec3(0.145, 1.785, 0.115), vec3(0.178, 1.76, 0.135)], 0.026, 0.026, MADDER_SCARF, 8);
    s.lathe(Mat::Cloth, vec3(-0.6, 2., 0.15), &[(0.2, 0.), (0.205, 0.01), (0.1, 0.02), (0.095, 0.1), (0.05, 0.125), (0., 0.125)], 22, vec3(0.9, 0.75, 0.47));
    s.lathe(Mat::Cloth, vec3(-0.6, 2.02, 0.15), &[(0.101, 0.), (0.099, 0.028)], 22, RED);
    for k in 0..5 {
        let r = 0.11 + 0.009 * (k % 2) as f32;
        let ring: Vec<Vec3> = (0..=16).map(|i| i as f32 * TAU / 16.).map(|a| vec3(0.78 + r * a.sin(), 1.56 + r * 1.25 * a.cos(), 0.09 + 0.013 * k as f32)).collect();
        s.line(Mat::Cloth, &ring, 0.0085, 0.0085, vec3(0.74, 0.57, 0.36), 5);
    }
    basket(&mut s, vec3(0.55, 2., 0.14), 0.15, 0.16, OAK);
    for (x, yaw) in [(-0.62, 0.1), (-0.44, -0.06), (0.2, 0.15), (0.36, 0.02)] {
        boot(&mut s.on(vec3(x, 0., 0.18), yaw), if x < 0. { BARK } else { TEAL });
    }
    // Bench below the window, with baskets under its seat.
    let z = LOBBY[1] - 0.2 - 0.2;
    let mut s = spot(b, vec3(9.6, 0., z), PI);
    s.bx(Mat::Wood, Y * 0.44, vec3(0.72, 0.024, 0.19), OAK, 0.014);
    for x in [-0.64, 0., 0.64] {
        s.bx(Mat::Wood, vec3(x, 0.21, 0.), vec3(0.022, 0.21, 0.17), LINEN, 0.008);
    }
    s.soft(Y * 0.49, vec3(0.69, 0.035, 0.18), Quat::IDENTITY, TEAL, 7.);
    s.soft(vec3(0.5, 0.64, -0.06), vec3(0.17, 0.16, 0.06), Quat::from_rotation_x(-0.3), SAFFRON, 3.);
    for x in [-0.32, 0.32] {
        basket(&mut s, vec3(x, 0., 0.), 0.16, 0.26, vec3(0.8, 0.62, 0.4));
    }
    s.hull(Y * 0.25, vec3(0.72, 0.25, 0.19));
    rug(b, vec3(9.6, 0., 8.45), 0., vec2(0.92, 0.34), [CLAY, PLUM, SAFFRON, LINEN]);
    pendant(b, vec3(9.6, 4., 8.4), 1.15, 0.2, SEA);
    // Umbrellas in a stand by the door to the hall.
    let mut s = spot(b, vec3(8.5, 0., 9.35), 0.);
    s.lathe(Mat::Marble, Vec3::ZERO, &[(0., 0.), (0.09, 0.), (0.12, 0.1), (0.11, 0.42), (0.13, 0.5), (0.115, 0.5), (0.1, 0.4)], 16, MINT);
    for (d, c) in [(vec3(0.035, 0., 0.02), RED), (vec3(-0.03, 0., -0.03), COVE)] {
        s.line(Mat::Cloth, &[d + Y * 0.1, d * 1.6 + Y * 0.72], 0.014, 0.034, c, 8);
        s.line(Mat::Wood, &[d * 1.6 + Y * 0.72, d * 1.9 + Y * 0.86, d * 2.2 + vec3(0.02, 0.9, 0.), d * 2.2 + vec3(0.05, 0.88, 0.), d * 2.2 + vec3(0.055, 0.84, 0.)], 0.01, 0.01, BARK, 6);
    }
    s.hull(Y * 0.25, vec3(0.1, 0.25, 0.1));
    picture(b, vec3(W - 0.29, 1.72, 9.48), -X, vec2(0.1, 0.14), 1, OAK);
}
const MADDER_SCARF: Vec3 = vec3(0.80, 0.25, 0.22);

/// A coat by its loop on a hook of the rail: shoulders, sleeves, a collar, and folds that open towards the hem.
fn coat(s: &mut Spot, x: f32, len: f32, c: Vec3, w: f32) {
    let top = 1.7;
    // Half its width and how far it hangs from the wall, over the way down in metres.
    let wide = move |d: f32| {
        let t = (d / 0.12).min(1.);
        let (k, waist) = (d / len, 0.45);
        let body = if k < waist { 1. - 0.2 * ((k - 0.12 / len).max(0.) / (waist - 0.12 / len)) } else { 0.8 + 0.4 * (k - waist) / (1. - waist) };
        0.05 + (w * body - 0.05) * (t * (2. - t)).sqrt()
    };
    let out = move |d: f32| 0.12 + 0.07 * d / len;
    s.with_surface(Mat::Cloth, c, 36, 16, move |u, v| {
        let (a, d) = (u * TAU, (1. - v) * len);
        let fold = 1. + 0.35 * (d / len).powi(2) * (a * 6. + x * 9.).sin();
        vec3(x + a.sin() * wide(d) * (0.5 + 0.5 * fold), top - d, out(d) + a.cos() * (0.055 + 0.045 * d / len) * fold)
    });
    for e in [-1., 1.] {
        let arm = [vec3(x + e * (w - 0.035), top - 0.11, 0.13), vec3(x + e * (w + 0.008), top - 0.3, 0.155), vec3(x + e * (w + 0.012), top - 0.48, 0.18), vec3(x + e * w, top - 0.64, 0.195)];
        s.line(Mat::Cloth, &arm, 0.052, 0.04, c * 0.96, 11);
        // The round of the shoulder closes the sleeve.
        s.soft(arm[0] + vec3(-e * 0.012, -0.004, 0.), vec3(0.066, 0.052, 0.054), Quat::from_rotation_z(-e * 0.5), c * 0.96, 2.);
        s.line(Mat::Cloth, &[arm[3] + Y * 0.035, arm[3] - Y * 0.006], 0.044, 0.044, c * 0.82, 11);
        // Flap of a pocket.
        let d = len * 0.62;
        s.tilt(Mat::Cloth, vec3(x + e * w * 0.5, top - d, out(d) + 0.088), vec3(0.042, 0.02, 0.006), Quat::from_rotation_y(e * 0.3), c * 0.86, 0.006);
    }
    s.soft(vec3(x, top - 0.035, 0.14), vec3(0.085, 0.045, 0.06), Quat::from_rotation_x(0.25), c * 0.84, 2.6);
    // Overlap with its buttons.
    let front = move |d: f32| vec3(x + 0.012, top - d, out(d) + 0.058 + 0.05 * d / len);
    s.line(Mat::Cloth, &(0..=6).map(|k| front(0.09 + (len - 0.1) * k as f32 / 6.)).collect::<Vec<_>>(), 0.012, 0.014, c * 0.84, 7);
    for k in 0..4 {
        s.turned(Mat::Wood, front(0.17 + (len - 0.34) * k as f32 / 3.) + Z * 0.011, Quat::from_rotation_x(FRAC_PI_2), &[(0., 0.), (0.012, 0.), (0.011, 0.005), (0., 0.005)], 10, BARK);
    }
}

/// One boot of a pair, toe forward.
fn boot(s: &mut Spot, c: Vec3) {
    s.soft(vec3(0., 0.045, 0.05), vec3(0.046, 0.042, 0.125), Quat::IDENTITY, c, 3.2);
    s.lathe(Mat::Cloth, vec3(0., 0.05, -0.03), &[(0.045, 0.), (0.046, 0.12), (0.056, 0.27), (0.048, 0.27), (0.04, 0.14)], 12, c * 0.95);
    s.bx(Mat::Wood, vec3(0., 0.008, 0.05), vec3(0.045, 0.01, 0.125), INK, 0.006);
}

fn fireplace(b: &mut Builder, h: &mut House) {
    let n = IN[3];
    let mut s = spot(b, vec3(FIRE, 0., n), PI);
    // The breast: two piers, a lintel over the fire, and the flue that leans back above the shelf.
    for x in [-1., 1.] {
        s.bx(Mat::Ware, vec3(x * 0.66, 0.62, 0.19), vec3(0.2, 0.62, 0.2), LINEN, 0.01);
        s.bx(Mat::Marble, vec3(x * 0.66, 0.6, 0.395), vec3(0.13, 0.5, 0.03), LIME, 0.016);
        s.bx(Mat::Marble, vec3(x * 0.66, 0.07, 0.4), vec3(0.17, 0.09, 0.05), LIME, 0.016);
        s.hull(vec3(x * 0.66, 0.62, 0.2), vec3(0.2, 0.62, 0.22));
    }
    s.bx(Mat::Ware, vec3(0., 1.12, 0.19), vec3(0.86, 0.2, 0.2), LINEN, 0.01);
    s.bx(Mat::Marble, vec3(0., 1.1, 0.4), vec3(0.79, 0.11, 0.035), LIME, 0.016);
    s.bx(Mat::StoneDeep, vec3(0., 0.5, 0.03), vec3(0.48, 0.5, 0.03), INK * 1.3, 0.);
    s.bx(Mat::Marble, vec3(0., 0.02, 0.44), vec3(0.98, 0.032, 0.46), LIME * 0.94, 0.016);
    s.bx(Mat::Wood, vec3(0., 1.35, 0.25), vec3(1.0, 0.035, 0.29), WALNUT, 0.016);
    s.bx(Mat::Wood, vec3(0., 1.29, 0.22), vec3(0.93, 0.03, 0.24), WALNUT * 0.85, 0.014);
    s.hull(vec3(0., 1.2, 0.2), vec3(0.9, 0.18, 0.22));
    s.hull(vec3(0., 0.5, 0.06), vec3(0.5, 0.5, 0.08));
    let (w0, w1, y0, y1, d) = (0.7, 0.53, 1.38, 4.09, 0.34);
    s.patch(Mat::Ware, [vec3(-w0, y0, d), vec3(w0, y0, d), vec3(w1, y1, d), vec3(-w1, y1, d)], Z, LINEN);
    for x in [-1., 1.] {
        s.patch(Mat::Ware, [vec3(x * w0, y0, 0.), vec3(x * w0, y0, d), vec3(x * w1, y1, d), vec3(x * w1, y1, 0.)], vec3(x * 0.998, 0.063, 0.), LINEN);
    }
    s.hull(vec3(0., 2.75, 0.16), vec3(0.64, 1.35, 0.17));
    // Painted tiles around the fire.
    const SIDE: usize = 6;
    for k in 0..SIDE * 2 + 5 {
        // Up one side, across, and down the other.
        let (i, j) = match k {
            0..SIDE => (0, k),
            _ if k < SIDE + 5 => (k - SIDE + 1, SIDE - 1),
            _ => (SIDE, SIDE * 2 + 4 - k),
        };
        let (c, dark) = (vec3(-0.43 + 0.1433 * i as f32, 0.14 + 0.1433 * j as f32, 0.376), (i + j) % 2 == 0);
        s.bx(Mat::Marble, c, vec3(0.0685, 0.0685, 0.02), if dark { TEAL } else { CREAM }, 0.006);
        s.disc(Mat::Marble, c + Z * 0.0215, Z, 0.042, if dark { CREAM } else { SAFFRON });
        s.disc(Mat::Marble, c + Z * 0.023, Z, 0.018, if dark { RED } else { TEAL });
    }
    // Logs on iron dogs.
    for x in [-0.22, 0.22] {
        s.line(Mat::Trim, &[vec3(x, 0.09, 0.1), vec3(x, 0.09, 0.36), vec3(x, 0.26, 0.4)], 0.012, 0.012, INK, 6);
        s.lathe(Mat::Gold, vec3(x, 0.26, 0.4), &[(0.012, 0.), (0.026, 0.02), (0., 0.05)], 9, BRASS);
    }
    for (a, c, r) in [(vec3(-0.33, 0.15, 0.16), vec3(0.34, 0.14, 0.18), 0.052), (vec3(-0.3, 0.15, 0.29), vec3(0.3, 0.16, 0.27), 0.046), (vec3(-0.24, 0.25, 0.2), vec3(0.28, 0.23, 0.25), 0.043)] {
        s.rod(Mat::Wood, a, c, r, BARK);
        for (p, q) in [(a, c), (c, a)] {
            s.disc(Mat::Wood, p - (q - p).normalize() * 0.001, (p - q).normalize(), r, OAK);
        }
    }
    // On the shelf: a clock, candles, shells and a postcard.
    s.bx(Mat::Wood, vec3(0.06, 1.49, 0.24), vec3(0.085, 0.1, 0.05), WALNUT, 0.02);
    s.turned(Mat::Gold, vec3(0.06, 1.5, 0.292), Quat::from_rotation_x(FRAC_PI_2), &[(0.066, 0.), (0.062, 0.008), (0., 0.008)], 18, BRASS);
    s.disc(Mat::Marble, vec3(0.06, 1.5, 0.3015), Z, 0.054, CREAM);
    s.rod(Mat::Trim, vec3(0.06, 1.5, 0.304), vec3(0.06, 1.538, 0.304), 0.003, INK);
    s.rod(Mat::Trim, vec3(0.06, 1.5, 0.304), vec3(0.085, 1.488, 0.304), 0.0035, INK);
    for (x, t) in [(-0.78, 0.2), (-0.66, 0.14), (0.8, 0.17)] {
        candle(&mut s, vec3(x, 1.385, 0.26), t);
    }
    s.lathe(Mat::Marble, vec3(0.5, 1.385, 0.25), &[(0., 0.), (0.04, 0.), (0.062, 0.05), (0.03, 0.12), (0.042, 0.15), (0.034, 0.15)], 14, SEA);
    for k in 0..5 {
        let d = yaw_dir(k as f32 * 1.25);
        s.line(Mat::Cloth, &[vec3(0.5, 1.5, 0.25), vec3(0.5, 1.64, 0.25) + d * 0.03, vec3(0.5, 1.7 + 0.03 * k as f32, 0.25) + d * 0.075], 0.003, 0.011, [SAFFRON, CLAY][k % 2], 5);
    }
    s.tilt(Mat::Cloth, vec3(-0.36, 1.46, 0.17), vec3(0.1, 0.07, 0.003), Quat::from_rotation_x(-0.2), MINT, 0.);
    s.tilt(Mat::Cloth, vec3(-0.36, 1.45, 0.176), vec3(0.085, 0.03, 0.003), Quat::from_rotation_x(-0.2), SAFFRON, 0.);
    // Poker, shovel and a basket of wood.
    s.lathe(Mat::Trim, vec3(-0.94, 0.05, 0.3), &[(0., 0.), (0.1, 0.), (0.1, 0.02), (0.012, 0.03), (0.012, 0.62), (0., 0.64)], 12, INK);
    for (k, x) in [-0.985, -0.895].into_iter().enumerate() {
        s.rod(Mat::Trim, vec3(x, 0.1, 0.33), vec3(x, 0.66, 0.33), 0.007, INK);
        s.lathe(Mat::Gold, vec3(x, 0.66, 0.33), &[(0.01, 0.), (0.018, 0.02), (0., 0.045)], 8, BRASS);
        if k == 0 {
            s.bx(Mat::Trim, vec3(x, 0.13, 0.33), vec3(0.04, 0.06, 0.006), INK, 0.004);
        }
    }
    basket(&mut s, vec3(1.16, 0., 0.24), 0.2, 0.26, OAK);
    for k in 0..6 {
        let (x, y) = (1.08 + 0.08 * (k % 3) as f32, 0.2 + 0.075 * (k / 3) as f32);
        s.rod(Mat::Wood, vec3(x, y, 0.07), vec3(x + 0.01, y + 0.02, 0.42), 0.036, [BARK, NUT][k % 2]);
        s.disc(Mat::Wood, vec3(x + 0.01, y + 0.02, 0.421), Z, 0.035, OAK);
    }
    s.hull(vec3(1.16, 0.14, 0.24), vec3(0.16, 0.14, 0.16));
    picture(b, vec3(FIRE, 2.35, n - 0.345), -Z, vec2(0.4, 0.3), 1, BRASS * 0.8);
    for s in [-1., 1.] {
        sconce(b, vec3(FIRE + s * 0.86, 1.95, n), -Z);
    }
    h.hearth = Some(b.level.fires.len());
    for (x, size) in [(-0.14, 0.34), (0.13, 0.38)] {
        b.level.fires.push(Fire { pos: vec3(FIRE + x, 0.27, n - 0.24), size, color: vec3(1., 0.55, 0.2), light: 1.25 });
    }
}

/// Gramophone on a cabinet of records.
fn gramophone(b: &mut Builder, h: &mut House) {
    let at = vec3(RECORDS.x, 0., IN[3] - 0.22);
    let mut s = spot(b, at, PI);
    for x in [-1., 1.] {
        s.bx(Mat::Wood, vec3(x * 0.42, 0.33, 0.), vec3(0.018, 0.33, 0.19), WALNUT, 0.008);
    }
    for y in [0.06, 0.35, 0.655] {
        s.bx(Mat::Wood, Y * y, vec3(0.43, 0.014, 0.195), WALNUT * 1.1, 0.008);
    }
    s.bx(Mat::Wood, vec3(0., 0.35, -0.185), vec3(0.42, 0.3, 0.008), WALNUT * 0.8, 0.);
    for (y, n, k0) in [(0.075, 30, 0), (0.365, 24, 40)] {
        for k in 0..n {
            let c = SPINES[((k + k0) * 5 % 9) as usize];
            s.bx(Mat::Cloth, vec3(-0.385 + 0.0245 * k as f32, y + 0.125, 0.), vec3(0.0095, 0.125 - 0.004 * (k % 3) as f32, 0.15), c, 0.);
        }
    }
    s.hull(Y * 0.34, vec3(0.43, 0.34, 0.2));
    // The box, its crank and the horn.
    s.bx(Mat::Wood, vec3(0.02, 0.765, 0.), vec3(0.19, 0.095, 0.17), NUT, 0.016);
    s.bx(Mat::Wood, vec3(0.02, 0.69, 0.), vec3(0.205, 0.02, 0.185), WALNUT, 0.01);
    s.line(Mat::Gold, &[vec3(-0.17, 0.76, 0.03), vec3(-0.235, 0.76, 0.03), vec3(-0.24, 0.7, 0.03), vec3(-0.275, 0.7, 0.03)], 0.007, 0.007, BRASS, 6);
    s.lathe(Mat::Cloth, vec3(0.03, 0.862, 0.01), &[(0., 0.), (0.145, 0.), (0.145, 0.006), (0., 0.006)], 24, PLUM);
    let bend = [vec3(0.13, 0.87, -0.12), vec3(0.13, 1.02, -0.15), vec3(0.09, 1.1, -0.12), vec3(0.04, 1.12, -0.04)];
    s.line(Mat::Gold, &bend, 0.014, 0.022, BRASS, 9);
    let d = vec3(-0.22, 0.34, 0.91).normalize();
    let rot = Quat::from_rotation_arc(Y, d);
    let horn: Vec<(f32, f32)> = (0..=9).map(|k| k as f32 / 9.).map(|t| (0.02 + 0.03 * t + 0.19 * t.powi(3), 0.42 * t)).collect();
    s.turned(Mat::Gold, vec3(0.045, 1.115, -0.045), rot, &horn, 24, BRASS);
    let inside: Vec<(f32, f32)> = horn.iter().rev().map(|(r, y)| (r * 0.975, *y)).collect();
    s.turned(Mat::Trim, vec3(0.045, 1.115, -0.045), rot, &inside, 24, RED);
    s.line(Mat::Gold, &[vec3(0.13, 0.875, -0.12), vec3(0.1, 0.895, -0.03), vec3(0.06, 0.885, 0.05)], 0.008, 0.006, BRASS, 6);
    // One sleeve waits beside it.
    s.tilt(Mat::Cloth, vec3(0.315, 0.8, -0.05), vec3(0.13, 0.13, 0.005), Quat::from_rotation_x(-0.28), SEA, 0.);
    s.disc(Mat::Cloth, vec3(0.315, 0.8, -0.05) + Quat::from_rotation_x(-0.28) * Z * 0.008, Quat::from_rotation_x(-0.28) * Z, 0.07, SAFFRON);
    let p = s.p(vec3(0.03, 0.871, 0.01));
    let mut m = Model::new();
    part(&mut m, Mat::Trim, INK).lathe(Frame3::at(Vec3::ZERO), &[(0., 0.), (0.13, 0.), (0.13, 0.004), (0., 0.004)], 28, false);
    part(&mut m, Mat::Cloth, SAFFRON).lathe(Frame3::at(Vec3::ZERO), &[(0.045, 0.0045), (0., 0.0045)], 18, false);
    part(&mut m, Mat::Cloth, CREAM).bevel_box(Frame3::at(vec3(0.026, 0.005, 0.)), vec3(0.012, 0.001, 0.005), 0.);
    h.put(b, m, p, Motion::Record);
}

/// A guitar on its stand, strings towards +Z.
fn guitar(b: &mut Builder, at: Vec3, yaw: f32) {
    let mut s = spot(b, at, yaw);
    let lean = Quat::from_rotation_x(-0.2);
    let p = |v: Vec3| Y * 0.13 + lean * v;
    for (y, r, h) in [(0.17, 0.185, 0.045), (0.36, 0.14, 0.044)] {
        s.turned(Mat::Wood, p(Y * y), lean * Quat::from_rotation_x(FRAC_PI_2), &[(0., -h), (r - 0.012, -h), (r, -h + 0.012), (r, h - 0.012), (r - 0.012, h), (0., h)], 26, CLAY * 0.95);
    }
    s.tilt(Mat::Wood, p(Y * 0.27), vec3(0.115, 0.08, 0.0435), lean, CLAY * 0.95, 0.02);
    s.disc(Mat::Trim, p(vec3(0., 0.3, 0.046)), lean * Z, 0.045, INK);
    s.tilt(Mat::Wood, p(vec3(0., 0.63, 0.045)), vec3(0.025, 0.29, 0.011), lean, BARK, 0.006);
    s.tilt(Mat::Wood, p(vec3(0., 0.985, 0.035)), vec3(0.034, 0.08, 0.009), lean * Quat::from_rotation_x(-0.15), WALNUT, 0.006);
    s.tilt(Mat::Wood, p(vec3(0., 0.13, 0.05)), vec3(0.06, 0.012, 0.007), lean, INK, 0.003);
    for k in 0..6 {
        let x = (k as f32 - 2.5) * 0.0068;
        s.rod(Mat::Silver, p(vec3(x, 0.13, 0.058)), p(vec3(x, 0.92, 0.058)), 0.0011, CREAM);
        s.rod(Mat::Gold, p(vec3(0.034 * if k < 3 { -1. } else { 1. }, 0.94 + 0.035 * (k % 3) as f32, 0.03)), p(vec3(0.055 * if k < 3 { -1. } else { 1. }, 0.94 + 0.035 * (k % 3) as f32, 0.03)), 0.005, BRASS);
    }
    for x in [-0.12, 0.12] {
        s.line(Mat::Trim, &[vec3(x, 0., 0.16), vec3(x * 0.8, 0.13, 0.11), vec3(x * 0.3, 0.3, -0.07), vec3(x * 1.1, 0., -0.17)], 0.008, 0.008, INK, 6);
    }
    s.hull(Y * 0.4, vec3(0.16, 0.4, 0.14));
}

pub(super) fn bookcase(b: &mut Builder, at: Vec3, yaw: f32, half: Vec3, rows: usize, seed: i32) {
    let mut s = spot(b, at, yaw);
    let (w, t, d) = (half.x, half.y * 2., half.z);
    for x in [-1., 1.] {
        s.bx(Mat::Wood, vec3(x * (w - 0.02), t * 0.5, 0.), vec3(0.022, t * 0.5, d), LINEN, 0.008);
    }
    s.bx(Mat::Wood, vec3(0., t * 0.5, -d + 0.01), vec3(w - 0.03, t * 0.5 - 0.02, 0.01), SAGE * 1.1, 0.);
    s.bx(Mat::Wood, Y * (t + 0.02), vec3(w + 0.035, 0.03, d + 0.03), LINEN, 0.012);
    s.bx(Mat::Wood, Y * 0.045, vec3(w - 0.01, 0.045, d - 0.005), LINEN * 0.9, 0.006);
    let step = (t - 0.09) / rows as f32;
    for k in 0..rows {
        let y = 0.09 + step * k as f32;
        s.bx(Mat::Wood, Y * (y + 0.01), vec3(w - 0.04, 0.013, d - 0.012), OAK, 0.004);
        let room = (w - 0.05) * 2.;
        let h = |i: i32| terrain::hash(seed, k as i32, i);
        let fill = room * (0.45 + 0.5 * h(1));
        let left = h(2) > 0.5;
        books(&mut s, vec3(if left { -w + 0.05 } else { w - 0.05 - fill }, y + 0.024, 0.), fill, step - 0.05, seed * 31 + k as i32);
        let rest = room - fill;
        if rest > 0.16 {
            let x = if left { w - 0.05 - rest * 0.5 } else { -w + 0.05 + rest * 0.5 };
            let p = vec3(x, y + 0.023, 0.01);
            match (h(3) * 4.) as i32 {
                0 => pile(&mut s, p, 4, seed + k as i32),
                1 => s.lathe(Mat::Marble, p, &[(0., 0.), (0.035, 0.), (0.06, 0.06), (0.028, 0.13), (0.036, 0.16), (0.028, 0.16)], 14, [SEA, CLAY, SAFFRON][k % 3]),
                2 => {
                    s.lathe(Mat::Gold, p, &[(0., 0.), (0.04, 0.), (0.012, 0.015), (0.01, 0.05)], 12, BRASS);
                    s.lathe(Mat::Cloth, p + Y * 0.05, &[(0., 0.), (0.03, 0.01), (0.05, 0.05), (0.03, 0.09), (0., 0.1)], 14, TEAL);
                }
                _ => bowl(&mut s, p, 0.075, CREAM, MINT),
            }
        }
    }
    s.hull(Y * t * 0.5, half.with_y(t * 0.5));
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    b.area = Area::Room(3);
    lobby(b);
    b.area = Area::Room(4);
    let n = IN[3];
    masonry::parquet(b, vec2(W - 0.25, IN[2]), vec2(16.56, n), 0., vec3(0.86, 0.60, 0.39));
    for (w, side) in [(NORTH, -1.), (WEST, -1.)] {
        w.skirting(b, side, LINEN);
    }
    WEST.cornice(b, -1., CEIL, LINEN, CLAY);
    NORTH.cornice(b, -1., CEIL, LINEN, CLAY);
    SOUTH.strip(b, -1., &[(IN[0], STAIR[0] + 0.4)], Mat::Wood, LINEN, (0.1, 0.1, 0.035));
    fireplace(b, h);
    gramophone(b, h);
    guitar(b, vec3(11.85, 0., 14.05), 1.25);
    rug(b, vec3(FIRE, 0., 12.25), 0., vec2(1.75, 1.12), [PLUM, CLAY, SAFFRON, LINEN]);
    sofa(b, vec3(FIRE, 0., 10.62), 0., TEAL);
    armchair(b, vec3(15.5, 0., 12.45), -1.2, CLAY * 0.92, Some(LINEN));
    low_table(b, vec3(FIRE, 0., 12.05), 0., vec2(0.58, 0.32), WALNUT);
    let mut s = spot(b, vec3(FIRE, 0.437, 12.05), 0.1);
    open_book(&mut s, vec3(-0.25, 0., 0.02), 0.3);
    mug(&mut s, vec3(0.02, 0., 0.14), 0.6, CLAY);
    pile(&mut s, vec3(0.36, 0., -0.06), 3, 88);
    bowl(&mut s, vec3(0.12, 0., -0.12), 0.1, SEA, CREAM);
    for (k, c) in [RED, SAFFRON, CLAY].into_iter().enumerate() {
        let d = yaw_dir(k as f32 * 2.1) * 0.035;
        s.lathe(Mat::Cloth, vec3(0.12, 0.03, -0.12) + d, &[(0., 0.), (0.025, 0.008), (0.033, 0.03), (0.022, 0.056), (0., 0.06)], 10, c);
    }
    let foot = vec3(15.02, 0., 10.62);
    floor_lamp(b, foot);
    switched(b, h, foot + Y * 1.36, [0.25, 0.15, 0.27], 0, Vec3::ZERO);
    // A pouf near the fire.
    let mut s = spot(b, vec3(12.25, 0., 13.35), 0.4);
    for (k, c) in [SAFFRON, ROSE].into_iter().enumerate() {
        let w = 0.235 - 0.02 * k as f32;
        s.soft(Y * (0.12 + 0.19 * k as f32), vec3(w, 0.1, w), Quat::from_rotation_y(0.2 * k as f32), c, 4.);
    }
    s.hull(Y * 0.18, vec3(0.2, 0.18, 0.2));
    bookcase(b, vec3(12.08, 0., n - 0.15), PI, vec3(0.44, 1.12, 0.15), 6, 41);
    // Console between the two doors of the west wall.
    drawers(b, vec3(IN[0] + 0.24, 0., 10.42), FRAC_PI_2, vec3(0.5, 0.42, 0.21), 2, 2, WALNUT, NUT);
    let mut s = spot(b, vec3(IN[0] + 0.24, 0.84, 10.42), FRAC_PI_2);
    table_lamp(&mut s, vec3(-0.32, 0., 0.), 0.5, TEAL);
    bouquet(&mut s, vec3(0.28, 0., 0.02), 1.15, CREAM, [SAFFRON, ROSE, CREAM]);
    bowl(&mut s, vec3(0.02, 0., 0.06), 0.08, CLAY, BRASS);
    picture(b, vec3(IN[0], 1.95, 10.42), X, vec2(0.34, 0.26), 0, OAK);
    picture(b, vec3(IN[0], 2.72, 10.1), X, vec2(0.15, 0.19), 5, BRASS * 0.8);
    picture(b, vec3(IN[0], 2.72, 10.72), X, vec2(0.15, 0.19), 4, BRASS * 0.8);
    picture(b, vec3(IN[0], 2.35, 14.1), X, vec2(0.24, 0.34), 3, OAK);
    plant(b, vec3(11.85, 0., 9.55), 1.5, 0, CLAY, 12);
    plant(b, vec3(16.3, 0., 14.92), 1.75, 0, TEAL, 23);
    curtains(b, vec3(IN[0] + 0.17, 3.32, TERRACE_DOOR.at), X, 1.1, 3.28, 0.34, Dye::Plain(ROSE), 0.08);
    curtains(b, vec3(NORTH_LIGHT.at, 3.0, n - 0.17), -Z, 0.68, 1.70, 0.34, Dye::Plain(ROSE), 0.08);
}
