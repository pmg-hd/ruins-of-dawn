//! The Castle That Turns. The drum, recall handles and collision deck
//! all use the same three bearings, including on checkpoint restoration.
use super::{
    build::*,
    heights::{self, Device, crossing, device, span},
    shapes::Frame3,
};
use crate::world::physics::Surface;
use crate::{chapter::Chapter, types::*, world::SpawnKind};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(301., 6., -51.);
const B: Vec3 = vec3(293., 32., 133.);
const C: Vec3 = vec3(85., 32., 132.);
const D: Vec3 = vec3(103., 8., 322.);
const E: Vec3 = vec3(529., 32., 79.);
const F: Vec3 = vec3(543., 57., 282.);
const G: Vec3 = vec3(290., 38., 289.);
const H: Vec3 = vec3(315., 63., 418.);
const J: Vec3 = vec3(205., 21., -14.);
const K: Vec3 = vec3(166., 34., 84.);
const L: Vec3 = vec3(28., 20., 224.);
const M: Vec3 = vec3(397., 33., 32.);
const N: Vec3 = vec3(624., 47., 173.);
const O: Vec3 = vec3(385., 48., 344.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Keep,
        sky_top: vec3(0.19, 0.36, 0.53),
        sky_horizon: vec3(1., 0.84, 0.65),
        sun_dir: vec3(-0.74, -0.56, 0.37),
        sun_color: vec3(1., 0.84, 0.67),
        ambient: vec3(0.63, 0.69, 0.79),
        fog_color: vec3(0.54, 0.63, 0.71),
        fog_density: 0.0026,
        ..super::sky::outdoors()
    }
}
type Keys = BTreeSet<Flag>;
fn flat_dir(v: Vec3) -> Vec3 {
    v.with_y(0.).normalize()
}
pub struct Drum {
    pub model: usize,
    pub col: usize,
    pub bench: usize,
    pub seat: usize,
    pub birds: usize,
}
pub(crate) fn bearing(f: &Keys) -> f32 {
    let to = if f.contains(&DeckNorth) && f.contains(&BothWings) {
        G
    } else if f.contains(&DeckEast) {
        M
    } else {
        K
    };
    dir_yaw(flat_dir(to - B))
}
pub(crate) fn turn(yaw: f32, f: &Keys, dt: f32) -> f32 {
    let diff = (bearing(f) - yaw + PI).rem_euclid(TAU) - PI;
    yaw + diff.clamp(-dt * 0.72, dt * 0.72)
}
pub(crate) fn deck(yaw: f32) -> Frame3 {
    let rot = Quat::from_rotation_y(yaw);
    Frame3 {
        rot,
        at: B + rot * Z * 25. - Y * 0.36,
    }
}
pub(crate) fn seat(f: &Keys) -> Vec3 {
    G - X * 3.
        + Y * 0.36
        + Z * if f.contains(&BenchTwo) {
            9.
        } else if f.contains(&BenchOne) {
            3.3
        } else {
            -4.
        }
}
pub(crate) fn operate(d: Device, p: Vec3, f: &mut Keys, ev: &mut Vec<Event>) -> bool {
    if !d.ready(f) {
        return false;
    }
    if matches!(d.sets, Some(DeckWest | DeckEast | DeckNorth)) {
        for k in [DeckWest, DeckEast, DeckNorth] {
            f.remove(&k);
        }
    }
    d.activate(f, p, ev)
}
pub(crate) fn ratchet(f: &mut Keys, p: Vec3, ev: &mut Vec<Event>) {
    if f.contains(&BenchOne)
        && (p - G - Z * 5.5).abs().cmple(vec3(3.5, 2., 1.6)).all()
        && f.insert(RatchetDoor)
    {
        ev.push(Event::Sfx(Sfx::Lever, p));
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.keep";
    b.level.rules.joins.extend([
        (vec![WestHalf, EastHalf], BothWings),
        (vec![WestHalf], LinkWings),
        (vec![EastHalf], LinkWings),
    ]);
    for (i, (p, next)) in [
        (A, J),
        (J, B),
        (B, K),
        (K, C),
        (C, L),
        (L, D),
        (D, B),
        (M, E),
        (E, N),
        (N, F),
        (F, B),
        (G, O),
        (O, H),
        (H, A),
    ]
    .into_iter()
    .enumerate()
    {
        heights::terrace(
            b,
            p,
            next - p,
            1100 + i as u32,
            p == K || p == M,
            p == A || p == J || p == M || p == K,
        );
    }
    for (a, c, key) in [
        (D, B, Some(WestHalf)),
        (F, B, Some(EastHalf)),
        (A, J, None),
        (J, B, Some(GuardSeat)),
        (K, C, Some(StagPanel)),
        (C, L, None),
        (L, D, Some(ShieldCrypt)),
        (M, E, Some(BoarScreen)),
        (E, N, None),
        (N, F, Some(Belfry)),
        (G, O, Some(BenchTwo)),
        (O, H, Some(FalconPerch)),
        (K, M, Some(LinkWings)),
    ] {
        let d = flat_dir(c - a);
        gallery(
            b,
            a + d * 15.88,
            c - d * 15.88,
            key,
            a == E,
            a == K && c == M,
        );
    }
    for (target, k, prompt) in [
        (K, DeckWest, "prompt.deckwest"),
        (M, DeckEast, "prompt.deckeast"),
        (G, DeckNorth, "prompt.decknorth"),
    ] {
        let d = flat_dir(target - B);
        let u = B + d * 34.;
        let v = target - d * 15.88;
        let need = (target == G).then_some(BothWings);
        gallery(b, u, v, need, false, false);
        let side = Y.cross(d);
        if target == K {
            // The dry outer cloister follows the arch above the broken window.
            let a = u.lerp(v, 0.23);
            let c = u.lerp(v, 0.8);
            let hi = side * 10. + Y * 2.;
            span(b, a, a + d * 8. + hi, 3., Mat::Stone, None);
            span(b, a + d * 8. + hi, c - d * 8. + hi, 3., Mat::Stone, None);
            span(b, c - d * 8. + hi, c, 3., Mat::Stone, None);
        }
        device(b, u.lerp(v, 0.045) + side * 2.2, side, prompt, need, k);
        let dir = if target == K {
            -X
        } else if target == M {
            X
        } else {
            Z
        };
        device(
            b,
            B + dir * 5. + if target == G { X * 3. } else { Vec3::ZERO },
            dir,
            prompt,
            need,
            k,
        );
    }
    drum(b);
    heights::bypass(b, M, E, 18., 3., Mat::Stone);
    heights::shuttle(b, G, O, FalconPerch, 5.);
    heights::inlet(b, D, -1., false);
    for (p, d, prompt, needs, sets) in [
        (J, -Z, "prompt.guardseat", None, GuardSeat),
        (K, Z, "prompt.stagpanel", Some(GuardSeat), StagPanel),
        (C, -Z, "prompt.choirstep", Some(StagPanel), ChoirStep),
        (L, -X, "prompt.shieldcrypt", Some(ChoirStep), ShieldCrypt),
        (
            D - X * 29.,
            -X,
            "prompt.westhalf",
            Some(ShieldCrypt),
            WestHalf,
        ),
        (M, -Z, "prompt.boarscreen", Some(GuardSeat), BoarScreen),
        (E, -Z, "prompt.spearrack", Some(BoarScreen), SpearRack),
        (N, X, "prompt.belfry", Some(SpearRack), Belfry),
        (F, Z, "prompt.easthalf", Some(Belfry), EastHalf),
        (G, -X, "prompt.benchone", Some(BothWings), BenchOne),
        (
            G + Z * 6.,
            X,
            "prompt.benchtwo",
            Some(RatchetDoor),
            BenchTwo,
        ),
        (O, -Z, "prompt.falconperch", Some(BenchTwo), FalconPerch),
        (H, Z, "prompt.collect", Some(FalconPerch), IvoryRook),
    ] {
        device(b, p + d * 5., d, prompt, needs, sets);
    }
    b.level.item_locks.insert(b.level.items.len(), ChoirStep);
    b.item(Pickup::Secret, C - X * 9. + Y * 0.65);
    b.level.item_locks.insert(b.level.items.len(), DeckEast);
    b.item(Pickup::Secret, B - X * 12. + Y * 0.63);
    b.item(Pickup::Medkit, N - Z * 4. + Y * 0.6);
    heights::post(b, E, X, SpawnKind::Sentinel, 207);
    let mid = H + X * 24.;
    span(b, H + X * 15.88, mid - X * 5., 6., Mat::Stone, None);
    crossing(b, mid, X);
    span(b, mid + X * 5., mid + X * 17., 6., Mat::Stone, None);
    heights::exit(b, mid + X * 5., IvoryRook);
    skyline(b);
}

fn gallery(b: &mut Builder, u: Vec3, v: Vec3, key: Option<Flag>, swing: bool, service: bool) {
    let d = flat_dir(v - u);
    let side = Y.cross(d);
    let mid = (u + v) * 0.5;
    let gap = d * if swing { 5. } else { 7. };
    if swing {
        crossing(b, mid, d)
    } else {
        span(b, mid - gap, mid + gap, 6., Mat::Stone, key);
    }
    for (a, c) in [(u, mid - gap), (mid + gap, v)] {
        let n = (a.distance(c) / 14.).ceil() as usize;
        for i in 0..n {
            let p = a.lerp(c, i as f32 / n as f32);
            let q = a.lerp(c, (i + 1) as f32 / n as f32);
            let x = (p + q) * 0.5;
            span(
                b,
                p,
                q,
                6.,
                if service { Mat::Wood } else { Mat::Stone },
                (swing && a == u && i == 0).then_some(SpearRack),
            );
            if !service && i % 2 == 1 {
                b.buf(Mat::Rock, x)
                    .tube(&[x.with_y(-21.), x - Y * 0.7], 4., 2.76, 10);
            }
            if u.distance(B) < 35. {
                continue;
            }
            for s in [-1., 1.] {
                let j = x + s * side * 2.82;
                let rot = dir_yaw(d);
                b.solid_at(
                    Mat::Stone,
                    Frame3::yaw(j, rot),
                    vec3(0.32, 0.54, p.distance(q) * 0.46),
                );
                for t in [-0.29, 0., 0.29] {
                    let at = j + (q - p) * t + Y * 0.75;
                    b.show_at(
                        Mat::Stone,
                        Frame3::yaw(at, rot),
                        vec3(0.28, 0.47, 0.74),
                        vec3(0.85, 0.84, 0.8),
                    );
                }
            }
        }
    }
}
fn drum(b: &mut Builder) {
    let half = vec3(2.75, 0.36, 9.02);
    let mut oak = Model::new();
    for i in -4..=4 {
        buf(&mut oak, Mat::Wood).bevel_box(
            Frame3::at(X * i as f32 * 0.61),
            vec3(0.305, 0.36, 9.),
            0.042,
        );
    }
    for s in [-1., 1.] {
        buf(&mut oak, Mat::StoneDeep).bevel_box(
            Frame3::at(X * s * 2.2 - Y * 0.63),
            vec3(0.27, 0.3, 9.27),
            0.05,
        );
    }
    let model = b.model(oak);
    let col = b.hull_at(deck(bearing(&Keys::new())), half, Surface::Wood);
    let mut m = Model::new();
    let h = vec3(0.65, 0.36, 1.32);
    buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), h, 0.07);
    let bench = b.model(m);
    let seat = b.hull_at(Frame3::at(seat(&Keys::new())), h, Surface::Wood);
    let mut m = Model::new();
    for sign in [-1., 1.] {
        buf(&mut m, Mat::Rock).tube(
            &[Vec3::ZERO, X * sign * 0.48 + Y * 0.23, X * sign * 0.78],
            0.1,
            0.018,
            6,
        );
    }
    let birds = b.model(m);
    b.level.drum = Some(Drum {
        model,
        col,
        bench,
        seat,
        birds,
    });
    for i in 0..32 {
        let r = i as f32 * TAU / 32.;
        let foot = B + vec3(r.sin(), 0., r.cos()) * 15.5;
        b.show_at(
            Mat::StoneDeep,
            Frame3::yaw(foot - Y * 2.2, r),
            vec3(1.45, 0.8, 1.8),
            Vec3::ONE,
        );
    }
    // The two halves slide back independently to uncover the lion.
    for (s, key) in [(-1., WestHalf), (1., EastHalf)] {
        let p = B + Z * 12. + X * s * 1.78;
        let mut screen = Model::new();
        for j in -3..=3 {
            buf(&mut screen, Mat::Wood).bevel_box(
                Frame3::at(X * j as f32 * 0.48),
                vec3(0.18, 2.9, 0.17),
                0.025,
            );
        }
        heights::moving(
            b,
            screen,
            p + Y * 2.8,
            vec3(1.66, 2.9, 0.17),
            Quat::IDENTITY,
            Y * 6.,
            key,
        );
        b.column(p + X * s * 2., 7.8, 0.55);
    }
    let mut grate = Model::new();
    let half = vec3(1.81, 1.9, 0.16);
    for i in -4..=4 {
        buf(&mut grate, Mat::Wood).bevel_box(
            Frame3::at(X * i as f32 * 0.43),
            vec3(0.09, 1.9, 0.16),
            0.02,
        );
    }
    heights::moving(
        b,
        grate,
        G + Z * 3. + Y * 1.9,
        half,
        Quat::IDENTITY,
        Y * 4.5,
        BenchOne,
    );
    let lion = B + Z * 12. + Y * 7.;
    for i in 0..14 {
        let a = i as f32 * TAU / 14.;
        let q = lion + (X * a.cos() + Y * a.sin()) * 1.75;
        b.buf(Mat::Wood, q).tube(&[q, lion], 0.38, 0.25, 7);
    }
    b.buf(Mat::Marble, lion).tube(
        &[lion, lion - Z * 0.86, lion - Z * 1.26 - Y * 0.52],
        1.42,
        0.43,
        9,
    );
    for s in [-1., 1.] {
        let eye = lion - Z * 0.72 + Y * 0.2 + X * s * 0.53;
        b.buf(Mat::Rock, eye)
            .tube(&[eye, eye - Z * 0.24], 0.21, 0.14, 7);
    }
}
fn tower(b: &mut Builder, p: Vec3, r: f32, h: f32, spire: bool) {
    let at = p + Y * h;
    let g = b.buf(Mat::Stone, p);
    g.lathe(
        Frame3::at(p),
        &[
            (r * 1.36, -p.y - 20.),
            (r, 0.),
            (r, h - 1.5),
            (r * 1.16, h - 0.82),
            (r * 1.16, h),
            (0., h),
        ],
        16,
        false,
    );
    for i in 0..16 {
        let a = (i as f32 + 0.5) * TAU / 16.;
        let d = vec3(a.sin(), 0., a.cos());
        b.show_at(
            Mat::Stone,
            Frame3::yaw(at + d * r * 1.04 + Y * 0.51, a),
            vec3(r * 0.12, 0.6, 0.58),
            Vec3::ONE,
        );
        if i % 2 == 0 {
            let p = at + d * r * 0.99 - Y * 4.5;
            b.show_at(
                Mat::StoneDeep,
                Frame3::yaw(p, a),
                vec3(0.29, 1.7, 0.13),
                Vec3::splat(0.3),
            );
            b.show_at(
                Mat::Marble,
                Frame3::yaw(p + d * 0.14, a),
                vec3(0.104, 1.43, 0.04),
                vec3(1., 0.57, 0.26),
            );
        }
    }
    if spire {
        let g = b.buf(Mat::Rock, p);
        g.tint = vec3(0.27, 0.46, 0.56);
        g.lathe(
            Frame3::at(at),
            &[
                (r * 1.1, 0.1),
                (r * 0.84, 2.4),
                (r * 0.72, 3.2),
                (0.16, r * 2.85),
            ],
            16,
            false,
        );
    }
    let mast = at + Y * if spire { r * 2.85 } else { 0. };
    b.buf(Mat::Wood, mast)
        .tube(&[mast, mast + Y * 5.], 0.11, 0.07, 8);
    for i in 0..8 {
        let x = i as f32;
        b.show_at(
            Mat::Marble,
            Frame3::at(mast + vec3(0.34 + x * 0.61, 3.66 + 0.1 * x, x.sin() * 0.21)),
            vec3(0.31, 1.12 - 0.12 * x, 0.12),
            vec3(0.54, 0.068, 0.08),
        );
    }
}
fn skyline(b: &mut Builder) {
    b.water_rect(vec2(-600., -650.), vec2(1180., 980.), -7., 18.);
    // The cliff shelves stop short of the sweep and leave the moat open.
    for (i, p) in [A, J, K, C, L, M, E, N, F, G, O, H].into_iter().enumerate() {
        for j in 0..11 {
            let r = crate::world::terrain::hash(i as i32, j, 147);
            let theta = j as f32 * TAU / 11.;
            let q = p + vec3(theta.cos(), 0., theta.sin()) * (18. + r * 9.) - Y * (6. + r * 9.);
            let g = b.buf(Mat::Rock, q);
            g.tint = vec3(0.74, 0.72, 0.66);
            g.lathe(
                Frame3::yaw(q, r),
                &[
                    (19., -q.y - 23.),
                    (14., -8.),
                    (11., -5.),
                    (10., -1.6),
                    (8., 0.),
                ],
                8,
                false,
            );
            let t = b.buf(Mat::Ground, q);
            t.tint = vec3(0.41, 0.57, 0.33);
            t.lathe(
                Frame3::yaw(q, r),
                &[(8., 0.), (7., 0.74), (0., 1.2)],
                8,
                false,
            );
        }
    }
    // Paired gate towers, red hangings and a recessed doorway on the fixed drum.
    for s in [-1., 1.] {
        let p = B + X * 7.8 * s + Z * 11.;
        tower(b, p, 2.65, 10.8, false);
        let q = p - Z * 2.76 + Y * 5.;
        b.show_at(
            Mat::Marble,
            Frame3::at(q),
            vec3(1.12, 3.1, 0.09),
            vec3(0.58, 0.078, 0.1),
        );
        b.buf(Mat::Wood, q).tube(
            &[q - X * 1.53 + Y * 3.1, q + X * 1.53 + Y * 3.1],
            0.115,
            0.115,
            9,
        );
        b.hull_at(Frame3::at(p + Y * 4.9), vec3(2.3, 5., 2.3), Surface::Stone);
    }
    b.buf(Mat::Stone, B)
        .arch(Frame3::at(B + Z * 12.), 10.8, 1.1, 2., 0., PI);
    // Guard trolley, chapel kneeler, sliding screen and spear rack.
    for (p, h, travel, flag) in [
        (
            J + X * 3.4 - Z * 4.,
            vec3(0.66, 1.2, 0.63),
            X * 3.,
            GuardSeat,
        ),
        (
            C - X * 4.5 - Z * 3.,
            vec3(1., 0.32, 0.63),
            -Z * 1.8,
            ChoirStep,
        ),
        (
            M + X * 4. - Z * 4.,
            vec3(1.7, 1.54, 0.18),
            X * 2.8,
            BoarScreen,
        ),
        (
            E + X * 4. - Z * 4.,
            vec3(1.76, 0.45, 0.49),
            -Z * 3.,
            SpearRack,
        ),
    ] {
        let mut m = Model::new();
        buf(&mut m, Mat::Wood).bevel_box(Frame3::at(Vec3::ZERO), h, 0.06);
        if flag == SpearRack {
            for j in -3..=3 {
                let a = X * j as f32 * 0.48;
                buf(&mut m, Mat::Wood).tube(&[a, a + Y * 3.4], 0.068, 0.048, 7);
                buf(&mut m, Mat::StoneDeep).tube(&[a + Y * 3.4, a + Y * 3.89], 0.13, 0.01, 7);
            }
        }
        if flag == GuardSeat {
            buf(&mut m, Mat::StoneDeep).lathe(
                Frame3::at(Y * 1.25),
                &[(0.5, -0.05), (0.52, 0.38), (0.32, 0.64), (0., 0.74)],
                12,
                false,
            );
        }
        heights::moving(b, m, p + Y * h.y, h, Quat::IDENTITY, travel, flag);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let q = C - Z * 11. + Y * 6.7;
        let mut glass = super::shapes::Buf::default();
        glass.tint = if i % 2 == 0 {
            vec3(0.31, 0.68, 0.82)
        } else {
            vec3(0.83, 0.26, 0.22)
        };
        glass.tube(&[q, q + (X * a.cos() + Y * a.sin()) * 4.2], 0.12, 0.88, 8);
        b.buf(Mat::Marble, q).append(&glass, Mat4::IDENTITY);
    }
    for (p, r, h, spire) in [
        (J + X * 24. - Z * 13., 7., 19., false),
        (C - Z * 23., 9., 17., true),
        (E + Z * 21. + X * 7., 4., 25., false),
        (E + Z * 21. - X * 7., 4., 25., false),
        (H - X * 19., 6., 28., true),
        (G + X * 24., 8., 12., false),
        (D + Z * 25., 9., 28., false),
        (L - X * 21., 8., 21., false),
        (F + X * 21., 6., 19., true),
    ] {
        tower(b, p, r, h, spire);
    }
    for s in [-1., 1.] {
        let a = K + Z * 7. + X * s * 2.;
        let g = b.buf(Mat::Wood, a);
        let q = a + Y * 4.;
        g.tube(
            &[a, q, q + X * s * 3. + Y * 2., q + X * s * 4.7 + Y * 5.],
            0.36,
            0.055,
            9,
        );
        for i in 0..4 {
            let t = i as f32 * 0.85;
            let p = q + X * s * t + Y * t * 0.67;
            g.tube(&[p, p + Y * (3. - t * 0.36)], 0.14, 0.056, 8);
        }
    }
    for i in 0..9 {
        let theta = i as f32 * PI / 8.;
        let base = C + (Z * theta.sin() - X * theta.cos()) * 13.;
        let v = C + Y * 15.;
        b.column(base, 8., 0.49);
        b.buf(Mat::Stone, base).tube(
            &[base + Y * 8., base.lerp(v, 0.24) + Y * 8., v],
            0.32,
            0.24,
            10,
        );
    }
    for i in 0..5 {
        let p = C - X * 6. + Z * (i as f32 - 2.) * 1.48;
        b.solid_at(Mat::Wood, Frame3::at(p + Y * 1.2), vec3(0.32, 1.22, 0.58));
    }
    heights::wheel(b, J + X * 7. + Y * 2., -Z, 2., GuardSeat, false);
}
pub(crate) fn birds(d: &Drum, t: f32, mut put: impl FnMut(usize, Vec3, Quat)) {
    for (i, at) in [C, C, C, D, D, H].into_iter().enumerate() {
        let a = t * 0.34 + i as f32 * 2.3;
        let p = if at == D {
            D - X * 25. + Z * (a.sin() * 3.) - Y * 0.2
        } else {
            at + vec3(a.sin() * 18., 13. + (a * 1.7).sin() * 4., a.cos() * 16.)
        };
        put(d.birds, p, Quat::from_rotation_y(a + 1.57));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recalls_are_exclusive_and_a_partial_turn_reloads_docked() {
        let mut f = Keys::new();
        let mut ev = vec![];
        let start = bearing(&f);
        for k in [DeckEast, DeckWest, DeckNorth, DeckEast] {
            let d = Device {
                prompt: "",
                needs: (k == DeckNorth).then_some(BothWings),
                sets: Some(k),
            };
            if k == DeckNorth {
                assert!(!operate(d, B, &mut f, &mut ev));
                f.insert(BothWings);
            }
            assert!(operate(d, B, &mut f, &mut ev));
            let goal = bearing(&f);
            let halfway = turn(start, &f, 0.2);
            assert!(deck(turn(halfway, &f, 6.)).at.distance(deck(goal).at) < 0.001);
            assert_eq!(
                [DeckEast, DeckWest, DeckNorth]
                    .iter()
                    .filter(|k| f.contains(k))
                    .count(),
                1
            );
        }
    }
}
