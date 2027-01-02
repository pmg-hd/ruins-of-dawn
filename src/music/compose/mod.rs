//! Writes and records the score. Runs only in tests: the game ships the result in `assets/music`.
//!
//! A level's music is one file in `themes`; docs/ARCHITECTURE.md tells how to write, hear and check it.
mod alike;
mod bake;
mod band;
mod check;
mod cues;
mod parts;
mod render;
mod score;
mod shared;
mod stage;
mod themes;

use super::Theme;

/// What is recorded together: the music of a level, or what all levels share.
pub type Part = Option<Theme>;

/// The parts that `MUSIC_THEME` picks: names with commas in between, `shared` for the common one. All of them if it is not set.
fn parts_asked_for() -> Vec<Part> {
    let all = [None].into_iter().chain(Theme::ALL.map(Some));
    let Ok(names) = std::env::var("MUSIC_THEME") else { return all.collect() };
    let asked: Vec<Part> = all.filter(|p| names.split(',').any(|n| n.trim() == name(*p))).collect();
    assert_eq!(asked.len(), names.split(',').count(), "MUSIC_THEME={names}: there are shared, {}", Theme::ALL.map(Theme::name).join(", "));
    asked
}
fn name(part: Part) -> &'static str {
    part.map_or("shared", Theme::name)
}

/// Pieces of a part, and whether they are more than stand-ins.
fn written(part: Part) -> (Vec<score::Piece>, bool) {
    match part {
        None => (shared::all(), true),
        Some(theme) => {
            let suite = themes::of(theme);
            (suite.pieces, suite.written)
        }
    }
}
fn cues(part: Part, pieces: &[score::Piece]) -> Vec<cues::Draft> {
    if part.is_none() { cues::shared(pieces) } else { cues::of_level(pieces) }
}
