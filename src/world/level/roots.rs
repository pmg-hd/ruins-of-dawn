//! The City Under Roots. A local clutch opens a return to the forum.
//! Only the transmission behind each machine counts at the archive.
use super::{build::*, heights::*, shapes::Frame3};
use crate::{
    chapter::Chapter,
    types::*,
    world::{SpawnKind, UseKind, Watch, terrain},
};
use Flag::*;
use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const A: Vec3 = vec3(314., 16., -55.);
const B: Vec3 = vec3(316., 7., 84.);
const C: Vec3 = vec3(56., -12., 126.);
const D: Vec3 = vec3(574., 37., 103.);
const E: Vec3 = vec3(315., 51., 268.);
const F: Vec3 = vec3(334., 32., 411.);
const G: Vec3 = vec3(555., 62., 380.);
const H: Vec3 = vec3(708., 81., 295.);
const J: Vec3 = vec3(155., 1., 19.);
const K: Vec3 = vec3(482., 21., -1.);
const L: Vec3 = vec3(229., 31., 187.);
const M: Vec3 = vec3(95., 8., 344.);
const N: Vec3 = vec3(514., 49., 244.);
const O: Vec3 = vec3(674., 75., 392.);

pub(super) fn environment() -> Environment {
    Environment {
        chapter: Chapter::Roots,
        sky_top: vec3(0.17, 0.54, 0.61),
        sky_horizon: vec3(0.95, 0.94, 0.72),
        sun_dir: vec3(-0.33, -0.91, 0.24),
        sun_color: vec3(1., 0.91, 0.67),
        ambient: vec3(0.47, 0.68, 0.64),
        fog_color: vec3(0.32, 0.63, 0.59),
        fog_density: 0.0054,
        ..super::sky::outdoors()
    }
}

