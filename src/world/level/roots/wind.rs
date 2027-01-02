//! The wind quarter: terraces up the western wall, the tower of the winds and the ball court below.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Wind;
impl Part for Wind {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(-72., -30., 11., 20., 7., Floor), disc(-92., -32., 11., 34., 8., Floor), plot(-62., 72., 17., 11., 0.25, 14., 8., Floor)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const KEYS: &'static [Flag] = &[Duct, Inlet, Outlet, Fan, WindPath];
    fn build(_b: &mut Builder) {}
    fn objective(f: &Keys) -> Option<&'static str> {
        [(Duct, "objective.roots_sails"),
            (Fan, "objective.roots_fan"),
            (WindPath, "objective.roots_horn"),
            (CourtWon, "objective.roots_court")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
}
