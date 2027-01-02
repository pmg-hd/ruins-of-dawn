//! Adaptive score. It follows what happens to Kaia instead of looping one track.
//!
//! Every level has a `Theme`: pieces of its own for the open air, for its halls and for its fights. They are written in `compose` and recorded
//! with the Tono engine into `assets/music`: short cells for every layer of every piece. At run time the `director` listens to the `Mood` and
//! decides on beats and bar lines what comes next, the `player` decodes and mixes the cells inside the audio callback, and the `keeper`
//! loads the recordings of a level before they are needed and frees them afterwards.
mod bank;
mod codec;
#[cfg(test)]
mod compose;
mod director;
mod dsp;
mod keeper;
mod player;

use crate::types::Music;
pub use player::Player;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering::*},
    mpsc::Sender,
};

/// Whose music it is: one for every level, and the house.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Theme {
    #[default]
    Prologue,
    Court,
    Harbour,
    Necropolis,
    Canopy,
    Pass,
    Roots,
    Mine,
    Basalt,
    Orrery,
    Lagoon,
    Keep,
    Home,
}
impl Theme {
    pub const ALL: [Theme; 13] = [
        Theme::Prologue,
        Theme::Court,
        Theme::Harbour,
        Theme::Necropolis,
        Theme::Canopy,
        Theme::Pass,
        Theme::Roots,
        Theme::Mine,
        Theme::Basalt,
        Theme::Orrery,
        Theme::Lagoon,
        Theme::Keep,
        Theme::Home,
    ];
    /// Names its files in `assets/music`.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Prologue => "prologue",
            Theme::Court => "court",
            Theme::Harbour => "harbour",
            Theme::Necropolis => "necropolis",
            Theme::Canopy => "canopy",
            Theme::Pass => "pass",
            Theme::Roots => "roots",
            Theme::Mine => "mine",
            Theme::Basalt => "basalt",
            Theme::Orrery => "orrery",
            Theme::Lagoon => "lagoon",
            Theme::Keep => "keep",
            Theme::Home => "home",
        }
    }
    /// Music that belongs to no level: the title and the ending are always the same.
    fn shares(music: Music) -> bool {
        matches!(music, Music::None | Music::Title | Music::Victory)
    }
}

/// What the score listens to. The game fills it in every frame; the values may jump, the score smooths them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// The level, which picks the recordings.
    pub theme: Theme,
    /// Place or situation, which picks the piece.
    pub scene: Music,
    /// 0 nobody around, about 0.3 being hunted, 1 surrounded.
    pub danger: f32,
    /// 0 on firm ground, 1 hanging over a long drop.
    pub peril: f32,
    /// 0 healthy, 1 about to die.
    pub wounded: f32,
    /// 0 standing still, 1 at full run, sliding or swinging.
    pub motion: f32,
    /// 0 nothing special, 1 at a vista, a secret or a puzzle that is about to open.
    pub wonder: f32,
    /// Phase of the boss, from 0.
    pub phase: u8,
    /// A menu covers the game: the music steps back behind a low-pass filter.
    pub muffled: bool,
}
const SCENES: [Music; 7] = [Music::None, Music::Title, Music::Explore, Music::Temple, Music::Combat, Music::Boss, Music::Victory];
impl Mood {
    const MUFFLED: u8 = 0x80;
    /// One word, so that the audio thread always reads a mood that belongs together.
    fn pack(&self) -> u64 {
        let axis = |x: f32| (x.clamp(0.0, 1.0) * 255.0) as u8;
        let axes = [self.danger, self.peril, self.wounded, self.motion, self.wonder].map(axis);
        let scene = SCENES.iter().position(|&s| s == self.scene).unwrap_or(0) as u8;
        let phase = self.phase.min(Self::MUFFLED - 1) | if self.muffled { Self::MUFFLED } else { 0 };
        u64::from_le_bytes([axes[0], axes[1], axes[2], axes[3], axes[4], scene, phase, self.theme as u8])
    }
    fn unpack(bits: u64) -> Self {
        let b = bits.to_le_bytes();
        let [danger, peril, wounded, motion, wonder] = std::array::from_fn(|i| b[i] as f32 / 255.0);
        let scene = SCENES.get(b[5] as usize).copied().unwrap_or_default();
        let theme = Theme::ALL.get(b[7] as usize).copied().unwrap_or_default();
        Self { theme, scene, danger, peril, wounded, motion, wonder, phase: b[6] & !Self::MUFFLED, muffled: b[6] & Self::MUFFLED != 0 }
    }
}

/// Short musical answers to something that just happened, in the key and on the beat of the current piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Sting { Checkpoint, Gem, Secret, PuzzleSolved, EnemyDown, FightWon, NarrowEscape, BossPhase, Death, Relic }
impl Sting {
    const ALL: [Sting; 10] = [
        Sting::Checkpoint,
        Sting::Gem,
        Sting::Secret,
        Sting::PuzzleSolved,
        Sting::EnemyDown,
        Sting::FightWon,
        Sting::NarrowEscape,
        Sting::BossPhase,
        Sting::Death,
        Sting::Relic,
    ];
}

/// Meeting point of the game, the keeper and the audio thread. Nobody waits here.
#[derive(Default)]
struct Shared {
    mood: AtomicU64,
    stings: AtomicU32,
    /// The theme that was last asked for, and the one that the keeper has last dealt with; counted from 1.
    wanted: AtomicU8,
    settled: AtomicU8,
    /// The recordings that all levels share are there.
    open: AtomicBool,
}
impl Shared {
    fn mood(&self) -> Mood {
        Mood::unpack(self.mood.load(Relaxed))
    }
}

/// The game's side of the score. Cheap to clone and to call from any thread.
#[derive(Clone)]
pub struct Score {
    shared: Arc<Shared>,
    orders: Sender<Theme>,
}
impl Score {
    pub fn set_mood(&self, mood: Mood) {
        // The mood goes first: what the keeper sends is always newer than the moment when the theme became the wanted one.
        self.shared.mood.store(mood.pack(), Relaxed);
        let number = mood.theme as u8 + 1;
        if self.shared.wanted.swap(number, Relaxed) != number {
            // Without a keeper there is no music anyway.
            let _ = self.orders.send(mood.theme);
        }
    }
    pub fn sting(&self, sting: Sting) {
        self.shared.stings.fetch_or(1 << sting as u32, Relaxed);
    }
    /// Everything that the last mood asked for is loaded.
    pub fn ready(&self) -> bool {
        self.shared.open.load(Acquire) && self.shared.settled.load(Acquire) == self.shared.wanted.load(Relaxed)
    }
}

/// Opens the score. Another thread loads the recordings; the player is silent until they are there.
pub fn open() -> (Score, Player) {
    let (score, player, keeper) = keeper::connect(keeper::load);
    if let Err(e) = std::thread::Builder::new().name("score".into()).spawn(|| keeper.run()) {
        log::error!("the game goes on without music: {e}");
    }
    (score, player)
}
