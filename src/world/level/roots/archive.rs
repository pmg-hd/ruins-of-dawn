//! The archive behind the southern wall, and the well that it guards.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Archive;
impl Part for Archive {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[disc(0., 192., 12., RIM_PATH, 12., Grass)], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const KEYS: &'static [Flag] = &[Brake, Globe, Wave, LeafStone, NamesLift, Sleeve, WellCap, CitySeal];
    fn build(_b: &mut Builder) {}
    fn objective(f: &Keys) -> Option<&'static str> {
        if !f.contains(&ArchivePower) {
            return None;
        }
        [(Brake, "objective.roots_archive"),
            (NamesLift, "objective.roots_names"),
            (WellCap, "objective.roots_cap"),
            (JaguarFallen, "objective.roots_jaguar"),
            (CitySeal, "objective.roots_seal")]
            .into_iter()
            .find(|(key, _)| !f.contains(key))
            .map(|(_, text)| text)
            .or(Some("objective.roots_flower"))
    }
}
