//! Bilge gates. A stone caisson must sit in each drain channel at once.
//! Both rails have room for a second approach from the far side.
use super::*;
use stone::*;
pub(super) fn build(b: &mut Builder) {
    let half = super::super::temple::BLOCK_HALF;
    for s in [-1., 1.] {
        let start = D + X * (4.32 * s) - Z * (4.3 * s);
        let end = D + X * (4.32 * s) + Z * (4.3 * s);
        let home = start + Y * half.y;
        let col = b.hull(home - half, home + half, Surface::Stone);
        b.footprints.pop();
        b.level.blocks.push(BlockDef { home, half, col });
        b.level.plates.push(PlateDef {
            pos: end,
            half: 0.9,
        });
        b.level.block_zones.push(Aabb::new(
            start.min(end) - X * 0.063 - Y,
            start.max(end) + X * 0.063 + Y * 3.,
        ));
        for dir in [1., -1.] {
            let side = X * (half.x + 0.11) * dir;
            rod(
                b,
                Mat::Gold,
                start + side - Z * 0.65 * s,
                end + side + Z * 0.95 * s,
                0.084,
                WHITE,
            );
        }
        for i in 0..6 {
            let q = start.lerp(end, i as f32 / 6. + 0.067);
            for k in [-1., 1.] {
                rod(
                    b,
                    Mat::Marble,
                    q + X * 0.63 * k,
                    q + Z * 0.456 * s,
                    0.067,
                    SEA,
                );
            }
        }
        ring(b.buf(Mat::Gold, end), end + Y * 0.026, Y, 1.16, 0.085, 24);
        ring(b.buf(Mat::Marble, end), end + Y * 0.039, Y, 0.92, 0.084, 24);
        let t = end + Z * 5.66 * s;
        heights::wheel(b, t + Y * 3.27, Z, 3.54, Diversion, true);
        for k in [-1., 1.] {
            let point = t + Z * (k * 1.19);
            beam(b, point - Y * 4.71, point + Y * 3.51, 0.226, WHITE);
            buoy(b, point + Y * 4., false);
        }
    }
    b.level.rules.plates = Some((Diversion, Some(Diversion)));
}
