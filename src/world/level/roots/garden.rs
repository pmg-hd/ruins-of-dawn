//! The garden: a meadow, the great ceiba and the cave below it.
use super::*;
pub(super) const SUN: Vec3 = vec3(60., 9., 74.);
#[derive(Default, Clone, Debug)]
pub(super) struct Garden;
impl Part for Garden {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(68., 78., 26., 16., 12., Grass)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const KEYS: &'static [Flag] = &[Vine, Basket, GardenRoot];
    fn build(_b: &mut Builder) {}
    fn objective(f: &Keys) -> Option<&'static str> {
        [(Basket, "objective.roots_ceiba"),
            (GardenRoot, "objective.roots_dams")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
}
