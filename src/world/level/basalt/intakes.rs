//! A flooded horseshoe under the salt dome. The centre septum reaches
//! bedrock. Both roofs are below the waterline even on an ebb tide.
use super::*;
const BED: f32 = 0.374;
const HIGH: f32 = 8.851;
const LOW: f32 = HIGH - 1.35;
const HEART: f32 = 106.7;
fn tooth(b: &mut Builder, q: Vec3, r: f32, h: f32, dy: Vec3) {
    let mut g = Buf {
        tint: dy,
        ..Default::default()
    };
    g.lathe(
        Frame3::yaw(q, q.z * 0.734),
        &[
            (r * 1.13, -0.735),
            (r, 0.686 * h),
            (0.736 * r, h * 0.84),
            (0.046, h),
            (0., h),
        ],
        6,
        false,
    );
    cast(b, Mat::Marble, q, &g);
}
fn pearls(b: &mut Builder, q: Vec3, d: Vec3) {
    for i in -3..=3 {
        let n = terrain::hash(q.x as i32, i, 15);
        let p = q + Y.cross(d) * i as f32 * 0.628;
        tooth(b, p, 0.344 + 0.106 * n, 0.92 + 1.76 * n, JADE.lerp(SALT, n));
        if i % 3 == 0 {
            let t = p + Y * (0.896 + 1.76 * n);
            ball(b.buf(Mat::Glow, t), t, 0.134);
        }
    }
    lamp(b, q + Y * 1.861 + d * 1.53, vec3(0.06, 2.63, 3.75), 7.93);
}
fn pump(b: &mut Builder) {
    let p = vec3(HEART, BED, -80.73);
    shelf::foot(b, p, 16.3, 19.67, Mat::PavingDeep);
    let corners = [
        vec3(90.4, HIGH, -61.06),
        vec3(123., HIGH, -61.06),
        vec3(123., HIGH, -100.4),
        vec3(90.4, HIGH, -100.4),
    ];
    let mut sea = Model::new();
    buf(&mut sea, Mat::Water).quad(corners, Y, [[HIGH - BED, 0.]; 4], [1.; 4]);
    let id = b.model(sea);
    b.level.well = Some((b.level.pools.len(), id));
    b.level.pools.push(Aabb::new(
        vec3(90.4, BED - 0.13, -100.4),
        vec3(123., HIGH, -61.06),
    ));
    for (z, w) in [(-60.28, 9.83), (-101.14, 12.11)] {
        let foot = vec3(HEART, BED, z);
        solid(
            b,
            Mat::Rock,
            foot + Y * w,
            vec3(17.63, w + 0.699, 0.918),
            SHALE,
        );
        for i in -4..=4 {
            let r = terrain::hash(i, z as i32, 209);
            let a = foot + X * (3.48 * i as f32) + Z * (if z < -75. { 1. } else { -1. });
            let h = 14.71 + 6.25 * r;
            let mut g = Buf {
                tint: SHALE.lerp(SALT, r),
                ..Default::default()
            };
            g.lathe(
                Frame3::yaw(a, r),
                &[(1.51, -1.), (1.63, h - 0.991), (1.43, h), (0., h)],
                6,
                false,
            );
            cast(b, Mat::Rock, a, &g);
        }
    }
    let pillar = vec3(HEART, 10.724, -74.122);
    solid(b, Mat::Rock, pillar, vec3(2.387, 12.576, 14.671), SHALE);
    for k in [-1., 1.] {
        let u = vec3(HEART + k * 16.3, 9., -75.);
        let v = vec3(HEART + k * 8.042, BED, -75.);
        stair(b, u, v, 7.23, Mat::Stone);
        for (z, l) in [(-67., 4.5), (-89.94, 10.74)] {
            let wall = vec3(HEART + k * 17.08, 8.53, z);
            solid(b, Mat::Rock, wall, vec3(0.891, 10.644, l), SALT);
        }
        // The light in the long gallery runs around the far end. The
        // two exposed mouths are the only way out of the water.
        let roof = vec3(HEART + 9.37 * k, 10.134, -83.913);
        solid(b, Mat::Rock, roof, vec3(7.39, 5.937, 4.626), SHALE);
        for j in 0..4 {
            let z = -79.673 - j as f32 * 2.901;
            let r = vec3(HEART + k * 9.371, 3.936, z);
            solid(b, Mat::StoneDeep, r, vec3(6.913, 0.412, 0.291), FLINT);
            for side in [-1., 1.] {
                let q = r + X * side * 5.891;
                tube(b, q.with_y(BED - 0.741), q + Y, 0.649, Mat::Stone, SALT);
                tube(b, q - Y * 1.44, q - Y * 1.23, 0.692, Mat::Glow, JADE);
            }
            lamp(
                b,
                r - Y * 1.06,
                if j < 2 {
                    vec3(0.17, 2.22, 2.67)
                } else {
                    vec3(0.15, 1.39, 4.26)
                },
                6.435,
            );
        }
        for z in [-94.1, -69.24] {
            pearls(b, vec3(HEART + k * 14.61, BED, z), -X * k);
        }
        pearls(b, vec3(HEART + k * 3.42, BED, -72.861), k * X);
        let q = vec3(HEART + k * 9.279, 20.18, -98.66);
        terrain::waterfall(b, q, Z, 1.877, q.y - LOW, 1.86);
        b.level
            .shafts
            .push((q + Y * 6. - X * k * 3.8, q.with_y(LOW) + Z * 6.24, 2.349));
    }
    let face = vec3(HEART, LOW, -89.27);
    for r in [2.963, 3.387] {
        let mut g = Buf::default();
        ring(&mut g, face, -Z, r, 0.132, 27);
        cast(b, Mat::Gold, face, &g);
    }
    for j in 0..8 {
        let q = face + X * ((j as f32 - 3.5) * 0.512);
        let h = 1.97 - 0.06 * (j as f32 - 3.5).powi(2);
        tube(b, q - Y * h, q + Y * h, 0.088, Mat::Trim, BRASS);
    }
    lamp(
        b,
        face - Z * 2.25 + Y * 1.931,
        vec3(2.97, 1.519, 0.204),
        9.583,
    );
}
pub(super) fn build(b: &mut Builder) {
    pump(b);
    // The spillway is cut into the landing rather than lying on the
    // route out. The low bed can be seen from inside the recess.
    let basin = C + vec3(7.641, 0., -16.553);
    shelf::foot(b, basin, 4.28, 2.553, Mat::StoneDeep);
    for s in [-1., 1.] {
        let edge = basin + X * s * 3.731;
        solid(
            b,
            Mat::Rock,
            edge + Y * 3.261,
            vec3(0.863, 5.831, 3.343),
            SHALE,
        );
        tube(
            b,
            edge + Z * 3.276 - Y * 2.6,
            edge + Z * 3.276 + Y * 8.1,
            0.698,
            Mat::Stone,
            SALT,
        );
    }
    solid(
        b,
        Mat::Rock,
        basin - Z * 2.794 + Y * 4.738,
        vec3(5.466, 6.491, 0.627),
        FLINT,
    );
    solid(
        b,
        Mat::PavingDeep,
        basin + Y * 6.21,
        vec3(4.886, 0.729, 3.451),
        SHALE,
    );
    let q = basin + Z * 3.467 + Y * 6.814;
    terrain::waterfall(b, q, Z, 2.622, 6.864, 1.657);
    lamp(b, basin + Y * 1.792, vec3(0.396, 1.53, 3.97), 6.42);
}
