//! A sundial built into the side of the instrument, open to the wind.
//! From the east staircase the mirror is overhead. From the mirror both
//! halves of the broken gnomon frame the retainer on the north balcony.
use super::*;
pub(in crate::world::level::orrery) const CATCH: Vec3 = vec3(-81., 41., 81.);
// Four ceiling roses share a copper feed from the circular receiver.
pub(in crate::world::level::orrery) const ROSES: [Vec3; 4] = [
    vec3(-96.5, 46., 62.),
    vec3(-96.5, 46., 72.),
    vec3(-96.5, 46., 83.9),
    vec3(-81., 46., 83.9),
];

pub(super) fn build(b: &mut Builder) {
    let floor = vec3(-83., 34., 72.);
    plinth(b, floor, 18., 10., Mat::Paving);
    for x in [-94., -78.] {
        let p = vec3(x, 32.77, 72.);
        b.buf(Mat::PavingDeep, p).lathe(
            Frame3::yaw(p, PI / 8.),
            &[(5.8, -52.), (6.5, -11.), (8.6, -3.), (9.7, 0.)],
            8,
            false,
        );
        ring(b, p - Y * 1.69, X, Z, 9.34, 0.38, Mat::Frieze);
    }
    // Open stair under the square receiver. This route makes the
    // grapple optional and affords a second approach to the sentries.
    stair(b, vec3(-62.78, 38., 59.), vec3(-70., 34., 59.), 3.4);
    plinth(b, vec3(-71.4, 33.93, 60.29), 1.49, 1.93, Mat::Stone);
    plinth(b, vec3(-61.38, 37.93, 59.), 1.46, 1.88, Mat::Paving);
    garden::arch(b, vec3(-71.4, 34., 63.22), Z, 3.93);

    // Blind arcades on the west wall, broken open to reveal the horizon.
    for j in 0..3 {
        let p = vec3(-100.46, 34., 64.94 + j as f32 * 6.65);
        architecture::bay(
            b,
            p,
            X,
            6.65,
            12. + 1.93 * j as f32,
            4.33,
            1.03,
            6.2 + j as f32,
        );
        let sill = p + Y * (11.8 + 1.94 * j as f32);
        b.show_at(
            Mat::Tiles,
            Frame3::at(sill),
            vec3(0.98, 0.26, 3.59),
            Vec3::ONE,
        );
        terrain::hanging_vines(
            b,
            sill + X * 0.84 - Z * 3.1,
            sill + X * 0.84 - Z * 1.65,
            X,
            4.24,
            982 + j,
        );
        for s in [-1., 1.] {
            let rib = p + Z * s * 2.96;
            b.column(rib + X * 0.43 - Y * 0.36, 8.62, 0.31);
            let mut arc = Buf::default();
            arc.tube(
                &[
                    rib + X * 0.48 + Y * 6.5,
                    rib + X * 2.5 + Y * 10.81,
                    rib + X * 4.26 + Y * 11.47,
                ],
                0.39,
                0.224,
                9,
            );
            b.mesh_hull(&arc, Surface::Stone);
            b.buf(Mat::PavingDeep, rib).append(&arc, Mat4::IDENTITY);
        }
    }
    // The circle of hours is also a fighting floor. A guard walks the
    // split in the stone while the bow covers the far corridor.
    let heart = vec3(-82., 34., 69.87);
    for r in [3.2, 4., 4.27] {
        ring(b, heart + Y * 0.014, X, Z, r, 0.055, Mat::Trim);
    }
    for j in 0..16 {
        let a = PI * j as f32 / 8.;
        let d = X * a.sin() + Z * a.cos();
        let p = heart + d * 3.57;
        b.show_at(
            if j % 4 == 0 { Mat::Tiles } else { Mat::Marble },
            Frame3::yaw(p + Y * 0.012, a),
            vec3(0.136, 0.015, 0.335),
            Vec3::ONE,
        );
    }
    for (j, (x, z)) in [
        (-73., 71.6),
        (-84.43, 65.4),
        (-92., 77.6),
        (-77.6, 77.5),
        (-96.5, 65.7),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 34., z);
        let h = if j == 2 {
            5.42
        } else {
            1.54 + 0.47 * (j % 3) as f32
        };
        let mut guard = Buf::default();
        guard.lathe(
            Frame3::yaw(p, PI / 8.),
            &[
                (1.316, -0.07),
                (1.316, 0.29),
                (0.89, 0.56),
                (0.8, h - 0.45),
                (1.07, h - 0.29),
                (0.99, h),
                (0., h),
            ],
            8,
            false,
        );
        b.mesh_hull(&guard, Surface::Stone);
        b.buf(Mat::StoneDeep, p).append(&guard, Mat4::IDENTITY);
        ring(b, p + Y * (h - 0.326), X, Z, 1., 0.078, Mat::Gold);
        if j != 2 {
            garden::bed(b, p + Y * h, 0.67, 1849 + j as u32, false);
        }
    }
    // The upper way. A cracked spine interrupts the procession twice,
    // then turns ninety degrees onto the projecting dial.
    plinth(b, vec3(-91., 41., 63.7), 3.46, 4.22, Mat::PavingDeep);
    net::climb(b, vec3(-87.55, 41., 65.1), X, 7.);
    for (p, rx, rz) in [
        (vec3(-91.49, 41.27, 72.35), 1.48, 1.64),
        (vec3(-90.97, 41., 78.85), 1.92, 2.04),
    ] {
        plinth(b, p, rx, rz, Mat::Tiles);
        for t in [-1., 1.] {
            let rim = p + Z * rz * t * 0.88;
            b.show_at(
                Mat::Gold,
                Frame3::at(rim),
                vec3(rx - 0.1, 0.035, 0.086),
                Vec3::ONE,
            );
            b.buf(Mat::Wood, p).tube(
                &[p - Y * 0.86 + Z * t, p - Y * 4.66 - Z * t * 0.18],
                0.23,
                0.11,
                9,
            );
        }
    }
    b.column(vec3(-91.49, 33.9, 72.35), 6.23, 0.75);
    // Broad ledge reached from a second climb at the rear of the chamber.
    plinth(b, CATCH, 5.26, 5.38, Mat::PavingDeep);
    net::climb(b, vec3(-83., 41., 75.558), -Z, 7.);
    for d in [-X, X] {
        let p = CATCH + d * 4.39 + Z * 4.7;
        b.column(p - Y * 9.8, 15., 0.62);
        b.banner(p + Y * 4.87 - Z * 0.75, -Z, 1.36, 3.81);
        b.buf(Mat::Marble, p)
            .tube(&[p + Y * 2.4, p - d * 2.14 + Y * 5.32], 0.24, 0.169, 9);
        b.solid_at(
            Mat::PavingDeep,
            Frame3::at(p - Y * 5.84 - Z * 8.92),
            vec3(0.55, 4.53, 0.6),
        );
    }
    let lintel = CATCH + Z * 4.7 + Y * 5.29;
    b.solid_at(Mat::Frieze, Frame3::at(lintel), vec3(5.35, 0.24, 0.55));
    hoop(b, CATCH + Z * 3.92 + Y * 3.1, 1.82, 0.215, Mat::Gold);
    hoop(b, CATCH + Z * 3.85 + Y * 3.1, 1.36, 0.154, Mat::Marble);
    route_out(b);
    for (a, c, kind) in [
        (
            vec3(-75., 34., 68.24),
            vec3(-85.36, 34., 68.24),
            SpawnKind::Sentinel,
        ),
        (
            vec3(-95.32, 34., 78.3),
            vec3(-95.32, 34., 68.9),
            SpawnKind::Archer,
        ),
    ] {
        b.sentry(kind, a, 193, Watch::Round(c, a));
    }
    b.trigger(
        Aabb::around(vec3(-83., 37.5, 72.), vec3(19., 5.24, 11.3)),
        Action::Wake(193),
    );
}

