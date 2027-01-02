//! The overspill of the baths fills the evaporation pans. In winter
//! the workers cross the covers with the hoist. A swimmer can follow
//! the broken cover down, and come back up by the drainage stair.
use super::*;
use craftwork::{beam, circle, gold, icicle, lamp, lantern, rod, roof};
const LOW: f32 = 21.066;
const DECK: f32 = 30.197;
const TIDE: f32 = 24.06;
const BED: f32 = 17.91;
const FOOT: f32 = 24.583;
const CUT: f32 = 98.739;
const SALT: Vec3 = vec3(0.794, 0.938, 0.986);
const COPPER: Vec3 = vec3(0.557, 0.311, 0.17);

fn hoist(b: &mut Builder) {
    let a = vec3(-124.636, LOW, 71.736);
    let c = a + Z * 12.;
    slab(b, a - Z * 2.274, 2.74, 2.28, 31.117, Mat::Stone);
    pier(b, a, c, 4.71, Some(Heat));
    let base = vec3(-123.443, LOW, 90.799);
    slab(b, base, 4.789, 7.071, 36.947, Mat::PavingDeep);
    b.inscription(vec3(-127.306, 21., 63.164), X, "reading.pass_haul");
    let edge = vec3(-118.76, DECK, 89.721);
    rescue::ladder(b, edge, -X, DECK - LOW);
    slab(
        b,
        vec3(-113.327, DECK, 90.47),
        5.36,
        6.727,
        34.118,
        Mat::StoneDeep,
    );
    // The copper pipe passes right behind the first drum. From the
    // stove, thawing the grille gives a view of the ladder opposite.
    let pivot = vec3(-128.261, 27.913, 72.023);
    let pipe = baths::WEST - X * 9.15 + Y * 4.22;
    let bend = pivot.with_z(pipe.z);
    for (p, q) in [(pipe, bend), (bend, pivot), (pivot, pivot + Z * 16.36)] {
        rod(b, p, q, 0.322, Mat::Trim, COPPER);
        for r in [0.02, 0.497, 0.88] {
            let collar = p.lerp(q, r);
            gold(b, collar, collar + (q - p).normalize() * 0.244, 0.376);
        }
    }
    for k in [-1., 1.] {
        let p = a + X * 3.046 * k - Z * 0.713;
        let q = p + Z * 13.584;
        for v in [p, q] {
            let top = v + Y * 7.09;
            beam(b, v.with_y(-21.), top, 0.369, RED);
            gold(b, top - Y * 1.73, top - Y * 1.423, 0.451);
            let arm = v + Y * 5.84;
            let spoke = arm - X * 0.217 * k;
            circle(b.buf(Mat::Trim, spoke), spoke, X, 1.177, 0.134, 21);
            for i in 0..5 {
                let a = PI * i as f32 / 5.;
                let d = (Y * a.sin() + Z * a.cos()) * 1.131;
                gold(b, spoke - d, spoke + d, 0.056);
            }
            lantern(b, arm - X * k * 1.127 - Y * 0.812, 0.819, true);
        }
        let u = edge + Z * k * 2.583;
        beam(b, u - Y * (DECK - LOW + 0.4), u + Y * 1.111, 0.291, CEDAR);
        gold(b, u + Y * 0.71, u + Y * 1.079, 0.352);
        lamp(b, u - Y * 2.391 - X * 0.937, vec3(1.19, 0.672, 0.253), 4.22);
    }
    let lip = vec3(-113.096, DECK + 7.421, 89.679);
    roof(b, lip, 7.274, 8.405, 3.86, TEAL);
    for x in [-117.185, -108.97] {
        let east = lip.with_x(x);
        for k in [-1., 1.] {
            let q = east + Z * 5.46 * k;
            beam(b, q - Y * 8.367, q + Y * 0.693, 0.384, RED);
            beam(b, q - Y * 2.844, q - Z * k * 2.63, 0.327, CEDAR);
            for j in [0.5, 2.988, 6.92] {
                let p = q - Y * j;
                gold(b, p, p + Y * 0.224, 0.448);
            }
            icicle(b, q + Z * k * 0.817, 1.686, 0.236);
        }
        beam(b, east - Z * 6.77, east + Z * 6.77, 0.348, TEAL);
    }
    let q = vec3(-109.7, DECK, 89.741);
    b.leg(Move::Walk, q - X * 5.815, q);
}

