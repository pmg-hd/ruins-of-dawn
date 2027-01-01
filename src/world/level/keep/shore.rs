//! The abbey, the clock and the king's table sit on three steep spurs.
//! The tidal well and the water route cut into the bedrock. Beyond the
//! inlet is a jagged mainland, with open sea to the south-west.
use super::super::shapes::box_uv;
use super::*;
use terrain::hash;

fn ridge(b: &mut Builder, p: Vec3, r: f32, seed: i32, far: bool) {
    // A stack of strata has a shared fracture pattern. The cap breaks at
    // different heights with the seams, including the edge of the turf.
    let h = (p.y + 19.72).max(4.6);
    let count = if far { 9 } else { 12 };
    let dry = hash(seed, 19, 114) > if far { 0.31 } else { 0.72 };
    let run = (h * 0.19).min(0.62 * r);
    let pitch = (0.88 + hash(seed, 1, 234) * 0.24) * r;
    let yaw = hash(seed, -1, 101) * TAU;
    let drift = vec3(yaw.sin(), 0., yaw.cos());
    let point = |i: i32, k: usize| {
        let j = i % count;
        let angle = yaw + TAU * (j as f32 + 0.153 * hash(seed, j, 14)) / count as f32;
        let unit = vec3(angle.cos(), 0., angle.sin());
        let split = hash(seed, j, 1);
        let joint = hash(seed, j, 31);
        let tear = (0.88 + 0.28 * split) * pitch;
        let fold = (hash(seed, j, 11) - 0.38) * run;
        let (width, lift) = if far {
            // The watershed is sharper than the near ledges. Keep the
            // reefs low, break the distant ridge into angled shoulders.
            let peak = 0.112 + 0.26 * hash(seed, 641, 7);
            [
                (1.49, -h),
                (1.152, -h * 0.533),
                (0.964, -h * 0.377 + fold * 0.691),
                (0.867, -h * 0.314 + fold * 0.85),
                (0.697, -h * 0.154 + fold),
                (0.478, -h * 0.077 + fold),
                (0.267, 0.019 * h + fold * 0.718),
                (0., peak * h),
            ][k]
        } else {
            [
                (1.49, -h),
                (1.2, -h * 0.546 + 0.52 * fold),
                (1.012, -run + 0.42 * fold),
                (1.026, -0.68 * run + 0.38 * fold),
                (0.893, -run * 0.23 + 0.864 * fold),
                (0.762, -run * 0.12 + fold),
                (0.53, 0.08 * run + fold * 0.71),
                (0., 0.152 * run),
            ][k]
        };
        let shoulder = if k <= 2 {
            0.
        } else {
            (joint - 0.5) * 0.304 * (1. - (k - 3) as f32 * 0.25)
        };
        p + unit * (tear * (width + shoulder))
            + Y * lift
            + drift * (run * (lift / h).max(-1.) * 0.476)
    };
    let mut rock = Buf::default();
    let mut turf = Buf::default();
    for i in 0..count {
        for k in 0..7 {
            let pts = [
                point(i, k),
                point(i, k + 1),
                point(i + 1, k + 1),
                point(i + 1, k),
            ];
            let n = (pts[2] - pts[0]).cross(pts[3] - pts[1]).normalize_or(Y);
            let moss = !dry && (k == 6 || (k == 5 && hash(i, seed, 49) > 0.24));
            let g = if moss { &mut turf } else { &mut rock };
            let wash = hash(seed, i, 941);
            g.tint = if moss {
                vec3(0.359, 0.573, 0.249) * (0.75 + 0.212 * wash)
            } else if far {
                vec3(0.623, 0.718, 0.844) * (0.659 + 0.331 * wash)
            } else {
                vec3(0.89, 0.824, 0.777) * (0.631 + 0.329 * wash)
            };
            let tone = [0.47, 0.67, 0.82, 0.705, 0.95, 0.84, 0.93][k];
            g.quad(
                pts,
                n,
                pts.map(|p| box_uv(p, n, 6.36)),
                [0.864 * tone, tone, tone, tone * 0.903],
            );
        }
    }
    b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
    if !dry {
        b.buf(Mat::Ground, p).append(&turf, Mat4::IDENTITY);
    }
}
fn cypress(b: &mut Builder, p: Vec3, h: f32, seed: i32) {
    let bend = X * (hash(seed, 1, 114) - 0.624) * h * 0.214;
    let mut g = Buf {
        tint: vec3(0.192, 0.14, 0.086),
        ..Default::default()
    };
    g.tube(
        &[p - Y * h * 0.46, p + Y * h * 0.71 + bend],
        0.039 * h,
        0.018 * h,
        5,
    );
    for i in 0..5 {
        let a = 2.4 * i as f32;
        let r = h * (0.163 - 0.017 * i as f32);
        let f = i as f32 * 0.148;
        let center = p + (Y * h + bend) * (f + 0.158) + vec3(a.sin(), 0., a.cos()) * r * 0.197;
        g.tint = vec3(0.076 + 0.081 * f, 0.197 + 0.19 * f, 0.133 + 0.122 * f)
            * (0.697 + 0.4 * hash(i, seed, 191));
        g.lathe(
            Frame3::yaw(center, a),
            &[
                (0., -0.08 * h),
                (r, -0.043 * h),
                (0.716 * r, 0.131 * h),
                (0.001, 0.282 * h),
            ],
            6,
            false,
        );
    }
    b.buf(Mat::Cloth, p).append(&g, Mat4::IDENTITY);
}

