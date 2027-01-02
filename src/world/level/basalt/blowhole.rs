//! A fossil blowhole beside the jetty. The rope scales are visible
//! through the water at both ends. Light on the broken ring below the
//! first arch points across the submerged dogleg, not at the blind wall.
use super::*;
use shelf::{foot, ladder};
use works::{pipe, porthole};

const SEA_GLASS: Vec3 = vec3(0.122, 0.512, 0.559);
const RUST: Vec3 = vec3(0.728, 0.253, 0.107);
const BED: f32 = -1.317;
const SURFACE: f32 = 5.62;
const LAND: f32 = 11.324;

// Two fans of vitreous basalt are part of the cave, not obstacles
// painted on its walls. Their six faces take the same light as the floor.
fn comb(b: &mut Builder, base: Vec3, along: Vec3, n: i32, seed: i32) {
    for i in 0..n {
        let t = terrain::hash(seed, i, 815);
        let p = base + along * 1.894 * (i as f32 + t * 0.24);
        let r = 0.887 + 0.349 * t;
        let h = 2.369 + 4.367 * terrain::hash(i, seed, 43);
        let f = Frame3::yaw(p, t * 0.28 + 0.046);
        let mut g = Buf {
            tint: INK.lerp(SEA_GLASS, t * 0.783),
            ..Default::default()
        };
        g.lathe(
            f,
            &[
                (r * 1.092, -1.361),
                (r, h - 0.746),
                (r * 0.867, h - 0.118),
                (r * 0.762, h),
                (0., h),
            ],
            6,
            false,
        );
        cast(b, Mat::Rock, p, &g);
        let mut trim = Buf {
            tint: SHALE.lerp(JADE, t * 0.691),
            ..Default::default()
        };
        trim.lathe(
            f,
            &[
                (r * 1.029, h - 1.193),
                (r * 1.051, h - 1.076),
                (r * 1.003, h - 0.862),
            ],
            6,
            false,
        );
        cast(b, Mat::Marble, p, &trim);
    }
}

// A vein of bottle-green glass runs across the sill, with its ends
// polished by the tide. The diver sees the same facets from below.
fn tide_marks(b: &mut Builder) {
    for j in 0..12 {
        let s = terrain::hash(293, j, 357);
        let r = 0.684 + s * 0.422;
        let x = -53.203 + j as f32 * 1.631;
        let low = 2.641 + 0.339 * s;
        let start = vec3(x, low, -117.821 - s * 0.126);
        let mark = SURFACE - low;
        let h = 9.816 + 1.758 * (x * 0.771).sin() + s * 1.466;
        let at = Frame3::yaw(start, s * 0.376);
        let mut shaft = Buf {
            tint: FLINT.lerp(SEA_GLASS, s * 0.481),
            ..Default::default()
        };
        let flat = (x + 39.751).abs() < 1.389;
        if flat {
            continue;
        }
        shaft.lathe(
            at,
            &[
                (0., 0.),
                (r * 0.591, 0.209),
                (r * 0.88, 0.595),
                (r * 0.982, mark - 0.222),
                (r * 1.022, mark + 0.741),
                (r * 0.894, h - 1.109),
                (r * 0.684, h - 0.053),
                (0., h),
            ],
            6,
            false,
        );
        cast(b, Mat::Rock, start, &shaft);
        let mut line = Buf {
            tint: SHALE.lerp(SALT, s),
            ..Default::default()
        };
        for (alt, k) in [(mark + 0.416, 1.06), (mark + 0.994 + 0.203 * s, 1.074)] {
            line.lathe(
                at,
                &[
                    (r * 0.943, alt - 0.16),
                    (r * k, alt - 0.118),
                    (r * k, alt + 0.089),
                    (r * 0.931, alt + 0.134),
                ],
                6,
                false,
            );
        }
        cast(b, Mat::Marble, start, &line);
    }
    let emblem = vec3(-39.704, 8.426, -118.083);
    works::ray(b, emblem, -Z, -Y, 1.447);
    for k in [-1., 1.] {
        let bolt = emblem + X * 1.721 * k - Z * 0.912;
        let arc = bolt + Y * 1.691;
        pipe(
            b,
            &[
                bolt - Y * 4.243,
                arc,
                arc + Y * 0.681 - X * 0.688 * k,
                arc + Y * 0.743 - X * 1.698 * k,
            ],
            0.137,
            BRASS,
        );
        for h in [0.774, 1.687, 2.674] {
            let p = bolt - Y * h;
            rod(b, Mat::Trim, p + Z * 0.621, p - Z * 0.183, 0.213, RUST);
        }
        let t = bolt - Y * 2.413;
        ball(b.buf(Mat::Glow, t), t - Z * 0.145, 0.127);
    }
    // The two open pipe ends meet in a solid keystone.
    let joint = emblem + Y * 2.414 - Z * 0.912;
    solid(b, Mat::Trim, joint, vec3(0.278, 0.264, 0.254), RUST);
    rod(
        b,
        Mat::Gold,
        joint - Z * 0.341,
        joint - Z * 0.206,
        0.17,
        BRASS,
    );
    // Fans by the dark corners leave the centres clear even when
    // swimming against a wall. The longest points catch the light.
    for (p, along, seed) in [
        (vec3(-44.548, BED, -121.593), -X, 812),
        (vec3(-35.118, BED, -117.326), -Z, 319),
        (vec3(-43.071, BED, -109.087), Z, 155),
        (vec3(-51.76, BED, -107.569), Z, 753),
    ] {
        let mut g = Buf {
            tint: JADE.lerp(SALT, 0.356),
            ..Default::default()
        };
        for i in 0..9 {
            let a = terrain::hash(seed, i, 178);
            let q = p + along * (0.344 * i as f32) + Y.cross(along) * (a - 0.5) * 0.411;
            let h = 0.568 + 1.779 * a;
            let r = 0.143 + 0.113 * a;
            let tip = q + Y * h;
            g.lathe(
                Frame3::yaw(q, a),
                &[
                    (r * 1.27, -0.467),
                    (r, h * 0.572),
                    (r * 0.547, h * 0.815),
                    (r * 0.19, h),
                    (0., h),
                ],
                6,
                false,
            );
            if i % 3 == 0 {
                ball(b.buf(Mat::Glow, tip), tip, 0.091)
            }
        }
        cast(b, Mat::Marble, p, &g);
    }
}

