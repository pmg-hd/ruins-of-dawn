//! The bathroom under the western gable: a tub on lion's feet below the window, a basin in an old chest, tiles of glazed clay.
use super::*;
use crate::world::level::cloth::Dye;
use annexe::*;
use furniture::*;

/// Where she stands at the tub and at the basin to turn on the water.
pub(crate) const TUB_SIDE: Vec3 = vec3(13.1, UP, 11.85);
pub(crate) const BASIN_SIDE: Vec3 = vec3(14.95, UP, 12.45);
const GLAZE: [Vec3; 2] = [vec3(0.36, 0.63, 0.60), vec3(0.43, 0.70, 0.66)];
const PEARL: Vec3 = vec3(0.985, 0.965, 0.925);

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(x, UP + y, z)
}

fn tub(b: &mut Builder, h: &mut House) {
    let c = at(12.35, 0., 12.5);
    // Long along Z; both ends round, the one away from the tap higher.
    let mut s = spot(b, c, PI);
    let (w, l) = (0.38, 0.84);
    let rim = |z: f32| 0.6 + 0.1 * (-z / l).max(0.).powi(2);
    let loop_at = |u: f32, k: f32| {
        let a = u * TAU;
        let (x, z) = (a.sin(), a.cos());
        let n = (x.abs().powf(2.6) + z.abs().powf(2.6)).powf(1. / 2.6);
        vec3(x / n * w * k, 0., z / n * l * (1. - (1. - k) * 0.62))
    };
    // Outside from the foot to the rolled rim, and the inside from there to the bottom.
    s.with_surface(Mat::Marble, TEAL, 40, 8, |u, v| {
        let k = 0.5 + 0.47 * (v * FRAC_PI_2).sin().powf(0.8);
        let p = loop_at(u, k);
        p + Y * (0.13 + (rim(p.z) - 0.13) * v.powf(1.25))
    });
    s.with_surface(Mat::Marble, PEARL, 40, 8, |u, v| {
        let t = 1. - v;
        let k = 0.42 + 0.49 * (t * FRAC_PI_2).sin().powf(0.75);
        let p = loop_at(u, k);
        p + Y * (0.2 + (rim(p.z) - 0.2) * t.powf(1.3))
    });
    let edge: Vec<Vec3> = (0..=40).map(|k| loop_at(k as f32 / 40., 0.955)).map(|p| p + Y * (rim(p.z) + 0.006)).collect();
    s.line(Mat::Marble, &edge, 0.03, 0.03, PEARL, 9);
    // Water with foam on it.
    s.with_surface(Mat::Trim, vec3(0.55, 0.83, 0.84), 40, 2, |u, v| loop_at(u, 0.87 * (1. - v)) + Y * 0.47);
    for k in 0..26 {
        let h2 = |i: i32| terrain::hash(k, i, 55);
        let (a, r) = (h2(1) * TAU, h2(2).sqrt());
        let p = vec3(a.sin() * r * 0.22, 0.475, -0.42 + a.cos() * r * 0.26);
        s.soft(p, vec3(0.045 + 0.04 * h2(3), 0.03 + 0.03 * h2(4), 0.045 + 0.04 * h2(5)), Quat::IDENTITY, PEARL, 2.);
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let p = vec3(x * 0.24, 0., z * 0.55);
            s.line(Mat::Gold, &[p + vec3(-x * 0.06, 0.225, 0.), p + vec3(x * 0.05, 0.14, 0.), p + vec3(x * 0.03, 0.06, 0.), p + vec3(x * 0.055, 0.03, 0.)], 0.036, 0.022, BRASS, 9);
            s.soft(p + vec3(x * 0.06, 0.024, 0.), vec3(0.04, 0.024, 0.034), Quat::IDENTITY, BRASS, 2.4);
        }
    }
    s.hull(Y * 0.33, vec3(w, 0.33, l));
    // Two pipes rise from the floor to a tap over the foot end.
    for x in [-0.075, 0.075] {
        s.line(Mat::Gold, &[vec3(x, 0., l + 0.075), vec3(x, 0.79, l + 0.075)], 0.014, 0.014, BRASS, 9);
        s.lathe(Mat::Gold, vec3(x, 0., l + 0.075), &[(0.035, 0.), (0.03, 0.012), (0.014, 0.018)], 12, BRASS);
        s.lathe(Mat::Marble, vec3(x, 0.79, l + 0.075), &[(0.012, 0.), (0.016, 0.014), (0., 0.02)], 9, if x < 0. { BLUE } else { RED });
        for d in [X, Z] {
            s.line(Mat::Gold, &[vec3(x, 0.785, l + 0.075) - d * 0.035, vec3(x, 0.785, l + 0.075) + d * 0.035], 0.007, 0.007, BRASS, 7);
        }
    }
    s.line(Mat::Gold, &[vec3(-0.1, 0.7, l + 0.075), vec3(0.1, 0.7, l + 0.075)], 0.017, 0.017, BRASS, 9);
    s.line(Mat::Gold, &[vec3(0., 0.7, l + 0.075), vec3(0., 0.73, l + 0.02), vec3(0., 0.73, l - 0.1), vec3(0., 0.69, l - 0.13)], 0.016, 0.014, BRASS, 9);
    let mouth = s.p(vec3(0., 0.685, l - 0.13));
    // A board across with soap, a sponge, a candle and her book.
    s.bx(Mat::Wood, vec3(0., 0.655, 0.16), vec3(0.45, 0.012, 0.085), OAK, 0.008);
    s.soft(vec3(-0.25, 0.685, 0.16), vec3(0.055, 0.026, 0.04), Quat::IDENTITY, SAFFRON, 2.6);
    s.soft(vec3(-0.1, 0.68, 0.14), vec3(0.036, 0.014, 0.024), Quat::from_rotation_y(0.3), MINT, 3.);
    candle(&mut s, vec3(0.3, 0.667, 0.17), 0.07);
    pile(&mut s, vec3(0.13, 0.667, 0.17), 1, 9);
    h.put(b, kitchen::stream(0.215, 0.014), mouth, Motion::Tap(1));
}

