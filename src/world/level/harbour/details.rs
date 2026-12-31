//! The customs office, the Venetian shipyard and the clockmaker's yard
//! share a palette of Istrian stone, copper oxide and gilded reliefs.
use super::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
const Y: Vec3 = Vec3::Y;
const SLATE: Vec3 = vec3(0.21, 0.27, 0.37);
const OAK: Vec3 = vec3(0.55, 0.34, 0.26);

fn block(b: &mut Builder, at: Vec3, half: Vec3, color: Vec3) {
    b.show_at(Mat::Cloth, Frame3::at(at), half, color);
}

fn band(b: &mut Builder, c: Vec3, normal: Vec3, width: f32) {
    for (y, h, z, d, tint) in [(0., 0.18, 0., 0.15, IVORY), (-0.26, 0.058, 0.02, 0.082, BRASS), (0.213, 0.058, 0.04, 0.18, IVORY)] {
        b.show_at(
            Mat::Trim,
            Frame3::yaw(c + Y * y + normal * z, dir_yaw(normal)),
            vec3(
                width * 0.5
                    - if y == 0. {
                        0.
                    } else if y < 0. {
                        0.12
                    } else {
                        0.06
                    },
                h,
                d,
            ),
            tint,
        );
    }
}

/// Wedge-shaped voussoirs. The bottom of the arc is the spring line.
fn arch(b: &mut Builder, c: Vec3, normal: Vec3, r: f32, rise: f32, w: f32) {
    let axis = Y.cross(normal);
    for i in 0..17 {
        let a = (i as f32 + 0.5) * PI / 17.;
        let (s, co) = a.sin_cos();
        let at = c + axis * r * co + Y * rise * s;
        let tangent = axis * r * s - Y * rise * co;
        let key = i == 8;
        let f = Frame3 { at, rot: Quat::from_rotation_y(dir_yaw(normal)) * Quat::from_rotation_z((-rise * co).atan2(r * s)) };
        let half = vec3(tangent.length() * 0.092, w * if key { 1.48 } else { 1. }, if key { 0.17 } else { 0.115 });
        b.show_at(
            Mat::Trim,
            f,
            half,
            if key {
                BRASS
            } else if i % 2 == 0 {
                IVORY
            } else {
                vec3(0.87, 0.81, 0.74)
            },
        );
    }
}

fn disc(b: &mut Builder, c: Vec3, n: Vec3, r: f32, tint: Vec3) {
    let g = b.buf(Mat::Cloth, c);
    g.tint = tint;
    let f = Frame3 { at: c, rot: Quat::from_rotation_arc(Y, n) };
    g.lathe(f, &[(r, -0.07), (r, 0.01), (r * 0.968, 0.043), (0., 0.043)], 36, true);
    g.tint = Vec3::ONE;
}

pub fn customs(b: &mut Builder) {
    for x in [1.53, 6.27] {
        b.hull(vec3(x - 0.42, 0., 53.33), vec3(x + 0.42, 13.9, 54.), Surface::Stone);
        block(b, vec3(x, 6.96, 53.64), vec3(0.39, 6.9, 0.18), IVORY);
        for y in [0.45, 4.75, 8.58, 13.8] {
            block(b, vec3(x, y, 53.47), vec3(0.46, 0.21, 0.20), BRASS);
        }
    }
    for y in [8.58, 14.01] {
        band(b, vec3(3.9, y, 53.34), S, 5.86);
    }
    arch(b, vec3(3.9, 4.65, 53.36), S, 2.08, 1.82, 0.22);
    let seal = vec3(3.9, 7.57, 53.39);
    disc(b, seal, S, 0.93, BRASS);
    disc(b, seal + S * 0.08, S, 0.79, TEAL);
    bells::emblem(b, seal + S * 0.18, 3, 0.94);
    for x in [2.75, 3.9, 5.05] {
        pane(b, vec3(x, 9.7, 53.39), S, 1.08, Pane::GothicLit);
        arch(b, vec3(x, 10.84, 53.33), S, 0.44, 0.68, 0.067);
    }
    b.banner(vec3(3.9, 13.52, 53.17), S, 1.19, 1.83);
    for (x, n) in [(6.69, E), (1.11, W)] {
        for y in [3.5, 8.1, 13.75] {
            band(b, vec3(x, y, 62.25), n, 15.34);
        }
        for z in [56.5, 61., 65.5] {
            pane(b, vec3(x, 9.18, z) + n * 0.10, n, 2.34, Pane::GothicLit);
        }
    }
    band(b, vec3(0., 7.61, 80.93), S, 11.83);
    arch(b, vec3(0., 4.94, 80.88), S, 2.93, 2.18, 0.18);
    for x in [-4.56, 4.56] {
        b.banner(vec3(x, 6.92, 80.65), S, 1.43, 3.54);
    }
    for x in [-4.9, 4.9] {
        for z in [71.9, 79.4] {
            let at = vec3(x, 8.5, z);
            b.column(at, 7.89, 0.27);
        }
    }
    // The inner wall is seen through the slats, even before the spyglass.
    for x in [-8., -4., 0., 4., 8.] {
        pane(b, vec3(x, 8.6, 94.86), S, 2.88, Pane::GothicLit);
        arch(b, vec3(x, 11.42, 94.69), S, 1.51, 1.8, 0.134);
    }
    band(b, vec3(0., 8.16, 94.85), S, 23.8);
}

