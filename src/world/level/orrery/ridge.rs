//! Three connected courts around a flooded meridian. The lower court
//! winds between gardens, the north arcade climbs above the dome.
use super::*;
pub(super) mod clock;
mod loom;
mod scrolls;
pub(super) use scrolls::{CATCH, ROSES};
mod roof;
pub(super) use loom::HANDS;
mod suns;
use crate::world::{SpawnKind, Watch};

pub(super) const COURT_RADIUS: f32 = 12.;
pub(super) const COURTS: [(Vec3, Vec3, Option<Flag>); 14] = [
    (A, Z, None),
    (J, Z, None),
    (B, X, Some(TransitStep)),
    (K, Z, Some(TransitStep)),
    (C, Vec3::NEG_Z, Some(CloudScreen)),
    (L, Z, Some(MirrorDrain)),
    (D, Vec3::NEG_Z, Some(CrescentRail)),
    (M, Z, Some(MoonAligned)),
    (E, Z, Some(IrisLeaf)),
    (N, Z, Some(BeamReady)),
    (F, X, Some(StarAperture)),
    (O, Z, Some(StarDisk)),
    (G, Vec3::NEG_Z, Some(TrackShoe)),
    (H, Z, Some(BirdAligned)),
];

pub(super) fn build(b: &mut Builder) {
    for (p, face, needs) in COURTS {
        court(b, p, COURT_RADIUS);
        // The first save has moved out to where she enters the mountain. The others keep their numbers.
        if p == A {
            b.checkpoint_after(entrance::START, 0., Aabb::around(entrance::START, vec3(2., 1.6, 2.)), None);
            continue;
        }
        b.checkpoint_after(p, dir_yaw(face), Aabb::around(p, vec3(9., 1.6, 9.)), needs);
    }
    // The first climb passes through a ruined belfry, turning at the oak.
    let oak = A + vec3(0., 4., 26.);
    stair(b, A + Z * 12., oak - Z * 4., 7.);
    landing(b, oak + X * 3., 7., 4., Mat::Paving);
    stair(b, oak + X * 6. + Z * 4., J + X * 6. - Z * 12., 5.);
    garden::arch(b, oak + X * 6. + Z * 2., Z, 5.6);
    terrain::tree(b, oak - X * 2., 8., 4.8, 0.25, 717);
    // A missing section of the aqueduct comes up into the open lintel.
    corridor(b, J, B, TransitStep, Mat::Stone);
    for (p, d) in [(J, X), (B, -X)] {
        landing(b, p + d * 11. - Z * 8. - Y * 0.09, 3.2, 3., Mat::Wood);
    }
    heights::shuttle(b, J, B, TransitStep, 8.);
    // The east cloister descends around the spring.
    let basin = B + vec3(26., -3., 0.);
    stair(b, B + X * 12., basin - X * 5., 6.);
    landing(b, basin + Z * 3., 5., 7., Mat::PavingDeep);
    stair(b, basin + X * 5. + Z * 7., K - X * 12. + Z * 7., 5.);
    landing(
        b,
        K - X * 9.53 + Z * 7. - Y * 0.138,
        2.54,
        2.62,
        Mat::Paving,
    );
    landing(b, J + X * 6. - Z * 9.86 - Y * 0.133, 2.63, 2.23, Mat::Stone);
    garden::arch(b, basin - X * 3., X, 6.);
    corridor(b, K, C, CloudScreen, Mat::Tiles);
    cistern(b);
    // Two exits from the far shore. A narrow trellis looks down on the
    // spillway, the other stair runs beneath the blue gallery.
    for s in [-1., 1.] {
        let a = DRAIN + X * 13. * s - Z * 2.;
        let c = L + X * 13. * s + Z * 6.;
        // Turn into the mill before the raised lip of the outgoing stair.
        landing(
            b,
            c - Z * 1.53 - X * 2.85 * s - Y * 0.067,
            5.25,
            1.55,
            Mat::Paving,
        );
        stair(b, a, c, 4.6);
    }
    // The workshop is on the low side of the carriage. Two flights flank
    // a counterweighted span.
    corridor(b, L, D, CrescentRail, Mat::Wood);
    // Return by car or on foot along the dogleg around the dome.
    let bend = vec3(0., 28., -72.);
    plinth(b, bend, 7., 6., Mat::Paving);
    walk(b, D - X * 12., D - X * 19., 5., Mat::Wood);
    bridge(b, D - X * 19., D - X * 29., 5., MoonAligned);
    walk(b, D - X * 29., bend + X * 7., 5., Mat::Wood);
    // The return from the bend passes through the clock housing.
    // Both car stops have their own landing, clear of the diagonal.
    for (p, dir) in [(D, 1.), (B, -1.)] {
        let f = (B - D).with_y(0.).normalize();
        let at = p + f * dir * 15. + Y.cross(f) * 5.;
        landing(b, at - f * dir * 3.8 - Y * 0.155, 3.4, 3.4, Mat::Wood);
    }
    heights::shuttle(b, D, B, MoonAligned, 5.);
    corridor(b, B, M, MoonAligned, Mat::PavingDeep);

    // Tower to prism court. The enclosed arch has a swing. The exposed
    // shoulder rises beyond the parapet and doubles back to the court.
    let gap = vec3(-26., 35., 52.);
    stair(b, M - X * 12., gap + X * 6., 6.);
    walk(b, gap + X * 6., gap + X * 5., 6., Mat::Paving);
    crossing(b, gap, -X);
    walk(b, gap - X * 5., gap - X * 6., 6., Mat::Paving);
    stair(b, gap - X * 6., E + X * 12., 6.);
    shutter(b, M - X * 11., -X, 6., IrisLeaf);
    let start = M - X * 9. - Z * 11.;
    let end = E + X * 9. - Z * 11.;
    for p in [start, end] {
        landing(b, p + Z * 1.95 - Y * 0.069, 2., 2.05, Mat::Stone);
    }
    stair(b, start, start + vec3(0., 3., -7.), 4.);
    stair(b, end, end + vec3(0., -3., -7.), 4.);
    let west = end + vec3(0., -3., -9.);
    let east = start + vec3(0., 3., -9.);
    for p in [east, west] {
        landing(b, p, 2.5, 2., Mat::Stone);
    }
    walk(b, east - X * 2.5, east - X * 12., 3.4, Mat::Rock);
    bridge(b, east - X * 12., west + X * 12., 3.4, IrisLeaf);
    walk(b, west + X * 12., west + X * 2.5, 3.4, Mat::Rock);
    court(b, UPPER, 6.);
    // Two stone lobes take the weight of the solar collectors. They leave
    // the launch ledge under the eastern lip clear of the grapple.
    for s in [-1., 1.] {
        plinth(
            b,
            UPPER + X * 6. * s + Z * 4.95 - Y * 0.134,
            4.8,
            4.54,
            Mat::PavingDeep,
        );
    }
    plinth(b, UPPER + Z * 7. - Y * 0.04, 4.3, 4.6, Mat::Paving);
    // The circular receiver sits outboard of the spillway on its own
    // scalloped corbel. An apron keeps both sides accessible.
    landing(
        b,
        UPPER - X * 4.79 - Z * 0.37 - Y * 0.09,
        2.25,
        2.85,
        Mat::PavingDeep,
    );
    walk(b, E - X * 12., E - X * 14., 6., Mat::Stone);
    crossing(b, E - X * 19., -X);
    walk(b, E - X * 24., E - X * 25., 5.8, Mat::Paving);
    stair(b, E - X * 25., UPPER + X * 6., 5.8);
    // Cross the belfry inside the instrument. The winch holds the
    // floor, so the hanging pipes cannot furnish a route round the lock.
    let u = E.lerp(N, 0.5) - Z * 5.;
    let v = u + Z * 10.;
    stair(b, E + Z * 12., u, 5.4);
    bridge(b, u, v, 5.4, BeamReady);
    stair(b, v, N - Z * 12., 5.4);
    architecture::wind_gallery(b, u, v);
    let halo = N + vec3(26., 3., 0.);
    stair(b, N + X * 12., halo - X * 5., 6.);
    crossing(b, halo, X);
    walk(b, halo + X * 5., halo + X * 6., 6., Mat::Paving);
    stair(b, halo + X * 6., F - X * 12., 6.);
    shutter(b, N + X * 11., X, 6., StarAperture);

    // The broken roof. Two surviving ribs and a lower recovery gallery.
    let near = F + vec3(19., 2., 0.);
    let far = O + vec3(-19., -2., 0.);
    stair(b, F + X * 12., near, 5.4);
    stair(b, far, O - X * 12., 5.4);
    shutter(b, F + X * 11., X, 5.8, StarDisk);
    roof::crossing(b, near, far);
    roof::counterweights(b);
    // The weights power a counterbalanced car across the ravine. It
    // waits for the pilot and can be recalled from either end.
    plinth(b, O - Z * 14.09 - Y * 0.054, 2.7, 2.216, Mat::Wood);
    plinth(b, G + Z * 14.09 - Y * 0.054, 2.7, 2.216, Mat::Wood);
    funicular::build(b);

    suns::crossing(b);
    // Two short return rides are unlocked late. Suspended platforms
    // cannot be used to reach an unpowered instrument from below.
    for (a, c, key) in [(M, F, StarDisk), (C, G, BirdAligned)] {
        let f = (c - a).with_y(0.).normalize();
        for (p, d) in [(a, f), (c, -f)] {
            landing(b, p + d * 12. - Y * 0.11, 2.5, 2.5, Mat::Wood);
        }
        heights::shuttle(b, a, c, key, 0.);
    }
    walk(b, H + X * 12., H + X * 18., 6., Mat::Paving);
    crossing(b, H + X * 23., X);
    let (shore, berth) = (H + X * 28., H + X * 33.5);
    span(b, shore, berth, 5.6, Mat::Wood, None);
    garden::edges_on(b, shore, berth, 5.6, &[1.]);
    // The garden bridge from the treasury arrives on the other side.
    garden::edges_on(b, berth.with_x(treasury::HALL.x + 2.15), berth, 5.6, &[-1.]);
    b.hull_at(
        Frame3::at(H + X * 35.25 - Y * 0.23),
        vec3(1.76, 0.23, 0.83),
        Surface::Wood,
    );
    // A pair of patrols in the open approaches. Never attack during
    // the dive or the eyepiece, and no extermination requirement.
    for (i, p, axis) in [(0, C, X), (1, O, X)] {
        let a = p + axis * 6. - Z * 3.;
        b.sentry(
            if p == C {
                SpawnKind::Sentinel
            } else {
                SpawnKind::Archer
            },
            a,
            190 + i,
            Watch::Round(a, a - axis * 12.),
        );
        b.trigger(Aabb::around(p, vec3(16., 4., 15.)), Action::Wake(190 + i));
    }
    // Append the watch after the two original encounter IDs.
    loom::build(b);
    scrolls::build(b);
}

