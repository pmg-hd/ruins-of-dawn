//! The chapters of the story. Each one is a level of its own; what differs between them besides the place is listed here.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chapter {
    /// The climb to the Heart of Dawn, told as a memory. It teaches the moves.
    #[default]
    Prologue,
    /// The sunken court: a hub without hints, where the player finds out how to go on.
    Court,
}

impl Chapter {
    pub const ALL: [Self; 2] = [Self::Prologue, Self::Court];

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
    /// The parts of the level can be visited in any order: no checkpoint lies "before" another one.
    pub fn open(self) -> bool {
        self != Self::Prologue
    }
    /// Texts of the card it opens with: when or which, and the name.
    pub fn card(self) -> [&'static str; 2] {
        match self {
            Self::Prologue => ["ui.chapter.prologue", "ui.chapter.prologue_name"],
            Self::Court => ["ui.chapter.court", "ui.chapter.court_name"],
        }
    }
    /// Title and text of the screen after its last step.
    pub fn ending(self) -> [&'static str; 2] {
        match self {
            Self::Prologue => ["ui.ending.title", "ui.ending.text"],
            Self::Court => ["ui.ending.court_title", "ui.ending.court_text"],
        }
    }
    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "prologue" => Some(Self::Prologue),
            "court" => Some(Self::Court),
            _ => None,
        }
    }
}

/// The level that the tools for looking at one show: `CHAPTER=court`.
#[cfg(test)]
pub fn tested() -> Chapter {
    std::env::var("CHAPTER").ok().and_then(|c| Chapter::from_code(&c)).unwrap_or_default()
}
