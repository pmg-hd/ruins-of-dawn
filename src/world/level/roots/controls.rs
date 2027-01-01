//! The same five carved colours and inlaid ribs occur at the controls
//! and on the driven pieces. A stamped button goes dark once it seats.
use super::*;
use city::lever;

pub(super) const COLOURS: [Vec3; 5] = [SKY, BRASS, MINT, COPPER, LIME];
pub(super) fn controls(mut add: impl FnMut(Vec3, Vec3, Device, usize)) {
    for (at, n, prompt, needs, key) in [
        (J, 3, "prompt.troughs", None, CanalPaddle),
        (K, 5, "prompt.kite_line", None, Duct),
        (L, 3, "prompt.vine", None, Vine),
        (D, 3, "prompt.draftlow", Some(Duct), Inlet),
        (HIGH, 3, "prompt.drafthigh", Some(Inlet), Outlet),
        (M, 4, "prompt.troughs", Some(Mill), WheelPath),
        (N, 4, "prompt.organpipe", Some(Fan), WindPath),
        (BASKETS, 3, "prompt.basket", Some(Vine), Basket),
        (DIALS[0], 3, "prompt.press_stone", Some(Brake), Wave),
        (DIALS[1], 3, "prompt.press_stone", Some(Wave), LeafStone),
        (
            DIALS[2],
            3,
            "prompt.press_stone",
            Some(LeafStone),
            NamesLift,
        ),
    ] {
        for i in 0..n {
            add(
                lever(at, n, i),
                Z,
                Device {
                    prompt,
                    needs,
                    sets: Some(key),
                },
                i,
            )
        }
    }
    for (at, key, need) in [(E, GardenRoot, Basket), (O, Sleeve, NamesLift)] {
        for (i, prompt) in [
            "prompt.tiltright",
            "prompt.tiltfar",
            "prompt.tiltnear",
            "prompt.tiltleft",
            "prompt.seedreset",
        ]
        .into_iter()
        .enumerate()
        {
            add(
                lever(at, 5, i),
                Z,
                Device {
                    prompt,
                    needs: Some(need),
                    sets: Some(key),
                },
                i,
            )
        }
    }
    for (i, prompt) in ["prompt.mapnorth", "prompt.mapeast"]
        .into_iter()
        .enumerate()
    {
        add(
            lever(MAPROOM, 2, i),
            Z,
            Device {
                prompt,
                needs: Some(AllWards),
                sets: Some(Globe),
            },
            i,
        )
    }
    for (p, d, prompt, needs, key) in [
        (PORT, X, "prompt.flour", Some(CanalPaddle), FlourGate),
        (C + Z * 4.07, Z, "prompt.mill", Some(FlourGate), Mill),
        (FAN + Z * 3.21, Z, "prompt.fan", Some(Outlet), Fan),
        (F + Z * 3.727, Z, "prompt.brake", None, Brake),
        (LID + Z * 2.127, Z, "prompt.cap", Some(Sleeve), WellCap),
    ] {
        add(
            p,
            d,
            Device {
                prompt,
                needs,
                sets: Some(key),
            },
            0,
        )
    }
}
pub(super) fn hub(p: Vec3, d: Vec3) -> Vec3 {
    p + d * 1.036 + Y * 1.316
}
fn post(b: &mut Builder, p: Vec3, d: Vec3, i: usize, key: Flag) {
    let q = p + d * 1.036;
    let a = hub(p, d);
    let v = Y.cross(d);
    let mut foot = Buf {
        tint: LIME,
        ..Default::default()
    };
    foot.lathe(
        Frame3::yaw(q, dir_yaw(d) + 0.386),
        &[
            (0.634, -0.163),
            (0.592, 0.142),
            (0.383, 0.247),
            (0.273, 0.837),
            (0.421, 0.962),
            (0.393, 1.034),
            (0., 1.114),
        ],
        8,
        false,
    );
    cast(b, Mat::Stone, q, &foot);
    let mut finial = Buf {
        tint: INK,
        ..Default::default()
    };
    finial.lathe(
        Frame3 {
            at: a,
            rot: Quat::from_rotation_arc(Y, d),
        },
        &[(0., -0.144), (0.538, -0.11), (0.472, 0.224), (0., 0.288)],
        12,
        false,
    );
    cast(b, Mat::Trim, a, &finial);
    let mut rim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    ring(&mut rim, a - d * 0.132, d, 0.543, 0.059, 16);
    ring(&mut rim, q + Y * 0.924, Y, 0.397, 0.062, 9);
    for s in [-1., 1.] {
        let start = q + v * 0.136 * s + Y * 0.26;
        rim.tube(
            &[
                start,
                start + v * 0.226 * s + Y * 0.193,
                a + v * 0.492 * s + Y * 0.084,
                a + v * 0.728 * s + Y * 0.313,
            ],
            0.129,
            0.062,
            6,
        );
    }
    cast(b, Mat::Gold, a, &rim);
    tube(
        b,
        a - d * 0.183,
        a - d * 0.127,
        0.416,
        Mat::Cloth,
        COLOURS[i],
    );
    if let Some(n) = puzzle::NAMES.iter().position(|&x| x == key) {
        mechanisms::carve(b, a - d * 0.23, -d, (i + [0, 2, 1][n]) % 3, 0.311)
    } else if matches!(key, GardenRoot | Sleeve) {
        if i == 4 {
            let mut order = Buf {
                tint: LIME,
                ..Default::default()
            };
            ring(&mut order, a - d * 0.233, d, 0.221, 0.044, 11);
            cast(b, Mat::Gold, a, &order)
        } else {
            let up = [-v, Y, -Y, v][i];
            let cross = d.cross(up);
            let q = a - d * 0.228;
            for j in [-1., 1.] {
                rod(
                    b,
                    Mat::Gold,
                    q + cross * j * 0.254 + up * 0.028,
                    q + up * 0.235,
                    0.047,
                    INK,
                )
            }
            rod(b, Mat::Gold, q - up * 0.251, q + up * 0.23, 0.059, INK);
        }
    } else {
        for n in 0..=i {
            let spot = a - d * 0.226 + v * (n as f32 - 0.5 * i as f32) * 0.116;
            rod(
                b,
                Mat::Gold,
                spot - Y * 0.141,
                spot + Y * 0.141,
                0.037,
                LIME,
            )
        }
    }
    // Low enough to see over, solid through the stone plinth.
    b.hull_at(
        Frame3::at(q + Y * 0.584),
        vec3(0.263, 0.624, 0.263),
        Surface::Stone,
    );
}
pub(super) fn build(b: &mut Builder) {
    controls(|p, d, dev, i| {
        b.usable(UseKind::Device(dev), p, -d, dev.needs.is_none());
        post(b, p, d, i, dev.sets.unwrap())
    });
    for (p, d, prompt, key, out) in [
        (H + Z * 3.881, Z, "prompt.collect", WellCap, Some(CitySeal)),
        (DAIS, Z, "prompt.lotusride", CitySeal, None),
    ] {
        b.usable(
            UseKind::Device(Device {
                prompt,
                needs: Some(key),
                sets: out,
            }),
            p,
            -d,
            false,
        );
    }
    b.level.camera_hints.push(crate::world::CameraHint {
        min: B + vec3(-7.216, -0.218, -8.113),
        max: B + vec3(7.235, 1.866, 6.213),
        dir: vec3(0., 0.109, 1.),
        dist: 11.437,
        fov: 1.374,
    });
    b.level.camera_hints.push(crate::world::CameraHint {
        min: A + vec3(-4.418, -0.219, -4.671),
        max: A + vec3(3.465, 1.873, 4.543),
        dir: vec3(0., 0.035, 1.),
        dist: 6.721,
        fov: 1.137,
    });
    b.level.camera_hints.push(crate::world::CameraHint {
        min: vec3(-135.317, 79.7, 266.817),
        max: vec3(-129.639, 82.917, 272.183),
        dir: vec3(-1., 0.121, 0.),
        dist: 7.57,
        fov: 1.186,
    });
    for place in [
        J, K, M, N, L, C, D, HIGH, FAN, E, O, MAPROOM, F, DIALS[0], DIALS[1], G,
    ] {
        let tilt = place == E || place == O;
        let high = [FAN, N, K, F, C, MAPROOM].contains(&place);
        b.level.camera_hints.push(crate::world::CameraHint {
            min: place + vec3(-6.872, -0.306, -1.13),
            max: place + vec3(6.872, 1.88, 4.27),
            dir: vec3(
                0.,
                if tilt {
                    -0.247
                } else if place == N {
                    0.236
                } else if high {
                    0.153
                } else {
                    0.081
                },
                1.,
            ),
            dist: if tilt {
                8.52
            } else if place == N {
                13.871
            } else if high {
                9.472
            } else {
                6.87
            },
            fov: if place == N {
                1.403
            } else if high {
                1.272
            } else {
                1.164
            },
        });
    }
}
