//! The Last Ore Train. The demonstration tub and the freight car have
//! separate tracks. The dispatch brake and test bell are persistent.
use super::{
    build::*,
    heights::{self, Device, crossing, device, lift, span, terrace, wheel},
    shapes::Frame3,
};
use crate::{
    chapter::Chapter,
    types::*,
    world::{UseKind, physics::Surface, terrain},
};
use Flag::*;
use std::{collections::BTreeSet, f32::consts::PI};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(55., 38., 6.);
const B: Vec3 = vec3(156., 26., 96.);
const C: Vec3 = vec3(70., 6., 260.);
const D: Vec3 = vec3(260., 32., 250.);
const E: Vec3 = vec3(368., 46., 135.);
const F: Vec3 = vec3(555., 12., 56.);
const G: Vec3 = vec3(505., 2., 254.);
const H: Vec3 = vec3(384., 52., 404.);
const J: Vec3 = vec3(174., 34., -19.);
const K: Vec3 = vec3(38., 16., 149.);
const L: Vec3 = vec3(158., 18., 344.);
const M: Vec3 = vec3(347., 44., 238.);
const N: Vec3 = vec3(382., 23., 13.);
const O: Vec3 = vec3(557., 31., 387.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Mine,
        sky_top: vec3(0.13, 0.31, 0.58),
        sky_horizon: vec3(0.99, 0.74, 0.53),
        sun_dir: vec3(0.38, -0.74, 0.54),
        sun_color: vec3(1., 0.83, 0.61),
        ambient: vec3(0.58, 0.51, 0.55),
        fog_color: vec3(0.78, 0.57, 0.47),
        fog_density: 0.0037,
        ..super::sky::outdoors()
    }
}
pub(crate) fn heading() -> Quat {
    Quat::from_rotation_y(dir_yaw(axis()))
}
pub(crate) fn brake_pos() -> Vec3 {
    axis() * 0.76 + Y * 0.24
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.mine";
    for (i, (p, next)) in [
        (A, J),
        (J, B),
        (B, K),
        (K, C),
        (C, L),
        (L, D),
        (D, M),
        (M, E),
        (E, B),
        (N, F),
        (F, G),
        (G, O),
        (O, H),
        (H, O),
    ]
    .into_iter()
    .enumerate()
    {
        terrace(b, p, next - p, 405 + i as u32, p == J, false);
    }
    for (a, c, flag) in [
        (A, J, None),
        (J, B, Some(TipBridge)),
        (B, K, None),
        (K, C, Some(LampGrate)),
        (C, L, Some(PumpDrain)),
        (L, D, Some(Ratchet)),
        (D, M, None),
        (M, E, Some(InspectMirror)),
        (E, B, Some(BellTest)),
        (B, N, Some(BellTest)),
        (F, G, Some(LoadAshore)),
        (G, D, Some(JawLift)),
        (G, O, Some(JawLift)),
        (O, H, Some(SafetyCatch)),
        (M, B, Some(InspectMirror)),
        (O, C, Some(SafetyCatch)),
    ] {
        trail(b, a, c, flag);
    }
    heights::inlet(b, C, -1., true);
    for (p, dir, prompt, needs, sets) in [
        (J, X, "prompt.axle", None, TipBridge),
        (K, -X, "prompt.lamp", None, LampGrate),
        (C - X * 29., -X, "prompt.pump", Some(LampGrate), PumpDrain),
        (L, Z, "prompt.ratchet", Some(PumpDrain), Ratchet),
        (D, -Z, "prompt.turnout", Some(Ratchet), RailUp),
        (M, Z, "prompt.mirror", Some(Ratchet), InspectMirror),
        (E, X, "prompt.turnout", Some(InspectMirror), ShortRail),
        (E, Z, "prompt.testcar", Some(InspectMirror), BellTest),
        (G, X, "prompt.wide", Some(LoadAshore), CableLoop),
        (G, -X, "prompt.narrow", Some(LoadAshore), CableLoop),
        (G + X * 5., Z, "prompt.jaw", Some(LoadAshore), JawLift),
        (O, X, "prompt.collar", Some(JawLift), SafetyCatch),
        (H, Z, "prompt.collect", Some(SafetyCatch), CopperStamp),
    ] {
        device(b, p + dir * 5., dir, prompt, needs, sets);
    }
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.recallcar",
            needs: Some(InspectMirror),
            sets: Some(BellTest),
        }),
        D - X * 5.,
        X,
        false,
    );
    b.item(Pickup::Secret, D + Z * 12. + Y * 0.57);
    b.item(Pickup::Secret, F + X * 12. + Y * 1.9);
    // The survey shelf lies behind the low timber buffer. The two short
    // steps at the other end of the cut lead up to the miners' shrine.
    b.solid(Mat::Wood, D + vec3(-4., 1.18, 7.), D + vec3(4., 3.6, 9.));
    for s in [-1., 1.] {
        b.solid(
            Mat::Rock,
            D + vec3(s * 3.5 - 0.5, -0.1, 6.),
            D + vec3(s * 3.5 + 0.5, 4., 14.),
        );
    }
    for i in 0..5 {
        let base = F + X * (7. + i as f32 * 1.1);
        b.solid(
            Mat::Wood,
            base - vec3(0., 0.35, 2.),
            base + vec3(1.1, (i + 1) as f32 * 0.27, 2.),
        );
    }
    b.item(Pickup::Medkit, K - Z * 6. + Y * 0.55);
    railway(b);
    scenery(b);
    // The press and the time clock stand on opposite banks.
    let hook = H - X * 24.;
    span(b, H - X * 15.88, hook + X * 5., 6., Mat::Wood, None);
    crossing(b, hook, -X);
    span(b, hook - X * 5., hook - X * 12.1, 6., Mat::Wood, None);
    let clock = hook - X * 12.;
    b.solid(
        Mat::Wood,
        clock + vec3(-1.2, 0., -1.),
        clock + vec3(-0.4, 2.6, 1.),
    );
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.clockout",
            needs: Some(CopperStamp),
            sets: None,
        }),
        clock,
        X,
        false,
    );
}

