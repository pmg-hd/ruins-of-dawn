//! Adaptive score, composed and played with the Tono engine. It follows what happens to Kaia instead of looping one track.
use crate::types::Music;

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

/// Short musical answers to something that just happened, in the key and on the beat of the current piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sting { Checkpoint, Gem, Secret, PuzzleSolved, EnemyDown, FightWon, NarrowEscape, BossPhase, Death, Relic }