pub fn shed(b: &mut Builder) {
    // Lengthwise beams and knee braces at the ends of each transverse truss.
    for (x, n) in [(-44.6, E), (-27.5, W)] {
        block(b, vec3(x, 9.7, 53.), vec3(0.18, 0.21, 10.), OAK);
        for z in [44., 52.5, 61.7] {
            b.show_at(Mat::Wood, Frame3 { at: vec3(x, 8.84, z) + n * 1.24, rot: Quat::from_rotation_z(-n.x * 0.78) }, vec3(0.14, 2.26, 0.18), OAK);
        }
    }
    for z in [46., 49.8, 55.5, 59.] {
        if z != 46. { pane(b, vec3(-44.9, 5.45, z), E, 2.18, Pane::Gothic); }
        pane(b, vec3(-27.11, 5.45, z), W, 2.18, Pane::GothicLit);
    }
    for x in [-42.9, -34., -30.] {
        block(b, vec3(x, 8.19, 62.81), vec3(1.23, 1.55, 0.12), OAK);
        pane(b, vec3(x, 6.73, 62.61), S, 1.94, Pane::Blue);
    }
    for x in [-40.2, -35.8] {
        block(b, vec3(x, 6.76, 62.85), vec3(0.16, 2.48, 0.13), OAK);
        block(b, vec3(x, 9.34, 62.69), vec3(0.26, 0.23, 0.14), BRASS);
    }
    block(b, vec3(-38., 9.58, 62.82), vec3(2.5, 0.21, 0.14), OAK);
    for i in 0..7 {
        let c = vec3(-28.45, 1.75, 54.8 + i as f32 * 0.82);
        let g = b.buf(Mat::Wood, c);
        g.tint = OAK;
        g.tube(&[c, c + vec3(0.85, 3.9, 0.)], 0.05, 0.05, 7);
        g.tint = Vec3::ONE;
        b.show_at(Mat::Cloth, Frame3 { at: c, rot: Quat::from_rotation_z(-0.21) }, vec3(0.058, 0.62, 0.17), if i % 2 == 0 { WINE } else { TEAL });
    }
    for y in [1.97, 5.04] {
        block(b, vec3(-28.03, y, 57.25), vec3(0.75, 0.076, 2.94), OAK);
    }
    // Soft shafts reaching the wet floor help locate the exit from below.
    for z in [49.8, 55.5, 59.] {
        b.light_shaft(vec3(-27.3, 7., z), vec3(-34., -2.5, z), 1.25);
    }
}

