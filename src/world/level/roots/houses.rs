//! The oldest street fronts are recessed, two courses of glazed brick
//! over a limestone arch. Newer balconies have a timber tie and an awning.
use super::*;
use grove::{fallvine, spray};
use sculpture::{blade, oval};
pub(super) const WATER: Vec3 = vec3(0.151, 0.491, 0.711);
pub(super) const LIGHT: Vec3 = vec3(0.743, 0.896, 0.621);
pub(super) const HEAT: Vec3 = vec3(0.876, 0.294, 0.128);
pub(super) const DEEP: Vec3 = vec3(0.127, 0.295, 0.276);
const BAY: f32 = 5.617;
const STOREY: f32 = 6.814;

pub(super) fn lantern(b: &mut Builder, p: Vec3, h: f32, lit: bool) {
    let mut m = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let tip = p + Y * h;
    m.tube(&[p + Y * 0.547, tip], 0.043, 0.048, 6);
    m.lathe(
        Frame3::at(p),
        &[
            (0., 0.861),
            (0.112, 0.723),
            (0.524, 0.448),
            (0.403, 0.411),
            (0., 0.396),
        ],
        9,
        false,
    );
    for j in 0..5 {
        let a = j as f32 * TAU / 5.;
        let d = vec3(a.sin(), 0., a.cos());
        m.tube(
            &[
                p + Y * 0.466 + d * 0.337,
                p - Y * 0.26 + d * 0.473,
                p - Y * 0.761,
            ],
            0.047,
            0.037,
            6,
        )
    }
    oval(
        &mut m,
        p - Y * 0.753,
        vec3(0.123, 0.179, 0.118),
        Quat::IDENTITY,
        7,
    );
    cast(b, Mat::Gold, p, &m);
    let mut light = Buf {
        tint: LIME,
        ..Default::default()
    };
    oval(&mut light, p, vec3(0.374, 0.553, 0.377), Quat::IDENTITY, 9);
    cast(b, Mat::Ember, p, &light);
    if lit {
        lamp(b, p - Y * 0.913, vec3(3.483, 1.662, 0.467), 6.387)
    }
}

pub(super) fn urn(b: &mut Builder, p: Vec3, w: f32, dye: Vec3, seed: i32) {
    let mut vessel = Buf {
        tint: dye,
        ..Default::default()
    };
    let profile = [
        (0., -0.121),
        (0.427, -0.113),
        (0.473, 0.146),
        (0.642, 0.347),
        (0.831, 0.798),
        (0.815, 1.167),
        (0.526, 1.389),
        (0.477, 1.552),
        (0.611, 1.606),
        (0.642, 1.693),
        (0.542, 1.736),
        (0.434, 1.644),
        (0.376, 1.464),
        (0., 1.179),
    ];
    vessel.lathe(
        Frame3::at(p),
        &profile.map(|(r, h)| (r * w, h * w)),
        14,
        true,
    );
    cast(b, Mat::Marble, p, &vessel);
    let mut m = Buf {
        tint: LIME,
        ..Default::default()
    };
    for (r, h) in [(0.813, 1.197), (0.793, 1.273), (0.637, 1.67)] {
        ring(&mut m, p + Y * h * w, Y, r * w, w * 0.037, 14)
    }
    for s in [-1., 1.] {
        let q = p + X * s * w * 0.743 + Y * w * 1.144;
        ring(&mut m, q, Z, w * 0.339, w * 0.069, 13);
    }
    cast(b, Mat::Gold, p, &m);
    if seed > 0 {
        spray(b, p + Y * w * 1.337, w * 0.951, seed)
    }
}

