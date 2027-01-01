//! The orchard. The colour of a ripe fruit and the leaf under the hoist
//! recur on the rolling bed. Barrel trellises shelter the cutting benches.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, lantern};
use sculpture::{blade, oval};

const SAFFRON: Vec3 = vec3(0.991, 0.507, 0.113);
const BLOOM: Vec3 = vec3(0.977, 0.255, 0.242);
const GREEN: Vec3 = vec3(0.393, 0.638, 0.187);

pub(super) fn fruit(b: &mut Builder, p: Vec3, r: f32, n: i32) {
    let mut flesh = Buf {
        tint: if n % 2 == 0 { BLOOM } else { SAFFRON },
        ..Default::default()
    };
    let mut rind = Buf {
        tint: HEAT,
        ..Default::default()
    };
    let mut bud = Buf {
        tint: GREEN,
        ..Default::default()
    };
    oval(
        &mut flesh,
        p,
        vec3(0.437, 0.591, 0.454) * r,
        Quat::IDENTITY,
        10,
    );
    for j in 0..6 {
        let a = TAU * (j as f32 / 6. + n as f32 * 0.227);
        let d = vec3(a.sin(), 0., a.cos());
        let tip = p + Y * r * 0.398 + d * r * 0.172;
        let base = p + Y * r * 0.486;
        let end = base + (d * 0.421 + Y * (0.343 + 0.226 * a.sin())) * r;
        let path = (0..=7)
            .map(|j| {
                let t = (j as f32 - 3.5) * 0.364;
                p + r * (d * t.cos() * 0.441 + Y * t.sin() * 0.596)
            })
            .collect::<Vec<_>>();
        rind.tube(&path, r * 0.044, r * 0.032, 5);
        blade(&mut bud, tip, end, d, r * 0.142, r * 0.117)
    }
    cast(b, Mat::Cloth, p, &flesh);
    cast(b, Mat::Tiles, p, &bud);
    cast(b, Mat::Cloth, p, &rind);
}
fn hanging(b: &mut Builder, p: Vec3, h: f32, i: i32) {
    let mut wicker = Buf {
        tint: LIGHT,
        ..Default::default()
    };
    let q = p - Y * h;
    wicker.lathe(
        Frame3::at(q),
        &[
            (0., -0.396),
            (0.398, -0.377),
            (0.732, 0.189),
            (0.713, 0.297),
            (0.592, 0.296),
            (0.378, 0.073),
            (0., 0.041),
        ],
        12,
        false,
    );
    for j in 0..5 {
        let f = j as f32;
        ring(
            &mut wicker,
            q + Y * (f * 0.153 - 0.318),
            Y,
            0.448 + f * 0.084,
            0.067,
            12,
        );
    }
    for j in 0..9 {
        let angle = j as f32 * TAU / 9.;
        let d = vec3(angle.sin(), 0., angle.cos());
        let a = q + d * 0.746 + Y * 0.28;
        wicker.tube(&[q + d * 0.398 - Y * 0.348, a], 0.05, 0.054, 6);
        if j % 3 == 0 {
            wicker.tube(&[p, p.lerp(q, 0.183), a], 0.053, 0.041, 6)
        }
    }
    cast(b, Mat::Wood, p, &wicker);
    spray(b, q + Y * 0.251, 0.639, 11 * i);
    if i % 2 == 1 {
        fallvine(
            b,
            q + X * 0.681 + Y * 0.173,
            1.727 + 0.389 * (i as f32).sin(),
            -Z,
            i + 586,
        )
    }
}

