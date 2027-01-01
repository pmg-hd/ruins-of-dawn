//! Arrival has a red barrel roof. The winding house opens to the sky
//! around its main wheel, and the departure spans the gorge in one arch.
use super::*;
use engine::TOP;
use signs::STOP;
use smith::*;

pub(super) fn badge(b: &mut Builder, p: Vec3, r: f32, d: Vec3) {
    let lateral = Y.cross(d);
    let mut dial = Buf {
        tint: BRUNSWICK,
        ..Default::default()
    };
    dial.tube(&[p - d * 0.301, p + d * 0.08], r, r * 0.967, 24);
    cast(b, Mat::Trim, p, &dial);
    let g = b.buf(Mat::Gold, p);
    ring(g, p + d * 0.094, d, r * 0.92, r * 0.069, 24);
    for k in [1., -1.] {
        let q = p + d * (0.171 + 0.036 * k);
        let v = Y * 0.56 + lateral * k * 0.41;
        g.tube(&[q - v * r, q + v * r], 0.062 * r, 0.084 * r, 8);
        let a = lateral * 0.35 - Y * 0.27 * k;
        g.tube(
            &[q + v * r - a * r, q + (v + Y * 0.096) * r, q + (v + a) * r],
            0.057 * r,
            0.134 * r,
            8,
        );
    }
}
const BRUNSWICK: Vec3 = vec3(0.087, 0.295, 0.29);
pub(super) fn canopy(b: &mut Builder, p: Vec3, w: f32, depth: f32, h: f32, colour: Vec3) {
    let root = p + Y * h;
    let curve = |t: f32| X * w * (t * PI).cos() + Y * w * 0.47 * (t * PI).sin();
    for i in 0..21 {
        if (9..12).contains(&i) {
            continue;
        }
        let u = i as f32 / 21.;
        let v = u + 1. / 21.;
        let a = root + curve(u);
        let c = root + curve(v);
        let row = [a - Z * depth, c - Z * depth, c + Z * depth, a + Z * depth];
        let n = (c - a).cross(Z).normalize();
        let g = b.buf(Mat::Trim, root);
        for (sign, at) in [(1., row), (-1., row.map(|p| p - n * 0.136))] {
            g.tint = if i % 3 == 0 { colour * 0.86 } else { colour };
            g.quad(
                at,
                n * sign,
                [[0., 0.], [1., 0.], [1., 5.], [0., 5.]],
                [0.802, 1., 1., 0.783],
            );
        }
        g.tint = Vec3::ONE;
        rod(b, Mat::Gold, a - Z * depth, a + Z * depth, 0.096, WHITE);
    }
    let n = (depth * 2. / 7.69).ceil() as i32;
    for j in 0..=n {
        let c = root + Z * depth * (2. * j as f32 / n as f32 - 1.);
        let mut rib = Buf {
            tint: IRON,
            ..Default::default()
        };
        for dy in [0., -0.774] {
            let path: Vec<_> = (0..=21)
                .map(|k| c + curve(k as f32 / 21.) + Y * dy)
                .collect();
            rib.tube(&path, 0.164, 0.164, 8);
        }
        for k in 0..21 {
            let a = c + curve(k as f32 / 21.);
            let q = c + curve((k + 1) as f32 / 21.);
            rib.tube(
                &[
                    a - Y * if k % 2 == 0 { 0.774 } else { 0. },
                    q - Y * if k % 2 == 0 { 0. } else { 0.774 },
                ],
                0.063,
                0.063,
                7,
            );
        }
        cast(b, Mat::Trim, c, &rib);
        for sign in [1., -1.] {
            let top = c + X * sign * (w - 0.219);
            let foot = top - Y * h;
            let base = foot.with_y(p.y - 1.627);
            girder(b, base, top, 0.311, 0.29, Mat::Trim, TARNISH);
            let mut corner = Buf {
                tint: WHITE,
                ..Default::default()
            };
            corner.lathe(
                Frame3::at(foot),
                &[
                    (0.612, -0.176),
                    (0.563, 0.67),
                    (0.476, 0.794),
                    (0.445, 1.433),
                    (0.37, 1.571),
                    (0., 1.577),
                ],
                8,
                false,
            );
            cast(b, Mat::Stone, foot, &corner);
            let outer = foot + Y * (h - 2.71);
            let end = top - X * 2.84 * sign + Y * 1.91;
            tube(b, outer, end, 0.152, Mat::Trim, COPPER);
            ring(
                b.buf(Mat::Gold, outer),
                outer + Y * 2.49 - X * 0.76 * sign,
                Z,
                0.642,
                0.091,
                22,
            );
            let lum = top - Y * 2.16 - X * 1.29 * sign;
            rod(b, Mat::Trim, lum, lum + Y * 2.324, 0.062, IRON);
            lamp_housing(b, lum, j % 2 == 1);
        }
    }
    for s in [-1., 1.] {
        let cap = root + Z * depth * s;
        girder(b, cap - X * w, cap + X * w, 0.23, 0.33, Mat::Trim, RED);
        if w > 7. {
            let q = cap + Y * 0.963 + Z * 0.421 * s;
            badge(b, q, 1.691, Z * s);
            for j in [-1., 1.] {
                let a = cap + X * j * 3.74 + Z * 0.134 * s;
                girder(
                    b,
                    a + Y * 2.21,
                    a - Y * 0.459,
                    0.194,
                    0.213,
                    Mat::Trim,
                    COPPER,
                );
            }
        }
    }
}
fn winding(b: &mut Builder) {
    use foundry::MOTOR;
    let center = MOTOR;
    for k in [-1., 1.] {
        let sheave = center + Z * k * 1.16;
        for sign in [-1., 1.] {
            let foot = sheave.with_y(B.y) + X * sign * 3.24 + Z * k * 2.89;
            let pad = foot + Y * 0.541;
            solid(b, Mat::StoneDeep, pad, vec3(1.09, 0.763, 1.127), WHITE);
            girder(
                b,
                foot,
                sheave + X * sign * 0.64,
                0.397,
                0.514,
                Mat::Trim,
                BRUNSWICK,
            );
            for i in 0..4 {
                let t = i as f32 / 4.;
                let a = foot.lerp(sheave, t);
                let end = foot.lerp(sheave, t + 0.249);
                let c = sheave.with_y(end.y) - X * sign * (end.x - sheave.x).abs();
                let stop = c.with_z(end.z);
                girder(b, a, stop, 0.151, 0.209, Mat::Trim, RED);
                for point in [a] {
                    rivet(b.buf(Mat::Gold, point), point + Z * 0.421 * k, Z * k, 0.121);
                }
            }
        }
        tube(b, sheave, sheave + Z * k * 0.87, 0.967, Mat::Gold, WHITE);
        for s in [-1., 1.] {
            let p = center + X * 6.41 * s + Z * k * 0.49;
            let a = p.with_y(B.y - 0.77);
            tube(b, a, p, 0.127, Mat::Wood, IRON);
        }
    }
    tube(
        b,
        center - Z * 1.931,
        center + Z * 1.93,
        0.641,
        Mat::Trim,
        IRON,
    );
    let wheel = |b: &mut Builder, q: Vec3, r: f32| {
        let mut m = Model::new();
        wheel(&mut m, r, 0.155, 11, IRON);
        for (mat, g) in m {
            let mut rim = Buf::default();
            rim.append(&g, Mat4::from_translation(q));
            cast(b, mat, q, &rim);
        }
    };
    wheel(b, center + X * 3.61 - Y * 9.95, 3.817);
    for s in [-1., 1.] {
        let q = center + X * 3.61 - Y * 9.95 + Z * s * 1.104;
        girder(b, q, q.with_y(B.y - 0.26), 0.401, 0.467, Mat::Trim, IRON);
    }
    tube(
        b,
        center + X * 3.61 - Y * 9.95 - Z * 1.77,
        center + X * 3.61 - Y * 9.95 + Z * 1.77,
        0.364,
        Mat::Gold,
        WHITE,
    );
}

