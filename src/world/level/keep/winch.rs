//! A two-way falconer's litter on the exposed side of the royal stair.
//! The drum on the high gate drives both chains above its bronze runners.
use super::*;
pub(super) fn build(b: &mut Builder) {
    let low = G + vec3(8., -0.28, 15.);
    let high = O + vec3(8., -0.28, -15.);
    let mut m = Model::new();
    let mut hull = Buf::default();
    let half = vec3(2.826, 0.28, 2.945);
    box_at(&mut m, Mat::Wood, Vec3::ZERO, half, IVORY);
    hull.bevel_box(Frame3::at(Vec3::ZERO), half - vec3(0.064, 0., 0.061), 0.);
    for r in [1.492, 1.74] {
        ring(part(&mut m, Mat::Gold, IVORY), Y * 0.264, Y, r, 0.052, 21);
    }
    for k in [-1., 1.] {
        let q = X * k * 2.59;
        let hand = q + Y * 1.402;
        box_at(&mut m, Mat::Trim, hand, vec3(0.122, 0.092, 2.738), BRASS);
        hull.bevel_box(Frame3::at(q + Y * 0.811), vec3(0.071, 0.597, 2.681), 0.);
        box_at(
            &mut m,
            Mat::Wood,
            q + Y * 0.629,
            vec3(0.124, 0.332, 2.673),
            STORM,
        );
        for j in -3..=3 {
            let d = q + Z * j as f32 * 0.623;
            part(&mut m, Mat::Wood, STORM).tube(&[d + Y * 0.17, d + Y * 1.37], 0.096, 0.077, 8);
        }
        for s in [-1., 1.] {
            let foot = q + Z * s * 2.672;
            let a = q + Y * 4.427;
            part(&mut m, Mat::Wood, INK).tube(&[foot, foot + Y * 3.859, a], 0.181, 0.193, 8);
            for h in [0.417, 1.319, 2.987, 3.143] {
                let p = foot + Y * h;
                part(&mut m, Mat::Gold, IVORY).tube(&[p, p + Y * 0.115], 0.187, 0.182, 8);
            }
            hull.bevel_box(Frame3::at(foot + Y * 1.984), vec3(0.104, 1.834, 0.104), 0.);
            let p = foot + Y * 2.72;
            ball(part(&mut m, Mat::Ember, IVORY), p, 0.186);
        }
        let p = q + Y * 4.794;
        ring(part(&mut m, Mat::Gold, IVORY), p, X, 0.491, 0.074, 16);
        part(&mut m, Mat::Trim, INK).tube(&[p - X * 0.073, p + X * 0.167], 0.432, 0.423, 12);
        let cable = q + Y * 5.322;
        for (u, v) in [(low, 1.), (high, -1.)] {
            let vertical = u + X * k * 3.46 - Z * v * 3.741;
            let beam = u + cable;
            tube(
                b,
                vertical - Y * 4.56,
                vertical + Y * 6.74,
                0.344,
                Mat::Wood,
                INK,
            );
            girder(
                b,
                vertical + Y * 2.361,
                beam,
                0.266,
                0.224,
                Mat::Wood,
                IVORY,
            );
            tube(
                b,
                beam - X * 0.581,
                beam + X * 0.613,
                0.707,
                Mat::Trim,
                BRASS,
            );
            girder(
                b,
                vertical + Y * 5.926,
                beam,
                0.166,
                0.153,
                Mat::Gold,
                IVORY,
            );
            livery::lantern(b, vertical + Y * 6.758, false);
        }
        tube(b, low + cable, high + cable, 0.087, Mat::Gold, IVORY);
    }
    box_at(&mut m, Mat::Wood, Y * 4.164, vec3(2.774, 0.127, 2.732), INK);
    hull.bevel_box(Frame3::at(Y * 4.164), vec3(2.594, 0.101, 2.575), 0.);
    for k in [-1., 1.] {
        let q = Z * 2.64 * k + Y * 4.576;
        part(&mut m, Mat::Wood, IVORY).tube(
            &[q - X * 2.61 - Y * 0.718, q, q + X * 2.61 - Y * 0.718],
            0.168,
            0.148,
            8,
        );
    }
    let col = b.mesh_hull(&hull, Surface::Wood);
    let model = b.model(m);
    b.level.movers.push(Mover {
        requires: Some(FalconPerch),
        model,
        col,
        a: low,
        b: high,
        period: 13.78,
        phase: 0.,
    });
}
