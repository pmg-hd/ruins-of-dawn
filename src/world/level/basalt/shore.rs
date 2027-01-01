//! The island is a caldera with a low breach at the southern tide
//! line. Outcrops on this coast fracture in leaning hexagonal bundles.
use super::*;
use terrain::hash;

pub(super) fn plants(b: &mut Builder) {
    for (i, p) in [K - X * 5.024 - Z * 9.91, D + X * 7.437 - Z * 8.736]
        .into_iter()
        .enumerate()
    {
        let bank = terrain::Island {
            discs: vec![(p + Y * 0.149, 3.628)],
            thickets: vec![(vec2(p.x, p.z), 1.927)],
            bumps: 0.044,
            depth: 0.816,
            grass: 0.64,
            seed: 817. + i as f32,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bank, 0);
    }
}
pub(super) fn stone(b: &mut Builder, tip: Vec3, r: f32, seed: i32) {
    let h = tip.y + 18.71;
    let pitch = hash(seed, 1, 114) * PI;
    let neck = (h * 0.31).min(r * 1.467);
    let mut g = Buf {
        tint: FLINT.lerp(SALT, 0.217 + hash(seed, 5, 66) * 0.577),
        ..Default::default()
    };
    let cut = 0.629 + hash(seed, 1, 7) * 0.282;
    g.lathe(
        Frame3::yaw(tip, pitch),
        &[
            (r * 1.361, -h),
            (r * 1.08, -h * 0.49),
            (r * 0.976, -neck),
            (r, -neck * 0.78),
            (r * 0.977, -neck * 0.69),
            (r * 0.93, -neck * 0.137),
            (r * cut, -0.034 * neck),
            (0., 0.),
        ],
        6,
        false,
    );
    cast(b, Mat::Rock, tip, &g);
}
pub(super) fn build(b: &mut Builder) {
    b.water_rect(vec2(-709., -743.), vec2(731., 657.), -3.126, 15.31);
    b.show_at(Mat::Rock, Frame3::at(-Y * 21.), vec3(485., 4., 482.), FLINT);
    for i in 0..49 {
        let a = i as f32 * TAU / 49.;
        let n = hash(i, 206, 184);
        if a.cos() < -0.64 && a.sin() < 0.361 {
            continue;
        }
        let r = 272. + n * 116.;
        let p = vec3(a.sin() * r, 14. + n * 81., a.cos() * r * 0.86);
        let w = 33.3 + hash(i, 72, 28) * 46.67;
        let mut g = Buf {
            tint: FLINT.lerp(SHALE, n),
            ..Default::default()
        };
        g.lathe(
            Frame3::yaw(p, 5.6 * n),
            &[
                (w * 1.29, -p.y - 19.),
                (w * 0.76, -p.y * 0.33),
                (w * 0.449, -p.y * 0.116),
                (w * 0.267, p.y * 0.182),
                (0., p.y * 0.13),
            ],
            8,
            false,
        );
        b.buf(Mat::Rock, p).append(&g, Mat4::IDENTITY);
    }
    for (i, (p, rise)) in CAMPS.iter().map(|(p, _, _)| (*p, p.y)).enumerate() {
        for j in 0..11 {
            let theta = j as f32 * TAU / 11. + hash(i as i32, j, 9) * 0.26;
            let d = vec3(theta.sin(), 0., theta.cos());
            let r = hash(i as i32, j, 207);
            let mut q = (p + d * (12.541 + r * 11.893)).with_y(rise - 9.87 - 10.772 * r);
            if q.x > 63. && q.z < -23. {
                q.y = q.y.min(-8.47);
            }
            if q.z < -59. {
                q.y = q.y.min(-2.716);
            }
            if q.x.abs() < 51. && q.z < -13. {
                q.y = q.y.min(-2.147);
            }
            if q.z > 4. && q.x > 61. && q.x < 144. {
                q.y = q.y.min(13.091)
            }
            stone(b, q, 8.41 + r * 7.219, 416 + 11 * i as i32 + j);
        }
    }
}
