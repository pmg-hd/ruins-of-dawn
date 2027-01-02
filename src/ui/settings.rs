//! Player options and progress, kept in the per-user folder of the platform.
use crate::{
    chapter::Chapter,
    game::Stats,
    types::{CameraMotion, SprintMode},
    i18n::Lang,
    render::{Ink, Quality, Tuning},
    world::level::build::Flag,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use super::expeditions::{Passport, Slot};

pub const SENSITIVITY: (f32, f32) = (0.3, 2.5);
/// Size of the rendered picture relative to the window.
pub const SCALE: (f32, f32) = (0.5, 1.5);
pub const SCALE_STEP: f32 = 0.05;
/// Size of the touch buttons relative to the design.
pub const TOUCH_SIZE: (f32, f32) = (0.8, 1.25);
/// Fainter buttons could not be found any more.
pub const TOUCH_OPACITY: (f32, f32) = (0.3, 1.0);
/// Frames per second; 0 = no limit.
pub const LIMITS: [u32; 6] = [30, 60, 90, 120, 144, 0];

/// A run in progress: what it takes to go on from its last checkpoint.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run {
    pub chapter: Chapter,
    /// Geometry version, independent of the atlas format.
    pub layout: u8,
    /// Known waystones in an open expedition.
    pub visited: Vec<u32>,
    /// Defeated crew, indexed by the chapter's stable spawn manifest.
    pub defeated: u64,
    pub(crate) pocket: Option<crate::enemies::Pocket>,
    /// What has been achieved, in chapters without an order.
    pub deeds: Vec<Flag>,
    pub checkpoint: u32,
    pub gems: u32,
    pub secrets: u32,
    pub medkits: u32,
    /// For the blunderbuss.
    pub loads: u32,
    /// Items that are no longer in the world.
    pub taken: Vec<u32>,
    /// Started over from nothing: a place that was cleared before plays out as it did the first time.
    pub anew: bool,
    pub stats: Stats,
    /// When the player went to another app in the middle of the game, in seconds since 1970.
    pub left: Option<u64>,
}

impl Run {
    /// There is something to go on with.
    pub fn begun(&self) -> bool {
        self.checkpoint > 0 || !self.deeds.is_empty() || !self.taken.is_empty()
    }
}

/// Where the window was when it was last a window; its middle also tells the monitor for full screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    #[serde(default)]
    pub maximized: bool,
}

/// What the picture looks like and how it gets to the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Video {
    pub fullscreen: bool,
    pub vsync: bool,
    /// One of `LIMITS`.
    pub limit: u32,
    pub show_fps: bool,
    pub quality: Quality,
    /// Individual choices that differ from the preset.
    pub tuning: Tuning,
    /// One more of them, which the renderer keeps apart.
    pub occlusion: Option<bool>,
}
impl Default for Video {
    fn default() -> Self {
        let phone = cfg!(target_os = "android");
        Self {
            fullscreen: true,
            vsync: true,
            // Many phones refresh at 90 or 120 Hz. The game would follow, and pay for it with heat and battery.
            limit: match phone {
                true if crate::gpu::small_memory() => 30,
                true => 60,
                false => 0,
            },
            show_fps: false,
            quality: match phone {
                true if crate::gpu::small_memory() => Quality::Lowest,
                true => Quality::Medium,
                false => Quality::High,
            },
            tuning: Tuning::default(),
            occlusion: None,
        }
    }
}
/// What is in force: the player's choice or else what `render::Settings::preset` says.
impl Video {
    pub fn is_custom(&self) -> bool {
        self.tuning != Tuning::default() || self.occlusion.is_some()
    }
    /// `side`: the shorter side of the window in pixels.
    pub fn scale(&self, side: f32) -> f32 {
        self.tuning.scale.unwrap_or_else(|| self.preset_scale(side))
    }
    fn preset_scale(&self, side: f32) -> f32 {
        let (scale, limit) = match self.quality {
            Quality::Lowest => (0.6, 432.0),
            Quality::Low => (0.67, 600.0),
            Quality::Medium => (0.8, 864.0),
            Quality::High => (1.0f32, 1440.0),
            Quality::Ultra => (1.0, 2160.0),
        };
        scale.min(limit / side.max(1.0))
    }
    pub fn shadows(&self) -> Quality {
        self.tuning.shadows.unwrap_or(self.quality)
    }
    pub fn water(&self) -> Quality {
        self.tuning.water.unwrap_or(self.quality)
    }
    pub fn grass(&self) -> Quality {
        self.tuning.grass.unwrap_or(self.quality)
    }
    /// Low is the least there is.
    pub fn geometry(&self) -> Quality {
        self.tuning.geometry.unwrap_or(self.quality).max(Quality::Low)
    }
    pub fn antialiasing(&self) -> bool {
        self.tuning
            .antialiasing
            .unwrap_or(self.quality > Quality::Low)
    }
    pub fn occlusion(&self) -> bool {
        self.occlusion.unwrap_or(self.quality >= Quality::High)
    }
    pub fn shafts(&self) -> bool {
        self.tuning.shafts.unwrap_or(self.quality > Quality::Low)
    }

    pub fn ink(&self) -> Ink {
        self.tuning.ink.unwrap_or(Ink::of(self.quality))
    }

