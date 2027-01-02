//! The rim behind the archive, where the water sets her down: a clearing, a path around the well, and the place above the front from which
//! she sees the whole city once more, now with its streams.
use super::*;
use crate::world::{UseKind, level::{cloth::{Dye, MADDER, SAFFRON, UNDYED, VERDIGRIS}, wares::Ware}};

/// The path from the clearing to the place above the front.
pub(super) const PATH: &[Vec3] = &[vec3(2., 64., 190.5), vec3(13., 64., 187.5), vec3(22.5, 64., 177.), vec3(25.2, 64., 164.), vec3(20.5, 64., 151.), vec3(11.5, 64., 142.5), vec3(3.2, 64., 138.5), vec3(0., 64., 133.)];
/// Where she lays down the seal.
pub(super) const FLOWER: Vec3 = vec3(0., 64., 128.9);
/// The round terrace that juts out over the front of the archive.
pub(super) const TERRACE: Vec3 = vec3(0., 64., 131.);
const WIDE: f32 = 5.3;

/// Distance to the path in the plane.
fn beside(p: Vec2) -> f32 {
    PATH.windows(2)
        .map(|s| {
            let (a, c) = (vec2(s[0].x, s[0].z), vec2(s[1].x, s[1].z));
            p.distance(a.lerp(c, ((p - a).dot(c - a) / (c - a).length_squared()).clamp(0., 1.)))
        })
        .fold(f32::MAX, f32::min)
}
pub(super) fn build(b: &mut Builder) {
    b.usable(UseKind::Device(Device { prompt: "roots.flower", needs: Some(CitySeal), sets: None }), FLOWER, Z, false);
    terrace(b);
    precinct(b);
    lotus(b, FLOWER - Z * 1.45);
    // Two open hands at the way in, and fires that burn for whoever comes home.
    for s in [-1., 1.] {
        open_hand(b, vec3(s * 5.9, 64., 136.), s * 0.3, 3.4);
        brazier(b, vec3(s * 3.3, 64., 136.4), 1.1);
        b.flag_pole(vec3(s * 8.6, 63.9, 137.4), 5.6, vec2(0.8, 2.4), if s < 0. { Dye::Sun(MADDER, SAFFRON) } else { Dye::Bands(VERDIGRIS, UNDYED) });
        hem(b, vec3(s * 5.2, 63.95, 133.4), vec3(s * 2.4, 63.95, 136.2), vec3(s * 0.7, 0., 0.7), 0.8, 40);
    }
    b.prayer_strips(vec3(-8.6, 69.3, 137.4), vec3(8.6, 69.3, 137.4), 0.7, 11);
    // Along the path: the marks of those who walked it before her.
    for (k, (x, z, sign)) in [(26.6, 176.8, Motif::Jaguar), (28.9, 161., Motif::Hand), (24.3, 148.6, Motif::Leaf)].into_iter().enumerate() {
        let at = land::on_ground(x, z) - Y * 0.05;
        stela(b, at, dir_yaw(vec3(-x, 0., 166. - z)), 2.5, 0.05 * (k as f32 - 1.), sign, 90 + k as i32);
    }
    // Stepping stones in the grass.
    let long: f32 = PATH.windows(2).map(|p| p[0].distance(p[1])).sum();
    for k in 0..(long / 1.35) as i32 {
        let h = |s: i32| terrain::hash(k, s, 2211);
        let mut left = k as f32 * 1.35 + 0.3 * h(0);
        let Some(p) = PATH.windows(2).find_map(|p| {
            let d = p[0].distance(p[1]);
            if left <= d { Some(p[0].lerp(p[1], left / d) + Y.cross((p[1] - p[0]).normalize()) * (0.5 * (h(1) - 0.5) + if k % 2 == 0 { 0.3 } else { -0.3 })) } else { left -= d; None }
        }) else { continue };
        if p.distance(TERRACE) < WIDE + 0.5 || h(2) < 0.08 { continue }
        let at = land::on_ground(p.x, p.z);
        let g = b.buf(Mat::Paving, at);
        g.tint = LIMEWASH * (0.72 + 0.2 * h(3));
        let r = 0.42 + 0.22 * h(4);
        g.lathe(Frame3 { at, rot: Quat::from_rotation_arc(Y, land::normal(p.x, p.z)) * Quat::from_rotation_y(h(5) * 6.) }, &[(r, -0.08), (r, 0.02), (r - 0.05, 0.05), (0., 0.055)], 7 + (h(6) * 3.) as usize, false);
        g.tint = Vec3::ONE;
    }
    for (x, z) in [(15.6, 189.4), (27.2, 169.6), (17.8, 146.)] {
        lantern(b, land::on_ground(x, z), 0.4);
    }
    for (k, (x, z, r)) in [(-4.5, 193.5, 1.1), (6.5, 195., 0.9), (-9., 188.5, 0.8)].into_iter().enumerate() {
        rubble(b, land::on_ground(x, z), r, 300 + k as i32);
    }
    low_wall(b, vec2(-7.5, 196.5), vec2(-3., 198.), 63.95, 1., 12);
    fallen_pillar(b, vec3(5.6, 64., 197.6), 1.9, 0.5, 3, 15);
    b.item(Pickup::Medkit, vec3(-7.6, 64.5, 194.4));
    for (w, x, z) in [(Ware::Jar(0), -4.4, 134.4), (Ware::Jar(2), -7.4, 139.3), (Ware::Amphora(0), 4.5, 134.2), (Ware::Plant(0), 7.3, 139.2), (Ware::Amphora(1), 4.1, 196.), (Ware::Jar(1), 3.4, 196.8)] {
        b.breakable(w, land::on_ground(x, z), x, 1.);
    }
    // Grass and flowers around the collar, except on the path and the floors.
    let mut spots = vec![];
    for j in -34..=34 {
        for i in -34..=34 {
            let h = |s: i32| terrain::hash(i, j, 1700 + s);
            let p = vec2(0., 166.) + (vec2(i as f32, j as f32) + vec2(h(0), h(1)) * 0.8) * 1.06;
            let gap = p.distance(vec2(0., 166.));
            let far = gap > 30. && p.distance(vec2(0., 192.)) > 13. && p.distance(vec2(0., 137.)) > 12.;
            if gap < 22.1 || far || beside(p) < 1.5 + 0.5 * h(2) || p.distance(vec2(0., 131.)) < WIDE + 0.15 || land::inside(p) > -7. {
                continue;
            }
            let n = land::normal(p.x, p.y);
            if n.y > 0.75 {
                spots.push((land::on_ground(p.x, p.y) - Y * 0.02, n));
            }
            let seed = (i * 91 + j) as u32;
            if h(5) < 0.022 && beside(p) > 2.4 && p.distance(vec2(0., 192.)) > 5. {
                match (h(6) * 4.) as i32 {
                    0 => terrain::irises(b, land::on_ground(p.x, p.y), 0.5 + 0.3 * h(7), seed),
                    1 => terrain::broad_herb(b, land::on_ground(p.x, p.y), 0.6 + 0.4 * h(7), seed),
                    _ => terrain::fern(b, land::on_ground(p.x, p.y), 0.6 + 0.5 * h(7), seed),
                }
            }
        }
    }
    terrain::sow(b, &spots);
}

