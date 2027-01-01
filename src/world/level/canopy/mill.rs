//! Four small workshops share a watershed. The west wheel drives the
//! pulley walk and masks the secret. East of the fig a reed basket
//! lifts the boardwalk above a flooded sluice.
use super::*;
use weave::{balustrade, bed, brace, ring, roof};
const LIME: Vec3 = vec3(0.68, 0.88, 0.23);
const GOLDEN: Vec3 = vec3(1., 0.54, 0.21);

pub(super) fn build(b: &mut Builder) {
    lower(b);
    cradle(b);
    drums(b);
    crane(b);
}
fn lower(b: &mut Builder) {
    for (p, d, k) in [(J, -X, Weir), (K, X, Sluice)] {
        let id = if k == Weir { 587 } else { 269 };
        let slot = p + d * 9.71;
        let hub = slot + Y * 3.58;
        // These two walls live at different scales. The sluice in the
        // reeds uses a fluted barrel on its side and a shorter tail.
        let r = if k == Weir { 4.83 } else { 3.61 };
        heights::wheel(b, hub, -d, r, k, k == Sluice);
        let tail = hub + d * 3.24;
        let barrel = Frame3 {
            at: tail - d * 0.97,
            rot: Quat::from_rotation_arc(Y, d),
        };
        let mut drum = Buf::default();
        drum.lathe(
            barrel,
            &[
                (0., 0.),
                (r * 0.78, 0.),
                (r, 0.64),
                (r, 1.26),
                (r * 0.87, 1.88),
                (0., 1.88),
            ],
            18,
            false,
        );
        b.mesh_hull(&drum, Surface::Wood);
        b.buf(Mat::Wood, tail).append(&drum, Mat4::IDENTITY);
        for s in [-1., 1.] {
            let q = slot + Z * s * (r + 1.34) - d * 1.12;
            let foot = q - Y * 3.2;
            let head = q + Y * 8.04;
            let peak = hub + Y * (r + 2.94);
            trunk(
                b,
                &[foot.with_y(-15.), q - d * 1.24, head, peak],
                1.06,
                0.52,
                BARK,
            );
            let above = head + d * 2.44 + Y * 1.6;
            trunk(
                b,
                &[foot + d * 4.36, q + d * 4.58, above, peak],
                0.86,
                0.38,
                BARK,
            );
            let q1 = q - d * 2.71 - Z * s * 1.07;
            let rock = q1 - Y * 0.61;
            terrain::rock(b, rock, vec3(1.77, 1.94, 1.61), id + 17 * s as i32);
            tuft(b, q1 + Y * 0.91, 1.76, id - 7 * s as i32);
            orchid(
                b,
                q1 + Y * 1.22,
                1.51,
                if k == Weir { GOLDEN } else { LIME },
                id + s as i32,
            );
            let feed = slot + Z * s * (r * 0.88) + Y * (r + 3.61);
            terrain::waterfall(b, feed, d, 1.23, feed.y - p.y + 0.68, 2.71);
            trunk(
                b,
                &[above, feed + Y * 0.81 + d * 3.16, feed],
                0.74,
                0.42,
                BARK,
            );
            let bracket = head - d * 0.86 - Z * s * 0.76;
            fig::pendant(b, bracket, 2.63, 0.76);
            terrain::hanging_vines(
                b,
                head + Y * 0.61,
                peak + Y * 0.16,
                -d,
                2.61,
                id as u32 + u32::from(s > 0.),
            );
        }
        if k == Weir {
            roof(b, hub + Y * 8.16, Z, 8.62, 5.47, vec3(0.83, 0.39, 0.16));
        } else {
            let arm = p + Z * 6.47 + X * 3.87;
            trunk(
                b,
                &[
                    arm - Y * 10.,
                    arm,
                    arm + Y * 9.23,
                    arm + Y * 17.4 - X * 1.83,
                ],
                1.48,
                0.71,
                BARK,
            );
            terrain::far_tree(b, arm + Y * 13.16 - X * 1.72, 9.53, 9.48, 0.22, 0.32, 8157);
            let q = arm + Y * 7.51;
            trunk(
                b,
                &[q - Y * 2.23, q + X * 0.36, hub + Y * 6.18],
                1.29,
                0.41,
                BARK,
            );
        }
        let hollow = p + Z * 14.8;
        for i in [-1., 1.] {
            let o = hollow + X * i * 4.87;
            let foot = o - Y * 11.;
            let path = if k == Weir { Y * 2.52 } else { Y * 0.27 };
            let peg = o + path;
            trunk(
                b,
                &[foot.with_y(-16.) + X * i * 2.11, foot, peg + Y * 1.58],
                0.92,
                0.44,
                BARK,
            );
            tuft(b, peg + Y * 1.42, 2.42, id + i as i32);
            let corner = p + X * i * 3.62 + Z * 10.1;
            terrain::rock(
                b,
                corner - Y * 0.22,
                vec3(1.1, 1.13, 1.36),
                id + 8 * i as i32,
            );
            tuft(b, corner + Y * 0.76, 1.61, id + 8 * i as i32);
        }
    }
    // A root seat under the first stair, and two carved posts that
    // mark this arm of the fork from the other side of the clearing.
    for side in [-1., 1.] {
        let q = J + X * 18.27 + Z * side * 2.92;
        trunk(
            b,
            &[
                q.with_y(-16.),
                q - Y * 2.6,
                q + Y * 2.76,
                q - X * 3.71 + Z * side * 0.73 + Y * 4.51,
            ],
            0.83,
            0.51,
            BARK,
        );
        bed(
            b,
            J + X * 15.9 + Z * side * 2.76,
            0.96,
            GOLDEN,
            401 + side as i32,
        );
        balustrade(
            b,
            B - X * 14.31 + Z * 2.16 * side,
            B - X * 23.91 + Z * 2.16 * side,
            543 + side as i32,
        );
        let leg = q + X * 6.41 - Y * 3.44 - Z * side * 0.71;
        brace(b, q - Y * 8.6, leg, 0.61);
    }
}

