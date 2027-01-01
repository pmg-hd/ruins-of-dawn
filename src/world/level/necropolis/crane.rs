//! Three courses of a capstone and a single travelling hoist. A suspended
//! course still owns its old berth until the receiving bed takes the load.
use super::{carving::*, *};
const SITE: Vec3 = vec3(-69., -3., -28.7);
const STEP: f32 = 4.42;
const RISE: f32 = 1.14;

#[derive(Default, Clone, Debug)]
pub(super) struct Hoist {
    post: [usize; 3],
    held: Option<usize>,
    hook: usize,
    from: [Vec3; 3],
    elapsed: f32,
    refused: Option<usize>,
}

fn column(i: usize) -> Vec3 {
    X * ((i as f32 - 1.) * STEP)
}
const STATIONS: [[Flag; 2]; 3] = [
    [CrownCentre, CrownEast],
    [BandCentre, BandEast],
    [BaseCentre, BaseEast],
];
const HANGING: [Flag; 3] = [HungCrown, HungBand, HungBase];
impl Hoist {
    pub(super) fn load(f: &BTreeSet<Flag>) -> Self {
        if f.contains(&WadiWon) {
            return Self::reset(true);
        }
        let post =
            STATIONS.map(|pair| pair.iter().position(|k| f.contains(k)).map_or(0, |k| k + 1));
        let held = HANGING
            .iter()
            .position(|k| f.contains(k))
            .filter(|&i| !post[..i].contains(&post[i]));
        Self {
            post,
            held,
            hook: held.unwrap_or(0),
            ..Self::reset(false)
        }
    }
    pub(super) fn save(&self, f: &mut BTreeSet<Flag>) {
        for (i, keys) in STATIONS.iter().enumerate() {
            f.remove(&HANGING[i]);
            if self.held == Some(i) {
                f.insert(HANGING[i]);
            }
            for (j, k) in keys.iter().enumerate() {
                f.remove(k);
                if !self.solved() && self.post[i] == j + 1 {
                    f.insert(*k);
                }
            }
        }
    }

    pub(super) fn reset(won: bool) -> Self {
        Self {
            post: if won { [2; 3] } else { [0; 3] },
            elapsed: 1.,
            ..Self::default()
        }
    }
    pub(super) fn tick(&mut self, dt: f32) {
        self.elapsed = (self.elapsed + dt * 1.38).min(1.);
        if self.elapsed == 1. {
            self.refused = None;
        }
    }
    fn at_rest(&self, i: usize) -> Vec3 {
        if self.held == Some(i) {
            return column(self.post[i]) + Y * 5.16;
        }
        let stack = self.post[i + 1..]
            .iter()
            .filter(|&&v| v == self.post[i])
            .count();
        column(self.post[i]) + Y * (stack as f32 * RISE)
    }
    pub(super) fn offset(&self, i: usize) -> Vec3 {
        use crate::world::terrain::smooth;
        let start = self.from[i];
        let end = self.at_rest(i);
        let elapsed = self.elapsed;
        let a = smooth(0., 0.57, elapsed);
        let b = smooth(if start.x == end.x { 0. } else { 0.48 }, 1., elapsed);
        let y = start.y * (1. - b) + end.y * b;
        if self.refused == Some(i) {
            return start - Y * (0.97 * (PI * elapsed).sin());
        }
        start.lerp(end, a).with_y(y)
    }
    // The nested sleeves retract into the bronze carriage overhead.
    // Their spacing follows the course even on a rejected placement.
    pub(super) fn ram(&self, k: usize) -> Vec3 {
        let p = self.offset(self.hook);
        let t = (k as f32 / 5.).min(1.);
        p.with_y((p.y + RISE) * (1. - t) + 7.83 * t)
    }
    pub(super) fn use_post(&mut self, dock: usize) -> bool {
        if self.elapsed < 1. {
            return false;
        }
        let top = self.post.iter().position(|&k| k == dock);
        self.from = std::array::from_fn(|i| self.at_rest(i));
        if let Some(i) = self.held {
            if top.is_some_and(|k| k < i) {
                self.refused = Some(i);
                self.elapsed = 0.;
                return false;
            }
            self.held = None;
            self.post[i] = dock;
        } else if let Some(i) = top {
            self.hook = i;
            self.held = Some(i);
        } else {
            return false;
        }
        self.elapsed = 0.;
        true
    }
    pub(super) fn solved(&self) -> bool {
        self.post == [2; 3] && self.held.is_none()
    }
}

