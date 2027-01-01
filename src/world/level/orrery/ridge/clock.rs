//! The moon sets the giant escapement in motion. Walk the flanks of
//! the cracked clock housing or swing on the exposed hammer shafts.
use super::*;

pub(in crate::world::level::orrery) fn build(b: &mut Builder) {
    let plaza = vec3(0., 23., -53.);
    plinth(b, plaza, 15., 14.3, Mat::PavingDeep);
    garden::crag(b, plaza - Y * 1.26, 15., 282.);
    garden::mosaic(b, plaza, 5.9);
    plinth(b, vec3(-7.46, 27.91, -68.17), 3.77, 3.14, Mat::Paving);
    stair(b, vec3(-9.74, 28., -65.08), vec3(-9.74, 23., -55.6), 3.56);
    plinth(b, vec3(0., 28., -64.), 3.54, 2.11, Mat::Paving);
    plinth(b, vec3(0., 28., -45.52), 3.65, 2.59, Mat::Paving);
    let post = vec3(0., 28., -46.);
    for s in [-1., 1.] {
        let a = post + X * 2.89 * s;
        b.column(a - Y * 5.23, 4.01, 0.61);
        b.buf(Mat::Wood, a)
            .tube(&[a - Y * 3.53, a + Z * 2. - Y * 0.73], 0.19, 0.148, 7);
        let q = vec3(3.02 * s, 26., -64.);
        b.column(q - Y * 4., 4.98, 0.47);
    }
    stair(b, vec3(0., 28., -42.98), vec3(0., 26., -37.39), 4.86);
    landing(b, vec3(3.91, 26., -35.21), 7.89, 2.23, Mat::Stone);
    stair(b, vec3(9., 23., -44.91), vec3(9., 26., -37.35), 3.16);
    walk(b, vec3(0., 26., -33.), B - Z * 12., 5.8, Mat::Paving);
    // These are playable handholds. Each shaft runs into a bronze
    // bearing hanging from a beam. No hook prompt above a hand bar.
    for j in 0..3 {
        let q = vec3(0., 30.6 + 0.16 * j as f32, -59.16 + 3.96 * j as f32);
        let end = X * 2.12;
        b.pole(q - end, q + end);
        let roof = q.with_y(35.48);
        b.solid_at(Mat::Wood, Frame3::at(roof), vec3(7.41, 0.18, 0.19));
        for sign in [-1., 1.] {
            let bearing = q + end * sign;
            b.buf(Mat::Gold, bearing).tube(
                &[bearing - X * 0.19, bearing + X * 0.19],
                0.245,
                0.245,
                12,
            );
            b.buf(Mat::Trim, bearing)
                .tube(&[bearing, roof + sign * end], 0.106, 0.154, 9);
            b.buf(Mat::Wood, bearing).tube(
                &[bearing + Y * 1.3, roof + sign * X * 5.17],
                0.135,
                0.16,
                9,
            );
            b.hull_at(
                Frame3::at(bearing.lerp(roof + sign * end, 0.5)),
                vec3(0.117, (roof.y - q.y) * 0.5, 0.117),
                Surface::Wood,
            );
        }
    }
    let spring = vec3(0., 35.81, -54.);
    let copper = vec3(0.53, 0.82, 0.93);
    // Four stepped, glazed roofs make one lantern with an open crown.
    for j in 0..4 {
        let d = Quat::from_rotation_y(j as f32 * PI * 0.5) * Z;
        let foot = spring + d * 7.46;
        let side = Y.cross(d);
        let front = Frame3::yaw(foot, dir_yaw(d));
        b.buf(Mat::Marble, foot)
            .arch(front, 13.47, 0.84, 1.52, 0., PI);
        // A bead proud of each face follows the archivolt. The springers
        // end before the perpendicular arch meets the corner pier.
        for s in [-1., 1.] {
            let line: Vec<_> = (0..=30)
                .map(|k| {
                    let a = 0.33 + (PI - 0.66) * k as f32 / 30.;
                    foot + d * s * 0.792 + (side * a.cos() + Y * a.sin()) * 6.926
                })
                .collect();
            b.buf(Mat::Gold, foot).tube(&line, 0.096, 0.096, 8);
        }
        for k in 0..8 {
            let t = k as f32;
            let p = foot + Y * (1.09 + t * 0.79) + d * (1.36 - 0.77 * t);
            let frame = Frame3 {
                at: p,
                rot: front.rot * Quat::from_rotation_x(0.78),
            };
            b.show_at(Mat::Tiles, frame, vec3(8.74 - 0.77 * t, 0.18, 0.62), copper);
        }
        let pier = foot + side * 7.46;
        let base = pier.with_y(22.3);
        b.column(base, 13.64, 0.88);
        for h in [1.13, 4.98, 10.13, 13.12] {
            b.ring(base + Y * h, 0.97, 0.16);
        }
        b.banner(pier - d * 1.03 - Y * 0.92, -d, 1.58, 5.71);
        architecture::lantern(b, pier - side * 2.51, 2.62, j % 2 == 0);
    }
    bell(b, spring);
    arcade(b, plaza);
}

