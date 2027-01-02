//! Machines have a working side towards the valve. The wind catchers,
//! condensers and cable reels share joints with the pipes and the car.
use super::*;
use craftwork::{beam, circle, gold, icicle, lamp, lantern, rod, roof};
const WIND: Vec3 = vec3(67.19, 39.11, 124.62);
const AXLE: Vec3 = vec3(0., 51.46, 182.14);
const POT: Vec3 = vec3(-71.86, 29., 123.24);

pub(super) struct Works {
    sails: usize,
    flywheel: usize,
    weight: usize,
    shutter: usize,
}
fn windmill(b: &mut Builder) -> usize {
    let toe = WIND.with_y(N.y) + Z * 1.62;
    let mut stone = Buf {
        tint: BLUE,
        ..Default::default()
    };
    stone.lathe(
        Frame3::at(toe),
        &[
            (3.21, -1.26),
            (3.36, 0.26),
            (2.78, 0.87),
            (2.51, 1.16),
            (1.51, 6.73),
            (1.72, 9.43),
            (2.23, 10.27),
            (0., 10.37),
        ],
        14,
        false,
    );
    b.mesh_hull(&stone, Surface::Stone);
    b.buf(Mat::Paving, toe).append(&stone, Mat4::IDENTITY);
    for (y, w) in [
        (0.69, 3.21),
        (1.12, 2.69),
        (4.19, 2.03),
        (7.62, 1.68),
        (9.41, 1.84),
    ] {
        circle(b.buf(Mat::Gold, toe), toe + Y * y, Y, w, 0.141, 24);
    }
    for j in 0..10 {
        let d = yaw_dir(TAU * (j as f32 + 0.11) / 10.);
        let low = toe + d * 2.41 + Y * 1.16;
        beam(b, low, toe + Y * 6.91 + d * 1.42, 0.144, RED);
    }
    // Flared, conical storm cap. Snow rests in bands above the ribs.
    let top = toe + Y * 10.23;
    let h = b.buf(Mat::Tiles, top);
    h.tint = TEAL;
    h.lathe(
        Frame3::at(top),
        &[
            (1.67, 0.),
            (3.41, 0.51),
            (2.41, 0.75),
            (1.28, 1.52),
            (0.42, 2.71),
            (0.17, 3.46),
        ],
        21,
        true,
    );
    h.tint = Vec3::ONE;
    b.buf(Mat::Marble, top).lathe(
        Frame3::at(top),
        &[
            (3.12, 0.65),
            (2.46, 0.91),
            (1.31, 1.63),
            (0.43, 2.84),
            (0., 3.78),
        ],
        18,
        true,
    );
    for j in 0..12 {
        let d = yaw_dir(TAU * j as f32 / 12.);
        let e = top + d * 3.17 + Y * 0.49;
        icicle(b, e, 0.36 + terrain::hash(3, 4, j) * 1.23, 0.14);
    }
    let hub = WIND - Z * 0.94;
    gold(b, hub - Z * 0.51, WIND + Z * 0.79, 0.51);
    let mut turn = Model::new();
    let g = buf(&mut turn, Mat::Gold);
    g.tube(&[Z * 0.3, -Z * 0.52], 0.99, 0.84, 19);
    circle(g, Vec3::ZERO, Z, 5.33, 0.089, 48);
    circle(g, -Z * 0.16, Z, 1.39, 0.151, 29);
    for i in 0..8 {
        let d = yaw_dir(i as f32 * PI / 4.);
        let blade = vec3(d.x, d.z, 0.);
        let tangent = blade.cross(Z);
        let end = blade * 5.79;
        let g = buf(&mut turn, Mat::Wood);
        g.tint = RED;
        g.tube(&[blade * 0.47, end], 0.178, 0.081, 8);
        g.tint = Vec3::ONE;
        let flap = |u: f32, v: f32| {
            let width = 0.74 + v * 1.08;
            blade * (1.63 + v * 3.51 + 0.48 * u * v) + tangent * u * width
                - Z * (u * 0.67 + 0.39 * (u * PI).sin() + 0.18 * (v * PI).sin())
        };
        for (a, c, tint) in [
            (0., 0.21, BLUE),
            (
                0.21,
                0.79,
                if i % 2 == 0 {
                    TEAL
                } else {
                    vec3(1., 0.84, 0.59)
                },
            ),
            (0.79, 0.85, RED),
            (0.85, 1., BLUE),
        ] {
            let g = buf(&mut turn, Mat::Cloth);
            g.tint = tint;
            g.surface(8, 6, |u, v| flap(u, a + (c - a) * v));
            g.tint = Vec3::ONE;
        }
        for v in [0., 1.] {
            let line: Vec<_> = (0..=9).map(|j| flap(j as f32 / 9., v)).collect();
            buf(&mut turn, Mat::Gold).tube(&line, 0.062, 0.047, 6);
        }
    }
    buf(&mut turn, Mat::Glow).tube(&[-Z * 0.57, -Z * 0.79], 0.47, 0.381, 16);
    // The giant vane stands on the tip of the flue, in line with the
    // handle. The narrow branch to the left feeds the high crossing.
    let q = N + X * 8.29;
    let line = [
        q + X * 0.72 - Z * 4.51 - Y * 1.71,
        q + X * 0.72 - Z * 4.51 + Y * 1.91,
        q + Y * 1.91,
        q + Y * 1.91 + Z * 7.91,
        toe + Y * 1.91,
    ];
    pipe(b, &line, TEAL);
    lamp(b, hub - Z * 1.67, vec3(0.31, 1.27, 2.1), 7.11);
    b.model(turn)
}
fn pipe(b: &mut Builder, line: &[Vec3], dye: Vec3) {
    let mut arm = Buf::default();
    arm.tube(line, 0.55, 0.51, 11);
    b.mesh_hull(&arm, Surface::Stone);
    b.buf(Mat::Gold, line[0]).append(&arm, Mat4::IDENTITY);
    for pair in line.windows(2) {
        let unit = (pair[1] - pair[0]).normalize();
        let mut step = 0.41;
        while step < pair[0].distance(pair[1]) - 0.24 {
            let p = pair[0] + unit * step;
            rod(b, p, p + unit * 0.29, 0.59, Mat::Wood, dye);
            gold(b, p + unit * 0.129, p + unit * 0.194, 0.619);
            step += 2.12;
        }
    }
}
fn brake(b: &mut Builder) -> usize {
    let c = AXLE + Z * 1.77;
    let p = c.with_y(F.y);
    slab(b, p + Y * 0.64, 5.38, 2.14, 1.48, Mat::StoneDeep);
    // Carry the reel in a closed oak bed. The winding drum has
    // no downward-facing surface that can serve as an extra ledge.
    let stand = Frame3::at(p + Y * 1.92);
    let size = vec3(5.04, 1.31, 1.431);
    b.show_at(Mat::Wood, stand, size, CEDAR);
    b.hull_at(stand, size - vec3(0.027, 0., 0.057), Surface::Wood);
    for side in [-1., 1.] {
        for y in [0.91, 2.91] {
            let q = p + Z * side * 1.435 + Y * y;
            gold(b, q - X * 4.86, q + X * 4.86, 0.093);
        }
    }
    for sign in [-1., 1.] {
        let toe = p + X * sign * 4.94;
        let head = toe + Y * 8.39;
        beam(b, toe - Y * 2.1, head, 0.487, RED);
        for h in [0.97, 2.04, 6.91, 7.97] {
            gold(b, toe + Y * h, toe + Y * (h + 0.21), 0.557);
        }
        let lug = toe + Y * 4.46;
        // Two banks of wound rope. Both ends of the line run out to
        // the gantry on the eastern arrival platform.
        beam(b, c + X * sign * 0.99, lug, 1.35, CEDAR);
        for j in 0..10 {
            let q = lug - X * sign * (0.67 + j as f32 * 0.31);
            circle(b.buf(Mat::Wood, q), q, X, 1.32, 0.151, 17);
        }
        for s in [-1., 1.] {
            let base = lug + X * sign * s * 0.39;
            gold(b, base - X * 0.07, base + X * 0.07, 1.71);
        }
        let pulley = c + X * 2.98 * sign - Z * 1.22;
        let post = F + X * 11.79 + Z * 3.53 * sign + Y * 5.81;
        beam(b, pulley + Y * 0.91, post, 0.116, CEDAR);
        beam(b, pulley + Y * 0.46, post - Y * 0.3, 0.093, RED);
        // Hang the tassel outside the winding drum's upper rim.
        let light = head - Z * 3.413 + Y * 0.271;
        beam(b, head, light, 0.21, RED);
        lantern(b, light - Y * 0.47, 0.76, true);
    }
    roof(b, p + Y * 8.61, 6.86, 3.61, 2.63, TEAL);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = RED;
    circle(g, Vec3::ZERO, Z, 3.16, 0.348, 38);
    let g = buf(&mut m, Mat::Gold);
    for i in 0..12 {
        let d = Quat::from_rotation_z(i as f32 * TAU / 12.) * X;
        g.tube(&[d * 0.66, d * 3.23], 0.169, 0.131, 7);
        let tip = d * 3.42;
        g.tube(&[tip - d * 0.31, tip + d * 0.25], 0.226, 0.231, 7);
    }
    circle(g, -Z * 0.264, Z, 2.71, 0.124, 36);
    g.tube(&[Z * 1.36, -Z * 0.31], 0.76, 0.93, 16);
    buf(&mut m, Mat::Ember).tube(&[-Z * 0.34, -Z * 0.41], 0.59, 0.49, 12);
    // A low iron guard protects the rope below the moving brake.
    beam(
        b,
        p + X * 4.97 - Z * 2.03 + Y * 2.09,
        p - X * 4.97 - Z * 2.03 + Y * 2.09,
        0.183,
        RED,
    );
    for d in [-4., -2., 0., 2., 4.] {
        let a = p + X * d - Z * 2.03;
        beam(b, a, a + Y * 2.07, 0.163, RED);
    }
    b.model(m)
}
fn boiler(b: &mut Builder) {
    let mut g = Buf {
        tint: vec3(0.77, 0.71, 0.57),
        ..Default::default()
    };
    g.lathe(
        Frame3::at(POT),
        &[
            (2.38, -1.),
            (2.53, 0.21),
            (1.91, 0.73),
            (2.32, 1.64),
            (2.46, 3.33),
            (2.23, 4.74),
            (1.29, 5.65),
            (0.83, 6.19),
            (0.79, 9.73),
            (1.32, 10.43),
            (1.21, 10.89),
            (0.67, 10.91),
            (0.64, 8.37),
        ],
        17,
        true,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Trim, POT).append(&g, Mat4::IDENTITY);
    for (h, r) in [
        (0.63, 2.17),
        (1.41, 2.36),
        (4.13, 2.43),
        (5.02, 2.1),
        (7.54, 0.934),
        (10.62, 1.37),
    ] {
        circle(b.buf(Mat::Wood, POT), POT + Y * h, Y, r, 0.138, 24);
    }
    for j in 0..13 {
        let a = yaw_dir(TAU * j as f32 / 13.);
        let eye = POT + a * 2.44 + Y * 2.83;
        circle(b.buf(Mat::Gold, eye), eye, a, 0.42, 0.097, 13);
        b.buf(Mat::Ember, eye).tube(
            &[eye - a * 0.23, eye + a * 0.054, eye + a * 0.13],
            0.369,
            0.013,
            13,
        );
    }
    for k in [-1., 1.] {
        let stop = POT + X * 1.26 * k;
        rod(b, stop + Y * 10.37, stop + Y * 13.32, 0.108, Mat::Wood, RED);
        gold(b, stop + Y * 13.17, stop + Y * 13.46, 0.196);
    }
    let bend = POT + Z * 4.17 + Y * 3.92;
    pipe(b, &[POT + Y * 3.92, bend, bend + X * 4.14], RED);
    for i in 0..3 {
        let a = M - X * (4.11 + i as f32 * 1.52) + Z * 10.41;
        let vent = a + Y * (6.81 + i as f32 * 1.62);
        pipe(b, &[a + Y * 3.92, vent], RED);
    }
    lamp(b, POT + Y * 2.48 - Z * 2.52, vec3(2.37, 0.61, 0.11), 6.92);
}
fn stack(b: &mut Builder) -> usize {
    let vent = D + X * 9.41;
    let mut g = Buf::default();
    g.lathe(
        Frame3::at(vent),
        &[
            (2.24, -1.17),
            (2.36, 0.19),
            (1.71, 0.79),
            (1.41, 1.04),
            (1.49, 3.63),
            (1.61, 4.27),
            (0., 4.27),
        ],
        14,
        false,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::PavingDeep, vent).append(&g, Mat4::IDENTITY);
    for k in [-1., 1.] {
        let q = vent + Z * k * 1.61;
        beam(b, q, q + Y * 6.91, 0.277, TEAL);
        beam(b, q + Y * 3.55, q + Y * 5.53 + Z * 1.56 * k, 0.151, RED);
        lantern(b, q + Y * 5.43 + Z * 1.46 * k, 0.63, true);
    }
    for h in [1., 3.84, 4.28] {
        circle(b.buf(Mat::Gold, vent), vent + Y * h, Y, 1.72, 0.146, 23);
    }
    roof(b, vent + Y * 6.91, 2.18, 4.49, 1.86, BLUE);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Marble);
    for j in 0..9 {
        let d = yaw_dir(TAU * j as f32 / 9.);
        g.tube(
            &[
                d * 1.37 - Y * 0.39,
                d * 1.24 + Y * 0.54,
                d * 0.81 + Y * (1.25 + terrain::hash(21, 3, j)),
            ],
            0.47,
            0.071,
            7,
        );
    }
    b.model(m)
}
pub(super) fn build(b: &mut Builder) -> Works {
    boiler(b);
    let sails = windmill(b);
    let flywheel = brake(b);
    let shutter = stack(b);
    let mut m = Model::new();
    let g = buf(&mut m, Mat::Wood);
    g.tint = RED;
    g.lathe(
        Frame3::at(Vec3::ZERO),
        &[(1.41, 0.), (1.36, 0.48), (0.26, 0.83), (0., 0.97)],
        16,
        true,
    );
    let weight = b.model(m);
    Works {
        sails,
        flywheel,
        weight,
        shutter,
    }
}
impl Works {
    pub(super) fn draw(
        &self,
        f: &BTreeSet<Flag>,
        c: &Choir,
        put: &mut impl FnMut(usize, Vec3, Quat),
    ) {
        put(self.sails, WIND - Z * 0.94, Quat::from_rotation_z(-c.rotor));
        put(self.flywheel, AXLE, Quat::from_rotation_z(c.drum));
        put(
            self.weight,
            POT + Y * (10.95 + 1.29 * c.cap),
            Quat::IDENTITY,
        );
        if !f.contains(&Vent) {
            put(self.shutter, D + X * 9.41 + Y * 4.37, Quat::IDENTITY);
        }
    }
}

