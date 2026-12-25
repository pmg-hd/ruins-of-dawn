//! Player options and progress, kept in the per-user folder of the platform.
use crate::{game::Stats, i18n::Lang, render::Quality};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SENSITIVITY: (f32, f32) = (0.3, 2.5);

/// A run in progress: what it takes to go on from its last checkpoint.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub checkpoint: u32,
    pub gems: u32,
    pub secrets: u32,
    pub medkits: u32,
    /// Items that are no longer in the world.
    pub taken: Vec<u32>,
    pub stats: Stats,
    /// When the player went to another app in the middle of the game, in seconds since 1970.
    pub left: Option<u64>,
}

/// Buttons on a touch screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TouchLayout {
    /// Only those that help right now.
    #[default]
    Minimal,
    Full,
}
/// When the movement stick of a touch screen is drawn. It works the same either way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum StickView {
    #[default]
    Hidden,
    WhenTouched,
    Always,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub lang: Lang,
    pub quality: Quality,
    /// 0..1.
    pub music: f32,
    /// 0..1.
    pub sfx: f32,
    pub sensitivity: f32,
    pub invert_y: bool,
    pub touch: TouchLayout,
    pub stick: StickView,
    /// The player has found the invisible stick; it is shown until then.
    pub stick_known: bool,
    /// Offered as "Continue" on the title screen.
    pub run: Option<Run>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::En,
            quality: Quality::High,
            music: 0.7,
            sfx: 0.85,
            sensitivity: 1.0,
            invert_y: false,
            touch: TouchLayout::default(),
            stick: StickView::default(),
            stick_known: false,
            run: None,
        }
    }
}

/// On-disk form: every field is optional so that old and damaged files still load.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    lang: Option<String>,
    quality: Option<String>,
    music: Option<f32>,
    sfx: Option<f32>,
    sensitivity: Option<f32>,
    invert_y: Option<bool>,
    touch: Option<String>,
    stick: Option<String>,
    stick_known: Option<bool>,
    run: Option<Run>,
    /// All that the first versions kept of a run.
    #[serde(skip_serializing)]
    checkpoint: Option<u32>,
}

const QUALITIES: [(&str, Quality); 3] = [
    ("low", Quality::Low),
    ("medium", Quality::Medium),
    ("high", Quality::High),
];
const LAYOUTS: [(&str, TouchLayout); 2] = [
    ("minimal", TouchLayout::Minimal),
    ("full", TouchLayout::Full),
];
const STICKS: [(&str, StickView); 3] = [
    ("hidden", StickView::Hidden),
    ("touched", StickView::WhenTouched),
    ("always", StickView::Always),
];
fn name_of<T: PartialEq>(names: &[(&str, T)], value: T) -> Option<String> {
    let found = names.iter().find(|(_, v)| *v == value);
    found.map(|(n, _)| n.to_string())
}
/// `now` when the name is missing or unknown.
fn by_name<T: Copy>(names: &[(&str, T)], name: Option<String>, now: T) -> T {
    let found = name.and_then(|n| names.iter().find(|(k, _)| *k == n));
    found.map_or(now, |(_, v)| *v)
}

impl Settings {
    fn to_json(&self) -> String {
        let stored = Stored {
            lang: Some(self.lang.code().into()),
            quality: name_of(&QUALITIES, self.quality),
            music: Some(self.music),
            sfx: Some(self.sfx),
            sensitivity: Some(self.sensitivity),
            invert_y: Some(self.invert_y),
            touch: name_of(&LAYOUTS, self.touch),
            stick: name_of(&STICKS, self.stick),
            stick_known: Some(self.stick_known),
            run: self.run.clone(),
            checkpoint: None,
        };
        serde_json::to_string_pretty(&stored).unwrap_or_default()
    }
    /// Values missing from `json` keep their current value.
    fn merge_json(&mut self, json: &str) {
        let Ok(s) = serde_json::from_str::<Stored>(json) else {
            return;
        };
        let volume = |v: f32| v.clamp(0.0, 1.0);
        self.lang = s
            .lang
            .and_then(|c| Lang::from_code(&c))
            .unwrap_or(self.lang);
        self.quality = by_name(&QUALITIES, s.quality, self.quality);
        self.touch = by_name(&LAYOUTS, s.touch, self.touch);
        self.stick = by_name(&STICKS, s.stick, self.stick);
        self.stick_known = s.stick_known.unwrap_or(self.stick_known);
        self.music = s.music.map_or(self.music, volume);
        self.sfx = s.sfx.map_or(self.sfx, volume);
        self.sensitivity = s
            .sensitivity
            .unwrap_or(self.sensitivity)
            .clamp(SENSITIVITY.0, SENSITIVITY.1);
        self.invert_y = s.invert_y.unwrap_or(self.invert_y);
        let first_versions = |checkpoint| Run {
            checkpoint,
            ..Default::default()
        };
        self.run = s.run.or(s.checkpoint.map(first_versions));
    }

    /// Applies the saved options, if any.
    pub fn load(&mut self) -> bool {
        let json = path().and_then(|p| std::fs::read_to_string(p).ok());
        json.is_some_and(|j| {
            self.merge_json(&j);
            true
        })
    }
    pub fn save(&self) {
        let Some(path) = path() else { return };
        // Written aside first: the process may end halfway.
        let draft = path.with_extension("tmp");
        let written =
            std::fs::write(&draft, self.to_json()).and_then(|()| std::fs::rename(&draft, &path));
        if let Err(e) = written {
            eprintln!("options not saved to {}: {e}", path.display());
        }
    }
}

fn path() -> Option<PathBuf> {
    sdl3::filesystem::get_pref_path("RuinsOfDawn", "ruins-of-dawn")
        .ok()
        .map(|p| p.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let a = Settings {
            lang: Lang::Es,
            quality: Quality::Low,
            music: 0.25,
            sfx: 0.0,
            sensitivity: 1.7,
            invert_y: true,
            touch: TouchLayout::Full,
            stick: StickView::WhenTouched,
            stick_known: true,
            run: Some(Run {
                checkpoint: 3,
                gems: 12,
                taken: vec![0, 4, 9],
                left: Some(1_800_000_000),
                ..Default::default()
            }),
        };
        let mut b = Settings::default();
        b.merge_json(&a.to_json());
        assert_eq!(a, b);
    }

    /// The file of a version from before `run` and the touch options.
    #[test]
    fn old_files_keep_the_options_and_the_checkpoint() {
        let mut s = Settings::default();
        s.merge_json(
            r#"{"lang":"es","quality":"medium","music":0.3,"invert_y":true,"checkpoint":4}"#,
        );
        let run = Run {
            checkpoint: 4,
            ..Default::default()
        };
        let old = Settings {
            lang: Lang::Es,
            quality: Quality::Medium,
            music: 0.3,
            invert_y: true,
            run: Some(run),
            ..Default::default()
        };
        assert_eq!(s, old);
        assert!(!s.to_json().contains("\"checkpoint\": null"));
        s.merge_json(r#"{"checkpoint":2,"run":{"checkpoint":7}}"#);
        assert_eq!(s.run.map(|r| r.checkpoint), Some(7));
    }

    #[test]
    fn damaged_files_are_harmless() {
        let mut s = Settings::default();
        s.merge_json("not json");
        s.merge_json(r#"{"lang":"xx","quality":"ultra","music":9,"sensitivity":-4,"touch":"none","stick":"x"}"#);
        assert_eq!(
            s,
            Settings {
                music: 1.0,
                sensitivity: SENSITIVITY.0,
                ..Default::default()
            }
        );
    }
}