fn bell(b: &mut Builder, cap: Vec3) {
    // Flared lip with a return on the inside and a suspended clapper.
    let lip = cap + Y * 0.43;
    b.buf(Mat::Trim, lip).lathe(
        Frame3::at(lip),
        &[
            (2.88, 0.),
            (3.12, 0.14),
            (3.12, 0.34),
            (2.78, 0.61),
            (2.39, 1.18),
            (2.06, 2.86),
            (1.92, 3.91),
            (1.62, 4.35),
            (0.55, 4.68),
            (0.52, 5.37),
            (0.24, 5.37),
            (0.26, 4.36),
            (1.38, 4.12),
            (1.84, 2.81),
            (2.21, 1.14),
            (2.88, 0.),
        ],
        36,
        false,
    );
    for (r, h) in [(3.08, 0.22), (2.48, 1.06), (2.02, 3.21), (1.92, 3.81)] {
        ring(b, lip + Y * h, X, Z, r, 0.094, Mat::Gold);
    }
    b.buf(Mat::Gold, cap).lathe(
        Frame3::at(cap),
        &[
            (0., -1.26),
            (0.46, -0.96),
            (0.49, -0.71),
            (0.14, -0.36),
            (0.15, 7.12),
        ],
        12,
        false,
    );
    b.show_at(
        Mat::Wood,
        Frame3::at(cap + Y * 6.98),
        vec3(4.33, 0.36, 0.47),
        Vec3::ONE,
    );
    ring(b, cap + Y * 7.14, X, Z, 3.64, 0.45, Mat::Frieze);
    let rotor = vec3(-11.32, 29.7, -54.);
    b.buf(Mat::StoneDeep, rotor)
        .tube(&[rotor - X * 3., rotor + X * 0.33], 0.71, 0.72, 10);
    heights::wheel(b, rotor, X, 4.28, MoonAligned, false);
    b.solid_at(
        Mat::Wood,
        Frame3::at(rotor - X * 2.91 - Y * 2.),
        vec3(0.28, 4.9, 0.32),
    );
    for s in [-1., 1.] {
        let brace = rotor - X * 2.91;
        strut(
            b,
            Mat::Wood,
            brace,
            brace + Z * s * 4.3 - Y * 6.77,
            0.27,
            0.32,
            7,
        );
    }
    let other = cap - X * 3.07 + Y * 7.19;
    b.buf(Mat::Trim, cap)
        .tube(&[rotor + Y * 4.27, other], 0.156, 0.134, 8);
}

fn arcade(b: &mut Builder, plaza: Vec3) {
    for j in [-1i32, 0, 1] {
        let foot = plaza + vec3(14.37, 0., 8.73 * j as f32);
        architecture::bay(b, foot, -X, 8.73, 9.71, 5.86, 0.79, 5.83);
        let eave = foot + Y * 9.83;
        b.show_at(
            Mat::Tiles,
            Frame3::at(eave),
            vec3(1.21, 0.23, 4.28),
            Vec3::ONE,
        );
        terrain::hanging_vines(
            b,
            eave - X * 1.11 - Z * 3.6,
            eave - X * 1.11 - Z * 1.64,
            -X,
            5.2,
            (1927 + j) as u32,
        );
    }
    for (i, (x, z)) in [
        (-4.77, -53.46),
        (3.91, -58.81),
        (5.36, -46.63),
        (-9.63, -45.02),
    ]
    .into_iter()
    .enumerate()
    {
        let q = vec3(x, 23., z);
        garden::bed(b, q, 1.89, 1928 + i as u32, false);
        let base = q + X * 0.37;
        b.solid_at(
            Mat::StoneDeep,
            Frame3::at(base + Y * 0.58),
            vec3(0.75, 0.66, 0.83),
        );
        b.solid_at(
            Mat::Marble,
            Frame3::at(base + Y * 1.27),
            vec3(0.87, 0.095, 0.89),
        );
        let mut braziers = Buf::default();
        braziers.lathe(
            Frame3::at(base + Y * 1.36),
            &[
                (0.41, 0.),
                (0.31, 0.32),
                (0.61, 0.59),
                (0.71, 0.71),
                (0., 0.66),
            ],
            14,
            false,
        );
        b.mesh_hull(&braziers, Surface::Stone);
        b.buf(Mat::Gold, q).append(&braziers, Mat4::IDENTITY);
        strut(
            b,
            Mat::Ember,
            base + Y * 2.01,
            base + Y * 2.45,
            0.32,
            0.037,
            8,
        );
    }
    for (x, z) in [(-12., -42.), (11.8, -64.)] {
        let root = vec3(x, 23., z);
        garden::bed(b, root, 3.3, 1967, false);
        terrain::tree(b, root, 9., 5.2, 0.84, 1968);
    }
    // The watch guards the aisles, never the pair of takeoffs overhead.
    for (a, c, kind) in [
        (
            vec3(-8.44, 23., -51.),
            vec3(7.12, 23., -51.),
            SpawnKind::Sentinel,
        ),
        (
            vec3(10., 23., -60.),
            vec3(10., 23., -48.),
            SpawnKind::Archer,
        ),
    ] {
        b.sentry(kind, a, 194, Watch::Round(c, a));
    }
    b.trigger_after(
        Aabb::around(plaza, vec3(15., 7., 16.6)),
        Action::Wake(194),
        Some(MoonAligned),
    );
}
