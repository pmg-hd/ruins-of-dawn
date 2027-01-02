//! The treasury of the astronomers behind the nest of the Simurgh: a gate on the rim, a short passage, and a round hall under a ceiling of
//! stars with the chest in the middle. Its south side opens onto the garden bridge down to the mechanical bird.
use super::{dawn, *};
use crate::world::level::coffer;

/// Middle of the hall, and its corners. The sides face the compass and its diagonals.
pub(super) const HALL: Vec3 = vec3(134., 68., 90.);
const CORNER: f32 = 7.2;
const SIDE: f32 = 6.652;
const BAY: f32 = 2.755;
const SPRING: f32 = 4.9;
const NIGHT: Vec3 = vec3(0.1, 0.2, 0.42);
const LAPIS: Vec3 = vec3(0.16, 0.36, 0.6);

pub(super) fn build(b: &mut Builder) {
    gatehouse(b);
    hall(b);
    chest(b);
    bridge(b);
}

fn gatehouse(b: &mut Builder) {
    let g = dawn::gate();
    // The wall stands on the rim, wide enough that nobody gets around it.
    for s in [-1., 1.] {
        b.solid_at(Mat::Stone, Frame3::at(g + vec3(-0.12, 3.2, s * 3.1)), vec3(0.3, 4.2, 1.42));
        b.show_at(Mat::Tiles, Frame3::at(g + vec3(-0.43, 3., s * 3.15)), vec3(0.035, 1.7, 0.86), LAPIS);
        for (y, h) in [(1.2, 0.05), (4.8, 0.05)] {
            b.show_at(Mat::Gold, Frame3::at(g + vec3(-0.46, y, s * 3.15)), vec3(0.03, h, 0.92), Vec3::ONE);
        }
        entrance::sunburst(b, g + vec3(-0.46, 3., s * 3.15), -X, 0.44);
        b.column(g + vec3(-0.9, 0., s * 2.02), 5.1, 0.33);
        b.show_at(Mat::Marble, Frame3::at(g + vec3(-0.35, 7.5, s * 3.1)), vec3(0.62, 0.14, 1.56), Vec3::ONE);
        // Fins of bronze like spread wings on both shoulders.
        for k in 0..5 {
            let a = 0.25 + k as f32 * 0.24;
            let root = g + vec3(-0.1, 7.6, s * (3.9 - k as f32 * 0.42));
            b.buf(Mat::Gold, root).tube(&[root, root + vec3(0., a.cos() * 0.9, s * a.sin() * 0.55), root + vec3(0., a.cos() * (1.5 - 0.12 * k as f32), s * a.sin() * 1.5)], 0.09, 0.02, 7);
        }
        architecture::lantern(b, g + vec3(-1.15, 4.7, s * 3.3), 0.9, false);
    }
    // Lintel with the phases of the moon, and the crest that the bird likes to sit on.
    b.solid_at(Mat::Marble, Frame3::at(g + vec3(-0.18, 4.85, 0.)), vec3(0.42, 0.37, 1.95));
    b.solid_at(Mat::Stone, Frame3::at(g + vec3(-0.12, 6.1, 0.)), vec3(0.3, 0.92, 1.8));
    b.show_at(Mat::Gold, Frame3::at(g + vec3(-0.2, 7.02, 0.)), vec3(0.5, 0.07, 1.92), Vec3::ONE);
    for k in -3..=3 {
        let at = g + vec3(-0.62, 4.87, k as f32 * 0.5);
        let f = Frame3 { at, rot: Quat::from_rotation_z(PI / 2.) };
        b.buf(if k == 0 { Mat::Ember } else { Mat::Gold }, at).lathe(f, &[(0.17 - 0.03 * (k as f32).abs(), 0.), (0.1, 0.05), (0., 0.06)], 16, true);
    }
    let perch: Vec<_> = (0..=10).map(|k| { let t = k as f32 / 5. - 1.; g + vec3(0.05, 7.3 - 0.16 * (1. - t * t), 1.5 * t) }).collect();
    b.buf(Mat::Gold, g).tube(&perch, 0.1, 0.1, 9);
    // The leaves are drawn with the lens. Here is what stops her.
    for s in [-1., 1.] {
        let mut pin = Model::new();
        buf(&mut pin, Mat::Gold).bevel_box(Frame3::at(Y * 2.1), Vec3::splat(0.02), 0.);
        heights::moving(b, pin, g + vec3(0.34, 2.3, s * 0.9), vec3(0.14, 2.3, 0.92), Quat::IDENTITY, Z * s * 1.75, VaultOpen);
    }
    // Passage to the hall.
    let (x0, x1) = (g.x - 0.9, HALL.x - SIDE);
    b.solid(Mat::PavingDeep, vec3(x0, g.y - 0.9, g.z - 2.5), vec3(x1 + 0.2, g.y, g.z + 2.5));
    for s in [-1., 1.] {
        b.solid(Mat::Stone, vec3(g.x + 0.5, g.y - 0.4, g.z + s * 2.36), vec3(x1, g.y + 5., g.z + s * 2.9));
        b.show(Mat::Tiles, vec3(g.x + 0.9, g.y + 1.1, g.z + s * 2.32), vec3(x1 - 0.1, g.y + 2.9, g.z + s * 2.38));
        for y in [1.05, 2.95] {
            b.show(Mat::Gold, vec3(g.x + 0.7, g.y + y - 0.04, g.z + s * 2.29), vec3(x1, g.y + y + 0.04, g.z + s * 2.38));
        }
    }
    let mid = vec3((g.x + 0.5 + x1) * 0.5, g.y + 3.3, g.z);
    let vault = Frame3::yaw(mid, PI / 2.);
    b.buf(Mat::Plaster, mid).arch(vault, 4.72, 0.4, x1 - g.x - 0.5, 0., PI);
    for k in 0..3 {
        let at = vec3(g.x + 1.2 + k as f32 * 1.6, mid.y, g.z);
        b.buf(Mat::Gold, at).arch(Frame3::yaw(at, PI / 2.), 4.58, 0.1, 0.14, 0., PI);
    }
    b.show(Mat::Cloth, vec3(x0 + 0.6, g.y, g.z - 0.95), vec3(HALL.x - 3.3, g.y + 0.015, g.z + 0.95));
    garden::crag(b, vec3((x0 + x1) * 0.5, g.y - 0.9, g.z), 2.4, 1.1);
}

