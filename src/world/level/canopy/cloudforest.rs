//! A deep horseshoe of limestone with a river below and a second
//! tree line up the slopes. The cables stay in the gap in the crowns.
use super::*;
use terrain::{fbm, hash, smooth};

const MID: Vec3 = vec3(17., 0., 59.);
// Limit crown radius by the space actually left beside the trail.
fn crown_room(p: Vec3, r: f32) -> f32 {
    let mut limit = r;
    for (start, end) in [
        (A, B),
        (B, J),
        (J, L),
        (K, D),
        (D, M),
        (C, forest::MILL_SUN),
        (D, grotto::INTAKE),
        (vec3(95., 10., 84.), vec3(60., 20., 90.)),
        (vec3(84., 5., 60.), vec3(84., 9., 95.)),
        (L, M),
        (B, O),
        (O, G),
        (O - X * 2.84 - Z * 11.32, G - Z * 11.26),
        (O + Z * 7.15, G + Z * 7.17),
        (G, staves::PLUG),
        (H, G),
        (E, forest::VIOLET_SUN),
        (H, E),
    ] {
        let v = (end - start).with_y(0.);
        let u = (p - start).dot(v) / v.length_squared();
        let closest = start + v * u.clamp(0., 1.);
        let d = (p - closest).with_y(0.).length();
        limit = limit.min((d - 10.2) * 0.44);
    }
    limit.max(0.)
}
fn edge(a: f32) -> Vec3 {
    vec3(116. * a.sin(), 0., 148. * a.cos())
}
fn ridge(a: f32, u: f32) -> Vec3 {
    let q = MID + edge(a) * u;
    let f = fbm(q * 0.016);
    let spurs = fbm(q * 0.052 + Y * 31.);
    let foothills = smooth(0.91, 1.24, u + f * 0.13);
    let peaks = smooth(1.22, 1.78, u);
    let h =
        -22. + foothills * (69. + f * 49. + spurs * 26.) + peaks * (42. + f * 88. + spurs * 28.);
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
    // Giant tree ferns grow up from the flooded valley. An uneven
    // crown line opens windows across to the mill and the orchid house.
    for i in 0..68 {
        let a = i as f32 * 2.39996;
        let h = hash(i, 380, 18);
        let p = MID + edge(a) * (0.83 + 0.24 * hash(i, 31, 229));
        if (p.x.abs() < 24. && p.z < -28.) || (p - A.with_y(0.)).length() < 28. {
            continue;
        }
        if p.x > 58. && p.x < 123. && (p.z - 50.).abs() < 25. {
            continue;
        }
        if p.x < -49. && p.x > -84. && (p.z - 45.).abs() < 16. {
            continue;
        }
        if p.x > 31. && p.x < 75. && p.z > 141. && p.z < 190. {
            continue;
        }
        let r = crown_room(p, 7. + hash(i, 33, 1) * 12.);
        if r < 3.3 {
            continue;
        }
        let height = 30. + h * 50.;
        terrain::far_tree(
            b,
            p.with_y(-16.),
            height,
            r,
            0.06 + 0.41 * h,
            0.16,
            3131 + i as u32,
        );
        if i % 3 == 0 {
            let size = vec3(r * 0.85, 18. + h * 24., r * 1.22);
            let rock = terrain::boulder(p - Y * 5., size, 3131 + i);
            b.buf(Mat::Rock, p).append(&rock, Mat4::IDENTITY);
        }
    }
    for (i, (x, z, h, r)) in [
        (-32., -37., 52., 10.),
        (26., -44., 51., 10.),
        (-36., -25., 53., 7.),
        (47., -24., 63., 15.),
        (34., 28., 17., 8.),
        (-31., 31., 18., 10.),
        (-7., 38., 14., 7.),
        (-24., 64., 32., 12.),
        (-77., 19., 51., 10.),
        (-65., 64., 35., 11.),
        (-77., 100., 68., 14.),
        (-31., 91., 15., 10.),
        (74., 12., 50., 22.),
        (73., 82., 53., 8.),
        (72., 128., 65., 12.),
        (-40., 142., 58., 14.),
        (29., 130., 26., 14.),
        (12., 171., 61., 15.),
        (77., 160., 60., 17.),
        (27., 179., 66., 12.),
        (14., 62., 27., 6.),
        (-11., 69., 24., 9.),
        (38., 61., 43., 10.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, -17., z);
        let r = crown_room(p, r);
        if r < 2.1 {
            continue;
        }
        terrain::far_tree(
            b,
            p,
            h,
            r,
            0.42 * hash(i as i32, 6, 4),
            0.26,
            9458 + i as u32,
        );
        if z < 0. {
            continue;
        }
        let q = p + vec3(r * 0.37, 0., r * 0.48);
        terrain::far_tree(b, q, h * 0.79, r * 0.75, 0.09, 0.14, 7458 + i as u32);
    }
    b.water_rect(vec2(-246., -241.), vec2(261., 412.), -14., 4.);
    b.area = old;
}