// The low service cage passes under the crusher road. The upper return
// turns round the back of the inspector's hut before rejoining D.
fn trail(b: &mut Builder, a: Vec3, c: Vec3, key: Option<Flag>) {
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let start = a + dir * 15.88;
    let end = if a == G && c == D {
        D + vec3(9., 0., 13.)
    } else {
        c - dir * 15.88
    };
    let base = |t: f32| start.lerp(end, t);
    let offset = if a == G && c == D {
        Z * 48.
    } else if a == O && c == C {
        -Y * 17.
    } else {
        Vec3::ZERO
    };
    let middle = base(0.5) + offset;
    let crane = a == D && c == M;
    let gap = dir * if crane { 5. } else { 7. };
    let mat = if a == A || a == C || a == L || a == K || a == F {
        Mat::Rock
    } else {
        Mat::Wood
    };
    for (from, to) in [(start, middle - gap), (middle + gap, end)] {
        let n = (from.distance(to) / 19.).ceil() as usize;
        for i in 0..n {
            let u = from.lerp(to, i as f32 / n as f32);
            let v = from.lerp(to, (i + 1) as f32 / n as f32);
            let mid = (u + v) * 0.5;
            let d = (v - u).with_y(0.).normalize();
            let lateral = Y.cross(d);
            let r = terrain::hash(mid.x as i32, mid.z as i32, 50);
            let w = if mat == Mat::Wood {
                7. + r * 2.
            } else {
                10. + r * 5.
            };
            span(b, u, v, w, mat, None);
            if mat == Mat::Rock {
                let mut shale = super::shapes::Buf::default();
                shale.tint = vec3(0.82, 0.38 + r * 0.22, 0.26);
                shale.lathe(
                    Frame3::at(mid - Y * 3.5),
                    &[
                        (13., -mid.y - 29.),
                        (10., -4.),
                        (12., -3.),
                        (11., -0.65),
                        (8., 0.),
                        (0., 0.),
                    ],
                    9,
                    false,
                );
                b.buf(Mat::Rock, mid).append(&shale, Mat4::IDENTITY);
            } else {
                let leg = mid - Y * 0.83;
                for s in [-1., 1.] {
                    let rail = lateral * s * (w * 0.5 - 0.48);
                    let post = leg + rail;
                    b.buf(Mat::Wood, mid)
                        .tube(&[post.with_y(-20.), post + Y * 1.4], 0.42, 0.29, 8);
                    b.buf(Mat::Wood, mid)
                        .tube(&[post - Y * 7., leg - rail], 0.24, 0.24, 7);
                    if i % 4 == 1 {
                        b.buf(Mat::Wood, mid)
                            .tube(&[post, post + Y * 7.], 0.25, 0.25, 8);
                    }
                }
                if i % 4 == 1 {
                    b.buf(Mat::Wood, mid).tube(
                        &[
                            leg + Y * 7. - lateral * w * 0.57,
                            leg + Y * 7. + lateral * w * 0.57,
                        ],
                        0.34,
                        0.34,
                        8,
                    );
                }
            }
            if a == A || a == K || a == M || a == E || a == D || a == L {
                track(b, u, v, 0.75, 0.04);
            }
        }
    }
    if crane {
        crossing(b, middle, dir);
        // Service floor between the pistons, joining before the crane.
        let u = start + dir * 1.;
        let v = middle - gap - dir;
        let slope = (v.y - u.y) / (v - u).with_y(0.).length();
        let u = u + Y * slope;
        let v = v - Y * slope;
        let path = [
            u + side * 2.8,
            u + side * 10.,
            v + side * 10.,
            v + side * 2.8,
        ];
        for pair in path.windows(2) {
            span(b, pair[0], pair[1], 2.6, Mat::Wood, None);
        }
    } else {
        span(b, middle - gap, middle + gap, 6.4, Mat::Wood, key);
    }
}
fn track(b: &mut Builder, a: Vec3, c: Vec3, half: f32, up: f32) {
    let d = (c - a).normalize();
    let side = Y.cross(d).normalize();
    for s in [-1., 1.] {
        let shift = side * half * s + Y * up;
        b.buf(Mat::Trim, a)
            .tube(&[a + shift, c + shift], 0.086, 0.086, 7);
    }
    let n = (a.distance(c) / 1.5).ceil() as usize;
    for i in 0..n {
        let p = a.lerp(c, (i as f32 + 0.5) / n as f32) + Y * (up - 0.08);
        b.buf(Mat::Wood, p).tube(
            &[p - side * half * 1.6, p + side * half * 1.6],
            0.12,
            0.12,
            6,
        );
    }
}