/// The wall around the precinct of the well, from cliff to cliff. It is higher than she can reach, and the hill leans on it from behind.
const PRECINCT: [(f32, f32); 15] =
    [(-20.6, 131.), (-25.5, 135.5), (-29., 145.), (-30.6, 156.), (-30.6, 170.), (-27.6, 182.), (-20.5, 193.5), (-11., 202.), (0., 205.), (11., 202.), (20.5, 193.5), (27.6, 182.), (30.6, 168.), (29.6, 146.), (24.6, 125.8)];
fn precinct(b: &mut Builder) {
    let n = PRECINCT.len() as i32;
    let knot = |k: i32| Vec2::from(PRECINCT[k.clamp(0, n - 1) as usize]);
    let line: Vec<Vec2> = (0..(n - 1) * 7)
        .map(|i| {
            let (k, t) = (i / 7, (i % 7) as f32 / 7.);
            let [p, q, r, s] = [k - 1, k, k + 1, k + 2].map(knot);
            0.5 * (2. * q + (r - p) * t + (2. * p - 5. * q + 4. * r - s) * t * t + (3. * q - p - 3. * r + s) * t * t * t)
        })
        .chain([knot(n - 1)])
        .collect();
    let last = line.len() - 1;
    // Inwards, and the height that she could start from there.
    let inward: Vec<Vec2> = (0..=last).map(|k| -(line[(k + 1).min(last)] - line[k.saturating_sub(1)]).normalize().perp()).collect();
    let soil = |k: usize| [0.8f32, 1.8, 3.].map(|r| { let p = line[k] + inward[k] * r; land::ground(p.x, p.y) }).into_iter().fold(f32::MIN, f32::max);
    let raw: Vec<f32> = (0..=last).map(soil).collect();
    let top: Vec<f32> = (0..=last).map(|k| (k.saturating_sub(3)..=(k + 3).min(last)).map(|j| raw[j]).fold(f32::MIN, f32::max) + 4.5).collect();
    // Half its thickness at a height, measured down from the top; the last one is its foot.
    let profile = [(0., 0.05), (0.42, 0.05), (0.66, -0.2), (0.7, -0.5), (0.5, -0.62), (0.5, -1.02), (0.56, -1.06), (0.7, -3.6), (0.84, -3.66), (0.9, -8.)];
    let mut hull = Buf::default();
    for side in [1., -1.] {
        for (r, pair) in profile.windows(2).enumerate() {
            let (mat, tint) = match r { 0..=3 => (Mat::Plaster, LIMEWASH * 0.92), 4 => (Mat::Plaster, TERRACOTTA), 7.. => (Mat::Stone, LIMEWASH * 0.84), _ => (Mat::Stone, LIMEWASH) };
            let at = |k: usize, (out, y): (f32, f32)| {
                let p = line[k] + inward[k] * (out * side);
                vec3(p.x, top[k] + y, p.y)
            };
            let mut far = 0.;
            for k in 0..last {
                let c = [at(k, pair[0]), at(k, pair[1]), at(k + 1, pair[1]), at(k + 1, pair[0])];
                let wide = line[k].distance(line[k + 1]);
                let mut nrm = (c[1] - c[0]).cross(c[3] - c[0]).normalize_or(Y);
                let out = vec3(inward[k].x, 0., inward[k].y) * side + Y * 0.4;
                let c = if nrm.dot(out) < 0. { nrm = -nrm; [c[3], c[2], c[1], c[0]] } else { c };
                // Along the wall and down from its edge.
                let uv = c.map(|p| {
                    let near = (vec2(p.x, p.z) - line[k]).length() < (vec2(p.x, p.z) - line[k + 1]).length();
                    [(if near { far } else { far + wide }) / 2.4, (top[k] - p.y) / 2.4]
                });
                let g = b.buf(mat, c[0]);
                g.tint = tint * (0.93 + 0.1 * terrain::hash(k as i32 / 2, r as i32, 77));
                g.quad(c, nrm, uv, [1.; 4]);
                g.tint = Vec3::ONE;
                hull.quad(c, nrm, [[0.; 2]; 4], [1.; 4]);
                far += wide;
            }
        }
    }
    b.mesh_hull(&hull, Surface::Stone);
    // A round tower stands at each end, half out of the cliff, so that nobody gets round it.
    for (k, dir) in [(0, -1.), (last, 1.)] {
        let along = (line[last.min(k + 1)] - line[k.saturating_sub(1)]).normalize() * dir;
        let p = line[k] + along * 1.1;
        let f = Frame3::at(vec3(p.x, top[k] + 0.9, p.y));
        let mut g = Buf { uv_scale: 2.4, tint: LIMEWASH * 0.95, ..Default::default() };
        g.lathe(f, &[(2.5, -16.), (2.3, -5.4), (2.05, -5.3), (1.9, -0.9), (2.15, -0.7), (2.2, -0.2), (1.8, 0.), (1.1, 0.7), (0.35, 1.1), (0., 1.15)], 30, false);
        b.mesh_hull(&g, Surface::Stone);
        b.buf(Mat::Stone, f.at).append(&g, Mat4::IDENTITY);
        let g = b.buf(Mat::Plaster, f.at);
        g.tint = TERRACOTTA;
        g.lathe(f, &[(1.95, -1.75), (2.02, -1.7), (2., -1.15), (1.93, -1.1)], 30, false);
        g.tint = Vec3::ONE;
    }
    // Ivy over its edge, and green along its foot.
    for k in (3..last - 6).step_by(5) {
        let h = |s: i32| terrain::hash(k as i32, s, 611);
        let at = |k: usize, out: f32, y: f32| { let p = line[k] + inward[k] * out; vec3(p.x, y, p.y) };
        if h(0) < 0.62 {
            lianas(b, at(k, 0.74, top[k] - 0.15), at(k + 2, 0.74, top[k + 2] - 0.15), 1.6 + 2. * h(1), 400 + k as i32);
        }
        if h(2) < 0.7 {
            let spot = at(k + 1, 1.3, 0.);
            terrain::fern(b, land::on_ground(spot.x, spot.z), 0.6 + 0.5 * h(3), 700 + k as u32);
        }
    }
    for (k, sign) in [(18, Motif::Jaguar), (36, Motif::Spiral), (62, Motif::Hand), (78, Motif::Leaf)] {
        let p = line[k] + inward[k] * 0.62;
        panel(b, vec3(p.x, top[k] - 2.35, p.y), dir_yaw(vec3(inward[k].x, 0., inward[k].y)), vec2(1.15, 1.1), sign, TURQUOISE);
    }
}