// Three surges with pauses between them. The renderer and swimmer
// sample the same height, including after a reload.
pub(crate) fn water_offset(t: f32) -> f32 {
    (0..3)
        .map(|i| ((t - 2. * i as f32).clamp(0., 1.) - 1.) * 1.35)
        .sum()
}

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    b.level.rules.objective = "objective.roots";
    b.level.rules.joins = vec![
        (vec![Mill], Service),
        (vec![Fan], Service),
        (vec![GardenRoot], Service),
        (vec![WheelPath, WindPath], ArchivePower),
        (vec![WheelPath, GardenRoot], ArchivePower),
        (vec![WindPath, GardenRoot], ArchivePower),
        (vec![WindPath, WheelPath, GardenRoot], AllWards),
    ];
    for (i, (p, next)) in [
        (A, B),
        (B, L),
        (J, C),
        (C, M),
        (M, F),
        (K, D),
        (D, N),
        (N, F),
        (L, E),
        (E, B),
        (F, G),
        (G, O),
        (O, H),
        (H, F),
    ]
    .into_iter()
    .enumerate()
    {
        terrace(b, p, next - p, 301 + i as u32, p == J || p == L, true);
        if p == B {
            let at = B + X * 10. - Z * 6.;
            b.sentry(SpawnKind::Sentinel, at, 180, Watch::Round(at, at - X * 6.));
            b.trigger_after(
                Aabb::around(B, vec3(15., 4., 15.)),
                Action::Wake(180),
                Some(Service),
            );
        }
    }
    for (a, c, key) in [
        (A, B, None),
        (B, L, None),
        (B, J, None),
        (B, K, None),
        (J, C, Some(CanalPaddle)),
        (K, D, Some(Duct)),
        (L, E, Some(Vine)),
        (E, B, Some(GardenRoot)),
        (C, B, Some(Mill)),
        (D, B, Some(Fan)),
        (C, M, Some(Mill)),
        (D, N, Some(Fan)),
        (E, F, Some(GardenRoot)),
        (M, F, Some(WheelPath)),
        (N, F, Some(WindPath)),
        (F, G, Some(Brake)),
        (G, B, Some(NamesLift)),
        (G, O, Some(NamesLift)),
        (O, H, Some(WellCap)),
    ] {
        viaduct(b, a, c, key);
    }
    for (p, offset, rise, mat) in [(L, 15., -3., Mat::Wood), (J, -19., 4., Mat::Stone)] {
        let dir = (p - B).with_y(0.).normalize();
        let side = Y.cross(dir);
        let at = |t: f32| (B + dir * 15.88).lerp(p - dir * 15.88, t);
        let flank = side * offset + Y * rise;
        let lane = [
            at(0.16) + side * offset.signum() * 2.5,
            at(0.16) + side * offset.signum() * 7.,
            at(0.38) + flank,
            at(0.62) + flank,
            at(0.84) + side * offset.signum() * 7.,
            at(0.84) + side * offset.signum() * 2.5,
        ];
        for pair in lane.windows(2) {
            span(b, pair[0], pair[1], 2.4, mat, None);
        }
        for &post in &lane[2..4] {
            b.buf(Mat::Rock, post)
                .tube(&[post.with_y(-36.), post - Y * 0.5], 3.7, 1.5, 9);
            let head = post + Y * if p == L { 2.25 } else { 4. };
            b.buf(Mat::Stone, head)
                .arch(Frame3::yaw(head, dir_yaw(dir)), 4.1, 0.77, 1.7, 0., PI);
            for s in [-1., 1.] {
                let foot = post + side * s * 2.36;
                b.buf(Mat::Stone, foot)
                    .tube(&[foot - Y, head + side * s * 2.36], 0.52, 0.42, 9);
            }
        }
    }
    inlet(b, C, -1., false);
    inlet(b, H, 1., true);
    for (p, dir, prompt, needs, sets) in [
        (J, -Z, "prompt.paddle", None, CanalPaddle),
        (
            C - X * 29.,
            -X,
            "prompt.flour",
            Some(CanalPaddle),
            FlourGate,
        ),
        (C, -Z, "prompt.mill", Some(FlourGate), Mill),
        (M, -X, "prompt.transfer", Some(Mill), WheelPath),
        (K, -Z, "prompt.duct", None, Duct),
        (D, X, "prompt.inlet", Some(Duct), Inlet),
        (D, Z, "prompt.outlet", Some(Inlet), Outlet),
        (D, -Z, "prompt.fan", Some(Outlet), Fan),
        (N, X, "prompt.vanes", Some(Fan), WindPath),
        (L, Z, "prompt.vine", None, Vine),
        (E, X, "prompt.basket", Some(Vine), Basket),
        (E, -X, "prompt.seed", Some(Basket), GardenRoot),
        (F, Z, "prompt.brake", None, Brake),
        (F + Z * 7., Z, "prompt.globe", Some(AllWards), Globe),
        (G, -Z, "prompt.press_stone", Some(Brake), Wave),
        (G, Z, "prompt.press_stone", Some(Brake), LeafStone),
        (G + Z * 6., X, "prompt.press_stone", Some(Brake), NamesLift),
        (O, Z, "prompt.sleeve", Some(NamesLift), Sleeve),
        (O, X, "prompt.cap", Some(Sleeve), WellCap),
        (H, Z, "prompt.collect", Some(WellCap), CitySeal),
    ] {
        if prompt == "prompt.press_stone" {
            let face = p + dir * 5.;
            b.usable(
                UseKind::Device(super::heights::Device {
                    prompt,
                    needs,
                    sets: Some(sets),
                }),
                face,
                -dir,
                false,
            );
            lift(
                b,
                face + dir * 0.94 + Y * 0.99,
                vec3(0.86, 1., 0.86),
                Mat::Stone,
                dir * 0.38,
                sets,
            );
            carving(b, face + Y, dir, sets);
        } else {
            device(b, p + dir * 5., dir, prompt, needs, sets);
        }
    }
    // Alcove to the side of the brake. The brake remains usable after
    // a third service, regardless of when the other two were connected.
    b.level.item_locks.insert(b.level.items.len(), Globe);
    b.item(Pickup::Secret, F + vec3(6., 0.64, 11.));
    b.level.item_locks.insert(b.level.items.len(), CitySeal);
    b.item(Pickup::Secret, H + X * 34. + Y * 0.65);
    b.item(Pickup::Medkit, B - X * 6. + Y * 0.55);
    let q = H - X * 8.;
    for s in [-1., 1.] {
        b.column(q + Z * s * 2., 5., 0.53);
    }
    b.solid(
        Mat::Stone,
        q + vec3(-0.88, 5., -2.8),
        q + vec3(0.88, 5.63, 2.8),
    );
    b.usable(
        UseKind::Device(super::heights::Device {
            prompt: "prompt.exit_trip",
            needs: Some(CitySeal),
            sets: None,
        }),
        q,
        X,
        false,
    );
    architecture(b);
}