fn railway(b: &mut Builder) {
    let (a, c) = (dock(false), dock(true));
    let dir = axis();
    let side = Y.cross(dir);
    let mut m = Model::new();
    let half = vec3(2.14, 0.24, 3.35);
    buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.06);
    for sign in [-1., 1.] {
        for z in [-2., 2.] {
            let q = vec3(sign * 1.42, -0.52, z);
            buf(&mut m, Mat::Trim).tube(&[q - X * 0.12, q + X * 0.12], 0.54, 0.54, 16);
        }
        buf(&mut m, Mat::Wood).bevel_box(
            Frame3::at(X * sign * 1.99 + Y * 0.64),
            vec3(0.14, 0.56, 3.05),
            0.05,
        );
        for k in -2..=2 {
            let q = vec3(sign * 1.55, 0.45, k as f32);
            buf(&mut m, Mat::Rock).bevel_box(
                Frame3::yaw(q, 0.31 * k as f32),
                vec3(0.38, 0.36 + 0.12 * sign, 0.42),
                0.17,
            );
        }
    }
    buf(&mut m, Mat::Wood).tube(&[Z * 0.9, Z * 0.82 + Y * 1.19], 0.087, 0.11, 9);
    let cart = b.model(m);
    let collider = b.hull_at(
        Frame3 {
            at: a,
            rot: heading(),
        },
        half,
        Surface::Wood,
    );
    // The underframe is independently solid. The passenger can step off
    // at the receiver and get back to dispatch along the lateral trestle.
    track(b, a, c, 1.42, -0.82);
    let bed = |t| a.lerp(c, t) - Y * 1.01;
    heights::deck(b, bed(0.), bed(0.45), 5.9, Mat::Wood, None);
    heights::deck(b, bed(0.45), bed(0.55), 5.9, Mat::Wood, Some(Dispatch));
    heights::deck(b, bed(0.55), bed(1.), 5.9, Mat::Wood, None);
    b.leg(Move::Ride, a + Y * 0.24, c + Y * 0.24);
    // The lower control on the walking side releases the same brake.
    let brake = b.usable(
        UseKind::Device(Device {
            prompt: "prompt.handbrake",
            needs: Some(Dispatch),
            sets: Some(HandBrake),
        }),
        a + brake_pos(),
        -dir,
        false,
    );
    let lever = N + dir * 18.;
    b.usable(
        UseKind::Device(Device {
            prompt: "prompt.dispatch",
            needs: Some(BellTest),
            sets: Some(Dispatch),
        }),
        lever,
        -dir,
        false,
    );
    let walk = N + side * 10. + dir * 9.;
    let finish = F + side * 10. - dir * 9.;
    // Recovery ramps on both sides of the break. Neither connects
    // the two banks until the brake shoe has been pulled out.
    for t in [0.26, 0.83] {
        let p = bed(t);
        let q = walk.lerp(finish, (p - walk).dot(dir) / (finish - walk).dot(dir));
        span(b, p + side * 2.81, q - side * 2.7, 3.2, Mat::Wood, None);
    }
    let mid = (walk + finish) * 0.5;
    let sill = walk.lerp(finish, 0.70) + Y * 1.65;
    let frame = Frame3 {
        at: sill,
        rot: heading(),
    };
    let timber = vec3(3.12, 0.38, 0.6);
    b.buf(Mat::Wood, sill).bevel_box(frame, timber, 0.04);
    b.hull_at(frame, timber, Surface::Wood);
    span(b, walk, mid - dir * 7., 5.6, Mat::Wood, None);
    span(
        b,
        mid - dir * 7.,
        mid + dir * 7.,
        5.6,
        Mat::Wood,
        Some(Dispatch),
    );
    let low = walk.lerp(finish, 0.70);
    let slope = (finish - walk).normalize();
    span(b, mid + dir * 7., low - slope * 2., 5.6, Mat::Wood, None);
    // The controller route crouches under the crosspiece.
    heights::deck(b, low - slope * 2., low + slope * 2., 5.6, Mat::Wood, None);
    span(b, low + slope * 2., finish, 5.6, Mat::Wood, None);
    device(
        b,
        N + side * 7.,
        side,
        "prompt.dispatch",
        Some(BellTest),
        Dispatch,
    );
    for i in 1..16 {
        let t = i as f32 / 16.;
        let foot = a.lerp(c, t) - Y * 2.;
        let top = foot + Y * 9.;
        for sign in [-1., 1.] {
            let post = foot + side * sign * 3.8;
            b.buf(Mat::Wood, post).tube(
                &[post.with_y(-18.), post + Y * if i == 7 { 9. } else { 1.8 }],
                0.48,
                0.33,
                8,
            );
            b.buf(Mat::Wood, post)
                .tube(&[post - Y * 9., foot - side * sign * 3.8], 0.27, 0.27, 7);
        }
        b.buf(Mat::Wood, foot)
            .tube(&[foot - side * 4., foot + side * 13.], 0.31, 0.31, 8);
        if i == 7 {
            b.buf(Mat::Wood, foot)
                .tube(&[top - side * 4., top + side * 4.], 0.31, 0.31, 8);
            for j in -4..=4 {
                let head = top + side * (j as f32 * 0.43);
                b.buf(Mat::Trim, head)
                    .tube(&[head, head - Y * 5.43], 0.056, 0.056, 7);
            }
        }
    }
    // Empty ore tub on the test line and its two sidings.
    let start = turnout(Trial::Ready, 0.);
    let mut test = Model::new();
    buf(&mut test, Mat::Wood).bevel_box(Frame3::at(Y * 0.52), vec3(0.86, 0.43, 0.66), 0.07);
    for s in [-1., 1.] {
        let q = X * s * 0.57;
        buf(&mut test, Mat::Trim).tube(&[q - Z * 0.65, q + Z * 0.65], 0.25, 0.25, 12);
    }
    let tub = b.model(test);
    let cage = inspection_lift(b);
    weigh_station(b);
    b.level.stock = Some(Stock {
        cart,
        collider,
        tub,
        tubs: [start, yard(0., 0.)].map(|p| {
            b.hull_at(
                Frame3::at(p + Y * 0.49),
                vec3(0.86, 0.46, 0.66),
                Surface::Wood,
            )
        }),
        cage,
        brake,
    });
    for p in [start, start - Z * 4.] {
        b.solid(Mat::Wood, p - vec3(1., 1., 0.4), p + vec3(16., -0.27, 0.4));
    }
    track(b, start, start + X * 15., 0.46, -0.19);
    for (i, flag) in [(5., RailUp), (10., ShortRail)] {
        let q = start + X * i;
        track(b, q, q - Z * 4., 0.46, -0.19);
        let stop = q - Z * 4.;
        b.solid(
            Mat::Stone,
            stop - vec3(0.85, 1., 0.),
            stop + vec3(0.85, 1., 0.45),
        );
        lift(
            b,
            q - Z * 0.77,
            vec3(0.14, 0.09, 0.78),
            Mat::Trim,
            X * 0.67,
            flag,
        );
    }
    let bell = start + X * 15.;
    b.buf(Mat::Trim, bell).lathe(
        Frame3::at(bell + Y * 0.45),
        &[
            (0.62, 0.),
            (0.7, 0.),
            (0.46, 0.52),
            (0.37, 0.93),
            (0., 1.18),
        ],
        18,
        false,
    );
}

