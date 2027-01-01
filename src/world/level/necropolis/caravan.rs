//! Caravanserai at the outlet of the cistern. Small drifts accumulate
//! against the lee side of each wall and spill into the lower courts.
use super::{carving::*, *};
use crate::world::terrain::hash;
use std::f32::consts::TAU;

pub(super) fn drift(b: &mut Builder, p: Vec3, x: f32, z: f32, seed: i32) {
    // Under eight centimetres of sand over the encoded walking surface.
    let g = b.buf(Mat::Ground, p);
    let f = |u: f32, v: f32| {
        let s = (u - 0.5) * 2.;
        let t = (v - 0.5) * 2.;
        let a = seed as f32 * 1.17 + s * 3.17 + t * 2.71;
        let h =
            0.084 - s * s * 0.154 - t * t * 0.16 + 0.017 * a.sin() + 0.006 * (t * 14. + a).sin();
        p + vec3(s * x, h, -t * z)
    };
    g.tint = vec3(0.97, 0.73, 0.43);
    g.surface(19, 12, f);
    g.tint = Vec3::ONE;
    let g = b.buf(Mat::Rock, p);
    for i in 0..17 {
        let a = hash(i, seed, 0) * TAU;
        let d = vec3(x * a.cos(), 0., z * a.sin());
        let q = p + d * (0.61 + hash(i, seed, 24) * 0.29);
        let r = 0.046 + hash(seed, i, 10) * 0.128;
        g.tint = vec3(0.8, 0.74, 0.84) * (0.81 + hash(i, seed, 2) * 0.4);
        g.lathe(
            Frame3::yaw(q, a),
            &[(r, -0.035), (r * 0.87, r * 0.27), (0., r * 0.48)],
            5,
            false,
        );
    }
    g.tint = Vec3::ONE;
}
pub(super) fn build(b: &mut Builder) {
    cliffs::strata(b, vec3(96., -1.21, -44.), Z, 88.39, 16.51, 2.61, 198);
    cliffs::strata(b, vec3(52., -1.24, -31.6), X, 25.7, 17.82, 2.42, 562);
    cliffs::strata(b, vec3(141., -2.7, -31.1), -X, 25.74, 22.34, 2.43, 670);
    let c = vec3(79.5, 0., -40.92);
    for k in [-1., 1.] {
        let front = c + X * 7.97 * k;
        pylon(b, front, Z, 14.72 + k * 1.74, 4.61, 488);
        let awning = c + X * k * 5.26 + Y * (12. + k * 1.83) + Z * 3.27;
        art::standard(b, awning, Z, 7.39, 0.71, PLUM);
        let a = c + X * k * 3.38 + Z * 1.42;
        sunrise::brazier(b, a);
    }
    let shrine = c + Z * 0.52;
    idol::jackal(b, shrine, Z, 0.64);
    let sh = vec3(113., 0., -39.26);
    terraces::shade(b, sh, Z, 6.82, 9.71, 8.63, PLUM);
    terraces::shade(b, vec3(119.4, 0., -16.7), -Z, 5.21, 6.17, 4.43, LAPIS);
    let gate = vec3(128., 0., -12.75);
    cliffs::arch(b, gate, -Z, 9.71, 1.1, 346);
    cliffs::arch(b, vec3(128., 6., 14.), -Z, 9.36, 0.97, 136);
    for k in [-1., 1.] {
        let c = vec3(128. + k * 8.2, 0., -14.44);
        obelisk(b, c, 15.2 + k * 2.11, 1.27, -Z);
        art::standard(b, c - Z * 1.5 + Y * 9.62, -Z, 4.42, 0.93, PLUM);
        let q = vec3(128. + k * 5.44, 6., 25.08);
        terraces::papyrus(b, q, 11.81, 0.94, PLUM);
        let n = -X * k;
        for t in [1.6, 21.44] {
            let p = vec3(128. + 5.81 * k, 11.18, t);
            frieze(b, p, n, 12.32, 555);
            art::standard(b, p + n * 0.31 - Y * 0.43, n, 2.51, 0.94, LAPIS);
        }
    }
    for (i, (x, z)) in [
        (56., -27.),
        (61., -32.92),
        (68., -24.18),
        (95.26, -37.86),
        (96.81, -19.78),
        (112.48, -18.79),
        (115.76, -37.68),
        (131.34, -40.11),
        (137.7, -29.27),
        (136., -16.49),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 0., z);
        let seed = 114 + 35 * i as i32;
        palm_tree(
            b,
            p,
            8.81 + 7.11 * hash(i as i32, 357, 7),
            4.19 + hash(i as i32, 32, 79) * 1.81,
            seed,
        );
        reef(b, p, vec3(2.43, 2.32, 2.41), seed);
        cliffs::rim(b, p, 1.71, seed + 15);
        drift(b, p, 6.31, 4.57, seed);
    }
    // The river mouth on the opposite wall is a scale model of the
    // two discs just crossed. Its track turns left toward the chain.
    let at = vec3(128., 6.02, 51.);
    ring(b, at, Y, 2.51, 0.086, Mat::Gold);
    for k in [-1., 1.] {
        let p = vec3(128. + k * 6.33, 6., 53.67);
        terraces::papyrus(b, p, 10.11, 1.14, JADE);
        let a = p + Y * 7.31 - Z * 1.28;
        art::standard(b, a, -Z, 3.45, 0.72, LAPIS);
        let bend = vec3(128. + k * 1.76, 6.04, 43. - 1.76 * k);
        rod(b, at + X * k * 1.76, bend, 0.064, JADE);
        rod(b, bend, bend.with_x(113.89), 0.073, BRASS);
    }
    let cap = vec3(128., 16.22, 53.67);
    b.solid_at(Mat::StoneDeep, Frame3::at(cap), vec3(7.58, 1.19, 1.51));
    frieze(b, cap - Z * 2.01, -Z, 14.21, 459);
    let altar = vec3(128., 11.82, 56.77);
    disk(b, altar, -Z, 1.51);
    ring(b, altar + Z * 0.11, -Z, 2.69, 0.11, Mat::Gold);
    ring(b, altar + Z * 0.07, -Z, 3.37, 0.17, Mat::Trim);
    for (i, (x, z)) in [
        (116.4, 33.4),
        (139.21, 36.3),
        (141.67, 48.67),
        (115.46, 54.41),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, 6., z);
        palm_tree(b, p, 12.61 + 1.06 * i as f32, 6.24, 610 + i as i32);
        cliffs::rim(b, p, 1.48, 851 + i as i32);
        reef(b, p, vec3(1.84, 1.77, 2.31), 879 + i as i32);
    }
    for k in [-1., 1.] {
        let a = vec3(103., 12.02, 43. + 5.72 * k);
        frieze(b, a, -Z * k, 14.8, 425);
        art::standard(b, a - Z * k * 0.38 - Y * 0.71, -Z * k, 5.4, 1.29, PLUM);
        let bottom = vec3(92.16, 0., 43. + 4.36 * k);
        terraces::papyrus(b, bottom, 9.32, 0.94, LAPIS);
        cliffs::rim(b, bottom, 1.09, 140);
    }
    for (i, p) in [
        vec3(-47., -3., -27.),
        vec3(-61., -3., -10.),
        vec3(-80., -3., -19.),
        vec3(-45., -3., 31.),
        vec3(-69., 6., 46.),
        vec3(-77., 6., 68.),
        vec3(-46., 6., 65.),
        vec3(-17., 21., 152.),
        vec3(-35., 21., 171.),
        vec3(35., 21., 176.),
        vec3(141., 6., 41.),
        vec3(88., 0., -30.),
        vec3(119., 0., -20.),
        vec3(127., 0., -31.),
    ]
    .into_iter()
    .enumerate()
    {
        drift(b, p, 6.61, 4.63, 243 + i as i32);
    }
}
