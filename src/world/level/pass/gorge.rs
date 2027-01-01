//! A blue catch net beneath the hooks mounts a climbable face at each
//! end. Only the high road across the wind arcade gets a full crosswind.
use super::*;
use craftwork::{beam, gold, icicle};
pub(super) fn swing(b: &mut Builder, mid: Vec3) {
    let ring = mid + Y * 7.7;
    let top = ring + Y * 1.53;
    b.grapple_facing(ring, 5.5, top, Z);
    b.leg(Move::Swing, mid - Z * 5.4, mid + Z * 5.4);
    let low = mid - Y * 4.37;
    slab(b, low, 2.77, 5.08, 0.54, Mat::Wood);
    b.leg(Move::Walk, low - Z * 3.92, low + Z * 3.92);
    for i in -8..=8 {
        let q = low + Z * i as f32 * 0.51;
        b.buf(Mat::Wood, q)
            .tube(&[q - X * 2.76, q + X * 2.76], 0.036, 0.036, 7);
    }
    for k in [-1., 1.] {
        let rim = mid + Z * 4.74 * k;
        let face = Frame3::at(rim + Z * 0.4 * k - Y * 2.199);
        b.show_at(Mat::Wood, face, vec3(2.75, 2.12, 0.4), CEDAR);
        b.hull_at(face, vec3(2.66, 2.11, 0.377), Surface::Wood);
        b.level.walls.push(crate::world::ClimbWall {
            center: rim - Y * 2.185,
            normal: -Z * k,
            half_w: 1.76,
            half_h: 2.185,
            top_exit: true,
        });
        for i in 0..10 {
            let step = rim - Y * (i as f32 * 0.421 + 0.15) - Z * k * 0.091;
            gold(b, step - X * 1.68, step + X * 1.68, 0.064);
        }
        for i in -2..=2 {
            let cord = rim + X * i as f32 * 0.744 - Z * k * 0.069;
            craftwork::rod(b, cord, cord - Y * 4.24, 0.052, Mat::Cloth, RED);
        }
        let p = mid + X * k * 5.36;
        beam(b, p - Y * 13.45, p + Y * 10.3, 0.57, RED);
        beam(b, p - Y * 4.17, p - X * 2.33 * k + Y * 0.77, 0.29, CEDAR);
        for h in [0., 3.36, 8.65, 9.43] {
            let at = p + Y * h;
            gold(b, at - Y * 0.18, at + Y * 0.18, 0.71);
        }
        let start = p + Y * 5.73;
        beam(b, start, top - X * 0.5 * k, 0.42, TEAL);
        for i in 0..4 {
            let a = start.lerp(top, 0.1 + i as f32 * 0.09);
            icicle(b, a, 0.73 + terrain::hash(i, 55, 9) * 1.41, 0.247);
        }
        for d in [-1., 1.] {
            let a = low + X * d * 2.7 + Z * 4.61 * k;
            beam(b, a, a + Y * 4.87, 0.126, TEAL);
        }
    }
    beam(b, top - X * 6.63, top + X * 6.63, 0.41, RED);
    craftwork::roof(b, top + Y * 1.01, 7.91, 2.77, 2.36, BLUE);
}

pub(super) fn pinnacles(b: &mut Builder, p: Vec3) {
    for (i, x) in [(0, 0.), (1, 0.79), (2, -0.71)] {
        let origin = p + Z * (1.14 + i as f32 * 4.38) + X * x;
        let width = if i == 0 { 2.73 } else { 1.86 };
        slab(b, origin, width, 1.16, 0.63, Mat::Marble);
        let mut rock = Buf::default();
        rock.lathe(
            Frame3::at(origin),
            &[
                (1.49, -32.),
                (0.92, -8.47),
                (0.976, -1.6),
                (0.92, -0.34),
                (0., -0.31),
            ],
            7,
            false,
        );
        b.mesh_hull(&rock, Surface::Stone);
        b.buf(Mat::Rock, origin).append(&rock, Mat4::IDENTITY);
        if i != 2 {
            b.leg(
                Move::Jump,
                origin.with_x(p.x) + Z * 0.78,
                origin.with_x(p.x) + Z * 3.65,
            );
        }
    }
}
pub(super) fn build(b: &mut Builder) {
    // The lower, sheltered side of the arcade meets the two ends of the
    // steep route. Cross ribs leave the centre clear for a running jump.
    let a = L + Z * 23. - X * 7.24;
    let c = D - Z * 23. - X * 7.24;
    pier(
        b,
        a + X * 1.75 - Y * 0.074,
        a + X * 4.59 - Y * 0.074,
        2.61,
        None,
    );
    pier(
        b,
        c + X * 1.75 - Y * 0.074,
        c + X * 4.59 - Y * 0.074,
        2.61,
        None,
    );
    slab(b, a, 1.78, 1.35, 0.62, Mat::Stone);
    slab(b, c, 1.78, 1.35, 0.62, Mat::Stone);
    stair(b, a + Z * 1.35, c - Z * 1.35, 3.58, Mat::Stone);
    for (i, s) in [0., 0.35, 0.7, 1.].into_iter().enumerate() {
        let p = a.lerp(c, s) - X * 2.13;
        beam(b, p - Y * 8., p + Y * 5., 0.42, CEDAR);
        craftwork::lantern(b, p + Y * 4.1 + X * 0.76, 0.72, i % 2 == 0);
    }
    let end = M - X * 19.5 + Y * 0.51;
    slab(b, end, 2.85, 3., 3.21, Mat::Marble);
    // The tip of a broken bracket is the only place to take off.
    slab(
        b,
        M - X * 13.04 + Y * 0.076,
        1.12,
        1.33,
        0.67,
        Mat::StoneDeep,
    );
    beam(
        b,
        M - X * 11.2 - Y * 3.97,
        M - X * 13.82 - Y * 0.61,
        0.226,
        RED,
    );
    b.leg(Move::Jump, M - X * 13.76 + Y * 0.076, end + X * 2.37);
    for (q, d) in [
        (J + Z * 17.1, Z),
        (L + Z * 20., Z),
        (D + Z * 20., Z),
        (M + Z * 14., Z),
    ] {
        for k in [-1., 1.] {
            let post = q + X * 3.97 * k;
            beam(b, post - Y * 13., post + Y * 6.36, 0.35, RED);
            gold(b, post + Y * 5., post + Y * 5.29, 0.41);
            icicle(b, post + Y * 5.4 + d * 0.67, 1.85, 0.19);
        }
    }
}
