//! Guardian of the western court. The forepaws cradle the treadle.
//! The masks on the patrol are miniature versions of this idol.
use super::super::shapes::Buf;
use super::{carving::*, *};

pub(super) fn jackal(b: &mut Builder, p: Vec3, n: Vec3, r: f32) {
    let s = Y.cross(n);
    let at = |x: f32, y: f32, z: f32| p + (s * x + Y * y + n * z) * r;
    let navy = vec3(0.23, 0.27, 0.41);
    let coat = vec3(0.31, 0.37, 0.49);
    let mut stone = Buf {
        tint: coat,
        ..Default::default()
    };
    let mut gold = Buf::default();
    let mut glaze = Buf::default();
    // Torso and neck. The large profile is lathed in the vertical
    // plane. There are two marble flanks and a broad cloisonné collar.
    let disk = |g: &mut Buf, c: Vec3, profile: &[(f32, f32)]| {
        let v = profile
            .iter()
            .map(|&(x, y)| (x * r, y * r))
            .collect::<Vec<_>>();
        g.lathe(Frame3::at(c), &v, 16, true);
    };
    disk(
        &mut stone,
        p,
        &[
            (2.63, -0.24),
            (2.79, 0.77),
            (2.88, 2.28),
            (2.27, 3.11),
            (1.87, 3.36),
            (1.51, 5.13),
            (1.27, 6.13),
            (0., 6.14),
        ],
    );
    for (i, c) in [BRASS, TURQUOISE, LAPIS, BRASS, TURQUOISE, BRASS]
        .into_iter()
        .enumerate()
    {
        let t = i as f32;
        let y = 2.29 + t * 0.29;
        let width = 3.01 - 0.192 * t;
        glaze.tint = c;
        disk(
            &mut glaze,
            p,
            &[
                (width, y),
                (width - 0.018, y + 0.064),
                (width - 0.144, y + 0.28),
                (width - 0.32, y + 0.28),
            ],
        );
    }
    for k in [-1., 1.] {
        stone.tint = navy;
        stone.tube(
            &[
                at(2.03 * k, -0.26, 1.76),
                at(2.03 * k, 0.89, 1.92),
                at(1.86 * k, 2.78, 1.04),
            ],
            1.13 * r,
            0.92 * r,
            10,
        );
        stone.tint = coat;
        stone.bevel_box(
            Frame3::yaw(at(2.47 * k, 0.52, 4.25), dir_yaw(n)),
            vec3(0.83, 0.74, 3.41) * r,
            0.44 * r,
        );
        gold.bevel_box(
            Frame3::yaw(at(2.47 * k, 0.55, 5.96), dir_yaw(n)),
            vec3(0.903, 0.83, 0.36) * r,
            0.31 * r,
        );
        for f in [-1., 0., 1.] {
            let x = 2.47 * k + f * 0.63;
            stone.tube(
                &[at(x, 0.46, 6.51), at(x, 0.55, 7.78), at(x, 0.27, 8.07)],
                0.48 * r,
                0.34 * r,
                9,
            );
            gold.tube(
                &[at(x, 0.48, 8.13), at(x, 0.19, 8.61)],
                0.18 * r,
                0.027 * r,
                8,
            );
        }
    }

    // Long angular profile, flared ears, and a gilded brow.
    stone.tint = coat;
    disk(
        &mut stone,
        at(0., 0., 0.34),
        &[
            (0.88, 4.27),
            (1.68, 4.91),
            (2.11, 5.88),
            (2.04, 6.43),
            (1.49, 7.31),
            (0.84, 7.68),
            (0., 7.73),
        ],
    );
    stone.tint = navy;
    stone.tube(
        &[at(0., 5.84, 0.91), at(0., 5.41, 2.27), at(0., 5.24, 4.18)],
        1.42 * r,
        0.76 * r,
        10,
    );
    stone.tint = vec3(0.13, 0.13, 0.22);
    stone.tube(
        &[at(0., 5.42, 4.02), at(0., 5.48, 4.69)],
        0.66 * r,
        0.49 * r,
        8,
    );
    stone.tint = navy;
    stone.tube(
        &[at(0., 4.53, 0.99), at(0., 4.43, 2.53), at(0., 4.46, 4.08)],
        1.01 * r,
        0.57 * r,
        10,
    );
    for k in [-1., 1.] {
        stone.tint = navy;
        stone.tube(
            &[
                at(1.16 * k, 6.27, -0.34),
                at(1.73 * k, 7.88, -0.18),
                at(2.19 * k, 10.12, 0.),
                at(2.26 * k, 11.48, 0.02),
            ],
            0.96 * r,
            0.087 * r,
            6,
        );
        glaze.tint = UMBER;
        glaze.tube(
            &[
                at(1.56 * k, 7.31, 0.35),
                at(1.82 * k, 8.26, 0.38),
                at(2.232 * k, 11.19, 0.12),
            ],
            0.49 * r,
            0.034 * r,
            5,
        );
        gold.tube(
            &[
                at(1.35 * k, 7.37, 0.831),
                at(1.83 * k, 8.96, 0.44),
                at(2.25 * k, 11.42, 0.13),
            ],
            0.101 * r,
            0.066 * r,
            6,
        );
        let eye = at(1.095 * k, 6.08, 2.12);
        gold.tube(
            &[
                at(0.44 * k, 6.22, 2.40),
                at(1.14 * k, 6.57, 2.02),
                at(1.97 * k, 6.57, 1.34),
            ],
            0.175 * r,
            0.093 * r,
            9,
        );
        glaze.tint = TURQUOISE;
        glaze.tube(
            &[
                at(0.69 * k, 5.77, 2.25),
                at(1.29 * k, 5.72, 2.09),
                at(2.21 * k, 6.04, 1.23),
            ],
            0.09 * r,
            0.053 * r,
            6,
        );
        stud(b, eye, (n + s * k * 0.37).normalize(), 0.268 * r);
        gold.tube(
            &[
                at(1.31 * k, 4.75, 1.73),
                at(0.96 * k, 4.76, 2.87),
                at(0.657 * k, 4.78, 4.13),
            ],
            0.081 * r,
            0.041 * r,
            7,
        );
        glaze.tint = LAPIS;
        glaze.tube(
            &[
                at(1.67 * k, 5.65, 0.61),
                at(2.24 * k, 4.14, 0.31),
                at(2.86 * k, 2.37, 0.41),
            ],
            0.52 * r,
            0.74 * r,
            9,
        );
        for j in 0..5 {
            let t = 0.35 + j as f32 * 0.134;
            let at = at(k * (1.67 + t * 1.19), 5.65 - t * 3.28, 0.52);
            gold.tube(
                &[at - Y * 0.067 * r, at + Y * 0.067 * r],
                0.723 * r,
                0.692 * r,
                11,
            );
        }
    }
    disk(&mut gold, p, &[(0.48, 7.57), (0.58, 7.81), (0., 8.13)]);
    let c = at(0., 8.14, 0.53);
    ring(b, c, n, 0.86 * r, 0.116 * r, Mat::Gold);
    stud(b, c, n, 0.57 * r);
    let bib = at(0., 2.49, 3.13);
    ring(b, bib, n, 0.61 * r, 0.138 * r, Mat::Gold);
    stud(b, bib, n, 0.425 * r);
    // The inset solar disks need backing even on the smaller drowned
    // guardians. A diver can stand on the tip of either nose.
    for (centre, radius) in [(c, 0.93), (bib, 0.68)] {
        stone.tube(
            &[centre - n * r * 0.73, centre + n * r * 0.07],
            r * radius,
            r * radius,
            18,
        );
    }
    stone.bevel_box(
        Frame3::yaw(at(0., 5.47, 4.52), dir_yaw(n)),
        vec3(0.45, 0.46, 0.39) * r,
        0.091,
    );
    b.mesh_hull(&stone, Surface::Stone);
    b.mesh_hull(&gold, Surface::Stone);
    b.buf(Mat::Marble, p).append(&stone, Mat4::IDENTITY);
    b.buf(Mat::Gold, p).append(&gold, Mat4::IDENTITY);
    b.buf(Mat::Cloth, p).append(&glaze, Mat4::IDENTITY);
}

