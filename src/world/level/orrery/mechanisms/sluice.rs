//! Two communicating gauges counterweight the mill grates. The float
//! in the tall gauge has to line up with a split brass collar.
use super::*;

const CAP: [u8; 2] = [5, 3];
const TARGET: u8 = 4;
const TAPS: [(&str, f32); 4] = [
    ("prompt.big_tap", -5.4),
    ("prompt.pour_small", -1.6),
    ("prompt.pour_big", 1.6),
    ("prompt.small_tap", 5.4),
];
const STEP: f32 = 0.91;

#[derive(Clone, Debug, Default)]
pub(super) struct Balance {
    level: [u8; 2],
    shown: [f32; 2],
}

impl Balance {
    pub(super) fn restore(open: bool) -> Self {
        if open {
            Self {
                level: [TARGET, 3],
                shown: [TARGET as f32, 3.],
            }
        } else {
            Self::default()
        }
    }
    pub(super) fn tick(&mut self, dt: f32) {
        for (x, n) in self.shown.iter_mut().zip(self.level) {
            *x += (n as f32 - *x).clamp(-dt * 7., dt * 7.);
        }
    }
    pub(super) fn adjust(&mut self, x: f32) -> (bool, bool) {
        let i = usize::from(x > 0.);
        let before = self.level;
        if x.abs() > 3. {
            // A tap alternately fills an empty tank and drains a wet one.
            self.level[i] = if self.level[i] == 0 { CAP[i] } else { 0 };
        } else {
            let transferred = self.level[i].min(CAP[1 - i] - self.level[1 - i]);
            self.level[i] -= transferred;
            self.level[1 - i] += transferred;
        }
        (self.level[0] == TARGET, self.level == before)
    }
}

fn reservoir(i: usize) -> Vec3 {
    DRAIN - Z * 3.68 + X * [-5.4, 5.4][i] + Y * 0.69
}

pub(super) struct Gauges {
    cell: usize,
    float: usize,
}
impl Gauges {
    pub(super) fn pose(&self, s: &Balance, mut put: impl FnMut(usize, Vec3, Quat)) {
        for i in 0..2 {
            let base = reservoir(i);
            let h = s.shown[i];
            for j in 0..h.ceil() as usize {
                let t = (h - j as f32).min(1.);
                put(
                    self.cell,
                    base + Y * (j as f32 * STEP - 0.04 * (1. - t)),
                    Quat::IDENTITY,
                );
            }
            put(self.float, base + Y * h * STEP, Quat::IDENTITY);
        }
    }
}

fn gate(b: &mut Builder, base: Vec3) {
    let mut m = Model::new();
    for i in -5..=5 {
        let p = X * i as f32 * 0.44;
        buf(&mut m, Mat::Gold).tube(&[p - Y * 2.11, p + Y * 2.13], 0.077, 0.085, 8);
        let r = if i % 2 == 0 { 0.18 } else { 0.13 };
        buf(&mut m, Mat::Gold).lathe(Frame3::at(p), &[(0., -0.42), (r, 0.), (0., 0.42)], 6, false);
    }
    for h in [-2.08, -1.64, 1.67, 2.08] {
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Y * h), vec3(2.4, 0.14, 0.16), 0.036);
    }
    heights::moving(
        b,
        m,
        base + Y * 2.04,
        vec3(2.38, 2.16, 0.14),
        Quat::IDENTITY,
        -Y * 4.42,
        MirrorDrain,
    );
    architecture::bay(b, base - Y * 0.58, -Z, 6.44, 8.8, 4.68, 0., 4.77);
}