fn court(b: &mut Builder, p: Vec3, r: f32) {
    // Cut corners leave sightlines between districts. The foundations
    // flare into rock on the lower terraces and narrow to piers above.
    let mut stone = Buf::default();
    let frame = Frame3::yaw(p, PI / 8.);
    let size = r / (PI / 8.).cos();
    stone.lathe(
        frame,
        &[(size * 0.84, -3.), (size, -0.65), (size, 0.), (0., 0.)],
        8,
        false,
    );
    b.mesh_hull(&stone, Surface::Stone);
    let mat = if p == J || p == A {
        Mat::Stone
    } else if p == M || p == N || p == D {
        Mat::PavingDeep
    } else {
        Mat::Paving
    };
    b.buf(mat, p).append(&stone, Mat4::IDENTITY);
    b.buf(Mat::Frieze, p).lathe(
        frame,
        &[(size * 0.97, -1.32), (size + 0.12, -0.51), (size, -0.42)],
        8,
        false,
    );
    if p.y >= 32. {
        let drum = if p == H || p == F {
            Mat::Plaster
        } else {
            Mat::StoneDeep
        };
        b.buf(drum, p).lathe(
            frame,
            &[
                (size * 0.94, -p.y - 18.),
                (size * 0.74, -14.),
                (size * 0.74, -4.),
                (size * 0.86, -2.75),
            ],
            8,
            false,
        );
        b.buf(Mat::Frieze, p)
            .lathe(frame, &[(size * 0.75, -6.8), (size * 0.75, -5.8)], 8, false);
        for i in 0..8 {
            let a = i as f32 * PI / 4.;
            let dir = vec3(a.sin(), 0., a.cos());
            let side = Y.cross(dir);
            for s in [-1., 1.] {
                let buttress = p + dir * r * 0.74 + side * r * s * 0.24;
                b.show_at(
                    Mat::Stone,
                    Frame3::yaw(buttress - Y * 11., a),
                    vec3(0.56, 8.5, 0.74),
                    vec3(0.76, 0.86, 0.96),
                );
            }
            if p == M || p == O || p == H || p == F {
                super::super::town::pane(
                    b,
                    p + dir * (r * 0.74 + 0.04) - Y * 11.,
                    dir,
                    2.3,
                    super::super::town::Pane::GothicLit,
                );
            }
        }
    } else {
        garden::crag(b, p - Y * 2., r, p.x);
    }
}