pub fn nave(b: &mut Builder) {
    // A dark tide mark stays visible even with reflections disabled.
    for z in [94.84, 103.84] {
        for sign in [-1., 1.] {
            let c = vec3(7.6 * sign, -0.31, z);
            block(b, c, vec3(4.25, 0.37, 0.092), TEAL);
            block(b, c + Y * 0.42, vec3(4.25, 0.046, 0.111), BRASS);
        }
        arch(b, vec3(0., -1.6, z), S, 2.67, 2.16, 0.16);
    }
    for (x, n) in [(-11.92, E), (11.92, W)] {
        for z in [85.3, 90.7, 99.9, 107., 112.] {
            if x < 0. && z > 106. || x > 0. && (z == 99.9 || z == 85.3) {
                continue;
            }
            let c = vec3(x, 2.28, z);
            pane(b, c, n, 3.5, Pane::GothicLit);
            arch(b, c + Y * 3.74, n, 1.87, 2.05, 0.18);
            band(b, c - Y * 0.25, n, 4.);
        }
    }
    for z in [84.1, 92.6, 97.7, 102.3, 107.5, 113.6] {
        let c = vec3(0., 13.60, z);
        block(b, c, vec3(11.97, 0.29, 0.15), OAK);
        for sign in [-1., 1.] {
            b.show_at(
                Mat::Wood,
                Frame3 { at: c + vec3(9.88 * sign, -1.67, 0.), rot: Quat::from_rotation_z(-sign * 0.82) },
                vec3(2.57, 0.14, 0.108),
                OAK,
            );
        }
    }
    // Mosaic of a gilded tide behind the final bell.
    b.hull(vec3(-4.41, -4.8, 114.68), vec3(4.41, -0.91, 115.), Surface::Stone);
    block(b, vec3(0., -2.91, 114.96), vec3(4.41, 1.91, 0.04), SLATE);
    block(b, vec3(0., -0.98, 114.8), vec3(4.53, 0.08, 0.23), BRASS);
    for x in [-4.37, 4.37] {
        block(b, vec3(x, -2.88, 114.83), vec3(0.077, 1.95, 0.16), BRASS);
    }
    for i in -6..=6 {
        let x = i as f32 * 0.68;
        let y = -2.62 + (x * 1.56).cos() * 0.29;
        let c = vec3(x, y, 114.91);
        block(b, c, vec3(0.32, 1.36, 0.06), if i % 2 == 0 { SLATE } else { TEAL });
        block(b, c + Y * 1.14, vec3(0.286, 0.09, 0.09), BRASS);
    }
    disc(b, vec3(0., -2.32, 114.69), S, 1.16, BRASS);
    disc(b, vec3(0., -2.32, 114.61), S, 0.98, TEAL);
    bells::emblem(b, vec3(0., -2.32, 114.47), 0, 1.23);
}

pub fn clock(b: &mut Builder) {
    let c = vec3(-45.18, 10.4, 105.5);
    // The clockmaker's broad blue dial looks back along the bridge.
    let back = vec3(-45.54, 10.6, 105.5);
    b.solid(Mat::Stone, vec3(-46.06, 4.69, 99.57), vec3(-45.01, 5.19, 111.43));
    b.hull(vec3(-45.98, 5.17, 99.61), vec3(-44.82, 16.1, 111.4), Surface::Stone);
    block(b, back, vec3(0.21, 5.33, 5.65), SLATE);
    for z in [99.84, 111.16] {
        block(b, vec3(-45.33, 10.41, z), vec3(0.27, 5.58, 0.17), IVORY);
    }
    for y in [5.11, 15.89] {
        band(b, back.with_y(y) + E * 0.23, E, 12.);
    }
    disc(b, c, E, 4.87, BRASS);
    disc(b, c + E * 0.09, E, 4.58, SLATE);
    disc(b, c + E * 0.16, E, 3.31, BRASS);
    disc(b, c + E * 0.24, E, 3.19, TEAL);
    for i in 0..60 {
        let t = i as f32 * PI / 30.;
        let rot = Quat::from_rotation_x(t);
        let heavy = i % 5 == 0;
        let at = c + rot * Y * if heavy { 3.93 } else { 4.28 } + E * 0.18;
        b.show_at(
            Mat::Cloth,
            Frame3 { at, rot },
            if heavy { vec3(0.071, 0.45, 0.081) } else { vec3(0.046, 0.105, 0.043) },
            if heavy { IVORY } else { BRASS },
        );
        if heavy {
            let mark = c + rot * Y * 2.86 + E * 0.36;
            disc(b, mark, E, 0.114, BRASS);
        }
    }
    let center = c + E * 0.48;
    let mut hand = Model::new();
    let g = buf(&mut hand, Mat::Gold);
    g.bevel_box(Frame3::at(Y * 1.44), vec3(0.066, 2.48, 0.105), 0.038);
    g.bevel_box(Frame3 { at: Y * 3.47, rot: Quat::from_rotation_x(PI * 0.25) }, vec3(0.09, 0.34, 0.34), 0.076);
    moving(b, center, Motion::Hand, hand);
    disc(b, center + E * 0.24, E, 0.41, BRASS);
    let arm = Quat::from_rotation_x(-PI / 3.);
    b.show_at(Mat::Cloth, Frame3 { at: center + arm * Y * 1.32 - E * 0.13, rot: arm }, vec3(0.062, 1.42, 0.12), IVORY);
    b.level.lamps.push(PointLight { pos: center + E * 3., color: LAMP * 1.3, radius: 9.3 });
    // Brass threshold lines mark the stationary end of the traverse.
    for x in [-34.34, -22.66] {
        for z in [108.2, 111.8] {
            block(b, vec3(x, 4.708, z), vec3(0.32, 0.024, 0.09), BRASS);
        }
    }
}

