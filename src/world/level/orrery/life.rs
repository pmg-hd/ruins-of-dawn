//! Traces of the pilgrims: jars for the spring water, wishes on paper, chimes for the winds, and flags on the rose.
use super::*;
use crate::world::level::{
    cloth::{Dye, INDIGO, MADDER, SAFFRON, UNDYED, VERDIGRIS},
    wares::Ware,
};

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    way_in(b);
    for (at, d, w) in [(A + vec3(6., 4., 28.), Z, 5.6), (B + vec3(23., -3., 0.), X, 6.), (vec3(65.4, 54., 104.3), X, 5.4)] {
        wishes(b, at, d, w);
    }
    for (n, p) in [A, J, B, K, C, L, D, M, E, N, F, O, G, H].into_iter().enumerate() {
        court(b, p, n as i32);
    }
    rose(b);
}

/// Cord with paper strips below an arch of `garden::arch`, and chimes from its keystone.
fn wishes(b: &mut Builder, at: Vec3, d: Vec3, w: f32) {
    let side = Y.cross(d);
    let (from, to) = (at - side * (w * 0.5) + Y * 4.1, at + side * (w * 0.5) + Y * 4.1);
    b.prayer_strips(from + d * 0.3, to + d * 0.3, 0.34, at.x as i32);
    b.chimes(at + Y * (4.2 + w * 0.5 - 0.05), 0.75);
}

/// Post like a shepherd's crook with chimes, or with a bell to be struck.
fn crook(b: &mut Builder, foot: Vec3, d: Vec3, bell: bool) {
    let head = foot + Y * 2.9;
    let g = b.buf(Mat::Wood, foot);
    let bow: Vec<Vec3> = (0..=14).map(|k| {
        let a = PI * k as f32 / 14.;
        head + d * (0.36 * (1. - a.cos())) + Y * (0.34 * a.sin())
    }).collect();
    g.tube(&[foot - Y * 0.4, foot + Y * 1.4, head], 0.066, 0.052, 9);
    g.tube(&bow, 0.052, 0.024, 9);
    b.hull(foot - vec3(0.038, 0.3, 0.038), foot + vec3(0.038, 2.9, 0.038), Surface::Wood);
    if bell {
        b.swing(Ware::Bell, head + d * 0.72 + Y * 0.02, 0.35, 0., 1.);
    } else {
        b.chimes(head + d * 0.72 + Y * 0.02, 0.3);
    }
}

fn way_in(b: &mut Builder) {
    // Inside of the tunnel, where the wind hardly reaches.
    b.shelter = 0.85;
    for (x, z, w) in [(-54.0, -151.4, Ware::Jar(0)), (-50.1, -144.6, Ware::Amphora(0)), (-50.0, -143.7, Ware::Jar(2)), (-53.95, -140.2, Ware::Jar(1)), (-50.0, -130.6, Ware::Plant(0))] {
        b.breakable(w, vec3(x, 12., z), x + z, 1.);
    }
    for (x, z, w) in [(-50.1, -147.3, Ware::Bucket(0)), (-54.0, -148.9, Ware::Stool(1)), (-50.15, -129.7, Ware::Calabash), (-53.9, -141.2, Ware::Pan)] {
        b.loose(w, vec3(x, 12., z), x - z, 1.);
    }
    b.bead_curtain(vec3(-52., 14.5, -136.35), Z, 2.84, 2.1, 9);
    b.shelter = 0.;
    // A cord of wishes between the two first pillars.
    b.prayer_strips(vec3(-56.8, 14.55, -113.), vec3(-47.2, 14.55, -113.), 0.5, 5);
    crook(b, vec3(-54.6, 12.05, -104.6), X, false);
    crook(b, vec3(-49.6, 12., -117.2), X, true);
    b.litter(vec3(-52., 12.05, -119.6), 1.8, 2, 4, 71);
    for (x, z, w) in [(-58.4, -109.6, Ware::Jar(3)), (-58.9, -102.6, Ware::Amphora(1)), (-54.5, -98.3, Ware::Jar(0)), (-54.6, -97.5, Ware::Urn(0))] {
        let y = if z > -99. { 12.02 } else { 12.05 };
        b.breakable(w, vec3(x, y, z), x + z, 1.);
    }
}