fn viaduct(b: &mut Builder, a: Vec3, c: Vec3, key: Option<Flag>) {
    let dir = (c - a).with_y(0.).normalize();
    let side = Y.cross(dir);
    let start = a + dir * 15.88;
    let end = c - dir * 15.88;
    let length = (end - start).with_y(0.).length();
    let organic = a == L || a == E || c == L || c == H;
    let mat = if organic { Mat::Wood } else { Mat::Stone };
    let point = |t: f32| {
        start.lerp(end, t)
            + Y * if a == G && c == B {
                22. * (t * PI).sin()
            } else {
                0.
            }
    };
    let mut from = start;
    let mut gaps = Vec::new();
    if let Some(flag) = key {
        gaps.push((if a == L { 0.17 } else { 0.31 }, Some(flag)));
    }
    if a == L {
        gaps.extend([(0.46, None), (0.79, None)]);
    }
    if a == D && c == N || a == F {
        gaps.push((0.72, None));
    }
    for (t, gap) in gaps.into_iter().chain([(1., None)]) {
        let center = point(t);
        let offset = if t == 1. {
            Vec3::ZERO
        } else if gap.is_some() {
            (end - start).normalize() * 6.
        } else {
            dir * 5.
        };
        let to = center - offset;
        let n = (from.distance(to) / 17.).ceil() as usize;
        for i in 0..n {
            let sample = |j: usize| {
                let p = from.lerp(to, j as f32 / n as f32);
                if a == G && c == B && j != 0 && j != n {
                    point((p - start).dot(dir) / length)
                } else {
                    p
                }
            };
            let (u, v) = (sample(i), sample(i + 1));
            let mid = (u + v) * 0.5;
            let seed = (mid.x * 3. + mid.z).abs() as i32;
            let r = terrain::hash(seed, 2, 4);
            let width = 7.8 + 2. * r;
            span(b, u, v, width, mat, None);
            for s in [-1., 1.] {
                let flank = side * s * (width * 0.5 - 0.48);
                if organic {
                    let root = b.buf(Mat::Wood, mid);
                    root.tube(
                        &[u + flank - Y, mid + flank + side * (r - 0.5), v + flank - Y],
                        1.2,
                        0.76,
                        9,
                    );
                } else if i % 3 == 1 {
                    b.broken_column(mid + flank - Y * 0.43, 2. + r * 5., 0.51, seed);
                }
            }
            if !organic && i % 3 == 0 && !(a == G && c == B) {
                let top = mid - Y * 0.75;
                b.buf(Mat::Rock, mid)
                    .tube(&[top.with_y(-39.), top - Y * 2., top], 4.1, 3.1, 9);
            }
            if i % 3 == 2 {
                let foot = mid + side * (width * 0.5 + 2.) - Y * 4.;
                terrain::tree(b, foot, 8. + r * 7., 5., 0.27, seed as u32);
            }
        }
        if t == 1. {
            break;
        }
        if gap.is_some() {
            span(b, to, center + offset, 6.5, mat, gap);
        } else {
            crossing(b, center, dir);
        }
        from = center + offset;
    }
}