pub(super) fn landing(b: &mut Builder, p: Vec3, rx: f32, rz: f32, mat: Mat) {
    plinth(b, p, rx, rz, mat);
    garden::crag(b, p - Y * 1.16, rx.min(rz) * 0.84, p.x);
}
// The exposed ribs, pulley and mouths of the intake are within reach of
// the player. Render the same closed surface that stops the capsule.
fn strut(b: &mut Builder, mat: Mat, a: Vec3, c: Vec3, r: f32, end: f32, sides: usize) {
    let mut beam = Buf::default();
    let axis = c - a;
    beam.cylinder(
        Frame3 {
            at: a,
            rot: Quat::from_rotation_arc(Y, axis.normalize()),
        },
        r,
        end,
        axis.length(),
        sides,
    );
    b.mesh_hull(
        &beam,
        if mat == Mat::Wood {
            Surface::Wood
        } else {
            Surface::Stone
        },
    );
    b.buf(mat, a).append(&beam, Mat4::IDENTITY);
}

fn hoop(b: &mut Builder, p: Vec3, r: f32, edge: f32, mat: Mat) {
    let pts: Vec<_> = (0..=32)
        .map(|i| {
            let a = TAU * i as f32 / 32.;
            p + (X * a.cos() + Y * a.sin()) * r
        })
        .collect();
    let mut rim = Buf::default();
    rim.tube(&pts, edge, edge, 8);
    b.mesh_hull(&rim, Surface::Stone);
    // The surface alone is hollow: whoever drops onto a thick rim at the wrong angle would stand inside it.
    if edge > 0.2 {
        for i in 0..16 {
            let a = TAU * i as f32 / 16.;
            let at = p + (X * a.cos() + Y * a.sin()) * r;
            b.hull_at(Frame3 { at, rot: Quat::from_rotation_z(a) }, vec3(edge * 0.68, r * 0.2, edge * 0.68), Surface::Stone);
        }
    }
    b.buf(mat, p).append(&rim, Mat4::IDENTITY);
}

