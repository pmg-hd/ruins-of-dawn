//! The wing, the feather and the four studs repeat from the sundial to the bow.
//! Reliefs are batched in the wall's cell. Only operable pieces have their own draw.
use super::*;

fn stroke(b: &mut Builder, points: &[Vec3], r: f32, color: Vec3) {
    let g = b.buf(Mat::Cloth, points[0]);
    g.tint = color;
    g.tube(points, r, r, 7);
    g.tint = Vec3::ONE;
}

// A woven panel with a swallowtail hem. Keep the pleats close to the wall.
fn standard(b: &mut Builder, top: Vec3, n: Vec3, height: f32, half: f32, c: Vec3) {
    let x = Y.cross(n);
    let at = |u: f32, v: f32| {
        let a = u * 2. - 1.;
        top + x * a * half - Y * (v * height * (1. - 0.11 * a.abs())) + n * (0.11 + 0.04 * (u * 29. + v * 1.5).sin() + 0.038 * (v * 5.).sin())
    };
    rod(b, top - x * (half + 0.25) + n * 0.1, top + x * (half + 0.25) + n * 0.1, 0.094, BRASS);
    let g = b.buf(Mat::Cloth, top);
    for (a, d, c) in [(0., 0.046, c), (0.046, 0.083, BRASS), (0.083, 0.85, c), (0.85, 0.88, SAND), (0.88, 0.94, INK), (0.94, 1., c)] {
        g.tint = c;
        g.surface(14, 4, |u, v| at(u, d + (a - d) * v));
    }
    g.tint = Vec3::ONE;
    let eye = top - Y * (height * 0.41) + n * 0.21;
    for sign in [-1., 1.] {
        stroke(b, &[eye + Y * half * 1.13, eye + x * (sign * half * 0.72), eye - Y * half * 1.13], half * 0.046, BRASS);
    }
    stud(b, eye, n, half * 0.37);
}

fn feather(b: &mut Builder, foot: Vec3, n: Vec3, h: f32) {
    let x = Y.cross(n);
    let point = |u: f32, v: f32| foot + h * (Y * v + x * (u + v * 0.14));
    rod(b, point(0., 0.), point(0., 1.), h * 0.016, BRASS);
    for sign in [-1., 1.] {
        for j in 0..9 {
            let t = 0.22 + j as f32 * 0.079;
            rod(b, point(0., t), point(sign * (1. - (t - 0.52).abs()) * 0.157, t + 0.12), h * 0.031, if sign > 0. { JADE } else { LAPIS });
        }
    }
}

// The same silhouette at hand scale in the hall and life size at H.
pub(super) fn mural(b: &mut Builder, p: Vec3, n: Vec3) {
    let x = Y.cross(n);
    for j in 0..4 {
        let y = j as f32 * 0.23;
        let pts: Vec<_> = (-12..=12)
            .map(|k| {
                let u = k as f32 / 12.;
                p + x * (3.33 + y) * u + Y * (1.28 * u.powi(4) + y)
            })
            .collect();
        stroke(b, &pts, 0.119, if j % 2 == 0 { LAPIS } else { BRASS });
    }
    for i in 0..4 {
        stud(b, p + Y * 1.42 + x * (i as f32 - 1.5) * 0.71, n, 0.24);
    }
    feather(b, p + Y * 1.95, n, 2.75);
}