fn forum(b: &mut Builder) {
    let foot = B + vec3(-37., -27., 18.);
    let head = foot + Y * 69.;
    let stone = b.buf(Mat::Marble, foot);
    stone.lathe(
        Frame3::at(foot),
        &[
            (15., 0.),
            (12., 24.),
            (7., 45.),
            (9., 55.),
            (6., 60.),
            (3., 61.),
            (3., 66.),
        ],
        14,
        false,
    );
    stone.lathe(
        Frame3::at(head),
        &[(2., -6.), (4.6, -3.), (5.5, 4.), (4., 7.), (0., 8.)],
        12,
        false,
    );
    for s in [-1., 1.] {
        stone.tube(
            &[head + vec3(4., 1.6, s * 0.5), head + vec3(4., 2., s * 3.)],
            0.65,
            0.43,
            8,
        );
    }
    stone.tube(
        &[head + X * 5. + Y, head + X * 5.9 - Y * 1.8],
        0.55,
        0.92,
        7,
    );
    for (i, (d, flag)) in [(-X, WheelPath), (X, WindPath), (Z, GardenRoot)]
        .into_iter()
        .enumerate()
    {
        let base = foot + Y * (54. - i as f32 * 4.);
        let elbow = base + d * 12. - Y * 6.;
        let palm = base + d * 21. + Y * 3.;
        b.buf(Mat::Marble, base)
            .tube(&[base, elbow, palm], 4., 2.1, 12);
        let mut hand = Model::new();
        let h = buf(&mut hand, Mat::Marble);
        h.tube(&[Vec3::ZERO, d * 6. + Y], 2.6, 3., 12);
        for j in -2..=2 {
            let at = d * 5. + Y + Y.cross(d) * j as f32 * 1.23;
            h.tube(&[at, at + d * 3. + Y, at + d * 5. + Y * 4.], 0.76, 0.56, 8);
        }
        moving(
            b,
            hand,
            palm - Y * 3.,
            Vec3::splat(2.),
            Quat::IDENTITY,
            Y * 3.,
            flag,
        );
    }
    for i in 0..10 {
        let a = i as f32 * TAU / 10.;
        let d = vec3(a.cos(), 0., a.sin());
        let top = foot + d * 42. + Y * 112.;
        b.buf(Mat::Wood, top).tube(
            &[top + d * 67. + Y * 21., top, top - Y * 27. + d * 6.],
            5.,
            0.63,
            11,
        );
        terrain::tree(b, top - Y * 8., 16., 15., 0.23, 431 + i);
    }
}

