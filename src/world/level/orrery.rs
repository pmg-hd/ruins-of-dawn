//! A fixed observatory. The relative positions of the lenses and stars
//! depend on the apparatus and the viewer, independent of sky animation.
use super::{
    build::*,
    heights::{self, Device, crossing, lift, span},
    shapes::{Buf, Frame3},
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{UseKind, physics::Surface, terrain},
};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
mod architecture;
mod flight;
mod funicular;
pub(crate) use funicular::PROMPT as CAR_BRAKE;
mod garden;
mod mechanisms;
mod net;
mod ridge;
mod valley;

// The meridian is the main return stair, visible across the flooded court.
// Checkpoint indices and the order of the two suns stay compatible with old runs.
const A: Vec3 = vec3(-52., 12., -52.);
const J: Vec3 = vec3(-52., 20., 0.);
const B: Vec3 = vec3(0., 26., 0.);
const K: Vec3 = vec3(52., 20., 0.);
const C: Vec3 = vec3(104., 14., 0.);
const L: Vec3 = vec3(104., 20., -72.);
const D: Vec3 = vec3(52., 28., -72.);
const M: Vec3 = vec3(0., 32., 52.);
const E: Vec3 = vec3(-52., 38., 52.);
const N: Vec3 = vec3(-52., 44., 104.);
const F: Vec3 = vec3(0., 50., 104.);
const O: Vec3 = vec3(52., 54., 104.);
const G: Vec3 = vec3(52., 60., 52.);
const H: Vec3 = vec3(104., 66., 52.);
const DRAIN: Vec3 = vec3(104., 14., -55.);
const UPPER: Vec3 = vec3(-88., 41., 52.);
const RADIUS: f32 = 2.48;
const FOLD: Vec3 = vec3(-52., 20., -5.);
const ROOST: Vec3 = vec3(0., 26., -6.);

pub(crate) fn nest(bats: bool) -> Vec3 {
    if bats { ROOST } else { FOLD }
}

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Orrery,
        sky_top: vec3(0.09, 0.26, 0.58),
        sky_horizon: vec3(1., 0.84, 0.71),
        ambient: vec3(0.58, 0.62, 0.84),
        sun_dir: vec3(0.6, -0.47, -0.66),
        sun_color: vec3(1., 0.85, 0.62),
        fog_color: vec3(0.55, 0.72, 0.83),
        fog_density: 0.0068,
        ..super::sky::outdoors()
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.orrery";
    ridge::build(b);
    mechanisms::controls(b);
    for i in 0..5 {
        let q = stop(i);
        b.usable(
            UseKind::Device(Device {
                prompt: "prompt.eyepiece",
                needs: Some(TrackShoe),
                sets: Some(BirdAligned),
            }),
            q,
            Z,
            false,
        );
        let base = q - Z * 0.9;
        b.hull_at(
            Frame3::at(base + Y * 0.77),
            vec3(0.17, 0.8, 0.18),
            Surface::Wood,
        );
        b.hull_at(
            Frame3::at(base + Y * 1.45 - Z * 0.239),
            vec3(0.205, 0.214, 0.526),
            Surface::Wood,
        );
        b.buf(Mat::Wood, base)
            .tube(&[base, base + Y * 1.45], 0.12, 0.11, 8);
        b.buf(Mat::Trim, base).tube(
            &[base + Y * 1.45 + Z * 0.36, base + Y * 1.45 - Z * 0.82],
            0.17,
            0.29,
            12,
        );
        if i > 0 {
            b.buf(Mat::StoneDeep, q).tube(
                &[stop(i - 1) - Z * 0.91 + Y * 0.22, base + Y * 0.22],
                0.19,
                0.19,
                8,
            );
        }
    }
    // Hairline fracture in the third block, visible without emissive materials.
    let tile = stop(2);
    b.buf(Mat::StoneDeep, tile).tube(
        &[
            tile + vec3(-0.91, 0.021, 0.7),
            tile + vec3(0., 0.021, 0.3),
            tile + vec3(-0.27, 0.021, -0.3),
            tile + vec3(0.56, 0.021, -0.72),
        ],
        0.027,
        0.016,
        6,
    );
    ridge::secrets(b);
    b.item(Pickup::Medkit, M + Z * 6. + Y * 0.55);
    b.item(Pickup::Medkit, vec3(38.44, 15.5, -37.4));
    b.item(Pickup::Medkit, vec3(91., 7.62, -32.));
    observatory(b);
    ridge::clock::build(b);
    garden::build(b);
    architecture::build(b);
}