/// A round floor on a foot that grows out of the cliff. Low kerb towards the city, so that nothing is in the way of the view.
fn terrace(b: &mut Builder) {
    let c = vec2(TERRACE.x, TERRACE.z);
    pave(b, &Plan::disc(c, WIDE - 0.5), 64., &Paving { sign: Motif::Leaf, ..Paving::new(Style::Radial, 0.12, Rim::Cut, 91) });
    let f = Frame3::at(TERRACE);
    let mut g = Buf { uv_scale: 2.4, ..Default::default() };
    g.lathe(f, &[(0., -5.9), (WIDE - 3.9, -5.3), (WIDE - 3., -4.4), (WIDE - 2.2, -3.1), (WIDE - 1.1, -2.1), (WIDE - 0.45, -1.3), (WIDE - 0.25, -0.62), (WIDE + 0.1, -0.5), (WIDE + 0.1, -0.1), (WIDE, 0.), (WIDE - 0.5, 0.), (WIDE - 0.5, -0.03)], 56, false);
    b.buf(Mat::Plaster, TERRACE).append(&g, Mat4::IDENTITY);
    let mut hull = Buf::default();
    hull.lathe(f, &[(0., -5.9), (WIDE - 1.1, -2.1), (WIDE + 0.1, -0.5), (WIDE + 0.1, -0.1), (WIDE, 0.), (0., 0.)], 40, false);
    b.mesh_hull(&hull, Surface::Stone);
    b.buf(Mat::Gold, TERRACE).lathe(f, &[(WIDE - 0.44, 0.), (WIDE - 0.44, 0.03), (WIDE - 0.56, 0.03), (WIDE - 0.56, 0.)], 56, false);
    // Headings from the middle: half a turn looks at the city.
    let at = |a: f32| TERRACE + yaw_dir(PI + a) * (WIDE - 0.24);
    let mut kerb = Buf { uv_scale: 2., tint: LIMEWASH, ..Default::default() };
    for k in -5..=5 {
        let (p, q) = (at((k as f32 - 0.47) * 0.16), at((k as f32 + 0.47) * 0.16));
        let m = (p + q) * 0.5;
        kerb.bevel_box(Frame3::yaw(m + Y * 0.23, dir_yaw(m - TERRACE)), vec3(p.distance(q) * 0.5, 0.25, 0.2), 0.05);
    }
    b.mesh_hull(&kerb, Surface::Stone);
    b.buf(Mat::Stone, TERRACE).append(&kerb, Mat4::IDENTITY);
    for s in [-1., 1.] {
        for k in 0..2 {
            balustrade(b, at(s * (0.92 + k as f32 * 0.52)), at(s * (1.44 + k as f32 * 0.52)), 7 + k + s as i32);
        }
    }
}

