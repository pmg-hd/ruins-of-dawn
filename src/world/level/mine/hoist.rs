//! Equipment at the three changes of grade. The rope, vise and float
//! move on the same flags as the car, inspection track and water level.
use super::*;
use smith::*;

fn clamp(b: &mut Builder) {
    // Keep the aisle on the right open for the cage. The back of the
    // vise also carries the line which runs up to the return sheave.
    let at = G + vec3(1.847, 0., 7.567);
    let bed = at + Y * 0.739;
    solid(b, Mat::StoneDeep, bed, vec3(1.591, 0.814, 0.983), WHITE);
    painted(
        b,
        Mat::Trim,
        bed + Y * 0.803,
        vec3(1.656, 0.146, 1.04),
        RED,
        0.033,
    );
    let center = at + Y * 2.274;
    let mut moving = Model::new();
    for s in [-1., 1.] {
        let q = at + X * s * 1.277;
        let head = q + Y * 4.381;
        tube(b, q + Y * 0.881, head, 0.116, Mat::Gold, WHITE);
        for y in [1.86, 4.18] {
            let u = q + Y * y;
            tube(b, u, u + Y * 0.248, 0.187, Mat::Trim, IRON);
        }
        let stem = at + X * s * 0.77;
        let a = stem + Y * 1.919;
        painted(b, Mat::Trim, a, vec3(0.432, 0.238, 0.71), IRON, 0.063);
        let top = X * s * 0.768 + Y * 0.123;
        box_at(
            &mut moving,
            Mat::Trim,
            top,
            vec3(0.355, 0.229, 0.667),
            NIGHT,
        );
        for i in 0..4 {
            let q = X * (s * (0.432 + i as f32 * 0.2)) - Z * 0.702;
            part(&mut moving, Mat::Gold, WHITE).tube(
                &[q - Y * 0.094, q + Y * 0.327],
                0.063,
                0.063,
                6,
            );
            let low = center + q - Z * 0.017;
            rod(b, Mat::Gold, low - Y * 0.49, low - Y * 0.183, 0.053, WHITE);
        }
    }
    let r = at + Y * 4.573;
    girder(
        b,
        r - X * 1.582,
        r + X * 1.582,
        0.207,
        0.361,
        Mat::Trim,
        NIGHT,
    );
    part(&mut moving, Mat::Gold, WHITE).tube(&[Y * 0.38, Y * 2.348], 0.262, 0.262, 12);
    box_at(
        &mut moving,
        Mat::Trim,
        Y * 0.353,
        vec3(1.328, 0.194, 0.76),
        RED,
    );
    box_at(
        &mut moving,
        Mat::Trim,
        Y * 0.123,
        vec3(0.411, 0.143, 0.547),
        IRON,
    );
    for i in -2..=2 {
        rivet(
            part(&mut moving, Mat::Gold, WHITE),
            vec3(i as f32 * 0.46, 0.358, -0.763),
            -Z,
            0.079,
        );
    }
    heights::moving(
        b,
        moving,
        center + Y * 1.343,
        vec3(1.09, 0.162, 0.577),
        Quat::IDENTITY,
        -Y * 1.138,
        JawLift,
    );
    // Two twisted steel strands pass under the jaw and a saddle turns
    // the load up into the steelwork of the opposite carriage tower.
    for i in [0., PI] {
        let pts: Vec<_> = (0..=129)
            .map(|j| {
                let t = j as f32 / 129.;
                let a = t * TAU * 11. + i;
                center + X * (t * 5.816 - 2.159) + (Y * a.sin() + Z * a.cos()) * 0.061
            })
            .collect();
        let mut cable = Buf {
            tint: if i == 0. { COPPER } else { WHITE },
            ..Default::default()
        };
        cable.tube(&pts, 0.082, 0.082, 6);
        cast(b, Mat::Trim, center, &cable);
    }
    let guide = center + X * 3.657;
    tube(b, guide, guide + Y * 0.613, 0.224, Mat::Trim, TARNISH);
    let tower = G + vec3(9.81, 22.7, 0.);
    for s in [-1., 1.] {
        let tether = tower + Z * 2.065 * s;
        tube(
            b,
            tether,
            G + vec3(9., 20.1, 15.65) + X * 1.71 * s,
            0.104,
            Mat::Gold,
            WHITE,
        );
        tube(
            b,
            tether - X * 0.557,
            tether + X * 0.628,
            0.451,
            Mat::Trim,
            RED,
        );
    }
    let q = tower + Z * 2.065;
    tube(b, guide + Y * 0.417, q, 0.109, Mat::Trim, IRON);
    girder(
        b,
        tower - Z * 3.421,
        tower + Z * 3.421,
        0.288,
        0.226,
        Mat::Trim,
        IRON,
    );
    for s in [-1., 1.] {
        let foot = G + vec3(10.61, 0., s * 3.051);
        girder(
            b,
            foot - Y * 0.96,
            tower + Z * 3.091 * s,
            0.193,
            0.242,
            Mat::Trim,
            TARNISH,
        );
    }
    lamp_housing(b, r - X * 1.163 + Y * 0.732, true);
}