// A stop is counted from the near end of the rail. Each image has a
// different depth, so parallax separates the wings away from stop three.
fn stop(n: usize) -> Vec3 {
    let u = n as f32 - 2.;
    G + vec3(u * 3.5, 0., -8. + 0.37 * u * u)
}
fn bird() -> [Vec3; 5] {
    [
        vec3(-4.2, 1.65, 0.),
        vec3(-2., 1.07, 0.),
        Vec3::ZERO,
        vec3(2., 1.07, 0.),
        vec3(4.2, 1.65, 0.),
    ]
}
fn viewpoint(at: Vec3) -> Vec3 {
    at + Y * 1.45 - Z * 2.1
}
const DEPTH: [f32; 5] = [1.33, 0.78, 1., 1.24, 0.68];
fn projection() -> [Vec3; 5] {
    let eye = viewpoint(stop(2));
    let shape = bird();
    std::array::from_fn(|i| eye + (shape[i] - Z * 15. + Y * 1.55) * DEPTH[i])
}
pub(crate) use mechanisms::objective;
pub use mechanisms::{Instruments, Optics};
type Keys = BTreeSet<Flag>;

fn ring(b: &mut Builder, origin: Vec3, u: Vec3, v: Vec3, r: f32, width: f32, mat: Mat) {
    let pts: Vec<_> = (0..=56)
        .map(|i| {
            let t = TAU * i as f32 / 56.;
            origin + (u * t.cos() + v * t.sin()) * r
        })
        .collect();
    b.buf(mat, origin).tube(&pts, width, width, 8);
}

// Five independent pieces of the projected image. The stencil is drawn
// on a common plane, then cut and sent to five different focal depths.
// Looking through a different eyepiece breaks the silhouette at the joints.
fn stencil(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let scale = DEPTH[i];
    let sign = if i < 2 { -1. } else { 1. };
    let mut cut = |corners: [(f32, f32); 4], layer: f32| {
        let g = buf(&mut m, Mat::StoneDeep);
        g.tint = vec3(0.11, 0.19, 0.31);
        let pts = corners.map(|(x, y)| (vec3(sign * x, y, 0.) - bird()[i]) * scale + Z * layer);
        g.quad(pts, Z, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    };
    match i {
        2 => {
            cut([(0., 0.41), (1.01, 0.94), (0., -0.43), (-1.01, 0.94)], 0.);
            cut([(-0.3, 0.44), (0., 0.86), (0.39, 0.51), (0., -0.51)], 0.035);
            for s in [-1., 1.] {
                cut(
                    [(0., 0.12), (s * 0.21, -0.1), (s * 0.72, -1.17), (0., -0.67)],
                    0.069,
                );
            }
        }
        1 | 3 => {
            cut([(0.41, 0.19), (1.6, 1.48), (3.12, 1.76), (1.46, 0.45)], 0.);
            cut(
                [(0.88, 0.42), (2.94, 1.58), (2.36, 0.66), (1.52, 0.22)],
                0.037,
            );
            cut(
                [(1.15, 0.36), (1.75, 0.52), (2.15, 0.15), (1.58, 0.08)],
                0.076,
            );
        }
        _ => {
            cut([(2.64, 1.24), (3.06, 1.77), (5.54, 2.22), (4.14, 1.37)], 0.);
            cut(
                [(2.6, 1.24), (3.68, 1.51), (4.68, 1.06), (3.17, 0.92)],
                0.037,
            );
            cut(
                [(2.26, 0.68), (2.97, 1.4), (3.94, 0.67), (2.94, 0.65)],
                0.076,
            );
        }
    }
    let g = buf(&mut m, Mat::Marble);
    for (u, v) in [(X, Y), (Y, -X)] {
        let points = [u * 0.21, v * 0.059, -u * 0.21, -v * 0.059]
            .map(|p| p * scale + Z * if u == X { 0.108 } else { 0.137 });
        g.quad(points, Z, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]], [1.; 4]);
    }
    b.model(m)
}

fn dome(b: &mut Builder, p: Vec3, scale: f32, split: bool) {
    // Tile gores and bronze ribs share one centre, with an open meridian.
    let center = p + Y * if p == B { 10.64 } else { scale * 0.48 };
    let mut roof = Buf::default();
    roof.tint = vec3(0.61, 0.82, 1.0);
    roof.uv_scale = 4.2;
    for i in 0..24 {
        if split && matches!(i % 12, 2 | 3 | 4) {
            continue;
        }
        let a = i as f32 * TAU / 24.;
        let dir = vec3(a.sin(), 0., a.cos());
        let profile: Vec<_> = (0..=14)
            .map(|j| {
                let angle = j as f32 * PI / 29.;
                (angle.cos() * scale, angle.sin() * scale)
            })
            .collect();
        roof.lathe_arc(Frame3::at(center), &profile, 4, true, a, a + TAU / 24.);
        let arch: Vec<_> = profile
            .iter()
            .map(|&(r, h)| center + dir * r + Y * h)
            .collect();
        b.buf(Mat::Trim, center).tube(&arch, 0.19, 0.09, 8);
        if i % 3 == 1 && p != B {
            let foot = p + dir * scale;
            b.hull_at(
                Frame3::at(foot + Y * 2.41),
                vec3(scale * 0.052, 3.13, scale * 0.052),
                Surface::Stone,
            );
            b.buf(Mat::Marble, foot)
                .column(foot - Y * 5., 5. + scale * 0.48, scale * 0.058);
        }
    }
    b.buf(Mat::Tiles, center).append(&roof, Mat4::IDENTITY);
    ring(b, center, X, Z, scale, 0.41, Mat::Trim);
}

