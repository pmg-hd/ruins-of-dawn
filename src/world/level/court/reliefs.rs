//! Three silhouettes tell the roof, the lower outlet and the upstream
//! mill apart. The two sluice signs run on the same latches as the dam.
use super::super::{
    build::{Conduit, Power},
    craft::fixtures::*,
    heights,
};
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const LAPIS: Vec3 = vec3(0.09, 0.218, 0.432);
const REED: Vec3 = vec3(0.12, 0.57, 0.53);
const IVORY: Vec3 = vec3(0.982, 0.861, 0.624);
const RUST: Vec3 = vec3(0.867, 0.324, 0.162);
const BRONZE: Vec3 = vec3(0.918, 0.682, 0.31);

// A convex piece of faience with a raised vein. Lay the base into
// the wall so she can brush against it from either side.
fn inlay(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3, radius: f32, color: Vec3) {
    let side = (c - a).normalize().cross(normal);
    let g = b.buf(Mat::Tiles, a);
    g.tint = color;
    g.surface(6, 10, |x, t| {
        let v = (x - 0.5) * PI;
        let size = (t * PI).sin() * radius;
        a.lerp(c, t) + side * (size * v.sin()) + normal * (size * v.cos() * 0.56)
    });
    g.tint = Vec3::ONE;
    let spine: Vec<_> = (0..=9)
        .map(|i| {
            let t = i as f32 / 9.;
            a.lerp(c, t) + normal * ((t * PI).sin() * radius * 0.56 + 0.008)
        })
        .collect();
    b.buf(Mat::Gold, a).tube(&spine, 0.019, 0.011, 6);
}

fn boss(b: &mut Builder, p: Vec3, n: Vec3, r: f32, tone: Vec3) {
    let f = Frame3 {
        at: p,
        rot: Quat::from_rotation_arc(Y, n),
    };
    let g = b.buf(Mat::Tiles, p);
    g.tint = tone;
    g.lathe(
        f,
        &[(r, -0.036), (r, 0.05), (r * 0.81, 0.102), (0., 0.146)],
        32,
        false,
    );
    g.tint = Vec3::ONE;
    ring(b.buf(Mat::Gold, p), p + n * 0.077, n, r * 0.984, 0.041, 32);
}

// The shell on the quay is repeated under the lintel. Its rim stays
// above the water, so it can still be read across a dark or opaque pool.
pub(in crate::world::level) fn shell(b: &mut Builder, wall: Vec3, radius: f32) {
    let n = -X;
    let hinge = wall + n * 0.049 - Y * radius * 0.534;
    for i in -4..=4 {
        let a = i as f32 * 0.287;
        let ray = Y * a.cos() + Z * a.sin();
        let edge = hinge + ray * radius * 1.324;
        let color = match i32::abs(i) {
            0 => BRONZE,
            1 | 4 => IVORY,
            2 => REED,
            _ => LAPIS,
        };
        inlay(
            b,
            hinge + ray * radius * 0.054,
            edge,
            n,
            0.138 * radius,
            color,
        );
        ball(b.buf(Mat::Gold, edge), edge, 0.047 * radius);
    }
    boss(b, hinge + n * 0.026, n, radius * 0.213, LAPIS);
    ball(b.buf(Mat::Marble, hinge), hinge + n * 0.171, 0.133 * radius);
}

// A closed bud over the first shelf, the same bloom open over
// the last. The pair reads across the pit from the broken tiles.
pub(super) fn papyrus(b: &mut Builder, base: Vec3, open: bool) {
    let n = -Z;
    let root = base + n * 0.064 - Y * 1.358;
    for i in -2..=2 {
        let k = i as f32;
        let start = root + X * 0.144 * k;
        let stem = start + Y * (1.452 - 0.237 * k.abs()) + X * 0.252 * k;
        let tip = stem
            + vec3(
                k * if open { 0.171 } else { -0.097 },
                1.147 - 0.116 * k.abs(),
                0.,
            );
        let color = if i == 0 {
            IVORY
        } else if i32::abs(i) == 1 {
            LAPIS
        } else {
            RUST
        };
        inlay(b, start, stem, n, 0.106, REED);
        inlay(b, stem - Y * 0.126, tip, n, 0.209, color);
        ball(b.buf(Mat::Gold, tip), tip + Y * 0.133, 0.093);
    }
    for s in [1., -1.] {
        let x = base + X * 1.167 * s;
        for y in [-1.763, 1.763] {
            let a = x + Y * y;
            rod(b, Mat::Gold, a, a - X * s * 0.54, 0.061, BRONZE);
            rod(b, Mat::Trim, a, a - Y * y * 0.224, 0.049, IVORY);
        }
    }
    boss(b, root + n * 0.037, n, 0.273, BRONZE);
}

