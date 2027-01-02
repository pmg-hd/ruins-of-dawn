//! Four looping walks across the roofscape. In the flooded alleys the
//! sill goes straight into the carved stairs in diving.rs.
use super::*;
use stone::*;

const T: Vec3 = vec3(10., 9., 64.);
pub(super) const SHELL: Vec3 = vec3(59., 8., 137.);

fn paving(b: &mut Builder, p: Vec3, w: f32, h: f32, m: Mat) {
    slab(b, p, w, h, 1.37, m);
    // Ground below the beds is laid first. The turf, not the paving
    // underneath, is the planting surface in these three courts.
    if [B, K, N].contains(&p) {
        b.footprints.pop();
    }
    let foot = (p.y + 14.) * 0.5;
    solid(
        b,
        Mat::StoneDeep,
        p - Y * (foot + 0.67),
        vec3(w - 0.48, foot - 0.42, h - 0.58),
        WHITE,
    );
    if [B, K, N].contains(&p) {
        b.footprints.pop();
    }
    for k in [-1., 1.] {
        for (a, hw) in [
            (Z * (h - 0.16) * k, vec3(w + 0.06, 0.17, 0.24)),
            (X * (w - 0.16) * k, vec3(0.24, 0.17, h - 0.39)),
        ] {
            painted(b, Mat::Marble, p + a - Y * 0.69, hw, SEA, 0.047);
        }
    }
    for d in [X, -X, Z, -Z] {
        let (length, width) = if d.x == 0. { (h, w) } else { (w, h) };
        let lat = Y.cross(d);
        let q = p + d * (length - 0.77);
        let n = ((width - 0.53) * 1.45).round() as i32;
        let stride = (width - 0.55) * 2. / n as f32;
        for i in 0..n {
            let point = q + lat * ((i as f32 + 0.5) * stride - width + 0.55);
            let tile = Frame3::yaw(point - Y * 0.032, dir_yaw(d));
            let g = b.buf(Mat::Marble, point);
            g.tint = if i % 4 == 0 { BLUE } else { SEA };
            g.bevel_box(tile, vec3(stride * 0.49, 0.051, 0.294), 0.026);
            g.tint = Vec3::ONE;
        }
    }
    b.leg(Move::Walk, p - Z * 3.65, p);
}
fn base(b: &mut Builder, p: Vec3, r: f32) {
    let mut g = Buf::default();
    g.lathe(
        Frame3::at(p),
        &[
            (r * 1.32, -p.y - 14.),
            (r * 1.13, -5.6),
            (r, -4.7),
            (r, -2.6),
            (r * 1.31, -1.7),
            (r * 1.47, -0.27),
            (0., -0.27),
        ],
        10,
        false,
    );
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Stone, p).append(&g, Mat4::IDENTITY);
}
fn walk(b: &mut Builder, p: Vec3, c: Vec3, width: f32) {
    let d = (c - p).normalize();
    let lat = Y.cross(d);
    let length = c.distance(p);
    let mid = (p + c) * 0.5;
    let at = Frame3::yaw(mid - Y * 0.595, dir_yaw(d));
    let h = vec3(width * 0.5, 0.595, length * 0.5);
    b.show_at(Mat::Paving, at, h, WHITE);
    b.hull_at(at, h - vec3(0.055, 0., 0.027), Surface::Stone);
    let n = (length / 9.3).ceil() as i32;
    for i in 0..n {
        let pt = p.lerp(c, (i as f32 + 0.5) / n as f32);
        base(b, pt, width * 0.271);
    }
    for s in [-1., 1.] {
        let edge = mid + lat * s * (width * 0.5 - 0.219);
        b.show_at(
            Mat::Marble,
            Frame3::yaw(edge - Y * 0.173, dir_yaw(d)),
            vec3(0.264, 0.21, length * 0.5 - 0.26),
            BLUE,
        );
        let steps = (length / 3.5).ceil() as i32;
        for i in 0..steps {
            let k = (i as f32 + 0.5) / steps as f32 - 0.5;
            let t = edge + d * (k * length);
            beam(b, t - Y * 0.65, t + Y * 1.24, 0.137, WHITE);
            rod(b, Mat::Gold, t + Y * 1.19, t + Y * 1.33, 0.162, WHITE);
        }
        for y in [0.51, 1.07] {
            let a = edge + Y * y;
            beam(
                b,
                a - d * (length * 0.5),
                a + d * (length * 0.5),
                0.073,
                WHITE,
            );
        }
    }
    b.leg(Move::Walk, p + d * 0.17, c - d * 0.17);
}
fn planks(b: &mut Builder, a: Vec3, c: Vec3, width: f32) {
    pier(b, a, c, width, None);
    let d = (c - a).normalize();
    let lat = Y.cross(d);
    let n = (a.distance(c) / 6.42).ceil() as i32;
    for side in [-1., 1.] {
        let out = lat * (side * (width * 0.5 - 0.21));
        for i in 0..n {
            let p = a.lerp(c, (i as f32 + 0.5) / n as f32) + out;
            let q = p.with_y(-10.);
            beam(b, q, p + Y * 1.21, 0.194, WHITE);
            for h in [0.78, 0.96] {
                ring(b.buf(Mat::Cloth, p), p + Y * h, Y, 0.199, 0.063, 8);
            }
            if i > 0 {
                rope(b, p + Y, p + Y - (c - a) / n as f32, 0.37, 0.047);
            }
        }
    }
}
fn bridge(b: &mut Builder, p: Vec3, d: Vec3, key: Flag) {
    let side = Y.cross(d);
    // A submerged deck could catch a fall eight metres below the pier.
    // Keep both approaches usable while the shutter is closed.
    pier(b, p, p + d * 11., 5.25, None);
    let mid = p + d * 5.5;
    let rot = Quat::from_rotation_y(dir_yaw(d));
    let tint = match key {
        Diversion | AirLock => SEA,
        PearlWeight | BeaconLatch => BLUE,
        SchoolBell | Towline => RED,
        _ => COPPER,
    };
    let mut grille = Model::new();
    for i in -6..=6 {
        let at = side * i as f32 * 0.437;
        let wood = buf(&mut grille, Mat::Wood);
        wood.tint = tint;
        wood.bevel_box(Frame3 { at, rot }, vec3(0.181, 2.82, 0.16), 0.062);
    }
    for j in [-1., 1.] {
        let at = Y * j * 2.47;
        buf(&mut grille, Mat::Gold).bevel_box(Frame3 { at, rot }, vec3(2.89, 0.124, 0.238), 0.038);
        let hub = d * j * 0.187 - Y * 0.78;
        for row in -4..=4 {
            let u = row as f32 * 0.283;
            let arm = side * u.sin() + Y * u.cos();
            let end = hub + arm * (1.88 - 0.28 * u.abs());
            buf(&mut grille, Mat::Gold).tube(&[hub, end], 0.046, 0.119, 7);
            ball(buf(&mut grille, Mat::Marble), end, 0.152);
        }
        ball(buf(&mut grille, Mat::Ember), hub, 0.31);
    }
    heights::moving(
        b,
        grille,
        mid + Y * 2.77,
        vec3(2.89, 2.82, 0.256),
        rot,
        -Y * 5.84,
        key,
    );
    for s in [-1., 1.] {
        let foot = mid + side * s * 3.03;
        beam(b, foot.with_y(-12.), foot + Y * 6.51, 0.409, WHITE);
        for y in [0.46, 4.42, 5.091, 5.89] {
            ring(b.buf(Mat::Trim, foot), foot + Y * y, Y, 0.428, 0.097, 12);
        }
        // Seat the lantern on a raised post. A leap from the adjoining
        // roof can reach the cornice just below its brass handle.
        beam(b, foot + Y * 6.26, foot + Y * 7.788, 0.311, WHITE);
        buoy(b, foot + Y * 7.959, true);
        let mut handle = Buf::default();
        ring(&mut handle, foot + Y * 8.429, Z, 0.15, 0.038, 10);
        b.mesh_hull(&handle, Surface::Stone);
        // Deep jambs stop a sideways leap around the shutter. Daylight
        // still passes through a bronze comb above the stone dado.
        for sign in [-1., 1.] {
            let centre = foot + d * sign * 2.914 - side * s * 0.251;
            let face = Frame3 {
                at: centre + Y * 2.67,
                rot,
            };
            b.hull_at(face, vec3(0.263, 2.92, 2.65), Surface::Stone);
            b.show_at(
                Mat::Marble,
                Frame3 {
                    at: centre + Y * 0.54,
                    rot,
                },
                vec3(0.294, 0.83, 2.657),
                tint,
            );
            b.show_at(
                Mat::Marble,
                Frame3 {
                    at: centre + Y * 5.44,
                    rot,
                },
                vec3(0.31, 0.213, 2.651),
                WHITE,
            );
            for j in -5..=5 {
                let q = centre + d * j as f32 * 0.486;
                rod(b, Mat::Gold, q + Y * 1.27, q + Y * 5.45, 0.142, WHITE);
            }
        }
    }
    beam(
        b,
        mid - side * 3.53 + Y * 6.,
        mid + side * 3.53 + Y * 6.,
        0.347,
        WHITE,
    );
    for side in [side, -side] {
        for q in [p, p + d * 11.] {
            let at = q + side * 3.04;
            beam(b, at.with_y(-12.), at + Y * 5.82, 0.29, WHITE);
            rod(b, Mat::Gold, at + Y * 5.51, at + Y * 5.96, 0.401, WHITE);
            ring(b.buf(Mat::Gold, at), at + Y * 2.59, side, 0.39, 0.085, 16);
        }
    }
    heights::wheel(b, mid + side * 3.22 + Y * 4.98, side, 1.32, key, false);
}

