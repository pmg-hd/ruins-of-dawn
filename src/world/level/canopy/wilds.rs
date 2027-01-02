//! What lies between the old waterworks: the cave she comes in by, broken
//! walls that somebody still guards, a roof with a fire where she can dry
//! herself, three gates that no handle opens, and the nest in the crown.
use super::path::{bank, stack};
use super::valley::{NEST, dress, height, reeds, stand};
use super::*;
use crate::world::marks::{How, Mark};

/// The painted bird over the inner mouth of the cave.
const BIRD: Vec3 = vec3(0., 12.35, -169.2);
const CORD: Vec3 = vec3(-93.6, 33.4, 183.2);
const HOOK: Vec3 = vec3(-5.2, 43.7, 261.5);
pub(super) const ZONES: [u32; 3] = [256, 257, 258];

/// Stands on the ground at a place.
fn on(x: f32, z: f32) -> Vec3 {
    stand(vec2(x, z))
}

pub(super) fn build(b: &mut Builder) {
    cave(b);
    gates(b);
    shelters(b);
    great_fig(b);
}
/// Comes after everything else: saved games know people and supplies by
/// their place in the list.
pub(super) fn people(b: &mut Builder) {
    guards(b);
    nest(b);
    dress(b);
    reeds(b);
    for (c, half, seed) in [(F, 10.45, 31), (O, 10.45, 57), (H, 10.45, 83)] {
        reclaim(b, c, half, seed);
    }
    // Under the eaves of the high wood, before its two keepers.
    b.item(Pickup::Medkit, on(-10.5, 241.5) + Y * 0.55);
}

/// The wood takes a floor back from its edges: soil and moss in the corners
/// and along the rim, ferns on them, roots across the boards. Only for the eye.
fn reclaim(b: &mut Builder, c: Vec3, half: f32, seed: i32) {
    let busy: Vec<Vec3> = b.level.usables.iter().map(|u| u.pos).filter(|p| p.distance(c) < 18.).collect();
    for k in 0..26 {
        let h = |s| terrain::hash(k, s, seed);
        let corner = k < 4;
        let (q, r) = if corner {
            (vec3(if k % 2 == 0 { 1. } else { -1. }, 0., if k < 2 { 1. } else { -1. }) * half * 0.93, 3.1 + h(1))
        } else {
            let s = (h(2) * 2. - 1.) * half * 0.9;
            let rim = half * (0.99 - 0.06 * h(3));
            ([vec3(rim, 0., s), vec3(-rim, 0., s), vec3(s, 0., rim), vec3(s, 0., -rim)][k as usize % 4], 0.8 + 1.1 * h(1))
        };
        if busy.iter().any(|p| (*p - c - q).with_y(0.).length() < r + 0.7) {
            continue;
        }
        let soil = b.buf(Mat::Ground, c + q);
        // No two patches end in the same plane.
        let rim = half - 0.03 * (k / 4) as f32;
        let keep = |p: Vec3| p.clamp(vec3(-rim, p.y, -rim), vec3(rim, p.y, rim));
        let ids: Vec<Vec<u32>> = [(0., 0.085), (0.5, 0.075), (0.82, 0.05), (1., -0.012)].iter().enumerate().map(|(j, (f, y))| {
            (0..14).map(|i| {
                let a = i as f32 * TAU / 14.;
                let wide = r * f * (0.78 + 0.44 * terrain::hash(i, k * 9 + 5, seed));
                let p = c + keep(q + vec3(a.cos(), 0., a.sin()) * wide) + Y * *y;
                let dye = vec3(0.3, 0.4, 0.19).lerp(vec3(0.42, 0.56, 0.24), 1. - j as f32 / 3. + 0.2 * h(i + 20));
                soil.vert(p, Y, [p.x / 9., p.z / 9.], dye, 0.)
            }).collect()
        }).collect();
        for w in ids.windows(2) {
            for i in 0..14 {
                let n = (i + 1) % 14;
                soil.tri(w[0][i], w[1][n], w[1][i]);
                soil.tri(w[0][i], w[0][n], w[1][n]);
            }
        }
        for i in 0..if corner { 7 } else { 2 } {
            let a = h(i + 40) * TAU;
            let p = c + keep(q + vec3(a.cos(), 0., a.sin()) * r * (0.15 + 0.6 * h(i + 50))) + Y * 0.04;
            let (big, s) = (0.45 + 0.5 * h(i + 60), (seed * 100 + k * 8 + i) as u32);
            match i % 3 {
                0 | 1 if corner || h(8) < 0.6 => terrain::fern(b, p, big, s),
                _ => terrain::broad_herb(b, p, big * 0.9, s),
            }
        }
    }
    // Roots come in over the rim and lose themselves between the boards.
    for k in 0..7 {
        let h = |s| terrain::hash(k, s, seed + 7);
        let out = [X, Z, -X, -Z][k as usize % 4];
        let side = Y.cross(out);
        let from = c + out * (half + 0.1) + side * (h(1) * 2. - 1.) * half * 0.85;
        let long = 2.5 + 3.5 * h(2);
        let line: Vec<_> = (0..=7).map(|i| {
            let f = i as f32 / 7.;
            from - out * long * f + side * ((f * 5. + h(3) * 6.).sin() * 0.5) + Y * (0.05 - 0.09 * f * f - if i == 0 { 0.5 } else { 0. })
        }).collect();
        let g = b.buf(Mat::Wood, from);
        g.tint = BARK;
        g.tube(&line, 0.17, 0.05, 8);
        g.tint = Vec3::ONE;
    }
    for k in 0..8 {
        let h = |s| terrain::hash(k, s, seed + 9);
        let out = [X, Z, -X, -Z][k as usize % 4];
        let side = Y.cross(out);
        let mid = c + out * (half + 0.08) + side * (h(1) * 2. - 1.) * half * 0.75 - Y * 0.1;
        terrain::curtain(b, mid - side * 1.7, mid + side * 1.7, out, 1.4 + 1.6 * h(2), k % 3 == 0, (seed * 50 + k) as u32);
    }
}

