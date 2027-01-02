//! The way in: the forest on the rim, the broken stair down the wall, the painted tunnel and the gate of the city.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Arrival;
impl Part for Arrival {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(24., -190., 7., RIM_PATH, 9., Grass), plot(10., -147., 13., 9., 0., RIM_PATH, 9., Floor)], roads: &[Road { pts: &[vec3(24., 64., -214.), vec3(24., 64., -184.), vec3(14., 64., -166.), vec3(10., 64., -150.)], half: 2.2, soft: 7., cover: Earth }], cuts: &[], holes: &[], mouths: &[], clear: &[Shape2::Box(vec2(10., -145.), vec2(22., 13.), 0.)] };
    const CAMPS: &'static [Camp] = &[camp(0, vec3(24., RIM_PATH, -190.), Z, None), camp(14, vec3(0., 26., -106.), Z, None)];
    const KEYS: &'static [Flag] = &[];
    fn build(_b: &mut Builder) {}
    fn objective(camp: u32, f: &Keys) -> Option<&'static str> {
        if camp == 0 { Some("objective.roots_descend") } else { (!f.contains(&CityGate)).then_some("objective.roots_gate") }
    }
}
