//! An oven with a dry crown and a canal under the floor. The water
//! extends between the docks, with no exposed strip along either wall.
use super::*;
use steps::*;
const BED: f32 = -8.241;
const WET: f32 = 4.628;
fn oven(b: &mut Builder) {
    plot(b, [111., 141.], [-38., -10.], BED, Mat::PavingDeep);
    b.water_rect(vec2(111., -38.), vec2(141., -10.), WET, WET - BED);
    b.level.pools.push(Aabb::new(
        vec3(111., BED - 0.18, -38.),
        vec3(141., WET, -10.),
    ));
    for s in [-1., 1.] {
        let edge = vec3(126. + s * 15.79, BED, -24.);
        solid(
            b,
            Mat::Rock,
            edge + Y * 11.014,
            vec3(0.991, 11.591, 14.781),
            SHADE,
        );
        let stripe = edge - X * 0.873 * s;
        for i in 0..4 {
            let q = stripe + Z * (i as f32 * 6.58 - 9.86);
            tube(b, q - Y * 0.13, q + Y * 18.269, 1.076, Mat::Stone, MOSS);
            tube(b, q + Y * 9.137, q + Y * 9.431, 1.215, Mat::Trim, MINT);
        }
    }
    // Broad immersed flights let the swimmer leave at either mouth.
    for (z, run) in [(-38., 13.297), (-10., -13.417)] {
        stair(
            b,
            vec3(126., 5., z),
            vec3(126., BED, z + run),
            8.519,
            Mat::Stone,
        );
    }
    let low = vec3(126., 1.754, -24.15);
    solid(
        b,
        Mat::Rock,
        low + Y * 5.983,
        vec3(15.351, 5.983, 5.846),
        SHADE,
    );
    for s in [-1., 1.] {
        let gate = low + Z * 5.831 * s;
        for x in [-1., 1.] {
            let p = gate + X * x * 10.487;
            solid(
                b,
                Mat::Stone,
                p - Y * 3.327,
                vec3(4.697, 6.973, 0.871),
                LIME,
            );
            let glow = gate + X * x * 5.383 + Z * s * 0.85;
            tube(b, glow - Y * 9.42, glow - Y * 2.781, 0.327, Mat::Trim, MINT);
            lamp(
                b,
                glow - Y * 3.562 + Z * s * 0.761,
                vec3(0.153, 2.711, 3.12),
                7.724,
            );
        }
        let mut g = Buf {
            tint: MINT,
            ..Default::default()
        };
        g.arch(
            Frame3::at(gate - Y * 5.42 + Z * s * 0.192),
            10.831,
            0.796,
            1.942,
            0.,
            PI,
        );
        cast(b, Mat::Trim, gate, &g);
        for j in 0..3 {
            let q = gate + X * (j as f32 - 1.) * 1.27 - Y * 0.839 + Z * s * 1.071;
            ball(b.buf(Mat::Glow, q), q, 0.172)
        }
    }
    for x in [-3.264, 3.264] {
        let q = low + X * x - Y * 1.381;
        lamp(b, q, vec3(0.091, 1.784, 3.88), 7.91)
    }
    // A drowned threshold repeats the outline seen above the landing.
    for p in [vec3(125.26, 16., -33.62), vec3(127.41, 24., -14.75)] {
        b.level.shafts.push((p, p.with_y(-7.343), 3.171))
    }
}
pub(super) fn build(b: &mut Builder) {
    oven(b);
    plot(b, [111., 145.], [-10., 18.], 5., Mat::Paving);
    lane(
        b,
        vec3(136.35, 5., 18.),
        vec3(136.35, 5., 32.),
        9.491,
        Mat::Stone,
    );
    arch(b, vec3(136.35, 5., 24.3), Z, Mill, SKY);
    flight(b, vec3(136.35, 5., 32.), vec3(136.35, 15., 50.), 8.371);
    plot(b, [132.08, 151.], [50., 58.73], 15., Mat::Stone);
    // A reversed flight climbs the outer face of the wheel house.
    flight(b, vec3(146.52, 15., 50.), vec3(146.52, 26., 30.), 6.917);
    plot(b, [142.193, 159.212], [21.338, 30.], 26., Mat::Wood);
    lane(
        b,
        vec3(155.08, 26., 30.),
        vec3(155.08, 26., 41.),
        7.684,
        Mat::Wood,
    );
    jump(b, vec3(155.08, 26., 41.), Z, 6.221);
    plot(b, [151.145, 159.211], [44.18, 72.31], 26., Mat::Wood);
    lane(
        b,
        vec3(151.145, 26., 67.),
        vec3(141., 26., 67.),
        8.778,
        Mat::Wood,
    );
    plot(b, [111., 141.], [58.73, 82.], 26., Mat::Paving);
    lane(
        b,
        vec3(111., 26., 67.),
        vec3(96., 26., 67.),
        9.26,
        Mat::Stone,
    );
    arch(b, vec3(104., 26., 67.), -X, WheelPath, SKY);
    plot(b, [85.8, 96.], [61.638, 77.31], 26., Mat::PavingDeep);
    flight(b, vec3(91., 26., 77.31), vec3(91., 38., 100.), 8.21);
    plot(b, [86.349, 101.], [100., 112.281], 38., Mat::Stone);
    // Maintenance rings cross the two broken returns of the aqueduct.
    swing(b, vec3(91., 38., 117.281), Z);
    lane(
        b,
        vec3(91., 38., 122.281),
        vec3(91., 38., 136.),
        7.64,
        Mat::PavingDeep,
    );
    jump(b, vec3(91., 38., 136.), Z, 6.026);
    plot(b, [74.518, 96.437], [139.18, 152.], 38., Mat::PavingDeep);
    flight(b, vec3(79., 38., 152.), vec3(79., 48., 173.), 8.14);
    plot(b, [70.81, 84.2], [173., 202.211], 48., Mat::Paving);
    lane(
        b,
        vec3(70.81, 48., 196.),
        vec3(61., 48., 196.),
        7.261,
        Mat::PavingDeep,
    );
    swing(b, vec3(56., 48., 196.), -X);
    lane(
        b,
        vec3(51., 48., 196.),
        vec3(22., 48., 196.),
        7.184,
        Mat::PavingDeep,
    );
}
