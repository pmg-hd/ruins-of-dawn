//! The approach is the remains of a rural aqueduct, with an abandoned
//! fold beneath the first bell. The sluice house and mill still have roofs.
use super::super::super::town;
use super::*;

fn hillside(b: &mut Builder) {
    for (i, (x, y, z, r)) in [
        (-8., -0.55, 5., 3.8),
        (7.4, -0.43, 8., 3.7),
        (-9.4, 0.3, 14., 5.15),
        (9.3, 0.81, 14., 5.),
        (-9.3, 2.45, 21., 5.2),
        (9., 2.6, 21., 4.6),
        (-7., 3.64, 26.4, 6.1),
        (-2., 4.86, 32., 5.6),
        (15.4, 5.47, 33.2, 6.3),
    ]
    .into_iter()
    .enumerate()
    {
        let p = A + vec3(x, y, z);
        garden::crag(b, p - Y * 1.12, r * 0.76, i as f32);
        garden::bed(b, p, r, 1271 + i as u32, false);
        if i % 3 == 2 {
            terrain::tree(b, p + X * x.signum() * 2., 5.4, 3.75, 0.75, 1921 + i as u32);
        }
    }
    // The left wall is down to its spring line, opposite a surviving
    // round window. The loose voussoirs are real pieces of limestone.
    let window = A + vec3(5.81, -1., 3.29);
    bay(b, window, X, 9.6, 8.04, 4., 1.32, 4.7);
    let lip = window + Y * 8.1;
    b.show_at(
        Mat::Frieze,
        Frame3::at(lip),
        vec3(0.76, 0.25, 5.05),
        Vec3::ONE,
    );
    terrain::hanging_vines(
        b,
        lip - Z * 4.64 - X * 0.72,
        lip + Z * 4.64 - X * 0.72,
        -X,
        3.4,
        1812,
    );
    for i in 0..5 {
        let p = A + vec3(-5.64, 0., i as f32 * 2.21 - 0.77);
        let h = [5.1, 4.18, 2.74, 1.83, 3.12][i];
        b.solid_at(
            Mat::Stone,
            Frame3::at(p + Y * (h * 0.5 - 0.31)),
            vec3(0.74, h * 0.5 + 0.32, 1.13),
        );
        let f = Frame3 {
            at: p + Y * h,
            rot: Quat::from_rotation_x(i as f32 * 0.045 - 0.07),
        };
        b.show_at(Mat::PavingDeep, f, vec3(0.88, 0.21, 1.2), Vec3::ONE);
        if i == 1 || i == 4 {
            terrain::hanging_vines(
                b,
                p + Y * h + X * 0.88 - Z,
                p + Y * h + X * 0.88 + Z,
                X,
                2.63,
                1910 + i as u32,
            );
        }
    }
    for i in 0..15 {
        let p = A + vec3(
            -4.66 + terrain::hash(i, 1, 2) * 1.1,
            0.06,
            0.5 + terrain::hash(i, 2, 3) * 9.3,
        );
        let size = 0.19 + terrain::hash(i, 13, 9) * 0.37;
        let g = terrain::boulder(p, vec3(1.21, 0.76, 1.1) * size, i * 12 + 48);
        b.buf(Mat::Rock, p).append(&g, Mat4::IDENTITY);
    }
    let oak = A + vec3(-1.1, 3.7, 30.44);
    let arch = Frame3::at(oak + Y * 4.41);
    b.buf(Mat::StoneDeep, oak)
        .arch(arch, 6.62, 1.12, 2., -0.08, 2.15);
    b.buf(Mat::Marble, oak)
        .arch(arch, 6.31, 0.19, 2.27, -0.112, 2.11);
    for side in [-1., 1.] {
        let p = oak + X * side * 3.85;
        let h = if side < 0. { 6. } else { 4.45 };
        b.solid_at(
            Mat::Stone,
            Frame3::at(p + Y * (h * 0.5 - 1.2)),
            vec3(0.75, h * 0.5 + 1.22, 1.08),
        );
        b.show_at(
            Mat::Marble,
            Frame3::at(p + Y * h),
            vec3(0.88, 0.25, 1.23),
            Vec3::ONE,
        );
    }
    terrain::hanging_vines(
        b,
        oak - X * 3.1 + Y * 6.7 - Z * 1.1,
        oak + Y * 8.1 - Z * 1.1,
        -Z,
        2.88,
        742,
    );
}

