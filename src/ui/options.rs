//! What the options do: their steps, their limits and how their values read.
use super::{
    Ui, UiAction,
    menu::{Item, Section},
    screens,
    settings::{
        LIMITS, SCALE, SCALE_STEP, SENSITIVITY, StickView, TOUCH_OPACITY, TOUCH_SIZE, TextSize, TouchLayout,
    },
};
use crate::{
    i18n::{Lang, t, tf},
    render::{Ink, Quality},
    types::*,
};

const QUALITIES: [Quality; 5] = [Quality::Lowest, Quality::Low, Quality::Medium, Quality::High, Quality::Ultra];

impl Ui {
    /// Emits the action that applies the current value of an option.
    fn apply(&self, item: Item, out: &mut Vec<UiAction>) {
        use Item::*;
        let s = &self.settings;
        out.extend(match item {
            Fullscreen | VSync | FrameLimit | Quality | Scale | Shadows | Antialiasing
            | Occlusion | Grass | Water | Shafts | Ink | Geometry => Some(UiAction::Video(s.video)),
            Language => Some(UiAction::Language(s.lang)),
            Music | Effects | Voice => Some(self.volume()),
            Sensitivity => Some(UiAction::Sensitivity(s.sensitivity)),
            InvertY => Some(UiAction::InvertY(s.invert_y)),
            _ => None,
        });
    }
    pub(super) fn volume(&self) -> UiAction {
        let s = &self.settings;
        UiAction::Volume {
            music: s.music,
            sfx: s.sfx,
            voice: s.voice,
        }
    }

    /// `false` when the value was already at its limit.
    pub(super) fn adjust(&mut self, item: Item, step: i32, out: &mut Vec<UiAction>) -> bool {
        if item.is_slider() {
            let (_, _, size) = range(item);
            let next = (self.amount(item) / size).round() + step.signum() as f32;
            return self.change(item, out, |ui| ui.set_amount(item, next * size));
        }
        self.change(item, out, |ui| ui.cycle(item, step))
    }
    /// Moves a slider or picks a tab by position, 0..1.
    pub(super) fn set(&mut self, item: Item, at: f32, out: &mut Vec<UiAction>) -> bool {
        self.change(item, out, |ui| {
            if item == Item::Tabs {
                let tabs = ui.tab_count();
                *ui.tab_mut() = ((at * tabs as f32) as usize).min(tabs - 1);
            } else {
                let (min, max, _) = range(item);
                ui.set_amount(item, min + at * (max - min));
            }
        })
    }
    fn change(
        &mut self,
        item: Item,
        out: &mut Vec<UiAction>,
        edit: impl FnOnce(&mut Self),
    ) -> bool {
        let state = |ui: &Self| (ui.settings.clone(), ui.section, ui.tab, ui.fitting);
        let before = state(self);
        edit(self);
        let changed = before != state(self);
        if changed {
            self.apply(item, out);
        }
        if changed && item == Item::Tabs {
            // The row that was selected went away with its page.
            self.menu.selected = 0;
        }
        changed
    }