fn architecture(b: &mut Builder) {
    forum(b);
    let tablet = G - X * 6. + Z * 6.;
    b.solid(
        Mat::Stone,
        tablet - vec3(0.4, 0., 1.),
        tablet + vec3(0.4, 5., 1.),
    );
    for (i, key) in [Wave, LeafStone, NamesLift].into_iter().enumerate() {
        carving(b, tablet + X * 0.44 + Y * (1. + i as f32 * 1.45), X, key);
    }
    for x in [-10., -6.] {
        let at = L + X * x + Z * 5.;
        b.buf(Mat::Wood, at).tube(
            &[at + Z * 5., at + Y * 6., at - Z * 5. + Y * 7.],
            0.95,
            0.53,
            10,
        );
    }
    for (i, p) in [B, C, D, F, J, K, M, N, G].into_iter().enumerate() {
        for j in 0..14 {
            let a = j as f32 * TAU / 14.;
            let d = vec3(a.cos(), 0., a.sin());
            let q = p + d * (26. + terrain::hash(i as i32, j, 6) * 18.);
            let h = terrain::hash(i as i32, j, 9) * 14. + 4.;
            if b.level
                .route
                .iter()
                .any(|l| (l.from.lerp(l.to, 0.5) - q).with_y(0.).length() < 17.)
            {
                continue;
            }
            let top = q + Y * h;
            b.buf(Mat::Stone, q).lathe(
                Frame3::at(top),
                &[
                    (6., -top.y - 36.),
                    (5., -2.),
                    (5.5, -1.),
                    (5.5, 0.),
                    (0., 0.),
                ],
                8,
                false,
            );
            for s in [-1., 1.] {
                let at = top + Y.cross(d) * 2.8 * s;
                b.column(at, 5., 0.47);
            }
            b.buf(Mat::Stone, q).arch(
                Frame3::yaw(top + Y * 5., dir_yaw(d)),
                5.6,
                0.75,
                1.2,
                0.,
                PI,
            );
        }
    }
    for (p, h) in [(D, 30.), (F, 21.), (G, 18.), (C, 11.), (M, 10.)] {
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let d = vec3(a.sin(), 0., a.cos());
            let q = p + d * 14.;
            let g = b.buf(Mat::Stone, q);
            g.arch(Frame3::yaw(q + Y * h, a), 7.4, 0.78, 1.65, 0., PI);
            g.tube(
                &[q + Y.cross(d) * 3.7 - Y * 0.8, q + Y.cross(d) * 3.7 + Y * h],
                0.7,
                0.54,
                9,
            );
            if i % 3 == 0 {
                b.buf(Mat::Wood, q).tube(
                    &[q + Y * (h + 12.), q + Y * h, q * 0.7 + p * 0.3 + Y * 6.],
                    1.65,
                    0.3,
                    8,
                );
            }
        }
    }
    wheel(b, C - X * 9. + Y * 6. + Z * 6., Z, 5.7, Mill, false);
    wheel(b, D + X * 9. + Y * 11., -X, 9.2, Fan, true);
    for (j, key) in [WheelPath, GardenRoot, WindPath].into_iter().enumerate() {
        let p = F + vec3((j as f32 - 1.) * 7., 10., 10.);
        b.buf(Mat::Wood, p).tube(
            &[p - Z * 0.6, p + Z * 2., p + Z * 2. - Y * 10.],
            0.47,
            0.54,
            9,
        );
        wheel(b, p, -Z, 2.9, key, j == 2);
        lift(
            b,
            p - Y * 4.8,
            vec3(0.46, 1.94, 0.5),
            Mat::Trim,
            Y * 3.2,
            key,
        );
    }
    for (p, key) in [
        (J, CanalPaddle),
        (C - X * 28., FlourGate),
        (L, Vine),
        (M, WheelPath),
        (N, WindPath),
        (K, Duct),
        (O, WellCap),
    ] {
        let q = p + vec3(7., 0., 6.);
        lift(b, q + Y * 1.65, vec3(2., 1.6, 0.36), Mat::Wood, Y * 4., key);
    }
    let at = E + X * 8.;
    for s in [-1., 1.] {
        let anchor = at + Z * s * 2.;
        b.buf(Mat::Wood, at)
            .tube(&[anchor, anchor + Y * 17., at + Y * 18.], 0.38, 0.26, 9);
    }
    lift(
        b,
        at + Y * 7.,
        vec3(1.6, 0.84, 1.53),
        Mat::Wood,
        -Y * 6.,
        Basket,
    );
    lift(
        b,
        at + Y * 2.1 + Z * 4.,
        Vec3::splat(0.89),
        Mat::Stone,
        -Z * 4.,
        GardenRoot,
    );
    let globe = F + Z * 13. + Y * 2.6;
    b.buf(Mat::Stone, F).lathe(
        Frame3::at(globe),
        &[(0., -1.7), (1.2, -1.2), (1.7, 0.), (1.2, 1.2), (0., 1.7)],
        18,
        true,
    );
    lift(
        b,
        F + vec3(3., 2., 11.),
        vec3(0.4, 2., 3.),
        Mat::Stone,
        Y * 4.,
        Globe,
    );
    for p in [A, J, C, M, L, E, H] {
        let lip = p + Z * 15.8;
        terrain::waterfall(b, lip, Z, 2.5, lip.y + 28., 2.5);
    }
    for (k, p) in [A, B, C, D, E, F, G, H, J, K, L, M, N, O]
        .into_iter()
        .enumerate()
    {
        for s in [-1., 1.] {
            let top = p + vec3(17. * s, 26., -18.);
            let foot = top.with_y(-35.);
            b.buf(Mat::Wood, top).tube(
                &[foot, top - Y * 15., top, top - X * s * 16. + Y * 5.],
                4.,
                1.2,
                10,
            );
            terrain::tree(b, top - Y * 9., 17., 11., 0.2, 100 + k as u32);
        }
    }
    b.water_rect(vec2(-170., -210.), vec2(880., 570.), -28., 5.);
    for i in 0..165 {
        let base = vec3(
            terrain::hash(i, 1, 7) * 915. - 100.,
            -35.,
            terrain::hash(i, 5, 3) * 650. - 135.,
        );
        if b.level
            .route
            .iter()
            .any(|l| ((l.from + l.to) * 0.5).with_y(-35.).distance(base) < 28.)
            || b.level
                .checkpoints
                .iter()
                .any(|c| c.pos.with_y(-35.).distance(base) < 43.)
        {
            continue;
        }
        let h = terrain::hash(i, 4, 8) * 88. + 18.;
        b.buf(Mat::Rock, base).lathe(
            Frame3::at(base),
            &[(18., 0.), (14., h * 0.72), (15., h - 3.), (12., h), (0., h)],
            10,
            false,
        );
        terrain::tree(b, base + Y * h, 18., 12., 0.27, i as u32 + 93);
    }
}