pub(super) fn court(b: &mut Builder) {
    jackal(b, vec3(-63., 6., 69.92), -Z, 1.01);
    let crown = vec3(-63., 6., 74.85);
    pylon(b, crown, -Z, 19.73, 7.61, 715);
    for k in [-1., 1.] {
        let x = -63. + k * 7.57;
        obelisk(b, vec3(x, 6., 68.44), 13.31 + 2.11 * k, 1.05, -Z);
        palm_tree(
            b,
            vec3(x + 2.17 * k, 6., 68.32),
            14.1 - 2.41 * k,
            5.02,
            if k < 0. { 511 } else { 763 },
        );
        sunrise::brazier(b, vec3(-63. + k * 4.44, 6., 63.47));
        let corner = vec3(-46., 6., 58. + k * 10.95);
        pylon(b, corner + X * 5.97, -X, 13.43 + k * 2.46, 3.53, 833);
        palm_tree(b, corner, 11.49 + k * 2.76, 4.98, 662);
        cliffs::rim(b, corner, 1.22, 120);
        let top = vec3(-43.8, 15.68, 58. + k * 7.09);
        art::standard(b, top, -X, 7.92, 0.98, PLUM);
        rod(b, top - X * 1.28, top + X * 5.98, 0.13, BRASS);
    }
    for (i, p) in [
        vec3(-80., 6., 68.15),
        vec3(-73.14, 6., 45.31),
        vec3(-56.61, 6., 44.19),
        vec3(-86., 6., 51.83),
    ]
    .into_iter()
    .enumerate()
    {
        let j = 54 + i as i32 * 4;
        reef(b, p, vec3(2.34, 1.79, 2.07), j);
        palm_tree(b, p - X * 0.27, 12.65 + i as f32, 5.34, j + 1);
        cliffs::rim(b, p + Z * 1.54, 1.41, j + 2);
        cliffs::rim(b, p + X * 1.86, 1.26, j + 3);
    }
    let altar = vec3(-63., 6.017, 61.6);
    ring(b, altar, Y, 2.51, 0.054, Mat::Gold);
    ring(b, altar, Y, 3.76, 0.071, Mat::Trim);
    for i in 0..29 {
        let t = i as f32 * PI / 28. + PI * 0.5;
        let ray = X * t.sin() + Z * t.cos();
        rod(
            b,
            altar + ray * 2.62,
            altar + ray * 3.62,
            0.048,
            if i % 2 == 0 { JADE } else { BRASS },
        );
    }
    let c = vec3(-78., 6., 67.76);
    obelisk(b, c, 16.26, 1.56, -Z);
    frieze(b, vec3(-60.23, 11.18, 42.13), Z, 23.34, 315);
    frieze(b, vec3(-79., 14.18, 71.9), -Z, 16.4, 431);
    frieze(b, vec3(-87.89, 13.41, 57.), X, 29.66, 633);
    // Ribbons of stone lead out of the yard and reappear in the dart hall.
    for k in [-1., 1.] {
        let a = vec3(-59.41, 6.028, 58. + 2.16 * k);
        rod(b, a, a + X * 21.69, 0.059, TURQUOISE);
        rod(
            b,
            a + Z * k * 0.29,
            a + Z * k * 0.29 + X * 21.69,
            0.038,
            BRASS,
        );
        for x in [-22.4, -16.41] {
            let p = vec3(x, if x < -20. { 3.25 } else { 3. }, 58. + k * 4.64);
            let seed = 521 + (x * 4. * k) as i32;
            reef(b, p, vec3(1.21, 1.32, 1.69), seed);
            cliffs::rim(b, p, 1.07, seed);
            art::standard(b, p + Y * 7.45 + Z * k * 1.17, -Z * k, 5.82, 1.23, LAPIS);
        }
    }
}
