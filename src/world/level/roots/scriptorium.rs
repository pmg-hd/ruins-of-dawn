//! In the story hall each roll has a coloured clay stopper. Heavy
//! crossbeams above the two side aisles carry a ribbed, vented roof.
use super::*;
use grove::{fallvine, spray};
use houses::{DEEP, HEAT, LIGHT, lantern};
use sculpture::{blade, oval};
const RED: Vec3 = vec3(0.796, 0.193, 0.117);
const INK_BLUE: Vec3 = vec3(0.106, 0.288, 0.407);
const LOTUS: Vec3 = vec3(0.942, 0.577, 0.102);
const LEATHER: Vec3 = vec3(0.717, 0.408, 0.244);
const PARCHMENT: Vec3 = vec3(0.958, 0.826, 0.551);

fn cabinet(b: &mut Builder, p: Vec3, d: Vec3, rows: usize, seed: i32) {
    let x = Y.cross(d);
    let face = Quat::from_rotation_arc(Y, d);
    let axle = Quat::from_rotation_arc(Z, d);
    let mut wood = Buf {
        tint: LEATHER,
        ..Default::default()
    };
    let mut gold = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut scroll = Buf {
        tint: PARCHMENT,
        ..Default::default()
    };
    let mut wax = Buf::default();
    let h = rows as f32 * 1.577;
    let half = x.abs() * 2.72;
    solid(
        b,
        Mat::Wood,
        p - d * 0.789 + Y * h * 0.499,
        x.abs() * 2.519 + d.abs() * 0.166 + Y * (h * 0.511),
        INK,
    );
    for s in [-1., 1.] {
        let q = p + x * s * 2.621;
        solid(
            b,
            Mat::Wood,
            q + Y * h * 0.508,
            x.abs() * 0.172 + d.abs() * 0.939 + Y * (h * 0.501),
            LIGHT,
        );
        let a = q + d * 0.929;
        wood.tube(&[a, a + Y * (h + 0.281)], 0.184, 0.133, 8);
        for i in [0.379, h - 0.176] {
            ring(&mut gold, a + Y * i, Y, 0.18, 0.073, 9)
        }
    }
    for i in 0..=rows {
        let g = p + Y * (i as f32 * 1.577);
        let edge = if i == rows { 1.216 } else { 0.864 };
        solid(b, Mat::Wood, g, half + d.abs() * edge + Y * 0.141, LIME);
        let faceplate = g + d * edge;
        wood.tube(
            &[faceplate - x * 2.433, faceplate + x * 2.434],
            0.11,
            0.091,
            8,
        );
        if i == rows {
            continue;
        }
        let colour = [RED, INK_BLUE, LOTUS, DEEP][(seed as usize + i) % 4];
        let random = |j: i32| terrain::hash(seed, j, i as i32 + 33);
        let q = g + Y * 0.769;
        solid(
            b,
            Mat::Wood,
            q,
            x.abs() * 0.127 + d.abs() * 0.861 + Y * 0.731,
            MOSS,
        );
        for j in 0..4 {
            let offset = (j as f32 - 1.5) * 1.14;
            let z = 0.612 + 0.216 * random(j);
            let a = q + x * offset + d * z - Y * 0.091;
            let r = 0.441 - 0.144 * random(j + 9);
            if random(j + 13) > 0.816 {
                // Palm leaves, lashed into quires with a bright silk tie.
                for k in 0..3 {
                    let v = k as f32;
                    let shelf = a + Y * (0.219 * v - 0.301) - d * 0.629;
                    let q = Frame3::yaw(shelf, 0.121 * (k - 1) as f32);
                    scroll.bevel_box(q, x.abs() * 0.483 + d.abs() * 0.728 + Y * 0.084, 0.039);
                    wax.tint = colour;
                    wax.bevel_box(q, x.abs() * 0.092 + d.abs() * 0.746 + Y * 0.113, 0.03)
                }
                continue;
            }
            scroll.lathe(
                Frame3 { at: a, rot: face },
                &[(r, -1.256), (r, 0.081), (r * 0.877, 0.143), (0., 0.148)],
                9,
                false,
            );
            wax.tint = colour;
            ring(&mut wax, a + d * 0.137, d, r * 0.794, 0.048, 10);
            if random(j + 44) > 0.39 {
                oval(
                    &mut wax,
                    a + d * 0.177,
                    vec3(r * 0.564, r * 0.557, 0.107),
                    axle,
                    8,
                );
                let tip = a + d * 0.191 + Y * r * 0.122;
                blade(&mut gold, tip, tip - Y * 0.611 + d * 0.31, d, 0.107, 0.094)
            } else {
                let line = (0..15)
                    .map(|k| {
                        let t = k as f32 * 0.723;
                        a + d * 0.151 + (x * t.cos() + Y * t.sin()) * r * (0.727 - 0.051 * t)
                    })
                    .collect::<Vec<_>>();
                wood.tube(&line, 0.036, 0.031, 5)
            }
        }
    }
    cast(b, Mat::Wood, p, &wood);
    cast(b, Mat::Gold, p, &gold);
    cast(b, Mat::Marble, p, &scroll);
    cast(b, Mat::Cloth, p, &wax);
}

