//! The tree is the central room. The tangled roots carry an aqueduct,
//! the first landing sits in the crotch and the arch above the drip
//! line frames the stair that grows on the way back from the feeders.
use super::*;
use terrain::hash;

fn cluster(b: &mut Builder, at: Vec3, scale: f32, seed: i32) {
    let show = vec3(0.92, 0.37, 0.16).lerp(vec3(1., 0.68, 0.14), hash(seed, 51, 1));
    for i in 0..4 {
        let p = at + vec3(hash(seed, i, 2) - 0.5, -0.09, hash(seed, i, 3) - 0.5) * scale;
        tuft(b, p, (0.56 + hash(seed, i, 6) * 0.61) * scale, seed + 7 * i);
        if i % 2 == 0 {
            orchid(
                b,
                p,
                (0.37 + 0.33 * hash(seed, i, 1)) * scale,
                show,
                seed + i,
            );
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    // The eastern spring emerges from the fork of the broken tree.
    let spring = GLADE + X * 21.63 + Z * 4.66 + Y * 10.35;
    let snag = spring + X * 0.51;
    trunk(
        b,
        &[
            snag.with_y(-17.) + Z * 4.,
            snag - Y * 5.4 - X * 2.27,
            snag,
            snag + Y * 9. + X * 3.78,
        ],
        4.33,
        2.7,
        BARK,
    );
    terrain::far_tree(b, snag + Y * 7.2, 24., 16., 0.16, 0.47, 159);
    for (j, p) in [
        GLADE + X * 6.91 - Z * 1.42,
        GLADE + X * 1.2 + Z * 9.87,
        GLADE + X * 0.68 + Z * 15.15,
    ]
    .into_iter()
    .enumerate()
    {
        let q = snag + Z * (j as f32 - 1.) * 2.4;
        trunk(
            b,
            &[
                p - Y * 8.,
                p - Y * 1.2,
                p.lerp(q, 0.32) + Y * 2.8,
                q - Y * 2.,
                q + Y * 2.13,
            ],
            1.21,
            0.67,
            BARK,
        );
        cluster(b, p + Y * 0.16, 1.21, 51 + j as i32);
    }
    terrain::hanging_vines(
        b,
        snag - X * 15.4 + Z * 0.77 - Y * 2.11,
        snag - X * 3.16 + Z * 0.79 - Y * 1.98,
        Z,
        3.64,
        381,
    );
    for (j, (p, h, r)) in [
        (GLADE - X * 7.71 + Z * 1.4, 12.81, 7.64),
        (vec3(-14.87, 7.2, -29.), 16., 6.11),
        (vec3(-5.19, 8.33, -24.22), 13., 7.35),
        (vec3(-13.3, 8.83, -14.96), 19., 11.43),
    ]
    .into_iter()
    .enumerate()
    {
        terrain::tree(b, p - Y * 1.78, h, r, 0.32, 180 + j as u32);
        cluster(b, p - X * 0.41, 2.13, 71 + j as i32);
        let heel = p - Y * 0.63 + Z * 2.54;
        terrain::rock(b, heel, vec3(2.01, 1.71, 2.46), 395 + j as i32);
        tuft(b, heel + Y * 1.28, 1.65, 345 + j as i32);
    }
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let side = X * s;
        let heel = B + side * 10.8 + Z * 14.1;
        let ankle = heel - side * 1.52 + Y * 5.41;
        let fork = heel + side * 1.66 + Y * (13.2 + 2.64 * s) + Z * 3.7;
        let elbow = heel - side * 1.16 + Y * 22. + Z * 6.;
        let crown = heel + side * 7.3 + Y * 35.6 + Z * 4.52;
        trunk(
            b,
            &[
                heel.with_y(-17.),
                heel - Y * 2.14 - side * 3.21,
                ankle,
                fork,
                elbow,
                crown,
            ],
            4.74,
            2.14,
            BARK,
        );
        terrain::far_tree(
            b,
            crown - Y * 5.41,
            15.1,
            18.24 + 4.7 * s,
            0.25,
            0.56,
            891 + i as u32,
        );
        for j in 0..5 {
            let delta = j as f32 - 2.;
            let foot = heel + side * (delta * 1.58) - Z * (6. + hash(i as i32, j, 3) * 3.96);
            let toe = ankle + side * (delta * 1.95) - Z * 2.32;
            trunk(
                b,
                &[
                    foot.with_y(-14.),
                    foot - Y * 1.71,
                    foot.lerp(toe, 0.36) + Y * 0.63,
                    toe,
                    fork - Z * 1.7 + side * delta,
                    elbow + side * delta,
                ],
                1.21,
                0.59,
                BARK * (1. + delta * 0.076),
            );
            cluster(b, foot + Y * 0.42 - Z * 0.67, 1.67, 191 + 3 * i as i32 + j);
        }
        let p = B + side * 4.81 + Z * 11.62;
        trunk(
            b,
            &[p - Y * 8.2, p - Y * 1.2, p + Y * 4.77 + side * 0.43, fork],
            2.08,
            0.93,
            BARK,
        );
        // Arch from each half. The through line below carries no
        // uprights, so the approach and the descending basket stay free.
        let near = B + side * 4.8 + Y * 10.34 + Z * 15.32;
        let middle = B + Y * 13.43 + Z * 15.41;
        trunk(
            b,
            &[
                p + Y * 1.88,
                near - Y * 3. + side * 0.92,
                near,
                middle,
                middle - side * 3. + Y * 1.6,
                elbow,
            ],
            1.06,
            1.47,
            BARK,
        );
        let cusp = middle - side * 3.63 + Y * 1.31;
        trunk(
            b,
            &[ankle, near + Z * 1.09, near + Y * 2.13, cusp, elbow],
            1.52,
            0.73,
            BARK,
        );
        for j in 0..4 {
            let q = near.lerp(middle, 0.15 * j as f32);
            let d = Z * (1.42 + 0.06 * j as f32);
            pendant(
                b,
                q - d,
                0.91 + 0.5 * hash(j, i as i32, 42),
                0.34 + 0.24 * hash(j, 36, 11),
            );
            cluster(b, q + Y * 1.19, 1.64, 530 + i as i32 * 46 + j);
        }
        let a = near - Z * 1.06 - Y * 0.82;
        terrain::hanging_vines(b, a, a + side * 7. + Y * 2.53, -Z, 3.51, 605 + i as u32);
        let d = B + side * 5.22 + Z * 16.;
        terrain::waterfall(b, near - Y * 1.32 + Z * 1.1, Z, 1.51, 33.84, 1.61);
        b.level.lamps.push(PointLight {
            pos: d + Y * 4.1 - Z * 2.1,
            color: vec3(0.93, 0.55, 0.23),
            radius: 9.63,
        });
        let q = N + side * 7.67 - Z * 3.71;
        let stem = q - Y * 11. - Z * 6.2 + side * 2.65;
        trunk(
            b,
            &[
                stem.with_y(-15.),
                stem,
                q - Y * 1.76,
                q + Y * 5.1 + side * 0.72,
                q + side * 5.89 + Y * 16.2 - Z * 3.,
            ],
            2.66,
            1.27,
            BARK,
        );
        let head = q + side * 5.71 + Y * 15.21 - Z * 3.;
        terrain::far_tree(b, head - Y * 3., 13.21, 11.72, 0.19, 0.43, 472 + i as u32);
        trunk(
            b,
            &[stem, q - Y * 5.4 - Z * 4.13, q - Y * 1.23 - Z * 6.29],
            1.62,
            0.88,
            BARK,
        );
        trunk(
            b,
            &[stem, q - Y * 3.7 + Z * 6.27, q - Y * 0.73 + Z * 13.28],
            1.36,
            0.89,
            BARK,
        );
        let root = N + side * 6.83 + Z * 6.77;
        trunk(
            b,
            &[
                root.with_y(-16.) + side * 6.,
                root - Y * 6.7,
                root,
                root + side * 2.38 + Y * 6.5,
                head,
            ],
            1.27,
            0.67,
            BARK,
        );
        cluster(b, root - Z * 1.32, 2.44, 372 + i as i32);
        let crown = N + side * 4.41 + Y * 6.32;
        trunk(
            b,
            &[
                head,
                q + Y * 9.71,
                crown,
                N + Z * 3.11 + Y * 8.66,
                N - side * 4.61 + Z * 9.28 + Y * 10.,
            ],
            1.86,
            0.64,
            BARK,
        );
        terrain::hanging_vines(
            b,
            crown - Z * 3.21,
            crown + Z * 4.78,
            -side,
            3.43,
            782 + i as u32,
        );
        pendant(b, crown, 1.39, 1.01);
    }
    // The suspended fruit is visible from the first bend and from
    // either side of the fig when the leaves come up.
    let fruit = B + vec3(0., 13.51, 13.8);
    pendant(b, fruit, 2.27, 1.41);
    let base = B + vec3(0., 8.71, 13.68);
    b.level.lamps.push(PointLight {
        pos: base,
        color: vec3(1.54, 0.81, 0.39),
        radius: 11.72,
    });
}

pub(super) fn pendant(b: &mut Builder, top: Vec3, len: f32, r: f32) {
    let p = top - Y * len;
    b.buf(Mat::Wood, top)
        .tube(&[top + Y * 0.23, p], 0.072, 0.065, 6);
    let f = Frame3::at(p);
    b.buf(Mat::Ember, p).lathe(
        f,
        &[
            (0., -1.62 * r),
            (0.54 * r, -0.91 * r),
            (0.63 * r, -0.52 * r),
            (0.43 * r, -0.21 * r),
            (0., 0.),
        ],
        11,
        true,
    );
    for j in 0..6 {
        let a = j as f32 * PI / 3.;
        let s = vec3(a.sin(), 0., a.cos());
        b.buf(Mat::Trim, p).tube(
            &[
                p,
                p + s * 0.68 * r - Y * 0.41 * r,
                p + s * 0.57 * r - Y * 1.03 * r,
                p - Y * 1.64 * r,
            ],
            0.091 * r,
            0.033 * r,
            5,
        );
    }
}
