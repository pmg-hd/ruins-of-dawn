//! Nest of the Simurgh, north of the dawn lens. It robbed the astrolabe from its seat under the dome and keeps it over the perch. The relic
//! comes down once the bird is free, and nobody flies without both.
use super::*;
use crate::world::SpawnKind;

pub(super) const NEST: Vec3 = vec3(104., 68., 90.);
pub(super) const RADIUS: f32 = 17.;
const ZONE: u32 = 243;
/// Foot of the seat in the nest, where the astrolabe hangs until the bird falls, and the tips of the broken ring that hold its chains.
pub(super) const SEAT: Vec3 = vec3(NEST.x, NEST.y, NEST.z + 13.12);
pub(super) const HELD: Vec3 = vec3(NEST.x, NEST.y + 11.8, NEST.z + 15.5);
pub(super) const HORNS: [Vec3; 2] = [vec3(NEST.x - 3.2, NEST.y + 13.9, NEST.z + 15.9), vec3(NEST.x + 3.2, NEST.y + 13.9, NEST.z + 15.9)];

pub(super) fn build(b: &mut Builder) {
    b.area = Area::Highlands;
    let p = NEST;
    let mut floor = Buf::default();
    floor.lathe(Frame3::yaw(p, PI / 16.), &[(RADIUS * 0.95, -6.), (RADIUS, -0.8), (RADIUS, 0.), (0., 0.)], 16, false);
    b.mesh_hull(&floor, Surface::Stone);
    b.buf(Mat::PavingDeep, p).append(&floor, Mat4::IDENTITY);
    garden::crag(b, p - Y * 1.4, RADIUS * 0.97, 2.);
    garden::mosaic(b, p, 7.);
    for r in [10.4, 15.9] {
        ring(b, p + Y * 0.02, X, Z, r, 0.06, Mat::Gold);
    }
    // Eight piers of a hall that lost its roof to the bird. They are thick enough to stand behind.
    for k in 0..8 {
        let a = (k as f32 + 0.5) * PI * 0.25;
        let d = vec3(a.sin(), 0., a.cos());
        let q = p + d * 12.6;
        let h = 4.6 + 2.6 * terrain::hash(k, 3, 77);
        b.solid_at(Mat::Stone, Frame3::yaw(q + Y * 0.28, a), vec3(1.15, 0.34, 1.15));
        b.solid_at(Mat::StoneDeep, Frame3::yaw(q + Y * (h * 0.5 + 0.5), a), vec3(0.82, h * 0.5, 0.82));
        b.show_at(Mat::Frieze, Frame3::yaw(q + Y * (h * 0.72), a), vec3(0.88, 0.22, 0.88), Vec3::ONE);
        // Broken heads, grown over where the wind does not reach.
        b.show_at(Mat::Marble, Frame3 { at: q + Y * (h + 0.55), rot: Quat::from_rotation_y(a) * Quat::from_rotation_z(0.12 * (k as f32 - 3.5).signum()) }, vec3(0.98, 0.2, 0.98), Vec3::ONE);
        terrain::curtain(b, q - Y.cross(d) * 0.8 - d * 0.84 + Y * (h + 0.3), q + Y.cross(d) * 0.8 - d * 0.84 + Y * (h + 0.3), -d, 2.1, k % 3 == 0, 640 + k as u32);
        architecture::lantern(b, q - d * 1.3 + Y * 3.9, 0.9, k % 2 == 0);
    }
    for k in 0..32 {
        let a = (k as f32 + 0.5) * TAU / 32.;
        let d = vec3(a.sin(), 0., a.cos());
        // Open where the stair comes up.
        if d.z < -0.975 {
            continue;
        }
        let h = 0.5 + 0.12 * terrain::hash(k, 8, 3);
        b.solid_at(Mat::Stone, Frame3::yaw(p + d * (RADIUS - 0.5) + Y * (h - 0.1), a), vec3(1.66, h, 0.34));
        b.show_at(Mat::Marble, Frame3::yaw(p + d * (RADIUS - 0.5) + Y * (2. * h - 0.04), a), vec3(1.7, 0.08, 0.44), Vec3::ONE);
        if k % 3 == 1 {
            let at = p + d * (RADIUS - 1.6);
            if k % 2 == 0 { terrain::fern(b, at, 0.66, 660 + k as u32) } else { terrain::bush(b, at, 0.55, 0.7, 660 + k as u32) }
        }
    }
    // The perch: a broken ring on two posts over the far rim.
    let perch = p + vec3(0., 8.6, 15.4);
    for s in [-1., 1.] {
        b.solid_at(Mat::Stone, Frame3::at(p + vec3(6.6 * s, 2.5, 15.9)), vec3(1., 5.5, 1.));
        b.buf(Mat::Gold, perch).tube(&[p + vec3(6.6 * s, 7.9, 15.9), p + vec3(5.4 * s, 11.4, 15.9), HORNS[usize::from(s > 0.)]], 0.3, 0.18, 9);
    }
    let arm: Vec<_> = (0..=12).map(|k| { let t = k as f32 / 12. * 2. - 1.; p + vec3(6.4 * t, 7.2 - 0.9 * (1. - t * t), 15.9) }).collect();
    b.buf(Mat::Gold, perch).tube(&arm, 0.24, 0.24, 9);
    ridge::stair(b, H + Z * 11.6, p - Z * 16.52, 5.);
    super::storm::banisters(b, H + Z * 11.6, p - Z * 16.52, 5.);
    mechanisms::seat(b, SEAT, false);
    b.usable(UseKind::Device(Device { prompt: "prompt.collect", needs: Some(SimurghFallen), sets: Some(Astrolabe) }), SEAT - Z * 0.92, -Z, false);
    robbed(b);
    ridge::shutter(b, H + Z * 11., Z, 5., BirdAligned);
    b.stage = 13;
    b.checkpoint_after(p - Z * 14.6, 0., Aabb::around(p - Z * 14.4, vec3(3., 1.8, 2.)), Some(BirdAligned));
    b.level.boss = (p, RADIUS - 1.);
    b.spawn(SpawnKind::Simurgh, p + vec3(0., 7., 14.), PI, ZONE);
    let zone = Aabb::new(p + vec3(-14., -1., -9.5), p + vec3(14., 7., 14.));
    b.level.encounters.push(Encounter { zone, waves: vec![ZONE], seals: None, won: SimurghFallen });
    b.trigger(zone, Action::Say("say.orrery_simurgh"));
    b.trigger_after(Aabb::around(p, vec3(18., 6., 18.)), Action::Say("say.orrery_free"), Some(SimurghFallen));
    for s in [-1., 1.] {
        b.item(Pickup::Medkit, p + vec3(14.1 * s, 0.55, -3.));
    }
}