fn cave(b: &mut Builder) {
    // The roof hangs in lumps. A plain lid above them keeps the light out.
    b.solid_at(Mat::Rock, Frame3::at(vec3(0., 17., -176.)), vec3(8., 1.2, 16.6));
    for k in 0..30 {
        let h = |s| terrain::hash(k, s, 611);
        let q = vec3((k % 3) as f32 * 3.6 - 3.6 + h(1) - 0.5, 15.5 + h(2) * 0.7 + 0.9 * ((k % 3) as f32 - 1.).abs() * -0.8, -191. + (k / 3) as f32 * 3.3);
        terrain::rock(b, q, vec3(2.7, 1.7 + h(3) * 0.6, 2.5), 620 + k);
    }
    // The way she came is under that heap now.
    for (k, (x, y, z, r)) in [(-2.3, 10., -188.6, 2.2), (2.2, 10.2, -188.9, 2.4), (0., 11.4, -190., 2.9), (-0.6, 9.5, -186.4, 1.1), (1.9, 9.4, -185.6, 0.8), (-3., 13.6, -189.4, 2.2), (3., 13.8, -189.8, 2.2)].into_iter().enumerate() {
        terrain::rock(b, vec3(x, y, z), vec3(r, r * 0.92, r * 0.95), 660 + k as i32);
    }
    b.level.shafts.push((vec3(-0.4, 16., -185.2), vec3(0.9, 9., -182.6), 0.9));
    b.level.lamps.push(PointLight { pos: vec3(0.2, 12.6, -184.), color: vec3(1.5, 1.6, 1.4), radius: 11. });
    // Her camp of the night: what is left of a fire under dry rock.
    b.brazier(on(2.5, -180.6), 0.7);
    for (k, (x, z)) in [(-2.9, -177.), (2.9, -173.4), (-2.7, -170.6), (2.6, -165.), (-2.8, -163.4)].into_iter().enumerate() {
        let at = on(x, z);
        for i in 0..4 {
            let a = i as f32 * 1.7 + k as f32;
            let q = at + vec3(a.cos(), 0., a.sin()) * 0.34;
            let h = 0.22 + 0.17 * i as f32;
            b.buf(Mat::Plaster, q).tube(&[q - Y * 0.1, q + Y * h], 0.045, 0.03, 6);
            b.buf(Mat::Glow, q).lathe(Frame3::at(q + Y * h), &[(0.21, -0.05), (0.19, 0.03), (0.1, 0.1), (0., 0.12)], 11, false);
        }
        b.level.lamps.push(PointLight { pos: at + Y * 0.9, color: vec3(0.26, 1.1, 0.94), radius: 7. });
        terrain::fern(b, at + vec3(0.5 * x.signum(), 0., 1.1), 0.7, 680 + k as u32);
    }
    // Roots that shrink from light have grown over the mouth.
    let z = -168.6;
    for s in [-1., 1.] {
        b.solid_at(Mat::StoneDeep, Frame3::at(vec3(s * 3.9, 12., z)), vec3(2.3, 5., 0.7));
    }
    b.solid_at(Mat::StoneDeep, Frame3::at(vec3(0., 14.3, z)), vec3(1.7, 2.9, 0.68));
    rootwork(b, vec3(0., 9., z), X, 1.62, 2.5, -Y * 3.1, RainLamp);
    for s in [-1., 1.] {
        let wing: Vec<_> = (0..=8).map(|k| { let t = k as f32 / 8.; BIRD + vec3(s * (0.1 + t * 1.15), 0.42 * (t * PI).sin() - t * 0.2, 0.26) }).collect();
        b.buf(Mat::Gold, BIRD).tube(&wing, 0.09, 0.02, 6);
        b.buf(Mat::Gold, BIRD).tube(&[BIRD + vec3(0., -0.1, 0.26), BIRD + vec3(s * 0.3, -0.62, 0.26)], 0.07, 0.02, 6);
    }
    b.buf(Mat::Gold, BIRD).tube(&[BIRD + vec3(0., -0.3, 0.26), BIRD + vec3(0., 0.4, 0.26)], 0.12, 0.06, 8);
    b.level.marks.push(Mark { pos: BIRD, radius: 0.62, how: How::Lamp, needs: None, sets: RainLamp, facing: -Z });
    // Daylight through the fall.
    let lip = vec3(0., 15.9, -158.6);
    terrain::waterfall(b, lip, Z, 2.5, 9.5, 1.7);
    for s in [-1., 1.] {
        terrain::rock(b, lip + vec3(s * 4.4, -1.2, -0.6), vec3(2.3, 3.2, 1.9), 670 + s as i32);
        terrain::waterfall(b, lip + vec3(s * 6.4, 0.9, 1.6), Z, 0.9, 10.3, 1.9);
        terrain::curtain(b, lip + vec3(s * 2.5, 0.3, 0.3), lip + vec3(s * 6., 0.9, 0.5), Z, 3.6, true, 673 + s as u32);
    }
    terrain::rock(b, lip + vec3(0., 0.6, -1.4), vec3(4.6, 1.5, 1.7), 677);
}

