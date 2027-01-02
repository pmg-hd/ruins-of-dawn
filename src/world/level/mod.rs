//! The levels as data. The sections of the prologue are laid out along +Z; heights and depths live next to the code that uses them.
pub mod build;
pub mod cover;
pub mod decor;
pub mod parts;
pub mod props;
pub mod scene;
pub mod shapes;
pub mod sky;

mod gears;
pub mod heights;
pub(crate) mod canopy;
mod craft;
mod inscription;
pub(crate) mod pass;
pub(crate) mod roots;
pub(crate) mod mine;
pub(crate) mod keep;
pub(crate) mod lagoon;
pub(crate) mod orrery;
pub(crate) mod basalt;
mod cloth;
pub(crate) mod loose;
pub(crate) mod trinkets;
pub(crate) mod wares;
mod abyss;
pub mod skirmish;
mod wadi;
mod arena;
#[cfg(test)]
mod bot;
#[cfg(test)]
mod reach;
mod clearing;
mod cliffs;
pub mod court;
pub mod harbour;
pub(crate) mod home;
pub mod necropolis;
#[cfg(test)]
mod gaps;
mod land;
pub mod round;
mod seals;
mod temple;
mod town;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod views;

use crate::chapter::Chapter;
use build::{Builder, Flag, Level, Rules};

pub fn build(chapter: Chapter) -> Level {
    let mut b = Builder::default();
    b.level.chapter = chapter;
    match chapter {
        Chapter::Canopy => canopy::build(&mut b),
        Chapter::Pass => pass::build(&mut b),
        Chapter::Roots => roots::build(&mut b),
        Chapter::Mine => mine::build(&mut b),
        Chapter::Keep => keep::build(&mut b),
        Chapter::Lagoon => lagoon::build(&mut b),
        Chapter::Orrery => orrery::build(&mut b),
        Chapter::Basalt => basalt::build(&mut b),
        Chapter::Prologue => prologue(&mut b),
        Chapter::Court => court::build(&mut b),
        Chapter::Home => home::build(&mut b),
        Chapter::Harbour => harbour::build(&mut b),
        Chapter::Necropolis => necropolis::build(&mut b),
    }
    b.finish()
}

fn prologue(b: &mut Builder) {
    b.level.rules = Rules {
        joins: vec![(vec![Flag::WestSeal, Flag::EastSeal], Flag::DoorOpen)],
        plates: Some((Flag::PlatesHeld, Some(Flag::PuzzleSolved))),
        relic: Some(Flag::BossWon),
        objective: "objective.cross_cliffs",
        seed: None,
    };
    cliffs::build(b);
    clearing::build(b);
    land::build(b);
    temple::build(b);
    abyss::build(b);
    arena::build(b);
}
