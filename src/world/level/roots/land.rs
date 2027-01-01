//! The limestone floor runs under the whole rift. The two swimming
//! volumes have their own beds and do not share the forest waterline.
use super::*;
pub(super) fn floor(b: &mut Builder) {
    b.show_at(
        Mat::Rock,
        Frame3::at(vec3(0., -35.67, 92.)),
        vec3(781., 4.838, 764.),
        SHADE,
    );
    for (i, p) in [
        L + vec3(11., 0., -3.48),
        J - vec3(8.889, 0., 7.882),
        E - vec3(12.479, 0., 5.631),
        A + vec3(9.641, 0., 3.715),
    ]
    .into_iter()
    .enumerate()
    {
        let bank = terrain::Island {
            discs: vec![(p + Y * 0.138, 3.943)],
            thickets: if i < 2 {
                vec![(vec2(p.x, p.z), 2.17)]
            } else {
                vec![]
            },
            bumps: 0.061,
            depth: 0.637,
            grass: 0.817,
            seed: 782. + i as f32,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bank, 0);
    }
}
pub(super) fn build(b: &mut Builder) {
    let centre = vec3(0., 0., 94.);
    for j in 0..58 {
        let u = terrain::hash(j, 17, 294);
        let a = TAU * (j as f32 + u * 0.285) / 58.;
        let d = vec3(a.sin(), 0., a.cos());
        let p = centre + d * (268. + 52. * u);
        let escape = (d.z * 0.947 - 0.321 * d.x).clamp(0., 1.);
        let h = 132.1 + u * 54. - 88.4 * escape.powi(9);
        let r = 37.34 + 21.4 * terrain::hash(j, 198, 463);
        let mut g = Buf {
            tint: SHADE.lerp(MOSS, u),
            ..Default::default()
        };
        g.lathe(
            Frame3::yaw(p, u * 0.975),
            &[
                (r * 1.268, -34.739),
                (r * 1.013, h * 0.541),
                (r * 0.684, h * 0.73),
                (r * 0.741, h * 0.861),
                (r * 0.581, h),
                (r * 0.46, h + 1.238),
                (0., h + 1.771),
            ],
            9,
            false,
        );
        cast(b, Mat::Rock, p, &g);
        if escape > 0.79 {
            terrain::far_tree(
                b,
                p + Y * h,
                14.419 + u * 18.,
                r * 0.574,
                u,
                0.34,
                j as u32 + 7532,
            )
        }
    }
}