/// A grille of living roots between two posts. `side` runs along it.
fn rootwork(b: &mut Builder, foot: Vec3, side: Vec3, half: f32, h: f32, travel: Vec3, key: Flag) {
    let mut m = Model::new();
    let wood = buf(&mut m, Mat::Wood);
    let n = (half / 0.27).round() as i32;
    for i in -n..=n {
        let r = |k| terrain::hash(i, k, key as i32);
        wood.tint = BARK * (0.8 + 0.5 * r(1));
        let x = side * (i as f32 * half / n as f32 * 0.94);
        let bend = side * (r(2) - 0.5) * 0.5;
        wood.tube(&[x - Y * h * 0.5, x + bend - Y * h * 0.15, x - bend + Y * h * 0.2, x + bend * 0.5 + Y * h * 0.5], 0.13, 0.08, 7);
    }
    for k in 0..4 {
        let y = Y * h * (k as f32 * 0.24 - 0.36);
        wood.tube(&[y - side * half, y + Y * 0.3, y + side * half - Y * 0.15], 0.08, 0.1, 6);
    }
    heights::moving(b, m, foot + Y * h * 0.5, vec3(half, h * 0.5, 0.16), Quat::from_rotation_arc(X, side), travel, key);
}

/// An old wall across the trail with one opening.
fn wall(b: &mut Builder, c: Vec3, side: Vec3, reach: f32, key: Flag) {
    let out = side.cross(Y);
    let rot = Quat::from_rotation_arc(X, side);
    for s in [-1., 1.] {
        let mut x = 1.9;
        let mut k = 0;
        while x < reach {
            let r = |j| terrain::hash(k, j, (c.z + s * 9.) as i32);
            let w = 1.3 + r(1) * 0.8;
            // The seed basket passes just above the one in the ferns.
            let h = if key == FernWon { 5.1 } else { 6.2 } + r(2) * 1.2;
            let at = c + side * s * (x + w) + Y * (h * 0.5 - 1.4);
            b.solid_at(if r(4) < 0.3 { Mat::Stone } else { Mat::StoneDeep }, Frame3 { at, rot }, vec3(w + 0.02, h * 0.5 + 1.4, 0.67 + 0.13 * (k % 2) as f32 + 0.05 * r(3)));
            if k % 2 == 0 {
                let e = c + side * s * (x + w) + Y * (h - 0.1);
                for o in [-1., 1.] {
                    let n = out * o;
                    terrain::curtain(b, e - side * w + n * 0.86, e + side * w + n * 0.86, n, 3.4, k == 0, (900. + c.z + k as f32 * 3. + o) as u32);
                }
            }
            x += 2. * w;
            k += 1;
        }
    }
    b.solid_at(Mat::StoneDeep, Frame3 { at: c + Y * 4.9, rot }, vec3(2.3, 1.3, 0.78));
    rootwork(b, c, side, 1.86, 3.65, -Y * 4.2, key);
}

