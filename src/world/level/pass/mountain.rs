//! The pass cuts a single valley. Snow collects on the shoulders above
//! blue fracture planes. Red masonry is always built into a shelf.
use super::*;
use terrain::{fbm, hash, smooth};
const FOOT: Vec3 = vec3(-9., -38., 65.);
fn cirque(a: f32, v: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    let q = FOOT + vec3(182. * s, 0., 226. * c) * v;
    let fold = fbm(q * 0.016);
    let pleat = fbm(q * 0.047 + Y * 57.);
    let cornice = smooth(0.89, 1.32, v + 0.112 * fold);
    let horizon = smooth(1.31, 1.93, v);
    let height = (113. + 24. * c + 61. * fold + 21. * pleat) * cornice
        + (0.5 + 0.5 * (8.1 * a).sin() + fold * 0.85) * 119. * horizon;
    q + Y * (height + 2. * pleat)
}
fn range(b: &mut Builder) {
    for i in 0..20 {
        let angle = TAU * i as f32 / 20.;
        let at = cirque(angle, 1.45);
        let g = b.buf(Mat::Marble, at);
        g.tint = vec3(0.87, 0.949, 1.);
        g.surface(23, 37, |u, v| {
            cirque(angle - u * TAU / 20., 0.12 + 2.35 * v)
        });
        g.tint = Vec3::ONE;
    }
}
fn seam(p: Vec3, a: f32, r: f32, seed: i32) -> Vec3 {
    let ray = yaw_dir(a);
    let f = fbm(p * 0.031 + ray * 1.81 + X * seed as f32);
    ray * r * (1. + 0.34 * f) + Y * (r * 0.15 * f)
}
// The strata dip independently of the snowfall. Change the radius at
// the foot and split the shoulders into staggered, wind-scoured ribs.
pub(super) fn spur(b: &mut Builder, p: Vec3, r: f32, seed: i32) {
    let offset = TAU * hash(seed, 13, 5);
    let slope = yaw_dir(offset);
    let ridge = |u: f32| {
        let a = u * TAU;
        let v = seam(p, a, r, seed);
        let jag = (a * 7. + offset).sin() * 0.086 + (a * 4. - offset).cos() * 0.096;
        let peak = 0.84 + (a - offset).cos() * 0.067;
        v * (peak + jag) + Y * r * (0.51 * jag + 0.053 * (a * 3.).sin())
    };
    let point = |u: f32, v: f32| {
        let lip = ridge(u);
        let d = (1. - v).max(0.);
        let l = smooth(0.02, 0.2, d);
        let flux =
            0.18 * (d * 22.6 + u * TAU * 3.).sin() + 0.09 * (d * 67.6 + offset + u * TAU).cos();
        let bulge = 0.23 * l + 0.36 * d + flux * l;
        p + lip * (1. + bulge) - Y * ((p.y + 46.) * d) + slope * r * d * 0.71
    };
    let g = b.buf(Mat::Rock, p);
    g.tint = vec3(0.69, 0.83, 0.92) * (0.71 + 0.36 * hash(seed, 7, 1));
    g.surface(26, 15, point);
    g.tint = Vec3::ONE;
    let rim = |u: f32| p + ridge(u);
    let g = b.buf(Mat::Marble, p);
    g.surface(26, 6, |u, v| {
        let end = p + Y * (1.57 + 0.044 * r);
        rim(u).lerp(end, v * 0.998) + Y * r * 0.019 * (PI * v).sin()
    });
    g.surface(26, 3, |u, v| {
        let cut = 0.034
            + 0.024 * (u * TAU * 6. + offset).sin()
            + 0.049 * (u * TAU * 4.).cos().abs().powi(4);
        point(u, 1. - (1. - v) * cut) + yaw_dir(u * TAU) * (0.32 - 0.26 * v)
    });
    for j in 0..8 {
        let u = (j as f32 + 0.27 * hash(seed, j, 88)) / 8.;
        let high = point(u, 0.97);
        let low = point(u, 0.31);
        let outer = yaw_dir(u * TAU);
        let depth = 0.81 + hash(seed, j, 23) * 0.91;
        let mut ore = Buf {
            tint: vec3(0.53, 0.69, 0.78) * depth,
            ..Default::default()
        };
        let cap = high + outer * 0.39 - Y * (hash(seed, j, 34) * 5.09);
        let base = point(u, 0.72) + outer * r * 0.064;
        ore.tube(&[low, base, cap - Y * 1.31, cap], r * 0.282, r * 0.088, 6);
        b.buf(Mat::Rock, high).append(&ore, Mat4::IDENTITY);
        let size = 0.94 + hash(seed, j, 5) * 1.36;
        let hair = cap + outer * r * 0.064;
        b.buf(Mat::Marble, hair).tube(
            &[hair - Y * 0.34, hair + Y * 0.17, hair + Y * 1.15],
            r * 0.17,
            0.071,
            8,
        );
        let jaw = hair + outer * r * 0.136;
        craftwork::icicle(b, jaw, 2.8 + 2.89 * size, size * 0.34);
    }
}
pub(super) fn pine(b: &mut Builder, p: Vec3, h: f32, id: i32) {
    let lean = X * 0.116 * h * (hash(id, 4, 2) - 0.54);
    let foot = p - Y * 3.68;
    b.buf(Mat::Wood, p)
        .tube(&[foot, p + Y * h + lean], 0.042 * h, 0.016 * h, 9);
    for j in 0..6 {
        let t = j as f32 / 6.;
        let rad = h * (0.293 - 0.179 * t);
        let tier = p + Y * (0.14 + 0.141 * j as f32) * h + lean * t;
        let outline = |a: f32| {
            let rib = (7. * a + id as f32 + j as f32 * 1.31).cos();
            let sprig = yaw_dir(a) * (1. + 0.24 * rib + 0.14 * (3. * a).sin());
            tier + (sprig + Y * (0.21 - 0.27 * rib)) * rad
        };
        let top = tier + Y * h * (0.329 - 0.089 * t);
        let g = b.buf(Mat::Cloth, tier);
        g.tint = vec3(0.07, 0.219, 0.266) * (0.71 + hash(id, 1, j) * 0.68);
        g.surface(24, 2, |u, v| outline(TAU * u).lerp(top, v * 0.997));
        g.tint = Vec3::ONE;
        if j % 3 != 1 {
            let g = b.buf(Mat::Marble, p);
            g.surface(24, 2, |u, v| {
                let r = outline(TAU * u);
                r.lerp(top, 0.061 + 0.937 * v) + Y * 0.17
            });
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    range(b);
    for (i, (p, _, _)) in STOPS.into_iter().enumerate() {
        let seed = i as i32 + 79;
        spur(
            b,
            p - Y * 6.21,
            if p == C || p == H || p == D || p == M || p == N {
                7.41
            } else {
                13.87
            },
            seed,
        );
        for j in 0..5 {
            let turn = TAU * (j as f32 + hash(seed, j, 4)) * 0.2;
            let ledge = p + yaw_dir(turn) * (10.8 + 5.1 * hash(i as i32, j, 51))
                - Y * (6.8 + 8.12 * hash(seed, 2, j));
            if (p == M && ledge.x < -70.) || (p == N && ledge.z < 112.) {
                continue;
            }
            if ledge.x < -57. && ledge.z > 32. && ledge.z < 80. {
                continue;
            }
            spur(b, ledge, 6.1 + 3.48 * hash(seed, j, 12), seed * 54 + j);
            if j % 2 == 1 && (ledge.y + 12.96 < p.y || (ledge - p).with_y(0.).length() > 16.9) {
                pine(b, ledge, 6.48 + hash(seed, j, 22) * 5., seed + j);
            }
        }
    }
    // The high side of each district. No sheer cones are used as a
    // substitute for a ridge. Smaller spurs reach toward its buildings.
    for (i, (x, y, z, r)) in [
        (-34., 12., -94., 14.),
        (31., 23., -82., 14.),
        (-43., 27., -65., 17.),
        (34., 14., -48., 15.),
        (-43., 7., -41., 21.),
        (61., 21., -42., 20.),
        (-113., 35., -9., 22.),
        (-141., 36., 22., 16.),
        (146., 39., 10., 18.41),
        (100.49, 31., 18.32, 10.126),
        (-138.21, 32., 111.791, 12.31),
        (152.21, 52., 93.71, 17.81),
        (-106., 39., 148., 17.),
        (-42.6, 32.74, 93.6, 14.27),
        (23., 25., 90., 14.),
        (94., 44., 141., 18.),
        (-29., 51., 151., 11.),
        (-26., 33., 209., 16.),
        (23., 69., 219., 21.),
        (105., 73., 219., 20.),
        (100., 61., 267., 16.),
        (31., 57., 268., 14.),
        (16., 41., 149., 12.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, y, z);
        spur(b, p, r, i as i32 + 731);
        for j in 0..6 {
            let id = i as i32 * 67 + j + 553;
            let q = p + seam(p, hash(id, 3, 5) * TAU, r * hash(id, 14, 1) * 0.59, id);
            pine(b, q, 7.51 + hash(id, 44, 1) * 12.47, id);
        }
    }
    for (i, p) in [
        K + vec3(8.36, 0.13, -5.49),
        K + vec3(0.25, 0.13, -7.64),
        D + vec3(-5.17, 0.13, 5.28),
    ]
    .into_iter()
    .enumerate()
    {
        let bed = terrain::Island {
            discs: vec![(p, 3.37)],
            thickets: vec![(vec2(p.x, p.z), 1.84)],
            bumps: 0.046,
            depth: 0.73,
            grass: 0.74,
            seed: 422. + i as f32,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bed, 0);
    }
}
