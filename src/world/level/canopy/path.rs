//! The two catchments can be fed in either order. Only the valley
//! floors are cut from terrain. The upper walks are built into the fig.
use super::*;

pub(super) fn build(b: &mut Builder) {
    // Old overflow sluice. A raft surfaces between the two banks.
    stair(b, J + Z * 12.14, J + Z * 20. + Y * 3., 4.69, Mat::StoneDeep);
    pier(
        b,
        J + Z * 20. + Y * 3.,
        J + Z * 30. + Y * 3.,
        5.31,
        Some(Weir),
    );
    // Climb around the outside of the mill. A longer, low ledge
    // under the axle gives the landing a second line of approach.
    stair(b, C - Z * 20. - Y * 3., C - Z * 15.91, 4.05, Mat::Wood);
    slab(b, C - Z * 12.45 - Y * 0.069, 2.18, 3.49, 0.91, Mat::Stone);
    let left = C - X * 7.69 - Z * 12.;
    pier(
        b,
        C - Z * 19.98 - Y * 3.083,
        left - Z * 7.98 - Y * 3.083,
        3.02,
        None,
    );
    stair(b, left - Z * 7.98 - Y * 3., left, 3.39, Mat::Stone);
    pier(b, left - Y * 0.043, left + Z * 6. - Y * 0.043, 3.39, None);
    // Short reed causeway. A low beam separates stalks at the flooded end.
    let mud = K + Z * 13.;
    let rocks = D - Z * 8.1;
    pier(b, mud - Y * 0.079, K + Z * 20.01 - Y * 0.079, 6.1, None);
    pier(
        b,
        K + Z * 19.98 - Y * 0.043,
        K + Z * 30.02 - Y * 0.043,
        5.52,
        Some(Sluice),
    );
    pier(b, K + Z * 29.95 - Y * 0.079, rocks - Y * 0.079, 5.91, None);
    // Tension the cable. Climb to the toothed rim and leap from
    // the final tread for the hook inside the crown of the tree.
    stair(b, C + Z * 10., C + Z * 14. + Y * 3., 4.94, Mat::Wood);
    pier(
        b,
        C + Z * 14. + Y * 3.,
        C + Z * 23. + Y * 3.,
        5.07,
        Some(Tension),
    );
    let cross = C + Z * 28. + Y * 3.;
    swing(b, cross, -X);
    pier(b, cross + Z * 5., cross + Z * 6.67, 5.26, None);
    stair(b, cross + Z * 6.67, L - Z * 8.72, 5.14, Mat::Wood);
    // The dry end of the screen pulls the chain of the east lift.
    stair(b, D + Z * 9., D + Z * 18. + Y * 6.44, 4.87, Mat::Stone);
    pier(
        b,
        D + Z * 18. + Y * 6.44,
        D + Z * 26.57 + Y * 6.44,
        5.02,
        Some(ScreenOff),
    );
    stair(
        b,
        D + Z * 26.57 + Y * 6.44,
        M - Z * 15.68,
        5.04,
        Mat::StoneDeep,
    );
    slab(b, M - Z * 12.32 - Y * 0.082, 2.79, 3.47, 1.37, Mat::Wood);
    // Two loaded channels lead to the splitter. The west feeder is
    // a scarred trough, the east one a run of ceramic weir steps.
    let head = L + X * 22.;
    pier(b, L + X * 9.74 - Y * 0.081, head - Y * 0.081, 4.18, None);
    pier(b, head, head + X * 10., 4.87, Some(Cable));
    stair(b, head + X * 10., E - X * 11.42, 4.87, Mat::Stone);
    let tail = M - X * 21. + Y * 3.;
    stair(b, M - X * 10., tail, 6.02, Mat::StoneDeep);
    pier(b, tail, tail - X * 10., 5.4, Some(Reed));
    pier(
        b,
        tail - X * 10. - Y * 0.073,
        E + X * 11. - Y * 0.073,
        5.27,
        None,
    );
    // E shelters the orchid balcony above. The spill cradle returns to
    // the feet of the fig. The main climb only rises once both streams
    // are flowing through a correctly fitted fork.
    leaves(b);
    returns::build(b);
    upper(b);
}

