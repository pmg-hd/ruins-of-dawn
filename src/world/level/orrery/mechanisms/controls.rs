//! The instrument makers use the same amber grip throughout the valley.
//! A lever flips, a capstan turns, and a sprung catch locks a setting.
use super::*;

pub(super) fn device(
    b: &mut Builder,
    p: Vec3,
    dir: Vec3,
    prompt: &'static str,
    needs: Option<Flag>,
    sets: Flag,
) {
    if prompt == "prompt.transit" {
        heights::device(b, p, dir, prompt, needs, sets);
        return;
    }
    b.usable(
        UseKind::Device(Device {
            prompt,
            needs,
            sets: Some(sets),
        }),
        p,
        -dir,
        needs.is_none(),
    );
    let q = p + dir * 0.92;
    let yaw = dir_yaw(dir);
    let side = Y.cross(dir);
    let frame = Frame3::yaw(q, yaw);
    let cap = if matches!(sets, CloudScreen | StarAperture) {
        0.63
    } else {
        0.84
    };
    let radius = if sets == Astrolabe { 0.89 } else { 0.48 };
    b.hull_at(
        Frame3::yaw(q + Y * cap * 0.52, yaw),
        vec3(radius * 0.91, cap * 0.55, radius * 0.86),
        Surface::Stone,
    );
    b.buf(Mat::PavingDeep, q).lathe(
        frame,
        &[
            (radius * 1.2, -0.03),
            (radius * 1.2, 0.12),
            (radius * 0.82, 0.23),
            (radius * 0.64, cap - 0.23),
            (radius * 0.94, cap - 0.13),
            (radius, cap),
            (0., cap),
        ],
        8,
        false,
    );
    for (h, r) in [(0.13, 1.18), (cap - 0.16, 0.91), (cap, 1.04)] {
        b.buf(Mat::Gold, q).lathe(
            frame,
            &[
                (radius * r - 0.04, h - 0.045),
                (radius * r, h - 0.02),
                (radius * r, h + 0.025),
                (radius * r - 0.06, h + 0.045),
            ],
            12,
            false,
        );
    }
    let hub = q + Y * cap;
    if sets == Astrolabe {
        astrolabe(b, hub);
        return;
    }
    match prompt {
        "prompt.netleaf" | "prompt.pinholes" => {
            for s in [-1., 1.] {
                let at = hub + side * s * 0.22;
                b.buf(Mat::Gold, at).lathe(
                    Frame3::at(at),
                    &[(0.14, 0.), (0.12, 0.25), (0., 0.36)],
                    8,
                    false,
                );
            }
            b.buf(Mat::Gold, hub).tube(
                &[hub - side * 0.38 + Y * 0.21, hub + side * 0.38 + Y * 0.21],
                0.08,
                0.08,
                8,
            );
            if sets == CloudScreen && p != ridge::HANDS[1] {
                return;
            }
            // Each handle operates the vanes directly in front and at its sides.
            let run = p + dir * 4.17;
            for off in [-0.14, 0.14] {
                let bend = run + side * off;
                b.buf(Mat::Gold, q).tube(
                    &[
                        q + side * off + Y * 0.032,
                        bend + Y * 0.032,
                        bend + Y * 2.22,
                    ],
                    0.052,
                    0.052,
                    8,
                );
            }
        }
        "prompt.moonlock" | "prompt.prismlock" | "prompt.shoe" => {
            // A catch is square and drops flush with the mounting when engaged.
            b.show_at(
                Mat::StoneDeep,
                Frame3::yaw(hub, yaw),
                vec3(0.47, 0.11, 0.39),
                Vec3::ONE,
            );
            let mut lock = Model::new();
            buf(&mut lock, Mat::Gold).bevel_box(
                Frame3::yaw(Vec3::ZERO, yaw),
                vec3(0.29, 0.24, 0.29),
                0.065,
            );
            buf(&mut lock, Mat::Ember).bevel_box(
                Frame3::yaw(Y * 0.246, yaw + PI / 4.),
                vec3(0.17, 0.034, 0.17),
                0.025,
            );
            heights::moving(
                b,
                lock,
                hub + Y * 0.254,
                vec3(0.29, 0.24, 0.29),
                frame.rot,
                -Y * 0.35,
                sets,
            );
        }
        "prompt.irisleaf" => {
            let q = hub + Y * 0.28;
            let r = 0.53;
            ring(b, q, side, Y, r, 0.078, Mat::Gold);
            b.buf(Mat::Rune, q).cylinder(
                Frame3 {
                    at: q - dir * 0.015,
                    rot: Quat::from_rotation_arc(Y, dir),
                },
                r,
                r,
                0.09,
                24,
            );
            let n = 2 - ((p.x - M.x) / 3.).round() as i32;
            for k in 0..n {
                ring(
                    b,
                    q - dir * 0.036,
                    side,
                    Y,
                    0.42 - k as f32 * 0.105,
                    0.021,
                    Mat::Trim,
                );
            }
            b.buf(Mat::Gold, q)
                .tube(&[q + dir * 0.17, q - dir * 0.24], 0.16, 0.11, 12);
        }
        _ => {
            // Horizontal winders with a rim of hand grips. The coarse
            // and fine wheels have three teeth and one tooth respectively.
            let at = hub + Y * 0.26;
            b.buf(Mat::Gold, hub)
                .cylinder(Frame3::at(hub), 0.24, 0.17, 0.37, 12);
            ring(b, at, X, Z, 0.55, 0.081, Mat::Gold);
            for i in 0..6 {
                let d = Quat::from_rotation_y(PI * i as f32 / 3.) * side;
                b.buf(Mat::Wood, at)
                    .tube(&[at, at + d * 0.72], 0.07, 0.05, 9);
                b.buf(Mat::Gold, at).cylinder(
                    Frame3::at(at + d * 0.71 - Y * 0.08),
                    0.07,
                    0.065,
                    0.22,
                    8,
                );
            }
            if sets == CrescentRail {
                let n = if p.x < L.x { 3 } else { 1 };
                for k in 0..n {
                    b.show_at(
                        Mat::Trim,
                        Frame3::yaw(
                            hub - dir * 0.44 + side * (k as f32 - (n - 1) as f32 * 0.5) * 0.15,
                            yaw,
                        ),
                        vec3(0.038, 0.12, 0.033),
                        Vec3::ONE,
                    );
                }
            }
            b.buf(Mat::Ember, at).lathe(
                Frame3::at(at),
                &[(0.16, 0.07), (0.14, 0.16), (0., 0.22)],
                10,
                false,
            );
        }
    }
}