fn bay(k: usize) -> (Vec3, Vec3) {
    let out = yaw_dir(k as f32 * PI * 0.25);
    (out, Y.cross(out))
}

fn hall(b: &mut Builder) {
    let p = HALL;
    let wide = (SIDE + 0.55) / (PI / 8.).cos();
    let mut floor = Buf::default();
    floor.lathe(Frame3::yaw(p, PI / 8.), &[(wide * 0.84, -3.), (wide, -0.65), (wide, 0.), (0., 0.)], 8, false);
    b.mesh_hull(&floor, Surface::Stone);
    b.buf(Mat::Paving, p).append(&floor, Mat4::IDENTITY);
    b.buf(Mat::Frieze, p).lathe(Frame3::yaw(p, PI / 8.), &[(wide * 0.97, -1.3), (wide + 0.1, -0.5), (wide, -0.42)], 8, false);
    garden::crag(b, p - Y * 2., 7., 4.);
    garden::mosaic(b, p, 5.3);
    for k in 0..8 {
        let (out, along) = bay(k);
        b.column(p + yaw_dir((k as f32 + 0.5) * PI * 0.25) * CORNER, SPRING, 0.4);
        let edge = p + out * SIDE;
        let f = |y: f32, d: f32| Frame3::yaw(edge + Y * y + out * d, dir_yaw(out));
        b.solid_at(Mat::Marble, f(SPRING + 0.28, 0.), vec3(BAY + 0.2, 0.3, 0.42));
        b.show_at(Mat::Tiles, f(SPRING + 0.28, -0.43), vec3(BAY, 0.17, 0.03), LAPIS);
        b.show_at(Mat::Gold, f(SPRING + 0.62, 0.), vec3(BAY + 0.25, 0.06, 0.5), Vec3::ONE);
        match k {
            // East and north: nothing but the sky behind a low wall.
            0 | 2 => {
                b.solid_at(Mat::Stone, f(0.5, 0.05), vec3(BAY - 0.3, 0.5, 0.2));
                b.show_at(Mat::Marble, f(1.04, 0.05), vec3(BAY - 0.3, 0.07, 0.3), Vec3::ONE);
                let a = edge + Y * (SPRING - 0.1) - along * (BAY - 0.5) + out * 0.25;
                terrain::curtain(b, a, a + along * 2. * (BAY - 0.5), out, 1.3, true, 701 + k as u32);
                let head = edge + Y * 2.9;
                b.buf(Mat::Gold, head).arch(Frame3::yaw(head, dir_yaw(out)), 2. * BAY - 0.9, 0.09, 0.1, 0., PI);
            }
            // South: the way home, once she has what she came for.
            4 => {
                let mut grate = Model::new();
                let half = vec3(BAY - 0.32, 2.3, 0.1);
                for n in -5..=5 {
                    let x = X * n as f32 * 0.44;
                    buf(&mut grate, Mat::Gold).tube(&[x - Y * 2.25, x + Y * (1.9 + 0.35 * ((n as f32 * 0.3).cos()))], 0.05, 0.035, 7);
                }
                for y in [-2.2, -0.9, 1.6] {
                    buf(&mut grate, Mat::Gold).bevel_box(Frame3::at(Y * y), vec3(half.x, 0.06, 0.07), 0.02);
                }
                let sun: Vec<_> = (0..=30).map(|i| { let a = i as f32 * TAU / 30.; vec3(a.cos(), a.sin(), 0.) * 0.8 + Y * 0.35 }).collect();
                buf(&mut grate, Mat::Gold).tube(&sun, 0.07, 0.07, 8);
                buf(&mut grate, Mat::Ember).lathe(Frame3 { at: Y * 0.35, rot: Quat::from_rotation_x(PI / 2.) }, &[(0., -0.08), (0.26, -0.03), (0.26, 0.03), (0., 0.08)], 16, false);
                heights::moving(b, grate, edge + Y * 2.3, half, Quat::IDENTITY, -Y * 4.75, SkyOpen);
            }
            6 => {}
            _ => niche(b, k),
        }
    }
    // Night sky inside, blue tiles outside, and an eye that lets the day in.
    let base = p + Y * (SPRING + 0.6);
    let curve = |r: f32| (0..=10).map(|k| { let a = k as f32 * 1.27 / 10.; (r * a.cos(), r * 0.82 * a.sin()) }).collect::<Vec<_>>();
    let mut roof = Buf { tint: vec3(0.61, 0.82, 1.), uv_scale: 3., ..Default::default() };
    roof.lathe(Frame3::yaw(base, PI / 8.), &curve(7.1), 32, true);
    b.buf(Mat::Tiles, base).append(&roof, Mat4::IDENTITY);
    let mut inside = curve(6.9);
    inside.reverse();
    let mut night = Buf { tint: NIGHT, uv_scale: 4., ..Default::default() };
    night.lathe(Frame3::yaw(base, PI / 8.), &inside, 32, true);
    b.buf(Mat::Plaster, base).append(&night, Mat4::IDENTITY);
    for k in 0..8 {
        let out = yaw_dir((k as f32 + 0.5) * PI * 0.25);
        for (r, w) in [(7.14, 0.09), (6.84, 0.05)] {
            let rib: Vec<_> = curve(r).into_iter().map(|(q, h)| base + out * q + Y * h).collect();
            b.buf(Mat::Gold, base).tube(&rib, w, w * 0.7, 7);
        }
    }
    for n in 0..70 {
        let h = |s: i32| terrain::hash(n, s, 912);
        let (a, t) = (h(1) * TAU, 0.12 + 1.08 * h(2));
        let out = yaw_dir(a);
        let at = base + out * 6.84 * t.cos() + Y * 6.84 * 0.82 * t.sin();
        let inward = -(out * t.cos() + Y * t.sin());
        b.buf(Mat::Gold, at).lathe(Frame3 { at, rot: Quat::from_rotation_arc(Y, inward) }, &[(0.05 + 0.07 * h(3).powi(3), 0.), (0.02, 0.02), (0., 0.035)], 5, false);
    }
    let eye = base + Y * (7. * 0.82 * 1.27_f32.sin());
    ring(b, eye, X, Z, 7. * 1.27_f32.cos(), 0.17, Mat::Gold);
    b.light_shaft(eye + vec3(-0.3, 1.2, 0.3), p + X * 0.5, 2.3);
}

