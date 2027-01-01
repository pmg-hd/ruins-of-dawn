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
    /// The port city between the desert and the ice: people instead of statues, and a ship to catch.
    Harbour,
    /// A separate expedition among the tombs of the eastern desert.
    Necropolis,
    Canopy,
    Pass,
    Roots,
    Mine,
    Basalt,
    Orrery,
    Lagoon,
    Keep,
    /// Optional free play. Kept outside the journey, stamps and sun totals.
    Home,
}

impl Chapter {
    pub const ALL: [Self; 12] = [Self::Prologue, Self::Court, Self::Harbour, Self::Necropolis, Self::Canopy, Self::Pass, Self::Roots, Self::Mine, Self::Basalt, Self::Orrery, Self::Lagoon, Self::Keep];

    /// The parts of the level can be visited in any order: no checkpoint lies "before" another one.
    pub fn open(self) -> bool {
        self != Self::Prologue
    }
    /// Texts of the card it opens with: when or which, and the name.
    pub fn card(self) -> [&'static str; 2] {
        match self {
            Self::Home => ["home.region", "home.title"],
            Self::Canopy => ["destination.01.region", "destination.01.title"],
            Self::Pass => ["destination.04.region", "destination.04.title"],
            Self::Roots => ["destination.10.region", "destination.10.title"],
            Self::Mine => ["destination.06.region", "destination.06.title"],
            Self::Keep => ["destination.07.region", "destination.07.title"],
            Self::Lagoon => ["destination.05.region", "destination.05.title"],
            Self::Orrery => ["destination.09.region", "destination.09.title"],
            Self::Basalt => ["destination.08.region", "destination.08.title"],
            Self::Prologue => ["ui.chapter.prologue", "ui.chapter.prologue_name"],
            Self::Court => ["ui.chapter.court", "ui.chapter.court_name"],
            Self::Necropolis => ["destination.03.region", "destination.03.title"],
            Self::Harbour => ["ui.chapter.harbour", "ui.chapter.harbour_name"],
        }
    }
    /// Title and text of the screen after its last step.
    pub fn ending(self) -> [&'static str; 2] {
        match self {
            Self::Home => ["home.title", "home.region"],
            Self::Canopy => ["destination.01.relic", "ui.ending.canopy"],
            Self::Pass => ["destination.04.relic", "ui.ending.pass"],
            Self::Roots => ["destination.10.relic", "ui.ending.roots"],
            Self::Mine => ["destination.06.relic", "ui.ending.mine"],
            Self::Keep => ["destination.07.relic", "ui.ending.keep"],
            Self::Lagoon => ["destination.05.relic", "ui.ending.lagoon"],
            Self::Orrery => ["destination.09.relic", "ui.ending.orrery"],
            Self::Basalt => ["destination.08.relic", "ui.ending.basalt"],
            Self::Prologue => ["ui.ending.title", "ui.ending.text"],
            Self::Court => ["ui.ending.court_title", "ui.ending.court_text"],
            Self::Necropolis => ["destination.03.relic", "ui.ending.noon"],
            Self::Harbour => ["ui.ending.harbour_title", "ui.ending.harbour_text"],
        }
    }
    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "home" => Some(Self::Home),
            "canopy" => Some(Self::Canopy),
            "pass" => Some(Self::Pass),
            "roots" => Some(Self::Roots),
            "mine" => Some(Self::Mine),
            "keep" => Some(Self::Keep),
            "lagoon" => Some(Self::Lagoon),
            "orrery" => Some(Self::Orrery),
            "basalt" => Some(Self::Basalt),
            "prologue" => Some(Self::Prologue),
            "court" => Some(Self::Court),
            "necropolis" => Some(Self::Necropolis),
            "harbour" => Some(Self::Harbour),
            _ => None,
        }
    }
}

/// The level that the tools for looking at one show: `CHAPTER=court`.
#[cfg(test)]
pub fn tested() -> Chapter {
    std::env::var("CHAPTER").ok().and_then(|c| Chapter::from_code(&c)).unwrap_or_default()
}
