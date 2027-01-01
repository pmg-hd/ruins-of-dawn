//! Three independent clearances in a single sightline. Count the brass
//! lobes on a spoke and look for the corresponding handle.
use super::*;
use stone::*;
pub(super) const LENS: Vec3 = vec3(-42., 24.71, 216.27);
pub(super) const LIGHT: Vec3 = vec3(-28., 43., 223.);
const MAST: Vec3 = vec3(45., 35.7, 217.3);
pub(super) fn wheel(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let r = 4.15 - i as f32 * 1.21;
    let color = [OCHRE, SEA, RED][i];
    let a = PI * 0.5 - (tide::SLOTS[i] as f32) * PI * 0.5;
    let radial = |n: f32| vec3(n.cos(), n.sin(), 0.);
    let g = buf(&mut m, Mat::Marble);
    g.tint = color;
    let gap = 0.41 / r;
    let path: Vec<_> = (0..=40)
        .map(|j| radial(a + gap + (TAU - gap * 2.) * j as f32 / 40.) * r)
        .collect();
    g.tube(&path, 0.42, 0.42, 10);
    for s in [1., -1.] {
        let q = radial(a + gap * s);
        let tip = buf(&mut m, Mat::Trim);
        tip.tube(&[q * (r - 0.44), q * (r + 0.44)], 0.115, 0.115, 7);
        let t = buf(&mut m, Mat::Gold);
        let track: Vec<_> = path
            .iter()
            .map(|p| *p * (1. + s * 0.327 / r) - Z * 0.21)
            .collect();
        t.tube(&track, 0.063, 0.063, 6);
    }
    for j in 0..=i {
        let k = radial(a + PI + 0.284 * (j as f32 - i as f32 * 0.5)) * r;
        ball(buf(&mut m, Mat::Ember), k - Z * 0.393, 0.14);
    }
    for j in 1..16 {
        let unit = radial(a + TAU * j as f32 / 16.);
        let p = unit * r;
        let g = buf(&mut m, Mat::Trim);
        g.tube(&[p - Z * 0.39, p - Z * 0.47], 0.074, 0.065, 8);
        if j % 4 == 0 {
            g.tube(&[p + unit * 0.3, p + unit * 0.49], 0.13, 0.102, 6);
        }
    }
    b.model(m)
}
pub(super) fn ray(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let v = MAST - LIGHT;
    let e = Vec3::new(55., -31., 48.);
    let g = buf(&mut m, Mat::Ember);
    g.tube(&[Vec3::ZERO, v], 0.064, 0.14, 9);
    g.tube(&[v, v + e], 0.119, 0.089, 9);
    for i in 1..=4 {
        ring(g, v * i as f32 / 5., v.normalize(), 0.24, 0.035, 12);
    }
    for i in 0..3 {
        let r = 4.16 - i as f32 * 1.212;
        ring(g, LENS - LIGHT + Y * r, Z, 0.255, 0.091, 17);
    }
    b.model(m)
}
fn tower(b: &mut Builder) {
    let mut wall = Buf {
        tint: WHITE,
        ..Default::default()
    };
    wall.lathe(
        Frame3::at(LIGHT),
        &[
            (7.5, -59.),
            (7.16, -37.),
            (6.7, -30.),
            (6.3, -29.),
            (5.11, -14.),
            (4.29, -6.),
            (4.34, -4.8),
            (5.31, -3.91),
            (5.32, -3.16),
            (3.24, -3.11),
            (0., -3.11),
        ],
        32,
        false,
    );
    b.mesh_hull(&wall, Surface::Stone);
    b.buf(Mat::Plaster, LIGHT).append(&wall, Mat4::IDENTITY);
    for (y, r, hi) in [
        (-29., 6.48, 3.74),
        (-21.7, 5.89, 3.65),
        (-14.62, 5.38, 3.21),
        (-7.81, 4.72, 2.48),
    ] {
        let at = LIGHT + Y * y;
        let g = b.buf(Mat::Marble, at);
        g.tint = RED;
        g.lathe(Frame3::at(at), &[(r, 0.), (r - 0.247, hi)], 32, false);
        g.tint = Vec3::ONE;
        ring(b.buf(Mat::Gold, at), at, Y, r, 0.128, 28);
    }
    for i in 0..18 {
        let a = i as f32 * TAU / 18.;
        let d = vec3(a.cos(), 0., a.sin());
        let p = LIGHT + d * 5.06;
        rod(b, Mat::Trim, p - Y * 3.31, p - Y * 1.9, 0.073, WHITE);
        let q = LIGHT + d * 3.1;
        rod(b, Mat::Gold, q - Y * 3.16, q + Y * 3.1, 0.176, WHITE);
        if i % 3 == 0 {
            rod(
                b,
                Mat::Wood,
                p - Y * 3.9,
                LIGHT + d * 4.47 - Y * 6.24,
                0.251,
                WHITE,
            );
            let pane = LIGHT + d * 5.48 - Y * 16.7;
            b.show_at(
                Mat::Pane,
                Frame3::yaw(pane, dir_yaw(d)),
                vec3(0.79, 1.38, 0.14),
                SEA,
            );
        }
    }
    ring(b.buf(Mat::Gold, LIGHT), LIGHT - Y * 1.98, Y, 5.09, 0.08, 36);
    for j in -5..=5 {
        let y = j as f32 * 0.36;
        let r = 2.42 - y * y * 0.234;
        ring(b.buf(Mat::Gold, LIGHT), LIGHT + Y * y, Y, r, 0.071, 30);
    }
    ball(b.buf(Mat::Ember, LIGHT), LIGHT, 1.75);
    lamp(b, LIGHT, vec3(2.7, 1.12, 0.32), 13.4);
    let g = b.buf(Mat::Marble, LIGHT);
    g.tint = SEA;
    g.lathe(
        Frame3::at(LIGHT),
        &[
            (4.02, 2.81),
            (4.05, 3.22),
            (3.4, 3.91),
            (2.46, 5.31),
            (0.22, 6.28),
            (0., 6.33),
        ],
        24,
        true,
    );
    g.tint = Vec3::ONE;
    rod(
        b,
        Mat::Gold,
        LIGHT + Y * 6.21,
        LIGHT + Y * 9.31,
        0.149,
        WHITE,
    );
    for r in [0.82, 1.23] {
        ring(b.buf(Mat::Trim, LIGHT), LIGHT + Y * 8.41, Z, r, 0.094, 20);
    }
}
pub(super) fn build(b: &mut Builder) {
    tower(b);
    let wall = LENS + Z * 1.26 - Y * 5.71;
    market::plaque(b, wall, 5.63, 11.43, vec3(0.113, 0.183, 0.241));
    let p = LENS + Z * 0.46;
    ring(b.buf(Mat::Gold, p), p, Z, 4.97, 0.164, 48);
    ball(b.buf(Mat::Ember, p), p, 0.79);
    rod(b, Mat::Ember, p, p + Y * 5.26, 0.122, WHITE);
    for k in [-1., 1.] {
        let a = MAST + X * k * 5.78;
        beam(b, a - Y * 23., a + Y * 0.34, 0.284, WHITE);
        beam(b, a, MAST, 0.227, WHITE);
        rod(b, Mat::Trim, a - Y * 3.29, MAST, 0.129, WHITE);
        let q = LENS + Y * 5.21;
        rod(b, Mat::Trim, q, q + X * 0.44 * k + Y * 0.39, 0.103, WHITE);
    }
    for dir in [X, Z] {
        ring(b.buf(Mat::Gold, MAST), MAST, dir, 1.21, 0.128, 20);
    }
    ball(b.buf(Mat::Glow, MAST), MAST, 0.53);
}
