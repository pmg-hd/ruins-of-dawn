//! The wind quarter: terraces up the western wall, the tower of the winds and the ball court below.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Wind;
impl Part for Wind {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(-72., -30., 11., 20., 7., Floor), disc(-92., -32., 11., 34., 8., Floor), plot(-62., 72., 17., 11., 0.25, 14., 8., Floor)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const CAMPS: &'static [Camp] = &[
        // The foot of the terraces, half way up, the head of the tower, the gate of the ball court.
        camp(5, vec3(-42., 14., -18.), Vec3::NEG_X, None),
        camp(6, vec3(-90., 34., -41.), Vec3::NEG_X, Some(Duct)),
        camp(7, vec3(-102.6, 58., 5.), X, Some(Fan)),
        camp(15, vec3(-44., 14., 62.), Vec3::NEG_X, None),
    ];
    const KEYS: &'static [Flag] = &[Duct, Inlet, Outlet, Fan, WindPath];
    fn build(_b: &mut Builder) {}
    fn objective(_camp: u32, f: &Keys) -> Option<&'static str> {
        [(WindPath, "objective.roots_wind"), (CourtWon, "objective.roots_court")].into_iter().find(|(key, _)| !f.contains(key)).map(|(_, text)| text)
    }
}