fn awning(b: &mut Builder, at: Vec3, d: Vec3, k: usize) {
    let side = Y.cross(d);
    let twist = |x: f32, t: f32| {
        let a = PI * (t * 0.837 + 0.0815);
        at + d * (3.976 * a.cos())
            + Y * (5.431 + 3.651 * a.sin() + 0.251 * (x * 2.671 + a).sin())
            + side * x
    };
    let mut wood = Buf {
        tint: LIGHT,
        ..Default::default()
    };
    let mut fabric = Buf::default();
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for i in 0..=6 {
        let u = i as f32;
        let x = (u - 3.) * 1.589;
        if i % 3 == 0 {
            let arc = (0..=13)
                .map(|j| twist(x, j as f32 / 13.))
                .collect::<Vec<_>>();
            wood.tube(&arc, 0.272, 0.259, 8);
            for j in [0., 1.] {
                let p = twist(x, j);
                let toe = p.with_y(at.y - 0.223);
                let lintel = p + side * (if i == 0 { 1.477 } else { -1.477 });
                wood.tube(&[toe, p], 0.236, 0.219, 9);
                wood.tube(&[p - Y * 1.684, lintel], 0.117, 0.125, 7);
                for v in [0.318, 0.679, 4.639] {
                    ring(&mut gold, toe + Y * v, Y, 0.253, 0.083, 10);
                }
                if i == 0 || i == 6 {
                    let corner = p + d * (1.131 - 2.262 * j);
                    wood.tube(&[p, corner], 0.132, 0.181, 9);
                    fallvine(
                        b,
                        p + d * (0.415 - 0.839 * j),
                        2.316 + 1.269 * (j + u).sin(),
                        d,
                        453 + i,
                    );
                    lantern(b, corner - Y * 1.818, 1.863, j == 0.)
                }
            }
        }
        if i > 0 {
            fabric.tint = if i % 2 == 0 {
                LIME
            } else {
                [BLOOM, SAFFRON, HEAT][k % 3]
            };
            let sheet = |s: f32, t: f32| {
                let a = TAU * s * 3. + t * 0.623;
                let p = twist(x - 1.589 + s * 1.589, t);
                p + Y * ((0.037 * a.sin() - 0.143) * (PI * s).sin()) + d * (0.059 * a.cos())
            };
            // The canvas catches sunlight on the crown. Both awnings can
            // be reached by jumping from the carved ribs above the market.
            fabric.surface(9, 15, sheet);
            let edge = twist(x - 0.794, 0.);
            let lip = |s: f32, t: f32| {
                sheet(s, 0.) - Y * ((0.529 + 0.343 * (s * PI).sin()) * t)
                    + d * ((0.339 + 0.121 * (s * TAU).sin()) * t)
            };
            fabric.surface(10, 4, |s, t| lip(1. - s, t));
            gold.tube(
                &(0..=8).map(|j| lip(j as f32 / 8., 1.)).collect::<Vec<_>>(),
                0.061,
                0.052,
                6,
            );
            if i != 2 {
                hanging(
                    b,
                    edge - d * 0.444,
                    1.258 + 0.531 * (u * 2.132).cos(),
                    i + 13 * k as i32,
                )
            }
        }
    }
    for t in [0., 0.5, 1.] {
        let path = (0..=16)
            .map(|j| twist((j as f32 - 8.) * 0.628, t))
            .collect::<Vec<_>>();
        wood.tube(&path, 0.159, 0.196, 8)
    }
    cast(b, Mat::Wood, at, &wood);
    cast(b, Mat::Cloth, at, &fabric);
    cast(b, Mat::Gold, at, &gold);
    // A bench with slotted bins. The nearer aisle is kept free.
    let top = at - d * 1.24 + Y * 1.624;
    solid(
        b,
        Mat::Wood,
        top,
        side.abs() * 4.632 + d.abs() * 1.191 + Y * 0.147,
        LIME,
    );
    for x in [-4.261, -0.119, 4.163] {
        let foot = top + side * x - Y * 1.785;
        solid(
            b,
            Mat::Wood,
            foot + Y * 0.864,
            d.abs() * 1.086 + side.abs() * 0.236 + Y * 0.877,
            SHADE,
        );
    }
    for i in 0..4 {
        let peg = top + side * (i as f32 - 1.5) * 2.211 + Y * 0.413;
        for s in [-1., 1.] {
            solid(
                b,
                Mat::Wood,
                peg + d * s * 0.739,
                side.abs() * 1.051 + d.abs() * 0.079 + Y * 0.269,
                BRASS,
            );
            solid(
                b,
                Mat::Wood,
                peg + side * s * 0.947,
                d.abs() * 0.671 + side.abs() * 0.078 + Y * 0.253,
                MOSS,
            )
        }
        for j in 0..4 {
            let n = i * 7 + j + k as i32 * 31;
            let q = peg + side * ((j % 2) as f32 - 0.5) * 0.792 + d * ((j / 2) as f32 - 0.5) * 0.63;
            if (i + k as i32) % 2 == 0 {
                fruit(b, q + Y * 0.162, 0.741, n)
            } else {
                spray(b, q - Y * 0.037, 0.361 + 0.184 * terrain::hash(i, j, 33), n)
            }
        }
    }
}

