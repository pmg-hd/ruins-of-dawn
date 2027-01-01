//! The gate of the two horizons. The first beam falls onto the stone
//! held in the air by the little brick below the paired towers.
use super::{carving::*, *};

pub(super) fn build(b: &mut Builder) {
    let entry = vec3(0., 8., -42.);
    for (i, k) in [-1., 1.].into_iter().enumerate() {
        let s = X * k;
        let a = entry + s * 9.08 + Z * 0.21;
        pylon(b, a, -Z, 21.81, 4.93, 571 + i as i32);
        let cleft = entry + s * 10.39 - Z * 24.6;
        let marker = cleft + Y * 0.26;
        obelisk(b, marker, 17.34, 1.55, -Z);
        let wing = vec3(7.27 * k, 14., -80.82);
        reef(b, wing - s * 0.41, vec3(1.57, 2.18, 1.73), 606 + i as i32);
        for j in 0..3 {
            let top = vec3(
                k * (9.38 + 0.73 * (j % 2) as f32),
                8.,
                -61.8 + 5.31 * j as f32,
            );
            let id = 311 + i as i32 * 112 + j;
            if j != 1 || k > 0. {
                palm_tree(b, top, 12.27 + 2.06 * (i + j as usize) as f32, 5.91, id);
            }
            reef(
                b,
                top - s * 0.96 - Y * 0.22,
                vec3(1.81, 1.63, 2.46),
                id + 103,
            );
        }
        let sill = vec3(11.88 * k, 16.42, -54.);
        frieze(b, sill, -s, 17.24, 501 + i as i32);
        art::standard(
            b,
            a + Y * 17.21 + s * 3.37 - Z * 3.16,
            -Z,
            13.73,
            0.63,
            PLUM,
        );
        let top = vec3(7.16 * k, 24.07, -78.);
        let bottom = vec3(k * 6.34, 13.45, -80.93);
        let mut post = super::super::shapes::Buf::default();
        post.tube(&[bottom, top], 0.32, 0.253, 9);
        b.mesh_hull(&post, Surface::Wood);
        b.buf(Mat::Wood, top).append(&post, Mat4::IDENTITY);
        art::standard(b, top - s * 0.82, -Z, 4.24, 0.96, LAPIS);
        rod(b, top + s * 0.68, top - s * 2.34, 0.12, BRASS);
        // A dry rib points down to the shaded pomegranate bed.
        let root = vec3(5.71 * k, 8.18, -53.9);
        for j in -2..=2 {
            let foot = root + Z * j as f32 * 0.77;
            let id = 241 + j + 8 * i as i32;
            super::super::craft::flora::tuft(b, foot, 1.67, id);
            super::super::craft::flora::orchid(b, foot + s * 0.49, 1.24, vec3(1., 0.41, 0.28), id);
        }
        let flame = entry + s * 3.24 - Z * 3.22;
        brazier(b, flame);
        // Both short returns look back through the same arch.
        let arch = vec3(6.7 * k, 4., -14.);
        pylon(b, arch + s * 1.74, -Z, 14.71, 3.76, 17 + i as i32);
        art::standard(b, arch + Y * 12.93 - Z * 2.87, -Z, 9.12, 1.12, PLUM);
        reef(
            b,
            vec3(8.81 * k, 4., -22.01),
            vec3(2.71, 2.19, 2.73),
            814 + i as i32,
        );
        palm_tree(b, vec3(10.19 * k, 4., -32.11), 16.53, 6.41, 872 + i as i32);
    }
    let bridge = vec3(0., 19.8, -42.71);
    stonework(
        b,
        bridge,
        -Z,
        vec3(5.83, 1.91, 1.36),
        0.145,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    frieze(b, bridge - Y * 1.32 - Z * 1.4, -Z, 10.12, 416);
    disk(b, bridge + Y * 0.42 - Z * 1.49, -Z, 1.56);
    let sun = vec3(0., 26.57, -42.22);
    for k in [-1., 1.] {
        let low = bridge + X * 2.63 * k + Y * 1.88;
        let top = low + Y * 7.62 + X * 1.66 * k;
        let frame = low.lerp(top, 0.48) - X * 0.63 * k;
        b.buf(Mat::Gold, sun)
            .tube(&[low, frame, top], 0.47, 0.04, 10);
    }
    b.buf(Mat::Gold, sun)
        .tube(&[sun - Y * 5.15, sun], 0.19, 0.28, 8);
    ring(b, sun, -Z, 3.1, 0.19, Mat::Gold);
    ring(b, sun, -Z, 2.61, 0.071, Mat::Trim);
    stud(b, sun, -Z, 2.84);
    let sill = vec3(0., 15.88, -14.);
    stonework(
        b,
        sill,
        -Z,
        vec3(6.33, 1.42, 1.67),
        0.19,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    frieze(b, sill - Z * 1.72, -Z, 11.57, 89);
    for z in [-23.61, -63.08, -88.53] {
        let p = vec3(
            0.,
            if z < -82. {
                14.
            } else if z < -32. {
                8.
            } else {
                4.
            },
            z,
        );
        for (i, r) in [1.34, 1.72, 2.98].into_iter().enumerate() {
            ring(
                b,
                p + Y * 0.025,
                Y,
                r,
                0.041,
                if i == 1 { Mat::Trim } else { Mat::Gold },
            );
        }
    }
}
pub(super) fn brazier(b: &mut Builder, p: Vec3) {
    let mut pot = super::super::shapes::Buf::default();
    pot.lathe(
        Frame3::at(p),
        &[
            (0.48, -0.13),
            (0.48, 0.25),
            (0.26, 0.47),
            (0.19, 1.32),
            (0.63, 1.67),
            (0.71, 1.85),
            (0.42, 1.79),
            (0., 1.55),
        ],
        12,
        true,
    );
    b.mesh_hull(&pot, Surface::Stone);
    b.buf(Mat::Gold, p).append(&pot, Mat4::IDENTITY);
    // Fire follows the air pass. Only the bronze bowl is a solid surface.
    b.level.fires.push(super::super::build::Fire {
        pos: p + Y * 1.81,
        size: 0.94,
        color: vec3(1., 0.53, 0.18),
        light: 1.91,
    });
}
