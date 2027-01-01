//! Three concentric trains shared between the sun temple's handwheels.
//! All counters run modulo eight. Saved bits describe travel from the
//! original dial so an old save with none of them shows a fresh puzzle.
use super::{carving::*, *};
use crate::world::terrain::smooth;
use std::f32::consts::FRAC_PI_4;
const TRACKS: [[Flag; 3]; 3] = [
    [SmallEighth, SmallQuarter, SmallHalf],
    [BlueEighth, BlueQuarter, BlueHalf],
    [RedEighth, RedQuarter, RedHalf],
];
const START: [u8; 3] = [7, 5, 2];
const GEARS: [[u8; 3]; 3] = [[1, 1, 0], [0, 1, 1], [2, 0, 1]];
const TONES: [Vec3; 3] = [JADE, LAPIS, CLAY];
const FACE: Vec3 = vec3(103.5, 39.07, 167.97);
const RADII: [f32; 3] = [1.63, 3.08, 4.53];

#[derive(Clone, Debug)]
pub(super) struct Dial {
    steps: [u8; 3],
    moved: [u8; 3],
    hand: Option<usize>,
    elapsed: f32,
}
impl Default for Dial {
    fn default() -> Self {
        Self {
            steps: START,
            hand: None,
            moved: [0; 3],
            elapsed: 1.,
        }
    }
}
impl Dial {
    pub(super) fn load(f: &BTreeSet<Flag>) -> Self {
        let mut r = Self::default();
        for (i, bits) in TRACKS.iter().enumerate() {
            let amount = bits
                .iter()
                .enumerate()
                .fold(0_u8, |v, (j, k)| v + ((f.contains(k) as u8) << j));
            r.steps[i] = if f.contains(&PyramidWon) {
                0
            } else {
                (START[i] + amount) % 8
            };
        }
        r
    }
    pub(super) fn advance(&mut self, dt: f32) {
        self.elapsed = (self.elapsed + dt * 1.58).min(1.);
    }
    pub(super) fn spin(&mut self, k: usize, f: &mut BTreeSet<Flag>) -> bool {
        if self.elapsed < 1. || f.contains(&PyramidWon) {
            return false;
        }
        self.elapsed = 0.;
        self.moved = GEARS[k];
        self.hand = Some(k);
        for i in 0..3 {
            self.steps[i] = (self.steps[i] + self.moved[i]) % 8;
        }
        let aligned = self.steps == [0; 3];
        for (i, flags) in TRACKS.iter().enumerate() {
            let travel = (self.steps[i] + 8 - START[i]) % 8;
            for (j, bit) in flags.iter().enumerate() {
                f.remove(bit);
                if !aligned && travel & (1 << j) != 0 {
                    f.insert(*bit);
                }
            }
        }
        if aligned {
            f.insert(PyramidWon);
        }
        aligned
    }
    pub(super) fn handle(&self, k: usize) -> Quat {
        if self.hand == Some(k) {
            Quat::from_rotation_y(0.5 * PI * smooth(0., 1., self.elapsed))
        } else {
            Quat::IDENTITY
        }
    }
    pub(super) fn pose(&self, k: usize) -> Quat {
        let back = self.moved[k] as f32 * (1. - smooth(0., 1., self.elapsed));
        Quat::from_rotation_z((self.steps[k] as f32 - back) * FRAC_PI_4)
    }
}
fn orbit(b: &mut Builder, k: usize) {
    let tint = TONES[k];
    let r = RADII[k];
    // Sockets sit on the noon meridian. The night side of each
    // carriage has one matching crescent and a chevron on its rim.
    let mut m = Model::new();
    let circle = |r: f32, depth: f32| {
        (0..=64)
            .map(|i| {
                let a = i as f32 * PI / 32.;
                (X * a.cos() + Y * a.sin()) * r - Z * depth
            })
            .collect::<Vec<_>>()
    };
    let enamel = buf(&mut m, Mat::Cloth);
    enamel.tint = tint;
    enamel.tube(&circle(r, 0.), 0.193, 0.193, 8);
    for side in [-1., 1.] {
        buf(&mut m, Mat::Gold).tube(&circle(r + side * 0.182, 0.115), 0.047, 0.047, 6);
    }
    for j in 1..8 {
        let at = Quat::from_rotation_z(j as f32 * FRAC_PI_4) * Y * r;
        buf(&mut m, Mat::Gold).tube(&[at - Z * 0.14, at - Z * 0.27], 0.117, 0.071, 7);
    }
    let tag = Y * r;
    let face = |at| Frame3 {
        at,
        rot: Quat::from_rotation_x(-PI * 0.5),
    };
    buf(&mut m, Mat::Gold).cylinder(face(tag), 0.53, 0.46, 0.33, 24);
    buf(&mut m, Mat::Ember).cylinder(face(tag - Z * 0.31), 0.41, 0.392, 0.114, 24);
    let mask = buf(&mut m, Mat::Cloth);
    mask.tint = tint * 0.64;
    let p = tag + X * 0.117 + Y * 0.123;
    mask.cylinder(face(p - Z * 0.422), 0.291, 0.29, 0.055, 24);
    figure(b, m, FACE, Motion::Orbit(k));
    let p = FACE + tag;
    for s in [-1., 1.] {
        let e = p + X * s * 0.87;
        let point = p + X * s * 0.56 - Z * 0.32;
        rod(b, e + Y * 0.39, point, 0.077, BRASS);
        rod(b, e - Y * 0.39, point, 0.077, BRASS);
    }
}
fn wheel(b: &mut Builder, k: usize) {
    let p = vec3([98.8, 103.5, 108.2][k], 32., 158.37);
    let dye = TONES[k];
    batter(
        b,
        p - Y * 0.12,
        -Z,
        vec2(0.71, 0.57),
        vec2(0.55, 0.46),
        1.33,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    let hub = p + Y * 1.24;
    stonework(b, hub, -Z, vec3(0.83, 0.18, 0.68), 0.09, Mat::Cloth, dye);
    let mut dial = Model::new();
    let radius = 0.34 + k as f32 * 0.119;
    let rim = (0..=27)
        .map(|j| yaw_dir(2. * PI * j as f32 / 27.) * radius)
        .collect::<Vec<_>>();
    let g = buf(&mut dial, Mat::Gold);
    g.tube(&rim, 0.084, 0.084, 8);
    g.tube(&[-Y * 0.23, Y * 0.11], 0.179, 0.13, 10);
    for j in 0..4 {
        let d = yaw_dir(j as f32 * PI * 0.5);
        buf(&mut dial, Mat::Gold).tube(&[Vec3::ZERO, d * radius], 0.062, 0.064, 8);
        buf(&mut dial, Mat::Wood).tube(&[d * radius, d * radius + Y * 0.27], 0.073, 0.055, 7);
    }
    figure(b, dial, hub + Y * 0.35, Motion::Hand(k));
    use_at(b, p - Z * 0.59, Z, Control::Dial(k));
    // The pedestals also show the two linked trains and their tooth counts.
    let front = p - Z * 0.55 + Y * 0.68;
    for (i, &teeth) in GEARS[k].iter().enumerate() {
        if teeth == 0 {
            continue;
        }
        let q = front + X * (i as f32 - 1.) * 0.376;
        stonework(
            b,
            q,
            -Z,
            vec3(0.146, 0.273, 0.073),
            0.032,
            Mat::Cloth,
            TONES[i],
        );
        for j in 0..teeth {
            stud(
                b,
                q - Z * 0.082 + Y * (j as f32 - (teeth - 1) as f32 * 0.5) * 0.23,
                -Z,
                0.088,
            );
        }
    }
}
pub(super) fn altar(b: &mut Builder) {
    let center = FACE + Z * 1.34;
    batter(
        b,
        // Seat the top course behind the dial. Its narrow lip used to
        // leave a perch inside the rotating sun.
        vec3(103.5, 31.94, 168.941),
        -Z,
        vec2(6.72, 0.91),
        vec2(6.24, 0.384),
        2.17,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    b.solid_at(Mat::StoneDeep, Frame3::at(center), vec3(6.81, 6.61, 0.95));
    for s in [-1., 1.] {
        let shoulder = center + X * 7.26 * s;
        let ground = shoulder.with_y(32.);
        obelisk(b, ground, 15.24, 1.11, -Z);
        let pin = FACE + X * 5.87 * s + Y * 5.47;
        art::standard(b, pin, -Z, 9.63, 0.66, PLUM);
        sunrise::brazier(b, vec3(103.5 + s * 8.91, 32., 162.73));
    }
    let g = b.buf(Mat::Cloth, FACE);
    g.tint = INK;
    g.cylinder(
        Frame3 {
            at: center - Z * 0.89,
            rot: Quat::from_rotation_x(-PI * 0.5),
        },
        5.41,
        5.22,
        0.24,
        64,
    );
    g.tint = Vec3::ONE;
    for k in 0..3 {
        orbit(b, k);
        wheel(b, k);
    }
    for r in [0.91, 5.22, 5.39] {
        ring(b, FACE, -Z, r, 0.092, Mat::Gold);
    }
    for j in 0..8 {
        let d = Quat::from_rotation_z(j as f32 * FRAC_PI_4) * Y;
        rod(
            b,
            FACE + d * 0.78 + Z * 0.13,
            FACE + d * 5.31 + Z * 0.13,
            0.048,
            if j == 0 { BRASS } else { PLUM * 0.74 },
        );
    }
    stud(b, FACE, -Z, 0.63);
    disk(b, FACE + Y * 6.22, -Z, 0.94);
    for k in [-1., 1.] {
        let tip = FACE + Y * 5.14 - Z * 0.27;
        rod(b, tip, tip + 0.63 * Y + X * k * 0.63, 0.121, BRASS);
    }
    for i in 0..12 {
        let p = vec3(98. + i as f32, 32.028, 155.45);
        rod(b, p, p + X * 0.91, 0.055, TONES[i / 4]);
    }
    b.inscription(vec3(111.46, 32., 155.77), -Z, "hint.eclipse");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn all_orientations_survive_a_save_and_need_seven_turns_from_the_start() {
        let mut seen = HashSet::new();
        let mut open = VecDeque::from([(Dial::default(), 0)]);
        let mut min = None;
        while let Some((dial, depth)) = open.pop_front() {
            if !seen.insert(dial.steps) {
                continue;
            }
            if dial.steps == [0; 3] {
                min.get_or_insert(depth);
                continue;
            }
            for i in 0..3 {
                let mut f = BTreeSet::new();
                let mut d = dial.clone();
                let solved = d.spin(i, &mut f);
                assert_eq!(solved, d.steps == [0; 3]);
                let saved = Dial::load(&f);
                assert_eq!(saved.steps, d.steps);
                assert_eq!(f.contains(&PyramidWon), solved);
                let after = d.steps;
                assert!(!d.spin(i, &mut f));
                assert_eq!(after, d.steps);
                open.push_back((saved, depth + 1));
            }
        }
        assert_eq!(seen.len(), 512);
        assert_eq!(min, Some(7));
    }
}
