//! The high terrace is sheltered from the wind by cypresses and a limestone
//! hillside. Long slopes beyond the orchard continue the lines of the valley.
use super::*;
use terrain::{Rng, hash, noise};
const LEAVES: Vec3 = vec3(0.183, 0.438, 0.221);
const LIGHT: Vec3 = vec3(0.658, 0.814, 0.333);
const BERRY: Vec3 = vec3(0.758, 0.167, 0.228);
const IRIS: Vec3 = vec3(0.556, 0.383, 0.854);

pub(super) fn flowers(b: &mut Builder, p: Vec3, r: f32, tone: Vec3, seed: u32) {
    let mut rng = Rng::new(seed);
    let g = b.buf(Mat::Grass, p);
    for i in 0..14 {
        let d = yaw_dir((i as f32) * 2.397);
        let base = p + d * rng.range(0.05, 0.69) * r;
        let top = base + (d * 0.223 + Y * rng.range(0.33, 0.88)) * r;
        g.tint = LEAVES.lerp(LIGHT, rng.range(0., 0.55));
        let u = Y.cross(d);
        let a = base.lerp(top, 0.65);
        g.surface(1, 2, |x, y| base.lerp(top, y) + (x - 0.5) * r * 0.039 * u);
        for side in [d, -d] {
            g.surface(2, 2, |x, y| {
                a - Y * r * 0.231
                    + (side * y * 0.216
                        + u * (x - 0.5) * (PI * y).sin() * 0.203
                        + Y * (y * y * 0.184))
                        * r
            });
        }
        if i % 3 == 0 {
            continue;
        }
        let shade = rng.unit() * 0.417;
        let c = tone.lerp(CREAM, shade);
        g.tint = c;
        let q = Quat::from_rotation_arc(Y, (Y + d * 0.562).normalize());
        if tone == IRIS {
            ellipse(g, top, vec3(0.053, 0.179, 0.06) * r, q, 5);
            ellipse(
                g,
                top + q * Y * r * 0.147,
                vec3(0.042, 0.114, 0.04) * r,
                q,
                5,
            );
        } else {
            for k in 0..5 {
                let dir = q * yaw_dir(k as f32 * 1.257);
                let z = (q * Y).cross(dir);
                g.surface(1, 3, |x, y| {
                    top + (dir * 0.117 * y
                        + z * (x - 0.5) * (PI * y).sin() * 0.112
                        + q * Y * (0.065 * y * y))
                        * r
                });
            }
            g.tint = SAFFRON;
            ellipse(
                g,
                top + q * Y * r * 0.037,
                vec3(0.036, 0.028, 0.036) * r,
                q,
                5,
            );
        }
    }
    g.tint = Vec3::ONE;
}

pub(super) fn spire(b: &mut Builder, p: Vec3, h: f32, w: f32, seed: i32, near: bool) {
    let at = p + Y * (0.518 * h);
    if near {
        turn(
            b,
            Mat::Wood,
            BARK,
            p,
            &[(0.318, -0.28), (0.207, 0.214), (0.136, 1.991), (0., 2.314)],
            9,
        );
        round(b, p, 0.198, 1.969, Surface::Wood);
    }
    let mut rng = Rng::new(seed as u32);
    let g = b.buf(Mat::Grass, at);
    let tone = vec3(0.126, 0.324, 0.196).lerp(vec3(0.202, 0.391, 0.314), hash(seed, 38, 11));
    for k in 0..(if near { 23 } else { 9 }) {
        let t = k as f32 / (if near { 23. } else { 9. });
        let d = yaw_dir(2.398 * k as f32 + seed as f32);
        let r = w * (1. - 0.764 * t * t) * rng.range(0.62, 1.01);
        let a = p + Y * ((0.297 + t * 0.653) * h) + d * r * 0.372;
        g.tint = tone.lerp(vec3(0.474, 0.688, 0.305), 0.378 * t + 0.183 * rng.unit());
        let q = Quat::from_rotation_arc(Y, (Y + d * 0.177).normalize());
        g.surface(10, 6, |u, v| {
            let angle = u * TAU;
            let pin = (PI * v).sin().max(0.).sqrt();
            let w = r
                * pin
                * (1.248 - v * 0.547)
                * (1.
                    + 0.144 * (angle * 4. + t * 29.).sin()
                    + 0.094 * (v * 22. + t * 67. + angle).cos());
            a + q * (yaw_dir(angle) * w + Y * ((v - 0.5) * h * (0.391 - 0.202 * t)))
        });
    }
    g.tint = Vec3::ONE;
}

