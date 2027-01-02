//! The Processional Way with its houses, and the forum with the three open palms.
use super::*;

#[derive(Default, Clone, Debug)]
pub(super) struct Street;
impl Part for Street {
    type Works = ();
    const GROUND: Quarter = Quarter { pads: &[], roads: &[], cuts: &[], holes: &[], mouths: &[], clear: &[] };
    const CAMPS: &'static [Camp] = &[camp(1, vec3(0., 12., -20.), Z, None)];
    const KEYS: &'static [Flag] = &[];
    fn build(_b: &mut Builder) {}
}