fn astrolabe(b: &mut Builder, q: Vec3) {
    b.buf(Mat::Rune, q)
        .cylinder(Frame3::at(q), 0.77, 0.68, 0.08, 20);
    let mut m = Model::new();
    for j in 0..3 {
        let tilt = Quat::from_rotation_y(j as f32 * PI / 3.);
        let mut path = Vec::new();
        for i in 0..=48 {
            let a = i as f32 * TAU / 48.;
            path.push(tilt * vec3(a.sin(), a.cos(), 0.) * (0.67 - j as f32 * 0.075));
        }
        buf(&mut m, Mat::Gold).tube(&path, 0.036, 0.036, 9);
    }
    for a in 0..12 {
        let d = Quat::from_rotation_z(a as f32 * PI / 6.) * Y;
        buf(&mut m, Mat::Trim).tube(&[d * 0.49, d * 0.83], 0.063, 0.014, 8);
    }
    buf(&mut m, Mat::Ember).lathe(
        Frame3::at(Vec3::ZERO),
        &[(0., -0.4), (0.27, -0.08), (0.22, 0.14), (0., 0.4)],
        8,
        false,
    );
    heights::moving(
        b,
        m,
        q + Y * 0.83,
        Vec3::splat(0.36),
        Quat::IDENTITY,
        -Y * 2.45,
        Astrolabe,
    );
}

pub(super) fn grips(b: &mut Builder) -> [usize; 2] {
    let mut lever = Model::new();
    buf(&mut lever, Mat::Wood).tube(&[Vec3::ZERO, Y * 0.65], 0.09, 0.06, 10);
    buf(&mut lever, Mat::Gold).tube(
        &[Y * 0.65 - X * 0.32, Y * 0.65 + X * 0.32],
        0.092,
        0.092,
        10,
    );
    for x in [-0.31, 0.31] {
        buf(&mut lever, Mat::Ember).lathe(
            Frame3::at(Y * 0.65 + X * x),
            &[(0., -0.12), (0.12, 0.), (0., 0.12)],
            8,
            false,
        );
    }
    let mut knob = Model::new();
    buf(&mut knob, Mat::Gold).tube(&[Vec3::ZERO, Y * 0.39], 0.07, 0.058, 9);
    buf(&mut knob, Mat::Ember).lathe(
        Frame3::at(Y * 0.39),
        &[(0., -0.14), (0.11, 0.), (0., 0.14)],
        8,
        false,
    );
    [b.model(lever), b.model(knob)]
}