pub(super) fn build(b: &mut Builder) {
    for (p, w, d, m) in [
        (A, 10., 12., Mat::Paving),
        (B, 12., 12., Mat::Paving),
        (J, 13., 13., Mat::Paving),
        (C, 12., 12., Mat::Marble),
        (K, 13., 12., Mat::Paving),
        (D, 13., 12., Mat::Paving),
        (T, 9., 9., Mat::Stone),
        (L, 11., 13., Mat::Paving),
        (E, 13., 13., Mat::Marble),
        (M, 12., 12., Mat::Paving),
        (SHELL, 9., 9., Mat::Paving),
        (F, 14., 15., Mat::PavingDeep),
        (N, 12., 12., Mat::Paving),
        (G, 13., 14., Mat::Marble),
        (O, 12., 13., Mat::Paving),
        (H, 14., 12., Mat::Paving),
    ] {
        paving(b, p, w, d, m);
    }
    stair(b, A + Z * 12., vec3(10., 2., -49.), 9.4, Mat::Stone);
    // High side of the market. Two fish stalls hide the first turn.
    planks(b, B - X * 12., B - X * 19., 7.24);
    stair(b, B - X * 19., J + X * 22., 7.22, Mat::Stone);
    walk(b, J + X * 22., J + X * 13., 7.13);
    // The parapet around the two bath roofs.
    bridge(b, C + Z * 12., Z, BathShutter);
    slab(b, C + Z * 24.18, 5.51, 1.21, 0.89, Mat::Stone);
    planks(b, C + Z * 25.36 + X * 3., C + Z * 28. + X * 3., 4.51);
    stair(
        b,
        C + Z * 28. + X * 3.,
        K - Z * 19. + X * 3.,
        4.16,
        Mat::Stone,
    );
    stair(
        b,
        C + Z * 25.36 - X * 3.,
        K - Z * 28. - X * 3.,
        4.06,
        Mat::Wood,
    );
    let a = K - Z * 28. - X * 3.;
    slab(b, a + Z * 1.13, 2.1, 1.15, 0.56, Mat::Stone);
    slab(b, a + Z * 6.35 + X * 0.28, 1.63, 1.13, 0.94, Mat::Marble);
    b.leg(Move::Jump, a + Z * 2.14, a + Z * 5.37);
    b.leg(Move::Jump, a + Z * 7.37, a + Z * 10.51);
    beam(
        b,
        a + Z * 6.35 + X * 0.28 - Y * 6.91,
        a + Z * 6.35 + X * 0.28 - Y * 0.73,
        0.46,
        WHITE,
    );
    // A lower room on the dry side provides a route back after a slip.
    let low = (a + Z * 6.34).with_y(9.);
    slab(b, low, 2.64, 4.99, 1.3, Mat::Wood);
    b.leg(Move::Walk, low - Z * 3.4 - X * 2., low + Z * 2.6 - X * 2.);
    ladder(b, a + Z * 2.12, Z, 7., 1.53);
    planks(b, K - Z * 19. + X * 3., K - Z * 12. + X * 3., 4.21);
    planks(b, K - Z * 17.77 - X * 3., K - Z * 12. - X * 3., 4.33);
    bridge(b, K + X * 13., X, Towline);
    let mid = K + X * 41.;
    planks(b, K + X * 24., mid - X * 5., 5.9);
    tackle(b, mid, X);
    planks(b, mid + X * 5., D - X * 13., 5.83);
    bridge(b, D + X * 13., X, Diversion);
    stair(b, D + X * 24., T - X * 9., 6.13, Mat::Wood);
    stair(b, T - Z * 9., B + Z * 36., 6., Mat::Stone);
    walk(b, B + Z * 36., B + Z * 12., 5.53);
    bridge(b, B + X * 12., X, Diversion);
    planks(b, B + X * 23., L - X * 11., 6.23);
    // A choice above the school. The high door and the drain share the bell.
    bridge(b, E + Z * 13., Z, SchoolBell);
    stair(b, E + Z * 24., SHELL - Z * 16., 6.07, Mat::Stone);
    walk(b, SHELL - Z * 16., SHELL - Z * 9., 5.83);
    pier(b, SHELL - X * 9., M + X * 12., 6.34, None);
    bridge(b, M - X * 12., -X, ReserveFeed);
    pier(b, M - X * 23., vec3(-5.01, 8., 137.), 7.32, None);
    airworks::quay(b);
    pier(b, vec3(-26.239, 8., 137.), F + X * 14., 7.32, None);
    // Twin shortcuts meet on the sides of the plaza, clear of the pipes.
    let d = D + Z * 12.;
    stair(b, d, F - Z * 33., 6.34, Mat::Stone);
    bridge(b, F - Z * 33., Z, AirLock);
    planks(b, F - Z * 22., F - Z * 15., 5.26);
    let o = O - Z * 13.;
    stair(b, o, F + Z * 35., 5.34, Mat::Wood);
    bridge(b, F + Z * 35., -Z, PearlWeight);
    planks(b, F + Z * 24., F + Z * 15., 5.65);
    bridge(b, G + X * 13., X, PearlWeight);
    stair(b, G + X * 24., O - X * 27., 5.8, Mat::Stone);
    walk(b, O - X * 27., O - X * 12., 6.17);
    bridge(b, O + X * 12., X, BeaconLatch);
    stair(b, O + X * 23., H - X * 48., 5.96, Mat::Stone);
    surf(b);
}