// A pair of tapered pylons with painted jambs and a deep lintel.
fn portal(b: &mut Builder, p: Vec3, n: Vec3, span: f32, h: f32) {
    let x = Y.cross(n);
    let band = |b: &mut Builder, y: f32, d: f32, deep: f32, w: f32, c: Vec3| {
        tint(b, p + Y * y + n * (deep * 0.45), x.abs() * w + Y * d + n.abs() * (deep * 0.51), c);
    };
    band(b, h + 0.68, 0.365, 0.47, span + 1.35, INK);
    band(b, h + 0.18, 0.079, 0.54, span + 1.43, BRASS);
    band(b, h + 1.17, 0.12, 0.64, span + 1.57, JADE);
    for sign in [-1., 1.] {
        let a = p + x * sign * (span + 0.61);
        let g = b.buf(Mat::Cloth, a);
        g.tint = LAPIS;
        g.surface(1, 1, |u, v| a + Y * v * h + x * (u - 0.5) * (1.22 - v * 0.34) + n * 0.087);
        g.tint = Vec3::ONE;
        for offset in [-0.35, 0.35] {
            rod(b, a + x * offset + n * 0.105, a + x * offset + Y * h + n * 0.105, 0.035, BRASS);
        }
        for k in 0..3 {
            let c = a + n * 0.11 + Y * (h * (k as f32 + 0.5) / 3.);
            stud(b, c, n, 0.17);
            stroke(b, &[c - x * 0.26 + Y * 0.42, c + Y * 0.27, c + x * 0.26 + Y * 0.42], 0.044, SAND);
        }
    }
    disk(b, p + Y * (h + 0.65) + n * 0.56, n, 0.67);
}

pub fn bow(b: &mut Builder) {
    // The hull curves up from the sand to a pair of gilded eyes. Its walkable
    // deck and the side of the return stair remain square at the waterline.
    let bow = vec3(72., 5., 99.);
    b.hull(vec3(69.35, 1., 98.98), vec3(74.65, 5., 99.56), Surface::Wood);
    tint(b, vec3(72., 4.9, 99.33), vec3(2.87, 0.13, 0.37), INK);
    for u in -4..=4 {
        let x = 72. + u as f32 * 0.63;
        rod(b, vec3(x, 1., 99.23), vec3(x, 4.91, 99.23), 0.112, CLAY);
    }
    let hull = |u: f32, v: f32| {
        let a = u * 2. - 1.;
        bow + vec3(a * (3.2 + 1.49 * v), -(1. - v) * (3.67 - 3.4 * a.powi(4)), 0.09 + v * 0.14 + 0.35 * (1. - a * a) * (v * PI).sin())
    };
    let g = b.buf(Mat::Cloth, bow);
    for (a, d, c) in
        [(0., 0.32, INK), (0.32, 0.37, BRASS), (0.37, 0.55, LAPIS), (0.55, 0.6, JADE), (0.6, 0.84, CLAY), (0.84, 0.93, BRASS), (0.93, 1., INK)]
    {
        g.tint = c;
        g.surface(24, 3, |u, v| hull(u, a + (d - a) * v));
    }
    g.tint = Vec3::ONE;
    disk(b, bow + Z * 0.6 - Y * 1.58, Z, 0.97);
    for s in [-1., 1.] {
        let p = bow + X * 3.65 * s;
        tint(b, p - X * 1.015 * s + Y * 0.405 + Z * 0.18, vec3(0.078, 0.43, 0.266), LAPIS);
        for k in 0..5 {
            let j = k as f32;
            let path: Vec<_> = (0..=12)
                .map(|i| {
                    let u = i as f32 / 12.;
                    p + vec3(s * (u * 1.95 - 0.98), 0.14 + u * u * 0.96 + j * 0.125, 0.12)
                })
                .collect();
            stroke(b, &path, 0.092, [INK, JADE, LAPIS, CLAY, BRASS][k]);
        }
        for side in [-1., 1.] {
            let eye = p + X * s * 0.61 + Y * 1.21 + Z * (0.12 + side * 0.092);
            stud(b, eye, Z * side, 0.39);
            stroke(b, &[eye - X * s * 0.76 - Y * 0.39, eye - X * s * 0.23 + Y * 0.28, eye + X * s * 0.37 + Y * 0.36], 0.056, INK);
        }
        for k in 0..3 {
            let a = bow + X * s * (4.36 + 0.114 * k as f32) + Y * 0.071;
            rod(b, a, a - Z * 9.88, 0.067, [JADE, BRASS, INK][k]);
        }
        for k in 0..13 {
            let a = bow + X * s * 3.7 + vec3(0., 0.074, -0.69 * k as f32 - 0.48);
            stroke(b, &[a + Z * 0.29, a - X * s * 0.53, a - Z * 0.29], 0.04, BRASS);
        }
    }
    for x in [63., 81.] {
        palm(b, vec3(x, 5., 92.), 11.);
        standard(b, vec3(x, 12.6, 89.), Z, 6.6, 1.12, CLAY);
        palm(b, vec3(x, 5., 111.), 11.);
        standard(b, vec3(x, 14., 113.), -Z, 7.76, 1.53, LAPIS);
    }
    for z in [96., 104., 112.] {
        for (x, n) in [(60., X), (84., -X)] {
            if x == 84. && z == 96. { continue; }
            standard(b, vec3(x, 16., z), n, 9.8, 1.43, if z == 104. { CLAY } else { LAPIS });
        }
    }
    for i in 0..5 {
        let x = 73.5 + 1.2 * i as f32;
        let a = vec3(x, 1.05, 107.36);
        stroke(b, &[a - Z * 0.37, a + X * 0.41, a + Z * 0.37], 0.043, JADE);
    }
    b.gems(vec3(80.5, 1.51, 106.6), vec3(80.5, 5.55, 99.), 5, 0.);
    for i in 0..4 {
        stud(b, bow + vec3((i as f32 - 1.5) * 0.38, 0.068, -2.55), Y, 0.125);
    }
    // The rig is visible from the bow and never crosses the swing.
    for s in [-1., 1.] {
        let top = vec3(72. + s * 3.7, 17.47, 120.2);
        rod(b, top, top - X * s * 3.7, 0.135, INK);
        rod(b, top, vec3(72. + s * 7.62, 11., 113.1), 0.055, BRASS);
        rod(b, top, vec3(72. + s * 10.8, 14., 113.17), 0.039, BRASS);
    }
}

