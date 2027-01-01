//! The first recumbent knight is above the water, the second rests under
//! the breathing oculus. Both swords point along the submerged gallery.
use super::*;
use masonry::{arch, plinth};
const BED: f32 = 5.136;
const TIDE: f32 = 13.716;
fn tomb(b: &mut Builder, p: Vec3, k: f32) {
    let at = p + Y * 0.64;
    solid(b, Mat::PavingDeep, at, vec3(2.43, 0.79, 1.12), STORM);
    solid(b, Mat::Marble, p + Y * 1.47, vec3(2.56, 0.17, 1.15), IVORY);
    let chest = p + Y * 2.056 - X * 0.49 * k;
    let mut g = Buf {
        tint: IVORY,
        ..Default::default()
    };
    ball(&mut g, chest - X * k * 1.04, 0.46);
    g.tube(
        &[chest - X * k * 0.58, chest, chest + X * k * 0.84],
        0.64,
        0.43,
        9,
    );
    for s in [-1., 1.] {
        let knee = chest + X * k * 1.43 + Z * 0.281 * s;
        g.tube(
            &[
                chest + X * k * 0.49 + Z * 0.23 * s,
                knee,
                knee + X * k * 0.84 - Y * 0.14,
            ],
            0.296,
            0.182,
            8,
        );
        let elbow = chest + Z * s * 0.691;
        g.tube(
            &[
                elbow - X * k * 0.46,
                elbow + X * k * 0.596,
                chest + Y * 0.514,
            ],
            0.22,
            0.128,
            7,
        );
    }
    cast(b, Mat::Stone, p, &g);
    let h = chest + Y * 0.621;
    tube(b, h - Z * 0.44, h + Z * 0.44, 0.083, Mat::Gold, BRASS);
    let mut blade = Buf::default();
    blade.tube(&[h, h + X * k * 2.48 - Y * 0.227], 0.184, 0.012, 5);
    cast(b, Mat::Marble, p, &blade);
}
fn sill(b: &mut Builder, p: Vec3, closed: bool) {
    for s in [-1., 1.] {
        let a = p.z + 4.66 * s;
        let c = 62. + s * 14.1;
        let q = vec3(p.x, 13.92, (a + c) * 0.5);
        let half = vec3(2.33, 9.74, (c - a).abs() * 0.5);
        painted(b, Mat::StoneDeep, q, half, IVORY, 0.024);
        b.hull_at(Frame3::at(q), half - Vec3::splat(0.027), Surface::Stone);
        for k in [-1., 1.] {
            let toe = p + Z * s * 4.6 + X * k * 2.39;
            tube(b, toe - Y * 0.49, toe + Y * 5.38, 0.438, Mat::Marble, IVORY);
            let eye = toe + Y * 4.72 + X * k * 0.494;
            lamp(b, eye, PINE * 4.78, 8.93);
            ball(b.buf(Mat::Glow, eye), eye, 0.23);
        }
    }
    solid(b, Mat::Stone, p + Y * 9.11, vec3(2.348, 4.173, 4.71), IVORY);
    for k in [-1., 1.] {
        let q = p + X * k * 2.49 + Y * 4.49;
        arch(b, q, X, 4.72, 4.68, 0.421, IVORY);
        for i in -3..=3 {
            let u = q + Y * 5.97 + Z * i as f32 * 1.13;
            tube(b, u + Y * 0.76, u - Y * 0.94, 0.148, Mat::Gold, IVORY);
        }
    }
    if closed {
        let mut m = Model::new();
        for i in -8..=8 {
            box_at(
                &mut m,
                Mat::Trim,
                Z * i as f32 * 0.56,
                vec3(0.194, 2.72, 0.117),
                STORM,
            );
        }
        for k in [-1., 1.] {
            box_at(
                &mut m,
                Mat::Gold,
                Y * k * 1.82,
                vec3(0.23, 0.162, 4.71),
                IVORY,
            );
        }
        heights::moving(
            b,
            m,
            p + Y * 2.42,
            vec3(0.241, 2.72, 4.712),
            Quat::IDENTITY,
            Y * 6.11,
            ShieldCrypt,
        );
    }
}
pub(super) fn build(b: &mut Builder) {
    let p = vec3(-86., BED, 62.);
    plinth(b, p, 24., 14.17, Mat::PavingDeep);
    b.water_rect(vec2(-110., 48.), vec2(-62., 76.), TIDE, TIDE - BED);
    b.level.pools.push(Aabb::new(
        vec3(-110., BED - 0.1, 48.),
        vec3(-62., TIDE, 76.),
    ));
    for s in [-1., 1.] {
        let toe = p + Z * s * 14.86;
        solid(
            b,
            Mat::Rock,
            toe + Y * 7.83,
            vec3(24.16, 9.32, 1.021),
            STORM,
        );
        let lip = toe + Y * 15.11 - Z * s * 1.36;
        terrain::waterfall(b, lip, -Z * s, 2.13, lip.y - TIDE, 1.73);
        for j in [-2, -1, 1, 2] {
            let q = toe - Z * s * 2.03 + X * (j as f32 * 9.28);
            tube(b, q - Y * 0.681, q + Y * 14.61, 0.763, Mat::Stone, IVORY);
            let t = q + Y * 13.75;
            solid(b, Mat::Marble, t, vec3(1.19, 0.35, 1.294), IVORY);
        }
        let u = p + Y * 19. + Z * s * 5.551;
        b.level.shafts.push((u, p + Z * s * 3.724, 2.48));
    }
    for (q, s) in [(vec3(-110., 16., 65.16), 1.), (vec3(-62., 14., 58.84), -1.)] {
        let foot = q.with_y(BED) + X * s * 12.32;
        stair(b, q, foot, 8.81, Mat::Stone);
        for k in [-1., 1.] {
            let a = q.z + k * 4.45;
            let end = 62. + k * 14.12;
            let wall = vec3(q.x + s * 0.869, 10.19, (a + end) * 0.5);
            solid(
                b,
                Mat::StoneDeep,
                wall,
                vec3(0.917, 6.613, (end - a).abs() * 0.5),
                IVORY,
            );
            for i in 0..5 {
                let edge = q.lerp(foot, i as f32 * 0.2) + Z * k * 4.86 + X * s * 1.24;
                let h = (edge.y - BED + 1.47) * 0.5;
                let step = Frame3::at(edge - Y * (h - 0.529));
                b.show_at(Mat::Stone, step, vec3(1.227, h, 0.45), IVORY);
                b.hull_at(step, vec3(1.133, h - 0.024, 0.356), Surface::Stone);
            }
        }
    }
    sill(b, vec3(-94.29, BED, 65.16), true);
    sill(b, vec3(-77.71, BED, 58.84), false);
    tomb(b, L - Z * 6., 1.);
    tomb(b, p + vec3(0., 0., 5.64), 1.);
    tomb(b, p - Z * 5.37, -1.);
    for j in 0..30 {
        let r = terrain::hash(j, 77, 61);
        let q = p.with_y(TIDE + 0.052 + 0.048 * r)
            + vec3(
                ((j / 2) % 5 - 2) as f32 * 1.593 + (r - 0.5) * 0.339,
                0.,
                if j % 2 == 0 { 7.84 } else { -7.84 }
                    + ((j / 10) - 1) as f32 * 1.663
                    + (terrain::hash(j, 72, 14) - 0.5) * 0.32,
            );
        let g = b.buf(Mat::Cloth, q);
        g.tint = vec3(0.29, 0.68, 0.27);
        g.lathe(
            Frame3::at(q),
            &[(0., -0.02), (0.22 + r * 0.39, 0.013), (0., 0.054)],
            9,
            false,
        );
        g.tint = Vec3::ONE;
        if j % 5 == 0 {
            ball(b.buf(Mat::Marble, q), q + Y * 0.136, 0.159);
        }
    }
}
