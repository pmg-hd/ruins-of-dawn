//! A water garden above a tiled river. Three sun discs run under
//! the jaguar's arch towards a little shrine hidden in the cliff.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, LIGHT, WATER, lantern, urn};
use sculpture::{blade, oval};
const GREEN: Vec3 = vec3(0.117, 0.456, 0.339);
const BLUE: Vec3 = vec3(0.077, 0.251, 0.547);
const FIRED: Vec3 = vec3(0.941, 0.373, 0.147);
const HONEY: Vec3 = vec3(0.984, 0.786, 0.399);
const PALE: Vec3 = vec3(0.973, 0.907, 0.731);
const BED: f32 = 66.728;

fn rosette(b: &mut Builder, p: Vec3, r: f32, n: usize) {
    let mut tile = Buf {
        tint: BLUE,
        ..Default::default()
    };
    let mut white = Buf {
        tint: PALE,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: HONEY,
        ..Default::default()
    };
    tile.lathe(
        Frame3::at(p),
        &[(r * 1.019, -0.161), (r, 0.024), (0., 0.029)],
        27,
        false,
    );
    for (k, ray) in [(0.219, 0.053), (0.808, 0.059), (0.982, 0.041)] {
        ring(&mut gold, p + Y * ray, Y, r * k, 0.046, 28)
    }
    for j in 0..n {
        let a = TAU * j as f32 / n as f32;
        let v = vec3(a.cos(), 0., a.sin());
        let cross = v.cross(Y);
        let mut petal = |from: Vec3, to: Vec3, w: f32, shade: Vec3| {
            white.tint = shade;
            let delta = (to - from).normalize();
            let side = delta.cross(Y);
            white.surface(6, 6, |u, t| {
                let b = t * PI;
                let k = (u * TAU).sin();
                from.lerp(to, t)
                    + side * w * b.sin().max(0.01) * k
                    + Y * (0.029 + 0.027 * (TAU * u).cos())
            });
        };
        let q = p + Y * 0.042;
        let tip = if j % 2 == 0 { 0.797 } else { 0.658 };
        petal(
            q + v * (r * 0.207),
            q + v * (r * tip) + cross * (r * 0.126),
            r * 0.087,
            if j % 2 == 0 { HONEY } else { MINT },
        );
        let urn = q + v * (r * 0.891);
        tile.tint = if j % 2 == 0 { FIRED } else { LIME };
        let at = Frame3::yaw(urn, dir_yaw(v));
        tile.bevel_box(at, vec3(0.281 * r * 0.489, 0.038, r * 0.059), 0.028)
    }
    let pos = p + Y * 0.052;
    oval(
        &mut gold,
        pos,
        vec3(r * 0.173, 0.089, r * 0.173),
        Quat::IDENTITY,
        16,
    );
    cast(b, Mat::Gold, p, &gold);
    cast(b, Mat::Tiles, p, &tile);
    cast(b, Mat::Marble, p, &white)
}