fn cave(b: &mut Builder) {
    let lo = vec2(-54.578, -125.);
    let hi = vec2(-34.228, -100.664);
    let center = (lo + hi) * 0.5;
    let cell = (hi - lo) * 0.5;
    let floor = vec3(center.x, BED, center.y);
    foot(b, floor, cell.x, cell.y, Mat::StoneDeep);
    b.water_rect(lo, hi, SURFACE, SURFACE - BED);
    b.level.pools.push(Aabb::new(
        vec3(lo.x, BED - 0.1, lo.y),
        vec3(hi.x, SURFACE, hi.y),
    ));

    // Stand on the small lip by the mooring. Come back to the same
    // ladder after a look underwater, or climb the high shore.
    ladder(b, vec3(-39.296, 6., -124.992), Z, 6. - BED);
    let lip = vec3(-47.614, LAND, hi.y);
    foot(b, lip + Z * 6.413, 3.539, 6.413, Mat::Stone);
    ladder(b, lip, -Z, LAND - BED);
    let back = vec3(-44.118, LAND, -91.852);
    stair(b, back, vec3(-36.966, 14., back.z), 5.749, Mat::PavingDeep);
    b.leg(Move::Walk, lip + Z * 1.671, lip + Z * 7.53);
    b.leg(
        Move::Walk,
        back - X * 0.106,
        back.with_y(14.).with_x(-36.661),
    );

    // Rough courses retain the elevated water. The two banks rise
    // past the waterline except for the real mouths at A and the dyke.
    let wall = |b: &mut Builder, x0: f32, x1: f32, z0: f32, z1: f32, top: f32| {
        let bottom = -16.492;
        let from = vec3(x0, bottom, z0);
        let to = vec3(x1, top, z1);
        solid(b, Mat::Rock, (to + from) * 0.5, (to - from) * 0.5, SHALE);
    };
    wall(
        b,
        lo.x - 2.473,
        lo.x + 0.038,
        lo.y - 1.436,
        hi.y + 0.516,
        11.927,
    );
    wall(
        b,
        hi.x - 0.217,
        hi.x + 1.294,
        lo.y + 0.087,
        hi.y + 0.143,
        5.798,
    );
    wall(b, lo.x - 0.172, -44.985, lo.y - 1.337, lo.y + 0.045, 6.073);
    wall(b, lo.x - 0.274, -51.106, hi.y - 0.042, hi.y + 2.816, 11.739);
    wall(b, -44.105, hi.x + 0.331, hi.y - 0.047, hi.y + 1.641, 9.548);

    // A ledge cuts the view at the surface. The near rock runs
    // halfway across the pool. Pass under it, then turn towards the
    // blue lens of the other arch to find the second air pocket.
    let roof = vec3(-44.433, 7.771, -112.623);
    // The ledge is accessible from the upper road. Use its cut facets
    // for the contact surface, including the three bevels at each tip.
    let mut lintel = Buf {
        tint: FLINT,
        ..Default::default()
    };
    lintel.bevel_box(Frame3::at(roof), vec3(10.263, 4.729, 5.318), 0.09);
    cast(b, Mat::Rock, roof, &lintel);
    let spur = vec3(-38.833, 1.19, -109.107);
    solid(b, Mat::Rock, spur, vec3(4.632, 2.749, 3.217), INK);
    let shelf = vec3(-50.318, 1.266, -117.753);
    solid(b, Mat::Rock, shelf, vec3(4.499, 2.851, 2.317), FLINT);
    comb(b, vec3(-53.938, BED, -114.638), Z, 7, 9191);
    comb(b, vec3(-42.356, BED, -105.947), X, 4, 727);
    comb(b, vec3(-45.778, 10.324, -116.762), X, 6, 62);
    comb(b, vec3(-53.116, 10.767, -109.413), X, 6, 681);
    for (q, dir, hot) in [
        (vec3(-39.751, 4.644, -117.985), -Z, true),
        (vec3(-45.751, 0.918, -115.385), X, false),
        (vec3(-51.313, 1.492, -100.741), -Z, false),
    ] {
        porthole(b, q, dir, 0.638, hot);
        lamp(
            b,
            q + dir * 1.258,
            if hot {
                vec3(2.766, 1.213, 0.35)
            } else {
                vec3(0.368, 2.561, 2.881)
            },
            6.634,
        );
    }
    for (i, (x, y, z, r)) in [
        (-59.871, 17.276, -121.347, 5.631),
        (-62.371, 24.141, -110.286, 8.572),
        (-57.939, 14.786, -97.848, 4.393),
        (-50.013, 6.072, -130.337, 3.91),
        (-44.183, 7.637, -89.926, 3.727),
    ]
    .into_iter()
    .enumerate()
    {
        shore::stone(b, vec3(x, y, z), r, i as i32 + 524);
    }
    let sill = vec3(-53.798, 12.335, -103.224);
    terrain::waterfall(b, sill, X, 1.588, sill.y - SURFACE, 1.381);
    let spout = sill + Y * 0.042;
    pipe(
        b,
        &[spout - X * 3.142 + Z * 2.813, spout - X * 3.142, spout],
        0.492,
        BRASS,
    );
    works::lampstand(b, vec3(-45.393, LAND, -99.383), true);
    let screen = vec3(-42.327, 13.086, -95.495);
    solid(b, Mat::Rock, screen, vec3(2.116, 2.821, 0.657), INK);
    b.inscription(vec3(-36.482, 6., -125.872), -Z, "reading.ash_shore");
}