fn leaves(b: &mut Builder) {
    let start = B + Z * 24. + Y * 6.;
    let end = start + Z * 8.89 + Y * 5.43;
    stair(b, B + Z * 13.38, start, 6.17, Mat::StoneDeep);
    let mid = start.lerp(end, 0.5);
    for s in [-1., 1.] {
        let toe = mid + X * 4.96 * s;
        let stalk = [
            toe.with_y(-17.),
            toe - Y * 6.1 + X * s * 0.91,
            toe + Y * 5.21,
            toe + Y * 13.6 + X * 7. * s,
        ];
        trunk(b, &stalk, 1.04, 0.51, BARK);
    }
    let n = 28;
    let step = (end - start) / n as f32;
    for i in 0..n {
        let k = (i as f32 + 0.5) / n as f32;
        let offset = 1.93 * (k * PI).sin();
        let p = start.lerp(end, k) - Y * 0.21;
        let half = vec3(2.94 + 0.25 * (k * PI).sin(), 0.21, step.z * 0.5);
        let mut m = Model::new();
        let f = Frame3::at(Vec3::ZERO);
        let skin = buf(&mut m, Mat::Stone);
        skin.tint = vec3(0.32 + 0.21 * k, 0.74, 0.62 - 0.24 * k);
        skin.bevel_box(f, half, 0.025);
        for s in [-1., 1.] {
            let tip = X * half.x * s;
            buf(&mut m, Mat::Gold).bevel_box(
                Frame3::at(tip - X * s * 0.21),
                vec3(0.112, 0.254, half.z - 0.056),
                0.013,
            );
            if i % 4 == 0 {
                buf(&mut m, Mat::Trim).tube(&[Y * 0.226, tip * 0.81 + Y * 0.226], 0.038, 0.068, 6);
            }
        }
        let mut mesh = Buf::default();
        mesh.bevel_box(f, half - X * 0.042, 0.);
        let col = b.mesh_hull(&mesh, Surface::Stone);
        let model = b.model(m);
        let travel = Y * (11.67 + step.y * i as f32);
        b.level.gates.push(Gate {
            model,
            col,
            pos: p + X * offset - travel,
            travel,
            open_when: Some(Filled),
            shut_when: None,
            secs: 2.27 + 2.1 * k,
        });
    }
    b.leg(Move::Walk, start, end);
    stair(b, end, N - Z * 10.37, 4.71, Mat::Wood);
}

