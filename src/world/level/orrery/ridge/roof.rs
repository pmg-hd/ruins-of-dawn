//! The collapsed orrery roof. Catch a short jump in the repair cradle;
//! it leads back to the take-off, never across the second gap.
use super::*;

fn tile(b: &mut Builder, a: Vec3, end: Vec3, width: f32) {
    span(b, a, end, width, Mat::PavingDeep, None);
    let mid = a.lerp(end, 0.5);
    let half = a.distance(end) * 0.5;
    // Roof pitches away from the surviving flat ridge tile. Ragged
    // rafters stop short of the next span and show both jump distances.
    for s in [-1., 1.] {
        let rim = mid + Z * s * (width * 0.5 - 0.075);
        let frame = Frame3 {
            at: rim + Z * 0.51 * s - Y * 0.594,
            rot: Quat::from_rotation_x(s * 0.63),
        };
        b.show_at(Mat::Tiles, frame, vec3(half - 0.141, 0.12, 0.81), Vec3::ONE);
        b.hull_at(frame, vec3(half - 0.184, 0.089, 0.714), Surface::Stone);
        b.show_at(
            Mat::Gold,
            Frame3::at(rim - Y * 0.09),
            vec3(half - 0.06, 0.13, 0.11),
            Vec3::ONE,
        );
        for k in [-0.76, 0., 0.76] {
            let p = rim + X * half * k;
            strut(
                b,
                Mat::Wood,
                p - Y * 0.25,
                p + Z * s * 1.56 - Y * 1.38,
                0.14,
                0.094,
                8,
            );
        }
        b.show_at(
            Mat::Marble,
            Frame3::at(mid + X * s * (half - 0.14)),
            vec3(0.14, 0.022, width * 0.46),
            Vec3::ONE,
        );
    }
}

pub(super) fn crossing(b: &mut Builder, near: Vec3, far: Vec3) {
    let mid = near + vec3(7., 0.23, -0.86);
    tile(b, near, near + X * 3., 4.3);
    tile(b, mid - X * 1.58, mid + X * 1.58, 2.52);
    tile(b, far - X * 3., far, 3.8);
    b.leg(Move::Jump, near + X * 2.69, mid - X * 1.27);
    b.leg(Move::Jump, mid + X * 1.27, far - X * 2.69);
    let cradle = near + vec3(7., -3.56, -0.41);
    span(
        b,
        cradle - X * 4.53,
        cradle + X * 4.53,
        5.85,
        Mat::Wood,
        None,
    );
    let bottom = cradle - Z * 4.58;
    span(
        b,
        cradle - Z * 2.91,
        bottom - Z * 1.39,
        2.86,
        Mat::Wood,
        None,
    );
    let top = bottom - X * 5.73 + Y * 3.56;
    stair(b, bottom, top, 2.51);
    span(b, top - X * 1.29, top, 2.51, Mat::Wood, None);
    span(
        b,
        top + Z * 1.25,
        near + X * 1.27 - Z * 2.13,
        2.38,
        Mat::Wood,
        None,
    );
    for s in [-1., 1.] {
        let p = cradle + X * 4.3 * s;
        for side in [-1., 1.] {
            let base = p + Z * 2.6 * side;
            let head = base + Y * 3.1 + X * 1.64 * s;
            b.buf(Mat::Wood, base)
                .tube(&[base - Y * 0.48, head], 0.077, 0.066, 8);
        }
    }
    for i in 0..14 {
        let p = cradle + X * (i as f32 - 6.5) * 0.66;
        b.show_at(
            Mat::Wood,
            Frame3::at(p),
            vec3(0.306, 0.024, 2.89),
            vec3(0.75 + 0.21 * terrain::hash(71, i, 2), 0.81, 0.7),
        );
    }
    // A surviving collar truss carries the isolated centre section.
    let hub = mid - Y * 1.15;
    let side = hub + Z * 4.96;
    b.buf(Mat::Wood, hub)
        .tube(&[side - Y * 9. + X * 3.48, side, hub], 0.25, 0.25, 8);
    b.buf(Mat::Wood, hub)
        .tube(&[side - Y * 1.15, hub + Z * 0.67], 0.19, 0.14, 8);
    b.show_at(
        Mat::Wood,
        Frame3::at(hub + Z * 1.45),
        vec3(0.33, 0.24, 3.57),
        Vec3::ONE,
    );
}