pub(super) fn plinth(b: &mut Builder, p: Vec3, rx: f32, rz: f32, mat: Mat) {
    let h = vec3(rx, 0.65, rz);
    let frame = Frame3::at(p - Y * h.y);
    b.show_at(mat, frame, h, Vec3::ONE);
    b.hull_at(frame, h - vec3(0.041, 0., 0.041), Surface::Stone);
}

pub(super) fn walk(b: &mut Builder, a: Vec3, c: Vec3, w: f32, mat: Mat) {
    span(b, a, c, w, mat, None);
    garden::edges(b, a, c, w);
}

pub(super) fn stair(b: &mut Builder, from: Vec3, to: Vec3, w: f32) {
    let (a, c) = if from.y < to.y {
        (from, to)
    } else {
        (to, from)
    };
    let n = ((c.y - a.y) / 0.20).ceil() as i32;
    let d = (c - a).with_y(0.).normalize();
    let step = (c - a) / n as f32;
    let yaw = dir_yaw(d);
    for i in 0..n {
        let q = a + step * (i as f32 + 0.5);
        let h = vec3(w * 0.5, 0.64, step.with_y(0.).length() * 0.5);
        let at = Frame3::yaw(q - Y * h.y, yaw);
        let mat = if i % 5 == 0 { Mat::Marble } else { Mat::Stone };
        b.show_at(mat, at, h, Vec3::ONE);
        // Leave enough overlap that the ray and the capsule both hit
        // the lip at the seam, including the bottom stair under water.
        b.hull_at(at, h + Z * 0.003 - X * 0.072, Surface::Stone);
        if i % 5 == 0 {
            b.show_at(
                Mat::Gold,
                Frame3::yaw(q - Y * 0.07 - d * (h.z + 0.019), yaw),
                vec3(h.x - 0.12, 0.026, 0.014),
                Vec3::ONE,
            );
        }
    }
    if w > 3. {
        b.show_at(
            Mat::Stone,
            Frame3::yaw(c - Y * 0.98, yaw),
            vec3(w * 0.483, 0.218, 0.196),
            Vec3::ONE,
        );
    }
    b.leg(Move::Walk, from, to);
    if w >= 4. {
        garden::edges(b, a, c, w);
    }
}

