//! The reefs are a dry-land ambush. No creature can follow Kaia into
//! the bell or interrupt an experiment on the diverter panel.
use super::*;
pub(super) fn build(b: &mut Builder) {
    // Brackish beds between the fish racks and at the two dry lookouts.
    for (i, at) in [
        B + vec3(6.96, 0.131, -6.33),
        K + vec3(6.84, 0.13, 6.51),
        N + vec3(6.84, 0.135, -6.38),
    ]
    .into_iter()
    .enumerate()
    {
        let reeds = terrain::Island {
            discs: vec![(at, 3.72)],
            thickets: vec![(vec2(at.x, at.z), 1.9)],
            bumps: 0.052,
            depth: 0.91,
            grass: 0.68,
            seed: 672. + i as f32,
            ..Default::default()
        };
        super::super::cliffs::finish_island(b, &reeds, 0);
    }

    for (p, k, id) in [
        (B, SpawnKind::Sentinel, 171),
        (K, SpawnKind::Archer, 174),
        (D, SpawnKind::Sentinel, 175),
        (M, SpawnKind::Archer, 178),
        (N, SpawnKind::Sentinel, 180),
        (O, SpawnKind::Sentinel, 182),
    ] {
        let a = p + vec3(4.83, 0., 1.41);
        let c = p + vec3(-4.79, 0., 1.41);
        b.sentry(k, a, id, Watch::Round(a, c));
        b.trigger(Aabb::around(p, vec3(15., 2.71, 15.)), Action::Wake(id));
    }
}