fn seat(b: &mut Builder) {
    // Leave three impressions in the paving. Only one is actually empty.
    // The carving lies lower than the basket even at full extension.
    for i in 0..3 {
        let p = BASKETS + Z * 8.533 + X * ((i as f32 - 1.) * 3.06);
        let mut inlay = Buf {
            tint: DEEP,
            ..Default::default()
        };
        inlay.lathe(
            Frame3::at(p),
            &[(1.136, -0.042), (1.094, 0.018), (0., 0.019)],
            18,
            false,
        );
        cast(b, Mat::Marble, p, &inlay);
        let mut gold = Buf {
            tint: BRASS,
            ..Default::default()
        };
        ring(&mut gold, p + Y * 0.034, Y, 1.061, 0.049, 18);
        let q = p + Y * 0.043;
        let d = (X + Z) * 0.467;
        let mut leaf = Buf {
            tint: MINT,
            ..Default::default()
        };
        if i == 2 {
            blade(&mut leaf, q - d, q + d, Y, 0.417, 0.031);
            gold.tube(&[q - d, q + Y * 0.044, q + d], 0.026, 0.031, 7);
        } else {
            for k in [-1., 1.] {
                let v = X * 0.476 + Z * k * 0.496;
                gold.tube(&[q - v, q + v], 0.039, 0.037, 6)
            }
        }
        cast(b, Mat::Gold, q, &gold);
        if i == 2 {
            cast(b, Mat::Tiles, q, &leaf)
        }
    }
}

fn arbor(b: &mut Builder) {
    // Two branches bend into a single arch over the bed. The crown is
    // visible under the last swing and leaves the overhead view open.
    let foot = E + Z * 16.247;
    let crest = foot + Y * 10.896;
    let mut bark = Buf {
        tint: vec3(0.789, 0.428, 0.197),
        ..Default::default()
    };
    let mut veins = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut flower = Buf {
        tint: BLOOM,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let v = X * s;
        let root = foot + v * 7.565;
        let rib = [
            root - Y * 0.361,
            root - v * 0.767 + Y * 2.844,
            root + v * 0.183 + Y * 6.061,
            root - v * 0.689 + Y * 7.566,
            crest + v * 4.12 - Y * 1.151,
            crest,
        ];
        bark.tube(&rib, 0.806, 0.382, 11);
        for delta in [-1., 1.] {
            let q = root - Z * 1.821 + v * delta * 0.791;
            bark.tube(
                &[
                    rib[1] + Y * 1.516,
                    rib[1] - Z * 0.252,
                    q + Y * 0.773,
                    q - Y * 0.191,
                ],
                0.443,
                0.151,
                9,
            );
            spray(b, q + v * 0.122, 0.786, 19 + (s * 7. + delta) as i32)
        }
        for i in 0..4 {
            let u = i as f32;
            let a = rib[2 + i % 2] + Y * (u * 0.44);
            let end = a + v * (0.353 + u * 1.193) + Y * (5.288 - u * 0.977);
            let mut leaf = Buf {
                tint: if i % 2 == 0 { MOSS } else { GREEN },
                ..Default::default()
            };
            blade(&mut leaf, a, end, -Z, 0.489 + 0.12 * u, 0.569);
            cast(b, Mat::Tiles, root, &leaf);
            veins.tube(
                &[
                    a - Z * 0.296,
                    a.lerp(end, 0.46) - Z * 0.609,
                    end - Z * 0.032,
                ],
                0.103,
                0.046,
                7,
            )
        }
        let at = rib[4];
        for i in 0..4 {
            let tip = at + X * s * i as f32 * 0.687;
            fallvine(
                b,
                tip,
                2.374 + 0.986 * (i as f32 + 2.39 * s).sin(),
                -Z,
                i + 33,
            )
        }
        hanging(b, at, 2.628, 27 + s as i32);
        lantern(b, rib[3] - Z * 0.436 - Y * 2.271, 2.356, true)
    }
    let q = crest - Z * 0.531;
    for i in 0..19 {
        let a = i as f32 * 2.399;
        let d = vec3(a.cos(), a.sin(), 0.);
        let short = i % 2 == 0;
        flower.tint = if short { SAFFRON } else { BLOOM };
        let p = q + d * 0.683 - Z * (if short { 0.491 } else { 0.061 });
        let tip = q + d * (if short { 2.162 } else { 3.133 }) + Z * 0.614;
        blade(
            &mut flower,
            p,
            tip,
            -Z,
            if short { 0.563 } else { 0.776 },
            0.492,
        );
    }
    cast(b, Mat::Wood, crest, &bark);
    cast(b, Mat::Gold, crest, &veins);
    cast(b, Mat::Cloth, crest, &flower);
    fruit(b, q - Z * 0.921, 1.971, 25);
}