// Colliders and the carved faces travel as one. The inactive span is
// below jump reach, the two shores remain visible from each other.
pub(super) fn bridge(b: &mut Builder, a: Vec3, c: Vec3, w: f32, key: Flag) {
    let d = (c - a).normalize();
    let rot = Quat::from_rotation_y(dir_yaw(d));
    let half = vec3(w / 2., 0.5, a.distance(c) * 0.5);
    let mut m = Model::new();
    if key == BeamReady {
        // Continuous cedar bed below the replaceable treads.
        buf(&mut m, Mat::Wood).bevel_box(
            Frame3 {
                at: -Y * 0.063,
                rot,
            },
            vec3(half.x - 0.013, half.y - 0.063, half.z),
            0.012,
        );
        let board = half.z / 17.;
        for index in -8..=8 {
            let at = rot * Z * (index as f32 * 2. * board) + Y * (half.y - 0.076);
            buf(&mut m, Mat::Wood).bevel_box(
                Frame3 { at, rot },
                vec3(half.x, 0.076, board - 0.009),
                0.024,
            );
        }
        for s in [-1., 1.] {
            let p = rot * X * s * 1.82;
            buf(&mut m, Mat::PavingDeep).tube(&[p - Y * 14., p - Y * 0.24], 0.58, 0.34, 9);
            let base = (a + c) * 0.5 + p - Y * 10.;
            b.buf(Mat::Gold, base).lathe(
                Frame3::at(base),
                &[
                    (0.89, -4.42),
                    (0.87, -0.67),
                    (1.04, -0.52),
                    (1.05, 0.),
                    (0.48, 0.04),
                ],
                10,
                false,
            );
            b.buf(Mat::StoneDeep, base).tube(
                &[
                    base - d * 6.5 - Y * 3.,
                    base - Y * 2.88,
                    base + d * 6.5 - Y * 3.,
                ],
                0.72,
                0.71,
                8,
            );
        }
    } else {
        buf(&mut m, Mat::Paving).bevel_box(
            Frame3 {
                at: Vec3::ZERO,
                rot,
            },
            half,
            0.04,
        );
    }
    for s in [-1., 1.] {
        let p = rot * X * (half.x - 0.25) * s;
        buf(&mut m, Mat::Gold).bevel_box(
            Frame3 {
                at: p + Y * 0.53,
                rot,
            },
            vec3(0.085, 0.01, half.z - 0.092),
            0.,
        );
        buf(&mut m, Mat::Frieze).bevel_box(
            Frame3 { at: p, rot },
            vec3(0.32, 0.36, half.z - 0.063),
            0.02,
        );
    }
    heights::moving(b, m, (a + c) * 0.5 - Y * 7.5, half, rot, Y * 7., key);
    b.leg(Move::Walk, a, c);
}

fn corridor(b: &mut Builder, a: Vec3, c: Vec3, key: Flag, mat: Mat) {
    let dir = (c - a).with_y(0.).normalize();
    let mid = (a + c) * 0.5;
    let u = mid - dir * 5.;
    let v = mid + dir * 5.;
    let w = if a == O || a == L { 4.8 } else { 6.4 };
    stair(b, a + dir * 12., u, w);
    bridge(b, u, v, w, key);
    stair(b, v, c - dir * 12., w);
    for (p, d) in [(u, -dir), (v, dir)] {
        let foot = p + d * 1.8 - Y * 1.27;
        b.buf(mat, p)
            .column(foot.with_y(-17.), foot.y + 17., w * 0.32);
        if a == B {
            garden::arch(b, p + d * 0.6, dir, w);
        }
    }
}

pub(super) fn shutter(b: &mut Builder, p: Vec3, d: Vec3, w: f32, key: Flag) {
    // Two deep cheeks form a continuous reveal on the cliff edge. Without
    // them a diagonal jump from an octagonal corner clears the shutter.
    let side = Y.cross(d);
    let yaw = dir_yaw(d);
    for s in [-1., 1.] {
        let q = p + side * s * (w * 0.5 + 1.65) + d * 0.46;
        b.solid_at(
            Mat::PavingDeep,
            Frame3::yaw(q + Y * 2.12, yaw),
            vec3(1.42, 4.71, 2.34),
        );
        b.show_at(
            Mat::Frieze,
            Frame3::yaw(q + Y * 5.86, yaw),
            vec3(1.52, 0.33, 2.42),
            Vec3::ONE,
        );
        b.show_at(
            Mat::Tiles,
            Frame3::yaw(q + Y * 6.91, yaw),
            vec3(1.69, 0.2, 2.54),
            Vec3::ONE,
        );
        let mut finial = Buf::default();
        finial.lathe(
            Frame3::at(q + Y * 7.02),
            &[
                (0.81, 0.),
                (0.41, 0.55),
                (0.28, 1.12),
                (0.08, 1.94),
                (0., 2.41),
            ],
            8,
            false,
        );
        b.mesh_hull(&finial, Surface::Metal);
        b.buf(Mat::Gold, q).append(&finial, Mat4::IDENTITY);
        b.banner(q - d * 2.42 + Y * 5.59, -d, 1.47, 3.89);
        architecture::lantern(b, q - d * 2.71 + Y * 6.94, 1.24, key == StarDisk);
    }
    garden::arch(b, p, d, w + 1.);
    let mut grate = Model::new();
    let half = vec3(w * 0.5 + 0.36, 2.65, 0.21);
    let rot = Quat::from_rotation_y(yaw);
    for k in -6..=6 {
        let x = side * (w * 0.5 / 6.) * k as f32;
        let h = if k % 2 == 0 { 0.25 } else { 0.16 };
        buf(&mut grate, Mat::Gold).tube(&[x - Y * 2.57, x + Y * 2.61], 0.093, 0.084, 8);
        buf(&mut grate, Mat::Gold).lathe(
            Frame3::at(x),
            &[(0., -0.75), (h, 0.), (0., 0.75)],
            6,
            false,
        );
    }
    for h in [-2.48, -1.84, 1.89, 2.49] {
        buf(&mut grate, Mat::Wood).bevel_box(
            Frame3::yaw(Y * h, yaw),
            vec3(half.x, 0.14, 0.205),
            0.046,
        );
    }
    heights::moving(b, grate, p + Y * 2.6, half, rot, Y * 5.86, key);
}

