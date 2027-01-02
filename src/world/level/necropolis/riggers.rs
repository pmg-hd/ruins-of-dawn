//! The temple builders entered through the west cheek of the processional
//! gate. Their gantry reaches two real courses of the pyramid above the
//! archers. The funeral way remains open through the eastern courtyard.
use super::{carving::*, *};

const HEEL: f32 = 23.85;
const HEAD: f32 = 30.52;
const DEEP: Vec3 = vec3(0.236, 0.146, 0.132);
const CANVAS: Vec3 = vec3(0.758, 0.288, 0.135);

// Four ties take each working platform back into the stone. The pale
// bindings sit on the two ends of the last plank before a break.
fn landing(b: &mut Builder, x: (f32, f32), z: (f32, f32), h: f32) {
    let top = vec3((x.0 + x.1) * 0.5, h, (z.0 + z.1) * 0.5);
    let (w, d) = ((x.1 - x.0) * 0.5, (z.1 - z.0) * 0.5);
    super::super::craft::deck(b, top, w, d, 0.53);
    for s in [-1., 1.] {
        let beam = top + Z * s * (d - 0.41);
        let a = beam - X * (w - 0.124);
        let c = beam + X * (w - 0.124);
        let shoe = a - Y * 0.652;
        rod(b, shoe, c - Y * 0.652, 0.177, DEEP);
        for p in [a, c] {
            let strap = p + (beam - p).normalize() * 0.171;
            tint(b, strap + Y * 0.018, vec3(0.196, 0.023, 0.42), CANVAS);
            stud(b, strap + Y * 0.041, Y, 0.097);
        }
    }
}