fn basin(b: &mut Builder, h: &mut House) {
    let x = ACROSS - masonry::THIN;
    let c = at(x - 0.25, 0., BASIN_SIDE.z);
    drawers(b, c, -FRAC_PI_2, vec3(0.55, 0.4, 0.24), 2, 2, WALNUT, NUT);
    let mut s = spot(b, c, -FRAC_PI_2);
    s.bx(Mat::Marble, Y * 0.812, vec3(0.58, 0.016, 0.26), PEARL, 0.01);
    bowl(&mut s, vec3(0., 0.828, 0.03), 0.2, TEAL, PEARL);
    s.disc(Mat::Gold, vec3(0., 0.828 + 0.0275, 0.03), Y, 0.018, BRASS);
    kitchen::tap(&mut s, vec3(0., 0.828, -0.19), 0.34, 0.2);
    let mouth = s.p(vec3(0., 0.828 + 0.34 * 0.7 - 0.03, 0.01));
    // Over the rail of the tiles.
    bedroom::oval_mirror(&mut s, vec3(0., 1.79, -0.215), vec2(0.3, 0.4), BRASS);
    for (x, r, h, c) in [(0.42, 0.03, 0.17, MINT), (0.34, 0.026, 0.13, ROSE), (0.45, 0.024, 0.1, SAFFRON)] {
        bottle(&mut s, vec3(x, 0.828, -0.1 + (0.42 - x) * 1.4), r, h, c);
    }
    s.lathe(Mat::Marble, vec3(-0.36, 0.828, -0.1), &[(0., 0.), (0.032, 0.), (0.036, 0.1), (0.03, 0.1)], 12, CREAM);
    for (d, c) in [(0.01, RED), (-0.012, TEAL)] {
        s.line(Mat::Cloth, &[vec3(-0.36 + d, 0.84, -0.1), vec3(-0.36 + d * 3.4, 1.0, -0.1 + d)], 0.005, 0.005, c, 5);
        s.bx(Mat::Cloth, vec3(-0.36 + d * 3.5, 1.005, -0.1 + d), vec3(0.006, 0.014, 0.01), CREAM, 0.002);
    }
    s.soft(vec3(-0.3, 0.845, 0.08), vec3(0.04, 0.015, 0.026), Quat::from_rotation_y(-0.3), ROSE, 3.);
    // Towel on a ring.
    let ring: Vec<Vec3> = (0..=18).map(|k| k as f32 * TAU / 18.).map(|a| vec3(0.78 + 0.085 * a.sin(), 1.18 + 0.085 * a.cos(), -0.2)).collect();
    s.line(Mat::Gold, &ring, 0.008, 0.008, BRASS, 7);
    s.turned(Mat::Gold, vec3(0.78, 1.265, -0.232), Quat::from_rotation_x(FRAC_PI_2), &[(0.028, 0.), (0.022, 0.01), (0., 0.014)], 12, BRASS);
    s.rod(Mat::Gold, vec3(0.78, 1.265, -0.235), vec3(0.78, 1.265, -0.2), 0.007, BRASS);
    hung_towel(&mut s, vec3(0.78, 1.1, -0.2), 0.13, 0.42, CREAM, TEAL);
    h.put(b, kitchen::stream(0.18, 0.01), mouth, Motion::Tap(2));
    for d in [-0.52, 0.52] {
        sconce(b, at(x, 1.75, BASIN_SIDE.z + d), -X);
    }
}