    // A choice that agrees with the preset is none, so that undoing a change brings the preset back.
    pub fn set_quality(&mut self, q: Quality) {
        (self.quality, self.tuning, self.occlusion) = (q, Tuning::default(), None);
    }
    pub fn set_scale(&mut self, scale: f32, side: f32) {
        // The preset lies between two steps on most screens and takes the place of the nearer one.
        let notch = |scale: f32| (scale / SCALE_STEP).round();
        let differs = notch(scale) != notch(self.preset_scale(side));
        self.tuning.scale = differs.then_some(scale);
    }
    pub fn set_shadows(&mut self, q: Quality) {
        self.tuning.shadows = (q != self.quality).then_some(q);
    }
    pub fn set_water(&mut self, q: Quality) {
        self.tuning.water = (q != self.quality).then_some(q);
    }
    pub fn set_grass(&mut self, q: Quality) {
        self.tuning.grass = (q != self.quality).then_some(q);
    }
    pub fn set_ink(&mut self, ink: Ink) {
        self.tuning.ink = (ink != Ink::of(self.quality)).then_some(ink);
    }
    pub fn set_geometry(&mut self, q: Quality) {
        self.tuning.geometry = (q != self.quality.max(Quality::Low)).then_some(q);
    }
    pub fn toggle_antialiasing(&mut self) {
        let on = !self.antialiasing();
        self.tuning.antialiasing = (on != (self.quality > Quality::Low)).then_some(on);
    }
    pub fn toggle_occlusion(&mut self) {
        let on = !self.occlusion();
        self.occlusion = (on != (self.quality >= Quality::High)).then_some(on);
    }
    pub fn toggle_shafts(&mut self) {
        let on = !self.shafts();
        self.tuning.shafts = (on != (self.quality > Quality::Low)).then_some(on);
    }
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
/// Size of subtitles and hints.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TextSize {
    #[default]
    Normal,
    Large,
    Huge,
}
impl TextSize {
    pub fn factor(self) -> f32 {
        match self {
            TextSize::Normal => 1.0,
            TextSize::Large => 1.25,
            TextSize::Huge => 1.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub lang: Lang,
    pub clothes: crate::character::Clothes,
    pub video: Video,
    /// `None` until the game has run in a window.
    pub window: Option<Placement>,
    /// Volumes are 0..1.
    pub music: f32,
    pub sfx: f32,
    pub voice: f32,
    pub subtitles: TextSize,
    pub sensitivity: f32,
    pub invert_y: bool,
    pub sprint: SprintMode,
    /// Triggers, light, sound and fine vibration of a DualSense.
    pub dualsense: bool,
    pub touch: TouchLayout,
    pub touch_size: f32,
    pub touch_opacity: f32,
    pub stick: StickView,
    /// The player has found the invisible stick; it is shown until then.
    pub stick_known: bool,
    /// Offered as "Continue" on the title screen.
    pub run: Option<Run>,
    /// The runs of the other chapters she has been to, one each.
    pub shelf: Vec<Run>,
    /// She has won it from the captain once, and keeps it in every chapter from then on.
    pub blunderbuss: bool,
    pub(crate) home: super::home::Album,
    pub(crate) passport: Passport,
    pub(crate) other_slots: Vec<Slot>,
    /// A failed migration backup must never be overwritten by autosave.
    pub(crate) unbacked: bool,
    /// A playtest never reads or changes the player's settings file. Cloned on reload, never serialized.
    pub(crate) session_only: bool,
    pub(crate) reduced_motion: bool,
    pub camera_motion: CameraMotion,
    /// The soft parts of Kaia's body move on their own.
    pub body_physics: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::En,
            clothes: Default::default(),
            video: Video::default(),
            window: None,
            music: 0.7,
            sfx: 0.85,
            voice: 0.85,
            subtitles: TextSize::default(),
            sensitivity: 1.0,
            invert_y: false,
            sprint: SprintMode::Hold,
            dualsense: true,
            touch: TouchLayout::default(),
            touch_size: 1.0,
            touch_opacity: 1.0,
            stick: StickView::default(),
            stick_known: false,
            run: None,
            blunderbuss: false,
            shelf: vec![],
            home: Default::default(),
            passport: Passport::default(),
            unbacked: false,
            session_only: false,
            other_slots: vec![],
            reduced_motion: false,
            camera_motion: CameraMotion::default(),
            body_physics: true,
        }
    }
}