// Empty trays dry on the windward rim. The sentry can see over the
// bottom course when Kaia runs. The turned end hides her as she comes
// out of the grass behind the pans. Leave a fighting lane to the west.
fn windbreak(b: &mut Builder) {
    for (p, dir, len) in [
        (vec3(68.331, 9., -82.437), X, 7.995),
        (vec3(76.163, 9., -79.922), Z, 2.491),
        (vec3(68.039, 9., -77.611), X, 7.911),
    ] {
        let n = Y.cross(dir);
        let extent = |l: f32, h: f32, r: f32| dir.abs() * l + Y * h + n.abs() * r;
        solid(
            b,
            Mat::Tiles,
            p + Y * 0.576,
            extent(len, 0.753, 0.361),
            FLINT,
        );
        for h in [0.294, 1.28] {
            painted(
                b,
                Mat::Wood,
                p + Y * h,
                extent(len + 0.051, 0.119, 0.412),
                RUST,
                0.048,
            );
        }
        let count = (len * 0.713).ceil() as i32;
        for i in 0..count {
            let mid = p + dir * len * ((i as f32 + 0.5) * 2. / count as f32 - 1.);
            let r = len / count as f32;
            let q = mid + Y * 1.412;
            painted(
                b,
                Mat::Paving,
                q,
                extent(r - 0.079, 0.102, 0.382),
                SALT,
                0.08,
            );
            for k in [-1., 1.] {
                let a = mid + dir * k * (r - 0.106);
                rod(b, Mat::Trim, a - Y * 0.117, a + Y * 1.626, 0.084, BRASS);
            }
            for j in 0..4 {
                let dye = if j % 2 == 0 { SHALE } else { BRASS };
                let a = mid + dir * (j as f32 * 0.406 - 0.613);
                rod(
                    b,
                    Mat::Trim,
                    a + Y * 0.271 - n * 0.39,
                    a + Y * 1.317 - n * 0.39,
                    0.064,
                    dye,
                );
            }
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    cave(b);
    tide_marks(b);
    windbreak(b);
    b.inscription(vec3(62.862, 9., -72.692), -Z, "reading.ash_salt");
}