// The top level changes material each time the view changes. Between
// the flowers, the bamboo tower and the rain organ the route folds back
// along the edge of the garden. The return overlooks the lower feeders.
fn upper(b: &mut Builder) {
    for (p, x, z, mat) in [
        (L, 10.63, 9.16, Mat::Wood),
        (N, 9.3, 10.34, Mat::Stone),
        (F, 10.43, 8.73, Mat::Wood),
        (O, 10.47, 10.58, Mat::Wood),
        (G, 12.2, 10.39, Mat::PavingDeep),
        (H, 10.4, 10.79, Mat::Stone),
    ] {
        if mat == Mat::Wood {
            super::super::craft::deck(b, p, x, z, 1.04);
        } else {
            slab(b, p, x, z, 1.04, mat);
        }
        for s in [-1., 1.] {
            for k in [-1., 1.] {
                let foot = p + X * (x - 0.48) * s + Z * (z - 0.45) * k - Y * 0.79;
                let end = foot - X * s * 3.61 - Y * 4.42 - Z * k * 1.31;
                b.buf(Mat::Wood, foot).tube(&[foot, end], 0.27, 0.42, 10);
            }
        }
    }
    stair(b, N + Z * 10.34, N + Z * 17.08 + Y * 4., 5.71, Mat::Wood);
    pier(
        b,
        N + Z * 17.08 + Y * 4.,
        N + Z * 25.93 + Y * 4.,
        5.21,
        Some(Perch),
    );
    let eye = N + Z * 30.93 + Y * 4.;
    swing(b, eye, X);
    pier(b, eye + Z * 5., eye + Z * 6.14, 5.08, None);
    stair(b, eye + Z * 6.14, F - Z * 8.73, 5.4, Mat::Stone);
    // A second hook above the fern curtain, visible through the petals.
    let throat = F + Z * 23. + Y * 2.;
    stair(b, F + Z * 8.73, throat - Z * 6.17, 4.87, Mat::Stone);
    pier(b, throat - Z * 6.17, throat - Z * 5., 4.86, None);
    swing(b, throat, -X);
    pier(b, throat + Z * 5., throat + Z * 7.41, 5.14, None);
    stair(b, throat + Z * 7.41, O - Z * 10.58, 5.1, Mat::Wood);
    let log = O + X * 21. + Y * 2.;
    stair(b, O + X * 10.47, log, 4.83, Mat::Wood);
    pier(b, log, log + X * 10., 4.51, Some(Beat));
    stair(b, log + X * 10., G - X * 12.2, 4.51, Mat::Stone);
    let tongue = G - Z * 19. - X * 4. + Y * 2.;
    stair(b, G - Z * 10.39 - X * 4., tongue, 4.72, Mat::Stone);
    pier(b, tongue, tongue - Z * 11.2, 4.26, Some(Pawl));
    stair(
        b,
        tongue - Z * 11.2,
        H + Z * 10.79 - X * 4.,
        4.54,
        Mat::Wood,
    );
}

/// A broken bough makes a safe anchorage. Below it, a slung timber
/// cage has an uphill exit back to the same takeoff, on either bank.
fn swing(b: &mut Builder, mid: Vec3, side: Vec3) {
    let pivot = mid + Y * 7.7;
    let hook = pivot + Y * 1.53;
    b.grapple_facing(pivot, 5.5, hook, Z);
    let heart = mid + side * 8.76;
    trunk(
        b,
        &[
            heart.with_y(-14.),
            heart - Y * 7. - side * 1.84,
            heart + Y * 6.29,
            heart + Y * 19. + side * 2.,
        ],
        2.32,
        1.53,
        BARK,
    );
    trunk(
        b,
        &[
            heart + Y * 3.74,
            hook + side * 4.94 - Y * 1.29,
            hook,
            hook - side * 3.8 + Y * 3.02,
        ],
        1.31,
        0.32,
        BARK,
    );
    terrain::tree(b, heart + Y * 16., 10.82, 8.21, 0.22, 166 + (mid.z as u32));
    let low = mid - Y * 4.37;
    slab(b, low, 2.59, 5.09, 0.37, Mat::Wood);
    b.leg(Move::Walk, low - Z * 4.38, low + Z * 4.38);
    for i in -9..=9 {
        let at = low + Z * i as f32 * 0.492;
        b.buf(Mat::Wood, low)
            .tube(&[at - X * 2.57, at + X * 2.57], 0.032, 0.031, 6);
    }
    b.leg(Move::Swing, mid - Z * 5.3, mid + Z * 5.3);
    for k in [-1., 1.] {
        let out = Z * k;
        let rim = mid + out * 4.943;
        let backing = Frame3::at(rim + out * 0.443 - Y * 2.191);
        b.show_at(
            Mat::Wood,
            backing,
            vec3(2.6, 2.11, 0.46),
            vec3(0.6, 0.77, 0.61),
        );
        b.hull_at(backing, vec3(2.51, 2.11, 0.428), Surface::Wood);
        b.vines(rim - Y * 2.185, -out, 1.73, 2.185, true);
        for s in [-1., 1.] {
            let q = low + X * s * 2.58 + out * 4.56;
            b.buf(Mat::Wood, q).tube(
                &[
                    q,
                    q + X * s * 0.47 + Y * 0.19,
                    rim + X * s * 3.14 - Y * 0.47,
                    rim + X * s * 1.61 - Y * 0.35,
                ],
                0.072,
                0.071,
                7,
            );
        }
    }
}
