//! Adaptive score. It follows what happens to Kaia instead of looping one track.
//!
//! The music is written in `compose` and recorded with the Tono engine into `assets/music`: short cells for every layer of every piece.
//! At run time the `director` listens to the `Mood` and decides on beats and bar lines what comes next, and the `player` decodes and mixes
//! the cells inside the audio callback.
mod bank;
mod codec;
#[cfg(test)]
mod compose;
mod director;
mod dsp;
mod player;

use crate::types::Music;
use bank::Bank;
pub use player::Player;
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
};

/// What the score listens to. The game fills it in every frame; the values may jump, the score smooths them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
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
    /// One byte per value, so that the audio thread always reads a mood that belongs together.
    fn pack(&self) -> u64 {
        let axis = |x: f32| (x.clamp(0.0, 1.0) * 255.0) as u8;
        let axes = [self.danger, self.peril, self.wounded, self.motion, self.wonder].map(axis);
        let scene = SCENES.iter().position(|&s| s == self.scene).unwrap_or(0) as u8;
        u64::from_le_bytes([axes[0], axes[1], axes[2], axes[3], axes[4], scene, self.phase, self.muffled as u8])
    }
    fn unpack(bits: u64) -> Self {
        let b = bits.to_le_bytes();
        let [danger, peril, wounded, motion, wonder] = std::array::from_fn(|i| b[i] as f32 / 255.0);
        let scene = SCENES.get(b[5] as usize).copied().unwrap_or_default();
        Self { scene, danger, peril, wounded, motion, wonder, phase: b[6], muffled: b[7] != 0 }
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

/// Meeting point of the game, the loader and the audio thread. Nobody waits here.
#[derive(Default)]
struct Shared {
    mood: AtomicU64,
    stings: AtomicU32,
    bank: OnceLock<Arc<Bank>>,
}
impl Shared {
    fn mood(&self) -> Mood {
        Mood::unpack(self.mood.load(Relaxed))
    }
}

/// The game's side of the score. Cheap to clone and to call from any thread.
#[derive(Clone)]
pub struct Score(Arc<Shared>);
impl Score {
    pub fn set_mood(&self, mood: Mood) {
        self.0.mood.store(mood.pack(), Relaxed);
    }
    pub fn sting(&self, sting: Sting) {
        self.0.stings.fetch_or(1 << sting as u32, Relaxed);
    }
    /// The recordings are loaded: from now on the player is not silent.
    pub fn ready(&self) -> bool {
        self.0.bank.get().is_some()
    }
}

fn load() -> Result<Bank, String> {
    codec::warm_up();
    Bank::parse(crate::assets::load("music/score.json"), crate::assets::load("music/cells.bin"))
}

/// Opens the score. The recordings are loaded on another thread; the player is silent until they are there.
pub fn open() -> (Score, Player) {
    let shared = Arc::new(Shared::default());
    let loader = shared.clone();
    let load = move || match load() {
        Ok(bank) => _ = loader.bank.set(Arc::new(bank)),
        Err(e) => log::error!("the game goes on without music: {e}"),
    };
    if let Err(e) = std::thread::Builder::new().name("score".into()).spawn(load) {
        log::error!("the game goes on without music: {e}");
    }
    (Score(shared.clone()), Player::new(shared))
}
