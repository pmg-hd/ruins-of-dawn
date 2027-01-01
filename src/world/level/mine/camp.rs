//! The only green pockets flank the aquifer. Fights happen on the
//! landings, away from the weighing and transfer controls.
use super::*;
pub(super) fn build(b: &mut Builder) {
    for (i, p) in [
        C + vec3(5.72, 0.134, -7.92),
        K + vec3(-6.13, 0.131, -7.82),
        E + vec3(7.7, 0.14, 6.91),
    ]
    .into_iter()
    .enumerate()
    {
        let bed = terrain::Island {
            discs: vec![(p, 3.64)],
            thickets: vec![(vec2(p.x, p.z), 1.81)],
            bumps: 0.046,
            depth: 0.81,
            grass: 0.73,
            seed: 796. + i as f32,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &bed, 0);
    }
    for (p, k, id, shift) in [
        (B, SpawnKind::Sentinel, 191, 1.51),
        (C, SpawnKind::Archer, 192, 2.63),
        (D, SpawnKind::Sentinel, 193, 2.41),
        (E, SpawnKind::Archer, 194, 2.76),
        (F, SpawnKind::Sentinel, 195, 1.7),
        (G, SpawnKind::Archer, 196, -2.4),
    ] {
        let a = p + vec3(4.71, 0., shift);
        let c = p + vec3(-4.71, 0., shift);
        b.sentry(k, a, id, Watch::Round(a, c));
        b.trigger(Aabb::around(p, vec3(15., 2.71, 15.)), Action::Wake(id));
    }
    for p in [D - X * 5.41, M - X * 3.91, F + Z * 7.73] {
        b.item(Pickup::Medkit, p + Y * 0.55);
    }
}