fn gates(b: &mut Builder) {
    // A counterweight on a cord, far above the reach of any hand.
    let c = vec3(-96., height(vec2(-96., 184.)) - 0.1, 184.);
    wall(b, c, X, 13., RainCord);
    b.buf(Mat::Wood, CORD).tube(&[c + Y * 6.3 + X * 1.4, CORD + Y * 1.9 + X * 0.2], 0.12, 0.1, 7);
    b.buf(Mat::Wood, CORD).tube(&[CORD + Y * 1.8, CORD + Y * 0.3], 0.03, 0.03, 5);
    // A stone the size of a head in a net of cord.
    b.buf(Mat::Gold, CORD).lathe(Frame3::at(CORD), &[(0., -0.36), (0.22, -0.28), (0.33, 0.), (0.22, 0.26), (0.06, 0.36)], 9, false);
    b.level.marks.push(Mark { pos: CORD, radius: 0.34, how: How::Shot, needs: None, sets: RainCord, facing: Vec3::ZERO });
    // The same wall again in the high wood, with a ring nobody could reach.
    let c = vec3(-4.4, height(vec2(-4.4, 262.4)) - 0.1, 262.4);
    wall(b, c, X, 11.6, RainHook);
    b.buf(Mat::Wood, HOOK).tube(&[c + Y * 6.2 - X * 0.8, HOOK - Y * 0.4], 0.04, 0.04, 6);
    let ring: Vec<_> = (0..=14).map(|k| { let a = k as f32 * TAU / 14.; HOOK + vec3(a.cos(), a.sin(), 0.) * 0.42 }).collect();
    b.buf(Mat::Gold, HOOK).tube(&ring, 0.07, 0.07, 7);
    b.buf(Mat::Wood, HOOK).tube(&[HOOK + Y * 0.4, HOOK + vec3(0.3, 2.2, 0.9), c + vec3(3., 5.4, 0.4)], 0.13, 0.2, 7);
    b.level.marks.push(Mark { pos: HOOK, radius: 0.5, how: How::Hook, needs: None, sets: RainHook, facing: Vec3::ZERO });
    // The ferns keep the way to the fig shut while their wood is disturbed.
    wall(b, vec3(28.2, 23.9, 186.2), vec3(0.78, 0., 0.62).normalize(), 9.6, FernWon);
    wall(b, vec3(92., 47.05, 187.), X, 7.6, MantisFallen);
}