fn rail(b: &mut Builder, a: Vec3, c: Vec3) {
    let d = (c - a).normalize();
    let q = a.lerp(c, 0.5);
    let side = Y.cross(d);
    let h = a.distance(c) * 0.5;
    b.level
        .block_zones
        .push(Aabb::around(q, d.abs() * h + side.abs() * 0.045 + Y * 1.1));
    for s in [-1., 1.] {
        let p = q + side * 0.55 * s;
        b.show_at(
            Mat::PavingDeep,
            Frame3::yaw(p, dir_yaw(d)),
            vec3(0.112, 0.103, h - 0.635),
            Vec3::ONE,
        );
        b.show_at(
            Mat::Gold,
            Frame3::yaw(p + Y * 0.123, dir_yaw(d)),
            vec3(0.054, 0.021, h - 0.724),
            Vec3::ONE,
        );
    }
    let n = a.distance(c).ceil() as i32;
    for i in 1..n {
        let p = a.lerp(c, i as f32 / n as f32);
        b.show_at(
            Mat::Wood,
            Frame3::yaw(p, dir_yaw(d)),
            vec3(0.775, 0.033, 0.052),
            Vec3::ONE,
        );
    }
}

pub(super) fn counterweights(b: &mut Builder) {
    let half = crate::world::level::temple::BLOCK_HALF;
    let start = O + vec3(-4., 0., 1.5);
    let end = O + vec3(-4., 0., 6.6);
    let elbow = O + vec3(5.8, 0., 3.5);
    let other = O + vec3(2., 0., 3.5);
    let bend = O + vec3(5.8, 0., 6.6);
    rail(b, start, end);
    rail(b, other, elbow);
    rail(b, elbow, bend);
    ring(b, elbow + Y * 0.045, X, Z, 0.81, 0.035, Mat::Gold);
    b.level.rules.plates = Some((TrackShoe, Some(TrackShoe)));
    for (home, plate) in [(start, end), (other, bend)] {
        let home = home + Y * half.y;
        let col = b.hull(home - half, home + half, Surface::Stone);
        b.footprints.pop();
        b.level.blocks.push(BlockDef { home, half, col });
        b.level.plates.push(PlateDef {
            pos: plate,
            half: 0.95,
        });
        let top = plate + Z * 2.13 + Y * 6.6;
        b.solid_at(
            Mat::Wood,
            Frame3::at(top - Y * 3.53),
            vec3(0.27, 3.75, 0.29),
        );
        for side in [-1., 1.] {
            let foot = top - X * side * 1.58 - Y * 6.74;
            let end = top - Y * 3.45;
            b.hull_at(
                Frame3 {
                    at: foot.lerp(end, 0.5),
                    rot: Quat::from_rotation_arc(Y, (end - foot).normalize()),
                },
                vec3(0.153, foot.distance(end) * 0.5, 0.153),
                Surface::Wood,
            );
            b.buf(Mat::Wood, top).tube(
                &[top - X * side * 1.58 - Y * 6.74, top - Y * 3.45],
                0.17,
                0.15,
                9,
            );
        }
        ring(b, top - Y * 0.49 - Z * 0.37, X, Y, 0.63, 0.11, Mat::Gold);
        b.buf(Mat::Gold, top).tube(
            &[plate + Z, plate + Z * 1.79 + Y * 0.13, top - Z * 0.34],
            0.065,
            0.071,
            8,
        );
        architecture::lantern(b, top - Z * 0.4, 2.54, false);
    }
    let top = O + vec3(0.9, 6.6, 8.73);
    b.show_at(
        Mat::Wood,
        Frame3::at(top),
        vec3(5.54, 0.29, 0.33),
        Vec3::ONE,
    );
}