// The same winged sun that closes the third socket, visible across the yard.
pub(super) fn wings(b: &mut Builder, wall: Vec3) {
    let p = wall + Y * 2.123;
    let n = -X;
    for k in [-1., 1.] {
        let across = Z * k;
        for i in 0..8 {
            let t = i as f32 / 7.;
            let inner = p + across * (0.593 + 0.236 * t) + Y * (0.39 - t * 0.819);
            let out = p + across * (3.064 - 1.621 * t * t) + Y * (1.184 - 2.59 * t);
            inlay(
                b,
                inner + n * 0.063,
                out + n * 0.094,
                n,
                0.246,
                [LAPIS, REED, LAPIS, RUST][i % 4],
            );
        }
        let outline = [
            p + across * 0.433 + Y * 0.591,
            p + across * 1.12 + Y * 0.738,
            p + across * 2.336 + Y * 0.958,
            p + across * 3.156 + Y * 1.341,
        ];
        let line = outline.map(|q| q + n * 0.132);
        b.buf(Mat::Gold, p).tube(&line, 0.136, 0.062, 9);
        let plinth = wall + across * 3.216;
        painted(
            b,
            Mat::StoneDeep,
            plinth + Y * 2.073,
            vec3(0.138, 2.076, 0.133),
            LAPIS,
            0.04,
        );
        for y in [0.45, 0.671, 3.712, 3.956] {
            painted(
                b,
                Mat::Gold,
                plinth + Y * y,
                vec3(0.179, 0.059, 0.185),
                BRONZE,
                0.025,
            );
        }
    }
    // The raised centre sits far enough off the wall to catch a shoulder.
    b.hull(
        p - vec3(0.406, 0.709, 0.657),
        p + vec3(0.018, 0.718, 0.657),
        Surface::Stone,
    );
    boss(b, p + n * 0.133, n, 0.831, RUST);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let radial = Y * a.cos() + Z * a.sin();
        inlay(
            b,
            p + n * 0.309 + radial * 0.245,
            p + n * 0.29 + radial * 0.713,
            n,
            0.111,
            IVORY,
        );
    }
    boss(b, p + n * 0.338, n, 0.26, LAPIS);
    lamp(b, p + n * 0.912, vec3(1.73, 0.817, 0.226), 4.881);
}