pub fn canvas(b: &mut Builder) {
    for (x, h) in [(SHIP.x - 3.4, 15.), (SHIP.x + 6.6, 13.)] {
        for (y, w, height) in [(h * 0.5, 4.6, 3.35), (h * 0.8, 3.4, 3.55)] {
            let mid = vec3(x + 0.29, DECK - 0.43 + y, SHIP.z);
            for k in 0..9 {
                let g = b.buf(Mat::Cloth, mid);
                g.tint = if k == 0 || k == 8 {
                    TEAL
                } else if k % 2 == 0 {
                    IVORY
                } else {
                    vec3(1., 0.96, 0.83)
                };
                let point = |u: f32, v: f32| {
                    let t = 2. * (k as f32 + u) / 9. - 1.;
                    let billow = (v * PI).sin() * (1. - t * t * 0.8);
                    mid + vec3(0.22 + billow * 0.77 + v * 0.4, -height * v + v * 0.42 * (1. - t * t), t * w * (1. - 0.13 * v))
                };
                g.surface(2, 8, point);

                g.tint = Vec3::ONE;
            }
        }
    }
}

/// Match the three new entrances to the brass and limestone of customs.
pub fn ropewalk(b: &mut Builder) {
    // The loading hatch sits above eye level. Its two uprights continue
    // down behind the steps of cargo so the silhouette reads from below.
    for z in [39.8, 44.2] {
        block(b, vec3(-96., 4., z), vec3(0.12, 4., 0.14), OAK);
        b.hull(vec3(-96., 0., z - 0.14), vec3(-95.88, 8., z + 0.14), Surface::Wood);
    }
    band(b, vec3(-96., 8.24, 42.), E, 5.);
    band(b, vec3(-96., 4.02, 42.), E, 4.6);
    arch(b, vec3(-96., 3.84, 48.), E, 2.06, 1.48, 0.2);
    for z in [41., 49.] {
        lamp_post(b, vec3(-60.5, 0., z));
        pane(b, vec3(-57.94, 2., z), E, 1.36, Pane::GothicLit);
    }
    for (x, n) in [(-57.96, E), (-59.04, W)] {
        arch(b, vec3(x, 5.12, 45.), n, 3.12, 2.28, 0.22);
        band(b, vec3(x, 5.24, 45.), n, 6.6);
    }
    for (i, x) in [-85., -78., -65.].into_iter().enumerate() {
        let a = vec3(x, 6.6, 39.);
        let c = vec3(x, 8.2, 52.);
        b.buf(Mat::Wood, a).tube(&[a, c], 0.04, 0.04, 6);
        for j in 0..5 {
            let p = a.lerp(c, 0.16 + j as f32 * 0.17);
            let tint = [TEAL, IVORY, WINE][(i + j) % 3];
            block(b, p - Y * 0.94, vec3(0.065, 0.98, 0.78), tint);
            block(b, p - Y * 1.63, vec3(0.09, 0.065, 0.73), BRASS);
        }
    }
}