/// A heap or two near the rim of each court, wherever nothing else needs the place, and dry leaves.
fn court(b: &mut Builder, p: Vec3, n: i32) {
    const HEAPS: [[Ware; 3]; 5] = [
        [Ware::Amphora(0), Ware::Jar(0), Ware::Jar(2)],
        [Ware::Jar(1), Ware::Jar(3), Ware::Basket(1)],
        [Ware::Crate(0), Ware::Jar(2), Ware::Urn(1)],
        [Ware::Amphora(1), Ware::Plant(1), Ware::Jar(1)],
        [Ware::Barrel(0), Ware::Crate(1), Ware::Basket(2)],
    ];
    // What they worked with, and it still moves.
    const TOOLS: [[Ware; 3]; 5] = [
        [Ware::Stool(0), Ware::Calabash, Ware::Bucket(0)],
        [Ware::Cog(0), Ware::Box(1), Ware::Cog(1)],
        [Ware::Chair(0), Ware::Box(0), Ware::Pan],
        [Ware::Bucket(1), Ware::Bucket(0), Ware::Ball(2)],
        [Ware::Sack(0), Ware::Sack(1), Ware::Calabash],
    ];
    let taken = verge::Taken::of(b, p);
    let mut left = 3;
    for k in 0..16 {
        let a = ((k * 5 + n * 3) % 16) as f32 / 16. * TAU + 0.2;
        let d = yaw_dir(a);
        let at = p + d * 9.7;
        // The leap over the prisms ends at this rim, and no marked way tells.
        let landing = at.distance(N - X * 10.) < 6.;
        if left == 0 || landing || !taken.free(at, 0.95, 3.1) {
            continue;
        }
        let side = Y.cross(d);
        let tools = [at, at + side * 0.7 - d * 0.1, at + side * 0.25 - d * 0.75];
        if left == 1 && !tools.iter().all(|q| taken.bare(*q)) {
            continue;
        }
        left -= 1;
        if left == 0 {
            for (i, w) in TOOLS[(n % 5) as usize].into_iter().enumerate() {
                let q = tools[i];
                let yaw = a + PI + i as f32 * 1.3;
                if matches!(w, Ware::Cog(_)) { b.lay(w, q, yaw, 1.) } else { b.loose(w, q, yaw, 1.) };
            }
            continue;
        }
        for (i, w) in HEAPS[((n * 2 + left - 1) % 5) as usize].into_iter().enumerate() {
            let q = at + [Vec3::ZERO, side * 0.82 + d * 0.1, side * 0.35 - d * 0.72][i];
            b.breakable(w, q, a + i as f32 * 1.7, 0.94 + 0.12 * terrain::hash(n, k, i as i32));
        }
    }
    let d = yaw_dir(n as f32 * 1.9);
    b.litter(p + d * 5. + Y * 0.02, 2.6, if n % 3 == 0 { 2 } else { 0 }, 5, 80 + n);
}

/// The eight pillars of the winds carry flags and garlands, and jars stand between them: cover that does not last.
fn rose(b: &mut Builder) {
    let p = storm::ROSE;
    let pillar = |k: i32| p + yaw_dir((k as f32 + 0.5) * PI * 0.25) * 11.6;
    for k in 0..8 {
        let (a, c) = (pillar(k), pillar(k + 1));
        b.bunting(a + Y * 5.2, c + Y * 5.2, 0.7, k * 3 + 1);
        let dye = [Dye::Sun(MADDER, SAFFRON), Dye::Bands(INDIGO, UNDYED), Dye::Sun(VERDIGRIS, UNDYED), Dye::Bands(SAFFRON, MADDER)][k as usize % 4];
        let top = a + Y * 7.6;
        let g = b.buf(Mat::Wood, a);
        g.tube(&[a + Y * 5.3, top + Y * 0.1], 0.05, 0.035, 8);
        b.flag(top, vec2(1.5, 0.8), dye);
    }
    for (k, w) in [(0, Ware::Amphora(0)), (1, Ware::Amphora(1)), (3, Ware::Amphora(0)), (5, Ware::Amphora(1)), (6, Ware::Amphora(0)), (7, Ware::Amphora(1))] {
        let d = yaw_dir(k as f32 * PI * 0.25);
        let side = Y.cross(d);
        let at = p + d * 10.9;
        b.breakable(w, at, k as f32, 1.);
        b.breakable(Ware::Jar(k), at + side * 0.85 + d * 0.15, k as f32 * 2., 1.);
        // Gear of those who came here before her.
        b.loose(Ware::Helmet(k), at - side * 0.85, k as f32, 1.);
        if k % 2 == 0 {
            b.lay(Ware::Shield(k), at - side * 1.1 + d * 0.75, k as f32 * 2.3, 1.);
        }
    }
}