/// A roof of leaves over four posts, and a fire below it.
fn shelter(b: &mut Builder, c: Vec3, side: Vec3, dye: Vec3) {
    let out = side.cross(Y);
    for (s, o) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = c + side * s * 2.6 + out * o * 2.1;
        trunk(b, &[q - Y * 1.4, q + Y * 1.6 - out * o * 0.12, q + Y * 3.1], 0.24, 0.16, BARK);
    }
    let eaves = c + Y * 3.2;
    b.solid_at(Mat::Wood, Frame3::at(eaves), side.abs() * 3. + out.abs() * 2.5 + Y * 0.09);
    weave::roof(b, c + Y * 5.1, side, 3.7, 3.3, dye);
    b.brazier(vec3(c.x, height(vec2(c.x, c.z)), c.z), 0.8);
    for s in [-1., 1.] {
        let q = c + side * s * 1.9 - out * 1.2;
        let q = on(q.x, q.z);
        trunk(b, &[q - out * 0.7 + Y * 0.22, q + out * 0.9 + Y * 0.24], 0.3, 0.27, BARK);
    }
}
fn shelters(b: &mut Builder) {
    shelter(b, on(88.4, 7.4), Z, vec3(0.44, 0.63, 0.24));
    shelter(b, on(-105.4, 148.), Z, vec3(0.63, 0.5, 0.2));
    shelter(b, on(-11.6, 243.), Z, vec3(0.5, 0.33, 0.52));
}

/// What is left of a wall, grown over and with a fallen block beside it.
fn cover(b: &mut Builder, x: f32, z: f32, yaw: f32, tall: bool) {
    let seed = (x * 7. + z * 3.) as i32;
    let d = Quat::from_rotation_y(yaw) * X;
    let at = on(x, z);
    if seed % 3 == 0 {
        b.rock_cover(at, yaw, 3.6, tall, seed);
    } else {
        b.ruined_cover(Mat::StoneDeep, at, yaw, 3.6, tall, seed);
        let top = at + Y * if tall { 2.28 } else { 1.06 };
        for (s, k) in [(-1., 0), (1., 1)] {
            let n = d.cross(Y) * s;
            let (u, v) = (top + d * (-1.5 + 1.1 * k as f32) + n * 0.42, top + d * (0.3 + 1.1 * k as f32) + n * 0.42);
            terrain::curtain(b, u, v, n, if tall { 1.5 } else { 0.7 }, seed % 2 == 0, (seed + k + 4000) as u32);
        }
    }
    let q = d * 2.5;
    let stone = terrain::boulder(on(x + q.x, z + q.z), vec3(0.46, 0.3, 0.42), seed);
    b.buf(Mat::Rock, at).append(&stone, Mat4::IDENTITY);
    terrain::fern(b, on(x - q.x, z - q.z), 0.8, seed.unsigned_abs());
}
/// A trunk that fell across the clearing.
fn log(b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32) {
    let (a, c) = (on(x0, z0), on(x1, z1));
    trunk(b, &[a + Y * 0.42, a.lerp(c, 0.5) + Y * 0.46, c + Y * 0.4], 0.66, 0.5, BARK);
    for t in [0.2, 0.5, 0.8] {
        let q = a.lerp(c, t);
        terrain::fern(b, on(q.x, q.z + 0.8), 0.6, (x0 * 3. + t * 50. + 500.) as u32);
    }
}