/// A closed side with something of theirs in it.
fn niche(b: &mut Builder, k: usize) {
    let (out, along) = bay(k);
    let edge = HALL + out * SIDE;
    let f = |y: f32, d: f32| Frame3::yaw(edge + Y * y + out * d, dir_yaw(out));
    b.solid_at(Mat::Stone, f(SPRING * 0.5, 0.1), vec3(BAY - 0.1, SPRING * 0.5, 0.25));
    b.show_at(Mat::Tiles, f(2.5, -0.16), vec3(BAY - 0.55, 1.75, 0.03), LAPIS);
    for s in [-1., 1.] {
        b.show_at(Mat::Gold, Frame3::yaw(edge - out * 0.19 + along * s * (BAY - 0.55) + Y * 2.5, dir_yaw(out)), vec3(0.05, 1.8, 0.05), Vec3::ONE);
        b.show_at(Mat::Gold, f(2.5 + s * 1.78, -0.19), vec3(BAY - 0.5, 0.05, 0.05), Vec3::ONE);
    }
    // A chart of the heavens: rings, and the paths between its stars.
    let chart = edge - out * 0.2 + Y * 2.72;
    for (r, w) in [(1.35, 0.03), (1.02, 0.018), (0.6, 0.018)] {
        ring(b, chart, along, Y, r, w, Mat::Gold);
    }
    let star = |n: i32| { let h = |s| terrain::hash(n + k as i32 * 31, s, 77); chart + (along * (h(1) - 0.5) * 2.3 + Y * (h(2) - 0.5) * 2.2).clamp_length_max(1.28) };
    for n in 0..9 {
        let at = star(n);
        b.buf(Mat::Glow, at).lathe(Frame3 { at, rot: Quat::from_rotation_arc(Y, -out) }, &[(0.06, 0.), (0.02, 0.03), (0., 0.04)], 6, false);
        if n > 0 && n % 4 != 0 {
            b.buf(Mat::Gold, at).tube(&[star(n - 1) - out * 0.005, at - out * 0.005], 0.009, 0.009, 4);
        }
    }
    // In front of it a globe of the sky, or jars.
    let stand = HALL + out * (SIDE - 1.15);
    b.solid_at(Mat::Marble, Frame3::yaw(stand + Y * 0.2, dir_yaw(out)), vec3(0.62, 0.2, 0.5));
    if k % 4 == 1 {
        let c = stand + Y * 1.28;
        b.hull_at(Frame3::at(c), Vec3::splat(0.42), Surface::Metal);
        b.buf(Mat::Gold, stand).lathe(Frame3::at(stand), &[(0.36, 0.4), (0.3, 0.47), (0.07, 0.54), (0.06, 0.7), (0.12, 0.76), (0., 0.78)], 14, true);
        let g = b.buf(Mat::Plaster, c);
        let old = std::mem::replace(&mut g.tint, vec3(0.16, 0.36, 0.72));
        g.lathe(Frame3 { at: c, rot: Quat::from_rotation_x(0.4) }, &(0..=12).map(|i| { let a = PI * (i as f32 / 12. - 0.5); (0.42 * a.cos(), 0.42 * a.sin()) }).collect::<Vec<_>>(), 20, true);
        g.tint = old;
        ring(b, c, X, Z, 0.56, 0.035, Mat::Gold);
        ring(b, c, along, Y, 0.52, 0.028, Mat::Gold);
        ring(b, c, (along + Y).normalize(), out, 0.47, 0.014, Mat::Gold);
    } else {
        for (n, (x, size)) in [(-0.34, 1.), (0.06, 0.72), (0.38, 0.86)].into_iter().enumerate() {
            let at = stand + along * x + Y * 0.4 - out * (0.12 * (n % 2) as f32);
            let s = size * 0.9;
            b.buf(if n == 1 { Mat::Gold } else { Mat::Marble }, at).lathe(Frame3::at(at), &[(0.1 * s, 0.), (0.2 * s, 0.14 * s), (0.25 * s, 0.34 * s), (0.17 * s, 0.56 * s), (0.08 * s, 0.68 * s), (0.08 * s, 0.78 * s), (0.13 * s, 0.84 * s), (0., 0.82 * s)], 14, true);
        }
        b.hull_at(Frame3::yaw(stand + Y * 0.7, dir_yaw(out)), vec3(0.55, 0.4, 0.3), Surface::Stone);
    }
    architecture::lantern(b, edge - out * 1. - along * 1.9 + Y * 4.5, 0.7, k % 4 != 1);
}