fn stacks(b: &mut Builder) {
    let p = vec3(-17., 48., 226.132);
    let dx = 5.788;
    solid(
        b,
        Mat::StoneDeep,
        p + Z * 1.479 - Y * 31.84,
        vec3(9.326, 47.759, 1.863),
        LIGHT,
    );
    let ledge = p - Z * 0.983;
    for h in [0.246, 9.261, 15.578] {
        solid(
            b,
            Mat::Stone,
            ledge + Y * h,
            vec3(9.617, 0.497, 1.624),
            PARCHMENT,
        );
        solid(
            b,
            Mat::Tiles,
            ledge + Y * (h + 0.358),
            vec3(9.718, 0.162, 1.754),
            DEEP,
        )
    }
    for j in -1..=1 {
        let at = ledge + X * dx * j as f32 - Z * 0.354;
        cabinet(b, at + Y * 0.968, -Z, 5, 151 + j);
        cabinet(b, at + Y * 10.118, -Z, 3, 371 + j);
        let arm = at + Y * 14.921 - Z * 1.069;
        girder(
            b,
            arm + Z * 1.791,
            arm - Z * 2.512,
            0.132,
            0.197,
            Mat::Wood,
            LIME,
        );
        girder(
            b,
            arm - Y * 1.816 + Z * 0.319,
            arm - Z * 1.954,
            0.078,
            0.139,
            Mat::Wood,
            MOSS,
        );
        if j != 0 {
            lantern(b, arm - Z * 2.336 - Y * 3.492, 3.544, true);
            fallvine(
                b,
                arm + X * j as f32 * 1.773 + Y * 1.625,
                6.413 + 1.311 * j as f32,
                -Z,
                j + 32,
            );
            market::cloth(
                b,
                arm - Z * 1.74,
                -Z,
                2.286,
                4.331,
                if j < 0 { 0 } else { 3 },
            );
        } else {
            let q = arm - Z * 0.723;
            tube(b, q, q + Z * 1.73, 2.137, Mat::Tiles, INK_BLUE);
            let mut trim = Buf {
                tint: BRASS,
                ..Default::default()
            };
            for k in 0..8 {
                let a = k as f32 * TAU / 8.;
                let d = vec3(a.cos(), a.sin(), 0.);
                blade(
                    &mut trim,
                    q - Z * 0.153,
                    q + d * if k % 2 == 0 { 1.829 } else { 1.062 },
                    -Z,
                    0.241,
                    0.254,
                )
            }
            ring(&mut trim, q, Z, 2.091, 0.158, 19);
            cast(b, Mat::Gold, q, &trim);
        }
    }
    houses::roof(b, p + Y * 16.118, -Z, 9.786, 4.811, HEAT);
    // The lower reading room stands in the shadow of the upper court.
    let side = vec3(-9.359, 52., 234.731);
    solid(
        b,
        Mat::StoneDeep,
        side - X * 0.836 - Y * 35.174,
        vec3(1.048, 48.293, 6.168),
        LIGHT,
    );
    for n in [-1., 1.] {
        let root = side + Z * (n * 2.894);
        cabinet(b, root + X * 0.953 + Y * 0.514, X, 4, 53 + n as i32);
        cabinet(b, root + X * 0.941 + Y * 7.227, X, 3, 73 + n as i32);
        for h in [0.227, 6.994, 12.356] {
            solid(
                b,
                Mat::Wood,
                root + X * 0.804 + Y * h,
                vec3(1.604, 0.245, 2.836),
                MOSS,
            )
        }
        let hook = root + X * 0.755 + Y * 9.848 + Z * n * 2.711;
        girder(b, hook, hook + X * 3.741, 0.143, 0.147, Mat::Wood, BRASS);
        lantern(b, hook + X * 3.174 - Y * 3.334, 3.372, true)
    }
    let stair = side + vec3(2.839, 0., -0.611);
    for j in 0..3 {
        let foot = stair + Z * 0.839 * j as f32 - X * 0.244 * j as f32;
        if j == 1 {
            continue;
        }
        tube(
            b,
            foot - Y * 0.349 + X * 1.332,
            foot + Y * 8.737 - X * 0.767,
            0.16,
            Mat::Wood,
            LIME,
        );
    }
    for j in 0..10 {
        let u = j as f32 * 0.097 + 0.078;
        let q = stair + Y * (u * 8.737) + X * (1.332 - u * 2.099);
        tube(
            b,
            q - Z * 0.083,
            q + Z * 1.789 - X * 0.489,
            0.103,
            Mat::Wood,
            BRASS,
        );
    }
}

