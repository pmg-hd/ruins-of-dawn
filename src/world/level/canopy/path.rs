//! The two catchments can be fed in either order. Only the valley
//! floors are cut from terrain. The upper walks are built into the fig.
use super::*;
use glam::Vec3Swizzles;

/// A cut bank. The lip is level with the trail, and where there is a way
/// back up, roots cover the rock down to the water.
pub(super) fn bank(b: &mut Builder, lip: Vec3, out: Vec3, wide: f32, drop: f32, exit: bool) {
    face(b, lip, out, wide, drop, exit, 1.9);
}
/// The same below the last tread of a stair, where there is no room for more.
fn face(b: &mut Builder, lip: Vec3, out: Vec3, wide: f32, drop: f32, exit: bool, back: f32) {
    let side = Y.cross(out);
    let half = out.abs() * (back * 0.5) + side.abs() * wide + Y * ((drop + 1.2) * 0.5);
    let at = lip - out * (back * 0.5 + 0.05) - Y * ((drop + 1.2) * 0.5);
    b.solid_at(Mat::Rock, Frame3::at(at), half);
    if exit {
        // Down to the ground as it lies, or some way into the water.
        let low = super::valley::stand((lip + out * 0.55).xz()).y;
        let h = (lip.y - low - 0.1).clamp(1.2, drop) * 0.5;
        // A lowered bridge roofs the middle. The wide ones reach past its sides.
        let half = if wide > 3.3 { wide - 0.25 } else { (wide - 0.5).min(1.9) };
        b.vines(lip - Y * h + out * 0.01, out, half, h, true);
    }
    let seed = (lip.x * 3. + lip.z) as i32;
    for s in [-1., 1.] {
        let q = lip + side * s * (wide + 1.1) - out * 1.3;
        // Smooth shoulders. They belong to the hillside and give no hold.
        let rise = if exit { -1.1 } else { 0.4 };
        for (at, size, k) in [(q + Y * rise, vec3(1.5, 1.5, 1.5), 0), (q - Y * (drop * 0.6) + out * 0.3, vec3(1.9, drop * 0.34, 1.9), 5)] {
            // No stone stands in the way of the ledges that lead down a cliff.
            if !exit && k > 0 && drop > 12. {
                continue;
            }
            let g = terrain::boulder(at, size, seed + k + s as i32);
            b.buf(Mat::Rock, at).append(&g, Mat4::IDENTITY);
            if exit {
                let col = b.mesh_hull(&g, Surface::Stone);
                b.level.slopes.push(col);
            } else if k == 0 || drop < 12. {
                // Beside a closed crossing the stone goes straight up, so that
                // its round shoulder is no stair to the far bank.
                let mut g = Buf::default();
                let (r, h) = if k == 0 { (1.25, 1.45) } else { (1.6, drop * 0.31) };
                g.lathe(Frame3::at(at), &[(r, -h * 1.3), (r * 0.96, h * 0.4), (r * 0.7, h * 0.93), (0., h)], 10, false);
                let col = b.mesh_hull(&g, Surface::Stone);
                b.level.slopes.push(col);
            }
        }
        terrain::fern(b, q + side * s * 0.2 + Y * 0.2, 0.9, (seed + 900 + s as i32) as u32);
        let a = lip + side * s * (wide + 2.3) + out * 0.3 - Y * 0.3;
        terrain::curtain(b, a, lip + side * s * (wide - 0.1) + out * 0.06 - Y * 0.1, out, 2.4, seed % 3 == 0, (seed + 77) as u32);
    }
}

/// A stack of rock with a worn, level head.
pub(super) fn stack(b: &mut Builder, top: Vec3, r: f32, drop: f32) {
    let mut g = Buf { uv_scale: 4., ..Default::default() };
    g.tint = vec3(0.72, 0.8, 0.72);
    g.lathe(
        Frame3::yaw(top, top.x),
        &[(r * 1.5, -drop), (r * 1.2, -drop * 0.55), (r * 0.86, -drop * 0.3), (r * 1.04, -0.7), (r, -0.12), (r * 0.94, 0.), (0., 0.)],
        11,
        false,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Rock, top).append(&g, Mat4::IDENTITY);
    for k in 0..5 {
        let a = k as f32 * 1.3 + top.z;
        let d = vec3(a.cos(), 0., a.sin());
        terrain::fern(b, top + d * r * 0.95 - Y * 0.35, 0.55, k + top.x.abs() as u32);
    }
}

