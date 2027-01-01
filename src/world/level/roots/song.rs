//! The reed makers' hall. A kingfisher on the sound box opens its
//! wings above the five sockets. The pipe profiles stay easy to read.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, WATER, lantern};
use sculpture::{blade, oval};
const COBALT: Vec3 = vec3(0.061, 0.362, 0.709);
const GLASS: Vec3 = vec3(0.133, 0.671, 0.684);
const BONE: Vec3 = vec3(0.963, 0.844, 0.598);

pub(super) fn kingfisher(b: &mut Builder, p: Vec3, face: Vec3, r: f32) {
    let z = face * r;
    let x = Y.cross(z);
    let y = Y * r;
    let rot = Quat::from_rotation_y(dir_yaw(face));
    let mut breast = Buf {
        tint: HEAT,
        ..Default::default()
    };
    let mut indigo = Buf {
        tint: COBALT,
        ..Default::default()
    };
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut shell = Buf {
        tint: BONE,
        ..Default::default()
    };
    let mut onyx = Buf {
        tint: INK,
        ..Default::default()
    };
    // The eye stripe meets a three-part, ridged bill. Its point angles
    // toward the plaza so a player below the console can see the nostrils.
    let skull = p + y * 1.733 + z * 0.394;
    oval(&mut indigo, p, vec3(1.47, 1.874, 1.051) * r, rot, 17);
    oval(
        &mut breast,
        p + z * 0.406 - y * 0.156,
        vec3(1.279, 1.657, 0.931) * r,
        rot,
        15,
    );
    oval(
        &mut shell,
        p + y * 0.826 + z * 0.581,
        vec3(1.276, 0.746, 0.932) * r,
        rot,
        14,
    );
    oval(&mut indigo, skull, vec3(1.438, 1.155, 1.263) * r, rot, 17);
    let base = skull + z * 0.929;
    let tip = base + z * 2.097 - y * 1.687;
    let m = base.lerp(tip, 0.463) + y * 0.123;
    onyx.tube(&[base, m, tip], r * 0.531, r * 0.009, 6);
    trim.tube(
        &[base + y * 0.402, m + y * 0.227, tip + y * 0.057],
        r * 0.136,
        r * 0.028,
        7,
    );
    breast.tube(
        &[base - y * 0.322, m - y * 0.191, tip - y * 0.052],
        r * 0.218,
        r * 0.021,
        6,
    );
    for j in -3..=3 {
        let v = j as f32 / 3.;
        let root = skull + y * 0.684 + x * v * 0.867;
        let tip = skull + y * (2.047 - 0.737 * v.abs()) + x * v * 1.737 - z * 1.238;
        blade(&mut indigo, root, tip, face, r * 0.279, r * 0.259);
        blade(
            &mut shell,
            root.lerp(tip, 0.514) + z * 0.149,
            tip + z * 0.09,
            face,
            r * 0.145,
            r * 0.099,
        );
    }
    for s in [-1., 1.] {
        let v = x * s;
        let eye = skull + v * 0.828 + z * 0.992 + y * 0.116;
        let look = (face + Y.cross(face) * s * 0.32).normalize();
        let q = Quat::from_rotation_arc(Z, look);
        blade(
            &mut shell,
            eye - v * 0.359 - y * 0.376,
            eye + v * 0.664 - y * 0.121 - z * 0.484,
            face,
            r * 0.239,
            r * 0.158,
        );
        oval(&mut trim, eye, vec3(0.361, 0.392, 0.264) * r, q, 11);
        oval(
            &mut onyx,
            eye + look * r * 0.177,
            vec3(0.247, 0.268, 0.151) * r,
            q,
            10,
        );
        oval(
            &mut shell,
            eye + look * r * 0.306 + y * 0.104 + v * 0.051,
            Vec3::splat(0.064 * r),
            q,
            8,
        );
        blade(
            &mut breast,
            eye + v * 0.287 - y * 0.154,
            skull + v * 1.476 - y * 0.633 - z * 0.032,
            face,
            r * 0.229,
            r * 0.213,
        );
        let wrist = p + v * 3.221 + y * 1.766 - z * 0.439;
        let shoulder = p + v * 1.107;
        let spur = wrist + v * 1.227 + y * 0.817;
        indigo.tube(
            &[shoulder - y * 0.444, shoulder + y * 0.687, wrist, spur],
            r * 0.731,
            r * 0.297,
            10,
        );
        trim.tube(
            &[shoulder + z * 0.751, wrist + z * 0.49, spur + z * 0.211],
            r * 0.141,
            r * 0.078,
            7,
        );
        for j in 0..9 {
            let t = j as f32 / 8.;
            let root = shoulder.lerp(wrist, t) - y * 0.347;
            let tip = p + v * (2.721 + 4.139 * t) + y * (-2.064 + 4.591 * t * t)
                - z * (0.712 + 0.379 * t);
            indigo.tint = if j % 2 == 0 { COBALT } else { DEEP };
            blade(&mut indigo, root, tip, face, r * 0.461, r * 0.298);
            let ridge = root + z * 0.317;
            let end = ridge.lerp(tip, 0.73) + z * 0.238;
            blade(
                if j % 2 == 0 { &mut shell } else { &mut trim },
                ridge,
                end,
                face,
                r * 0.19,
                r * 0.088,
            );
            let point = p + v * (1.598 + 2.817 * t) + y * (-1.736 + t * 2.863) + z * 0.239;
            indigo.tint = GLASS;
            blade(
                &mut indigo,
                root + z * 0.523 + y * 0.37,
                point,
                face,
                r * 0.494,
                r * 0.244,
            );
        }
        let leg = p + v * 0.597 - y * 1.37 + z * 0.212;
        let foot = leg - y * 0.823;
        trim.tube(
            &[leg, leg - y * 0.361 - z * 0.217, foot],
            r * 0.204,
            r * 0.142,
            9,
        );
        for dx in [-1., 0., 1.] {
            let toe = foot + v * dx * 0.237;
            trim.tube(
                &[
                    foot,
                    toe + z * 0.258,
                    toe + z * 0.478 - y * 0.263,
                    toe + z * 0.369 - y * 0.593,
                ],
                r * 0.128,
                r * 0.042,
                7,
            )
        }
    }
    cast(b, Mat::Marble, p, &shell);
    cast(b, Mat::Cloth, p, &indigo);
    cast(b, Mat::Stone, p, &breast);
    cast(b, Mat::Gold, p, &trim);
    cast(b, Mat::Trim, p, &onyx)
}

