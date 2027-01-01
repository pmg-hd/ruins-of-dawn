//! Landings connect through a short stair, a break in the ice or a
//! working piece of machinery. The two chimneys share a lower balcony.
use super::*;
use craftwork::{beam, gold, roof};
const T: Vec3 = vec3(0., 17., 58.);

// Split the visible surface at the edges of the joists. Each board has
// an individually worn lip. Its corners follow the bevel of the court.
// The solid deck underneath is continuous so feet cannot catch a seam.
fn boards(b: &mut Builder, p: Vec3, w: f32, d: f32, cut: f32) {
    let rows = (d * 3.84).ceil() as i32;
    let outer = |z: f32| w - (z.abs() + cut - d).max(0.);
    let step = d * 2. / rows as f32;
    for row in 0..rows {
        let z = (row as f32 + 0.5) * step - d;
        let left = z - step * 0.5;
        let right = z + step * 0.5;
        let joints = if row % 2 == 1 { 5 } else { 4 };
        for i in 0..joints {
            let f = terrain::hash(row, i, p.x as i32 + p.z as i32);
            let g = b.buf(Mat::Wood, p);
            let a = if i == 0 {
                -1.
            } else {
                2. * (i as f32) / joints as f32 - 1.
            };
            let c = if i + 1 == joints {
                1.
            } else {
                2. * ((i + 1) as f32) / joints as f32 - 1.
            };
            let x = |r: f32, h: f32| {
                if r.abs() == 1. {
                    r * outer(h)
                } else {
                    r * outer(z)
                }
            };
            let shape = [(a, left), (a, right), (c, right), (c, left)];
            let low = shape.map(|(r, h)| p + vec3(x(r, h), -0.021, h));
            let high = shape.map(|(r, h)| {
                p + vec3(
                    x(r, h) + if r == a { 0.031 } else { -0.031 },
                    0.009 + f * 0.011,
                    h + (z - h) * 0.088,
                )
            });
            let tone = if row <= 1 || row + 2 >= rows {
                CEDAR
            } else if row == 2 || row + 3 == rows {
                TEAL
            } else {
                vec3(1., 0.88, 0.77)
            };
            g.tint = tone * (0.72 + 0.39 * f);
            let uv = |v: Vec3| [v.z * 1.17 + 9. * f, v.x * 0.54 + 7. * f];
            g.quad(high, Y, high.map(uv), [1., 1., 1., 1.]);
            for k in 0..4 {
                let n = (k + 1) % 4;
                let q = [low[k], low[n], high[n], high[k]];
                let normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize();
                g.quad(q, normal, q.map(uv), [0.41, 0.41, 0.92, 0.92]);
            }
            g.tint = Vec3::ONE;
            if row % 3 == 0 {
                for pt in [
                    high[0].lerp(high[1], 0.5) + X * 0.15,
                    high[2].lerp(high[3], 0.5) - X * 0.15,
                ] {
                    b.buf(Mat::Trim, p).lathe(
                        Frame3::at(pt),
                        &[(0.053, -0.007), (0.046, 0.012), (0., 0.021)],
                        6,
                        true,
                    );
                }
            }
        }
    }
}

