//! Four small settlements share the central complex. The routes are
//! folded back on themselves so a new terrace overlooks the last choice.
use super::super::shapes::Buf;
use super::*;
use crate::world::{SpawnKind, Watch};

mod flood;
mod gorge;
mod oasis;
mod pyramid;

pub(super) const BRIDGE: Vec3 = vec3(-3., 21., 163.);
pub(super) const PADS: [Vec3; 2] = [vec3(-18., 14.2, 144.6), vec3(-8., 27.1, 166.6)];
pub(super) const WEIGHTS: [Flag; 2] = [SouthLotus, NorthLotus];
pub(super) const TREADLES: [(Vec3, Flag); 3] = [
    (PADS[0], SouthLotus),
    (PADS[1], NorthLotus),
    (vec3(-63., 6., 61.6), SphinxWon),
];

pub(super) fn build(b: &mut Builder) {
    // Keep the old return stairs and deed names. A later checkpoint
    // from the earlier campaign may already be beyond one of these.
    b.level.rules.joins.extend([
        (vec![DartTwo], LotusWon),
        (vec![SouthLotus, NorthLotus], ZenithWon),
        (vec![Drain], BasinWon),
        (vec![Lid], TerraceWon),
        (vec![DartOne], SphinxWon),
        (vec![Shadow], ZenithWon),
        (vec![Lid], FloodWon),
        (vec![Oar], PyramidWon),
    ]);
    gorge::build(b);
    oasis::build(b);
    flood::build(b);
    pyramid::build(b);
}

fn ordered(a: f32, c: f32) -> (f32, f32) {
    (a.min(c), a.max(c))
}
fn stone(b: &mut Builder, x: (f32, f32), z: (f32, f32), top: f32, mat: Mat) {
    b.solid(mat, vec3(x.0, -11.23, z.0), vec3(x.1, top, z.1));
}

// End walls have real thickness. Deep apertures are framed by the
// continuations of the face. They can be seen from either side.
fn throat(b: &mut Builder, p: Vec3, d: Vec3, key: Flag) {
    let s = Y.cross(d);
    for k in [-1., 1.] {
        let a = p + s * 2.51 * k - d * 0.91 - Y * 0.43;
        let c = p + s * 6.17 * k + d * 0.91 + Y * 10.21;
        b.solid(Mat::Stone, a.min(c), a.max(c));
        let toe = p + s * k * 2.97 - d * 1.13;
        let mut f = Buf::default();
        f.lathe(
            Frame3::at(toe),
            &[
                (0.66, -0.24),
                (0.58, 0.43),
                (0.42, 0.58),
                (0.36, 6.1),
                (0.58, 6.38),
                (0.68, 6.95),
                (0., 6.95),
            ],
            12,
            true,
        );
        b.mesh_hull(&f, Surface::Stone);
        b.buf(Mat::Marble, toe).append(&f, Mat4::IDENTITY);
        for t in [0.65, 5.78, 6.19] {
            b.buf(Mat::Gold, toe)
                .cylinder(Frame3::at(toe + Y * t), 0.436, 0.438, 0.11, 12);
        }
    }
    let cap = p + Y * 8.62;
    b.solid_at(
        Mat::StoneDeep,
        Frame3::at(cap),
        s.abs() * 6.22 + d.abs() * 1.37 + Y * 1.61,
    );
    tint(
        b,
        cap + Y * 1.32,
        s.abs() * 6.16 + d.abs() * 1.45 + Y * 0.117,
        JADE,
    );
    disk(b, cap - d * 1.41, -d, 1.06);
    door(b, p, d.z != 0., 5., 7., key);
}

fn pad(b: &mut Builder, key: Flag, dir: Vec3) {
    let &(at, _) = TREADLES.iter().find(|(_, k)| *k == key).unwrap();
    slab(b, at + Y * 0.087, vec3(1.36, 0.1, 1.32), -Y * 0.157, key);
    let side = Y.cross(dir);
    for sign in [-1., 1.] {
        let a = at + side * sign * 1.48;
        rod(b, a - dir * 1.32, a + dir * 1.32, 0.063, BRASS);
        let post = at + dir * 1.87 + side * sign * 1.31;
        b.buf(Mat::Gold, post).lathe(
            Frame3::at(post),
            &[
                (0.34, -0.17),
                (0.31, 0.23),
                (0.16, 0.49),
                (0.2, 0.56),
                (0., 0.59),
            ],
            10,
            true,
        );
        b.hull_at(
            Frame3::at(post + Y * 0.25),
            vec3(0.22, 0.28, 0.22),
            Surface::Stone,
        );
        stud(b, post + Y * 0.53, Y, 0.173);
    }
}