fn cradle(b: &mut Builder) {
    let edge = C - X * 7. - Z * 6.17;
    let head = edge - X * 6.38 + Y * 3.;
    let take = head - X * 1.47;
    stair(b, edge, head, 2.58, Mat::Wood);
    pier(b, head, take, 2.67, None);
    let sun = forest::MILL_SUN;
    slab(b, sun, 3.63, 2.91, 1.26, Mat::Rock);
    b.leg(Move::Jump, take + X * 0.41, take - X * 3.03);
    let mid = take - X * 1.26 - Y * 4.36;
    slab(b, mid, 1.49, 2.08, 0.57, Mat::Wood);
    let backing = Frame3::at(take + X * 0.574 - Y * 2.19);
    b.show_at(
        Mat::Wood,
        backing,
        vec3(0.52, 2.12, 1.57),
        vec3(0.81, 0.77, 0.61),
    );
    b.hull_at(backing, vec3(0.458, 2.12, 1.492), Surface::Wood);
    b.vines(take - X * 0.035 - Y * 2.18, -X, 1.26, 2.18, true);
    for k in [-1., 1.] {
        let p = sun + X * k * 2.61 + Z * 1.93;
        let foot = p.with_y(-16.) + X * k * 4.81;
        let collar = p - Y * 3.78;
        let peak = p + Y * 6.91 + X * k * 2.73;
        trunk(b, &[foot, collar, p + Y * 0.54, peak], 0.89, 0.48, BARK);
        brace(b, collar, p - Y * 0.71 - Z * 4.29, 0.6);
        brace(b, collar, mid + Z * k * 1.59 - Y * 0.41, 0.39);
        fig::pendant(b, peak, 2.11, 0.81);
    }
    let hub = sun + Y * 3.81 + Z * 6.22;
    heights::wheel(b, hub, -Z, 7.23, Tension, false);
    // The race catches a fall off the paddles. It opens onto the
    // same climbable root mat as a short jump at the mill.
    let race = hub - Y * 7.88;
    slab(b, race + Y * 0.081, 7.21, 2.38, 0.91, Mat::Wood);
    pier(
        b,
        race + X * 4.56 - Z * 1.61,
        mid + Z * 0.85 + Y * 0.29,
        2.79,
        None,
    );
    // Raised cheeks follow the waterline below the outer blades.
    for sign in [-1., 1.] {
        let seat = race + X * sign * 6.79;
        slab(b, seat + Y * 1.81, 1.01, 2.23, 2.47, Mat::Rock);
    }
    let spout = hub - X * 5.62 + Y * 8.31;
    terrain::waterfall(b, spout, X, 2.31, spout.y + 14.43, 4.08);
    let oak = spout - X * 4.14;
    trunk(
        b,
        &[
            oak.with_y(-17.),
            oak - Y * 7.61,
            oak + Y * 2.7,
            oak + Y * 8.13 + X * 5.63,
        ],
        2.76,
        1.45,
        BARK,
    );
    trunk(b, &[oak, spout + Y * 1.31, spout], 1.63, 0.82, BARK);
    terrain::far_tree(b, oak + Y * 6.12, 11.71, 12.94, 0.18, 0.44, 735);
    let bow = hub + Z * 2.91;
    trunk(
        b,
        &[bow.with_y(-16.), bow - Y * 8., bow, hub],
        2.09,
        0.85,
        BARK,
    );
    bed(b, sun - X * 2.37 - Z * 1.36, 0.78, LIME, 838);
}