pub(super) fn secrets(b: &mut Builder) {
    // The fourth notch looks onto a broken lens case. Its two stone
    // brackets turn a corner, so the second jump needs a new run-up.
    let start = D + X * 9. - Z * 2.;
    let top = start - Z * 8. + Y * 2.;
    stair(b, start, top, 2.6);
    let edge = top - Z * 1.4;
    let bracket = edge - Z * 5.16 + Y * 0.22;
    let case = bracket - X * 5.76 - Y * 0.11;
    for (p, x, z, mat) in [
        (edge, 1.42, 1.44, Mat::Stone),
        (bracket, 1.44, 1.41, Mat::PavingDeep),
        (case, 1.86, 1.75, Mat::Stone),
    ] {
        plinth(b, p, x, z, mat);
    }
    let floor = vec3(60.1, 24.91, -84.69);
    net::sling(b, floor, floor - Z * 6.35, 3.04);
    net::climb(b, edge - Z * 1.464, -Z, edge.y - floor.y);
    b.leg(
        Move::Walk,
        floor - Z * 0.72 - X * 1.64,
        floor - Z * 0.72 + X * 0.78,
    );
    for s in [-1., 1.] {
        let a = floor + X * 2.9 * s;
        b.buf(Mat::Wood, a).tube(
            &[
                a + Z * 3. + Y * 2.65,
                a,
                a - Z * 6.29,
                a - Z * 7.06 + Y * 0.27,
                a - Z * 7.32 + Y * 2.72,
                bracket - Y * 1.05 + X * 1.17 * s,
            ],
            0.083,
            0.072,
            7,
        );
    }
    for p in [bracket, case] {
        let mut foot = Buf::default();
        foot.lathe(
            Frame3::at(p),
            &[(1.23, -36.), (0.84, -3.06), (1.25, -1.56), (1.26, -1.09)],
            12,
            false,
        );
        b.mesh_hull(&foot, Surface::Stone);
        b.buf(Mat::StoneDeep, p).append(&foot, Mat4::IDENTITY);
        ring(b, p + Y * 0.059, X, Z, 1.11, 0.046, Mat::Gold);
    }
    b.leg(Move::Jump, edge - Z * 0.96, bracket + Z * 0.95);
    b.leg(Move::Jump, bracket - X * 1.01, case + X * 1.39);
    let hood = case - X * 1.41;
    for s in [-1., 1.] {
        let p = hood + Z * 1.51 * s;
        b.column(p - Y * 0.63, 3.81, 0.22);
    }
    b.buf(Mat::Marble, hood).arch(
        Frame3::yaw(hood + Y * 3.18, PI * 0.5),
        2.65,
        0.49,
        0.66,
        0.,
        PI,
    );
    architecture::lantern(b, hood + Y * 4.78, 1.31, true);
    b.item(Pickup::Secret, case + Y * 0.67);
    // The sixth jewel is set in a damaged, horizontal dial. Here the
    // curved rim itself is the floor. The middle is open to the valley.
    let origin = F + Z * 9.;
    let top = origin + X * 10. + Y * 2.;
    let lip = top + X * 1.4;
    stair(b, origin + X * 2., top, 2.6);
    landing(b, lip, 1.42, 1.42, Mat::Stone);
    let pivot = lip + Z * 6.4 - X * 5.1;
    let end = pivot - X * 5.1;
    walk(b, lip + Z * 1.42, pivot + X * 5.1, 1.46, Mat::PavingDeep);
    let frame = Frame3 {
        at: pivot - Y * 0.42,
        rot: Quat::from_rotation_x(PI * 0.5),
    };
    let mut dial = Buf::default();
    dial.arch(frame, 8.68, 1.52, 0.79, 0., PI);
    b.mesh_hull(&dial, Surface::Stone);
    b.buf(Mat::Marble, pivot).append(&dial, Mat4::IDENTITY);
    for r in [4.37, 5.83] {
        let arc: Vec<_> = (0..=32)
            .map(|i| {
                let a = PI * i as f32 / 32.;
                pivot + r * (X * a.cos() + Z * a.sin()) + Y * 0.063
            })
            .collect();
        b.buf(Mat::Gold, pivot).tube(&arc, 0.075, 0.075, 7);
    }
    landing(b, end - Z * 1.35, 1.46, 1.41, Mat::Stone);
    b.item(Pickup::Secret, end - Z * 1.35 + Y * 0.62);
    let center = pivot + Y * 3.66 - Z * 2.8;
    // The armillary hoop and its braces stay fully above the walking line.
    let center = center + Y * 4.34;
    ring(b, center, X, Y, 5.12, 0.23, Mat::Gold);
    ring(b, center, X, Y, 4.68, 0.12, Mat::Trim);
    for s in [-1., 1.] {
        let foot = pivot + X * s * 6.03;
        b.buf(Mat::Wood, pivot).tube(
            &[foot - Y * 13.2, foot + Y * 7.64, center + X * s * 5.04],
            0.18,
            0.21,
            9,
        );
        b.hull_at(
            Frame3::at(foot - Y * 2.85),
            vec3(0.16, 10.45, 0.16),
            Surface::Wood,
        );
        b.buf(Mat::Wood, pivot).tube(
            &[foot - Y * 4.6, pivot + Z * 5.03 - Y * 0.54],
            0.28,
            0.19,
            9,
        );
    }
    architecture::lantern(b, center + Y * 5., 3.31, true);
}

