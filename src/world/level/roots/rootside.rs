//! A drawbridge passes through an old strangler fig at the root gate.
use super::*;
use steps::*;

pub(super) fn build(b: &mut Builder) {
    let a = vec3(0., 32., 80.);
    let c = vec3(0., 32., 90.);
    // The rollers beneath the middle section carry its weight.
    let mut bridge = Model::new();
    let half = vec3(3.796, 0.471, 5.);
    box_at(&mut bridge, Mat::Wood, Vec3::ZERO, half, LIME);
    for s in [-1., 1.] {
        let p = X * 3.673 * s;
        box_at(&mut bridge, Mat::Trim, p, vec3(0.185, 0.534, 4.952), MOSS);
        let mut g = Buf {
            tint: SHADE,
            ..Default::default()
        };
        let q = (a + c) * 0.5 + X * 3.452 * s - Y * 5.749;
        g.tube(
            &[
                q.with_y(-30.52) + X * 8.344 * s,
                q - Y * 10.362 + X * 3.673 * s,
                q - Y * 1.243,
                q + Z * 5.773,
            ],
            2.854,
            1.065,
            9,
        );
        cast(b, Mat::Wood, q, &g);
        for v in [-4.161, 4.233] {
            let m = q + Z * v + Y * 3.927;
            tube(b, m - Y * 4.958, m - Y * 0.387, 0.419, Mat::Trim, MOSS);
            tube(b, m - X * 0.67, m + X * 0.68, 0.938, Mat::Trim, INK);
        }
    }
    heights::moving(
        b,
        bridge,
        a - Z * 5. - Y * half.y,
        half,
        Quat::IDENTITY,
        Z * 10.,
        Vine,
    );
    b.leg(Move::Walk, a + Z * 0.151, c - Z * 0.15);
    // The two rings cross a living branch, with enough room to stop.
    plot(b, [-5.116, 8.], [90., 99.94], 32., Mat::Wood);
    flight(b, vec3(8., 32., 95.), vec3(32., 44., 95.), 7.421);
    plot(b, [32., 60.845], [90.69, 100.412], 44., Mat::Stone);
    lane(
        b,
        vec3(56., 44., 100.412),
        vec3(56., 44., 112.),
        7.187,
        Mat::Wood,
    );
    jump(b, vec3(56., 44., 112.), Z, 5.82);
    plot(b, [51.74, 60.125], [115.18, 137.9], 44., Mat::Wood);
    lane(
        b,
        vec3(51.74, 44., 132.),
        vec3(48., 44., 132.),
        7.429,
        Mat::Wood,
    );
    swing(b, vec3(43., 44., 132.), -X);
    lane(
        b,
        vec3(38., 44., 132.),
        vec3(28., 44., 132.),
        9.728,
        Mat::Wood,
    );
    swing(b, vec3(23., 44., 132.), -X);
    plot(b, [-34.15, -17.], [118., 136.371], 44., Mat::Stone);
    plot(b, [-17., 18.], [118., 151.], 44., Mat::PavingDeep);
    // The orchard's stone crosses the outer court only after it seats.
    lane(
        b,
        vec3(10.5, 44., 151.),
        vec3(10.5, 44., 167.),
        9.617,
        Mat::Paving,
    );
    arch(b, vec3(10.5, 44., 158.), Z, GardenRoot, MOSS);
    flight(b, vec3(10.5, 44., 167.), vec3(10.5, 48., 180.), 8.173);
}