pub fn procession(b: &mut Builder) {
    for x in [-8., 8.] {
        standard(b, vec3(x, 14., 48.), -Z, 11., 1.18, CLAY);
        for z in [64.32, 70.32] {
            standard(b, vec3(x * 0.72, 11.86, z), -Z, 7.6, 1., LAPIS);
        }
    }
    for (p, n, span) in [
        (vec3(-12., 0., 34.), X, 3.),
        (vec3(22.5, 3., 84.), -Z, 2.5),
        (vec3(79.5, 0., 28.), Z, 2.5),
        (vec3(84., 3., 82.), -X, 2.),
    ] {
        portal(b, p, n, span, 6.);
    }
    portal(b, vec3(0., 0., 48.), -Z, 4., 9.);
    portal(b, vec3(12., 0., 36.), -X, 3., 6.);
    portal(b, vec3(13.99, 0., 36.), X, 3., 6.);
    for z in [64.32, 70.32] {
        portal(b, vec3(0., 3., z), -Z, 2., 6.);
    }
    standard(b, vec3(0., 14.3, 84.), -Z, 9., 1.95, CLAY);
    for z in [69., 79.] {
        standard(b, vec3(26., 13.82, z), -X, 8.23, 1.64, CLAY);
        standard(b, vec3(48., 17.95, z), -X, 8., 1.34, LAPIS);
    }
    for x in [36., 40.] {
        standard(b, vec3(x, 16.92, 84.), -Z, 6.6, 1.18, CLAY);
    }
    portal(b, vec3(39., 8., 60.), Z, 3., 6.5);
    for z in [27., 41.] {
        standard(b, vec3(-12., 13., z), X, 8.6, 1.24, JADE);
        feather(b, vec3(-11.76, 1., z), X, 3.6);
    }
    // The notch and the broken plaster below it can be read from the hook.
    for sign in [-1., 1.] {
        let start = vec3(14. + sign * 0.15, 3.12, 77.77);
        stroke(b, &[start, start + X * sign * 0.72 - Y * 0.86, start + X * sign * 0.28 - Y * 1.06, start + X * sign * 0.67 - Y * 2.3], 0.034, INK);
    }
    lamp(b, vec3(14., 1.2, 76.35), vec3(3., 1.8, 0.58), 4.);
}

