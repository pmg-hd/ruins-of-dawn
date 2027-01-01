//! Match each carved badge to the animal picked out of the original
//! hanging. The easterly screen links its last helm back to the first.
use super::*;
pub(super) struct Houses {
    rotor: usize,
    lights: [usize; 4],
}
pub(super) fn crest(g: &mut Buf, p: Vec3, i: usize, r: f32) {
    let line = |g: &mut Buf, a: &[Vec3], u: f32, v: f32| {
        g.tube(
            &a.iter().map(|d| p + *d * r).collect::<Vec<_>>(),
            u * r,
            v * r,
            7,
        )
    };
    for s in [-1., 1.] {
        let x = X * s;
        if i == 0 {
            line(
                g,
                &[
                    Y * 0.01,
                    x * 0.39 + Y * 0.32,
                    x * 0.77 + Y * 0.41,
                    x * 0.88 + Y * 0.77,
                ],
                0.129,
                0.049,
            );
            for h in [0.37, 0.65] {
                let a = x * h + Y * (h * 0.29 + 0.213);
                line(g, &[a, a + Y * (0.65 - 0.39 * h) - x * 0.08], 0.084, 0.033);
            }
            line(g, &[-Y * 0.11, x * 0.491 + Y * 0.11], 0.115, 0.053);
        } else if i == 1 {
            line(
                g,
                &[
                    -Y * 0.38,
                    x * 0.51 - Y * 0.427,
                    x * 0.712 - Y * 0.284,
                    x * 0.784 + Y * 0.161,
                ],
                0.168,
                0.059,
            );
            line(
                g,
                &[x * 0.21 + Y * 0.316, x * 0.653 + Y * 0.71],
                0.189,
                0.049,
            );
        } else {
            for j in 0..3 {
                let h = j as f32;
                line(
                    g,
                    &[
                        Y * 0.163,
                        x * 0.49 + Y * (0.339 - h * 0.247),
                        x * (1. - h * 0.11) + Y * (0.79 - h * 0.397),
                    ],
                    0.173,
                    0.033,
                );
            }
            line(g, &[-Y * 0.128, x * 0.253 - Y * 0.762], 0.121, 0.079);
        }
    }
    match i {
        0 => line(
            g,
            &[Y * 0.21, -Y * 0.39 - Z * 0.119, -Y * 0.864 - Z * 0.211],
            0.282,
            0.112,
        ),
        1 => {
            line(
                g,
                &[Y * 0.41, -Y * 0.061 - Z * 0.103, -Y * 0.58 - Z * 0.267],
                0.403,
                0.228,
            );
            line(
                g,
                &[-Y * 0.474 - Z * 0.22, -Y * 0.473 - Z * 0.498],
                0.277,
                0.237,
            );
        }
        _ => line(g, &[Y * 0.51, -Y * 0.499 - Z * 0.073], 0.201, 0.173),
    }
}
fn carousel(b: &mut Builder) -> usize {
    let mut m = Model::new();
    for i in 0..3 {
        let rot = Quat::from_rotation_y(-(i as f32) * TAU / 3.);
        let at = rot * (-Z * 0.781);
        part(&mut m, Mat::Trim, [PINE, WINE, INK][i]).bevel_box(
            Frame3 { at, rot },
            vec3(1.297, 1.68, 0.073),
            0.039,
        );
        let mut g = Buf {
            tint: IVORY,
            ..Default::default()
        };
        crest(&mut g, -Z * 1.061, i, 1.027);
        part(&mut m, Mat::Marble, IVORY).append(&g, Mat4::from_quat(rot));
        for k in [-1., 1.] {
            let at = rot * (X * k * 1.224 - Z * 0.919);
            part(&mut m, Mat::Gold, IVORY).bevel_box(
                Frame3 { at, rot },
                vec3(0.052, 1.627, 0.073),
                0.019,
            );
        }
    }
    b.model(m)
}
fn pin(p: Vec3, i: usize) -> Vec3 {
    p + vec3((i as f32 - 1.) * 3.66, 3.125, 9.926)
}
fn gallery(b: &mut Builder, t: signals::Train) {
    let p = t.hub + Z * 11.78;
    solid(
        b,
        Mat::StoneDeep,
        p + Y * 4.463,
        vec3(6.57, 4.831, 0.36),
        IVORY,
    );
    for i in 0..3 {
        let q = pin(t.hub, i);
        tube(b, q - Y * 3.289, q + Y * 2.187, 0.157, Mat::Gold, IVORY);
        for y in [-2.262, 1.874] {
            let h = q + Y * y;
            solid(b, Mat::Stone, h, vec3(1.731, 0.176, 1.623), IVORY);
            ring(b.buf(Mat::Gold, h), h, Y, 1.637, 0.086, 17);
        }
        let head = q + Y * 4.183;
        let ink = if t.key == StagPanel { PINE } else { WINE };
        solid(b, Mat::Cloth, head, vec3(1.483, 1.918, 0.107), ink);
        let mut stamp = Buf {
            tint: INK,
            ..Default::default()
        };
        crest(&mut stamp, head - Z * 0.31, t.end[i] as usize, 1.242);
        cast(b, Mat::Trim, head, &stamp);
        for j in 0..=i {
            let low = q + X * (j as f32 - i as f32 * 0.5) * 0.39 - Z * 1.702 - Y * 2.224;
            ball(b.buf(Mat::Ember, q), low, 0.093);
        }
    }
    for k in [-1., 1.] {
        tube(
            b,
            p + X * k * 6.4 - Z * 1.75,
            p + X * k * 6.4 - Z * 1.75 + Y * 9.547,
            0.592,
            Mat::Stone,
            IVORY,
        );
    }
    masonry::arch(b, p + Y * 8.171 - Z * 1.824, Z, 6.41, 5.3, 0.563, IVORY);
    lamp(b, p + vec3(0., 6.11, -8.26), vec3(3.41, 2.67, 1.63), 10.83);
}
fn corner(i: usize) -> Vec3 {
    X * (if i % 2 == 0 { -1. } else { 1. }) + Y * (if i < 2 { 1. } else { -1. })
}
fn pane(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let s = corner(i);
    let arc: Vec<_> = (0..=16)
        .map(|j| {
            let a = j as f32 * PI / 32.;
            vec3(
                s.x * (a.cos() - 1.) * 2.05,
                s.y * (a.sin() - 1.) * 2.05,
                -0.34,
            )
        })
        .collect();
    for j in 0..16 {
        let h = j as f32 * PI / 8.;
        let d = X * h.cos() + Y * h.sin();
        let c = [LAKE, vec3(0.12, 0.864, 0.8), vec3(0.76, 0.144, 0.37), LAKE][(j + i) % 4];
        part(&mut m, Mat::Cloth, c).tube(&[-Z * 0.048 + d * 0.221, d * 1.732], 0.103, 0.413, 6);
        part(&mut m, Mat::Trim, INK).tube(&[-Z * 0.19, d * 1.957 - Z * 0.117], 0.047, 0.079, 6);
    }
    ring(
        part(&mut m, Mat::Gold, IVORY),
        Vec3::ZERO,
        Z,
        1.958,
        0.077,
        33,
    );
    ball(part(&mut m, Mat::Glow, IVORY), -Z * 0.21, 0.211);
    part(&mut m, Mat::Trim, INK).tube(&arc, 0.251, 0.249, 7);
    let arc: Vec<_> = arc.iter().map(|p| *p - Z * 0.16).collect();
    part(&mut m, Mat::Ember, IVORY).tube(&arc, 0.143, 0.142, 8);
    b.model(m)
}
const GLASS: Vec3 = vec3(0., 5.776, 10.07);
pub(super) fn build(b: &mut Builder) -> Houses {
    for t in &signals::TRAINS[..2] {
        gallery(b, *t);
    }
    let center = C + GLASS;
    solid(
        b,
        Mat::PavingDeep,
        center + Z * 1.26,
        vec3(6.76, 6.27, 0.576),
        INK,
    );
    let mut rim = Buf::default();
    ring(&mut rim, center + Z * 0.26, Z, 5.066, 0.154, 43);
    cast(b, Mat::Gold, center, &rim);
    for i in 0..4 {
        let q = center + corner(i) * 2.05;
        tube(b, q + Z * 0.89, q + Z * 0.046, 1.98, Mat::Trim, INK);
        for j in 0..=i {
            ball(
                b.buf(Mat::Marble, q),
                q + Y * 1.411 + X * (j as f32 - i as f32 * 0.5) * 0.253 - Z * 0.768,
                0.097,
            );
        }
    }
    for k in [-1., 1.] {
        let q = center + X * k * 5.66;
        tube(b, q - Y * 6.31, q + Y * 6.49, 0.525, Mat::Marble, IVORY);
        lamp(
            b,
            q - Z * 3.56,
            if k < 0. { LAKE * 5.1 } else { WINE * 3.8 },
            10.81,
        );
    }
    masonry::arch(b, center + Y * 4.67, Z, 5.66, 6.13, 0.697, IVORY);
    Houses {
        rotor: carousel(b),
        lights: std::array::from_fn(|i| pane(b, i)),
    }
}
impl Houses {
    pub fn draw(&self, c: &Clock, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (n, p) in [K, M].into_iter().enumerate() {
            for i in 0..3 {
                put(
                    self.rotor,
                    pin(p, i),
                    Quat::from_rotation_y(c.turns[n][i] * TAU / 3.),
                );
            }
        }
        for (i, m) in self.lights.iter().enumerate() {
            for center in [C + GLASS, glasshouse::ROSE] {
                put(
                    *m,
                    center + corner(i) * 2.05,
                    Quat::from_rotation_z(c.turns[2][i] * FRAC_PI_2),
                );
            }
        }
    }
}