/// The stone flower that holds the seal: two rings of petals around a heart of gold, on a foot as high as her waist.
fn lotus(b: &mut Builder, at: Vec3) {
    let f = Frame3::at(at);
    let mut g = Buf { tint: LIMEWASH, uv_scale: 3., ..Default::default() };
    g.lathe(f, &[(0.72, -0.1), (0.72, 0.08), (0.62, 0.16), (0.56, 0.18), (0.36, 0.26), (0.3, 0.36), (0.4, 0.5), (0.54, 0.58), (0.5, 0.64), (0., 0.64)], 32, false);
    b.mesh_hull(&g, Surface::Stone);
    b.buf(Mat::Plaster, at).append(&g, Mat4::IDENTITY);
    for (n, out, up, wide, turn, tint) in [(8, 0.86, 0.3, 0.3, 0., vec3(0.95, 0.56, 0.5)), (8, 0.62, 0.5, 0.25, 0.5, vec3(1., 0.78, 0.68)), (6, 0.36, 0.5, 0.17, 0.25, LIMEWASH)] {
        for k in 0..n {
            let a = (k as f32 + turn) * TAU / n as f32;
            let (d, s) = (yaw_dir(a), yaw_dir(a + PI * 0.5));
            // A bowl that ends in a tip, seen from both sides.
            let petal = |u: f32, v: f32| {
                let side = (u - 0.5) * 2.;
                let w = wide * (v * PI * 0.86 + 0.28).sin().max(0.) * (1. - v.powi(5));
                at + Y * (0.6 + up * v * v * (1.6 - 0.6 * v) + side * side * 0.1 * (1. - v)) + d * (0.16 + out * v - side * side * 0.05) + s * side * w
            };
            let g = b.buf(Mat::Plaster, at);
            g.tint = tint;
            g.surface(4, 6, petal);
            g.surface(4, 6, |u, v| petal(1. - u, v) - Y * 0.025);
        }
    }
    b.buf(Mat::Plaster, at).tint = Vec3::ONE;
    b.buf(Mat::Gold, at).lathe(Frame3::at(at + Y * 0.6), &[(0.24, 0.), (0.27, 0.06), (0.22, 0.12), (0.17, 0.1), (0., 0.08)], 20, false);
}

/// Her way to the flower, for the survey of the route.
pub(super) fn way(b: &mut Builder) {
    for p in PATH {
        b.go(Move::Walk, *p);
    }
    b.go(Move::Walk, FLOWER + Z * 0.6);
}

/// Late light over the city, once the water has come back.
pub(super) fn evening(env: &mut Environment) {
    env.sky_top = vec3(0.2, 0.3, 0.58);
    env.sky_horizon = vec3(1.05, 0.68, 0.42);
    env.sun_dir = vec3(0.62, -0.42, 0.3);
    env.sun_color = vec3(1.25, 0.74, 0.4);
    env.ambient = vec3(0.5, 0.48, 0.58);
    env.fog_color = vec3(0.86, 0.6, 0.46);
    env.fog_density *= 1.1;
}