    fn cycle(&mut self, item: Item, step: i32) {
        let limits = self.limits();
        let limit = self.frame_limit();
        let s = &mut self.settings;
        let v = &mut s.video;
        match item {
            Item::Fullscreen => v.fullscreen = !v.fullscreen,
            Item::VSync => v.vsync = !v.vsync,
            Item::FrameLimit => v.limit = next(&limits, limit, step),
            Item::ShowFps => v.show_fps = !v.show_fps,
            // "Custom" comes after "Ultra".
            Item::Quality if v.is_custom() => v.set_quality(if step > 0 {
                Quality::Lowest
            } else {
                Quality::Ultra
            }),
            Item::Quality => v.set_quality(next(&QUALITIES, v.quality, step)),
            Item::Shadows => v.set_shadows(next(&QUALITIES, v.shadows(), step)),
            Item::Antialiasing => v.toggle_antialiasing(),
            Item::Occlusion => v.toggle_occlusion(),
            Item::Grass => v.set_grass(next(&QUALITIES, v.grass(), step)),
            Item::Water => v.set_water(next(&QUALITIES, v.water(), step)),
            Item::Shafts => v.toggle_shafts(),
            Item::Ink => v.set_ink(next(&[Ink::Off, Ink::Soft, Ink::Full], v.ink(), step)),
            // Nothing is coarser than what the levels are built with.
            Item::Geometry => v.set_geometry(next(&QUALITIES[1..], v.geometry(), step)),
            Item::InvertY => s.invert_y = !s.invert_y,
            Item::DualSense => s.dualsense = !s.dualsense,
            Item::Sprint => s.sprint = next(&[SprintMode::Hold, SprintMode::Toggle, SprintMode::Off], s.sprint, step),
            Item::TouchButtons => {
                s.touch = next(&[TouchLayout::Minimal, TouchLayout::Full], s.touch, step)
            }
            Item::Stick => {
                const VIEWS: [StickView; 3] =
                    [StickView::Hidden, StickView::WhenTouched, StickView::Always];
                s.stick = next(&VIEWS, s.stick, step)
            }
            Item::Costume => s.clothes.outfit=next(&crate::character::Outfit::ALL,s.clothes.outfit,step),
            Item::Beanie => s.clothes.hat=!s.clothes.hat,
            Item::Choker => s.clothes.choker=!s.clothes.choker,
            Item::Stance => self.fitting.1=(self.fitting.1 as i32+step).rem_euclid(3) as u8,
            Item::Language => s.lang = next(&Lang::ALL, s.lang, step),
            Item::ReducedMotion => s.reduced_motion = !s.reduced_motion,
            Item::BodyPhysics => s.body_physics = !s.body_physics,
            Item::CameraMotion => s.camera_motion = next(&[CameraMotion::Off, CameraMotion::Subtle, CameraMotion::Full], s.camera_motion, step),
            Item::Subtitles => {
                const SIZES: [TextSize; 3] = [TextSize::Normal, TextSize::Large, TextSize::Huge];
                s.subtitles = next(&SIZES, s.subtitles, step)
            }
            Item::Tabs => {
                let tabs = self.tab_count() as i32;
                let tab = self.tab_mut();
                *tab = (*tab as i32 + step).rem_euclid(tabs) as usize;
            }
            _ => {}
        }
    }