/// Under the dome the seat is empty, and what took the relic has moulted on its way up to the nest.
fn robbed(b: &mut Builder) {
    let q = H + Z * 5.92;
    mechanisms::seat(b, q, true);
    for (at, yaw, long) in [(q + vec3(-1.6, 0.03, -0.6), 0.5, 1.3), (q + vec3(1.3, 0.03, 0.9), 2.3, 1.05), (q + vec3(0.2, 0.03, 2.3), -0.7, 0.8), (NEST + vec3(1.3, 0.03, -13.4), 1.1, 1.2)] {
        plume(b, at, yaw, long);
    }
    b.trigger(Aabb::around(H + Z * 4., vec3(3.4, 1.8, 3.)), Action::Say("say.orrery_robbed"));
}

/// Enamelled feather of the bird lying on the floor, curled up at its tip.
fn plume(b: &mut Builder, at: Vec3, yaw: f32, long: f32) {
    const N: i32 = 9;
    let d = yaw_dir(yaw);
    let w = Y.cross(d);
    let shaft = |t: f32| at + d * (long * t) + w * (0.1 * long * t * t) + Y * (0.02 + 0.13 * long * t * t);
    let half = |t: f32| 0.15 * long * (PI * (0.1 + 0.9 * t).powf(0.75)).sin().max(0.);
    for k in 0..N {
        let (a, c) = (0.14 + 0.86 * k as f32 / N as f32, 0.14 + 0.86 * (k + 1) as f32 / N as f32);
        let g = b.buf(Mat::Cloth, at);
        g.tint = if k >= N - 3 { vec3(0.3, 0.8, 0.84) } else { vec3(0.12, 0.42, 0.74) * (1. + 0.16 * (k % 2) as f32) };
        for s in [-1., 1.] {
            // Each barb ends a little behind the next, so the rim is ragged.
            let (p, q) = (shaft(a), shaft(c));
            let rim = [p + w * (s * half(a)) - d * (0.05 * long), q + w * (s * half(c) * 0.86) - d * (0.05 * long)].map(|v| v - Y * 0.012);
            g.quad([p, rim[0], rim[1], q], Y, [[0.; 2]; 4], [1., 0.86, 0.86, 1.]);
        }
        g.tint = Vec3::ONE;
    }
    let spine: Vec<_> = (0..=8).map(|k| shaft(k as f32 / 8.) + Y * 0.008).collect();
    b.buf(Mat::Gold, at).tube(&spine, 0.02, 0.006, 6);
}
