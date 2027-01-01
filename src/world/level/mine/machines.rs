//! Cast-iron instrument housings in the lamproom and sorting shed. All
//! answers are represented by geometry including the order of the load.
use super::*;
use codes::*;
use foundry::*;
use smith::*;

fn housing(b: &mut Builder, p: Vec3, r: f32, h: f32, colour: Vec3) {
    let q = p + Z * 10.96;
    solid(
        b,
        Mat::Trim,
        q + Y * (h * 0.5),
        vec3(r, h * 0.5 + 0.083, 0.618),
        colour,
    );
    for k in [-1., 1.] {
        let at = q + X * r * k;
        tube(
            b,
            at - Y * 0.166,
            at + Y * (h + 0.814),
            0.528,
            Mat::Trim,
            COPPER,
        );
        for y in [0.517, h - 0.44] {
            let a = at + Y * y;
            tube(b, a, a + Y * 0.319, 0.657, Mat::Gold, WHITE);
        }
        girder(
            b,
            at + Y * (h - 2.17),
            at - Y * 0.041 - Z * 2.73,
            0.292,
            0.311,
            Mat::Wood,
            WHITE,
        );
        lamp_housing(b, at + Y * (h * 0.51) - Z * 0.978 - X * k * 0.932, false);
    }
    let peak = q + Y * h;
    solid(b, Mat::Trim, peak, vec3(r + 0.29, 0.226, 0.839), RED);
    for i in -6..=6 {
        let pt = peak + X * (i as f32 * r * 0.14) - Z * 0.844;
        rivet(b.buf(Mat::Gold, pt), pt, -Z, 0.117);
    }
}
fn weigh(b: &mut Builder) {
    housing(b, J, 6.44, 7.706, NIGHT);
    let tray = J + vec3(0., 0.421, 8.924);
    solid(b, Mat::StoneDeep, tray, vec3(5.614, 0.627, 1.269), WHITE);
    for s in [-1., 1.] {
        girder(
            b,
            tray + X * 1.15 * s + Y * 0.63 + Z * 0.637,
            SCALE + Z * 0.657,
            0.174,
            0.184,
            Mat::Gold,
            WHITE,
        );
    }
    tube(
        b,
        SCALE - Z * 0.43,
        SCALE + Z * 1.59,
        0.424,
        Mat::Gold,
        WHITE,
    );
    for k in -3..=3 {
        let p = SCALE + Y * 1.06 + X * k as f32 * 0.22 - Z * 0.427;
        rod(b, Mat::Gold, p - Y * 0.13, p + Y * 0.147, 0.055, WHITE);
    }
    for i in 0..5 {
        let p = tray + X * line(i as f32) - Z * 1.293 + Y * 0.071;
        painted(b, Mat::Trim, p, vec3(0.527, 0.348, 0.062), PAINT[i], 0.038);
        ticks(b.buf(Mat::Gold, p), p - Z * 0.087, i + 1, 1.064);
    }
}
fn lamp_key(b: &mut Builder) {
    housing(b, K, 5.746, 7.361, NIGHT);
    // A positive gap is a strip of light. An overlap covers the brass
    // lip. With the right key all five top and bottom lips just touch.
    for (i, id) in KEY.into_iter().enumerate() {
        let q = K + vec3(line(i as f32), 2.11, 9.687);
        let floor = q + Y * (tooth(id as usize - 1) + 0.077);
        let top = q + Y * 4.332;
        let h = (top.y - floor.y) * 0.5;
        solid(
            b,
            Mat::Trim,
            (floor + top) * 0.5,
            vec3(0.683, h, 0.094),
            TARNISH,
        );
        painted(b, Mat::Gold, floor, vec3(0.708, 0.092, 0.131), WHITE, 0.042);
        solid(
            b,
            Mat::Pane,
            q + Y * 1.844 + Z * 0.396,
            vec3(0.639, 2.035, 0.138),
            WHITE,
        );
        ticks(
            b.buf(Mat::Gold, q),
            top - Y * 0.32 - Z * 0.141,
            id as usize,
            1.176,
        );
    }
    solid(
        b,
        Mat::Trim,
        K + vec3(0., 0.828, 9.488),
        vec3(4.127, 1.218, 0.97),
        IRON,
    );
    for i in 0..3 {
        let range = [(0, 2), (1, 3), (2, 4)][i];
        let p = K + vec3(0., 0.588 + 0.422 * i as f32, 8.48);
        let a = p + X * line(range.0 as f32);
        let c = p + X * line(range.1 as f32);
        rod(b, Mat::Gold, a, c, 0.054, WHITE);
        for k in [a, c] {
            let dir = (p - k).normalize_or(X);
            if i == 1 || i == 0 && k == a || i == 2 && k == c {
                for s in [-1., 1.] {
                    rod(
                        b,
                        Mat::Gold,
                        k,
                        k + dir * 0.229 + Y * 0.128 * s,
                        0.048,
                        WHITE,
                    );
                }
            }
        }
    }
}
fn sorting(b: &mut Builder) {
    solid(
        b,
        Mat::Wood,
        L + vec3(0., 0.471, 9.556),
        vec3(5.671, 0.59, 3.584),
        WHITE,
    );
    for i in 0..3 {
        let start = L + vec3(rail(i), 1.141, 7.2);
        let n = if i == 0 { 4 } else { 2 };
        let end = start + Z * (n as f32 * 1.432);
        for s in [-1., 1.] {
            let d = X * 0.47 * s;
            rod(b, Mat::Trim, start + d, end + d, 0.079, IRON);
        }
        for j in 0..n {
            let p = bay(i, j) - Y * 0.18;
            painted(
                b,
                Mat::Trim,
                p + Z * 0.58,
                vec3(0.828, 0.086, 0.077),
                NIGHT,
                0.02,
            );
            if i == 0 {
                let q = p - X * 1.326;
                painted(
                    b,
                    Mat::Marble,
                    q,
                    vec3(0.538, 0.154, 0.559),
                    PAINT[j],
                    0.037,
                );
                let mut bars = Buf {
                    tint: NIGHT,
                    ..Default::default()
                };
                ticks(&mut bars, Vec3::ZERO, j + 1, 1.162);
                b.buf(Mat::Trim, p).append(
                    &bars,
                    Mat4::from_rotation_translation(Quat::from_rotation_x(PI * 0.5), q + Y * 0.168),
                );
            }
        }
        solid(
            b,
            Mat::Trim,
            end - Y * 0.037,
            vec3(0.911, 0.263, 0.184),
            RED,
        );
        if i > 0 {
            let p = end + Z * 1.477;
            solid(b, Mat::StoneDeep, p, vec3(1.146, 0.42, 1.077), WHITE);
            for j in [-1., 1.] {
                girder(
                    b,
                    p + Z * 0.801 - X * 0.55 * j + Y * (0.502 + 0.044 * j),
                    p - Z * 0.801 + X * 0.55 * j + Y * (0.502 + 0.044 * j),
                    0.102,
                    0.071,
                    Mat::Trim,
                    HONEY,
                );
            }
        }
    }
    for k in [-1., 1.] {
        let q = L + Z * 6.51 + Y * 1.071 + Z * k * 0.425;
        rod(b, Mat::Trim, q - X * 5., q + X * 5., 0.072, NIGHT);
    }
}