fn closet(b: &mut Builder) {
    // High cistern with a chain, behind the corner of the stairwell.
    let mut s = spot(b, at(12.15, 0., IN[2] + 0.34), 0.);
    s.lathe(Mat::Marble, vec3(0., 0., 0.02), &[(0., 0.), (0.13, 0.), (0.12, 0.05), (0.085, 0.14), (0.12, 0.28), (0.19, 0.38), (0.2, 0.41), (0.16, 0.41), (0.1, 0.3), (0., 0.26)], 22, PEARL);
    s.bx(Mat::Marble, vec3(0., 0.15, -0.21), vec3(0.07, 0.15, 0.11), PEARL, 0.03);
    let seat: Vec<Vec3> = (0..=24).map(|k| k as f32 * TAU / 24.).map(|a| vec3(0.165 * a.sin(), 0.425, 0.02 + 0.19 * a.cos())).collect();
    s.line(Mat::Wood, &seat, 0.032, 0.032, WALNUT, 8);
    s.turned(Mat::Wood, vec3(0., 0.45, -0.16), Quat::from_rotation_x(FRAC_PI_2 - 0.14), &[(0., -0.012), (0.185, -0.012), (0.19, 0.), (0.185, 0.012), (0., 0.012)].map(|(r, y)| (r, y)), 22, WALNUT);
    s.bx(Mat::Wood, vec3(0., 1.98, -0.22), vec3(0.25, 0.15, 0.1), WALNUT, 0.014);
    s.bx(Mat::Wood, vec3(0., 2.14, -0.22), vec3(0.275, 0.02, 0.115), NUT, 0.01);
    s.line(Mat::Gold, &[vec3(0., 1.85, -0.25), vec3(0., 0.42, -0.25), vec3(0., 0.33, -0.13)], 0.018, 0.018, BRASS, 8);
    s.line(Mat::Gold, &[vec3(0.2, 1.94, -0.12), vec3(0.21, 1.2, -0.14)], 0.004, 0.004, BRASS, 5);
    s.lathe(Mat::Marble, vec3(0.21, 1.1, -0.14), &[(0., 0.), (0.018, 0.02), (0.012, 0.09), (0., 0.1)], 9, CREAM);
    s.hull(vec3(0., 0.23, -0.04), vec3(0.19, 0.23, 0.26));
    s.turned(Mat::Cloth, vec3(-0.44, 0.72, -0.24), Quat::from_rotation_z(-FRAC_PI_2), &[(0., 0.), (0.055, 0.), (0.055, 0.11), (0., 0.11)], 16, PEARL);
    s.rod(Mat::Gold, vec3(-0.46, 0.72, -0.24), vec3(-0.3, 0.72, -0.24), 0.009, BRASS);
    for x in [-0.46, -0.3] {
        s.rod(Mat::Gold, vec3(x, 0.72, -0.24), vec3(x, 0.72, -0.335), 0.009, BRASS);
        s.turned(Mat::Gold, vec3(x, 0.72, -0.322), Quat::from_rotation_x(FRAC_PI_2), &[(0.02, 0.), (0.016, 0.008), (0., 0.01)], 10, BRASS);
    }
    plant(s.b, s.f.p(vec3(-0.05, 2.16, -0.2)), 0.6, 2, CLAY, 83);
    // Linen shelves in the nook beside it.
    let mut s = spot(b, at(13.75, 0., IN[2] + 0.2), 0.);
    for x in [-1., 1.] {
        s.bx(Mat::Wood, vec3(x * 0.58, 0.92, 0.), vec3(0.02, 0.92, 0.18), LINEN, 0.008);
    }
    for (k, y) in [0.1, 0.52, 0.96, 1.4, 1.83].into_iter().enumerate() {
        s.bx(Mat::Wood, Y * y, vec3(0.57, 0.014, 0.18), if k == 4 { LINEN } else { OAK }, 0.006);
        match k {
            0 => {
                for x in [-0.28, 0.28] {
                    basket(&mut s, vec3(x, 0.114, 0.), 0.16, 0.24, OAK);
                }
            }
            1 => {
                towels(&mut s, vec3(-0.3, 0.534, 0.), vec3(0.2, 0.038, 0.15), &[CREAM, TEAL, CREAM, ROSE]);
                towels(&mut s, vec3(0.25, 0.534, 0.), vec3(0.22, 0.045, 0.15), &[LINEN, CLAY, LINEN]);
            }
            2 => {
                towels(&mut s, vec3(0.28, 0.974, 0.), vec3(0.2, 0.034, 0.14), &[ROSE, CREAM, SAGE]);
                for i in 0..3 {
                    s.turned(Mat::Cloth, vec3(-0.42 + 0.14 * i as f32, 1.04, -0.13), Quat::from_rotation_x(FRAC_PI_2), &[(0., 0.), (0.055, 0.), (0.066, 0.02), (0.066, 0.24), (0.055, 0.26), (0., 0.26)], 14, [SAFFRON, CREAM, CLAY][i]);
                }
            }
            _ => {
                if k == 3 {
                    for i in 0..5 {
                        bottle(&mut s, vec3(-0.45 + 0.13 * i as f32, 1.414, 0.02), 0.036, 0.16 + 0.03 * (i % 3) as f32, [SEA, ROSE, CREAM, SAFFRON, MINT][i]);
                    }
                    bowl(&mut s, vec3(0.34, 1.414, 0.), 0.1, TEAL, PEARL);
                }
            }
        }
    }
    s.hull(Y * 0.92, vec3(0.6, 0.92, 0.19));
}