fn roof(b: &mut Builder) {
    // Elliptical section with a central light well. The coffered inside
    // and the tiled outside have separate skins and a common fascia.
    let at = F + Y * 11.783;
    let soffit =
        |a: f32, z: f32, r: f32| at + vec3((14.843 + r) * a.sin(), (9.641 + r) * a.cos(), z);
    let mut ribs = Buf {
        tint: PARCHMENT,
        ..Default::default()
    };
    let mut copper = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut roof = Buf {
        tint: DEEP,
        ..Default::default()
    };
    let mut vault = Buf::default();
    for i in 0..=4 {
        let z = i as f32 * 5.489 - 10.489;
        let rib = |r: f32, z: f32| {
            (0..=26)
                .map(|j| soffit((j as f32 - 13.) * PI / 26., z, r))
                .collect::<Vec<_>>()
        };
        // The middle rib is cut short where the lens sits.
        if i != 2 {
            ribs.tube(&rib(-0.121, z), 0.472, 0.476, 9);
            copper.tube(&rib(-0.573, z), 0.137, 0.143, 7);
        }
        if i == 4 {
            continue;
        }
        for j in 0..12 {
            let a = (j as f32 - 6.) * PI / 12.;
            if (i == 1 || i == 2) && (j == 5 || j == 6) {
                continue;
            }
            let sheet = |u: f32, v: f32, r: f32| soffit(a + u * PI / 12., z + v * 5.489, r);
            vault.tint = if (i + j) % 2 == 0 { INK_BLUE } else { DEEP };
            vault.surface(5, 3, |u, v| sheet(u, v, 0.));
            roof.surface(5, 4, |u, v| sheet(1. - u, v, 0.514));
            let first = sheet(0.023, 0.032, -0.033);
            let last = sheet(0.978, 0.971, -0.023);
            copper.tube(
                &[
                    first,
                    sheet(0.026, 0.963, -0.047),
                    last,
                    sheet(0.97, 0.027, -0.045),
                    first,
                ],
                0.071,
                0.067,
                6,
            );
            let p = sheet(0.5, 0.5, -0.042);
            let outward = (p - at).with_z(0.).normalize();
            let cross = Z.cross(outward);
            for delta in [-1., 1.] {
                blade(
                    &mut copper,
                    p + cross * 0.321 * delta,
                    p + Z * 2.11 * delta,
                    -outward,
                    0.463,
                    0.231,
                );
                blade(
                    &mut ribs,
                    p - Z * 0.041 * delta,
                    p + cross * 1.21 * delta,
                    -outward,
                    0.264,
                    0.189,
                )
            }
            oval(&mut ribs, p, Vec3::splat(0.268), Quat::IDENTITY, 7);
        }
    }
    for s in [-1., 1.] {
        let edge = soffit(s * FRAC_PI_2, 0., 0.);
        solid(
            b,
            Mat::StoneDeep,
            edge,
            vec3(1.61, 0.746, 11.759),
            PARCHMENT,
        );
        solid(
            b,
            Mat::Tiles,
            edge + Y * 0.721,
            vec3(1.884, 0.243, 11.973),
            DEEP,
        );
        for z in [-6.719, 7.184] {
            let toe = edge.with_y(F.y) + Z * z;
            let q = toe + Y * 11.68;
            let mut pier = Buf {
                tint: LIGHT,
                ..Default::default()
            };
            pier.lathe(
                Frame3::yaw(toe, s * 0.471),
                &[
                    (0.47, -0.224),
                    (1.137, -0.257),
                    (1.21, 1.184),
                    (1.055, 1.578),
                    (0.831, 1.843),
                    (0.949, 8.07),
                    (1.251, 9.151),
                    (1.286, 9.712),
                    (1.854, 11.472),
                    (1.681, 11.687),
                    (0., 11.714),
                ],
                8,
                false,
            );
            cast(b, Mat::Stone, toe, &pier);
            for h in [1.196, 1.681, 8.614, 9.227, 10.183] {
                ring(
                    &mut copper,
                    toe + Y * h,
                    Y,
                    if h < 9.6 { 1.174 } else { 1.54 },
                    0.129,
                    12,
                )
            }
            let book = q - X * s * 1.446 + Y * 0.364;
            girder(
                b,
                q - X * s * 0.353,
                q - X * s * 3.851,
                0.286,
                0.33,
                Mat::Wood,
                LIGHT,
            );
            girder(
                b,
                q - X * s * 0.217 - Y * 3.927,
                q - X * s * 3.524 - Y * 0.316,
                0.241,
                0.238,
                Mat::Wood,
                LIME,
            );
            lantern(b, q - X * s * 3.652 - Y * 5.633, 5.762, true);
            market::cloth(b, book, -X * s, 3.221, 5.947, if z > 0. { 0 } else { 5 });
            let pot = toe - X * s * 0.962 + Z * 1.516;
            houses::urn(b, pot, 1.393, if s > 0. { HEAT } else { INK_BLUE }, 98);
            spray(b, pot + Y * 2.082, 1.181, 154);
        }
        let foot = edge - Y * 9.126 - X * s * 0.776;
        cabinet(b, foot, -X * s, 5, 178 + s as i32);
        painted(
            b,
            Mat::Wood,
            foot - Y * 0.427,
            X * 1.129 + Y * 0.384 + Z * 3.763,
            MOSS,
            0.035,
        );
        b.hull_at(
            Frame3::at(foot - Y * 0.427),
            vec3(1.105, 0.36, 3.739),
            Surface::Wood,
        );
        for dir in [-1., 1.] {
            let leg = foot - Y * 0.547 + Z * 3.591 * dir;
            girder(
                b,
                leg,
                leg.with_y(F.y - 0.341),
                0.461,
                0.381,
                Mat::Wood,
                LIME,
            );
            // Join the cheek to the floor post, without leaving a slit
            // under its diagonal that only the capsule can fit through.
            girder(
                b,
                leg - Y * 1.627,
                leg + Z * dir * 2.927 + Y * 3.447,
                0.251,
                0.307,
                Mat::Wood,
                INK,
            )
        }
    }
    let glass = soffit(0., 0.497, 0.031);
    for j in 0..3 {
        let r = 3.81 - j as f32 * 0.639;
        ring(&mut copper, glass - Y * 0.197, Y, r, 0.136, 30)
    }
    for j in 0..14 {
        let a = TAU * j as f32 / 14.;
        let d = vec3(a.sin(), 0., a.cos());
        let cross = d.cross(Y);
        let mut pane = Buf {
            tint: if j % 2 == 0 { MINT } else { LOTUS },
            ..Default::default()
        };
        blade(
            &mut pane,
            glass + d * 2.431,
            glass + d * 3.772 + cross * 0.517,
            -Y,
            0.604,
            0.149,
        );
        cast(b, Mat::Cloth, glass, &pane)
    }
    for sign in [-1., 1.] {
        let p = glass + Z * 5.413 * sign;
        copper.tube(&[p, glass + Z * 3.739 * sign], 0.199, 0.21, 9);
        for s in [-1., 1.] {
            let q = glass + X * s * 3.831 - Y * 0.283;
            ribs.tube(&[q, q + Z * 5.371 * sign, p], 0.232, 0.237, 9)
        }
    }
    cast(b, Mat::Stone, at, &ribs);
    cast(b, Mat::Gold, at, &copper);
    cast(b, Mat::Tiles, at, &roof);
    cast(b, Mat::Wood, at, &vault);
    lamp(b, glass - Y * 4.151, vec3(2.791, 2.23, 1.739), 15.684);
    b.level
        .shafts
        .push((glass + Y * 2.133, F + vec3(4.379, 0., -3.112), 3.136));
}
pub(super) fn build(b: &mut Builder) {
    stacks(b);
    roof(b)
}