fn rear(b: &mut Builder) {
    let mut back = Buf {
        tint: NIGHT,
        ..Default::default()
    };
    back.tube(
        &[GLASS + Z * 0.052, GLASS + Z * 0.539],
        RADIUS + 0.19,
        RADIUS + 0.237,
        60,
    );
    cast(b, Mat::Trim, GLASS, &back);
    let mut frame = Buf::default();
    ring(&mut frame, GLASS, Z, RADIUS + 0.181, 0.213, 48);
    ring(&mut frame, GLASS - Z * 0.059, Z, RADIUS + 0.551, 0.101, 48);
    for i in 0..32 {
        let a = radius(GLASS, RADIUS + 0.245, i, 32);
        let c = radius(GLASS, RADIUS + 0.597, i, 32);
        frame.tube(&[a, c], 0.076, 0.084, 6);
        rivet(&mut frame, a - Z * 0.149, -Z, 0.105);
    }
    cast(b, Mat::Gold, GLASS, &frame);
    for s in [-1., 1.] {
        let p = GLASS + X * 4.62 * s;
        solid(
            b,
            Mat::StoneDeep,
            p - Y * 2.267,
            vec3(0.531, 2.726, 0.809),
            WHITE,
        );
        tube(b, p, p - X * s * 1.25, 0.382, Mat::Trim, TARNISH);
        let post = M + Z * (-8.24) + X * 7.38 * s;
        girder(
            b,
            post - Y * 0.216,
            post + Y * 10.621,
            0.469,
            0.512,
            Mat::Wood,
            WHITE,
        );
        lamp_housing(b, post + Y * 4.3 + Z * 0.794, true);
    }
    solid(
        b,
        Mat::Trim,
        M + vec3(0., 0.695, 9.45),
        vec3(4.437, 0.729, 0.55),
        IRON,
    );
    for k in 0..5 {
        let a = M + vec3((2. - k as f32) * 0.893, 1.01, 8.903);
        ring(b.buf(Mat::Gold, a), a, Z, 0.278, 0.057, 18);
    }
    // The sequence is physically mounted on the rear lintel. From the
    // operating bench the glass shows both the row and the reading arrow.
    let at = M + vec3(0., 7.971, -8.24);
    solid(b, Mat::Trim, at, vec3(7.371, 1.616, 0.43), NIGHT);
    for (j, k) in ORDER.into_iter().enumerate() {
        let p = at + X * (2. - j as f32) * 2.571 + Z * 0.524;
        let mut g = Buf {
            tint: [HONEY, WHITE, TARNISH][k],
            ..Default::default()
        };
        signs::badge(&mut g, p, k, 0.863);
        cast(b, Mat::Marble, p, &g);
        lamp(b, p + Z * 1.81, vec3(2.18, 2.46, 1.879), 5.6);
    }
    let q = at + Z * 0.486 - Y * 1.17;
    rod(b, Mat::Gold, q - X * 6.27, q + X * 6.07, 0.051, WHITE);
    for k in [-1., 1.] {
        rod(
            b,
            Mat::Gold,
            q - X * 6.27,
            q - X * 5.7 + Y * 0.319 * k,
            0.064,
            WHITE,
        );
    }
}
fn dial(b: &mut Builder) {
    housing(b, O, 5.179, 8.44, IRON);
    tube(
        b,
        DIAL + Z * 0.293,
        DIAL + Z * 1.372,
        3.619,
        Mat::Trim,
        NIGHT,
    );
    let mut bezel = Buf::default();
    for r in [0.437, 2.927, 3.543] {
        ring(&mut bezel, DIAL + Z * 0.189, Z, r, 0.087, 40);
    }
    for i in 0..=10 {
        let d = steam(i as f32);
        bezel.tube(
            &[DIAL + d * 2.31 + Z * 0.192, DIAL + d * 2.84 + Z * 0.192],
            0.107,
            0.082,
            7,
        );
    }
    cast(b, Mat::Gold, DIAL, &bezel);
    for (i, k) in STOPS.into_iter().enumerate() {
        let p = DIAL + steam(k as f32) * 3.236;
        ring(b.buf(Mat::Gold, p), p + Z * 0.143, Z, 0.325, 0.06, 14);
        ticks(b.buf(Mat::Marble, p), p + Z * 0.096, i + 1, 1.);
    }
    let center = DIAL - Y * 2.01 + Z * 0.207;
    for j in [-1., 1.] {
        let p = center + X * 0.87 * j;
        tube(b, p - X * 0.337, p + X * 0.337, 0.088, Mat::Gold, WHITE);
        if j > 0. {
            tube(b, p - Y * 0.337, p + Y * 0.337, 0.071, Mat::Gold, WHITE);
        }
    }
    tube(
        b,
        DIAL + Z * 0.34,
        DIAL - Z * 0.164,
        0.216,
        Mat::Gold,
        WHITE,
    );
}
fn jaws(b: &mut Builder) {
    for (d, size) in [(-X, 1.026), (X, 2.058)] {
        let at = G + d * 9.81 + Y * 3.8;
        for k in [-1., 1.] {
            let post = at + Z * 2.496 * k;
            tube(b, post - Y * 4.01, post + Y * 2.981, 0.427, Mat::Trim, IRON);
            tube(b, post, at, 0.222, Mat::Gold, WHITE);
        }
        let mut g = Buf {
            tint: TARNISH,
            ..Default::default()
        };
        ring(&mut g, at, d, size, 0.18, 36);
        for i in 0..8 {
            let a = PI * i as f32 * 0.25;
            g.tube(
                &[at, at + (Y * a.cos() + Z * a.sin()) * size],
                0.11,
                0.133,
                7,
            );
        }
        cast(b, Mat::Trim, at, &g);
        tube(b, at - d * 0.316, at + d * 0.337, 0.453, Mat::Gold, WHITE);
        for k in [-1., 1.] {
            let corner = at + Z * 2.496 * k;
            let beam = corner + Y * 7.74;
            tube(b, corner + Y * 2.786, beam, 0.314, Mat::Trim, IRON);
            girder(
                b,
                beam - d * 0.411,
                corner + Y * 4.9 - d * 2.67,
                0.194,
                0.179,
                Mat::Trim,
                RED,
            );
            girder(
                b,
                beam,
                beam - d * 3.064 - Y * 2.969,
                0.106,
                0.106,
                Mat::Gold,
                WHITE,
            );
            if d == X {
                let rail = beam - Z * k * 0.436;
                girder(
                    b,
                    rail + X * 0.477,
                    rail - X * 20.26,
                    0.36,
                    0.232,
                    Mat::Trim,
                    IRON,
                );
                tube(b, rail, rail + Y * 11.25, 0.096, Mat::Gold, WHITE);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    weigh(b);
    lamp_key(b);
    sorting(b);
    rear(b);
    dial(b);
    jaws(b);
}

// One rope traverses above the landing. A slack fit briefly exposes
// the daylight between the loop and the rim, then returns the tackle.
pub(super) fn loop_model(b: &mut Builder) -> usize {
    let mut m = Model::new();
    let g = part(&mut m, Mat::Gold, WHITE);
    ring(g, Vec3::ZERO, X, 2.067, 0.126, 42);
    for sign in [-1., 1.] {
        let end = Z * sign * 2.048;
        g.tube(&[end, end + Y * 8.68], 0.092, 0.092, 8);
        for i in 0..4 {
            let y = end + Y * (0.46 + i as f32 * 0.187);
            ring(g, y, Y, 0.123, 0.058, 10);
        }
    }
    b.model(m)
}
