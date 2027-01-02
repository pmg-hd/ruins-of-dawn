//! The garden: a meadow, the great ceiba and the cave below it.
use super::*;
pub(super) const SUN: Vec3 = vec3(60., 9., 74.);
#[derive(Default, Clone, Debug)]
pub(super) struct Garden;
impl Part for Garden {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(68., 78., 26., 16., 12., Grass)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const CAMPS: &'static [Camp] = &[
        // The meadow and the crown of the ceiba.
        camp(8, vec3(44., 16., 62.), X, None),
        camp(9, vec3(78., 20., 84.), Z, Some(Vine)),
    ];
    const KEYS: &'static [Flag] = &[Vine, Basket, GardenRoot];
    fn build(_b: &mut Builder) {}
    fn objective(_camp: u32, f: &Keys) -> Option<&'static str> {
        (!f.contains(&GardenRoot)).then_some("objective.roots_garden")
    }
}