fn yard(x: f32, z: f32) -> Vec3 {
    A + vec3(-5. + x, 0.27, -6. + z)
}

fn weigh_station(b: &mut Builder) {
    device(b, A - X * 5., -X, "prompt.testcar", None, YardTub);
    device(b, A - Z * 3., -Z, "prompt.turnout", None, YardFork);
    track(b, yard(0., 0.), yard(10., 0.), 0.52, -0.10);
    track(b, yard(5., 0.), yard(5., -5.), 0.52, -0.10);
    let stop = yard(11., 0.);
    b.solid(
        Mat::Wood,
        stop - vec3(0.25, 0.27, 1.1),
        stop + vec3(0.25, 0.74, 1.1),
    );
    let stop = yard(5., -6.);
    b.solid(
        Mat::Wood,
        stop - vec3(1., 0.27, 0.25),
        stop + vec3(1., 0.74, 0.25),
    );
    lift(
        b,
        yard(5.3, 0.),
        vec3(0.76, 0.1, 0.11),
        Mat::Wood,
        -Z * 0.62,
        YardFork,
    );
    // A short ramp behind the empty tub gives a view down the shaft.
    let start = A + vec3(-5., 0., -7.4);
    span(b, start, start - Z * 5. + Y * 2.6, 3., Mat::Wood, None);
    lift(
        b,
        start + Y,
        vec3(1.6, 1., 0.18),
        Mat::Wood,
        -Y * 2.6,
        YardTub,
    );
}

