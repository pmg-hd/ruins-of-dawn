//! The recorded score: an index of pieces and cues, and the compressed recordings of their cells.
use super::{Sting, Theme};
use crate::types::Music;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Ticks per second of the mix and of the transport.
pub const TICKS: u32 = 24_000;

/// Part of the mood that a layer listens to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    Motion,
    Danger,
    Peril,
    Wounded,
    Wonder,
}
/// Silent while the axis is at the first value, full at the second.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Fade(pub Axis, pub f32, pub f32);

/// Dark and sustained instruments need less bandwidth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rate {
    Low,
    Mid,
    High,
}
impl Rate {
    pub fn hz(self) -> u32 {
        match self {
            Rate::Low => TICKS / 2,
            Rate::Mid => TICKS,
            Rate::High => TICKS * 2,
        }
    }
    /// Samples in `ticks` of the transport.
    pub fn samples(self, ticks: usize) -> usize {
        ticks * self.hz() as usize / TICKS as usize
    }
}

/// Tonal centre of a piece, and of the cues that answer in its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Home {
    /// Semitones above C.
    pub tonic: u8,
    pub minor: bool,
}

/// What a cue answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Moment {
    Sting(Sting),
    /// Gems in a row climb from 0 to 3.
    Gem(u8),
    /// Leads into a piece.
    Pickup(#[serde(with = "MusicName")] Music),
    /// Out of a fight that simply ended.
    Release,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Music")]
enum MusicName {
    None,
    Title,
    Explore,
    Temple,
    Combat,
    Boss,
    Victory,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Piece {
    #[serde(with = "MusicName")]
    pub music: Music,
    pub home: Home,
    pub bpm: f32,
    pub meter: u32,
    /// Bars where the piece may begin, taken in turns.
    pub entries: Vec<u32>,
    /// Bars where it may come back after a rest.
    pub returns: Vec<u32>,
    /// First bar and end of what repeats; the phase picks one when there are several.
    pub loops: Vec<(u32, u32)>,
    pub layers: Vec<Layer>,
    /// Loudness of one round at a walk, or in the middle of a fight.
    pub lufs: f32,
}
impl Piece {
    pub fn beat(&self) -> f64 {
        60.0 * TICKS as f64 / self.bpm as f64
    }
    pub fn bar(&self) -> f64 {
        self.beat() * self.meter as f64
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub pan: f32,
    pub hall: f32,
    pub wide: f32,
    pub fades: Vec<Fade>,
    /// Plays in pass `.0` out of every `.1`.
    pub pass: Option<(u32, u32)>,
    /// Bars of a layer that loops on its own; 0 follows the piece.
    pub cycle: u32,
    /// Goes on, softly, while the piece rests.
    pub rest: bool,
    /// Bars per cell.
    pub step: u32,
    /// Recording and gain of each cell.
    pub cells: Vec<Option<(u32, f32)>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Cue {
    pub moment: Moment,
    pub home: Home,
    /// Waits for the next multiple of this many beats of the piece; 0 starts at once.
    pub grid: f32,
    /// Gain of the bed under the cue.
    pub duck: f32,
    /// Written length in ticks.
    pub len: u32,
    /// Ticks until the music may come back, for the cues that take the stage.
    pub alone: u32,
    pub layers: Vec<Layer>,
}

/// One recording inside the blob.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cell {
    pub at: u32,
    /// Length in samples of its own rate.
    pub len: u32,
    pub rate: Rate,
    pub gain: f32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Index {
    pub pieces: Vec<Piece>,
    pub cues: Vec<Cue>,
    pub cells: Vec<Cell>,
    /// Fingerprint of the notes that were recorded.
    pub stamp: u64,
}

#[derive(Default)]
pub struct Bank {
    pub index: Index,
    pub blob: Vec<u8>,
}
impl Bank {
    pub fn parse(index: &[u8], blob: &[u8]) -> Result<Self, String> {
        let index: Index = serde_json::from_slice(index).map_err(|e| format!("score index: {e}"))?;
        // A copy stays in memory: the audio thread must not wait for the disk.
        let blob = blob.to_vec();
        let known = |layers: &[Layer]| layers.iter().flat_map(|l| &l.cells).flatten().all(|&(c, _)| (c as usize) < index.cells.len());
        if !index.pieces.iter().all(|p| known(&p.layers)) || !index.cues.iter().all(|c| known(&c.layers)) {
            return Err("score index: unknown cell".into());
        }
        Ok(Self { index, blob })
    }
    /// A cue in this key, or in any key without one.
    fn cue(&self, moment: Moment, home: Option<Home>) -> Option<usize> {
        self.index.cues.iter().position(|c| c.moment == moment && home.is_none_or(|h| h == c.home))
    }
}

/// Levels whose recordings can be in memory at once: the one where she is, one that fades, and one more for who travels on in a hurry.
pub const ROOM: usize = 3;

/// A piece or a cue: which recordings, and where in their index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    /// 0 for the recordings that all levels share, then one number for each place of `Shelf::themes`.
    pub bank: usize,
    at: usize,
}

/// All recordings within reach of the audio thread. It only ever hands them back to the keeper, which frees them.
#[derive(Default)]
pub struct Shelf {
    pub common: Option<Arc<Bank>>,
    pub themes: [Option<(Theme, Arc<Bank>)>; ROOM],
}
impl Shelf {
    /// The recordings with this number. They stay while anything plays from them, see `Shelf::tidy`.
    pub fn bank(&self, n: usize) -> &Bank {
        let bank = if n == 0 { self.common.as_ref() } else { self.themes[n - 1].as_ref().map(|t| &t.1) };
        bank.expect("recordings in use stay on the shelf")
    }
    pub fn piece(&self, spot: Spot) -> &Piece {
        &self.bank(spot.bank).index.pieces[spot.at]
    }
    pub fn cue(&self, spot: Spot) -> &Cue {
        &self.bank(spot.bank).index.cues[spot.at]
    }
    fn theme(&self, theme: Theme) -> Option<(usize, &Bank)> {
        self.themes.iter().enumerate().find_map(|(i, t)| t.as_ref().filter(|t| t.0 == theme).map(|t| (i + 1, &*t.1)))
    }
    fn shared(&self) -> Option<(usize, &Bank)> {
        self.common.as_ref().map(|b| (0, &**b))
    }

    /// The piece of a level, or the one that all share. Nothing until the recordings of the level are there: they decide which of the two.
    pub fn find(&self, theme: Theme, music: Music) -> Option<Spot> {
        let own = if Theme::shares(music) { None } else { Some(self.theme(theme)?) };
        let mut banks = own.into_iter().chain(self.shared());
        banks.find_map(|(bank, b)| b.index.pieces.iter().position(|p| p.music == music).map(|at| Spot { bank, at }))
    }
    /// The cue for a moment in the key of the music around it. Without music there is only what sounds alone.
    pub fn answer(&self, theme: Theme, moment: Moment, home: Option<Home>) -> Option<Spot> {
        let find = |home| {
            let mut banks = self.theme(theme).into_iter().chain(self.shared());
            banks.find_map(|(bank, b)| b.cue(moment, home).map(|at| Spot { bank, at }))
        };
        // Bridges are written for the place they lead to or come from, and the rest of these silence everything else: their key does not matter.
        let anywhere = matches!(moment, Moment::Pickup(_) | Moment::Release | Moment::Sting(Sting::Relic | Sting::Death | Sting::FightWon));
        home.and_then(|h| find(Some(h))).or_else(|| if anywhere { find(None) } else { None })
    }

    /// Takes in what the keeper has loaded. What nobody wants any more goes straight back to it.
    pub fn put(&mut self, theme: Option<Theme>, bank: Arc<Bank>, wanted: Theme) {
        match theme {
            None => self.common = Some(bank),
            Some(theme) if theme == wanted && self.theme(theme).is_none() => {
                if let Some(free) = self.themes.iter_mut().find(|t| t.is_none()) {
                    *free = Some((theme, bank));
                }
            }
            Some(_) => {}
        }
    }
    /// Lets go of the levels that she has left, once nothing plays from them.
    pub fn tidy(&mut self, wanted: Theme, used: impl Fn(usize) -> bool) {
        for (i, place) in self.themes.iter_mut().enumerate() {
            if place.as_ref().is_some_and(|t| t.0 != wanted) && !used(i + 1) {
                *place = None;
            }
        }
    }
}