fn court(b: &mut Builder, p: Vec3, w: f32, d: f32, m: Mat, cut: f32) {
    // A single dressed eight-sided curb. The corners leave the ledge and
    // the printed trim at precisely the same angle as the walkable lip.
    let poly = [
        (-w, -d + cut),
        (-w, d - cut),
        (-w + cut, d),
        (w - cut, d),
        (w, d - cut),
        (w, -d + cut),
        (w - cut, -d),
        (-w + cut, -d),
    ]
    .map(|(x, z)| p + vec3(x, 0., z));
    let mut floor = Buf::default();
    let mut sides = Buf::default();
    let depth = if m == Mat::Wood { 1.36 } else { 3.42 };
    for i in 0..8 {
        let a = poly[i];
        let c = poly[(i + 1) % 8];
        let r = a.lerp(p, 0.5);
        let q = c.lerp(p, 0.5);
        let uv = |a: Vec3| [a.x * 0.285, a.z * 0.285];
        let row = [a, c, q, r];
        floor.quad(row, Y, row.map(uv), [0.93, 0.93, 1., 1.]);
        let normal = Y;
        // Explicit triangles at the centre avoid a duplicate vertex or seam.
        let v = floor.vert(r, normal, uv(r), Vec3::ONE, 0.);
        let w = floor.vert(q, normal, uv(q), Vec3::ONE, 0.);
        let u = floor.vert(p, normal, uv(p), Vec3::ONE, 0.);
        floor.tri(v, w, u);
        let n = (c - a).cross(Y).normalize();
        let base = Y * depth;
        let len = a.distance(c) * 0.28;
        sides.quad(
            [a - base, c - base, c, a],
            n,
            [[0., 0.], [len, 0.], [len, 1.], [0., 1.]],
            [0.57, 0.57, 1., 1.],
        );
        let off = -Y * 0.39 + n * 0.013;
        let along = (c - a).normalize();
        let (a, c) = (a + along * 0.196, c - along * 0.196);
        b.buf(Mat::Wood, p).tube(&[a + off, c + off], 0.18, 0.18, 7);
        if i % 2 == 1 {
            gold(b, a + off - Y * 0.32, c + off - Y * 0.32, 0.059);
        }
    }
    if m == Mat::Wood {
        b.mesh_hull(&floor, Surface::Wood);
        // Blackened subfloor closes the join where a board meets a
        // mitred corner and remains visible in the deep seams.
        let mut under = Buf::default();
        under.append(&floor, Mat4::from_translation(-Y * 0.069));
        b.buf(Mat::StoneDeep, p).append(&under, Mat4::IDENTITY);
        boards(b, p, w, d, cut);
    } else {
        b.mesh_hull(&floor, Surface::Stone);
        b.buf(m, p).append(&floor, Mat4::IDENTITY);
    }
    let (material, surface) = if m == Mat::Wood {
        (Mat::Wood, Surface::Wood)
    } else {
        (Mat::StoneDeep, Surface::Stone)
    };
    b.mesh_hull(&sides, surface);
    b.buf(material, p).append(&sides, Mat4::IDENTITY);
    b.leg(Move::Walk, p - Z * 1.86, p);
}
pub(super) fn build(b: &mut Builder) {
    for (p, w, d, m, cut) in [
        (A, 11., 12., Mat::Marble, 4.1),
        (J, 13.8, 12., Mat::Paving, 4.72),
        (B, 15., 13., Mat::PavingDeep, 6.),
        (T, 10., 9., Mat::Wood, 4.08),
        (K, 14., 13., Mat::Paving, 3.65),
        (L, 15., 13., Mat::Wood, 4.4),
        (C, 12., 12., Mat::Stone, 4.76),
        (D, 12., 12., Mat::Marble, 4.96),
        (M, 12., 13., Mat::PavingDeep, 3.9),
        (N, 12., 13., Mat::Wood, 4.99),
        (E, 16., 15., Mat::Paving, 5.83),
        (F, 14., 13., Mat::Marble, 5.34),
        (G, 10., 10., Mat::Wood, 3.76),
        (O, 15., 13., Mat::PavingDeep, 5.92),
        (H, 12., 12., Mat::Stone, 5.44),
    ] {
        court(b, p, w, d, m, cut);
        foundation::footing(b, p, w, d, cut);
    }
    stair(b, A + Z * 12., J - Z * 23., 7.34, Mat::StoneDeep);
    // Two short leaps with the split between them clear of the take-off.
    slab(b, J - Z * 22., 3.72, 1.02, 0.7, Mat::Marble);
    slab(b, J - Z * 16.5 + X * 0.84, 2.23, 1.59, 1.76, Mat::StoneDeep);
    for z in [-21.24, -15.13] {
        let c = J + Z * z;
        b.leg(Move::Jump, c, c + Z * 3.31);
    }
    for k in [-1., 1.] {
        beam(
            b,
            J + vec3(k * 1.64, -17., -16.),
            J + vec3(k * 1.64, -1., -16.),
            0.42,
            CEDAR,
        );
    }
    stair(b, J + Z * 12., vec3(0., 14., -32.), 6.71, Mat::Stone);
    pier(
        b,
        vec3(0., 14., -32.),
        vec3(0., 14., -20.),
        5.67,
        Some(BellRope),
    );
    pier(b, vec3(0., 14., -20.), B - Z * 13., 6.71, None);
    for (x, k, wing, key) in [(-X, K, C, Heat), (X, L, D, Vent)] {
        let foot = B + x * 15.;
        let top = (B + x * 26.).with_y(k.y);
        stair(b, foot, top, 6.7, Mat::Stone);
        let lip = k - x * if k == L { 15. } else { 14. };
        if k == L {
            pier(b, top, lip, 5.31, None);
        } else {
            // Hay workers have a second, narrower path behind a snow fence.
            pier(b, top, lip, 4.76, None);
            let corner = top - X * 4.41;
            let other = lip + X * 4.75;
            pier(
                b,
                corner - Z * 2.39 - Y * 0.092,
                corner - Z * 7.78 - Y * 0.092,
                3.11,
                None,
            );
            pier(
                b,
                corner + X * 1.55 - Z * 9.3,
                other - X * 1.55 - Z * 9.3,
                3.05,
                None,
            );
            pier(
                b,
                other - Z * 2.39 - Y * 0.092,
                other - Z * 7.78 - Y * 0.092,
                3.11,
                None,
            );
        }
        let low = T + x * 10.;
        let high = (T + x * 26.).with_y(wing.y);
        stair(b, low, high, 5.6, Mat::Wood);
        pier(b, high, T.with_y(wing.y) + x * 35., 5.32, None);
        pier(
            b,
            T.with_y(wing.y) + x * 35.,
            T.with_y(wing.y) + x * 46.,
            5.,
            Some(key),
        );
        pier(b, T.with_y(wing.y) + x * 46., wing - x * 12., 5.31, None);
        let shoulder = if k == K { M } else { N };
        let start = E + x * 16.;
        let back = shoulder - x * 12.;
        let valve = if k == K { Trap } else { Flue };
        pier(b, start, start + x * 14., 5.47, None);
        pier(b, start + x * 14., start + x * 25., 5.12, Some(valve));
        stair(b, start + x * 25., back, 5.67, Mat::Stone);
    }
    // Roofed gallery back to the temple.
    stair(b, B + Z * 13., T - Z * 34., 5.87, Mat::Stone);
    pier(b, T - Z * 34., T - Z * 9., 5.45, None);
    roof(b, T - Z * 21.65 + Y * 6.4, 4.53, 12.26, 1.78, TEAL);
    // Hearth and kitchen. The eastern path breaks into a wind walk.
    stair(b, K + Z * 13., C - Z * 35., 6.17, Mat::Wood);
    pier(b, C - Z * 35., C - Z * 23., 5.23, Some(Stove));
    pier(b, C - Z * 23., C - Z * 12., 6.19, None);
    stair(b, C + Z * 12., M - Z * 31., 5.92, Mat::Stone);
    pier(b, M - Z * 31., M - Z * 20., 5.06, Some(Heat));
    pier(b, M - Z * 20., M - Z * 13., 5.53, None);
    pier(b, L + Z * 13., L + Z * 23., 5.21, Some(Cloth));
    stair(b, L + Z * 23., D - Z * 23., 5.3, Mat::Wood);
    pier(b, D - Z * 23., D - Z * 21.64, 5.1, None);
    gorge::swing(b, D - Z * 16.82);
    pier(b, D + Z * 12., D + Z * 22., 4.9, Some(Vent));
    stair(b, D + Z * 22., N - Z * 24., 5.2, Mat::Stone);
    gorge::pinnacles(b, N - Z * 24.);
    // The upper stair wraps behind the wheel on its west cheek.
    let toe = E - X * 6.4 + Z * 15.;
    let foot = toe + Z * 10.6 + Y * 8.8;
    stair(b, toe, foot, 5.92, Mat::StoneDeep);
    pier(b, foot, foot + Z * 11., 5.08, Some(Thaw));
    let lip = F - X * 6.4 - Z * 13.;
    stair(b, foot + Z * 11., lip, 5.36, Mat::Stone);
    // West maintenance walk, accessible before committing to the east ride.
    stair(b, F - X * 14., G + X * 10., 4.43, Mat::Wood);
    let first = M + Z * 13.;
    stair(b, first, first + Z * 12. + Y * 6., 4.32, Mat::Wood);
    pier(
        b,
        first + Z * 12. + Y * 6.,
        first + Z * 24. + Y * 6.,
        4.26,
        Some(Ladder),
    );
    stair(
        b,
        first + Z * 24. + Y * 6.,
        G - Z * 10. - X * 1.93,
        4.68,
        Mat::Wood,
    );
    // Final horn can only be reached once the clappers are recoupled.
    pier(b, O + Z * 13., O + Z * 24., 5.84, Some(BellStop));
    stair(b, O + Z * 24., H - Z * 24., 6.22, Mat::StoneDeep);
    pier(b, H - Z * 24., H - Z * 21.64, 5.08, None);
    gorge::swing(b, H - Z * 16.82);
}