fn bore(b: &mut Builder) {
    let p = C - X * 9.14;
    let c = p + Y * 3.59;
    let mut case = Buf {
        tint: NIGHT,
        ..Default::default()
    };
    case.tube(&[c - X * 0.931, c + X * 0.316], 2.487, 2.331, 32);
    cast(b, Mat::Trim, c, &case);
    ring(b.buf(Mat::Gold, c), c + X * 0.312, X, 2.296, 0.116, 36);
    let axle = c + X * 0.41;
    tube(b, axle - X * 0.19, axle + X * 0.44, 0.551, Mat::Trim, RED);
    for i in 0..12 {
        let t = i as f32 * TAU / 12.;
        let v = Y * t.cos() + Z * t.sin();
        let u = v.cross(X);
        let p = axle + v * 1.93;
        let mut vane = Buf::default();
        let g = &mut vane;
        rivet(g, p, X, 0.103);
        g.tube(
            &[
                axle + u * 0.21,
                axle + v * 1.231 + u * 0.741,
                axle + v * 2.114 + u * 0.351,
            ],
            0.129,
            0.059,
            7,
        );
        cast(b, Mat::Gold, c, &vane);
    }
    for k in [-1., 1.] {
        let base = p + Z * 3.63 * k;
        let node = base + X * 0.691 + Y * 1.228;
        let mut handwheel = Buf::default();
        ring(&mut handwheel, node, X, 1.041, 0.117, 24);
        cast(b, Mat::Gold, node, &handwheel);
        for j in 0..6 {
            let a = j as f32 * PI / 3.;
            rod(
                b,
                Mat::Trim,
                node,
                node + (Y * a.sin() + Z * a.cos()) * 1.034,
                0.088,
                RED,
            );
        }
        tube(
            b,
            node - X * 0.69,
            node + X * 0.157,
            0.247,
            Mat::Gold,
            WHITE,
        );
        let toe = c + Z * 1.993 * k;
        pipe(
            b,
            &[toe, base + Y * 3.593, base + Y * 6.711],
            0.327,
            TARNISH,
        );
        lamp_housing(b, base + Y * 5.414 + X * 0.812, true);
    }
    let meter = c + Z * 2.81 + X * 0.273;
    tube(
        b,
        meter - Y * 1.64,
        meter + Y * 2.541,
        0.247,
        Mat::Trim,
        IRON,
    );
    let mut float = Model::new();
    part(&mut float, Mat::Glow, WHITE).tube(&[-Y * 0.211, Y * 0.211], 0.326, 0.326, 12);
    for sign in [-1., 1.] {
        ring(
            part(&mut float, Mat::Gold, WHITE),
            Y * 0.21 * sign,
            Y,
            0.322,
            0.073,
            16,
        );
    }
    heights::moving(
        b,
        float,
        meter + Y * 1.559,
        vec3(0.225, 0.217, 0.225),
        Quat::IDENTITY,
        -Y * 2.7,
        PumpDrain,
    );
}

fn beacon(b: &mut Builder) {
    let foot = K + vec3(0., 7.641, 10.946);
    let mut lantern = Buf {
        tint: RED,
        ..Default::default()
    };
    lantern.lathe(
        Frame3::at(foot),
        &[
            (0., -0.192),
            (1.362, -0.192),
            (1.57, 0.473),
            (1.429, 1.025),
            (0.976, 1.248),
            (0., 1.248),
        ],
        16,
        true,
    );
    lantern.lathe(
        Frame3::at(foot),
        &[
            (0., 3.728),
            (1.549, 3.737),
            (1.63, 4.022),
            (0.828, 4.644),
            (0.721, 5.131),
            (0., 5.135),
        ],
        16,
        true,
    );
    cast(b, Mat::Trim, foot, &lantern);
    let glow = foot + Y * 2.485;
    tube(
        b,
        glow - Y * 1.27,
        glow + Y * 1.267,
        1.031,
        Mat::Ember,
        WHITE,
    );
    lamp(b, glow - Z * 1.689, vec3(3.863, 1.733, 0.466), 12.79);
    let g = b.buf(Mat::Gold, foot);
    ring(g, foot + Y * 5.746, Z, 0.719, 0.126, 26);
    for s in [1., -1.] {
        ring(g, glow + Y * 1.263 * s, Y, 1.209, 0.151, 22);
    }
    for i in 0..8 {
        let t = i as f32 * TAU / 8.;
        let v = glow + (X * t.sin() + Z * t.cos()) * 1.211;
        g.tube(&[v - Y * 1.333, v + Y * 1.333], 0.088, 0.088, 7);
    }
}

pub(super) fn build(b: &mut Builder) {
    clamp(b);
    bore(b);
    beacon(b);
}