fn sentry(b: &mut Builder, a: Vec3, c: Vec3, kind: SpawnKind, zone: u32) {
    b.sentry(kind, a, zone, Watch::Round(a, c));
    b.trigger(
        Aabb::new(a.min(c) - vec3(19., 3., 17.), a.max(c) + vec3(19., 5., 17.)),
        Action::Wake(zone),
    );
}

fn floor(b: &mut Builder, a: Vec3, c: Vec3) {
    let (lo, hi) = (a.min(c), a.max(c));
    tile(b, (lo.x, hi.x), (lo.z, hi.z), a.y);
}

fn crossing(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3) {
    let mid = p + d * 5.;
    // Return steps occupy one bank only. A miss leaves the far wall 4m high.
    floor(b, p - s * 6. - Y * 4., p + d * 10. + s * 3. - Y * 4.);
    stair(b, p + s * 4.5, p + d * 7. + s * 4.5 - Y * 4., 3.);
    floor(
        b,
        p + d * 7. + s * 3. - Y * 4.,
        p + d * 10. + s * 6. - Y * 4.,
    );
    let anchor = mid + Y * 9.3;
    rod(b, anchor - s * 6., anchor + s * 6., 0.32, INK);
    b.grapple_facing(mid + Y * 7.7, 5.5, anchor, d);
    // A ledge between two crossings can only return to its own takeoff.
    b.leg(Move::Walk, p - d * 2., p - d * 0.3);
    b.leg(Move::Swing, p - d * 0.3, p + d * 10.4);
    for t in [0., 10.] {
        let at = p + d * t;
        stud(b, at - Y * 0.22, if t == 0. { d } else { -d }, 0.18);
    }
    b.item(Pickup::Gem, p + d * 8. + s * 4.5 - Y * 3.45);
}

// Staggered remnants of the funeral way. The low sand bed leads back
// under the first jump, to a flight cut into the right bank.
fn broken(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3, stepped: bool) {
    floor(b, p - s * 6. - Y * 4., p + d * 26. + s * 6. - Y * 4.);
    stair(b, p + s * 4.7, p + d * 7. + s * 4.7 - Y * 4., 2.6);
    for (a, c, l, r) in [
        (2.6, 9., -5., 1.),
        (11.6, 17., -1., 5.),
        (19.6, 23.4, -4., 1.),
    ] {
        let height = if stepped {
            if a < 10. {
                0.34
            } else if a < 18. {
                0.69
            } else {
                0.38
            }
        } else {
            0.
        };
        let u = p + d * a + s * l + Y * height;
        let v = p + d * c + s * r + Y * height;
        b.solid(Mat::Marble, u.min(v) - Y * 4.1, u.max(v));
        let m = (u + v) * 0.5;
        let half = (u - v).abs() * 0.5;
        tint(b, m - Y * 0.35, half + vec3(0.053, 0.085, 0.053), LAPIS);
        b.item(Pickup::Gem, m + Y * 0.55);
    }
}

fn scales_bridge(b: &mut Builder, p: Vec3, d: Vec3, s: Vec3) {
    floor(b, p - s * 6. - Y * 4., p + d * 26. + s * 6. - Y * 4.);
    stair(b, p + s * 4.7, p + d * 7. + s * 4.7 - Y * 4., 2.6);
    for (i, flag) in WEIGHTS.into_iter().enumerate() {
        let pad = PADS[i];
        let color = if i == 0 { JADE } else { CLAY };
        let half = vec3(1.36, 0.1, 1.3);
        slab(b, pad + Y * 0.08, half, -Y * 0.15, flag);
        let edge = pad + X * 1.73;
        for k in 0..=i {
            stud(
                b,
                edge + Y * 0.023 + Z * (k as f32 - 0.5 * i as f32) * 0.54,
                Y,
                0.21,
            );
        }
        tint(
            b,
            pad - X * 1.63 + Y * 0.024,
            vec3(0.22, 0.019, 0.66),
            color,
        );
        let mid = p + d * (6.5 + 13. * i as f32);
        let top = mid + Y * 8.7;
        rod(b, top - s * 6., top + s * 6., 0.23, color);
        for sign in [-1., 1.] {
            let at = top + s * sign * 2.15;
            rod(b, at, at - Y * 12.6, 0.087, color);
            b.hull(
                at - vec3(0.09, 12.6, 0.09),
                at + vec3(0.09, 0., 0.09),
                Surface::Wood,
            );
        }
        disk(b, top - d * 0.31, -d, 0.86);
        slab(b, mid - Y * 4.3, vec3(6.40, 0.31, 2.45), Y * 3.99, flag);
    }
}
