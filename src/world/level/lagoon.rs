//! Houses of Air. Diving and dry travel use separate local water levels.
//! Each checkpoint is a dry, open landing, including the one in the lock.
use super::{
    build::*,
    heights::{self, Device, crossing, device, lift, span, wheel},
    shapes::{Buf, Frame3},
};
use crate::{chapter::Chapter, types::*, world::terrain};
use Flag::*;
use std::{
    collections::BTreeSet,
    f32::consts::{PI, TAU},
};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(65., 6., 5.);
const B: Vec3 = vec3(126., 2., 159.);
const C: Vec3 = vec3(332., -3., 114.);
const D: Vec3 = vec3(265., 17., 267.);
const E: Vec3 = vec3(38., -5., 318.);
const F: Vec3 = vec3(389., -3., 285.);
const G: Vec3 = vec3(550., -9., 207.);
const H: Vec3 = vec3(575., 13., 25.);
const J: Vec3 = vec3(235., 1., 21.);
const K: Vec3 = vec3(350., 8., 205.);
const L: Vec3 = vec3(43., 0., 219.);
const M: Vec3 = vec3(190., 3., 380.);
const N: Vec3 = vec3(513., 1., 334.);
const O: Vec3 = vec3(458., 5., 107.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Lagoon,
        sky_top: vec3(0.12, 0.61, 0.81),
        sky_horizon: vec3(1., 0.9, 0.72),
        sun_dir: vec3(-0.39, -0.79, -0.46),
        sun_color: vec3(1., 0.9, 0.72),
        ambient: vec3(0.59, 0.75, 0.8),
        fog_color: vec3(0.35, 0.63, 0.68),
        fog_density: 0.0035,
        ..super::sky::outdoors()
    }
}
pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.lagoon";
    for (i, (p, next)) in [
        (A, B),
        (B, J),
        (J, C),
        (C, K),
        (K, D),
        (D, B),
        (L, E),
        (E, M),
        (M, F),
        (F, N),
        (N, G),
        (G, O),
        (O, H),
        (H, A),
    ]
    .into_iter()
    .enumerate()
    {
        heights::terrace(b, p, next - p, 800 + i as u32, p == L, p == A || p == B);
    }
    for (a, c, key) in [
        (A, B, None),
        (D, B, Some(Diversion)),
        (B, J, None),
        (J, C, Some(JarVent)),
        (C, K, Some(BathShutter)),
        (K, D, Some(Towline)),
        (B, L, Some(Diversion)),
        (L, E, Some(FerryRudder)),
        (E, M, Some(SchoolBell)),
        (M, F, Some(ReserveFeed)),
        (F, N, Some(AirLock)),
        (N, G, Some(TailPin)),
        (G, O, Some(PearlWeight)),
        (O, H, Some(BeaconLatch)),
        (K, B, Some(Towline)),
    ] {
        arcade(b, a, c, key);
    }
    // The postal road rises over the whale steps. The return from the
    // customs arch bows to the east of K instead of cutting through it.
    corner(b, M, vec3(440., 14., 395.), G, PearlWeight);
    corner(b, F, vec3(409., 4., 186.), C, AirLock);
    heights::bypass(b, C, K, 16., 5., Mat::Marble);
    for (p, side) in [(A, -1.), (B, -1.), (C, -1.), (E, -1.), (G, 1.)] {
        heights::inlet(b, p, side, false);
        shelter(b, p + X * side * 29., 6.5, 4.2);
    }
    // An independent canal beneath the school roof. The middle air court
    // has a permanent surface even before the reserve is charged.
    let bay = E + vec3(43., -1.5, -15.);
    span(
        b,
        E + vec3(12., 0., -9.),
        bay,
        5.,
        Mat::Marble,
        Some(SchoolBell),
    );
    span(b, bay, bay + X * 16., 6., Mat::Stone, None);
    heights::inlet(b, bay, 1., false);
    shelter(b, bay + X * 28., 7., 5.);
    let last = bay + X * 35.;
    let up = M + vec3(-9., 0., -12.);
    span(b, last, up, 5.4, Mat::Marble, None);
    for i in 0..7 {
        let q = last.lerp(up, i as f32 / 7.);
        shelter(b, q, 4.2, 3.7);
    }
    for (p, d, prompt, needs, sets) in [
        (J, -Z, "prompt.jarvent", None, JarVent),
        (
            C - X * 29.,
            -X,
            "prompt.bathgate",
            Some(JarVent),
            BathShutter,
        ),
        (K, X, "prompt.towline", Some(BathShutter), Towline),
        (D, Z, "prompt.cistern", Some(Towline), Diversion),
        (L, -X, "prompt.rudder", Some(Diversion), FerryRudder),
        (
            E - X * 29.,
            -X,
            "prompt.airbell",
            Some(FerryRudder),
            SchoolBell,
        ),
        (M, -Z, "prompt.fulltank", Some(SchoolBell), ReserveFeed),
        (
            F - X * 5.,
            -Z,
            "prompt.roofpipe",
            Some(ReserveFeed),
            VentClosed,
        ),
        (F, -Z, "prompt.marketpipe", Some(ReserveFeed), MarketClosed),
        (
            F + X * 5.,
            -Z,
            "prompt.archpipe",
            Some(ReserveFeed),
            ArchFeed,
        ),
        (N, Z, "prompt.tailpin", Some(AirLock), TailPin),
        (G + X * 29., X, "prompt.pearl", Some(TailPin), PearlWeight),
        (O, -Z, "prompt.lighthouse", Some(PearlWeight), BeaconLatch),
        (H, Z, "prompt.collect", Some(BeaconLatch), Compass),
    ] {
        device(b, p + d * 5., d, prompt, needs, sets);
    }
    b.item(Pickup::Secret, B - X * 34. + Y * 0.61);
    let cup = G + X * 32. + Z * 3.;
    b.solid(
        Mat::Marble,
        cup - vec3(1., 0., 0.9),
        cup + vec3(1., 0.3, 0.9),
    );
    b.item(Pickup::Secret, cup + Y * 0.9);
    b.item(Pickup::Medkit, D - X * 5. + Y * 0.6);
    let mid = H + X * 24.;
    span(b, H + X * 15.88, mid - X * 5., 6., Mat::Stone, None);
    crossing(b, mid, X);
    span(b, mid + X * 5., mid + X * 17., 6., Mat::Stone, None);
    heights::exit(b, mid + X * 5., Compass);
    // The customs chamber fills with air as the check valve seals.
    let well = F - Z * 3.8 - X * 0.6;
    heights::inlet(b, well, 1., true);
    shelter(b, well + X * 28., 7., 5.);
    port(b);
    let mut bead = Model::new();
    buf(&mut bead, Mat::Marble).lathe(
        Frame3::at(Vec3::ZERO),
        &[(0., -0.09), (0.09, 0.), (0., 0.09)],
        7,
        true,
    );
    let mut fish = Model::new();
    let g = buf(&mut fish, Mat::Rock);
    g.tint = vec3(0.16, 0.48, 0.58);
    g.tube(&[-Z * 0.35, Vec3::ZERO, Z * 0.25], 0.11, 0.03, 9);
    g.tube(&[-Z * 0.28, -Z * 0.48], 0.03, 0.12, 5);
    let bead = b.model(bead);
    let fish = b.model(fish);
    b.level.shoal = Some((bead, fish));
}
fn corner(b: &mut Builder, a: Vec3, m: Vec3, c: Vec3, key: Flag) {
    let u = a + (m - a).with_y(0.).normalize() * 15.88;
    let v = c + (m - c).with_y(0.).normalize() * 15.88;
    let gate = u.lerp(m, 0.45);
    let d = (m - u).normalize();
    span(b, u, gate - d * 7., 5.6, Mat::Marble, None);
    span(b, gate - d * 7., gate + d * 7., 5.6, Mat::Wood, Some(key));
    span(b, gate + d * 7., m, 5.6, Mat::Marble, None);
    span(b, m, v, 5.6, Mat::Marble, None);
    for (s, t) in [(u, m), (m, v)] {
        let count = (s.distance(t) / 19.).ceil() as i32;
        for i in 0..count {
            let q = s.lerp(t, i as f32 / count as f32);
            if q.x > 456. && q.z > 290. && q.z < 350. {
                continue;
            }
            b.buf(Mat::Rock, q)
                .tube(&[q.with_y(-23.), q - Y * 0.78], 3.2, 1.7, 9);
        }
    }
}
fn arcade(b: &mut Builder, a: Vec3, c: Vec3, key: Option<Flag>) {
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let u = a + dir * 15.88;
    let v = c - dir * 15.88;
    let mid = (u + v) * 0.5;
    let swing = a == K && c == D;
    let gap = dir * if swing { 5. } else { 7. };
    if swing {
        crossing(b, mid, dir);
    } else {
        span(b, mid - gap, mid + gap, 6., Mat::Marble, key);
    }
    for (s, t) in [(u, mid - gap), (mid + gap, v)] {
        let n = (s.distance(t) / 13.).ceil() as i32;
        for i in 0..n {
            let p = s.lerp(t, i as f32 / n as f32);
            let q = s.lerp(t, (i + 1) as f32 / n as f32);
            let x = (p + q) * 0.5;
            let r = terrain::hash(x.x as i32, x.z as i32, 38);
            let w = 7.4 + 2.3 * r;
            span(
                b,
                p,
                q,
                w,
                Mat::Marble,
                if swing && s == u && i == 0 { key } else { None },
            );
            let frame = Frame3::yaw(x - Y * 2.8, dir_yaw(dir));
            b.show_at(
                Mat::Stone,
                frame,
                vec3(w * 0.52, 1.34, 5.7),
                vec3(0.8, 0.88, 0.77),
            );
            for sign in [-1., 1.] {
                let foot = x + side * sign * (w * 0.5 - 0.47);
                b.buf(Mat::Stone, foot)
                    .tube(&[foot.with_y(-24.), foot - Y * 0.36], 1.3, 0.78, 10);
                if i % 2 == 1 || a == M || a == L {
                    b.column(foot - Y * 0.2, 4.55, 0.42);
                } else {
                    b.solid_at(
                        Mat::Stone,
                        Frame3::yaw(foot + Y * 0.25, dir_yaw(dir)),
                        vec3(0.43, 0.62, 1.12),
                    );
                }
            }
            if i % 2 == 1 || a == M || a == L {
                let at = x + Y * 4.3;
                b.buf(Mat::Stone, at).arch(
                    Frame3::yaw(at, dir_yaw(dir)),
                    w - 1.36,
                    0.8,
                    1.5,
                    0.,
                    PI,
                );
                if a == M || a == L {
                    b.show_at(
                        Mat::Tiles,
                        Frame3::yaw(at + Y * 5.1, dir_yaw(dir)),
                        vec3(w * 0.56, 0.37, 5.3),
                        vec3(0.28, 0.68, 0.64),
                    );
                }
            }
        }
    }
}
fn shelter(b: &mut Builder, center: Vec3, r: f32, h: f32) {
    let mut g = Buf::default();
    g.tint = vec3(0.31, 0.7, 0.75);
    g.lathe(
        Frame3::at(center + Y * h),
        &[
            (r + 0.3, 0.),
            (r, 0.42),
            (r * 0.79, r * 0.37),
            (r * 0.42, r * 0.62),
            (0., r * 0.71),
        ],
        16,
        false,
    );
    b.buf(Mat::Tiles, center).append(&g, Mat4::IDENTITY);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let at = center + vec3(sx * 0.61, 0., sz * 0.61) * r;
            b.buf(Mat::Marble, at).column(at - Y * 5., h + 5., 0.32);
        }
    }
}
fn chain(b: &mut Builder, top: Vec3, length: usize) {
    for n in 0..length {
        let at = top - Y * (n as f32 * 0.5);
        let axis = if n % 2 == 0 { X } else { Z };
        let path: Vec<_> = (0..=12)
            .map(|j| {
                let t = j as f32 * TAU / 12.;
                at + axis * t.cos() * 0.18 + Y * t.sin() * 0.35
            })
            .collect();
        b.buf(Mat::Trim, at).tube(&path, 0.036, 0.036, 6);
    }
}
fn port(b: &mut Builder) {
    b.water_rect(vec2(-440., -440.), vec2(1040., 830.), -11.8, 13.);
    // Rows of stepped, shuttered houses at the waterline.
    for i in 0..185 {
        let k = terrain::hash(i, 2, 51);
        let q = vec3(
            -60. + terrain::hash(i, 9, 1) * 745.,
            0.,
            -70. + terrain::hash(i, 6, 2) * 520.,
        );
        if b.level
            .checkpoints
            .iter()
            .any(|c| (c.pos - q).with_y(0.).length() < 45.)
            || b.level.route.iter().any(|l| {
                let d = (l.to - l.from).with_y(0.);
                let u = ((q - l.from).dot(d) / d.length_squared()).clamp(0., 1.);
                (l.from.lerp(l.to, u) - q).with_y(0.).length() < 19.
            })
        {
            continue;
        }
        let h = -4. + k * 17.;
        let half = 4. + k * 4.;
        let p = q + Y * h;
        b.show_tinted(
            Mat::Plaster,
            q - vec3(half, 19., half),
            p + vec3(half, 0., half),
            vec3(0.96, 0.79 + 0.18 * k, 0.63 + 0.25 * k),
        );
        let center = vec2(q.x, q.z);
        super::town::roof(
            b,
            center - Vec2::splat(half),
            center + Vec2::splat(half),
            h,
            0.48,
            0.44,
        );
        for sign in [-1., 1.] {
            for x in [-0.55, 0., 0.55] {
                let w = p + vec3(x * half, -2.8, sign * (half + 0.1));
                b.show_tinted(
                    Mat::Pane,
                    w - vec3(0.85, 1.6, 0.11),
                    w + vec3(0.85, 1.6, 0.11),
                    vec3(0.29, 0.54, 0.58),
                );
            }
        }
    }
    // Inverted plaza: a split bronze cup, held above the air manifold.
    for i in 0..12 {
        let angle = i as f32 * PI / 6.;
        if i == 1 || i == 2 || i == 8 {
            continue;
        }
        let q = F + vec3(angle.cos(), 0., angle.sin()) * 13.5;
        b.column(q - Y * 0.25, 13.1, 0.95);
        let mut vault = Buf::default();
        vault.tint = vec3(0.35, 0.69, 0.65);
        vault.lathe_arc(
            Frame3::at(F + Y * 12.6),
            &[
                (14., 0.),
                (14.5, 0.4),
                (13.8, 2.),
                (11.6, 5.4),
                (8., 8.),
                (3., 9.2),
            ],
            8,
            true,
            angle,
            angle + PI / 6.,
        );
        vault.lathe_arc(
            Frame3::at(F + Y * 12.6),
            &[
                (3., 9.2),
                (3., 8.6),
                (7.8, 7.4),
                (11.1, 5.),
                (13.3, 1.8),
                (14., 0.),
            ],
            8,
            true,
            angle,
            angle + PI / 6.,
        );
        b.buf(Mat::Tiles, F).append(&vault, Mat4::IDENTITY);
        let spoke = vec3(angle.cos(), 0., angle.sin());
        let crown = F + Y * 12.6;
        let rib = [
            (14.3, 0.),
            (14.6, 0.44),
            (13.96, 2.),
            (11.75, 5.55),
            (8.1, 8.19),
            (3., 9.4),
        ]
        .map(|(r, h)| crown + spoke * r + Y * h);
        b.buf(Mat::Wood, crown).tube(&rib, 0.19, 0.12, 10);
        let edge: Vec<_> = (0..=8)
            .map(|k| {
                let a = angle + PI * k as f32 / 48.;
                crown + vec3(a.cos() * 14.3, 0.29, a.sin() * 14.3)
            })
            .collect();
        b.buf(Mat::Wood, crown).tube(&edge, 0.33, 0.33, 9);
        let a = angle + PI / 12.;
        let center = F + vec3(a.cos() * 13., 8.7, a.sin() * 13.);
        b.buf(Mat::Marble, center)
            .arch(Frame3::yaw(center, PI / 2. - a), 6.2, 0.87, 1.38, 0., PI);
        for height in [1.15, 2., 8.3, 11.5] {
            b.buf(Mat::Wood, q)
                .cylinder(Frame3::at(q + Y * height), 1.02, 1.02, 0.16, 16);
        }
    }
    for (i, flag) in [VentClosed, MarketClosed, ArchFeed].into_iter().enumerate() {
        let p = F + X * (i as f32 - 1.) * 5. - Z * 6.;
        let top = p + Y * (7. + i as f32);
        let end = F + vec3((i as f32 - 1.) * 9., top.y - F.y, 9.);
        b.buf(Mat::Wood, p)
            .tube(&[p + Y * 1.1, top, end], 0.19, 0.19, 12);
        for j in 0..5 {
            let collar = top.lerp(end, (j as f32 + 0.2) / 5.);
            b.buf(Mat::Wood, collar)
                .tube(&[collar - Z * 0.09, collar + Z * 0.09], 0.32, 0.32, 12);
        }
        lift(
            b,
            p + Y * 3.,
            vec3(0.56, 0.37, 0.56),
            Mat::Wood,
            Y * 2.,
            flag,
        );
    }
    // The lock weight travels with its collider. The school float rises
    // independently, so the market can retain its air with the feed shut.
    chain(b, G + vec3(32., 9., -2.5), 19);
    lift(
        b,
        G + vec3(32., 1.2, -2.5),
        Vec3::splat(0.84),
        Mat::Marble,
        Y * 5.,
        PearlWeight,
    );
    lift(
        b,
        J + vec3(1., 0.82, -7.),
        vec3(0.86, 0.93, 0.86),
        Mat::Tiles,
        X * 2.8,
        JarVent,
    );
    for (p, f) in [(D, Diversion), (K, Towline), (O, BeaconLatch)] {
        let q = p + X * 9. + Y * 3.;
        wheel(b, q, -X, 2.65, f, false);
        chain(b, q + Z * 2.65, 12);
    }
    for p in [K, C, M, L] {
        shelter(b, p, 12., 9.);
    }
    for p in [A, L] {
        let at = p + Z * 9.;
        for i in -4..=4 {
            let r = 2.6 - i as f32 * i as f32 * 0.085;
            let q = at + X * i as f32 * 1.18;
            b.buf(Mat::Wood, q)
                .arch(Frame3::yaw(q, PI * 0.5), 2. * r, 0.25, 0.42, 0., PI);
        }
    }
    for p in [H, O] {
        let q = p + Z * 12.;
        let mut g = Buf::default();
        g.lathe(
            Frame3::at(q),
            &[
                (6., -30.),
                (5.4, 2.),
                (3.7, 21.),
                (5., 22.),
                (5., 23.),
                (3.6, 23.2),
                (3.6, 29.),
                (0., 30.),
            ],
            16,
            false,
        );
        b.buf(Mat::Marble, q).append(&g, Mat4::IDENTITY);
        b.hull(
            q - vec3(3., 1., 3.),
            q + vec3(3., 25., 3.),
            crate::world::physics::Surface::Stone,
        );
        shelter(b, q + Y * 24., 5., 5.);
    }
}
pub(crate) fn animate(
    (bead, fish): (usize, usize),
    t: f32,
    f: &BTreeSet<Flag>,
    mut put: impl FnMut(usize, Vec3, Quat),
) {
    for (i, on) in [
        !f.contains(&VentClosed),
        !f.contains(&MarketClosed),
        f.contains(&ArchFeed),
    ]
    .into_iter()
    .enumerate()
    {
        if !on {
            continue;
        }
        let p = F + X * (i as f32 - 1.) * 5. - Z * 5.72;
        for j in 0..5 {
            let k = (t * 0.51 + j as f32 / 5.).fract();
            put(bead, p + Y * (1.65 + k * (5. + i as f32)), Quat::IDENTITY);
        }
    }
    for q in [E, C] {
        for i in 0..4 {
            let a = t * 0.68 + i as f32 * 0.71;
            let p = q + vec3(-25.7 + 2. * a.cos(), -1.65 - i as f32 * 0.22, 2.6 * a.sin());
            put(fish, p, Quat::from_rotation_y(-a));
        }
    }
}
type Keys = BTreeSet<Flag>;
pub(crate) fn ready(d: Device, f: &Keys) -> bool {
    if matches!(d.sets, Some(VentClosed | MarketClosed | ArchFeed)) {
        f.contains(&ReserveFeed) && !f.contains(&AirLock)
    } else {
        d.ready(f)
    }
}
pub(crate) fn operate(d: Device, p: Vec3, f: &mut Keys, ev: &mut Vec<Event>) -> bool {
    if !ready(d, f) {
        return false;
    }
    match d.sets {
        Some(k @ (VentClosed | MarketClosed | ArchFeed)) => {
            if !f.remove(&k) {
                f.insert(k);
            }
            ev.push(Event::Sfx(Sfx::Lever, p));
            if f.contains(&VentClosed) && !f.contains(&MarketClosed) && f.contains(&ArchFeed) {
                f.insert(AirLock);
                ev.push(Event::Sfx(Sfx::Bell, p));
                ev.push(Event::Burst(Burst::Splash, p, Y));
            }
            true
        }
        _ => d.activate(f, p, ev),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_all_valves_does_not_drain_the_reserve() {
        let mut f = Keys::from([ReserveFeed, SchoolBell]);
        let handle = |flag| Device {
            prompt: "prompt.roofpipe",
            needs: Some(ReserveFeed),
            sets: Some(flag),
        };
        for k in [MarketClosed, VentClosed] {
            assert!(operate(handle(k), F, &mut f, &mut vec![]));
        }
        let mut saved = f.clone();
        assert!(operate(handle(ArchFeed), F, &mut saved, &mut vec![]));
        assert!(!saved.contains(&AirLock) && saved.contains(&ReserveFeed));
        assert!(operate(handle(MarketClosed), F, &mut saved, &mut vec![]));
        assert!(saved.contains(&AirLock));
        assert!(!operate(handle(ArchFeed), F, &mut saved, &mut vec![]));
    }
}