pub(super) fn build(b: &mut Builder, h: &mut House) {
    b.area = Area::Room(6);
    let [w, _, s0, n] = IN;
    let e = ACROSS - masonry::THIN;
    masonry::star_tiles(b, vec2(w, ALONG + 0.09), vec2(e, n), UP, 0.34, [PEARL, vec3(0.93, 0.9, 0.83)], TEAL, SAFFRON);
    masonry::star_tiles(b, vec2(w, s0), vec2(14.51, ALONG + 0.09), UP, 0.34, [PEARL, vec3(0.93, 0.9, 0.83)], TEAL, SAFFRON);
    let walls = [(WEST_UP, s0, n), (NORTH_UP, w, e), (BATH_WALL, ALONG + 0.09, n), (SOUTH_UP, w, 14.51), (NOOK_WALL, s0, ALONG + 0.09), (LANDING_WALL, 14.51, e)];
    for (wall, from, to) in walls {
        let side = -1.;
        wall.tiling(b, side, (from, to), (0.12, 1.3), 0.118, GLAZE, Some(SAFFRON));
        let part = masonry::Wall { from, to, ..wall };
        part.strip(b, side, &part.free(1.34, 0.125), Mat::Marble, PEARL, (1.325, 0.024, 0.05));
        part.strip(b, side, &part.free(0.1, 0.125), Mat::Marble, TEAL, (0.06, 0.06, 0.035));
    }
    // A post covers the corner where the nook begins.
    painted(b, Mat::Marble, at(14.51, 0.676, ALONG + 0.09), vec3(0.056, 0.676, 0.056), PEARL, 0.012);
    tub(b, h);
    basin(b, h);
    closet(b);
    // The flue of the parlour warms the towels.
    let c = at(13.55, 1.5, n - 0.13);
    painted(b, Mat::Plaster, c, vec3(0.5, 1.5, 0.15), LINEN, 0.012);
    b.hull_at(Frame3::at(c), vec3(0.5, 1.5, 0.14), Surface::Stone);
    let mut s = spot(b, at(13.55, 0., n - 0.28), PI);
    for (y, z) in [(0.55, 0.1), (0.95, 0.1), (1.35, 0.1)] {
        s.rod(Mat::Gold, vec3(-0.4, y, z), vec3(0.4, y, z), 0.011, BRASS);
        for x in [-0.4, 0.4] {
            s.line(Mat::Gold, &[vec3(x, y, 0.), vec3(x, y, z)], 0.013, 0.011, BRASS, 7);
        }
    }
    hung_towel(&mut s, vec3(-0.19, 1.35, 0.1), 0.38, 0.62, TEAL, CREAM);
    hung_towel(&mut s, vec3(0.20, 0.95, 0.1), 0.36, 0.5, ROSE, CREAM);
    // A stool with a fresh towel beside the tub, a mat, a washing basket and plants in the steam.
    stool(b, at(13.05, 0., 13.5), 0., LINEN, CREAM);
    let mut s = spot(b, at(13.05, 0.54, 13.5), 0.5);
    towels(&mut s, Vec3::ZERO, vec3(0.13, 0.028, 0.1), &[ROSE, CREAM]);
    let mut s = spot(b, at(13.35, 0., 12.75), FRAC_PI_2);
    s.soft(Y * 0.014, vec3(0.42, 0.016, 0.27), Quat::IDENTITY, CREAM, 8.);
    for z in [-0.21, 0.21] {
        s.bx(Mat::Cloth, vec3(0., 0.03, z), vec3(0.38, 0.003, 0.014), TEAL, 0.);
    }
    let mut s = spot(b, at(15.4, 0., 14.85), 0.);
    basket(&mut s, Vec3::ZERO, 0.25, 0.5, vec3(0.84, 0.67, 0.44));
    s.soft(Y * 0.5, vec3(0.2, 0.07, 0.19), Quat::from_rotation_y(0.4), CREAM, 2.8);
    s.soft(vec3(0.08, 0.54, 0.05), vec3(0.14, 0.05, 0.12), Quat::from_rotation_z(0.3), CLAY, 2.6);
    s.hull(Y * 0.25, vec3(0.22, 0.25, 0.22));
    plant(b, at(11.9, 0., 14.9), 1.45, 0, CREAM, 91);
    plant(b, at(12.3, 1.27, n + 0.02), 0.5, 2, TEAL, 93);
    plant(b, at(w + 0.02, 1.04, 13.05), 0.45, 1, CLAY, 95);
    curtains(b, at(w + 0.17, 2.78, BATH_WEST.at), X, 0.98, 1.70, 0.3, Dye::Plain(PEARL), 0.08);
    picture(b, at(w, 1.85, 10.5), X, vec2(0.26, 0.2), 1, OAK);
    // From the tie beam.
    pendant(b, at(13.55, 2.785, 10.4), 0.7, 0.2, SEA);
}