// The canyon rail bed is continuous. The outside camera sees the arch,
// cross frames and end bearings all the way down to the tailings.
fn gorge(b: &mut Builder) {
    let lip = STOP.with_y(TOP);
    let start = lip - Z * 3.76;
    let end = lip + Z * 188.4;
    let q = (start + end) * 0.5;
    for s in [-1., 1.] {
        let d = X * s;
        let rail = d * 1.916;
        girder(
            b,
            start + rail - Y * 0.096,
            end + rail - Y * 0.096,
            0.134,
            0.096,
            Mat::Trim,
            IRON,
        );
        girder(
            b,
            start - Z * 0.159 + d * 2.83 - Y * 1.19,
            end + Z * 0.143 + d * 2.83 - Y * 1.19,
            0.414,
            0.843,
            Mat::Trim,
            RED,
        );
    }
    slab(
        b,
        q - Y * 0.49,
        3.059,
        0.5 * start.distance(end),
        0.961,
        Mat::Wood,
    );
    for i in 0..129 {
        let at = start.lerp(end, (i as f32 + 0.517) / 129.) - Y * 0.378;
        solid(b, Mat::Wood, at, vec3(2.951, 0.184, 0.213), WHITE);
    }
    let x = lip + Z * 73.24;
    for j in [0, 1] {
        let center = x + Z * 0.31;
        let foot = |i: i32| {
            let u = i as f32 / 10. - 1.;
            center + Z * (59. * u) + X * if j == 0 { 2.993 } else { -2.993 }
                - Y * (4.22 + 39.4 * u * u)
        };
        for i in 0..20 {
            let a = foot(i);
            let c = foot(i + 1);
            girder(
                b,
                a,
                c,
                if i % 2 == 0 { 0.603 } else { 0.534 },
                0.576,
                Mat::Trim,
                RED,
            );
            girder(b, a.with_y(TOP - 1.), a, 0.319, 0.309, Mat::Trim, BRUNSWICK);
            if i % 2 == 1 {
                girder(b, a, c.with_y(TOP - 1.), 0.173, 0.251, Mat::Trim, COPPER);
            }
        }
    }
    for p in [lip + Z * 7., lip + Z * 139.5] {
        let base = p.with_y(8.819);
        strata::bench(b, base, 12.1, 15.11);
        solid(
            b,
            Mat::StoneDeep,
            p - Y * 16.9,
            vec3(4.731, 15.37, 10.322),
            WHITE,
        );
        for s in [-1., 1.] {
            let name = p + X * s * 4.37;
            solid(
                b,
                Mat::Stone,
                name - Y * 6.31,
                vec3(1.678, 4.886, 10.97),
                WHITE,
            );
            for i in [-1., 1.] {
                if p.z < 190. && i > 0. {
                    continue;
                }
                let tower = name + Z * 10.08 * i + X * s * if p.z > 190. { 6.97 } else { 0. };
                tube(
                    b,
                    tower - Y * 29.,
                    tower + Y * 9.32,
                    1.168,
                    Mat::Rock,
                    WHITE,
                );
                lamp_housing(b, tower + Y * 9.75, false);
            }
        }
    }
    let tunnel = lip + Z * 155.21;
    let mut mouth = Buf::default();
    let frame = Frame3::at(tunnel - Y * 1.87);
    mouth.arched_wall(frame, 45., 26., 17.3, 17., 0., 7.71);
    cast(b, Mat::StoneDeep, tunnel, &mouth);
    let mut rim = Buf {
        tint: TARNISH,
        ..Default::default()
    };
    rim.arch(
        Frame3::at(tunnel - Z * 8.6 + Y * 5.84),
        17.,
        1.306,
        1.037,
        0.,
        PI,
    );
    cast(b, Mat::Trim, tunnel, &rim);
    badge(b, tunnel - Z * 8.725 + Y * 18.971, 2.96, -Z);
    // The cutting carries both the arch and the track bed into the hill.
    // A second barrel keeps the sky out of the mouth on approach.
    let bank = tunnel - Z * 6.78;
    strata::bench(b, bank.with_y(31.89), 22.31, 21.73);
    strata::bench(b, (bank + Z * 27.51).with_y(38.824), 26.93, 18.1);
    // The masonry below the springers continues to the ballast under
    // the sleepers. The approach spans the water.
    solid(
        b,
        Mat::StoneDeep,
        bank + vec3(0., -6.098, 12.573),
        vec3(12.581, 4.487, 27.93),
        WHITE,
    );
    solid(
        b,
        Mat::Stone,
        bank + vec3(0., -1.497, 12.211),
        vec3(10.66, 0.627, 27.41),
        IRON,
    );
    let mut barrel = Buf {
        tint: NIGHT,
        ..Default::default()
    };
    barrel.arched_wall(
        Frame3::at(tunnel + Z * 22.89 - Y * 1.96),
        36.13,
        24.37,
        28.421,
        17.4,
        0.,
        7.531,
    );
    cast(b, Mat::StoneDeep, tunnel, &barrel);
    let dark = vec3(0.009, 0.011, 0.023);
    solid(
        b,
        Mat::StoneDeep,
        tunnel + Z * 35.891 + Y * 5.61,
        vec3(8.914, 10.38, 0.289),
        dark,
    );
    for j in 0..4 {
        let t = j as f32;
        let at = tunnel + Z * (5.693 + 7.65 * t);
        let tone = IRON * (0.758 - t * 0.226);
        let mut hoop = Buf {
            tint: tone,
            ..Default::default()
        };
        hoop.arch(Frame3::at(at + Y * 5.186), 16.21, 0.548, 0.359, 0., PI);
        cast(b, Mat::Trim, at, &hoop);
        for s in [-1., 1.] {
            solid(
                b,
                Mat::Trim,
                at + X * 8.411 * s + Y * 1.643,
                vec3(0.326, 3.621, 0.164),
                tone,
            );
        }
    }

    for s in [-1., 1.] {
        let wing = bank + X * s * 16.92;
        strata::bench(b, wing.with_y(58.67), 6.533, 14.159);
        strata::bench(
            b,
            (wing + X * 11.34 * s + Z * 6.311).with_y(75.652),
            9.798,
            22.684,
        );
        let post = tunnel - Z * 8.716 + X * s * 9.32;
        solid(
            b,
            Mat::Stone,
            post + Y * 0.138,
            vec3(0.676, 6.34, 1.134),
            WHITE,
        );
        for dy in [0.083, 4.878, 5.742] {
            solid(
                b,
                Mat::Trim,
                post + Y * dy,
                vec3(0.92, 0.24, 1.329),
                TARNISH,
            );
        }
        for j in 0..4 {
            lamp_housing(
                b,
                post - X * s * 1.74 + Y * 3.741 + Z * (j as f32 * 8.51),
                false,
            );
        }
        let edge = post + X * s * 2.61;
        solid(
            b,
            Mat::StoneDeep,
            edge - Y * 6.39,
            vec3(1.73, 11.151, 4.36),
            WHITE,
        );
        for i in 0..5 {
            let j = (s * 0.5 + 0.5) as i32 * 21 + i;
            let at = wing + X * (i as f32 - 2.) * 1.57 - Z * 10.391 + Y * 16.53;
            strata::geode(
                b,
                at,
                2.413 + terrain::hash(j, 21, 831) * 3.48,
                918 + j,
                true,
            );
        }
    }
    // The two visible cascades feed the same deep pool below the bridge.
    b.water_rect(vec2(84.4, 168.), vec2(197., 299.), -12.64, 1.438);
    for (p, s, w) in [
        (vec3(155.32, 64.91, 216.52), -1., 7.63),
        (vec3(106.4, 57.86, 258.17), 1., 11.31),
    ] {
        let rock = p - X * s * 13.7;
        strata::bench(b, rock, 15.23, w * 1.043);
        let rim = p - X * s * 1.81 - Y * 0.139;
        solid(b, Mat::Rock, rim, vec3(3.07, 0.351, 0.694 * w), IRON);
        terrain::waterfall(b, p + X * s * 1.22 + Y * 0.231, X * s, w, p.y + 12.871, 6.4);
        for j in [-1., 1.] {
            strata::geode(b, rim + Z * 0.55 * w * j, 3.53, 678 + j as i32, true);
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    canopy(b, A, 9.18, 10.46, 6.882, RED);
    canopy(b, E, 8.933, 11.71, 6.26, TARNISH);
    winding(b);
    gorge(b);
    for s in [-1., 1.] {
        let q = H + X * s * 9.91;
        let r = q + Z * 2.682;
        let mut tank = Buf {
            tint: TARNISH,
            ..Default::default()
        };
        let form = [
            (1.93, -0.761),
            (1.89, 1.02),
            (1.23, 1.69),
            (1.44, 9.47),
            (2.65, 10.3),
            (2.96, 10.72),
            (2.68, 17.28),
            (2.99, 17.666),
            (0.225, 19.017),
            (0., 19.13),
        ];
        tank.lathe(Frame3::at(r), &form, 16, false);
        cast(b, Mat::Trim, r, &tank);
        for (h, radius) in [
            (0.221, 1.944),
            (0.97, 1.941),
            (1.841, 1.281),
            (6.21, 1.413),
            (8.783, 1.449),
        ] {
            ring(b.buf(Mat::Gold, r), r + Y * h, Y, radius, 0.093, 24);
        }
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let v = X * a.sin() + Z * a.cos();
            let g = b.buf(Mat::Gold, r);
            for h in [0.462, 0.784] {
                rivet(g, r + v * 1.889 + Y * h, v, 0.115);
            }
            g.tube(
                &[r + v * 1.197 + Y * 1.84, r + v * 1.397 + Y * 9.51],
                0.057,
                0.057,
                7,
            );
        }
        let arm = r - X * 1.273 * s + Y * 3.221;
        let head = arm - X * s * 0.873;
        tube(b, arm + X * 0.319 * s, head, 0.358, Mat::Trim, RED);
        let mut spokes = Buf::default();
        let g = &mut spokes;
        ring(g, head, X, 0.928, 0.093, 22);
        for i in 0..6 {
            let a = i as f32 * PI / 3.;
            g.tube(
                &[head, head + (Y * a.sin() + Z * a.cos()) * 0.911],
                0.086,
                0.05,
                7,
            );
        }
        cast(b, Mat::Gold, head, &spokes);
        badge(b, r - Z * 1.533 + Y * 4.014, 1.218, -Z);
        lamp_housing(b, r - Z * 1.486 + Y * 5.792, false);
        for h in [10.71, 11.471, 16.416, 17.16] {
            ring(b.buf(Mat::Gold, r), r + Y * h, Y, 2.832, 0.123, 20);
        }
        let p = r + Y * 11.76;
        pipe(
            b,
            &[
                p,
                p - X * s * 3.21,
                p - X * s * 4.88 - Y * 1.714,
                p - X * s * 4.88 - Y * 1.71 + Z * 5.113,
            ],
            0.347,
            RED,
        );
    }
}
