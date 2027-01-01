//! The swift is the moving counterweight on the ringer's cable. Each
//! chimney releases one more length. The little bird stays where it landed,
//! so a fall or a save never turns this lesson into a race.
use super::super::{craft::fixtures::*, shapes::Buf};
use super::*;
use Flag::*;
use bells::{BRASS, IVORY, Motion, TEAL, WINE, moving};
use carver::{INK, block, planter};
use std::collections::BTreeSet;
const Y: Vec3 = Vec3::Y;
const REST: [Vec3; 4] = [
    vec3(-11.447, 8.5, 73.624),
    vec3(-13.63, 9.911, 78.548),
    vec3(-9.213, 10.887, 75.26),
    vec3(-8.492, 11.217, 80.146),
];
const RELEASE: [Flag; 3] = [SwiftAwake, SwiftHigh, VaneFree];

fn step(f: &BTreeSet<Flag>) -> usize {
    if f.contains(&VaneFree) {
        3
    } else {
        RELEASE.iter().take_while(|k| f.contains(k)).count()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Part {
    Body,
    Wing(f32),
    Plate(usize),
    Signal,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Flight {
    leg: f32,
    held: f32,
    previous: Vec3,
}
impl Flight {
    pub fn reset(&mut self, f: &BTreeSet<Flag>) {
        self.leg = step(f) as f32;
        self.held = 0.;
    }
    pub fn tick(&mut self, p: Vec3, f: &mut BTreeSet<Flag>, ev: &mut Vec<Event>, dt: f32) -> bool {
        let i = step(f);
        self.leg = (self.leg + dt / 1.29).min(i as f32);
        if i == 3 || !f.contains(&SailRaised) {
            return false;
        }
        let stride = p.distance(self.previous);
        self.previous = p;
        let d = p - REST[i];
        if stride > dt * 0.769 || d.y.abs() > 0.135 || d.x * d.x + d.z * d.z > 0.847 {
            self.held = 0.;
            return false;
        }
        self.held += dt;
        if self.held < 0.174 || self.leg < i as f32 - 0.09 {
            return false;
        }
        self.held = 0.;
        f.insert(RELEASE[i]);
        ev.push(Event::Sfx(Sfx::Bell, p));
        if i == 2 {
            ev.push(Event::Say("say.harbour_swift"))
        }
        true
    }
    pub fn pose(&self, at: Vec3, part: Part, time: f32) -> (Vec3, Quat) {
        match part {
            Part::Plate(index) => {
                let u = ((self.leg - index as f32) * 4.72).clamp(0., 1.);
                return (at - Y * u * 0.065, Quat::IDENTITY);
            }
            Part::Signal => {
                return (
                    at,
                    Quat::from_rotation_y((3. - self.leg).clamp(0., 1.) * PI * 0.5),
                );
            }
            _ => {}
        }
        let i = (self.leg as usize).min(2);
        let t = self.leg - i as f32;
        let a = t * t * (3. - 2. * t);
        let lift = (PI * t).sin().max(0.);
        let direction = REST[i + 1] - REST[i];
        let next = if i == 2 { E } else { REST[i + 2] - REST[i + 1] };
        let v = direction.lerp(next, ((t - 0.67) * 3.031).clamp(0., 1.));
        let side = Y.cross(direction).normalize();
        let mut rotation = Quat::from_rotation_y((-v.z).atan2(v.x))
            * Quat::from_rotation_x(0.262 * (t * 2. * PI).sin())
            * Quat::from_rotation_z(0.31 * (t * 2. * PI).sin());
        let mut p = REST[i].lerp(REST[i + 1], a)
            + Y * (0.641 + 1.72 * lift + 0.047 * (time * 2.677).sin())
            + side * 0.404 * lift;
        if let Part::Wing(sign) = part {
            p += rotation * (N * 0.154 * sign + Y * 0.06);
            let flap = 0.987 * (time * 18.941).sin() * lift;
            rotation *= Quat::from_rotation_x(sign * (0.914 * (1. - lift) + flap - 0.232))
        }
        (p, rotation)
    }
}

fn swift(b: &mut Builder) {
    let mut body = Model::new();
    let dark = part(&mut body, Mat::Cloth, INK);
    dark.tube(
        &[
            W * 0.725 - Y * 0.026,
            W * 0.22,
            Vec3::ZERO,
            E * 0.205 + Y * 0.065,
        ],
        0.058,
        0.207,
        10,
    );
    let eye = E * 0.267 + Y * 0.117;
    ball(dark, eye, 0.201);
    let g = part(&mut body, Mat::Cloth, IVORY);
    g.tube(
        &[
            W * 0.587 - Y * 0.037,
            Vec3::ZERO - Y * 0.082,
            eye - Y * 0.097,
        ],
        0.039,
        0.145,
        10,
    );
    let tip = part(&mut body, Mat::Gold, BRASS);
    tip.tube(
        &[eye + E * 0.12, eye + E * 0.39 - Y * 0.023],
        0.085,
        0.014,
        8,
    );
    for side in [-1., 1.] {
        let v = N * side;
        let p = eye + E * 0.045 + v * 0.191;
        ball(part(&mut body, Mat::Glow, BRASS), p, 0.045);
        part(&mut body, Mat::Cloth, TEAL).tube(
            &[
                W * 0.315,
                W * 0.77 + v * 0.071,
                W * 1.115 + v * 0.277 + Y * 0.064,
            ],
            0.116,
            0.005,
            8,
        );
        let mut m = Model::new();
        for i in 0..7 {
            let t = i as f32 / 6.;
            let root = E * (0.12 - t * 0.338) + Y * 0.01;
            let u = v * (0.73 - 0.35 * t) + E * (0.119 - 0.446 * t) + Y * 0.107;
            let tip = v * (1.117 - 0.607 * t) - E * (0.53 + 0.35 * t);
            let g = part(
                &mut m,
                Mat::Cloth,
                if i == 0 {
                    BRASS
                } else if i == 1 {
                    IVORY
                } else if i % 2 == 0 {
                    TEAL
                } else {
                    INK
                },
            );
            g.tube(
                &[root, u, u.lerp(tip, 0.48) + Y * 0.037, tip],
                0.097,
                0.011,
                8,
            );
        }
        moving(b, REST[0], Motion::Swift(Part::Wing(side)), m);
    }
    moving(b, REST[0], Motion::Swift(Part::Body), body)
}

fn pad(b: &mut Builder, i: usize) {
    let p = REST[i];
    if i > 0 {
        let h = (p.y - 8.5) * 0.5;
        block(
            b,
            Mat::Plaster,
            p - Y * (h + 0.169),
            vec3(0.918, h + 0.07, 0.931),
            if i == 1 { WINE } else { TEAL },
        );
        for (u, k) in [(0.197, 1.032), (0.403, 0.98)] {
            block(b, Mat::Stone, p - Y * u, vec3(k, 0.073, k), IVORY)
        }
        for n in [N, W, S, E] {
            let q = p - Y * (h + 0.163) + n * 0.925;
            let d = Y.cross(n);
            if i == 2 {
                carver::arch(b, q + Y * 0.124, n, 0.504, 0.113, 0.113, IVORY)
            }
            for j in -2..=2 {
                let w = q + d * (j as f32 * 0.193);
                rod(
                    b,
                    Mat::Trim,
                    w - Y * 0.176,
                    w + Y * (if i == 2 { 0.494 } else { 0.131 }),
                    0.059,
                    INK,
                )
            }
        }
        block(b, Mat::Tiles, p - Y * 0.089, vec3(1.144, 0.106, 1.146), INK);
    }
    let mut m = Model::new();
    let g = part(&mut m, Mat::Wood, TEAL * 0.613);
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[(0., -0.09), (0.862, -0.083), (0.831, 0.044), (0., 0.046)],
        18,
        false,
    );
    let g = part(&mut m, Mat::Gold, BRASS);
    ring(g, Y * 0.042, Y, 0.853, 0.048, 22);
    for side in [-1., 1.] {
        let d = E * side;
        g.tube(
            &[
                S * 0.342 + Y * 0.062,
                d * 0.388 + N * 0.244 + Y * 0.066,
                d * 0.594 + N * 0.361 + Y * 0.065,
            ],
            0.074,
            0.025,
            8,
        )
    }
    moving(b, p, Motion::Swift(Part::Plate(i)), m);
    let mut band = Buf {
        tint: IVORY,
        ..Default::default()
    };
    for j in 0..22 {
        let a = j as f32 * PI / 11.;
        let v = vec3(a.sin(), 0., a.cos());
        band.tint = if j % 2 == 0 { IVORY } else { WINE };
        band.bevel_box(
            Frame3::yaw(p + v * 0.982 + Y * 0.023, a),
            vec3(0.146, 0.037, 0.083),
            0.016,
        )
    }
    b.buf(Mat::Cloth, p).append(&band, Mat4::IDENTITY);
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Town;
    for i in 0..3 {
        pad(b, i)
    }
    swift(b);
    let c = REST[3];
    let foot = c.with_y(8.5);
    post(b, foot, c.y + 0.102);
    let mut m = Model::new();
    part(&mut m, Mat::Gold, BRASS).tube(&[W * 1.269, E * 1.247], 0.086, 0.086, 10);
    let g = part(&mut m, Mat::Cloth, WINE);
    g.bevel_box(Frame3::at(Y * (-0.798)), vec3(1.12, 0.761, 0.067), 0.049);
    let g = part(&mut m, Mat::Gold, BRASS);
    for side in [-1., 1.] {
        let d = N * side;
        let p = Y * (-0.693) + d * 0.095;
        for (u, v) in [(0., 0.811), (0.331, 0.587), (0.658, 0.436)] {
            g.tube(
                &[
                    p + E * (0.546 - u * 0.38) - Y * (u - 0.211),
                    p + W * v + Y * (v * 0.59 - u * 0.969),
                ],
                0.119,
                0.045,
                9,
            );
        }
    }
    moving(b, c, Motion::Swift(Part::Signal), m);
    for (j, (x, z, s)) in [
        (-15.224, 71.17, 1.143),
        (-14.027, 71.155, 0.844),
        (-7.141, 71.493, 1.097),
        (-11.38, 80.121, 1.019),
        (-6.844, 79.678, 0.731),
    ]
    .into_iter()
    .enumerate()
    {
        planter(b, vec3(x, 8.487, z), s, j as i32 + 31)
    }
    // High loggia behind the chimneys, out of reach from the laundry.
    block(
        b,
        Mat::Plaster,
        vec3(-14.842, 18.786, 81.431),
        vec3(8.788, 2.443, 0.663),
        BRICK,
    );
    block(
        b,
        Mat::Tiles,
        vec3(-14.861, 21.264, 81.411),
        vec3(8.927, 0.303, 0.877),
        TEAL,
    );
    for x in [-20.718, -14.873, -9.057] {
        carver::light(b, vec3(x, 17.33, 80.73), S, 1.294, 1.779, true)
    }
    for x in [-17.803, -11.87] {
        carver::sconce(b, vec3(x, 15.604, 80.911), S, 0.915);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_swift_waits_for_her_feet_and_resumes_after_a_fall() {
        let mut bird = Flight::default();
        let mut events = vec![];
        let mut f = BTreeSet::from([SailRaised]);
        for _ in 0..130 {
            bird.tick(REST[2], &mut f, &mut events, 1. / 60.);
            bird.tick(REST[0] + Y * 0.31, &mut f, &mut events, 1. / 60.);
        }
        assert_eq!(step(&f), 0);
        for (i, p) in REST[..3].iter().enumerate() {
            for _ in 0..34 {
                bird.tick(*p, &mut f, &mut events, 1. / 60.);
            }
            bird = Flight::default();
            bird.reset(&f);
            assert_eq!(step(&f), i + 1);
            let (tip, _) = bird.pose(Vec3::ZERO, Part::Body, 0.);
            assert!((tip - REST[i + 1] - Y * 0.641).length() < 0.01)
        }
        assert!(f.contains(&VaneFree))
    }
}