// The cage stops at the inspection balcony. The sloping maintenance
// trestle below stays open for the return after the jaw is closed.
fn inspection_lift(b: &mut Builder) -> Mover {
    let dir = (O - G).with_y(0.).normalize();
    let side = Y.cross(dir);
    let from = G + side * 10. + dir * 15.;
    let to = from + Y * 15.;
    let end = O + side * 10. - dir * 11.;
    let half = vec3(2.65, 0.3, 2.65);
    let mut cage = Model::new();
    buf(&mut cage, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), half, 0.08);
    for x in [-2.4, 2.4] {
        for z in [-2.4, 2.4] {
            let q = vec3(x, 0., z);
            buf(&mut cage, Mat::Wood).tube(&[q, q + Y * 4.], 0.14, 0.12, 7);
            b.buf(Mat::Trim, from)
                .tube(&[from + q - Y * 5., to + q + Y * 7.], 0.10, 0.10, 8);
        }
        buf(&mut cage, Mat::Wood).tube(&[vec3(x, 4., -2.5), vec3(x, 4., 2.5)], 0.2, 0.19, 8);
    }
    let a = from - Y * half.y;
    let model = b.model(cage);
    let col = b.hull_at(Frame3::at(a), half, Surface::Wood);
    b.leg(Move::Ride, from, to);
    span(b, to + dir * 2.8, end, 4.2, Mat::Wood, None);
    for i in 1..8 {
        let p = to.lerp(end, i as f32 / 8.) - Y * 0.86;
        b.buf(Mat::Wood, p)
            .tube(&[p.with_y(-15.), p], 0.54, 0.38, 8);
    }
    Mover {
        requires: None,
        model,
        col,
        a,
        b: to - Y * half.y,
        period: 36.,
        phase: -0.065,
    }
}