fn resonators(b: &mut Builder) {
    let edge = N + Z * 11.827;
    let sill = edge + Y * 12.181;
    let mut sock = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut fire = Buf {
        tint: HEAT,
        ..Default::default()
    };
    solid(
        b,
        Mat::Wood,
        sill + Y * 0.27,
        vec3(8.749, 0.491, 1.941),
        BONE,
    );
    girder(
        b,
        sill - X * 9.234 - Z * 1.417,
        sill + X * 9.271 - Z * 1.417,
        0.563,
        0.253,
        Mat::Tiles,
        DEEP,
    );
    for s in [-1., 1.] {
        let q = edge + X * s * 7.624;
        let base = q + Z * 3.887;
        tube(
            b,
            base.with_y(-31.989),
            base + Y * 15.731,
            1.222,
            Mat::Rock,
            LIGHT,
        );
        for j in 0..6 {
            let k = j as f32;
            let p = q + Z * 3.418 - X * s * (k * 1.368);
            let foot = p - Y * 0.911;
            let height = 18.972 - k * 0.771 + (k * 1.21).cos() * 0.738;
            let tip = p + Y * height;
            sock.tube(&[foot, tip - Y * 4.182, tip - Y * 0.638], 0.541, 0.481, 14);
            let crown = Frame3::at(tip);
            brass.lathe(
                crown,
                &[
                    (0.459, -1.478),
                    (0.587, -1.442),
                    (0.627, -0.591),
                    (0.796, -0.141),
                    (0.897, 0.17),
                    (0.654, 0.069),
                    (0.579, -0.115),
                    (0.38, -0.663),
                    (0., -0.678),
                ],
                15,
                true,
            );
            ring(&mut fire, tip - Y * 0.864, Y, 0.596, 0.137, 15);
            let clip = p + Y * 14.271;
            ring(&mut brass, clip, Y, 0.619, 0.113, 14);
            if j == 0 {
                fallvine(b, clip - Z * 0.698, 6.132 + 0.724 * s, -Z, 712 + s as i32);
                spray(b, clip, 1.168, 326 + s as i32)
            }
        }
        let rail = sill + X * s * 7.029;
        girder(
            b,
            rail - Z * 0.183,
            rail - Z * 3.872,
            0.179,
            0.158,
            Mat::Wood,
            LIME,
        );
        lantern(b, rail - Z * 3.626 - Y * 2.47, 2.542, true);
        for j in 0..3 {
            let q = sill + X * s * (1.79 + j as f32 * 1.353) - Z * 2.009;
            let p = q + Y * 0.447;
            blade(
                &mut brass,
                q - X * s * 0.363,
                p + X * s * 0.828,
                -Z,
                0.249,
                0.196,
            );
            oval(&mut fire, q, vec3(0.194, 0.209, 0.164), Quat::IDENTITY, 8)
        }
    }
    cast(b, Mat::Trim, sill, &sock);
    cast(b, Mat::Gold, sill, &brass);
    cast(b, Mat::Cloth, sill, &fire);
    kingfisher(b, sill + Y * 3.67 - Z * 1.372, -Z, 1.319);
    lamp(
        b,
        sill + Y * 4.269 - Z * 5.738,
        vec3(3.113, 2.381, 1.778),
        11.541,
    )
}

