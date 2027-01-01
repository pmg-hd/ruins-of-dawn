//! Ribs of a conch shelter the compass. Following the coloured inlay
//! takes the eye around to the horn on the exposed side of the roof.
use super::*;
use stone::*;

fn rib(b: &mut Builder, x: f32, h: f32, w: f32, r: f32) {
    let foot = H + X * x;
    let crown = foot + Y * 3.4;
    for side in [-1., 1.] {
        let p = crown + Z * side * w;
        let mut j = Buf {
            tint: WHITE,
            ..Default::default()
        };
        j.lathe(
            Frame3::at(p),
            &[
                (1.17, -45.),
                (1.22, -6.),
                (0.963, -4.4),
                (1., -3.28),
                (0.78, -2.87),
                (0.61, -2.54),
                (0.44, -0.89),
                (0.61, -0.53),
                (0.69, 0.14),
                (0.52, 0.4),
            ],
            11,
            false,
        );
        b.mesh_hull(&j, Surface::Stone);
        b.buf(Mat::Stone, p).append(&j, Mat4::IDENTITY);
        for (v, d) in [
            (-3., 0.88),
            (-2.62, 0.671),
            (-0.46, 0.62),
            (-0.11, 0.71),
            (0.13, 0.69),
        ] {
            ring(b.buf(Mat::Gold, p), p + Y * v, Y, d, 0.074, 15);
        }
        let a = p - Z * side * 0.99;
        rod(b, Mat::Gold, p - Y * 0.41, a, 0.061, WHITE);
        chain(b, a, a - Y * 0.56);
        buoy(b, a - Y * 0.92, true);
    }
    let at = |i: i32| {
        let a = i as f32 * PI / 32.;
        crown + Y * h * a.sin() + Z * w * a.cos()
    };
    let line: Vec<_> = (0..=32).map(at).collect();
    let frame = b.buf(Mat::Stone, crown);
    frame.tint = WHITE;
    frame.tube(&line, r, r, 13);
    frame.tint = Vec3::ONE;
    for sign in [-1., 1.] {
        let seam: Vec<_> = line.iter().map(|p| *p + X * sign * r * 0.98).collect();
        b.buf(Mat::Gold, foot).tube(&seam, 0.085, 0.085, 7);
    }
    for i in (1..32).step_by(2) {
        let p = at(i) - X * (r - 0.11);
        let t = at(i + 1) - at(i - 1);
        ring(b.buf(Mat::Trim, p), p, t.normalize(), 0.327, 0.051, 10);
        ball(b.buf(Mat::Marble, p), p - X * 0.11, 0.243);
    }
}
fn shell(b: &mut Builder) {
    let point = |u: f32, t: f32| {
        let a = PI * u;
        let v = (t * PI).sin();
        H + X * (-8.26 + t * 16.61)
            + Y * (3.63 + a.sin() * (5.91 + 2.24 * v + 3.62 * t) + 0.28 * (a * 16.).cos())
            + Z * (a.cos() * (6.94 + t * 2.91 + 0.69 * v))
    };
    for i in 0..16 {
        let at = |k: f32, j: i32| point((i as f32 + k) / 16., j as f32 / 14.);
        let dye = match i % 4 {
            0 => SEA,
            1 => vec3(0.159, 0.729, 0.638),
            2 => BLUE,
            _ => vec3(0.058, 0.426, 0.532),
        };
        for j in 0..14 {
            for u in 0..4 {
                let a = u as f32 * 0.25;
                let z = a + 0.25;
                let row = [at(a, j), at(z, j), at(z, j + 1), at(a, j + 1)];
                let n = (row[1] - row[0]).cross(row[3] - row[0]).normalize_or_zero();
                let panel = b.buf(Mat::Marble, row[0]);
                panel.tint = dye;
                panel.quad(
                    row,
                    n,
                    [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
                    [0.93, 0.86, 0.85, 0.94],
                );
                panel.tint = Vec3::ONE;
            }
        }
        let p = at(0., 0);
        let line: Vec<_> = (0..=14).map(|j| at(0., j)).collect();
        b.buf(Mat::Gold, p).tube(&line, 0.184, 0.22, 9);
        for j in [0, 14] {
            b.buf(Mat::Gold, p)
                .tube(&[at(0., j), at(0.5, j), at(1., j)], 0.183, 0.184, 9);
        }
    }
}
fn screen(b: &mut Builder) {
    let p = H + X * 10.81;
    let a = p + Y * 4.68;
    // The gaps between the spokes are narrower than the capsule.
    let mut disk = Buf::default();
    disk.lathe(
        Frame3 {
            at: a,
            rot: Quat::from_rotation_z(-PI / 2.),
        },
        &[(0., -0.236), (4.51, -0.236), (4.51, 0.236), (0., 0.236)],
        32,
        false,
    );
    b.mesh_hull(&disk, Surface::Wood);
    // Blue shutters around the last wheel leave sky between the spokes.
    ring(b.buf(Mat::Gold, p), a, X, 4.39, 0.273, 54);
    ring(b.buf(Mat::Marble, p), a, X, 3.87, 0.222, 60);
    for i in 0..24 {
        let t = i as f32 * TAU / 24.;
        let d = Z * t.cos() + Y * t.sin();
        let v = Z * t.sin() - Y * t.cos();
        let g = b.buf(Mat::Marble, p);
        g.tint = if i % 2 == 0 { RED } else { SEA };
        g.tube(
            &[a + d * 0.84, a + d * 2.56 + v * 0.43, a + d * 3.91],
            0.138,
            0.256,
            8,
        );
        g.tint = Vec3::ONE;
        ring(b.buf(Mat::Gold, p), a + d * 1.46, X, 0.166, 0.044, 10);
        ball(b.buf(Mat::Trim, p), a + d * 4.41 - X * 0.24, 0.136);
    }
    ball(b.buf(Mat::Ember, a), a, 0.831);
    ring(b.buf(Mat::Gold, a), a, X, 0.94, 0.158, 16);
    lamp(b, a - X * 0.91, vec3(1.73, 0.778, 0.25), 10.42);
    solid(b, Mat::Stone, p + Y * 0.439, vec3(0.97, 0.67, 6.79), WHITE);
    for s in [-1., 1.] {
        let q = p + Z * 4.91 * s;
        beam(b, q - Y * 3.47, q + Y * 6.3, 0.303, WHITE);
        beam(b, q + Y * 4.63, a + Z * 3.97 * s, 0.226, WHITE);
        buoy(b, q + Y * 6.78, true);
    }
}
pub(super) fn build(b: &mut Builder) {
    boats::compass(b, H - X * 4.6, 5.41);
    for i in 0..8 {
        let a = H + Z * (i as f32 * 0.889 + 1.91);
        for side in [-1., 1.] {
            rod(
                b,
                Mat::Gold,
                a + X * side * 0.53,
                a + Z * 0.47,
                0.074,
                WHITE,
            );
        }
    }
    rib(b, -8.26, 5.96, 6.94, 0.419);
    rib(b, 8.35, 9.54, 9.85, 0.583);
    shell(b);
    screen(b);
    for (x, z, r, h) in [
        (-10., -7.1, 0.78, 1.91),
        (-9., -8.79, 1.01, 2.54),
        (-6.02, -8.14, 0.706, 1.92),
        (6.3, -8.7, 0.783, 1.47),
    ] {
        boats::cask(b, H + X * x + Z * z, r, h, WHITE);
    }
}
