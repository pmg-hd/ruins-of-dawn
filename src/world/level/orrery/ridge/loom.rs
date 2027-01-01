//! The lantern maker's loft. The wings can be reached in either order.
//! The roof above the sentries is the quiet route. A lost jump leaves
//! the player among them, with a way back to either foot of the loom.
use super::*;

pub(in crate::world::level::orrery) const HANDS: [Vec3; 3] = [
    vec3(35., 20., -19.),
    vec3(52., 20., 4.5),
    vec3(66., 20.35, -21.),
];

const FLOOR: f32 = 15.;
const SILL: f32 = 20.25;

pub(super) fn build(b: &mut Builder) {
    // The machinery hall sits on a shoulder of limestone. The west stair
    // begins before the landing from the dome, the cellar stair at K.
    let slab = vec3(52., FLOOR, -28.);
    plinth(b, slab, 20., 13., Mat::PavingDeep);
    for x in [39., 52., 65.] {
        let p = vec3(x, FLOOR - 1., -28.);
        garden::crag(b, p, 10., x);
        b.buf(Mat::StoneDeep, p).lathe(
            Frame3::yaw(p, PI / 8.),
            &[(8., -32.), (8., -5.), (9.7, -0.29)],
            8,
            false,
        );
    }
    for x in [32.57, 71.43] {
        b.solid_at(
            Mat::Stone,
            Frame3::at(vec3(x, 15.41, -33.)),
            vec3(0.41, 0.54, 8.),
        );
    }
    stair(b, vec3(26., 23., -3.97), vec3(26., 20., -14.05), 5.2);
    plinth(b, vec3(32.4, 20., -18.), 9.5, 4., Mat::Paving);
    plinth(b, vec3(37., 20., -26.), 4.92, 4., Mat::Paving);
    stair(b, vec3(52., 20., -11.97), vec3(52., 15., -22.03), 5.6);
    // Vaulted front of a working storehouse underneath the two balconies.
    for x in [37., 66.5] {
        let width = if x < 50. { 10. } else { 11. };
        let h = if x < 50. { 20. } else { 20.35 };
        let p = vec3(x, FLOOR, -29.51);
        architecture::bay(b, p, -Z, width - 0.4, h - FLOOR - 1.178, 3.86, 0., 1.72);
        b.solid_at(
            Mat::Stone,
            Frame3::at(vec3(x, FLOOR + 2., -16.28)),
            vec3(width / 2. - 0.29, 2., 0.43),
        );
        for s in [-1., 1.] {
            // The architrave projects into the aisle beyond the cut stone.
            let jamb = p + X * s * 2.1;
            for y in [0.23, 1.56] {
                b.hull_at(
                    Frame3::at(jamb + Y * y),
                    vec3(0.31, 0.15, 0.652),
                    Surface::Stone,
                );
            }
            let q = vec3(x + s * (width / 2. - 1.073), FLOOR, -22.);
            b.column(q - Y * 0.22, h - FLOOR - 0.822, 0.48);
            b.buf(Mat::Wood, q)
                .tube(&[q + Y * 1.97, q + Y * 3.91 - Z * 3.16], 0.21, 0.15, 7);
        }
        // A warm light at the mouth distinguishes the interior from the
        // blue cast of the vault and silhouettes the climbing vines.
        architecture::lantern(b, vec3(x, h - 1.21, -23.32), 0.67, false);
        b.banner(vec3(x - 3.48, h - 1.32, -30.09), -Z, 1.35, 2.72);
    }
    plinth(b, vec3(66.5, 20.35, -22.88), 5.42, 7.12, Mat::Paving);
    net::climb(b, vec3(41.99, 20., -26.8), X, 5.);
    net::climb(b, vec3(67., 20.35, -30.062), -Z, 5.35);

    // Two broken joints in the high beam. Below the pulley housing a
    // mechanic has just enough headroom to slide or crawl under the drum.
    let high = vec3(51.5, SILL, -26.);
    plinth(b, high, 6.72, 1.86, Mat::Wood);
    for s in [-1., 1.] {
        let foot = high + Z * s * 1.65;
        b.solid_at(
            Mat::Wood,
            Frame3::at(foot - X * 0.2 + Y * 1.52),
            vec3(0.26, 1.56, 0.21),
        );
        b.buf(Mat::Gold, foot).tube(
            &[foot - X * 0.2 + Y * 0.64, foot - X * 0.2 + Y * 0.81],
            0.402,
            0.39,
            8,
        );
        for dir in [-1., 1.] {
            let lip = foot + X * dir * 6.49;
            b.buf(Mat::Wood, lip).tube(
                &[lip - Y * 0.39, lip - Y * 1.24 - X * dir * 1.5],
                0.137,
                0.21,
                6,
            );
        }
        let axle = foot - X * 0.2 + Y * 2.36;
        hoop(b, axle + Z * s * 0.24, 1.17, 0.131, Mat::Gold);
        for i in 0..4 {
            let a = i as f32 * PI / 4.;
            let d = X * a.sin() + Y * a.cos();
            b.buf(Mat::Wood, axle).tube(
                &[
                    axle + Z * s * 0.17 - d * 1.19,
                    axle + Z * s * 0.17 + d * 1.19,
                ],
                0.078,
                0.063,
                7,
            );
        }
        b.show_at(
            Mat::Marble,
            Frame3::at(high + X * s * 6.54),
            vec3(0.11, 0.026, 1.81),
            Vec3::ONE,
        );
    }
    let axis = high - X * 0.2 + Y * 2.38;
    strut(
        b,
        Mat::Wood,
        axis - Z * 1.36,
        axis + Z * 1.36,
        1.18,
        1.18,
        20,
    );
    for x in [46., 57.] {
        let pin = vec3(x, 15., -26.);
        b.column(pin - Y * 0.4, 4.42, 0.63);
        b.ring(pin + Y * 3.81, 0.77, 0.17);
    }
    // Shade the mechanic's path from the watch in the lower hall.
    // The long opening in the middle still drops straight to the stalls.
    for s in [-1., 1.] {
        let beam = high + Z * 1.85 * s - Y * 0.76;
        b.solid_at(Mat::Wood, Frame3::at(beam), vec3(9.81, 0.136, 0.13));
        b.show_at(
            Mat::Gold,
            Frame3::at(beam - Z * 0.15 * s),
            vec3(9.84, 0.038, 0.023),
            Vec3::ONE,
        );
        for i in -3..=3 {
            let x = 2.76 * i as f32;
            let at = beam + X * x + Z * 0.94 * s - Y * 0.25;
            let cloth = Frame3 {
                at,
                rot: Quat::from_rotation_x(s * 0.27),
            };
            let half = vec3(1.373, 0.072, 1.04);
            let tint = if i % 2 == 0 {
                vec3(0.24, 0.49, 0.73)
            } else {
                vec3(0.67, 0.86, 0.91)
            };
            b.show_at(Mat::Cloth, cloth, half, tint);
            b.hull_at(cloth, half - vec3(0.037, 0.002, 0.047), Surface::Wood);
            b.show_at(
                Mat::Cloth,
                Frame3::at(at + Z * s * 0.96 - Y * 0.47),
                vec3(1.31, 0.24, 0.046),
                tint,
            );
            let hook = beam + X * x;
            b.buf(Mat::Wood, hook).tube(
                &[hook - Y * 0.71, hook + Z * 1.96 * s - Y * 0.6],
                0.085,
                0.064,
                7,
            );
        }
        for x in [43.37, 59.61] {
            let rail = vec3(x, 19.66, -26. + s * 1.41);
            b.solid_at(Mat::Wood, Frame3::at(rail), vec3(1.61, 0.366, 0.42));
            b.show_at(
                Mat::Trim,
                Frame3::at(rail - Z * s * 0.42),
                vec3(1.62, 0.066, 0.033),
                Vec3::ONE,
            );
        }
    }
    // Remote controls are connected by real cable runs above both floors.
    // The short return only drops into place with the outer vanes latched.
    bridge(
        b,
        vec3(62.74, 20.16, -15.97),
        vec3(62.74, 20.16, -5.61),
        3.8,
        CloudScreen,
    );
    plinth(b, vec3(61.4, 19.94, -5.), 3.16, 1.82, Mat::Stone);
    for (i, p) in [HANDS[0], HANDS[2]].into_iter().enumerate() {
        let s = 2. * i as f32 - 1.;
        let bend = p + Z * 2. + Y * 5.19;
        let target = K + X * (3. * s) + Z * 8.51 + Y * 6.81;
        let heel = p + Z * 2.;
        b.solid_at(
            Mat::Wood,
            Frame3::at(heel + Y * 2.41),
            vec3(0.15, 2.58, 0.14),
        );
        for k in [-1., 1.] {
            let sheave = bend + X * k * 0.24;
            b.buf(Mat::Gold, sheave).tube(
                &[sheave - X * 0.126, sheave + X * 0.126],
                0.35,
                0.35,
                14,
            );
            let end = target + X * k * 0.21;
            b.buf(Mat::Trim, p).tube(
                &[
                    p + Z * 0.89 + Y * 0.44 + X * k * 0.16,
                    heel + Y * 0.11 + X * k * 0.24,
                    sheave + Y * 0.31,
                    sheave.lerp(end, 0.51) - Y * 0.64,
                    end,
                    end - Y * 2.25,
                ],
                0.05,
                0.05,
                7,
            );
        }
        garden::arch(b, heel + Z * 0.31, Z, 5.51);
        b.banner(heel + X * s * 3. + Y * 3.82 - Z * 0.416, -Z, 1.28, 2.79);
    }
    stalls(b);
}

