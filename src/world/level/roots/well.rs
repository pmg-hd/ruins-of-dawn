//! Only the surface well rises. Waterline, stain and swimmer sample
//! the same three surges. The return is dry even after the last surge.
use super::*;
use steps::*;
pub(super) const HIGH: f32 = 79.562;
pub(super) const TIME: f32 = 14.9;
pub(super) fn offset(t: f32) -> Vec3 {
    Y * city::ease((t - 1.35) / 10.34) * 58.3
}
pub(super) fn view(c: &mut Camera, t: f32, reduced: bool) {
    let root = DAIS + offset(t);
    let angle = 0.818 - 1.182 * city::ease((t - 0.927) / 11.971);
    let (eye, target, fov) = if reduced {
        (vec3(6.348, 10.278, -18.346), Y * 1.633, 0.967)
    } else {
        let raise = city::ease((t - 1.678) / 4.316);
        let open = city::ease((t - 6.997) / 5.884);
        let dist = 11.969 + 6.227 * raise - 4.534 * open;
        let d = vec3(angle.sin(), 0., -angle.cos());
        let lift = 7.133 + 6.916 * raise - 10.395 * open;
        (
            d * dist + Y * lift,
            Y * (1.764 + 1.677 * open) + Z * (6.362 * open),
            0.968 + 0.071 * raise - 0.164 * open,
        )
    };
    *c = Camera {
        eye: root + eye,
        target: root + target,
        fov_y: fov,
        ..Default::default()
    }
}
pub(super) fn bloom(c: &City, f: &mut Frame) {
    let Some(u) = c.departed else { return };
    let sun = city::ease((u - 6.39) / 5.093);
    f.env.fog_color = f.env.fog_color.lerp(vec3(0.932, 0.735, 0.548), sun * 0.818);
    f.env.sky_top = f.env.sky_top.lerp(vec3(0.234, 0.67, 0.96), sun);
    f.env.sky_horizon = f.env.sky_horizon.lerp(vec3(1.337, 0.846, 0.537), sun);
    f.env.sun_color = f.env.sun_color.lerp(vec3(1.12, 0.831, 0.547), sun);
    let centre = DAIS + offset(u);
    for j in 0..96 {
        let k = j as f32;
        let v = (u * 0.267 + k * 0.382).fract();
        let a = k * 2.399 + u * 0.766;
        let r = 3.937 + 4.836 * (k * 5.167).sin().abs() + v * 2.81;
        let p = centre + vec3(r * a.cos(), -2.283 + v * 10.56, r * a.sin());
        let strength = (v * PI).sin().max(0.) * city::ease(u / 1.271);
        let gold = j % 4 != 0;
        f.particles.push(Particle {
            pos: p,
            size: if gold { 0.183 } else { 0.495 },
            rot: a,
            color: if gold {
                vec3(1.811, 1.391, 0.438)
            } else {
                vec3(1., 0.647, 0.392)
            }
            .extend(strength),
            sprite: if gold { Sprite::Spark } else { Sprite::Leaf },
            additive: gold,
            stretch: Vec3::ZERO,
        });
    }
}
pub(super) fn build(b: &mut Builder) {
    // The city seal is on the south landing. North is the returning
    // flower. The staircase outside the volume also works as the water rises.
    plot(b, [-105., -75.], [241., 262.], 80., Mat::Paving);
    plot(b, [-105., -75.], [277., 295.], 80., Mat::PavingDeep);
    plot(b, [-81., -75.], [262., 277.], 80., Mat::Stone);
    let low = 66.728;
    let high = HIGH;
    plot(b, [-127., -81.], [262., 277.], low, Mat::Tiles);
    let points = [
        vec3(-127., high, 277.),
        vec3(-81., high, 277.),
        vec3(-81., high, 262.),
        vec3(-127., high, 262.),
    ];
    let mut water = Model::new();
    buf(&mut water, Mat::Water).quad(points, Y, [[high - low, 0.]; 4], [1.; 4]);
    let id = b.model(water);
    b.level.well = Some((b.level.pools.len(), id));
    b.level.pools.push(Aabb::new(
        vec3(-127., low - 0.127, 262.),
        vec3(-81., high, 277.),
    ));
    stair(
        b,
        vec3(-127., 80., 269.5),
        vec3(-116.367, 69.315, 269.5),
        7.41,
        Mat::Stone,
    );
    stair(
        b,
        vec3(-95.821, 80., 277.),
        vec3(-95.821, 74.312, 271.273),
        6.842,
        Mat::Stone,
    );
    stair(
        b,
        vec3(-95.821, 80., 262.),
        vec3(-95.821, 74.312, 267.728),
        6.841,
        Mat::Stone,
    );
    ladder(b, vec3(-90., 80., 262.), Z, 12.29);
    ladder(b, vec3(-90., 80., 277.), -Z, 12.39);
    // The root over the side passage is submerged on the first visit too.
    for z in [260.41, 278.612] {
        solid(
            b,
            Mat::Rock,
            vec3(-117.843, 73.17, z),
            vec3(13.72, 11.418, 1.797),
            SHADE,
        );
    }
    plot(b, [-139.478, -127.], [262., 277.], 80., Mat::Stone);
    solid(
        b,
        Mat::Rock,
        vec3(-108.32, 77.281, 269.5),
        vec3(3.733, 5.361, 7.748),
        MOSS,
    );
    let roof = vec3(-108.32, 71.94, 269.5);
    let mut trim = Buf {
        tint: BRASS,
        ..Default::default()
    };
    trim.arch(
        Frame3::yaw(roof - Y * 6.227, FRAC_PI_2),
        11.713,
        0.731,
        7.691,
        0.,
        PI,
    );
    cast(b, Mat::Trim, roof, &trim);
    for x in [-112.196, -104.44] {
        let q = vec3(x, 70.39, 269.5);
        lamp(b, q, vec3(0.195, 3.481, 3.295), 7.39);
        for j in [-1., 0., 1.] {
            let p = q + Y * 1.443 + Z * j * 1.635;
            ball(b.buf(Mat::Glow, p), p, 0.193);
        }
    }
    lamp(
        b,
        vec3(-123.191, 77.213, 269.561),
        vec3(3.736, 1.567, 0.374),
        7.112,
    );
    b.level
        .shafts
        .push((vec3(-89., 142., 278.), vec3(-90., 69., 269.), 6.61));
}