fn retaining_wall(b: &mut Builder, p: Vec3, n: Vec3, width: f32, seed: i32) {
    let mut rng = Rng::new(3861 + seed as u32);
    let side = Y.cross(n);
    // A few principal outcrops, each with fragments and a shrub in its
    // lee. Keep both the race and the entrance court open.
    for j in 0..14 {
        let u = width * ((j as f32 + 0.392) / 7. - 1.);
        let at = p + side * u;
        if (n == Z
            && (at.x.abs() < 5.3
                || (9.82..24.685).contains(&at.x)
                || (30.363..40.94).contains(&at.x)))
            || (n == -Z && (26.153..47.65).contains(&at.x))
        {
            continue;
        }
        let k = seed + j * 73;
        let shape = terrain::noise(at * 0.143 + Y * 1.23);
        let q = at + n * rng.range(0.112, 1.005);
        if shape > 0.117 {
            let h = rng.range(3.227, 5.263);
            let w = rng.range(2.295, 3.994);
            let d = n.abs() * rng.range(1.68, 2.854);
            terrain::rock(b, q - Y * 0.432, d + Y * h + side.abs() * w, k);
            terrain::bush(b, q + Y * h * 0.732, w * 0.638, rng.unit() * 0.38, k as u32);
            let base = q + side * 1.483 + n * 1.465;
            terrain::rock(b, base - Y * 0.16, vec3(1.861, 1.55, 1.417), k + 531);
            flowers(b, base + n * 1.413, 1.121, IRIS, (k + 77) as u32);
        } else {
            let a = q.with_y(3.221) + n * 0.092;
            if j % 2 == 1 {
                terrain::hanging_vines(
                    b,
                    a - side * 2.731,
                    a + side * 2.219,
                    n,
                    2.937,
                    (k + 14) as u32,
                );
            }
            for i in 0..3 {
                let v = q + side * (i as f32 - 1.) * rng.range(1.1, 2.261) + n * 0.81;
                terrain::bush(
                    b,
                    v,
                    rng.range(1.076, 2.134),
                    rng.unit() * 0.517,
                    k as u32 + i,
                );
                if i == 1 && j % 3 != 0 {
                    spire(
                        b,
                        v,
                        rng.range(5.331, 9.814),
                        rng.range(0.971, 1.537),
                        k + 127,
                        true,
                    );
                }
            }
            flowers(
                b,
                q + n * 2.357,
                1.17,
                if j % 2 == 1 { BERRY } else { CREAM },
                (k + 19) as u32,
            );
        }
    }
}