pub fn sluice(b: &mut Builder) {
    arch(b, vec3(78., 4.06, 96.95), S, 1.78, 1.34, 0.24);
    for x in [76.11, 79.89] {
        block(b, vec3(x, 2., 96.96), vec3(0.18, 2., 0.12), IVORY);
        b.hull(vec3(x - 0.18, 0., 96.84), vec3(x + 0.18, 4., 97.), Surface::Stone);
    }
    for (x, n) in [(33.96, W), (35.04, E)] {
        arch(b, vec3(x, 5.12, 86.5), n, 2.55, 1.82, 0.19);
        band(b, vec3(x, 5.24, 86.5), n, 5.7);
    }
    // The raised rope leads round the corner of the arcade to the
    // matching underwater line, even with reflections turned off.
    for x in [16., 21., 26., 31.] {
        pane(b, vec3(x, 1.4, 83.06), N, 2.2, Pane::GothicLit);
        band(b, vec3(x, 1.12, 83.06), N, 2.56);
    }
    bells::stripe(b, vec3(27.7, 1.6, 90.), vec3(27.7, 5.7, 90.), 0.065);
    bells::stripe(b, vec3(27.7, 5.7, 90.), vec3(34., 6.2, 86.5), 0.065);
    for z in [93.94, 106.06] {
        let n = if z < 100. { S } else { N };
        arch(b, vec3(26., -1.62, z), n, 2.92, 2., 0.17);
        for x in [22., 30.] {
            wall_lamp(b, vec3(x, 2.4, z), n);
        }
    }
    for x in [67., 89.] {
        for z in [103., 117.] {
            b.column(vec3(x, 0., z), 4.6, 0.42);
        }
        b.show(Mat::Stone, vec3(x - 0.64, 4.6, 102.4), vec3(x + 0.64, 5.06, 117.6));
        b.hull(vec3(x - 0.64, 4.6, 102.4), vec3(x + 0.64, 5.06, 117.6), Surface::Stone);
        for z in [105., 109., 113.] {
            b.banner(vec3(x, 4.45, z), W, 1.8, 3.22);
        }
    }
}

pub fn casting(b: &mut Builder) {
    arch(b, vec3(-99.94, 10., 99.5), E, 3.6, 2.74, 0.33);
    band(b, vec3(-99.86, 10.28, 99.5), E, 8.3);
    for z in [87., 110.] {
        b.banner(vec3(-100., 9.5, z), E, 2.65, 4.4);
    }
    // The fires are behind iron bars. A cast bell cools in its mould
    // opposite each furnace, well clear of the pin's approach.
    for z in [90., 99.5, 109.] {
        let c = vec3(-115.9, 4.7, z);
        b.solid(Mat::StoneDeep, c - vec3(0.2, 0., 2.56), c + vec3(1.4, 8.8, 2.56));
        b.solid(Mat::StoneDeep, c + vec3(0., 8.8, -1.6), c + vec3(1., 12.3, 1.6));
        for y in [0.5, 5.4, 8.7] {
            band(b, c + vec3(1.44, y, 0.), E, 5.9);
        }
        b.show(Mat::Ember, c + vec3(1.39, 1., -1.65), c + vec3(1.44, 3.32, 1.65));
        arch(b, c + vec3(1.49, 3.4, 0.), E, 1.78, 1.18, 0.21);
        for i in -5..=5 {
            block(b, c + vec3(1.5, 2.16, 0.31 * i as f32), vec3(0.05, 1.18, 0.064), IRON);
        }
        b.level.lamps.push(PointLight {
            pos: c + vec3(2.7, 2., 0.),
            color: vec3(2., 0.59, 0.23),
            radius: 8.,
        });
        if z != 99.5 {
            let p = vec3(-106., 4.7, z);
            b.buf(Mat::StoneDeep, p)
                .lathe(Frame3::at(p), &[(2., 0.), (2., 0.44), (1.87, 0.56), (0., 0.56)], 20, true);
            b.buf(Mat::Gold, p).lathe(
                Frame3::at(p),
                &[(1.62, 0.56), (1.77, 0.68), (1.51, 0.88), (0.96, 1.7), (0.77, 2.58), (0.59, 2.82), (0., 2.94)],
                24,
                true,
            );
            round_hull(b, p, 1.95, 0.58);
            round_hull(b, p, 1.45, 1.38);
            round_hull(b, p, 0.89, 2.9);
        }
    }
}
