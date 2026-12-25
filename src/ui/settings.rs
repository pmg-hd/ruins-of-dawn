//! Player options and progress, kept in the per-user folder of the platform.
use crate::{i18n::Lang, render::Quality};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SENSITIVITY: (f32, f32) = (0.3, 2.5);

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
    /// Last checkpoint reached, offered as "Continue" on the title screen.
    pub checkpoint: Option<u32>,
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
            checkpoint: None,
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
    checkpoint: Option<u32>,
}

const QUALITIES: [(&str, Quality); 3] = [
    ("low", Quality::Low),
    ("medium", Quality::Medium),
    ("high", Quality::High),
];

impl Settings {
    fn to_json(&self) -> String {
        let quality = QUALITIES
            .iter()
            .find(|(_, q)| *q == self.quality)
            .map(|(n, _)| n.to_string());
        let stored = Stored {
            lang: Some(self.lang.code().into()),
            quality,
            music: Some(self.music),
            sfx: Some(self.sfx),
            sensitivity: Some(self.sensitivity),
            invert_y: Some(self.invert_y),
            checkpoint: self.checkpoint,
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
        let quality = s
            .quality
            .and_then(|n| QUALITIES.iter().find(|(k, _)| *k == n));
        self.quality = quality.map_or(self.quality, |(_, q)| *q);
        self.music = s.music.map_or(self.music, volume);
        self.sfx = s.sfx.map_or(self.sfx, volume);
        self.sensitivity = s
            .sensitivity
            .unwrap_or(self.sensitivity)
            .clamp(SENSITIVITY.0, SENSITIVITY.1);
        self.invert_y = s.invert_y.unwrap_or(self.invert_y);
        self.checkpoint = s.checkpoint;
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
        if let Err(e) = std::fs::write(&path, self.to_json()) {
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
            checkpoint: Some(3),
        };
        let mut b = Settings::default();
        b.merge_json(&a.to_json());
        assert_eq!(a, b);
    }

    #[test]
    fn damaged_files_are_harmless() {
        let mut s = Settings::default();
        s.merge_json("not json");
        s.merge_json(r#"{"lang":"xx","quality":"ultra","music":9,"sensitivity":-4}"#);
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