fn stalls(b: &mut Builder) {
    // Staggered cloth screens. Their shadow conceals the side aisle and
    // the cut-outs admit fire down the middle without trapping a patrol.
    let wall = vec3(52., 15., -40.45);
    for i in -1..=1 {
        let foot = wall + X * i as f32 * 12.99;
        architecture::bay(
            b,
            foot,
            Z,
            12.99,
            if i == 0 { 9.4 } else { 7.8 },
            6.,
            1.32,
            4.3,
        );
        terrain::hanging_vines(
            b,
            foot + vec3(-5.2, 7.8, 0.67),
            foot + vec3(-3.78, 7.8, 0.67),
            Z,
            3.58,
            (162 + i) as u32,
        );
        b.show_at(
            Mat::Tiles,
            Frame3::at(foot + Y * 7.86),
            vec3(6.39, 0.21, 0.81),
            Vec3::ONE,
        );
        if i == 0 {
            b.buf(Mat::Frieze, foot)
                .arch(Frame3::at(foot + Y * 4.3), 7.7, 0.82, 1.39, 0., PI);
        }
    }
    for (n, (x, z, len)) in [
        (42., -34., 3.82),
        (54., -31., 2.84),
        (61., -37.81, 1.97),
        (36., -24., 1.59),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, FLOOR, z);
        b.solid_at(
            Mat::Wood,
            Frame3::at(p + Y * 0.28),
            vec3(len + 0.17, 0.33, 0.61),
        );
        for s in [-1., 1.] {
            let post = p + X * s * len;
            b.solid_at(
                Mat::Wood,
                Frame3::at(post + Y * 1.54),
                vec3(0.09, 1.54, 0.11),
            );
            b.ring(post + Y * 2.88, 0.14, 0.09);
        }
        let q = p + Y * 2.81;
        b.buf(Mat::Wood, p).tube(
            &[q - X * (len + 0.16), q + X * (len + 0.16)],
            0.081,
            0.074,
            7,
        );
        let tint = [vec3(0.28, 0.54, 0.78), vec3(0.86, 0.47, 0.21)][n % 2];
        b.show_at(
            Mat::Cloth,
            Frame3::at(p + Y * 1.64),
            vec3(len, 1.15, 0.045),
            tint,
        );
        b.hull_at(
            Frame3::at(p + Y * 1.64),
            vec3(len, 1.15, 0.045),
            Surface::Wood,
        );
        for s in [-1., 1.] {
            let hem = p + X * len * 0.79 * s + Y * 1.64;
            b.show_at(
                Mat::Trim,
                Frame3::at(hem),
                vec3(0.048, 1.16, 0.062),
                Vec3::ONE,
            );
        }
    }
    for (i, x) in [33.2, 70.1].into_iter().enumerate() {
        garden::bed(b, vec3(x, FLOOR, -37.13), 2.63, 3601 + i as u32, false);
        terrain::tree(b, vec3(x, FLOOR, -37.11), 7., 4.2, 0.36, 3819 + i as u32);
    }
    for (a, c, kind) in [
        (
            vec3(44., 15., -23.6),
            vec3(59.5, 15., -23.6),
            SpawnKind::Sentinel,
        ),
        (
            vec3(57., 15., -34.3),
            vec3(48., 15., -34.3),
            SpawnKind::Archer,
        ),
    ] {
        b.sentry(kind, a, 192, Watch::Round(c, a));
    }
    b.trigger(
        Aabb::around(vec3(52., 18., -26.), vec3(22., 5., 13.)),
        Action::Wake(192),
    );
}
