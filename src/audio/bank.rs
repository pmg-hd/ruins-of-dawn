//! The recorded effects and ambience. Filled once by a background thread and read by the audio callback without locks.
use super::{
    ambience::{BEDS, Bed},
    recorded,
    sample::Sample,
    sfx::{CUES, Cue},
};
use std::{
    sync::{Arc, OnceLock},
    thread,
};

pub struct Bank {
    cues: [OnceLock<Vec<Sample>>; CUES],
    beds: [OnceLock<Option<Sample>>; BEDS.len()],
}

impl Default for Bank {
    fn default() -> Self {
        Self { cues: std::array::from_fn(|_| OnceLock::new()), beds: std::array::from_fn(|_| OnceLock::new()) }
    }
}

impl Bank {
    /// Starts filling the bank in the background; each sound is usable as soon as it is ready.
    pub fn in_background() -> Arc<Self> {
        let bank = Arc::new(Self::default());
        let shared = bank.clone();
        if thread::Builder::new().name("audio-effects".into()).spawn(move || shared.fill()).is_err() {
            bank.fill();
        }
        bank
    }

    pub fn fill(&self) {
        // Recorded lines are decoded here too, so that the first one does not stall a frame.
        crate::voice::preload();
        for cue in Cue::all() {
            self.cues[cue.index()].get_or_init(|| recorded::takes(cue));
        }
        for bed in BEDS {
            self.beds[bed as usize].get_or_init(|| recorded::bed(bed));
        }
    }

    pub fn cue(&self, cue: Cue) -> Option<&[Sample]> {
        self.cues[cue.index()].get().map(Vec::as_slice).filter(|takes| !takes.is_empty())
    }
    pub fn bed(&self, bed: Bed) -> Option<&Sample> {
        self.beds[bed as usize].get()?.as_ref()
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        let beds = self.beds.iter().filter_map(|b| b.get()?.as_ref());
        self.cues.iter().filter_map(|c| c.get()).flatten().chain(beds).map(Sample::bytes).sum()
    }
}