// At the far end of the timed hall the sand comes to rest. The
// hourglass over the seal changes when the clock is finally stopped.
pub(super) fn watch(b: &mut Builder, wall: Vec3, north: f32, south: f32) {
    let p = wall + Y * 2.453;
    let n = -X;
    let seal = p + n * 0.116;
    boss(b, p, n, 2.174, LAPIS);
    for (r, w) in [(2.287, 0.045), (1.865, 0.076), (1.733, 0.021)] {
        ring(b.buf(Mat::Gold, p), seal, n, r, w, 42);
    }
    for k in [-1., 1.] {
        let corner = seal + Z * 1.076 * k;
        rod(
            b,
            Mat::Trim,
            corner - Y * 1.112,
            corner + Y * 1.112,
            0.067,
            BRONZE,
        );
        let beam = seal + Y * k * 1.14;
        rod(
            b,
            Mat::Gold,
            beam - Z * 1.182,
            beam + Z * 1.182,
            0.096,
            BRONZE,
        );
        for j in [-1., 1.] {
            let a = beam + Z * j * 0.885;
            let neck = seal + Y * k * 0.314 + Z * j * 0.162;
            b.buf(Mat::Trim, p).tube(
                &[a, a - Y * k * 0.37, neck, seal + Z * j * 0.099],
                0.067,
                0.049,
                8,
            );
        }
        let start = p + Z * k * 2.373;
        for i in 0..6 {
            let y = i as f32 * 0.423;
            let end = start + Z * k * (2.523 - y * 0.726) + Y * (y - 1.138);
            inlay(
                b,
                start + Y * (y * 0.494 - 0.587),
                end,
                n,
                0.174,
                if i == 2 { RUST } else { REED },
            );
        }
    }
    let models = [1., -1.].map(|sign| {
        let mut model = Model::new();
        let light = buf(&mut model, if sign > 0. { Mat::Ember } else { Mat::Glow });
        let origin = seal + n * 0.045;
        light.lathe(
            Frame3 {
                at: origin,
                rot: Quat::from_rotation_z(if sign > 0. { 0. } else { PI }),
            },
            &[
                (0.024, 0.192),
                (0.234, 0.439),
                (0.439, 0.552),
                (0.44, 0.645),
                (0., 0.663),
            ],
            14,
            false,
        );
        for i in 0..6 {
            ball(light, origin - Y * sign * (i as f32 * 0.137), 0.038);
        }
        b.model(model)
    });
    b.level.conduits.push(Conduit {
        at: p,
        models,
        power: Power::Flag(Flag::ClockSun),
        path: vec![],
    });
    lamp(
        b,
        seal + n * 1.637 + Y * 0.86,
        vec3(1.07, 0.713, 0.38),
        5.73,
    );

    // One side is the night watch, the other faces the rising sun.
    // The blue and ochre niches can be recognised during a turn.
    for (z, normal, tint, light) in [
        (north, Z, LAPIS, vec3(0.37, 0.79, 1.43)),
        (south, -Z, RUST, vec3(1.41, 0.635, 0.302)),
    ] {
        let at = vec3(wall.x - 6.414, 3.162, z);
        let center = at + normal * 0.051;
        painted(
            b,
            Mat::Tiles,
            center - Y * 1.231,
            vec3(2.238, 1.826, 0.056),
            tint,
            0.036,
        );
        for s in [-1., 1.] {
            let jamb = at + X * s * 2.401;
            painted(
                b,
                Mat::Stone,
                jamb - Y * 1.529,
                vec3(0.193, 1.634, 0.141),
                IVORY,
                0.051,
            );
            for y in [-2.73, -2.453, -0.227] {
                painted(
                    b,
                    Mat::Gold,
                    jamb + Y * y,
                    vec3(0.256, 0.079, 0.175),
                    BRONZE,
                    0.038,
                );
            }
        }
        b.buf(Mat::Stone, at)
            .arch(Frame3::at(at), 4.409, 0.391, 0.344, 0., PI);
        for k in -4..=4 {
            let a = k as f32 * 0.297;
            let dir = Y * a.cos() + X * a.sin();
            let edge = center + dir * 1.998;
            inlay(
                b,
                center + dir * 0.797,
                edge,
                normal,
                0.155,
                if k % 2 == 0 { IVORY } else { tint },
            );
        }
        boss(b, at + normal * 0.126, normal, 0.769, BRONZE);
        for x in [-1.7, -0.859, 0., 0.859, 1.7] {
            let q = center + X * x + normal * 0.06;
            inlay(
                b,
                q - Y * 2.707,
                q - Y * (0.49 + (1.8 - x.abs()) * 0.452),
                normal,
                0.138,
                IVORY,
            );
        }
        lamp(b, center + normal * 1.287, light, 5.719);
    }
}