/// On their rounds, and in sight from where she comes in.
fn watch(b: &mut Builder, zone: u32, list: &[(SpawnKind, f32, f32, f32, f32)]) {
    for (kind, x0, z0, x1, z1) in list {
        let a = on(*x0, *z0);
        b.sentry(*kind, a, zone, Watch::Round(a, on(*x1, *z1)));
    }
}
fn guards(b: &mut Builder) {
    use SpawnKind::{Archer, Brute, Sentinel, Stalker};
    // The end of the gully.
    for (x, z, yaw, tall) in [(-2.8, -50.5, 0.3, false), (4.6, -47., -0.5, true), (-7.5, -41., 0.2, false)] {
        cover(b, x, z, yaw, tall);
    }
    watch(b, 251, &[(Sentinel, -2., -42., -6., -45.), (Stalker, -10., -35., -5., -33.), (Archer, -9.6, -25., -13., -22.)]);
    b.trigger(Aabb::around(vec3(-4., 8., -38.), vec3(12., 6., 15.)), Action::Wake(251));
    // The fen: dry hummocks with a view over the water.
    watch(b, 252, &[(Sentinel, 52., 6., 60., 7.), (Archer, 72., 7., 74., 3.), (Stalker, 76., -6., 78., 2.)]);
    b.trigger(Aabb::around(vec3(62., 8., 0.), vec3(17., 6., 14.)), Action::Wake(252));
    // Past the quarry, on the way to the spring.
    for (x, z, yaw, tall) in [(97., 69., 0.1, false), (105., 72.6, 0.5, true), (99.4, 79.5, -0.3, false)] {
        cover(b, x, z, yaw, tall);
    }
    log(b, 106.4, 66., 110., 74.);
    watch(b, 253, &[(Sentinel, 100., 75.6, 106., 76.5), (Stalker, 95., 82., 100., 84.), (Archer, 108.4, 79., 105., 82.), (Archer, 93., 88.4, 98., 88.)]);
    b.trigger(Aabb::around(vec3(101., 9., 76.), vec3(13., 6., 13.)), Action::Wake(253));
    // The terraces over the mill: cover on both sides and a second watch
    // that lies in the open at the far wall until the first one calls.
    for (x, z, yaw, tall) in [
        (-99.5, 143.4, 0.1, false), (-92., 146., -0.4, true), (-103., 152.6, 0.25, false), (-95.6, 153.6, -0.1, false),
        (-88.6, 153., 0.9, true), (-99., 161.6, 0.1, true), (-106.6, 164., -0.5, false), (-102., 170.4, 0.2, false),
    ] {
        cover(b, x, z, yaw, tall);
    }
    log(b, -91., 158.6, -94.8, 161.4);
    let place = Aabb::around(vec3(-98., 25., 157.), vec3(15., 6., 14.));
    b.horde(
        place,
        &[
            (254, &[(Sentinel, on(-101., 155.6)), (Archer, on(-94.6, 156.8)), (Sentinel, on(-91.4, 149.8)), (Archer, on(-102.4, 163.))]),
            (255, &[(Brute, on(-101., 174.)), (Stalker, on(-106.6, 173.)), (Archer, on(-98.6, 177.4)), (Sentinel, on(-97.4, 171.8))]),
        ],
        None,
        ScreeWon,
    );
    // The fern clearing: three waves from three sides.
    for (x, z, yaw, tall) in [
        (54., 158., 1.2, false), (49.5, 167.6, 1.45, true), (43.6, 158.8, 0.3, false), (39.4, 167.4, 1.3, false),
        (45.6, 175., 0.1, true), (35., 174.6, 0.9, false), (52.6, 175.6, -0.5, false),
    ] {
        cover(b, x, z, yaw, tall);
    }
    log(b, 46., 163.6, 42.4, 170.8);
    stack(b, vec3(36.6, 27.1, 160.2), 1.7, 5.);
    let place = Aabb::around(vec3(43., 27., 168.), vec3(14., 6., 12.5));
    b.horde(
        place,
        &[
            (ZONES[0], &[(Sentinel, on(47., 163.)), (Sentinel, on(41., 172.6)), (Archer, on(40.6, 162.6)), (Stalker, on(36.4, 165.6))]),
            (ZONES[1], &[(Archer, on(33., 165.4)), (Stalker, on(37.4, 178.4)), (Sentinel, on(49.6, 179.)), (Archer, on(55., 171.4))]),
            (ZONES[2], &[(Brute, on(31.8, 180.6)), (Sentinel, on(32.4, 172.4)), (Archer, on(43.6, 180.4)), (Stalker, on(55.6, 165.)), (Sentinel, on(50.6, 172.))]),
        ],
        None,
        FernWon,
    );
    // Inside the roots.
    for (x, z, yaw, tall) in [(-5., 47., 0.3, false), (-9., 54., 0.8, true), (2., 63.6, -0.3, false)] {
        cover(b, x, z, yaw, tall);
    }
    watch(b, 259, &[(Sentinel, -8., 51., -3., 53.), (Archer, 4., 70., -1., 68.), (Stalker, 1., 78., 2., 73.)]);
    b.trigger(Aabb::around(vec3(-3., 24., 60.), vec3(14., 6., 22.)), Action::Wake(259));
    // The high wood, behind the quiet stretch.
    for (x, z, yaw, tall) in [(-9., 252., 0.2, false), (-2., 250., -0.4, true), (0., 268.6, 0.1, false)] {
        cover(b, x, z, yaw, tall);
    }
    watch(b, 260, &[(Brute, -4., 256., -9., 257.), (Archer, 1.6, 258., -1., 259.4)]);
    b.trigger(Aabb::around(vec3(-5., 38., 254.), vec3(11., 6., 8.)), Action::Wake(260));
    // The ridge between the organ and the nest.
    for (x, z, yaw, tall) in [(53., 250., 0.6, false), (62., 245.6, 0.9, true), (60., 236.4, 0.4, false), (71., 234., 0.8, false), (77., 224.6, 1., true)] {
        cover(b, x, z, yaw, tall);
    }
    log(b, 64.6, 237., 68.4, 230.6);
    watch(b, 261, &[(Sentinel, 58., 242., 64., 241.), (Sentinel, 71., 238., 73., 234.6), (Archer, 74., 229., 78., 230.), (Archer, 80., 221., 76., 219.), (Sentinel, 72.6, 224., 75.6, 228.)]);
    b.trigger(Aabb::around(vec3(68., 49., 236.), vec3(16., 6., 15.)), Action::Wake(261));
    for (x, z) in [(-12., 139.6), (-104.6, 158.), (57., 157.6), (38.4, 155.8), (-12.4, 57.), (-13.4, 247.6), (54.4, 240.)] {
        if height(vec2(x, z)) > 20. {
            b.item(Pickup::Medkit, on(x, z) + Y * 0.55);
        }
    }
}