fn scenery(b: &mut Builder) {
    // Copper strata and spoil terraces. Keep the rim clear of the tracks.
    for i in 0..156 {
        let at = vec3(
            terrain::hash(i, 0, 81) * 790. - 97.,
            -33.,
            terrain::hash(i, 2, 3) * 620. - 105.,
        );
        if b.level
            .checkpoints
            .iter()
            .any(|p| at.with_y(p.pos.y).distance(p.pos) < 53.)
            || b.level.route.iter().any(|l| {
                let d = (l.to - l.from).with_y(0.);
                let u = ((at - l.from).dot(d) / d.length_squared()).clamp(0., 1.);
                (at - l.from.lerp(l.to, u)).with_y(0.).length() < 31.
            })
        {
            continue;
        }
        let h = 34. + terrain::hash(i, 11, 1) * 91.;
        let r = 14. + terrain::hash(i, 3, 9) * 12.;
        for (k, col) in [
            vec3(0.51, 0.27, 0.23),
            vec3(0.9, 0.49, 0.28),
            vec3(0.61, 0.36, 0.24),
            vec3(0.94, 0.56, 0.29),
        ]
        .into_iter()
        .enumerate()
        {
            let mut cliff = super::shapes::Buf::default();
            let base = at + Y * h * k as f32 * 0.25;
            let w = r * (1. - k as f32 * 0.095);
            cliff.tint = col;
            cliff.lathe(
                Frame3::yaw(base, i as f32),
                &[
                    (w, -0.7),
                    (w * 0.83, h * 0.21),
                    (w * 0.96, h * 0.24),
                    (w * 0.89, h * 0.25),
                    (0., h * 0.25),
                ],
                8,
                false,
            );
            b.buf(Mat::Rock, base).append(&cliff, Mat4::IDENTITY);
        }
    }
    // Dry tool locker and workbench above the sump. The rats stay
    // on the stone floor, leaving the bench as a refuge.
    b.solid(Mat::Wood, C + vec3(-8., 0., 10.5), C + vec3(-3., 2.7, 11.2));
    b.solid(Mat::Wood, C + vec3(-5., 0., 5.5), C + vec3(-1., 0.87, 6.7));
    for x in [-7., -5.5, -4.] {
        let p = C + vec3(x, 1.6, 10.35);
        b.show(
            Mat::Trim,
            p - vec3(0.5, 0.94, 0.12),
            p + vec3(0.5, 0.94, 0.12),
        );
    }
    for sign in [-1., 1.] {
        let foot = J + X * sign * 11. + Z * 5.;
        b.buf(Mat::Rock, foot).lathe(
            Frame3::at(foot),
            &[(3., -0.3), (2.2, 1.8), (0.9, 3.2), (0., 3.5)],
            8,
            false,
        );
        b.solid(
            Mat::Rock,
            foot - vec3(1.3, 0., 1.3),
            foot + vec3(1.3, 2.6, 1.3),
        );
    }
    // Headframe. Twin winding ropes and a sloping brace above each leg.
    let crown = G + Y * 61.;
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let p = G + vec3(s * 11., -3., t * 10.);
            let q = crown + vec3(s * 5., 0., t * 4.);
            let steel = b.buf(Mat::Wood, p);
            steel.tint = vec3(0.92, 0.46, 0.24);
            steel.tube(&[p, q], 1.13, 0.71, 8);
            steel.tube(&[p + Y * 8., q - X * s * 10. - Y * 11.], 0.51, 0.51, 7);
            steel.tint = Vec3::ONE;
        }
        let top = crown + X * s * 5.;
        wheel(b, top, X, 4.6, JawLift, false);
        b.buf(Mat::Trim, top).tube(
            &[
                G + X * 5. * s + Z * 4.5,
                top + Z * 4.5,
                top + Y * 4.5,
                top - Z * 4.5,
                G + X * 6. * s - Z * 5.,
            ],
            0.15,
            0.15,
            9,
        );
    }
    b.show(
        Mat::Wood,
        crown - vec3(7., 1., 5.),
        crown + vec3(7., 0., 5.),
    );
    wheel(b, C - X * 34. + Z * 3. + Y * 3., -Z, 2.75, PumpDrain, false);
    wheel(b, G + X * 8. + Y * 3., -X, 2.9, CableLoop, false);
    wheel(b, G - X * 8. + Y * 3., X, 1.65, LoadAshore, false);
    for p in [B, K, M, E, H] {
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                let q = p + vec3(8. * s, 0., 8. * t);
                b.buf(Mat::Wood, p)
                    .tube(&[q - Y, q + Y * 8.], 0.41, 0.41, 7);
            }
            let q = p + Z * 8. * s + Y * 6.;
            b.buf(Mat::Wood, p)
                .tube(&[q - X * 8., q + X * 8.], 0.29, 0.29, 7);
        }
        let q = vec2(p.x, p.z);
        super::town::roof(b, q - vec2(8., 8.), q + vec2(8., 8.), p.y + 8., 1.4, 0.44);
    }
    for i in -3..=3 {
        let p = H + X * 9. + Z * i as f32 * 2.;
        b.show(Mat::Wood, p - vec3(0.5, 0., 1.), p + vec3(0.5, 6., 1.));
        b.show(
            Mat::Pane,
            p + vec3(-0.54, 1.6, -0.75),
            p + vec3(-0.5, 4., 0.75),
        );
    }
    for (p, dir) in [(D, Z), (F, X), (K, -Z), (M, -Z)] {
        let q = p + dir * 10. + Y * 3.;
        b.buf(Mat::Wood, p)
            .tube(&[q - Y * 3., q + Y * 3.], 0.32, 0.26, 8);
        b.show(
            Mat::Trim,
            q - vec3(1.2, 0.65, 0.11),
            q + vec3(1.2, 0.65, 0.11),
        );
    }
}

// The test truck runs on a demonstration railway at the signal box.
// Each switch physically displaces a tongue. A failed trial parks at
// its own dead end until recalled from either station.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Trial {
    #[default]
    Ready,
    FirstStop,
    SecondStop,
    Bell,
}
#[derive(Default, Clone, Debug)]
pub struct Traffic {
    trial: Trial,
    seconds: f32,
    travel: f32,
    struck: bool,
    lift_time: f32,
    yard_time: f32,
}

pub struct Stock {
    pub cart: usize,
    pub collider: usize,
    pub tub: usize,
    pub tubs: [usize; 2],
    pub brake: u32,
    pub cage: Mover,
}

