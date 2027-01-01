//! The gauges straddle the bridge and two storeys. A swimmer comes
//! out inside the cistern. From the street a climber sees the same
//! pool through the gap between the restraining stones.
use super::{carving::*, *};

const LEVEL: f32 = 8.44;
const BED: f32 = 2.06;
const INLAY: Vec3 = vec3(0.21, 0.91, 0.82);
const GLAZE: Vec3 = vec3(0.21, 0.4, 0.42);

fn tank(b: &mut Builder, x: (f32, f32), z: (f32, f32)) {
    let lo = vec2(x.0, z.0);
    let hi = vec2(x.1, z.1);
    b.water_rect(lo, hi, LEVEL, LEVEL - BED);
    b.level
        .pools
        .push(Aabb::new(vec3(x.0, BED - 0.15, z.0), vec3(x.1, LEVEL, z.1)));
    tile(b, x, z, BED);
}

fn mouth(b: &mut Builder) {
    tank(b, (-0.75, 4.75), (122.78, 128.9));
    tank(b, (-22.35, 9.2), (128.9, 142.));
    for (lo, hi) in [(-22.48, -0.75), (4.75, 9.31)] {
        b.solid(
            Mat::StoneDeep,
            vec3(lo, 1.25, 125.24),
            vec3(hi, 19.11, 128.9),
        );
    }
    b.solid(
        Mat::Stone,
        vec3(-0.75, 5.95, 122.78),
        vec3(4.75, 18.48, 125.24),
    );
    b.solid(
        Mat::StoneDeep,
        vec3(-0.75, 5.87, 125.24),
        vec3(4.75, 19.07, 128.9),
    );
    for (z, n) in [(122.78, -Z), (128.9, Z)] {
        let lip = vec3(2., 6.15, z) + n * 0.103;
        tint(b, lip, vec3(2.736, 0.18, 0.11), INLAY);
        lamp(b, lip + n * 0.64 - Y * 1.17, vec3(0.24, 2.2, 2.31), 7.68);
        for sign in [-1., 1.] {
            let side = lip + X * sign * 2.657;
            b.hull_at(
                Frame3::at(side - Y * 1.94),
                vec3(0.104, 2.09, 0.1),
                Surface::Stone,
            );
            stud(b, side, n, 0.23);
            rod(b, side, side - Y * 3.98, 0.076, BRASS);
            let p = lip + X * sign * 1.84 + Y * 2.46;
            lotus::flower(b, p, n, 1.25, INLAY);
            ring(b, p - Y * 0.16, Y, 0.66, 0.086, Mat::Gold);
        }
        for i in 0..3 {
            let p = lip + Y * (0.64 + i as f32 * 0.67);
            for sign in [-1., 1.] {
                rod(b, p, p + X * sign * 0.69 + Y * 0.32, 0.089, BRASS);
            }
        }
    }
    for j in 0..3 {
        let a = vec3(2., 5.786, 123.638 + j as f32 * 2.039);
        rod(b, a - X * 2.78, a + X * 2.78, 0.073, INLAY);
        stud(b, a, -Y, 0.173);
    }
    b.level
        .shafts
        .push((vec3(3.4, 24., 132.), vec3(1.25, 2.76, 134.2), 3.74));
}