fn chest(b: &mut Builder) {
    let p = HALL;
    for (k, (r, h)) in [(2.9, 0.15), (2.35, 0.3)].into_iter().enumerate() {
        let mut step = Buf::default();
        step.lathe(Frame3::yaw(p, PI / 8.), &[(r, -0.1), (r, h), (0., h)], 8, false);
        b.mesh_hull(&step, Surface::Stone);
        b.buf(if k == 0 { Mat::Marble } else { Mat::PavingDeep }, p).append(&step, Mat4::IDENTITY);
        b.buf(Mat::Gold, p).lathe(Frame3::yaw(p, PI / 8.), &[(r + 0.01, h - 0.05), (r + 0.01, h - 0.02)], 8, false);
    }
    b.coffer(p + vec3(0.55, 0.3, 0.), -X, Some(VaultOpen), Astrolabe, Some(SkyOpen), dawn::astrolabe(), 0.42);
    debug_assert!(coffer::DONE < 6.);
}

/// A hanging garden, straight down to the deck of the mechanical bird.
fn bridge(b: &mut Builder) {
    let top = HALL - Z * (SIDE + 0.5);
    let foot = vec3(HALL.x, H.y, top.z - 4.1);
    let end = H.z + 2.6;
    ridge::stair(b, foot, top, 4.2);
    let (a, c) = (foot.with_z(foot.z - 7.4), foot.with_z(foot.z - 15.4));
    ridge::walk(b, foot, a, 4.2, Mat::Paving);
    ridge::bridge(b, a, c, 4.2, SkyOpen);
    ridge::walk(b, c, foot.with_z(end), 4.2, Mat::Paving);
    for (k, z) in [foot.z - 0.9, a.z + 0.7, c.z - 0.7].into_iter().enumerate() {
        let at = foot.with_z(z);
        garden::arch(b, at, Z, 4.3);
        for s in [-1., 1.] {
            terrain::curtain(b, at + vec3(s * 0.6, 6.5, -0.62), at + vec3(s * 2.9, 5., -0.62), -Z, 1.5, k != 1, 720 + 2 * k as u32 + (s > 0.) as u32);
        }
    }
    for (z, r) in [(a.z + 2.9, 3.), (c.z - 3.1, 2.6)] {
        garden::crag(b, foot.with_z(z) - Y * 0.9, r, z);
    }
    for (n, z) in [foot.z - 3., foot.z - 5.2, c.z - 2.2, c.z - 4.].into_iter().enumerate() {
        for s in [-1., 1.] {
            let at = foot.with_z(z) + X * s * 1.5;
            if (n as f32 * 1.7 + s) as i32 % 2 == 0 { terrain::irises(b, at, 0.7, 740 + n as u32) } else { terrain::bush(b, at, 0.5, 0.2, 750 + n as u32) }
        }
    }
}
