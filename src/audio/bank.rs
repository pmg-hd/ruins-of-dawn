//! All the material, recorded and synthesised. Filled once by background threads and read by the audio callback without locks.
use super::{
    ambience::{BEDS, Bed},
    instruments::{Inst, TIMBRES, Timbre},
    recorded,
    sample::Sample,
    score::Song,
    sfx::{CUES, Cue},
    themes::{MUSIC, compose},
};
use crate::types::Music;
use std::{
    sync::{Arc, OnceLock},
    thread,
};

pub struct Bank {
    timbres: [OnceLock<Vec<Sample>>; TIMBRES.len()],
    cues: [OnceLock<Vec<Sample>>; CUES],
    beds: [OnceLock<Option<Sample>>; BEDS.len()],
    songs: [OnceLock<Song>; MUSIC.len()],
}

impl Default for Bank {
    fn default() -> Self {
        let empty = |_| OnceLock::new();
        Self {
            timbres: std::array::from_fn(empty),
            cues: std::array::from_fn(empty),
            beds: std::array::from_fn(|_| OnceLock::new()),
            songs: std::array::from_fn(|_| OnceLock::new()),
        }
    }
}

impl Bank {
    /// Starts filling the bank in the background; each piece is usable as soon as it is ready.
    pub fn in_background() -> Arc<Self> {
        let bank = Arc::new(Self::default());
        let jobs: [(&str, fn(&Bank)); 2] = [("audio-effects", Self::fill_cues), ("audio-music", Self::fill_music)];
        for (name, job) in jobs {
            let shared = bank.clone();
            if thread::Builder::new().name(name.into()).spawn(move || job(&shared)).is_err() {
                job(&bank);
            }
        }
        bank
    }

    /// Blocks until everything is ready.
    pub fn complete() -> Arc<Self> {
        let bank = Arc::new(Self::default());
        thread::scope(|s| {
            s.spawn(|| bank.fill_cues());
            s.spawn(|| bank.fill_music());
        });
        bank
    }

    /// A bank with a single song and only the instruments it uses: lets the tests isolate parts.
    #[cfg(test)]
    pub fn with_song(m: Music, mut song: Song) -> Arc<Self> {
        let bank = Self::default();
        for list in [&mut song.instruments, &mut song.opening] {
            list.retain(|i| song.notes.iter().any(|n| n.inst == *i));
        }
        for i in &song.instruments {
            let t = i.patch().timbre;
            bank.timbres[t as usize].get_or_init(|| t.synthesise());
        }
        let _ = bank.songs[m as usize].set(song);
        Arc::new(bank)
    }

    fn fill_cues(&self) {
        // Recorded lines are decoded here too, so that the first one does not stall a frame.
        crate::voice::preload();
        for cue in Cue::all() {
            self.cues[cue.index()].get_or_init(|| recorded::takes(cue).unwrap_or_else(|| cue.synthesise()));
        }
        for bed in BEDS {
            self.beds[bed as usize].get_or_init(|| recorded::bed(bed));
        }
    }
    fn fill_music(&self) {
        for (slot, music) in self.songs.iter().zip(MUSIC) {
            slot.get_or_init(|| compose(music));
        }
        for t in TIMBRES {
            self.timbres[t as usize].get_or_init(|| t.synthesise());
        }
    }

    pub fn cue(&self, cue: Cue) -> Option<&[Sample]> {
        self.cues[cue.index()].get().map(Vec::as_slice)
    }
    pub fn bed(&self, bed: Bed) -> Option<&Sample> {
        self.beds[bed as usize].get()?.as_ref()
    }
    /// The zone of `inst` closest to `key`.
    pub fn zone(&self, inst: Inst, key: u8) -> Option<&Sample> {
        let timbre = inst.patch().timbre;
        let zones = timbre.zones();
        let nearest = (0..zones.len()).min_by_key(|&i| (zones[i] as i32 - key as i32).abs())?;
        self.timbre(timbre)?.get(nearest)
    }
    pub fn timbre(&self, t: Timbre) -> Option<&[Sample]> {
        self.timbres[t as usize].get().map(Vec::as_slice)
    }
    /// The song, once the instruments of its opening are ready.
    pub fn playable(&self, m: Music) -> Option<&Song> {
        let song = self.songs[m as usize].get()?;
        song.opening.iter().all(|i| self.timbre(i.patch().timbre).is_some()).then_some(song)
    }

    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.timbres.iter().chain(&self.cues).filter_map(OnceLock::get).flatten().map(Sample::bytes).sum()
    }
}