// Incised motifs on the lift drums and the names pillar share the same
// material and depth. The mechanism responds only to seated stones.
fn carving(b: &mut Builder, p: Vec3, dir: Vec3, kind: Flag) {
    let side = Y.cross(dir);
    let face = b.buf(Mat::Rock, p);
    let mut line = |pts: &[(f32, f32)]| {
        let path: Vec<_> = pts.iter().map(|&(x, y)| p + side * x + Y * y).collect();
        face.tube(&path, 0.062, 0.062, 8);
    };
    match kind {
        Wave => {
            for h in [-0.14, 0.14] {
                line(&[(-0.5, h), (-0.28, h + 0.14), (0.24, h - 0.14), (0.5, h)]);
            }
        }
        LeafStone => {
            line(&[
                (-0.4, -0.4),
                (-0.36, 0.15),
                (0.42, 0.47),
                (0.25, -0.26),
                (-0.4, -0.4),
            ]);
            line(&[(-0.43, -0.42), (0.23, 0.23)]);
        }
        _ => {
            line(&[(0., -0.53), (0., 0.5)]);
            for h in [-0.28, -0.02, 0.23] {
                line(&[(-0.28, h + 0.18), (0., h), (0.28, h + 0.18)]);
            }
        }
    }
}

// Delivered services must be order independent. A save between deliveries
// must preserve local power without counting it as a second delivery.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{World, physics::Physics};
    #[test]
    fn every_order_keeps_the_third_service_optional() {
        let mut ph = Physics::new();
        let mut world = World::from_level(super::super::build(Chapter::Roots), &mut ph);
        let mut ev = vec![];
        for pair in [
            [WheelPath, WindPath],
            [WindPath, WheelPath],
            [GardenRoot, WindPath],
            [WindPath, GardenRoot],
            [GardenRoot, WheelPath],
            [WheelPath, GardenRoot],
        ] {
            world.restore_deeds(1, &[Mill, Fan, pair[0]], &mut ph);
            world.update(1. / 60., &mut ph, B, 0, &mut ev);
            assert!(!world.achieved(ArchivePower));
            let mut deeds = world.deeds();
            deeds.push(pair[1]);
            world.restore_deeds(10, &deeds, &mut ph);
            world.update(1. / 60., &mut ph, F, 0, &mut ev);
            assert!(world.achieved(ArchivePower) && !world.achieved(AllWards));
            let control = |w: &World, flag| {
                w.usables
                    .iter()
                    .find(|u| matches!(u.kind,UseKind::Device(d) if d.sets==Some(flag)))
                    .unwrap()
                    .id
            };
            world.use_item(control(&world, Brake), &mut ev);
            assert!(world.achieved(Brake));
            let mut all = world.deeds();
            all.extend([WheelPath, WindPath, GardenRoot]);
            world.restore_deeds(10, &all, &mut ph);
            world.update(1. / 60., &mut ph, F, 0, &mut ev);
            assert!(world.achieved(AllWards) && world.achieved(Brake));
            world.use_item(control(&world, NamesLift), &mut ev);
            assert!(!world.achieved(NamesLift));
        }
    }
}