fn tunnel(b: &mut Builder) {
    for j in 0..3 {
        let q = vec3(-101.911 - j as f32 * 6.33, BED, 269.5);
        rosette(b, q, 3.009, 17);
        for s in [-1., 1.] {
            let side = Z * s;
            let p = q + side * 4.746;
            let mut trim = Buf {
                tint: BRASS,
                ..Default::default()
            };
            let mut fish = Buf {
                tint: FIRED,
                ..Default::default()
            };
            for k in 0..3 {
                let spot =
                    p + X * (k as f32 - 1.) * 1.783 + side * 0.611 * (k as f32 * 2.177).sin();
                let a = spot + Y * 0.091;
                oval(
                    &mut fish,
                    a + X * 0.427,
                    vec3(0.126, 0.066, 0.324),
                    Quat::IDENTITY,
                    7,
                );
                blade(&mut trim, a - X * 0.706, a + X * 0.498, Y, 0.259, 0.059);
                for h in [-1., 1.] {
                    blade(
                        &mut fish,
                        a + X * 0.311,
                        a + X * 0.654 + Z * h * 0.376,
                        Y,
                        0.139,
                        0.07,
                    )
                }
            }
            cast(b, Mat::Gold, p, &trim);
            cast(b, Mat::Tiles, p, &fish);
        }
    }
    for (i, x) in [-103.849, -112.867].into_iter().enumerate() {
        let p = vec3(x, BED, 269.5);
        let mut amber = Buf {
            tint: HONEY,
            ..Default::default()
        };
        let mut dark = Buf {
            tint: BLUE,
            ..Default::default()
        };
        let mut pearl = Buf {
            tint: PALE,
            ..Default::default()
        };
        let face = if i == 0 { X } else { -X };
        for s in [-1., 1.] {
            let d = Z * s;
            let foot = p + d * 6.441;
            let shoulder = foot + Y * 5.58;
            let end = shoulder + Y * 4.211;
            tube(b, foot - Y * 0.383, end, 0.704, Mat::Stone, DEEP);
            for k in 0..7 {
                let q = foot + Y * (0.316 + k as f32 * 1.423);
                ring(&mut amber, q, Y, 0.739, 0.067, 12);
                for h in [-1., 1.] {
                    blade(
                        &mut pearl,
                        q + face * 0.633,
                        q + face * 0.542 + d * h * 0.433 + Y * 0.917,
                        face,
                        0.197,
                        0.133,
                    )
                }
            }
            let neck = p + Y * 5.289 + d * 4.356;
            let lip = p + Y * 5.344 + d * 2.237;
            dark.tube(
                &[foot + Y * 1.971, neck - Y * 0.911 + d * 0.681, neck, lip],
                0.817,
                0.277,
                9,
            );
            for j in 0..6 {
                let q = neck.lerp(lip, j as f32 / 6.) + Y * 0.479 + face * 0.326;
                blade(&mut amber, q, q + Y * 1.133 + d * 0.462, face, 0.223, 0.116)
            }
            let out = foot - d * 0.984;
            for j in 0..4 {
                let v = out + face * (0.233 + j as f32 * 1.541);
                spray(
                    b,
                    v,
                    0.716 + 0.523 * terrain::hash(i as i32, j, 863),
                    j + 15 + i as i32,
                )
            }
        }
        cast(b, Mat::Trim, p, &dark);
        cast(b, Mat::Gold, p, &amber);
        cast(b, Mat::Marble, p, &pearl);
    }
    // Large motifs above the submerged threshold are visible from
    // the surface in either direction. A sun is missing on the east face.
    for s in [-1., 1.] {
        let face = X * s;
        let p = vec3(-108.32, 74.63, 269.5) + face * 3.789;
        let mut disc = Buf {
            tint: BLUE,
            ..Default::default()
        };
        let mut rim = Buf {
            tint: HONEY,
            ..Default::default()
        };
        oval(&mut disc, p, vec3(0.227, 2.292, 2.292), Quat::IDENTITY, 18);
        for r in [0.779, 1.772, 2.23] {
            ring(&mut rim, p + face * 0.242, face, r, 0.082, 19)
        }
        for j in 0..12 {
            let d = Quat::from_rotation_x(TAU * j as f32 / 12.) * Y;
            blade(
                &mut rim,
                p + d * 0.866 + face * 0.211,
                p + d * 1.677 + face * 0.193,
                face,
                0.169,
                0.11,
            )
        }
        cast(b, Mat::Tiles, p, &disc);
        cast(b, Mat::Gold, p, &rim);
        if s < 0. {
            ball(b.buf(Mat::Glow, p), p + face * 0.267, 0.496)
        }
        lamp(b, p + face * 2.664, vec3(0.938, 2.729, 1.983), 6.377)
    }
}

