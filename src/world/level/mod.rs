//! The whole level as data. Sections are laid out along +Z; heights and depths live next to the code that uses them.
pub mod build;
pub mod cover;
pub mod decor;
pub mod parts;
pub mod props;
pub mod scene;
pub mod shapes;
pub mod sky;

mod abyss;
mod arena;
#[cfg(test)]
mod bot;
mod clearing;
mod cliffs;
#[cfg(test)]
mod gaps;
mod seals;
mod temple;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod views;

use build::{Builder, Level};

pub fn build() -> Level {
    let mut b = Builder::default();
    cliffs::build(&mut b);
    clearing::build(&mut b);
    temple::build(&mut b);
    abyss::build(&mut b);
    arena::build(&mut b);
    b.finish()
}