/// Two or more bars between leaning stems, across a gap along `dir`.
pub(super) fn bars(b: &mut Builder, first: Vec3, dir: Vec3, n: usize, drop: f32) {
    let side = Y.cross(dir);
    for k in 0..n {
        let q = first + dir * (3.95 * k as f32) + Y * (0.14 * k as f32);
        b.pole(q - side * 1.9, q + side * 1.9);
        for s in [-1., 1.] {
            let p = q + side * s * 2.35;
            let lean = side * s * (0.9 + 0.2 * k as f32);
            trunk(b, &[p - Y * drop + lean, p - Y * (drop * 0.4), p + Y * 0.3, p + Y * 2.4 + lean], 0.36, 0.17, BARK);
            b.buf(Mat::Wood, p).tube(&[q + side * s * 1.9, p], 0.08, 0.1, 6);
        }
    }
}

pub(super) fn build(b: &mut Builder) {
    approach(b);
    west(b);
    east(b);
    leaves(b);
    returns::build(b);
    upper(b);
}

/// From the cave to the first clearing: a climb beside the gully and a
/// broken log over the stream.
fn approach(b: &mut Builder) {
    bank(b, vec3(-8.6, 14.4, -103.4), -Z, 2.3, 6.2, true);
    bank(b, vec3(2.4, 14.4, -81.4), Z, 2.1, 5.8, true);
    stack(b, vec3(5.4, 11.6, -79.4), 1.3, 4.);
    bank(b, vec3(1.8, 8.7, -72.3), Z, 2.7, 4.2, true);
    bank(b, vec3(1.2, 8.04, -63.3), -Z, 2.7, 3.4, true);
    for (a, c) in [(vec3(2.4, 7.75, -76.), vec3(1.8, 8., -69.5)), (vec3(0.8, 6.85, -59.6), vec3(1.5, 7.4, -66.7))] {
        trunk(b, &[a, c], 1., 0.84, BARK);
    }
    b.leg(Move::Jump, vec3(1.8, 8.86, -69.7), vec3(1.5, 8.24, -66.5));
}

fn west(b: &mut Builder) {
    // The gorge: two bars, a stack in the river and the roots beyond it.
    bank(b, vec3(-40.4, 10., 0.), -X, 2.8, 6.6, true);
    bars(b, vec3(-43.75, 12.6, 0.), -X, 2, 12.);
    stack(b, vec3(-52.7, 8.7, 0.), 2., 8.);
    bank(b, vec3(-58., 13., 0.), X, 2.8, 9.6, true);
    // Old overflow sluice. A raft surfaces between the two banks.
    stair(b, J + Z * 12.14, J + Z * 20. + Y * 3., 4.69, Mat::StoneDeep);
    face(b, J + Z * 20.55 + Y * 2.99, Z, 4., 6.8, true, 0.72);
    pier(b, J + Z * 20. + Y * 3., J + Z * 30. + Y * 3., 5.31, Some(Weir));
    bank(b, J + Z * 29.9 + Y * 2.99, -Z, 5.2, 6.8, false);
    // The cliff above the mill, up on one side and down on the other.
    bank(b, vec3(-99., 22.43, 46.6), -Z, 1.93, 6.3, true);
    slab(b, vec3(-95.6, 22.4, 47.9), 5.4, 1.46, 1.3, Mat::Rock);
    bank(b, vec3(-93.2, 29., 49.3), -Z, 2., 6.5, true);
    bank(b, vec3(-101.6, 29., 67.6), Z, 2.6, 13., false);
    bank(b, vec3(-95.6, 29., 67.5), Z, 3.4, 13., false);
    for (x, y, z, w) in [(-101.8, 25.7, 68.7, 1.9), (-98.3, 22.4, 69., 1.8), (-94.7, 19.1, 69.3, 2.)] {
        slab(b, vec3(x, y, z), w, 1.5, 1.5, Mat::Rock);
        // Broken out of the cliff, not put there: the block bulges below its lip.
        for s in [-1., 0., 1.] {
            let q = vec3(x + s * w * 0.72, y - 1.12 - 0.2 * s, z + 0.35 - 0.3 * s.abs());
            b.buf(Mat::Rock, q).append(&terrain::boulder(q, vec3(w * 0.62, 1.06, 1.55), (x * 7. + s * 3.) as i32), Mat4::IDENTITY);
        }
        let edge = vec3(x, y - 0.1, z + 1.54);
        terrain::curtain(b, edge - X * w * 0.9, edge + X * w * 0.9, Z, 1.9, x < -100., (x + 300.) as u32);
        terrain::fern(b, vec3(x - w * 0.7, y, z - 0.9), 0.7, (x + 400.) as u32);
    }
    // The outside stair and the mill race meet above the six weights.
    let left = C - X * 7.69 - Z * 12.;
    pier(b, C - Z * 19.98 - Y * 3.083, left - Z * 7.98 - Y * 3.083, 3.02, None);
    stair(b, left - Z * 7.98 - Y * 3., left, 3.39, Mat::Stone);
    pier(b, left - Y * 0.043, left + Z * 6. - Y * 0.043, 3.39, None);
    // Tension the cable, then leap from the final tread for the hook.
    stair(b, C + Z * 10., C + Z * 14. + Y * 3., 4.94, Mat::Wood);
    face(b, C + Z * 14.55 + Y * 2.97, Z, 2.7, 7.2, true, 0.72);
    pier(b, C + Z * 14. + Y * 3., C + Z * 23. + Y * 3., 5.07, Some(Tension));
    swing(b, C + Z * 28. + Y * 3., -X, false);
    // Once the bridge is down it roofs the climb below it. This one stays open.
    bank(b, vec3(-103.5, 18.97, 113.2), Z, 1.7, 5., true);
    bank(b, C + Z * 33. + Y * 3., -Z, 2.6, 7.2, false);
    let head = L + X * 22.;
    face(b, head + X * 0.1 - Y * 0.01, X, 3.9, 6.6, true, 4.6);
    pier(b, head, head + X * 10., 4.87, Some(Cable));
    bank(b, head + X * 9.9 - Y * 0.01, -X, 2.5, 6.6, false);
    sill(b);
}

