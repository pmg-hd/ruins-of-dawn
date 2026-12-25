//! The recorded score: an index of pieces and cues, and the compressed recordings of their cells.
use super::Sting;
use crate::types::Music;
use serde::{Deserialize, Serialize};

/// Ticks per second of the mix and of the transport.
pub const TICKS: u32 = 24_000;
/// Every quantised recording starts this many ticks before its first beat, so that slow attacks and early players have room.
pub const LEAD: u32 = TICKS / 25;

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

/// Tonal centres that cues are written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Home {
    G,
    Dm,
    D,
    Cm,
}
impl Home {
    pub fn of(music: Music) -> Self {
        match music {
            Music::Explore => Home::G,
            Music::Temple | Music::Combat => Home::Dm,
            Music::Boss => Home::Cm,
            _ => Home::D,
        }
    }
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
    pub bpm: f32,
    pub meter: u32,
    /// Bars where the piece may begin, taken in turns.
    pub entries: Vec<u32>,
    /// First bar and end of what repeats; the phase picks one when there are several.
    pub loops: Vec<(u32, u32)>,
    pub layers: Vec<Layer>,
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
    /// Ticks before the first beat.
    pub lead: u32,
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
}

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
    pub fn piece(&self, music: Music) -> Option<usize> {
        self.index.pieces.iter().position(|p| p.music == music)
    }
    pub fn cue(&self, moment: Moment, home: Home) -> Option<usize> {
        // Bridges are written for the place they lead to or come from; death and the relic silence everything else, so their key does not matter.
        let anywhere = matches!(moment, Moment::Pickup(_) | Moment::Release | Moment::Sting(Sting::Relic | Sting::Death));
        let find = |home: Option<Home>| self.index.cues.iter().position(|c| c.moment == moment && home.is_none_or(|h| h == c.home));
        find(Some(home)).or_else(|| if anywhere { find(None) } else { None })
    }
}