/// The tree that gives the place its name for everybody who never saw the
/// mill: one stem as thick as a house and a crown over half the valley.
fn great_fig(b: &mut Builder) {
    let at = vec3(-23., 0., 226.);
    trunk(b, &[at + Y * 14., at + Y * 30. + X, at + vec3(2., 46., -3.), at + vec3(5., 66., -5.)], 8.2, 4.1, BARK);
    for k in 0..11 {
        let a = k as f32 * TAU / 11. + 0.2;
        let h = |s| terrain::hash(k, s, 801);
        let d = vec3(a.cos(), 0., a.sin());
        let foot = at + d * (12.5 + 4. * h(1));
        let y = height(foot.xz());
        trunk(b, &[foot + Y * (y - 3.), at + d * 9.6 + Y * (y + 3.4), at + d * 6.8 + Y * (36. + 4. * h(2))], 1.7 + h(3), 0.8, BARK * (0.84 + 0.3 * h(4)));
    }
    let heart = at + vec3(5., 64., -5.);
    for k in 0..7 {
        let a = k as f32 * TAU / 7.;
        let h = |s| terrain::hash(k, s, 821);
        let d = vec3(a.cos(), 0., a.sin());
        let out = 17. + 6. * h(1);
        let tip = heart + d * out + Y * (4. + 5. * h(2));
        trunk(b, &[heart - Y * 15., heart + d * out * 0.45 - Y * 2., tip], 2.3, 0.8, BARK);
        terrain::far_tree(b, tip - Y * 8., 9., 10.5 + 3. * h(3), 0.1 + 0.25 * h(4), 0.4, 840 + k as u32);
        for j in 0..3 {
            let q = heart + d * out * (0.4 + 0.2 * j as f32) + Y * (-1. + j as f32);
            b.buf(Mat::Wood, q).tube(&[q, q - Y * (12. + 9. * h(5 + j)) + d * 0.8], 0.16, 0.04, 5);
        }
    }
    terrain::far_tree(b, heart - Y * 6., 12., 15., 0.2, 0.4, 861);
}
use glam::Vec3Swizzles;