const RIDE: f32 = 17.;
fn axis() -> Vec3 {
    (F - N).with_y(0.).normalize()
}
fn dock(end: bool) -> Vec3 {
    if end {
        F - axis() * 19. - Y * 0.24
    } else {
        N + axis() * 19. - Y * 0.24
    }
}
fn turnout(t: Trial, seconds: f32) -> Vec3 {
    let u = (seconds / 3.).clamp(0., 1.);
    let start = E + vec3(-8., 1., -7.);
    let junction = start + X * 5.;
    let second = junction + X * 5.;
    let q = [
        start,
        junction,
        if t == Trial::FirstStop {
            junction - Z * 4.
        } else {
            second
        },
        match t {
            Trial::FirstStop => junction - Z * 4.,
            Trial::SecondStop => second - Z * 4.,
            _ => second + X * 5.,
        },
    ];
    let k = (u * 3.).floor().min(2.) as usize;
    q[k].lerp(q[k + 1], u * 3. - k as f32)
}
impl Traffic {
    pub(crate) fn restore(&mut self, flags: &mut BTreeSet<Flag>) {
        *self = Self::default();
        if flags.contains(&YardTub) {
            self.yard_time = 2.;
        }
        if flags.contains(&BellTest) {
            self.trial = Trial::Bell;
            self.seconds = 3.;
        }
        // A dispatched load is unique. A reload settles it at the staffed
        // receiver so the unattended car can never strand the passenger.
        if flags.contains(&Dispatch) {
            flags.insert(LoadAshore);
            self.travel = RIDE + 3.;
        }
    }
    pub(crate) fn cage(&self, stock: &Stock) -> Vec3 {
        crate::world::puzzles::mover_pos(&stock.cage, self.lift_time)
    }
    pub(crate) fn empty(&self, flags: &BTreeSet<Flag>) -> Vec3 {
        let t = self.yard_time.clamp(0., 2.);
        yard(0., 0.)
            + X * (t.min(1.) * 5.)
            + if flags.contains(&YardFork) {
                Z * (-5. * (t - 1.).max(0.))
            } else {
                X * (5. * (t - 1.).max(0.))
            }
    }
    pub(crate) fn tub(&self) -> Vec3 {
        turnout(self.trial, self.seconds)
    }
    pub(crate) fn car(&self, flags: &BTreeSet<Flag>) -> Vec3 {
        let k = ((self.travel - 2.) / (RIDE - 2.)).clamp(0., 1.);
        let over = if flags.contains(&HandBrake) || self.travel < RIDE {
            0.
        } else {
            (((self.travel - RIDE) / 2.).min(1.) * PI).sin() * 1.5
        };
        dock(false).lerp(dock(true), k * k * (3. - 2. * k)) + axis() * over
    }
    pub(crate) fn enabled(&self, dev: Device, flags: &BTreeSet<Flag>) -> bool {
        if dev.needs.is_some_and(|k| !flags.contains(&k)) {
            return false;
        }
        match dev.sets {
            Some(YardFork) => !flags.contains(&YardTub),
            Some(YardTub) => !flags.contains(&YardTub) || self.yard_time >= 2.,
            Some(RailUp | ShortRail) => self.trial == Trial::Ready,
            Some(BellTest) => {
                self.trial == Trial::Ready || self.seconds >= 3. && self.trial != Trial::Bell
            }
            Some(HandBrake) => {
                !flags.contains(&LoadAshore)
                    && !flags.contains(&HandBrake)
                    && self.travel >= RIDE - 4.
            }
            _ => dev.ready(flags),
        }
    }
    pub(crate) fn use_control(
        &mut self,
        dev: Device,
        at: Vec3,
        flags: &mut BTreeSet<Flag>,
        ev: &mut Vec<Event>,
    ) -> bool {
        if !self.enabled(dev, flags) {
            return false;
        }
        match dev.sets {
            Some(flag @ (RailUp | ShortRail | YardFork | YardTub)) => {
                if flag == YardTub {
                    self.yard_time = 0.;
                }
                if !flags.remove(&flag) {
                    flags.insert(flag);
                }
                ev.push(Event::Sfx(Sfx::Lever, at));
                true
            }
            Some(BellTest) => {
                self.trial = if self.trial != Trial::Ready {
                    Trial::Ready
                } else if !flags.contains(&RailUp) {
                    Trial::FirstStop
                } else if !flags.contains(&ShortRail) {
                    Trial::SecondStop
                } else {
                    Trial::Bell
                };
                self.seconds = 0.;
                ev.push(Event::Sfx(Sfx::Lever, at));
                false
            }
            Some(CableLoop) if dev.prompt == "prompt.narrow" => {
                ev.push(Event::Sfx(Sfx::BlockPush, at));
                false
            }
            Some(JawLift) if !flags.contains(&CableLoop) => {
                ev.push(Event::Sfx(Sfx::Lever, at));
                false
            }
            _ => dev.activate(flags, at, ev),
        }
    }
    pub(crate) fn adjust(&self, dev: &mut Device) {
        if dev.sets == Some(YardTub) {
            dev.prompt = if self.yard_time > 0. {
                "prompt.recallcar"
            } else {
                "prompt.testcar"
            };
        }
        if dev.sets == Some(BellTest) {
            dev.prompt = if self.trial == Trial::Ready {
                "prompt.testcar"
            } else {
                "prompt.recallcar"
            };
        }
    }
    pub(crate) fn chains(&mut self, player: Vec3, crouching: bool, ev: &mut Vec<Event>) {
        let p = dock(false).lerp(dock(true), 7. / 16.);
        let d = player - p;
        if !self.struck
            && self.travel > 2.
            && self.travel < RIDE
            && d.dot(axis()).abs() < 0.48
            && d.dot(Y.cross(axis())).abs() < 2.
            && (0.1..1.68).contains(&d.y)
            && !crouching
        {
            self.struck = true;
            ev.push(Event::HurtPlayer {
                amount: 0.12,
                from: p + Y * 1.7,
                melee: None,
            });
        }
    }
    pub(crate) fn tick(&mut self, dt: f32, flags: &mut BTreeSet<Flag>, ev: &mut Vec<Event>) {
        if flags.contains(&JawLift) {
            self.lift_time += dt;
        }
        if flags.contains(&YardTub) && self.yard_time < 2. {
            self.yard_time += dt;
            if self.yard_time >= 2. {
                ev.push(Event::Sfx(Sfx::HardLand, self.empty(flags)));
            }
        }
        if self.trial != Trial::Ready && self.seconds < 3. {
            self.seconds += dt;
            if self.seconds >= 3. {
                if self.trial == Trial::Bell {
                    flags.insert(BellTest);
                    ev.push(Event::Sfx(Sfx::Bell, self.tub()));
                } else {
                    ev.push(Event::Sfx(Sfx::HardLand, self.tub()));
                }
            }
        }
        if flags.contains(&Dispatch) && !flags.contains(&LoadAshore) {
            self.travel += dt;
            if self.travel >= RIDE + if flags.contains(&HandBrake) { 0. } else { 2. } {
                flags.insert(LoadAshore);
                ev.push(Event::Sfx(Sfx::DoorOpen, F));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn control(flag: Flag) -> Device {
        Device {
            prompt: "prompt.testcar",
            needs: None,
            sets: Some(flag),
        }
    }
    #[test]
    fn mine_tests_require_recall_and_lock_both_tongues_at_the_bell() {
        let (mut t, mut flags, mut ev) = (Traffic::default(), BTreeSet::new(), vec![]);
        let mut buffers = Vec::new();
        for switch in [RailUp, ShortRail] {
            t.use_control(control(BellTest), E, &mut flags, &mut ev);
            assert!(!t.enabled(control(BellTest), &flags));
            t.tick(3.1, &mut flags, &mut ev);
            assert!(!flags.contains(&BellTest));
            buffers.push(t.tub());
            assert!(!t.enabled(control(switch), &flags));
            t.use_control(control(BellTest), D, &mut flags, &mut ev);
            assert_eq!(t.tub(), turnout(Trial::Ready, 0.));
            assert!(t.use_control(control(switch), D, &mut flags, &mut ev));
        }
        assert_ne!(buffers[0], buffers[1]);
        t.restore(&mut flags);
        t.use_control(control(BellTest), E, &mut flags, &mut ev);
        t.tick(3.1, &mut flags, &mut ev);
        assert!(flags.contains(&BellTest));
        t.restore(&mut flags);
        for flag in [RailUp, ShortRail, BellTest] {
            assert!(!t.enabled(control(flag), &flags));
        }
    }
    #[test]
    fn mine_brake_buffer_and_reloading_all_deliver_one_car() {
        for brake in [true, false] {
            let (mut t, mut flags, mut ev) = (
                Traffic::default(),
                BTreeSet::from([Dispatch, BellTest]),
                vec![],
            );
            t.tick(RIDE - 2., &mut flags, &mut ev);
            let mut loaded = t.clone();
            let mut saved = flags.clone();
            loaded.restore(&mut saved);
            assert!(saved.contains(&LoadAshore));
            assert!(!loaded.enabled(control(Dispatch), &saved));
            assert!(loaded.car(&saved).distance(dock(true)) < 0.001);
            if brake {
                assert!(t.use_control(control(HandBrake), N, &mut flags, &mut ev));
            }
            t.tick(3., &mut flags, &mut ev);
            assert_eq!(flags.contains(&LoadAshore), brake);
            if !brake {
                assert!(t.car(&flags).distance(dock(true)) > 1.);
            }
            t.tick(1., &mut flags, &mut ev);
            assert!(flags.contains(&LoadAshore));
            assert!(t.car(&flags).distance(dock(true)) < 0.001);
            let narrow = Device {
                prompt: "prompt.narrow",
                ..control(CableLoop)
            };
            assert!(!t.use_control(narrow, G, &mut flags, &mut ev));
            assert!(!t.use_control(control(JawLift), G, &mut flags, &mut ev));
            assert!(t.use_control(control(CableLoop), G, &mut flags, &mut ev));
            assert!(t.use_control(control(JawLift), G, &mut flags, &mut ev));
        }
    }
}
