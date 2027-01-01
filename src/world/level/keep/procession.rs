//! Bell order is cut into the dial. A split crown marks the first
//! setting, the lengths of the pins agree with the three pull stations.
use super::*;
pub(super) struct Bells {
    row: [usize; 3],
    lit: usize,
    hand: usize,
    weight: usize,
    eagle: usize,
    moon: usize,
}
fn bell(b: &mut Builder, i: usize) -> usize {
    let mut m = Model::new();
    let r = 0.647 + i as f32 * 0.196;
    part(&mut m, Mat::Gold, IVORY).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.17),
            (r * 0.36, -0.316),
            (r * 0.571, -0.827),
            (r * 0.714, -1.861),
            (r, -2.34),
            (r, -2.56),
            (r * 0.869, -2.55),
            (r * 0.44, -1.009),
            (0., -1.009),
        ],
        23,
        false,
    );
    for j in 0..=i {
        ring(
            part(&mut m, Mat::Trim, INK),
            Vec3::NEG_Y * (1.156 + j as f32 * 0.242),
            Y,
            r * (0.624 + j as f32 * 0.047),
            0.076,
            21,
        );
    }
    part(&mut m, Mat::Trim, INK).tube(&[-Y * 0.5, -Y * 2.714], 0.09, 0.113, 9);
    ball(part(&mut m, Mat::Trim, WINE), -Y * 2.682, 0.236);
    b.model(m)
}
fn pin(i: usize) -> Vec3 {
    let a = i as f32 * TAU / 6.;
    N + vec3(-a.sin() * 2.76, 7.602 + a.cos() * 2.76, 10.83)
}
const HUB: Vec3 = vec3(0., 1.7, 9.4);
fn eagle(b: &mut Builder) -> usize {
    let mut m = Model::new();
    // A hooked beak and overlapping remiges indicate the front of
    // the vane. A raised pointer reaches the inner compass rose.
    for k in [-1., 1.] {
        for j in 0..6 {
            let f = j as f32;
            let wing = vec3(k * 1.437, 0.32 - f * 0.043, 0.438 - f * 0.177);
            let q = vec3(
                k * (2.812 - f * 0.211),
                0.662 - f * 0.086,
                1.351 - f * 0.569,
            );
            part(&mut m, Mat::Trim, if j % 2 == 0 { LAKE } else { PINE }).tube(
                &[Y * 0.149, wing, wing.lerp(q, 0.631), q],
                0.289,
                0.069,
                7,
            );
            part(&mut m, Mat::Gold, BRASS).tube(&[wing + Y * 0.21, q], 0.051, 0.018, 6);
        }
        part(&mut m, Mat::Gold, IVORY).tube(
            &[
                Y * 0.269,
                vec3(k * 0.93, 0.601, 0.377),
                vec3(k * 1.721, 0.524, 0.636),
            ],
            0.351,
            0.128,
            8,
        );
        part(&mut m, Mat::Marble, IVORY).tube(
            &[
                Z * 0.071,
                Y * 0.327 - Z * 1.179,
                vec3(0.499 * k, 0.141, -2.012),
            ],
            0.31,
            0.144,
            8,
        );
    }
    let g = part(&mut m, Mat::Gold, IVORY);
    g.tube(
        &[vec3(0., 0.26, -1.516), Y * 0.55, Y * 0.66 + Z * 1.10],
        0.404,
        0.303,
        12,
    );
    ball(
        part(&mut m, Mat::Marble, IVORY),
        Y * 0.718 + Z * 0.986,
        0.412,
    );
    for s in [-1., 1.] {
        ball(
            part(&mut m, Mat::Trim, INK),
            vec3(0.267 * s, 0.952, 1.157),
            0.11,
        );
    }
    part(&mut m, Mat::Gold, IVORY).tube(
        &[
            Y * 0.794 + Z * 1.08,
            Y * 0.813 + Z * 1.528,
            Y * 0.507 + Z * 1.729,
        ],
        0.213,
        0.037,
        8,
    );
    part(&mut m, Mat::Ember, IVORY).tube(&[Z * 1.47 + Y * 0.523, Z * 3.954], 0.088, 0.041, 8);
    part(&mut m, Mat::Gold, IVORY).tube(
        &[Z * 3.153 + Y * 0.211, Z * 3.832 + Y * 0.046],
        0.267,
        0.032,
        8,
    );
    b.model(m)
}
pub(super) fn build(b: &mut Builder) -> Bells {
    let p = N + vec3(0., 7.602, 11.47);
    solid(
        b,
        Mat::StoneDeep,
        p - Y * 1.16,
        vec3(5.71, 7.41, 0.369),
        IVORY,
    );
    for r in [1.66, 3.857] {
        ring(b.buf(Mat::Gold, p), p - Z * 0.47, Z, r, 0.139, 36);
    }
    for i in 0..6 {
        let q = pin(i);
        let n = signals::SCORE[i];
        solid(b, Mat::Trim, q, vec3(0.732, 0.773, 0.138), INK);
        for j in 0..=n {
            let a = q - Z * 0.221 + X * (j as f32 - n as f32 * 0.5) * 0.376;
            tube(b, a - Y * 0.417, a + Y * 0.423, 0.117, Mat::Marble, IVORY);
        }
    }
    for i in -1i32..=1 {
        let a = pin(0) + Y * 0.99 + X * i as f32 * 0.466;
        tube(
            b,
            a,
            a + Y * (0.781 - i.abs() as f32 * 0.289),
            0.138,
            Mat::Gold,
            BRASS,
        );
    }
    let mut hand = Model::new();
    let gold = part(&mut hand, Mat::Gold, IVORY);
    gold.tube(&[-Y * 0.717, Y * 1.473], 0.093, 0.086, 9);
    gold.tube(&[Y * 1.143, Y * 1.942], 0.249, 0.019, 7);
    ball(gold, Vec3::ZERO, 0.198);
    ring(gold, -Y * 0.793, Z, 0.269, 0.058, 13);
    ball(part(&mut hand, Mat::Ember, IVORY), Y * 1.594, 0.107);
    let mut weight = Model::new();
    part(&mut weight, Mat::Trim, BRASS).lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -1.074),
            (0.428, -0.822),
            (0.481, -0.671),
            (0.364, 0.547),
            (0.461, 0.688),
            (0.131, 1.052),
        ],
        12,
        false,
    );
    for s in [-1., 1.] {
        ring(
            part(&mut weight, Mat::Gold, IVORY),
            Y * s * 0.681,
            Y,
            0.456,
            0.084,
            13,
        );
    }
    solid(
        b,
        Mat::Wood,
        N + vec3(0., 4.44, 9.36),
        vec3(5.04, 0.156, 0.258),
        BRASS,
    );
    for k in [-1., 1.] {
        let a = N + vec3(k * 5.1, 0., 9.57);
        tube(b, a - Y * 0.72, a + Y * 14.61, 0.464, Mat::Marble, IVORY);
    }
    lamp(b, p - Z * 5.34, vec3(3.84, 2.11, 1.27), 10.32);
    let h = O + HUB;
    tube(
        b,
        h - Y * 2.221,
        h - Y * 0.243,
        1.276,
        Mat::StoneDeep,
        IVORY,
    );
    ring(b.buf(Mat::Gold, h), h - Y * 0.08, Y, 4.12, 0.102, 36);
    for i in 0..8 {
        let a = i as f32 * PI * 0.25;
        let p = h + vec3(a.sin(), 0., a.cos()) * 4.12;
        let goal = i == signals::SIGHT;
        tube(b, p - Y * 1.922, p, 0.334, Mat::Stone, IVORY);
        if goal {
            let mut g = Buf {
                tint: IVORY,
                ..Default::default()
            };
            crest_top(&mut g, p + Y * 0.281);
            cast(b, Mat::Marble, p, &g);
            lamp(b, p + Y * 1.044, vec3(4.6, 2.61, 1.05), 4.35);
        } else {
            ball(b.buf(Mat::Trim, p), p, 0.352);
        }
    }
    let mut marker = Model::new();
    ring(buf(&mut marker, Mat::Glow), Vec3::ZERO, Z, 0.823, 0.074, 19);
    Bells {
        hand: b.model(hand),
        weight: b.model(weight),
        row: std::array::from_fn(|i| bell(b, i)),
        lit: b.model(marker),
        eagle: eagle(b),
        moon: falcon::dial(b, h),
    }
}
fn crest_top(g: &mut Buf, p: Vec3) {
    let mut badge = Buf::default();
    heraldry::crest(&mut badge, Vec3::ZERO, 2, 1.263);
    g.append(
        &badge,
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), p),
    );
}
impl Bells {
    pub fn draw(&self, c: &Clock, f: &Keys, put: &mut impl FnMut(usize, Vec3, Quat)) {
        for (i, id) in self.row.iter().enumerate() {
            let pitch = if let Some((j, t)) = c.beat
                && i == j
            {
                0.83 * (t * 13.7).sin() * (1. - t).powi(2)
            } else {
                0.
            };
            put(
                *id,
                N + vec3((i as f32 - 1.) * 2.97, 4.387, 9.36),
                Quat::from_rotation_x(pitch),
            );
        }
        put(
            self.hand,
            N + vec3(0., 7.602, 10.218),
            Quat::from_rotation_z(c.hour * TAU / 6.),
        );
        for s in [-1., 1.] {
            let base = N + vec3(s * 5.968, 7.659, 9.777);
            put(
                self.weight,
                base + Y * s * (c.hour - 3.) * 1.173,
                Quat::IDENTITY,
            );
        }
        for i in 0..signals::sequence(f) {
            put(self.lit, pin(i) - Z * 0.393, Quat::IDENTITY);
        }
        put(
            self.moon,
            O + HUB - Y * 1.251,
            Quat::from_rotation_y(c.tide * PI * 0.25),
        );
        put(
            self.eagle,
            O + HUB,
            Quat::from_rotation_y(c.swing * PI * 0.25),
        );
    }
}