fn pans(b: &mut Builder) {
    let a = vec2(-108., 83.744);
    let c = vec2(-84.48, 105.017);
    b.level
        .pools
        .push(Aabb::new(vec3(a.x, BED - 0.124, a.y), vec3(c.x, TIDE, c.y)));
    b.water_rect(a, c, TIDE, TIDE - BED);
    slab(
        b,
        vec3(-96.231, BED, 94.372),
        11.979,
        10.821,
        32.19,
        Mat::Rock,
    );
    for (z, normal, lip) in [(82.407, Z, 29.977), (106.378, -Z, 31.791)] {
        let center = vec3(-96.235, lip, z);
        slab(b, center, 12.014, 1.416, 43.484, Mat::StoneDeep);
        for j in 0..9 {
            let p = center + X * (j as f32 - 4.) * 2.706;
            let r = terrain::hash(j, 778, 3);
            let v = p + normal * 1.397;
            let foot = v.with_y(BED);
            let mut g = Buf {
                tint: SALT,
                ..Default::default()
            };
            g.lathe(
                Frame3::at(p),
                &[
                    (1.778, -12.52),
                    (1.633, -4.962),
                    (1.493, -0.98),
                    (1.282, 0.475 + r * 2.06),
                    (0., 1.92 + r * 4.329),
                ],
                9,
                false,
            );
            b.mesh_hull(&g, Surface::Stone);
            b.buf(Mat::Marble, p).append(&g, Mat4::IDENTITY);
            if j % 3 == 1 {
                let q = v + normal * 0.62 - Y * 1.473;
                terrain::waterfall(b, q, normal, 0.962 + r * 0.77, q.y - TIDE, 0.92);
                let p = foot + normal * 1.229 + Y * 2.421;
                lamp(b, p, vec3(0.12, 1.36, 1.441), 5.614);
            } else {
                let tip = v + normal * 0.211 + Y * 0.236;
                icicle(b, tip, 0.883 + 2.95 * r, 0.332);
            }
            if j % 2 == 0 {
                let post = foot + normal * 0.536;
                beam(b, post - Y * 0.315, post.with_y(TIDE + 0.84), 0.218, CEDAR);
                for h in [1.296, 3.863, 5.862] {
                    gold(b, post + Y * h, post + Y * (h + 0.27), 0.251);
                }
            }
        }
    }
    // Stone returns cap the short ends of the first and second tanks.
    slab(
        b,
        vec3(-111.339, 28.317, 101.436),
        3.391,
        4.378,
        44.46,
        Mat::Rock,
    );
    slab(
        b,
        vec3(-79.513, FOOT, 89.829),
        5.014,
        6.142,
        33.273,
        Mat::Paving,
    );
    let step = vec3(-84.59, FOOT, 89.726);
    stair(
        b,
        step - X * 10.294 - Y * (FOOT - BED + 0.163),
        step + X * 0.12,
        4.93,
        Mat::Stone,
    );
    for k in [-1., 1.] {
        let q = step + Z * k * 2.788;
        // The bronze handrail terminates in a broad stone end post.
        slab(
            b,
            q - X * 0.217 + Y * 0.083,
            0.795,
            0.541,
            7.02,
            Mat::StoneDeep,
        );
        let a = q - X * 9.953 - Y * (FOOT - BED - 0.097);
        let mut rail = Buf {
            tint: COPPER,
            ..Default::default()
        };
        rail.tube(&[q + Y * 0.224, a], 0.116, 0.116, 8);
        b.mesh_hull(&rail, Surface::Stone);
        b.buf(Mat::Trim, a).append(&rail, Mat4::IDENTITY);
        for t in [0.07, 0.29, 0.47, 0.72, 0.98] {
            let p = q.lerp(a, t);
            let g = b.buf(Mat::Glow, p);
            g.tint = TEAL;
            g.tube(&[p, p + Y * 0.389], 0.171, 0.129, 6);
            g.tint = Vec3::ONE;
        }
        let p = q + X * 0.762;
        beam(b, p - Y * 5.66, p + Y * 2.64, 0.284, RED);
        lantern(b, p + Y * 3.091, 0.967, true);
    }
    let lip = vec3(-80.842, DECK, 95.891);
    rescue::ladder(b, lip, -Z, DECK - FOOT);
    let bank = vec3(-77.206, DECK, 99.828);
    slab(b, bank, 7.399, 3.858, 1.381, Mat::Wood);
    slab(b, bank - Y * 1.326, 7.282, 3.763, 39.382, Mat::Rock);
    // Each drying pan has a cruciform raft of stave ends and a band
    // of salt crystals above the dark waterline.
    for (i, p, x, z) in [
        (0, vec3(-102.291, DECK, 89.763), 2.487, 3.202),
        (1, vec3(-99.128, DECK, CUT), 4.532, 2.604),
    ] {
        slab(b, p, x, z, 0.766, Mat::Wood);
        for k in [-1., 1.] {
            for s in [-1., 1.] {
                let v = p + X * k * (x - 0.344) + Z * s * (z - 0.351);
                let foot = v.with_y(BED - 0.447);
                beam(b, foot, v + Y * 0.274, 0.246, CEDAR);
                for h in [0.197, -1.393, TIDE - DECK - 0.161, BED - DECK + 0.816] {
                    let a = v + Y * h;
                    gold(b, a, a - Y * 0.158, 0.295);
                }
                let shoe = v.with_y(TIDE + 0.211);
                b.buf(Mat::Marble, shoe).lathe(
                    Frame3::at(shoe),
                    &[(0.364, -0.423), (0.417, 0.029), (0.292, 0.394)],
                    9,
                    true,
                );
            }
            let p = p + Z * k * (z - 0.099);
            beam(
                b,
                p - X * (x + 0.128) - Y * 0.504,
                p + X * (x + 0.128) - Y * 0.504,
                0.201,
                RED,
            );
        }
        if i == 0 {
            b.leg(Move::Jump, p - X * 5.847, p - X * 2.338);
            b.leg(Move::Jump, p + Z * 3.067, p + Z * 6.512);
        }
    }
    let pivot = vec3(-89.601, DECK + 7.7, CUT);
    let top = pivot + Y * 1.53;
    b.grapple_facing(pivot, 5.5, top, X);
    b.leg(
        Move::Swing,
        pivot - Y * 7.7 - X * 5.37,
        pivot - Y * 7.7 + X * 5.377,
    );
    // A cantilever anchored in the rock, with a counter brace behind
    // the ledge. Keep the full arc of the rope clear for a swimmer.
    let toe = top + Z * 7.856;
    beam(b, toe.with_y(BED - 2.), toe + Y * 1.444, 0.553, RED);
    beam(b, toe + Z * 2.632, top - Z * 1.2, 0.464, TEAL);
    beam(b, toe - Y * 5.339, top + Z * 2.049, 0.347, CEDAR);
    for d in [0.631, 2.546, 4.512] {
        let u = top + Z * d;
        gold(b, u - Z * 0.168, u + Z * 0.117, 0.519);
    }
    let rail = top - Z * 0.833;
    for k in [-1., 1.] {
        beam(b, rail, rail + X * k * 2.287, 0.227, RED);
        let a = rail + X * k * 2.124;
        lantern(b, a, 0.86, true);
        icicle(b, a + Z * 0.732, 1.253, 0.157);
    }
}