fn old_bough(b: &mut Builder) {
    let mut timber = Buf {
        tint: vec3(0.593, 0.417, 0.284),
        ..Default::default()
    };
    // Roots along the retaining wall at the first turn lead the eye
    // up the stairs instead of taking a player to a blank cliff.
    let bank = vec3(-4.476, 32., 104.713);
    let spur = vec3(31., 44., 101.837);
    let tip = vec3(46.16, 46.726, 102.737);
    let path = [
        bank.with_y(-32.976) - X * 8.796,
        bank - Y * 17.226 - X * 4.818,
        bank - Y * 3.773,
        bank + Y * 2.36,
        bank + X * 6.76 + Y * 4.411,
        bank + X * 12.39 + Y * 3.26,
        bank.lerp(spur, 0.697) - Y * 1.219,
        spur,
        tip,
    ];
    timber.tube(&path, 3.873, 0.774, 11);
    let mut ties = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for (j, p) in path.iter().enumerate().skip(3) {
        let d = if j % 2 == 0 { 1. } else { -1. };
        // Lift the side shoots clear of the thicker, traversable limb.
        let center = *p + Y * (if (4..=7).contains(&j) { 7.294 } else { 3.347 });
        let crown = center + X * (3.911 * d) + Y * 1.676 + Z * 1.829;
        let leaf = crown + X * d * 3.293 - Y * 0.343;
        timber.tube(
            &[*p, center - 2.19 * Y + X * d, center, crown, leaf],
            0.926,
            0.269,
            8,
        );
        spray(b, crown, 1.657, j as i32 + 5);
        spray(b, leaf, 0.891, j as i32 + 89);
        let j = j as i32;
        for i in 0..3 {
            let start = leaf.lerp(crown, i as f32 * 0.405);
            let length = if (4..=7).contains(&j) {
                1.243 + 0.355 * terrain::hash(j, i, 17)
            } else {
                3.828 + 0.661 * terrain::hash(j, i, 17)
            };
            fallvine(b, start, length, -Z, j * 7 + i)
        }
        let end = center.lerp(crown, 0.823) - Z * 1.771;
        timber.tube(&[center.lerp(crown, 0.693), end], 0.166, 0.129, 8);
        lantern(b, end - Y * 1.463, 1.527, j % 2 == 1);
        ring(&mut ties, end + Z * 0.294, Z, 0.167, 0.061, 8)
    }
    let knee = vec3(63.662, 44., 102.641);
    timber.tube(
        &[
            knee.with_y(-32.341) + X * 6.834,
            knee - Y * 8.722,
            knee + Y * 2.736,
            knee + Y * 10.253 - X * 1.086,
            knee + Y * 14.642 - X * 8.417,
        ],
        2.148,
        0.996,
        10,
    );
    let arch = vec3(54.366, 53.641, 102.138);
    timber.tube(
        &[
            tip - Y * 2.447,
            tip + X * 1.451,
            tip + Y * 4.995,
            arch,
            arch + X * 4.238 - Y * 0.762,
            knee + Y * 4.883,
        ],
        1.237,
        0.523,
        10,
    );
    timber.tube(
        &[
            arch + X * 2.91,
            arch - X * 0.17,
            arch - Y * 0.911 - X * 3.749,
            tip + Y * 4.918,
        ],
        0.329,
        0.407,
        8,
    );
    for j in 0..8 {
        let start = arch + X * ((j as f32 - 3.4) * 1.286) - Y * (j as f32 * 0.619).cos().powi(2);
        spray(b, start, 1.136 + 0.543 * terrain::hash(j, 0, 311), 114 + j);
        if j % 2 == 0 {
            fallvine(
                b,
                start,
                1.651 + 0.875 * terrain::hash(j, 1, 932),
                -Z,
                575 + j,
            )
        }
    }
    cast(b, Mat::Wood, bank, &timber);
    cast(b, Mat::Gold, bank, &ties);
}

pub(super) fn build(b: &mut Builder) {
    awning(b, L + vec3(-11.771, 0., 7.837), -Z, 0);
    awning(b, L + vec3(10.861, 0., 7.429), -Z, 1);
    seat(b);
    arbor(b);
    old_bough(b);
}