fn cistern(b: &mut Builder) {
    let lo = C + vec3(-20., -7., -53.);
    let hi = C + vec3(20., -0.36, -12.);
    let mut m = Model::new();
    buf(&mut m, Mat::Water).quad(
        [
            vec3(lo.x, hi.y, hi.z),
            hi,
            vec3(hi.x, hi.y, lo.z),
            lo.with_y(hi.y),
        ],
        Y,
        [[6.64, 0.]; 4],
        [1.; 4],
    );
    let id = b.model(m);
    b.level.well = Some((b.level.pools.len(), id));
    // The siphon is dug a little deeper than the cistern.
    b.level.pools.push(Aabb::new(vec3(grotto::SILL, lo.y.min(3.7), lo.z), hi));
    b.solid(Mat::PavingDeep, lo - Y, hi.with_y(lo.y));
    for s in [-1., 1.] {
        let p = C + X * s * 20.6;
        // One block of the west curtain has fallen out at its foot: the way into the grotto.
        let panels: &[(f32, f32, f32, f32)] = if s < 0. {
            &[(-53.5, -47.2, 7., 17.), (-44.8, -11.5, 7., 17.), (-47.2, -44.8, 9.2, 17.)]
        } else {
            &[(-53.5, -11.5, 7., 17.)]
        };
        for &(z0, z1, y0, y1) in panels {
            let at = Frame3::at(vec3(p.x, (y0 + y1) * 0.5, (z0 + z1) * 0.5));
            let half = vec3(0.6, (y1 - y0) * 0.5, (z1 - z0) * 0.5);
            b.show_at(Mat::StoneDeep, at, half + vec3(0.048, 0., 0.03), Vec3::ONE);
            b.hull_at(at, half, Surface::Stone);
        }
        for z in [12., 53.] {
            let q = C + X * s * 14. - Z * z;
            let apron = Frame3::at(q - Y * 3. - Z * 0.73 * if z == 12. { -1. } else { 1. });
            b.show_at(Mat::Rock, apron, vec3(6.068, 4., 0.536), Vec3::ONE);
            b.hull_at(apron, vec3(6., 4., 0.5), Surface::Stone);
        }
    }
    for (p, d) in [(C - Z * 12., -Z), (DRAIN + Z * 2., Z)] {
        b.solid_at(
            Mat::Stone,
            Frame3::at(p - d * 0.79 - Y * 3.56),
            vec3(8., 3.42, 0.745),
        );
        // Broad submerged steps reachable at both water levels.
        stair(b, p, p + d * 12. - Y * 6., 10.);
    }
    landing(b, DRAIN - Z, 15.6, 3., Mat::Paving);
    // The gallery rests on two buttresses. A bright submerged arch
    // through the central lintel is the shortest way under the gallery.
    let mid = C - Z * 32.;
    // An older intake survives behind the west curtain. Its two openings
    // are offset. Look through the broken ribs into the next chamber.
    for (x, rx, top, bottom) in [
        (12., 8., 4., -7.),
        (-17.5, 2.5, 4., -7.),
        (-7.5, 3.5, 4., -7.),
        (-13., 2., 4., -3.16),
    ] {
        let at = mid + X * x + Y * ((top + bottom) * 0.5);
        b.solid_at(
            Mat::StoneDeep,
            Frame3::at(at),
            vec3(rx, (top - bottom) * 0.5, 1.85),
        );
    }
    let pipe = mid - X * 13. - Y * 5.1;
    for (s, off) in [(1., -2.45), (-1., 2.26)] {
        let window = pipe + Z * (6.22 * s) + X * off;
        for k in [0., 1.] {
            let lip = window - Z * (1.75 * s * k);
            hoop(b, lip, 1.84, 0.119, Mat::Trim);
            for n in [-1., 1.] {
                let lamp = lip + X * (n * 1.71);
                b.buf(Mat::Glow, lamp)
                    .tube(&[lamp - Y * 0.37, lamp + Y * 0.37], 0.094, 0.123, 8);
            }
        }
        let x = window.x;
        let beam = pipe + Z * (s * 4.38);
        b.solid_at(
            Mat::Tiles,
            Frame3::at(beam + Y * 2.14),
            vec3(6.09, 0.23, 2.64),
        );
        for (a, c) in [(85.02, x - 1.91), (x + 1.91, 96.93)] {
            b.solid_at(
                Mat::PavingDeep,
                Frame3::at(vec3((a + c) * 0.5, 8.93, window.z)),
                vec3((c - a) * 0.5, 2.03, 0.42),
            );
        }
        let q = pipe + Z * (s * 2.39);
        b.buf(Mat::Gold, q).tube(
            &[
                window - Y * 1.81,
                window.lerp(q, 0.62) - Y * 1.81,
                q - Y * 1.81,
                pipe - Y * 1.81,
            ],
            0.067,
            0.066,
            7,
        );
        b.solid_at(
            Mat::PavingDeep,
            Frame3::at(beam + X * 5.84),
            vec3(0.22, 2., 2.42),
        );
    }
    // Split the original throat with a bronze spill regulator. The
    // side slots remain swimmable after the level of the pool falls.
    let wheel = mid - Y * 4.97;
    b.solid_at(Mat::StoneDeep, Frame3::at(wheel), vec3(0.68, 2.11, 1.87));
    for s in [-1., 1.] {
        let hub = wheel + Z * 2. * s;
        ring(b, hub, X, Y, 1.26, 0.12, Mat::Gold);
        for i in 0..6 {
            let a = PI * i as f32 / 6.;
            let d = X * a.cos() + Y * a.sin();
            b.buf(Mat::Trim, hub)
                .tube(&[hub - d * 1.28, hub + d * 1.28], 0.083, 0.055, 8);
        }
        b.buf(Mat::Gold, hub)
            .tube(&[hub - Z * 0.26, hub + Z * 0.26], 0.46, 0.31, 12);
        b.hull_at(Frame3::at(hub), vec3(1.24, 1.24, 0.134), Surface::Stone);
    }
    b.solid_at(
        Mat::Marble,
        Frame3::at(mid + Y * 0.53),
        vec3(4., 3.47, 1.85),
    );
    b.show_at(
        Mat::Frieze,
        Frame3::at(mid + Y * 3.94),
        vec3(20.15, 0.097, 2.01),
        Vec3::ONE,
    );
    garden::aqueduct(b, mid);
}

#[cfg(test)]
#[test]
fn campaign_survey_tracks_the_playable_courts() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/campaign/campaign.json");
    let campaign: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let plan = &campaign[8];
    assert_eq!(plan["chapter"], "orrery");
    let survey = &plan["survey"];
    assert_eq!(survey["radius"].as_f64().unwrap() as f32, COURT_RADIUS);
    let order = survey["order"].as_array().unwrap();
    assert_eq!(order.len(), COURTS.len());
    for (id, (at, _, _)) in order.iter().zip(COURTS) {
        let room = &plan["rooms"][id.as_str().unwrap()];
        let [east, south, altitude] = ["x", "y", "z"].map(|key| room[key].as_f64().unwrap() as f32);
        assert_eq!(at, vec3(east, altitude, -south), "checkpoint {id}");
    }
}