fn hoist(b: &mut Builder) {
    // The wall at the corner of the court screens a crouched approach
    // from the archer looking west across the pavement of rays.
    let p = vec3(144.33, 16., 85.521);
    let h = vec3(0.764, 1.334, 3.207);
    b.solid(Mat::StoneDeep, p - h.with_y(0.141), p + h.with_y(2.62));
    for n in [X, -X] {
        let middle = p + n * 0.814 + Y * 1.383;
        ring(b, middle, n, 0.812, 0.083, Mat::Gold);
        disk(b, middle, n, 0.421);
    }
    for y in [0.39, 2.169] {
        tint(b, p + Y * y, h.with_y(0.081) + vec3(0.047, 0., 0.04), LAPIS);
    }
    let heel = vec3(141.692, 16., 89.25);
    b.solid(
        Mat::Stone,
        vec3(139.891, 15.861, 89.25),
        vec3(144.38, 23.29, 94.673),
    );
    b.vines(heel + Y * 3.925 - Z * 0.104, -Z, 1.543, 3.925, true);
    landing(b, (138.33, 144.43), (89.19, 95.83), HEEL);
    for k in [-1., 1.] {
        let foot = heel + X * (k * 1.854 + 0.459);
        rod(b, foot, foot + Y * 7.051, 0.119, BRASS);
        ring(b, foot + Y * 6.64 - Z * 0.168, -Z, 0.23, 0.054, Mat::Gold);
    }
    let near = vec3(139.458, HEEL, 95.83);
    let far = near + Z * 10.;
    // A wooden stirrup supported by the two main crosspieces.
    let eye = near + Z * 5. + Y * 7.7;
    let crown = eye + Y * 1.573;
    for (x, offset) in [(135.51, 0.), (144.486, 1.17)] {
        let a = vec3(x, 15.812, crown.z + offset);
        let head = a.with_y(crown.y + 1.367);
        let mut post = super::super::shapes::Buf {
            tint: DEEP,
            ..Default::default()
        };
        post.tube(&[a, head], 0.381, 0.294, 11);
        b.mesh_hull(&post, Surface::Wood);
        b.buf(Mat::Wood, a).append(&post, Mat4::IDENTITY);
        for dy in [0.672, 7.092, 14.312, 16.883] {
            ring(b, a + Y * dy, Y, 0.397, 0.097, Mat::Gold);
        }
        rod(b, head - Y * 1.369, crown, 0.278, DEEP);
        rod(b, head - Y * 4.393, crown, 0.156, BRASS);
        art::standard(
            b,
            head + X * 0.6 - Y * 1.713 - Z * 0.268,
            -Z,
            5.87,
            0.678,
            CANVAS,
        );
    }
    ring(b, crown, -Z, 0.563, 0.083, Mat::Gold);
    b.grapple_facing(eye, 5.5, crown, Z);
    b.leg(Move::Swing, near - Z * 0.28, far + Z * 0.31);
    landing(b, (135.144, 140.39), (105.83, 109.976), HEEL);
    // Leave room underneath to turn and take the wall again.
    let col = vec3(135.798, 16., 105.829);
    b.solid(
        Mat::StoneDeep,
        col - vec3(0.658, 0.096, 0.),
        col + vec3(3.91, 7.291, 4.17),
    );
    let base = vec3(138.25, HEEL, 110.875);
    b.solid(
        Mat::StoneDeep,
        vec3(136.343, 23.693, 110.875),
        vec3(140.323, 30.018, 114.137),
    );
    b.vines(base + Y * 3.335 - Z * 0.098, -Z, 1.597, 3.335, true);
    for x in [136.564, 140.102] {
        let q = vec3(x, 26.946, 110.766);
        tint(b, q, vec3(0.177, 2.943, 0.097), CANVAS);
        stud(b, q + Y * 2.616 - Z * 0.166, -Z, 0.189);
    }
    // Gilt hooks and a split blue cord reappear on the far lip.
    for x in [137.033, 139.766] {
        let post = vec3(x, HEEL - 0.146, 106.102);
        ring(b, post, -Z, 0.271, 0.066, Mat::Gold);
        stud(b, post, -Z, 0.119);
    }
}
fn shoulder(b: &mut Builder) {
    // The core is solid all the way to the next stone course. Both
    // narrow gaps drop on the riggers' floor, six metres below.
    b.solid(
        Mat::StoneDeep,
        vec3(135.013, 11.785, 111.38),
        vec3(147.533, 24.181, 144.496),
    );
    b.solid(
        Mat::Stone,
        vec3(124.997, 13.036, 138.59),
        vec3(135.051, 24.168, 144.502),
    );
    landing(b, (136.284, 146.74), (110.837, 115.16), HEAD);
    landing(b, (141.882, 146.74), (115.161, 119.863), HEAD);
    landing(b, (141.94, 146.68), (123.064, 128.983), HEAD);
    landing(b, (141.936, 146.72), (131.892, 139.316), HEAD);
    landing(b, (136.087, 146.713), (139.316, 144.413), HEAD);
    // The last leap runs back along the north face, above the gold
    // cartouche. The stair landing is visible between the two ropes.
    landing(b, (130.689, 133.18), (139.453, 144.421), HEAD);
    for (i, (lo, hi)) in [(111., 119.863), (123.064, 128.983), (131.892, 144.413)]
        .into_iter()
        .enumerate()
    {
        let min = vec3(141.997, 23.958, lo);
        // The stone is chamfered just below the planks. Keep the
        // collision face inside the bevel on both exposed ends.
        let max = vec3(146.474, 29.963, hi);
        let bevel = vec3(0.063, 0., 0.063);
        b.show(Mat::Stone, min, max);
        b.hull(min + bevel, max - bevel, Surface::Stone);
        let lip = min.with_y(HEAD);
        for z in [lo + 0.44, hi - 0.516] {
            // Seat the upright in the stone. Leave the outside run
            // below the planks clear for a return after a miss.
            let a = vec3(146.504, 28.778, z);
            rod(b, a - Y * 4.618, a + Y * 1.122, 0.143, DEEP);
            ring(b, a, Y, 0.189, 0.05, Mat::Gold);
        }
        if i > 0 {
            let q = lip + X * 2.327;
            b.vines(q - Y * 3.179 - Z * 0.158, -Z, 1.621, 3.179, true);
        }
        if i < 2 {
            b.vines(vec3(144.29, 27.341, hi + 0.148), Z, 1.573, 3.179, true);
        }
    }
    // Diagonal braces leave both faces clear for a climb out.
    for q in [
        vec3(136.087, 24.039, 139.371),
        vec3(130.727, 24.028, 139.496),
    ] {
        let w = if q.x > 135. { 5.996 } else { 2.437 };
        b.solid(Mat::Stone, q, q + vec3(w, 5.947, 4.948));
        let dir = if q.x > 135. { -X } else { X };
        let m = vec3(if q.x > 135. { 135.943 } else { 133.287 }, 27.343, 141.887);
        b.vines(m, dir, 1.579, 3.177, true);
    }
    b.solid(
        Mat::Stone,
        vec3(130.065, 13.018, 144.412),
        vec3(133.927, 24.588, 146.021),
    );
    // A real notch in the north balustrade leads down to the stair.
    b.vines(vec3(131.937, 27.299, 144.55), Z, 1.173, 3.221, true);
    for (x, z) in [
        (145.846, 113.564),
        (145.826, 125.17),
        (145.811, 137.298),
        (138.682, 143.415),
    ] {
        let p = vec3(x, HEAD - 0.064, z);
        let mut g = super::super::shapes::Buf {
            tint: DEEP,
            ..Default::default()
        };
        g.lathe(
            Frame3::at(p),
            &[(0.31, -0.17), (0.236, 0.82), (0.318, 0.947), (0., 0.957)],
            10,
            true,
        );
        b.mesh_hull(&g, Surface::Wood);
        b.buf(Mat::Wood, p).append(&g, Mat4::IDENTITY);
        for h in [0.16, 0.62] {
            ring(b, p + Y * h, Y, 0.289, 0.063, Mat::Gold);
        }
    }
    let a = vec3(144.351, HEAD, 119.735);
    let m = vec3(144.351, HEAD, 123.2);
    b.leg(Move::Jump, a, m);
    b.leg(Move::Jump, m.with_z(128.832), m.with_z(132.035));
    b.leg(
        Move::Jump,
        vec3(136.201, HEAD, 141.86),
        vec3(133.031, HEAD, 141.86),
    );
}
pub(super) fn build(b: &mut Builder) {
    hoist(b);
    shoulder(b);
    casing(b);
}
// The maintenance ledge is a cut into the outer casing. Bronze rails
// admit a view of the funeral road below. The riggers' pit ends at
// the ropes, leaving a climbing face on each side of every break.
fn screen(b: &mut Builder, a: Vec3, c: Vec3, n: Vec3, top: f32, thick: f32) {
    let side = (c - a).normalize();
    let full = a.distance(c);
    let depth = n.abs() * thick;
    let lo = a.min(c) - depth;
    let hi = (a.max(c) + depth).with_y(top);
    b.show(Mat::StoneDeep, lo, hi);
    // Leave the bevel outside the landing area at both mitred corners.
    let seam = vec3(0.074, 0., 0.074);
    b.hull(lo + seam, hi - seam, Surface::Stone);
    let mid = (a + c) * 0.5;
    let width = side.abs() * (full * 0.5);
    for (i, y) in [top - 0.96, top - 0.57, top - 0.24].into_iter().enumerate() {
        let p = mid.with_y(y);
        tint(
            b,
            p,
            width + depth - side.abs() * 0.047
                + n.abs() * 0.034
                + Y * if i == 0 { 0.157 } else { 0.061 },
            if i == 1 { BRASS } else { LAPIS },
        );
    }
    let h = 36.184 + a.z.sin() * 0.453 + 0.14 * a.x.cos();
    let count = (full / 0.704).ceil() as usize;
    let mut iron = super::super::shapes::Buf {
        tint: vec3(0.574, 0.385, 0.191),
        ..Default::default()
    };
    for j in 0..=count {
        let at = a.lerp(c, j as f32 / count as f32);
        let r = if j % 6 == 0 { 0.199 } else { 0.115 };
        let foot = at.with_y(top - 0.16);
        let head = at.with_y(h + 0.12);
        iron.tube(&[foot, head], r, r * 0.91, 8);
        if j % 6 == 0 {
            for k in [top + 0.419, h - 0.447] {
                ring(b, at.with_y(k), Y, r + 0.062, 0.091, Mat::Gold);
            }
        }
    }
    b.mesh_hull(&iron, Surface::Wood);
    b.buf(Mat::Wood, mid).append(&iron, Mat4::IDENTITY);
    let ledge = width + n.abs() * (thick + 0.15) + Y * 0.28;
    b.solid_at(Mat::Marble, Frame3::at(mid.with_y(h)), ledge);
    rod(b, a.with_y(h - 0.32), c.with_y(h - 0.32), 0.062, BRASS);
}
fn casing(b: &mut Builder) {
    // A battered retaining wall continues the courtyard westwards.
    // The upper cornice and the patrol floor remain on opposite sides.
    let wall = vec3(134.23, 23.58, 100.221);
    b.solid(
        Mat::Stone,
        vec3(133.504, 14.62, 87.789),
        vec3(134.991, 34.078, 111.872),
    );
    frieze(b, wall + X * 0.854 + Y * 4.437, X, 23.11, 221);
    for j in 0..3 {
        let post = wall.with_z(91.23 + j as f32 * 8.87) + X * 0.81;
        art::standard(
            b,
            post + Y * 8.62,
            X,
            4.18,
            1.11,
            if j == 1 { LAPIS } else { CLAY },
        );
    }
    // The wall at the turn protects the raised corner of the gantry.
    screen(
        b,
        vec3(135.614, 16.176, 110.04),
        vec3(135.614, 16.176, 115.566),
        X,
        29.803,
        0.554,
    );
    screen(
        b,
        vec3(136.036, 23.611, 115.773),
        vec3(141.043, 23.611, 115.773),
        -Z,
        30.43,
        0.573,
    );
    screen(
        b,
        vec3(141.32, 22.638, 115.121),
        vec3(141.32, 22.638, 139.547),
        X,
        30.13,
        0.657,
    );
    screen(
        b,
        vec3(130.105, 23.198, 138.911),
        vec3(141.692, 23.198, 138.911),
        Z,
        30.39,
        0.558,
    );
    screen(
        b,
        vec3(130.027, 17.677, 138.637),
        vec3(130.027, 17.677, 145.857),
        X,
        30.412,
        0.512,
    );
    screen(
        b,
        vec3(140.268, 19.83, 110.112),
        vec3(148.757, 19.83, 110.112),
        Z,
        30.439,
        0.562,
    );
    screen(
        b,
        vec3(148.017, -9.288, 109.877),
        vec3(148.017, -9.288, 145.924),
        X,
        30.762,
        1.039,
    );
    screen(
        b,
        vec3(133.593, 19.677, 145.219),
        vec3(147.613, 19.677, 145.219),
        Z,
        30.868,
        0.638,
    );
    // The facing of the lower route reads as a row of royal niches.
    for j in 0..3 {
        let p = vec3(149.164, 22.912, 118.364 + j as f32 * 9.88);
        art::standard(
            b,
            p + Y * 4.889,
            X,
            4.691,
            1.23,
            if j == 1 { JADE } else { CANVAS },
        );
        ring(b, p - Y * 1.721, X, 1.673, 0.134, Mat::Gold);
        disk(b, p - Y * 1.721 + X * 0.118, X, 1.17);
        lamp(b, p + X * 1.272, vec3(2.746, 1.54, 0.572), 5.792);
    }
}