fn basin(b: &mut Builder) {
    b.solid(
        Mat::StoneDeep,
        vec3(-23.5, 1.21, 125.12),
        vec3(-22.35, 24.71, 147.63),
    );
    b.solid(
        Mat::Stone,
        vec3(9.2, 1.27, 125.16),
        vec3(10.61, 24.13, 148.42),
    );
    b.solid(
        Mat::Stone,
        vec3(-3., 1.47, 147.63),
        vec3(10.533, 31.74, 149.12),
    );
    tile(b, (-22.35, -14.5), (142., 147.63), 14.2);
    tile(b, (-14.5, 9.2), (142., 147.63), 9.);
    tile(b, (-21.43, -14.57), (147.63, 149.), 21.);
    b.vines(vec3(-14.39, 11.6, 144.6), X, 1.73, 2.6, true);
    b.vines(vec3(-18., 17.6, 147.518), -Z, 1.69, 3.4, true);

    // Water-level rule cut into the middle of a tapered basalt needle.
    // Light falls through the cut-out and picks out the old flood lines.
    let p = vec3(-7.63, BED - 0.184, 135.12);
    batter(
        b,
        p,
        X,
        vec2(2.041, 2.163),
        vec2(1.43, 1.44),
        3.2,
        Mat::StoneDeep,
        GLAZE,
    );
    batter(
        b,
        p + Y * 3.14,
        X,
        vec2(1.388, 1.41),
        vec2(1.06, 1.08),
        13.592,
        Mat::StoneDeep,
        Vec3::ONE,
    );
    for j in 0..15 {
        let t = j as f32 / 15.;
        let at = p + Y * (3.36 + t * 10.12) + X * (1.423 - t * 0.308);
        let wide = j % 3 == 0;
        rod(
            b,
            at + Z * 0.788,
            at - Z * if wide { 0.722 } else { -0.17 },
            if wide { 0.063 } else { 0.035 },
            if wide { BRASS } else { INLAY },
        );
    }
    let crown = p + Y * 16.738;
    lotus::flower(b, crown, X, 3.17, INLAY);
    ring(b, crown + Y * 0.329, Y, 1.416, 0.117, Mat::Gold);
    lamp(b, crown + Y * 0.68, vec3(2.94, 1.57, 0.52), 7.57);
    for (k, x) in [-20.63, -13.34, 7.58].into_iter().enumerate() {
        let root = vec3(x, BED, 130.63);
        terraces::papyrus(b, root, 16.75, 1.24, if k == 2 { LAPIS } else { JADE });
        let a = root.with_y(19.02);
        stonework(
            b,
            a,
            Z,
            vec3(1.546, 0.57, 1.627),
            0.13,
            Mat::Trim,
            Vec3::ONE,
        );
        if k < 2 {
            art::standard(b, a + Z * 1.79 - Y * 0.63, Z, 7.03, 1.076, JADE)
        }
    }
    frieze(b, vec3(-6., 12.78, 129.022), Z, 28.47, 482);
    for (i, x) in [-20.56, -18.42, -13.94, -11.76, 6.58, 8.17]
        .into_iter()
        .enumerate()
    {
        let m = vec3(x, LEVEL + 0.08, 137.6 + (i as f32 * 3.861).cos() * 2.76);
        lotus::flower(
            b,
            m,
            Z,
            1.08,
            if i % 2 == 0 {
                CLAY
            } else {
                vec3(0.76, 0.26, 0.77)
            },
        );
        lotus::reeds(b, m.with_y(BED - 0.07) + X * 0.629, 6.858, 641 + i as i32);
    }
    for x in [-13.81, -7.78, -2., 3.81, 8.2] {
        let a = vec3(x, 8.598, 141.889);
        ring(b, a, -Z, 0.239, 0.05, Mat::Gold);
    }
    for x in [-20.67, -15.28] {
        let tripod = vec3(x, 14.265, 146.64);
        terraces::papyrus(b, tripod, 8.05, 0.6, JADE);
        lamp(
            b,
            tripod + Y * 3.16 - Z * 1.26,
            vec3(2.29, 1.78, 0.74),
            6.56,
        );
    }
    // A short ramp can be used in either direction. It is broad enough
    // to find with the camera at the waterline after a fall.
    for (i, h) in [8.79, 8.55, 8.31, 8.07, 7.83, 7.59, 7.35, 7.11]
        .into_iter()
        .enumerate()
    {
        let z = 142. - i as f32 * 0.569;
        tile(b, (-4.17, 0.41), (z - 0.569, z), h);
    }
    rod(
        b,
        vec3(-13.96, 9.041, 144.58),
        vec3(-2., 9.041, 144.58),
        0.047,
        JADE,
    );
    rod(
        b,
        vec3(-2., 9.041, 144.58),
        vec3(-2., 9.041, 142.),
        0.047,
        JADE,
    );
}