fn landing(b: &mut Builder) {
    // Two pieces of the condenser sustain the last walk above the bath.
    // The longer arm faces the ice shelf where the secret is kept.
    let ledge = vec3(-81.427, 30.073, 107.259);
    // The narrow deck is carried on two joists, socketed in the bank.
    // Recess the plank behind the proud cap of the rescue ladder.
    slab(b, ledge + Z * 0.225, 1.874, 3.853, 0.348, Mat::Wood);
    // The salvage net carries back to the salt pans, below the ridge.
    rescue::catch(b, vec3(-81.747, ledge.y, 111.391), Z, 6.438, 3.158, 2.233);
    b.leg(Move::Jump, ledge + Z * 3.95, vec3(-82.317, 29.51, 114.55));
    stair(
        b,
        vec3(-72.191, DECK, 103.645),
        vec3(-72.191, 29.085, 108.396),
        4.212,
        Mat::Wood,
    );
    for (i, (x, z, h)) in [
        (-82.846, 110.653, 29.96),
        (-80.294, 111.208, 30.03),
        (-73.938, 104.116, 30.175),
        (-70.442, 103.116, 30.21),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec3(x, h, z);
        let foot = p.with_y(-24.07);
        beam(b, foot, p + Y * 0.214, 0.336, RED);
        if i < 2 {
            // A diagonal here would form a walkable wedge that narrows
            // to less than a crouch beneath the last two planks.
            let joint = p.with_y(ledge.y - 0.534);
            beam(b, joint.with_z(103.412), joint, 0.256, TEAL);
            let prop = joint.with_z(105.86);
            beam(b, prop.with_y(foot.y), prop, 0.271, CEDAR);
            gold(b, prop - Y * 0.672, prop - Y * 0.493, 0.319);
        } else {
            beam(b, p - Y * 5.251, p - Z * 5.458 - Y * 0.423, 0.259, TEAL);
        }
        let cap = p - Y * 2.11;
        gold(b, cap, cap + Y * 0.349, 0.398);
        if i > 1 {
            icicle(b, p - Z * 0.589, 2.929, 0.216);
        }
    }
    let end = vec3(-67.073, 29., 109.687);
    // A rippled metal windbreak hides the return tracks from the
    // uphill sentry. The flue is visible over the screen from the pool.
    let frame = Frame3::at(end + Y * 1.669);
    // The windward face looks back over the brine. The two low bands
    // and the golden feather let the screen read from the bridge.
    for side in [-1., 1.] {
        let c = end + X * side * 0.352;
        for h in [0.261, 2.989, 3.283] {
            b.show_at(
                Mat::Wood,
                Frame3::at(c + Y * h),
                vec3(0.063, 0.081, 3.39),
                RED,
            );
        }
        let hub = c + Y * 1.52 + X * side * 0.051;
        circle(b.buf(Mat::Gold, hub), hub, X, 1.046, 0.051, 24);
        for k in [-1., 1.] {
            let tip = hub + Z * k * 2.807 + Y * 0.88;
            for i in 0..6 {
                let f = i as f32 * 0.15;
                let at = hub.lerp(tip, f);
                let tail = at + Z * k * (0.963 - 0.46 * f) - Y * (0.856 - 0.329 * f);
                rod(b, at, tail, 0.063, Mat::Trim, SALT);
            }
            rod(b, hub, tip, 0.066, Mat::Trim, COPPER);
        }
    }
    let size = vec3(0.312, 1.742, 3.46);
    b.show_at(Mat::Wood, frame, size, TEAL);
    b.hull_at(frame, size - Vec3::splat(0.024), Surface::Wood);
    for j in 0..9 {
        let p = end + Z * (j as f32 - 4.) * 0.785 - X * 0.331;
        rod(b, p + Y * 0.141, p + Y * 3.219, 0.084, Mat::Trim, COPPER);
        circle(
            b.buf(Mat::Gold, p),
            p + Y * (1.817 + (j % 2) as f32 * 0.375),
            X,
            0.294,
            0.064,
            12,
        );
    }
    for k in [-1., 1.] {
        let p = end + Z * k * 3.391;
        beam(b, p - Y * 0.815, p + Y * 3.971, 0.246, RED);
        lantern(b, p + Y * 4.523, 0.691, k > 0.);
    }
    mountain::spur(b, vec3(-76.5, 21.097, 104.932), 6.417, 3167);
    mountain::pine(b, vec3(-77.743, 22.4, 106.276), 8.224, 1187);
}

pub(super) fn build(b: &mut Builder) {
    hoist(b);
    pans(b);
    landing(b);
}