fn nest(b: &mut Builder) {
    let at = vec3(-137.393, 80., 269.5);
    let eye = at + Y * 1.981 + X * 1.114;
    let mut gold = Buf {
        tint: HONEY,
        ..Default::default()
    };
    let mut teal = Buf {
        tint: WATER,
        ..Default::default()
    };
    let mut light = Buf {
        tint: PALE,
        ..Default::default()
    };
    let mut bark = Buf {
        tint: vec3(0.743, 0.357, 0.159),
        ..Default::default()
    };
    let shape = Quat::from_rotation_y(FRAC_PI_2);
    // A fledgling sleeps with its beak under its wing.
    let base = eye - X * 0.309;
    let top = base + Y * 0.614;
    let head = top + Y * 0.649 + Z * 0.496 + X * 0.386;
    oval(&mut teal, base, vec3(1.573, 1.281, 1.189), shape, 18);
    oval(
        &mut light,
        base + X * 0.411,
        vec3(1.389, 1.181, 1.137),
        shape,
        16,
    );
    oval(&mut teal, head, vec3(1.129, 1.024, 0.936), shape, 17);
    let brow = head + X * 0.842 + Y * 0.08;
    let mut dark = Buf {
        tint: INK,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let v = Z * s;
        let start = brow + v * 0.269;
        let end = brow + v * 0.869 - X * 0.296;
        light.tube(
            &[
                start - Y * 0.21,
                start.lerp(end, 0.46) - Y * 0.391,
                end - Y * 0.197,
            ],
            0.149,
            0.106,
            9,
        );
        dark.tube(
            &[
                start + X * 0.071,
                start.lerp(end, 0.51) - Y * 0.126 + X * 0.197,
                end + X * 0.119,
            ],
            0.088,
            0.079,
            8,
        );
        let arm = top + v * 1.207;
        for i in 0..5 {
            let u = i as f32 / 4.;
            let q = arm - v * u * 0.629 + X * u * 0.472;
            let tip =
                base - Y * (0.576 - 0.343 * u) + v * (1.357 - 1.276 * u) + X * (0.961 + 0.936 * u);
            teal.tint = if i % 2 == 0 { BLUE } else { WATER };
            blade(&mut teal, q, tip, X, 0.526, 0.227);
            blade(&mut gold, q + X * 0.249, tip + X * 0.198, X, 0.126, 0.121)
        }
    }
    gold.tube(
        &[
            brow - Y * 0.389,
            brow + X * 0.381 - Y * 0.672,
            brow + X * 0.336 - Y * 1.436 - Z * 0.862,
        ],
        0.297,
        0.044,
        8,
    );
    for j in 0..3 {
        let u = j as f32;
        let p = head + Y * 0.619 + Z * (u - 1.) * 0.341;
        blade(
            &mut teal,
            p,
            p + Z * (u - 1.183) * 0.673 + Y * (0.894 - 0.074 * u) - X * 1.367,
            X,
            0.357,
            0.196,
        )
    }
    let foot = base.with_y(at.y + 0.027);
    solid(
        b,
        Mat::Stone,
        foot + Y * 0.331,
        vec3(1.663, 0.417, 2.819),
        LIGHT,
    );
    for j in 0..8 {
        let u = j as f32;
        let r = 1.347 + u * 0.091;
        let looped = (0..=21)
            .map(|i| {
                let a = TAU * (i as f32 / 21. + u * 0.213);
                let w = r + (a * 4. + u).cos() * 0.173;
                foot + Y * (0.567 + u * 0.127 + 0.169 * (a * 3. + u).sin())
                    + vec3(w * a.sin(), 0., w * 1.419 * a.cos())
            })
            .collect::<Vec<_>>();
        bark.tint = if j % 2 == 0 { HONEY } else { FIRED };
        bark.tube(&looped, 0.149, 0.143, 7)
    }
    let nimbus = at + Y * 3.067 - X * 0.917;
    ring(&mut gold, nimbus, X, 3.197, 0.236, 23);
    ring(&mut light, nimbus, X, 3.691, 0.154, 25);
    let mut halo = Buf {
        tint: DEEP,
        ..Default::default()
    };
    oval(
        &mut halo,
        nimbus - X * 0.734,
        vec3(0.914, 3.836, 3.839),
        Quat::IDENTITY,
        23,
    );
    for j in 0..15 {
        let d = Quat::from_rotation_x((j as f32 - 7.) * 0.281) * Y;
        blade(
            &mut gold,
            nimbus + d * 3.413,
            nimbus + d * 4.843 - X * 0.261,
            X,
            0.424,
            0.28,
        )
    }
    cast(b, Mat::Wood, foot, &bark);
    cast(b, Mat::Tiles, nimbus, &halo);
    cast(b, Mat::Marble, head, &light);
    cast(b, Mat::Cloth, head, &teal);
    cast(b, Mat::Gold, head, &gold);
    cast(b, Mat::Trim, head, &dark);
    for s in [-1., 1.] {
        let side = at + Z * s * 5.271;
        let peak = side + Y * 7.417;
        tube(b, side - Y * 0.557, peak, 1.171, Mat::Stone, LIGHT);
        tube(
            b,
            peak - Y * 1.136,
            peak + Y * 0.521,
            1.425,
            Mat::Tiles,
            GREEN,
        );
        let arm = peak + X * 4.287;
        girder(
            b,
            peak - X * 1.772,
            arm + X * 0.191,
            0.244,
            0.341,
            Mat::Wood,
            LIME,
        );
        girder(
            b,
            peak - Y * 3.432,
            arm - X * 0.611,
            0.216,
            0.216,
            Mat::Wood,
            BRASS,
        );
        lantern(b, arm - Y * 3.916, 3.94, true);
        spray(b, side + X * 1.429, 1.714, 631 + s as i32);
        fallvine(b, peak + X * 1.841, 3.397 + 1.709 * s, X, 52 + s as i32);
        urn(b, side + X * 4.191, 1.271, GREEN, 791 + s as i32)
    }
    houses::roof(b, at + Y * 7.762, X, 7.661, 4.383, FIRED);
    lamp(
        b,
        head + X * 3.352 + Y * 0.719,
        vec3(3.638, 2.786, 1.81),
        8.236,
    )
}