fn route_out(b: &mut Builder) {
    let socket = mechanisms::moon_socket();
    let mut pipe = vec![socket, socket.with_y(46.), vec3(-96.5, 46., socket.z)];
    pipe.extend(ROSES);
    pipe.push(CATCH + Z * 3.92 + Y * 3.1);
    b.buf(Mat::Gold, UPPER).tube(&pipe, 0.12, 0.12, 10);
    for p in ROSES {
        ring(b, p, X, Y, 0.87, 0.173, Mat::Gold);
        b.buf(Mat::Rune, p)
            .tube(&[p - Z * 0.12, p + Z * 0.16], 0.79, 0.79, 16);
        if p.x < -90. {
            let foot = p - Y * 12.;
            if p.z > 82. {
                strut(b, Mat::Wood, p, foot - Z * 2.84, 0.21, 0.42, 9);
            } else {
                b.solid_at(Mat::Wood, Frame3::at(p - Y * 6.), vec3(0.17, 6., 0.17));
            }
        }
    }
    b.buf(Mat::Wood, UPPER).tube(
        &[vec3(-96.5, 41., socket.z), vec3(-96.5, 46., socket.z)],
        0.17,
        0.12,
        9,
    );
    // Raising this bridge and the wind gallery at E opens a loop around
    // the mirrors. A player can always return without the upper jumps.
    bridge(
        b,
        vec3(-75.81, 41., 84.),
        vec3(-65.95, 41., 84.),
        3.72,
        BeamReady,
    );
    plinth(b, vec3(-64.1, 40.94, 84.18), 1.94, 2.1, Mat::Tiles);
    stair(b, vec3(-64.1, 41., 86.23), vec3(-64.1, 44., 99.5), 3.46);
    plinth(b, vec3(-64.1, 43.92, 101.87), 1.86, 2.46, Mat::Paving);
    garden::arch(b, vec3(-64.1, 40.92, 86.18), Z, 3.46);
    // A raking stone cornice follows the upper stair above the sweep
    // of the bridge. Three open ribs carry the load down to the drum.
    let a = vec3(-64.1, 41., 86.23);
    let c = vec3(-64.1, 44., 99.5);
    for s in [-1., 1.] {
        let side = X * s * 1.61;
        for (drop, r, mat) in [
            (1.19, 0.25, Mat::StoneDeep),
            (0.61, 0.19, Mat::Tiles),
            (0.23, 0.056, Mat::Trim),
        ] {
            let off = side - Y * drop;
            b.buf(mat, c)
                .tube(&[a + off - Z * 0.37, c + off + Z * 0.64], r, r, 8);
        }
        for j in 0..=2 {
            let cap = a.lerp(c, 0.23 + 0.348 * j as f32) + side - Y;
            b.buf(Mat::Marble, cap).tube(
                &[cap, cap + Z * 2.44 - Y * 3., c + Z * 2.4 - Y * 9.],
                0.21,
                0.381,
                8,
            );
        }
    }
    for (a, c) in [
        (vec3(-64.1, 43., 101.8), vec3(-59., 39., 101.8)),
        (vec3(-70., 33., 59.), vec3(-71., 24., 66.)),
    ] {
        b.buf(Mat::StoneDeep, a).tube(&[a, c], 1.32, 0.83, 8);
    }
    let corner = vec3(-64.1, 41., 84.18);
    for s in [-1., 1.] {
        let p = corner + X * 1.94 * s;
        b.buf(Mat::Stone, p).tube(
            &[
                p - Y * 1.16,
                p - Y * 7.95,
                p - Y * 8.69 + Z * 1.13,
                p + Z * 15. + Y * 1.72,
            ],
            0.46,
            0.46,
            10,
        );
    }
}