fn sill(b: &mut Builder, p: Vec3, d: Vec3, even: bool, warm: bool, seed: i32) {
    let x = Y.cross(d);
    let mut g = Buf {
        tint: vec3(0.748, 0.746, 0.691),
        ..Default::default()
    };
    g.arched_wall(
        Frame3::yaw(p - d * 0.341, dir_yaw(d)),
        BAY - 0.019,
        STOREY - 0.087,
        0.713,
        3.428,
        0.928,
        3.58,
    );
    cast(b, Mat::Stone, p, &g);
    let spring = p + Y * 3.58;
    let mut edge = Buf {
        tint: DEEP,
        ..Default::default()
    };
    edge.arch(
        Frame3::yaw(spring + d * 0.117, dir_yaw(d)),
        3.509,
        0.349,
        0.524,
        0.,
        PI,
    );
    cast(b, Mat::Tiles, p, &edge);
    let mut frame = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let a = spring + x * s * 1.907;
        frame.tube(&[a + d * 0.227, a - Y * 2.557 + d * 0.227], 0.218, 0.211, 8);
        ring(&mut frame, a + d * 0.239, Y, 0.228, 0.057, 10)
    }
    let screen = spring - d * 0.376;
    for i in 0..6 {
        let v = (i as f32 - 2.5) * 0.606;
        let a = screen + x * v;
        let h = (1.8 * 1.8 - v * v).max(0.).sqrt();
        frame.tube(&[a - Y * 2.853, a + Y * h], 0.075, 0.074, 7);
    }
    for y in [0., -1.896] {
        let a = screen + Y * y;
        frame.tube(&[a - x * 1.774, a + x * 1.774], 0.089, 0.093, 7)
    }
    ring(&mut frame, screen - Y * 0.919, d, 0.658, 0.088, 11);
    cast(b, Mat::Trim, p, &frame);
    let dye = if warm {
        vec3(0.886, 0.574, 0.282)
    } else {
        vec3(0.069, 0.116, 0.122)
    };
    let width = x.abs() * 2.476 + d.abs() * 0.084;
    painted(
        b,
        if warm { Mat::Ember } else { Mat::Wood },
        screen - Y * 0.66 - d * 0.179,
        width + Y * 2.327,
        dye,
        0.034,
    );
    let lip = p + d * 0.401 + Y * 0.98;
    solid(
        b,
        Mat::Tiles,
        lip,
        x.abs() * 2.261 + d.abs() * 0.641 + Y * 0.151,
        LIGHT,
    );
    if even && seed % 3 != 1 {
        fallvine(b, lip + d * 0.49 - x * 1.415, 2.381, d, seed);
        spray(b, lip + Y * 0.067 + d * 0.304 - x * 1.433, 0.724, seed)
    }
}