    pub(super) fn sections(&self) -> &'static [Section] {
        Section::all(self.phone)
    }
    /// The frame limits that make sense on this screen.
    fn limits(&self) -> Vec<u32> {
        if !self.phone {
            return LIMITS.into();
        }
        // A phone always waits for its screen.
        let fastest = self.refresh.max(60.0) * 1.05;
        let shown = |l: &u32| *l > 0 && *l as f32 <= fastest;
        LIMITS.into_iter().filter(shown).collect()
    }
    /// Frames per second that the player wants at most, or as many as the screen shows. 0 = no limit.
    pub fn frame_limit(&self) -> u32 {
        let (limits, wanted) = (self.limits(), self.settings.video.limit);
        if limits.contains(&wanted) {
            return wanted;
        }
        limits.last().copied().unwrap_or(0)
    }
    /// Tabs of the options or of the controls page, whichever is open.
    fn tab_count(&self) -> usize {
        if self.on_options() {
            self.sections().len()
        } else {
            screens::TABS.len()
        }
    }
    fn tab_mut(&mut self) -> &mut usize {
        if self.on_options() {
            &mut self.section
        } else {
            &mut self.tab
        }
    }

    fn amount(&self, item: Item) -> f32 {
        let s = &self.settings;
        match item {
            Item::Scale => s.video.scale(self.window_px().min_element()),
            Item::Music => s.music,
            Item::Effects => s.sfx,
            Item::Voice => s.voice,
            Item::Sensitivity => s.sensitivity,
            Item::TouchSize => s.touch_size,
            Item::TouchOpacity => s.touch_opacity,
            _ => 0.0,
        }
    }
    fn set_amount(&mut self, item: Item, value: f32) {
        let (min, max, step) = range(item);
        let value = ((value / step).round() * step).clamp(min, max);
        let side = self.window_px().min_element();
        let s = &mut self.settings;
        match item {
            Item::Scale => s.video.set_scale(value, side),
            Item::Music => s.music = value,
            Item::Effects => s.sfx = value,
            Item::Voice => s.voice = value,
            Item::Sensitivity => s.sensitivity = value,
            Item::TouchSize => s.touch_size = value,
            Item::TouchOpacity => s.touch_opacity = value,
            _ => {}
        }
    }
    /// Position of a slider, 0..1.
    pub(super) fn fraction(&self, item: Item) -> f32 {
        let (min, max, _) = range(item);
        ((self.amount(item) - min) / (max - min)).clamp(0.0, 1.0)
    }

    /// Size of the window in physical pixels, as far as the last `draw` knew.
    fn window_px(&self) -> Vec2 {
        let view = self.seen.borrow();
        vec2(view.aspect, 1.0) * view.touch.height_px as f32
    }

    pub(super) fn value_text(&self, item: Item) -> String {
        let (s, v) = (&self.settings, &self.settings.video);
        let percent = |v: f32| tf("ui.percent", &[("n", &format!("{:.0}", v * 100.0))]);
        let switch = |on: bool| if on { "ui.on" } else { "ui.off" };
        let quality = |q| match q {
            Quality::Lowest => "ui.quality.lowest",
            Quality::Low => "ui.quality.low",
            Quality::Medium => "ui.quality.medium",
            Quality::High => "ui.quality.high",
            Quality::Ultra => "ui.quality.ultra",
        };
        let key = match item {
            Item::Scale => {
                let scale = self.amount(item);
                let px = (self.window_px() * scale).as_uvec2();
                return match px.y {
                    0 => percent(scale),
                    _ => format!("{} × {}  {}", px.x, px.y, percent(scale)),
                };
            }
            Item::Sensitivity => return format!("{:.1}", s.sensitivity),
            _ if item.is_slider() => return percent(self.amount(item)),
            Item::Costume => {
                let styles=crate::character::Outfit::ALL;
                let i=styles.iter().position(|&k|k==s.clothes.outfit).unwrap_or_default();
                return format!("{:02} / {:02}",i+1,styles.len());
            },
            Item::Beanie => switch(s.clothes.hat),
            Item::Choker => switch(s.clothes.choker),
            Item::Stance => ["wear.stand","wear.run","wear.guard"][self.fitting.1 as usize],
            Item::Language => return s.lang.native_name().into(),
            Item::ReducedMotion => switch(s.reduced_motion),
            Item::BodyPhysics => switch(s.body_physics),
            Item::CameraMotion => match s.camera_motion {
                CameraMotion::Off => "ui.camera.off",
                CameraMotion::Subtle => "ui.camera.subtle",
                CameraMotion::Full => "ui.camera.full",
            },
            Item::FrameLimit => match self.frame_limit() {
                0 => "ui.limit.none",
                n => return tf("ui.fps", &[("n", &n.to_string())]),
            },
            Item::Fullscreen if v.fullscreen => "ui.display.fullscreen",
            Item::Fullscreen => "ui.display.window",
            Item::VSync => switch(v.vsync),
            Item::ShowFps => switch(v.show_fps),
            Item::Quality if v.is_custom() => "ui.quality.custom",
            Item::Quality => quality(v.quality),
            Item::Shadows => quality(v.shadows()),
            Item::Antialiasing => switch(v.antialiasing()),
            Item::Occlusion => switch(v.occlusion()),
            Item::Grass => match v.grass() {
                Quality::Lowest => "ui.distance.lowest",
                Quality::Low => "ui.distance.low",
                Quality::Medium => "ui.distance.medium",
                Quality::High => "ui.distance.high",
                Quality::Ultra => "ui.distance.ultra",
            },
            Item::Water => quality(v.water()),
            Item::Shafts => switch(v.shafts()),
            Item::Ink => match v.ink() {
                Ink::Off => "ui.off",
                Ink::Soft => "ui.ink.soft",
                Ink::Full => "ui.ink.full",
            },
            Item::Geometry => quality(v.geometry()),
            Item::InvertY => switch(s.invert_y),
            Item::DualSense => switch(s.dualsense),
            Item::Sprint => match s.sprint {
                SprintMode::Hold => "ui.sprint.hold",
                SprintMode::Toggle => "ui.sprint.toggle",
                SprintMode::Off => "ui.sprint.off",
            },
            Item::TouchButtons => match s.touch {
                TouchLayout::Minimal => "ui.touch.minimal",
                TouchLayout::Full => "ui.touch.full",
            },
            Item::Stick => match s.stick {
                StickView::Hidden => "ui.stick.hidden",
                StickView::WhenTouched => "ui.stick.touched",
                StickView::Always => "ui.stick.always",
            },
            Item::Subtitles => match s.subtitles {
                TextSize::Normal => "ui.size.normal",
                TextSize::Large => "ui.size.large",
                TextSize::Huge => "ui.size.huge",
            },
            _ => return String::new(),
        };
        t(key).into()
    }
}

/// Smallest and largest value of a slider, and its steps.
fn range(item: Item) -> (f32, f32, f32) {
    let ((min, max), step) = match item {
        Item::Scale => (SCALE, SCALE_STEP),
        Item::Sensitivity => (SENSITIVITY, 0.1),
        Item::TouchSize => (TOUCH_SIZE, 0.05),
        Item::TouchOpacity => (TOUCH_OPACITY, 0.05),
        _ => ((0.0, 1.0), 0.05),
    };
    (min, max, step)
}
fn next<T: PartialEq + Copy>(all: &[T], now: T, step: i32) -> T {
    let i = all.iter().position(|v| *v == now).unwrap_or(0) as i32;
    all[(i + step).rem_euclid(all.len() as i32) as usize]
}