fn eyrie(b: &mut Builder) {
    let q = K + Z * 11.167;
    let mut jade = Buf {
        tint: GLASS,
        ..Default::default()
    };
    let mut brass = Buf {
        tint: BRASS,
        ..Default::default()
    };
    // A high line of small pennants leaves clear space for both swept
    // positions of the two slack kites. It shows the prevailing breeze.
    let cord = |u: f32| {
        let v = 2. * u - 1.;
        q + X * v * 9.728 + Y * (13.945 + 1.53 * v * v) + Z * 1.291
    };
    let rope = (0..=23).map(|i| cord(i as f32 / 23.)).collect::<Vec<_>>();
    brass.tube(&rope, 0.073, 0.073, 7);
    for i in 0..13 {
        let u = (i as f32 + 0.5) / 13.;
        let p = cord(u);
        let dye = [COBALT, LIME, HEAT, GLASS][i % 4];
        let mut cloth = Buf {
            tint: dye,
            ..Default::default()
        };
        cloth.surface(6, 4, |x, t| {
            let fly =
                Y * (-1.647 * t) + X * 0.477 * t + Z * (0.918 * t + 0.12 * (x * 6.478 + t).sin());
            cord(u + (x - 0.5) * 0.061 * (1. - t * 0.963)) + fly
        });
        cast(b, Mat::Cloth, p, &cloth);
        if i % 4 == 0 {
            oval(&mut brass, p, Vec3::splat(0.163), Quat::IDENTITY, 8)
        }
    }
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let p = cord(i as f32);
        let foot = p.with_y(q.y - 0.244);
        tube(b, foot, p + Y * 1.046, 0.314, Mat::Wood, LIME);
        for (h, r) in [
            (0.32, 0.873),
            (1.31, 0.591),
            (8.471, 0.586),
            (13.964, 0.486),
        ] {
            let at = foot + Y * h;
            tube(b, at - Y * 0.328, at + Y * 0.337, r, Mat::Tiles, DEEP);
            ring(&mut brass, at + Y * 0.294, Y, r, 0.093, 14)
        }
        let end = foot + Y * 9.669;
        jade.tube(
            &[foot + Z * 0.261, end + Z * 1.677, p + Z * 0.917, p],
            0.198,
            0.171,
            10,
        );
        let arm = end - Z * 2.667;
        girder(
            b,
            end + Z * 0.241,
            arm - Z * 0.743,
            0.218,
            0.221,
            Mat::Wood,
            LIME,
        );
        girder(
            b,
            end - Y * 2.396,
            arm + Z * 0.569,
            0.121,
            0.121,
            Mat::Wood,
            MOSS,
        );
        lantern(b, arm - Y * 2.427, 2.467, true);
        market::cloth(b, arm + Z * 1.451, X * s, 2.341, 4.223, i * 3 + 1);
        let spike = foot + Y * 4.036;
        for j in 0..3 {
            let at = spike + Y * j as f32 * 0.969;
            blade(
                &mut jade,
                at,
                at + X * s * 1.456 + Y * 2.438,
                -Z,
                0.44,
                0.317,
            )
        }
        spray(b, foot + X * s * 0.663 + Y * 0.127, 1.786, 39 + i as i32);
    }
    cast(b, Mat::Gold, q, &brass);
    cast(b, Mat::Cloth, q, &jade)
}

