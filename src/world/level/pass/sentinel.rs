//! The kitchen and the mill are opposite patrols. Neither kill is a key.
use super::*;
pub(super) fn build(b: &mut Builder) {
    for (at, kind, zone) in [
        (K, SpawnKind::Sentinel, 153),
        (L, SpawnKind::Archer, 156),
        (M, SpawnKind::Archer, 155),
        (D, SpawnKind::Sentinel, 157),
        (F, SpawnKind::Sentinel, 160),
    ] {
        let home = at + Z * 1.21 + X * 3.77;
        let end = at + Z * 1.21 - X * 4.89;
        b.sentry(kind, home, zone, Watch::Round(home, end));
        b.trigger(Aabb::around(at, vec3(16.7, 4., 16.7)), Action::Wake(zone));
    }
}