// Two ibises reach down from the clerestory to the flood marks.
// The necks and the staggered flight feathers stand proud of the wall.
fn wall_story(b: &mut Builder) {
    // Even a climber on the low gilded sill stays below the carved wings.
    let center = vec3(-2., 10.794, 147.46);
    let stone = vec3(0.89, 0.776, 0.537);
    let at = |x: f32, y: f32, d: f32| center + vec3(x, y, -d);
    for i in [-1., 1.] {
        let n = |x, y, d| at(i * x, y, d);
        let shoulder = n(4.98, 5.3, 0.317);
        let neck = [
            shoulder,
            n(3.81, 5.08, 0.343),
            n(3.38, 5.63, 0.376),
            n(4.09, 6.89, 0.322),
            n(4., 7.7, 0.283),
            n(3.22, 8.1, 0.346),
        ];
        let g = b.buf(Mat::Marble, shoulder);
        g.tint = stone;
        g.tube(&neck, 0.486, 0.272, 12);
        g.tube(
            &[n(7.87, 4.66, 0.258), n(5.84, 5.87, 0.259), shoulder],
            0.19,
            0.719,
            12,
        );
        g.tint = Vec3::ONE;
        let c = n(3.14, 8.11, 0.388);
        let head = b.buf(Mat::StoneDeep, c);
        head.tube(&[c, c - X * i * 0.431], 0.491, 0.372, 12);
        head.tube(
            &[
                n(2.76, 8.14, 0.362),
                n(2.01, 7.94, 0.371),
                n(1.57, 7.54, 0.399),
                n(1.37, 6.9, 0.411),
            ],
            0.187,
            0.033,
            8,
        );
        stud(b, c - Z * 0.494, -Z, 0.093);
        for j in 0..9 {
            let f = j as f32 * 0.123;
            let a = n(4.82 + f * 1.65, 5.6 - 0.98 * f, 1.09 - 0.176 * f);
            let t = n(9.436 - f * 2.7, 7.27 - f * 3.67, 0.426);
            let g = b.buf(Mat::Cloth, t);
            g.tint = if j % 2 == 1 {
                JADE
            } else if j % 4 == 2 {
                BRASS
            } else {
                LAPIS
            };
            g.tube(&[a, a.lerp(t, 0.42) + Y * 0.203, t], 0.197, 0.064, 9);
            g.tint = Vec3::ONE;
        }
        for x in [5.049, 5.743] {
            let toe = n(x, 2.336, 0.311);
            rod(b, n(x + 0.307, 4.843, 0.261), toe, 0.073, BRASS);
            rod(b, toe, toe - X * i * 0.489, 0.061, BRASS);
        }
        let a = n(10.34, -2.064, 0.62);
        terraces::papyrus(b, a, 11.52, 0.94, JADE);
        lamp(b, n(5.84, 4.41, 2.43), vec3(2.43, 1.419, 0.782), 5.873);
    }
    disk(b, at(0., 10.72, 0.621), -Z, 1.945);
    ring(b, at(0., 5.416, 0.472), -Z, 2.345, 0.105, Mat::Gold);
    // A white lotus before the first scale, a red one two terraces up.
    for (x, y, tone) in [(-0.63, 4.48, INLAY), (0.627, 6.253, CLAY)] {
        lotus::flower(b, at(x, y, 0.948), -Z, 1.13, tone);
        rod(b, at(x, 2.26, 0.37), at(x, y, 0.739), 0.072, tone);
    }
    let sill = |x: f32, y: f32, d: f32| at(x, y - 1.794, d);
    let half = vec3(9.295, 1.041, 0.624);
    let p = sill(0., 0.963, 0.498);
    b.solid(Mat::StoneDeep, p - half, p + half);
    for i in 0..3 {
        let y = 0.45 + i as f32 * 0.553;
        tint(
            b,
            sill(0., y, 1.16),
            vec3(9.26, 0.067, 0.041),
            if i == 1 { JADE } else { BRASS },
        );
    }
    frieze(b, at(0., 13.84, 0.176), -Z, 21.61, 416);
    // Mark the blind side of the plate with a bronze sun.
    disk(b, vec3(-22.21, 17.76, 144.542), X, 0.918);
}