fn observatory(b: &mut Builder) {
    mechanisms::instruments(b);
    dome(b, B, 14., true);
    dome(b, H, 11., true);
    let sun = B + Y * 10.;
    for i in 0..5 {
        let a = i as f32 * PI / 5.;
        ring(b, sun, X * a.cos() + Z * a.sin(), Y, 4.4, 0.12, Mat::Trim);
    }
    for (r, a) in [(5., 0.1_f32), (6.2, 0.85), (7.9, -0.59)] {
        ring(b, sun, X, Y * a.sin() + Z * a.cos(), r, 0.21, Mat::Trim);
        b.buf(Mat::Trim, sun).lathe(
            Frame3::at(sun + X * r),
            &[
                (0., -1.2),
                (0.96, -0.62),
                (1.1, 0.),
                (0.96, 0.62),
                (0., 1.2),
            ],
            16,
            true,
        );
    }
    let cap = F + Y * 12.5;
    for (r, mat, w) in [
        (7.3, Mat::Gold, 0.19),
        (7., Mat::Tiles, 0.42),
        (5.87, Mat::Trim, 0.18),
    ] {
        ring(b, cap, X, Z, r, w, mat);
    }
    for i in 0..8 {
        let a = PI * (i as f32 + 1.) / 4.;
        let q = cap + 7. * (X * a.cos() + Z * a.sin());
        let apex = cap + Y * 1.54;
        if i % 2 == 0 {
            b.column(q - Y * 12.61, 12.59, 0.39);
        }
        b.buf(Mat::Wood, q).tube(&[q, apex], 0.28, 0.17, 9);
    }
    b.buf(Mat::Gold, cap)
        .tube(&[cap + Y * 2.54, F + Y * 6.], 0.21, 0.126, 10);
    for p in [G + Y * 9.84] {
        ring(b, p, X, Y, 6.7, 0.34, Mat::Trim);
        ring(b, p, Y, Z, 6.7, 0.28, Mat::Trim);
        for s in [-1., 1.] {
            let start = p + X * 7. * s;
            let pier = start + Z * 3.79;
            b.column(pier - Y * 11., 11., 0.76);
            b.buf(Mat::Gold, pier)
                .tube(&[pier - Y * 2.8, pier - Z * 3.66, pier], 0.225, 0.145, 10);
            b.show_at(
                Mat::Wood,
                Frame3::at(start + Z * 1.84),
                vec3(0.33, 0.17, 2.37),
                Vec3::ONE,
            );
        }
    }
    for (p, flag) in [(L, CrescentRail), (J, TransitStep)] {
        let q = p + Z * 9. + Y * 3.;
        // A stationary axle carries the wheel after its shutter drops.
        let back = q - Z * 1.86;
        if p == L {
            b.solid_at(
                Mat::PavingDeep,
                Frame3::at(q - Z * 0.92 - Y * 2.),
                vec3(3.19, 1.12, 0.24),
            );
        }
        b.solid_at(
            Mat::Wood,
            Frame3::at(back - Y * 1.45),
            vec3(0.31, 1.71, 0.27),
        );
        b.buf(Mat::StoneDeep, back)
            .tube(&[back, q - Z * 0.32], 0.26, 0.22, 12);
        b.hull_at(
            Frame3::at(back + Z * 0.77),
            vec3(0.23, 0.23, 0.77),
            Surface::Stone,
        );
        for sign in [-1., 1.] {
            let foot = back - Y * 2.92 + X * sign * 1.78;
            b.buf(Mat::Wood, back).tube(&[foot, back], 0.19, 0.16, 8);
            let rot = Quat::from_rotation_arc(Y, (back - foot).normalize());
            b.hull_at(
                Frame3 {
                    at: foot.lerp(back, 0.5),
                    rot,
                },
                vec3(0.17, back.distance(foot) * 0.5, 0.17),
                Surface::Wood,
            );
        }
        heights::wheel(b, q, Z, 2.2, flag, false);
        lift(
            b,
            q - Z - Y * 1.8,
            vec3(3., 1.1, 0.37),
            Mat::Stone,
            -Y * 3.,
            flag,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_one_station_superimposes_the_five_points() {
        for i in 0..5 {
            let eye = viewpoint(stop(i));
            let error: f32 = projection()
                .into_iter()
                .zip(bird())
                .map(|(p, q)| {
                    let projected = (p - eye) * (15. / (eye.z - p.z));
                    (projected + Z * 15. - Y * 1.55 - q).length()
                })
                .sum();
            if i == 2 {
                assert!(error < 0.001);
            } else {
                assert!(error > 1.);
            }
        }
    }
}