pub(super) fn build(b: &mut Builder) -> Gauges {
    b.near(DRAIN, 7., Action::Hint("hint.sky_balance"));
    for (prompt, x) in TAPS {
        device(b, DRAIN + X * x, -Z, prompt, Some(CloudScreen), MirrorDrain);
    }
    let middle = DRAIN - Z * 4.12;
    b.solid_at(
        Mat::StoneDeep,
        Frame3::at(middle - Y * 0.36),
        vec3(10.26, 0.41, 1.62),
    );
    b.solid_at(
        Mat::Stone,
        Frame3::at(middle - Z * 1.17 + Y * 3.8),
        vec3(10.26, 3.9, 0.67),
    );
    for (j, cap) in CAP.into_iter().enumerate() {
        let base = reservoir(j);
        let h = cap as f32 * STEP;
        let mut gauge = Buf::default();
        gauge.lathe(
            Frame3::at(base),
            &[
                (1.2, -0.39),
                (1.18, h + 0.24),
                (0.69, h + 0.53),
                (0., h + 0.53),
            ],
            16,
            false,
        );
        b.mesh_hull(&gauge, Surface::Stone);
        let dir = if j == 0 { -1. } else { 1. };
        let at = Frame3::at(base);
        b.buf(Mat::PavingDeep, base).lathe(
            at,
            &[
                (1.53, -0.68),
                (1.53, -0.43),
                (1.22, -0.31),
                (1.27, -0.04),
                (0., -0.04),
            ],
            12,
            false,
        );
        b.buf(Mat::Gold, base).lathe(
            at,
            &[
                (0., h + 0.1),
                (1.28, h + 0.1),
                (1.31, h + 0.28),
                (0.96, h + 0.42),
                (0.69, h + 0.54),
                (0., h + 0.54),
            ],
            16,
            false,
        );
        // Raised curb around each reservoir keeps the sight glass clear.
        b.solid_at(
            Mat::PavingDeep,
            Frame3::at(base - Z * 0.51),
            vec3(1.56, 0.64, 0.93),
        );
        for sign in [-1., 1.] {
            let q = base + X * sign * 1.13;
            b.buf(Mat::Gold, base)
                .tube(&[q - Y * 0.28, q + Y * (h + 0.22)], 0.092, 0.095, 9);
        }
        for i in 0..=cap {
            let q = base + Y * i as f32 * STEP;
            if j == 0 && i == TARGET {
                ring(b, q, X, Z, 1.18, 0.106, Mat::Trim);
                for sign in [-1., 1.] {
                    let end = q + X * sign * 1.23;
                    b.buf(Mat::Ember, q).cylinder(
                        Frame3 {
                            at: end + X * sign * 0.84,
                            rot: Quat::from_rotation_arc(Y, -X * sign),
                        },
                        0.31,
                        0.018,
                        0.84,
                        6,
                    );
                }
            } else {
                ring(b, q, X, Z, 1.12, 0.047, Mat::Gold);
            }
            if i > 0 {
                b.show_at(
                    Mat::Tiles,
                    Frame3::at(q - Y * STEP * 0.5 - Z * 1.18),
                    vec3(0.95, STEP * 0.42, 0.11),
                    Vec3::ONE,
                );
            }
        }
        // A boxed manifold closes the crevice between each vessel
        // and the overhead channel without hiding the visible scale.
        b.solid_at(
            Mat::PavingDeep,
            Frame3::at(base + Y * ((h + 7.13) * 0.5) - Z * 0.69),
            vec3(1.63, (6.43 - h) * 0.5, 0.76),
        );
        b.show_at(
            Mat::PavingDeep,
            Frame3::at(base + Y * 6.72 - Z * 0.69),
            vec3(1.74, 0.059, 0.84),
            Vec3::ONE,
        );
        let pipe = base + Y * (h + 0.61);
        let guide = pipe + X * dir * 2.91;
        let grate = DRAIN + X * dir * 13. - Z * 1.82;
        b.buf(Mat::Gold, base).tube(
            &[
                base + Y * h,
                pipe,
                guide,
                guide + Y * 0.91,
                grate + Y * 6.82,
            ],
            0.21,
            0.15,
            10,
        );
        gate(b, grate);
        let elbow = base - X * dir * 1.11;
        b.solid_at(
            Mat::StoneDeep,
            Frame3::at(middle + X * dir * 3.47 + Y * 1.31 - Z * 0.093),
            vec3(1.16, 1.21, 0.28),
        );
        b.hull_at(
            Frame3::at(middle + X * dir * 2.1 + Y * 3.81 + Z * 0.17),
            vec3(2.16, 3.91, 0.389),
            Surface::Stone,
        );
        for (rise, side) in [(1.62, -1.), (0.51, 1.)] {
            let connector = elbow + Y * rise;
            let q = middle + Z * 0.29 + Y * (0.69 + rise);
            b.buf(Mat::Gold, base).tube(&[connector, q], 0.13, 0.13, 8);
            if side == dir {
                continue;
            }
            for k in [-1., 1.] {
                let pt = q + X * dir * 1.43;
                b.buf(Mat::Trim, pt).tube(
                    &[
                        pt - X * side * 0.51 + Y * k * 0.32 + Z * 0.18,
                        pt + Z * 0.18,
                    ],
                    0.056,
                    0.065,
                    8,
                );
            }
        }
        architecture::lantern(b, middle + X * dir * 8.8 + Y * 7.79, 3.89, true);
    }
    // Bronze pipe cuffs, a recessed shell, and damp masonry tie the
    // two gauges into a fountain house underneath the water mill.
    for h in [0.29, 5.97, 7.18] {
        let p = middle + Y * h - Z * 0.39;
        b.show_at(
            if h == 5.97 { Mat::Frieze } else { Mat::Marble },
            Frame3::at(p),
            vec3(10.51, 0.22, 0.36),
            Vec3::ONE,
        );
    }
    b.solid_at(
        Mat::PavingDeep,
        Frame3::at(middle + Y * 0.55 + Z * 0.08),
        vec3(2.46, 0.94, 0.19),
    );
    b.show_at(
        Mat::PavingDeep,
        Frame3::at(middle + Y * 3.96 - Z * 0.28),
        vec3(4.21, 1.87, 0.34),
        Vec3::ONE,
    );
    b.show_at(
        Mat::Gold,
        Frame3::at(middle + Y * 5.74 + Z * 0.13),
        vec3(4.34, 0.131, 0.546),
        Vec3::ONE,
    );
    let q = middle + Y * 4.33 - Z * 0.04;
    b.buf(Mat::PavingDeep, q)
        .arch(Frame3::at(q), 5.77, 0.49, 1.12, 0., PI);
    for s in [-1., 1.] {
        b.solid_at(
            Mat::PavingDeep,
            Frame3::at(middle + X * s * 9.88 + Y * 3.88 + Z * 1.14),
            vec3(0.44, 4.1, 1.11),
        );
        let base = middle + X * s * 5.5 + Y * 7.44;
        terrain::hanging_vines(
            b,
            base - X * 4.3,
            base + X * 4.3,
            Z,
            1.2,
            if s > 0. { 334 } else { 359 },
        );
        for h in [0.22, 5.93, 7.26] {
            let cap = middle + X * s * 9.88 + Y * h + Z * 1.14;
            b.show_at(
                Mat::Marble,
                Frame3::at(cap),
                vec3(0.59, 0.18, 1.19),
                Vec3::ONE,
            );
        }
    }
    for j in -4..=4 {
        let a = j as f32 * 0.31;
        let d = vec3(a.sin(), a.cos(), 0.);
        b.buf(Mat::Gold, q)
            .tube(&[q - Y * 0.67 + Z * 0.08, q + d * 2.62], 0.13, 0.094, 10);
    }
    ring(b, q - Y * 0.36 + Z * 0.28, X, Y, 0.79, 0.12, Mat::Gold);
    let mut m = Model::new();
    let mut float = Model::new();
    buf(&mut m, Mat::Glow).lathe(
        Frame3::at(Vec3::ZERO),
        &[(1.007, STEP - 0.192), (1.007, STEP - 0.153)],
        20,
        false,
    );
    for k in 0..13 {
        let h = terrain::hash(128, k, 3) * 0.62 + 0.12;
        let d = Quat::from_rotation_y(k as f32 * 2.4) * Z;
        buf(&mut m, Mat::Glow).lathe(
            Frame3::at(d + Y * h),
            &[(0., -0.025), (0.02, 0.), (0., 0.025)],
            5,
            false,
        );
    }
    let water = buf(&mut m, Mat::Marble);
    water.tint = vec3(0.13, 0.87, 0.98);
    water.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., 0.058),
            (0.94, 0.058),
            (1., 0.16),
            (1., STEP - 0.11),
            (0.94, STEP - 0.055),
            (0., STEP - 0.055),
        ],
        16,
        false,
    );
    buf(&mut float, Mat::Gold).cylinder(Frame3::at(-Y * 0.095), 1.1, 1.1, 0.19, 24);
    Gauges {
        cell: b.model(m),
        float: b.model(float),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_directions_balance_and_no_legal_position_can_jam() {
        for route in [
            &[-5., -1., 5., -1., -5., -1.][..],
            &[5., 1., 5., 1., -5., 1., 5., 1.][..],
        ] {
            let mut s = Balance::default();
            for (i, &x) in route.iter().enumerate() {
                assert_eq!(s.adjust(x), (i + 1 == route.len(), false));
            }
        }
        for a in 0..=5 {
            for b in 0..=3 {
                let mut s = Balance {
                    level: [a, b],
                    ..Default::default()
                };
                if a > 0 {
                    s.adjust(-5.);
                }
                if b > 0 {
                    s.adjust(5.);
                }
                assert_eq!(s.level, [0, 0]);
            }
        }
    }
}