fn garden(b: &mut Builder) {
    let heart = H + Z * 4.884;
    rosette(b, H - Z * 3.819, 3.717, 18);
    let mut border = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut green = Buf {
        tint: GREEN,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let v = X * s;
        let center = heart + v * 11.296 - Z * 8.853;
        for j in 0..4 {
            let q = center + Z * (j as f32 - 1.5) * 2.126;
            spray(
                b,
                q,
                1.283 + 0.536 * terrain::hash(143, j, 77),
                23 + j + 7 * s as i32,
            )
        }
        for offset in [-2.814, 2.814] {
            let q = center + Z * offset;
            urn(b, q + v * 1.844, 1.219, BLUE, 335 + s as i32)
        }
        let path = (0..=13)
            .map(|k| {
                let t = k as f32 / 13.;
                heart + v * (1.774 + 6.724 * t + 0.547 * (t * TAU).sin()) - Z * (0.693 + 6.547 * t)
                    + Y * 0.037
            })
            .collect::<Vec<_>>();
        border.tube(&path, 0.083, 0.071, 8);
        for j in 0..6 {
            let q = path[1 + 2 * j];
            blade(
                &mut green,
                q + v * 0.143,
                q + v * 1.014 + Z * 0.472,
                Y,
                0.218,
                0.079,
            )
        }
    }
    for r in [1.774, 2.611] {
        ring(&mut border, heart + Y * 0.032, Y, r, 0.056, 26)
    }
    cast(b, Mat::Gold, heart, &border);
    cast(b, Mat::Tiles, heart, &green);

    // From the dry steps the arch frames both the fountain and the path
    // across the water. Its feet are off the line of the stair and ladder.
    let shore = vec3(-75.538, 80., 269.5);
    for s in [-1., 1.] {
        let v = Z * s;
        let foot = shore + v * 8.861;
        let root = foot.with_y(-32.679) + X * 3.582;
        let peak = foot + Y * 11.136;
        let tip = peak - v * 8.871 + Y * 2.531;
        let mut trunk = Buf {
            tint: vec3(0.794, 0.538, 0.362),
            ..Default::default()
        };
        trunk.tube(
            &[
                root,
                foot - Y * 8.344 + X * 1.338,
                foot,
                foot + Y * 4.467 + X * 1.363,
                peak,
                peak - v * 4.739 + Y * 2.311,
                tip,
            ],
            1.812,
            0.741,
            10,
        );
        trunk.tube(
            &[
                foot + Y * 1.683,
                foot + v * 1.961 + Y * 0.871,
                foot + v * 5.792 - Y * 0.341,
            ],
            0.824,
            0.237,
            9,
        );
        let arm = peak - X * 3.969 - v * 1.061;
        trunk.tube(&[peak - Y * 1.221, peak - X * 2.481, arm], 0.446, 0.176, 9);
        lantern(b, arm - Y * 3.217, 3.269, true);
        cast(b, Mat::Wood, root, &trunk);
        for j in 0..5 {
            let q = peak.lerp(tip, j as f32 * 0.189) + Y * 0.337;
            spray(
                b,
                q,
                1.593 + 0.493 * terrain::hash(723, j, 61),
                165 + j + 11 * s as i32,
            );
            if j % 2 == 0 {
                fallvine(
                    b,
                    q - X * 0.715,
                    3.917 + 1.321 * (j as f32 * 1.738 + s).cos(),
                    -X,
                    184 + j,
                )
            }
        }
    }
    for (i, p) in [
        vec3(-81.083, 80., 288.176),
        vec3(-102.512, 80., 285.443),
        vec3(-103.116, 80., 259.764),
    ]
    .into_iter()
    .enumerate()
    {
        let mut wall = Buf {
            tint: LIGHT,
            ..Default::default()
        };
        wall.lathe(
            Frame3::at(p),
            &[
                (1.871, -0.239),
                (1.73, 1.143),
                (1.491, 1.494),
                (1.287, 1.484),
                (1.121, 0.849),
                (0., 0.851),
            ],
            14,
            true,
        );
        cast(b, Mat::Marble, p, &wall);
        for j in 0..4 {
            let v = Quat::from_rotation_y(j as f32 * FRAC_PI_2) * Z;
            spray(
                b,
                p + Y * 1.111 + v * 0.841,
                1.116 + terrain::hash(21, j, 573) * 0.436,
                i as i32 * 31 + j,
            )
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    tunnel(b);
    nest(b);
    garden(b);
}