fn belfry(b: &mut Builder) {
    let base = J + Z * 9.;
    let bell = base + Y * 11.1;
    for s in [-1., 1.] {
        let p = base + X * 3.25 * s;
        b.solid_at(Mat::Stone, Frame3::at(p + Y * 5.3), vec3(0.83, 7.15, 1.26));
        b.show_at(
            Mat::Marble,
            Frame3::at(p + Y * 11.),
            vec3(1., 0.35, 1.44),
            Vec3::ONE,
        );
        b.show_at(
            Mat::PavingDeep,
            Frame3::at(p + Y * 0.67),
            vec3(1.13, 0.7, 1.51),
            Vec3::ONE,
        );
        b.hull_at(
            Frame3::at(p + Y * 0.67),
            vec3(1.065, 0.68, 1.465),
            Surface::Stone,
        );
        let h = p + Y * 7.47;
        b.banner(h - Z * 1.44, -Z, 1.1, 3.92);
        terrain::hanging_vines(
            b,
            h - Z * 1.6 - X * 0.66,
            h - Z * 1.6 + X * 0.67,
            -Z,
            2.98,
            1543,
        );
    }
    b.solid_at(
        Mat::PavingDeep,
        Frame3::at(base + Y * 7.),
        vec3(4.43, 0.88, 1.69),
    );
    b.show_at(
        Mat::Frieze,
        Frame3::at(base + Y * 6.47),
        vec3(4.56, 0.28, 1.83),
        Vec3::ONE,
    );
    b.buf(Mat::Stone, base)
        .arch(Frame3::at(bell), 4.84, 1.43, 2.45, 0., PI);
    b.buf(Mat::Marble, base)
        .arch(Frame3::at(bell), 4.72, 0.26, 2.69, 0., PI);
    b.buf(Mat::Gold, base).lathe(
        Frame3::at(bell),
        &[
            (1.39, -1.64),
            (1.44, -1.48),
            (1.04, -1.22),
            (0.89, -0.5),
            (0.84, 0.52),
            (0.49, 0.84),
            (0.22, 0.88),
            (0.21, 1.2),
        ],
        24,
        true,
    );
    b.buf(Mat::Wood, base)
        .tube(&[bell + Y * 2.5, bell - Y * 2.03], 0.13, 0.17, 10);
    b.buf(Mat::Gold, base)
        .cylinder(Frame3::at(bell - Y * 2.1), 0.26, 0.31, 0.49, 12);
    // Follow the transmission from the wheel to the retractable crossing.
    for end in [J + X * 11.6 + Z * 6.3, J - X * 8. + Z * 7.4] {
        let a = base - Z * 2.41;
        let mid = a.lerp(end, 0.5);
        b.buf(Mat::Gold, mid).tube(
            &[a + Y * 0.24, mid + Y * 0.17, end + Y * 0.29],
            0.084,
            0.085,
            7,
        );
        b.solid_at(
            Mat::Wood,
            Frame3::at(end + Y * 0.42),
            vec3(0.19, 0.55, 0.22),
        );
    }
    let pen = J - X * 10.84;
    for i in 0..7 {
        let q = pen + Z * ((i as f32 - 3.) * 2.21);
        b.solid_at(Mat::Wood, Frame3::at(q + Y * 0.55), vec3(0.13, 0.87, 0.14));
        if i == 6 || i == 2 {
            continue;
        }
        for y in [0.58, 1.03] {
            let at = q + Y * y;
            b.hull_at(
                Frame3::at(at + Z * 1.1),
                vec3(0.074, 0.08, 1.08),
                Surface::Wood,
            );
            b.buf(Mat::Wood, q)
                .tube(&[at, at + Z * 2.21], 0.094, 0.074, 9);
        }
    }
}