fn winds(b: &mut Builder, at: Vec3, h: f32, r: f32) {
    let mut wall = Buf {
        tint: vec3(0.94, 0.733, 0.402),
        ..Default::default()
    };
    let mut leaf = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut copper = Buf {
        tint: COPPER,
        ..Default::default()
    };
    let cap = at + Y * h;
    let base = -32.647 - at.y;
    wall.lathe(
        Frame3::at(at),
        &[
            (r * 1.196, base),
            (r * 1.188, 1.917),
            (r * 1.16, 3.871),
            (r * 0.797, h - 6.674),
            (r * 0.713, h - 5.287),
            (r * 0.868, h - 4.07),
            (r * 1.086, h - 3.233),
            (r * 1.229, h - 2.361),
            (r * 1.328, h - 0.516),
            (r * 1.382, h),
            (r * 1.073, h - 0.295),
            (r * 0.931, h - 1.673),
            (r * 0.564, h - 4.21),
            (0., h - 5.217),
        ],
        17,
        false,
    );
    for (v, w) in [
        (0.043, 1.346),
        (-0.687, 1.302),
        (-3.124, 1.08),
        (-6.217, 0.774),
    ] {
        ring(&mut copper, cap + Y * v, Y, r * w, 0.221, 17)
    }
    for j in 0..13 {
        let d = Quat::from_rotation_y(TAU * j as f32 / 13.) * Z;
        let v = Y.cross(d);
        let a = at + d * r * 1.193;
        let c = cap + d * r * 0.761 - Y * 5.881;
        let tip = cap + d * r * 1.353 + Y * (1.312 + 0.596 * d.z) + v * 0.783;
        let path = [
            a - Y * 0.366,
            a + Y * 2.77,
            c - Y * 0.66,
            c,
            cap + d * r * 0.907 - Y * 3.691,
            cap + d * r * 1.249 - Y * 1.649,
            tip,
        ];
        leaf.tube(&path, 0.307, 0.128, 8);
        blade(&mut leaf, path[5], tip, d, 0.491, 0.262);
        blade(
            &mut copper,
            c - d * 0.162,
            path[5] + v * 0.327,
            d,
            0.331,
            0.181,
        );
        if j % 3 == 0 {
            let length = 7.315 + 3.71 * terrain::hash(j, h as i32, 5);
            let edge = if at.z > 50. && d.x > 0. { N.y } else { at.y };
            fallvine(
                b,
                path[5] + d * 0.324,
                length.min(path[5].y - edge - 3.039),
                d,
                651 + j,
            )
        }
    }
    cast(b, Mat::Stone, at, &wall);
    cast(b, Mat::Tiles, at, &leaf);
    cast(b, Mat::Gold, at, &copper)
}