fn loft(b: &mut Builder) {
    // The two bridge cables pass through a shared lintel above the
    // walking line. A leap from the scales can no longer land on the
    // edge of the outer wall beyond the measuring well.
    let beam = vec3(-2.387, 29.012, 163.);
    b.solid_at(Mat::StoneDeep, Frame3::at(beam), vec3(0.709, 3.039, 6.088));
    for y in [26.328, 31.831] {
        tint(b, beam.with_y(y), vec3(0.765, 0.177, 6.177), INLAY);
    }
    let middle = beam - X * 0.811;
    disk(b, middle, -X, 1.227);
    ring(b, middle - X * 0.122, -X, 1.752, 0.091, Mat::Gold);
    for k in [-1., 1.] {
        let end = middle + Z * k * 5.617;
        for j in 0..6 {
            let mark = end - Z * k * j as f32 * 0.587;
            rod(
                b,
                mark - Y * 1.351,
                mark + Y * (1.336 - j as f32 * 0.313),
                0.144,
                if j < 2 { JADE } else { BRASS },
            );
        }
    }
    // Two broken teeth of the terracotta loom. The lower staircase at
    // the far end is a way down from the far pad, blocked on ascent.
    for (j, (lo, hi, w, h)) in [
        (150.27, 155.52, 2.24, 27.1),
        (158.94, 161.33, 1.61, 26.82),
        (164.22, 169.61, 2.25, 27.1),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec3(-8., h, (lo + hi) * 0.5);
        let d = (hi - lo) * 0.5;
        let a = vec3(-8. - w, 20.82, lo);
        let c = vec3(-8. + w, h, hi);
        b.solid(Mat::StoneDeep, a, c);
        for (m, t, color) in [
            (0.71, 0.19, CLAY),
            (1.04, 0.046, BRASS),
            (1.272, 0.063, LAPIS),
        ] {
            tint(b, at - Y * m, vec3(w + 0.024, t, d + 0.028), color);
        }
        for dir in [-1., 1.] {
            let n = dir * Z;
            let front = at + n * (d + 0.057) - Y * 0.31;
            for i in [-0.37, 0.37] {
                stud(b, front + X * i, n, 0.126)
            }
        }
        if j != 0 {
            let pin = at - X * (w + 0.067) - Y * 3.34;
            ring(b, pin, -X, 1.01, 0.09, Mat::Gold);
            disk(b, pin - X * 0.02, -X, 0.62);
        }
    }
    b.vines(vec3(-10.34, 24.05, 152.943), -X, 1.763, 3.05, true);
    // Turn a misjudged landing into a lower approach. Leave handholds
    // on both landing faces so that a falling player can still catch.
    b.vines(vec3(-8., 23.91, 158.832), -Z, 1.32, 2.91, true);
    b.vines(vec3(-8., 24.05, 164.113), -Z, 1.51, 3.05, true);
    let a = vec3(-8., 27.1, 155.394);
    let m = vec3(-8., 26.82, 159.07);
    b.leg(Move::Jump, a, m);
    b.leg(Move::Jump, m + Z * 2.116, vec3(-8., 27.1, 164.41));
    // Steps to the north stay below jumping reach of the high weight.
    // The stair is a place to break a fall with a roll.
    for (i, top) in [24.06, 22.57, 21.94].into_iter().enumerate() {
        let z = 169.61 + i as f32 * 1.91;
        b.solid(
            Mat::Stone,
            vec3(-9.93, 20.814, z),
            vec3(-6.13, top, z + 1.91),
        );
        rod(
            b,
            vec3(-9.91, top + 0.012, z + 1.74),
            vec3(-6.151, top + 0.012, z + 1.74),
            0.046,
            CLAY,
        );
    }
    // A coloured line runs over the lintel and down to a brass sheave.
    for (i, z) in [159.41, 166.62].into_iter().enumerate() {
        let sign = vec3(-4.198, 21.038, z);
        ring(b, sign, Y, 0.741, 0.048, Mat::Gold);
        for u in 0..=i {
            stud(b, sign + X * (u as f32 - i as f32 * 0.5) * 0.58, Y, 0.218);
        }
        tint(
            b,
            sign + X * 0.936,
            vec3(0.132, 0.043, 0.32),
            if i == 0 { JADE } else { CLAY },
        );
    }
}

pub(super) fn cord(b: &mut Builder, at: Vec3, post: Vec3, i: usize, color: Vec3) {
    let from = at + X * 1.638 + Z * if i == 0 { -2.17 } else { 2.29 } + Y * 0.085;
    let above = from.with_y(post.y + 1.14);
    b.hull(
        from - vec3(0.192, 0.106, 0.192),
        above + vec3(0.192, 0.065, 0.192),
        Surface::Wood,
    );
    let via = above.with_x(if i == 0 { -8.86 } else { -4.15 });
    for (a, c) in [(from, above), (above, via), (via, post)] {
        rod(b, a, c, 0.087, color);
        let hinge = if a == from { Y } else { Z };
        ring(b, a, hinge, 0.248, 0.06, Mat::Gold);
        stud(b, a, hinge, 0.112);
    }
    if i == 0 {
        let pin = above + X * 0.327;
        rod(b, pin.with_y(14.1), pin, 0.159, INK);
        b.hull(
            pin.with_y(14.1) - vec3(0.17, 0., 0.17),
            pin + vec3(0.17, 0.16, 0.17),
            Surface::Wood,
        );
        rod(b, above, pin, 0.14, BRASS);
    }
}
pub(super) fn build(b: &mut Builder) {
    b.inscription(vec3(19.265, 9., 113.49), X, "reading.noon_flood");
    b.inscription(vec3(134., 16., 79.39), -X, "reading.noon_scaffold");
    mouth(b);
    basin(b);
    wall_story(b);
    loft(b);
}