fn nest(b: &mut Builder) {
    let c = NEST;
    // Ribs of an old crown: thick enough to stand behind, open to the sky.
    for k in 0..9 {
        let a = (k as f32 + 0.5) * TAU / 9.;
        let d = vec3(a.sin(), 0., a.cos());
        let q = on(c.x + d.x * 11.8, c.z + d.z * 11.8);
        let h = 6.4 + 3.4 * terrain::hash(k, 3, 871);
        let lean = X.cross(d) * 0. + Y.cross(d) * (terrain::hash(k, 5, 871) - 0.5) * 3.;
        trunk(b, &[q + d * 3.4 - Y * 2.2, q + d * 1.1 + Y * 0.4, q + Y * h * 0.46, q - d * 1.5 + lean * 0.5 + Y * h * 0.82, q - d * 4.4 + lean + Y * h], 1.2, 0.14, BARK);
        tuft(b, q + d * 0.5 + Y * 1.8, 0.9, 880 + k);
        let (u, v) = (q - d * 0.9 + lean * 0.3 + Y * h * 0.7, q - d * 3.4 + lean * 0.8 + Y * h * 0.95);
        terrain::curtain(b, u, v, Y.cross(d), 2.2, k % 3 == 0, 7900 + k as u32);
        orchid(b, q + d * 1.9, 1.4, vec3(1., 0.42, 0.34), 890 + k);
    }
    for k in 0..26 {
        let a = k as f32 * 2.4;
        let r = 5.5 + 9.5 * terrain::hash(k, 4, 872);
        let q = on(c.x + a.sin() * r, c.z + a.cos() * r);
        let d = vec3((a * 1.9).cos(), 0.04, (a * 1.9).sin());
        b.buf(Mat::Wood, q).tube(&[q - d * 1.5 + Y * 0.02, q + Y * 0.09, q + d * 1.4], 0.1, 0.05, 6);
    }
    b.level.boss = (c, 15.6);
    b.spawn(SpawnKind::Colossus, c + Z * -6.4 + X * 2., dir_yaw(vec3(-1., 0., 1.4)), 262);
    let zone = Aabb::around(c + Y * 2., vec3(10.5, 5., 10.5));
    b.level.encounters.push(Encounter { zone, waves: vec![262], seals: None, won: MantisFallen });
    b.trigger(zone, Action::Say("say.rain_mantis"));
    for s in [-1., 1.] {
        b.item(Pickup::Medkit, on(c.x + 13.4 * s, c.z + 5.) + Y * 0.55);
    }
    bank(b, vec3(92., 48.91, 170.6), -Z, 2.4, 8., false);
}