fn pipes(b: &mut Builder) {
    for (j, place) in [D, HIGH].into_iter().enumerate() {
        let mid = place + vec3(0., 11.393, 14.163);
        let barrel = mid.with_y(place.y) + Z * 2.978 - if j == 1 { X * 6.732 } else { Vec3::ZERO };
        winds(b, barrel, if j == 0 { 27.41 } else { 22.71 }, 3.416);
        for s in [-1., 1.] {
            let elbow = mid + X * s * 3.06;
            tube(
                b,
                elbow - Z * 1.327,
                elbow + Z * 2.647,
                0.673,
                Mat::Trim,
                MOSS,
            );
            tube(
                b,
                elbow - Z * 0.205,
                elbow + Z * 0.167,
                0.803,
                Mat::Gold,
                BRASS,
            );
            let p = place + vec3(s * 4.913, 6.561, 8.262);
            let mut g = Buf {
                tint: COPPER,
                ..Default::default()
            };
            let mut bright = Buf {
                tint: BRASS,
                ..Default::default()
            };
            let path = [
                p + X * s * 0.415 - Y * 0.129,
                p + X * s * 1.288 + Z * 0.423,
                p + X * s * 1.421 + Y * 4.228 + Z * 2.678,
                elbow + Z * 1.119,
                barrel.with_y(elbow.y) + X * s * 2.139 - Z * 0.927,
            ];
            g.tube(&path, 0.396, 0.377, 12);
            for k in 0..5 {
                let u = k as f32 / 4.;
                let q = path[1].lerp(path[2], u);
                ring(
                    &mut bright,
                    q,
                    (path[2] - path[1]).normalize(),
                    0.371,
                    0.091,
                    11,
                );
            }
            let top = p + Y * 3.468;
            for v in 0..6 {
                let root = p + Y * (0.117 + 0.369 * v as f32);
                let tip = root
                    + X * s * (1.283 + 0.328 * v as f32)
                    + Y * (0.353 + v as f32 * 0.437)
                    + Z * 0.081;
                blade(&mut g, root, tip, -Z, 0.364, 0.198);
            }
            let hook = p - X * s * 2.547 + Z * 0.717;
            bright.tube(
                &[p - Y * 0.268, top, hook + Y * 1.432, hook],
                0.143,
                0.072,
                8,
            );
            cast(b, Mat::Gold, p, &bright);
            cast(b, Mat::Tiles, p, &g);
            lantern(b, p + X * s * 0.579 - Y * 2.621 - Z * 0.177, 2.644, false)
        }
        let top = place + vec3(0., 6.554, 8.322);
        let mut arch = Buf {
            tint: LIGHT,
            ..Default::default()
        };
        arch.arch(Frame3::at(top), 8.159, 0.772, 1.413, 0., PI);
        cast(b, Mat::Stone, top, &arch);
        let q = top - Z * 0.669 + Y * 4.301;
        tube(b, q - Z * 0.151, q + Z * 0.771, 1.141, Mat::Tiles, WATER);
        mechanisms::carve(b, q - Z * 0.268, -Z, 2, 0.848)
    }
    let coil = vec3(-151.629, 49.693, 38.726);
    let start = HIGH + vec3(-6.792, 10.786, 18.866);
    let end = FAN + vec3(-4.169, 6.264, 9.174);
    let mut pipe = Buf {
        tint: GLASS,
        ..Default::default()
    };
    pipe.tube(
        &[
            start,
            start - X * 6.967,
            coil - Z * 5.476,
            coil,
            coil + Z * 9.71,
            end - Z * 0.433,
            end,
        ],
        0.996,
        0.698,
        13,
    );
    cast(b, Mat::Trim, coil, &pipe);
    let end = FAN + vec3(0., 7.216, 12.611);
    tube(b, end - Z * 4.826, end + Z * 2.268, 0.728, Mat::Trim, BRASS);
    winds(b, end.with_y(45.), 17.691, 3.791)
}
pub(super) fn build(b: &mut Builder) {
    eyrie(b);
    pipes(b);
    resonators(b)
}