fn ridge(b: &mut Builder, p: Vec3, n: Vec3, w: f32, k: i32) {
    let d = Y.cross(n);
    let wave = |x: f32| noise(p * 0.085 + d * x * 0.064);
    // A sheer limestone band rises behind the orchard wall. The land
    // above the band is only visible from the route. The wall itself can
    // be reached from the rocks, so the reverse bank must be solid too.
    let crest = |u: f32| {
        let x = w * (u * 2. - 1.);
        let f = p + d * x;
        let upper = (f.z > 30. && f.x > 24.) || (f.x < -39. && f.z.abs() < 21.8);
        let tall = if upper { 12.893 } else { 9.147 };
        let rim = tall + 1.682 * wave(x) + 1.078 * noise(f * 0.385) + 0.394 * (x * 4.6).sin();
        f - n * (0.538 + 0.523 * noise(f * 0.461)) + Y * rim
    };
    let face = |u: f32, v: f32| {
        let rim = crest(u);
        let base = p + d * (w * (u * 2. - 1.)) - n * 0.286 + Y * 2.399;
        let q = base.lerp(rim, v);
        q + n * (0.741 * noise(q * 0.449) + 0.096 * (v * 19.).cos()) * (PI * v).sin()
    };
    let mut bank = Buf {
        uv_scale: 7.274,
        ..Default::default()
    };
    bank.surface(105, 10, face);
    for v in &mut bank.verts {
        let q = Vec3::from(v.pos);
        let a = (0.47 + 0.641 * noise(q * 0.238) + 0.173 * noise(q * 1.12)).clamp(0., 1.);
        let c = vec3(0.449, 0.512, 0.618).lerp(vec3(0.937, 0.851, 0.698), a);
        let moss = (v.normal[1] + 0.052 * (q.y - 5.)).clamp(0., 0.84);
        v.color = super::super::shapes::rgba(c.lerp(vec3(0.498, 0.633, 0.408), moss), 0.);
    }
    cast(b, Mat::Rock, p, &bank);
    for j in 0..19 {
        let u = (j as f32 + 0.513) / 19.;
        let top = crest(u);
        let seed = k + 971 * j;
        if j % 3 != 1 {
            terrain::hanging_vines(
                b,
                top - d * 2.918 + n * 0.133,
                top + d * 2.774 + n * 0.161,
                n,
                4.35,
                seed as u32,
            );
        }
        terrain::bush(
            b,
            top - Y * 1.648 + n * 0.371,
            1.63 + hash(seed, 12, 19) * 1.964,
            hash(seed, 11, 7) * 0.597,
            seed as u32,
        );
    }
    b.area = Area::Vista;
    let point = |u: f32, v: f32| {
        let x = w * (u * 2. - 1.);
        let at = crest(u) - n * (v * 23.477);
        let shelf = (v * 2.36).min(1.);
        let rise = 2.78 + 2.861 * wave(x);
        let alt = 1.193 * noise(at * 0.129);
        at + Y * (shelf * (rise + v * 2.416 + alt) - 0.16)
    };
    let mut g = Buf {
        uv_scale: 8.087,
        ..Default::default()
    };
    g.surface(105, 12, point);
    for v in &mut g.verts {
        let q = Vec3::from(v.pos);
        let shade = vec3(0.266, 0.514, 0.392)
            .lerp(vec3(0.872, 0.926, 0.575), 0.47 + 0.41 * noise(q * 0.133));
        v.color = super::super::shapes::rgba(shade, 0.);
    }
    b.buf(Mat::Ground, p).append(&g, Mat4::IDENTITY);
    for i in 0..34 {
        let s = k + 133 * i;
        let base = point((i as f32 + 0.651) / 34., 0.086 + hash(s, 19, 27) * 0.79);
        let h = 2.743 + hash(s, 31, 16) * 7.186;
        if i % 5 == 0 {
            terrain::far_tree(
                b,
                base - Y,
                h * 0.681,
                2.89 + 1.716 * hash(s, 15, 6),
                hash(s, 61, 3) * 0.5,
                0.064,
                s as u32,
            )
        } else {
            spire(
                b,
                base - Y * 1.407,
                h,
                0.892 + hash(s, 98, 71) * 1.539,
                s,
                false,
            )
        }
    }
}

pub(super) fn horizon(b: &mut Builder) {
    for (p, n, w, k) in [
        (vec3(0., 0., -35.981), Z, 44.7, 177),
        (vec3(0., 0., 40.999), -Z, 46.5, 565),
        (vec3(-45.015, 0., 1.2), X, 36., 1145),
        (vec3(50.969, 0., 2.), -X, 35., 1981),
    ] {
        b.area = Area::Highlands;
        retaining_wall(b, p, n, w, k);
        ridge(b, p, n, w + 9., k + 191);
    }
    b.area = Area::Highlands;
}