/// A scooped roof laid in overlapping courses. Each end comes back up
/// in the shape of a leaf. The drain at the low point projects over
/// the walk so runoff clears the lintel.
pub(super) fn roof(b: &mut Builder, p: Vec3, d: Vec3, w: f32, r: f32, color: Vec3) {
    let x = Y.cross(d);
    let r2 = r * 1.121;
    let w2 = w * 1.107;
    let crown = |u: f32, v: f32, s: f32| {
        let curl = (u * 2. - 1.).abs().powi(6);
        let half = w + (w2 - w) * v;
        let height = 0.471 + r * 0.526 * (1. - v).powf(1.863) + curl * (0.613 + v * 0.793);
        p + x * ((u * 2. - 1.) * half) + d * v * s * r2 + Y * height
    };
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    let mut tile = Buf {
        tint: color,
        ..Default::default()
    };
    for s in [-1., 1.] {
        let path = |v: f32| {
            (0..=16)
                .map(|i| crown(i as f32 / 16., v, s))
                .collect::<Vec<_>>()
        };
        // Soffit follows the same pitch as the outer tile work.
        tile.tint = DEEP;
        tile.surface(18, 6, |u, v| {
            crown(if s > 0. { u } else { 1. - u }, v, s) - Y * 0.158
        });
        for side in [0., 1.] {
            let edge: Vec<_> = (0..=9).map(|i| crown(side, i as f32 / 9., s)).collect();
            tile.strut(&edge, 0.221, 0.167, 7)
        }
        for i in 0..6 {
            tile.tint = color * (1. - 0.047 * (i % 3) as f32);
            tile.surface(20, 2, |u, v| {
                let step = (v + i as f32) / 6.;
                crown(if s > 0. { 1. - u } else { u }, step, s) + Y * (v * 0.093)
            });
            if i % 2 == 0 {
                trim.strut(&path(i as f32 / 6.), 0.067, 0.067, 6)
            }
        }
        let path = path(1.);
        trim.strut(&path, 0.194, 0.183, 9);
        for i in 0..=12 {
            let u = i as f32 / 12.;
            let ribs: Vec<_> = (0..=7)
                .map(|j| crown(u, j as f32 / 7., s) + Y * 0.109)
                .collect();
            tile.strut(&ribs, 0.071, 0.089, 6);
            if i % 3 == 0 {
                let pt = crown(u, 1., s);
                let tip =
                    pt + d * s * (0.693 + (u - 0.5).abs()) + Y * (0.226 + 1.822 * (u - 0.5).abs());
                blade(&mut trim, pt, tip, Y, 0.267, 0.139)
            }
        }
        let beam = p + d * s * (r2 - 0.621);
        girder(
            b,
            beam - x * w2,
            beam + x * w2,
            0.364,
            0.364,
            Mat::Wood,
            MOSS,
        );
    }
    // Separate underside, fascia and saddle. Rain never sees through it.
    let lip = p + Y * 0.076;
    solid(
        b,
        Mat::Wood,
        lip,
        x.abs() * (w2 - 0.21) + d.abs() * (r2 - 0.718) + Y * 0.34,
        LIME,
    );
    let a = crown(0., 0., 1.);
    let c = crown(1., 0., 1.);
    trim.strut(
        &[
            a - x * 0.816 + Y * 0.829,
            a,
            p + Y * (0.411 + r * 0.526),
            c,
            c + x * 0.816 + Y * 0.829,
        ],
        0.269,
        0.247,
        10,
    );
    cast(b, Mat::Gold, p, &trim);
    cast(b, Mat::Tiles, p, &tile)
}
pub(super) fn front(b: &mut Builder, p: Vec3, d: Vec3, n: usize, floors: usize, color: Vec3) {
    let x = Y.cross(d);
    let w = n as f32 * BAY * 0.5;
    let dep = 3.684;
    let high = STOREY * floors as f32;
    let heel = p - d * (dep + 0.777);
    let ground = heel.with_y(-32.689);
    brace::course(
        b,
        Mat::Rock,
        ground.lerp(heel, 0.5) - Y * 0.359,
        x.abs() * (w + 0.237) + d.abs() * (dep + 0.741) + Y * ((p.y - ground.y) * 0.5),
        SHADE,
    );
    let base = heel + d * 0.427;
    brace::course(
        b,
        Mat::StoneDeep,
        base - Y * 0.626,
        x.abs() * (w + 0.562) + d.abs() * (dep + 1.081) + Y * 0.58,
        MOSS,
    );
    solid(
        b,
        Mat::Plaster,
        heel + Y * (high * 0.5 - 0.019),
        x.abs() * w + d.abs() * dep + Y * (high * 0.5 + 0.157),
        color.lerp(LIME, 0.39),
    );
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    for story in 0..floors {
        let j = story as f32;
        let q = p + Y * (j * STOREY - 0.032);
        for i in 0..n {
            let a = q + x * BAY * (i as f32 - (n - 1) as f32 * 0.5);
            let seed = (a.x * 1.147 + a.z * 4.697 + 17. * j) as i32;
            sill(b, a, d, story > 0, (i + 2 * story) % 3 == 1, seed);
            let high = a + Y * (STOREY - 0.354) + d * 0.491;
            if story == 0 && i % 2 == 0 {
                let y = high + d * 1.107 + Y * 0.076;
                girder(
                    b,
                    high - d * 0.534,
                    y + d * 0.549,
                    0.266,
                    0.172,
                    Mat::Wood,
                    LIME,
                );
                lantern(b, y - Y * 1.966, 1.971, i % 4 == 0);
            }
        }
        for i in 0..=n {
            let toe = q + x * (i as f32 * BAY - w) + d * 0.273;
            let top = toe + Y * STOREY;
            tube(b, toe + Y * 0.042, top, 0.288, Mat::Stone, color);
            for h in [0.573, 4.858, 5.249] {
                let a = toe + Y * h;
                ring(&mut trim, a, Y, 0.339, 0.091, 10)
            }
            girder(
                b,
                top - Y * 1.57,
                top + d * 1.254 - Y * 0.173,
                0.148,
                0.182,
                Mat::Wood,
                MOSS,
            );
        }
        let end = q + Y * (STOREY - 0.284) + d * 0.387;
        solid(
            b,
            Mat::Trim,
            end,
            x.abs() * (w + 0.464) + d.abs() * 0.918 + Y * 0.152,
            DEEP,
        );
    }
    cast(b, Mat::Gold, p, &trim);
    roof(
        b,
        heel + d * 0.437 + Y * high,
        d,
        w + 1.238,
        dep + 2.441,
        color,
    );
}