/// The great root that dams the lake. A single arch lets the stream through,
/// three metres down, and light comes out of it from the other side.
fn sill(b: &mut Builder) {
    let at = vec3(-38., 0., 202.);
    b.solid_at(Mat::Rock, Frame3::at(at.with_y(23.1)), vec3(1.7, 4.3, 18.));
    for s in [-1., 1.] {
        b.solid_at(Mat::Rock, Frame3::at(at + vec3(0., 15., s * 10.6)), vec3(1.63, 4.2, 7.33));
        let e = at + Z * s * 3.2;
        trunk(b, &[e + Y * 12., e + Y * 18. + X * 0.3, e + Y * 23. + Z * s * 2., e + Y * 27.6 + Z * s * 7.], 1.5, 1.1, BARK);
        for x in [-1., 1.] {
            b.level.lamps.push(PointLight { pos: at + vec3(x * 3.4, 17.4, s * 2.4), color: vec3(0.16, 0.9, 0.8), radius: 7. });
            for k in 0..4 {
                let q = at + vec3(x * 2.1, 15.2 + 0.2 * k as f32, s * (3. + 0.5 * k as f32));
                b.buf(Mat::Glow, q).tube(&[q, q + vec3(0.2 * x, 0.7 + 0.2 * k as f32, 0.)], 0.1, 0.02, 7);
            }
        }
    }
    for (y, r, z) in [(20.6, 2.4, 0.), (24.4, 2.1, 1.5), (27., 1.5, -1.)] {
        trunk(b, &[at + vec3(0.6, y + 1.6, -19. + z), at + vec3(-0.7, y, -6. + z), at + vec3(0.8, y + 0.3, 7. + z), at + vec3(0., y + 2.2, 20. + z)], r, r * 0.8, BARK);
    }
    for x in [-1., 1.] {
        terrain::hanging_vines(b, at + vec3(x * 2.3, 26.6, -12.), at + vec3(x * 2.3, 26.6, 12.), X * x, 4.4, 7001 + (x > 0.) as u32);
    }
}