pub(super) fn plumes(f: &mut Frame, flags: &BTreeSet<Flag>) {
    let secondary = M - X * 4.11 + Z * 10.41 + Y * 6.81;
    let stack = baths::WEST - X * 11.52 + Y * 19.5;
    for (k, at, open) in [
        (0, stack, flags.contains(&Heat)),
        (1, POT + Y * 11.36, flags.contains(&Trap)),
        (2, secondary, flags.contains(&Trap)),
        (3, secondary - X * 1.52 + Y * 1.62, flags.contains(&Trap)),
        (4, secondary - X * 3.04 + Y * 3.24, flags.contains(&Trap)),
        (5, D + X * 9.41 + Y * 4.31, flags.contains(&Vent)),
    ] {
        if f.camera.eye.distance_squared(at) > 112. * 112. {
            continue;
        }
        let blowing = storm::gust(f.time);
        for i in 0..21 {
            let h = |j| terrain::hash(i, k + 69, j);
            let age = (f.time * (0.23 + 0.11 * h(50)) + h(7)).fract();
            let flow = if open { 1. } else { 0.21 };
            let drift = if k == 5 { 0.4 } else { 1. };
            let rise = age * (3.18 + 2.11 * h(45)) * flow * drift;
            let p = at
                + vec3(
                    (age * (2.6 + 2.16 * blowing) + h(51) - 0.5) * age
                        + if k == 1 { 1.06 } else { 0. },
                    rise,
                    (h(8) - 0.5) * (1. + age),
                );
            f.particles.push(Particle {
                pos: p,
                rot: f.time * 0.18 + h(6) * TAU,
                size: (0.88 + 2.37 * age) * flow,
                color: vec4(0.84, 0.91, 1., (age * PI).sin() * 0.31),
                sprite: Sprite::Soft,
                additive: false,
                stretch: Y * 0.39,
            });
        }
    }
}