// The covered outlet repeats the two sides of the lotus in the pool.
// The channels arc into bronze scallops once the low gate is raised.
pub(in crate::world::level) fn spring(b: &mut Builder, wall: Vec3) {
    for k in [-1., 1.] {
        let p = wall + Z * k * 1.962;
        let mouth = p + Y * 2.114;
        boss(b, mouth, X, 0.503, LAPIS);
        for i in 0..7 {
            let a = (i as f32 - 3.) * 0.417;
            let v = Y * a.cos() + Z * a.sin();
            let tip = mouth + v * (1.623 - a.abs() * 0.369);
            inlay(
                b,
                mouth + v * 0.486 + X * 0.07,
                tip + X * 0.092,
                X,
                0.209,
                if i % 2 == 0 { REED } else { IVORY },
            );
        }
        rod(
            b,
            Mat::Trim,
            mouth + X * 0.084,
            mouth + X * 0.52,
            0.206,
            BRONZE,
        );
        ring(
            b.buf(Mat::Gold, mouth),
            mouth + X * 0.511,
            X,
            0.204,
            0.05,
            15,
        );
        // A jump onto either basin puts the spout at head height.
        b.hull(
            mouth - vec3(0.012, 0.188, 0.195),
            mouth + vec3(0.536, 0.188, 0.195),
            Surface::Stone,
        );
        let bowl = p + X * 0.631;
        let g = b.buf(Mat::StoneDeep, bowl);
        g.tint = REED;
        g.lathe(
            Frame3::at(bowl),
            &[
                (0.389, -0.047),
                (0.319, 0.357),
                (0.62, 0.532),
                (0.683, 0.691),
                (0.589, 0.714),
                (0.396, 0.471),
                (0., 0.437),
            ],
            23,
            true,
        );
        g.tint = Vec3::ONE;
        ring(b.buf(Mat::Gold, bowl), bowl + Y * 0.64, Y, 0.658, 0.04, 23);
        b.hull(
            bowl - vec3(0.421, 0.067, 0.42),
            bowl + vec3(0.441, 0.584, 0.425),
            Surface::Stone,
        );
        let path: Vec<_> = (0..=14)
            .map(|i| {
                let u = i as f32 / 14.;
                mouth + X * (0.511 + 0.431 * u) - Y * (1.583 * u * u)
            })
            .collect();
        let mut wet = Model::new();
        let stream = buf(&mut wet, Mat::Glow);
        stream.tint = vec3(0.092, 0.61, 0.61);
        stream.tube(&path, 0.084, 0.044, 9);
        let water = buf(&mut wet, Mat::Water);
        water.lathe(Frame3::at(bowl), &[(0.573, 0.649), (0., 0.649)], 21, false);
        let models = [b.model(Model::new()), b.model(wet)];
        b.level.conduits.push(Conduit {
            at: mouth,
            models,
            path,
            power: Power::Flag(Flag::DeepFlow),
        });
        lamp(
            b,
            mouth + X * 0.74 + Y * 0.472,
            vec3(0.313, 1.072, 1.294),
            3.975,
        );
    }
    for i in 0..3 {
        let at = wall + Y * (1.612 + i as f32 * 0.69);
        let wave: Vec<_> = (0..=48)
            .map(|j| {
                let s = j as f32 / 48.;
                at + X * 0.09 + Z * (2. * s - 1.) + Y * (0.136 * (s * TAU * 1.5).cos())
            })
            .collect();
        b.buf(Mat::Gold, at).tube(&wave, 0.053, 0.053, 7);
    }
}

// The high sluice drives a smaller example of the working waterwheel
// below. The spindle rests in a fork that leaves the gorge visible.
pub(in crate::world::level) fn mill(b: &mut Builder, base: Vec3) {
    let hub = base + Y * 2.735;
    for k in [-1., 1.] {
        let p = base + Z * k * 2.613;
        solid(
            b,
            Mat::StoneDeep,
            p + Y * 2.683,
            vec3(0.391, 2.708, 0.363),
            IVORY,
        );
        for (y, h, mat) in [
            (0.389, 0.347, Mat::Tiles),
            (1.007, 0.105, Mat::Trim),
            (4.437, 0.121, Mat::Gold),
            (5.05, 0.32, Mat::Tiles),
        ] {
            painted(
                b,
                mat,
                p + Y * y,
                vec3(0.494, h, 0.496),
                if mat == Mat::Tiles { LAPIS } else { BRONZE },
                0.054,
            );
        }
        let a = p - X * 0.43 + Y * 3.361;
        inlay(b, a - Y * 1.957, a + Y * 0.903, -X, 0.204, REED);
        let rail = p + Y * 0.683;
        tube(b, rail, hub + X * 0.512, 0.17, Mat::Wood, LAPIS);
        lamp(b, p - X * 0.759 + Y * 3.32, vec3(1.37, 0.788, 0.352), 4.425);
    }
    solid(
        b,
        Mat::Wood,
        hub + X * 0.503,
        vec3(0.153, 0.224, 2.66),
        RUST,
    );
    heights::wheel(b, hub, X, 2.197, Flag::HighFlow, false);
}