fn intake(b: &mut Builder) {
    let central = K + Z * 9.;
    let spring = central + Y * 6.8;
    b.buf(Mat::StoneDeep, central)
        .arch(Frame3::at(spring), 9.1, 0.73, 2.02, 0., PI);
    b.buf(Mat::Gold, central)
        .arch(Frame3::at(spring), 8.86, 0.12, 1.88, -0.021, PI + 0.021);
    for s in [-1., 1.] {
        let q = central + X * 7.29 * s;
        bay(b, q - Y * 1.42, Z, 5.51, 8.78, 3.04, 0., 5.55);
        if s < 0. {
            terrain::hanging_vines(
                b,
                q + Y * 7.42 - Z * 0.63 - X * 2.8,
                q + Y * 7.42 - Z * 0.63 + X * 2.8,
                -Z,
                3.8,
                823,
            );
            continue;
        }
        terrain::waterfall(b, q + Y * 3.88 - Z * 0.59, -Z, 2.98, 3.69, 0.95);
        let trench = q - Z * 2.45;
        for t in [-1., 1.] {
            b.show_at(
                Mat::PavingDeep,
                Frame3::at(trench + X * t * 1.78),
                vec3(0.31, 0.58, 2.0),
                Vec3::ONE,
            );
        }
        b.show_at(
            Mat::Stone,
            Frame3::at(trench - Z * 1.96),
            vec3(2.04, 0.61, 0.35),
            Vec3::ONE,
        );
        b.water_rect(
            vec2(trench.x - 1.56, trench.z - 1.88),
            vec2(trench.x + 1.56, trench.z + 1.85),
            trench.y + 0.39,
            0.52,
        );
        terrain::hanging_vines(
            b,
            q + Y * 7.42 - Z * 0.63 - X * 2.8,
            q + Y * 7.42 - Z * 0.63 + X * 2.8,
            -Z,
            3.8,
            822,
        );
    }
    for j in -4..=4 {
        let angle = j as f32 * 0.29;
        let d = vec3(angle.sin(), angle.cos(), 0.);
        b.buf(Mat::Gold, spring)
            .tube(&[spring + Y * 0.21, spring + d * 4.62], 0.077, 0.054, 8);
    }
    ring(b, spring + Y * 1.44, X, Y, 1.06, 0.12, Mat::Gold);
    lantern(b, spring + Y * 4.65, 3.15, false);
}

fn mill(b: &mut Builder) {
    let rear = L - Z * 6.69;
    b.solid_at(
        Mat::Plaster,
        Frame3::at(rear + Y * 3.),
        vec3(8.64, 3.61, 0.42),
    );
    for sign in [-1., 1.] {
        let side = rear + X * 8.32 * sign;
        for i in 0..4 {
            let q = side + Z * 4.42 * i as f32;
            b.solid_at(Mat::Wood, Frame3::at(q + Y * 3.28), vec3(0.29, 3.82, 0.32));
            if i != 3 {
                b.buf(Mat::Wood, q)
                    .tube(&[q + Y * 4.58, q + Z * 1.84 + Y * 6.62], 0.19, 0.16, 8);
            }
        }
        b.show_at(
            Mat::Wood,
            Frame3::at(side + Z * 6.69 + Y * 6.74),
            vec3(0.39, 0.31, 7.42),
            Vec3::ONE,
        );
        let p = rear + X * 4.69 * sign;
        town::pane(b, p + Z * 0.47 + Y * 1.04, Z, 2.6, town::Pane::Flowers);
        lantern(b, p + Z * 3.34 + Y * 6.76, 2.85, false);
    }
    for i in 0..4 {
        let p = rear + Z * 4.42 * i as f32 + Y * 6.9;
        b.show_at(Mat::Wood, Frame3::at(p), vec3(8.83, 0.28, 0.29), Vec3::ONE);
    }
    b.show_at(
        Mat::Wood,
        Frame3::at(L + Y * 7.32),
        vec3(8.64, 0.18, 7.06),
        Vec3::ONE,
    );
    town::roof(
        b,
        vec2(L.x - 8.73, L.z - 6.8),
        vec2(L.x + 8.73, L.z + 6.69),
        L.y + 7.44,
        1.1,
        0.65,
    );
}

pub(super) fn build(b: &mut Builder) {
    hillside(b);
    belfry(b);
    intake(b);
    mill(b);
}
