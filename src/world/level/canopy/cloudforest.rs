//! A deep horseshoe of limestone with a river below and a second
//! tree line up the slopes. The cables stay in the gap in the crowns.
use super::*;
use terrain::{fbm, hash, smooth};

const MID: Vec3 = vec3(15., 0., 66.);
fn edge(a: f32) -> Vec3 {
    vec3(208. * a.sin(), 0., 318. * a.cos())
}
fn ridge(a: f32, u: f32) -> Vec3 {
    let q = MID + edge(a) * u;
    let f = fbm(q * 0.016);
    let spurs = fbm(q * 0.052 + Y * 31.);
    let foothills = smooth(0.91, 1.24, u + f * 0.13);
    let peaks = smooth(1.22, 1.78, u);
    let h =
        4. + foothills * (69. + f * 49. + spurs * 26.) + peaks * (42. + f * 88. + spurs * 28.);
    q.with_y(h)
}
pub(super) fn build(b: &mut Builder) {
    let old = b.area;
    b.area = Area::Vista;
    for i in 0..46 {
        let a0 = TAU * i as f32 / 46.;
        let mut g = Buf {
            uv_scale: 13.4,
            ..Default::default()
        };
        g.surface(7, 28, |u, v| ridge(a0 + u * TAU / 46., 0.877 + 1.21 * v));
        for vert in &mut g.verts {
            let p = Vec3::from(vert.pos);
            let mut n = Vec3::from(vert.normal);
            if n.y < 0. {
                n = -n;
                vert.normal = n.to_array();
            }
            let l = fbm(p * 0.039);
            let moss = smooth(0.12, 0.71, n.y + l * 0.35);
            let color = vec3(0.42, 0.63, 0.68).lerp(vec3(0.36, 0.68, 0.32), moss)
                * (0.77 + 0.19 * (p.y * 0.53 + l * 7.).sin() + l * 0.3);
            for (v, c) in vert.color[..3].iter_mut().zip(color.to_array()) {
                *v = (255. * c) as u8;
            }
        }
        b.buf(Mat::Rock, ridge(a0, 1.19)).append(&g, Mat4::IDENTITY);
        for j in 0..4 {
            let t = a0 + hash(i, j, 21) * 0.134;
            let p = ridge(t, 1.03 + hash(i, j, 78) * 0.37);
            let w = 5. + hash(i, j, 37) * 11.;
            let h = 10. + hash(i, j, 11) * 19.;
            terrain::far_tree(
                b,
                p - Y * (h * 0.49),
                h,
                w,
                hash(i, j, 82) * 0.48,
                0.067,
                (34 * i + j + 1813) as u32,
            );
        }
    }
    b.area = old;
}
