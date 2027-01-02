//! The firebox and the drying house share one flue. From the lower
//! couplings the player can follow both copper shafts into the loft.
use super::*;
use craftwork::{beam, circle, gold, lamp, lantern, rod, roof};

const FLOOR: f32 = 17.061;
const LOFT: f32 = 23.68;
const ASH: Vec3 = vec3(0.57, 0.51, 0.53);
const BONE: Vec3 = vec3(1., 0.923, 0.715);

pub(super) fn valve(i: usize) -> Vec3 {
    vec3(K.x + (i as f32 - 1.5) * 3.12, LOFT, -13.871)
}

fn box_at(b: &mut Builder, p: Vec3, h: Vec3, m: Mat, dye: Vec3) {
    b.show_at(m, Frame3::at(p), h, dye);
    b.hull_at(
        Frame3::at(p),
        h - Vec3::splat(0.022),
        if m == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
}

fn shell(b: &mut Builder) {
    let low = vec3(-64., FLOOR, -23.582);
    slab(b, low, 13.816, 10.652, 43.141, Mat::PavingDeep);
    // Rammed earth with a stone plinth, ash blackening below the eaves.
    for (p, w) in [
        (vec3(-77.348, FLOOR, -23.775), vec3(0.491, 0., 10.058)),
        (vec3(-50.654, FLOOR, -23.775), vec3(0.487, 0., 10.047)),
        (vec3(-64., FLOOR, -33.712), vec3(13.751, 0., 0.493)),
    ] {
        box_at(b, p + Y * 6.973, w + Y * 7.134, Mat::Plaster, BONE);
        for (dy, h, col, mat) in [
            (0.721, 0.87, ASH, Mat::StoneDeep),
            (1.69, 0.141, RED, Mat::Wood),
            (9.627, 0.24, CEDAR, Mat::Wood),
            (10.61, 0.44, TEAL, Mat::Trim),
        ] {
            let trim = w + w.normalize_or_zero() * -0.244 + vec3(0.124, h, 0.124);
            b.show_at(mat, Frame3::at(p + Y * dy), trim, col);
        }
        for a in [-0.903, -0.412, 0.13, 0.711] {
            let q = p + w * a;
            beam(b, q - Y * 0.32, q + Y * 14.42, 0.729, CEDAR);
        }
    }
    let top = low.with_y(31.218);
    roof(b, top, 15.442, 12.531, 4.29, RED);
    for z in [-14.61, -21.41, -30.88] {
        let q = top.with_z(z) - Y * 0.43;
        beam(b, q - X * 13.846, q + X * 13.846, 0.473, TEAL);
        for k in [-1., 1.] {
            let a = q + X * 12.273 * k;
            beam(b, a.with_y(-25.), a + Y * 0.89, 0.39, RED);
            beam(b, a - Y * 2.16, a - X * 2.84 * k, 0.276, CEDAR);
            gold(b, a - Y * 2.65, a - Y * 2.262, 0.46);
            lantern(b, a - X * 1.172 * k - Y * 1.81, 1.064, true);
        }
    }
    // An open grille at the rear holds the glowing kiln doors and the
    // embossed copper brake wheels. Walk under the transfer gallery.
    for (i, x) in [-67.93, -64., -60.07].into_iter().enumerate() {
        let p = vec3(x, FLOOR, -31.485);
        // Only the flat of the lintel above the kiln door takes a foot.
        let lintel = Frame3::at(p + Y * 3.516);
        b.show_at(Mat::StoneDeep, lintel, vec3(1.84, 3.619, 1.429), ASH);
        b.hull_at(lintel, vec3(1.758, 3.597, 1.347), Surface::Stone);
        let a = p + Y * 2.19 + Z * 1.461;
        circle(b.buf(Mat::Gold, a), a, Z, 1.341, 0.12, 27);
        let g = b.buf(Mat::Ember, a);
        g.tint = vec3(1., 0.304, 0.082);
        g.tube(&[a - Z * 0.224, a + Z * 0.048], 1.211, 1.181, 21);
        g.tint = Vec3::ONE;
        for k in -3..=3 {
            let t = k as f32 * 0.314;
            let h = (1.331f32.powi(2) - t * t).sqrt();
            let q = a + X * t + Z * 0.12;
            rod(b, q - Y * h, q + Y * h, 0.061, Mat::Trim, CEDAR);
        }
        if i != 1 {
            lamp(b, a + Z * 1.211, vec3(3.69, 1.225, 0.408), 6.411);
        }
    }
}

fn drive(b: &mut Builder) {
    let center = vec3(-71.776, FLOOR, -18.236);
    // A crouch under the drive leads to the broad maintenance ladder.
    // Losing the jump above it deposits Kaia on the workshop floor.
    let axle = center + Y * 1.593;
    beam(b, axle - X * 4.9, axle + X * 3.879, 0.286, TEAL);
    for sign in [-1., 1.] {
        for i in 0..5 {
            let p = axle + X * sign * (1.228 + 0.237 * i as f32);
            gold(b, p, p + X * 0.098, 0.316);
        }
    }
    for k in [-1., 1.] {
        let a = axle + X * 2.815 * k;
        box_at(b, a - Y * 0.328, vec3(0.47, 1.512, 0.619), Mat::Stone, ASH);
        gold(b, a - X * 0.632, a + X * 0.641, 0.447);
        let w = a + X * k * 0.731;
        // The wheel has a solid backing. Its belt runs up to the
        // underside of the deck, clear of the crouching lane.
        let hub = w + X * k * 0.044;
        // Seat the wheel in a stone cradle. The axle overhangs the
        // middle lane, but neither rim can be walked through from below.
        box_at(
            b,
            hub - Y * 0.857 - X * k * 0.054,
            vec3(0.382, 0.916, 1.624),
            Mat::StoneDeep,
            ASH,
        );
        box_at(
            b,
            hub + Y * 0.414 - X * k * 0.137,
            vec3(0.249, 0.602, 1.581),
            Mat::Stone,
            BONE,
        );
        let mut backing = Buf {
            tint: ASH,
            ..Default::default()
        };
        backing.tube(&[hub - X * 0.248, hub + X * 0.248], 1.425, 1.425, 24);
        b.mesh_hull(&backing, Surface::Stone);
        b.buf(Mat::StoneDeep, hub).append(&backing, Mat4::IDENTITY);
        circle(
            b.buf(Mat::Trim, w + X * k * 0.093),
            w + X * k * 0.093,
            X,
            1.405,
            0.137,
            28,
        );
        for j in 0..5 {
            let theta = PI * j as f32 / 5.;
            let d = (Y * theta.cos() + Z * theta.sin()) * 1.395;
            gold(b, w - d, w + d, 0.071);
        }
        let t = w - Z * 1.416;
        beam(b, t, t.with_y(LOFT - 0.34), 0.089, CEDAR);
    }
    let back = vec3(-71.776, LOFT, -29.413);
    slab(b, back, 3.531, 3.419, 7.639, Mat::Stone);
    rescue::ladder(b, back.with_z(-23.546), Z, LOFT - FLOOR);
    let lip = back.with_z(-24.807);
    slab(b, lip, 2.36, 1.193, 0.687, Mat::Wood);
    let front = vec3(-64.435, LOFT, -16.003);
    slab(b, front, 10.497, 4.321, 0.884, Mat::Wood);
    b.leg(Move::Jump, lip + Z * 1.082, front - X * 7.33 - Z * 4.202);
    // The second entrance goes around the flywheel on the east side.
    let high = vec3(-56.71, LOFT, -17.269);
    rescue::ladder(b, high + Z * 5.684, Z, LOFT - FLOOR);
    // A fixed course above the braces makes the direction of the first
    // jump legible looking back as well as from the ladder.
    for (x, z) in [
        (-75.233, -19.73),
        (-67.582, -19.821),
        (-59.431, -18.509),
        (-54.178, -14.802),
        (-74.813, -12.185),
    ] {
        let a = vec3(x, LOFT, z);
        beam(b, a - Y * 8.21, a + Y * 0.797, 0.318, RED);
        gold(b, a + Y * 0.43, a + Y * 0.621, 0.403);
        beam(
            b,
            a - Y * 3.42,
            a.with_x(x + (if x < -64. { 1.951 } else { -1.951 })) - Y * 0.816,
            0.23,
            CEDAR,
        );
    }
    for i in 1..=2 {
        let q = valve(i) + Z * 0.824;
        let a = stove::SOCKET[i] - Z * 0.619;
        let d = if i == 1 { -X } else { X };
        let top = a + Y * 3.445 + d * 1.71;
        let mid = top.with_z(q.z);
        let bottom = q + Y * 0.913;
        for (from, to) in [(a, top), (top, mid), (mid, bottom)] {
            // It is possible to land on a control from the crossbeam.
            // The spindle and the two long runs are solid copper.
            let mut shaft = Buf {
                tint: CEDAR,
                ..Default::default()
            };
            shaft.tube(&[from, to], 0.172, 0.172, 12);
            b.mesh_hull(&shaft, Surface::Stone);
            b.buf(Mat::Trim, from).append(&shaft, Mat4::IDENTITY);
            for f in [0.031, 0.492, 0.917] {
                let p = from.lerp(to, f);
                gold(b, p, p + (to - from).normalize() * 0.229, 0.238);
            }
        }
        let spool = mid + Z * 0.22;
        circle(b.buf(Mat::Gold, spool), spool, Z, 0.669, 0.094, 20);
        rod(b, spool - X * 0.57, spool + X * 0.57, 0.08, Mat::Trim, TEAL);
        rod(b, spool - Y * 0.57, spool + Y * 0.57, 0.08, Mat::Trim, TEAL);
    }
}

pub(super) fn build(b: &mut Builder) {
    shell(b);
    drive(b);
    b.inscription(vec3(-72.59, 17., -1.683), X, "reading.pass_fire");
}
