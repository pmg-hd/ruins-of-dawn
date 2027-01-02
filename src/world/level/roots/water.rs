//! The water quarter: a drowned market, the bakery under water and the great wheel.
use super::*;
pub(super) const SUN: Vec3 = vec3(80., 0.5, 6.);
#[derive(Default, Clone, Debug)]
pub(super) struct Water;
impl Part for Water {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[plot(84., -34., 12., 10., 0., 5.5, 7., Floor)], roads: &[], cuts: &[Cut { pts: &[vec3(64., 9., -96.), vec3(60., 4.5, -70.), vec3(72., 1., -40.)], half: 3.2, bank: 8. }, Cut { pts: &[vec3(72., 0.5, -14.), vec3(82., -1.2, 4.), vec3(84., -1., 24.)], half: 13., bank: 12. }], holes: &[], mouths: &[], clear: &[] };
    const KEYS: &'static [Flag] = &[CanalPaddle, FlourGate, Mill, WheelPath];
    fn build(_b: &mut Builder) {}
    fn objective(f: &Keys) -> Option<&'static str> {
        [(CanalPaddle, "objective.roots_float"),
            (FlourGate, "objective.roots_flour"),
            (Mill, "objective.roots_wheel"),
            (WheelPath, "objective.roots_channel")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
    }
}