fn mainland(b: &mut Builder) {
    for i in 0..54 {
        let a = i as f32 * TAU / 54.;
        if (27..=32).contains(&i) || (39..=41).contains(&i) {
            continue;
        }
        let d = vec3(a.sin(), 0., a.cos());
        let r = hash(i, 110, 409);
        let p = d * (321. + 73. * hash(i, 3, 268))
            + Y * (8.6 + 49. * r * r * r + 22. * (a * 2.703).sin().abs());
        ridge(b, p, 25.6 + hash(i, 1, 905) * 24., 6591 + i, true);
        if i % 2 == 0 {
            let q = p * 0.813 - Y * (1.5 + r * 9.);
            ridge(b, q, 16.46 + hash(i, 3, 908) * 11.21, 5578 + i, true);
            if i % 6 == 2 {
                let p = q + Y * 5.9;
                let mut g = Buf {
                    tint: STORM,
                    ..Default::default()
                };
                g.lathe(
                    Frame3::at(p),
                    &[(6., -15.), (4., 11.), (4.72, 12.63), (4.71, 13.), (0., 14.)],
                    9,
                    false,
                );
                b.buf(Mat::Stone, p).append(&g, Mat4::IDENTITY);
                let mut cap = Buf::default();
                cap.lathe(
                    Frame3::at(p),
                    &[(5.5, 12.99), (4.7, 14.7), (0., 24.)],
                    9,
                    false,
                );
                b.buf(Mat::Tiles, p).append(&cap, Mat4::IDENTITY);
            }
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    mainland(b);
    b.water_rect(vec2(-662., -682.), vec2(642., 669.), -2.61, 13.);
    b.show_at(Mat::Rock, Frame3::at(-Y * 19.), vec3(307., 5., 348.), STORM);
    for (i, (p, x, z)) in [
        (A, 19., 21.),
        (J, 22., 22.),
        (K, 23., 26.),
        (M, 22., 25.),
        (C, 32., 38.),
        (E, 31., 32.),
        (L, 26., 32.),
        (N, 24., 34.),
        (D, 19., 21.),
        (F, 19., 21.),
        (G, 27., 24.),
        (O, 28., 28.),
        (H, 32., 32.),
        (B, 38., 39.),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..17 {
            let n = terrain::hash(i as i32, j, 64);
            let a = j as f32 * TAU / 17.;
            let mut q = p + vec3(a.sin() * x, 0., a.cos() * z) * (0.62 + n * 0.44);
            q.y = (p.y - 9.6 - 9.81 * terrain::hash(j, i as i32, 89)).min(if p == B {
                12.1
            } else {
                p.y
            });
            if q.z > 89. && q.z < 126. && q.x > -39. && q.x < 15. {
                q.y = q.y.min(17.86);
            }
            if q.x > -123. && q.x < -50. && q.z > 33. && q.z < 91. {
                q.y = q.y.min(1.87);
            }
            if q.z > -38. && q.z < 39. && q.x.abs() < 39. {
                q.y = q.y.min(11.5);
            }
            // Clear the shoulder that carries the new stable yard.
            if q.x > 43. && q.x < 95. && q.z > 26. && q.z < 50. {
                q.y = q.y.min(12.61);
            }
            if q.z > 46. && q.z < 89. && (q.x - 90.).abs() < 22. {
                q.y = q.y.min(21.);
            }
            if q.z > -123. && q.z < -79. && q.x.abs() < 20. {
                q.y = q.y.min(7.4);
            }
            if (q.x - 124.).abs() < 25. && q.z > 12. && q.z < 64. {
                q.y = q.y.min(9.52);
            }
            let r = 5.76 + n * 6.13;
            let seed = 822 + i as i32 * 21 + j;
            ridge(b, q, r, seed, false);
            let valley = (q.z < -70. && q.x.abs() < 20.)
                || (q.x.abs() < 40. && q.z.abs() < 41.)
                || (q.z > 33. && q.z < 91. && q.x < -41.)
                || ((q.x - 124.).abs() < 14. && q.z > 12. && q.z < 54.);
            if q.y > 0.64 && !valley && hash(seed, 19, 114) < 0.49 {
                for k in 0..3 {
                    let a = 2.76 * k as f32;
                    let offset = vec3(a.sin(), 0., a.cos()) * 0.281 * r;
                    let h = 3.2 + hash(k, seed, 883) * 4.82;
                    cypress(b, q + offset + Y * 0.789, h, seed + 31 * k);
                }
            }
        }
    }
}
