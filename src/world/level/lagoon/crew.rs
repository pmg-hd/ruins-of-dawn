//! The reefs are a dry-land ambush. No creature can follow Kaia into
//! the bell or interfere with a valve in the pressure galleries.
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
        if id == 178 {
            // Watch the channel and the open street. The line of three
            // reserve jars hides a crouched approach from the rear quay.
            let q = p + vec3(4.613, 0., -0.431);
            b.sentry(
                k,
                q,
                id,
                Watch::Post(q + X * 9. - Z * 1.13, q + X * 9. - Z * 7.49),
            );
        } else if id == 171 {
            let q = p + vec3(2.74, 0., 0.349);
            b.sentry(
                k,
                q,
                id,
                Watch::Post(q - Z * 8.7 + X * 1.66, q - Z * 9.1 + X * 4.91),
            );
        } else {
            b.sentry(k, a, id, Watch::Round(a, c));
        }
        b.trigger(Aabb::around(p, vec3(15., 2.71, 15.)), Action::Wake(id));
    }
}