fn drums(b: &mut Builder) {
    let cross = C - X * 8.72;
    roof(b, cross + Y * 12.93, Z, 7.74, 5.24, vec3(0.6, 0.25, 0.17));
    for k in [-1., 1.] {
        let p = cross + Z * k * (if k < 0. { 8.68 } else { 5.32 });
        let peak = p + Y * 11.78 - X * 1.34;
        let foot = p - X * 2.46 - Y * 3.46;
        trunk(
            b,
            &[foot.with_y(-16.), foot, peak - X * 0.42, peak + Y * 2.2],
            1.16,
            0.62,
            BARK,
        );
        let col = p + X * 3.32;
        let rafter = col + Y * 10.;
        trunk(
            b,
            &[col - Y * 3.4, col + Y * 2.45, rafter, peak],
            0.57,
            0.24,
            BARK,
        );
        // An open eye through the back of the feed house to the wheel.
        let eye = p + X * 1.38 + Y * 7.45;
        brace(b, rafter - Y * 3.84, eye, 0.31);
        fig::pendant(b, eye, 1.48, 0.38);
        terrain::hanging_vines(b, peak, rafter, -X, 1.86, 739 + (k + 1.) as u32);
    }
    for i in -1..=1 {
        let p = cross + Z * i as f32 * 3.32 + Y * 8.51;
        ring(b, p, X, 0.76, 0.114, Mat::Gold);
        b.buf(Mat::Trim, p)
            .tube(&[p - X * 2.38, p + X * 0.27], 0.16, 0.14, 8);
    }
}

fn crane(b: &mut Builder) {
    let hub = L + Z * 8.51 + Y * 3.04;
    heights::wheel(b, hub, -Z, 2.74, Cable, false);
    for s in [-1., 1.] {
        let post = L + Z * 7.82 + X * s * 4.71;
        let arm = post + Y * 9.11;
        let heel = post - Y * 7.1;
        let stop = L + X * s * 8.14 - Z * 6.38;
        trunk(
            b,
            &[heel.with_y(-16.), heel, post, arm, hub + Y * 9.76],
            1.4,
            0.68,
            BARK,
        );
        trunk(
            b,
            &[
                stop.with_y(-16.),
                stop - Y * 9.7 - Z * 3.4,
                stop,
                stop + Y * 3.21 + X * s * 0.77,
                arm,
            ],
            1.21,
            0.61,
            BARK,
        );
        brace(b, heel, post - Y * 0.51 + X * s * 5., 0.61);
        brace(b, stop - Y * 6.84, L - Y * 0.62 + X * s * 7.93, 0.76);
        balustrade(
            b,
            L + Z * 8.52 + X * s * 4.72,
            L + Z * 8.52 + X * s * 9.57,
            193 + s as i32,
        );
        bed(b, L + X * s * 6.49 + Z * 3.71, 1.63, GOLDEN, 361 + s as i32);
        let head = arm + Y * 2.1;
        terrain::far_tree(b, head, 9.73, 11.69, 0.22, 0.38, 513 + (s + 1.) as u32);
        let d = arm - Z * 4.21;
        fig::pendant(b, d, 2.84, 0.94);
        let over = hub + Y * 4.2 - X * s * 2.41;
        trunk(
            b,
            &[post + Y * 3.42, over, hub + Y * 4.11],
            0.53,
            0.38,
            BARK,
        );
    }
    let p = hub + Y * 6.23;
    roof(b, p + Y * 3.3, X, 7.38, 4.83, vec3(0.75, 0.44, 0.22));
    terrain::waterfall(b, p, Z, 1.29, p.y + 14.09, 3.55);
}