pub fn sanctum(b: &mut Builder) {
    b.area = Area::Vault;
    portal(b, vec3(48., 0., 36.), -X, 3., 6.);
    mural(b, vec3(47.82, 1.32, 28.37), -X);
    mural(b, vec3(36., 1.17, 24.18), Z);
    for x in [29., 43.] {
        standard(b, vec3(x, 11.96, 24.), Z, 9., 1.21, CLAY);
    }
    for x in [29.4, 36., 42.6] {
        tint(b, vec3(x, 11.75, 36.), vec3(0.23, 0.31, 12.), INK);
    }
    for sign in [-1., 1.] {
        let start = vec3(36., 0.028, 35.6) + Z * sign * 1.6;
        rod(b, start - X * 6., start + X * 6., 0.033, BRASS);
    }
    feather(b, vec3(35.82, 1.17, 42.22), -Z, 4.5);
    // The holes themselves remain meshed over even on an incorrect load.
    for i in 0..8 {
        let x = i as f32;
        tint(b, vec3(39.53 + x * 0.135, 0.021, 34.), vec3(0.032, 0.019, 0.8), INK);
        tint(b, vec3(34.29 + x * 0.49, 8.61, 47.95), vec3(0.077, 0.68, 0.042), JADE);
    }
    b.area = Area::Necropolis;
    for (x, n) in [(61.5, -X), (62.9, X), (70.5, -X), (71.9, X)] {
        for z in [30.5, 42.] {
            standard(b, vec3(x, 9.9, z), n, 9.2, 1.2, JADE);
        }
        for y in [-1.21, 3.81, 4.23] {
            tint(b, vec3(x + n.x * 0.066, y, 37.), vec3(0.07, 0.14, 8.9), if y < 0. { JADE } else { LAPIS });
        }
    }
    let p = vec3(66., 0.69, 39.17);
    for sign in [-1., 1.] {
        stroke(b, &[p + X * 0.66 * sign + Y * 1.1, p + X * sign * 1.11 - Y * 0.28, p + X * sign * 0.95 - Y * 1.39], 0.145, BRASS);
        rod(b, p + X * sign * 0.7 - Y * 0.53, p + X * sign * 0.35 - Y * 1.4, 0.12, JADE);
    }
    stroke(b, &[p + Y * 0.59, p + Y * 0.14 - Z * 0.22, p - Y * 0.22], 0.14, BRASS);
    lamp(b, p - Z * 1.1, vec3(1.5, 2.1, 2.68), 5.8);
    portal(b, vec3(72., 0., 46.), -Z, 2., 7.2);
    // The faces behind the three weights are alike until the pin is pulled.
    for x in [68., 72., 76.] {
        disk(b, vec3(x, 10.51, 77.84), -Z, 0.65);
        for s in [-1., 1.] {
            tint(b, vec3(x + s * 2.02, 6.06, 77.91), vec3(0.118, 3.05, 0.068), LAPIS);
        }
        let p = vec3(x, 3., 75.3);
        for h in [0.031, 0.061] {
            let g = b.buf(Mat::Cloth, p);
            g.tint = if h < 0.05 { INK } else { vec3(0.34, 0.22, 0.23) };
            g.cylinder(Frame3::at(p + Y * (h - 0.021)), 2. - 3. * h, 2. - 3. * h, 0.022, 20);
            g.tint = Vec3::ONE;
        }
        tint(b, vec3(x, 3.027, 68.32), vec3(0.055, 0.024, 2.3), JADE);
    }
    for x in [72., 76.] {
        for j in -4..=4 {
            tint(b, vec3(x + 0.31 * j as f32, 5.82, 77.92), vec3(0.057, 2.8, 0.064), INK);
        }
    }
    for (x, n) in [(60., X), (84., -X)] {
        for z in [63., 69.2, 74.8] {
            standard(b, vec3(x, 14.4, z), n, 7., 1.17, CLAY);
        }
    }
    for z in [51., 55.] {
        tint(b, vec3(48., 4.1, z), vec3(1.1, 0.12, 0.12), JADE);
    }
}
