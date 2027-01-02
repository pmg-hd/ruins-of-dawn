//! The archive behind the southern wall, and the well that it guards.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Archive;
impl Part for Archive {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(0., 192., 12., RIM_PATH, 12., Grass)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const CAMPS: &'static [Camp] = &[
        // The forecourt, the hall, its top gallery, the well, and the clearing of the flower.
        camp(10, vec3(0., 24., 74.), Z, None),
        camp(11, vec3(0., 24., 111.5), Z, Some(Brake)),
        camp(12, vec3(8., 46., 131.5), Vec3::NEG_X, Some(NamesLift)),
        camp(13, vec3(0., 32., 185.95), Vec3::NEG_Z, Some(WellCap)),
        camp(16, vec3(0., RIM_PATH, 192.), Vec3::NEG_Z, Some(CitySeal)),
    ];
    const KEYS: &'static [Flag] = &[Brake, Globe, Wave, LeafStone, NamesLift, Sleeve, WellCap, CitySeal];
    fn build(_b: &mut Builder) {}
    fn objective(_camp: u32, f: &Keys) -> Option<&'static str> {
        if !f.contains(&ArchivePower) {
            return None;
        }
        [(Brake, "objective.roots_archive"),
            (WellCap, "objective.roots_well"),
            (JaguarFallen, "objective.roots_jaguar"),
            (CitySeal, "objective.roots_seal")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
            .or(Some("objective.roots_flower"))
    }
}