fn east(b: &mut Builder) {
    // Short reed causeway between the fen and the drowned quarry.
    bank(b, K + Z * 20.1 - Y * 0.05, Z, 4.2, 6.6, true);
    pier(b, K + Z * 19.98 - Y * 0.043, K + Z * 30.02 - Y * 0.043, 5.52, Some(Sluice));
    bank(b, K + Z * 29.9 - Y * 0.05, -Z, 2.9, 6.6, false);
    bank(b, K + Z * 38.5, Z, 2.8, 6.8, true);
    swing(b, K + Z * 43.5, -X, false);
    stack(b, K + Z * 50.4 + Y * 0.1, 2.1, 10.);
    b.vines(K + Z * 47.6 - Y * 4.1, -Z, 1., 4.1, true);
    b.solid_at(Mat::Rock, Frame3::at(K + Z * 48.53 - Y * 4.6), vec3(1.2, 4.58, 0.91));
    swing(b, K + Z * 57.4 + Y * 0.1, X, false);
    bank(b, K + Z * 62., -Z, 2.8, 6.8, true);
    // Three trunks lie across the fen for whoever wants to stay dry.
    for (a, c) in [(vec3(30., 7.2, -11.), vec3(41., 6.7, -9.)), (vec3(44.2, 6.7, -8.4), vec3(55., 6.7, -3.)), (vec3(58.4, 6.7, -2.2), vec3(70., 6.9, -6.))] {
        trunk(b, &[a, a.lerp(c, 0.5) + Y * 0.2, c], 0.95, 0.75, BARK);
    }
    let tail = M - X * 21. + Y * 3.;
    stair(b, M - X * 10., tail, 6.02, Mat::StoneDeep);
    face(b, tail - X * 0.55 - Y * 0.01, -X, 4.1, 6.8, true, 0.72);
    pier(b, tail, tail - X * 10., 5.4, Some(Reed));
    bank(b, tail - X * 9.9 - Y * 0.01, X, 2.8, 6.8, false);
    // Roots out of the dale, back to the first clearing.
    bank(b, vec3(19., 10., 21.), Z, 2., 6.2, true);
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
    bank(b, end - Z * 0.06 - Y * 0.01, -Z, 2.7, 10.6, false);
}

// The top level changes material each time the view changes. Between
// the flowers, the bamboo tower and the rain organ the route folds back
// along the edge of the garden. The return overlooks the lower feeders.
fn upper(b: &mut Builder) {
    for (p, x, z, mat) in [
        (F, 10.43, 8.73, Mat::Wood),
        (O, 10.47, 10.58, Mat::Wood),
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
    face(b, N + Z * 17.6 + Y * 3.99, Z, 4.1, 8., true, 0.72);
    swing(b, N + Z * 30.93 + Y * 4., X, false);
    bank(b, N + Z * 35.9 + Y * 4., -Z, 2.8, 8., false);
    // The fern hollow: two bars, the head of a stump, and the wet roots of
    // the fig. Whoever falls takes the long climb from the floor.
    bank(b, vec3(0., 30., 150.3), Z, 2.3, 7.3, true);
    bars(b, vec3(0., 32.6, 153.65), Z, 2, 10.5);
    stack(b, vec3(0., 29., 162.9), 2.2, 7.4);
    face(b, vec3(0., 33., 168.4), -Z, 2.3, 10.2, true, 3.6);
    pier(b, vec3(0., 32.96, 182.), F - Z * 8.73 - Y * 0.04, 4.6, None);
    // A second hook above the fern curtain, visible through the petals.
    let throat = F + Z * 23. + Y * 2.;
    stair(b, F + Z * 8.73, throat - Z * 6.17, 4.87, Mat::Stone);
    pier(b, throat - Z * 6.17, throat - Z * 5., 4.86, None);
    swing(b, throat, -X, true);
    pier(b, throat + Z * 5., throat + Z * 7.41, 5.14, None);
    bank(b, O + vec3(11.5, -0.02, -8.), X, 1.5, 8.4, true);
    nursery::build(b);
    slab(b, vec3(42.6, 45.01, 282.4), 2.8, 3., 1.04, Mat::PavingDeep);
    bank(b, G + Z * 10.42 - Y * 0.01, Z, 7.4, 6., false);
    let tongue = G - Z * 19. - X * 4. + Y * 2.;
    stair(b, G - Z * 10.39 - X * 4., tongue, 4.72, Mat::Stone);
    face(b, tongue - Z * 0.55 - Y * 0.01, -Z, 3.6, 7.4, true, 0.72);
    pier(b, tongue, tongue - Z * 11.2, 4.26, Some(Pawl));
    bank(b, tongue - Z * 11.1 - Y * 0.01, Z, 2.3, 7.4, false);
    pier(b, vec3(92., 48.96, 172.), vec3(92., 48.96, 160.77), 4.3, None);
}

/// A broken bough makes a safe anchorage. Below it, a slung timber
/// cage has an uphill exit back to the same takeoff, on either bank.
fn swing(b: &mut Builder, mid: Vec3, side: Vec3, net: bool) {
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
    b.leg(Move::Swing, mid - Z * 5.3, mid + Z * 5.3);
    if !net {
        return;
    }
    let low = mid - Y * 4.37;
    slab(b, low, 2.59, 5.09, 0.37, Mat::Wood);
    b.leg(Move::Walk, low - Z * 4.38, low + Z * 4.38);
    for i in -9..=9 {
        let at = low + Z * i as f32 * 0.492;
        b.buf(Mat::Wood, low)
            .tube(&[at - X * 2.57, at + X * 2.57], 0.032, 0.031, 6);
    }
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