pub(super) fn ladder(b: &mut Builder, top: Vec3, d: Vec3, h: f32, w: f32) {
    let side = Y.cross(d);
    let face = Frame3::yaw(top - Y * h * 0.5 - d * 0.36, dir_yaw(d));
    b.show_at(
        Mat::Wood,
        face,
        vec3(w + 0.23, h * 0.5 - 0.097, 0.36),
        COPPER,
    );
    b.hull_at(face, vec3(w + 0.16, h * 0.5 - 0.11, 0.339), Surface::Wood);
    b.level.walls.push(crate::world::ClimbWall {
        center: top - Y * h * 0.5,
        normal: d,
        half_w: w,
        half_h: h * 0.5,
        top_exit: true,
    });
    for i in 0..(h / 0.38) as i32 {
        let p = top + d * 0.093 - Y * (0.19 + i as f32 * 0.38);
        rod(
            b,
            Mat::Trim,
            p - side * (w - 0.08),
            p + side * (w - 0.08),
            0.073,
            WHITE,
        );
    }
    for u in [-1., 1.] {
        let p = top + d * 0.081 + side * (u * (w - 0.15));
        rod(b, Mat::Cloth, p, p - Y * h, 0.071, OCHRE);
    }
}
pub(super) fn tackle(b: &mut Builder, p: Vec3, d: Vec3) {
    let side = Y.cross(d);
    let top = p + Y * 9.19;
    b.grapple_facing(p + Y * 7.7, 5.5, top, d);
    b.leg(Move::Swing, p - d * 5.4, p + d * 5.4);
    let low = p - Y * 4.57;
    let span = d.abs() * 5.11 + side.abs() * 2.98;
    slab(b, low, span.x, span.z, 0.71, Mat::Wood);
    b.leg(Move::Walk, low - d * 4., low + d * 4.);
    for k in [1., -1.] {
        ladder(b, p + d * 4.74 * k, -d * k, 4.57, 1.75);
        let q = p + side * (k * 5.11);
        beam(b, q.with_y(-14.), q + Y * 10.3, 0.571, WHITE);
        beam(b, q + Y * 4.96, top, 0.313, WHITE);
        beam(b, q - Y * 4.53, low + side * (2.31 * k), 0.39, WHITE);
        chain(b, top + side * k * 4.26, low + side * k * 3.08);
        buoy(b, q + Y * 3.4 - side * k * 0.61, true);
        ring(b.buf(Mat::Gold, q), q + Y * 7.85, Y, 0.61, 0.12, 13);
    }
    beam(b, top - side * 6.81, top + side * 6.81, 0.42, WHITE);
}
fn surf(b: &mut Builder) {
    let a = H - X * 48.;
    planks(b, a, a + X * 8., 5.81);
    for (i, dz) in [(0, 0.), (1, 0.66), (2, -0.35)] {
        let p = a + X * (13. + i as f32 * 5.95) + Z * dz;
        slab(b, p, 1.49, 2.15, 0.93, Mat::Paving);
        let mut band = Buf::default();
        for dy in [-0.273, -0.804] {
            let q = p + Y * dy;
            painted(
                b,
                Mat::Marble,
                q,
                vec3(1.543, 0.166, 2.216),
                if i == 1 { SEA } else { BLUE },
                0.061,
            );
            band.bevel_box(Frame3::at(q + Y * 0.148), vec3(1.574, 0.044, 2.251), 0.017);
        }
        b.buf(Mat::Trim, p).append(&band, Mat4::IDENTITY);
        for dir in [-1., 1.] {
            for j in -1..=1 {
                let q = p + vec3(dir * 1.22, 0.024, j as f32 * 1.39);
                painted(b, Mat::Marble, q, vec3(0.188, 0.017, 0.593), OCHRE, 0.011);
            }
            let q = p + Z * dir * 1.898;
            let mut cleat = Buf::default();
            cleat.lathe(
                Frame3::at(q),
                &[
                    (0.326, -0.72),
                    (0.28, 0.13),
                    (0.33, 0.21),
                    (0.239, 0.396),
                    (0., 0.398),
                ],
                11,
                false,
            );
            b.mesh_hull(&cleat, Surface::Wood);
            b.buf(Mat::Wood, q).append(&cleat, Mat4::IDENTITY);
            ring(b.buf(Mat::Trim, q), q + Y * 0.118, Y, 0.32, 0.066, 11);
            ball(b.buf(Mat::Ember, q), q + Y * 0.34, 0.138);
        }
        for s in [-1., 1.] {
            let q = p - X * 0.49 * s;
            let hue = if i == 1 { OCHRE } else { SEA };
            for k in [1., -1.] {
                rod(
                    b,
                    Mat::Marble,
                    q - Z * 0.49 * k - X * 0.28,
                    q + X * 0.094,
                    0.047,
                    hue,
                );
            }
        }
        for d in [-1., 1.] {
            beam(
                b,
                p + Z * d * 1.42 - Y * 0.51,
                (p + Z * d * 1.79).with_y(-12.),
                0.43,
                WHITE,
            );
        }
        let start = a + X * (8.02 + i as f32 * 5.95);
        if i == 0 {
            b.leg(Move::Jump, start, start + X * 3.49);
        }
        if i < 2 {
            b.leg(Move::Jump, p + X * 1.42, p + X * 4.53);
        }
    }
    let end = a + X * 29.45;
    planks(b, end, H - X * 14., 5.31);
    b.leg(Move::Jump, a + X * 26.31, end + X * 0.12);
    let low = a + X * 18.7 - Y * 6.39;
    slab(b, low, 11.12, 3.31, 0.89, Mat::Wood);
    b.leg(Move::Walk, low - X * 9., low + X * 9.);
    for s in [-1., 1.] {
        let p = low + X * (10.52 * s);
        ladder(b, p + Y * 6.39, -X * s, 6.39, 1.52);
        for k in [-1., 1.] {
            let q = p + Z * (k * 3.07);
            beam(b, q - Y * 0.47, q.with_y(-15.), 0.32, WHITE);
            rope(b, q, q - X * s * 20.98, 0.61, 0.103);
        }
    }
}