const QUALITIES: [(&str, Quality); 5] = [
    ("lowest", Quality::Lowest),
    ("low", Quality::Low),
    ("medium", Quality::Medium),
    ("high", Quality::High),
    ("ultra", Quality::Ultra),
];
const INKS: [(&str, Ink); 3] = [
    ("off", Ink::Off),
    ("soft", Ink::Soft),
    ("full", Ink::Full),
];
const LAYOUTS: [(&str, TouchLayout); 2] = [
    ("minimal", TouchLayout::Minimal),
    ("full", TouchLayout::Full),
];
const SPRINT_MODES: [(&str, SprintMode); 3] = [
    ("hold", SprintMode::Hold),
    ("toggle", SprintMode::Toggle),
    ("off", SprintMode::Off),
];
const CAMERA_MOTIONS: [(&str, CameraMotion); 3] = [
    ("off", CameraMotion::Off),
    ("subtle", CameraMotion::Subtle),
    ("full", CameraMotion::Full),
];
const STICKS: [(&str, StickView); 3] = [
    ("hidden", StickView::Hidden),
    ("touched", StickView::WhenTouched),
    ("always", StickView::Always),
];
const TEXT_SIZES: [(&str, TextSize); 3] = [
    ("normal", TextSize::Normal),
    ("large", TextSize::Large),
    ("huge", TextSize::Huge),
];
fn name_of<T: PartialEq>(names: &[(&'static str, T)], value: T) -> Option<&'static str> {
    names.iter().find(|(_, v)| *v == value).map(|(n, _)| *n)
}

/// The file as it was read. Whatever is missing or makes no sense is `None`, one value at a time.
struct Stored(Map<String, Value>);
impl Stored {
    fn get<T: DeserializeOwned>(&mut self, key: &str) -> Option<T> {
        serde_json::from_value(self.0.remove(key)?).ok()
    }
    fn number(&mut self, key: &str, (min, max): (f32, f32)) -> Option<f32> {
        self.get::<f32>(key).map(|v| v.clamp(min, max))
    }
    fn named<T: Copy>(&mut self, key: &str, names: &[(&str, T)]) -> Option<T> {
        let name = self.get::<String>(key)?;
        names.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

impl Settings {
    fn to_json(&self) -> String {
        let v = &self.video;
        let named = |q: Option<Quality>| q.and_then(|q| name_of(&QUALITIES, q));
        // 0.7 instead of 0.699999988, for whoever opens the file.
        let round = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
        let all = json!({
            "lang": self.lang.code(),
            "fullscreen": v.fullscreen,
            "window": self.window,
            "vsync": v.vsync,
            "fps_limit": v.limit,
            "show_fps": v.show_fps,
            "quality": named(Some(v.quality)),
            "render_scale": v.tuning.scale.map(round),
            "shadows": named(v.tuning.shadows),
            "antialiasing": v.tuning.antialiasing,
            "occlusion": v.occlusion,
            "grass": named(v.tuning.grass),
            "water": named(v.tuning.water),
            "light_shafts": v.tuning.shafts,
            "outlines": v.tuning.ink.and_then(|i| name_of(&INKS, i)),
            "geometry": named(v.tuning.geometry),
            "music": round(self.music),
            "sfx": round(self.sfx),
            "voice": round(self.voice),
            "subtitles": name_of(&TEXT_SIZES, self.subtitles),
            "sensitivity": round(self.sensitivity),
            "invert_y": self.invert_y,
            "sprint": name_of(&SPRINT_MODES, self.sprint),
            "dualsense": self.dualsense,
            "touch": name_of(&LAYOUTS, self.touch),
            "touch_size": round(self.touch_size),
            "touch_opacity": round(self.touch_opacity),
            "stick": name_of(&STICKS, self.stick),
            "stick_known": self.stick_known,
            "run": self.run,
            "shelf": self.shelf,
            "captain_beaten": self.blunderbuss,
            "home": self.home,
            "passport": self.passport,
            "other_slots": self.other_slots,
            "reduced_motion": self.reduced_motion,
            "camera_motion": name_of(&CAMERA_MOTIONS, self.camera_motion),
            "body_physics": self.body_physics,
            "clothes": self.clothes,
        });
        serde_json::to_string_pretty(&all).unwrap_or_default()
    }
    /// Values missing from `json` keep their current value.
    fn merge_json(&mut self, json: &str) {
        let Ok(fields) = serde_json::from_str(json) else {
            return;
        };
        fn put<T>(to: &mut T, new: Option<T>) {
            if let Some(v) = new {
                *to = v;
            }
        }
        const VOLUME: (f32, f32) = (0.0, 1.0);
        let mut s = Stored(fields);
        put(
            &mut self.lang,
            s.get::<String>("lang").and_then(|c| Lang::from_code(&c)),
        );
        let v = &mut self.video;
        put(&mut v.fullscreen, s.get("fullscreen"));
        put(&mut v.vsync, s.get("vsync"));
        let limit = s.get("fps_limit").filter(|l| LIMITS.contains(l));
        put(&mut v.limit, limit);
        put(&mut v.show_fps, s.get("show_fps"));
        put(&mut v.quality, s.named("quality", &QUALITIES));
        v.tuning = Tuning {
            scale: s.number("render_scale", SCALE).or(v.tuning.scale),
            shadows: s.named("shadows", &QUALITIES).or(v.tuning.shadows),
            antialiasing: s.get("antialiasing").or(v.tuning.antialiasing),
            water: s.named("water", &QUALITIES).or(v.tuning.water),
            grass: s.named("grass", &QUALITIES).or(v.tuning.grass),
            shafts: s.get("light_shafts").or(v.tuning.shafts),
            ink: s.named("outlines", &INKS).or(v.tuning.ink),
            geometry: s.named("geometry", &QUALITIES).or(v.tuning.geometry),
        };
        v.occlusion = s.get("occlusion").or(v.occlusion);
        self.window = s.get("window").or(self.window);
        put(&mut self.music, s.number("music", VOLUME));
        put(&mut self.sfx, s.number("sfx", VOLUME));
        // The voice was part of the effects once.
        put(
            &mut self.voice,
            s.number("voice", VOLUME).or(Some(self.sfx)),
        );
        put(&mut self.subtitles, s.named("subtitles", &TEXT_SIZES));
        put(&mut self.sensitivity, s.number("sensitivity", SENSITIVITY));
        put(&mut self.invert_y, s.get("invert_y"));
        put(&mut self.sprint, s.named("sprint", &SPRINT_MODES));
        put(&mut self.dualsense, s.get("dualsense"));
        put(&mut self.touch, s.named("touch", &LAYOUTS));
        put(&mut self.touch_size, s.number("touch_size", TOUCH_SIZE));
        put(
            &mut self.touch_opacity,
            s.number("touch_opacity", TOUCH_OPACITY),
        );
        put(&mut self.stick, s.named("stick", &STICKS));
        put(&mut self.stick_known, s.get("stick_known"));
        put(&mut self.blunderbuss, s.get("captain_beaten"));
        // All that the first versions kept of a run.
        let first_versions = s.get("checkpoint").map(|checkpoint| Run {
            checkpoint,
            ..Default::default()
        });
        self.run = s.get("run").or(first_versions);
        // One by one: a chapter that this version does not know costs no other.
        let shelf = s.get::<Vec<Value>>("shelf").unwrap_or_default();
        self.shelf = shelf.into_iter().filter_map(|r| serde_json::from_value(r).ok()).collect();
        put(&mut self.reduced_motion, s.get("reduced_motion"));
        put(&mut self.camera_motion, s.named("camera_motion", &CAMERA_MOTIONS));
        put(&mut self.body_physics, s.get("body_physics"));
        put(&mut self.clothes, s.get("clothes"));
        let slots = s.get::<Vec<Value>>("other_slots").unwrap_or_default();
        self.other_slots = slots.into_iter().filter_map(|r| serde_json::from_value(r).ok()).collect();
        self.home = s.get("home").unwrap_or_default();
        self.passport = s.get("passport").unwrap_or_else(|| self.legacy_passport());
        self.passport.validate();
        self.migrate_marenza();
    }

    /// Makes `run` the one to go on with. The one of another chapter is kept aside.
    pub fn put_run(&mut self, run: Run) {
        self.shelf.retain(|r| r.chapter != run.chapter);
        let old = self.run.replace(run);
        self.shelve(old);
    }
    /// Keeps a run for later, without going on with it.
    pub fn shelve(&mut self, run: Option<Run>) {
        let Some(run) = run.filter(|r| self.run.as_ref().is_none_or(|now| now.chapter != r.chapter)) else { return };
        self.shelf.retain(|r| r.chapter != run.chapter);
        self.shelf.push(run);
    }
    pub fn run_of(&self, chapter: Chapter) -> Option<&Run> {
        self.run.iter().chain(&self.shelf).find(|r| r.chapter == chapter)
    }
    fn old_port(slot: &Value) -> bool {
        slot.get("run")
            .into_iter()
            .chain(slot["shelf"].as_array().into_iter().flatten())
            .any(|r| r["chapter"] == "harbour" && r["layout"].as_u64().unwrap_or_default() == 0)
            || slot["other_slots"].as_array().is_some_and(|v| v.iter().any(Self::old_port))
    }

    /// Applies the saved options, if any.
    pub fn load(&mut self) {
        if let Some(file) = self.path() {
            self.read_file(&file);
        }
    }
    fn read_file(&mut self, path: &std::path::Path) {
        let Ok(json) = std::fs::read_to_string(path) else { return };
        let fields = serde_json::from_str::<Value>(&json).unwrap_or_default();
        self.merge_json(&json);
        let legacy = fields.get("passport").is_none();
        let unknown = fields.get("run").is_some_and(|r| !r.is_null()) && self.run.is_none()
            || fields["shelf"].as_array().is_some_and(|a| a.len() > self.shelf.len())
            || fields["other_slots"].as_array().is_some_and(|a| a.len() > self.other_slots.len())
            || (!legacy && serde_json::from_value::<Passport>(fields["passport"].clone()).is_err());
        if Self::old_port(&fields) {
            let backup = path.with_extension("pre-bells.json");
            if !backup.exists()
                && let Err(e) = std::fs::copy(path, &backup)
            {
                self.unbacked = true;
                eprintln!("cannot back up Marenza save {}: {e}", path.display());
            }
        }
        if legacy || unknown {
            // Keep an exact copy, including fields unknown to this build.
            let backup = path.with_extension(if legacy { "pre-atlas.json" } else { "recovery.json" });
            if !backup.exists() && let Err(e) = std::fs::copy(path, &backup) {
                eprintln!("cannot back up save {}: {e}", path.display());
            }
            if unknown { eprintln!("unknown saved expedition in {}, check backup", path.display()); }
        }
    }
    pub fn save(&self) -> bool {
        let Some(path) = self.path() else { return self.session_only };
        self.write_file(&path)
    }
    fn write_file(&self, path: &std::path::Path) -> bool {
        if self.unbacked {
            return false;
        }
        // Written aside first: the process may end halfway.
        let draft = path.with_extension("tmp");
        let written =
            std::fs::write(&draft, self.to_json()).and_then(|()| std::fs::rename(&draft, path));
        if let Err(e) = written {
            eprintln!("options not saved to {}: {e}", path.display());
            return false;
        }
        true
    }
    fn path(&self) -> Option<PathBuf> {
        if self.session_only {
            return None;
        }
        crate::journal::folder().map(|p| p.join("settings.json"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn outfit_round_trip_and_migration() {
        use crate::character::{Clothes,Outfit};
        let mut s=super::Settings::default();
        s.merge_json(r#"{"sfx":0.3}"#);
        assert_eq!(s.clothes,Clothes::default());
        let mut loaded=super::Settings::default();
        for outfit in [Outfit::Winter, Outfit::Dive, Outfit::Reef] {
            s.clothes = Clothes { outfit, hat: outfit == Outfit::Winter, choker: true };
            let saved = s.to_json();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&saved).unwrap()["clothes"]["outfit"], outfit.key());
            loaded.merge_json(&saved);
            assert_eq!(loaded.clothes, s.clothes);
        }
        loaded.merge_json(r#"{"clothes":{"outfit":"unknown"},"sfx":0.5}"#);
        assert_eq!(loaded.clothes,s.clothes);
        assert_eq!(loaded.sfx,0.5);
    }

    use super::*;

    #[test]
    fn home_album_follows_the_slot_and_keeps_exact_sun_positions() {
        let mut s = Settings { session_only: true, ..Default::default() };
        // A save with no album and a mixture of exact IDs, duplicates and an old count.
        s.merge_json(r#"{"run":{"checkpoint":6,"taken":[69,69,78],"secrets":2}}"#);
        assert_eq!(s.home, Default::default());
        assert_eq!(s.visit().suns[0], 0b10001);
        let run = s.run.clone();
        // Older albums also kept the page of a list that no longer exists.
        let mut old = Settings { session_only: true, ..Default::default() };
        old.merge_json(r#"{"home":{"curios":5,"page":11,"bookmark":2}}"#);
        assert_eq!((old.home.curios, old.home.bookmark), (5, 2));
        s.home.curios = 0b101011;
        s.home.bookmark = 2;
        s.home.flight_ticks = Some(1452);
        s.home.targets = 4;
        s.home.punches = 94;
        let first = s.home.clone();
        s.new_slot();
        assert_eq!(s.home, Default::default());
        assert_eq!(s.visit().display, 0);
        assert_eq!(s.visit().suns, [0; 12]);
        s.put_run(Run { checkpoint: 1, taken: vec![22,63,63,77], ..Default::default() });
        s.home.curios = 4;
        let mut loaded = Settings { session_only: true, ..Default::default() };
        loaded.merge_json(&s.to_json());
        assert_eq!(loaded.home, s.home);
        assert_eq!(loaded.visit().suns[0], 0b01010);
        loaded.next_slot();
        assert_eq!(loaded.home, first);
        assert_eq!(loaded.visit().found, first.curios);
        assert_eq!(loaded.run, run);
        assert_eq!(loaded.visit().suns[0], 0b10001);
        loaded.next_slot();
        assert_eq!(loaded.home, s.home);
        assert!(loaded.path().is_none());
    }

    #[test]
    fn a_playtest_never_opens_a_profile_even_after_switching_slots_or_reloading() {
        let mut s = Settings { session_only: true, ..Default::default() };
        assert!(s.path().is_none());
        s.put_run(Run { chapter: Chapter::Harbour, checkpoint: 6, ..Default::default() });
        s.new_slot();
        assert!(s.path().is_none());
        s.next_slot();
        let restored = s.clone();
        assert!(restored.path().is_none());
        assert_eq!(restored.run.as_ref().unwrap().checkpoint, 6);
        assert!(!restored.to_json().contains("session_only"));
    }

    #[test]
    fn marenza_import_preserves_every_subset_and_never_uses_the_weapon_as_a_key() {
        use Flag::*;
        use crate::{
            player::{RADIUS, HEIGHT},
            types::{Vec3, vec3},
            ui::expeditions::sun_ids,
            world::{World, level, physics::Physics},
        };
        let mut ph = Physics::new();
        let mut world = World::from_level(level::build(Chapter::Harbour), &mut ph);
        assert_eq!(sun_ids(Chapter::Harbour), &[8, 18, 33]);
        for mask in 0..8 {
            let chains: Vec<_> =
                [TowerChain, StoreChain, GardenChain].into_iter().enumerate().filter(|(k, _)| mask & (1 << k) != 0).map(|(_, v)| v).collect();
            for (old, landing) in [(0, 0), (1, 1), (2, 2), (3, 3), (4, 2), (5, 2), (6, 6), (7, 7), (8, 8), (9, 9)] {
                let mut flags = chains.clone();
                if old >= 7 {
                    flags.push(ArsenalOpen);
                }
                if old == 9 {
                    flags.push(WharfWon);
                }
                let mut s = Settings::default();
                let taken: Vec<u32> = (0..48).filter(|i| i % 2 == 0).collect();
                let raw = json!({"captain_beaten":true, "run":{"chapter":"harbour","checkpoint":old,
                    "gems":47,"medkits":3,"loads":0,"deeds":flags,"taken":taken}});
                s.merge_json(&raw.to_string());
                let r = s.run.as_ref().unwrap();
                assert_eq!((r.layout, r.checkpoint, r.gems, r.medkits, r.loads, r.secrets), (1, landing, 47, 3, 0, 2));
                assert_eq!(r.taken, taken);
                world.renew();
                world.set_taken(&r.taken);
                world.restore_deeds(r.checkpoint, &r.deeds, &mut ph);
                ph.step(crate::game::STEP);
                let at = world.checkpoints[r.checkpoint as usize].pos;
                assert!(ph.capsule_free(at + Vec3::Y * 0.06, RADIUS, HEIGHT));
                assert!(ph.ray(at + Vec3::Y * 0.15, -Vec3::Y, 0.30).is_some());
                assert!(world.swim_surface(at).is_none());
                assert_eq!(world.taken(), taken);
                assert!(flags.iter().all(|f| world.achieved(*f)));
                let sign = ph.ray(vec3(-18., 8., 68.2), -Vec3::Y, 1.);
                assert!(sign.is_some(), "the blue sign stays open on the way back");
                assert!(flags.iter().all(|f| r.deeds.contains(f)));
                for f in [BoatDocked, PinTaken, ClockStopped, ArsenalOpen] {
                    assert_eq!(r.deeds.contains(&f), old >= 7 || mask == 7);
                }
                for f in [WharfWon, ShipReady] {
                    assert_eq!(r.deeds.contains(&f), old == 9);
                }
                assert!(!r.deeds.contains(&ThirdPage));
                let mut again = Settings::default();
                again.merge_json(&s.to_json());
                assert_eq!(again.run, s.run);
            }
        }
    }

    #[test]
    fn a_new_victory_interrupted_before_the_reward_gets_the_initial_load_once() {
        use Flag::*;
        let mut s = Settings::default();
        s.merge_json(r#"{"run":{"chapter":"harbour","layout":1,"checkpoint":9,"loads":0,"deeds":["WharfWon"]}}"#);
        let run = s.run.as_mut().unwrap();
        assert!(run.deeds.contains(&ShipReady) && s.blunderbuss);
        assert_eq!(run.loads, crate::types::Arsenal::FIRST);
        run.loads = 0;
        s.merge_json(&s.to_json());
        assert_eq!(s.run.unwrap().loads, 0);
    }

    #[test]
    fn the_bell_backup_precedes_conversion_in_all_slots() {
        use Flag::*;
        let dir = std::path::Path::new("target/marenza").join(format!("migrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let raw = json!({"run":{"chapter":"court","checkpoint":3},
          "shelf":[{"chapter":"harbour","checkpoint":74,"deeds":["GardenOpen"],"taken":[8,33]}],
          "other_slots":[{"run":{"chapter":"harbour","checkpoint":9,"loads":2,"deeds":["WharfWon"]},
          "passport":{"entries":{"harbour":{"stamp":"2026-09-30","best":97.75}}}}]})
        .to_string();
        std::fs::write(&path, &raw).unwrap();
        let mut s = Settings::default();
        s.read_file(&path);
        assert_eq!(std::fs::read_to_string(path.with_extension("pre-bells.json")).unwrap(), raw);
        let r = s.run_of(Chapter::Harbour).unwrap();
        assert_eq!((r.checkpoint, r.taken.as_slice()), (2, &[8, 33][..]));
        assert_eq!(r.deeds, [GardenOpen]);
        assert!(s.write_file(&path));
        s.next_slot();
        let r = s.run.as_ref().unwrap();
        assert_eq!((r.checkpoint, r.loads, r.layout), (9, 2, 1));
        assert!(r.deeds.contains(&ThirdPage) && r.deeds.contains(&ShipReady) && s.blunderbuss);
        assert_eq!(s.passport.entries[&Chapter::Harbour].best, Some(97.75));
    }

    #[test]
    fn noon_keeps_partial_load_local_and_preserves_the_port() {
        use crate::world::level::build::Flag::*;
        use crate::ui::expeditions::{sun_ids, suns};
        let mut s = Settings::default();
        assert!(s.departure(Chapter::Necropolis, true).is_none());
        s.merge_json(r#"{"run":{"chapter":"harbour","checkpoint":9,"layout":1,"loads":2,"deeds":["WharfWon","ShipReady"]},
            "passport":{"entries":{"prologue":{"stamp":"2026-09-30"}}},"blunderbuss":true}"#);
        let old = s.run.clone();
        let mut r = s.departure(Chapter::Necropolis, true).unwrap();
        assert_eq!(r.loads, 2);
        r.checkpoint = 4;
        r.deeds = vec![Turned, Shadow, JarTwo, JarThree];
        r.taken = vec![sun_ids(Chapter::Necropolis)[0]];
        s.put_run(r.clone());
        let dir = std::path::Path::new("target/levels").join(format!("save-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("noon.json");
        assert!(s.write_file(&path));
        let mut loaded = Settings::default();
        loaded.read_file(&path);
        assert_eq!(loaded.run_of(Chapter::Harbour), old.as_ref());
        assert!(loaded.blunderbuss);
        let next = loaded.departure(Chapter::Necropolis, false).unwrap();
        assert_eq!((next.pocket, next.deeds, next.checkpoint), (r.pocket, r.deeds, 4));
        assert_eq!(suns(&loaded, Chapter::Necropolis), (1, 2));
        assert!(!loaded.has_relic(Chapter::Necropolis));
    }

    #[test]
    fn atlas_migration_keeps_the_original_and_round_trips_two_slots() {
        use crate::ui::expeditions::{sun_ids, suns};
        let dir = std::path::Path::new("target/levels").join(format!("save-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let legacy = r#"{"lang":"es","run":{"chapter":"harbour","checkpoint":9,"deeds":["WharfWon"],"loads":4,"gems":13},"shelf":[{"chapter":"court","checkpoint":5,"taken":[2,4]}]}"#;
        std::fs::write(&path, legacy).unwrap();
        let mut s = Settings::default();
        s.read_file(&path);
        assert!(s.passport.unlocked() && s.blunderbuss);
        assert_eq!(s.lang, Lang::Es);
        assert_eq!(s.run_of(Chapter::Court).unwrap().taken, [2,4]);
        assert!(s.passport.cleared(Chapter::Court));
        assert!(!s.passport.cleared(Chapter::Harbour));
        let replay = s.departure(Chapter::Harbour, true).unwrap();
        assert_eq!((replay.checkpoint, replay.loads, replay.gems), (0,4,13));
        assert!(replay.deeds.contains(&Flag::WharfWon));
        s.passport.on_map = true;
        s.passport.focus = "09".into();
        s.passport.zoom = 1.7;
        s.passport.pan = crate::types::vec2(0.05, -0.08);
        s.passport.collapsed = true;
        s.reduced_motion = true;
        let first = s.passport.clone();
        s.new_slot();
        assert!(!s.passport.unlocked() && s.run.is_none() && s.shelf.is_empty() && !s.blunderbuss);
        assert!(s.departure(Chapter::Court,true).is_none());
        let ids = sun_ids(Chapter::Prologue);
        assert_eq!(Chapter::ALL.map(|c|sun_ids(c).len()),[5,5,3,2,2,2,2,2,2,4,2,2]);
        s.put_run(Run { taken: vec![ids[0],ids[0],ids[4]], checkpoint:10, ..Default::default() });
        s.lang = Lang::Es419;
        assert!(s.write_file(&path));
        let mut reloaded = Settings::default();
        reloaded.read_file(&path);
        assert_eq!(s, reloaded);
        assert!(!reloaded.passport.unlocked());
        assert_eq!(suns(&reloaded, Chapter::Prologue), (2,5));
        reloaded.next_slot();
        assert_eq!(reloaded.passport,first);
        assert!(reloaded.blunderbuss && reloaded.reduced_motion);
        assert_eq!(reloaded.lang,Lang::Es419);
        assert_eq!(reloaded.run.as_ref().unwrap().checkpoint,9);
        assert_eq!(std::fs::read_to_string(path.with_extension("pre-atlas.json")).unwrap(),legacy);
        reloaded.next_slot();
        assert_eq!(reloaded,s);
    }

    #[test]
    fn an_unknown_slot_keeps_its_neighbors_and_a_recovery_copy() {
        let dir = std::path::Path::new("target/levels").join(format!("save-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("future.json");
        let json = r#"{"passport":{},"other_slots":[{"run":{"checkpoint":4}},{"run":{"chapter":"unknown"}},{"run":{"checkpoint":6}}]}"#;
        std::fs::write(&path, json).unwrap();
        let mut s = Settings::default();
        s.read_file(&path);
        assert_eq!(s.other_slots.len(), 2);
        for id in [4, 6] {
            s.next_slot();
            assert_eq!(s.run.as_ref().unwrap().checkpoint, id);
        }
        assert!(s.write_file(&path));
        assert_eq!(std::fs::read_to_string(path.with_extension("recovery.json")).unwrap(), json);
    }

    #[test]
    fn only_a_canonical_clear_or_an_old_later_chapter_unlocks_the_map() {
        let mut s = Settings::default();
        s.merge_json(r#"{"run":{"checkpoint":10,"secrets":5},"shelf":[{"chapter":"unrecognized"}]}"#);
        assert!(!s.passport.unlocked());
        s.merge_json(r#"{"run":{"chapter":"court"},"shelf":[{"chapter":"prologue"}]}"#);
        assert!(s.passport.unlocked() && !s.passport.cleared(Chapter::Court));
        assert!(!s.passport.on_map);
        assert_eq!(s.passport.origin, Chapter::Court);
    }

    #[test]
    fn survives_a_round_trip() {
        let a = Settings {
            lang: Lang::Es,
            video: Video {
                fullscreen: false,
                vsync: false,
                limit: 144,
                show_fps: true,
                quality: Quality::Low,
                tuning: Tuning {
                    scale: Some(1.25),
                    shadows: Some(Quality::High),
                    antialiasing: Some(true),
                    grass: Some(Quality::Medium),
                    water: Some(Quality::High),
                    shafts: Some(true),
                    ink: Some(Ink::Soft),
                    geometry: Some(Quality::Ultra),
                },
                occlusion: Some(true),
            },
            window: Some(Placement {
                x: -1900,
                y: 40,
                w: 1600,
                h: 900,
                maximized: true,
            }),
            music: 0.25,
            sfx: 0.0,
            voice: 0.5,
            subtitles: TextSize::Huge,
            sensitivity: 1.7,
            sprint: SprintMode::Toggle,
            dualsense: false,
            camera_motion: CameraMotion::Subtle,
            body_physics: false,
            invert_y: true,
            touch: TouchLayout::Full,
            touch_size: 1.2,
            touch_opacity: 0.6,
            stick: StickView::WhenTouched,
            stick_known: true,
            blunderbuss: true,
            run: Some(Run {
                checkpoint: 3,
                gems: 12,
                taken: vec![0, 4, 9],
                left: Some(1_800_000_000),
                ..Default::default()
            }),
            shelf: vec![Run { chapter: Chapter::Court, checkpoint: 5, ..Default::default() }],
            ..Default::default()
        };
        for mut a in [a, Settings::default()] {
            for lang in Lang::ALL {
                a.lang = lang;
                let mut b = Settings::default();
                b.merge_json(&a.to_json());
                assert_eq!(a, b);
            }
        }
    }

    #[test]
    fn the_blunderbuss_belongs_to_whoever_has_beaten_the_captain() {
        let read = |json: &str| {
            let mut s = Settings::default();
            s.merge_json(json);
            s.blunderbuss
        };
        // One version gave it away before the fight was over.
        assert!(!read(r#"{"blunderbuss":true,"run":{"chapter":"harbour","checkpoint":8}}"#));
        let won = Settings { run: Some(Run { chapter: Chapter::Harbour, deeds: vec![Flag::WharfWon], ..Default::default() }), ..Default::default() };
        assert!(read(&won.to_json()));
        assert!(read(r#"{"captain_beaten":true}"#));
    }

    /// The file of a version from before `run` and the touch and video options.
    #[test]
    fn old_files_keep_the_options_and_the_checkpoint() {
        let mut s = Settings::default();
        s.merge_json(
            r#"{"lang":"es","quality":"medium","music":0.3,"sfx":0.4,"invert_y":true,"checkpoint":4}"#,
        );
        let run = Run {
            checkpoint: 4,
            ..Default::default()
        };
        let old = Settings {
            lang: Lang::Es,
            video: Video {
                quality: Quality::Medium,
                ..Default::default()
            },
            music: 0.3,
            sfx: 0.4,
            voice: 0.4,
            invert_y: true,
            run: Some(run),
            ..Default::default()
        };
        assert_eq!(s, old);
        s.merge_json(r#"{"checkpoint":2,"run":{"checkpoint":7}}"#);
        assert_eq!(s.run.map(|r| r.checkpoint), Some(7));
    }

    #[test]
    fn every_chapter_keeps_its_own_run() {
        let run = |chapter, checkpoint| Run { chapter, checkpoint, ..Default::default() };
        let (first, second) = (Chapter::Prologue, Chapter::Court);
        let mut s = Settings::default();
        assert!(!s.passport.unlocked());
        s.put_run(run(second, 7));
        assert!(s.legacy_passport().unlocked(), "files from before there was a shelf");
        s.put_run(run(first, 1));
        s.put_run(run(first, 2));
        assert_eq!((s.run_of(first), s.run_of(second)), (Some(&run(first, 2)), Some(&run(second, 7))));
        let mut read = Settings::default();
        read.merge_json(&s.to_json());
        assert_eq!(read, s);
        read.merge_json(r#"{"run":{"checkpoint":2},"shelf":[{"chapter":"moon"},{"chapter":"court","checkpoint":5}]}"#);
        assert_eq!(read.shelf, [run(second, 5)]);
        s.put_run(run(second, 8));
        s.shelve(Some(run(first, 0)));
        assert_eq!((s.run.clone(), s.shelf.clone()), (Some(run(second, 8)), vec![run(first, 0)]));
    }

    #[test]
    fn damaged_files_are_harmless() {
        let mut s = Settings::default();
        for bad in ["not json", "[1]", "", "null"] {
            s.merge_json(bad);
        }
        s.merge_json(
            r#"{"lang":"xx","quality":"best","music":9,"sensitivity":-4,"touch":"none","stick":"x","fps_limit":61,"window":{"x":1},
            "vsync":"maybe","render_scale":77,"sfx":"loud","invert_y":true}"#,
        );
        let mut expected = Settings {
            music: 1.0,
            sensitivity: SENSITIVITY.0,
            invert_y: true,
            ..Default::default()
        };
        expected.video.tuning.scale = Some(SCALE.1);
        assert_eq!(s, expected, "one bad value does not cost the others");
    }

    #[test]
    fn undoing_a_change_brings_the_preset_back() {
        for q in [Quality::Lowest, Quality::Low, Quality::Medium, Quality::High, Quality::Ultra] {
            let mut v = Video::default();
            v.set_quality(q);
            let preset = v;
            v.toggle_antialiasing();
            v.toggle_occlusion();
            v.toggle_shafts();
            assert!(v.is_custom() && v.antialiasing() != preset.antialiasing());
            v.toggle_antialiasing();
            v.toggle_occlusion();
            v.toggle_shafts();
            assert_eq!(v, preset);
            let shadows = v.shadows();
            v.set_shadows(if q == Quality::Low {
                Quality::High
            } else {
                Quality::Low
            });
            v.set_grass(v.shadows());
            v.set_water(v.shadows());
            let geometry = v.geometry();
            v.set_geometry(if geometry == Quality::High { Quality::Ultra } else { Quality::High });
            assert!(v.geometry() != geometry && v.tuning.geometry.is_some());
            v.set_geometry(geometry);
            assert_eq!(v.tuning.geometry, None);
            assert_ne!(v.water(), q);
            v.set_water(q);
            assert_eq!(v.tuning.water, None);
            for ink in [Ink::Off, Ink::Soft, Ink::Full] {
                v.set_ink(ink);
                assert_eq!(v.ink(), ink);
                assert_eq!(v.tuning.ink.is_none(), ink == preset.ink());
            }
            assert!(v.is_custom());
            v.set_shadows(shadows);
            v.set_grass(shadows);
            v.set_scale(1.5, 1080.0);
            assert_eq!(v.scale(1080.0), 1.5);
            v.set_quality(q);
            assert_eq!(v, preset);
        }
        let mut high = Video::default();
        high.set_scale(1.0, 1080.0);
        assert!(!high.is_custom());
        high.set_scale(1.0, 2160.0);
        assert!(high.is_custom(), "the preset stops at 1440 lines");
        high.set_scale(0.65, 2160.0);
        assert!(!high.is_custom() && high.scale(2160.0) > 0.66, "the preset is the nearest");
    }
}