pub(super) fn build(b: &mut Builder) {
    let p = SITE;
    b.solid_at(
        Mat::StoneDeep,
        Frame3::at(p + Y * 0.91),
        vec3(7.25, 1.04, 2.45),
    );
    let sill = p + Y * 1.96;
    stonework(
        b,
        sill - Y * 0.13,
        Z,
        vec3(7.52, 0.14, 2.68),
        0.09,
        Mat::Marble,
        Vec3::ONE,
    );
    for sign in [-1., 1.] {
        let foot = p + X * sign * 7.9;
        batter(
            b,
            foot - Y * 0.34,
            Z,
            vec2(0.83, 2.41),
            vec2(0.6, 1.51),
            11.43,
            Mat::Stone,
            Vec3::ONE,
        );
        for z in [-1., 1.] {
            let top = foot + Z * z * 1.27 + Y * 10.;
            let elbow = top - X * sign * 3.14;
            b.buf(Mat::Wood, top)
                .tube(&[top - Y * 4., top, elbow], 0.36, 0.29, 10);
            rod(b, top - Y * 3.16, elbow, 0.26, BRASS);
        }
        sunrise::brazier(b, foot + Z * 3.64);
    }
    let beam = sill + Y * 8.16;
    stonework(
        b,
        beam,
        Z,
        vec3(8.87, 0.38, 1.58),
        0.12,
        Mat::Wood,
        Vec3::ONE,
    );
    for z in [-1., 1.] {
        let bar = beam + Z * z * 1.28 - Y * 0.3;
        b.buf(Mat::Gold, bar)
            .tube(&[bar - X * 8.31, bar + X * 8.31], 0.19, 0.19, 9);
    }
    for i in 0..3 {
        let base = sill + column(i);
        let dye = [JADE, LAPIS, CLAY][i];
        let front = base + Z * 2.56 - Y * 0.93;
        stonework(b, front, Z, vec3(1.71, 0.56, 0.12), 0.09, Mat::Cloth, dye);
        for j in 0..=i {
            stud(
                b,
                front + Z * 0.14 + X * ((j as f32 - 0.5 * i as f32) * 0.44),
                Z,
                0.158,
            );
        }
        let handle = p + column(i) + Z * 6.6;
        let mut stand = super::super::shapes::Buf::default();
        stand.lathe(
            Frame3::at(handle),
            &[
                (0.47, -0.16),
                (0.49, 0.22),
                (0.28, 0.32),
                (0.25, 0.81),
                (0.42, 0.91),
                (0.46, 1.18),
                (0., 1.21),
            ],
            8,
            false,
        );
        b.mesh_hull(&stand, Surface::Stone);
        b.buf(Mat::StoneDeep, handle).append(&stand, Mat4::IDENTITY);
        ring(b, handle + Y * 1.073, Y, 0.493, 0.062, Mat::Gold);
        stonework(
            b,
            handle + Y * 1.196,
            Z,
            vec3(0.28, 0.064, 0.28),
            0.03,
            Mat::Cloth,
            dye,
        );
        stud(b, handle + Y * 1.24, Y, 0.18);
        use_at(b, handle + Z * 0.51, -Z, Control::Hoist(i));
        let wheel = beam + column(i) + Z * 1.72;
        ring(b, wheel, Z, 0.66, 0.109, Mat::Gold);
        stud(b, wheel, Z, 0.22);
        for a in [0., 1.047, 2.094_f32] {
            let d = X * a.sin() + Y * a.cos();
            rod(b, wheel - d * 0.65, wheel + d * 0.65, 0.092, BRASS);
        }
        // Taper each course. The gilt line of the top edge continues
        // into the inset stripe at the base of the smaller section.
        let r = 0.79 + 0.81 * i as f32;
        let mut m = Model::new();
        let frame = Frame3::yaw(Vec3::ZERO, PI * 0.25);
        let stone = buf(&mut m, Mat::Marble);
        stone.tint = [BRASS, vec3(0.33, 0.69, 0.78), vec3(1., 0.58, 0.36)][i];
        stone.lathe(
            frame,
            &[
                (0., 0.),
                (r, 0.),
                (r, 0.14),
                ((r - 0.74).max(0.04), 1.126),
                (0., 1.126),
            ],
            4,
            false,
        );
        buf(&mut m, Mat::Gold).lathe(
            frame,
            &[
                (r + 0.013, 0.08),
                (r + 0.04, 0.13),
                (r - 0.045, 0.28),
                (r - 0.18, 0.28),
            ],
            4,
            false,
        );
        figure(b, m, sill + Y * 0.024, Motion::Course(i));
    }
    let origin = sill + Y * 0.024;
    let mut yoke = Model::new();
    let frame = buf(&mut yoke, Mat::Gold);
    frame.lathe(
        Frame3::at(Vec3::ZERO),
        &[
            (0., -0.056),
            (0.33, -0.04),
            (0.34, 0.08),
            (0.143, 0.18),
            (0., 0.22),
        ],
        12,
        true,
    );
    figure(b, yoke, origin, Motion::Ram(0));
    for k in 0..5 {
        let mut sleeve = Model::new();
        let r = 0.079 + k as f32 * 0.033;
        buf(&mut sleeve, Mat::Wood).tube(&[Y * 0.03, Y * 1.41], r, r, 10);
        buf(&mut sleeve, Mat::Gold).tube(&[Vec3::ZERO, Y * 0.14], r + 0.046, r + 0.031, 10);
        figure(b, sleeve, origin, Motion::Ram(k));
    }
    let mut carriage = Model::new();
    buf(&mut carriage, Mat::Gold).bevel_box(Frame3::at(-Y * 0.087), vec3(0.61, 0.18, 1.47), 0.09);
    for s in [-1., 1.] {
        let axle = Z * s * 1.28 - Y * 0.19;
        buf(&mut carriage, Mat::Wood).tube(&[axle - X * 0.46, axle + X * 0.46], 0.22, 0.22, 10);
    }
    figure(b, carriage, origin, Motion::Ram(5));
    // Incised outline of the destination is visible behind the empty dock.
    let target = sill + column(2) - Z * 2.03;
    stonework(
        b,
        target + Y * 2.1,
        Z,
        vec3(1.97, 2.16, 0.21),
        0.13,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    let front = target + Z * 0.24;
    for k in [-1., 1.] {
        rod(b, front + X * k * 1.74, front + Y * 3.66, 0.083, BRASS);
    }
    for i in 0..3 {
        let at = front + Y * (0.11 + i as f32 * RISE);
        let side = X * (1.72 - 0.55 * i as f32);
        rod(b, at - side, at + side, 0.068, BRASS);
    }
    stud(b, front + Y * 3.67, Z, 0.21);
    b.inscription(p + X * 6.91 + Z * 6.83, Z, "hint.noon_crane");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    #[test]
    fn all_twenty_seven_stacks_can_return_and_need_seven_transfers() {
        let mut open = VecDeque::from([([0, 0, 0], 0)]);
        let mut seen = HashSet::new();
        let mut win = None;
        while let Some((post, d)) = open.pop_front() {
            if !seen.insert(post) {
                continue;
            }
            if post == [2; 3] {
                win = Some(d);
            }
            for a in 0..3 {
                for b in 0..3 {
                    let mut r = Hoist {
                        post,
                        ..Hoist::reset(false)
                    };
                    if !r.use_post(a) {
                        continue;
                    }
                    r.tick(1.);
                    let sent = r.use_post(b);
                    r.tick(1.);
                    if !sent {
                        assert_eq!(r.post, post);
                        assert!(r.use_post(a));
                        assert!(r.held.is_none());
                        continue;
                    }
                    assert_eq!(r.solved(), r.post == [2; 3]);
                    open.push_back((r.post, d + 1));
                    r.use_post(b);
                    r.tick(1.);
                    assert!(r.use_post(a));
                    assert_eq!(r.post, post);
                }
            }
        }
        assert_eq!(seen.len(), 27);
        assert_eq!(win, Some(7));
    }
}