pub(super) fn build(b: &mut Builder) {
    // Stairs from the traveller's court. The roofs frame her view of the
    // palms and leave the two broken treads in sunlight.
    front(b, vec3(-14.826, 31., -77.381), X, 4, 2, LIGHT);
    front(b, vec3(14.417, 31., -78.841), -X, 3, 1, WATER);
    front(b, vec3(-0.247, 31., -94.114), Z, 4, 1, HEAT);
    // The hall and the two markets have different approaches. Walk
    // under the eaves to see the stained vats and the wind garden.
    let stage = vec3(11.132, 20., -21.243);
    front(b, stage, Z, 3, 1, LIGHT);
    for i in -1..=1 {
        sill(
            b,
            stage - Z * 8.903 + X * BAY * i as f32,
            -Z,
            true,
            i == 0,
            19 + i,
        )
    }
    front(b, vec3(-17.933, 20., -20.569), Z, 2, 1, HEAT);
    front(b, vec3(53.917, 11., -16.331), -X, 3, 2, WATER);
    front(b, vec3(69.661, 11., -55.416), Z, 4, 1, WATER);
    front(b, vec3(-65.19, 27., -56.677), Z, 3, 1, HEAT);
    front(b, vec3(-53.398, 27., -30.140), -Z, 2, 2, LIGHT);
    front(b, vec3(-120.764, 39., -50.781), Z, 3, 1, HEAT);
    // The bakery behind the flume and miller's upper rooms.
    front(b, vec3(125.741, 5., -54.723), Z, 5, 2, DEEP);
    front(b, vec3(144.379, 5., 1.71), -X, 3, 1, LIGHT);
    front(b, vec3(122.11, 26., 58.982), Z, 3, 2, DEEP);
    // Reed makers and repair shops on opposite sides of the organ.
    front(b, vec3(-116.227, 39., -9.42), Z, 2, 1, HEAT);
    front(b, vec3(-140.478, 54., 64.315), X, 4, 2, LIGHT);
    front(b, vec3(-79.723, 48., 148.43), Z, 3, 1, HEAT);
    // Garden terraces and the screen above the landing of names.
    front(b, vec3(17.941, 32., 68.734), -X, 3, 1, LIGHT);
    front(b, vec3(-16.474, 44., 143.653), X, 2, 1, DEEP);
    front(b, vec3(-20.873, 48., 181.128), Z, 3, 2, LIGHT);
    front(b, vec3(20.382, 48., 184.113), -X, 2, 1, DEEP);
    front(b, vec3(64.748, 66., 261.296), -X, 3, 2, HEAT);
    front(b, vec3(-19.633, 74., 241.069), Z, 3, 1, WATER);
    front(b, vec3(-128.572, 80., 276.668), -Z, 3, 1, LIGHT);
    for (j, (p, color)) in [
        (A - X * 11.578 + Z * 4.814, WATER),
        (B + X * 10.393 - Z * 16.712, HEAT),
        (J + X * 11.827 - Z * 8.281, WATER),
        (K + X * 7.125 - Z * 7.724, HEAT),
        (L + X * 15.669 + Z * 2.917, LIGHT),
        (E - X * 13.665 + Z * 9.007, LIGHT),
        (M - Z * 5.117 - X * 6.616, HEAT),
        (N - X * 10.879 - Z * 5.572, LIGHT),
        (O + X * 9.032 - Z * 10.721, WATER),
        (F - X * 16.881 - Z * 11.862, LIGHT),
        (G + X * 7.61 + Z * 0.524, HEAT),
    ]
    .into_iter()
    .enumerate()
    {
        urn(b, p, 1.074, color, 19 + j as i32);
        urn(b, p + vec3(1.305, 0., 0.63), 0.617, LIGHT, 0);
    }
}
